//! Comments are kept: they go to what follows them, or stay at the end of
//! the line.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

use crate::syntax::is_text;

/// A place in a file: comments are found by it, the same in each copy of a copybook.
type At = (Option<Rc<str>>, i32, i32);

type Line = (Option<Rc<str>>, i32);

#[derive(Default)]
pub(crate) struct Comments {
    /// By the position of the text after them.
    before: HashMap<At, Vec<String>>,
    /// Those after some text in the same line.
    beside: HashMap<Line, String>,
}

/// The text from EXEC SQL up to END-EXEC, by the tokens: also of a statement which the grammar does not know.
#[derive(Default)]
struct Statement {
    is_open: bool,
    text: String,
    with_comments: String,
    /// Before the text at a place, or beside that of a line.
    comments: Vec<(Result<At, Line>, String)>,
}

impl Statement {
    /// Whether the statement ends with the token `t`, which is no comment.
    fn takes(&mut self, t: &TokenRef) -> bool {
        let text = if t.has_tag(Tag::PROGRAM_TEXT_AREA) { t.text() } else { " " };
        self.text += text;
        self.with_comments += text;
        let words = |n: usize| {
            let mut last: Vec<String> = self.text.split_whitespace().rev().take(n).map(str::to_uppercase).collect();
            last.reverse();
            last.join(" ")
        };
        if self.is_open {
            return words(1).ends_with("END-EXEC");
        }
        let last = words(2);
        if last.ends_with("EXEC SQL") || last.ends_with("EXECUTE SQL") {
            // The word before it is no part of the statement: CONNECT is read from its begin.
            let from = self.text.to_ascii_uppercase().rfind("EXEC").unwrap_or(0);
            self.text.drain(..from);
            self.with_comments.clone_from(&self.text);
            self.is_open = true;
        } else if !t.text().trim().is_empty() && !last.ends_with("EXEC") && !last.ends_with("EXECUTE") {
            // Only what can begin EXEC SQL is kept. A space can be several bytes (U+3000).
            let from = self.text.char_indices().rev().find(|&(_, c)| c.is_whitespace()).map_or(0, |(i, c)| i + c.len_utf8());
            self.text.drain(..from);
            self.with_comments.clone_from(&self.text);
        }
        false
    }
}

impl Comments {
    pub fn of(program: &Rc<Tree>) -> Comments {
        let mut out = Comments::default();
        let end = program.end_token();
        let mut pending: Vec<(Line, String)> = Vec::new();
        let mut last_text: Option<Line> = None;
        let mut sql = Statement::default();
        // The first ones are before the node of the program.
        for t in &program.root().tokens() {
            let line = (t.start().resource().cloned(), t.start().linenumber);
            if t.has_tag(Tag::COMMENT) {
                match pending.last_mut() {
                    // It is in several tokens.
                    Some((l, text)) if *l == line => text.push_str(t.text()),
                    _ => pending.push((line, t.text().to_string())),
                }
                continue;
            }
            if is_text(t) && sql.is_open {
                for (l, text) in pending.drain(..) {
                    let Some(text) = clean(&text) else { continue };
                    let place = if last_text.as_ref() == Some(&l) { Err(l) } else { Ok(at(t)) };
                    sql.with_comments += &format!("\n{text}\n");
                    sql.comments.push((place, text));
                }
            }
            if sql.takes(t) {
                out.add(std::mem::take(&mut sql));
            }
            if is_text(t) {
                let (lines, texts): (Vec<Line>, Vec<String>) = pending.drain(..).filter_map(|(l, text)| Some((l, clean(&text)?))).unzip();
                // A statement which was made a comment can have a password.
                for (l, text) in lines.into_iter().zip(cobaltite_rules::password::in_comment(&texts)) {
                    if last_text.as_ref() == Some(&l) {
                        out.beside.insert(l, text);
                    } else {
                        out.before.entry(at(t)).or_default().push(text);
                    }
                }
            }
            if t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty() {
                last_text = Some(line);
            }
            if end.as_ref().is_some_and(|e| Rc::ptr_eq(e, t)) {
                break;
            }
        }
        out.add(sql);
        out
    }

    /// The comments within a statement of EXEC SQL: its words can make a password of what is in them.
    fn add(&mut self, sql: Statement) {
        let (places, texts): (Vec<_>, Vec<String>) = sql.comments.into_iter().unzip();
        if texts.is_empty() {
            return;
        }
        for (place, text) in places.into_iter().zip(cobaltite_rules::password::in_comments_of_statement(&sql.text, &sql.with_comments, &texts)) {
            match place {
                Ok(at) => self.before.entry(at).or_default().push(text),
                Err(line) => {
                    self.beside.insert(line, text);
                }
            }
        }
    }

    /// The comments before a node.
    pub fn before(&mut self, node: &Tree) -> Vec<String> {
        node.start_token().and_then(|t| self.before.remove(&at(&t))).unwrap_or_default()
    }

    /// All comments in a node, of which the parts have no place in Java.
    pub fn inside(&mut self, node: &Tree) -> Vec<String> {
        let mut out = Vec::new();
        for t in node.tokens() {
            out.extend(self.before.remove(&at(&t)).unwrap_or_default());
            out.extend(self.beside.remove(&(t.start().resource().cloned(), t.start().linenumber)));
        }
        out
    }

    /// Those up to the first data and statements belong to the program as a
    /// whole. Not those of the programs in it, which are `inner`.
    pub fn heading(&mut self, program: &Rc<Tree>, inner: &[Rc<Tree>]) -> Vec<String> {
        let mut out = Vec::new();
        for c in program.children().into_iter().filter(|c| !inner.iter().any(|i| Rc::ptr_eq(i, c))) {
            if c.is_node() && !matches!(c.name(), Some("dataDivision" | "procedureDivision")) {
                out.extend(match c.name() {
                    Some("identificationDivision" | "environmentDivision") => self.inside(&c),
                    _ => self.heading(&c, inner),
                });
            } else if c.is_node() {
                out.extend(self.before(&c));
            }
        }
        out
    }

    /// The one at the end of the last line of a node.
    pub fn beside(&mut self, node: &Tree) -> Option<String> {
        let end = node.end_position()?;
        self.beside.remove(&(end.resource().cloned(), end.linenumber))
    }
}

fn at(t: &TokenRef) -> At {
    let p = t.start();
    (p.resource().cloned(), p.linenumber, p.position_in_line)
}

/// Without what marks it as a comment; `None` if there are no words in it.
fn clean(text: &str) -> Option<String> {
    let text = text.trim();
    let text = text.trim_start_matches(['*', '/', ' ']);
    let text = text.strip_prefix('>').unwrap_or(text);
    let text = text.trim().trim_matches(['*', '-', '=', '#']).trim();
    // Java looks for the end of a comment, and for `\u`, anywhere in it.
    text.chars().any(char::is_alphanumeric).then(|| text.replace("*/", "* /").replace("\\u", "\\ u"))
}

pub(crate) fn javadoc(lines: &[String], indent: &str, out: &mut Vec<String>) {
    match lines {
        [] => {}
        [one] => out.push(format!("{indent}/** {one} */")),
        _ => {
            out.push(format!("{indent}/**"));
            out.extend(lines.iter().map(|l| format!("{indent} * {l}").trim_end().to_string()));
            out.push(format!("{indent} */"));
        }
    }
}
