//! Reading an answer as it streams: Server-Sent Events (the HTTP APIs) and JSON lines (the
//! CLIs). Each line is read with a cap, so an endpoint that never ends a line can't grow
//! memory without bound.

use std::io::BufRead;

use super::model::{AiError, Cancel};

/// The longest line read from a stream. Deltas are small; a whole answer in one event
/// (a CLI's final result) stays well under this.
pub const MAX_LINE: usize = 1 << 20;

/// Calls `on_line` with each line of `reader` (without its line ending), until the end, an
/// error, or `on_line` says stop (`false`). Checks `cancel` between lines.
pub fn lines(
    reader: &mut dyn BufRead,
    cancel: &Cancel,
    on_line: &mut dyn FnMut(&str) -> Result<bool, AiError>,
) -> Result<(), AiError> {
    let mut buf = Vec::new();
    loop {
        if cancel.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        buf.clear();
        let read = read_line_capped(reader, &mut buf)?;
        if read == 0 {
            return Ok(());
        }
        let line = String::from_utf8_lossy(&buf);
        let line = line.trim_end_matches(['\r', '\n']);
        if !on_line(line)? {
            return Ok(());
        }
    }
}

fn read_line_capped(reader: &mut dyn BufRead, buf: &mut Vec<u8>) -> Result<usize, AiError> {
    let mut total = 0;
    loop {
        let available = match reader.fill_buf() {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => return Err(AiError::TimedOut),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                return Err(AiError::TimedOut);
            }
            Err(_) => return Err(AiError::Unreachable),
        };
        if available.is_empty() {
            return Ok(total);
        }
        let (take, done) = match available.iter().position(|&b| b == b'\n') {
            Some(at) => (at + 1, true),
            None => (available.len(), false),
        };
        if buf.len() + take > MAX_LINE {
            return Err(AiError::BadAnswer);
        }
        buf.extend_from_slice(&available[..take]);
        reader.consume(take);
        total += take;
        if done {
            return Ok(total);
        }
    }
}

/// The data of one Server-Sent Event line, if it is one: `data: {...}`. Comments, `event:`
/// and `id:` lines, and blank lines are `None`. `[DONE]` is passed on as is.
pub fn sse_data(line: &str) -> Option<&str> {
    let data = line.strip_prefix("data:")?;
    Some(data.strip_prefix(' ').unwrap_or(data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn collect(input: &str) -> Result<Vec<String>, AiError> {
        let mut out = Vec::new();
        let mut reader = Cursor::new(input.as_bytes().to_vec());
        lines(&mut reader, &Cancel::new(), &mut |l| {
            out.push(l.to_string());
            Ok(true)
        })?;
        Ok(out)
    }

    #[test]
    fn splits_lines_and_drops_endings() {
        assert_eq!(collect("a\r\nb\nc").unwrap(), vec!["a", "b", "c"]);
    }

    #[test]
    fn refuses_an_endless_line() {
        let long = "x".repeat(MAX_LINE + 10);
        assert_eq!(collect(&long), Err(AiError::BadAnswer));
    }

    #[test]
    fn stops_when_cancelled() {
        let cancel = Cancel::new();
        cancel.cancel();
        let mut reader = Cursor::new(b"a\nb\n".to_vec());
        let got = lines(&mut reader, &cancel, &mut |_| Ok(true));
        assert_eq!(got, Err(AiError::Cancelled));
    }

    #[test]
    fn reads_sse_data() {
        assert_eq!(sse_data("data: {\"a\":1}"), Some("{\"a\":1}"));
        assert_eq!(sse_data("data:[DONE]"), Some("[DONE]"));
        assert_eq!(sse_data("event: ping"), None);
        assert_eq!(sse_data(": keep-alive"), None);
        assert_eq!(sse_data(""), None);
    }
}
