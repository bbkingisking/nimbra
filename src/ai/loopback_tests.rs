//! A model server on this machine, for the tests: it answers OpenAI's API on 127.0.0.1
//! as a test tells it to, and keeps what it was asked. No test reaches a real provider.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// What the server answers a request with.
#[derive(Clone)]
pub enum Answer {
    /// A streamed answer in these parts, then `[DONE]`.
    Stream(Vec<String>),
    /// These parts, then the connection stays open a while with nothing more.
    Hang(Vec<String>),
    /// Stream lines as they are (`data: …`), then the end of the connection.
    Lines(Vec<String>),
    /// This status, with an empty body.
    Status(u16),
    /// A JSON body.
    Json(String),
}

/// One request the server got.
#[derive(Clone, Debug)]
pub struct Asked {
    pub method: String,
    pub path: String,
    /// Header names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Asked {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

pub struct Loopback {
    /// The API's address, as a provider's base: `http://127.0.0.1:<port>/v1`.
    pub base: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Loopback {
    /// Serves until the test process ends, answering each request by its path.
    pub fn start(answer: impl Fn(&str) -> Answer + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port on this machine");
        let base = format!("http://{}/v1", listener.local_addr().expect("its address"));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let kept = asked.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Some(request) = read(&stream) {
                    let reply = answer(&request.path);
                    kept.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(request);
                    let _ = write(stream, reply);
                }
            }
        });
        Self { base, asked }
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

fn read(stream: &TcpStream) -> Option<Asked> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut words = line.split_whitespace();
    let (method, path) = (words.next()?.to_string(), words.next()?.to_string());
    let mut headers = Vec::new();
    loop {
        line.clear();
        reader.read_line(&mut line).ok()?;
        let Some((name, value)) = line.trim_end().split_once(':') else {
            break;
        };
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
    }
    let length = headers
        .iter()
        .find(|(n, _)| n == "content-length")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Asked {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

fn part(text: &str) -> String {
    let chunk = serde_json::json!({ "choices": [{ "delta": { "content": text } }] });
    format!("data: {chunk}\n\n")
}

fn write(mut stream: TcpStream, answer: Answer) -> std::io::Result<()> {
    let head = |status: u16, kind: &str| {
        format!("HTTP/1.1 {status} X\r\nContent-Type: {kind}\r\nConnection: close\r\n\r\n")
    };
    match answer {
        Answer::Stream(parts) => {
            stream.write_all(head(200, "text/event-stream").as_bytes())?;
            for text in parts {
                stream.write_all(part(&text).as_bytes())?;
                stream.flush()?;
            }
            stream.write_all(b"data: [DONE]\n\n")
        }
        Answer::Hang(parts) => {
            stream.write_all(head(200, "text/event-stream").as_bytes())?;
            for text in parts {
                stream.write_all(part(&text).as_bytes())?;
            }
            stream.flush()?;
            std::thread::sleep(Duration::from_secs(5));
            Ok(())
        }
        Answer::Lines(lines) => {
            stream.write_all(head(200, "text/event-stream").as_bytes())?;
            for line in lines {
                stream.write_all(format!("{line}\n\n").as_bytes())?;
            }
            Ok(())
        }
        Answer::Status(status) => {
            let head =
                format!("HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            stream.write_all(head.as_bytes())
        }
        Answer::Json(body) => {
            stream.write_all(head(200, "application/json").as_bytes())?;
            stream.write_all(body.as_bytes())
        }
    }
}

/// Writing help on, through `server`; off again when the test ends, passed or not. The
/// settings are the process's: turned on once the app is open (`OneApp`), so they are
/// turned off again before another test opens it.
pub struct LocalAi;

impl LocalAi {
    pub fn on(server: &Loopback) -> Self {
        crate::ai::settings::change(|s| {
            *s = crate::ai::settings::Settings {
                on: true,
                local_base: server.base.clone(),
                local_model: "small".into(),
                ..Default::default()
            }
        });
        Self
    }
}

impl Drop for LocalAi {
    fn drop(&mut self) {
        crate::ai::settings::change(|s| *s = Default::default());
    }
}
