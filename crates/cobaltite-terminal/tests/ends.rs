//! A program in a terminal ends when it ends, whatever else the process starts at the same time.
//!
//! The output of a pseudoterminal ends only when every copy of it is closed. A process which
//! another thread starts while the pseudoterminal is being opened must not get a copy, or the
//! output, and so [`Event::Ended`], waits until that process ends too.

#![cfg(unix)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cobaltite_terminal::{Command, End, Event, Size, Terminal};

/// How long the processes which the other threads start live.
const LONG: &str = "20";

#[test]
fn ends_while_others_are_started() {
    let busy = Arc::new(AtomicBool::new(true));
    let starters: Vec<_> = (0..4)
        .map(|_| {
            let busy = busy.clone();
            std::thread::spawn(move || {
                let mut children = Vec::new();
                while busy.load(Ordering::Relaxed) {
                    children.push(std::process::Command::new("sleep").arg(LONG).spawn().unwrap());
                    if children.len() > 64 {
                        children.drain(..32).for_each(|mut c| drop(c.kill().and_then(|_| c.wait())));
                    }
                }
                children.into_iter().for_each(|mut c| drop(c.kill().and_then(|_| c.wait())));
            })
        })
        .collect();
    let mut slowest = Duration::ZERO;
    for _ in 0..200 {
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
            busy.store(false, Ordering::Relaxed);
            starters.into_iter().for_each(|s| s.join().unwrap());
            panic!("{end:?} after {:?}", started.elapsed());
        }
    }
    busy.store(false, Ordering::Relaxed);
    starters.into_iter().for_each(|s| s.join().unwrap());
    assert!(slowest < Duration::from_secs(10), "{slowest:?}");
}
