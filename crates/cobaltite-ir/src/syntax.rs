//! Helpers for reading the syntax tree.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
pub(crate) use cobaltite_semantics::text_of;

use crate::{Error, Position};

pub(crate) type Result<T> = std::result::Result<T, Error>;

pub(crate) fn position(node: &Tree) -> Position {
    match node.start_position() {
        None => Position::default(),
        Some(p) => Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line, copied_at: None },
    }
}

/// For each token which a COPY statement brought in, by its address: where that statement is,
/// with the COPY which brought it in in turn. The text of a copybook comes right after its COPY
/// statement in the tree, and its tokens name the copybook as their resource; so each token of a
/// copybook belongs to the last COPY of that copybook before it. The words of REPLACING are in the
/// file of their COPY statement, and so belong where that statement is.
pub(crate) fn copies(root: &Rc<Tree>) -> std::collections::HashMap<*const cobaltite_core::data::Token, Rc<Position>> {
    fn walk(node: &Rc<Tree>, last: &mut std::collections::HashMap<Rc<str>, Rc<Position>>, out: &mut std::collections::HashMap<*const cobaltite_core::data::Token, Rc<Position>>) {
        let chain = |t: &TokenRef, last: &std::collections::HashMap<Rc<str>, Rc<Position>>| t.start().resource().and_then(|r| last.get(r).cloned());
        if let (true, Some(book)) = (node.is_applied(), node.copybook()) {
            if let Some(t) = node.start_token() {
                let mut at = position(node);
                at.copied_at = chain(&t, last);
                last.insert(cobaltite_core::sources::canonical_name(book), Rc::new(at));
            }
            return;
        }
        if let Some(t) = node.token() {
            if let Some(at) = chain(t, last) {
                out.insert(Rc::as_ptr(t), at);
            }
            return;
        }
        for c in node.children() {
            walk(&c, last, out);
        }
    }
    let mut out = std::collections::HashMap::new();
    walk(root, &mut std::collections::HashMap::new(), &mut out);
    out
}

pub(crate) fn error<T>(node: &Tree, text: impl Into<String>) -> Result<T> {
    Err(Error { position: position(node), text: text.into() })
}

/// For what we know, but cannot do yet.
pub(crate) fn unsupported<T>(node: &Tree) -> Result<T> {
    let text = text_of(node);
    let short: String = text.chars().take(60).collect();
    let dots = if short.len() < text.len() { "..." } else { "" };
    error(node, format!("not supported: {short}{dots}"))
}

/// A part of a node which matters: a node, or a word in upper case.
pub(crate) enum Part {
    Node(Rc<Tree>),
    Word(String),
}

/// Without statements which the preprocessor has applied, such as COPY, COPY RESOURCE, which puts no
/// text into the program (see [`cobaltite_semantics::is_copied`]), and directives:
/// see [`cobaltite_semantics::Program::refused`]. A word which goes on on the next line is one part.
pub(crate) fn parts(node: &Tree) -> Vec<Part> {
    let mut out = Vec::new();
    let mut continued = false;
    // A COPY in the procedure division is a compilerStatement of a sentence.
    let is_copy = |c: &Tree| cobaltite_semantics::is_copied(c) || (c.is_node_named("compilerStatement") && c.child_named("copyStatement").is_some_and(|s| cobaltite_semantics::is_copied(&s)));
    for c in node.children().into_iter().filter(|c| !is_copy(c) && !c.is_node_named("directive")) {
        if let Some(t) = c.token() {
            if is_text(t) {
                let text = t.text().to_uppercase();
                match out.last_mut().filter(|_| std::mem::take(&mut continued)) {
                    Some(Part::Word(before)) => before.push_str(&text),
                    _ => out.push(Part::Word(text)),
                }
            }
            // The hyphen before the rest of it.
            continued |= t.has_tag(Tag::SKIPPED);
        } else if c.is_node() && !(c.is_node_named("unknown") && text_of(&c).is_empty()) {
            out.push(Part::Node(c));
            continued = false;
        }
    }
    out
}

fn is_text(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED])
        && !matches!(t.text().trim(), "" | "," | ";" | ".")
}

/// The child nodes, without empty ones.
pub(crate) fn nodes(node: &Tree) -> Vec<Rc<Tree>> {
    parts(node).into_iter().filter_map(|p| if let Part::Node(n) = p { Some(n) } else { None }).collect()
}

/// The only child node.
pub(crate) fn only(node: &Tree) -> Result<Rc<Tree>> {
    match nodes(node).as_slice() {
        [one] => Ok(one.clone()),
        _ => unsupported(node),
    }
}

/// As [`only`], of the children which `keep` accepts.
pub(crate) fn only_of(node: &Tree, keep: impl Fn(&Rc<Tree>) -> bool) -> Result<Rc<Tree>> {
    let kept: Vec<Rc<Tree>> = nodes(node).into_iter().filter(|c| keep(c)).collect();
    match kept.as_slice() {
        [one] => Ok(one.clone()),
        _ => unsupported(node),
    }
}

pub(crate) fn upper(node: &Tree) -> String {
    text_of(node).to_uppercase()
}

/// The part of a program with this name, not one of a program which it contains.
pub(crate) fn below(unit: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    unit.children().iter().find_map(|c| match c.name()? {
        n if n == name => Some(c.clone()),
        "sourceUnit" | "factoryDefinition" | "instanceDefinition" | "methodDefinition" => None,
        _ => below(c, name),
    })
}
