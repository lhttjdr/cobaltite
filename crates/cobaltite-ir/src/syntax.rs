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

/// Where the text which a COPY statement brought in came from: for each token, by its address, and
/// for each line of a copybook, the COPY statement which brought it in, with the COPY which brought
/// that in turn. The text of a copybook comes right after its COPY statement in the tree, and its
/// tokens name the copybook as their resource; so each token of a copybook belongs to the last COPY
/// of that copybook before it. The words of REPLACING are in the file of their COPY statement, and
/// so belong where that statement is.
pub struct Copies {
    tokens: std::collections::HashMap<*const cobaltite_core::data::Token, Rc<Position>>,
    /// By the file and line of the position.
    lines: std::collections::HashMap<(Rc<str>, i32), Rc<Position>>,
}

impl Copies {
    /// The COPY statement of a token which one brought in.
    pub fn token(&self, t: &TokenRef) -> Option<Rc<Position>> {
        self.tokens.get(&Rc::as_ptr(t)).cloned()
    }

    /// The COPY statements of a position, by its file and line: for an error which the lowering
    /// gives in a copybook, whose position was not made from a token.
    pub fn at(&self, p: &Position) -> Option<Rc<Position>> {
        p.file.as_ref().and_then(|f| self.lines.get(&(f.clone(), p.line)).cloned())
    }
}

pub fn copies(root: &Rc<Tree>) -> Copies {
    fn walk(node: &Rc<Tree>, last: &mut std::collections::HashMap<Rc<str>, Rc<Position>>, out: &mut Copies) {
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
                let start = t.start();
                if let Some(file) = start.resource() {
                    out.lines.entry((file.clone(), start.linenumber)).or_insert_with(|| at.clone());
                }
                out.tokens.insert(Rc::as_ptr(t), at);
            }
            return;
        }
        for c in node.children() {
            walk(&c, last, out);
        }
    }
    let mut out = Copies { tokens: std::collections::HashMap::new(), lines: std::collections::HashMap::new() };
    walk(root, &mut std::collections::HashMap::new(), &mut out);
    out
}

/// The error `text` at a node. The text of a CONNECT in it has `***` for its password ([`cobaltite_rules::password`]).
pub(crate) fn error<T>(node: &Tree, text: impl Into<String>) -> Result<T> {
    let mut text = text.into();
    let own = if node.is_node_named("connectStatement") { Some(text_of(node)) } else { node.ancestor("connectStatement").map(|c| text_of(&c)) };
    if let Some(own) = own {
        text = text.replace(&own, &cobaltite_rules::password::in_statement(&own));
    }
    Err(Error { position: position(node), text })
}

/// The text of a refusal at a point of the registry of behaviour no manual settles which has no value to take, so that
/// every level of the policy refuses it: `place`, the text the place had, with what the registry adds (its code, name,
/// class and search). Its points are listed in `points_without_values_are_refused_at_every_level` of cobaltite-rules.
pub(crate) fn refused_point(decision: cobaltite_rules::unspecified::Decision, place: &str) -> String {
    match decision {
        cobaltite_rules::unspecified::Decision::Refuse(r) => r.with(place),
        cobaltite_rules::unspecified::Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
    }
}

/// For what we know, but cannot do yet.
pub(crate) fn unsupported<T>(node: &Tree) -> Result<T> {
    error(node, format!("not supported: {}", shortened(node)))
}

/// A tree which the grammar does not give, which the code has a case for only because the island parser might make an odd
/// one: an internal error, said where it is; not a refusal, as no program reaches it, and not a panic (`unreachable!`).
pub(crate) fn internal<T>(node: &Tree, what: &str) -> Result<T> {
    error(node, format!("internal error: {what} which the grammar does not give: {}", shortened(node)))
}

/// The text of a node, cut after 60 characters.
fn shortened(node: &Tree) -> String {
    let text = text_of(node);
    let text = cobaltite_rules::password::in_statement(&text);
    let short: String = text.chars().take(60).collect();
    let dots = if short.len() < text.len() { "..." } else { "" };
    format!("{short}{dots}")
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

/// Whether `word`, in capitals, is one of its words.
pub(crate) fn has_word(node: &Tree, word: &str) -> bool {
    upper(node).split_whitespace().any(|w| w == word)
}

/// The part of a program with this name, not one of a program which it contains.
pub(crate) fn below(unit: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    unit.children().iter().find_map(|c| match c.name()? {
        n if n == name => Some(c.clone()),
        "sourceUnit" | "factoryDefinition" | "instanceDefinition" | "methodDefinition" => None,
        _ => below(c, name),
    })
}
