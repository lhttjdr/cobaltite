//! Measures what a language server does after each change to a file:
//! `change_speed FILE..` (a made up one is written by `parse_speed generate`).

use std::time::Instant;

use cobaltite_api::{Backend, ParserSettings};
use cobaltite_backend::CobaltiteBackend;

fn main() {
    let files: Vec<String> = std::env::args().skip(1).collect();
    let backend = CobaltiteBackend::new();
    for preprocessing in [false, true] {
        let settings = ParserSettings { preprocessing, ..Default::default() };
        for file in &files {
            let text = cobaltite_core::util::read_source_file(std::path::Path::new(file)).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            for is_new in [true, false] {
                let mut best = [f64::MAX; 4];
                for n in 0..5 {
                    // Another statement each time, in the last third.
                    let mut lines = lines.clone();
                    let from = lines.len() * 2 / 3 + n;
                    if let Some(i) = lines[from..].iter().position(|l| l.ends_with('.')) {
                        lines.insert(from + i + 1, "           CONTINUE.");
                    }
                    if is_new {
                        backend.forget(file);
                    }
                    let start = Instant::now();
                    let r = backend.parse_again(file, lines.join("\n"), &settings).unwrap();
                    let parsed = start.elapsed().as_secs_f64();
                    let entry = backend.index_parsed(&r, &settings).unwrap();
                    let indexed = start.elapsed().as_secs_f64();
                    let names = backend.names(r.parse_id, &settings).unwrap();
                    let all = start.elapsed().as_secs_f64();
                    drop((entry, names));
                    backend.release(r.parse_id);
                    for (b, t) in best.iter_mut().zip([parsed, indexed - parsed, all - indexed, all]) {
                        *b = b.min(t);
                    }
                }
                let [parse, index, names, all] = best;
                let what = if is_new { "opened" } else { "after a change" };
                println!("{file}, preprocessing {preprocessing}, {what}: parse {parse:.3} s, index {index:.3} s, names {names:.3} s, all {all:.3} s");
            }
        }
    }
}
