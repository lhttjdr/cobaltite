//! Doing the cases of one test on several threads, so that a test of many programs or files does
//! not take minutes alone. The test stays one test with the same cases and checks: only the time
//! changes. The results come back in the order of the cases, so that its messages are as before.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// How many threads: COBALTITE_TEST_JOBS if it is set, else as many as the machine has, at most 16,
/// as other tests run at the same time.
pub fn jobs() -> usize {
    std::env::var("COBALTITE_TEST_JOBS")
        .ok()
        .and_then(|j| j.parse().ok())
        .filter(|j| *j > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(16))
}

/// What `work` gives for each case, in the order of `cases`. Each thread first makes its own state
/// with `start`, such as a parser, which cannot go from one thread to another; `work` then takes the
/// cases one after another. A panic in a thread is a panic of the test.
pub fn each<C: Sync, S, R: Send>(cases: &[C], start: impl Fn() -> S + Sync, work: impl Fn(&mut S, &C) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<R>>> = cases.iter().map(|_| Mutex::new(None)).collect();
    let threads = jobs().min(cases.len()).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                std::thread::Builder::new()
                    // As much stack as the thread of a test gets, or more: parsing goes deep.
                    .stack_size(64 << 20)
                    .spawn_scoped(scope, || {
                        let mut state = start();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(case) = cases.get(i) else { break };
                            *results[i].lock().unwrap() = Some(work(&mut state, case));
                        }
                    })
                    .unwrap()
            })
            .collect();
        for h in handles {
            if let Err(panic) = h.join() {
                std::panic::resume_unwind(panic);
            }
        }
    });
    results.into_iter().map(|r| r.into_inner().unwrap().expect("each case has a result")).collect()
}
