//! `gates.tsv`: what was handed over, passed and returned, by the rules of `gate.py`.

use super::parse::Notice;
use std::collections::BTreeMap;

pub(crate) const GATES: [&str; 4] = ["study", "design", "code", "unit"];
pub(crate) const OF_BATCH: [&str; 2] = ["itdesign", "it"];
/// An issue whose design was begun earlier has no study.
const STUDY_SINCE: &str = "2026-12-29 23:36";
/// Begun before that, and not submitted when the rule came.
const BEGUN: [&str; 2] = ["T1125", "T1127"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    /// `2026-12-31 15:17`
    pub at: String,
    pub verb: String,
    pub gate: String,
    pub who: String,
    pub what: String,
    /// Where a return went, when not to the gate itself.
    pub to: String,
}

/// The lines of each issue and batch, in the order of the file. A last line without its end is still being written.
pub(crate) fn read(text: &str) -> (BTreeMap<String, Vec<Line>>, Vec<Notice>) {
    let (mut found, mut notices): (BTreeMap<String, Vec<Line>>, Vec<_>) =
        (BTreeMap::new(), Vec::new());
    let mut last = String::new();
    for line in text
        .split_inclusive('\n')
        .filter_map(|l| l.strip_suffix('\n'))
        .filter(|l| l.starts_with("20"))
    {
        let cells: Vec<_> = line.split('\t').collect();
        let known = cells.len() >= 6
            && (GATES.contains(&cells[3]) || OF_BATCH.contains(&cells[3]))
            && matches!(cells[2], "submit" | "pass" | "return");
        if !known {
            notices.push((
                "gate line of another form",
                String::new(),
                line.chars().take(80).collect(),
            ));
            continue;
        }
        if *cells[0] < *last {
            notices.push((
                "gate line out of its order in time",
                cells[1].to_owned(),
                format!("{} after {last}", cells[0]),
            ));
        }
        last = cells[0].to_owned();
        let cell = |n: usize| cells.get(n).copied().unwrap_or_default().to_owned();
        found.entry(cell(1)).or_default().push(Line {
            at: cell(0),
            verb: cell(2),
            gate: cell(3),
            who: cell(4),
            what: cell(5),
            to: cell(6),
        });
    }
    (found, notices)
}

/// A task as the lines leave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Task {
    /// `todo`, `review`, `done`, `returned`, `skipped`
    pub state: &'static str,
    pub returns: i64,
    /// 1, and one more for each return which was judged here or went here.
    pub round: i64,

    pub submitted_by: Option<String>,
    pub skipped: Option<&'static str>,
}

/// A small issue: its design was handed over with these words first.
pub(crate) fn small(lines: &[Line]) -> bool {
    lines
        .iter()
        .any(|l| l.gate == "design" && l.verb == "submit" && l.what.starts_with("small:"))
}

/// The states after the first `count` lines of an issue or batch.
pub(crate) fn states(of: &str, lines: &[Line], count: usize, keys: &[String]) -> Vec<Task> {
    let mut tasks = vec![
        Task {
            state: "todo",
            returns: 0,
            round: 1,
            submitted_by: None,
            skipped: None
        };
        keys.len()
    ];
    let at = |key: &str| keys.iter().position(|k| k == key);
    // By `gate.py` the study of these counts as passed; nobody wrote one.
    let earlier = BEGUN.contains(&of)
        || lines
            .iter()
            .any(|l| l.gate == "design" && l.verb == "submit" && *l.at < *STUDY_SINCE);
    let reason = if earlier {
        Some("the design was begun before there was a study")
    } else {
        small(lines).then_some("a small issue")
    };
    if let (Some(study), Some(_), Some(reason)) = (at("study"), at("design"), reason) {
        tasks[study] = Task {
            state: "skipped",
            skipped: Some(reason),
            ..tasks[study].clone()
        };
    }
    let open = |tasks: &mut [Task]| {
        for task in tasks {
            task.state = "todo";
            task.skipped = None;
        }
    };
    for line in &lines[..count] {
        let Some(n) = at(&line.gate) else { continue };
        tasks[n].skipped = None;
        match line.verb.as_str() {
            "submit" => {
                tasks[n].state = "review";
                tasks[n].submitted_by = Some(line.who.clone());
                open(&mut tasks[n + 1..]);
            }
            "pass" => tasks[n].state = "done",
            _ => {
                tasks[n].returns += 1;
                tasks[n].round += 1;
                tasks[n].state = "returned";
                if let Some(to) = at(&line.to).filter(|to| *to < n) {
                    tasks[to].state = "returned";
                    tasks[to].round += 1;
                    tasks[to].skipped = None;
                    open(&mut tasks[to + 1..]);
                }
            }
        }
    }
    tasks
}
