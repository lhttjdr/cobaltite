//! The programs of crates/cobaltite-interp/tests/mf_record_locks/cases.rs in Java, which has the same results, refusals and points as the interpreter:
//! locks for single records between two files of a run unit of Micro Focus (HRLHLHPDFB03, BKFHFHSHAFS008, BKFHFHSHAFS012).
//!
//! Each run has a limit, that of `common`, as a READ which waited for a lock would never end.

use cobaltite_semantics::{Dialect, Platform, Rules};

mod common;

#[path = "../../cobaltite-interp/tests/mf_record_locks/cases.rs"]
mod cases;

pub struct Ran {
    /// What it displayed, each line after a space.
    pub out: String,
    /// The text with which it ended, if it did not end well.
    pub ended: Option<String>,
    /// The points which it reached and accepted.
    pub noticed: Vec<String>,
}

/// A run of these sources, which are translated together, in the folder `dir`, for which `@` stands.
pub fn ran_in(dir: &std::path::Path, sources: &[String], syntax: &str, levels: &[&str]) -> Ran {
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(if cfg!(windows) { Platform::Windows } else { Platform::Unix });
    rules.syntax = Some(syntax.to_string());
    levels.iter().for_each(|level| rules.unspecified.take(level).unwrap());
    let sources: Vec<String> = sources.iter().map(|s| s.replace('@', &dir.display().to_string())).collect();
    let (shown, errors) = common::with_rules(rules, || common::java_ran(&format!("mf-record-locks-{n}"), &sources, Dialect::MicroFocus));
    let (shown, has_failed) = shown.strip_suffix("FAILED").map_or((shown.as_str(), false), |s| (s, true));
    // The first line after the name of the program is why it failed: the source with the line and the column, and the text.
    let is_failure = |l: &&str| l.split_once(": source").is_some_and(|(name, _)| matches!(name, "T" | "M"));
    let failure = errors.lines().find(is_failure);
    assert_eq!(failure.is_some(), has_failed, "{errors}\n{}", sources.join("\n"));
    let ended = failure.map(|l| l.splitn(3, ": ").nth(2).unwrap().trim_end().to_string());
    let codes = errors.lines().filter(|l| !is_failure(l)).flat_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric()));
    let noticed = codes.filter(|w| w.len() == 6 && w.starts_with("UFI")).map(str::to_string).collect();
    Ran { out: shown.lines().map(str::trim_end).collect::<Vec<_>>().join(" ").trim_end().to_string(), ended, noticed }
}

/// Java is translated as for `cobaltite run` without --debugging, so the sections of USE FOR DEBUGGING are left out, and none can use the RELATIVE KEY unseen
/// (HRLHLHPDFB03): the program runs without a question, where `run` and compiled programs refuse the READ (UFI037).
#[test]
fn relative_key_in_doubt_with_use_for_debugging_hrlhlhpdfb03() {
    let case = cases::relative_key::not_followed_nor_in_java().into_iter().find(|c| c.name == "debugging").unwrap();
    let r = cases::ran_by(&case.source, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed.len()), (None, case.all, 0));
}
