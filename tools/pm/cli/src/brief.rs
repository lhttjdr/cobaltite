//! The six fixed sections of a new task brief (DESIGN.md, 5.1).

use pm_api::{Code, Refusal};

/// The template of a task brief: the single source of the six section names and their order.
pub const TEMPLATE: &str = include_str!("../brief-template.md");

/// The message of a refusal of a new brief.
pub const MESSAGE: &str =
    "The brief must have the six sections, in this order: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界.";

/// The last detail of a refusal: the command which prints the template.
pub const REMEDY: &str = "Write it like this: pm template brief";

/// The six names, in template order, from its `### ` lines.
pub fn names() -> Vec<&'static str> {
    TEMPLATE
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .collect()
}

enum Heading<'a> {
    /// One of the six fixed headings.
    Fixed(&'static str),
    /// Another column-0 `## ` or `### ` line, trimmed at its end.
    Unknown(&'a str),
}

/// A column-0 heading line: a fixed heading after `trim_end()`, or an unknown `## `/`### ` line.
fn heading_of(line: &str) -> Option<Heading<'_>> {
    let bare = line.trim_end();
    if let Some(rest) = bare.strip_prefix("### ") {
        if let Some(name) = names().into_iter().find(|n| *n == rest) {
            return Some(Heading::Fixed(name));
        }
    }
    if line.starts_with("## ") || line.starts_with("### ") {
        return Some(Heading::Unknown(bare));
    }
    None
}

fn index_of(name: &str) -> usize {
    names()
        .iter()
        .position(|n| *n == name)
        .expect("a fixed heading is one of the six names")
}

/// The problems of a new brief, in the order of DESIGN.md 5.1: text before 背景, unknown headings, a heading twice,
/// headings out of order, then the empty and the missing ones in template order.
pub fn problems(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let order = names();
    let mut found = Vec::new();
    let first_fixed = lines
        .iter()
        .position(|l| matches!(heading_of(l), Some(Heading::Fixed(_))));
    let before = match first_fixed {
        Some(at) => lines[..at].iter().position(|l| !l.trim().is_empty()),
        None => lines.iter().position(|l| !l.trim().is_empty()),
    };
    if let Some(i) = before {
        found.push(format!("text before 背景: line {}", i + 1));
    }
    for line in &lines {
        if let Some(Heading::Unknown(bare)) = heading_of(line) {
            found.push(format!("unknown heading {bare}"));
        }
    }
    let mut counts = vec![0usize; order.len()];
    for line in &lines {
        if let Some(Heading::Fixed(name)) = heading_of(line) {
            let idx = index_of(name);
            if counts[idx] == 1 {
                found.push(format!("twice {name}"));
            }
            counts[idx] += 1;
        }
    }
    let mut first: Vec<Option<usize>> = vec![None; order.len()];
    for (i, line) in lines.iter().enumerate() {
        if let Some(Heading::Fixed(name)) = heading_of(line) {
            let idx = index_of(name);
            first[idx].get_or_insert(i);
        }
    }
    let mut reported = vec![false; order.len()];
    let mut max_index: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(Heading::Fixed(name)) = heading_of(line) {
            let idx = index_of(name);
            if first[idx] == Some(i) {
                if max_index.is_some_and(|max| idx < max) && !reported[idx] {
                    found.push(format!("out of order {name}"));
                    reported[idx] = true;
                }
                max_index = Some(max_index.map_or(idx, |max| max.max(idx)));
            }
        }
    }
    for (idx, name) in order.iter().enumerate() {
        let Some(at) = first[idx] else {
            found.push(format!("missing {name}"));
            continue;
        };
        let start = at + 1;
        let end = (start..lines.len())
            .find(|&i| heading_of(lines[i]).is_some())
            .unwrap_or(lines.len());
        let content = lines[start..end].iter().any(|l| {
            !l.trim().is_empty() && !l.trim_start().starts_with("<!--")
        });
        if !content {
            found.push(format!("empty {name}"));
        }
    }
    found
}

/// A brief with at least one fixed heading is in the fixed form, also when it is incomplete.
pub fn is_fixed(text: &str) -> bool {
    text.split('\n')
        .any(|l| matches!(heading_of(l), Some(Heading::Fixed(_))))
}

/// Checks a new brief: the refusal, its details in order and the remedy as the last detail; none when it holds.
pub fn check(text: &str) -> Result<(), Refusal> {
    let found = problems(text);
    if found.is_empty() {
        return Ok(());
    }
    let mut refusal = Refusal::new(Code::BadRequest, MESSAGE);
    refusal.details = found;
    refusal.details.push(REMEDY.to_owned());
    Err(refusal)
}
