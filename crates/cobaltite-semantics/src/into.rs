//! What `INTO` of READ and RETURN moves: the record by the rules of MOVE, or as a group is moved; and `FROM` of WRITE, REWRITE and RELEASE, which is
//! the written MOVE to the record. The lowering and the check of types ask the same here (design/files.md, "INTO of a file with one record description"
//! and "`FROM` is the written `MOVE` of its operand to the record").

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::IntoWithVarying;

use crate::{File, Program};

/// `RECORD IS VARYING` of a file. A constant with VARYING in its name, as in `RECORD CONTAINS VARYING-L`, is none.
pub fn varying_clause(file: &File) -> Option<Rc<Tree>> {
    file.description.as_ref()?.child_named("recordClause").filter(|c| c.has_child("recordIsVaryingClause"))
}

/// Whether INTO of the statement `s` of `program` moves the record of `file` as a group is moved. `rule`: what the dialect does with
/// `RECORD IS VARYING` (HRLHLHPDFB04; Enterprise COBOL 6.5 Language Reference, pp. 438 and 444; X3.23-1985 VII-45). `has_lines`: the file has lines, for which Micro Focus leaves the clause out (HRLHLHPDF40I).
pub fn is_group_move(program: &Program, file: &File, s: &Tree, rule: IntoWithVarying, has_lines: bool) -> bool {
    // NOIOCONV of Micro Focus: READ INTO is a move of groups (HRCDRHCDIR3U); not RETURN INTO.
    let is_converted = file.is_sort_file || program.settings_at(s).flags.io_conv;
    !is_converted || is_group_move_by_clause(file, rule, has_lines)
}

/// Whether `RECORD VARYING` of the file makes INTO a group move, whatever the directives of the statement are: of a record of the size which was read.
pub fn is_group_move_by_clause(file: &File, rule: IntoWithVarying, has_lines: bool) -> bool {
    let counts = match rule {
        IntoWithVarying::Move => false,
        IntoWithVarying::GroupExceptLines => !has_lines,
        IntoWithVarying::Group => true,
    };
    counts && varying_clause(file).is_some()
}

/// Behind the reason why MOVE cannot take a record to an item: that INTO of `verb` is such a move, and what can be done. `what` is the record.
pub fn as_move(verb: &str, what: &str, to_number: bool) -> String {
    let remedy = match to_number {
        true => "a record with PICTURE X is moved as an integer",
        false => "a record which is a group is moved as its characters",
    };
    format!(": {verb} INTO moves {what} as MOVE does; {remedy}")
}

/// The operand of FROM of WRITE, REWRITE and RELEASE, by its place behind the word: ADVANCING has an identifier too.
pub fn from_phrase(s: &Tree) -> Option<Rc<Tree>> {
    if !["writeStatement", "rewriteStatement", "releaseStatement"].iter().any(|n| s.is_node_named(n)) {
        return None;
    }
    let children = s.children();
    let word = children.iter().position(|c| !c.is_node() && c.text().eq_ignore_ascii_case("FROM"))?;
    children[word + 1..].iter().find(|c| c.is_node()).cloned()
}

/// NOIOCONV of Micro Focus: WRITE FROM an item is a move of groups (HRCDRHCDIR3U); not REWRITE and RELEASE, which the page does not name.
/// Only an item is one: a literal, a constant, a function or another operand goes through the MOVE as without the directive. This looks at the
/// syntax only: whether a name is that of an item, the caller asks (the lowering by what is sent, the check of types by its operand).
pub fn is_group_from(program: &Program, s: &Tree) -> bool {
    s.is_node_named("writeStatement") && !program.settings_at(s).flags.io_conv && from_phrase(s).is_some_and(|from| from.is_node_named("identifier"))
}

/// What can be done where MOVE cannot take what FROM sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remedy {
    /// For an alphabetic or alphanumeric-edited item to a number.
    ItemOfCharacters,
    /// For a number without decimals to an alphabetic record.
    RecordOfCharacters,
    /// For an item with decimals to characters.
    RecordWhichIsGroup,
    None,
}

fn verb_of_from(s: &Tree) -> &'static str {
    match s.name() {
        Some("rewriteStatement") => "REWRITE",
        Some("releaseStatement") => "RELEASE",
        _ => "WRITE",
    }
}

/// Behind the reason why MOVE cannot take what FROM of the statement `s` sends: that it is such a move, and what can be done.
pub fn as_from(s: &Tree, remedy: Remedy) -> String {
    let remedy = match remedy {
        Remedy::ItemOfCharacters => "; an item with PICTURE X is moved as an integer",
        Remedy::RecordOfCharacters => "; a record with PICTURE X takes it",
        Remedy::RecordWhichIsGroup => "; a record which is a group takes its bytes",
        Remedy::None => "",
    };
    format!(": {} FROM moves it as MOVE does{remedy}", verb_of_from(s))
}

/// Whose page is named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manual {
    MicroFocus,
    Ibm,
    Other,
}

/// That the number of a function cannot stand after FROM of `s`: "it must reference an alphanumeric function" (HRLHLHPDFC0E, HRLHLHPDFB05, HRLHLHPDFB03;
/// X3.23a-1989 VII-48, VII-53, XI-13), "an alphanumeric function", "a national function" (Enterprise COBOL 6.5 Language Reference, pp. 443, 445 and 487).
pub fn numeric_function(what: &str, s: &Tree, manual: Manual) -> String {
    let verb = verb_of_from(s);
    let page = match (manual, verb) {
        (Manual::MicroFocus, "REWRITE") => " (HRLHLHPDFB05)".to_string(),
        (Manual::MicroFocus, "RELEASE") => " (HRLHLHPDFB03)".to_string(),
        (Manual::MicroFocus, _) => " (HRLHLHPDFC0E)".to_string(),
        (Manual::Ibm, _) => format!(" (Enterprise COBOL Language Reference, {verb} statement)"),
        (Manual::Other, _) => String::new(),
    };
    format!("{what} is a number, and after FROM only a function which gives characters can stand{page}: move it to a numeric item, and write from that")
}
