//! What must be settled before a request reaches `rmcp`: who asks, and the
//! few refusals of the specification that `rmcp` 3.17 words differently.

use crate::{server::Shared, tokens::Hash};
use axum::{
    body::{Body, to_bytes},
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use rmcp::model::ErrorCode;
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

pub const VERSION: &str = "2026-07-28";
/// Enough for a script of 64 kB in which every character is escaped.
pub const BODY_BYTES: usize = 512 * 1024;
const BODY_WITHIN: Duration = Duration::from_secs(10);

/// Whose token came with the request.
#[derive(Clone)]
pub struct Caller {
    pub who: String,
    pub hash: Hash,
}

pub async fn check(State(shared): State<Arc<Shared>>, req: Request, next: Next) -> Response {
    if req.method() != Method::POST {
        return ([(header::ALLOW, "POST")], StatusCode::METHOD_NOT_ALLOWED).into_response();
    }
    if !from_here(req.headers(), shared.port) {
        return (StatusCode::FORBIDDEN, "Host or Origin not allowed").into_response();
    }
    let caller = bearer(req.headers()).and_then(|t| shared.tokens.find(t));
    let Some((who, hash)) = caller else {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            "Missing or unknown token. Send Authorization: Bearer TOKEN with the token of your character.",
        )
            .into_response();
    };
    let (mut parts, body) = req.into_parts();
    let bytes = match tokio::time::timeout(BODY_WITHIN, to_bytes(body, BODY_BYTES)).await {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(_)) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
        Err(_) => return StatusCode::REQUEST_TIMEOUT.into_response(),
    };
    if let Ok(message) = serde_json::from_slice::<Value>(&bytes)
        && let Some(refusal) = refuse(&parts.headers, &message)
    {
        return refusal;
    }
    parts.extensions.insert(Caller { who, hash });
    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
}

fn one<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut all = headers.get_all(name).iter();
    let first = all.next()?;
    all.next().is_none().then(|| first.to_str().ok())?
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let (scheme, token) = one(headers, "authorization")?.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
}

fn from_here(headers: &HeaderMap, port: u16) -> bool {
    let ours = |host: &str| {
        ["127.0.0.1", "localhost"]
            .iter()
            .any(|h| host.eq_ignore_ascii_case(&format!("{h}:{port}")))
    };
    let origin = || one(headers, "origin").and_then(|o| o.strip_prefix("http://"));
    one(headers, "host").is_some_and(ours)
        && (!headers.contains_key("origin") || origin().is_some_and(ours))
}

fn refuse(headers: &HeaderMap, message: &Value) -> Option<Response> {
    let method = message["method"].as_str()?;
    let params = &message["params"];
    let named = one(headers, "mcp-protocol-version");
    if method == "initialize" {
        let asked = params["protocolVersion"].as_str().or(named);
        return Some(old_version(message, asked.unwrap_or("unknown")));
    }
    let inside = params["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
    if let Some(v) = named
        && v != VERSION
        && inside.is_none_or(|i| i == v)
    {
        return Some(old_version(message, v));
    }
    // `rmcp` checks `Mcp-Name` for tools, but not for events.
    if method == "events/stream" {
        let name = one(headers, "mcp-name").and_then(plain_name);
        if name.is_none() || name.as_deref() != params["name"].as_str() {
            return Some(error(
                message,
                ErrorCode::HEADER_MISMATCH,
                "Mcp-Name must be present once and equal params.name",
                Value::Null,
            ));
        }
    }
    None
}

fn old_version(message: &Value, asked: &str) -> Response {
    error(
        message,
        ErrorCode::UNSUPPORTED_PROTOCOL_VERSION,
        "Only protocol version 2026-07-28 is supported. It has no initialize: start with server/discover",
        json!({ "supported": [VERSION], "requested": asked }),
    )
}

fn error(message: &Value, code: ErrorCode, text: &str, data: Value) -> Response {
    let mut error = json!({ "code": code.0, "message": text });
    if !data.is_null() {
        error["data"] = data;
    }
    let body = json!({ "jsonrpc": "2.0", "id": message["id"], "error": error });
    (
        StatusCode::BAD_REQUEST,
        [(header::CONTENT_TYPE, "application/json")],
        body.to_string(),
    )
        .into_response()
}

/// Header values that are not plain text come as `=?base64?...?=`.
fn plain_name(value: &str) -> Option<String> {
    let Some(coded) = value
        .strip_prefix("=?base64?")
        .and_then(|v| v.strip_suffix("?="))
    else {
        return Some(value.into());
    };
    let (mut bits, mut have, mut out) = (0u32, 0, Vec::new());
    for c in coded.trim_end_matches('=').bytes() {
        let six = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(six);
        have += 6;
        if have >= 8 {
            have -= 8;
            out.push((bits >> have) as u8);
            bits &= (1 << have) - 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::plain_name;

    #[test]
    fn names_in_base64() {
        assert_eq!(plain_name("a.b").as_deref(), Some("a.b"));
        assert_eq!(
            plain_name("=?base64?YmVsbHdhcmQuc3RpcnJlZA==?=").as_deref(),
            Some("bellward.stirred")
        );
        assert_eq!(plain_name("=?base64?!?="), None);
    }
}
