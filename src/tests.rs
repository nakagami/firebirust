// MIT License
//
// Copyright (c) 2020 Hajime Nakagami<nakagami@gmail.com>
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
use super::*;
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::env;
use urlencoding;

#[derive(PartialEq, Debug)]
struct Foo {
    a: i32,
    b: String,
    c: String,
    d: Decimal,
    e: NaiveDate,
    f: NaiveDateTime,
    g: NaiveTime,
    h: Option<Vec<u8>>,
    i: f64,
    j: f32,
}

#[test]
fn test_connnect() {
    let user = match env::var("ISC_USER") {
        Ok(val) => val,
        Err(_) => "sysdba".to_string(),
    };
    let password = match env::var("ISC_PASSWORD") {
        Ok(val) => val,
        Err(_) => "masterkey".to_string(),
    };

    let mut conn;
    let conn_string = format!(
        "firebird://{}:{}@localhost{}/rust-firebird-test.fdb",
        &user,
        urlencoding::encode(&password),
        env::temp_dir().display(),
    );

    match Connection::create_database_url(&conn_string) {
        Ok(c) => {
            conn = c;
        }
        Err(err) => {
            println!("{:#?}", err);
            panic!("Can't connect");
        }
    }

    conn.execute_batch(
        r#"
        CREATE TABLE foo (
            a INTEGER NOT NULL,
            b VARCHAR(30) NOT NULL UNIQUE,
            c CHAR(1024),
            d DECIMAL(16,3) DEFAULT -0.123,
            e DATE DEFAULT '1967-08-11',
            f TIMESTAMP DEFAULT '1967-08-11 23:45:01',
            g TIME DEFAULT '23:45:01',
            h BLOB SUB_TYPE 1,
            i DOUBLE PRECISION DEFAULT 0.0,
            j FLOAT DEFAULT 0.0,
            PRIMARY KEY (a),
            CONSTRAINT CHECK_A CHECK (a <> 0)
        )
    "#,
    )
    .unwrap();

    // param!("b") eq "b"
    conn.execute(
        "insert into foo(a, b, c, h) values (?, ?, ?, ?)",
        (1, "a", param!("b"), "This is a pen"),
    )
    .unwrap();

    conn.execute(
        "insert into foo(a, b, c, e, g, i, j) values (?, ?, ?, '1999-01-25', '00:00:01', 0.1, 0.1)",
        params![2, "A", "B"],
    )
    .unwrap();
    conn.execute("insert into foo(a, b, c, e, g, i, j) values (3, 'X', 'Y', '2001-07-05', '00:01:02', 0.2, 0.2)", ()).unwrap();

    {
        let expects: [Foo; 3] = [
            Foo {
                a: 1,
                b: "a".to_string(),
                c: "b".to_string(),
                d: dec!(-0.123),
                e: NaiveDate::from_ymd_opt(1967, 8, 11).unwrap(),
                f: NaiveDate::from_ymd_opt(1967, 8, 11)
                    .unwrap()
                    .and_hms_opt(23, 45, 1)
                    .unwrap(),
                g: NaiveTime::from_hms_opt(23, 45, 1).unwrap(),
                h: Some("This is a pen".to_string().into_bytes()),
                i: 0.0,
                j: 0.0,
            },
            Foo {
                a: 2,
                b: "A".to_string(),
                c: "B".to_string(),
                d: dec!(-0.123),
                e: NaiveDate::from_ymd_opt(1999, 1, 25).unwrap(),
                f: NaiveDate::from_ymd_opt(1967, 8, 11)
                    .unwrap()
                    .and_hms_opt(23, 45, 1)
                    .unwrap(),
                g: NaiveTime::from_hms_opt(0, 0, 1).unwrap(),
                h: None,
                i: 0.1,
                j: 0.1,
            },
            Foo {
                a: 3,
                b: "X".to_string(),
                c: "Y".to_string(),
                d: dec!(-0.123),
                e: NaiveDate::from_ymd_opt(2001, 7, 5).unwrap(),
                f: NaiveDate::from_ymd_opt(1967, 8, 11)
                    .unwrap()
                    .and_hms_opt(23, 45, 1)
                    .unwrap(),
                g: NaiveTime::from_hms_opt(0, 1, 2).unwrap(),
                h: None,
                i: 0.2,
                j: 0.2,
            },
        ];

        let mut stmt = conn.prepare("select * from foo").unwrap();

        assert_eq!(stmt.column_count(), 10);
        assert_eq!(
            stmt.column_names(),
            vec!["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"]
        );
        assert_eq!(
            stmt.column_metadata(0),
            (Some((SQL_TYPE_LONG, 0, 0, 4, false, "A", "FOO", "SYSDBA")))
        );
        assert_eq!(
            stmt.column_metadata(1),
            (Some((SQL_TYPE_VARYING, 0, 4, 120, false, "B", "FOO", "SYSDBA")))
        );

        for (i, row) in stmt.query(()).unwrap().enumerate() {
            let foo = Foo {
                a: row.get(0).unwrap(),
                b: row.get(1).unwrap(),
                c: row.get(2).unwrap(),
                d: row.get(3).unwrap(),
                e: row.get(4).unwrap(),
                f: row.get(5).unwrap(),
                g: row.get(6).unwrap(),
                h: row.get(7).unwrap(),
                i: row.get(8).unwrap(),
                j: row.get(9).unwrap(),
            };
            assert_eq!(foo, expects[i]);
        }

        let foo_iter = stmt
            .query_map((), |row| {
                Ok(Foo {
                    a: row.get(0).unwrap(),
                    b: row.get(1).unwrap(),
                    c: row.get(2).unwrap(),
                    d: row.get(3).unwrap(),
                    e: row.get(4).unwrap(),
                    f: row.get(5).unwrap(),
                    g: row.get(6).unwrap(),
                    h: row.get(7).unwrap(),
                    i: row.get(8).unwrap(),
                    j: row.get(9).unwrap(),
                })
            })
            .unwrap();
        for (i, foo) in foo_iter.enumerate() {
            assert_eq!(foo.unwrap(), expects[i]);
        }
    }

    {
        let expects: [Foo; 1] = [Foo {
            a: 2,
            b: "A".to_string(),
            c: "B".to_string(),
            d: dec!(-0.123),
            e: NaiveDate::from_ymd_opt(1999, 1, 25).unwrap(),
            f: NaiveDate::from_ymd_opt(1967, 8, 11)
                .unwrap()
                .and_hms_opt(23, 45, 1)
                .unwrap(),
            g: NaiveTime::from_hms_opt(0, 0, 1).unwrap(),
            h: None,
            i: 0.1,
            j: 0.1,
        }];

        let mut stmt = conn.prepare("select * from foo where a=?").unwrap();
        for (i, row) in stmt.query((2,)).unwrap().enumerate() {
            let foo = Foo {
                a: row.get(0).unwrap(),
                b: row.get(1).unwrap(),
                c: row.get(2).unwrap(),
                d: row.get(3).unwrap(),
                e: row.get(4).unwrap(),
                f: row.get(5).unwrap(),
                g: row.get(6).unwrap(),
                h: row.get(7).unwrap(),
                i: row.get(8).unwrap(),
                j: row.get(9).unwrap(),
            };
            assert_eq!(foo, expects[i]);
        }

        let foo_iter = stmt
            .query_map((2,), |row| {
                Ok(Foo {
                    a: row.get(0).unwrap(),
                    b: row.get(1).unwrap(),
                    c: row.get(2).unwrap(),
                    d: row.get(3).unwrap(),
                    e: row.get(4).unwrap(),
                    f: row.get(5).unwrap(),
                    g: row.get(6).unwrap(),
                    h: row.get(7).unwrap(),
                    i: row.get(8).unwrap(),
                    j: row.get(9).unwrap(),
                })
            })
            .unwrap();
        for (i, foo) in foo_iter.enumerate() {
            assert_eq!(foo.unwrap(), expects[i]);
        }
    }

    // select many columns
    conn.execute_batch(
        r#"
        CREATE TABLE FPI_MOVTO_MOVIMIENTOS(
            RFCEMPRESA varchar(20) NOT NULL,
            NOSUCURSAL integer NOT NULL,
            TIPO integer NOT NULL,
            SERIE varchar(5) NOT NULL,
            NODOCTO integer NOT NULL,
            LINEA integer NOT NULL,
            CODART varchar(20),
            NOMART varchar(80),
            CLAVEPRODSERV varchar(10),
            UNIDADCLAVE varchar(10),
            UNIDADNOMBRE varchar(80),
            CANT1 double precision,
            CATN2 double precision,
            PUNIT double precision,
            MONTO double precision,
            IMPTO1 double precision,
            IMPTO2 double precision,
            PIMPTO1 double precision,
            PIMPTO2 double precision,
            TIMPTO1 varchar(10),
            TIMPTO2 varchar(10),
            TFIMPTO1 varchar(10),
            TFIMPTO2 varchar(10),
            PDESCTO double precision,
            IDESCTO double precision,
            CONSTRAINT PXFPI_MOVTO_MOVIMIENTOS PRIMARY KEY (RFCEMPRESA,NOSUCURSAL,TIPO,SERIE,NODOCTO,LINEA)
        )"#,
    )
    .unwrap();

    conn.execute_batch(
        r#"
       INSERT INTO FPI_MOVTO_MOVIMIENTOS (
           RFCEMPRESA,
           NOSUCURSAL,
           TIPO,
           SERIE,
           NODOCTO,
           LINEA,
           CODART,
           NOMART,
           CLAVEPRODSERV,
           UNIDADCLAVE,
           UNIDADNOMBRE,
           CANT1,
           CATN2,
           PUNIT,
           MONTO,
           IMPTO1,
           IMPTO2,
           PIMPTO1,
           PIMPTO2,
           TIMPTO1,
           TIMPTO2,
           TFIMPTO1,
           TFIMPTO2,
           PDESCTO,
           IDESCTO) VALUES (
           'p2',
           '0',
           '700',
           'X',
           '1',
           '1',
           'ART-001',
           'PRUEBA DE ARTICULO',
           '01010101',
           'ACT',
           'Actividad',
           '10.000000',
           '0.000000',
           '2.500000',
           '25.000000',
           '4.000000',
           '0.000000',
           '16.000000',
           '0.000000',
           '002',
           '',
           'Tasa',
           '',
           '0.000000',
           '0.000000')"#,
    )
    .unwrap();
    let mut stmt = conn.prepare("select * from FPI_MOVTO_MOVIMIENTOS").unwrap();
    assert_eq!(stmt.query(()).unwrap().count(), 1);

    // Transaction
    let mut conn = Connection::connect_url(&conn_string).unwrap();
    let expects: [Foo; 1] = [Foo {
        a: 2,
        b: "A".to_string(),
        c: "B".to_string(),
        d: dec!(-0.123),
        e: NaiveDate::from_ymd_opt(1999, 1, 25).unwrap(),
        f: NaiveDate::from_ymd_opt(1967, 8, 11)
            .unwrap()
            .and_hms_opt(23, 45, 1)
            .unwrap(),
        g: NaiveTime::from_hms_opt(0, 0, 1).unwrap(),
        h: None,
        i: 0.1,
        j: 0.1,
    }];

    let mut trans = conn.transaction().unwrap();
    trans
        .execute("delete from foo where a in (1, 3)", ())
        .unwrap();

    let mut stmt = trans.prepare("select * from foo").unwrap();
    let foo_iter = stmt
        .query_map((), |row| {
            Ok(Foo {
                a: row.get(0).unwrap(),
                b: row.get(1).unwrap(),
                c: row.get(2).unwrap(),
                d: row.get(3).unwrap(),
                e: row.get(4).unwrap(),
                f: row.get(5).unwrap(),
                g: row.get(6).unwrap(),
                h: row.get(7).unwrap(),
                i: row.get(8).unwrap(),
                j: row.get(9).unwrap(),
            })
        })
        .unwrap();
    for (i, foo) in foo_iter.enumerate() {
        assert_eq!(foo.unwrap(), expects[i]);
    }

    drop(stmt);
    trans.rollback().unwrap();
    assert!(trans.commit().is_err());
    drop(trans);

    {
        let mut trans = conn.transaction().unwrap();
        trans
            .execute(
                "insert into foo(a, b) values (?, ?)",
                (4, "rolled-back-execute"),
            )
            .unwrap();
        {
            let mut stmt = trans
                .prepare("insert into foo(a, b) values (?, ?)")
                .unwrap();
            stmt.execute((5, "rolled-back-prepare")).unwrap();
        }
        trans
            .execute_batch(
                "insert into foo(a, b) values (6, 'rolled-back-execute-batch')",
            )
            .unwrap();
        trans.rollback().unwrap();
        assert!(trans.execute("insert into foo(a, b) values (8, 'inactive')", ()).is_err());
    }

    let mut stmt = conn
        .prepare("select count(*) from foo where a in (4, 5, 6)")
        .unwrap();
    let count: i64 = stmt.query(()).unwrap().next().unwrap().get(0).unwrap();
    assert_eq!(count, 0);

    drop(stmt);
    conn.commit().unwrap();
    {
        let mut trans = conn.transaction().unwrap();
        trans
            .execute("insert into foo(a, b) values (?, ?)", (7, "committed"))
            .unwrap();
        trans.commit().unwrap();
        assert!(trans.rollback().is_err());
    }

    drop(conn);
    let mut conn = Connection::connect_url(&conn_string).unwrap();
    let mut stmt = conn
        .prepare("select count(*) from foo where a = 7")
        .unwrap();
    let count: i64 = stmt.query(()).unwrap().next().unwrap().get(0).unwrap();
    assert_eq!(count, 1);

    drop(stmt);
    let mut stmt = conn
        .prepare("select cast(? as integer) from rdb$database")
        .unwrap();
    for expected in [41, 42] {
        let param = Param::from(expected);
        let value: i32 = stmt
            .query_with_param_slice(&[&param])
            .unwrap()
            .next()
            .unwrap()
            .get(0)
            .unwrap();
        assert_eq!(value, expected);
    }

    drop(stmt);
    let result = conn
        .execute_with_result(
            "insert into foo(a, b) values (?, ?)",
            (10, "affected-row"),
        )
        .unwrap();
    assert_eq!(result.rows_affected(), 1);

    let mut stmt = conn.prepare("select b from foo where a = ?").unwrap();
    let row = stmt.query_one((10,)).unwrap();
    assert_eq!(row.get::<String>(0).unwrap(), "affected-row");
    assert!(stmt.query_optional((99,)).unwrap().is_none());
    assert!(stmt.query_optional((10,)).unwrap().is_some());

    drop(stmt);
    let mut stmt = conn
        .prepare("select a from foo where a >= 2 order by a")
        .unwrap();
    assert!(stmt.query_one(()).is_err());
    let first = stmt.query_stream(()).unwrap().next().unwrap().unwrap();
    assert!(first.get::<i32>(0).is_ok());

    let ids: Vec<i32> = stmt
        .query_stream(())
        .unwrap()
        .map(|row| row.unwrap().get(0).unwrap())
        .collect();
    assert_eq!(ids, vec![2, 3, 7, 10]);
}

// test_issue264 verifies that when a server-side error occurs after at least
// one row has been returned, the actual Firebird error message is propagated
// to the caller instead of the opaque "opFetchResponse:Internal Error".
#[test]
fn test_issue264() {
    let user = match env::var("ISC_USER") {
        Ok(val) => val,
        Err(_) => "sysdba".to_string(),
    };
    let password = match env::var("ISC_PASSWORD") {
        Ok(val) => val,
        Err(_) => "masterkey".to_string(),
    };

    let conn_string = format!(
        "firebird://{}:{}@localhost{}/rust-firebird-test-issue264.fdb",
        &user,
        urlencoding::encode(&password),
        env::temp_dir().display(),
    );

    let mut conn = match Connection::create_database_url(&conn_string) {
        Ok(c) => c,
        Err(err) => {
            println!("{:#?}", err);
            panic!("Can't connect");
        }
    };

    conn.execute_batch("CREATE EXCEPTION EX_ISSUE264 'issue264 error message'")
        .unwrap();

    // Selectable procedure: returns one row successfully, then raises an exception.
    // Firebird sends op_response (the exception) directly after the row data without
    // a separate count=0 op_fetch_response trailer.
    conn.execute_batch(
        r#"
        CREATE PROCEDURE PROC_ISSUE264
        RETURNS (N INTEGER)
        AS
        BEGIN
          N = 1;
          SUSPEND;
          EXCEPTION EX_ISSUE264 'issue264 error message';
        END"#,
    )
    .unwrap();

    let mut stmt = conn.prepare("SELECT * FROM PROC_ISSUE264").unwrap();
    // The error surfaces during fetch_records(), so query() itself returns Err.
    let result = stmt.query(());

    assert!(
        result.is_err(),
        "expected an error after server exception, but query() succeeded"
    );
    let error = result.err().unwrap();
    let err_msg = format!("{}", error);
    assert!(
        !err_msg.contains("opFetchResponse:Internal Error"),
        "error should not be the generic fallback: {}",
        err_msg
    );
    assert!(
        err_msg.contains("issue264 error message"),
        "error should contain the Firebird exception message: {}",
        err_msg
    );
    match error {
        Error::FirebirdError(error) => {
            assert!(!error.gds_codes.is_empty());
        }
        _ => panic!("expected a Firebird error"),
    }
}

#[test]
fn test_select_untyped_null() {
    let user = match env::var("ISC_USER") {
        Ok(val) => val,
        Err(_) => "sysdba".to_string(),
    };
    let password = match env::var("ISC_PASSWORD") {
        Ok(val) => val,
        Err(_) => "masterkey".to_string(),
    };

    let conn_string = format!(
        "firebird://{}:{}@localhost{}/rust-firebird-test-null.fdb",
        &user,
        urlencoding::encode(&password),
        env::temp_dir().display(),
    );

    let mut conn = match Connection::create_database_url(&conn_string) {
        Ok(c) => c,
        Err(err) => {
            println!("{:#?}", err);
            panic!("Can't connect");
        }
    };

    let mut stmt = conn.prepare("SELECT NULL, 42 FROM RDB$DATABASE").unwrap();
    let mut rows = stmt.query(()).unwrap();
    let row = rows.next().unwrap();
    let null_val: Option<i32> = row.get(0).unwrap();
    let num_val: i32 = row.get(1).unwrap();
    assert_eq!(null_val, None);
    assert_eq!(num_val, 42);
}

#[test]
fn test_numeric_scaled_live() {
    let user = match env::var("ISC_USER") {
        Ok(val) => val,
        Err(_) => "sysdba".to_string(),
    };
    let password = match env::var("ISC_PASSWORD") {
        Ok(val) => val,
        Err(_) => "masterkey".to_string(),
    };

    let conn_string = format!(
        "firebird://{}:{}@localhost{}/rust-firebird-test-scaled.fdb",
        &user,
        urlencoding::encode(&password),
        env::temp_dir().display(),
    );

    let mut conn = match Connection::create_database_url(&conn_string) {
        Ok(c) => c,
        Err(err) => {
            println!("{:#?}", err);
            panic!("Can't connect");
        }
    };

    conn.execute_batch(
        r#"
        CREATE TABLE test_scaled (
            s NUMERIC(4, 2),
            l NUMERIC(9, 3),
            b NUMERIC(18, 4)
        )
    "#,
    )
    .unwrap();

    conn.execute(
        "INSERT INTO test_scaled (s, l, b) VALUES (12.34, 123456.789, 12345678901234.5678)",
        (),
    )
    .unwrap();

    let mut stmt = conn.prepare("SELECT s, l, b FROM test_scaled").unwrap();
    let mut rows = stmt.query(()).unwrap();
    let row = rows.next().unwrap();
    let s: Decimal = row.get(0).unwrap();
    let l: Decimal = row.get(1).unwrap();
    let b: Decimal = row.get(2).unwrap();
    assert_eq!(s, dec!(12.34));
    assert_eq!(l, dec!(123456.789));
    assert_eq!(b, dec!(12345678901234.5678));
}

#[test]
fn test_array_select() {
    let user = match env::var("ISC_USER") {
        Ok(val) => val,
        Err(_) => "sysdba".to_string(),
    };
    let password = match env::var("ISC_PASSWORD") {
        Ok(val) => val,
        Err(_) => "masterkey".to_string(),
    };

    let conn_string = format!(
        "firebird://{}:{}@localhost{}/rust-firebird-test-array.fdb",
        &user,
        urlencoding::encode(&password),
        env::temp_dir().display(),
    );

    let mut conn = match Connection::create_database_url(&conn_string) {
        Ok(c) => c,
        Err(err) => {
            println!("{:#?}", err);
            panic!("Can't connect");
        }
    };

    conn.execute_batch(
        r#"
        CREATE TABLE test_arr (
            id INTEGER NOT NULL PRIMARY KEY,
            arr_int INTEGER [1:3],
            arr_str VARCHAR(10) [1:2],
            arr_dbl DOUBLE PRECISION [1:2],
            arr_2d INTEGER [1:2, 1:3]
        )
    "#,
    )
    .unwrap();

    let meta_int = conn.resolve_array_meta("TEST_ARR", "ARR_INT").unwrap().unwrap();
    let meta_str = conn.resolve_array_meta("TEST_ARR", "ARR_STR").unwrap().unwrap();
    let meta_dbl = conn.resolve_array_meta("TEST_ARR", "ARR_DBL").unwrap().unwrap();
    let meta_2d = conn.resolve_array_meta("TEST_ARR", "ARR_2D").unwrap().unwrap();

    let mut data_int = Vec::new();
    for v in [10i32, 20, 30] {
        data_int.extend_from_slice(&v.to_be_bytes());
    }
    let oid_int = conn.put_array_slice(&meta_int, &data_int, 3).unwrap();

    let mut data_str = Vec::new();
    for s in ["hello", "world"] {
        data_str.extend_from_slice(&(s.len() as u32).to_be_bytes());
        data_str.extend_from_slice(s.as_bytes());
        let pad = (4 - (s.len() % 4)) % 4;
        data_str.extend(std::iter::repeat(0).take(pad));
    }
    let oid_str = conn.put_array_slice(&meta_str, &data_str, 2).unwrap();

    let mut data_dbl = Vec::new();
    for v in [1.25f64, 3.5f64] {
        data_dbl.extend_from_slice(&v.to_be_bytes());
    }
    let oid_dbl = conn.put_array_slice(&meta_dbl, &data_dbl, 2).unwrap();

    let mut data_2d = Vec::new();
    for v in [1i32, 2, 3, 4, 5, 6] {
        data_2d.extend_from_slice(&v.to_be_bytes());
    }
    let oid_2d = conn.put_array_slice(&meta_2d, &data_2d, 6).unwrap();

    let oid_int_arr: [u8; 8] = oid_int.as_slice().try_into().unwrap();
    let oid_str_arr: [u8; 8] = oid_str.as_slice().try_into().unwrap();
    let oid_dbl_arr: [u8; 8] = oid_dbl.as_slice().try_into().unwrap();
    let oid_2d_arr: [u8; 8] = oid_2d.as_slice().try_into().unwrap();

    conn.execute(
        "INSERT INTO test_arr (id, arr_int, arr_str, arr_dbl, arr_2d) VALUES (1, ?, ?, ?, ?)",
        (
            Param::Quad(oid_int_arr),
            Param::Quad(oid_str_arr),
            Param::Quad(oid_dbl_arr),
            Param::Quad(oid_2d_arr),
        ),
    )
    .unwrap();

    conn.execute(
        "INSERT INTO test_arr (id, arr_int, arr_str, arr_dbl, arr_2d) VALUES (2, NULL, NULL, NULL, NULL)",
        (),
    )
    .unwrap();

    let mut stmt = conn
        .prepare("SELECT id, arr_int, arr_str, arr_dbl, arr_2d FROM test_arr ORDER BY id")
        .unwrap();
    let mut rows = stmt.query(()).unwrap();

    // Row 1
    let row1 = rows.next().unwrap();
    let id1: i32 = row1.get(0).unwrap();
    let arr_int: Vec<i32> = row1.get(1).unwrap();
    let arr_str: Vec<String> = row1.get(2).unwrap();
    let arr_dbl: Vec<f64> = row1.get(3).unwrap();
    let arr_2d: CellValue = row1.get(4).unwrap();

    assert_eq!(id1, 1);
    assert_eq!(arr_int, vec![10, 20, 30]);
    assert_eq!(arr_str, vec!["hello".to_string(), "world".to_string()]);
    assert_eq!(arr_dbl, vec![1.25, 3.5]);
    assert_eq!(
        arr_2d,
        CellValue::Array(vec![
            CellValue::Array(vec![
                CellValue::Long(1),
                CellValue::Long(2),
                CellValue::Long(3)
            ]),
            CellValue::Array(vec![
                CellValue::Long(4),
                CellValue::Long(5),
                CellValue::Long(6)
            ]),
        ])
    );

    // Row 2 (NULLs)
    let row2 = rows.next().unwrap();
    let id2: i32 = row2.get(0).unwrap();
    let arr_int_null: Option<Vec<i32>> = row2.get(1).unwrap();
    let arr_str_null: Option<Vec<String>> = row2.get(2).unwrap();

    assert_eq!(id2, 2);
    assert_eq!(arr_int_null, None);
    assert_eq!(arr_str_null, None);
}

#[test]
fn test_array_char_and_quoted_ident() {
    let user = match env::var("ISC_USER") {
        Ok(val) => val,
        Err(_) => "sysdba".to_string(),
    };
    let password = match env::var("ISC_PASSWORD") {
        Ok(val) => val,
        Err(_) => "masterkey".to_string(),
    };

    let conn_string = format!(
        "firebird://{}:{}@localhost{}/rust-firebird-test-array-quoted.fdb",
        &user,
        urlencoding::encode(&password),
        env::temp_dir().display(),
    );

    let mut conn = match Connection::create_database_url(&conn_string) {
        Ok(c) => c,
        Err(err) => {
            println!("{:#?}", err);
            panic!("Can't connect");
        }
    };

    conn.execute_batch(
        r#"
        CREATE TABLE "test_case_arr" (
            id INTEGER NOT NULL PRIMARY KEY,
            "char_Col" CHAR(5) [1:2]
        )
    "#,
    )
    .unwrap();

    let meta = conn
        .resolve_array_meta("test_case_arr", "char_Col")
        .unwrap()
        .unwrap();

    let mut data_char = Vec::new();
    for s in ["abc", "xy"] {
        let mut elem = format!("{:5}", s).into_bytes();
        let pad = (4 - (elem.len() % 4)) % 4;
        elem.extend(std::iter::repeat(0).take(pad));
        data_char.extend_from_slice(&elem);
    }
    let oid = conn.put_array_slice(&meta, &data_char, 2).unwrap();
    let oid_arr: [u8; 8] = oid.as_slice().try_into().unwrap();

    conn.execute(
        r#"INSERT INTO "test_case_arr" (id, "char_Col") VALUES (1, ?)"#,
        (Param::Quad(oid_arr),),
    )
    .unwrap();

    conn.execute(
        r#"INSERT INTO "test_case_arr" (id, "char_Col") VALUES (2, ?)"#,
        (Param::Quad([0u8; 8]),),
    )
    .unwrap();

    let mut stmt = conn
        .prepare(r#"SELECT id, "char_Col" FROM "test_case_arr" ORDER BY id"#)
        .unwrap();
    let mut rows = stmt.query(()).unwrap();

    let row1 = rows.next().unwrap();
    let id1: i32 = row1.get(0).unwrap();
    let arr1: Vec<String> = row1.get(1).unwrap();
    assert_eq!(id1, 1);
    assert_eq!(arr1, vec!["abc".to_string(), "xy".to_string()]);

    let row2 = rows.next().unwrap();
    let id2: i32 = row2.get(0).unwrap();
    let arr2: Vec<String> = row2.get(1).unwrap();
    assert_eq!(id2, 2);
    assert_eq!(arr2, Vec::<String>::new());
}

