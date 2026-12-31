//! [MF] Call prototypes (`PROGRAM-ID. X IS EXTERNAL.`; HRLHLHPDFX02, HRLHLHPDF101) and what a CALL has to do with them
//! (HRLHLHDPF602, general rules of format 2; HRLHLHPDF804; HRLHLHPDF902 for ENTRY; the examples HRLHLHEXAM02 and HHCLCHCALL12
//! to HHCLCHCALL15).
//!
//! - A prototype describes the program of its PROGRAM-ID, by its PROCEDURE DIVISION header, and that of each of its ENTRY
//!   statements. It is never executed (HRLHLHPDF601): `cobaltite_ir` leaves it out.
//! - `CALL literal` of such a name in another program of the source is checked against it; a CALL by an item or by a
//!   procedure-pointer is not, and takes nothing from it (HRLHLHPDF804).
//! - What the CALL does not say it takes from the prototype ([`Prototyped`]): the call convention, BY REFERENCE or BY VALUE of
//!   an argument without a phrase of its own, also after one with a phrase, the size of a numeric literal BY VALUE, and
//!   the copy with x"00" at its end of DELIMITED.
//! - What it says otherwise is an error of the compiler, COBCH1056 to COBCH1061 and COBCH1964, of level E, after which the compiler makes
//!   code all the same, which no page describes: the point UCA030 of behaviour no manual settles.
//! - PROTOTYPE (HRCDRHCDIR7K): with RELAXED, the default, binary items BY VALUE and after RETURNING can have another size than in
//!   the prototype, and are cut or extended to it; with NORMAL and STRICT they cannot. With STRICT the CALL takes nothing from the
//!   prototype. REQUIRED asks for a prototype for each CALL with a literal, and the severity tells what a mismatch is.
//! - A program prototype (IS PROTOTYPE) is what CALL ... AS uses, see `called_as`. `CALL literal` of its name is checked against its header
//!   too (article 27962 of community.rocketsoftware.com); a call prototype of the name counts before it (HRLHLHPDFX02, format 3). What is
//!   not compared, or differs with PROTOTYPE"WARNING" or "INFO", runs and is told as CAL002, as the CALL takes nothing from it.
//!
//! The other points: UCA031 (a program with the name of a prototype which is not described as it), UCA032 (several
//! prototypes of one name which do not describe the same), UCA033 (a prototype after another source unit), UCA034 (parameters of a class the rules do
//! not name), UCA035 (a numeric literal for a numeric parameter other than a binary integer BY VALUE), UCA036 (DELIMITED of
//! nothing but spaces, asked where the CALL is lowered) and UCA037 (what `CALL literal` would take from a program prototype, and DELIMITED,
//! ANY and REPEATED in its header, which only a call prototype can have).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::{call_convention_of_micro_focus, PrototypeCheck, PrototypeLevel, PrototypeSeverity};
use cobaltite_rules::unspecified::{registry, Decision, Policy};

use crate::calls::{self, Passing};
use crate::syntax::{all_below, first_below, is_copied, is_unit, name_of, own_below, own_part, text_of};
use crate::{Access, Category, Certainty, DataItem, Definition, ItemId, Model, Picture, Program, ProgramId, Sign, Target, Usage};

mod called_as;
mod classes;

/// What a CALL takes from the prototype of the name it calls.
#[derive(Clone, Debug)]
pub struct Prototyped {
    /// The name for the system, by [`system_name`].
    pub name: String,
    /// Of a CALL of a program prototype with nothing before AS: the name of the program which is called (HRLHLHPDF804).
    pub program: Option<String>,
    /// The name which it has if names without quotation marks are in capitals with CASE, where that is another one.
    pub program_in_capitals: Option<String>,
    /// It has the name of the CALL by one of the readings of UCA082 alone, and the CALL is another one without it.
    pub letters: Option<OneReading>,
    /// Whether the call convention of the prototype has bit 10, 1024: that of a CALL which names none.
    pub returning_is_first: bool,
    /// For each argument, in order.
    pub arguments: Vec<Derived>,
    /// Of a binary item after RETURNING which is not described as that of the prototype: what that one is.
    pub returning: Option<Binary>,
}

/// A call prototype whose name is that of the CALL by one reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneReading {
    /// The name of the prototype, and in capitals.
    pub name: String,
    pub capitals: String,
    /// It is the one in capitals which the CALL has.
    pub in_capitals: bool,
}

/// How an argument is passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derived {
    pub passing: Passing,
    /// What is passed is a copy with x"00" after it.
    pub delimited: Option<Delimited>,
    /// Of a numeric literal or a length BY VALUE: the bytes of the parameter.
    pub size: Option<u64>,
    /// Of a binary item BY VALUE which is not described as the parameter: what the parameter is.
    pub binary: Option<Binary>,
    /// Of an argument BY CONTENT of CALL ... AS which is not described as the parameter: what the parameter is, which gets it
    /// as by COMPUTE or MOVE (HRLHLHDPF602, HRLHLHPDF620S005).
    pub converted: Option<Formal>,
}

/// An elementary parameter of a program which CALL ... AS calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formal {
    pub usage: Usage,
    /// The usage for a message, see [`Program::usage_text`].
    pub usage_text: String,
    pub picture: Option<Picture>,
    pub size: u64,
    pub sign: Option<Sign>,
    pub blank_when_zero: bool,
    pub justified: bool,
}

impl Derived {
    fn as_passed(passing: Passing) -> Derived {
        Derived { passing, delimited: None, size: None, binary: None, converted: None }
    }

    /// What the program which is called can do with it: DELIMITED passes a copy.
    pub fn effective(&self) -> Passing {
        if self.delimited.is_some() { Passing::Content } else { self.passing }
    }
}

/// Where x"00" is put (HRLHLHDPF602).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delimited {
    /// DELIMITED BY SIZE: right after the copy.
    BySize,
    /// DELIMITED: right after the last character of the copy which is not a space.
    AfterText,
}

/// A binary parameter BY VALUE, or a binary item after RETURNING.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binary {
    pub usage: Usage,
    pub picture: Picture,
    pub size: u64,
}

/// The points of a CALL which is compared with its prototype.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Point {
    /// It does not fit.
    Mismatch,
    /// A parameter of a class which the rules do not name.
    Class,
    /// A numeric literal for a parameter which is not a binary integer BY VALUE.
    Literal,
}

impl Point {
    fn decide(self, policy: &Policy) -> Decision<'static> {
        match self {
            Point::Mismatch => registry().decide("UCA030", policy),
            Point::Class => registry().decide("UCA034", policy),
            Point::Literal => registry().decide("UCA035", policy),
        }
    }
}

/// A call prototype: that of a program, or of one of its ENTRY statements. Also what a program prototype or a program tells
/// by its header.
#[derive(Clone)]
struct Signature {
    /// For the system, see [`outside`].
    name: String,
    /// In capitals, if that is another one and no page settles which it has.
    in_capitals: Option<String>,
    /// What it is of.
    kind: &'static str,
    /// Whether a CALL with a literal follows the rules of a call prototype with it: also a program prototype, where UCA037 is accepted for
    /// a phrase of format 2.
    counts_as_call: bool,
    /// DELIMITED, ANY or REPEATED, the first of them: phrases of format 2 of the header, which is for a call prototype alone (HRLHLHDPF602).
    of_format_2: Option<&'static str>,
    parameters: Vec<Parameter>,
    /// REPEATED: how often the last parameter can be there.
    repeated: Option<(u64, Option<u64>)>,
    returning: Option<Described>,
    convention: Convention,
    /// What it has which is not followed here.
    unknown: Option<String>,
}

impl Signature {
    /// Whether it is of this name by each reading: as it is written, and in capitals.
    fn is_of(&self, name: &str, in_capitals: Option<&str>) -> [bool; 2] {
        [self.name == name, self.in_capitals.as_deref().unwrap_or(&self.name) == in_capitals.unwrap_or(name)]
    }

    fn is_program_prototype(&self) -> bool {
        self.kind == PROGRAM_PROTOTYPE
    }
}

const CALL_PROTOTYPE: &str = "call prototype";
const PROGRAM_PROTOTYPE: &str = "program prototype";

#[derive(Clone)]
struct Parameter {
    described: Described,
    by_value: bool,
    delimited: Option<Delimited>,
}

#[derive(Clone)]
struct Described {
    name: String,
    what: What,
}

#[derive(Clone, Copy)]
enum What {
    /// ANY.
    Any,
    /// An item of a prototype, or a TYPEDEF.
    Item(ProgramId, ItemId),
    Unknown,
}

#[derive(Clone)]
enum Convention {
    /// By a mnemonic name, with its number if the SPECIAL-NAMES paragraph has it.
    Named(String, Option<String>),
    /// That of DEFAULTCALLS: 1024 or 0.
    Default(bool),
}

impl Convention {
    /// `None` if it is not known.
    fn number(&self) -> Option<u64> {
        match self {
            Convention::Named(_, own) => own.as_ref()?.trim().parse().ok(),
            Convention::Default(first) => Some(if *first { 1024 } else { 0 }),
        }
    }

    /// Whether it is this number; `None` if that is not known.
    fn is(&self, number: &str) -> Option<bool> {
        let number = number.trim().parse::<u64>().ok()?;
        Some(self.number()? == number)
    }

    fn text(&self) -> String {
        match self {
            Convention::Named(name, Some(number)) => format!("{number} ({name})"),
            Convention::Named(name, None) => name.clone(),
            Convention::Default(first) => if *first { "1024" } else { "0" }.to_string(),
        }
    }
}

/// What a CALL has as an argument or after RETURNING.
enum Given {
    /// An item or a part of it: at least so many bytes, or just so many; `None` if that is not known.
    Item { program: ProgramId, item: ItemId, least: Option<u64>, is_exact: bool, is_part: bool },
    /// Alphanumeric characters: at least so many bytes, or just so many.
    Text { least: u64, is_exact: bool },
    National,
    Number { is_integer: bool },
    Zero,
    /// LENGTH OF.
    Length,
    /// ADDRESS OF.
    Address,
    /// The name of an index of a table.
    Index,
    Unknown,
}

/// The classes of HRLHLHCLANU034.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Numeric,
    /// Also groups, edited items and DBCS.
    Alphanumeric,
    Pointer,
    Index,
    /// Those which the rules of prototypes do not name: alphabetic, national, object and what else there is.
    Other,
}

/// What is wrong with a CALL: at a node, a point of the registry or, with `None`, what is not supported.
struct Finding {
    node: Rc<Tree>,
    code: Option<Point>,
    text: String,
}

/// What a CALL takes from its prototype and does not say itself.
struct Taken {
    what: String,
    /// Whether the CALL can say it.
    can_be_said: bool,
    /// Why Cobaltite cannot do it.
    not_supported: Option<String>,
}

/// What comes of a CALL which is compared with one program prototype.
struct Judged {
    refused: Vec<(Rc<Tree>, String)>,
    told: Vec<(Rc<Tree>, String)>,
    takes: Option<Taken>,
}

impl Judged {
    /// `is_error`: whether PROTOTYPE makes a mismatch an error; else its message is a warning (HRCDRHCDIR7K), and the CALL is as it is
    /// written. So it is with what is not compared, and a numeric literal for another parameter, which no page refuses.
    fn of(findings: Vec<Finding>, takes: Option<Taken>, is_error: bool, settled: &dyn Fn(Point, &str) -> Result<(), String>) -> Judged {
        let mut out = Judged { refused: Vec::new(), told: Vec::new(), takes };
        for f in findings {
            let code = match f.code {
                Some(Point::Class) => Point::Class,
                Some(Point::Mismatch) if is_error => Point::Mismatch,
                _ => {
                    out.told.push((f.node, without_not_supported(&f.text)));
                    continue;
                }
            };
            match settled(code, &f.text) {
                Err(text) => out.refused.push((f.node, text)),
                // It is executed as it is written.
                Ok(()) if code == Point::Mismatch => out.takes = None,
                Ok(()) => {}
            }
        }
        out
    }

    fn fits(&self) -> bool {
        self.refused.is_empty() && self.takes.is_none()
    }
}

impl Finding {
    /// The remark on a program prototype beside a call prototype, which the CALL fits.
    fn beside_a_call_prototype(self, name: &str) -> (Rc<Tree>, String) {
        let text = match self.code {
            Some(Point::Mismatch | Point::Class) => {
                let what = self.text.strip_prefix(&does_not_fit(name, PROGRAM_PROTOTYPE)).unwrap_or(&self.text);
                format!("the CALL of {name} fits its call prototype, which counts (HRLHLHPDFX02), but not its program prototype: {what}")
            }
            _ => without_not_supported(&self.text),
        };
        (self.node, text)
    }
}

fn without_not_supported(text: &str) -> String {
    text.strip_prefix("not supported: ").unwrap_or(text).to_string()
}

/// The mnemonic names of CALL-CONVENTION and their numbers, of the program and of those which contain it, whose
/// SPECIAL-NAMES count for it too (HRLHLHPDF205); its own first.
pub fn conventions_of(model: &Model, id: ProgramId) -> Vec<(String, String)> {
    fn collect(node: &Rc<Tree>, inside: bool, out: &mut Vec<(String, String)>) {
        for c in node.children().iter().filter(|c| c.name().is_some() && !is_unit(c)) {
            if !inside {
                collect(c, c.is_node_named("environmentDivision"), out);
            } else if !c.is_node_named("callConvention") {
                collect(c, true, out);
            } else if let (Some(number), Some(name)) = (c.child_named("integer"), c.child_named("mnemonicName")) {
                out.push((name_of(&name), text_of(&number)));
            }
        }
    }
    let mut out = Vec::new();
    for i in std::iter::successors(Some(id), |&i| model.programs[i].parent) {
        collect(&model.programs[i].node, false, &mut out);
    }
    out
}

/// The name of a program, a prototype or an `ENTRY` for the system, by [`cobaltite_rules::ProgramNames::defined`] of the rules of `p`;
/// capitals where the dialect has no rule for the names of programs. With CASE it is as it is written (HRCDRHCDIR1R).
fn system_name(p: &Program, letters: String) -> String {
    p.settings.rules.run.program_names.map_or_else(|| letters.to_uppercase(), |names| names.defined(&letters, true))
}

/// The name which a CALL in `p` gives, by [`cobaltite_rules::ProgramNames::referenced`] of the rules of `p`; capitals where the dialect
/// has no rule for the names of programs.
fn call_name(p: &Program, letters: String) -> String {
    p.settings.rules.run.program_names.map_or_else(|| letters.to_uppercase(), |names| names.referenced(&letters, true, !p.settings.calls_statically()))
}

/// The word by which the source has a program or a prototype (`REPOSITORY`, `CALL pp`, `CALL ... AS pp`), or the name of a contained
/// program, whose letters never count, in upper case: that of PROGRAM-ID, without its quotes if it is a literal.
fn called(p: &Program) -> String {
    calls::unquoted(&p.name).unwrap_or_else(|| p.name.to_uppercase())
}

/// The prototypes of the program and of the ENTRY statements of a call prototype.
fn signatures(model: &Model, id: ProgramId) -> Vec<Signature> {
    let p = &model.programs[id];
    match p.node.child_named("callPrototypeDefinition").filter(|_| p.is_call_prototype()) {
        Some(definition) => signatures_in(model, id, &definition),
        None => Vec::new(),
    }
}

/// The prototypes of the source with which a CALL with a literal is compared, in its order.
fn prototypes(model: &Model) -> Vec<Signature> {
    let of = |id: ProgramId| {
        let p = &model.programs[id];
        if p.is_prototype() && !p.is_call_prototype() { of_program_prototype(model, id).into_iter().collect() } else { signatures(model, id) }
    };
    (0..model.programs.len()).flat_map(of).collect()
}

/// What the header of a program prototype tells; its ENTRY statements do not count (HRLHLHPDF101). `None` without a PROCEDURE DIVISION, as of
/// a call prototype: there is nothing to compare.
fn of_program_prototype(model: &Model, id: ProgramId) -> Option<Signature> {
    let has_division = model.programs[id].node.child_named("programPrototype").is_some_and(|u| u.has_child("procedureDivision"));
    has_division.then(|| signature_of_header(model, id))
}

/// What the header of a program prototype or a program tells.
fn signature_of_header(model: &Model, id: ProgramId) -> Signature {
    let p = &model.programs[id];
    let unit = p.node.child_named("programPrototype").or_else(|| p.node.child_named("programDefinition"));
    let with_header = unit.filter(|u| u.child_named("procedureDivision").is_some_and(|d| d.has_child("header")));
    let first = with_header.and_then(|u| signatures_in(model, id, &u).into_iter().next());
    let without = || {
        let convention = Convention::Default(p.settings.default_returning_first.unwrap_or(false));
        Signature { name: outside(p), in_capitals: calls::open_capitals(p), kind: "", counts_as_call: false, of_format_2: None, parameters: Vec::new(), repeated: None, returning: None, convention, unknown: None }
    };
    let kind = if p.is_prototype() { PROGRAM_PROTOTYPE } else { "program" };
    Signature { kind, counts_as_call: false, in_capitals: calls::open_capitals(p), ..first.unwrap_or_else(without) }
}

/// The name of a program or a prototype for the system: its literal after AS, or its own (HRLHLHPDFX02).
fn outside(p: &Program) -> String {
    system_name(p, calls::outside_letters(p))
}

/// What the header and the ENTRY statements in `definition` tell, that of the header first.
fn signatures_in(model: &Model, id: ProgramId, definition: &Rc<Tree>) -> Vec<Signature> {
    let p = &model.programs[id];
    let targets = calls::resolved(p);
    let described = |node: &Rc<Tree>| {
        let what = match targets.get(&Rc::as_ptr(node)) {
            Some(&Target { program, definition: Definition::Item(i) }) => What::Item(program, i),
            _ => What::Unknown,
        };
        Described { name: name_of(node), what }
    };
    let conventions = conventions_of(model, id);
    let named = |node: &Rc<Tree>| {
        let word = name_of(node);
        let number = conventions.iter().find(|(name, _)| *name == word).map(|(_, number)| number.clone());
        Convention::Named(word, number)
    };
    // "This calling convention is also used for subsequent entry points unless those entry points specify a calling
    // convention explicitly" (HRLHLHDPF602, general rule 1 of format 1).
    let header = definition.child_named("procedureDivision").and_then(|d| d.child_named("header"));
    let settings = header.as_ref().map_or(&*p.settings, |h| p.settings_at(h));
    let mut convention = Convention::Default(settings.default_returning_first.unwrap_or(false));
    let mut out = Vec::new();
    if let Some(header) = header {
        if let Some(name) = header.child_named("mnemonicName") {
            convention = named(&name);
        }
        out.push(Signature { in_capitals: calls::open_capitals(p), ..of_header(outside(p), &header, convention.clone(), &described) });
    }
    for entry in all_below(definition, "entryStatement") {
        let Some(name) = entry.child_named("literal").and_then(|l| calls::letters_in(p, &text_of(&l))) else { continue };
        let name = system_name(p, name);
        let own = entry.child_named("mnemonicName").map_or_else(|| convention.clone(), |n| named(&n));
        out.push(of_entry(name, &entry, own, &described));
    }
    out
}

fn of_header(name: String, header: &Rc<Tree>, convention: Convention, described: &dyn Fn(&Rc<Tree>) -> Described) -> Signature {
    let mut s = Signature { name, in_capitals: None, kind: CALL_PROTOTYPE, counts_as_call: true, of_format_2: None, parameters: Vec::new(), repeated: None, returning: None, convention, unknown: None };
    for c in header.children().iter().filter(|c| c.is_node()) {
        match c.name().unwrap_or_default() {
            "mnemonicName" | "invokedAs" => {}
            "returning" => match c.child_named("dataName") {
                Some(name) if !c.has_child("typeName") => s.returning = Some(described(&name)),
                _ => s.unknown = Some(text_of(c)),
            },
            "using" => using_of_header(c, &mut s, described),
            _ => s.unknown = Some(text_of(c)),
        }
    }
    s
}

fn using_of_header(using: &Rc<Tree>, s: &mut Signature, described: &dyn Fn(&Rc<Tree>) -> Described) {
    let is_giving = text_of(using).to_ascii_uppercase().starts_with("GIVING ");
    for group in using.children().iter().filter(|c| c.is_node()) {
        let by_value = match group.name().unwrap_or_default() {
            "byValue" => true,
            "byReference" => false,
            "repeated" => {
                s.of_format_2.get_or_insert("REPEATED");
                s.repeated = Some(range_of(&group.children_named("integer")));
                continue;
            }
            _ => {
                s.unknown = Some(text_of(group));
                continue;
            }
        };
        for a in group.children().iter().filter(|c| c.is_node()) {
            let words: Vec<String> = a.child_tokens().iter().map(|t| t.text().trim().to_ascii_uppercase()).collect();
            let has = |word: &str| words.iter().any(|w| w == word);
            let is_any = a.child_named("value").is_some_and(|v| v.has_child("any"));
            if let Some(phrase) = if is_any { Some("ANY") } else { has("DELIMITED").then_some("DELIMITED") } {
                s.of_format_2.get_or_insert(phrase);
            }
            let value = a.child_named("value").filter(|_| a.is_node_named("arg") && !a.has_child("optional") && !a.has_child("sizeIs"));
            let described = match value.map(|v| (v.child_named("dataName"), v.has_child("any"))) {
                Some((Some(name), _)) => described(&name),
                Some((None, true)) => Described { name: "ANY".into(), what: What::Any },
                _ => {
                    s.unknown = Some(text_of(a));
                    continue;
                }
            };
            if is_giving {
                // GIVING alone is read as a USING phrase of format 3.
                s.returning = Some(described);
                continue;
            }
            let delimited = has("DELIMITED").then(|| if has("SIZE") { Delimited::BySize } else { Delimited::AfterText });
            s.parameters.push(Parameter { described, by_value, delimited });
        }
    }
}

/// The nodes and words of ENTRY are in one row: `ENTRY mnemonic-name literal USING BY VALUE A B DELIMITED BY SIZE ANY REPEATED
/// 1 TO 3 RETURNING C` (HRLHLHPDF902).
fn of_entry(name: String, entry: &Rc<Tree>, convention: Convention, described: &dyn Fn(&Rc<Tree>) -> Described) -> Signature {
    let mut s = Signature { name, in_capitals: None, kind: CALL_PROTOTYPE, counts_as_call: true, of_format_2: None, parameters: Vec::new(), repeated: None, returning: None, convention, unknown: None };
    let (mut is_using, mut by_value, mut is_repeated, mut is_returning) = (false, false, false, false);
    let mut integers = Vec::new();
    for c in entry.children() {
        if let Some(t) = c.token() {
            match t.text().trim().to_ascii_uppercase().as_str() {
                "USING" => is_using = true,
                "ANY" if is_using => {
                    s.parameters.push(Parameter { described: Described { name: "ANY".into(), what: What::Any }, by_value, delimited: None });
                }
                "DELIMITED" => {
                    if let Some(p) = s.parameters.last_mut() {
                        p.delimited = Some(Delimited::AfterText);
                    }
                }
                "SIZE" => {
                    if let Some(p) = s.parameters.last_mut().filter(|p| p.delimited.is_some()) {
                        p.delimited = Some(Delimited::BySize);
                    }
                }
                "REPEATED" => is_repeated = true,
                "GIVING" | "RETURNING" => is_returning = true,
                "CONSTANT" => s.unknown = Some("CONSTANT".into()),
                _ => {}
            }
            continue;
        }
        match c.name().unwrap_or_default() {
            "byReference" => by_value = false,
            "byValue" => by_value = true,
            "integer" if is_repeated => integers.push(c.clone()),
            "dataName" if is_returning => s.returning = Some(described(&c)),
            "dataName" => s.parameters.push(Parameter { described: described(&c), by_value, delimited: None }),
            "literal" | "mnemonicName" => {}
            _ => s.unknown = Some(text_of(&c)),
        }
    }
    s.repeated = is_repeated.then(|| range_of(&integers));
    s
}

/// "If integer-1 TO integer-2 is not specified, integer-1 is taken as 0 and integer-2 as infinite" (HRLHLHDPF602).
fn range_of(integers: &[Rc<Tree>]) -> (u64, Option<u64>) {
    let number = |i: usize| integers.get(i).and_then(|n| text_of(n).trim().parse::<u64>().ok());
    (number(0).unwrap_or(0), number(1))
}

/// Checks the place of each prototype, each `CALL literal` against the prototype of that name, and each `CALL ... AS`.
pub(crate) fn check(model: &mut Model) {
    places(model);
    let all = prototypes(model);
    let is_checked = |id: ProgramId| {
        let p = &model.programs[id];
        p.settings.prototypes_are_no_programs && (p.all_settings().any(|s| s.prototype.is_required) || called_as::is_used(model, id))
    };
    if all.is_empty() && !(0..model.programs.len()).any(is_checked) {
        return;
    }
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        if p.is_prototype() || !p.settings.prototypes_are_no_programs {
            continue;
        }
        let policy = &p.settings.rules.unspecified;
        // What is wrong is an error of the severity which PROTOTYPE gives: of SEVERE no program comes, at every level. Of the others it
        // does, but no page tells what it passes.
        let decide = |place: &str, severity: PrototypeSeverity| match severity {
            PrototypeSeverity::Severe => Err(format!("{place}: with PROTOTYPE\"SEVERE\" that is an error of severity S, with which no program is made (HRCDRHCDIR7K)")),
            _ => registry().decide("UCA030", policy).noted().map(drop).map_err(|r| r.with(place)),
        };
        let checker = Checker { model, id, targets: calls::resolved(p) };
        let (mut refused, mut told, mut taken) = (Vec::new(), Vec::new(), HashMap::new());
        let mut calls = Vec::new();
        calls_of(&p.node, &mut calls);
        for call in calls {
            // [MF] "$SET: どこでも可" (HRCDRHCDIR7K): the PROTOTYPE of the place of the CALL.
            let PrototypeCheck { is_required, severity, .. } = p.settings_at(&call).prototype;
            if let Some(what) = checker.called_as(&call) {
                let (prototyped, findings) = checker.compare_as(&call, &what);
                refused.extend(findings.into_iter().map(|f| (f.node, f.text)));
                taken.insert(Rc::as_ptr(&call) as usize, prototyped);
                continue;
            }
            let Some(name) = checker.called(&call) else { continue };
            let mut found: Vec<&Signature> = all.iter().filter(|s| s.is_of(&name, None).contains(&true)).collect();
            // The CALL reaches the contained program, and not the one which a program prototype describes.
            if found.iter().any(|s| s.is_program_prototype()) && called_as::contained(model, id, &name).is_some() {
                found.retain(|s| !s.is_program_prototype());
            }
            // "will be used ... to determine the validity and nature of CALL literal statements": a call prototype (HRLHLHPDFX02, format 3).
            let mut set_aside = Vec::new();
            if found.iter().any(|s| !s.is_program_prototype()) {
                (found, set_aside) = found.into_iter().partition(|s| !s.is_program_prototype());
            }
            let of_call: Vec<Signature>;
            if let Some(phrase) = found.iter().filter(|s| s.is_program_prototype()).find_map(|s| s.of_format_2) {
                if let Err(r) = registry().decide("UCA037", policy).noted() {
                    refused.push((call.clone(), r.with(&phrase_of_format_2(&name, phrase))));
                    continue;
                }
                of_call = found.iter().map(|&s| Signature { counts_as_call: true, ..s.clone() }).collect();
                found = of_call.iter().collect();
            }
            // One which has the name by both readings before one which has it by one.
            let certain = found.iter().find(|s| s.is_of(&name, None) == [true, true]);
            let Some(&signature) = certain.or(found.first()) else {
                // With INFO and WARNING it is no error, and the CALL is one without a prototype.
                if is_required && matches!(severity, PrototypeSeverity::Error | PrototypeSeverity::Severe) {
                    let place = format!("CALL of {name}, which has no call prototype in this source, while PROTOTYPE\"REQUIRED\" asks for one (COBCH1956 Prototype not declared, HRCDRHCDIR7K)");
                    if let Err(text) = decide(&place, severity) {
                        refused.push((call.clone(), text));
                    }
                }
                continue;
            };
            // Those which describe the same, as of a copybook which is copied twice, count as one: whichever of them the CALL
            // follows, it is executed in the same way.
            let are_alike = !found.iter().any(|other| !is_alike(checker.model, signature, other, false));
            let several = || {
                let (count, kind) = (found.len(), signature.kind);
                format!("CALL of {name}, which {count} {kind}s in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way (HRLHLHDPF602, HRLHLHPDF902)")
            };
            let settled = |code: Point, text: &str| match code {
                Point::Mismatch => decide(text, severity),
                _ => code.decide(policy).noted().map(drop).map_err(|r| r.with(text)),
            };
            if !signature.counts_as_call {
                let is_error = matches!(severity, PrototypeSeverity::Error | PrototypeSeverity::Severe);
                let mut each: Vec<(Prototyped, Judged)> = found
                    .iter()
                    .map(|s| {
                        let (prototyped, findings, takes) = checker.compare(&call, s);
                        (prototyped, Judged::of(findings, takes, is_error, &settled))
                    })
                    .collect();
                let fits = each.iter().filter(|(_, j)| j.fits()).count();
                if fits == each.len() {
                    // It is the same CALL whichever of them counts.
                    each.iter_mut().for_each(|(_, j)| told.append(&mut j.told));
                    continue;
                }
                if fits > 0 && !are_alike {
                    if let Err(r) = registry().decide("UCA032", policy).noted() {
                        refused.push((call.clone(), r.with(&several())));
                        continue;
                    }
                }
                let (prototyped, judged) = each.swap_remove(0);
                told.extend(judged.told);
                if let (true, Some(takes)) = (judged.refused.is_empty(), judged.takes) {
                    match (registry().decide("UCA037", policy).noted(), &takes.not_supported) {
                        (Err(r), _) => refused.push((call.clone(), r.with(&taken_from_a_program_prototype(&name, &takes)))),
                        (Ok(_), Some(why)) => refused.push((call.clone(), format!("not supported: {why}"))),
                        (Ok(_), None) => drop(taken.insert(Rc::as_ptr(&call) as usize, prototyped)),
                    }
                }
                refused.extend(judged.refused);
                continue;
            }
            if !are_alike {
                if let Err(r) = registry().decide("UCA032", policy).noted() {
                    refused.push((call.clone(), r.with(&several())));
                    continue;
                }
            }
            let (mut prototyped, findings, takes) = checker.compare(&call, signature);
            if findings.is_empty() {
                for s in &set_aside {
                    told.extend(checker.compare(&call, s).1.into_iter().next().map(|f| f.beside_a_call_prototype(&name)));
                }
            }
            // Of a prototype with two names the CALL has just one, as they differ.
            let [_, in_capitals] = signature.is_of(&name, None);
            if let Some(capitals) = signature.in_capitals.as_ref().filter(|_| takes.is_some()) {
                prototyped.letters = Some(OneReading { name: signature.name.clone(), capitals: capitals.clone(), in_capitals });
            }
            let mut is_followed = true;
            for f in findings {
                let Some(code) = f.code else {
                    refused.push((f.node, f.text));
                    continue;
                };
                match settled(code, &f.text) {
                    Ok(()) => is_followed &= code != Point::Mismatch,
                    Err(text) => refused.push((f.node, text)),
                }
            }
            if is_followed {
                taken.insert(Rc::as_ptr(&call) as usize, prototyped);
            }
        }
        let p = &mut model.programs[id];
        p.refused.extend(refused);
        p.prototyped = taken;
        let mut before: Vec<(Rc<Tree>, String)> = Vec::new();
        for (node, text) in told {
            // Once where several prototypes give the same.
            if !before.iter().any(|(n, t)| Rc::ptr_eq(n, &node) && *t == text) {
                p.issue(Certainty::Remark, crate::remarks::ARGUMENTS, &node, text.clone());
                before.push((node, text));
            }
        }
    }
}

/// "Call-prototypes and function-prototypes and program-prototypes must precede all other types of source units"
/// (HRLHLHPDF101): the point UCA033 for one which does not.
fn places(model: &mut Model) {
    let is_other = |p: &Program| !p.is_prototype() && !p.node.has_child("functionPrototype");
    let Some(first) = model.programs.iter().position(is_other) else { return };
    let before = model.programs[first].name.clone();
    for p in model.programs[first..].iter_mut().filter(|p| p.is_prototype()) {
        let place = format!(
            "the prototype {} comes after {before}, while \"call-prototypes and function-prototypes and program-prototypes must precede all other types of source units\" (HRLHLHPDF101)",
            p.name
        );
        if let Err(r) = registry().decide("UCA033", &p.settings.rules.unspecified).noted() {
            let node = p.node.clone();
            p.refused.push((node, r.with(&place)));
        }
    }
}

/// The CALL statements of a program, without those of the programs in it.
fn calls_of(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
        if c.is_node_named("callStatement") {
            out.push(c.clone());
        }
        calls_of(c, out);
    }
}

struct Checker<'a> {
    model: &'a Model,
    id: ProgramId,
    targets: HashMap<*const Tree, Target>,
}

/// An argument as the CALL has it.
struct Written {
    /// The `arg`.
    node: Rc<Tree>,
    /// The phrase right before it. The arguments after it have none of their own, and take that of the prototype: "This
    /// rule overrides the rules that apply when no matching call prototype is found" (HRLHLHDPF602).
    phrase: Option<Passing>,
    /// How it is passed by the rules without a prototype: BY REFERENCE, or as the last phrase before it tells.
    by_rule: Passing,
    /// SIZE.
    size: Option<u64>,
}

impl Checker<'_> {
    /// The name which a CALL gives by a literal, or by a constant of level 78, which stands for one, as [`call_name`] has it. `None`
    /// for `CALL ... AS`, which names its prototype itself.
    fn called(&self, call: &Rc<Tree>) -> Option<String> {
        if call.has_child("programPrototypeName") {
            return None;
        }
        let own = &self.model.programs[self.id];
        let name = call.child_named("programName").filter(|n| !n.has_child("concatenatedLiteral"))?;
        if let Some(literal) = name.child_named("alphanumericLiteral") {
            return calls::letters_in(own, &text_of(&literal)).map(|name| call_name(own, name));
        }
        match calls::named(&self.targets, &name.child_named("identifier")?)?.1 {
            Target { program, definition: Definition::Constant(i) } => {
                let owner = &self.model.programs[program];
                calls::letters_in(owner, &owner.constants[i].value).map(|name| call_name(own, name))
            }
            _ => None,
        }
    }

    /// The level of PROTOTYPE for the CALL which this node is in.
    fn level(&self, node: &Tree) -> PrototypeLevel {
        self.model.programs[self.id].settings_at(node).prototype.level
    }

    fn item(&self, program: ProgramId, item: ItemId) -> &DataItem {
        &self.model.programs[program].items[item]
    }

    /// Whether two items, each with its program, have the same data definition. The class of an object reference does not count, as
    /// no page makes it a condition of an argument of a CALL with a call prototype.
    fn is_same(&self, a: (ProgramId, ItemId), b: (ProgramId, ItemId)) -> bool {
        has_same_definition(self.model, a, b, false)
    }

    /// The same where the class of an object reference counts: after RETURNING (HRLHLHDPF602) and for CALL ... AS (HRLHLHPDF620S004).
    fn is_same_with_class(&self, a: (ProgramId, ItemId), b: (ProgramId, ItemId)) -> bool {
        has_same_definition(self.model, a, b, true)
    }

    /// What `call` takes from its prototype, what does not fit it, and the first thing for which the CALL is another one without the prototype.
    fn compare(&self, call: &Rc<Tree>, s: &Signature) -> (Prototyped, Vec<Finding>, Option<Taken>) {
        let mut out = Vec::new();
        let name = &s.name;
        if let Some(what) = &s.unknown {
            out.push(Finding { node: call.clone(), code: None, text: format!("not supported: CALL of {name}, as its {} has {what}, which is not followed yet", s.kind) });
        }
        let (returning_is_first, not_supported) = self.convention(call, s, &mut out);
        if let Some(why) = not_supported.as_ref().filter(|_| s.counts_as_call) {
            out.push(Finding { node: call.clone(), code: None, text: format!("not supported: {why}") });
        }
        let arguments = match call.child_named("using") {
            None => Vec::new(),
            Some(using) => {
                // Of a copybook which was not read: how many arguments there are is not known.
                if using.children_named("copyStatement").iter().any(|c| !is_copied(c)) {
                    out.push(Finding {
                        node: using.clone(),
                        code: None,
                        text: format!("not supported: COPY among the arguments of a CALL of {name}, which has a {}, as the copybook was not read", s.kind),
                    });
                    return (Prototyped { name: name.clone(), program: None, program_in_capitals: None, letters: None, returning_is_first, arguments: Vec::new(), returning: None }, out, None);
                }
                let mut all = written(&using);
                // "PROTOTYPE"STRICT" does not copy the attributes of the parameters: the CALL is processed by the normal rules".
                if self.level(call) == PrototypeLevel::Strict {
                    all.iter_mut().for_each(|a| a.phrase = Some(a.by_rule));
                }
                all
            }
        };
        let (count, given) = (s.parameters.len() as u64, arguments.len() as u64);
        let (least, most) = match s.repeated {
            None => (count, Some(count)),
            Some((least, most)) => (count.saturating_sub(1) + least, most.map(|m| count.saturating_sub(1) + m)),
        };
        if s.unknown.is_none() {
            let wrong = match most {
                _ if given < least => Some(("1061", if most == Some(least) { least.to_string() } else { format!("at least {least}") })),
                Some(most) if given > most => Some(("1058", if most == least { most.to_string() } else { format!("at most {most}") })),
                _ => None,
            };
            if let Some((message, wanted)) = wrong {
                out.push(mismatch(call, s, format!("it has {given} arguments, but its prototype has {wanted}"), Some(message)));
            }
        }
        let mut derived = Vec::new();
        // The arguments which follow the prototype, with what they are without it. One with another phrase than the prototype says itself how it
        // is passed.
        let mut followed = Vec::new();
        for (i, a) in arguments.iter().enumerate() {
            let parameter = s.parameters.get(i).or_else(|| s.parameters.last().filter(|_| s.repeated.is_some()));
            // Which parameter it is for is not known with one that is not followed.
            let Some(p) = parameter.filter(|_| s.unknown.is_none() || s.counts_as_call) else {
                derived.push(Derived::as_passed(a.phrase.unwrap_or(Passing::Reference)));
                continue;
            };
            let with = self.argument(a, p, s, &mut out);
            if a.phrase.is_none_or(|phrase| (phrase == Passing::Value) == p.by_value) {
                followed.push((a, self.without_prototype(a, &with), with.clone()));
            }
            derived.push(with);
        }
        let returning = if s.unknown.is_none() { self.returning(call, s, &mut out) } else { None };
        // Before the prototype is noted for the CALL, this is the convention which the CALL has without it.
        let own_convention = call.child_named("mnemonicName").is_some();
        let is_other_convention = not_supported.is_some() || !own_convention && self::returning_is_first(self.model, self.id, call) != Some(returning_is_first);
        let takes = is_other_convention
            .then(|| Taken { what: format!("the call convention {}", s.convention.text()), can_be_said: true, not_supported })
            .or_else(|| self.taken_for_arguments(&followed))
            .or_else(|| {
                let item = call.child_named("giving")?.child_named("identifier")?;
                let is_other = self.is_other_binary(&call.child_named("giving")?, returning.as_ref()?);
                is_other.then(|| Taken { what: format!("the size and usage of {} after RETURNING", text_of(&item)), can_be_said: false, not_supported: None })
            });
        (Prototyped { name: name.clone(), program: None, program_in_capitals: None, letters: None, returning_is_first, arguments: derived, returning }, out, takes)
    }

    /// The first thing which the arguments take from their parameters: how one is passed, before the size of a number, before the size and
    /// usage of an item. Each is with what it is without the prototype and with it.
    fn taken_for_arguments(&self, followed: &[(&Written, Derived, Derived)]) -> Option<Taken> {
        let first = |is_it: &dyn Fn(&(&Written, Derived, Derived)) -> bool| followed.iter().find(|&f| is_it(f)).map(|(a, _, with)| (text_of(&a.node), with));
        let taken = |what: String, can_be_said: bool| Taken { what, can_be_said, not_supported: None };
        let passed = first(&|(_, without, with)| without.passing != with.passing).map(|(text, with)| {
            let phrase = if with.passing == Passing::Value { "BY VALUE" } else { "BY REFERENCE" };
            taken(format!("{phrase} for {text}"), true)
        });
        passed
            .or_else(|| first(&|(_, without, with)| without.size != with.size).map(|(text, _)| taken(format!("the size of {text}"), true)))
            .or_else(|| first(&|(a, _, with)| with.binary.as_ref().is_some_and(|b| self.is_other_binary(&a.node, b))).map(|(text, _)| taken(format!("the size and usage of {text}"), false)))
            .or_else(|| first(&|(_, _, with)| with.delimited.is_some()).map(|(text, _)| taken(format!("x\"00\" behind the copy of {text}"), false)))
    }

    /// Whether the binary item in `node` has another size or usage than `wanted`. Another picture alone changes nothing in what is passed:
    /// all of the bytes are.
    fn is_other_binary(&self, node: &Rc<Tree>, wanted: &Binary) -> bool {
        let own = match self.given(node) {
            Given::Item { program, item, .. } => binary_of(self.item(program, item)),
            _ => None,
        };
        own.is_none_or(|own| (own.usage, own.size) != (wanted.usage.clone(), wanted.size))
    }

    /// How the argument `a` is passed without a prototype, with which it is passed as `derived` has it: a literal or a length BY VALUE without
    /// SIZE has the size of LITVAL-SIZE (HRCDRHCDIR47), and else that of the system area (HRLHLHPDF804).
    fn without_prototype(&self, a: &Written, derived: &Derived) -> Derived {
        let settings = self.model.programs[self.id].settings_at(&a.node);
        let of_literal = settings.literal_value_size.filter(|_| !matches!(self.given(&a.node), Given::Length)).map(|bytes| bytes as u64);
        let size = derived.size.and_then(|_| a.size.or(of_literal).or(settings.rules.storage.address));
        Derived { size, ..Derived::as_passed(a.by_rule) }
    }

    /// "If a call convention is specified in the CALL statement, it must match that specified (implicitly or explicitly) in
    /// the prototype. If no call convention is specified in the CALL statement, the call convention specified (implicitly
    /// or explicitly) in the prototype is used" (HRLHLHDPF602): whether that is 1024, and why Cobaltite does not have the one which the CALL takes.
    fn convention(&self, call: &Rc<Tree>, s: &Signature, out: &mut Vec<Finding>) -> (bool, Option<String>) {
        if let Some(own) = call.child_named("mnemonicName") {
            let word = name_of(&own);
            // A name which is none of CALL-CONVENTION is refused where the CALL is lowered.
            let number = conventions_of(self.model, self.id).into_iter().find(|(n, _)| *n == word).map(|(_, n)| n);
            if number.is_some_and(|n| s.convention.is(&n) == Some(false)) {
                out.push(mismatch(&own, s, format!("its call convention is {word}, but that of its prototype is {}", s.convention.text()), Some("1056")));
            }
            return (false, None);
        }
        if self.level(call) == PrototypeLevel::Strict && s.counts_as_call {
            let what = format!("it names no call convention, which PROTOTYPE\"STRICT\" does not take from the prototype, whose convention is {} (HRCDRHCDIR7K)", s.convention.text());
            out.push(mismatch(call, s, what, Some("1056")));
        }
        let first = match &s.convention {
            Convention::Default(first) => Ok(*first),
            Convention::Named(name, None) => {
                Err(format!("{name} of the {} of {}, which is not a mnemonic name of CALL-CONVENTION in its SPECIAL-NAMES paragraph (HRLHLHPDF205)", s.kind, s.name))
            }
            Convention::Named(name, Some(number)) => call_convention_of_micro_focus(number, &self.model.programs[self.id].settings.rules)
                .map_err(|why| format!("CALL-CONVENTION {number} IS {name} of the {} of {}, {why}", s.kind, s.name)),
        };
        match first {
            Ok(first) => (first, None),
            Err(why) => (false, Some(why)),
        }
    }

    /// How an argument is passed for a parameter of the prototype `s`.
    fn argument(&self, a: &Written, p: &Parameter, s: &Signature, out: &mut Vec<Finding>) -> Derived {
        let text = text_of(&a.node);
        let (to, name) = (&p.described.name, &s.name);
        if let Some(phrase) = a.phrase.filter(|&phrase| (phrase == Passing::Value) != p.by_value) {
            let (own, wanted) = match phrase {
                Passing::Value => ("BY VALUE", "BY REFERENCE"),
                Passing::Content => ("BY CONTENT", "BY VALUE"),
                Passing::Reference => ("BY REFERENCE", "BY VALUE"),
            };
            out.push(mismatch(&a.node, s, format!("{text} is passed {own}, but the parameter {to} of its prototype is {wanted}"), Some("1057")));
        }
        let passing = match a.phrase {
            _ if p.by_value => Passing::Value,
            Some(Passing::Content) => Passing::Content,
            _ => Passing::Reference,
        };
        let mut derived = Derived::as_passed(passing);
        // "It is identical to BY VALUE 0 but is subject to the type checking of call prototypes as a BY REFERENCE
        // parameter" (HRLHLHPDF804).
        if a.node.has_child("omitted") {
            if p.by_value && a.phrase.is_none_or(|phrase| phrase == Passing::Value) {
                out.push(mismatch(&a.node, s, format!("OMITTED is a parameter BY REFERENCE (HRLHLHPDF804), but the parameter {to} of its prototype is BY VALUE"), Some("1057")));
            }
            return derived;
        }
        let unknown = |what: &str| Finding { node: a.node.clone(), code: None, text: format!("not supported: {text} as an argument of CALL of {name}, which has a {}, as {what}", s.kind) };
        let (program, item) = match p.described.what {
            // "If ANY is specified in the prototype, the parameter in the CALL statement can be of any class."
            What::Any => return derived,
            What::Item(program, item) => (program, item),
            What::Unknown => {
                out.push(unknown(&format!("the description of the parameter {to} of the prototype is not known")));
                return derived;
            }
        };
        let (described, parameter) = ((program, item), self.item(program, item));
        let class = class_of(parameter);
        if p.delimited.is_some() {
            if class != Class::Alphanumeric {
                out.push(mismatch(&a.node, s, format!("the parameter {to} of its prototype is DELIMITED, but not alphanumeric"), Some("1060")));
                return derived;
            }
            if p.by_value {
                out.push(unknown(&format!("the parameter {to} is DELIMITED and BY VALUE")));
                return derived;
            }
            if self.level(&a.node) == PrototypeLevel::Strict {
                out.push(unknown(&format!(
                    "the parameter {to} is DELIMITED, and the page of PROTOTYPE\"STRICT\", with which the attributes of a parameter are not taken from the prototype, does not tell whether the copy is made (HRCDRHCDIR7K)"
                )));
                return derived;
            }
            derived.delimited = p.delimited;
        }
        let given = self.given(&a.node);
        if let Given::Unknown = given {
            out.push(unknown(&format!("what it is described as is not known here, to compare it with the parameter {to}")));
            return derived;
        }
        let other = |why: &str| mismatch(&a.node, s, format!("{text} is not described as the parameter {to} of its prototype: {why}"), Some("1059"));
        match class {
            // "If the parameter in the prototype is of class alphanumeric, the parameter in the CALL must also be of class
            // alphanumeric and be at least as long as the parameter in the prototype."
            Class::Alphanumeric => {
                // The least length counts where it varies: by the length of a part, or by OCCURS DEPENDING ON.
                let (least, is_exact) = match given {
                    // Described as the parameter it is as long as that, also with an OCCURS DEPENDING ON.
                    Given::Item { program, item, is_part: false, .. } if self.is_same((program, item), described) => return derived,
                    Given::Text { least, is_exact } => (Some(least), is_exact),
                    Given::Item { program, item, least, is_exact, .. } if self.class_given(program, item, &given) == Class::Alphanumeric => (least, is_exact),
                    _ => {
                        out.push(other("it is not of class alphanumeric"));
                        return derived;
                    }
                };
                match (least, self.model.programs[program].greatest_length(item)) {
                    (Some(own), Some(wanted)) if own >= wanted => {}
                    (Some(own), Some(wanted)) if is_exact => {
                        out.push(mismatch(&a.node, s, format!("{text} has {own} bytes, fewer than the {wanted} of the parameter {to} of its prototype"), Some("1964")));
                    }
                    _ => out.push(unknown(&format!("it is not known before the run whether it is at least as long as the parameter {to} (HRLHLHDPF602)"))),
                }
            }
            // "If the parameter in the prototype is of class numeric, or it is a pointer or index data-item, then the parameter
            // in the CALL must have the same data definition."
            Class::Numeric => match given {
                Given::Item { program, item, is_part: false, .. } if self.is_same((program, item), described) => {}
                // PROTOTYPE"RELAXED" (HRCDRHCDIR7K): binary items BY VALUE only have to be binary; a value which is too large is cut.
                Given::Item { program, item, is_part: false, .. }
                    if p.by_value && self.level(&a.node) == PrototypeLevel::Relaxed && is_binary_as(self.item(program, item), parameter) =>
                {
                    derived.binary = binary_of(parameter);
                }
                Given::Item { .. } => out.push(other("a numeric parameter needs the same data definition")),
                Given::Number { .. } | Given::Zero | Given::Length => {
                    let is_integer = !matches!(given, Given::Number { is_integer: false });
                    let size = binary_of(parameter).filter(|b| b.picture.scale == 0 && is_integer && p.by_value).map(|b| b.size);
                    // With STRICT a literal without SIZE has the size of LITVAL-SIZE (HRCDRHCDIR47), and else that of the system area
                    // (HRLHLHPDF804), as nothing is taken from the prototype.
                    let settings = self.model.programs[self.id].settings_at(&a.node);
                    let of_literal = settings.literal_value_size.filter(|_| !matches!(given, Given::Length)).map(|bytes| bytes as u64);
                    let own = match self.level(&a.node) {
                        PrototypeLevel::Strict => a.size.or(of_literal).or(settings.rules.storage.address),
                        _ => a.size,
                    };
                    match size {
                        // "by value 99 size 2" for PIC 9(4) COMP-5 (HRLHLHEXAM02, example 4).
                        Some(size) if own.is_none_or(|own| own == size) => derived.size = Some(size),
                        _ => out.push(Finding {
                            node: a.node.clone(),
                            code: Some(Point::Literal),
                            text: format!(
                                "the numeric literal {text} is an argument of CALL of {name} for the numeric parameter {to} of its prototype, which is not a binary integer \
                                 BY VALUE of the size of the literal (HRLHLHDPF602, HRLHLHEXAM02)"
                            ),
                        }),
                    }
                }
                _ => out.push(other("a numeric parameter needs the same data definition")),
            },
            Class::Pointer | Class::Index => match given {
                Given::Item { program, item, is_part: false, .. } if self.is_same((program, item), described) => {}
                Given::Address if parameter.usage == Usage::Pointer => {}
                _ => out.push(other("a pointer or an index data item needs the same data definition")),
            },
            Class::Other => match given {
                Given::Item { program, item, is_part: false, .. } if self.is_same((program, item), described) => {}
                _ => out.push(Finding {
                    node: a.node.clone(),
                    code: Some(Point::Class),
                    text: format!(
                        "{text} is an argument of CALL of {name} for the parameter {to} of its {}, which is neither numeric, alphanumeric, a pointer nor an index \
                         data item, and is described otherwise: the rules of prototypes do not name its class (HRLHLHDPF602, HRLHLHCLANU034)",
                        if s.is_program_prototype() { PROGRAM_PROTOTYPE } else { "prototype" }
                    ),
                }),
            },
        }
        derived
    }

    /// "If the CALL statement includes the GIVING or RETURNING clause, the prototype must also include the clause, and vice
    /// versa. The data definition of the data item specified in the CALL must be the same as that of the data item
    /// specified in the prototype" (HRLHLHDPF602). What the item of the prototype is, if with PROTOTYPE"RELAXED" the binary item of
    /// the CALL is described otherwise (HRCDRHCDIR7K).
    fn returning(&self, call: &Rc<Tree>, s: &Signature, out: &mut Vec<Finding>) -> Option<Binary> {
        let name = &s.name;
        let (giving, wanted) = match (call.child_named("giving"), &s.returning) {
            (None, None) => return None,
            (Some(giving), None) => {
                out.push(mismatch(&giving, s, format!("it has {}, but its prototype has no RETURNING", text_of(&giving)), None));
                return None;
            }
            (None, Some(wanted)) => {
                out.push(mismatch(call, s, format!("it has no RETURNING, but its prototype has {} after RETURNING", wanted.name), None));
                return None;
            }
            (Some(giving), Some(wanted)) => (giving, wanted),
        };
        let given = self.given(&giving);
        let (What::Item(program, item), false) = (wanted.what, matches!(given, Given::Unknown)) else {
            out.push(Finding { node: giving.clone(), code: None, text: format!("not supported: {} of a CALL of {name}, which has a {}, as the description of the item is not known here", text_of(&giving), s.kind) });
            return None;
        };
        let (described, parameter) = ((program, item), self.item(program, item));
        match given {
            Given::Item { program, item, is_part: false, .. } if self.is_same_with_class((program, item), described) => {}
            Given::Item { program, item, is_part: false, .. } if self.level(&giving) == PrototypeLevel::Relaxed && is_binary_as(self.item(program, item), parameter) => {
                return binary_of(parameter);
            }
            Given::Address if parameter.usage == Usage::Pointer => {}
            _ => out.push(mismatch(&giving, s, format!("the item of {} is not described as {} after RETURNING of its prototype", text_of(&giving), wanted.name), None)),
        }
        None
    }

    /// The bytes of `(start:length)` of an item which has at least so many bytes, or just so many. The start and the length
    /// count characters, which have 2 bytes in DBCS and national items (HRLHLHCLANU045F005).
    fn length_of_part(&self, part: &Rc<Tree>, item: &DataItem, (whole, is_exact): (Option<u64>, bool)) -> (Option<u64>, bool) {
        let is_wide = if item.is_group() {
            item.national_group
        } else {
            item.picture.as_ref().is_some_and(|p| matches!(p.category, Category::Dbcs | Category::National | Category::NationalEdited))
        };
        let width = if is_wide { 2 } else { 1 };
        let bounds = part.children_named("arithmeticExpression");
        let start = bounds.first().and_then(|e| self.known_number(e));
        let length = bounds.get(1).map(|e| self.known_number(e));
        let (characters, is_exact) = length_of_part(start, length, (whole.map(|w| w / width), is_exact));
        (characters.map(|n| n * width), is_exact)
    }

    /// The value of an integer or of a constant of level 78, which stands for one, in a reference modification.
    fn known_number(&self, expression: &Rc<Tree>) -> Option<u64> {
        let text = text_of(expression);
        let text = text.trim();
        if let Ok(n) = text.parse() {
            return Some(n);
        }
        // Only where the name is the whole of the expression.
        match calls::named(&self.targets, expression)? {
            (_, Target { program, definition: Definition::Constant(i) }) => {
                let constant = &self.model.programs[program].constants[i];
                constant.value.trim().parse().ok().filter(|_| constant.name.eq_ignore_ascii_case(text))
            }
            _ => None,
        }
    }

    /// The class of an item which is an argument: a part of it is alphanumeric, if it is not national or alphabetic
    /// (HRLHLHCLANU045F005).
    fn class_given(&self, program: ProgramId, item: ItemId, given: &Given) -> Class {
        let class = class_of(self.item(program, item));
        match given {
            Given::Item { is_part: true, .. } if class == Class::Numeric => Class::Alphanumeric,
            _ => class,
        }
    }

    /// What is in an `arg` or after RETURNING.
    fn given(&self, node: &Rc<Tree>) -> Given {
        if node.has_child("addressOf") {
            return Given::Address;
        }
        if node.has_child("lengthOf") || node.has_child("lengthOfLiteral") {
            return Given::Length;
        }
        if let Some(literal) = node.child_named("literal") {
            return self.literal(&literal);
        }
        let Some(identifier) = node.child_named("identifier") else { return Given::Unknown };
        const COMPUTED: [&str; 6] = ["function", "functionWithoutKeyword", "pointerDereference", "pointedAt", "addressOf", "lengthOf"];
        if own_below(&identifier, &COMPUTED).is_some() {
            return Given::Unknown;
        }
        match calls::named(&self.targets, &identifier) {
            Some((_, Target { program, definition: Definition::Item(i) })) => {
                let p = &self.model.programs[program];
                let whole = (least_length(p, i, first_below(&identifier, "subscript").is_some()), !calls::varies(p, i));
                let part = own_part(&identifier).map(|part| self.length_of_part(&part, &p.items[i], whole));
                let (least, is_exact) = part.unwrap_or(whole);
                Given::Item { program, item: i, least, is_exact, is_part: part.is_some() }
            }
            Some((_, Target { program, definition: Definition::Constant(i) })) => self.literal_text(&self.model.programs[program].constants[i].value),
            Some((_, Target { definition: Definition::Index(_), .. })) => Given::Index,
            _ => Given::Unknown,
        }
    }

    /// What the source text of one literal is in this program.
    fn literal_text(&self, text: &str) -> Given {
        literal_text(text, self.model.programs[self.id].settings.n_is_dbcs == Some(true))
    }

    fn literal(&self, literal: &Rc<Tree>) -> Given {
        let more = literal.children_named("concatenatedLiteral");
        if more.is_empty() {
            return match first_below(literal, "figurativeConstant") {
                Some(f) if matches!(name_of(&f).as_str(), "ZERO" | "ZEROS" | "ZEROES") => Given::Zero,
                // "Literal-3, literal-4 and literal-5 cannot be figurative constants" (HRLHLHPDF804).
                Some(_) => Given::Unknown,
                None => self.literal_text(&text_of(literal)),
            };
        }
        // The characters of all of them, which are literals and constants.
        let (mut sum, mut all_exact) = (0, true);
        let first = literal.children().into_iter().find(|c| c.is_node());
        for piece in first.into_iter().chain(more.iter().filter_map(|m| m.children().into_iter().find(|c| c.is_node()))) {
            let of_constant = match calls::named(&self.targets, &piece) {
                Some((_, Target { program, definition: Definition::Constant(i) })) => Some(self.model.programs[program].constants[i].value.clone()),
                _ => None,
            };
            match self.literal_text(&of_constant.unwrap_or_else(|| text_of(&piece))) {
                Given::Text { least, is_exact } => (sum, all_exact) = (sum + least, all_exact && is_exact),
                Given::National => return Given::National,
                _ => return Given::Unknown,
            }
        }
        Given::Text { least: sum, is_exact: all_exact }
    }
}

/// An error of the compiler, with the number of its message (the book of messages of Visual COBOL 12.0) if a page has one.
fn mismatch(node: &Rc<Tree>, s: &Signature, what: String, message: Option<&str>) -> Finding {
    let message = message.map(|m| format!("COBCH{m}, ")).unwrap_or_default();
    Finding { node: node.clone(), code: Some(Point::Mismatch), text: format!("{}{what} ({message}HRLHLHDPF602)", does_not_fit(&s.name, s.kind)) }
}

fn does_not_fit(name: &str, kind: &str) -> String {
    format!("the CALL of {name} does not fit its {kind}: ")
}

/// UCA037 of a CALL which would be another one without the program prototype.
fn taken_from_a_program_prototype(name: &str, takes: &Taken) -> String {
    let external = format!("describe {name} by PROGRAM-ID. {name} IS EXTERNAL");
    let remedy = match takes {
        // Neither the CALL can name it then, nor does IS EXTERNAL help.
        Taken { not_supported: Some(_), .. } => format!("it is not supported: take its mnemonic name out of the Procedure Division header of the prototype, if {name} has the standard convention"),
        Taken { can_be_said: true, .. } => format!("say it in the CALL, or {external}"),
        _ => external,
    };
    format!("CALL of {name}, which takes {} from its program prototype (IS PROTOTYPE): that a CALL does so, a page tells only of a call prototype (HRLHLHDPF602); {remedy}", takes.what)
}

/// UCA037 of a CALL whose program prototypes have DELIMITED, ANY or REPEATED.
fn phrase_of_format_2(name: &str, phrase: &str) -> String {
    let (remedy, effect) = match phrase {
        "ANY" => ("name the parameter there as {name} describes it, if the CALL fits that", "lets the argument be of any class"),
        "REPEATED" => ("take it out of the prototype, if the CALL fits that", "lets the CALL repeat the last argument"),
        _ => ("take it out of the prototype", "puts x\"00\" behind the copy of the argument"),
    };
    format!(
        "CALL of {name}, whose program prototype (IS PROTOTYPE) has {phrase}: only the header of a call prototype can have it (HRLHLHDPF602); {}, \
         or describe {name} by PROGRAM-ID. {name} IS EXTERNAL, which {effect}",
        remedy.replace("{name}", name)
    )
}

/// The arguments of USING, each with the phrase right before it.
fn written(using: &Rc<Tree>) -> Vec<Written> {
    let mut out: Vec<Written> = Vec::new();
    for group in using.children().iter().filter(|c| c.is_node()) {
        let mut phrase = match group.name().unwrap_or_default() {
            "byValue" => Some(Passing::Value),
            "byContent" => Some(Passing::Content),
            "byReference" => {
                let text = text_of(group).to_ascii_uppercase();
                (text.starts_with("BY ") || text.starts_with("REFERENCE ")).then_some(Passing::Reference)
            }
            _ => continue,
        };
        let by_rule = phrase.unwrap_or(Passing::Reference);
        for a in group.children().iter().filter(|c| c.is_node()) {
            if a.is_node_named("arg") {
                out.push(Written { node: a.clone(), phrase: phrase.take(), by_rule, size: None });
            } else if let (Some(size), Some(last)) = (a.child_named("sizeIs"), out.last_mut()) {
                last.size = size.child_named("integer").and_then(|n| text_of(&n).trim().parse().ok());
            }
        }
    }
    out
}

/// What the source text of one literal is. `n_is_dbcs`: NSYMBOL"DBCS", the default, by which N"..." is a DBCS literal as G"..." is
/// (HRCDRHCDIR8A). Such a literal can be where an alphanumeric one can (HRLHLHDBCS01S014), and has 2 bytes for each character.
fn literal_text(text: &str, n_is_dbcs: bool) -> Given {
    let text = text.trim();
    let Some(first) = text.chars().next() else { return Given::Unknown };
    if first.is_ascii_digit() || matches!(first, '+' | '-' | '.' | ',') {
        let is_integer = text.trim_start_matches(['+', '-']).bytes().all(|b| b.is_ascii_digit());
        return Given::Number { is_integer };
    }
    let Some(start) = text.find(['"', '\'']) else { return Given::Unknown };
    let quoted = &text[start..];
    let quote = quoted.chars().next().unwrap_or_default();
    let Some(inner) = quoted.strip_prefix(quote).and_then(|t| t.strip_suffix(quote)) else { return Given::Unknown };
    // A quote in it is written twice.
    let characters = (inner.chars().count() - inner.matches(quote).count() / 2) as u64;
    match text[..start].trim().to_ascii_uppercase().as_str() {
        // One without a character is one space for Micro Focus (`EMPTY_LITERAL`), and refused for the others.
        "" => Given::Text { least: characters.max(1), is_exact: inner.is_ascii() },
        "Z" => Given::Text { least: characters + 1, is_exact: inner.is_ascii() },
        // An odd number of digits is one byte more (HRLHLHCLANU014F001).
        "X" => Given::Text { least: characters.div_ceil(2), is_exact: true },
        "C" => match crate::syntax::control_literal(quoted) {
            Ok(t) => Given::Text { least: t.chars().count() as u64, is_exact: t.is_ascii() },
            Err(_) => Given::Unknown,
        },
        "H" => Given::Number { is_integer: true },
        "G" => Given::Text { least: 2 * characters, is_exact: true },
        "N" if n_is_dbcs => Given::Text { least: 2 * characters, is_exact: true },
        "N" | "NX" if !n_is_dbcs => Given::National,
        _ => Given::Unknown,
    }
}

/// The characters of a part, of an item which has at least so many, or just so many: the same of the part. `start` and the
/// `length`, if it has one, are `None` where they are computed: the part has at least 1 then (HRLHLHCLANU045F005).
fn length_of_part(start: Option<u64>, length: Option<Option<u64>>, (whole, is_exact): (Option<u64>, bool)) -> (Option<u64>, bool) {
    let computed = (Some(1), false);
    if let Some(length) = length {
        return length.map_or(computed, |n| (Some(n), true));
    }
    let rest = whole.zip(start).and_then(|(whole, start)| (whole + 1).checked_sub(start));
    rest.filter(|&n| n > 0).map_or(computed, |n| (Some(n), is_exact))
}

/// The bytes which an item has at least: without the occurrences which an OCCURS DEPENDING ON in it can leave out.
fn least_length(p: &Program, item: ItemId, is_subscripted: bool) -> Option<u64> {
    fn left_out(p: &Program, item: ItemId) -> u64 {
        let of_child = |&c: &ItemId| {
            let child = &p.items[c];
            let Some(size) = child.layout.map(|l| l.size) else { return 0 };
            let most = child.occurs.map_or(1, |o| if o.unbounded { child.layout.map_or(1, |l| l.occurrences) } else { o.max.unwrap_or(1) });
            let least = child.occurs.filter(|o| o.variable).map_or(most, |o| o.min.unwrap_or(0));
            (most * size).saturating_sub(least * size.saturating_sub(left_out(p, c)))
        };
        p.items[item].children.iter().map(of_child).sum()
    }
    let layout = p.items[item].layout?;
    let whole = if is_subscripted { layout.size } else { layout.total() };
    Some(whole.saturating_sub(left_out(p, item)))
}

fn class_of(item: &DataItem) -> Class {
    // "The category of a group item is alphanumeric" (HRLHLHCLANU034).
    if item.is_group() {
        return if item.national_group || item.bit_group { Class::Other } else { Class::Alphanumeric };
    }
    // DBCS items are of class alphanumeric (HRLHLHCLANU034), also those of PIC N, which are DISPLAY-1 with NSYMBOL"DBCS", the default
    // (HRCDRHCDIR8A); those of class NCHAR can be wherever alphanumeric ones can (lhedbc01 of Net Express 5.0).
    if item.usage == Usage::Display1 {
        return Class::Alphanumeric;
    }
    match &item.usage {
        u if u.is_pointer() => return Class::Pointer,
        Usage::Index => return Class::Index,
        Usage::ObjectReference | Usage::Bit => return Class::Other,
        _ => {}
    }
    match item.picture.as_ref().map(|p| p.category) {
        // The clause makes it numeric edited (HRLHLHPDF404).
        Some(Category::Numeric) if item.blank_when_zero => Class::Alphanumeric,
        // Only Micro Focus has call prototypes.
        _ if item.is_number(true) => Class::Numeric,
        Some(Category::Alphanumeric | Category::AlphanumericEdited | Category::NumericEdited | Category::Dbcs) => Class::Alphanumeric,
        _ => Class::Other,
    }
}

/// Whether two elementary items have the same data definition, but for the class of an object reference.
fn is_same(a: &DataItem, b: &DataItem) -> bool {
    let pictures = match (&a.picture, &b.picture) {
        (Some(x), Some(y)) => {
            let is_edited = matches!(x.category, Category::NumericEdited | Category::AlphanumericEdited | Category::NationalEdited | Category::ExternalFloat);
            (x.category, x.digits, x.positions, x.scale, x.signed) == (y.category, y.digits, y.positions, y.scale, y.signed)
                && (!is_edited || written_out(&x.text) == written_out(&y.text))
        }
        (None, None) => true,
        _ => false,
    };
    let size = |i: &DataItem| i.layout.map(|l| l.size);
    let clauses = |i: &DataItem| (own_sign(i), i.blank_when_zero, i.justified);
    !a.is_group() && !b.is_group() && pictures && has_same_usage(a, b) && clauses(a) == clauses(b) && size(a) == size(b)
}

/// Whether the usages are the same: `BINARY-LONG SIGNED` is `BINARY-LONG`, and `BINARY-LONG UNSIGNED` another one (HRLHLHPDF40Q).
fn has_same_usage(a: &DataItem, b: &DataItem) -> bool {
    let native = |i: &DataItem| match &i.usage {
        Usage::Other(text) => i.layout.and_then(|l| i.usage.as_native(l.size)).map(|(_, signed)| (text.split_whitespace().next().unwrap_or_default().to_string(), signed)),
        _ => None,
    };
    a.usage == b.usage || native(a).is_some_and(|x| native(b) == Some(x))
}

/// Where the sign of an item is: SIGN of a group is for the signed numeric items in it (HRLHLHPDF40M).
pub(crate) fn own_sign(i: &DataItem) -> Option<crate::storage::Sign> {
    let is_signed = i.picture.as_ref().is_some_and(|p| p.signed && p.is_numeric());
    i.sign.filter(|_| is_signed || i.node.has_child("signClause"))
}

/// A picture with each symbol as often as `(n)` after it tells: `Z(3)9` is `ZZZ9`.
fn written_out(picture: &str) -> String {
    let mut out = String::new();
    let mut rest = picture;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        let times = rest.strip_prefix('(').and_then(|r| r.split_once(')')).and_then(|(n, after)| Some((n.trim().parse::<usize>().ok()?, after)));
        let (n, after) = times.unwrap_or((1, rest));
        out.extend(std::iter::repeat_n(c, n));
        rest = after;
    }
    out
}

/// Whether two items have the same data definition: groups if they have the same items in the same places, with the same
/// OCCURS. Names and level numbers do not count, nor the item of DEPENDING ON, and the class of object references only with `by_class`.
pub(crate) fn has_same_definition(model: &Model, a: (ProgramId, ItemId), b: (ProgramId, ItemId), by_class: bool) -> bool {
    let (x, y) = (&model.programs[a.0].items[a.1], &model.programs[b.0].items[b.1]);
    if !x.is_group() && !y.is_group() {
        return is_same(x, y) && (!by_class || x.usage != Usage::ObjectReference || classes::has_same_class(model, a, b));
    }
    let size = |i: &DataItem| i.layout.map(|l| l.size);
    // SYNCHRONIZED and REDEFINES are in the places.
    let place = |group: &DataItem, i: &DataItem| group.layout.zip(i.layout).and_then(|(g, l)| l.offset.checked_sub(g.offset));
    (x.national_group, x.bit_group) == (y.national_group, y.bit_group)
        && size(x) == size(y)
        && x.children.len() == y.children.len()
        && x.children.iter().zip(&y.children).all(|(&c, &d)| {
            let (p, q) = (&model.programs[a.0].items[c], &model.programs[b.0].items[d]);
            p.occurs == q.occurs && place(x, p) == place(y, q) && has_same_definition(model, (a.0, c), (b.0, d), by_class)
        })
}

/// Whether two prototypes of a name describe the same: the names of the parameters do not count, nor without `by_class` the classes
/// of those which are object references. The class of the item after RETURNING always does, as a CALL is compared with it.
fn is_alike(model: &Model, a: &Signature, b: &Signature, by_class: bool) -> bool {
    let is_described = |x: &Described, y: &Described, by_class: bool| match (x.what, y.what) {
        (What::Any, What::Any) => true,
        (What::Item(p, i), What::Item(q, j)) => has_same_definition(model, (p, i), (q, j), by_class),
        (What::Unknown, What::Unknown) => x.name == y.name,
        _ => false,
    };
    let returning = match (&a.returning, &b.returning) {
        (None, None) => true,
        (Some(x), Some(y)) => is_described(x, y, true),
        _ => false,
    };
    let convention = match (a.convention.number(), b.convention.number()) {
        (None, None) => a.convention.text() == b.convention.text(),
        (x, y) => x == y,
    };
    let parameters = a.parameters.iter().zip(&b.parameters);
    returning
        && convention
        && a.repeated == b.repeated
        && a.unknown == b.unknown
        && a.parameters.len() == b.parameters.len()
        && parameters.into_iter().all(|(x, y)| x.by_value == y.by_value && x.delimited == y.delimited && is_described(&x.described, &y.described, by_class))
}

/// COMP, BINARY, COMP-4, COMP-5 and COMP-X, which PROTOTYPE names (HRCDRHCDIR7K).
fn binary_of(item: &DataItem) -> Option<Binary> {
    let is_binary = matches!(item.usage, Usage::Binary | Usage::NativeBinary | Usage::CompX) && class_of(item) == Class::Numeric && !item.is_group();
    let (picture, layout) = (item.picture.as_ref().filter(|_| is_binary)?, item.layout?);
    Some(Binary { usage: item.usage.clone(), picture: picture.clone(), size: layout.size })
}

/// Whether both are binary and describe the same numbers but for their size and the order of their bytes.
fn is_binary_as(a: &DataItem, b: &DataItem) -> bool {
    match (binary_of(a), binary_of(b)) {
        (Some(x), Some(y)) => (x.picture.scale, x.picture.signed) == (y.picture.scale, y.picture.signed),
        _ => false,
    }
}

/// The programs of the source which have the name of a prototype, by PROGRAM-ID or ENTRY, and are not described as it: the
/// point UCA031. Where both are the same, nothing depends on it. Also which programs have a prototype with the call convention
/// 1024 ([`Program::has_first_prototype`]).
pub(crate) fn check_definitions(model: &mut Model) {
    let mut all: Vec<Signature> = (0..model.programs.len()).flat_map(|id| signatures(model, id)).collect();
    for (id, p) in model.programs.iter().enumerate().filter(|(_, p)| p.is_prototype() && !p.is_call_prototype()) {
        all.push(Signature { name: outside(p), ..signature_of_header(model, id) });
    }
    if all.is_empty() {
        return;
    }
    let is_first = |p: &Program| !p.is_prototype() && p.parent.is_none() && all.iter().any(|s| s.is_of(&outside(p), calls::open_capitals(p).as_deref()).contains(&true) && s.convention.number() == Some(1024));
    let first: Vec<ProgramId> = (0..model.programs.len()).filter(|&id| is_first(&model.programs[id])).collect();
    let mut refused = Vec::new();
    for (id, p) in model.programs.iter().enumerate().filter(|(_, p)| !p.is_prototype()) {
        for header in calls::headers(p, id).iter().filter(|h| !h.by_cics) {
            for s in all.iter().filter(|s| has_name_of(p, header, s)) {
                let Some(how) = differs(model, id, header, s) else { continue };
                let place = format!("{} is a program of this source and has a {} in it, which describes it otherwise: {how} (HRLHLHDPF602)", s.name, s.kind);
                if let Err(r) = registry().decide("UCA031", &p.settings.rules.unspecified).noted() {
                    refused.push((id, p.node.clone(), r.with(&place)));
                }
            }
        }
    }
    for (id, node, text) in refused {
        model.programs[id].refused.push((node, text));
    }
    for id in first {
        model.programs[id].has_first_prototype = true;
    }
}

/// Whether a prototype has the name of this header or ENTRY of the program `p`, by either reading. The letters of a contained program
/// never count (HRLHLHPDFX02).
fn has_name_of(p: &Program, header: &calls::Header, s: &Signature) -> bool {
    match p.parent {
        Some(_) => s.name.eq_ignore_ascii_case(&header.name),
        None => {
            let own = system_name(p, header.letters.clone());
            let in_capitals = calls::open_capitals(p).filter(|_| own == outside(p));
            s.is_of(&own, in_capitals.as_deref()).contains(&true)
        }
    }
}

/// How a program or an ENTRY of it is described otherwise than its prototype. What the prototype leaves open (ANY, REPEATED,
/// the length of a DELIMITED parameter) does not count, nor what is not known.
fn differs(model: &Model, id: ProgramId, header: &calls::Header, s: &Signature) -> Option<String> {
    let p = &model.programs[id];
    let parameters = header.parameters.as_ref().filter(|_| s.unknown.is_none())?;
    if s.repeated.is_none() && parameters.len() != s.parameters.len() {
        return Some(format!("it has {} parameters, and its prototype {}", parameters.len(), s.parameters.len()));
    }
    for (own, wanted) in parameters.iter().zip(&s.parameters) {
        let (name, to) = (name_of(&own.node), &wanted.described.name);
        if own.by_value != wanted.by_value {
            let how = |by_value: bool| if by_value { "BY VALUE" } else { "BY REFERENCE" };
            return Some(format!("its parameter {name} is {}, and {to} of the prototype {}", how(own.by_value), how(wanted.by_value)));
        }
        let (Some(item), What::Item(program, i)) = (own.item, wanted.described.what) else { continue };
        let (item, parameter) = (&p.items[item], &model.programs[program].items[i]);
        let is_text = class_of(item) == Class::Alphanumeric && class_of(parameter) == Class::Alphanumeric;
        let size = |i: &DataItem| i.layout.map(|l| l.total());
        if !(is_text && (wanted.delimited.is_some() || size(item) == size(parameter)) || !is_text && is_same(item, parameter)) {
            return Some(format!("its parameter {name} is not described as {to} of the prototype"));
        }
    }
    let division = p.node.child_named("programDefinition").and_then(|d| d.child_named("procedureDivision"));
    let own = division.and_then(|d| d.child_named("header")).filter(|_| system_name(p, header.letters.clone()) == outside(p))?;
    if own.has_child("returning") != s.returning.is_some() {
        return Some(format!("only {} has RETURNING", if s.returning.is_some() { "the prototype" } else { "the program" }));
    }
    let word = own.child_named("mnemonicName").map(|n| name_of(&n));
    let number = match &word {
        Some(word) => conventions_of(model, id).into_iter().find(|(n, _)| n == word).map(|(_, n)| n),
        None => Some(if p.settings_at(&own).default_returning_first == Some(true) { "1024" } else { "0" }.to_string()),
    };
    let number = number.filter(|n| s.convention.is(n) == Some(false))?;
    Some(format!("its call convention is {number}, and that of the prototype {}", s.convention.text()))
}

/// [MF] Whether a CALL has the call convention 1024, with which the item after RETURNING or GIVING is the first parameter,
/// BY REFERENCE (HHMXCHMIXL19 of Visual COBOL 11.0): that which its mnemonic name names (HRLHLHPDF804), else that of its
/// prototype (HRLHLHDPF602), else that of DEFAULTCALLS, which without a value is that of the header (HRCDRHCDIR2M). `None` for
/// a convention which is refused where the CALL is lowered.
pub(crate) fn returning_is_first(model: &Model, id: ProgramId, call: &Rc<Tree>) -> Option<bool> {
    let p = &model.programs[id];
    if !p.settings.passes_returning {
        return Some(false);
    }
    if let Some(own) = call.child_named("mnemonicName") {
        return names_first(model, id, &own);
    }
    if let Some(prototyped) = p.prototyped.get(&(Rc::as_ptr(call) as usize)) {
        return Some(prototyped.returning_is_first);
    }
    p.settings_at(call).default_returning_first.map_or_else(|| header_is_first(model, id), Some)
}

/// [MF] The same of the PROCEDURE DIVISION header of a program (HRLHLHDPF602).
pub(crate) fn header_is_first(model: &Model, id: ProgramId) -> Option<bool> {
    let p = &model.programs[id];
    if !p.settings.passes_returning {
        return Some(false);
    }
    let header = first_below(&p.node, "procedureDivision").and_then(|d| d.child_named("header"));
    let settings = header.as_ref().map_or(&*p.settings, |h| p.settings_at(h));
    match header.as_ref().and_then(|h| h.child_named("mnemonicName")) {
        Some(name) => names_first(model, id, &name),
        None => Some(settings.default_returning_first.unwrap_or(false)),
    }
}

fn names_first(model: &Model, id: ProgramId, name: &Rc<Tree>) -> Option<bool> {
    let word = name_of(name);
    let (_, number) = conventions_of(model, id).into_iter().find(|(n, _)| *n == word)?;
    call_convention_of_micro_focus(&number, &model.programs[id].settings.rules).ok()
}

/// How the CALL in which `node` is an argument uses it, if its call prototype tells how it is passed; `found`, which the
/// phrase before it tells, for anything else.
pub(crate) fn access(p: &Program, node: &Rc<Tree>, found: Access) -> Access {
    if p.prototyped.is_empty() || !matches!(found, Access::Any | Access::Read) {
        return found;
    }
    let mut at = node.clone();
    while !at.is_node_named("arg") {
        const VALUES: [&str; 6] = ["subscript", "referenceModifier", "function", "functionWithoutKeyword", "addressOf", "arithmeticExpression"];
        if VALUES.iter().any(|v| at.is_node_named(v)) || at.is_node_named("statement") {
            return found;
        }
        let Some(parent) = at.parent() else { return found };
        at = parent;
    }
    let using = at.parent().and_then(|group| group.parent());
    let Some((using, call)) = using.and_then(|u| u.parent().map(|c| (u, c))) else { return found };
    let Some(prototyped) = p.prototyped.get(&(Rc::as_ptr(&call) as usize)) else { return found };
    let place = written(&using).iter().position(|w| Rc::ptr_eq(&w.node, &at));
    match place.and_then(|i| prototyped.arguments.get(i)).map(Derived::effective) {
        Some(Passing::Reference) => Access::Any,
        Some(Passing::Content | Passing::Value) => Access::Read,
        None => found,
    }
}

#[cfg(test)]
mod tests {
    use super::{length_of_part, literal_text, written_out, Given};

    /// The literals of HRLHLHCLANU014F001 and HRLHLHCLANU014F002, by which a CALL is compared with its prototype.
    #[test]
    fn literals_as_arguments_hrlhlhclanu014f001() {
        let text_of = |t: &str, n_is_dbcs: bool| match literal_text(t, n_is_dbcs) {
            Given::Text { least, is_exact } => Some((least, is_exact)),
            _ => None,
        };
        let text = |t: &str| text_of(t, true);
        assert_eq!(text("\"Hello\""), Some((5, true)));
        assert_eq!(text("'it''s'"), Some((4, true)));
        assert_eq!(text("X\"0D0A\""), Some((2, true)));
        // An odd number of digits has a zero before them; a control literal has one character for each escape sequence
        // (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0).
        assert_eq!(text("X\"142\""), Some((2, true)));
        assert_eq!(text("c\"a\\n\\\"\""), Some((3, true)));
        assert!(matches!(literal_text("C\"\\q\"", true), Given::Unknown));
        assert_eq!(text("Z\"ab\""), Some((3, true)));
        assert_eq!(text("\"日本\""), Some((2, false)));
        assert!(matches!(literal_text("99", true), Given::Number { is_integer: true }));
        assert!(matches!(literal_text("-9.5", true), Given::Number { is_integer: false }));
        assert!(matches!(literal_text("A + 1", true), Given::Unknown));
        // DBCS literals (HRLHLHDBCS01S014), and national ones with NSYMBOL"NATIONAL" (HRCDRHCDIR8A).
        assert_eq!(text("N\"日本\""), Some((4, true)));
        for n_is_dbcs in [true, false] {
            assert_eq!(text_of("G\"日本\"", n_is_dbcs), Some((4, true)));
        }
        for literal in ["N\"ab\"", "NX\"0041\""] {
            assert!(matches!(literal_text(literal, false), Given::National), "{literal}");
        }
        for literal in ["NX\"8140\"", "GX\"8140\""] {
            assert!(matches!(literal_text(literal, true), Given::Unknown), "{literal}");
        }
    }

    /// Reference modification (HRLHLHCLANU045F005): what is computed has at least 1 character.
    #[test]
    fn lengths_of_parts_hrlhlhclanu045f005() {
        assert_eq!(length_of_part(Some(2), Some(Some(3)), (Some(9), true)), (Some(3), true));
        assert_eq!(length_of_part(Some(2), Some(Some(3)), (Some(9), false)), (Some(3), true));
        assert_eq!(length_of_part(None, Some(Some(3)), (Some(9), false)), (Some(3), true));
        assert_eq!(length_of_part(Some(2), None, (Some(9), true)), (Some(8), true));
        assert_eq!(length_of_part(Some(2), None, (Some(9), false)), (Some(8), false));
        for (start, length) in [(None, Some(None)), (Some(2), Some(None)), (None, None)] {
            assert_eq!(length_of_part(start, length, (Some(9), true)), (Some(1), false), "{start:?} {length:?}");
        }
        assert_eq!(length_of_part(Some(9), None, (Some(4), false)), (Some(1), false));
    }

    #[test]
    fn pictures_written_out() {
        assert_eq!(written_out("Z(3)9.99"), "ZZZ9.99");
        assert_eq!(written_out("X(2)/X"), "XX/X");
    }
}
