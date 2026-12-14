//! A message control system as a process of its own, for programs and terminals
//! in others. Each connection is one of them: what it has not finished is gone
//! when it ends.

use std::io::{self, ErrorKind, Read};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use crate::codec::{decoded, encoded};
use crate::config::Configuration;
use crate::engine::Unit;
use crate::journal::Journal;
use crate::message::*;
use crate::system::System;

/// What both sides send first. The last byte is the version of the protocol.
pub(crate) const HELLO: &[u8] = b"COBALTITE-MCS\x01";

/// The most bytes of a request or an answer. The largest message fits, also if
/// it has the most segments.
pub(crate) const MOST_FRAME: u32 = 4 << 20;

/// The most programs and terminals at the same time.
const MOST_CONNECTIONS: usize = 1000;

/// For the start of a connection, and for taking an answer.
const PATIENCE: Duration = Duration::from_secs(20);

/// How often somebody who waits is looked after, as it could be gone.
const LOOK: Duration = Duration::from_millis(500);

pub type Clock = Box<dyn Fn() -> Moment + Send + Sync>;

pub struct Service {
    listener: TcpListener,
    shared: Arc<Shared>,
}

struct Shared {
    state: Mutex<State>,
    /// Something changed, so that there may be a message for who waits.
    changed: Condvar,
    now: Clock,
    connections: AtomicUsize,
}

struct State {
    system: System,
    journal: Journal,
    last: Unit,
    /// Nothing is done any more, as it would not be kept.
    has_failed: bool,
}

/// Why a connection ends.
enum Over {
    /// The other side is gone, or what it sends is not possible.
    Connection,
    /// The service cannot go on.
    Service(String),
}

impl std::convert::From<io::Error> for Over {
    fn from(_: io::Error) -> Over {
        Over::Connection
    }
}

impl Service {
    /// Brings back the messages of the journal. The second one is something
    /// which people should know about it.
    pub fn new(configuration: &Configuration, journal: &Path, address: SocketAddr, now: Clock) -> Result<(Service, Option<String>), String> {
        let listener = TcpListener::bind(address).map_err(|e| format!("{address}: {e}"))?;
        // First the journal: no file of a destination is touched if it is in use.
        let mut engine = crate::engine::Engine::new(configuration);
        let (mut journal, told) = Journal::open(journal, &mut engine)?;
        engine.record();
        let mut system = System::with(configuration, engine, true)?;
        // Some may be able to go on now.
        let changes = system.move_on(now())?;
        journal.add(&changes, &system.engine).map_err(|e| format!("the journal cannot be written: {e}"))?;
        let state = State { system, journal, last: 0, has_failed: false };
        let shared = Shared { state: Mutex::new(state), changed: Condvar::new(), now, connections: AtomicUsize::new(0) };
        Ok((Service { listener, shared: Arc::new(shared) }, told))
    }

    /// The address with the port, also if any port would do.
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Only comes back if it cannot go on, and tells why.
    pub fn run(self) -> String {
        let (failed, why) = channel();
        let Service { listener, shared } = self;
        thread::spawn(move || {
            for stream in listener.incoming() {
                // What is wrong with one connection does not matter to others. If
                // it is something which lasts, such as too many files, this must
                // not take all of the processor.
                let Ok(stream) = stream else {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                };
                let (shared, failed) = (shared.clone(), failed.clone());
                // Without a thread for it the connection just ends.
                let _ = thread::Builder::new().spawn(move || shared.serve(stream, &failed));
            }
        });
        why.recv().unwrap_or_else(|_| "nobody can connect any more".into())
    }
}

impl Shared {
    fn serve(&self, stream: TcpStream, failed: &Sender<String>) {
        let is_one_more = self.connections.fetch_add(1, Ordering::SeqCst) < MOST_CONNECTIONS;
        if is_one_more {
            let unit = self.state.lock().map(|mut s| {
                s.last += 1;
                s.last
            });
            if let Ok(unit) = unit {
                let over = self.talk(&stream, unit);
                if let Ok(mut s) = self.state.lock() {
                    s.system.engine.leave(unit);
                }
                if let Err(Over::Service(why)) = over {
                    let _ = write(&stream, &encoded(&Err::<Answer, _>(why.clone())));
                    let _ = failed.send(why);
                }
            }
        } else {
            // What it has sent must be read, or it could not read the answer.
            let _ = stream.set_read_timeout(Some(PATIENCE)).and_then(|_| read(&stream, HELLO.len() as u32));
            let _ = write(&stream, &encoded(&Err::<Answer, String>("there are too many connections".into())));
        }
        self.connections.fetch_sub(1, Ordering::SeqCst);
    }

    fn talk(&self, stream: &TcpStream, unit: Unit) -> Result<(), Over> {
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(PATIENCE))?;
        stream.set_write_timeout(Some(PATIENCE))?;
        if read(stream, HELLO.len() as u32)? != HELLO {
            return Err(Over::Connection);
        }
        write(stream, HELLO)?;
        // A program can do other things for as long as it likes.
        stream.set_read_timeout(None)?;
        loop {
            let bytes = read(stream, MOST_FRAME)?;
            let answer = match decoded::<Request>(&bytes) {
                Ok(request) => self.ask(stream, unit, &request)?,
                Err(why) => {
                    write(stream, &encoded(&Err::<Answer, _>(format!("the request cannot be read: {why}"))))?;
                    return Err(Over::Connection);
                }
            };
            write(stream, &encoded(&Ok::<_, String>(answer)))?;
        }
    }

    fn ask(&self, stream: &TcpStream, unit: Unit, request: &Request) -> Result<Answer, Over> {
        let broken = || Over::Service("it has failed before".into());
        let mut state = self.state.lock().map_err(|_| broken())?;
        loop {
            if state.has_failed {
                return Err(broken());
            }
            let s = &mut *state;
            let done = s.system.ask(unit, request, (self.now)());
            let done = done.and_then(|(outcome, changes)| {
                let kept = s.journal.add(&changes, &s.system.engine);
                kept.map_err(|e| format!("the journal cannot be written: {e}"))?;
                Ok((outcome, !changes.is_empty()))
            });
            let (outcome, has_changed) = done.map_err(|why| {
                s.has_failed = true;
                // So that they end, too.
                self.changed.notify_all();
                Over::Service(why)
            })?;
            if has_changed {
                self.changed.notify_all();
            }
            if let Outcome::Done(answer) = outcome {
                return Ok(answer);
            }
            state = self.changed.wait_timeout(state, LOOK).map_err(|_| broken())?.0;
            // Nobody else would get a message which was taken for it.
            if !is_there(stream) {
                return Err(Over::Connection);
            }
        }
    }
}

/// Whether the other side still waits for its answer. It sends nothing before
/// that.
fn is_there(stream: &TcpStream) -> bool {
    if stream.set_nonblocking(true).is_err() {
        return false;
    }
    let waits = matches!(stream.peek(&mut [0]), Err(e) if e.kind() == ErrorKind::WouldBlock);
    stream.set_nonblocking(false).is_ok() && waits
}

/// Something with its length in front, if that is not more than `most`.
pub(crate) fn read(mut from: &TcpStream, most: u32) -> io::Result<Vec<u8>> {
    let mut length = [0; 4];
    from.read_exact(&mut length)?;
    let length = u32::from_be_bytes(length);
    if length > most {
        return Err(io::Error::new(ErrorKind::InvalidData, "what the other side sends is too long"));
    }
    // It takes as much room as really comes.
    let mut out = Vec::new();
    from.take(length as u64).read_to_end(&mut out)?;
    if out.len() < length as usize { Err(ErrorKind::UnexpectedEof.into()) } else { Ok(out) }
}

pub(crate) fn write(mut to: &TcpStream, bytes: &[u8]) -> io::Result<()> {
    let length = u32::try_from(bytes.len()).ok().filter(|n| *n <= MOST_FRAME);
    let length = length.ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "this is too long to be sent"))?;
    let mut all = length.to_be_bytes().to_vec();
    all.extend(bytes);
    io::Write::write_all(&mut to, &all)
}
