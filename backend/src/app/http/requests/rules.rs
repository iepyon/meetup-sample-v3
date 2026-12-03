use std::collections::HashMap;

use axum::body::Bytes;
use chrono::{DateTime, Utc};
use serde_json::{Map, Value};

use crate::app::exceptions::{ApiError, ApiResult};
use crate::domain::account::{EMAIL_MAX_CHARS, Email};
use crate::domain::shared::Page;

// ============================================================
// 検証ルール（Laravel の validation rules 相当。旧 express-openapi-validator と同じ文言）
// 違反は 400 `{ code: 'VALIDATION_ERROR', message }` に統一する。
// 制約値は `app/http/openapi.rs` と食い違わせないこと。
// ============================================================

pub type JsonObject = Map<String, Value>;

/// JSON オブジェクトのボディをパースする。空・非 JSON は 400。
pub fn json_object(body: &Bytes) -> ApiResult<JsonObject> {
    let value: Value = serde_json::from_slice(body).map_err(|_| ApiError::invalid_json())?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(ApiError::validation("request/body must be object")),
    }
}

fn missing(key: &str) -> ApiError {
    ApiError::validation(format!("request/body must have required property '{key}'"))
}

fn type_error(key: &str, expected: &str) -> ApiError {
    ApiError::validation(format!("request/body/{key} must be {expected}"))
}

pub fn required_string(obj: &JsonObject, key: &str, min: usize, max: usize) -> ApiResult<String> {
    match obj.get(key) {
        None => Err(missing(key)),
        Some(Value::String(s)) => check_len(key, s, min, max).map(|()| s.clone()),
        Some(_) => Err(type_error(key, "string")),
    }
}

/// `string | null` かつ省略可能なフィールド。
pub fn optional_nullable_string(
    obj: &JsonObject,
    key: &str,
    max: usize,
) -> ApiResult<Option<String>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => check_len(key, s, 0, max).map(|()| Some(s.clone())),
        Some(_) => Err(type_error(key, "string,null")),
    }
}

fn check_len(key: &str, s: &str, min: usize, max: usize) -> ApiResult<()> {
    let len = s.chars().count();
    if len < min {
        return Err(ApiError::validation(format!(
            "request/body/{key} must NOT have fewer than {min} characters"
        )));
    }
    if len > max {
        return Err(ApiError::validation(format!(
            "request/body/{key} must NOT have more than {max} characters"
        )));
    }
    Ok(())
}

/// 名前・タイトルの最大文字数
pub const NAME_MAX_CHARS: usize = 100;

/// 説明文の最大文字数
pub const DESCRIPTION_MAX_CHARS: usize = 1000;

/// イベント定員の上限
pub const CAPACITY_MAX: i64 = 1000;

/// bcrypt が扱える最大バイト数（これを超える入力は黙って切り捨てられるため拒否する）
pub const BCRYPT_MAX_BYTES: usize = 72;

/// 新規登録時のパスワードの最小文字数（NIST SP 800-63B の最低値）
pub const PASSWORD_MIN_CHARS: usize = 8;

/// ログイン用。既存アカウントを締め出さないよう最小長は課さない。
pub fn required_password(obj: &JsonObject, key: &str) -> ApiResult<String> {
    password_with_min(obj, key, 1)
}

/// 新規登録用。推測されやすい短いパスワードを拒否する。
pub fn required_new_password(obj: &JsonObject, key: &str) -> ApiResult<String> {
    password_with_min(obj, key, PASSWORD_MIN_CHARS)
}

fn password_with_min(obj: &JsonObject, key: &str, min: usize) -> ApiResult<String> {
    let value = required_string(obj, key, min, usize::MAX)?;
    if value.len() > BCRYPT_MAX_BYTES {
        return Err(ApiError::validation(format!(
            "request/body/{key} must NOT be longer than {BCRYPT_MAX_BYTES} bytes"
        )));
    }
    Ok(value)
}

/// メールアドレス（ASCII の大文字は小文字にそろえる。値オブジェクト `Email` を参照）
pub fn required_email(obj: &JsonObject, key: &str) -> ApiResult<Email> {
    let value = required_string(obj, key, 1, EMAIL_MAX_CHARS)?;
    Email::parse(&value).map_err(|_| {
        ApiError::validation(format!("request/body/{key} must match format \"email\""))
    })
}

/// 列挙値（`string_enum!` の `ALL` と `parse` を渡す）。許可された値のいずれかでなければ 400
pub fn required_enum<T>(
    obj: &JsonObject,
    key: &str,
    allowed: &[&str],
    parse: impl Fn(&str) -> Option<T>,
) -> ApiResult<T> {
    match obj.get(key) {
        None => Err(missing(key)),
        Some(Value::String(s)) => one_of("body", key, s, allowed, parse),
        Some(_) => Err(type_error(key, "string")),
    }
}

/// クエリ文字列の列挙値（省略可）
pub fn optional_query_enum<T>(
    query: &HashMap<String, String>,
    key: &str,
    allowed: &[&str],
    parse: impl Fn(&str) -> Option<T>,
) -> ApiResult<Option<T>> {
    query
        .get(key)
        .map(|value| one_of("query", key, value, allowed, parse))
        .transpose()
}

fn one_of<T>(
    location: &str,
    key: &str,
    value: &str,
    allowed: &[&str],
    parse: impl Fn(&str) -> Option<T>,
) -> ApiResult<T> {
    allowed
        .contains(&value)
        .then(|| parse(value))
        .flatten()
        .ok_or_else(|| {
            ApiError::validation(format!(
                "request/{location}/{key} must be equal to one of the allowed values: {}",
                allowed.join(", ")
            ))
        })
}

pub fn required_int(obj: &JsonObject, key: &str, min: i64, max: i64) -> ApiResult<i64> {
    let value = match obj.get(key) {
        None => return Err(missing(key)),
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().filter(|f| f.fract() == 0.0).map(|f| f as i64))
            .ok_or_else(|| type_error(key, "integer"))?,
        Some(_) => return Err(type_error(key, "integer")),
    };
    if value < min {
        return Err(ApiError::validation(format!(
            "request/body/{key} must be >= {min}"
        )));
    }
    if value > max {
        return Err(ApiError::validation(format!(
            "request/body/{key} must be <= {max}"
        )));
    }
    Ok(value)
}

pub fn required_datetime(obj: &JsonObject, key: &str) -> ApiResult<DateTime<Utc>> {
    let value = required_string(obj, key, 0, usize::MAX)?;
    DateTime::parse_from_rfc3339(&value)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|_| {
            ApiError::validation(format!(
                "request/body/{key} must match format \"date-time\""
            ))
        })
}

// ------------------------------------------------------------
// パス・クエリ
// ------------------------------------------------------------

/// UUID 形式（8-4-4-4-12 の 16 進）を検証する。
pub fn uuid_param(name: &str, value: &str) -> ApiResult<String> {
    let parts: Vec<&str> = value.split('-').collect();
    let lens = [8usize, 4, 4, 4, 12];
    let ok = parts.len() == 5
        && parts
            .iter()
            .zip(lens)
            .all(|(p, l)| p.len() == l && p.chars().all(|c| c.is_ascii_hexdigit()));
    if ok {
        Ok(value.to_string())
    } else {
        Err(ApiError::validation(format!(
            "request/params/{name} must match format \"uuid\""
        )))
    }
}

/// `limit`（0..=100, 既定 20）と `offset`（0.., 既定 0）。
pub fn page_params(query: &HashMap<String, String>) -> ApiResult<Page> {
    let limit = int_query(query, "limit", 0, Some(Page::MAX_LIMIT))?.unwrap_or(Page::DEFAULT_LIMIT);
    let offset = int_query(query, "offset", 0, None)?.unwrap_or(0);
    Ok(Page::new(limit, offset))
}

fn int_query(
    query: &HashMap<String, String>,
    key: &str,
    min: i64,
    max: Option<i64>,
) -> ApiResult<Option<i64>> {
    let Some(raw) = query.get(key) else {
        return Ok(None);
    };
    let value: i64 = raw
        .parse()
        .map_err(|_| ApiError::validation(format!("request/query/{key} must be integer")))?;
    if value < min {
        return Err(ApiError::validation(format!(
            "request/query/{key} must be >= {min}"
        )));
    }
    if let Some(max) = max
        && value > max
    {
        return Err(ApiError::validation(format!(
            "request/query/{key} must be <= {max}"
        )));
    }
    Ok(Some(value))
}
