//! The programs of mf_hostfd/cases.rs in the interpreter: HOSTFD of Micro Focus, the record area of a file
//! which is there only while the file is open (HRCDRHCDIR8S).
//!
//! The same programs run here in the interpreter, and translated to Java in crates/cobaltite-java/tests/mf_hostfd.rs:
//! `ran_in` of the file which has this one as a module runs them.

use std::time::Duration;

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

#[path = "mf_hostfd/cases.rs"]
mod cases;

pub struct Ran {
    /// What it displayed, each line after a space.
    pub out: String,
    /// The text with which it ended, if it did not end well, or why it was refused when lowered.
    pub ended: Option<String>,
    /// The points which it reached and accepted.
    pub noticed: Vec<String>,
}

/// A run of these sources, which are compiled on their own, in the folder `dir`, for which `@` stands.
pub fn ran_in(dir: &std::path::Path, sources: &[String], syntax: &str, levels: &[&str]) -> Ran {
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(if cfg!(windows) { Platform::Windows } else { Platform::Unix });
    rules.syntax = Some(syntax.to_string());
    levels.iter().for_each(|level| rules.unspecified.take(level).unwrap());
    let sources: Vec<String> = sources.iter().map(|s| s.replace('@', &dir.display().to_string())).collect();
    let (done, result) = std::sync::mpsc::channel();
    let all = sources.join("\n");
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(move || {
            let rules = std::sync::Arc::new(rules);
            let lowered = sources
                .iter()
                .map(|source| {
                    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(source);
                    assert!(results.valid, "{:?}\n{source}", results.errors);
                    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
                    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| {
                        e.iter().map(|e| e.text.clone()).collect::<Vec<_>>().join("\n")
                    })
                })
                .collect::<Result<Vec<_>, _>>();
            let programs = match lowered {
                Ok(all) => cobaltite_ir::join(all),
                Err(text) => {
                    let _ = done.send(Ran { out: String::new(), ended: Some(text), noticed: Vec::new() });
                    return;
                }
            };
            let mut out = Vec::new();
            let ended = match run(&programs, &mut out, &mut Vec::new()) {
                Ok(_) => None,
                Err(Failure::Program { text, .. }) => Some(text),
                Err(_) => Some("another failure".into()),
            };
            let noticed = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
            let out = String::from_utf8(out).unwrap().lines().map(str::trim_end).collect::<Vec<_>>().join(" ");
            let _ = done.send(Ran { out, ended, noticed });
        })
        .unwrap();
    // A panic in the thread ends the channel; its text is shown before.
    result.recv_timeout(Duration::from_secs(300)).unwrap_or_else(|e| panic!("the run did not end well or in time ({e}):\n{all}"))
}
