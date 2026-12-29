//! What `run` did with each program when the list was last made, so that a change tells which programs it altered, also in the dialects
//! nobody thought of.
//!
//! [`FILE`] has a line for each program: the hash of its dialect and sources, as in its id, and its result: the exit status and digits for
//! the output, the messages and the files, `-` where there is nothing. In place of the status there can be `refused`, `panics`, `no-end`,
//! `stopped` (the process which ran it) and `varies` (not the same twice; it is not compared).
//!
//! The full test of a batch writes the new list to `target/tmp/run-results.tsv`, which is committed in the place of the old one. A branch
//! does not touch it: `tools/dev/precheck.sh` compares, and wants each change told in a commit message.

use std::collections::BTreeMap;

pub const FILE: &str = "apps/cobaltite-cli/tests/three_ways/results.tsv";

/// What `run` did with a program.
pub struct Result<'a> {
    pub id: &'a str,
    pub dialect: &'a str,
    /// The hash in the id.
    pub key: String,
    /// As in the list.
    pub is: String,
}

/// Key and result of each line.
pub fn read(text: &str) -> BTreeMap<&str, &str> {
    text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split_once('\t').unwrap_or_else(|| panic!("{FILE}: {l}"))).collect()
}

fn varies(result: &str) -> bool {
    result.starts_with("varies ")
}

/// A line for each program whose result is another one: `changed`, its id, its dialect, what changed, the old and the new result.
/// A program which is not in the list is new.
pub fn changed(before: &BTreeMap<&str, &str>, now: &[Result]) -> Vec<String> {
    let of = |r: &Result| {
        let old = before.get(&*r.key).filter(|old| **old != r.is && !varies(old))?;
        let parts = ["status", "output", "messages", "files"].iter().zip(old.split(' ').zip(r.is.split(' '))).filter(|(_, (a, b))| a != b);
        let parts: Vec<&str> = parts.map(|(name, _)| *name).collect();
        Some(format!("changed\t{}\t{}\t{}\t{old}\t{}", r.id, r.dialect, parts.join(", "), r.is))
    };
    now.iter().filter_map(of).collect()
}

/// The new list. A program which varied once does so for ever.
pub fn list(before: &BTreeMap<&str, &str>, now: &[Result]) -> String {
    let lines: BTreeMap<&str, &str> = now.iter().map(|r| (&*r.key, before.get(&*r.key).filter(|old| varies(old)).map_or(&*r.is, |old| *old))).collect();
    let lines = lines.iter().map(|(key, result)| format!("{key}\t{result}\n"));
    format!("# What `run` does with each program: see results.rs. Made by the full test, never by hand but for `varies - - -`.\n{}", lines.collect::<String>())
}

/// A change is told with its program and what changed; a new program and one which varies are none.
#[test]
fn changed_results_are_told() {
    let result = |key: &str, is: &str| Result { id: "a.rs::t#1", dialect: "MF", key: key.into(), is: is.into() };
    let text = "# a comment\n01\t0 aa - -\n02\t0 aa - -\n03\tvaries - - -\n04\t0 aa - -\n";
    let before = read(text);
    let now = [result("01", "0 aa - -"), result("02", "3 aa bb -"), result("03", "0 cc - -"), result("05", "0 dd - -")];
    assert_eq!(changed(&before, &now), ["changed\ta.rs::t#1\tMF\tstatus, messages\t0 aa - -\t3 aa bb -"]);
    let varied = [result("01", "varies - - -")];
    assert_eq!(changed(&before, &varied).len(), 1, "it was the same each time before");
    let new = list(&before, &now);
    assert_eq!(read(&new).into_iter().collect::<Vec<_>>(), [("01", "0 aa - -"), ("02", "3 aa bb -"), ("03", "varies - - -"), ("05", "0 dd - -")], "without those which are gone");
    assert!(changed(&read(&new), &now).is_empty());
}
