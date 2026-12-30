//! Helpers for reading the syntax tree.

use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;
pub(crate) use cobaltite_semantics::assigned::{parts, Part};
pub(crate) use cobaltite_semantics::{text_of, text_with_places};
use cobaltite_semantics::is_left;

use crate::{Error, Position};

pub(crate) type Result<T> = std::result::Result<T, Error>;

pub(crate) fn position(node: &Tree) -> Position {
    node.start_position().map_or_else(Position::default, |p| position_of(&p))
}

fn position_of(p: &cobaltite_core::data::Position) -> Position {
    Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line, copied_at: None }
}

/// Where a node is in the source, with the COPY statements which brought it in.
pub fn source_place(node: &Tree, copies: &Copies) -> Position {
    let mut at = position(node);
    at.copied_at = node.start_token().and_then(|t| copies.token(&t));
    at
}

/// Where the last token of a node ends.
fn end_position(node: &Tree) -> Position {
    node.end_position().map_or_else(Position::default, |p| Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line, copied_at: None })
}

/// Where the statements of a program end, of which control can come to the end without a GOBACK or EXIT PROGRAM: the last
/// character of its PROCEDURE DIVISION, or of the program without one.
pub fn end_of_statements(program: &Rc<Tree>) -> Position {
    let division = below(program, "procedureDivision");
    end_position(division.as_ref().unwrap_or(program))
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

/// `text`, which has the text of `node` in it, with `***` for the passwords of the statements of EXEC SQL: of the one which the
/// node is in, or of each which is in the node ([`cobaltite_rules::password`]). To be asked for before the text is cut.
fn without_passwords(node: &Tree, text: String) -> String {
    /// The text of a statement, and what is shown of it.
    fn whole(statement: &Tree) -> (String, String) {
        let own = text_of(statement);
        let shown = cobaltite_rules::password::in_statement(&own).into_owned();
        (own, shown)
    }
    fn collect(node: &Tree, out: &mut Vec<(String, String)>) {
        if node.is_node_named("execSQLStatement") {
            out.push(whole(node));
        } else {
            node.children().iter().for_each(|c| collect(c, out));
        }
    }
    let mut all = Vec::new();
    match node.ancestor("execSQLStatement") {
        Some(around) => {
            all.push(whole(&around));
            // Only a part of the statement is in the message: a node, or a literal of it.
            all.push((text_of(node), cobaltite_semantics::without_passwords(&around, &node.tokens_after_preprocessing())));
            let own = &all[0].0;
            let quoted = |p: std::ops::Range<usize>| {
                let quote = own[..p.start].chars().next_back().filter(|c| matches!(c, '\'' | '"') && own[p.end..].starts_with(*c))?;
                Some((format!("{quote}{}{quote}", &own[p]), format!("{quote}***{quote}")))
            };
            let literals: Vec<(String, String)> = cobaltite_rules::password::places(own).into_iter().filter_map(quoted).collect();
            all.extend(literals);
        }
        None => collect(node, &mut all),
    }
    // The longest first, so that one which begins as another does is not taken for it.
    all.sort_by_key(|(own, _)| std::cmp::Reverse(own.len()));
    all.iter().filter(|(own, shown)| own != shown).fold(text, |text, (own, shown)| text.replace(own.as_str(), shown))
}

/// The error `text` at a node, without the passwords of EXEC SQL ([`without_passwords`]).
pub(crate) fn error<T>(node: &Tree, text: impl Into<String>) -> Result<T> {
    Err(Error { position: position(node), text: without_passwords(node, text.into()) })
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

/// For what we know, but cannot do yet. A COPY or REPLACE which was left in the text is no such thing: [`missing`].
pub(crate) fn unsupported<T>(node: &Tree) -> Result<T> {
    if is_left(node) {
        Err(missing(node))
    } else if let Some(left) = node.children().iter().find(|c| node.is_node_named("compilerStatement") && is_left(c)) {
        Err(missing(left))
    } else {
        error(node, format!("not supported: {}", shortened(node)))
    }
}

/// What is told of a place where something is missing in the program ([`cobaltite_semantics::Program::gaps`]), and how
/// to get it there (design/copy-replace.md, "A COPY or REPLACE left in the text"). For a COPY in a block of EXEC the place is that of
/// the COPY, not of the block.
pub(crate) fn missing(node: &Tree) -> Error {
    let is_include = || node.is_node_named("execSQLStatement") && upper(node).split_whitespace().nth(2) == Some("INCLUDE");
    let in_block = cobaltite_core::trees::copy_left_in_block(node).filter(|_| is_left(node) && !node.is_node_named("copyStatement"));
    let how = if node.is_node_named("replaceStatement") {
        "it was not done: that needs --preprocess, or a project without expand = false"
    } else if is_left(node) || is_include() {
        "its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; \
         where they are read, another message tells why this one was not taken"
    } else {
        return Error { position: position(node), text: format!("something is missing here: {}", text_of(node)) };
    };
    let (what, position) = in_block.map_or_else(|| (shortened(node), position(node)), |(copy, start)| (without_passwords(node, copy), position_of(&start)));
    Error { position, text: format!("something is missing here: {what} ({how})") }
}

/// An error for each place of a program where something is missing. For a debugging line which was read wrongly that is what is wrong with
/// it, and not the clause ([`misread_line`]).
pub(crate) fn errors_of_gaps(p: &cobaltite_semantics::Program) -> Vec<Error> {
    let is_of_line = |g: &Rc<Tree>| p.debugging.as_ref().is_some_and(|m| Rc::ptr_eq(&m.node, g));
    misread_line(p).into_iter().chain(p.gaps.iter().filter(|g| !is_of_line(g)).map(|g| missing(g))).collect()
}

/// A debugging line which was read as a comment or as text, and is the other one: nothing is executed (design/debugging-lines.md, W1 to W4).
pub(crate) fn misread_line(p: &cobaltite_semantics::Program) -> Option<Error> {
    p.debugging.as_ref().map(|m| Error { position: position_of(m.line.start()), text: format!("not supported: {}", m.text()) })
}

/// A tree which the grammar does not give, which the code has a case for only because the island parser might make an odd
/// one: an internal error, said where it is; not a refusal, as no program reaches it, and not a panic (`unreachable!`).
pub(crate) fn internal<T>(node: &Tree, what: &str) -> Result<T> {
    error(node, format!("internal error: {what} which the grammar does not give: {}", shortened(node)))
}

/// The text of a node, cut after 60 characters.
pub(crate) fn shortened(node: &Tree) -> String {
    let text = without_passwords(node, text_of(node));
    let short: String = text.chars().take(60).collect();
    let dots = if short.len() < text.len() { "..." } else { "" };
    format!("{short}{dots}")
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
        "sourceUnit" | "factoryDefinition" | "instanceDefinition" | "methodDefinition" | "propertyDefinition" | "iteratorDefinition"
        | "operatorDefinition" | cobaltite_semantics::class_body::INITIALIZATION => None,
        _ => below(c, name),
    })
}
