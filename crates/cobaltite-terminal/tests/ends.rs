//! A program in a terminal ends when it ends, whatever else the process starts at the same time.
//!
//! The output of a pseudoterminal ends only when every copy of it is closed. A process which
//! another thread starts while the pseudoterminal is being opened must not get a copy, or the
//! output, and so [`Event::Ended`], waits until that process ends too.

#![cfg(target_os = "linux")]

use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cobaltite_terminal::{Command, End, Event, Size, Terminal};

/// How long the processes which the other threads start live.
const LONG: &str = "20";

/// Whether a process has a pseudoterminal open, which it can only have from this one: it is
/// started with no terminal of its own.
fn holds_a_terminal(child: &std::process::Child) -> bool {
    let Ok(fds) = std::fs::read_dir(format!("/proc/{}/fd", child.id())) else { return false };
    fds.flatten().any(|fd| std::fs::read_link(fd.path()).is_ok_and(|to| to.starts_with("/dev/pts/") || to.starts_with("/dev/ptmx")))
}

/// Many terminals, while other threads start processes all the time: none of those gets a copy of
/// a pseudoterminal, which would keep its output from ending as long as it lives.
#[test]
fn ends_while_others_are_started() {
    let busy = Arc::new(AtomicBool::new(true));
    let leaked = Arc::new(AtomicUsize::new(0));
    let starters: Vec<_> = (0..8)
        .map(|_| {
            let (busy, leaked) = (busy.clone(), leaked.clone());
            std::thread::spawn(move || {
                let mut children = Vec::new();
                let stop = |c: &mut std::process::Child| {
                    if holds_a_terminal(c) {
                        leaked.fetch_add(1, Ordering::Relaxed);
                    }
                    drop(c.kill().and_then(|_| c.wait()));
                };
                while busy.load(Ordering::Relaxed) {
                    let mut child = std::process::Command::new("sleep");
                    child.arg(LONG).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                    children.push(child.spawn().unwrap());
                    if children.len() > 64 {
                        children.drain(..32).for_each(|mut c| stop(&mut c));
                    }
                }
                children.into_iter().for_each(|mut c| stop(&mut c));
            })
        })
        .collect();
    let mut slowest = Duration::ZERO;
    let mut failed = None;
    for _ in 0..500 {
        let (tell, events) = channel();
        let command = Command { program: "true".into(), arguments: Vec::new(), folder: std::env::temp_dir() };
        let started = Instant::now();
        let terminal = Terminal::start(command, Size { columns: 80, rows: 24 }, move |e| drop(tell.send(e))).unwrap();
        let end = loop {
            match events.recv_timeout(Duration::from_secs(10)) {
                Ok(Event::Output(o)) => terminal.seen(o.len()),
                Ok(Event::Ended(end)) => break Some(end),
                Err(_) => break None,
            }
        };
        slowest = slowest.max(started.elapsed());
        if end != Some(End::Code(0)) {
            failed = Some(format!("{end:?} after {:?}", started.elapsed()));
            break;
        }
    }
    busy.store(false, Ordering::Relaxed);
    starters.into_iter().for_each(|s| s.join().unwrap());
    assert_eq!(failed, None);
    assert_eq!(leaked.load(Ordering::Relaxed), 0, "processes started by other threads got a copy of a pseudoterminal");
    assert!(slowest < Duration::from_secs(10), "{slowest:?}");
}
