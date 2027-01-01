//! Reports: the REPORT SECTION, and the statements for it.
//!
//! They are made of the same operations as other statements. Each group has a
//! routine which prints it, and which is performed like a paragraph. Going to
//! the next page is another one. LINE-COUNTER and the rest of what is known
//! about a report are numbers in the memory of the program.
//!
//! IBM does not have this module in its compiler, so for it reports are by the
//! COBOL 85 standard. What cobc does instead is in the functions with `as_cobc`
//! in their names. See [`Rules::report_pages_are_lines`].

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Figurative, Kind, Number, Signs, Repr, SignPlace, MAX_DIGITS};
use cobaltite_semantics::{Definition, Picture, Target};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::{binary, decimals, report_counter, shape, Value};
use crate::statements::Context;
use crate::syntax::{below, error, nodes, only, only_of, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// What is performed, such as the printing of a group.
#[derive(Clone, Copy)]
struct Routine {
    first: BlockId,
    last: ProcedureId,
}

/// The numbers of lines of the PAGE clause.
#[derive(Clone, Copy)]
struct Limits {
    page: u32,
    heading: u32,
    first: u32,
    last: u32,
    footing: u32,
}

/// The level of a control is its place in the CONTROL clause from 1 on, and 0
/// for FINAL: the smaller, the higher it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Type {
    ReportHeading,
    PageHeading,
    ControlHeading(usize),
    Detail,
    ControlFooting(usize),
    PageFooting,
    ReportFooting,
}

impl Type {
    fn is_body(self) -> bool {
        matches!(self, Type::ControlHeading(_) | Type::Detail | Type::ControlFooting(_))
    }
}

/// LINE and NEXT GROUP
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Line(u32),
    Plus(u32),
    NextPage(Option<u32>),
}

struct Line {
    at: At,
    node: Rc<Tree>,
    fields: Vec<Field>,
    text: Place,
}

/// An item which is printed.
struct Field {
    from: Operand,
    to: Place,
    /// GROUP INDICATE
    once: bool,
    node: Rc<Tree>,
}

struct Group {
    /// Its place in the other names of the program, if it has one.
    other: Option<usize>,
    of: Type,
    node: Rc<Tree>,
    lines: Vec<Line>,
    next: Option<At>,
    /// The items after SOURCE in it, by [`item_text`].
    sources: Vec<String>,
    /// The section with USE BEFORE REPORTING for it.
    declarative: Option<ProcedureId>,
    /// For GROUP INDICATE: 1 until it is printed.
    is_first: Place,
    routine: Routine,
}

/// An item after SUM which is not in the REPORT SECTION.
struct Addend {
    value: Expression,
    /// The details which UPON names, none without it.
    upon: Vec<usize>,
    /// [IBM] Those which have it as SOURCE. Without UPON it is only added for them, or if there is none, once by each GENERATE.
    sources: Vec<usize>,
}

/// An item with SUM.
struct Sum {
    other: Option<usize>,
    /// In which group it is.
    group: usize,
    counter: Place,
    items: Vec<Addend>,
    /// Other counters which are added to it.
    counters: Vec<usize>,
    /// The level after which it starts again.
    reset: usize,
    node: Rc<Tree>,
}

struct Control {
    place: Place,
    /// What it had when the last group was made.
    before: Place,
    /// What it has now, while `before` is in it.
    now: Place,
}

pub(crate) struct Report {
    name: String,
    other: usize,
    file: FileId,
    limits: Option<Limits>,
    controls: Vec<Control>,
    groups: Vec<Group>,
    sums: Vec<Sum>,
    /// LINE-COUNTER and PAGE-COUNTER
    line: Place,
    page: Place,
    state: Place,
    /// The line of the page which was printed last, as LINE-COUNTER can be
    /// after it because of NEXT GROUP.
    printed: Place,
    /// Where the next line goes.
    to: Place,
    /// 1 if CONTROL HEADING, DETAIL or CONTROL FOOTING was printed on this page.
    has_body: Place,
    /// 1 if REPORT HEADING was printed on this page.
    has_heading: Place,
    /// NEXT GROUP with a line which is on the next page. For GnuCOBOL the lines
    /// to leave free before the next group.
    next: Place,
    /// Only for GnuCOBOL: the page gets all of its lines.
    whole: Place,
    /// Only for GnuCOBOL: 1 if no group was printed by this GENERATE yet.
    is_fresh: Place,
    /// Only for GnuCOBOL: 1 if a control footing wants the next page after it.
    ends_page: Place,
    /// The highest level at which there was a control break.
    level: Place,
    /// SUPPRESS was executed.
    suppressed: Place,
    initiate: Routine,
    control: Routine,
    turn: Routine,
    terminate: Routine,
    /// Only for GnuCOBOL: GENERATE for the report, after the control break.
    summary: Routine,
}

/// Values of [`Report::state`]. It is 0 before INITIATE, and after TERMINATE.
const INITIATED: i128 = 1;
const GENERATING: i128 = 2;
const ENDING: i128 = 3;

/// More than any page has lines: NEXT GROUP NEXT PAGE. Also more than there are
/// levels: no control break.
const MANY: i128 = 10_000;

fn number(n: impl Into<i128>) -> Expression {
    Expression::Number(Decimal::new(n.into(), 0))
}

fn of(place: &Place) -> Expression {
    Expression::Item(place.clone())
}

fn sum(a: Expression, b: Expression) -> Expression {
    let mut e = binary(Operator::Add, a, b);
    shape(&mut e, 0, MAX_DIGITS);
    e
}

fn difference(a: Expression, b: Expression) -> Expression {
    let mut e = binary(Operator::Subtract, a, b);
    shape(&mut e, 0, MAX_DIGITS);
    e
}

fn is(a: Expression, relation: Relation, b: impl Into<i128>) -> Condition {
    Condition::Numbers(a, relation, number(b))
}

fn is_set(flag: &Place) -> Condition {
    is(of(flag), Relation::Equal, 1)
}

fn both(a: Condition, b: Condition) -> Condition {
    Condition::And(Box::new(a), Box::new(b))
}

/// Only with digits, as a sign can be a part of it.
fn integer(node: &Rc<Tree>) -> Result<u32> {
    let text = text_of(node);
    match text.trim().parse() {
        Ok(n) if n < 1000 && !text.trim().starts_with('+') => Ok(n),
        _ => unsupported(node),
    }
}

/// An item as it is compared with others: IN is OF, and spaces and commas do not count (SC26-4301-03, p. 183).
fn item_text(node: &Tree) -> String {
    let mut text = upper(node);
    for mark in ["(", ")", ":"] {
        text = text.replace(mark, &format!(" {mark} "));
    }
    let words = text.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty());
    words.map(|w| if w == "IN" { "OF" } else { w }).collect::<Vec<_>>().join(" ")
}

fn is_plus(word: &str) -> bool {
    matches!(word, "PLUS" | "+")
}

/// The last line of a group which starts at this one.
fn end_from(first: u32, lines: &[Line]) -> u32 {
    lines.iter().skip(1).fold(first, |at, l| match l.at {
        At::Plus(n) => at + n,
        At::Line(n) | At::NextPage(Some(n)) => n,
        At::NextPage(None) => at,
    })
}

/// The name of a report group in GENERATE or UPON as it is written, with its report-name: `D1 OF R1`.
fn written(name: &Rc<Tree>) -> String {
    let after = name.parent().and_then(|p| nodes(&p).into_iter().find(|c| c.child_index() > name.child_index()));
    match after.filter(|n| n.is_node_named("qualifier")) {
        Some(of) => format!("{} {}", upper(name), upper(&of)),
        None => upper(name),
    }
}

impl Lowerer<'_> {
    fn as_cobc(&self) -> bool {
        self.rules.report_pages_are_lines()
    }

    // -- the description -----------------------------------------------------

    pub fn describe_reports(&mut self) {
        let Some(section) = below(&self.program.node, "reportSection") else { return };
        let mut all: Vec<(Rc<Tree>, Vec<Rc<Tree>>)> = Vec::new();
        for n in nodes(&section) {
            match (n.name().unwrap_or_default(), all.last_mut()) {
                ("header", _) => {}
                ("reportDescriptionEntry", _) => all.push((n, Vec::new())),
                ("reportGroupDescriptionEntry", Some(last)) => last.1.push(n),
                _ => self.fail(unsupported::<()>(&n).unwrap_err()),
            }
        }
        // All names come first, as one can have those of another.
        for (entry, _) in &all {
            if let Err(e) = self.begin_report(entry) {
                return self.fail(e);
            }
        }
        for (i, (entry, groups)) in all.iter().enumerate() {
            self.current_report = Some(i);
            if let Err(e) = self.describe_report(i, entry, groups) {
                self.fail(e);
            }
        }
        self.current_report = None;
    }

    fn other_at(&self, name: &Rc<Tree>) -> Result<usize> {
        let found = self.program.others.iter().position(|o| Rc::ptr_eq(&o.name_node, name));
        found.map_or_else(|| unsupported(name), Ok)
    }

    /// What a name stands for among the other names of this program.
    fn other_of(&self, name: &Rc<Tree>) -> Result<Option<usize>> {
        Ok(match self.resolved(name)? {
            Some(Target { program, definition: Definition::Other(i) }) if program == self.id => Some(i),
            _ => None,
        })
    }

    /// The place among the other names of the report of a sum counter, if that is what the identifier `node` is itself.
    fn report_of_counter(&self, node: &Rc<Tree>) -> Result<Option<usize>> {
        // What is no name, such as a literal, PAGE-COUNTER or an expression, is refused or taken where it is read.
        let Ok(name) = self.name(node) else { return Ok(None) };
        let Some(other) = self.other_of(&name.node)?.map(|i| &self.program.others[i]) else { return Ok(None) };
        let is_counter = other.name_node.parent().is_some_and(|entry| entry.has_child("sumClause"));
        Ok(other.in_report.as_ref().filter(|_| is_counter).map(|at| at.report))
    }

    /// Whether the clauses of a report can only name what the REPORT SECTION pages of Micro Focus and COBOL 85 let them name.
    /// IBM: SC26-4301-03, p. 158. cobc 3.2 takes sum counters of other reports too, which is refused as each use of one.
    fn has_names_of_the_standard(&self) -> bool {
        !self.rules.sums_by_sources() && !self.as_cobc()
    }

    /// [IBM] SUM and UPON can name an item and a DETAIL of another report by its report-name (SC26-4301-03, pp. 175 and 282). Without it
    /// the name is one of this report (p. 168).
    fn is_of_other_report_of_ibm(&self, id: usize, other: usize, has_qualifier: bool) -> bool {
        self.rules.sums_by_sources() && has_qualifier && self.is_of_other_report(id, other)
    }

    fn is_of_other_report(&self, id: usize, other: usize) -> bool {
        self.program.others[other].in_report.as_ref().is_some_and(|at| at.report != self.reports[id].other)
    }

    fn begin_report(&mut self, entry: &Rc<Tree>) -> Result<()> {
        let Some(node) = entry.child_named("reportName") else { return unsupported(entry) };
        let (name, other) = (upper(&node), self.other_at(&node)?);
        let mut files = Vec::new();
        for (i, f) in self.program.files.iter().enumerate() {
            let clause = f.description.as_ref().and_then(|d| d.child_named("reportClause"));
            for n in clause.iter().flat_map(|c| c.children_named("reportName")) {
                if self.other_of(&n)? == Some(other) {
                    files.push(i);
                }
            }
        }
        let &[file] = &files[..] else {
            let text = if files.is_empty() { "no file has" } else { "not supported: several files have" };
            return error(&node, format!("{text} the report {name}"));
        };
        // That of cobc is displayed with ten digits.
        let number = match self.as_cobc() {
            true => Number { repr: Repr::Integer { is_little: self.rules.is_little_endian }, signed: false, ..Number::counter(10) },
            false => Number { signed: false, ..Number::counter(6) },
        };
        let [line, page] = ["LINE-COUNTER", "PAGE-COUNTER"]
            // In four bytes, as an unsigned int of C has ten digits.
            .map(|n| Place { kind: Rc::new(Kind::Number(number)), ..self.counter(n, number.digits.min(9), crate::lower::Lifetime::Program) });
        let mut own = |what: &str| self.counter(&format!("({name}: {what})"), 9, crate::lower::Lifetime::Program);
        let (state, printed, to, has_body) = (own("state"), own("line printed"), own("next line"), own("has body"));
        let (has_heading, next, whole) = (own("has heading"), own("next group"), own("whole page"));
        let (is_fresh, ends_page, level, suppressed) = (own("fresh"), own("ends page"), own("level"), own("suppressed"));
        let [initiate, control, turn, terminate, summary] =
            ["INITIATE", "GENERATE", "next page", "TERMINATE", "summary"].map(|what| self.routine(&format!("({name}: {what})")));
        self.reports.push(Report {
            name,
            other,
            file,
            limits: None,
            controls: Vec::new(),
            groups: Vec::new(),
            sums: Vec::new(),
            line,
            page,
            state,
            printed,
            to,
            has_body,
            has_heading,
            next,
            whole,
            is_fresh,
            ends_page,
            level,
            suppressed,
            initiate,
            control,
            turn,
            terminate,
            summary,
        });
        Ok(())
    }

    fn describe_report(&mut self, id: usize, entry: &Rc<Tree>, entries: &[Rc<Tree>]) -> Result<()> {
        let mut has_final = false;
        for c in nodes(entry) {
            match c.name().unwrap_or_default() {
                "reportName" => {}
                "pageClause" => self.reports[id].limits = Some(self.limits(&c)?),
                "controlClause" => {
                    has_final = parts(&c).iter().any(|p| matches!(p, Part::Word(w) if w == "FINAL"));
                    for n in nodes(&c) {
                        // "Data-name-1 must not be defined in the Report Section" (HRLHLHRWRI0N; X3.23-1985, XIII-15).
                        if self.has_names_of_the_standard() && self.report_of_counter(&n)?.is_some() {
                            return error(&n, format!("{} is an item with SUM, which cannot be a control: move it to an item of WORKING-STORAGE, and name that", upper(&n)));
                        }
                        let place = self.place(&n, Length::Sent)?;
                        if place.varies() || !place.subscripts.is_empty() {
                            return unsupported(&n);
                        }
                        // Any other character is a control break.
                        let place = Place { kind: Rc::new(Kind::Text), ..place };
                        let [before, now] =
                            ["before", "now"].map(|what| self.temporary(&format!("({} {what})", place.name), place.size, crate::lower::Lifetime::Program));
                        self.reports[id].controls.push(Control { place, before, now });
                    }
                }
                _ => return unsupported(&c),
            }
        }
        if self.as_cobc() && self.reports[id].limits.is_none() {
            return error(entry, "not supported: a report without PAGE LIMIT, as cobc 3.2 does not go by its lines then");
        }
        let mut groups: Vec<Vec<Rc<Tree>>> = Vec::new();
        for e in entries {
            match (level_of(e), groups.last_mut()) {
                (Some(1), _) => groups.push(vec![e.clone()]),
                (Some(2..=49), Some(last)) => last.push(e.clone()),
                _ => return unsupported(e),
            }
        }
        for g in &groups {
            self.describe_group(id, &g[0], has_final)?;
            let sources = g.iter().filter_map(|e| e.child_named("sourceClause")).flat_map(|c| nodes(&c)).map(|n| item_text(&n)).collect();
            self.reports[id].groups.last_mut().expect("was put there").sources = sources;
        }
        // Counters can be named before they are described.
        for (i, g) in groups.iter().enumerate() {
            for e in g.iter().filter(|e| e.has_child("sumClause")) {
                self.describe_counter(id, i, e)?;
            }
        }
        for i in 0..self.reports[id].sums.len() {
            self.describe_sum(id, i, has_final)?;
        }
        for (i, g) in groups.iter().enumerate() {
            self.describe_lines(id, i, g)?;
        }
        (0..groups.len()).try_for_each(|i| self.check_group(id, i))
    }

    fn limits(&self, clause: &Rc<Tree>) -> Result<Limits> {
        let (mut page, mut heading, mut first, mut last, mut footing) = (None, None, None, None, None);
        let mut words = String::new();
        for p in parts(clause) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "LIMIT" | "LIMITS" | "IS" | "ARE") => {}
                // After the number of lines.
                Part::Word(w) if matches!(w.as_str(), "LINE" | "LINES") && page.is_some() && words.is_empty() => {}
                Part::Word(w) => words += &format!("{w} "),
                Part::Node(n) => {
                    let to = match words.as_str() {
                        "PAGE " => &mut page,
                        "HEADING " => &mut heading,
                        "FIRST DETAIL " | "FIRST DE " => &mut first,
                        "LAST DETAIL " | "LAST DE " => &mut last,
                        "FOOTING " => &mut footing,
                        _ => return unsupported(clause),
                    };
                    *to = Some(integer(&n)?);
                    words.clear();
                }
            }
        }
        let Some(page) = page.filter(|_| words.is_empty()) else { return unsupported(clause) };
        let heading = heading.unwrap_or(1);
        let limits = Limits {
            page,
            heading,
            first: first.unwrap_or(heading),
            last: last.or(footing).unwrap_or(page),
            footing: footing.or(last).unwrap_or(page),
        };
        let all = [1, limits.heading, limits.first, limits.last, limits.footing, limits.page];
        match all.windows(2).all(|w| w[0] <= w[1]) {
            true => Ok(limits),
            false => error(clause, "HEADING, FIRST DETAIL, LAST DETAIL, FOOTING and PAGE LIMIT have to follow each other"),
        }
    }

    /// The level of a control, or of FINAL without a name.
    fn level_in(&self, id: usize, clause: &Rc<Tree>, name: Option<&Rc<Tree>>, has_final: bool) -> Result<usize> {
        let Some(name) = name else {
            // cobc does not need it among the controls.
            let is_final = has_final || self.as_cobc();
            return if is_final { Ok(0) } else { error(clause, "FINAL is not among the controls of the report") };
        };
        let place = self.place(name, Length::Sent)?;
        let is_it = |c: &Control| (c.place.area, c.place.address, c.place.size) == (place.area, place.address, place.size);
        match self.reports[id].controls.iter().position(is_it) {
            Some(i) => Ok(i + 1),
            None => error(name, format!("{} is not among the controls of the report", upper(name))),
        }
    }

    fn describe_group(&mut self, id: usize, entry: &Rc<Tree>, has_final: bool) -> Result<()> {
        let other = entry.child_named("dataName").map(|n| self.other_at(&n)).transpose()?;
        let Some(clause) = entry.child_named("reportGroupTypeClause") else { return error(entry, "this group has no TYPE") };
        let (mut words, mut name) = (Vec::new(), None);
        for p in parts(&clause) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "TYPE" | "IS" | "ON" | "FOR") => {}
                Part::Word(w) => words.push(w),
                Part::Node(n) => name = Some(n),
            }
        }
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let level = |rest: &[&str]| match (&name, rest) {
            (Some(_), []) | (None, ["FINAL"]) => self.level_in(id, &clause, name.as_ref(), has_final),
            _ => unsupported(&clause),
        };
        let of = match words.as_slice() {
            ["RH"] | ["REPORT", "HEADING"] => Type::ReportHeading,
            ["PH"] | ["PAGE", "HEADING"] => Type::PageHeading,
            ["CH", rest @ ..] | ["CONTROL", "HEADING", rest @ ..] => Type::ControlHeading(level(rest)?),
            ["DE"] | ["DETAIL"] => Type::Detail,
            ["CF", rest @ ..] | ["CONTROL", "FOOTING", rest @ ..] => Type::ControlFooting(level(rest)?),
            ["PF"] | ["PAGE", "FOOTING"] => Type::PageFooting,
            ["RF"] | ["REPORT", "FOOTING"] => Type::ReportFooting,
            _ => return unsupported(&clause),
        };
        if of != Type::Detail && self.reports[id].groups.iter().any(|g| g.of == of) {
            return error(entry, format!("there is another group with {}", upper(&clause)));
        }
        if self.reports[id].limits.is_none() && matches!(of, Type::PageHeading | Type::PageFooting) {
            return error(entry, "only a report with PAGE LIMIT has headings and footings for pages");
        }
        let next = entry.child_named("nextGroupClause").map(|c| self.next_group(id, of, &c)).transpose()?;
        let name = other.map_or_else(|| upper(&clause), |o| self.program.others[o].name.clone());
        let name = format!("({}: {name})", self.reports[id].name);
        let is_first = self.counter(&name, 9, crate::lower::Lifetime::Program);
        let routine = self.routine(&name);
        let node = entry.clone();
        self.reports[id].groups.push(Group { other, of, node, lines: Vec::new(), next, sources: Vec::new(), declarative: None, is_first, routine });
        Ok(())
    }

    fn next_group(&self, id: usize, of: Type, clause: &Rc<Tree>) -> Result<At> {
        let (mut words, mut n) = (Vec::new(), None);
        for p in parts(clause) {
            match p {
                Part::Word(w) if w == "IS" => {}
                Part::Word(w) => words.push(w),
                Part::Node(x) => n = Some(integer(&x)?),
            }
        }
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let next = match (words.as_slice(), n) {
            (["NEXT", "GROUP"], Some(n)) => At::Line(n),
            (["NEXT", "GROUP", w], Some(n)) if is_plus(w) => At::Plus(n),
            (["NEXT", "GROUP", "NEXT", "PAGE"], None) => At::NextPage(None),
            _ => return unsupported(clause),
        };
        if !of.is_body() && of != Type::ReportHeading {
            return error(clause, "NEXT GROUP is not possible for this TYPE");
        }
        if self.as_cobc() && (!of.is_body() || matches!(next, At::Line(_))) {
            return error(clause, "not supported: this NEXT GROUP, as the pages of cobc 3.2 are not as described then");
        }
        match (self.reports[id].limits, next) {
            (None, At::Line(_) | At::NextPage(_)) => error(clause, "this needs a report with PAGE LIMIT"),
            (Some(l), At::Line(n)) if n > l.footing => error(clause, "this line is below those for groups"),
            _ => Ok(next),
        }
    }

    fn describe_counter(&mut self, id: usize, group: usize, entry: &Rc<Tree>) -> Result<()> {
        let Type::ControlFooting(level) = self.reports[id].groups[group].of else {
            return error(entry, "SUM is only possible in a group with the TYPE CONTROL FOOTING");
        };
        let name = entry.child_named("dataName");
        let other = name.as_ref().map(|n| self.other_at(n)).transpose()?;
        let Some(picture) = self.picture(entry)? else { return error(entry, "an item with SUM needs a PICTURE") };
        use cobaltite_semantics::Category;
        if !matches!(picture.category, Category::Numeric | Category::NumericEdited) {
            return error(entry, "an item with SUM has to be a number");
        }
        // More than the picture has, so that nothing is lost in a higher group.
        let digits = self.rules.max_digits.min(31);
        let kind = Rc::new(Kind::Number(Number { repr: Repr::Packed, digits, scale: picture.scale.max(0), signed: true, signs: Signs::Ascii }));
        let name = name.map_or_else(|| "(sum)".to_string(), |n| upper(&n));
        let counter = Place { kind, ..self.temporary(&name, digits as usize / 2 + 1, crate::lower::Lifetime::Program) };
        let (items, counters) = (Vec::new(), Vec::new());
        self.reports[id].sums.push(Sum { other, group, counter, items, counters, reset: level, node: entry.clone() });
        Ok(())
    }

    fn describe_sum(&mut self, id: usize, at: usize, has_final: bool) -> Result<()> {
        let (entry, group) = (self.reports[id].sums[at].node.clone(), self.reports[id].sums[at].group);
        let level = self.reports[id].sums[at].reset;
        let clause = entry.child_named("sumClause").expect("it has one");
        let mut word = String::new();
        let (mut items, mut counters): (Vec<Addend>, Vec<usize>) = (Vec::new(), Vec::new());
        // Where those of the last SUM start.
        let (mut start, mut reset, mut times) = (0, level, 0);
        for p in parts(&clause) {
            let n = match p {
                Part::Word(w) if matches!(w.as_str(), "OF" | "ON") => continue,
                Part::Word(w) if w == "FINAL" => {
                    reset = self.level_in(id, &clause, None, has_final)?;
                    continue;
                }
                Part::Word(w) => {
                    if w == "SUM" {
                        (start, times) = (items.len(), times + 1);
                    }
                    word = w;
                    continue;
                }
                Part::Node(n) => n,
            };
            match word.as_str() {
                "SUM" => {
                    let counter = match report_counter(&n) {
                        Some(_) => None,
                        None => self.other_of(&self.name(&n)?.node)?,
                    };
                    let Some(other) = counter else {
                        let value = self.number_of(self.number_value(&n)?, &n)?;
                        let (text, groups) = (item_text(&n), &self.reports[id].groups);
                        let has_it = |g: &usize| groups[*g].of == Type::Detail && groups[*g].sources.contains(&text);
                        let sources = if self.rules.sums_by_sources() { (0..groups.len()).filter(has_it).collect() } else { Vec::new() };
                        items.push(Addend { value, upon: Vec::new(), sources });
                        continue;
                    };
                    let (sums, groups) = (&self.reports[id].sums, &self.reports[id].groups);
                    let Some(i) = sums.iter().position(|s| s.other == Some(other)) else {
                        let name = upper(&n);
                        if self.as_cobc() {
                            return error(&n, format!("not supported: SUM of {name}, as cobc 3.2 adds at each GENERATE what this item had when it was printed last: docs/using/report-totals.md tells what to write"));
                        }
                        if self.is_of_other_report_of_ibm(id, other, below(&n, "qualifier").is_some()) {
                            return error(&n, format!("not supported: SUM of {name}, an item of another report (SC26-4301-03, p. 175): docs/using/report-totals.md tells what to write"));
                        }
                        // What is of this report and has no counter is an item with SOURCE or VALUE.
                        if self.rules.sums_by_sources() && !self.is_of_other_report(id, other) {
                            return error(&n, format!("not supported: SUM of {name}, an item of the REPORT SECTION without SUM (SC26-4301-03, p. 167): write its SOURCE in place of {name}, and UPON with the DETAIL in which it is"));
                        }
                        return error(&n, format!("{} is not an item with SUM in the same report", upper(&n)));
                    };
                    let is_lower = matches!(groups[sums[i].group].of, Type::ControlFooting(l) if l > level);
                    // The order of those in the same group is that of the source.
                    if !is_lower && (sums[i].group != group || i >= at) {
                        return error(&n, format!("{} is neither before this item in its group, nor in that of a lower control", upper(&n)));
                    }
                    counters.push(i);
                }
                // It is resolved with the name before it.
                "UPON" if n.is_node_named("qualifier") => {}
                "UPON" => {
                    let detail = self.other_of(&n)?;
                    let is_it = |g: &Group| detail.is_some() && g.other == detail && g.of == Type::Detail;
                    let Some(g) = self.reports[id].groups.iter().position(is_it) else {
                        let name = written(&n);
                        if detail.is_some_and(|d| self.is_of_other_report_of_ibm(id, d, name != upper(&n))) {
                            return error(&n, format!("not supported: UPON {name}, a group of another report (SC26-4301-03, p. 282): docs/using/report-totals.md tells what to write"));
                        }
                        if self.as_cobc() && detail.is_some_and(|d| self.is_of_other_report(id, d)) {
                            return error(&n, format!("not supported: UPON {name}, a group of another report, as cobc 3.2 adds as without UPON, at each GENERATE of this report: leave UPON out for that"));
                        }
                        return error(&n, format!("{} is not a DETAIL of this report", written(&n)));
                    };
                    if items.len() == start {
                        return error(&n, "UPON is only for items which are not in the REPORT SECTION");
                    }
                    if self.as_cobc() && items[start..].iter().any(|i| !i.upon.is_empty()) {
                        return error(&n, "cobc 3.2 takes only one name after UPON");
                    }
                    items[start..].iter_mut().for_each(|i| i.upon.push(g));
                }
                "RESET" => {
                    reset = self.level_in(id, &clause, Some(&n), has_final)?;
                }
                _ => return unsupported(&clause),
            }
        }
        if word == "RESET" && reset >= level {
            return error(&clause, "RESET has to be for a control which is higher than that of the group");
        }
        if times > 1 && self.as_cobc() {
            return error(&clause, "cobc 3.2 does not take several SUM for an item");
        }
        let sum = &mut self.reports[id].sums[at];
        (sum.items, sum.counters, sum.reset) = (items, counters, reset);
        Ok(())
    }

    pub fn picture(&self, entry: &Rc<Tree>) -> Result<Option<Picture>> {
        let Some(clause) = entry.child_named("pictureClause") else { return Ok(None) };
        let [text] = &nodes(&clause)[..] else { return unsupported(&clause) };
        match Picture::parse(&cobaltite_semantics::picture::string_of(text, &self.program.pictures, &|_| None), &self.program.pictures) {
            Ok(p) if p.variable => unsupported(&clause),
            Ok(p) => Ok(Some(p)),
            Err(e) => error(&clause, e),
        }
    }

    /// The lines of a group, and what is printed on them.
    fn describe_lines(&mut self, id: usize, group: usize, entries: &[Rc<Tree>]) -> Result<()> {
        let mut lines: Vec<(At, Rc<Tree>, Vec<Rc<Tree>>)> = Vec::new();
        // The level of the entry with the last LINE: what is on it is below that.
        let mut level = 0;
        for (i, e) in entries.iter().enumerate() {
            for c in nodes(e) {
                match c.name().unwrap_or_default() {
                    "levelNumber" | "dataName" | "pictureClause" | "signClause" | "justifiedClause" | "blankWhenZeroClause"
                    | "lineClause" | "columnClause" | "sourceClause" | "reportSectionValueClause" | "sumClause"
                    | "groupIndicateClause" => {}
                    "reportGroupUsageClause" if upper(&c).ends_with("DISPLAY") => {}
                    "reportGroupTypeClause" | "nextGroupClause" if i == 0 => {}
                    _ => return unsupported(&c),
                }
            }
            let own = level_of(e).unwrap_or_default();
            let is_below = !lines.is_empty() && own > level;
            if let Some(c) = e.child_named("lineClause") {
                if is_below {
                    return error(&c, "not supported: LINE in a group which has it already");
                }
                lines.push((line_number(&c)?, c, Vec::new()));
                level = own;
            }
            let has_line = is_below || e.has_child("lineClause");
            let values = ["sourceClause", "reportSectionValueClause", "sumClause"].iter().filter(|c| e.has_child(c)).count();
            match values {
                0 if e.has_child("columnClause") || e.has_child("pictureClause") => {
                    return error(e, "this item has no SOURCE, VALUE or SUM");
                }
                0 => {}
                1 if has_line => lines.last_mut().expect("was looked at").2.push(e.clone()),
                // Counters do not have to be printed.
                1 if e.has_child("sumClause") && !e.has_child("columnClause") && !self.as_cobc() => {}
                1 => return error(e, "this item is not on any LINE"),
                _ => return error(e, "an item can only have one of SOURCE, VALUE and SUM"),
            }
        }
        for (at, node, items) in lines {
            let line = self.line(id, group, at, node, &items)?;
            self.reports[id].groups[group].lines.push(line);
        }
        Ok(())
    }

    fn line(&mut self, id: usize, group: usize, at: At, node: Rc<Tree>, items: &[Rc<Tree>]) -> Result<Line> {
        // Each with where it starts.
        let (mut fields, mut before): (Vec<(usize, Field)>, _) = (Vec::new(), 0);
        for item in items {
            if let Some((start, field)) = self.field(id, group, item, before)? {
                before = start + field.to.size;
                fields.push((start, field));
            }
        }
        let width = fields.iter().map(|(start, f)| start + f.to.size).max().unwrap_or(1);
        let overlaps = |all: &[(usize, Field)]| {
            let is_over = |i: usize| all[..i].iter().any(|(b, y)| all[i].0 < b + y.to.size && *b < all[i].0 + all[i].1.to.size);
            (0..all.len()).find(|&i| is_over(i))
        };
        // For cobc the spaces at the end of a literal leave what is there.
        if self.as_cobc() && overlaps(&fields).is_some() {
            for (_, f) in &mut fields {
                if let Operand::Text(t) = &mut f.from {
                    t.truncate(t.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1));
                    f.to.size = t.len();
                }
            }
            fields.retain(|(_, f)| f.to.size > 0);
        }
        if let Some(i) = overlaps(&fields) {
            return error(&fields[i].1.node, "not supported: this item is printed over another one");
        }
        let file = self.reports[id].file;
        let longest = self.longest_by_clause(file);
        if longest > 0 && longest < width {
            return error(&node, format!("the records of {} are shorter than this line", self.program.files[file].name));
        }
        if let Some(most) = self.program.settings.longest_report_line().filter(|most| width > *most) {
            return error(&node, format!("not supported: a line of {width} characters, longer than the {most} of REPORT-LINE"));
        }
        let text = self.temporary("(line of a report)", width, crate::lower::Lifetime::Program);
        for (start, f) in &mut fields {
            f.to.address = text.address + *start;
        }
        Ok(Line { at, node, fields: fields.into_iter().map(|f| f.1).collect(), text })
    }

    /// An item which is printed, and where on the line. `before`: where the one
    /// before it ends.
    fn field(&mut self, id: usize, group: usize, entry: &Rc<Tree>, before: usize) -> Result<Option<(usize, Field)>> {
        let once = entry.has_child("groupIndicateClause");
        if once && self.reports[id].groups[group].of != Type::Detail {
            return error(entry, "GROUP INDICATE is only for a group with the TYPE DETAIL");
        }
        let start = match entry.child_named("columnClause") {
            // cobc prints it as well.
            None if self.as_cobc() => before,
            None => return Ok(None),
            Some(c) => {
                let (mut n, mut after) = (None, 0);
                for p in parts(&c) {
                    match p {
                        Part::Word(w) if matches!(w.as_str(), "COLUMN" | "COL" | "NUMBER" | "LEFT" | "IS") => {}
                        Part::Word(w) if is_plus(&w) => after = before,
                        Part::Node(x) if n.is_none() => n = Some(integer(&x)? as usize),
                        _ => return unsupported(&c),
                    }
                }
                match n {
                    Some(n) if n > 0 => after + n - 1,
                    _ => return unsupported(&c),
                }
            }
        };
        let picture = self.picture(entry)?;
        let value = entry.child_named("reportSectionValueClause").map(|c| self.operand(&only(&c)?)).transpose()?;
        let (kind, size) = match (&picture, &value) {
            (Some(p), _) => {
                let place = match entry.child_named("signClause") {
                    None => SignPlace::Last,
                    Some(c) => match (c.has_child("leading"), c.has_child("separate")) {
                        (true, true) => SignPlace::Leading,
                        (false, true) => SignPlace::Trailing,
                        (true, false) => SignPlace::First,
                        (false, false) => SignPlace::Last,
                    },
                };
                let (blank, justified) = (entry.has_child("blankWhenZeroClause"), entry.has_child("justifiedClause"));
                let kind = match self.kind_by_picture(p, Repr::Zoned(place), blank, justified) {
                    Ok(kind) => kind,
                    Err(e) => return error(entry, format!("not supported: an item which {e}")),
                };
                // [MF] An external floating-point item of a report: slice 2.
                if matches!(&kind, Kind::ExternalFloat(_)) {
                    let name = entry.child_named("dataName").map_or_else(|| "the item".to_string(), |n| upper(&n));
                    return error(entry, format!("not yet: REPORT item {name}, an external floating-point item"));
                }
                let is_apart = matches!(place, SignPlace::Leading | SignPlace::Trailing);
                let has_sign = matches!(&kind, Kind::Number(n) if n.signed && is_apart);
                (kind, p.positions as usize + usize::from(has_sign))
            }
            (None, Some(Operand::Text(t))) => (Kind::Text, t.len()),
            _ => return error(entry, "this item needs a PICTURE"),
        };
        let (from, kind) = match (value, kind) {
            (Some(n @ Operand::Number(..)), kind @ Kind::Number(_)) => (n, kind),
            // [MF] As if it were moved, see `VALUE` of the other items (HRLHLHPDF40R).
            (Some(n @ Operand::Number(..)), kind) if self.program.settings.rules.moved_edited_values == Some(true) && kind.numeric_editing().is_some() => {
                if let Some(clause) = entry.child_named("reportSectionValueClause") {
                    self.unsigned_value(&n, &only(&clause)?)?;
                }
                let kind = crate::lower::edited_for_value(&kind).unwrap_or(kind);
                (n, kind)
            }
            (Some(Operand::Number(..)), _) => return error(entry, "only a number can have a numeric VALUE"),
            (Some(Operand::Text(_)), Kind::Number(_)) => return error(entry, "a number needs a numeric VALUE"),
            (Some(Operand::Text(t)), _) if t.len() > size => return error(entry, "the VALUE is longer than the item"),
            (Some(Operand::Figurative(f)), kind @ Kind::Number(_)) => (Operand::Figurative(f), kind),
            (Some(value), _) if value.is_national() => {
                return error(entry, "not supported: national characters in a report");
            }
            // It is not edited, nor put to the right.
            (Some(value), _) => (value, Kind::Text),
            (None, kind) => match entry.child_named("sourceClause") {
                Some(c) => {
                    let [source] = &nodes(&c)[..] else { return unsupported(&c) };
                    // "Sum counter that is part of the report within which the SOURCE clause appears" (HRLHLHRWRI0Z; X3.23-1985,
                    // XIII-51).
                    let is_of_other = |report: usize| report != self.reports[id].other;
                    if self.has_names_of_the_standard() && self.report_of_counter(source)?.is_some_and(is_of_other) {
                        return error(source, format!("{} is an item with SUM of another report, which SOURCE cannot name: move it to an item of WORKING-STORAGE before, and name that", upper(source)));
                    }
                    match self.value(source)? {
                        Value::Operand(from @ Operand::Item(_)) => (from, kind),
                        _ => return unsupported(&c),
                    }
                }
                None => {
                    let sum = self.reports[id].sums.iter().find(|s| Rc::ptr_eq(&s.node, entry));
                    (Operand::Item(sum.expect("has its counter").counter.clone()), kind)
                }
            },
        };
        // It gets its address with the line.
        let (kind, name) = (Rc::new(kind), "(item of a report)".to_string());
        let to = Place { name, area: Area::Own, address: 0, size, kind, subscripts: Vec::new(), cut: None, slides: None, part: None, item: None };
        Ok(Some((start, Field { from, to, once, node: entry.clone() })))
    }

    /// Whether the lines of a group are where they can be.
    fn check_group(&self, id: usize, group: usize) -> Result<()> {
        let report = &self.reports[id];
        let Group { of, lines, node, .. } = &report.groups[group];
        let of = *of;
        let Some(first) = lines.first() else {
            return match of.is_body() && !self.as_cobc() {
                true => Ok(()),
                false => error(node, "not supported: a group without any LINE"),
            };
        };
        for (a, b) in lines.iter().zip(&lines[1..]) {
            match (a.at, b.at) {
                (_, At::Plus(_)) => {}
                (At::Line(a) | At::NextPage(Some(a)), At::Line(b)) if a < b => {}
                _ => return error(&b.node, "not supported: this LINE after the one before it in the group"),
            }
        }
        if let Some(l) = lines.iter().find(|l| l.at == At::Plus(0)) {
            return error(&l.node, "not supported: LINE PLUS 0");
        }
        let Some(Limits { page, heading, first: detail, last, footing }) = report.limits else {
            let is_relative = lines.iter().all(|l| matches!(l.at, At::Plus(_)));
            return if is_relative { Ok(()) } else { error(node, "only a report with PAGE LIMIT can have numbers of lines") };
        };
        // cobc does not start at HEADING.
        let top = if self.as_cobc() { 1 } else { heading };
        let find = |of: Type| report.groups.iter().find(|g| g.of == of);
        let has_body = report.groups.iter().any(|g| g.of.is_body());
        let before_body = if has_body && detail > heading { detail - 1 } else { last };
        // From where to where it can be, and where it is with PLUS 1.
        let (from, to, start) = match of {
            Type::ReportHeading if report.groups[group].next == Some(At::NextPage(None)) => (heading, page, top),
            Type::ReportHeading => (heading, before_body, top),
            Type::PageHeading => {
                let above = find(Type::ReportHeading).filter(|g| g.next != Some(At::NextPage(None)));
                let start = above.and_then(|g| Some((g, g.lines.first()?))).map_or(top, |(g, l)| {
                    let first = match l.at {
                        At::Line(n) | At::NextPage(Some(n)) => n,
                        At::Plus(n) => top + n - 1,
                        At::NextPage(None) => top,
                    };
                    let after = end_from(first, &g.lines) + 1;
                    match g.next {
                        Some(At::Plus(n)) => after + n,
                        Some(At::Line(n)) => after.max(n + 1),
                        _ => after,
                    }
                });
                (heading, before_body, start)
            }
            Type::ControlHeading(_) | Type::Detail => (detail, last, detail),
            Type::ControlFooting(_) => (detail, if self.as_cobc() { last } else { footing }, detail),
            Type::PageFooting if self.as_cobc() => (last + 1, page, last + 1),
            Type::PageFooting => (footing + 1, page, footing + 1),
            Type::ReportFooting if self.as_cobc() || matches!(first.at, At::NextPage(_)) => (heading, page, heading),
            Type::ReportFooting => {
                let footer = find(Type::PageFooting).and_then(|g| Some((g, g.lines.first()?)));
                let end = footer.map_or(footing, |(g, l)| match l.at {
                    At::Line(n) => end_from(n, &g.lines),
                    At::Plus(n) => end_from(footing + n, &g.lines),
                    At::NextPage(_) => page,
                });
                (end + 1, page, end + 1)
            }
        };
        let at = match first.at {
            At::Line(n) => n,
            At::NextPage(n) if of.is_body() || of == Type::ReportFooting => n.unwrap_or(start),
            At::NextPage(_) => return error(&first.node, "NEXT PAGE is not possible for this TYPE"),
            // The first group on the page is at FIRST DETAIL whatever it says.
            At::Plus(_) if of.is_body() => start,
            At::Plus(n) => start + n - 1,
        };
        if at < from || end_from(at, lines) > to {
            return error(node, format!("this group has to be in the lines from {from} to {to} of the page"));
        }
        // After NEXT GROUP with a line the next one starts below it.
        let height = end_from(0, lines);
        let saved = report.groups.iter().filter_map(|g| if let Some(At::Line(n)) = g.next { Some(n) } else { None }).max();
        if of.is_body() && matches!(first.at, At::Plus(_)) && saved.is_some_and(|n| n + 1 + height > to) {
            return error(node, "not supported: this group does not fit below the line of a NEXT GROUP");
        }
        if self.as_cobc() && report.groups[group].next.is_some() && (lines.len() > 1 || !matches!(first.at, At::Plus(_))) {
            return error(node, "not supported: NEXT GROUP, if there is more in the group than one LINE PLUS, as cobc 3.2 does not go by it then");
        }
        if self.as_cobc() && matches!(of, Type::ControlHeading(_)) && matches!(first.at, At::NextPage(_)) {
            return error(node, "not supported: CONTROL HEADING on the NEXT PAGE, as cobc 3.2 prints an empty page before the first one");
        }
        if self.as_cobc() && of == Type::PageFooting && matches!(first.at, At::Plus(_)) {
            return error(node, "not supported: PAGE FOOTING with LINE PLUS, as with cobc 3.2 it has no line of its own then");
        }
        if self.as_cobc() && of == Type::ReportFooting && (lines.len() > 1 || matches!(first.at, At::NextPage(_))) {
            return error(node, "not supported: this REPORT FOOTING, as cobc 3.2 does not print it as it is described");
        }
        Ok(())
    }

    // -- names ---------------------------------------------------------------

    /// LINE-COUNTER or PAGE-COUNTER, of the report whose name it has, or else of
    /// the one it is in, or of the only one.
    pub fn report_counter(&self, node: &Rc<Tree>) -> Result<Place> {
        let report = match node.child_named("reportName") {
            Some(name) => {
                let other = self.other_of(&name)?;
                self.reports.iter().find(|r| Some(r.other) == other)
            }
            None => match (self.current_report, self.reports.as_slice()) {
                (Some(i), all) => all.get(i),
                (None, [one]) => Some(one),
                (None, []) => None,
                (None, _) => return error(node, format!("{} needs the name of its report here", upper(node))),
            },
        };
        match report {
            Some(r) => Ok(if node.has_child("lineCounter") { r.line.clone() } else { r.page.clone() }),
            None => error(node, format!("there is no report in this program for {}", upper(node))),
        }
    }

    /// The counter of an item with SUM, by its place among the other names.
    pub fn sum_counter(&self, other: usize, name: &Tree) -> Result<Option<Place>> {
        let found = self.reports.iter().flat_map(|r| &r.sums).find(|s| s.other == Some(other));
        if found.is_some() && self.as_cobc() {
            return error(name, format!("not supported: {} here, as cobc 3.2 has what was printed last in it", upper(name)));
        }
        Ok(found.map(|s| s.counter.clone()))
    }

    /// USE BEFORE REPORTING
    pub fn describe_reporting(&mut self, clause: &Rc<Tree>, section: ProcedureId) -> Result<()> {
        if upper(clause).starts_with("GLOBAL ") {
            return unsupported(clause);
        }
        let name = only(clause)?;
        let other = self.other_of(&self.name(&name)?.node)?;
        let as_cobc = self.as_cobc();
        let all = self.reports.iter_mut().flat_map(|r| &mut r.groups);
        let Some(group) = all.into_iter().find(|g| other.is_some() && g.other == other) else {
            // It can be missing because of another error.
            return match self.errors.is_empty() {
                true => error(&name, format!("{} is not a group of a report", upper(&name))),
                false => Ok(()),
            };
        };
        let is_on_next = matches!(group.lines.first().map(|l| l.at), Some(At::NextPage(_)));
        if as_cobc && (!matches!(group.of, Type::ControlHeading(_) | Type::ControlFooting(_)) || is_on_next) {
            return error(clause, "not supported: USE BEFORE REPORTING for this group, as cobc 3.2 does not execute it for each one");
        }
        if group.declarative.replace(section).is_some() {
            return error(clause, format!("there are several declaratives for {}", upper(&name)));
        }
        Ok(())
    }

    /// The places of all reports, for [`Program::report_storage`].
    pub fn report_storage(&self) -> ReportStorage {
        let mut out = ReportStorage::default();
        for r in &self.reports {
            let own = [&r.line, &r.page, &r.state, &r.printed, &r.to, &r.has_body, &r.has_heading, &r.next];
            let more = [&r.whole, &r.is_fresh, &r.ends_page, &r.level, &r.suppressed];
            out.places.extend(own.into_iter().chain(more).cloned());
            out.places.extend(r.controls.iter().flat_map(|c| [c.before.clone(), c.now.clone()]));
            out.places.extend(r.sums.iter().map(|s| s.counter.clone()));
            for g in &r.groups {
                out.places.push(g.is_first.clone());
                out.lines.extend(g.lines.iter().map(|l| (l.text.clone(), l.fields.iter().map(|f| f.to.clone()).collect())));
            }
        }
        out
    }

    // -- statements ----------------------------------------------------------

    /// `None` if it could not be described.
    fn report(&self, name: &Rc<Tree>) -> Result<Option<usize>> {
        let other = self.other_of(name)?;
        match self.reports.iter().position(|r| Some(r.other) == other) {
            None if self.errors.is_empty() => error(name, format!("{} is not a report of this program", written(name))),
            found => Ok(found),
        }
    }

    pub fn initiate(&mut self, s: &Rc<Tree>) -> Result<()> {
        for name in nodes(s) {
            if let Some(i) = self.report(&name)? {
                self.run(self.reports[i].initiate, s);
            }
        }
        Ok(())
    }

    pub fn terminate(&mut self, s: &Rc<Tree>) -> Result<()> {
        for name in nodes(s) {
            if let Some(i) = self.report(&name)? {
                self.run(self.reports[i].terminate, s);
            }
        }
        Ok(())
    }

    /// Also for summary reporting: with the name of a report, all is done but the
    /// printing of a DETAIL.
    pub fn generate(&mut self, s: &Rc<Tree>) -> Result<()> {
        let name = only_of(s, |c| !c.is_node_named("qualifier"))?;
        let other = self.other_of(&name)?;
        let named = |g: &Group| other.is_some() && g.other == other;
        let group = self.reports.iter().enumerate().find_map(|(i, r)| Some((i, r.groups.iter().position(named)?)));
        let (id, detail) = match group {
            Some((id, g)) if self.reports[id].groups[g].of == Type::Detail => (id, Some(g)),
            Some(_) => return error(&name, format!("{} is not a DETAIL", written(&name))),
            None => match self.report(&name)? {
                Some(id) => (id, None),
                None => return Ok(()),
            },
        };
        // GENERATE of the report does for its only DETAIL what GENERATE of that does, but for the lines (HRLHLHRWRI11, general rule 11;
        // X3.23-1985, XIII-58 and 59).
        let groups = &self.reports[id].groups;
        let details: Vec<usize> = (0..groups.len()).filter(|&g| groups[g].of == Type::Detail).collect();
        let is_summary = detail.is_none();
        // [IBM] As if there were a GENERATE for each DETAIL, but with one control break (SC26-4301-03, p. 214; GC26-3857-3, p. 277).
        // cobc 3.2 takes several too, and adds once for all of them.
        if is_summary && details.len() > 1 {
            let report = &self.reports[id].name;
            if !self.rules.sums_by_sources() && !self.as_cobc() {
                return error(&name, format!("the report {report} has more than one DETAIL, and then GENERATE has to name one of them and not the report"));
            }
            if details.iter().any(|&g| groups[g].declarative.is_some()) {
                return error(&name, format!("not supported: GENERATE of the report {report} with more than one DETAIL, as one of them has a USE BEFORE REPORTING, and no manual says whether it is performed"));
            }
        }
        let is_once = is_summary && details.len() > 1 && self.as_cobc();
        let added = detail.map_or_else(|| details.clone(), |d| vec![d]);
        self.run(self.reports[id].control, s);
        for i in 0..self.reports[id].sums.len() {
            let sum = &self.reports[id].sums[i];
            // As many times as UPON names it (HRLHLHRWRI10; X3.23-1985, XIII-54). UPON counts before SOURCE (SC26-4301-03, p. 184).
            let times = |x: &Addend| match (&x.upon[..], &x.sources[..]) {
                ([], []) => 1,
                (upon, _) if is_once && !upon.is_empty() => 1,
                ([], named) | (named, _) => named.iter().filter(|g| added.contains(g)).count(),
            };
            let items = sum.items.iter().flat_map(|x| std::iter::repeat_n(x.value.clone(), times(x))).collect();
            let (counter, node) = (sum.counter.clone(), sum.node.clone());
            self.add_to(&counter, items, &node);
        }
        if let Some(g) = detail {
            self.run(self.reports[id].groups[g].routine, s);
        } else if let Some(section) = details.first().and_then(|&g| self.reports[id].groups[g].declarative) {
            let suppressed = self.reports[id].suppressed.clone();
            self.set_to_number(&suppressed, number(0), s);
            self.run(Routine { first: self.starts[section], last: section }, s);
        }
        if self.as_cobc() {
            if detail.is_none() {
                self.run(self.reports[id].summary, s);
            }
            let line = self.reports[id].line.clone();
            self.assign(line.clone(), difference(of(&line), number(1)), s);
        }
        Ok(())
    }

    /// ADD of all of these at once.
    fn add_to(&mut self, counter: &Place, items: Vec<Expression>, node: &Tree) {
        if items.is_empty() {
            return;
        }
        let mut all = items.into_iter().fold(of(counter), |a, b| binary(Operator::Add, a, b));
        let wanted = decimals(&all);
        if let Err(e) = self.shaped(&mut all, wanted, node).and_then(|_| self.host_arithmetic(&all, node)) {
            self.fail(e);
            return;
        }
        self.assign(counter.clone(), all, node);
    }

    pub fn suppress(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let section = self.declarative_of(context.procedure);
        let is_for = |g: &Group| section.is_some() && g.declarative == section;
        let flag = self.reports.iter().find(|r| r.groups.iter().any(is_for)).map(|r| r.suppressed.clone());
        match flag {
            Some(flag) => {
                self.assign(flag, number(1), s);
                Ok(())
            }
            None if self.errors.is_empty() => error(s, "SUPPRESS is only possible in a section with USE BEFORE REPORTING"),
            None => Ok(()),
        }
    }

    // -- routines ------------------------------------------------------------

    fn routine(&mut self, name: &str) -> Routine {
        self.procedures.push(name.to_string());
        Routine { first: self.block(), last: self.procedures.len() - 1 }
    }

    /// Performs it.
    fn run(&mut self, r: Routine, node: &Tree) {
        let then = self.block();
        self.end(End::Perform { first: r.first, last: r.last, then, again: false }, node, then);
    }

    fn define(&mut self, r: Routine, node: &Tree, body: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.current, r.first);
        body(self);
        // It never gets to the next one.
        self.end(End::Return { procedure: r.last, next: r.first }, node, before);
    }

    pub(crate) fn when(&mut self, condition: Condition, node: &Tree, body: impl FnOnce(&mut Self)) {
        self.choose(condition, node, body, |_| {});
    }

    pub(crate) fn choose(&mut self, condition: Condition, node: &Tree, yes: impl FnOnce(&mut Self), no: impl FnOnce(&mut Self)) {
        let (first, second, after) = (self.block(), self.block(), self.block());
        self.end(End::Branch { condition, yes: first, no: second }, node, first);
        yes(self);
        self.end(End::Jump(after), node, second);
        no(self);
        self.end(End::Jump(after), node, after);
    }

    fn set_to_number(&mut self, to: &Place, value: Expression, node: &Tree) {
        self.assign(to.clone(), value, node);
    }

    /// Adds the routines of all reports.
    pub fn lower_reports(&mut self) {
        // There will be no program.
        if !self.errors.is_empty() {
            return;
        }
        self.segment = None;
        // To have them while blocks are added.
        let reports = std::mem::take(&mut self.reports);
        for r in &reports {
            self.lower_report(r);
        }
        self.reports = reports;
    }

    fn lower_report(&mut self, r: &Report) {
        let Some(node) = r.groups.first().map(|g| g.node.clone()) else { return };
        let node = &*node;
        let fails = |l: &mut Self, relation: Relation, what: &str| {
            let text = format!("{what}: the report {}", r.name);
            l.when(is(of(&r.state), relation, 0), node, |l| l.add(Operation::Fail(text), node));
        };
        self.define(r.initiate, node, |l| {
            fails(l, Relation::NotEqual, "INITIATE without TERMINATE before it");
            let body = [&r.line, &r.printed, &r.has_body, &r.has_heading, &r.next];
            let rest = [&r.whole, &r.is_fresh, &r.ends_page, &r.suppressed];
            body.into_iter().chain(rest).for_each(|p| l.set_to_number(p, number(0), node));
            l.set_to_number(&r.state, number(INITIATED), node);
            l.set_to_number(&r.page, number(1), node);
            for s in &r.sums {
                l.set_to_number(&s.counter, number(0), &s.node);
            }
            l.mark_first(r);
        });
        self.define(r.control, node, |l| {
            fails(l, Relation::Equal, "GENERATE without INITIATE");
            let is_first = is(of(&r.state), Relation::Equal, INITIATED);
            l.choose(is_first, node, |l| l.begin(r, node), |l| l.control_break(r, node));
        });
        // Without PAGE LIMIT it is never run, as there are no pages to turn.
        self.define(r.turn, node, |l| match r.limits {
            None => {}
            Some(_) if l.as_cobc() => l.turn_as_cobc(r, node),
            Some(_) => l.turn(r, node),
        });
        self.define(r.terminate, node, |l| {
            fails(l, Relation::Equal, "TERMINATE without INITIATE");
            l.when(is(of(&r.state), Relation::Equal, GENERATING), node, |l| l.finish(r, node));
            l.set_to_number(&r.state, number(0), node);
        });
        self.define(r.summary, node, |l| {
            if l.as_cobc() {
                l.when(is_set(&r.is_fresh), node, |l| l.start_as_cobc(r, None, node));
            }
        });
        for (i, g) in r.groups.iter().enumerate() {
            self.define(g.routine, &g.node, |l| l.present(r, i));
        }
    }

    /// GROUP INDICATE is for what comes next.
    fn mark_first(&mut self, r: &Report) {
        for g in r.groups.iter().filter(|g| g.of == Type::Detail) {
            self.set_to_number(&g.is_first, number(1), &g.node);
        }
    }

    fn run_group(&mut self, r: &Report, of: Type, node: &Tree) {
        if let Some(g) = r.groups.iter().find(|g| g.of == of) {
            self.run(g.routine, node);
        }
    }

    fn copy(&mut self, from: &Place, to: &Place, node: &Tree) {
        self.add(Operation::Move { from: Operand::Item(from.clone()), to: vec![to.clone()] }, node);
    }

    /// The first GENERATE.
    fn begin(&mut self, r: &Report, node: &Tree) {
        self.set_to_number(&r.state, number(GENERATING), node);
        if self.as_cobc() {
            self.set_to_number(&r.line, number(1), node);
            self.set_to_number(&r.is_fresh, number(1), node);
        } else if !self.rules.fills_report_pages() {
            self.add(Operation::PrintPage { file: r.file, starts: true }, node);
        }
        self.run_group(r, Type::ReportHeading, node);
        self.run_group(r, Type::PageHeading, node);
        if self.as_cobc() {
            self.go_to_first_detail(r, node);
        }
        for c in &r.controls {
            self.copy(&c.place, &c.before, node);
        }
        for level in 0..=r.controls.len() {
            self.run_group(r, Type::ControlHeading(level), node);
        }
    }

    /// Any other GENERATE: the footings and headings if a control has changed.
    fn control_break(&mut self, r: &Report, node: &Tree) {
        // After the last one the program had to see the line before.
        if self.as_cobc() {
            self.set_to_number(&r.line, sum(of(&r.line), number(1)), node);
            self.set_to_number(&r.is_fresh, number(1), node);
        }
        self.set_to_number(&r.level, number(MANY), node);
        for (i, c) in r.controls.iter().enumerate().rev() {
            let [now, before] = [&c.place, &c.before].map(|p| Operand::Item(p.clone()));
            self.when(Condition::Texts(now, Relation::NotEqual, before), node, |l| {
                l.set_to_number(&r.level, number(i as i128 + 1), node);
            });
        }
        self.when(is(of(&r.level), Relation::Less, MANY), node, |l| {
            if l.as_cobc() {
                // Before the controls change, so that the page has the new ones.
                for (level, g) in footings_of(r) {
                    let is_next = both(is_set(&r.is_fresh), is(of(&r.level), Relation::LessOrEqual, level as i128));
                    l.when(is_next, node, |l| l.start_as_cobc(r, Some(g), node));
                }
            }
            // For the footings the controls have what they had before.
            for c in &r.controls {
                l.copy(&c.place, &c.now, node);
                l.copy(&c.before, &c.place, node);
            }
            l.footings(r, 1, node);
            if l.as_cobc() {
                l.when(is_set(&r.ends_page), node, |l| l.set_to_number(&r.next, number(MANY), node));
                l.set_to_number(&r.ends_page, number(0), node);
            }
            for c in &r.controls {
                l.copy(&c.now, &c.place, node);
                l.copy(&c.now, &c.before, node);
            }
            // For cobc only a control break with a footing counts.
            if !l.as_cobc() {
                l.mark_first(r);
            }
            for level in 1..=r.controls.len() {
                l.when(is(of(&r.level), Relation::LessOrEqual, level as i128), node, |l| {
                    l.run_group(r, Type::ControlHeading(level), node);
                });
            }
        });
    }

    /// The control footings from the lowest one up to that of the break, but none
    /// above the level `highest`.
    fn footings(&mut self, r: &Report, highest: usize, node: &Tree) {
        for level in (highest..=r.controls.len()).rev() {
            self.when(is(of(&r.level), Relation::LessOrEqual, level as i128), node, |l| {
                l.run_group(r, Type::ControlFooting(level), node);
                if l.as_cobc() {
                    if let Some(c) = level.checked_sub(1).map(|i| &r.controls[i]) {
                        l.copy(&c.now, &c.place, node);
                    }
                    if r.groups.iter().any(|g| g.of == Type::ControlFooting(level)) {
                        l.mark_first(r);
                    }
                }
                for s in r.sums.iter().filter(|s| s.reset == level) {
                    l.set_to_number(&s.counter, number(0), &s.node);
                }
            });
        }
    }

    /// TERMINATE, if there was a GENERATE.
    fn finish(&mut self, r: &Report, node: &Tree) {
        self.set_to_number(&r.state, number(ENDING), node);
        self.set_to_number(&r.level, number(0), node);
        self.set_to_number(&r.is_fresh, number(0), node);
        for c in &r.controls {
            self.copy(&c.place, &c.now, node);
            self.copy(&c.before, &c.place, node);
        }
        self.footings(r, 0, node);
        self.run_group(r, Type::PageFooting, node);
        if self.as_cobc() {
            self.fill_last_page(r, node);
        }
        self.run_group(r, Type::ReportFooting, node);
        // TERMPAGE of Micro Focus, the default: the last page of a report with PAGE is filled with empty lines up to
        // its last line (HRCDRHCDIR6Y), as a page is before the next one (NORWHARDPAGE, HRCDRHCDIR5T).
        if self.rules.fills_report_pages() && self.program.settings.flags.term_page {
            // Also with RWHARDPAGE: its form feed readies the paper for the next page (HRCDRHCDIR5T), while TERMPAGE is
            // about the last page of a report file (HRCDRHCDIR6Y).
            if let Some(limits) = r.limits {
                let page = limits.page;
                self.when(is(of(&r.printed), Relation::Less, page), node, |l| {
                    l.empty_lines(r, difference(number(page), of(&r.printed)), node);
                });
            }
        }
        for c in &r.controls {
            self.copy(&c.now, &c.place, node);
        }
    }

    /// To the next page.
    fn turn(&mut self, r: &Report, node: &Tree) {
        self.run_group(r, Type::PageFooting, node);
        self.new_page(r, node);
        self.run_group(r, Type::PageHeading, node);
        // From NEXT GROUP of the last group.
        self.when(is(of(&r.next), Relation::Greater, 0), node, |l| {
            l.set_to_number(&r.line, of(&r.next), node);
            l.set_to_number(&r.next, number(0), node);
        });
    }

    fn new_page(&mut self, r: &Report, node: &Tree) {
        if self.rules.fills_report_pages() && self.program.settings.flags.rw_hard_page {
            // RWHARDPAGE: after the last item printed on a page a form feed in place of the empty lines, which readies
            // the paper for the next page (HRCDRHCDIR5T); after a full page too, as the page sets no condition.
            self.add(Operation::PrintPage { file: r.file, starts: false }, node);
        } else if self.rules.fills_report_pages() {
            // Empty lines up to the last one of the page, from where the next page goes on
            // as from a form feed (NORWHARDPAGE, HRCDRHCDIR5T).
            // Without PAGE LIMIT a page has no last line to fill up to; only NEXT PAGE of a report
            // heading comes here then.
            let Some(limits) = r.limits else {
                return self.fail(error::<()>(node, "not supported: NEXT PAGE in a report without PAGE LIMIT, as Micro Focus fills pages up to it").unwrap_err());
            };
            let page = limits.page;
            self.when(is(of(&r.printed), Relation::Less, page), node, |l| {
                l.empty_lines(r, difference(number(page), of(&r.printed)), node);
            });
        } else {
            self.add(Operation::PrintPage { file: r.file, starts: false }, node);
        }
        self.set_to_number(&r.page, sum(of(&r.page), number(1)), node);
        for place in [&r.line, &r.printed, &r.has_body, &r.has_heading] {
            self.set_to_number(place, number(0), node);
        }
        self.mark_first(r);
    }

    /// All for one group, when it is its turn.
    fn present(&mut self, r: &Report, group: usize) {
        let g = &r.groups[group];
        let node = &*g.node;
        if matches!(g.of, Type::ControlFooting(_)) {
            self.total(r, group);
        }
        if self.as_cobc() && g.of.is_body() {
            // All lines of a DETAIL are looked at together.
            match g.of == Type::Detail && g.lines.len() > 1 {
                true => self.start_as_cobc(r, Some(g), node),
                false => self.when(is_set(&r.is_fresh), node, |l| l.start_as_cobc(r, Some(g), node)),
            }
        }
        let Some(section) = g.declarative else { return self.print_group(r, g) };
        self.set_to_number(&r.suppressed, number(0), node);
        self.run(Routine { first: self.starts[section], last: section }, node);
        self.when(is(of(&r.suppressed), Relation::Equal, 0), node, |l| l.print_group(r, g));
    }

    /// Adds the counters of a control footing to others in it, and then to those
    /// of higher ones.
    fn total(&mut self, r: &Report, group: usize) {
        for is_own in [true, false] {
            for s in r.sums.iter().filter(|s| (s.group == group) == is_own) {
                let from = s.counters.iter().map(|&i| &r.sums[i]).filter(|x| x.group == group);
                let from = from.map(|x| of(&x.counter)).collect();
                self.add_to(&s.counter, from, &s.node);
            }
        }
    }

    fn print_group(&mut self, r: &Report, g: &Group) {
        if g.lines.is_empty() {
            return;
        }
        let node = &*g.node;
        let last_once = g.lines.iter().rposition(|l| l.fields.iter().any(|f| f.once));
        for (i, line) in g.lines.iter().enumerate() {
            match (self.as_cobc(), r.limits) {
                (true, _) => self.find_line_as_cobc(r, g, line),
                (false, Some(limits)) if i == 0 => self.find_first_line(r, g, line, limits),
                (false, _) => self.find_line(r, line),
            }
            self.print_line(r, g, line);
            if last_once == Some(i) {
                self.set_to_number(&g.is_first, number(0), node);
            }
        }
        match g.of {
            Type::ReportHeading => self.set_to_number(&r.has_heading, number(1), node),
            of if of.is_body() => self.set_to_number(&r.has_body, number(1), node),
            _ => {}
        }
        match (g.next, g.of) {
            (None, _) => {}
            (Some(next), _) if self.as_cobc() => {
                let (to, value) = match next {
                    At::Plus(n) => (&r.next, n as i128),
                    // Other footings are still on this page.
                    _ if matches!(g.of, Type::ControlFooting(_)) => (&r.ends_page, 1),
                    _ => (&r.next, MANY),
                };
                // Those of the last footings do not count.
                self.when(is(of(&r.state), Relation::Equal, GENERATING), node, |l| l.set_to_number(to, number(value), node));
            }
            (Some(At::Line(n)), Type::ReportHeading) => {
                self.when(is(of(&r.line), Relation::Less, n), node, |l| l.set_to_number(&r.line, number(n), node));
            }
            (Some(At::Plus(n)), Type::ReportHeading) => self.set_to_number(&r.line, sum(of(&r.line), number(n)), node),
            (Some(At::NextPage(_)), Type::ReportHeading) => self.new_page(r, node),
            // Only that of the highest footing counts.
            (Some(next), Type::ControlFooting(level)) => {
                self.when(is(of(&r.level), Relation::Equal, level as i128), node, |l| l.after_group(r, next, node));
            }
            (Some(next), _) => self.after_group(r, next, node),
        }
    }

    /// NEXT GROUP of a group in the body of the page. Once LINE-COUNTER is that of
    /// FOOTING, nothing more fits on the page.
    fn after_group(&mut self, r: &Report, next: At, node: &Tree) {
        let footing = r.limits.map(|l| l.footing);
        match (next, footing) {
            (At::Plus(n), _) => {
                self.set_to_number(&r.line, sum(of(&r.line), number(n)), node);
                if let Some(footing) = footing {
                    let is_below = is(of(&r.line), Relation::Greater, footing);
                    self.when(is_below, node, |l| l.set_to_number(&r.line, number(footing), node));
                }
            }
            (At::Line(n), Some(footing)) => self.choose(
                is(of(&r.line), Relation::Less, n),
                node,
                |l| l.set_to_number(&r.line, number(n), node),
                |l| {
                    l.set_to_number(&r.next, number(n), node);
                    l.set_to_number(&r.line, number(footing), node);
                },
            ),
            (At::NextPage(_), Some(footing)) => self.set_to_number(&r.line, number(footing), node),
            (_, None) => unreachable!("needs PAGE LIMIT"),
        }
    }

    /// Finds [`Report::to`] for a line which is not the first one of its group, or
    /// in a report without pages.
    fn find_line(&mut self, r: &Report, line: &Line) {
        let to = match line.at {
            At::Plus(n) => sum(of(&r.line), number(n)),
            At::Line(n) => number(n),
            At::NextPage(_) => unreachable!("was looked at"),
        };
        self.set_to_number(&r.to, to, &line.node);
    }

    /// Finds [`Report::to`] for the first line of a group, on another page if it
    /// does not fit on this one.
    fn find_first_line(&mut self, r: &Report, g: &Group, line: &Line, limits: Limits) {
        let node = &*line.node;
        let after = |n: u32| sum(of(&r.line), number(n));
        match (g.of, line.at) {
            (of_group, At::Plus(n)) if of_group.is_body() => {
                let last = if matches!(of_group, Type::ControlFooting(_)) { limits.footing } else { limits.last };
                let is_full = is(after(n + end_from(0, &g.lines)), Relation::Greater, last);
                self.when(both(is_set(&r.has_body), is_full), node, |l| l.run(r.turn, node));
                self.choose(
                    is_set(&r.has_body),
                    node,
                    |l| l.set_to_number(&r.to, after(n), node),
                    |l| {
                        l.set_to_number(&r.to, after(1), node);
                        let is_above = is(of(&r.to), Relation::Less, limits.first);
                        l.when(is_above, node, |l| l.set_to_number(&r.to, number(limits.first), node));
                    },
                );
            }
            (of_group, At::Line(n)) if of_group.is_body() => {
                // Twice, as a NEXT GROUP can have left the top of the next page free.
                for _ in 0..2 {
                    self.when(is(of(&r.line), Relation::GreaterOrEqual, n), node, |l| l.run(r.turn, node));
                }
                self.set_to_number(&r.to, number(n), node);
            }
            (of_group, At::NextPage(n)) if of_group.is_body() => {
                self.when(is_set(&r.has_body), node, |l| l.run(r.turn, node));
                match n {
                    Some(n) => self.set_to_number(&r.to, number(n), node),
                    None => {
                        self.set_to_number(&r.to, after(1), node);
                        let is_above = is(of(&r.to), Relation::Less, limits.first);
                        self.when(is_above, node, |l| l.set_to_number(&r.to, number(limits.first), node));
                    }
                }
            }
            (Type::ReportFooting, At::NextPage(n)) => {
                self.new_page(r, node);
                self.set_to_number(&r.to, number(n.unwrap_or(limits.heading)), node);
            }
            (_, At::Line(n)) => self.set_to_number(&r.to, number(n), node),
            (Type::PageHeading, At::Plus(n)) => self.choose(
                is_set(&r.has_heading),
                node,
                |l| l.set_to_number(&r.to, after(n), node),
                |l| l.set_to_number(&r.to, number(limits.heading + n - 1), node),
            ),
            (Type::PageFooting, At::Plus(n)) => self.set_to_number(&r.to, number(limits.footing + n), node),
            // After PAGE FOOTING, if there is one.
            (Type::ReportFooting, At::Plus(n)) => self.choose(
                is(of(&r.line), Relation::Less, limits.footing),
                node,
                |l| l.set_to_number(&r.to, number(limits.footing + n), node),
                |l| l.set_to_number(&r.to, after(n), node),
            ),
            (_, At::Plus(n)) => self.set_to_number(&r.to, number(limits.heading + n - 1), node),
            (_, At::NextPage(_)) => unreachable!("was looked at"),
        }
    }

    /// Puts together what is on a line, and prints it. LINE-COUNTER is that of
    /// the line then.
    fn print_line(&mut self, r: &Report, g: &Group, line: &Line) {
        let node = &*line.node;
        let (as_cobc, page) = (self.as_cobc(), r.limits.map_or(0, |l| l.page));
        if as_cobc {
            self.set_to_number(&r.printed, difference(of(&r.line), number(1)), node);
        }
        self.set_to_number(&r.line, of(&r.to), node);
        if as_cobc && g.of == Type::ReportFooting {
            self.when(is(of(&r.line), Relation::Greater, page), node, |l| l.set_to_number(&r.line, number(0), node));
        }
        self.add(Operation::Move { from: Operand::Figurative(Figurative::Space), to: vec![line.text.clone()] }, node);
        for f in &line.fields {
            let put = |l: &mut Self| {
                if let Err(e) = l.move_to(f.from.clone(), vec![(f.to.clone(), f.node.clone())], &f.node) {
                    l.fail(e);
                }
            };
            match f.once {
                true => self.when(is_set(&g.is_first), &f.node, put),
                false => put(self),
            }
        }
        let lines = difference(of(&r.to), of(&r.printed));
        self.add(Operation::Print { file: r.file, lines, text: Some(line.text.clone()) }, node);
        if !as_cobc {
            return self.set_to_number(&r.printed, of(&r.line), node);
        }
        self.set_to_number(&r.line, sum(of(&r.to), number(1)), node);
        if g.of == Type::ReportFooting {
            self.when(is(of(&r.line), Relation::Greater, page), node, |l| l.set_to_number(&r.line, number(0), node));
        }
    }

    // -- what cobc does ------------------------------------------------------
    //
    // Here LINE-COUNTER is that of the line which is printed next. After GENERATE
    // the program sees one less, the line which was printed last, and the next
    // GENERATE corrects that. TERMINATE does not, so the last page has a line more.

    fn empty_lines(&mut self, r: &Report, lines: Expression, node: &Tree) {
        self.add(Operation::Print { file: r.file, lines, text: None }, node);
    }

    fn turn_as_cobc(&mut self, r: &Report, node: &Tree) {
        self.run_group(r, Type::PageFooting, node);
        let page = r.limits.expect("was looked at").page;
        // The last line of the page can be left out.
        let rest = difference(sum(number(page), of(&r.whole)), of(&r.line));
        self.when(is(of(&r.line), Relation::Less, page), node, |l| l.empty_lines(r, rest, node));
        self.set_to_number(&r.page, sum(of(&r.page), number(1)), node);
        for (place, value) in [(&r.line, 1), (&r.has_body, 0), (&r.next, 0), (&r.whole, 0)] {
            self.set_to_number(place, number(value), node);
        }
        self.mark_first(r);
        self.run_group(r, Type::PageHeading, node);
    }

    /// After the last PAGE FOOTING.
    fn fill_last_page(&mut self, r: &Report, node: &Tree) {
        let page = r.limits.expect("was looked at").page;
        let goes_on = r.groups.iter().any(|g| !g.of.is_body());
        self.choose(
            is(of(&r.line), Relation::Less, page),
            node,
            |l| {
                l.empty_lines(r, difference(number(page), of(&r.line)), node);
                l.set_to_number(&r.line, number(page), node);
            },
            |l| {
                let least = if goes_on { page } else { page + 1 };
                l.when(is(of(&r.line), Relation::GreaterOrEqual, least), node, |l| l.set_to_number(&r.line, number(1), node));
            },
        );
    }

    /// The first group of a GENERATE gets its page before anything else is done for
    /// it, such as its declarative. Of the lines of a DETAIL only those count which
    /// are more than one line on, so that the others can go on on the next page.
    fn start_as_cobc(&mut self, r: &Report, g: Option<&Group>, node: &Tree) {
        let last = r.limits.expect("was looked at").last;
        let wide = |l: &Line| if let At::Plus(n @ 2..) = l.at { n } else { 0 };
        let height = match g {
            Some(g) if g.of == Type::Detail && g.lines.len() > 1 => g.lines.iter().map(wide).sum(),
            _ => 0,
        };
        let is_below = is(sum(of(&r.line), number(height)), Relation::Greater, last);
        let is_body = is_set(&r.has_body);
        self.when(both(is_body, is_below), node, |l| {
            let is_wanted = is(of(&r.next), Relation::Equal, MANY);
            l.when(is_wanted, node, |l| l.set_to_number(&r.whole, number(1), node));
            l.run(r.turn, node);
        });
        self.go_to_first_detail(r, node);
        self.set_to_number(&r.is_fresh, number(0), node);
    }

    fn go_to_first_detail(&mut self, r: &Report, node: &Tree) {
        let first = r.limits.expect("was looked at").first;
        self.when(is(of(&r.line), Relation::Less, first), node, |l| {
            l.empty_lines(r, difference(number(first), of(&r.line)), node);
            l.set_to_number(&r.line, number(first), node);
        });
    }

    /// Each line of a group is looked at alone, so that a group can go on on the
    /// next page. Footings have to end at LAST DETAIL as well.
    fn turn_if_full_as_cobc(&mut self, r: &Report, g: &Group, line: &Line) {
        if !g.of.is_body() {
            return;
        }
        let node = &*line.node;
        let limits = r.limits.expect("was looked at");
        let at = sum(of(&r.line), of(&r.next));
        let is_full = match line.at {
            At::Plus(n) => both(
                is(at.clone(), Relation::NotEqual, limits.first),
                is(sum(at, number(n as i128 - 1)), Relation::Greater, limits.last),
            ),
            At::Line(n) => is(at, Relation::Greater, n),
            At::NextPage(_) => is_set(&r.has_body),
        };
        let has_footing = r.groups.iter().any(|g| g.of == Type::PageFooting);
        self.when(is_full, node, |l| {
            match line.at {
                // The lines before it are printed already.
                At::Plus(n @ 2..) if !has_footing => {
                    let is_started = both(is(of(&r.next), Relation::Equal, 0), is(of(&r.line), Relation::LessOrEqual, limits.last));
                    l.when(is_started, node, |l| {
                        l.empty_lines(r, number(n - 1), node);
                        l.set_to_number(&r.line, sum(of(&r.line), number(n - 1)), node);
                    });
                }
                _ => {}
            }
            l.set_to_number(&r.whole, number(1), node);
            l.run(r.turn, node);
            if let At::Plus(_) = line.at {
                l.go_to_first_detail(r, node);
            }
        });
    }

    fn find_line_as_cobc(&mut self, r: &Report, g: &Group, line: &Line) {
        let node = &*line.node;
        let limits = r.limits.expect("was looked at");
        self.turn_if_full_as_cobc(r, g, line);
        match line.at {
            At::Plus(n) if g.of.is_body() => self.choose(
                is(sum(of(&r.line), of(&r.next)), Relation::Equal, limits.first),
                node,
                |l| l.set_to_number(&r.to, number(limits.first), node),
                |l| l.set_to_number(&r.to, sum(sum(of(&r.line), of(&r.next)), number(n as i128 - 1)), node),
            ),
            At::Plus(n) => self.set_to_number(&r.to, sum(of(&r.line), number(n as i128 - 1)), node),
            At::NextPage(n) => self.set_to_number(&r.to, number(n.unwrap_or(limits.first)), node),
            At::Line(n) => {
                // This page is not filled, and has no heading.
                if g.of == Type::ReportFooting {
                    self.when(is(of(&r.line), Relation::Greater, n), node, |l| {
                        l.set_to_number(&r.line, number(1), node);
                        l.set_to_number(&r.page, sum(of(&r.page), number(1)), node);
                    });
                }
                self.set_to_number(&r.to, number(n), node);
            }
        }
        if g.of.is_body() {
            self.set_to_number(&r.next, number(0), node);
        }
    }
}

/// The control footings from the lowest one.
fn footings_of(r: &Report) -> impl Iterator<Item = (usize, &Group)> {
    let find = |level: usize| Some((level, r.groups.iter().find(|g| g.of == Type::ControlFooting(level))?));
    (1..=r.controls.len()).rev().filter_map(find)
}

fn level_of(entry: &Rc<Tree>) -> Option<u32> {
    let level = entry.child_named("levelNumber")?;
    text_of(&level).trim().parse().ok()
}

fn line_number(clause: &Rc<Tree>) -> Result<At> {
    let (mut number, mut plus, mut next) = (None, false, false);
    for p in parts(clause) {
        match p {
            Part::Word(w) => match w.as_str() {
                "LINE" | "NUMBER" | "IS" | "ON" => {}
                w if is_plus(w) && number.is_none() && !plus => plus = true,
                "NEXT" if !next => next = true,
                "PAGE" if next => {}
                _ => return unsupported(clause),
            },
            Part::Node(n) if number.is_none() && !next => number = Some(integer(&n)?),
            Part::Node(_) => return unsupported(clause),
        }
    }
    match (number, plus, next) {
        (Some(n), true, false) => Ok(At::Plus(n)),
        (Some(n), false, false) if n > 0 => Ok(At::Line(n)),
        (n, false, true) if n != Some(0) => Ok(At::NextPage(n)),
        _ => unsupported(clause),
    }
}
