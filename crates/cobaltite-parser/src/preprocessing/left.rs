//! COPY, REPLACE and EXEC SQL INCLUDE statements which stayed in the program: what they stand for is not in it
//! (design/copy-replace.md, "A COPY or REPLACE left in the text").

use std::rc::Rc;

use cobaltite_core::data::Position;
use cobaltite_core::trees::{copy_left_in_block, is_left, Tree};
use cobaltite_core::Tag;
use cobaltite_grammars::dialects::{Dialect, EXEC_STATEMENTS};

use super::{Problem, ProblemPlace};

/// The words of a statement with a space between them.
fn words_of(node: &Tree) -> Vec<String> {
    node.program_text().split_whitespace().map(String::from).collect()
}

/// A COPY in text which the grammar skipped, as in `88 IS-ON COPY M.`: a word of its own, and what follows it. COPY is a reserved word,
/// but not one of SQL, CICS or DL/I: in an EXEC block it can be a word of a statement which the grammar does not know.
fn in_skipped_text(node: &Tree) -> Option<(String, Option<Position>)> {
    let tokens = if node.is_node_named("unknown") && !EXEC_STATEMENTS.iter().any(|e| node.ancestor(e).is_some()) { node.tokens_filtered(&|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT)) } else { return None };
    let is_space = |i: usize| tokens.get(i).is_some_and(|t| t.text().trim().is_empty());
    let at = (0..tokens.len()).find(|&i| tokens[i].text().eq_ignore_ascii_case("COPY") && (i == 0 || is_space(i - 1)) && is_space(i + 1))?;
    let text: String = tokens[at..].iter().map(|t| t.text()).collect();
    Some((text.split_whitespace().collect::<Vec<_>>().join(" ") + ".", Some(tokens[at].start().clone())))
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

/// The text and the place of each statement.
fn collect(node: &Rc<Tree>, ignored: &[Rc<Tree>], out: &mut Vec<(String, Option<Position>)>) {
    if ignored.iter().any(|i| Rc::ptr_eq(i, node)) {
        // A comment.
    } else if let Some(copy) = Some(node).filter(|n| is_left(n) && !n.is_node_named("copyStatement")).and_then(|n| copy_left_in_block(n)) {
        out.push((copy, node.start_position()));
    } else if is_left(node) || is_include(node) {
        out.push((words_of(node).join(" "), node.start_position()));
    } else if let Some(skipped) = in_skipped_text(node) {
        out.push(skipped);
    } else {
        node.children().iter().for_each(|c| collect(c, ignored, out));
    }
}

/// What `check`, lint and the graph tell of a file which was parsed without preprocessing: one message for all its
/// statements which were not read, at the first one. `None` if it has none. Not those which IGNOREEXEC of Micro Focus makes
/// comments (GUID-BD48A3B0).
pub fn statements_not_read(tree: &Rc<Tree>, dialect: Option<Dialect>) -> Option<Problem> {
    let mut left = Vec::new();
    collect(tree, &dialect.map(|d| d.ignored_exec(tree)).unwrap_or_default(), &mut left);
    let ((text, start), others) = left.split_first()?;
    let short: String = text.chars().take(60).collect();
    let dots = if short.len() < text.len() { "..." } else { "" };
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
