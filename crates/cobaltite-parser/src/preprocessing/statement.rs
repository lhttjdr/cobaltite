//! Helpers shared by the preprocessing sources: reading lines, collecting
//! the data of a statement, and parsing it with the preprocessing rules.

use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::ContinuationOfLines;
use cobaltite_core::grammar::Grammars;
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::{ListSource, Source};
use cobaltite_core::trees::{Tree, TreeBuilder};
use cobaltite_core::data::DialectUse;
use cobaltite_core::{Data, Tag, TokenRef};

pub(crate) type Line = VecDeque<Data>;

/// `Sources.getLine`: data up to and including the next end of line.
pub(crate) fn get_line(source: &mut dyn Source) -> Option<Line> {
    let mut line: Option<Line> = None;
    loop {
        let Some(d) = source.next() else { return line };
        let eol = matches!(&d, Data::Token(t) if t.has_tag(Tag::END_OF_LINE));
        line.get_or_insert_with(VecDeque::new).push_back(d);
        if eol {
            return line;
        }
    }
}

/// Java's `s.trim().length() == 0`.
pub(crate) fn is_blank_text(text: &str) -> bool {
    text.chars().all(|c| c <= ' ')
}

/// Is the first token from `index` on whitespace or the end of the line (or is
/// there no token) ?
pub(crate) fn is_space(line: &Line, index: usize) -> bool {
    for d in line.iter().skip(index) {
        if let Data::Token(t) = d {
            return t.has_any_tag(&[Tag::WHITESPACE, Tag::END_OF_LINE]);
        }
    }
    true
}

fn is_equals_sign(line: &Line, index: usize) -> bool {
    match line.get(index) {
        Some(Data::Token(t)) => !t.has_tag(Tag::COMMENT) && t.text() == "=",
        _ => false,
    }
}

fn at_pseudo_literal(line: &Line) -> bool {
    is_equals_sign(line, 0) && is_equals_sign(line, 1)
}

fn at_end_of_pseudo_literal(line: &Line) -> bool {
    is_equals_sign(line, 0) && is_equals_sign(line, 1) && !is_equals_sign(line, 2)
}

fn is_dot(d: &Data) -> bool {
    matches!(d, Data::Token(t) if t.text() == "." && !t.has_tag(Tag::COMMENT))
}

/// Whether the statement is a COPY, and ends within the name of the copybook, which has
/// no quotes.
fn in_text_name(statement: &[Data]) -> bool {
    let mut tokens = statement.iter().filter_map(|d| d.as_token()).filter(|t| !t.has_tag(Tag::COMMENT));
    if !tokens.next().is_some_and(|t| t.text().eq_ignore_ascii_case("copy")) {
        return false;
    }
    // Nothing but the name has come after COPY, so no space after its start.
    let is_word = |t: &str| !is_blank_text(t);
    let name: Vec<&str> = tokens.filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA)).map(|t| t.text()).skip_while(|t| !is_word(t)).collect();
    !name.is_empty() && name.iter().all(|t| is_word(t) && !t.starts_with(['"', '\'']))
}

/// Whether a word follows at once, as after the dot in `COPY BOOK.cpy.`
fn starts_with_word(line: &Line) -> bool {
    line.front().and_then(|d| d.as_token()).is_some_and(|t| {
        t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && t.text().starts_with(char::is_alphanumeric)
    })
}

/// Whether a digit follows at once, as after the point of `1.5` in `COPY BOOK REPLACING 1.5 BY 2.`:
/// a period is a separator only with a space after it (ISO/IEC 1989:2002 8.3.2, rule 3, p. 83;
/// [MF] Separators HRLHLHCLANU904), so it ends no statement there (T0462).
fn starts_with_digit(line: &Line) -> bool {
    line.front().and_then(|d| d.as_token()).is_some_and(|t| {
        t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && t.text().starts_with(|c: char| c.is_ascii_digit())
    })
}

/// Puts `taken` back in front of `line`.
fn give_back(line: &mut Line, mut taken: Vec<Data>) {
    while let Some(d) = taken.pop() {
        line.push_front(d);
    }
}

/// Whether what is read is in a block from EXEC and the word of its kind to END-EXEC. COPY and REPLACE are words of its own language there:
/// `LOB COPY` and a table COPY of SQL, CREATE OR REPLACE.
#[derive(Default)]
pub(crate) struct Block {
    after_exec: bool,
    pub(crate) inside: bool,
}

impl Block {
    /// After this token.
    pub(crate) fn see(&mut self, t: &TokenRef) {
        if is_blank_text(t.text()) || t.has_tag(Tag::COMMENT) || !t.has_tag(Tag::PROGRAM_TEXT_AREA) {
            return;
        }
        let is = |words: &[&str]| words.iter().any(|w| t.text().eq_ignore_ascii_case(w));
        self.inside = if self.inside { !is(&["END-EXEC"]) } else { self.after_exec && is(&["SQL", "CICS", "DLI", "ORACLE", "TOOLS", "IAF", "HTML"]) };
        self.after_exec = !self.inside && is(&["EXEC", "EXECUTE"]);
    }
}

/// The same as [`get_dotted_statement`] for a COPY in a block: up to its period, and only if that comes before END-EXEC. It is a
/// period with a space behind it, not that of `T.K`. Otherwise all is put back into `line`: the word is one of the block.
pub(crate) fn get_statement_in_block(source: &mut dyn Source, line: &mut Line) -> Option<Vec<Data>> {
    let mut statement: Vec<Data> = Vec::new();
    loop {
        if line.is_empty() {
            match get_line(source) {
                Some(next) => line.extend(next),
                None => break,
            }
        }
        if at_pseudo_literal(line) {
            match get_pseudo_literal(source, line) {
                Some(pseudo) => statement.extend(pseudo),
                None => break,
            }
            continue;
        }
        if line.front().and_then(|d| d.as_token()).is_some_and(|t| !t.has_tag(Tag::COMMENT) && t.text().eq_ignore_ascii_case("END-EXEC")) {
            break;
        }
        let d = line.pop_front().expect("it is not empty");
        let dot = is_dot(&d) && is_space(line, 0);
        statement.push(d);
        if dot {
            return Some(statement);
        }
    }
    give_back(line, statement);
    None
}

/// Collects the data of a statement ending in a dot, reading more lines as
/// needed and keeping pseudo-literals whole (`getCopyStatement`,
/// `getReplaceStatement`). On failure (end of input) everything is put back
/// into `line` and `None` is returned.
pub(crate) fn get_dotted_statement(source: &mut dyn Source, line: &mut Line) -> Option<Vec<Data>> {
    let mut statement: Vec<Data> = Vec::new();
    loop {
        if line.is_empty() {
            match get_line(source) {
                Some(next) => line.extend(next),
                None => {
                    give_back(line, statement);
                    return None;
                }
            }
        }
        if at_pseudo_literal(line) {
            match get_pseudo_literal(source, line) {
                Some(pseudo) => statement.extend(pseudo),
                None => {
                    give_back(line, statement);
                    return None;
                }
            }
        } else {
            let d = line.pop_front().unwrap();
            let dot = is_dot(&d) && !(in_text_name(&statement) && starts_with_word(line)) && !starts_with_digit(line);
            statement.push(d);
            if dot {
                return Some(statement);
            }
        }
    }
}

fn get_pseudo_literal(source: &mut dyn Source, line: &mut Line) -> Option<Vec<Data>> {
    let mut pseudo: Vec<Data> = Vec::new();
    pseudo.push(line.pop_front().unwrap());
    pseudo.push(line.pop_front().unwrap());
    loop {
        if line.is_empty() {
            match get_line(source) {
                Some(next) => line.extend(next),
                None => {
                    give_back(line, pseudo);
                    return None;
                }
            }
        }
        if at_end_of_pseudo_literal(line) {
            pseudo.push(line.pop_front().unwrap());
            pseudo.push(line.pop_front().unwrap());
            return Some(pseudo);
        }
        pseudo.push(line.pop_front().unwrap());
    }
}

/// Parses `statement` with the named rule of the given grammar, optionally
/// resolving line continuations first. Returns the syntax tree on success, and
/// adds what it uses of the syntax of some dialects to `dialect_uses`.
pub(crate) fn parse_statement(
    grammars: &Arc<Grammars>,
    grammar: &str,
    rule: &str,
    statement: &[Data],
    continuations: bool,
    dialect_uses: &mut Vec<DialectUse>,
) -> Option<Rc<Tree>> {
    let p = grammars.rule(grammar, rule)?;
    let list: Box<dyn Source> = Box::new(ListSource::new(statement.iter().cloned()));
    let source: Box<dyn Source> = if continuations { Box::new(ContinuationOfLines::new(list)) } else { list };
    // The period is the decimal point of the literals of COPY and REPLACE, which DECIMAL-POINT IS
    // COMMA does not change (ISO/IEC 1989:2002 12.2.6, the note to general rule 14, p. 205; T0462).
    let mut parse = Parse::new(grammars, source)
        .with_decimal_comma(|_| cobaltite_core::decimal_comma::DecimalComma::default())
        .to(Box::new(TreeBuilder::new(false)));
    let accepts = parse.accepts(p);
    parse.done();
    if !accepts {
        return None;
    }
    let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree())?;
    DialectUse::append(dialect_uses, parse.dialect_uses());
    Some(tree)
}

/// All nodes named `name` in the tree, the tree itself included, in
/// document order.
fn find_all(tree: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
    if tree.is_node_named(name) {
        out.push(tree.clone());
    }
    for c in tree.children() {
        find_all(&c, name, out);
    }
}

/// `Jaxen.getAllText(tree, "//name")`: the text of the only node with that
/// name, if there is exactly one.
pub(crate) fn all_text_of(tree: &Rc<Tree>, name: &str) -> Option<String> {
    let mut found = Vec::new();
    find_all(tree, name, &mut found);
    if found.len() == 1 {
        Some(found[0].all_text())
    } else {
        None
    }
}

/// `getMatches(tree, "replacing/replacementInstruction")`.
pub(crate) fn replacement_instructions(tree: &Rc<Tree>) -> Vec<Rc<Tree>> {
    tree.children_named("replacing").iter().flat_map(|r| r.children_named("replacementInstruction")).collect()
}

/// Strips one pair of matching quotes (`"` or `'`).
pub(crate) fn unquote(name: &str) -> &str {
    let quoted = name.len() >= 2
        && ((name.starts_with('"') && name.ends_with('"')) || (name.starts_with('\'') && name.ends_with('\'')));
    if quoted {
        &name[1..name.len() - 1]
    } else {
        name
    }
}

/// The program text of a statement, on one line, for messages.
pub(crate) fn text(statement: &[Data]) -> String {
    let words = statement.iter().filter_map(|d| d.as_token()).filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA));
    let text: String = words.map(|t| if is_blank_text(t.text()) { " " } else { t.text() }).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
