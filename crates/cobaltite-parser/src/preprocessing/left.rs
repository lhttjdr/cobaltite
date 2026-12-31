//! COPY, REPLACE and EXEC SQL INCLUDE statements which stayed in the program: what they stand for is not in it
//! (design/copy-replace.md, "A COPY or REPLACE left in the text").

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::{is_sql_area, library_include, written_in, Left, LeftKind, Tree};
use cobaltite_core::{Token, TokenRef};
use cobaltite_grammars::dialects::{as_directive, copies_in_comment_entries, Dialect};

use super::{Problem, ProblemPlace};
use cobaltite_cobol::sources::Places;

/// What `check`, lint and the graph tell of a file which was parsed without preprocessing: one message for all its
/// statements which were not read, at the first one. `None` if it has none. Not those which IGNOREEXEC of Micro Focus makes
/// comments (GUID-BD48A3B0).
pub fn statements_not_read(written: &[Left]) -> Option<Problem> {
    let is_told = |l: &&Left| match l.kind {
        LeftKind::Copy => true,
        // The items of SQLCA and SQLDA are known without their file.
        LeftKind::Include => !is_sql_area(&l.name),
        // REPLACE without operands is a word.
        LeftKind::Replace => l.text.contains("=="),
    };
    let left: Vec<&Left> = written.iter().filter(is_told).collect();
    let (first, others) = left.split_first()?;
    let (text, start) = (if first.kind == LeftKind::Include { first.text.trim_end_matches('.') } else { &first.text }, first.start.start());
    let short: String = text.chars().take(60).collect();
    let dots = if short.len() < text.len() { "..." } else { "" };
    let line = start.linenumber;
    let (more, was, brings) = match others.len() {
        0 => (String::new(), "was", "it brings"),
        1 => (" and 1 more statement of COPY, REPLACE or EXEC SQL INCLUDE".to_string(), "were", "they bring"),
        n => (format!(" and {n} more statements of COPY, REPLACE or EXEC SQL INCLUDE"), "were", "they bring"),
    };
    Some(Problem::new(
        format!("{short}{dots} in line {line}{more} {was} not read, so what {brings} in is not known here: give --preprocess, or in a project remove expand = false"),
        ProblemPlace::of(start),
    ))
}

/// Every statement in the text of a source which brings in the text of a file or changes it, in one search, so that none depends on the place
/// where the parser took it, or on whether it took it at all. `tokens` are those of the whole source, `trees` the directives among them.
/// What IGNOREEXEC of Micro Focus makes comments has none (GUID-BD48A3B0).
pub fn statements_written(tree: Option<&Rc<Tree>>, tokens: &[TokenRef], trees: &[(usize, Rc<Tree>)], dialect: Option<Dialect>) -> (Vec<Left>, Vec<Rc<Tree>>) {
    let mut places = Places::default();
    let mut entries = HashSet::new();
    for t in tokens {
        if places.in_comment_entry(t) {
            entries.insert(Rc::as_ptr(t));
        }
        places.see(t);
    }
    let ignored: HashSet<*const Token> = tree.zip(dialect).map(|(t, d)| d.ignored_exec(t)).unwrap_or_default().iter().flat_map(|n| n.tokens()).map(|t| Rc::as_ptr(&t)).collect();
    // As `CopyInclude` does it.
    let takes_copy = copies_in_comment_entries(dialect);
    let written = match ignored.is_empty() {
        true => written_in(tokens, &entries, takes_copy),
        false => written_in(&tokens.iter().filter(|t| !ignored.contains(&Rc::as_ptr(t))).cloned().collect::<Vec<_>>(), &entries, takes_copy),
    };
    (written, trees.iter().filter_map(|(_, t)| library_include(&as_directive(t)?)).collect())
}
