//! How a look at a place is written in Java. Every look before a use is written here (design/calls.md, "How Java looks at places"): the
//! others say which places are looked at (`missing.rs`, `reach.rs`, `undefined.rs`, `unknown.rs`) and when control comes to them. Only a
//! CALL of a library routine has an order of its own.
//!
//! There are two kinds of looks:
//!
//! - **At the bytes** of a place: are they known, are they defined ([`Bytes`]). They come first, for every place of an operation or
//!   comparison, also for one which control does not come to. So a place which cannot be found says nothing: its code is in a lambda, and
//!   the operation ends the run where it evaluates it.
//! - **At the place**: is the parameter given, is the place within the bytes given ([`Question`]). They come after those, as steps in the
//!   order of `run`, and only where control comes to the place.
//!
//! The looks of a statement with several operations stand before each of them ([`has_own_looks`]), so a later one is looked at with what the
//! earlier ones have changed. A receiver whose place an earlier receiver of the same operation changes, and each one behind it, has a
//! [`Turn`]: all its looks stand between the storing of the receiver before it and its own.
//!
//! Java lets a lambda read only variables which are never set again. So a variable of PERFORM VARYING which one reads is a field
//! ([`Translator::read_by_looks`]).

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::when::{self, Known, Which};
use cobaltite_ir::{undefined, unknown, Area, Condition, End, Expression, Operand, Operation, Passing, Place};
use cobaltite_semantics::Definition;

use crate::encoded::quoted_text;
use crate::held::Looks;
use crate::missing::{all_found, evaluated, found, Step};
use crate::reach::{has_function, is_fixed, is_number};
use crate::syntax::Result;
use crate::Translator;

/// What is asked of the bytes of a place.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Bytes {
    /// Whether they are known, by their characters.
    Known,
    /// Whether they are defined, by the marks of their area.
    Defined,
    /// The same where they are compared with 0.
    DefinedWithZero,
    /// Whether EXEC SQL left some of the area not known.
    NotMarked,
    /// Nothing: the statement puts something there, so their marks are forgotten.
    Defines,
}

/// Where the look stands.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Form {
    /// A line before a statement, which need not come to the place.
    Before,
    /// The same as something which is true, before a comparison.
    Condition,
    /// A line where control is at the place: one which cannot be found ends the run.
    There,
}

/// What is asked of a place itself.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Question {
    /// Whether its parameter is there.
    There,
    /// Whether it is in the bytes which were given.
    Within,
}

/// A receiver behind the first one of its operation which is looked at when its turn comes.
pub(crate) struct Turn<'a> {
    operation: &'a Operation,
    /// Its number among the receivers of the operation.
    receiver: usize,
    to: &'a Place,
    /// What is computed for it alone.
    with: Option<&'a Expression>,
    /// What is sent, if it is read at this turn and can be another one than before.
    sent: Option<&'a Operand>,
    /// Its bytes are looked at then too. Not those of a REMAINDER whose place the quotient does not change: control need not come to it.
    bytes: bool,
    /// Whether there is any look to write.
    has_looks: bool,
}

impl<'a> Turn<'a> {
    pub(crate) fn has_looks(&self) -> bool {
        self.has_looks
    }

    pub(crate) fn name(&self) -> &'a str {
        &self.to.name
    }

    /// The places whose bytes are used at this turn, each after those in it. Not the receiver itself, which gets others.
    fn used(&self) -> Vec<&'a Place> {
        let mut out: Vec<&'a Place> = self.sent.map(unknown::operand_uses).unwrap_or_default();
        out.extend(self.with.map(unknown::expression_uses).unwrap_or_default());
        let to = self.to;
        out.extend(unknown::place_uses(to).into_iter().filter(|p| !std::ptr::eq(*p, to)));
        out
    }

    /// Those of them which nothing before the operation looks at: a sender is read before the first receiver too.
    fn used_first(&self) -> Vec<&'a Place> {
        Turn { sent: None, ..*self }.used()
    }

    fn steps(&self) -> Vec<Step<'a>> {
        let mut steps = Vec::new();
        if let Some(from) = self.sent {
            all_found(|out| crate::data::operand(from, out), &mut steps);
        }
        if let Some(e) = self.with {
            evaluated(e, true, &mut steps);
        }
        found(self.to, &mut steps);
        steps
    }
}

/// How much of an operation is looked at before it.
#[derive(Clone, Copy)]
pub(crate) struct First {
    /// What is sent.
    pub sent: bool,
    /// So many of its receivers.
    pub receivers: usize,
}

/// The statements each of whose operations has looks of its own, right before it. All others are written as a whole, behind the looks of all
/// their operations.
pub(crate) fn has_own_looks(s: &Tree) -> bool {
    matches!(
        s.name().unwrap_or_default(),
        "moveStatement" | "setStatement" | "initializeStatement" | "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" | "computeStatement"
    )
}

/// The receivers of an operation in the order in which they are stored, each with what is computed for it alone.
fn receivers(o: &Operation) -> Vec<(&Place, Option<&Expression>)> {
    match o {
        Operation::Move { to, .. } => to.iter().map(|t| (t, None)).collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| (&s.to, s.with.as_ref())).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![(&quotient.to, None), (remainder, None)],
        Operation::Point { to, .. } => to.iter().map(|t| (t, None)).collect(),
        _ => Vec::new(),
    }
}

/// Something which is true or ends the run, or with which the rest is not done.
enum Code {
    Done(String),
    /// Only if this holds the statement goes on.
    If(String),
}

/// What a statement does up to the last place which is looked for.
#[derive(Default)]
struct Chain {
    codes: Vec<Code>,
    /// The areas of the parameters which are looked at.
    areas: Vec<String>,
    /// Nothing else is evaluated, and no place depends on an item.
    is_plain: bool,
}

impl Chain {
    /// An expression which is true, or ends the run.
    fn chain(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        let mut done: Vec<&str> = Vec::new();
        let close = |done: &mut Vec<&str>, out: &mut Vec<String>| {
            if let [one] = done[..] {
                // Each of these methods gives true; a value does not.
                out.push(if is_look(one) { one.to_string() } else { format!("Cobol.inOrder({one})") });
            } else if !done.is_empty() {
                out.push(format!("Cobol.inOrder({})", done.join(", ")));
            }
            done.clear();
        };
        for c in &self.codes {
            match c {
                Code::Done(code) => done.push(code),
                Code::If(test) => {
                    close(&mut done, &mut out);
                    out.push(test.clone());
                }
            }
        }
        close(&mut done, &mut out);
        out.join(" && ")
    }

    fn has_test(&self) -> bool {
        self.codes.iter().any(|c| matches!(c, Code::If(_)))
    }
}

fn is_look(code: &str) -> bool {
    code.starts_with("Cobol.reach(") || code.starts_with("Cobol.there(")
}

/// Whether the parameter in `area` is there.
pub(crate) fn there(area: &str) -> String {
    format!("Cobol.there({area})")
}

/// Whether `area`, that of the place `name`, is in the bytes which the program was called with.
pub(crate) fn reach(area: &str, name: &str) -> String {
    format!("Cobol.reach({area}, {})", quoted_text(name))
}

/// Whether the record of an argument, which a pointer gives, has storage.
pub(crate) fn has_storage(area: &str, name: &str) -> String {
    format!("Cobol.hasStorage({area}, {});", quoted_text(name))
}

/// Whether a place in a record with OCCURS UNBOUNDED is in the storage of the record; `part` is where it starts in `area` and how long it
/// is, if that is not all of it.
pub(crate) fn reach_unbounded(area: &str, part: Option<(String, String)>, record: &str, name: &str) -> String {
    let part = part.map(|(from, length)| format!("{from}, {length}, ")).unwrap_or_default();
    format!("Cobol.reachUnbounded({area}, {part}{record}, {})", quoted_text(name))
}

/// That a parameter has an argument.
pub(crate) struct Check {
    pub field: String,
    pub number: usize,
    /// As a text of Java.
    pub name: String,
    /// What can end the run before the parameter is used, as arguments of a method.
    pub before: String,
}

impl Check {
    /// Something which is true, or ends the run.
    pub fn condition(&self) -> String {
        let Check { field, number, name, before } = self;
        match before.is_empty() {
            true => format!("Cobol.given({field}, {number}, {name})"),
            false => format!("({field} >= {number} || Cobol.missing({name}, {before}))"),
        }
    }

    pub fn statement(&self) -> String {
        let Check { field, number, name, before } = self;
        match before.is_empty() {
            true => format!("Cobol.given({field}, {number}, {name});"),
            false => format!("if ({field} < {number}) {{\n    Cobol.missing({name}, {before});\n}}"),
        }
    }
}

// -- at the bytes ------------------------------------------------------------

/// Whether what the items have can be such that there is no such place, so that finding it ends the run.
pub(crate) fn can_be_nowhere(p: &Place) -> bool {
    !is_fixed(p) || p.slides.is_some() || matches!(p.area, Area::Based(_) | Area::OuterBased(..))
}

/// The look itself, `code` being the characters or the area of the place, and `name` what the messages call it, as a text of Java.
fn asked(ask: Bytes, form: Form, code: &str, name: &str) -> String {
    let call = match (ask, form) {
        (Bytes::Known, Form::Condition) => format!("Cobol.knownBool({code}, {name})"),
        (Bytes::Known, _) => format!("Cobol.known({code}, {name})"),
        (Bytes::Defined, Form::Condition) => format!("Cobol.defined({code}, {name})"),
        (Bytes::Defined, _) => format!("Cobol.used({code}, {name})"),
        (Bytes::DefinedWithZero, _) => format!("Cobol.definedWithZero({code}, {name})"),
        (Bytes::NotMarked, _) => format!("Cobol.checkUnknown({code})"),
        (Bytes::Defines, _) => format!("Cobol.defines({code})"),
    };
    if form == Form::Condition { call } else { call + ";" }
}

/// The same for a place which need not be found, `code` being a lambda which gives it.
fn asked_if_found(ask: Bytes, form: Form, code: &str, name: &str) -> String {
    let call = match ask {
        Bytes::Known => format!("Cobol.knownIfFound({code}, {name})"),
        Bytes::Defined => format!("Cobol.definedIfFound({code}, {name})"),
        Bytes::DefinedWithZero => format!("Cobol.definedWithZeroIfFound({code}, {name})"),
        Bytes::NotMarked => format!("Cobol.checkUnknownIfFound({code})"),
        Bytes::Defines => format!("Cobol.definesIfFound({code}, {name})"),
    };
    if form == Form::Condition { call } else { call + ";" }
}

impl Translator<'_> {
    /// A look at the bytes of `p`. `code` gives its characters or its area, or nothing if there is nothing to look at; `name` is what the
    /// messages call it, as a text of Java, and for [`Bytes::Defines`] the program which makes the marks.
    pub(crate) fn look_at_bytes(&mut self, ask: Bytes, form: Form, p: &Place, name: &str, code: impl FnOnce(&mut Self) -> Result<Option<String>>) -> Result<Option<String>> {
        let from = self.method.lines.len();
        let Some(code) = code(self)? else { return Ok(None) };
        let missing = self.arguments_missing(p);
        let is_there = missing.is_none() && !can_be_nowhere(p) && self.areas_in_place(p).is_empty();
        if form == Form::There || is_there {
            return Ok(Some(asked(ask, form, &code, name)));
        }
        self.prove_fields(p)?;
        // What the code needs first, as the test of a number of occurrences, can say that there is no such place.
        let mut first: Vec<String> = missing.iter().map(|m| format!("if ({m}) return null;")).collect();
        first.extend(self.method.lines[from..].iter().map(|l| l.trim().to_string()));
        self.method.lines.truncate(from);
        let lambda = match first.is_empty() {
            true => format!("() -> {code}"),
            false => format!("() -> {{ {} return {code}; }}", first.join(" ")),
        };
        Ok(Some(asked_if_found(ask, form, &lambda, name)))
    }

    /// The look whether EXEC SQL left bytes of an argument not known, which is an item of a `Cobol.Area`.
    pub(crate) fn look_at_marks(&mut self, item: cobaltite_semantics::ItemId, p: &Place) -> Result<()> {
        if let Some(line) = self.look_at_bytes(Bytes::NotMarked, Form::Before, p, "", |t| t.area_of(item, p).map(Some))? {
            self.method.line(line);
        }
        Ok(())
    }

    /// The items and index-names which tell where a place is, or how long.
    fn read_for(&self, p: &Place) -> Vec<Definition> {
        let mut places = Vec::new();
        crate::data::place(p, &mut places);
        let of = |p: &&Place| match p.item {
            Some(i) => Some(Definition::Item(i)),
            None => self.program.own_indexes.clone().find(|&i| self.program.indexes[i].name == p.name).map(Definition::Index),
        };
        places[1..].iter().filter_map(of).collect()
    }

    /// That a lambda with this place reads no variable of a loop, which `javac` would refuse. No program gets the error:
    /// [`Self::read_by_looks`] has made fields of them.
    pub(crate) fn prove_fields(&self, p: &Place) -> Result<()> {
        // The method of a condition name reads only its item; the subscripts are where it is called.
        if self.relative {
            return Ok(());
        }
        let Some(local) = self.read_for(p).into_iter().find(|d| self.fields.locals.contains(d)) else { return Ok(()) };
        let name = match local {
            Definition::Item(i) => self.program.items[i].name.as_deref().unwrap_or("FILLER"),
            Definition::Index(i) => &self.program.indexes[i].name,
            _ => unreachable!("only items and index-names are variables of a loop"),
        };
        let text = format!("internal error: the look at {} reads {name}, which is a variable of a loop and no field", p.name);
        Err(crate::Error { position: self.position.clone(), text })
    }

    /// The items and index-names which a look at bytes, or the question about a pair, can read in a lambda: those which tell where the places are
    /// that the writers look at. By the finished operations, as the variables of the loops are declared before any statement is written.
    pub(crate) fn read_by_looks(&self) -> HashSet<Definition> {
        let (is_unknown, is_undefined, has_sql) = (self.tracks_unknown(), self.tracks_undefined(), self.has_sql());
        // The question about a pair of operands stands in a lambda too (`check_pair`).
        let pairs = self.operations.values().flatten().filter_map(|o| if let Operation::Shares { pairs, .. } = o { Some(pairs) } else { None });
        let mut out: HashSet<Definition> = pairs.flatten().flat_map(|p| [&p.a, &p.b]).flat_map(|p| self.read_for(p)).collect();
        if !is_unknown && !is_undefined && !has_sql {
            return out;
        }
        let ir = self.ir;
        let is_asked = |p: &&Place| is_unknown || is_undefined && undefined::is_watched(ir, p);
        for all in self.operations.values() {
            let all: Vec<_> = all.iter().copied().filter(|o| !matches!(o, Operation::Shares { .. })).collect();
            if is_unknown {
                self.unknown_places(&all, &[], &|_, _| false).iter().for_each(|l| out.extend(self.read_for(l.place)));
            }
            if is_undefined {
                for &o in &all {
                    out.extend(self.undefined_places(o).iter().flat_map(|p| self.read_for(p)));
                }
            }
        }
        for (at, ends) in &self.ends {
            let all = self.operations.get(at).map_or(&[][..], |all| all.as_slice());
            for e in ends {
                let mut places: Vec<&Place> = Vec::new();
                if let End::Branch { condition, .. } = e {
                    compared(condition, &mut places);
                    places.retain(is_asked);
                } else {
                    if is_unknown {
                        places.extend(unknown::end_places(e, ir));
                    }
                    if is_undefined {
                        places.extend(undefined::end_uses(ir, e).into_iter().chain(undefined::call_forgotten(ir, e)).filter(is_asked));
                    }
                    if is_unknown || has_sql {
                        places.extend(self.arguments_looked_at(e, all));
                    }
                }
                places.iter().for_each(|p| out.extend(self.read_for(p)));
            }
        }
        for f in &ir.files {
            let mut places = if is_unknown { unknown::page_places(f) } else { Vec::new() };
            if is_undefined {
                places.extend(undefined::page_uses(f).into_iter().filter(is_asked));
            }
            places.iter().for_each(|p| out.extend(self.read_for(p)));
        }
        out
    }

    /// What an INVOKE, or a CALL of a program which is not among those translated, looks at of its arguments: also of a copy the item
    /// which is copied, as a number BY VALUE of a library routine (`BY VALUE LN(I)`). `operations`: those of the statement.
    fn arguments_looked_at<'p>(&self, e: &'p End, operations: &[&'p Operation]) -> Vec<&'p Place> {
        let mut out = Vec::new();
        match e {
            End::Call { program, arguments, .. } if !matches!(program, Operand::Text(_)) || self.world.programs_called(self.id, program).is_empty() => {
                for a in arguments {
                    crate::data::place(&a.place, &mut out);
                    if let Passing::Value(from) = &a.passing {
                        crate::data::operand(from, &mut out);
                    }
                }
            }
            End::Invoke(_) => crate::data::end_places(e, &mut out),
            _ => return out,
        }
        for o in operations {
            match o {
                Operation::Move { from, to } if to.iter().any(|t| t.item.is_none()) => crate::data::operand(from, &mut out),
                Operation::Compute { value, stores, .. } if stores.iter().any(|s| s.to.item.is_none()) => crate::data::expression(value, &mut out),
                _ => {}
            }
        }
        out
    }
}

/// The places of the comparisons of a condition.
fn compared<'p>(c: &'p Condition, out: &mut Vec<&'p Place>) {
    match c {
        Condition::And(a, b) | Condition::Or(a, b) => [a, b].into_iter().for_each(|c| compared(c, out)),
        Condition::Not(c) => compared(c, out),
        Condition::Observed { inner, .. } => compared(inner, out),
        _ => out.extend(undefined::condition_uses(c)),
    }
}

/// The places of the comparisons with which these ends of blocks go on.
pub(crate) fn places_compared<'p>(ends: &[&'p End]) -> Vec<&'p Place> {
    let mut out = Vec::new();
    for e in ends {
        if let End::Branch { condition, .. } = e {
            compared(condition, &mut out);
        }
    }
    out
}

/// The comparison which is evaluated first.
pub(crate) fn first_comparison(mut c: &Condition) -> &Condition {
    while let Condition::Or(a, _) | Condition::And(a, _) = c {
        c = a;
    }
    c
}

// -- at the place ------------------------------------------------------------

impl Translator<'_> {
    /// Ends the run if one of these areas of parameters has no bytes.
    pub(crate) fn check_there(&mut self, areas: &[String]) {
        for area in areas {
            self.method.line(there(area) + ";");
        }
    }

    /// The code which looks whether a place of a parameter is in the bytes which the program was called with.
    pub(crate) fn reached(&mut self, p: &Place) -> Result<Option<String>> {
        // A place without an item of the program is not in its LINKAGE SECTION. One which `slides` is refused for the whole program
        // (`rules.rs`).
        let (Area::Parameter(_), Some(item)) = (p.area, p.item) else { return Ok(None) };
        let area = match (&p.cut, &p.part) {
            (Some(cut), Some(part)) if !part.can_leave_item => {
                let (from, length, _) = self.part_with_cut(p, part, cut)?;
                let whole = self.area_of(item, &Place { cut: None, part: None, size: self.whole_size(p), ..p.clone() })?;
                format!("{whole}.part({from}, {length})")
            }
            _ => self.area_now(item, p)?,
        };
        // Where it is can depend on another parameter, which is not there.
        let mut places = Vec::new();
        crate::data::place(p, &mut places);
        let needed = self.areas_which_can_miss(&places[1..]);
        let area = if needed.is_empty() { area } else { format!("{} ? {area} : null", Self::have_bytes(&needed)) };
        Ok(Some(reach(&area, &p.name)))
    }

    /// What these steps do, up to the last place which is looked for.
    fn looks(&mut self, steps: &[Step], question: Question) -> Result<Chain> {
        let mut all = Vec::new();
        {
            let is_asked = |p: &Place| match question {
                Question::There => self.area_which_can_miss(p).is_some(),
                Question::Within => matches!(p.area, Area::Parameter(_)),
            };
            steps.iter().for_each(|s| s.in_parts(&is_asked, &mut all));
        }
        let mut out = Chain { is_plain: true, ..Chain::default() };
        let mut last = 0;
        let mut seen: Vec<String> = Vec::new();
        for step in all {
            let mut asked = None;
            let codes = match step {
                Step::Uses(p) => match self.area_which_can_miss(p).filter(|_| question == Question::There) {
                    Some(area) => {
                        asked = Some(area.clone());
                        vec![there(&area)]
                    }
                    None => continue,
                },
                Step::Found(p) if question == Question::Within && matches!(p.area, Area::Parameter(_)) => {
                    let Some(code) = self.reached(p)? else { continue };
                    let Area::Parameter(n) = p.area else { continue };
                    out.is_plain &= is_fixed(p);
                    asked = Some(self.area_of_parameter(n).unwrap_or_default());
                    vec![code]
                }
                Step::NotZero(e) => {
                    out.codes.push(Code::If(self.is_not_zero_now(e)?));
                    // What was done for this is not left out after it.
                    out.is_plain = false;
                    continue;
                }
                // What is found with a number which the program keeps for itself, as how long the record was, is always there.
                Step::Computed(_) | Step::Read(_) | Step::Shown(_) | Step::Found(_) if step.uses_own_number() => continue,
                // Evaluated twice it could be another one.
                Step::Computed(e) if has_function(e) => continue,
                // Showing characters does not end the run.
                Step::Shown(Operand::Item(p)) if !is_number(p) => continue,
                _ => self.steps_done(&[step])?,
            };
            let mut is_new = false;
            for code in codes {
                if !seen.contains(&code) {
                    seen.push(code.clone());
                    out.codes.push(Code::Done(code));
                    is_new = true;
                }
            }
            if let Some(area) = asked {
                if is_new {
                    last = out.codes.len();
                }
                if !out.areas.contains(&area) {
                    out.areas.push(area);
                }
            }
        }
        out.codes.truncate(last);
        out.is_plain &= out.codes.iter().all(|c| matches!(c, Code::Done(code) if is_look(code)));
        Ok(out)
    }

    /// Writes them as statements. Those which evaluate anything are only done if they are needed: if a parameter is not there, or has not
    /// all its bytes.
    pub(crate) fn write_looks(&mut self, steps: &[Step], question: Question) -> Result<()> {
        // What the codes declare belongs to them.
        let from = self.method.lines.len();
        let looks = self.looks(steps, question)?;
        if looks.codes.is_empty() {
            return Ok(());
        }
        if looks.is_plain {
            for c in &looks.codes {
                if let Code::Done(code) = c {
                    self.method.line(format!("{code};"));
                }
            }
            return Ok(());
        }
        let chain = looks.chain();
        self.method.line(if looks.has_test() { format!("Cobol.done({chain});") } else { format!("{chain};") });
        let areas: Vec<&String> = looks.areas.iter().filter(|a| !a.is_empty()).collect();
        if areas.len() == looks.areas.len() {
            let test = match question {
                Question::There => areas.iter().map(|a| format!("!Cobol.hasBytes({a})")).collect::<Vec<_>>(),
                Question::Within => areas.iter().map(|a| format!("Cobol.isShort({a})")).collect(),
            };
            self.method.wrap(from, &format!("if ({})", test.join(" || ")));
        }
        Ok(())
    }

    /// The same as something which is true, or ends the run.
    pub(crate) fn looks_as_condition(&mut self, steps: &[Step]) -> Result<Option<String>> {
        let looks = self.looks(steps, Question::Within)?;
        if looks.codes.is_empty() {
            return Ok(None);
        }
        let chain = looks.chain();
        if looks.is_plain {
            return Ok(Some(chain));
        }
        let mut whole: Vec<String> = looks.areas.iter().filter(|a| !a.is_empty()).map(|a| format!("Cobol.isShort({a})")).collect();
        if whole.len() < looks.areas.len() {
            whole.clear();
        }
        // What is after a divisor which is zero is not looked at.
        let chain = if looks.has_test() { format!("Cobol.done({chain})") } else { chain };
        Ok(Some(match &whole[..] {
            [] => chain,
            [one] => format!("(!{one} || {chain})"),
            _ => format!("(!({}) || {chain})", whole.join(" || ")),
        }))
    }

    /// Where control comes to these. The interpreter looks for a parameter before it computes which part of it is meant.
    pub(crate) fn look_there(&mut self, steps: &[Step]) -> Result<()> {
        if steps.iter().any(|s| matches!(s, Step::Uses(p) if !is_fixed(p) && self.area_which_can_miss(p).is_some())) {
            self.write_looks(steps, Question::There)?;
        }
        if self.checks_reach() { self.write_looks(steps, Question::Within) } else { Ok(()) }
    }
}

// -- when --------------------------------------------------------------------

impl<'a> Translator<'a> {
    /// The looks before these operations and ends of a statement, but for those of the receivers which have a turn: first at the bytes of all
    /// their places, then at the places which control comes to.
    pub(crate) fn looks_before(&mut self, s: &Rc<Tree>, looks: &Looks<'a>) -> Result<()> {
        self.undefined_before(s, looks)?;
        let looks = &self.without_routine(looks);
        self.unknown_before(looks)?;
        self.given_before(looks)?;
        self.reach_before(s, looks)?;
        self.unbounded_before(looks)
    }

    /// Before an operation of a statement is written: its looks, if they do not stand before the statement ([`Self::begin_part`]).
    pub(crate) fn begin_operation(&mut self, o: &'a Operation, s: &Rc<Tree>) -> Result<()> {
        if !has_own_looks(s) {
            return Ok(());
        }
        self.moving = Some(o);
        if self.looked.iter().any(|l| std::ptr::eq(*l, o)) {
            return Ok(());
        }
        self.is_at_operation = true;
        let done = self.looks_before(s, &Looks { operations: vec![o], ends: Vec::new() });
        self.is_at_operation = false;
        self.looked.push(o);
        done?;
        self.take_marks(s, o)
    }

    /// Where the copy of what a MOVE sends is made: the looks at its bytes for the operations which send the copy. The first operation, whose
    /// looks stand before this, can have another question about them.
    pub(crate) fn looks_of_copies(&mut self, part: &[&'a Operation]) -> Result<()> {
        let of_copy: Vec<&'a Operation> = self.of_copy.iter().copied().filter(|o| part.iter().any(|p| std::ptr::eq(*p, *o))).collect();
        for o in of_copy {
            let Operation::Move { from, .. } = o else { continue };
            let (moved, carried) = (self.moved_on(o), self.carried(o));
            let uses = unknown::operand_uses(from);
            if self.tracks_undefined() {
                let asked: Vec<&Place> = uses.iter().copied().filter(|p| !carried.is_some_and(|c| std::ptr::eq(c, *p))).collect();
                let lines = self.defined_places(&asked, Form::Before)?;
                lines.iter().for_each(|l| self.method.line(l));
            }
            if self.tracks_unknown() {
                let asked: Vec<&Place> = uses.iter().copied().filter(|p| !moved.iter().any(|m| std::ptr::eq(*m, *p))).collect();
                let lines = self.known_places(&asked, Form::Before)?;
                lines.iter().for_each(|l| self.method.line(l));
            }
        }
        Ok(())
    }

    /// After a statement: that the looks of each of its operations were written. No program gets the error: whoever writes an operation begins
    /// with [`Self::begin_operation`].
    pub(crate) fn all_looked_at(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !has_own_looks(s) {
            return Ok(());
        }
        let has_place = |o: &Operation| {
            let mut places = Vec::new();
            crate::data::operation_places(o, &mut places);
            !places.is_empty()
        };
        match self.operations(s).into_iter().any(|o| has_place(o) && !self.looked.iter().any(|l| std::ptr::eq(*l, o))) {
            true => self.no("an operation whose places were not looked at, which is an internal error"),
            false => Ok(()),
        }
    }

    /// The looks for one comparison or test of a condition, where it is evaluated, in the same order.
    pub(crate) fn looks_of_comparison(&mut self, c: &Condition) -> Result<Vec<String>> {
        if matches!(c, Condition::And(..) | Condition::Or(..) | Condition::Not(_) | Condition::Observed { .. }) {
            return Ok(Vec::new());
        }
        // [MF] HOSTFD (HRCDRHCDIR8S): UFI039.
        let mut out = self.hostfd_condition_checks(c)?;
        out.extend(self.condition_checks(c)?);
        out.extend(self.unknown_condition_checks(c)?);
        out.extend(self.given_condition(c)?.iter().map(Check::condition));
        out.extend(self.reach_condition(c)?);
        out.extend(self.unbounded_condition(c)?);
        Ok(out)
    }

    /// The same for a condition name with several values, which is tested by one method: its first comparison uses the item, and HOSTFD
    /// asks for each.
    pub(crate) fn looks_of_named(&mut self, c: &Condition) -> Result<Vec<String>> {
        let first = first_comparison(c);
        let mut out = self.hostfd_named_checks(c);
        out.extend(self.condition_checks(first)?);
        out.extend(self.unknown_condition_checks(first)?);
        out.extend(self.given_first(c)?.iter().map(Check::condition));
        out.extend(self.reach_first(c)?);
        Ok(out)
    }

    /// The same as lines before a `switch`, whose subject the first WHEN `c` compares.
    pub(crate) fn looks_of_subject(&mut self, c: &Condition) -> Result<Vec<String>> {
        let uses = undefined::condition_uses(first_comparison(c));
        let mut out = if self.tracks_undefined() { self.defined_places(&uses, Form::Before)? } else { Vec::new() };
        if self.tracks_unknown() {
            out.extend(self.known_places(&uses, Form::Before)?);
        }
        out.extend(self.given_first(c)?.iter().map(Check::statement));
        out.extend(self.reach_first(c)?.map(|look| format!("Cobol.done({look});")));
        Ok(out)
    }

    /// For a value in the head of a loop, and then the item which gets it: something which is true.
    pub(crate) fn looks_of_loop(&mut self, value: &Expression, to: &Place) -> Result<Option<String>> {
        let mut out = Vec::new();
        if self.tracks_unknown() {
            // The item of the loop itself has a value by now.
            let item = format!("{to:?}");
            let mut places: Vec<&Place> = unknown::expression_uses(value).into_iter().filter(|p| format!("{p:?}") != item).collect();
            places.extend(unknown::place_uses(to).into_iter().filter(|p| !std::ptr::eq(*p, to)));
            out.extend(self.known_places(&places, Form::Condition)?);
        }
        out.extend(self.reach_of_loop(value, to)?);
        Ok((!out.is_empty()).then(|| out.join(" && ")))
    }

    /// The receivers of a statement which are looked at when their turn comes, as [`when::known`] tells: one behind the first receiver of its
    /// operation whose place an earlier one changes, or for which GnuCOBOL reads the sender again, and each behind it. The remainder of a
    /// division comes after its divisor is known not to be zero.
    pub(crate) fn turns_of(&self, s: &Rc<Tree>) -> Vec<Turn<'a>> {
        let mut out: Vec<Turn<'a>> = Vec::new();
        // INITIALIZE holds what an earlier one of several receivers can change, and with GnuCOBOL has one receiver in each operation.
        if !has_own_looks(s) || s.is_node_named("initializeStatement") || !self.can_look() {
            return out;
        }
        let all = self.operations(s);
        for (i, &o) in all.iter().enumerate() {
            let from = if let Operation::Move { from, to } = o { Some(from).filter(|f| f.is_read_again(&self.ir.rules, to)) } else { None };
            let mut is_behind = false;
            for (n, (to, with)) in receivers(o).into_iter().enumerate().skip(1) {
                let has_turn = |p: &Place, look: when::Look| matches!(when::known(s, &all, i, Which::Receiver(n), p, look), Known::Turn { .. });
                let sent = from.filter(|from| matches!(from, Operand::Item(p) if has_turn(p, when::Look::Place) || has_turn(p, when::Look::Bytes)));
                is_behind |= sent.is_some() || has_turn(to, when::Look::Place);
                if is_behind || matches!(o, Operation::Divide { .. }) {
                    let mut turn = Turn { operation: o, receiver: n, to, with, sent, bytes: is_behind, has_looks: false };
                    turn.has_looks = self.looks_at_turn(&turn);
                    out.push(turn);
                }
            }
        }
        out
    }

    /// Whether any statement of the program can have a look.
    fn can_look(&self) -> bool {
        let can_miss = self.world.starts(0) && !self.world.all[0].1.parameters.is_empty();
        can_miss || self.arguments_given.is_some() || self.tracks_unknown() || self.tracks_undefined() || self.has_unbounded()
    }

    fn looks_at_turn(&self, turn: &Turn<'a>) -> bool {
        let mut places = Vec::new();
        turn.sent.iter().for_each(|o| crate::data::operand(o, &mut places));
        turn.with.iter().for_each(|e| crate::data::expression(e, &mut places));
        crate::data::place(turn.to, &mut places);
        let is_given = self.checks_reach() || self.arguments_given.is_some();
        let of_place = |p: &&Place| is_given && matches!(p.area, Area::Parameter(_)) || self.area_which_can_miss(p).is_some() || self.is_in_unbounded(p);
        let ir = self.ir;
        places.iter().any(of_place) || turn.bytes && turn.used().into_iter().any(|p| self.tracks_unknown() || self.tracks_undefined() && undefined::is_watched(ir, p))
    }

    /// What of an operation is looked at before it: all but its receivers with a turn, which are the last ones, and a copy which it sends.
    pub(crate) fn first_of(&self, o: &Operation) -> First {
        let first = self.turns.iter().find(|t| std::ptr::eq(t.operation, o));
        First { sent: !self.sends_copy(o), receivers: first.map_or(usize::MAX, |t| t.receiver) }
    }

    pub(crate) fn sends_copy(&self, o: &Operation) -> bool {
        self.of_copy.iter().any(|c| std::ptr::eq(*c, o))
    }

    /// Whether the bytes of a place of this operation are looked at at another moment than before it: when a turn comes, or where a copy was
    /// made.
    pub(crate) fn waits(&self, o: &Operation, p: &Place) -> bool {
        let is_in_copy = self.sends_copy(o) && matches!(o, Operation::Move { from, .. } if unknown::operand_uses(from).iter().any(|u| std::ptr::eq(*u, p)));
        is_in_copy || self.turns.iter().filter(|t| t.bytes && std::ptr::eq(t.operation, o)).any(|t| t.used_first().iter().any(|u| std::ptr::eq(*u, p)))
    }

    /// The places of this operation which nothing looks at before it, with its receivers which have a turn.
    pub(crate) fn late_places(&self, o: &Operation) -> Vec<&'a Place> {
        self.turns.iter().filter(|t| std::ptr::eq(t.operation, o)).flat_map(|t| std::iter::once(t.to).chain(t.used_first())).collect()
    }

    /// Before the receiver `n` of the operation which is written is changed: its looks, if it has a turn, in the order of `run`.
    pub(crate) fn look_late(&mut self, n: usize) -> Result<()> {
        let Some(moving) = self.moving else { return Ok(()) };
        let is_it = |t: &Turn| t.receiver == n && std::ptr::eq(moving, t.operation);
        let Some(at) = self.turns.iter().position(is_it) else { return Ok(()) };
        if !std::mem::take(&mut self.turns[at].has_looks) {
            return Ok(());
        }
        let turn = &self.turns[at];
        let (steps, used, bytes, operation) = (turn.steps(), turn.used(), turn.bytes, turn.operation);
        let mut places = used.clone();
        places.push(turn.to);
        // The parameters of the first program end the run where their bytes are read or written.
        if self.id != 0 {
            for check in self.given_checks(&steps)? {
                self.method.line(check.statement());
            }
        }
        self.look_there(&steps)?;
        for check in self.unbounded_places(&places)? {
            self.method.line(format!("{check};"));
        }
        if !bytes {
            return Ok(());
        }
        let moved = self.moved_on(operation);
        let mut lines = Vec::new();
        if self.tracks_unknown() {
            let asked: Vec<&Place> = used.iter().copied().filter(|p| !moved.iter().any(|m| std::ptr::eq(*m, *p))).collect();
            lines.extend(self.known_places(&asked, Form::There)?);
        }
        if self.tracks_undefined() {
            let carried = self.carried(operation);
            let asked: Vec<&Place> = used.iter().copied().filter(|p| !carried.is_some_and(|c| std::ptr::eq(c, *p))).collect();
            lines.extend(self.defined_places(&asked, Form::There)?);
        }
        lines.iter().for_each(|l| self.method.line(l));
        Ok(())
    }
}
