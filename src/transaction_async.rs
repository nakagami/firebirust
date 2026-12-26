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

use super::ConnectionAsync;
use super::error::Error;
use super::params::Params;
use super::query_result::QueryResult;
use super::statement_async::StatementAsync;

pub struct TransactionAsync<'conn> {
    conn: &'conn mut ConnectionAsync,
    trans_handle: i32,
    active: bool,
}

impl TransactionAsync<'_> {
    pub async fn new(conn: &mut ConnectionAsync) -> Result<TransactionAsync<'_>, Error> {
        let trans_handle = conn._begin_trans().await?;
        Ok(TransactionAsync {
            conn,
            trans_handle,
            active: true,
        })
    }

    pub async fn new_with_tpb<'a>(
        conn: &'a mut ConnectionAsync,
        tpb: &[u8],
    ) -> Result<TransactionAsync<'a>, Error> {
        let trans_handle = conn.begin_transaction_with_tpb(tpb).await?;
        Ok(TransactionAsync {
            conn,
            trans_handle,
            active: true,
        })
    }

    pub async fn new_with_statement<'a>(
        conn: &'a mut ConnectionAsync,
        statement: &str,
    ) -> Result<TransactionAsync<'a>, Error> {
        let trans_handle = conn.begin_transaction_with_statement(statement).await?;
        Ok(TransactionAsync {
            conn,
            trans_handle,
            active: true,
        })
    }

    fn ensure_active(&self) -> Result<(), Error> {
        if self.active {
            Ok(())
        } else {
            Err(super::error::ValueError::new(
                "transaction is no longer active",
            )
            .into())
        }
    }

    pub async fn execute_batch(&mut self, query: &str) -> Result<(), Error> {
        self.ensure_active()?;
        self.conn._execute_batch(query, self.trans_handle).await
    }

    pub async fn execute<P: Params>(&mut self, query: &str, params: P) -> Result<(), Error> {
        self.ensure_active()?;
        self.conn
            ._execute(query, params, self.trans_handle, false)
            .await
    }

    pub async fn execute_with_result<P: Params>(
        &mut self,
        query: &str,
        params: P,
    ) -> Result<QueryResult, Error> {
        self.ensure_active()?;
        self.conn
            ._execute_with_result(query, params, self.trans_handle, false)
            .await
    }

    pub async fn commit(&mut self) -> Result<(), Error> {
        self.ensure_active()?;
        self.conn._commit_transaction(self.trans_handle).await?;
        self.active = false;
        Ok(())
    }

    pub async fn rollback(&mut self) -> Result<(), Error> {
        self.ensure_active()?;
        self.conn._rollback_transaction(self.trans_handle).await?;
        self.active = false;
        Ok(())
    }

    pub async fn prepare(&mut self, query: &str) -> Result<StatementAsync<'_>, Error> {
        self.ensure_active()?;
        self.conn
            ._prepare_with_autocommit(query, self.trans_handle, false)
            .await
    }
}

impl Drop for TransactionAsync<'_> {
    fn drop(&mut self) {
        if self.active {
            self.conn.enqueue_transaction_rollback(self.trans_handle);
        }
    }
}
