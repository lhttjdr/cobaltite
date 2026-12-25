//! Where the time of one edit goes in the language server, phase by phase (`docs/execution/performance.md`,
//! "Language server: latency per edit"; `tools/ai-loop/lsp_latency.py` runs it):
//!
//! `lsp_phases FILE TEXT..`
//!
//! FILE is a program of a project with a `cobaltite.toml`; each TEXT is a file with a version of
//! its text, in the order the editor sends them. Each version is taken as the server's
//! `Analysis::new` and `Analysis::check` take it (`apps/cobaltite-lsp/src/analysis.rs`), with the
//! same calls of [`CobaltiteBackend`], each timed on its own:
//!
//! - `drop`: the parse and model of the version before, released as the server releases them
//!   when the text changes (on the backend's thread, before the next parse);
//! - `parse`: [`CobaltiteBackend::parse_again`], with what was kept of the version before;
//! - `model`: the semantic model of the parse (names, layouts, flow), made once a parse;
//! - `names`: what the names stand for, from the model ([`CobaltiteBackend::names`]);
//! - `index`: the programs, calls, copies, tables and messages of the file, from the model
//!   ([`CobaltiteBackend::index_parsed`]);
//! - `link`: the calls of the file checked alone ([`Backend::link`]), as before its project has
//!   been read.
//!
//! The server makes the model inside `index_parsed`; here `names` is asked first, twice, so that
//! the model and the names come apart. Each line of output is one JSON object, with `owners` and
//! `model`, hashes of what was found, to compare two builds (docs/execution/performance.md, "Language server:
//! the semantic model"); the last one gives
//! the memory (VmRSS and VmHWM of Linux). Nothing of the server itself is changed or called.

use std::path::{Path, PathBuf};
use std::time::Instant;

use cobaltite_api::Backend;
use cobaltite_backend::CobaltiteBackend;
use cobaltite_core::sources::canonical_name;

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

/// VmRSS and VmHWM of this process, in KB (0 where there is no `/proc`).
fn memory() -> (u64, u64) {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        text.lines().find(|l| l.starts_with(name)).and_then(|l| l.split_whitespace().nth(1)).and_then(|n| n.parse().ok()).unwrap_or(0)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

/// The folder above `file` with a `cobaltite.toml`.
fn root_of(file: &Path) -> PathBuf {
    file.ancestors().find(|d| d.join(cobaltite_project::FILE_NAME).is_file()).expect("a cobaltite.toml above the file").to_path_buf()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert!(args.len() >= 2, "usage: lsp_phases FILE TEXT..");
    let path = std::fs::canonicalize(&args[0]).expect("file");
    let project = cobaltite_project::Project::open(&root_of(&path)).expect("cobaltite.toml");
    let settings = project.settings_for(&path);
    // As the server names the file (`Server::take`, didOpen).
    let file = canonical_name(&path).to_string();
    let backend = CobaltiteBackend::new();
    let mut before = None;
    for (version, text) in args[1..].iter().enumerate() {
        let text = std::fs::read_to_string(text).expect("text");
        let lines = text.lines().count();
        let start = Instant::now();
        if let Some(id) = before.take() {
            backend.release(id);
            // Answered once the release before it is done: the worker does one thing at a time.
            let _ = backend.names(u64::MAX, &settings);
        }
        let drop_ms = ms(start);
        let start = Instant::now();
        let result = backend.parse_again(&file, text, &settings).expect("parse");
        let parse_ms = ms(start);
        let start = Instant::now();
        let names = backend.names(result.parse_id, &settings).expect("names");
        let model_and_names_ms = ms(start);
        let start = Instant::now();
        let again = backend.names(result.parse_id, &settings).expect("names");
        let names_ms = ms(start);
        drop(again);
        let start = Instant::now();
        let entry = backend.index_parsed(&result, &settings).expect("index");
        let index_ms = ms(start);
        let start = Instant::now();
        let linked: usize = backend.link(std::slice::from_ref(&file)).iter().map(|(_, m)| m.len()).sum();
        let link_ms = ms(start);
        let messages = result.messages.len() + names.messages.len() + linked;
        // The programs which the calls and tables are said to be in, as one number: two
        // versions of the index (code) which give the same have found the same.
        let owners = entry.calls.iter().map(|c| &c.caller).chain(entry.tables.iter().map(|t| &t.program));
        let owners = fnv(owners.flat_map(|s| s.bytes().chain([0])));
        // What the model gives, as one number: the names (definitions, uses, messages) and the
        // index entry without its timing row. Two versions of the code which give the same have
        // made the same model, as far as the server shows it (T0159).
        let shown = serde_json::to_string(&(
            (&names.definitions, &names.uses, &names.messages),
            (&entry.programs, &entry.calls, &entry.copies, &entry.skipped, &entry.tables, &entry.names),
        ))
        .expect("json");
        let model = fnv(shown.bytes());
        println!(
            "{{\"kind\":\"version\",\"version\":{version},\"lines\":{lines},\"valid\":{},\"drop_ms\":{drop_ms:.3},\"parse_ms\":{parse_ms:.3},\"model_ms\":{:.3},\"names_ms\":{names_ms:.3},\"index_ms\":{index_ms:.3},\"link_ms\":{link_ms:.3},\"messages\":{messages},\"programs\":{},\"calls\":{},\"tables\":{},\"owners\":\"{owners:016x}\",\"model\":\"{model:016x}\"}}",
            result.valid_input,
            (model_and_names_ms - names_ms).max(0.0),
            entry.programs.len(),
            entry.calls.len(),
            entry.tables.len(),
        );
        before = Some(result.parse_id);
    }
    let (rss, hwm) = memory();
    println!("{{\"kind\":\"memory\",\"rss_kb\":{rss},\"hwm_kb\":{hwm}}}");
}

/// FNV-1a of 64 bits.
fn fnv(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}
