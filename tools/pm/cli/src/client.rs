//! Requests to the service. It is on this machine and speaks plain HTTP, so a socket is all that is needed.

use pm_api::Refusal;
use serde_json::Value;
use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Error, Read, Result, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// So long it is tried again when the service does not answer.
const PATIENCE: Duration = Duration::from_secs(30);
/// A check of a hand-over may take 30 seconds for each program; everything else is there at once.
const CHECKS: Duration = Duration::from_secs(180);

pub enum Failed {
    /// The service said no.
    Refused(Box<Refusal>),
    /// It did not answer.
    Away(String),
}

pub struct Client {
    /// `127.0.0.1:8766`
    pub server: String,
    pub token: Option<String>,
    pub patience: Duration,
    /// The key of each change begins with it.
    key: String,
    changed: Cell<bool>,
    /// The `chat_unread` of the last answer which carried it (16.11).
    chat_unread: Cell<Option<i64>>,
}

impl Client {
    pub fn new(
        server: String,
        token: Option<String>,
        patience: Option<u64>,
        key: Option<String>,
    ) -> std::result::Result<Client, String> {
        let key = match key {
            Some(key)
                if key.is_empty()
                    || key.len() > 100
                    || !key.bytes().all(|b| b.is_ascii_alphanumeric()) =>
            {
                return Err(format!("{key} is no key which a command named."));
            }
            Some(key) => key,
            None => {
                let mut random = [0_u8; 16];
                getrandom::fill(&mut random).map_err(|e| e.to_string())?;
                random.iter().map(|b| format!("{b:02x}")).collect()
            }
        };
        Ok(Client {
            server,
            token,
            patience: patience.map_or(PATIENCE, Duration::from_secs),
            key,
            changed: Cell::new(false),
            chat_unread: Cell::new(None),
        })
    }

    /// The key of this command, when it asked for a change.
    pub fn asked_for_a_change(&self) -> Option<&str> {
        self.changed.get().then_some(self.key.as_str())
    }

    /// The `chat_unread` of an answer which carried it, or none.
    pub fn chat_unread(&self) -> Option<i64> {
        self.chat_unread.get()
    }

    pub fn reset_chat_unread(&self) {
        self.chat_unread.set(None);
    }

    pub fn get(&self, path: &str) -> std::result::Result<Value, Failed> {
        self.send("GET", path, None)
    }

    /// A change has a key of its own: sent again after a lost answer, it is not done twice.
    pub fn send(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> std::result::Result<Value, Failed> {
        let body = body.map(|b| b.to_string()).unwrap_or_default();
        let answer = self.send_bytes(method, path, "application/json", body.as_bytes())?;
        serde_json::from_slice(&answer)
            .map_err(|e| Failed::Away(format!("the answer cannot be read: {e}")))
    }

    /// The same with any bytes: the content of a file, there and back.
    pub fn send_bytes(
        &self,
        method: &str,
        path: &str,
        form: &str,
        body: &[u8],
    ) -> std::result::Result<Vec<u8>, Failed> {
        let mut head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
            self.server
        );
        if let Some(token) = &self.token {
            if token.contains(char::is_control) {
                return Err(Failed::Away("the token has a line break in it".into()));
            }
            head.push_str(&format!("Authorization: Bearer {token}\r\n"));
        }
        if method != "GET" {
            // The same request of the same command has the same key, also when the command is given again.
            let mut what = DefaultHasher::new();
            (method, path, body).hash(&mut what);
            let key = format!("{}-{:x}", self.key, what.finish());
            self.changed.set(true);
            head.push_str(&format!(
                "Idempotency-Key: {key}\r\nContent-Type: {form}\r\nContent-Length: {}\r\n",
                body.len()
            ));
        }
        let request = [head.as_bytes(), b"\r\n", body].concat();
        let begun = Instant::now();
        loop {
            // Not longer than the patience: a service which takes the connection and says nothing is away too.
            let checks = ["/submit", "/submit/try", "/pass"]
                .iter()
                .any(|end| path.ends_with(end));
            let longest = if checks {
                CHECKS
            } else {
                self.patience.max(Duration::from_secs(1))
            };
            match self.once(&request, longest) {
                Ok((status, answer)) if status < 400 => {
                    if let Some(n) = answer.get("chat_unread").and_then(Value::as_i64) {
                        self.chat_unread.set(Some(n));
                    }
                    return Ok(answer);
                }
                Ok((status, answer)) => {
                    let words = String::from_utf8_lossy(&answer);
                    let words = format!("the service answered {status}: {words}");
                    return Err(serde_json::from_slice(&answer)
                        .map_or(Failed::Away(words), |r| Failed::Refused(Box::new(r))));
                }
                Err(error) if begun.elapsed() >= self.patience => {
                    return Err(Failed::Away(error.to_string()));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(300)),
            }
        }
    }

    fn once(&self, request: &[u8], longest: Duration) -> Result<(u16, Vec<u8>)> {
        let mut stream = TcpStream::connect(&self.server)?;
        stream.set_read_timeout(Some(longest))?;
        stream.set_write_timeout(Some(longest))?;
        stream.write_all(request)?;
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer)?;
        read(&answer)
    }
}

/// Status and body of an answer. Half an answer is none: it is asked again.
fn read(answer: &[u8]) -> Result<(u16, Vec<u8>)> {
    let end = answer
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(half)?;
    let head = String::from_utf8_lossy(&answer[..end]).to_lowercase();
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(half)?;
    let mut body = answer[end + 4..].to_vec();
    if head.contains("transfer-encoding: chunked") {
        body = unchunked(&body)?;
    }
    let length = head
        .lines()
        .find_map(|l| l.strip_prefix("content-length: "))
        .and_then(|l| l.trim().parse::<usize>().ok());
    if length.is_some_and(|l| l != body.len()) {
        return Err(half());
    }
    Ok((status, body))
}

fn half() -> Error {
    Error::other("half an answer")
}

fn unchunked(mut body: &[u8]) -> Result<Vec<u8>> {
    let mut whole = Vec::new();
    loop {
        let end = body
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or_else(half)?;
        let length = std::str::from_utf8(&body[..end])
            .ok()
            .and_then(|l| usize::from_str_radix(l.trim(), 16).ok())
            .ok_or_else(half)?;
        body = &body[end + 2..];
        if length == 0 {
            return Ok(whole);
        }
        whole.extend(body.get(..length).ok_or_else(half)?);
        body = body.get(length + 2..).ok_or_else(half)?;
    }
}

/// A part of an address, with every character that has a meaning there in another form.
pub fn part(text: &str) -> String {
    let one = |b: u8| {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            char::from(b).to_string()
        } else {
            format!("%{b:02X}")
        }
    };
    text.bytes().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_and_answers() {
        assert_eq!(
            part("Where it stands/表"),
            "Where%20it%20stands%2F%E8%A1%A8"
        );
        let whole = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(read(whole).unwrap().0, 200);
        assert!(read(&whole[..whole.len() - 1]).is_err() && read(b"HTTP/1.1 200").is_err());
        assert_eq!(read(b"HTTP/1.1 422 X\r\nTransfer-Encoding: chunked\r\n\r\n1\r\n[\r\n2\r\n1]\r\n0\r\n\r\n").unwrap().1, b"[1]");
        assert!(unchunked(b"3\r\nab").is_err());
    }
}
