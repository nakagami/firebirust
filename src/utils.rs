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

#![allow(dead_code)]

use std::io::prelude::*;
use std::str;

use chrono;
use chrono::TimeZone;
use chrono_tz;
use crypto::digest::Digest;
use crypto::sha1::Sha1;
use hex;
use num_bigint::{BigInt, BigUint, Sign};

use super::tz_map;

pub fn int32_to_bytes(i: i32) -> [u8; 4] {
    i.to_le_bytes()
}

pub fn uint32_to_bytes(i: u32) -> [u8; 4] {
    i.to_le_bytes()
}

pub fn bint128_to_bytes(i: i128) -> [u8; 16] {
    i.to_be_bytes()
}

pub fn bint64_to_bytes(i: i64) -> [u8; 8] {
    i.to_be_bytes()
}

pub fn bint32_to_bytes(i: i32) -> [u8; 4] {
    i.to_be_bytes()
}

pub fn ubint32_to_bytes(i: u32) -> [u8; 4] {
    i.to_be_bytes()
}

pub fn int16_to_bytes(i: u16) -> [u8; 2] {
    i.to_le_bytes()
}

pub fn f32_to_bytes(f: f32) -> [u8; 4] {
    f.to_be_bytes()
}

pub fn f64_to_bytes(f: f64) -> [u8; 8] {
    f.to_be_bytes()
}

pub fn bytes_to_str(b: &[u8]) -> String {
    str::from_utf8(b).unwrap().to_string()
}

pub fn bytes_to_rtrim_str(b: &[u8]) -> String {
    str::from_utf8(b).unwrap().trim_end().to_string()
}

pub fn bytes_to_int32(b: &[u8]) -> i32 {
    let mut tmp = [0u8; 4];
    let len = b.len().min(4);
    tmp[..len].copy_from_slice(&b[..len]);
    i32::from_le_bytes(tmp)
}

pub fn bytes_to_bint32(b: &[u8]) -> i32 {
    let mut tmp = [0u8; 4];
    let len = b.len().min(4);
    tmp[4 - len..].copy_from_slice(&b[..len]);
    i32::from_be_bytes(tmp)
}

pub fn bytes_to_uint32(b: &[u8]) -> u32 {
    let mut tmp = [0u8; 4];
    let len = b.len().min(4);
    tmp[..len].copy_from_slice(&b[..len]);
    u32::from_le_bytes(tmp)
}

pub fn bytes_to_buint32(b: &[u8]) -> u32 {
    let mut tmp = [0u8; 4];
    let len = b.len().min(4);
    tmp[4 - len..].copy_from_slice(&b[..len]);
    u32::from_be_bytes(tmp)
}

pub fn bytes_to_int16(b: &[u8]) -> i16 {
    let mut tmp = [0u8; 2];
    let len = b.len().min(2);
    tmp[..len].copy_from_slice(&b[..len]);
    i16::from_le_bytes(tmp)
}

pub fn bytes_to_bint16(b: &[u8]) -> i16 {
    let mut tmp = [0u8; 2];
    let len = b.len().min(2);
    tmp[2 - len..].copy_from_slice(&b[..len]);
    i16::from_be_bytes(tmp)
}

pub fn bytes_to_uint16(b: &[u8]) -> u16 {
    let mut tmp = [0u8; 2];
    let len = b.len().min(2);
    tmp[..len].copy_from_slice(&b[..len]);
    u16::from_le_bytes(tmp)
}

pub fn bytes_to_buint16(b: &[u8]) -> u16 {
    let mut tmp = [0u8; 2];
    let len = b.len().min(2);
    tmp[2 - len..].copy_from_slice(&b[..len]);
    u16::from_be_bytes(tmp)
}

pub fn bytes_to_int64(b: &[u8]) -> i64 {
    let mut tmp = [0u8; 8];
    let len = b.len().min(8);
    tmp[..len].copy_from_slice(&b[..len]);
    i64::from_le_bytes(tmp)
}

pub fn bytes_to_bint64(b: &[u8]) -> i64 {
    let mut tmp = [0u8; 8];
    let len = b.len().min(8);
    tmp[8 - len..].copy_from_slice(&b[..len]);
    i64::from_be_bytes(tmp)
}

pub fn bytes_to_uint128(b: &[u8]) -> u128 {
    let mut tmp = [0u8; 16];
    let len = b.len().min(16);
    tmp[..len].copy_from_slice(&b[..len]);
    u128::from_le_bytes(tmp)
}

pub fn bytes_to_int128(b: &[u8]) -> i128 {
    let mut tmp = [0u8; 16];
    let len = b.len().min(16);
    tmp[..len].copy_from_slice(&b[..len]);
    i128::from_le_bytes(tmp)
}

pub fn bytes_to_bint128(b: &[u8]) -> i128 {
    let mut tmp = [0u8; 16];
    let len = b.len().min(16);
    tmp[16 - len..].copy_from_slice(&b[..len]);
    i128::from_be_bytes(tmp)
}

pub fn bytes_to_uint64(b: &[u8]) -> u64 {
    let mut tmp = [0u8; 8];
    let len = b.len().min(8);
    tmp[..len].copy_from_slice(&b[..len]);
    u64::from_le_bytes(tmp)
}

pub fn bytes_to_buint64(b: &[u8]) -> u64 {
    let mut tmp = [0u8; 8];
    let len = b.len().min(8);
    tmp[8 - len..].copy_from_slice(&b[..len]);
    u64::from_be_bytes(tmp)
}

pub fn bytes_to_f32(b: &[u8]) -> f32 {
    let mut tmp = [0u8; 4];
    let len = b.len().min(4);
    tmp[4 - len..].copy_from_slice(&b[..len]);
    f32::from_be_bytes(tmp)
}

pub fn bytes_to_f64(b: &[u8]) -> f64 {
    let mut tmp = [0u8; 8];
    let len = b.len().min(8);
    tmp[8 - len..].copy_from_slice(&b[..len]);
    f64::from_be_bytes(tmp)
}

pub fn bytes_to_naive_date(b: &[u8]) -> chrono::NaiveDate {
    let mut nday = bytes_to_buint32(b) + 678882;
    let century = (4 * nday - 1) / 146097;
    nday = 4 * nday - 1 - 146097 * century;
    let mut day = nday / 4;

    nday = (4 * day + 3) / 1461;
    day = 4 * day + 3 - 1461 * nday;
    day = (day + 4) / 4;

    let mut month = (5 * day - 3) / 153;
    day = 5 * day - 3 - 153 * month;
    day = (day + 5) / 5;
    let mut year = (100 * century + nday) as i32;
    if month < 10 {
        month += 3;
    } else {
        month -= 9;
        year += 1;
    }

    chrono::NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

pub fn bytes_to_naive_time(b: &[u8]) -> chrono::NaiveTime {
    let n = bytes_to_buint32(b);
    let mut s = n / 10000;
    let mut m = s / 60;
    let h = m / 60;
    m = m % 60;
    s = s % 60;
    chrono::NaiveTime::from_hms_micro_opt(h, m, s, (n % 10000) * 100000).unwrap()
}

pub fn bytes_to_time_tz(b: &[u8]) -> (chrono::NaiveTime, chrono_tz::Tz) {
    // https://stackoverflow.com/questions/56050292/is-there-a-way-to-parse-a-timezone-abbreviation-into-a-timezone-offset-in-rust
    let time = bytes_to_naive_time(&b[..4]);
    let timezone: chrono_tz::Tz;
    let offset: chrono_tz::Tz;
    if &b[4..6] == b"\x00\x00" {
        timezone = "UTC".parse().unwrap();
        offset = timezone;
    } else {
        timezone = tz_map::timezone_name_by_id(bytes_to_buint16(&b[4..6]))
            .parse()
            .unwrap();
        offset = tz_map::timezone_name_by_id(bytes_to_buint16(&b[6..8]))
            .parse()
            .unwrap();
    }
    let date = chrono::Utc::now().date_naive();
    let dt = chrono::NaiveDateTime::new(date, time);
    let tz_aware = timezone
        .from_local_datetime(&dt)
        .unwrap()
        .with_timezone(&offset);
    (tz_aware.time(), offset)
}

pub fn bytes_to_naive_date_time(b: &[u8]) -> chrono::NaiveDateTime {
    let date = bytes_to_naive_date(&b[..4]);
    let time = bytes_to_naive_time(&b[4..]);

    chrono::NaiveDateTime::new(date, time)
}

pub fn bytes_to_date_time_tz(b: &[u8]) -> chrono::DateTime<chrono_tz::Tz> {
    let dt = bytes_to_naive_date_time(&b[..8]);
    if &b[8..10] == b"\x00\x00" {
        let timezone: chrono_tz::Tz = "UTC".parse().unwrap();
        return timezone.from_local_datetime(&dt).unwrap();
    }
    let timezone: chrono_tz::Tz = tz_map::timezone_name_by_id(bytes_to_buint16(&b[8..10]))
        .parse()
        .unwrap();
    let offset: chrono_tz::Tz = tz_map::timezone_name_by_id(bytes_to_buint16(&b[10..12]))
        .parse()
        .unwrap();

    timezone
        .from_local_datetime(&dt)
        .unwrap()
        .with_timezone(&offset)
}

pub fn big_int_from_hex_string(s: &[u8]) -> BigInt {
    BigInt::parse_bytes(s, 16).unwrap()
}

pub fn big_int_from_string(s: &[u8]) -> BigInt {
    BigInt::parse_bytes(s, 10).unwrap()
}

pub fn big_uint_from_string(s: &[u8]) -> BigUint {
    BigUint::parse_bytes(s, 10).unwrap()
}

pub fn big_int_to_bytes(i: &BigInt) -> Vec<u8> {
    assert_eq!(i.sign(), Sign::Plus);
    let (_, v) = i.to_bytes_be();
    v
}

pub fn bytes_to_big_int(b: &[u8]) -> BigInt {
    BigInt::from_bytes_be(Sign::Plus, b)
}

pub fn big_int_to_sha1_hex(i: &BigInt) -> String {
    let mut hasher = Sha1::new();
    hasher.input(&big_int_to_bytes(i));
    hasher.result_str()
}

pub fn big_int_to_sha1(i: &BigInt) -> Vec<u8> {
    hex::decode(big_int_to_sha1_hex(i)).unwrap()
}

pub fn xdr_bytes(b: &[u8]) -> Vec<u8> {
    let mut write_buf: Vec<u8> = Vec::new();
    let n: usize = b.len();
    write_buf.write(&(n as u32).to_be_bytes()).unwrap();
    write_buf.write(b).unwrap();
    let mut padding: usize = 0;
    if n % 4 != 0 {
        padding = 4 - n % 4;
    }
    for _ in 0..padding {
        write_buf.push(0);
    }
    write_buf
}

pub fn bytes_to_blr(b: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let n = b.len();
    let mut v: Vec<u8> = Vec::new();
    v.write(b).unwrap();
    let mut padding: usize = 0;
    if n % 4 != 0 {
        padding = 4 - n % 4;
    }
    for _ in 0..padding {
        v.push(0u8);
    }
    let blr: Vec<u8> = vec![14, (n & 255) as u8, (n >> 8) as u8];
    (blr, v)
}

pub fn convert_date(year: i32, month: u32, day: u32) -> [u8; 4] {
    // Convert date to BLR format data
    let i = month + 9;
    let jy = year as u32 + (i / 12) - 1;
    let jm = i % 12;
    let c = jy / 100;
    let j = (146097 * c) / 4 + (1461 * (jy - 100 * c)) / 4 + (153 * jm + 2) / 5 + day - 678882;
    bint32_to_bytes(j as i32)
}

pub fn convert_time(hour: u32, minute: u32, second: u32, nanosecond: u32) -> [u8; 4] {
    // Convert time to BLR format time
    let n = (hour * 3600 + minute * 60 + second) * 10000 + nanosecond * 10;
    bint32_to_bytes(n as i32)
}

pub fn parse_wire_crypt(buf: &[u8]) -> (Vec<u8>, Vec<u8>, u32) {
    let mut available_plugins: Vec<&str> = vec![];
    let mut plugin_nonce = vec![];
    let mut wirecrypt_version = 1;

    let mut i: usize = 0;
    while i < buf.len() {
        let k = buf[i];
        i += 1;
        if i >= buf.len() {
            break;
        }
        let ln = buf[i] as usize;
        i += 1;
        if i + ln > buf.len() {
            break;
        }
        let v = &buf[i..i + ln];
        i += ln;
        if k == 1 {
            if let Ok(s) = str::from_utf8(v) {
                available_plugins = s.split(' ').collect();
            }
        } else if k == 3 {
            plugin_nonce.push(v);
        } else if k == 4 {
            let version = bytes_to_uint32(v);
            // Before versioned negotiation, tag 4 was a boolean indicating
            // support for direction-specific keys.
            wirecrypt_version = if version == 1 { 2 } else { version };
        }
    }
    if available_plugins.contains(&"ChaCha64") {
        for nonce in &plugin_nonce {
            if nonce.len() >= 9 && &nonce[0..9] == b"ChaCha64\x00" {
                return (b"ChaCha64".to_vec(), nonce[9..].to_vec(), wirecrypt_version);
            }
        }
    }
    if available_plugins.contains(&"ChaCha") {
        for nonce in &plugin_nonce {
            if nonce.len() >= 19 && &nonce[0..7] == b"ChaCha\x00" {
                return (b"ChaCha".to_vec(), nonce[7..19].to_vec(), wirecrypt_version);
            }
        }
    }
    if available_plugins.contains(&"Arc4") {
        return (b"Arc4".to_vec(), vec![], wirecrypt_version);
    }
    (vec![], vec![], wirecrypt_version)
}

pub fn guess_wire_crypt(buf: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (plugin, nonce, _) = parse_wire_crypt(buf);
    (plugin, nonce)
}

pub fn derive_wire_crypt_keys(session_key: &[u8], dual: bool) -> (Vec<u8>, Vec<u8>) {
    if !dual {
        return (session_key.to_vec(), session_key.to_vec());
    }

    use crypto::digest::Digest;
    use crypto::sha2::Sha256;

    let mut read_hasher = Sha256::new();
    read_hasher.input(b"ClientDirection");
    read_hasher.input(session_key);
    let read_key = hex::decode(read_hasher.result_str()).unwrap();

    let mut write_hasher = Sha256::new();
    write_hasher.input(b"ServerDirection");
    write_hasher.input(session_key);
    let write_key = hex::decode(write_hasher.result_str()).unwrap();

    (read_key, write_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bint32_roundtrip() {
        for v in [0i32, 1, -1, 127, -128, 255, 256, 32767, -32768, i32::MAX, i32::MIN] {
            let bytes = bint32_to_bytes(v);
            assert_eq!(bytes_to_bint32(&bytes), v, "bint32 roundtrip failed for {}", v);
        }
    }

    #[test]
    fn test_bint64_roundtrip() {
        for v in [0i64, 1, -1, i64::MAX, i64::MIN] {
            let bytes = bint64_to_bytes(v);
            assert_eq!(bytes_to_bint64(&bytes), v, "bint64 roundtrip failed for {}", v);
        }
    }

    #[test]
    fn test_bint128_roundtrip() {
        for v in [0i128, 1, -1, i128::MAX, i128::MIN] {
            let bytes = bint128_to_bytes(v);
            assert_eq!(bytes_to_bint128(&bytes), v, "bint128 roundtrip failed for {}", v);
        }
    }

    /// SQL_TYPE_SHORT is sent as 4-byte big-endian i32 on the wire.
    /// bytes_to_bint32 should be used (then truncated to i16),
    /// NOT bytes_to_bint16 which only reads the first 2 bytes.
    #[test]
    fn test_smallint_wire_format() {
        // Firebird sends SMALLINT as 4-byte big-endian i32 (io_length=4).
        for v in [0i16, 1, -1, 127, -128, 255, 256, 32767, -32768] {
            let wire_bytes = bint32_to_bytes(v as i32);

            // Correct: read as bint32, truncate to i16
            let correct = bytes_to_bint32(&wire_bytes) as i16;
            assert_eq!(correct, v, "bint32-to-i16 failed for {}", v);

            // Bug: bytes_to_bint16 reads only first 2 bytes (high bytes of big-endian i32)
            let buggy = bytes_to_bint16(&wire_bytes);
            // For values where high 2 bytes differ from the i16 value, this is wrong
            if v != 0 && v != -1 {
                assert_ne!(
                    buggy, v,
                    "bytes_to_bint16 unexpectedly correct for {} - \
                     it reads high bytes of big-endian i32",
                    v
                );
            }
        }
    }

    #[test]
    fn test_float_roundtrip() {
        for v in [0.0f32, 1.0, -1.0, 3.14159, f32::MAX, f32::MIN] {
            let bytes = f32_to_bytes(v);
            assert_eq!(bytes_to_f32(&bytes), v);
        }
        for v in [0.0f64, 1.0, -1.0, 3.141592653589793, f64::MAX, f64::MIN] {
            let bytes = f64_to_bytes(v);
            assert_eq!(bytes_to_f64(&bytes), v);
        }
    }

    #[test]
    fn test_guess_wire_crypt_malformed() {
        // Empty buffer
        assert_eq!(guess_wire_crypt(&[]), (vec![], vec![]));
        // Dangling tag byte with no length
        assert_eq!(guess_wire_crypt(&[1]), (vec![], vec![]));
        // Length exceeds buffer
        assert_eq!(guess_wire_crypt(&[1, 10, b'C', b'h', b'a']), (vec![], vec![]));
        // ChaCha truncated nonce
        let mut buf = vec![1, 6, b'C', b'h', b'a', b'C', b'h', b'a', 3, 10];
        buf.extend(b"ChaCha\x00sho");
        assert_eq!(guess_wire_crypt(&buf), (vec![], vec![]));
    }

    #[test]
    fn test_guess_wire_crypt_valid() {
        // ChaCha with valid 19-byte nonce (7 prefix + 12 IV)
        let mut buf = vec![1, 6, b'C', b'h', b'a', b'C', b'h', b'a', 3, 19];
        buf.extend(b"ChaCha\x000123456789ab");
        let (plugin, nonce) = guess_wire_crypt(&buf);
        assert_eq!(plugin, b"ChaCha");
        assert_eq!(nonce, b"0123456789ab");
    }

    #[test]
    fn test_parse_wire_crypt_dual_key_version() {
        let mut buf = b"\x00\x09Symmetric\x01\x08ChaCha64\x03\x11ChaCha64\x00nonce123".to_vec();
        buf.extend([4, 4, 2, 0, 0, 0]);

        assert_eq!(
            parse_wire_crypt(&buf),
            (b"ChaCha64".to_vec(), b"nonce123".to_vec(), 2)
        );
    }

    #[test]
    fn test_parse_wire_crypt_legacy_dual_key_flag() {
        let mut buf = b"\x00\x09Symmetric\x01\x04Arc4".to_vec();
        buf.extend([4, 4, 1, 0, 0, 0]);

        let (plugin, nonce, version) = parse_wire_crypt(&buf);
        assert_eq!((plugin, nonce, version), (b"Arc4".to_vec(), vec![], 2));

        let session_key: Vec<u8> = (0..16).collect();
        let (read_key, write_key) = derive_wire_crypt_keys(&session_key, version >= 2);
        assert_ne!(read_key, session_key);
        assert_ne!(write_key, session_key);
        assert_ne!(read_key, write_key);
    }

    #[test]
    fn test_parse_wire_crypt_shared_key_fallback() {
        let buf = b"\x00\x09Symmetric\x01\x04Arc4";
        let (plugin, nonce, version) = parse_wire_crypt(buf);
        assert_eq!((plugin, nonce, version), (b"Arc4".to_vec(), vec![], 1));

        let session_key: Vec<u8> = (0..16).collect();
        assert_eq!(
            derive_wire_crypt_keys(&session_key, version >= 2),
            (session_key.clone(), session_key)
        );
    }

    #[test]
    fn test_derive_wire_crypt_keys() {
        let session_key: Vec<u8> = (0..16).collect();
        let (read_key, write_key) = derive_wire_crypt_keys(&session_key, true);
        assert_eq!(
            hex::encode(read_key),
            "a8a3a36e6502d6298e9f10873dff01451f55c07f50f964d5b81c2dde4909d1bf"
        );
        assert_eq!(
            hex::encode(write_key),
            "436507c240a7d4bc9cc2108bbd1d5ab2e1e915405e182abab8aa2629f964e296"
        );
        assert_eq!(
            derive_wire_crypt_keys(&session_key, false),
            (session_key.clone(), session_key)
        );
    }
}
