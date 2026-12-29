//! Files of Micro Focus whose name starts another process (パイプの設定, BKFHFHNAMES012 of Visual COBOL 2.3 Update 2;
//! "Setting Up Pipes" of fhname, Net Express 3.0 to 5.1 and Server Express 1.0 to 5.1): `>` and a command writes to
//! the standard input of the command (BKFHFHNAMES013), `<` and a command reads its standard output (BKFHFHNAMES014),
//! `|` and a command does both (BKFHFHNAMES015).
//!
//! On UNIX the command is one of the shell, as the pages of COBOL 3.2 tell that such a pipe "is set up using the UNIX
//! popen() library routine" (ch 11, p. 51 of B2433-90044; 2.3.6.1 of fhname, Object COBOL 4.1). The rest is that of
//! popen() and pclose() too: the command has the standard streams and the environment of the run but for the pipe, and
//! CLOSE closes the pipe and waits until the command has ended. Where the run keeps what is displayed, as for `run --json`, what
//! the command writes is kept too, see [`keep_output`].

use std::cell::Cell;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use cobaltite_rules::unspecified::Policy;

use crate::files::OpenMode;

/// Which way the records go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// `<`: the program reads what the command writes.
    Input,
    /// `>`: the command reads what the program writes.
    Output,
    /// `|`: both.
    Both,
}

/// What a name which starts a process tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pipe {
    pub way: Way,
    /// What follows the first character of the name.
    pub command: OsString,
    /// The environment variables which the program has set, which the command has as well.
    pub variables: Vec<(OsString, OsString)>,
}

/// Whether a name, or the value of an environment variable, is one of a pipe.
pub(crate) fn is_pipe(name: &str) -> bool {
    name.starts_with(['<', '>', '|'])
}

impl Pipe {
    /// That of a name for which [`is_pipe`] holds; `None` if there is no command after its first character.
    pub(crate) fn of(name: &str) -> Option<Pipe> {
        let way = match name.as_bytes().first()? {
            b'<' => Way::Input,
            b'>' => Way::Output,
            _ => Way::Both,
        };
        let command = &name[1..];
        (!command.trim().is_empty()).then(|| Pipe { way, command: command.into(), variables: Vec::new() })
    }

    /// Why the file `name` cannot be opened on it in this mode, if it cannot: "ファイルは、出力用に開く必要があります"
    /// (BKFHFHNAMES013), for input (BKFHFHNAMES014), for input-output (BKFHFHNAMES015). OPEN EXTEND of an output pipe is
    /// OPEN OUTPUT (2.3.6.1 of fhname, Object COBOL 4.1). No page tells what another mode does: the point UFI019, which
    /// has no recorded value.
    pub(crate) fn refused_mode(&self, name: &str, mode: OpenMode, policy: &Policy) -> Option<String> {
        let (needed, is_possible) = match self.way {
            Way::Input => ("INPUT (BKFHFHNAMES014)", mode == OpenMode::Input),
            Way::Output => ("OUTPUT (BKFHFHNAMES013)", matches!(mode, OpenMode::Output | OpenMode::Extend)),
            Way::Both => ("I-O (BKFHFHNAMES015)", mode == OpenMode::Both),
        };
        let mode = match mode {
            OpenMode::Input => "INPUT",
            OpenMode::Output => "OUTPUT",
            OpenMode::Both => "I-O",
            OpenMode::Extend => "EXTEND",
        };
        let place = format!("not supported: OPEN {mode} of the file {name}, whose name starts the command{}, for which it has to be opened {needed}", self.shown());
        (!is_possible).then(|| decide("UFI019", policy, &place).err()).flatten()
    }

    fn shown(&self) -> String {
        let command = self.command.to_string_lossy();
        format!(" {}", command.trim())
    }
}

/// The value at a point, with its warning, or why it is refused at `place`.
fn decide(code: &str, policy: &Policy, place: &str) -> Result<&'static str, String> {
    crate::running::decide(code, policy).noted().map_err(|r| r.with(place))
}

#[cfg(unix)]
const SHELL: &str = "/bin/sh";
#[cfg(not(unix))]
const SHELL: &str = "sh";

/// A write to a command which has ended has to give an error, not to end the run: Rust ignores SIGPIPE when it starts
/// a program, but the `main` of a compiled program is not one of Rust. `Command` gives the command the usual one.
#[cfg(unix)]
fn ignore_broken_pipes() {
    extern "C" {
        fn signal(signal: i32, handler: usize) -> usize;
    }
    const SIGPIPE: i32 = 13;
    const SIG_IGN: usize = 1;
    // SAFETY: the signature is that of signal() of POSIX, whose handlers are addresses, and SIG_IGN is 1.
    unsafe { signal(SIGPIPE, SIG_IGN) };
}

#[cfg(not(unix))]
fn ignore_broken_pipes() {}

thread_local! {
    /// Whether the runs of this thread keep what the commands write: how many of [`keep_output`] are there.
    static KEEPS: Cell<usize> = const { Cell::new(0) };
}

/// While it is there, what a command writes to the standard output, where that is no pipe, and to the standard error is kept, and
/// goes at CLOSE to where DISPLAY writes: for a run on this thread whose output is not that of the process.
pub struct KeepsOutput(());

pub fn keep_output() -> KeepsOutput {
    KEEPS.set(KEEPS.get() + 1);
    KeepsOutput(())
}

impl Drop for KeepsOutput {
    fn drop(&mut self) {
        KEEPS.set(KEEPS.get() - 1);
    }
}

/// A file without a name for what a command writes. It is no pipe, as nobody would read that while the command runs, and a
/// process which the command leaves behind could keep a pipe open.
fn kept_file() -> io::Result<File> {
    static FILES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    loop {
        let n = FILES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("cobaltite-command-{}-{n}", std::process::id()));
        let mut options = File::options();
        options.read(true).append(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        match options.open(&path) {
            Ok(file) => {
                std::fs::remove_file(&path)?;
                return Ok(file);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

/// The variable which the user can set to the longest time, in seconds, which a READ of a two-way pipe waits for its command.
/// Without it a READ waits as long as the command runs.
const WAIT: &str = "COBALTITE_PIPE_WAIT";
/// How long such a READ waits before a warning, 30 seconds if it is not set: for the tests.
const WARNING: &str = "COBALTITE_PIPE_WARNING";

/// The seconds of a variable, if it is set.
fn seconds(variable: &str) -> Result<Option<Duration>, String> {
    let Some(value) = std::env::var_os(variable) else { return Ok(None) };
    let value = value.to_string_lossy();
    let is_number = value.len() <= 9 && value.bytes().all(|b| b.is_ascii_digit());
    match value.parse::<u64>() {
        Ok(seconds) if is_number && seconds > 0 => Ok(Some(Duration::from_secs(seconds))),
        _ => Err(format!("as {variable} is {value}, which is no number of seconds from 1 on")),
    }
}

/// What the command of a two-way pipe has written and the program has not read yet. A thread takes it, so that a command which
/// writes as it reads does not wait for the program while that waits for it in a WRITE.
#[derive(Default)]
struct Ahead {
    bytes: VecDeque<u8>,
    /// The command writes no more, or its output cannot be read.
    end: Option<Result<(), ErrorKind>>,
    /// The program is in a WRITE.
    is_writing: bool,
    /// The file is closed.
    is_closed: bool,
}

#[derive(Default)]
struct Reader {
    ahead: Mutex<Ahead>,
    changed: Condvar,
}

impl Reader {
    /// While the program is in no WRITE, no more is taken ahead than this, so that a command which writes without an end waits.
    const MOST: usize = 1 << 20;

    fn start(output: ChildStdout) -> io::Result<Arc<Reader>> {
        let reader = Arc::new(Reader::default());
        let its = reader.clone();
        std::thread::Builder::new().name("pipe".into()).spawn(move || its.take(output))?;
        Ok(reader)
    }

    fn ahead(&self) -> MutexGuard<'_, Ahead> {
        self.ahead.lock().expect("no thread fails while it has this")
    }

    fn change(&self, change: impl FnOnce(&mut Ahead)) {
        change(&mut self.ahead());
        self.changed.notify_all();
    }

    /// Until the end of the output, or the first of it after CLOSE. The pipe is closed then, by which the command ends which
    /// writes more.
    fn take(&self, mut output: ChildStdout) {
        let mut taken = vec![0; 1 << 16];
        loop {
            let waits = |a: &mut Ahead| a.bytes.len() >= Self::MOST && !a.is_writing && !a.is_closed;
            if self.changed.wait_while(self.ahead(), waits).expect("no thread fails while it has this").is_closed {
                return;
            }
            let end = match output.read(&mut taken) {
                Ok(0) => Ok(()),
                Ok(n) => {
                    self.change(|a| a.bytes.extend(&taken[..n]));
                    continue;
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => Err(e.kind()),
            };
            return self.change(|a| a.end = Some(end));
        }
    }
}

/// The output of a command.
enum Output {
    Pipe(ChildStdout),
    /// That of a two-way pipe.
    Read(Arc<Reader>),
}

/// What CLOSE of a pipe came to.
pub(crate) struct Ended {
    /// Why the run is refused.
    pub(crate) refusal: Option<String>,
    /// What was kept of the standard output and of the standard error of the command, see [`keep_output`].
    pub(crate) written: [Vec<u8>; 2],
}

/// A command which is running for a file which is open.
pub(crate) struct Process {
    child: Child,
    input: Option<ChildStdin>,
    output: Option<Output>,
    /// See [`keep_output`].
    kept: [Option<File>; 2],
    /// How long a READ of a two-way pipe waits, see [`WAIT`].
    wait: Option<Duration>,
    /// When it warns, until it did once, see [`WARNING`].
    warning: Option<Duration>,
    /// Why the run ends at the last READ.
    refusal: Option<String>,
    /// How many bytes were read, for the position.
    read: u64,
    /// A record could not be written, as the command had ended (HRERRHRERR18).
    pub(crate) is_broken: bool,
    /// The name of the file, and the command, for messages.
    name: String,
    command: String,
    policy: Policy,
    /// The program whose OPEN started it.
    pub(crate) opener: usize,
}

impl Process {
    /// Starts it for the file `name`, or tells why it cannot be.
    pub(crate) fn start(name: &str, pipe: &Pipe, policy: &Policy) -> Result<Process, String> {
        ignore_broken_pipes();
        let shown = pipe.shown();
        let cannot = |why: String| format!("not supported: the file {name}, {why}");
        let (wait, warning) = match pipe.way {
            Way::Both => (seconds(WAIT).map_err(cannot)?, Some(seconds(WARNING).map_err(cannot)?.unwrap_or(Duration::from_secs(30)))),
            _ => (None, None),
        };
        let not_started = |e: io::Error| cannot(format!("as {SHELL}, which has to start its command{shown}, cannot be started: {e}"));
        let mut command = Command::new(SHELL);
        command.arg("-c").arg(&pipe.command).envs(pipe.variables.iter().map(|(n, v)| (n, v)));
        if let Some(folder) = crate::current_folder::changed() {
            command.current_dir(folder);
        }
        if pipe.way != Way::Output {
            command.stdout(Stdio::piped());
        }
        if pipe.way != Way::Input {
            command.stdin(Stdio::piped());
        }
        let mut kept = [None, None];
        if KEEPS.get() > 0 {
            let to = |kept: &mut Option<File>| -> io::Result<Stdio> { Ok(kept.insert(kept_file()?).try_clone()?.into()) };
            if pipe.way == Way::Output {
                command.stdout(to(&mut kept[0]).map_err(not_started)?);
            }
            command.stderr(to(&mut kept[1]).map_err(not_started)?);
        }
        let mut child = command.spawn().map_err(not_started)?;
        let input = child.stdin.take();
        let output = match child.stdout.take() {
            Some(output) if pipe.way == Way::Both => match Reader::start(output) {
                Ok(reader) => Some(Output::Read(reader)),
                Err(e) => {
                    drop(input);
                    let _ = child.wait();
                    return Err(not_started(e));
                }
            },
            output => output.map(Output::Pipe),
        };
        Ok(Process { child, input, output, kept, wait, warning, refusal: None, read: 0, is_broken: false, name: name.into(), command: shown, policy: policy.clone(), opener: crate::running::running() })
    }

    /// After READ: why the run ends at it.
    pub(crate) fn take_refusal(&mut self) -> Option<String> {
        self.refusal.take()
    }

    /// Before a READ of a two-way pipe waits on, after `waited`: how long until it has something to tell, without an end if that is
    /// `None`. A command can be slow, or wait for the end of its input itself, as sort does, which nothing tells apart. So a
    /// READ only warns, once, and only the time which the user sets ends it.
    fn wait_on(&mut self, waited: Duration) -> io::Result<Option<Duration>> {
        let silent = |after: Duration| format!("the command{} of the file {} has written nothing for {} seconds", self.command, self.name, after.as_secs());
        if let Some(wait) = self.wait.filter(|wait| waited >= *wait) {
            self.refusal = Some(format!("reading {}: {}, the longest time which {WAIT} allows", self.name, silent(wait)));
            return Err(ErrorKind::TimedOut.into());
        }
        // One which has all its input waits for no end of it.
        let mut warning = self.warning.filter(|_| self.input.is_some());
        if let Some(after) = warning.filter(|after| waited >= *after) {
            eprintln!(
                "warning: {}; it may wait for the end of its input, which the marker X\"1A\" gives (BKFHFHNAMES015; on UNIX with UFI021=unguaranteed)",
                silent(after)
            );
            (self.warning, warning) = (None, None);
        }
        Ok([self.wait, warning].into_iter().flatten().min().map(|next| next - waited))
    }

    pub(crate) fn position(&self) -> u64 {
        self.read
    }

    /// WRITE of a record of only x"1A" to a two-way pipe: the page ends the input of the command with one, as "ファイルの
    /// 終わりマーカー" (BKFHFHNAMES015), in an example for Windows; none tells what it does on UNIX, the point UFI021. Its
    /// value `ends-input`: the record is not written, and the command has no more input.
    pub(crate) fn end_input(&mut self) -> Result<(), String> {
        let place = format!(
            "not supported: writing the end-of-file marker x\"1A\" to the file {}, whose name starts the command{}",
            self.name, self.command
        );
        decide("UFI021", &self.policy, &place)?;
        self.input = None;
        Ok(())
    }

    /// REWRITE on a two-way pipe, the point UFI022, which has no recorded value.
    pub(crate) fn refused_rewrite(&self) -> String {
        let place = format!("not supported: REWRITE of a record of the file {}, whose name starts the command{}", self.name, self.command);
        decide("UFI022", &self.policy, &place).err().unwrap_or(place)
    }

    /// CLOSE: ends the input of the command, takes no more of its output and waits for its end. Why the run is refused
    /// then, if it is: no page tells the status of CLOSE for a command which failed, the point UFI020, whose value
    /// `ignored` has the status 00. No failure of the command are the end by the closed pipe, where the program did not
    /// read all (`at_end` is not set), and what came after a write which told of the broken pipe.
    pub(crate) fn end(mut self, at_end: bool) -> io::Result<Ended> {
        let reads = self.output.is_some();
        self.input = None;
        if let Some(Output::Read(reader)) = self.output.take() {
            reader.change(|a| a.is_closed = true);
        }
        let status = self.child.wait()?;
        let mut written = [Vec::new(), Vec::new()];
        for (file, bytes) in self.kept.iter_mut().zip(&mut written) {
            if let Some(file) = file {
                file.seek(SeekFrom::Start(0))?;
                file.read_to_end(bytes)?;
            }
        }
        if status.success() || self.is_broken || !at_end && reads && by_closed_pipe(status) {
            return Ok(Ended { refusal: None, written });
        }
        let place = format!(
            "not supported: closing the file {}, whose command{}, which has done its work and does it again when the program is run again, ended with {}",
            self.name,
            self.command,
            told(status)
        );
        Ok(Ended { refusal: decide("UFI020", &self.policy, &place).err(), written })
    }
}

/// The end by SIGPIPE: of the command itself where the shell became it, or as the shell tells it.
fn by_closed_pipe(status: ExitStatus) -> bool {
    signal_of(status) == Some(13) || status.code() == Some(128 + 13)
}

#[cfg(unix)]
fn signal_of(status: ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

#[cfg(not(unix))]
fn signal_of(_: ExitStatus) -> Option<i32> {
    None
}

/// How a command ended which failed. The end by a signal has the number which the shell gives it, as the shell and the
/// command can be one process or two.
fn told(status: ExitStatus) -> String {
    match status.code().or_else(|| signal_of(status).map(|s| 128 + s)) {
        Some(code) => format!("the exit code {code}"),
        None => "no exit code".into(),
    }
}

impl Read for Process {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = match &mut self.output {
            None => 0,
            Some(Output::Pipe(output)) => output.read(buf)?,
            Some(Output::Read(reader)) => {
                let reader = reader.clone();
                let since = Instant::now();
                let mut ahead = reader.ahead();
                while ahead.bytes.is_empty() && ahead.end.is_none() {
                    ahead = match self.wait_on(since.elapsed())? {
                        None => reader.changed.wait(ahead).expect("no thread fails while it has this"),
                        Some(left) => reader.changed.wait_timeout(ahead, left).expect("no thread fails while it has this").0,
                    };
                }
                if let (true, Some(Err(e))) = (ahead.bytes.is_empty(), ahead.end) {
                    return Err(e.into());
                }
                let n = ahead.bytes.read(buf)?;
                drop(ahead);
                reader.changed.notify_all();
                n
            }
        };
        self.read += n as u64;
        Ok(n)
    }
}

impl Write for Process {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let writing = |is_writing: bool| {
            if let Some(Output::Read(reader)) = &self.output {
                reader.change(|a| a.is_writing = is_writing);
            }
        };
        let written = match &mut self.input {
            Some(input) if !self.is_broken => {
                writing(true);
                let written = input.write(buf);
                writing(false);
                written
            }
            _ => Err(ErrorKind::BrokenPipe.into()),
        };
        if written.as_ref().is_err_and(|e| e.kind() == ErrorKind::BrokenPipe) {
            self.is_broken = true;
        }
        written
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
