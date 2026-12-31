//! Helpers for reading the syntax tree.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::text_of;

use crate::{Error, Position};

pub(crate) type Result<T> = std::result::Result<T, Error>;

/// Where a node is in the source, as the IR has the positions of its operations: so a statement of a file
/// which is copied several times into the PROCEDURE DIVISION is found for each copy.
pub(crate) fn position(node: &Tree) -> Position {
    cobaltite_ir::source_place(node)
}

pub(crate) fn error<T>(node: &Tree, text: impl Into<String>) -> Result<T> {
    Err(Error { position: position(node), text: text.into() })
}

/// For what can be executed, but not be translated yet.
pub(crate) fn unsupported<T>(node: &Tree) -> Result<T> {
    let text = text_of(node);
    let short: String = text.chars().take(60).collect();
    let dots = if short.len() < text.len() { "..." } else { "" };
    error(node, format!("not supported in Java: {short}{dots}"))
}

pub(crate) fn is_text(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED])
        && !matches!(t.text().trim(), "" | "," | ";" | ".")
}

/// The child nodes which have some text, without statements which the
/// preprocessor has applied, such as COPY.
pub(crate) fn nodes(node: &Tree) -> Vec<Rc<Tree>> {
    node.children().into_iter().filter(|c| c.is_node() && !c.is_applied() && !text_of(c).is_empty()).collect()
}

pub(crate) fn upper(node: &Tree) -> String {
    text_of(node).to_uppercase()
}

/// The statements of a sentence, or of `nestedStatements`, without the nodes
/// around them.
pub(crate) fn statements(node: &Tree) -> Vec<Rc<Tree>> {
    nodes(node).iter().filter(|n| n.is_node_named("statement")).filter_map(|n| nodes(n).into_iter().next()).collect()
}

/// The statements of a phrase.
pub(crate) fn body(s: &Tree, phrase: &str) -> Option<Rc<Tree>> {
    s.child_named(phrase).and_then(|p| p.child_named("nestedStatements"))
}

/// Whether a program has sections with USE FOR DEBUGGING.
pub(crate) fn has_debugging_sections(node: &Rc<Tree>) -> bool {
    !all_named(node, &["debugDeclarative"]).is_empty()
}

/// All nodes with one of these names, also inside of each other.
pub(crate) fn all_named(node: &Rc<Tree>, names: &[&str]) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    for c in node.children() {
        if names.iter().any(|n| c.is_node_named(n)) {
            out.push(c.clone());
        }
        out.extend(all_named(&c, names));
    }
    out
}
