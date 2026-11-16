//! HTTP helpers shared by the generated service traits.

use reqwest::RequestBuilder;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::model::ErrorResponse;
use crate::service::LogStream;
use crate::{Error, Result};

/// Query pairs and headers collected from a generated `*Query` struct.
#[derive(Debug, Default)]
pub(crate) struct RequestParts {
    pub(crate) query: Vec<(&'static str, String)>,
    pub(crate) headers: Vec<(&'static str, String)>,
}

impl RequestParts {
    pub(crate) fn apply(self, mut req: RequestBuilder) -> RequestBuilder {
        if !self.query.is_empty() {
            req = req.query(&self.query);
        }
        for (name, value) in self.headers {
            req = req.header(name, value);
        }
        req
    }
}

/// Renders one query value the way the API expects it: strings and enum
/// values bare (no JSON quotes), numbers and booleans as text.
pub(crate) fn query_value<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}

/// Sends the request and returns the status and body of a 2xx response,
/// or [`Error::Api`] carrying the problem document of any other status.
pub(crate) async fn send_bytes(req: RequestBuilder) -> Result<(u16, Vec<u8>)> {
    let response = req.send().await?;
    let status = response.status();
    let bytes = response.bytes().await?;
    if status.is_success() {
        return Ok((status.as_u16(), bytes.to_vec()));
    }
    Err(api_error(status.as_u16(), &bytes))
}

pub(crate) fn api_error(status: u16, bytes: &[u8]) -> Error {
    let problem =
        serde_json::from_slice::<ErrorResponse>(bytes).unwrap_or_else(|_| ErrorResponse {
            title: String::new(),
            status: i64::from(status),
            detail: String::from_utf8_lossy(bytes).into_owned(),
            errors: None,
        });
    Error::Api { status, problem }
}

pub(crate) async fn send_json<T: DeserializeOwned>(req: RequestBuilder) -> Result<T> {
    let (_, bytes) = send_bytes(req).await?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub(crate) async fn send_json_or_empty<T: DeserializeOwned>(
    req: RequestBuilder,
) -> Result<Option<T>> {
    let (status, bytes) = send_bytes(req).await?;
    if status == 204 || bytes.is_empty() {
        return Ok(None);
    }
    Ok(Some(serde_json::from_slice(&bytes)?))
}

pub(crate) async fn send_empty(req: RequestBuilder) -> Result<()> {
    send_bytes(req).await.map(|_| ())
}

pub(crate) async fn send_stream(req: RequestBuilder) -> Result<LogStream> {
    let response = req.send().await?;
    let status = response.status();
    if !status.is_success() {
        let bytes = response.bytes().await?;
        return Err(api_error(status.as_u16(), &bytes));
    }
    Ok(LogStream::new(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_values_are_bare_strings_not_json() {
        assert_eq!(query_value(&"SECURE"), "SECURE");
        assert_eq!(query_value(&50), "50");
        assert_eq!(query_value(&true), "true");
    }

    #[test]
    fn non_problem_error_bodies_keep_their_text() {
        let Error::Api { status, problem } = api_error(502, b"bad gateway") else {
            panic!("expected Error::Api");
        };
        assert_eq!(status, 502);
        assert_eq!(problem.detail, "bad gateway");
    }
}
