//! What `run` does with each program, kept from the last whole test, so that a change for one dialect which alters another is seen
//! by whoever made it. The test is `results_of_run` in three_ways.rs.
//!
//! [`FILE`] has a line for each program: the hash of its dialect and sources, as in its id, and its result: the exit status and digits for
//! the output, the messages and the files, `-` where there is nothing. In place of the status there can be `refused`, `panics`, `no-end`
//! and `stopped` (the process which ran it).
//!
//! A program which is not the same twice has the line `varies - - - <why>`, written by hand, and is not compared any more. The test never
//! writes one: a program which varies by itself keeps its old line and is told, as a defect can have made it so.
//!
//! The full test of a batch writes the new list to `target/tmp/run-results.tsv`, which is committed in the place of the old one. A branch
//! does not touch it but for a line `varies`: `tools/dev/precheck.sh` fails then, and wants each change told in a commit message.

use std::collections::{BTreeMap, BTreeSet};

pub const FILE: &str = "apps/cobaltite-cli/tests/three_ways/results.tsv";
/// The process which ran the program was gone.
pub const STOPPED: &str = "stopped - - -";

/// What `run` did with a program.
pub struct Result<'a> {
    pub id: &'a str,
    pub dialect: &'a str,
    /// The hash in the id.
    pub key: String,
    /// As in the list, or `Err` with the reason why it did not run.
    pub is: std::result::Result<String, String>,
}

/// Key and result of each line.
pub fn read(text: &str) -> BTreeMap<&str, &str> {
    let lines = text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split_once('\t').unwrap_or_else(|| panic!("{FILE}: {l}")));
    lines.inspect(|(key, result)| assert!(!varies(result) || result.split(' ').count() > 4, "{FILE}: {key} varies, and the line has to say why")).collect()
}

fn varies(result: &str) -> bool {
    result.starts_with("varies ")
}

/// Whether a result is one, and not that two runs were different.
fn is_steady(result: &str) -> bool {
    !varies(result) && !result.starts_with("late ")
}

/// Whether the load of the machine can have made a result which is not that of the list: such a program runs once more.
pub fn can_be_the_load(before: &BTreeMap<&str, &str>, r: &Result) -> bool {
    r.is.as_ref().is_ok_and(|is| ["no-end ", "late ", "stopped "].iter().any(|w| is.starts_with(w)) && before.get(&*r.key).is_none_or(|old| old != is && !varies(old)))
}

/// A line for each program whose result is another one: `changed`, its id, its dialect, what changed, the old and the new result. Also for
/// one which does not run any more. A program which is not in the list is new.
pub fn changed(before: &BTreeMap<&str, &str>, now: &[Result]) -> Vec<String> {
    let of = |r: &Result| {
        let old = before.get(&*r.key)?;
        let (parts, new) = match &r.is {
            Err(why) => ("whether it runs".to_string(), format!("left out: {why}")),
            Ok(is) if is == old || varies(old) => return None,
            Ok(is) => {
                let parts = ["status", "output", "messages", "files"].iter().zip(old.split(' ').zip(is.split(' '))).filter(|(_, (a, b))| a != b);
                (parts.map(|(name, _)| *name).collect::<Vec<_>>().join(", "), is.clone())
            }
        };
        Some(format!("changed\t{}\t{}\t{parts}\t{old}\t{new}", r.id, r.dialect))
    };
    now.iter().filter_map(of).collect()
}

/// The lines which tell how much was compared, the first with how many programs ran. `is_whole`: nothing was selected.
pub fn summary(before: &BTreeMap<&str, &str>, now: &[Result], is_whole: bool, seconds: u64) -> Vec<String> {
    let ran: Vec<(&Result, &str)> = now.iter().filter_map(|r| Some((r, r.is.as_deref().ok()?))).collect();
    let known = ran.iter().filter(|(r, _)| before.contains_key(&*r.key)).count();
    let by_hand = ran.iter().filter(|(r, _)| before.get(&*r.key).is_some_and(|old| varies(old))).count();
    let part = if is_whole { "" } else { ", not a whole run" };
    let mut lines = vec![format!("run results: {} programs, {known} of them in the list, {} changed, {by_hand} vary by the list, in {seconds} s{part}", ran.len(), changed(before, now).len())];
    let new: Vec<&str> = ran.iter().filter(|(r, is)| !is_steady(is) && !before.contains_key(&*r.key)).map(|(r, _)| r.id).collect();
    if !new.is_empty() {
        lines.push(format!("run results: {} new programs are not the same twice and get no line: {}", new.len(), new.join(", ")));
    }
    let mut out: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
    now.iter().filter_map(|r| Some((r.is.as_ref().err()?, r.dialect))).for_each(|(why, dialect)| *out.entry(why).or_default().entry(dialect).or_default() += 1);
    lines.extend(out.iter().map(|(why, by)| format!("run results: left out, {why}: {}", by.iter().map(|(d, n)| format!("{n} {d}")).collect::<Vec<_>>().join(", "))));
    let keys: BTreeSet<&str> = now.iter().map(|r| &*r.key).collect();
    let gone = before.keys().filter(|k| !keys.contains(*k)).count();
    if is_whole && gone > 0 {
        lines.push(format!("run results: {gone} programs of the list are in no test any more"));
    }
    lines
}

/// What is gone from the list and what is new, by test, the largest first: whether a test has other programs than before, fewer, or none.
/// `then` and `now`: the hash and the names of each program, of the tree of the list and of this one.
pub fn by_test(gone: &BTreeSet<&str>, new: &BTreeSet<&str>, then: &[(String, Vec<String>)], now: &[(String, Vec<String>)]) -> Vec<String> {
    #[derive(Default)]
    struct Count {
        gone: usize,
        new: usize,
        then: usize,
        now: usize,
    }
    fn test(id: &str) -> &str {
        id.rsplit_once('#').map_or(id, |(test, _)| test)
    }
    // A table is one test, whichever case it is.
    fn group(id: &str) -> &str {
        test(id).split_once(".txt::").map_or(test(id), |(file, _)| &id[..file.len() + 4])
    }
    let mut all: BTreeMap<&str, Count> = BTreeMap::new();
    for (key, ids) in then {
        // A test can have the same program more than once.
        for name in ids.iter().map(|id| group(id)).collect::<BTreeSet<_>>() {
            let c = all.entry(name).or_default();
            (c.then, c.gone) = (c.then + 1, c.gone + usize::from(gone.contains(&**key)));
        }
    }
    for (key, ids) in now {
        for name in ids.iter().map(|id| group(id)).collect::<BTreeSet<_>>() {
            let c = all.entry(name).or_default();
            (c.now, c.new) = (c.now + 1, c.new + usize::from(new.contains(&**key)));
        }
    }
    let known: BTreeSet<&str> = then.iter().map(|(key, _)| &**key).collect();
    let unknown = gone.iter().filter(|k| !known.contains(*k)).count();
    let mut lines: Vec<(&str, Count)> = all.into_iter().filter(|(_, c)| c.gone > 0).collect();
    lines.sort_by_key(|(name, c)| (std::cmp::Reverse(c.gone), *name));
    let of = |(name, c): (&str, Count)| {
        let what = match c.now {
            0 => "LOST, it has none any more",
            n if n < c.then => "FEWER",
            _ => "other texts",
        };
        format!("{name}: {} gone, {} new, {} programs before and {} now: {what}", c.gone, c.new, c.then, c.now)
    };
    let mut lines: Vec<String> = lines.into_iter().map(of).collect();
    if unknown > 0 {
        lines.push(format!("{unknown} gone which are in no test of the tree of the list: generated ones, or the list is older than its commit"));
    }
    lines
}

/// The new list. What is not the same twice keeps the old line, if it has one.
pub fn list(before: &BTreeMap<&str, &str>, now: &[Result]) -> String {
    let line = |r: &Result| {
        let is = r.is.as_deref().ok()?;
        let old = before.get(&*r.key).copied();
        Some((r.key.clone(), old.filter(|old| varies(old) || !is_steady(is)).or(Some(is).filter(|is| is_steady(is)))?.to_string()))
    };
    let lines: BTreeMap<String, String> = now.iter().filter_map(line).collect();
    let lines: String = lines.iter().map(|(key, result)| format!("{key}\t{result}\n")).collect();
    format!("# What `run` does with each program: see results.rs. Made by the full test, never by hand but for `varies - - - <why>`.\n{lines}")
}

#[cfg(test)]
fn result(key: &str, is: &str) -> Result<'static> {
    Result { id: "a.rs::t#1", dialect: "MF", key: key.into(), is: Ok(is.into()) }
}

/// What is gone is told by its test: another text, fewer programs, or none.
#[test]
fn what_is_gone_is_told_by_test() {
    let of = |all: &[(&str, &[&str])]| all.iter().map(|(k, ids)| (k.to_string(), ids.iter().map(|i| i.to_string()).collect())).collect::<Vec<(String, Vec<String>)>>();
    let then = of(&[("01", &["a.rs::x#01", "b.rs::y#01"]), ("02", &["a.rs::x#02", "a.rs::x#02"]), ("03", &["c.rs::z#03"]), ("04", &["t_cases.txt::N-1#04"]), ("05", &["t_cases.txt::N-2#05"]), ("06", &["b.rs::y#06"])]);
    let now = of(&[("11", &["a.rs::x#11"]), ("02", &["a.rs::x#02"]), ("14", &["t_cases.txt::N-1#14"]), ("15", &["t_cases.txt::N-2#15"]), ("16", &["t_cases.txt::N-3#16"]), ("06", &["b.rs::y#06"])]);
    let (gone, new) = (BTreeSet::from(["01", "03", "04", "05", "99"]), BTreeSet::from(["11", "14", "15", "16"]));
    assert_eq!(by_test(&gone, &new, &then, &now), [
        "t_cases.txt: 2 gone, 3 new, 2 programs before and 3 now: other texts",
        "a.rs::x: 1 gone, 1 new, 2 programs before and 2 now: other texts",
        "b.rs::y: 1 gone, 0 new, 2 programs before and 1 now: FEWER",
        "c.rs::z: 1 gone, 0 new, 1 programs before and 0 now: LOST, it has none any more",
        "1 gone which are in no test of the tree of the list: generated ones, or the list is older than its commit",
    ]);
}

/// A change is told with its program and what changed; a new program and one which varies by the list are none.
#[test]
fn changed_results_are_told() {
    let before = read("# a comment\n01\t0 aa - -\n02\t0 aa - -\n03\tvaries - - - a pipe\n04\t0 aa - -\n");
    let now = [result("01", "0 aa - -"), result("02", "3 aa bb -"), result("03", "0 cc - -"), result("05", "0 dd - -")];
    assert_eq!(changed(&before, &now), ["changed\ta.rs::t#1\tMF\tstatus, messages\t0 aa - -\t3 aa bb -"]);
    let new = list(&before, &now);
    assert_eq!(read(&new).into_iter().collect::<Vec<_>>(), [("01", "0 aa - -"), ("02", "3 aa bb -"), ("03", "varies - - - a pipe"), ("05", "0 dd - -")], "without those which are gone");
    assert!(changed(&read(&new), &now).is_empty());
    assert_eq!(
        summary(&before, &now, true, 9),
        ["run results: 4 programs, 3 of them in the list, 1 changed, 1 vary by the list, in 9 s", "run results: 1 programs of the list are in no test any more"]
    );
    assert_eq!(summary(&before, &now[..1], false, 9), ["run results: 1 programs, 1 of them in the list, 0 changed, 0 vary by the list, in 9 s, not a whole run"]);
}

/// A program of the list which is left out now is a change, and those left out are counted for each dialect.
#[test]
fn a_program_which_does_not_run_any_more_is_told() {
    let before = read("01\t0 aa - -\n");
    let out = |key: &str, dialect| Result { dialect, is: Err("its rules do not load".into()), ..result(key, "") };
    let now = [out("01", "MF"), out("02", "GC"), out("03", "GC"), result("04", "0 aa - -")];
    assert_eq!(changed(&before, &now), ["changed\ta.rs::t#1\tMF\twhether it runs\t0 aa - -\tleft out: its rules do not load"]);
    assert_eq!(summary(&before, &now, true, 9)[1..], ["run results: left out, its rules do not load: 2 GC, 1 MF"]);
    assert_eq!(read(&list(&before, &now)).into_iter().collect::<Vec<_>>(), [("04", "0 aa - -")]);
}

/// A program which varies by itself is told and keeps its line; only a line written by hand, with its reason, says that it may.
#[test]
fn a_program_varies_only_by_hand() {
    let before = read("01\t0 aa - -\n");
    for is in [crate::ways::VARIES, crate::ways::LATE] {
        let now = [result("01", is), result("02", is)];
        assert_eq!(changed(&before, &now).len(), 1, "{is}");
        assert_eq!(read(&list(&before, &now)), before, "{is}");
        assert_eq!(summary(&before, &now, true, 9)[1], "run results: 1 new programs are not the same twice and get no line: a.rs::t#1");
    }
    assert!(std::panic::catch_unwind(|| read("01\tvaries - - -\n").len()).is_err());
}

/// What only the time tells is asked again, unless the list has it so.
#[test]
fn a_slow_machine_is_no_change() {
    let before = read("01\t0 aa - -\n02\tno-end - - -\n03\tvaries - - - a pipe\n");
    let asks = |key: &str, is: &str| can_be_the_load(&before, &result(key, is));
    assert!(asks("01", crate::ways::NO_END) && asks("01", crate::ways::LATE) && asks("01", STOPPED) && asks("04", crate::ways::NO_END));
    assert!(!asks("02", crate::ways::NO_END) && !asks("03", crate::ways::LATE) && !asks("01", "0 bb - -") && !asks("01", crate::ways::VARIES));
}
