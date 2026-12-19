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

#[cfg(unix)]
mod unix;

/// What may wait to be shown. Then the program has to wait, so one which
/// displays without end cannot fill up the memory.
const WAITING: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

impl Size {
    /// Some programs, and ConPTY, cannot do with nothing.
    fn at_least_one(self) -> Size {
        Size { columns: self.columns.max(1), rows: self.rows.max(1) }
    }
}

#[cfg(not(unix))]
impl From<Size> for portable_pty::PtySize {
    fn from(s: Size) -> portable_pty::PtySize {
        let s = s.at_least_one();
        portable_pty::PtySize { cols: s.columns, rows: s.rows, pixel_width: 0, pixel_height: 0 }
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
    resize: Box<dyn Fn(Size) -> io::Result<()> + Send>,
    writer: Box<dyn Write + Send>,
}

/// A program which was started in a pseudoterminal.
struct Started {
    reader: Box<dyn Read + Send>,
    open: Open,
    /// Waits until it has ended, and tells how.
    wait: Box<dyn FnOnce() -> End + Send>,
    kill: Box<dyn FnMut() + Send + Sync>,
}

/// A program in its terminal. Dropping this stops it.
pub struct Terminal {
    shared: Arc<Shared>,
    open: Arc<Mutex<Option<Open>>>,
    killer: Mutex<Box<dyn FnMut() + Send + Sync>>,
}

/// ConPTY. Elsewhere the pseudoterminal is opened here ([`unix`]): portable-pty marks its
/// descriptors to be closed in other programs only after it has opened them, and a program
/// which another thread starts in between gets them, so the output, and with it
/// [`Event::Ended`], waits until that program has ended too.
#[cfg(not(unix))]
fn started(command: Command, size: Size) -> io::Result<Started> {
    use portable_pty::{native_pty_system, CommandBuilder};
    fn failed(e: impl std::fmt::Display) -> io::Error {
        io::Error::other(e.to_string())
    }
    let pair = native_pty_system().openpty(size.into()).map_err(failed)?;
    let mut builder = CommandBuilder::new(&command.program);
    builder.args(&command.arguments);
    builder.cwd(&command.folder);
    builder.env("TERM", "xterm-256color");
    let mut child = pair.slave.spawn_command(builder).map_err(failed)?;
    // The output does not end as long as this is open.
    drop(pair.slave);
    let mut killer = child.clone_killer();
    let reader = pair.master.try_clone_reader().map_err(failed)?;
    let writer = pair.master.take_writer().map_err(failed)?;
    let master = pair.master;
    Ok(Started {
        reader,
        open: Open { resize: Box::new(move |s| master.resize(s.into()).map_err(failed)), writer },
        wait: Box::new(move || match child.wait() {
            Ok(s) => end(&s),
            Err(e) => End::Broken(e.to_string()),
        }),
        kill: Box::new(move || drop(killer.kill())),
    })
}

impl Terminal {
    /// `on_event` is called on another thread. Whoever gets the output has to
    /// tell with [`Terminal::seen`] that it was shown.
    pub fn start(command: Command, size: Size, mut on_event: impl FnMut(Event) + Send + 'static) -> io::Result<Terminal> {
        #[cfg(windows)]
        heed_ctrl_c();
        #[cfg(unix)]
        let Started { mut reader, open, wait, kill } = unix::started(command, size)?;
        #[cfg(not(unix))]
        let Started { mut reader, open, wait, kill } = started(command, size)?;
        let open = Arc::new(Mutex::new(Some(open)));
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
            let end = wait();
            // ConPTY tells the rest, and then ends the output.
            let last = locked(&terminal).take();
            drop(last);
            let _ = output.join();
            let Ok(mut on_event) = shown.join() else { return };
            let stopped = locked(&flow.flow).stopped;
            on_event(Event::Ended(if stopped { End::Stopped } else { end }));
        });
        Ok(Terminal { shared, open, killer: Mutex::new(kill) })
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
            Some(open) => (open.resize)(size),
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
            (&mut *locked(&self.killer))();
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

#[cfg(not(unix))]
fn end(status: &portable_pty::ExitStatus) -> End {
    /// `STATUS_CONTROL_C_EXIT`
    const CTRL_C: u32 = 0xC000_013A;
    match status.signal() {
        Some(s) if s.starts_with("Interrupt") => End::Stopped,
        Some(s) => End::Broken(s.to_string()),
        None if cfg!(windows) && status.exit_code() == CTRL_C => End::Stopped,
        None => End::Code(status.exit_code()),
    }
}
