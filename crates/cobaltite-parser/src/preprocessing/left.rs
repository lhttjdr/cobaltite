//! COPY, REPLACE and EXEC SQL INCLUDE statements which stayed in the program: what they stand for is not in it
//! (design/copy-replace.md, "A COPY or REPLACE left in the text").

use std::rc::Rc;

use cobaltite_core::data::Position;
use cobaltite_core::trees::{copies_left_in_block, is_block, is_include, is_left, is_sql_area, left_as_words, left_in_text, library_include, Inclusions, Left, LeftKind, Tree};
use cobaltite_core::{Tag, TokenRef};
use cobaltite_grammars::dialects::{as_directive, Dialect};

use super::{Problem, ProblemPlace};
use cobaltite_cobol::sources::Places;

/// The words of a statement with a space between them.
fn words_of(node: &Tree) -> Vec<String> {
    node.program_text().split_whitespace().map(String::from).collect()
}

/// The text and the place of each statement which has a node or is in a block.
fn collect(node: &Rc<Tree>, ignored: &[Rc<Tree>], out: &mut Vec<(String, Option<Position>)>) {
    if ignored.iter().any(|i| Rc::ptr_eq(i, node)) {
        // A comment.
    } else if is_left(node) && !node.is_node_named("copyStatement") && is_block(node) {
        out.extend(copies_left_in_block(node).into_iter().map(|c| (c.text, Some(c.start.start().clone()))));
    } else if is_left(node) || is_include(node) {
        out.push((words_of(node).join(" "), node.start_position()));
    } else {
        node.children().iter().for_each(|c| collect(c, ignored, out));
    }
}

/// The text and the place of each statement, in the order of the text. A REPLACE which has no node is not among them.
fn all(tree: &Rc<Tree>, ignored: &[Rc<Tree>]) -> Vec<(String, Option<Position>)> {
    let mut out = Vec::new();
    collect(tree, ignored, &mut out);
    let is_told = |l: &Left| l.kind == LeftKind::Copy || l.kind == LeftKind::Include && !is_sql_area(&l.name);
    out.extend(left_as_words(tree).into_iter().filter(is_told).map(|l| (l.text, Some(l.start.start().clone()))));
    // Without preprocessing all of them are of one file.
    out.sort_by_key(|(_, at)| at.as_ref().map(|p| p.position_in_file));
    out
}

/// What `check`, lint and the graph tell of a file which was parsed without preprocessing: one message for all its
/// statements which were not read, at the first one. `None` if it has none. Not those which IGNOREEXEC of Micro Focus makes
/// comments (GUID-BD48A3B0).
pub fn statements_not_read(tree: &Rc<Tree>, dialect: Option<Dialect>) -> Option<Problem> {
    let left = all(tree, &dialect.map(|d| d.ignored_exec(tree)).unwrap_or_default());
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

/// The statements of a source read without preprocessing which are not in its tree: what stands behind the last token of the tree, or all where
/// there is none. `tokens` are those of the whole source, and `trees` the directives among them. Comment-entries are comments, as in the tree.
pub fn statements_without_tree(tree: Option<&Rc<Tree>>, tokens: &[TokenRef], trees: &[(usize, Rc<Tree>)]) -> Inclusions {
    let place = |t: &TokenRef| tokens.iter().rposition(|other| Rc::ptr_eq(other, t));
    let from = tree.and_then(|t| t.tokens().iter().rev().find_map(place)).map_or(0, |last| last + 1);
    let mut places = Places::default();
    let mut behind = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        let in_entry = places.in_comment_entry(t);
        places.see(t);
        if i >= from {
            behind.push(if in_entry { t.with_tags(&[Tag::COMMENT]) } else { t.clone() });
        }
    }
    let library = trees.iter().filter(|(at, _)| *at >= from).filter_map(|(_, t)| library_include(&as_directive(t)?)).collect();
    Inclusions::AsWritten { words: left_in_text(behind), library }
}
