//! Helpers for reading the syntax tree.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::{Tag, Token, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::text_of;

use crate::{Error, Position};

pub(crate) type Result<T> = std::result::Result<T, Error>;

/// Where a node is in the source, with the COPY statements which brought it in, as the IR has the
/// positions of its operations (`source_place` of cobaltite-ir): so a statement of a copybook which
/// is copied several times into the PROCEDURE DIVISION is found for each copy.
pub(crate) fn position(node: &Tree) -> Position {
    match node.start_position() {
        None => Position::default(),
        Some(p) => Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line, copied_at: copied_at(node) },
    }
}

/// The COPY statements which brought in the tokens of a tree, by the address of each token.
type Copied = HashMap<*const Token, Rc<Position>>;

thread_local! {
    /// Those of the last tree asked about, which is kept so that its address stays its own.
    static COPIES: RefCell<Option<(Rc<Tree>, Rc<Copied>)>> = const { RefCell::new(None) };
}

/// The COPY statement which brought in the first token of a node, with the COPY which brought that
/// in, if it is in a copybook.
fn copied_at(node: &Tree) -> Option<Rc<Position>> {
    let token = node.start_token()?;
    let root = node.parent()?.root();
    let copied = COPIES.with(|c| {
        let mut c = c.borrow_mut();
        if !c.as_ref().is_some_and(|(r, _)| Rc::ptr_eq(r, &root)) {
            *c = Some((root.clone(), Rc::new(copies(&root))));
        }
        c.as_ref().expect("is there").1.clone()
    });
    copied.get(&Rc::as_ptr(&token)).cloned()
}

/// As `copies` of cobaltite-ir (syntax.rs), whose keys these have to be: the text of a copybook comes
/// right after its COPY statement in the tree, and its tokens name the copybook as their resource, so
/// each token of a copybook belongs to the last COPY of that copybook before it. The words of
/// REPLACING are in the file of their COPY statement, and so belong where that statement is.
fn copies(root: &Rc<Tree>) -> Copied {
    fn walk(node: &Rc<Tree>, last: &mut HashMap<Rc<str>, Rc<Position>>, out: &mut Copied) {
        let chain = |t: &TokenRef, last: &HashMap<Rc<str>, Rc<Position>>| t.start().resource().and_then(|r| last.get(r).cloned());
        if let (true, Some(book)) = (node.is_applied(), node.copybook()) {
            if let Some(t) = node.start_token() {
                let at = match node.start_position() {
                    None => Position::default(),
                    Some(p) => Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line, copied_at: chain(&t, last) },
                };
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
    let mut out = HashMap::new();
    walk(root, &mut HashMap::new(), &mut out);
    out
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
