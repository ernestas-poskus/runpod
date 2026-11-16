//! Reader for the server-sent log streams of pods and serverless workers.

use serde::Deserialize;

use crate::Result;

/// One log line from a pod or serverless worker log stream.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LogEvent {
    /// SSE event id. Pass it back as `last_event_id` to resume after it.
    #[serde(skip)]
    pub id: Option<String>,
    /// When the line was written (RFC 3339).
    pub ts: String,
    /// Where the line came from, for example `container` or `system`.
    pub source: String,
    /// The log line.
    pub line: String,
}

/// A live log stream. Call [`LogStream::next`] until it returns `None`.
#[derive(Debug)]
pub struct LogStream {
    response: reqwest::Response,
    buffer: String,
}

impl LogStream {
    pub(crate) fn new(response: reqwest::Response) -> Self {
        Self {
            response,
            buffer: String::new(),
        }
    }

    /// Waits for the next log event. Returns `None` when the server closes the stream.
    pub async fn next(&mut self) -> Result<Option<LogEvent>> {
        loop {
            if let Some(event) = self.take_event()? {
                return Ok(Some(event));
            }
            match self.response.chunk().await? {
                Some(chunk) => self.buffer.push_str(&String::from_utf8_lossy(&chunk)),
                None => {
                    // flush a final event that had no trailing blank line
                    if !self.buffer.trim().is_empty() {
                        self.buffer.push_str("\n\n");
                        continue;
                    }
                    return Ok(None);
                }
            }
        }
    }

    /// Parses one complete event (terminated by a blank line) out of the buffer.
    fn take_event(&mut self) -> Result<Option<LogEvent>> {
        loop {
            let normalized = self.buffer.replace("\r\n", "\n");
            if normalized.len() != self.buffer.len() {
                self.buffer = normalized;
            }
            let Some(end) = self.buffer.find("\n\n") else {
                return Ok(None);
            };
            let block: String = self.buffer.drain(..end + 2).collect();
            if let Some(event) = parse_block(&block)? {
                return Ok(Some(event));
            }
        }
    }
}

fn parse_block(block: &str) -> Result<Option<LogEvent>> {
    let mut id = None;
    let mut data = String::new();
    for line in block.lines() {
        if let Some(v) = line.strip_prefix("id:") {
            id = Some(v.trim_start().to_string());
        } else if let Some(v) = line.strip_prefix("data:") {
            if !data.is_empty() {
                data.push('\n');
            }
            data.push_str(v.strip_prefix(' ').unwrap_or(v));
        }
    }
    if data.is_empty() {
        // comment or keep-alive
        return Ok(None);
    }
    let mut event: LogEvent = serde_json::from_str(&data)?;
    event.id = id;
    Ok(Some(event))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_documented_event_shape() {
        let block = "id: 2026-06-01T12:02:03Z/000000000001\ndata: {\"ts\":\"2026-06-01T12:02:03Z\",\"source\":\"container\",\"line\":\"Model loaded.\"}\n\n";
        let event = parse_block(block).unwrap().unwrap();
        assert_eq!(
            event.id.as_deref(),
            Some("2026-06-01T12:02:03Z/000000000001")
        );
        assert_eq!(event.line, "Model loaded.");
        assert_eq!(event.source, "container");
    }

    #[test]
    fn keep_alive_comments_are_not_events() {
        assert_eq!(parse_block(": keep-alive\n\n").unwrap(), None);
    }
}
