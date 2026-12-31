//! What the tree shows of WITH DEBUGGING MODE and of the debugging lines, after the source has decided which of these are text
//! ([`cobaltite_cobol::sources::DebuggingMode`]) and REPLACE was done: design/debugging-lines.md.
//!
//! A unit is a node `sourceUnit` or `methodDefinition`. What is in the units in it is theirs.

use std::rc::Rc;

pub use cobaltite_cobol::sources::{DebuggingPlace, DebuggingReach};
use cobaltite_core::trees::{is_left, Tree};
use cobaltite_core::{Tag, TokenRef};
use cobaltite_grammars::dialects::Dialect;

use super::Problem;

fn is_unit(node: &Tree) -> bool {
    node.is_node_named("sourceUnit") || node.is_node_named("methodDefinition")
}

/// How far the clause reaches in the dialect of a source; without one, as with cobc.
pub fn reach_of(dialect: Option<Dialect>) -> DebuggingReach {
    dialect.map_or(DebuggingReach::File, |d| d.debugging_reach())
}

/// Whether COPY, REPLACE and EXEC SQL INCLUDE can begin in column 8 of a debugging line.
pub fn column_8_counts(dialect: Option<Dialect>) -> bool {
    dialect.is_none_or(|d| d.debugging_reach() != DebuggingReach::Unsettled)
}

/// A unit with its first debugging lines, without empty ones: the first text of each.
struct Unit {
    node: Rc<Tree>,
    /// It is a comment.
    comment: Option<TokenRef>,
    /// It is text of the program.
    text: Option<TokenRef>,
}

/// Where in a line the reading is.
#[derive(Clone)]
enum At {
    /// In no debugging line, or behind its first text.
    Elsewhere,
    Indicator,
    /// Behind the indicator and a space which is program text: the line was taken for text.
    Space,
    /// Behind a `-` or `/` in an EXEC SQL statement, with which a comment of SQL can begin. It is a token of its own there.
    Sign(TokenRef),
}

/// Finds the units, and the debugging lines among the tokens.
///
/// A line is of the unit of the last word of program text before it: behind the last statement of a program without END PROGRAM it is outside of its
/// node. Behind an end marker it is of the unit around.
struct Finder {
    /// In the order in which they begin.
    units: Vec<Unit>,
    /// The first line of all which is a comment.
    comment: Option<TokenRef>,
    /// The unit of the last word, and that of the line.
    last_unit: Option<usize>,
    unit_of_line: Option<usize>,
    at: At,
    /// Within `/*` and `*/` of an EXEC SQL statement, whose lines can all be on debugging lines.
    in_sql_comment: bool,
    /// The last character of such a comment.
    last: char,
}

impl Finder {
    /// `unit`: the innermost one which the token is in.
    fn see(&mut self, t: &TokenRef, in_sql: bool, unit: Option<usize>) {
        let is_comment = t.has_tag(Tag::COMMENT);
        let text = t.text().trim();
        match std::mem::replace(&mut self.at, At::Elsewhere) {
            _ if t.has_tag(Tag::INDICATOR_AREA) => {
                if t.text().ends_with(['D', 'd']) && !self.in_sql_comment {
                    self.at = At::Indicator;
                    self.unit_of_line = self.last_unit;
                    // An EXEC SQL INCLUDE of this line was carried out: only text is.
                    if t.has_tag(Tag::INCLUDED_HERE) {
                        self.at = At::Elsewhere;
                        if let Some(u) = self.unit_of_line {
                            self.units[u].text.get_or_insert_with(|| t.clone());
                        }
                    }
                }
            }
            At::Elsewhere => {}
            // One of `--` or `/*` is no line which could be lost.
            At::Sign(sign) => {
                let is_mark = is_comment && text.starts_with(if sign.text().trim() == "-" { '-' } else { '*' });
                if !is_mark {
                    self.comment_line(&sign);
                }
            }
            _ if t.has_any_tag(&[Tag::END_OF_LINE, Tag::IDENTIFICATION_AREA, Tag::SEQUENCE_NUMBER_AREA]) => {}
            at if text.is_empty() => self.at = if is_comment { at } else { At::Space },
            // Nor is one behind a space of the text, or an inline comment.
            At::Space if is_comment => {}
            _ if is_comment && (text.starts_with("*>") || in_sql && (text.starts_with("--") || text.starts_with("/*"))) => {}
            _ if is_comment && in_sql && matches!(text, "-" | "/") => self.at = At::Sign(t.clone()),
            _ if is_comment => self.comment_line(t),
            _ => {
                if let Some(u) = self.unit_of_line {
                    self.units[u].text.get_or_insert_with(|| t.clone());
                }
            }
        }
        if t.has_tag(Tag::PROGRAM_TEXT_AREA) && !is_comment && !text.is_empty() {
            self.last_unit = unit;
        }
        if !in_sql {
            (self.in_sql_comment, self.last) = (false, ' ');
        } else if is_comment {
            for c in t.text().chars() {
                let is_mark = (self.last, c) == if self.in_sql_comment { ('*', '/') } else { ('/', '*') };
                self.in_sql_comment ^= is_mark;
                self.last = if is_mark { ' ' } else { c };
            }
        }
    }

    /// A COPY or REPLACE which was carried out: its words are passed over in all else, but behind the indicator of
    /// a debugging line its first token is the first text of that line, as only text is carried out.
    fn statement_done(&mut self, statement: &Rc<Tree>) {
        if !matches!(self.at, At::Indicator | At::Space) {
            return;
        }
        self.at = At::Elsewhere;
        if let Some((u, first)) = self.unit_of_line.zip(first_token(statement)) {
            self.units[u].text.get_or_insert(first);
        }
    }

    fn comment_line(&mut self, first: &TokenRef) {
        self.comment.get_or_insert_with(|| first.clone());
        if let Some(u) = self.unit_of_line {
            self.units[u].comment.get_or_insert_with(|| first.clone());
        }
    }

    fn walk(&mut self, node: &Rc<Tree>, in_sql: bool, unit: Option<usize>) {
        for c in node.children().iter() {
            if c.is_applied() {
                self.statement_done(c);
            } else if let Some(t) = c.token() {
                self.see(t, in_sql, unit);
            } else if is_unit(c) {
                self.units.push(Unit { node: c.clone(), comment: None, text: None });
                let own = Some(self.units.len() - 1);
                self.walk(c, false, own);
                if has_end_marker(c) {
                    self.last_unit = unit;
                }
            } else {
                self.walk(c, in_sql || c.is_node_named("execSQLStatement"), unit);
            }
        }
    }
}

/// The first token of a node which is program text.
fn first_token(tree: &Rc<Tree>) -> Option<TokenRef> {
    match tree.token() {
        Some(t) => (t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty()).then(|| t.clone()),
        None => tree.children().iter().find_map(first_token),
    }
}

/// Whether END PROGRAM, or another end marker, is there: its words are in the node of the definition itself.
fn has_end_marker(unit: &Rc<Tree>) -> bool {
    let has_end = |n: &Tree| n.child_tokens().iter().any(|t| !t.has_tag(Tag::COMMENT) && t.text().eq_ignore_ascii_case("END"));
    has_end(unit) || unit.children().iter().any(|c| has_end(c))
}

/// Calls `see` with each node of a unit before its data and procedure divisions, until it gives something.
fn before_divisions<T>(node: &Rc<Tree>, see: &mut dyn FnMut(&Rc<Tree>) -> Option<T>) -> Option<T> {
    const DIVISIONS: [&str; 3] = ["dataDivision", "procedureDivision", "procedureDivisionBodyWithoutHeader"];
    node.children().iter().find_map(|c| match c.name() {
        None => None,
        Some(_) if is_unit(c) => None,
        Some(name) if DIVISIONS.contains(&name) => None,
        Some(_) => see(c).or_else(|| before_divisions(c, see)),
    })
}

/// The clause of a unit itself.
fn own_clause(unit: &Rc<Tree>) -> Option<Rc<Tree>> {
    before_divisions(unit, &mut |n| n.is_node_named("withDebuggingMode").then(|| n.clone()))
}

fn unit_around(unit: &Rc<Tree>) -> Option<Rc<Tree>> {
    std::iter::successors(unit.parent(), |n| n.parent()).find(|n| is_unit(n))
}

/// The unit itself, and those around it from the inside to the outside.
fn with_those_around(unit: &Rc<Tree>) -> impl Iterator<Item = Rc<Tree>> {
    std::iter::successors(Some(unit.clone()), unit_around)
}

/// The clause which is for a unit: its own, or that of the nearest one around it.
fn clause_of(unit: &Rc<Tree>) -> Option<Rc<Tree>> {
    with_those_around(unit).find_map(|u| own_clause(&u))
}

/// Why a debugging line was read as what it is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    /// It is before the clause.
    Before(DebuggingPlace),
    /// REPLACE or COPY REPLACING makes the clause.
    ClauseMade,
    /// REPLACE or COPY REPLACING takes the clause away.
    ClauseTaken,
    /// A unit before it has the clause: its end was not found, or REPLACE takes the clause of this one away. The tree does not tell which.
    EndNotFound,
}

/// A debugging line which was read as a comment, though the clause is in the tree for it, or as text without the clause.
#[derive(Clone, Debug)]
pub struct Misread {
    /// The first text of the line.
    pub line: TokenRef,
    /// The clause, or the unit where there is none.
    pub node: Rc<Tree>,
    cause: Cause,
}

impl Misread {
    /// What is told of it, with what to do.
    pub fn text(&self) -> String {
        let line = format!("the debugging line in line {}", self.line.start().linenumber);
        match self.cause {
            Cause::Before(place) => {
                let why = match place {
                    DebuggingPlace::BehindClause => "as such lines are only allowed behind it",
                    DebuggingPlace::NotTold => "as the manual does not tell what such a line before it is",
                };
                format!("{line} stands before WITH DEBUGGING MODE of its program, and is read as a comment: put it behind the clause, {why}")
            }
            Cause::ClauseMade => format!(
                "{line} is read as a comment, though REPLACE or COPY REPLACING makes WITH DEBUGGING MODE in its program: write the clause itself in \
                 the source or the copybook"
            ),
            Cause::ClauseTaken => format!(
                "{line} is read as program text, though REPLACE or COPY REPLACING takes WITH DEBUGGING MODE out of its program: take the clause itself \
                 out of the source or the copybook, or do not replace it"
            ),
            Cause::EndNotFound => format!(
                "{line} is read as program text, though its program is not WITH DEBUGGING MODE: either the end of a unit before it which has the clause \
                 was not found, or REPLACE or COPY REPLACING takes the clause out of this one: write the name and the end marker of each unit with the \
                 clause, and the clause where it is to count, in the source or a copybook, and not by REPLACE"
            ),
        }
    }
}

/// Whether `node` is behind this token in the text of the unit. A copybook has lines of its own, so their numbers do not tell it.
fn is_behind(unit: &Rc<Tree>, node: &Rc<Tree>, token: &TokenRef) -> bool {
    fn first(tree: &Rc<Tree>, node: &Rc<Tree>, token: &TokenRef) -> Option<bool> {
        if Rc::ptr_eq(tree, node) {
            return Some(false);
        }
        match tree.token() {
            Some(t) => Rc::ptr_eq(t, token).then_some(true),
            None => tree.children().iter().find_map(|c| first(c, node, token)),
        }
    }
    first(unit, node, token).unwrap_or(false)
}

/// What is known of the debugging lines of a file. Made once for it: each question about a unit would need all its tokens.
pub struct DebuggingLines {
    reach: DebuggingReach,
    place: DebuggingPlace,
    units: Vec<Unit>,
    comment: Option<TokenRef>,
}

impl DebuggingLines {
    /// `tree`: that of the whole file.
    pub fn of(tree: &Rc<Tree>, dialect: Option<Dialect>) -> DebuggingLines {
        let reach = reach_of(dialect);
        let place = dialect.map_or(DebuggingPlace::NotTold, |d| d.debugging_place());
        let mut finder =
            Finder { units: Vec::new(), comment: None, last_unit: None, unit_of_line: None, at: At::Elsewhere, in_sql_comment: false, last: ' ' };
        // Most files have none.
        if !tree.tokens_filtered(&|t| t.has_tag(Tag::INDICATOR_AREA) && t.text().ends_with(['D', 'd'])).is_empty() {
            finder.walk(tree, false, None);
        }
        DebuggingLines { reach, place, units: finder.units, comment: finder.comment }
    }

    fn unit(&self, node: &Rc<Tree>) -> Option<&Unit> {
        self.units.iter().find(|u| Rc::ptr_eq(&u.node, node))
    }

    /// The units which begin in the file before this one, but not those around it.
    fn units_before<'a>(&'a self, unit: &Rc<Tree>) -> impl Iterator<Item = &'a Rc<Tree>> {
        let around: Vec<Rc<Tree>> = with_those_around(unit).collect();
        let all = self.units.iter().map(|u| &u.node).take_while(|u| !Rc::ptr_eq(u, &around[0])).collect::<Vec<_>>();
        all.into_iter().filter(move |u| !around.iter().any(|a| Rc::ptr_eq(a, u)))
    }

    /// The debugging line of a unit which was read wrongly, if there is one. Where the clause reaches to the end of the file, what the
    /// source has done is what cobc does, which reads it before REPLACE too.
    pub fn misread(&self, unit: &Rc<Tree>) -> Option<Misread> {
        let Unit { comment, text, .. } = self.unit(unit).filter(|_| self.reach == DebuggingReach::Program)?;
        if comment.is_none() && text.is_none() {
            return None;
        }
        if let Some(clause) = clause_of(unit) {
            let line = comment.clone()?;
            let is_before = own_clause(unit).is_some_and(|own| is_behind(unit, &own, &line));
            return Some(Misread { line, node: clause, cause: if is_before { Cause::Before(self.place) } else { Cause::ClauseMade } });
        }
        let line = text.clone()?;
        let has_one_before = self.units_before(unit).any(|u| own_clause(u).is_some());
        Some(Misread { line, node: unit.clone(), cause: if has_one_before { Cause::EndNotFound } else { Cause::ClauseTaken } })
    }

    /// The COPY or REPLACE statement which was not done, and in which the clause of a unit can be whose debugging lines are comments. Not in
    /// a unit which has its SOURCE-COMPUTER paragraph without the clause.
    pub fn unread_clause(&self, unit: &Rc<Tree>) -> Option<Rc<Tree>> {
        let line = self.unit(unit).filter(|_| self.reach != DebuggingReach::Nothing)?.comment.as_ref()?;
        if clause_of(unit).is_some() {
            return None;
        }
        let left_in = |u: &Rc<Tree>| {
            let is_complete = |n: &Rc<Tree>| n.is_node_named("sourceComputerParagraph") && n.has_child("computerName") && before_divisions(n, &mut |c| is_left(c).then_some(())).is_none();
            let has_computer = before_divisions(u, &mut |n| is_complete(n).then_some(())).is_some();
            if has_computer { None } else { before_divisions(u, &mut |n| is_left(n).then(|| n.clone())) }
        };
        let own = left_in(unit).filter(|left| !is_behind(unit, left, line));
        own.or_else(|| with_those_around(unit).skip(1).find_map(|u| left_in(&u)))
            .or_else(|| matches!(self.reach, DebuggingReach::File | DebuggingReach::Unsettled).then(|| self.units_before(unit).find_map(left_in)).flatten())
    }
}

/// What `check`, lint, the graph and the editor tell of the debugging lines of a file: one message for each unit at most.
pub fn not_read(tree: &Rc<Tree>, dialect: Option<Dialect>) -> Vec<Problem> {
    let reach = reach_of(dialect);
    const BY_OPTION: &str =
        "Hitachi takes them for program text by the option -DebugLine and not by WITH DEBUGGING MODE (3021-3-602-50), and that option is not known here";
    let lines = DebuggingLines::of(tree, dialect);
    let from = |line: &TokenRef, why: &str| {
        Problem::of_token(format!("the debugging lines from line {} on are read as comments: {why}", line.start().linenumber), line)
    };
    if tree.is_node_named("copybook") {
        let why = match reach {
            DebuggingReach::Nothing => BY_OPTION,
            _ => "whether they are program text depends on the source which copies this file",
        };
        return lines.comment.iter().map(|line| from(line, why)).collect();
    }
    let of_unit = |unit: &Unit| {
        if let Some(m) = lines.misread(&unit.node) {
            return Some(Problem::of_token(m.text(), &m.line));
        }
        let line = unit.comment.as_ref()?;
        if reach == DebuggingReach::Nothing {
            return clause_of(&unit.node).map(|_| from(line, BY_OPTION));
        }
        lines.unread_clause(&unit.node).map(|_| from(line, "WITH DEBUGGING MODE can be in what was not read before them"))
    };
    lines.units.iter().filter_map(of_unit).collect()
}
