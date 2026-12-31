//! Other programs, none of which can hold the service for ever.

use std::io::{Error, Read, Result, Write};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// Runs a program with its input, and ends it when it takes longer than it may.
pub fn output(command: &mut Command, input: &[u8], longest: Duration) -> Result<Output> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Beside each other: a program which writes much before it reads would wait for ever otherwise. One which does not read
    // its input is no fault.
    if let Some(mut to) = child.stdin.take() {
        let input = input.to_vec();
        std::thread::spawn(move || drop(to.write_all(&input)));
    }
    let read = |from: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut from) = from {
                let _ = from.read_to_end(&mut bytes);
            }
            bytes
        })
    };
    let out = read(child.stdout.take().map(|o| Box::new(o) as _));
    let err = read(child.stderr.take().map(|o| Box::new(o) as _));
    let begun = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            let bytes = |t: std::thread::JoinHandle<Vec<u8>>| t.join().unwrap_or_default();
            return Ok(Output {
                status,
                stdout: bytes(out),
                stderr: bytes(err),
            });
        }
        if begun.elapsed() > longest {
            child.kill()?;
            child.wait()?;
            return Err(Error::other(format!(
                "it took more than {} seconds",
                longest.as_secs()
            )));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_has_its_time() {
        let sh = |words: &str| {
            let mut command = Command::new("sh");
            command.args(["-c", words]);
            command
        };
        let done = output(
            &mut sh("cat; echo b >&2; exit 3"),
            b"a",
            Duration::from_secs(20),
        )
        .unwrap();
        assert_eq!(
            (done.status.code(), &done.stdout[..], &done.stderr[..]),
            (Some(3), &b"a"[..], &b"b\n"[..])
        );
        let begun = Instant::now();
        let refused = output(&mut sh("exec sleep 60"), b"", Duration::from_secs(1)).unwrap_err();
        assert_eq!(refused.to_string(), "it took more than 1 seconds");
        assert!(begun.elapsed() < Duration::from_secs(20));
    }
}
