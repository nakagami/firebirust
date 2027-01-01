// MIT License
//
// Copyright (c) 2021 Hajime Nakagami<nakagami@gmail.com>
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use super::crypt_translater::{Arc4, ChaCha, CryptTranslator};
use super::error::Error;
use crypto::digest::Digest;
use crypto::sha2::Sha256;
use std::io::prelude::*;
use std::net::TcpStream;

fn write_all_bytes<W: Write>(stream: &mut W, buf: &[u8]) -> std::io::Result<()> {
    stream.write_all(buf)
}

pub struct WireChannel {
    stream: TcpStream,
    read_buf: Vec<u8>,
    read_trans: Option<Box<dyn CryptTranslator>>,
    write_trans: Option<Box<dyn CryptTranslator>>,
}

impl WireChannel {
    pub fn new(host: &str, port: u16) -> Result<WireChannel, Error> {
        let stream = TcpStream::connect(format!("{}:{}", host, port))?;
        Ok(WireChannel {
            stream,
            read_buf: Vec::new(),
            read_trans: None,
            write_trans: None,
        })
    }

    pub fn set_crypt_keys(
        &mut self,
        plugin: &[u8],
        read_key: &[u8],
        write_key: &[u8],
        nonce: &[u8],
    ) {
        if plugin == b"ChaCha64" || plugin == b"ChaCha" {
            let mut read_hasher = Sha256::new();
            read_hasher.input(read_key);
            let read_key = hex::decode(read_hasher.result_str()).unwrap();
            let mut write_hasher = Sha256::new();
            write_hasher.input(write_key);
            let write_key = hex::decode(write_hasher.result_str()).unwrap();
            self.read_trans = Some(Box::new(ChaCha::new(&read_key, nonce)));
            self.write_trans = Some(Box::new(ChaCha::new(&write_key, nonce)));
        } else if plugin == b"Arc4" {
            self.read_trans = Some(Box::new(Arc4::new(read_key)));
            self.write_trans = Some(Box::new(Arc4::new(write_key)));
        }
    }

    pub fn read(&mut self, n: usize) -> Result<Vec<u8>, Error> {
        let mut input_buf = [0u8; 4096];

        while self.read_buf.len() < n {
            let ln = self.stream.read(&mut input_buf)?;
            if ln == 0 {
                return Err(Error::IoError(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "unexpected EOF while reading from socket",
                )));
            }
            self.read_buf.extend(input_buf[..ln].iter().copied());
        }

        let mut v: Vec<u8> = Vec::new();
        for _ in 0..n {
            v.push(self.read_buf.remove(0));
        }

        if let Some(ref mut trans) = self.read_trans {
            let translated: Vec<u8> = (*trans.translate(&v)).to_vec();
            Ok(translated)
        } else {
            Ok(v)
        }
    }

    pub fn write(&mut self, buf: &[u8]) -> Result<(), Error> {
        if let Some(ref mut trans) = self.write_trans {
            let translated = trans.translate(buf);
            write_all_bytes(&mut self.stream, &translated)?;
        } else {
            write_all_bytes(&mut self.stream, buf)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    struct ShortWriter {
        bytes: Vec<u8>,
        max_write: usize,
    }

    impl Write for ShortWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let len = buf.len().min(self.max_write);
            self.bytes.extend_from_slice(&buf[..len]);
            Ok(len)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn write_all_bytes_handles_short_writes() {
        let mut writer = ShortWriter {
            bytes: Vec::new(),
            max_write: 2,
        };

        write_all_bytes(&mut writer, b"packet").unwrap();

        assert_eq!(writer.bytes, b"packet");
    }
}
