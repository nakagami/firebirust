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

use super::error::{Error, ValueError};
use chrono;
use chrono_tz;
use rust_decimal;
use std::result::Result;

#[derive(PartialEq, Debug, Clone)]
pub enum CellValue {
    Null,
    Text(String),
    Varying(String),
    Short(i16),
    Long(i32),
    Float(f32),
    Time(chrono::NaiveTime),
    Date(chrono::NaiveDate),
    Double(f64),
    TimeStamp(chrono::NaiveDateTime),
    BlobBinary(Vec<u8>),
    BlobText(Vec<u8>),
    Int64(i64),
    Int128(i128),
    TimeStampTz(chrono::DateTime<chrono_tz::Tz>),
    TimeTz((chrono::NaiveTime, chrono_tz::Tz)),
    Decimal(rust_decimal::Decimal),
    Boolean(bool),
    Array(Vec<CellValue>),
    ArrayRaw(Vec<u8>),
}

pub trait CellValueToVal<T> {
    fn to_val(self) -> Result<T, Error>
    where
        Self: std::marker::Sized;
}

impl<T> CellValueToVal<Option<T>> for CellValue
where
    CellValue: CellValueToVal<T>,
{
    fn to_val(self) -> Result<Option<T>, Error> {
        match self {
            CellValue::Null => Ok(None),
            _ => Ok(Some(self.to_val()?)),
        }
    }
}

impl CellValueToVal<String> for CellValue {
    fn to_val(self) -> Result<String, Error> {
        match self {
            CellValue::Text(v) => Ok(v.to_string()),
            CellValue::Varying(v) => Ok(v.to_string()),
            CellValue::BlobBinary(v) => Ok(String::from_utf8_lossy(&v).to_string()),
            CellValue::BlobText(v) => Ok(String::from_utf8_lossy(&v).to_string()),
            CellValue::Time(v) => Ok(v.to_string()),
            CellValue::Date(v) => Ok(v.to_string()),
            CellValue::TimeStamp(v) => Ok(v.to_string()),
            CellValue::TimeTz((time, timezone)) => Ok(format!("{time} {timezone}")),
            CellValue::TimeStampTz(v) => Ok(v.to_rfc3339()),
            CellValue::Decimal(v) => Ok(v.to_string()),
            CellValue::Int128(v) => Ok(v.to_string()),
            _ => Err(Error::ValueError(ValueError::new("Can't convert string"))),
        }
    }
}

impl CellValueToVal<i64> for CellValue {
    fn to_val(self) -> Result<i64, Error> {
        match self {
            CellValue::Short(v) => Ok(v.into()),
            CellValue::Long(v) => Ok(v.into()),
            CellValue::Int64(v) => Ok(v.into()),
            _ => Err(Error::ValueError(ValueError::new("Can't convert int"))),
        }
    }
}

impl CellValueToVal<i32> for CellValue {
    fn to_val(self) -> Result<i32, Error> {
        let value = CellValueToVal::<i64>::to_val(self)?;
        i32::try_from(value)
            .map_err(|_| Error::ValueError(ValueError::new("Integer is out of range for i32")))
    }
}

impl CellValueToVal<i16> for CellValue {
    fn to_val(self) -> Result<i16, Error> {
        let value = CellValueToVal::<i64>::to_val(self)?;
        i16::try_from(value)
            .map_err(|_| Error::ValueError(ValueError::new("Integer is out of range for i16")))
    }
}

impl CellValueToVal<f64> for CellValue {
    fn to_val(self) -> Result<f64, Error> {
        match self {
            CellValue::Double(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new("Can't convert double"))),
        }
    }
}

impl CellValueToVal<f32> for CellValue {
    fn to_val(self) -> Result<f32, Error> {
        match self {
            CellValue::Float(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new("Can't convert float"))),
        }
    }
}

impl CellValueToVal<Vec<u8>> for CellValue {
    fn to_val(self) -> Result<Vec<u8>, Error> {
        match self {
            CellValue::BlobBinary(v) => Ok(v.clone()),
            CellValue::BlobText(v) => Ok(v.clone()),
            _ => Err(Error::ValueError(ValueError::new("Can't convert binary"))),
        }
    }
}

impl CellValueToVal<bool> for CellValue {
    fn to_val(self) -> Result<bool, Error> {
        match self {
            CellValue::Boolean(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new("Can't convert bool"))),
        }
    }
}

impl CellValueToVal<chrono::NaiveTime> for CellValue {
    fn to_val(self) -> Result<chrono::NaiveTime, Error> {
        match self {
            CellValue::Time(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new("Can't convert time"))),
        }
    }
}

impl CellValueToVal<chrono::NaiveDate> for CellValue {
    fn to_val(self) -> Result<chrono::NaiveDate, Error> {
        match self {
            CellValue::Date(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new("Can't convert date"))),
        }
    }
}

impl CellValueToVal<chrono::NaiveDateTime> for CellValue {
    fn to_val(self) -> Result<chrono::NaiveDateTime, Error> {
        match self {
            CellValue::TimeStamp(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new(
                "Can't convert timestamp",
            ))),
        }
    }
}

impl CellValueToVal<rust_decimal::Decimal> for CellValue {
    fn to_val(self) -> Result<rust_decimal::Decimal, Error> {
        match self {
            CellValue::Decimal(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new("Can't convert decimal"))),
        }
    }
}

impl CellValueToVal<(chrono::NaiveTime, chrono_tz::Tz)> for CellValue {
    fn to_val(self) -> Result<(chrono::NaiveTime, chrono_tz::Tz), Error> {
        match self {
            CellValue::TimeTz(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new(
                "Can't convert time with time zone",
            ))),
        }
    }
}

impl CellValueToVal<chrono::DateTime<chrono_tz::Tz>> for CellValue {
    fn to_val(self) -> Result<chrono::DateTime<chrono_tz::Tz>, Error> {
        match self {
            CellValue::TimeStampTz(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new(
                "Can't convert timestamp with time zone",
            ))),
        }
    }
}

impl CellValueToVal<CellValue> for CellValue {
    fn to_val(self) -> Result<CellValue, Error> {
        Ok(self)
    }
}

impl CellValueToVal<Vec<CellValue>> for CellValue {
    fn to_val(self) -> Result<Vec<CellValue>, Error> {
        match self {
            CellValue::Array(v) => Ok(v),
            _ => Err(Error::ValueError(ValueError::new("Can't convert array"))),
        }
    }
}

macro_rules! impl_cell_value_to_val_vec {
    ($t:ty) => {
        impl CellValueToVal<Vec<$t>> for CellValue {
            fn to_val(self) -> Result<Vec<$t>, Error> {
                match self {
                    CellValue::Array(v) => v.into_iter().map(|item| item.to_val()).collect(),
                    _ => Err(Error::ValueError(ValueError::new("Can't convert array"))),
                }
            }
        }
    };
}

impl_cell_value_to_val_vec!(i16);
impl_cell_value_to_val_vec!(i32);
impl_cell_value_to_val_vec!(i64);
impl_cell_value_to_val_vec!(f32);
impl_cell_value_to_val_vec!(f64);
impl_cell_value_to_val_vec!(String);
impl_cell_value_to_val_vec!(bool);
impl_cell_value_to_val_vec!(chrono::NaiveDate);
impl_cell_value_to_val_vec!(chrono::NaiveTime);
impl_cell_value_to_val_vec!(chrono::NaiveDateTime);
impl_cell_value_to_val_vec!(rust_decimal::Decimal);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_integer_values_at_type_boundaries() {
        assert_eq!(
            CellValueToVal::<i32>::to_val(CellValue::Int64(i32::MAX as i64)).unwrap(),
            i32::MAX
        );
        assert_eq!(
            CellValueToVal::<i32>::to_val(CellValue::Int64(i32::MIN as i64)).unwrap(),
            i32::MIN
        );
        assert_eq!(
            CellValueToVal::<i16>::to_val(CellValue::Int64(i16::MAX as i64)).unwrap(),
            i16::MAX
        );
        assert_eq!(
            CellValueToVal::<i16>::to_val(CellValue::Int64(i16::MIN as i64)).unwrap(),
            i16::MIN
        );
    }

    #[test]
    fn rejects_integer_values_outside_target_type() {
        assert!(CellValueToVal::<i32>::to_val(CellValue::Int64(i32::MAX as i64 + 1)).is_err());
        assert!(CellValueToVal::<i32>::to_val(CellValue::Int64(i32::MIN as i64 - 1)).is_err());
        assert!(CellValueToVal::<i16>::to_val(CellValue::Int64(i16::MAX as i64 + 1)).is_err());
        assert!(CellValueToVal::<i16>::to_val(CellValue::Int64(i16::MIN as i64 - 1)).is_err());
    }

    #[test]
    fn converts_temporal_and_decimal_values_to_string() {
        assert_eq!(
            CellValueToVal::<String>::to_val(CellValue::Date(
                chrono::NaiveDate::from_ymd_opt(2024, 3, 15).unwrap(),
            ))
            .unwrap(),
            "2024-03-15"
        );
        assert_eq!(
            CellValueToVal::<String>::to_val(CellValue::Decimal(rust_decimal::Decimal::new(
                12345, 3
            ),))
            .unwrap(),
            "12.345"
        );
    }
}
