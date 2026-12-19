//! The pseudoterminal of the system, opened so that no other program gets it.
//!
//! The output of a pseudoterminal ends when the last copy of its other side, which the
//! program has, is closed. Both sides are opened with `O_CLOEXEC`, so that a program which
//! another thread of this process starts meanwhile, such as a compiler, does not get a copy:
//! marking them afterwards, as `openpty` needs, leaves a moment in which it would, and then
//! [`Event::Ended`](crate::Event::Ended) waits until that program has ended as well.

use std::ffi::{CStr, CString};
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{ExitStatus, Stdio};

use crate::{Command, End, Open, Size, Started};

fn checked(result: libc::c_int) -> io::Result<libc::c_int> {
    match result {
        -1 => Err(io::Error::last_os_error()),
        r => Ok(r),
    }
}

/// The master side and the other side, which the program gets.
fn open(size: Size) -> io::Result<(File, File)> {
    let flags = libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC;
    // SAFETY: a path which ends with NUL; the descriptor is owned from here on.
    let master = unsafe { File::from_raw_fd(checked(libc::open(c"/dev/ptmx".as_ptr(), flags))?) };
    // SAFETY: a descriptor of the master side.
    checked(unsafe { libc::grantpt(master.as_raw_fd()) })?;
    checked(unsafe { libc::unlockpt(master.as_raw_fd()) })?;
    let name = other_side(&master)?;
    // SAFETY: a path which ends with NUL; the descriptor is owned from here on.
    let slave = unsafe { File::from_raw_fd(checked(libc::open(name.as_ptr(), flags))?) };
    resize(&master, size)?;
    Ok((master, slave))
}

/// The path of the other side.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn other_side(master: &File) -> io::Result<CString> {
    let mut name = [0 as libc::c_char; 128];
    // SAFETY: the buffer is as long as is said.
    let failed = unsafe { libc::ptsname_r(master.as_raw_fd(), name.as_mut_ptr(), name.len()) };
    if failed != 0 {
        return Err(io::Error::from_raw_os_error(failed));
    }
    // SAFETY: ptsname_r ends it with NUL.
    Ok(unsafe { CStr::from_ptr(name.as_ptr()) }.to_owned())
}

/// The path of the other side. `ptsname` keeps it where the next call puts its own.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn other_side(master: &File) -> io::Result<CString> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: a descriptor of the master side; what comes back is copied before the lock is let go.
    let name = unsafe { libc::ptsname(master.as_raw_fd()) };
    if name.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: not null, and ended with NUL.
    Ok(unsafe { CStr::from_ptr(name) }.to_owned())
}

fn resize(master: &File, size: Size) -> io::Result<()> {
    let size = size.at_least_one();
    let window = libc::winsize { ws_row: size.rows, ws_col: size.columns, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: a descriptor of the master side, and the size which TIOCSWINSZ reads.
    checked(unsafe { libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ as _, &window) }).map(drop)
}

/// The program, with the other side as its terminal: in a session of its own, as a shell
/// starts one, so that Ctrl+C and the end of the terminal reach what it starts too.
fn spawn(command: &Command, slave: &File) -> io::Result<std::process::Child> {
    let mut program = std::process::Command::new(&command.program);
    program.args(&command.arguments).current_dir(&command.folder).env("TERM", "xterm-256color");
    // These copies are closed in the program as well, once it has them as 0, 1 and 2.
    program.stdin(Stdio::from(slave.try_clone()?)).stdout(Stdio::from(slave.try_clone()?)).stderr(Stdio::from(slave.try_clone()?));
    // SAFETY: only calls which can be made between fork and exec.
    unsafe {
        program.pre_exec(|| {
            for signal in [libc::SIGCHLD, libc::SIGHUP, libc::SIGINT, libc::SIGQUIT, libc::SIGTERM, libc::SIGALRM] {
                libc::signal(signal, libc::SIG_DFL);
            }
            let mut none: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut none);
            libc::sigprocmask(libc::SIG_SETMASK, &none, std::ptr::null_mut());
            checked(libc::setsid())?;
            // Without it, the program is not told when the size changes.
            checked(libc::ioctl(0, libc::TIOCSCTTY as _, 0))?;
            Ok(())
        });
    }
    program.spawn()
}

pub(crate) fn started(command: Command, size: Size) -> io::Result<Started> {
    let (master, slave) = open(size)?;
    let mut child = spawn(&command, &slave)?;
    // The output does not end as long as this is open.
    drop(slave);
    let id = child.id() as libc::pid_t;
    let reader = Box::new(master.try_clone()?);
    let writer = Box::new(master.try_clone()?);
    Ok(Started {
        reader,
        open: Open { resize: Box::new(move |s| resize(&master, s)), writer },
        wait: Box::new(move || match child.wait() {
            Ok(status) => end(status),
            Err(e) => End::Broken(e.to_string()),
        }),
        // As when a terminal is closed: it ends the program, unless the program handles it.
        kill: Box::new(move || {
            // SAFETY: the program has not been waited for, so the number is still its own.
            unsafe { libc::kill(id, libc::SIGHUP) };
        }),
    })
}

fn end(status: ExitStatus) -> End {
    match (status.code(), status.signal()) {
        (Some(code), _) => End::Code(code as u32),
        (None, Some(libc::SIGINT)) => End::Stopped,
        (None, Some(signal)) => End::Broken(name_of(signal)),
        (None, None) => End::Broken(status.to_string()),
    }
}

/// As the system names it, such as "Segmentation fault".
fn name_of(signal: libc::c_int) -> String {
    // SAFETY: what comes back is copied at once.
    let name = unsafe { libc::strsignal(signal) };
    match name.is_null() {
        true => format!("signal {signal}"),
        // SAFETY: not null, and ended with NUL.
        false => unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opened with it, not marked afterwards: nothing in between could hand them on.
    #[test]
    fn both_sides_are_closed_in_other_programs() {
        let (master, slave) = open(Size { columns: 80, rows: 24 }).unwrap();
        for side in [&master, &slave] {
            // SAFETY: a descriptor which is open.
            let flags = unsafe { libc::fcntl(side.as_raw_fd(), libc::F_GETFD) };
            assert!(flags != -1 && flags & libc::FD_CLOEXEC != 0, "{flags}");
        }
    }

    #[test]
    fn signals_end_it() {
        assert_eq!(end(ExitStatus::from_raw(3 << 8)), End::Code(3));
        assert_eq!(end(ExitStatus::from_raw(libc::SIGINT)), End::Stopped);
        assert!(matches!(end(ExitStatus::from_raw(libc::SIGSEGV)), End::Broken(n) if !n.is_empty()));
    }
}
