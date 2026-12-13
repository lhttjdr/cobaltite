//! Runs a program in a pseudoterminal, for a terminal which is shown elsewhere,
//! such as in the window of the desktop application.
//!
//! The program behaves as it would in any terminal: the system echoes and edits
//! what is typed, and Ctrl+C interrupts it. The pseudoterminal is ConPTY on
//! Windows, and that of the system elsewhere.

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, ExitStatus, MasterPty, PtySize};

/// What may wait to be shown. Then the program has to wait, so one which
/// displays without end cannot fill up the memory.
const WAITING: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

impl From<Size> for PtySize {
    fn from(s: Size) -> PtySize {
        // Some programs, and ConPTY, cannot do with nothing.
        PtySize { cols: s.columns.max(1), rows: s.rows.max(1), pixel_width: 0, pixel_height: 0 }
    }
}

#[derive(Debug, Clone)]
pub struct Command {
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
    pub folder: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// What the terminal is to show, with its control sequences. Characters can
    /// be split between two of these.
    Output(Vec<u8>),
    /// Always the last one.
    Ended(End),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Code(u32),
    /// By [`Terminal::stop`], or with Ctrl+C.
    Stopped,
    /// Something else ended it: the name of the signal, or why that is not known.
    Broken(String),
}

#[derive(Default)]
struct Flow {
    /// What is to be shown next.
    waiting: Vec<u8>,
    /// How much was handed over, but not shown yet. Nothing else is handed over
    /// until then: many small pieces would take whoever shows them much longer,
    /// and anything else which is asked of it would have to wait for all of them.
    unseen: usize,
    /// Nobody wants to see more.
    stopped: bool,
    /// Nothing else will come.
    complete: bool,
}

#[derive(Default)]
struct Shared {
    flow: Mutex<Flow>,
    changed: Condvar,
}

impl Shared {
    fn wait_while(&self, condition: impl Fn(&Flow) -> bool) -> MutexGuard<'_, Flow> {
        self.changed.wait_while(locked(&self.flow), |f| condition(f)).unwrap_or_else(|e| e.into_inner())
    }
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What belongs to the pseudoterminal; gone once the program has ended.
struct Open {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
}

/// A program in its terminal. Dropping this stops it.
pub struct Terminal {
    shared: Arc<Shared>,
    open: Arc<Mutex<Option<Open>>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
}

fn failed(e: impl std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}

impl Terminal {
    /// `on_event` is called on another thread. Whoever gets the output has to
    /// tell with [`Terminal::seen`] that it was shown.
    pub fn start(command: Command, size: Size, mut on_event: impl FnMut(Event) + Send + 'static) -> io::Result<Terminal> {
        #[cfg(windows)]
        heed_ctrl_c();
        let pair = native_pty_system().openpty(size.into()).map_err(failed)?;
        let mut builder = CommandBuilder::new(&command.program);
        builder.args(&command.arguments);
        builder.cwd(&command.folder);
        builder.env("TERM", "xterm-256color");
        let mut child = pair.slave.spawn_command(builder).map_err(failed)?;
        // The output does not end as long as this is open.
        drop(pair.slave);
        let killer = child.clone_killer();
        let mut reader = pair.master.try_clone_reader().map_err(failed)?;
        let writer = pair.master.take_writer().map_err(failed)?;
        let open = Arc::new(Mutex::new(Some(Open { master: pair.master, writer })));
        let shared = Arc::new(Shared::default());

        let (flow, terminal) = (shared.clone(), open.clone());
        std::thread::spawn(move || {
            let reading = flow.clone();
            let output = std::thread::spawn(move || {
                let mut buffer = [0; 16 * 1024];
                // An error is how Linux tells that the program has ended.
                while let Ok(n @ 1..) = reader.read(&mut buffer) {
                    let mut f = reading.wait_while(|f| !f.stopped && f.waiting.len() >= WAITING);
                    // Still has to be read: Windows waits for that.
                    if !f.stopped {
                        f.waiting.extend_from_slice(&buffer[..n]);
                        reading.changed.notify_all();
                    }
                }
                locked(&reading.flow).complete = true;
                reading.changed.notify_all();
            });
            let showing = flow.clone();
            let shown = std::thread::spawn(move || loop {
                let mut f = showing.wait_while(|f| !f.stopped && (f.unseen > 0 || f.waiting.is_empty() && !f.complete));
                if f.stopped || f.waiting.is_empty() {
                    return on_event;
                }
                let output = std::mem::take(&mut f.waiting);
                f.unseen = output.len();
                drop(f);
                on_event(Event::Output(output));
            });
            let status = child.wait();
            // ConPTY tells the rest, and then ends the output.
            let last = locked(&terminal).take();
            drop(last);
            let _ = output.join();
            let Ok(mut on_event) = shown.join() else { return };
            let stopped = locked(&flow.flow).stopped;
            on_event(Event::Ended(match status {
                _ if stopped => End::Stopped,
                Ok(s) => end(&s),
                Err(e) => End::Broken(e.to_string()),
            }));
        });
        Ok(Terminal { shared, open, killer: Mutex::new(killer) })
    }

    /// Gives it what was typed. Does nothing if the program has ended.
    pub fn write(&self, typed: &[u8]) -> io::Result<()> {
        match &mut *locked(&self.open) {
            Some(open) => open.writer.write_all(typed).and_then(|_| open.writer.flush()),
            None => Ok(()),
        }
    }

    pub fn resize(&self, size: Size) -> io::Result<()> {
        match &*locked(&self.open) {
            Some(open) => open.master.resize(size.into()).map_err(failed),
            None => Ok(()),
        }
    }

    /// So many bytes of the output were shown.
    pub fn seen(&self, bytes: usize) {
        let mut f = locked(&self.shared.flow);
        f.unseen = f.unseen.saturating_sub(bytes);
        self.shared.changed.notify_all();
    }

    /// Ends the program, whatever it is doing. [`Event::Ended`] follows.
    pub fn stop(&self) {
        locked(&self.shared.flow).stopped = true;
        self.shared.changed.notify_all();
        // If it has ended, its number can be that of another one by now.
        if locked(&self.open).is_some() {
            let _ = locked(&self.killer).kill();
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Programs which are started in a process group of their own ignore Ctrl+C, and
/// so do those which they start. This ends that: what runs in a terminal has to
/// be interruptible, however the application itself was started.
#[cfg(windows)]
fn heed_ctrl_c() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }
    // SAFETY: without a handler, it only changes whether Ctrl+C is ignored.
    unsafe { SetConsoleCtrlHandler(None, 0) };
}

fn end(status: &ExitStatus) -> End {
    /// `STATUS_CONTROL_C_EXIT`
    const CTRL_C: u32 = 0xC000_013A;
    match status.signal() {
        Some(s) if s.starts_with("Interrupt") => End::Stopped,
        Some(s) => End::Broken(s.to_string()),
        None if cfg!(windows) && status.exit_code() == CTRL_C => End::Stopped,
        None => End::Code(status.exit_code()),
    }
}
