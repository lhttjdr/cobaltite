//! A limit for the runs of the tests, so that one which waits for ever, for a lock or for its input, fails its test.

use std::process::{Child, Command, Output};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

/// The longest that a run may take from its start. In `two_runs` the first one has the file open while others are compiled, which takes long on a busy
/// machine.
const LIMIT: Duration = Duration::from_secs(600);

/// Stops the process when LIMIT is over, unless it is dropped before. What waits for the process then goes on, and its test fails.
pub struct Limit(#[allow(dead_code, reason = "Dropped, it ends the thread.")] Sender<()>);

impl Limit {
    pub fn of(child: &Child) -> Limit {
        let (ended, end) = mpsc::channel::<()>();
        let id = child.id().to_string();
        std::thread::spawn(move || {
            if end.recv_timeout(LIMIT) == Err(RecvTimeoutError::Timeout) {
                eprintln!("The process {id} took longer than {LIMIT:?} and is stopped.");
                let _ = if cfg!(windows) { Command::new("taskkill").args(["/F", "/PID", &id]).output() } else { Command::new("kill").args(["-9", &id]).output() };
            }
        });
        Limit(ended)
    }
}

/// What a process which was started wrote, at its end or at the LIMIT.
pub fn output_of(child: Child) -> Output {
    let _limit = Limit::of(&child);
    child.wait_with_output().unwrap()
}
