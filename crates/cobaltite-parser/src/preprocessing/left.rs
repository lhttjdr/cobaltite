//! COPY, REPLACE and EXEC SQL INCLUDE statements which stayed in the program: what they stand for is not in it
//! (design/copy-replace.md, "A COPY or REPLACE left in the text").

use std::rc::Rc;

use cobaltite_core::trees::{is_left, Tree};

use super::{Problem, ProblemPlace};

/// The words of a statement with a space between them.
fn words_of(node: &Tree) -> Vec<String> {
    node.program_text().split_whitespace().map(String::from).collect()
}

/// EXEC SQL INCLUDE of a member. The items of SQLCA and SQLDA are known without it.
fn is_include(node: &Tree) -> bool {
    if !node.is_node_named("execSQLStatement") || node.is_applied() {
        return false;
    }
    let words = words_of(node);
    let is = |i: usize, all: &[&str]| words.get(i).is_some_and(|w| all.iter().any(|a| w.eq_ignore_ascii_case(a)));
    is(0, &["EXEC", "EXECUTE"]) && is(1, &["SQL"]) && is(2, &["INCLUDE"]) && !is(3, &["SQLCA", "SQLDA"])
}

fn collect(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    if is_left(node) || is_include(node) {
        out.push(node.clone());
    } else {
        node.children().iter().for_each(|c| collect(c, out));
    }
}

/// What `check`, lint and the graph tell of a file which was parsed without preprocessing: one message for all its
/// statements which were not read, at the first one. `None` if it has none.
pub fn statements_not_read(tree: &Rc<Tree>) -> Option<Problem> {
    let mut left = Vec::new();
    collect(tree, &mut left);
    let (first, others) = left.split_first()?;
    let text = words_of(first).join(" ");
    let short: String = text.chars().take(60).collect();
    let dots = if short.len() < text.len() { "..." } else { "" };
    let start = first.start_position();
    let line = start.as_ref().map_or(0, |p| p.linenumber);
    let (more, was, brings) = match others.len() {
        0 => (String::new(), "was", "it brings"),
        1 => (" and 1 more statement of COPY, REPLACE or EXEC SQL INCLUDE".to_string(), "were", "they bring"),
        n => (format!(" and {n} more statements of COPY, REPLACE or EXEC SQL INCLUDE"), "were", "they bring"),
    };
    Some(Problem::new(
        format!("{short}{dots} in line {line}{more} {was} not read, so what {brings} in is not known here: give --preprocess, or in a project remove expand = false"),
        start.as_ref().and_then(ProblemPlace::of),
    ))
}
