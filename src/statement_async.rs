// MIT License
//
// Copyright (c) 2021-2024 Hajime Nakagami<nakagami@gmail.com>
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
use super::ConnectionAsync;
use super::Error;
use super::cellvalue::CellValue;
use super::param::ToSqlParam;
use super::params::Params;
use super::query_result::{MappedRows, QueryResult, Row};
use super::xsqlvar::XSQLVar;
use super::*;

use std::collections::VecDeque;

const DSQL_CLOSE: i32 = 1;
const DSQL_DROP: i32 = 2;

pub struct StatementAsync<'conn> {
    conn: &'conn ConnectionAsync,
    pub(crate) trans_handle: i32,
    pub(crate) stmt_handle: i32,
    stmt_type: u32,
    pub(crate) xsqlda: Vec<XSQLVar>,
    autocommit: bool,
    params: Vec<(Vec<u8>, Vec<u8>, bool)>,
    active: bool,
}

impl StatementAsync<'_> {
    pub(super) fn new(
        conn: &ConnectionAsync,
        trans_handle: i32,
        stmt_handle: i32,
        stmt_type: u32,
        xsqlda: Vec<XSQLVar>,
        autocommit: bool,
    ) -> StatementAsync<'_> {
        StatementAsync {
            conn,
            trans_handle,
            stmt_handle,
            stmt_type,
            xsqlda,
            autocommit,
            params: Vec::new(),
            active: true,
        }
    }

    fn ensure_active(&self) -> Result<(), Error> {
        if self.active {
            Ok(())
        } else {
            Err(super::error::ValueError::new("statement is closed").into())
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

    async fn fetch_segment(&self, trans_handle: i32) -> Result<(Vec<Vec<CellValue>>, bool), Error> {
        let blr = self.calc_blr();
        let (mut rows, more_data) = self
            .conn
            ._fetch(self.stmt_handle, &blr, &self.xsqlda)
            .await?;

        for row in &mut rows {
            for (i, cell) in row.iter_mut().enumerate() {
                match cell {
                    CellValue::BlobBinary(blob_id) => {
                        let blob = self.conn._get_blob_segments(&blob_id, trans_handle).await?;
                        *cell = CellValue::BlobBinary(blob);
                    }
                    CellValue::BlobText(blob_id) => {
                        let blob = self.conn._get_blob_segments(&blob_id, trans_handle).await?;
                        *cell = CellValue::BlobText(blob);
                    }
                    CellValue::ArrayRaw(array_id) => {
                        if let Some(ref meta) = self.xsqlda[i].array_meta {
                            let arr = self
                                .conn
                                ._get_array_slice(trans_handle, array_id, meta)
                                .await?;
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

    async fn fetch_records(&self, trans_handle: i32) -> Result<VecDeque<Vec<CellValue>>, Error> {
        let mut rows = VecDeque::new();
        loop {
            let (segment, more_data) = self.fetch_segment(trans_handle).await?;
            rows.extend(segment);
            if !more_data {
                return Ok(rows);
            }
        }
    }

    pub async fn query<P: Params>(&mut self, params: P) -> Result<QueryResult, Error> {
        self.ensure_active()?;
        params.__bind_in_async(self)?;
        let affected_rows = self
            .conn
            ._execute_statement(
                self.trans_handle,
                self.stmt_handle,
                self.stmt_type,
                self.params.as_slice(),
            )
            .await?;
        let mut rows: VecDeque<Vec<CellValue>> = VecDeque::new();
        if self.stmt_type == ISC_INFO_SQL_STMT_SELECT {
            rows = self.fetch_records(self.trans_handle).await?;
            self.conn
                ._free_statement(self.stmt_handle, DSQL_CLOSE)
                .await?;
        } else if self.autocommit {
            // commit automatically
            self.conn.commit().await?;
        }

        Ok(QueryResult::new(rows, affected_rows))
    }

    pub async fn query_map<T, P, F>(&mut self, params: P, f: F) -> Result<MappedRows<F>, Error>
    where
        P: Params,
        F: FnMut(&Row) -> Result<T, Error>,
    {
        self.query(params).await.map(|rows| rows.mapped(f))
    }

    pub async fn execute<P: Params>(&mut self, params: P) -> Result<(), Error> {
        self.query(params).await?;
        Ok(())
    }

    pub async fn execute_with_result<P: Params>(
        &mut self,
        params: P,
    ) -> Result<QueryResult, Error> {
        self.query(params).await
    }

    pub async fn query_one<P: Params>(&mut self, params: P) -> Result<Row, Error> {
        self.query(params).await?.into_one()
    }

    pub async fn query_optional<P: Params>(&mut self, params: P) -> Result<Option<Row>, Error> {
        self.query(params).await?.into_optional()
    }

    pub async fn query_stream<P: Params>(
        &mut self,
        params: P,
    ) -> Result<StreamedRowsAsync<'_, '_>, Error> {
        if self.stmt_type != ISC_INFO_SQL_STMT_SELECT {
            return Err(Error::ValueError(super::error::ValueError::new(
                "query_stream requires a SELECT statement",
            )));
        }
        params.__bind_in_async(self)?;
        self.conn
            ._execute_statement(
                self.trans_handle,
                self.stmt_handle,
                self.stmt_type,
                self.params.as_slice(),
            )
            .await?;
        Ok(StreamedRowsAsync::new(self))
    }

    pub async fn close(mut self) -> Result<(), Error> {
        self.ensure_active()?;
        self.conn
            ._free_statement(self.stmt_handle, DSQL_DROP)
            .await?;
        self.active = false;
        Ok(())
    }

    /// Close this statement and commit its explicit transaction.
    pub async fn close_and_commit_transaction(mut self, trans_handle: i32) -> Result<(), Error> {
        self.ensure_active()?;
        let close_result = self.conn._free_statement(self.stmt_handle, DSQL_DROP).await;
        self.active = false;
        match close_result {
            Ok(()) => self.conn._commit_transaction(trans_handle).await,
            Err(close_error) => match self.conn._rollback_transaction(trans_handle).await {
                Ok(()) => Err(close_error),
                Err(rollback_error) => Err(rollback_error),
            },
        }
    }

    /// Close this statement and roll back its explicit transaction.
    pub async fn close_and_rollback_transaction(mut self, trans_handle: i32) -> Result<(), Error> {
        self.ensure_active()?;
        let close_result = self.conn._free_statement(self.stmt_handle, DSQL_DROP).await;
        self.active = false;
        let rollback_result = self.conn._rollback_transaction(trans_handle).await;
        close_result.and(rollback_result)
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
        statement::calc_blr(&self.xsqlda)
    }
}

impl Drop for StatementAsync<'_> {
    fn drop(&mut self) {
        if self.active {
            self.conn.enqueue_statement_drop(self.stmt_handle);
        }
    }
}

pub struct StreamedRowsAsync<'stmt, 'conn> {
    statement: &'stmt StatementAsync<'conn>,
    rows: VecDeque<Row>,
    more_data: bool,
    closed: bool,
    failed: bool,
}

impl<'stmt, 'conn> StreamedRowsAsync<'stmt, 'conn> {
    fn new(statement: &'stmt StatementAsync<'conn>) -> Self {
        StreamedRowsAsync {
            statement,
            rows: VecDeque::new(),
            more_data: true,
            closed: false,
            failed: false,
        }
    }

    pub async fn next(&mut self) -> Option<Result<Row, Error>> {
        loop {
            if let Some(row) = self.rows.pop_front() {
                return Some(Ok(row));
            }
            if self.failed || !self.more_data {
                if let Err(error) = self.close().await {
                    return Some(Err(error));
                }
                return None;
            }

            match self
                .statement
                .fetch_segment(self.statement.trans_handle)
                .await
            {
                Ok((rows, more_data)) => {
                    self.more_data = more_data;
                    self.rows.extend(rows.into_iter().map(Row::new));
                    if !more_data {
                        if let Err(error) = self.close().await {
                            self.failed = true;
                            return Some(Err(error));
                        }
                    }
                }
                Err(error) => {
                    self.failed = true;
                    self.statement
                        .conn
                        .enqueue_statement_close(self.statement.stmt_handle);
                    self.closed = true;
                    return Some(Err(error));
                }
            }
        }
    }

    pub async fn close(&mut self) -> Result<(), Error> {
        if self.closed {
            return Ok(());
        }
        self.closed = true;
        self.statement
            .conn
            ._free_statement(self.statement.stmt_handle, DSQL_CLOSE)
            .await
    }
}

impl Drop for StreamedRowsAsync<'_, '_> {
    fn drop(&mut self) {
        if !self.closed {
            self.statement
                .conn
                .enqueue_statement_close(self.statement.stmt_handle);
            self.closed = true;
        }
    }
}
