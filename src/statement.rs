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
use super::Connection;
use super::Error;
use super::cellvalue::CellValue;
use super::param::{Param, ToSqlParam};
use super::params::Params;
use super::query_result::{MappedRows, QueryResult, Row};
use super::xsqlvar::XSQLVar;
use super::*;

use maplit::hashmap;
use std::collections::VecDeque;

const DSQL_CLOSE: i32 = 1;
const DSQL_DROP: i32 = 2;

pub struct Statement<'conn> {
    conn: &'conn Connection,
    pub(crate) trans_handle: i32,
    pub(crate) stmt_handle: i32,
    stmt_type: u32,
    pub(crate) xsqlda: Vec<XSQLVar>,
    autocommit: bool,
    params: Vec<(Vec<u8>, Vec<u8>, bool)>,
}

impl Statement<'_> {
    pub(super) fn new(
        conn: &Connection,
        trans_handle: i32,
        stmt_handle: i32,
        stmt_type: u32,
        xsqlda: Vec<XSQLVar>,
        autocommit: bool,
    ) -> Statement<'_> {
        Statement {
            conn,
            trans_handle,
            stmt_handle,
            stmt_type,
            xsqlda,
            autocommit,
            params: Vec::new(),
        }
    }

    #[inline]
    pub(crate) fn bind_parameters(&mut self, params: &[&dyn ToSqlParam]) -> Result<(), Error> {
        self.params = Vec::new();
        for p in params.iter() {
            self.params.push(p.to_value_blr_isnull());
        }
        Ok(())
    }

    pub(crate) fn reset_parameter(&mut self, _capacity: usize) -> Result<(), Error> {
        self.params = Vec::new();
        Ok(())
    }

    pub(crate) fn put_parameter<T: ToSqlParam>(&mut self, param: T) -> Result<(), Error> {
        self.params.push(param.to_value_blr_isnull());
        Ok(())
    }

    fn fetch_segment(
        &self,
        trans_handle: i32,
    ) -> Result<(Vec<Vec<CellValue>>, bool), Error> {
        let blr = self.calc_blr();
        let (mut rows, more_data) = self.conn._fetch(self.stmt_handle, &blr, &self.xsqlda)?;

        for row in &mut rows {
            for (i, cell) in row.iter_mut().enumerate() {
                match cell {
                    CellValue::BlobBinary(blob_id) => {
                        let blob = self.conn._get_blob_segments(&blob_id, trans_handle)?;
                        *cell = CellValue::BlobBinary(blob);
                    }
                    CellValue::BlobText(blob_id) => {
                        let blob = self.conn._get_blob_segments(&blob_id, trans_handle)?;
                        *cell = CellValue::BlobText(blob);
                    }
                    CellValue::ArrayRaw(array_id) => {
                        if let Some(ref meta) = self.xsqlda[i].array_meta {
                            let arr = self.conn._get_array_slice(trans_handle, array_id, meta)?;
                            *cell = arr;
                        } else {
                            return Err(Error::ValueError(super::error::ValueError::new(
                                "array metadata unavailable",
                            )));
                        }
                    }
                    _ => {}
                }
            }
        }

        Ok((rows, more_data))
    }

    fn fetch_records(&self, trans_handle: i32) -> Result<VecDeque<Vec<CellValue>>, Error> {
        let mut rows = VecDeque::new();
        loop {
            let (segment, more_data) = self.fetch_segment(trans_handle)?;
            rows.extend(segment);
            if !more_data {
                return Ok(rows);
            }
        }
    }

    fn __query(&mut self) -> Result<QueryResult, Error> {
        let affected_rows = self.conn._execute_statement(
            self.trans_handle,
            self.stmt_handle,
            self.stmt_type,
            self.params.as_slice(),
        )?;
        let mut rows: VecDeque<Vec<CellValue>> = VecDeque::new();
        if self.stmt_type == ISC_INFO_SQL_STMT_SELECT {
            rows = self.fetch_records(self.trans_handle)?;
            self.conn
                ._free_statement(self.stmt_handle, DSQL_CLOSE)?;
        } else if self.autocommit {
            // commit automatically
            self.conn.commit()?;
        }

        Ok(QueryResult::new(rows, affected_rows))
    }

    pub fn query_with_param_slice(&mut self, param_slice: &[&Param]) -> Result<QueryResult, Error> {
        self.params.clear();
        for p in param_slice {
            self.params.push(p.to_value_blr_isnull());
        }
        self.__query()
    }

    pub fn query<P: Params>(&mut self, params: P) -> Result<QueryResult, Error> {
        params.__bind_in(self)?;
        self.__query()
    }

    pub fn query_map<T, P, F>(&mut self, params: P, f: F) -> Result<MappedRows<F>, Error>
    where
        P: Params,
        F: FnMut(&Row) -> Result<T, Error>,
    {
        self.query(params).map(|rows| rows.mapped(f))
    }

    pub fn execute<P: Params>(&mut self, params: P) -> Result<(), Error> {
        self.query(params)?;
        Ok(())
    }

    pub fn execute_with_result<P: Params>(&mut self, params: P) -> Result<QueryResult, Error> {
        self.query(params)
    }

    pub fn query_one<P: Params>(&mut self, params: P) -> Result<Row, Error> {
        self.query(params)?.into_one()
    }

    pub fn query_optional<P: Params>(&mut self, params: P) -> Result<Option<Row>, Error> {
        self.query(params)?.into_optional()
    }

    pub fn query_stream<P: Params>(
        &mut self,
        params: P,
    ) -> Result<StreamedRows<'_, '_>, Error> {
        if self.stmt_type != ISC_INFO_SQL_STMT_SELECT {
            return Err(Error::ValueError(super::error::ValueError::new(
                "query_stream requires a SELECT statement",
            )));
        }
        params.__bind_in(self)?;
        self.conn._execute_statement(
            self.trans_handle,
            self.stmt_handle,
            self.stmt_type,
            self.params.as_slice(),
        )?;
        Ok(StreamedRows::new(self))
    }

    pub fn column_count(&self) -> usize {
        self.xsqlda.len()
    }

    pub fn column_names(&self) -> Vec<&str> {
        self.xsqlda.iter().map(|x| x.aliasname.as_str()).collect()
    }

    pub fn column_metadata(
        &self,
        col: usize,
    ) -> Option<(
        u32,  // sqltype
        i32,  // sqlscale
        i32,  // sqlsubtype
        i32,  // sqllen
        bool, // null_ok
        &str, // fieldname
        &str, // relname
        &str, // ownname
    )> {
        if col < self.xsqlda.len() {
            let x = &self.xsqlda[col];
            let meta_data = (
                x.sqltype,
                x.sqlscale,
                x.sqlsubtype,
                x.sqllen,
                x.null_ok,
                x.fieldname.as_str(),
                x.relname.as_str(),
                x.ownname.as_str(),
            );
            Some(meta_data)
        } else {
            None
        }
    }

    fn calc_blr(&self) -> Vec<u8> {
        calc_blr(&self.xsqlda)
    }
}

pub struct StreamedRows<'stmt, 'conn> {
    statement: &'stmt Statement<'conn>,
    rows: VecDeque<Row>,
    more_data: bool,
    closed: bool,
    failed: bool,
}

impl<'stmt, 'conn> StreamedRows<'stmt, 'conn> {
    fn new(statement: &'stmt Statement<'conn>) -> Self {
        StreamedRows {
            statement,
            rows: VecDeque::new(),
            more_data: true,
            closed: false,
            failed: false,
        }
    }

    fn close(&mut self) {
        if !self.closed {
            self.closed = true;
            let _ = self
                .statement
                .conn
                ._free_statement(self.statement.stmt_handle, DSQL_CLOSE);
        }
    }
}

impl Iterator for StreamedRows<'_, '_> {
    type Item = Result<Row, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(row) = self.rows.pop_front() {
            return Some(Ok(row));
        }
        if self.failed || !self.more_data {
            self.close();
            return None;
        }

        match self
            .statement
            .fetch_segment(self.statement.trans_handle)
        {
            Ok((rows, more_data)) => {
                self.more_data = more_data;
                self.rows.extend(rows.into_iter().map(Row::new));
                if !more_data {
                    self.close();
                }
                self.rows.pop_front().map(Ok)
            }
            Err(error) => {
                self.failed = true;
                self.close();
                Some(Err(error))
            }
        }
    }
}

impl Drop for StreamedRows<'_, '_> {
    fn drop(&mut self) {
        self.close();
    }
}

pub(crate) fn calc_blr(xsqlda: &[XSQLVar]) -> Vec<u8> {
    let ln = xsqlda.len() * 2;
    let mut blr: Vec<u8> = vec![5, 2, 4, 0, (ln & 255) as u8, (ln >> 8) as u8];

    for x in xsqlda {
        let map = hashmap! {
            SQL_TYPE_VARYING => vec![37, (x.sqllen & 255) as u8, (x.sqllen >> 8) as u8],
            SQL_TYPE_TEXT => vec![14, (x.sqllen & 255) as u8, (x.sqllen >> 8) as u8],
            SQL_TYPE_LONG => vec![8, x.sqlscale as u8],
            SQL_TYPE_SHORT => vec![7, x.sqlscale as u8],
            SQL_TYPE_INT64 => vec![16, x.sqlscale as u8],
            SQL_TYPE_INT128 => vec![26, x.sqlscale as u8],
            SQL_TYPE_QUAD => vec![9, x.sqlscale as u8],
            SQL_TYPE_DEC_FIXED => vec![26, x.sqlscale as u8],
            SQL_TYPE_DOUBLE => vec![27],
            SQL_TYPE_FLOAT => vec![10],
            SQL_TYPE_D_FLOAT => vec![11],
            SQL_TYPE_DATE => vec![12],
            SQL_TYPE_TIME => vec![13],
            SQL_TYPE_TIMESTAMP => vec![35],
            SQL_TYPE_BLOB => vec![9, 0],
            SQL_TYPE_ARRAY => vec![9, 0],
            SQL_TYPE_BOOLEAN => vec![23],
            SQL_TYPE_DEC64 => vec![24],
            SQL_TYPE_DEC128 => vec![25],
            SQL_TYPE_TIME_TZ => vec![28],
            SQL_TYPE_TIMESTAMP_TZ => vec![29],
            SQL_TYPE_NULL => vec![14, 0, 0],
        };
        blr.extend(&map[&x.sqltype]);
        blr.extend(vec![7, 0]);
    }
    blr.extend(vec![255, 76]);

    blr
}

impl Drop for Statement<'_> {
    fn drop(&mut self) {
        let _ = self.conn._free_statement(self.stmt_handle, DSQL_DROP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_blr_with_null() {
        let xsqlda = vec![
            XSQLVar {
                sqltype: SQL_TYPE_NULL,
                sqlscale: 0,
                sqlsubtype: 0,
                sqllen: 0,
                null_ok: true,
                fieldname: "NULL".to_string(),
                relname: "".to_string(),
                ownname: "".to_string(),
                aliasname: "NULL".to_string(),
                array_meta: None,
            },
            XSQLVar {
                sqltype: SQL_TYPE_LONG,
                sqlscale: 0,
                sqlsubtype: 0,
                sqllen: 4,
                null_ok: false,
                fieldname: "A".to_string(),
                relname: "".to_string(),
                ownname: "".to_string(),
                aliasname: "A".to_string(),
                array_meta: None,
            },
        ];
        let blr = calc_blr(&xsqlda);

        // Header: [5, 2, 4, 0, 4, 0]
        // NULL: [14, 0, 0, 7, 0]
        // LONG: [8, 0, 7, 0]
        // End: [255, 76]
        assert_eq!(
            blr,
            vec![5, 2, 4, 0, 4, 0, 14, 0, 0, 7, 0, 8, 0, 7, 0, 255, 76]
        );
    }
}
