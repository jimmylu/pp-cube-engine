//! What the two engines' clients share: one way to ask, and one reading of a
//! failure.

use std::time::Duration;

use serde_json::Value;

use crate::config::Connection;
use crate::ExecuteError;

/// An answer larger than this is refused.
pub(crate) const MAX_BODY_BYTES: u64 = 64 * 1024 * 1024;

/// A client that follows no redirect: an answer comes from the origin that
/// was asked, or it is a failure.
pub(crate) fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .max_redirects(0)
        .build()
        .into()
}

pub(crate) fn failure(error: &ureq::Error) -> ExecuteError {
    match error {
        ureq::Error::StatusCode(status) => ExecuteError::Status(*status),
        ureq::Error::Timeout(_) => ExecuteError::Timeout,
        ureq::Error::BodyExceedsLimit(_) => ExecuteError::TooLarge,
        _ => ExecuteError::Unreachable,
    }
}

/// The JSON of an answer.
pub(crate) fn json(
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<Value, ureq::Error> {
    let mut response = response?;
    let text = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY_BYTES)
        .read_to_string()?;
    // What is not JSON is told apart from a failure to answer by the caller.
    Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let index = [
            group[0] >> 2,
            (group[0] & 0x03) << 4 | group[1] >> 4,
            (group[1] & 0x0f) << 2 | group[2] >> 6,
            group[2] & 0x3f,
        ];
        for (position, value) in index.iter().enumerate() {
            if position <= chunk.len() {
                out.push(ALPHABET[usize::from(*value)] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The `Authorization` header of a connection that has a secret.
pub(crate) fn authorization(connection: &Connection) -> Option<String> {
    let secret = connection.secret()?;
    Some(format!(
        "Basic {}",
        base64(format!("{}:{secret}", connection.user()).as_bytes())
    ))
}

/// What is left of `total` after `spent`, or a timeout.
pub(crate) fn remaining(deadline: std::time::Instant) -> Result<Duration, ExecuteError> {
    deadline
        .checked_duration_since(std::time::Instant::now())
        .filter(|left| !left.is_zero())
        .ok_or(ExecuteError::Timeout)
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_pads_as_the_standard_says() {
        for (text, encoded) in [
            ("", ""),
            ("a", "YQ=="),
            ("ab", "YWI="),
            ("abc", "YWJj"),
            ("abcd", "YWJjZA=="),
            ("user:s3cr3t", "dXNlcjpzM2NyM3Q="),
        ] {
            assert_eq!(super::base64(text.as_bytes()), encoded, "{text}");
        }
    }
}
