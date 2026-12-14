//! A message control system in another process.

use std::io::ErrorKind;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::codec::{decoded, encoded};
use crate::message::*;
use crate::service::{read, write, HELLO, MOST_FRAME};
use crate::system::Control;

/// How long a service can take for what does not wait for a message.
const PATIENCE: Duration = Duration::from_secs(60);

pub struct Remote {
    stream: TcpStream,
    address: String,
    started: Option<Started>,
}

impl Remote {
    /// `address`: a host and a port, such as `127.0.0.1:7585`.
    pub fn connect(address: &str, started: Option<Started>) -> Result<Remote, String> {
        let failed = |e: &dyn std::fmt::Display| format!("no connection to the message control system at {address}: {e}");
        let mut last = None;
        let mut stream = None;
        for a in address.to_socket_addrs().map_err(|e| failed(&e))? {
            match TcpStream::connect_timeout(&a, Duration::from_secs(10)) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) => last = Some(e),
            }
        }
        let Some(stream) = stream else {
            return Err(last.map_or_else(|| failed(&"there is no such address"), |e| failed(&e)));
        };
        let hello = || {
            stream.set_nodelay(true)?;
            stream.set_read_timeout(Some(PATIENCE))?;
            write(&stream, HELLO)?;
            read(&stream, 1000)
        };
        let answer = hello().map_err(|e: std::io::Error| failed(&e))?;
        if answer != HELLO {
            return Err(match decoded::<Result<Answer, String>>(&answer) {
                Ok(Err(why)) => failed(&why),
                _ => failed(&"it is something else, or has another version"),
            });
        }
        Ok(Remote { stream, address: address.to_string(), started })
    }
}

impl Control for Remote {
    fn ask(&mut self, request: Request) -> Result<Answer, String> {
        let waits = matches!(request, Request::Receive { waits: true, .. } | Request::Take { waits: true, .. });
        let talk = || {
            self.stream.set_read_timeout((!waits).then_some(PATIENCE))?;
            write(&self.stream, &encoded(&request))?;
            read(&self.stream, MOST_FRAME)
        };
        let bytes = talk().map_err(|e: std::io::Error| {
            let why = match e.kind() {
                ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe => "it has ended the connection".to_string(),
                ErrorKind::WouldBlock | ErrorKind::TimedOut => "it does not answer".to_string(),
                _ => e.to_string(),
            };
            format!("the message control system at {}: {why}", self.address)
        })?;
        let answer = decoded::<Result<Answer, String>>(&bytes).unwrap_or_else(|why| Err(format!("its answer cannot be read: {why}")));
        answer.map_err(|why| format!("the message control system at {}: {why}", self.address))
    }

    fn started(&self) -> Option<&Started> {
        self.started.as_ref()
    }
}
