//! Helpers for reading the syntax tree.

use std::rc::Rc;

use koopa_core::data::{Tag, TokenRef};
use koopa_core::trees::Tree;

fn counts(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]) && !t.text().trim().is_empty()
}

/// The program text of a node, with comments and runs of whitespace as
/// single spaces. Words continued on a next line are put together.
pub fn text_of(node: &Tree) -> String {
    let mut s = String::new();
    let mut space = false;
    let mut continued = false;
    for t in node.tokens() {
        if !counts(&t) {
            space = true;
            continued |= t.has_tag(Tag::SKIPPED);
            continue;
        }
        if space && !continued && !s.is_empty() {
            s.push(' ');
        }
        space = false;
        continued = false;
        s.push_str(t.text());
    }
    s
}

/// The text of a name.
pub(crate) fn name_of(node: &Tree) -> String {
    text_of(node).to_uppercase()
}

pub(crate) fn has_text(node: &Tree) -> bool {
    node.tokens().iter().any(is_text)
}

fn is_text(t: &TokenRef) -> bool {
    counts(t) && !matches!(t.text().trim(), "," | ";" | ".")
}

/// Whether there is text in the node itself, outside of its child nodes.
pub(crate) fn has_own_text(node: &Tree) -> bool {
    node.child_tokens().iter().any(is_text)
}

/// The topmost nodes with the given name below `node`.
pub(crate) fn all_below(node: &Rc<Tree>, name: &str) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    for c in node.children() {
        if c.is_node_named(name) {
            out.push(c.clone());
        } else {
            out.extend(all_below(&c, name));
        }
    }
    out
}

pub(crate) fn first_below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    node.children().iter().find_map(|c| if c.is_node_named(name) { Some(c.clone()) } else { first_below(c, name) })
}

/// Whether a word is in the node's text.
pub(crate) fn says(node: &Tree, word: &str) -> bool {
    text_of(node).split_whitespace().any(|w| w.eq_ignore_ascii_case(word))
}
