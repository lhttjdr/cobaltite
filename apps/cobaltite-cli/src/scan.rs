//! Work on the files of a scan on several threads, in the order they were given.

use std::process::ExitCode;

/// Parsing recurses deeply, such as for a long chain of ELSE IF, and the stack of the first
/// thread is small on Windows.
pub const STACK_SIZE: usize = 64 * 1024 * 1024;

/// Works on the items `0..count` on `jobs` threads, each with a state of its own from `init`;
/// the items are taken from a shared counter. `each` sees what `work` gives for each item, in the
/// order of the items, on this thread; when it returns a code the work stops with that code.
/// An `init` which fails gives `usize::MAX` and its error to `each`.
pub fn on_threads<S, R: Send>(
    jobs: usize,
    count: usize,
    init: impl Fn() -> Result<S, (String, u8)> + Sync,
    work: impl Fn(&mut S, usize) -> R + Sync,
    mut each: impl FnMut(usize, Result<R, (String, u8)>) -> Option<ExitCode>,
) -> Option<ExitCode> {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::channel::<(usize, Result<R, (String, u8)>)>();
        for _ in 0..jobs {
            let (tx, next, stop) = (tx.clone(), &next, &stop);
            let (init, work) = (&init, &work);
            let run = move || {
                let mut state = match init() {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = tx.send((usize::MAX, Err(e)));
                        stop.store(true, Ordering::SeqCst);
                        return;
                    }
                };
                while !stop.load(Ordering::SeqCst) {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= count {
                        break;
                    }
                    let found = work(&mut state, i);
                    if tx.send((i, Ok(found))).is_err() {
                        break;
                    }
                }
            };
            if let Err(e) = std::thread::Builder::new().stack_size(STACK_SIZE).spawn_scoped(scope, run) {
                eprintln!("The threads could not start: {e}");
                stop.store(true, Ordering::SeqCst);
                return Some(ExitCode::from(3));
            }
        }
        drop(tx);
        let mut waiting = std::collections::BTreeMap::new();
        let mut due = 0;
        for (i, found) in rx {
            if i == usize::MAX {
                if let Some(code) = each(usize::MAX, found) {
                    stop.store(true, Ordering::SeqCst);
                    return Some(code);
                }
                continue;
            }
            waiting.insert(i, found);
            while let Some(found) = waiting.remove(&due) {
                let at = due;
                due += 1;
                if let Some(code) = each(at, found) {
                    stop.store(true, Ordering::SeqCst);
                    return Some(code);
                }
            }
        }
        None
    })
}
