//! A limit for the runs of the tests, so that one which waits for ever, for a lock or for its input, fails its test.

use std::process::{Child, Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

/// The longest that a run may take from its start. Only programs run in this time: `two_runs` makes them all before a run has the file open, so that a
/// slow machine does not come near it.
const LIMIT: Duration = Duration::from_secs(600);

/// Stops the process when LIMIT is over, unless it is dropped before. What waits for the process then goes on, and its test fails.
pub struct Limit {
    #[allow(dead_code, reason = "Dropped, it ends the thread.")]
    ended: Sender<()>,
    stopped: Arc<AtomicBool>,
}

impl Limit {
    pub fn of(child: &Child) -> Limit {
        let (ended, end) = mpsc::channel::<()>();
        let id = child.id().to_string();
        let stopped = Arc::new(AtomicBool::new(false));
        let stops = stopped.clone();
        std::thread::spawn(move || {
            if end.recv_timeout(LIMIT) == Err(RecvTimeoutError::Timeout) {
                // Before it is stopped, so that who sees its end can tell why.
                stops.store(true, Ordering::SeqCst);
                let _ = if cfg!(windows) { Command::new("taskkill").args(["/F", "/PID", &id]).output() } else { Command::new("kill").args(["-9", &id]).output() };
            }
        });
        Limit { ended, stopped }
    }

    /// Fails the test, and tells why, if the process was stopped. To be asked after its end was seen.
    pub fn is_kept(&self) {
        assert!(!self.stopped.load(Ordering::SeqCst), "the run took longer than {LIMIT:?}, so the test stopped it");
    }
}

/// What a process which was started wrote, at its end. The test fails at the LIMIT.
pub fn output_of(child: Child) -> Output {
    let limit = Limit::of(&child);
    let output = child.wait_with_output().unwrap();
    limit.is_kept();
    output
}
