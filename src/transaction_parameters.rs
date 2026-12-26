use crate::error::{Error, ValueError};
use crate::*;

pub(crate) const DEFAULT_TRANSACTION_TPB: &[u8] = &[
    ISC_TPB_VERSION3,
    ISC_TPB_WRITE,
    ISC_TPB_WAIT,
    ISC_TPB_READ_COMMITTED,
    ISC_TPB_NO_REC_VERSION,
];

pub(crate) fn validate_tpb(tpb: &[u8]) -> Result<(), Error> {
    match tpb.first().copied() {
        Some(ISC_TPB_VERSION1 | ISC_TPB_VERSION3) => Ok(()),
        _ => Err(ValueError::new("transaction parameter buffer requires a valid version").into()),
    }
}

pub(crate) fn parse_transaction_statement(statement: &str) -> Result<Vec<u8>, Error> {
    let normalized = statement.trim().trim_end_matches(';').trim();
    let mut tokens: Vec<String> = normalized
        .split_whitespace()
        .map(|token| token.trim_matches(',').to_ascii_uppercase())
        .collect();

    match tokens.as_slice() {
        [first, second, ..] if first == "SET" && second == "TRANSACTION" => {
            tokens.drain(..2);
        }
        [first, ..] if first == "BEGIN" => {
            tokens.remove(0);
            if tokens.first().is_some_and(|token| token == "TRANSACTION") {
                tokens.remove(0);
            }
        }
        _ => {
            return Err(ValueError::new("expected a SET TRANSACTION statement").into());
        }
    }

    let mut tpb = DEFAULT_TRANSACTION_TPB.to_vec();
    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "READ" if token_at(&tokens, i + 1) == Some("ONLY") => {
                replace_option(&mut tpb, ISC_TPB_WRITE, ISC_TPB_READ);
                i += 2;
            }
            "READ" if token_at(&tokens, i + 1) == Some("WRITE") => {
                replace_option(&mut tpb, ISC_TPB_READ, ISC_TPB_WRITE);
                i += 2;
            }
            "WRITE" => {
                replace_option(&mut tpb, ISC_TPB_READ, ISC_TPB_WRITE);
                i += 1;
            }
            "WAIT" => {
                replace_option(&mut tpb, ISC_TPB_NOWAIT, ISC_TPB_WAIT);
                i += 1;
            }
            "NO" if token_at(&tokens, i + 1) == Some("WAIT") => {
                replace_option(&mut tpb, ISC_TPB_WAIT, ISC_TPB_NOWAIT);
                i += 2;
            }
            "NOWAIT" => {
                replace_option(&mut tpb, ISC_TPB_WAIT, ISC_TPB_NOWAIT);
                i += 1;
            }
            "ISOLATION" if token_at(&tokens, i + 1) == Some("LEVEL") => {
                i += 2;
                match token_at(&tokens, i) {
                    Some("SNAPSHOT") => {
                        i += 1;
                        let isolation = if token_at(&tokens, i) == Some("TABLE")
                            && token_at(&tokens, i + 1) == Some("STABILITY")
                        {
                            i += 2;
                            ISC_TPB_CONSISTENCY
                        } else {
                            ISC_TPB_CONCURRENCY
                        };
                        set_isolation(&mut tpb, isolation);
                    }
                    Some("READ") if token_at(&tokens, i + 1) == Some("COMMITTED") => {
                        i += 2;
                        set_isolation(&mut tpb, ISC_TPB_READ_COMMITTED);
                    }
                    _ => {
                        return Err(
                            ValueError::new("unsupported transaction isolation level").into()
                        );
                    }
                }
            }
            "RECORD_VERSION" => {
                replace_option(&mut tpb, ISC_TPB_NO_REC_VERSION, ISC_TPB_REC_VERSION);
                i += 1;
            }
            "NO" if token_at(&tokens, i + 1) == Some("RECORD_VERSION") => {
                replace_option(&mut tpb, ISC_TPB_REC_VERSION, ISC_TPB_NO_REC_VERSION);
                i += 2;
            }
            "NO" if token_at(&tokens, i + 1) == Some("AUTO")
                && token_at(&tokens, i + 2) == Some("UNDO") =>
            {
                add_option(&mut tpb, ISC_TPB_NO_AUTO_UNDO);
                i += 3;
            }
            "LOCK" if token_at(&tokens, i + 1) == Some("TIMEOUT") => {
                let seconds = token_at(&tokens, i + 2)
                    .ok_or_else(|| ValueError::new("LOCK TIMEOUT requires a value"))
                    .and_then(|value| {
                        value
                            .parse::<i32>()
                            .map_err(|_| ValueError::new("LOCK TIMEOUT must be an integer"))
                    })?;
                if seconds < 0 {
                    return Err(ValueError::new("LOCK TIMEOUT cannot be negative").into());
                }
                tpb.retain(|option| *option != ISC_TPB_LOCK_TIMEOUT);
                tpb.push(ISC_TPB_LOCK_TIMEOUT);
                tpb.extend_from_slice(&(seconds.to_le_bytes().len() as u8).to_le_bytes());
                tpb.extend_from_slice(&seconds.to_le_bytes());
                i += 3;
            }
            "RESERVING" => {
                parse_reservations(&mut tpb, &tokens, i + 1)?;
                break;
            }
            "AUTOCOMMIT" | "LOCK" => {
                return Err(
                    ValueError::new("unsupported transaction option in SQL statement").into(),
                );
            }
            token => {
                return Err(
                    ValueError::new(&format!("unsupported transaction option: {token}")).into(),
                );
            }
        }
    }

    fn parse_reservations(tpb: &mut Vec<u8>, tokens: &[String], mut i: usize) -> Result<(), Error> {
        while i < tokens.len() {
            let table = tokens
                .get(i)
                .ok_or_else(|| ValueError::new("RESERVING requires a table name"))?;
            i += 1;
            if token_at(tokens, i) != Some("FOR") {
                return Err(ValueError::new("expected FOR after reservation table name").into());
            }
            i += 1;

            let access = match token_at(tokens, i) {
                Some("SHARED") => ISC_TPB_SHARED,
                Some("PROTECTED") => ISC_TPB_PROTECTED,
                Some("EXCLUSIVE") => ISC_TPB_EXCLUSIVE,
                _ => {
                    return Err(ValueError::new(
                        "reservation requires SHARED, PROTECTED, or EXCLUSIVE",
                    )
                    .into());
                }
            };
            i += 1;

            let lock = match token_at(tokens, i) {
                Some("READ") => ISC_TPB_LOCK_READ,
                Some("WRITE") => ISC_TPB_LOCK_WRITE,
                _ => {
                    return Err(ValueError::new("reservation requires READ or WRITE").into());
                }
            };
            i += 1;

            let table_name = table.trim_matches('"').as_bytes();
            let table_len = u8::try_from(table_name.len())
                .map_err(|_| ValueError::new("reservation table name is too long"))?;
            tpb.push(lock);
            tpb.push(table_len);
            tpb.extend_from_slice(table_name);
            tpb.push(access);
        }
        Ok(())
    }

    Ok(tpb)
}

fn token_at<'a>(tokens: &'a [String], index: usize) -> Option<&'a str> {
    tokens.get(index).map(String::as_str)
}

fn add_option(tpb: &mut Vec<u8>, option: u8) {
    if !tpb.contains(&option) {
        tpb.push(option);
    }
}

fn replace_option(tpb: &mut Vec<u8>, old: u8, new: u8) {
    if tpb.contains(&new) {
        tpb.retain(|option| *option != old);
        return;
    }
    for option in tpb.iter_mut() {
        if *option == old {
            *option = new;
            return;
        }
    }
    tpb.push(new);
}

fn set_isolation(tpb: &mut Vec<u8>, isolation: u8) {
    tpb.retain(|option| {
        !matches!(
            *option,
            ISC_TPB_CONSISTENCY | ISC_TPB_CONCURRENCY | ISC_TPB_READ_COMMITTED
        )
    });
    if isolation != ISC_TPB_READ_COMMITTED {
        tpb.retain(|option| !matches!(*option, ISC_TPB_REC_VERSION | ISC_TPB_NO_REC_VERSION));
    }
    tpb.insert(1, isolation);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_read_only_snapshot_transaction() {
        let tpb =
            parse_transaction_statement("SET TRANSACTION READ ONLY WAIT ISOLATION LEVEL SNAPSHOT")
                .unwrap();
        assert!(tpb.contains(&ISC_TPB_READ));
        assert!(!tpb.contains(&ISC_TPB_WRITE));
        assert!(tpb.contains(&ISC_TPB_CONCURRENCY));
        assert!(tpb.contains(&ISC_TPB_WAIT));
    }

    #[test]
    fn parses_begin_read_committed_transaction() {
        let tpb = parse_transaction_statement(
            "BEGIN TRANSACTION READ WRITE NO WAIT ISOLATION LEVEL READ COMMITTED RECORD_VERSION",
        )
        .unwrap();
        assert!(tpb.contains(&ISC_TPB_WRITE));
        assert!(tpb.contains(&ISC_TPB_NOWAIT));
        assert!(tpb.contains(&ISC_TPB_READ_COMMITTED));
        assert!(tpb.contains(&ISC_TPB_REC_VERSION));
        assert!(!tpb.contains(&ISC_TPB_NO_REC_VERSION));
    }

    #[test]
    fn rejects_reservations_and_invalid_buffers() {
        let tpb =
            parse_transaction_statement("SET TRANSACTION RESERVING TEST FOR SHARED READ").unwrap();
        assert!(tpb.contains(&ISC_TPB_LOCK_READ));
        assert!(tpb.contains(&ISC_TPB_SHARED));
        assert!(validate_tpb(&[]).is_err());
    }

    #[test]
    fn parses_lock_timeout() {
        let tpb = parse_transaction_statement("SET TRANSACTION LOCK TIMEOUT 15").unwrap();
        let timeout = tpb
            .windows(6)
            .find(|window| window[0] == ISC_TPB_LOCK_TIMEOUT)
            .unwrap();
        assert_eq!(timeout[1], 4);
        assert_eq!(i32::from_le_bytes(timeout[2..6].try_into().unwrap()), 15);
    }
}
