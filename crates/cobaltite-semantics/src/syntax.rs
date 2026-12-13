//! Helpers for reading the syntax tree.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

pub(crate) fn counts(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]) && !t.text().trim().is_empty()
}

/// The program text of a node, with comments and runs of whitespace as
/// single spaces. Words continued on a next line are put together.
pub fn text_of(node: &Tree) -> String {
    join(&node.tokens_after_preprocessing())
}

fn join(tokens: &[TokenRef]) -> String {
    let mut s = String::new();
    let mut space = false;
    let mut continued = false;
    for t in tokens {
        if !counts(t) {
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

/// Whether a node has its own data and procedures, such as a program.
pub(crate) fn is_unit(node: &Tree) -> bool {
    const UNITS: [&str; 6] = [
        "sourceUnit",
        "factoryDefinition",
        "instanceDefinition",
        "methodDefinition",
        "iteratorDefinition",
        "propertyDefinition",
    ];
    UNITS.iter().any(|u| node.is_node_named(u))
}

/// The text of a name.
pub(crate) fn name_of(node: &Tree) -> String {
    text_of(node).to_uppercase()
}

/// Whether the text can be a name, and not a literal.
pub(crate) fn is_word(text: &str) -> bool {
    text.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '#' | '$' | '@')) && text.chars().any(|c| c.is_alphabetic())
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
    text_of(node).split_whitespace().any(|w| w.trim_end_matches('.').eq_ignore_ascii_case(word))
}

/// Text which the grammar skipped without giving it a node.
pub(crate) fn is_skipped_text(t: &Tree) -> bool {
    t.token().is_some_and(|t| t.has_tag(Tag::WATER) && is_text(t))
}

/// A piece of text which the grammar does not know.
pub struct NotUnderstood {
    /// The node which has it, as far as it was understood.
    pub within: Rc<Tree>,
    pub tokens: Vec<TokenRef>,
}

impl NotUnderstood {
    pub fn text(&self) -> String {
        join(&self.tokens)
    }

    pub fn word_count(&self) -> usize {
        self.tokens.iter().filter(|t| is_text(t)).count()
    }
}

/// The places where the grammar only skipped the text: `unknown` nodes, and
/// what was passed over in other nodes. In document order.
pub fn not_understood(tree: &Rc<Tree>) -> Vec<NotUnderstood> {
    let mut out = Vec::new();
    collect_not_understood(tree, &mut out);
    out
}

fn collect_not_understood(node: &Rc<Tree>, out: &mut Vec<NotUnderstood>) {
    let mut run: Vec<TokenRef> = Vec::new();
    let finish = |run: &mut Vec<TokenRef>, out: &mut Vec<NotUnderstood>| {
        let tokens = std::mem::take(run);
        if let (Some(first), Some(last)) = (tokens.iter().position(is_text), tokens.iter().rposition(is_text)) {
            out.push(NotUnderstood { within: node.clone(), tokens: tokens[first..=last].to_vec() });
        }
    };
    for c in node.children() {
        if c.is_node_named("unknown") {
            run.extend(c.tokens());
            finish(&mut run, out);
        } else if let Some(t) = c.token() {
            if t.has_tag(Tag::WATER) {
                run.push(t.clone());
            } else {
                finish(&mut run, out);
            }
        } else {
            finish(&mut run, out);
            collect_not_understood(&c, out);
        }
    }
    finish(&mut run, out);
}

/// The number of words and symbols in a node, without comments, spaces and
/// punctuation.
pub fn word_count(node: &Tree) -> usize {
    node.tokens().iter().filter(|t| is_text(t)).count()
}
