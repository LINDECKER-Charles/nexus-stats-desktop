//! Conversions between domain types and what `SQLite` stores: signed 64-bit integers and text.

use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::Row;
use rusqlite::types::{Assign, FromSql, FromSqlError, FromSqlResult, ToSql, Type, ValueRef};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::domain::{NexusStatus, Platform, Visibility};
use crate::error::{CoreError, CoreResult};

pub fn to_db(count: u64) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

pub fn count(row: &Row<'_>, column: &str) -> rusqlite::Result<u64> {
    let value: i64 = row.get(column)?;
    Ok(u64::try_from(value).unwrap_or(0))
}

pub fn optional_count(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<u64>> {
    let value: Option<i64> = row.get(column)?;
    Ok(value.map(|value| u64::try_from(value).unwrap_or(0)))
}

pub fn instant(row: &Row<'_>, column: &str) -> rusqlite::Result<Timestamp> {
    from_epoch(row.get(column)?, column)
}

pub fn optional_instant(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<Timestamp>> {
    let value: Option<i64> = row.get(column)?;
    value.map(|secs| from_epoch(secs, column)).transpose()
}

pub fn optional_day(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<Date>> {
    let value: Option<String> = row.get(column)?;
    value.map(|text| parse_day(&text)).transpose()
}

pub fn day(row: &Row<'_>, column: &str) -> rusqlite::Result<Date> {
    let value: String = row.get(column)?;
    parse_day(&value)
}

pub fn json<T: DeserializeOwned>(row: &Row<'_>, column: &str) -> rusqlite::Result<T> {
    let value: String = row.get(column)?;
    serde_json::from_str(&value).map_err(invalid)
}

pub fn optional_json<T: DeserializeOwned>(
    row: &Row<'_>,
    column: &str,
) -> rusqlite::Result<Option<T>> {
    let value: Option<String> = row.get(column)?;
    value
        .map(|text| serde_json::from_str(&text).map_err(invalid))
        .transpose()
}

pub fn to_json<T: Serialize>(value: &T) -> CoreResult<String> {
    serde_json::to_string(value).map_err(|error| CoreError::Internal(error.to_string()))
}

/// Stores each value of an enumeration under a name of its own.
macro_rules! stored_by_name {
    ($type:ident { $($variant:ident => $name:literal),+ $(,)? }) => {
        impl ToSql for $type {
            fn to_sql(&self, assign: Assign<'_>) -> rusqlite::Result<()> {
                let name = match self {
                    $(Self::$variant => $name),+
                };
                name.to_sql(assign)
            }
        }

        impl FromSql for $type {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
                match value.as_str()? {
                    $($name => Ok(Self::$variant),)+
                    other => Err(FromSqlError::Other(
                        format!("unknown name '{other}'").into(),
                    )),
                }
            }
        }
    };
}

stored_by_name!(NexusStatus { Banned => "banned", Deleted => "deleted", NotBanned => "notBanned" });
stored_by_name!(Platform { Youtube => "youtube", Instagram => "instagram", Tiktok => "tiktok" });
stored_by_name!(Visibility { Public => "public", Unlisted => "unlisted", Private => "private" });

fn from_epoch(secs: i64, column: &str) -> rusqlite::Result<Timestamp> {
    Timestamp::from_second(secs)
        .map_err(|_| invalid(format!("{column}: {secs} is not a valid instant")))
}

fn parse_day(text: &str) -> rusqlite::Result<Date> {
    text.parse().map_err(invalid)
}

fn invalid(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, Type::Null, error.into())
}
