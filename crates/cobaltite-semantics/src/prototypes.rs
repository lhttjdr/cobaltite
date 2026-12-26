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
//! - PROTOTYPE"RELAXED", the default, is followed (HRCDRHCDIR7K): binary items BY VALUE and after RETURNING can have another size
//!   than in the prototype, and are cut or extended to it. NORMAL and STRICT are refused with the directives.
//!
//! The other points: UCA031 (a program with the name of a prototype which is not described as it), UCA032 (several
//! prototypes of one name which do not describe the same), UCA033 (a prototype after another source unit), UCA034 (parameters of a class the rules do
//! not name), UCA035 (a numeric literal for a numeric parameter other than a binary integer BY VALUE), UCA036 (DELIMITED of
//! nothing but spaces, asked where the CALL is lowered) and UCA037 (`CALL literal` of a program prototype, IS PROTOTYPE).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::call_convention_of_micro_focus;
use cobaltite_rules::unspecified::{registry, Decision, Policy};

use crate::calls::{self, Passing};
use crate::syntax::{all_below, first_below, is_copied, is_unit, name_of, text_of};
use crate::{Access, Category, DataItem, Definition, ItemId, Model, Picture, Program, ProgramId, Target, Usage};

/// What a CALL takes from the prototype of the name it calls.
#[derive(Clone, Debug)]
pub struct Prototyped {
    /// The name, in upper case.
    pub name: String,
    /// Whether the call convention of the prototype has bit 10, 1024: that of a CALL which names none.
    pub returning_is_first: bool,
    /// For each argument, in order.
    pub arguments: Vec<Derived>,
    /// Of a binary item after RETURNING which is not described as that of the prototype: what that one is.
    pub returning: Option<Binary>,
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
}

impl Derived {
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

/// A call prototype: that of a program, or of one of its ENTRY statements.
struct Signature {
    /// In upper case.
    name: String,
    parameters: Vec<Parameter>,
    /// REPEATED: how often the last parameter can be there.
    repeated: Option<(u64, Option<u64>)>,
    returning: Option<Described>,
    convention: Convention,
    /// What it has which is not followed here.
    unknown: Option<String>,
}

struct Parameter {
    described: Described,
    by_value: bool,
    delimited: Option<Delimited>,
}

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

/// The name by which a CALL has a program, in upper case: that of PROGRAM-ID, without its quotes if it is a literal.
fn called(p: &Program) -> String {
    calls::unquoted(&p.name).unwrap_or_else(|| p.name.to_uppercase())
}

/// The prototypes of the program and of the ENTRY statements of a call prototype.
fn signatures(model: &Model, id: ProgramId) -> Vec<Signature> {
    let p = &model.programs[id];
    let Some(definition) = p.node.child_named("callPrototypeDefinition").filter(|_| p.is_call_prototype()) else { return Vec::new() };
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
    let mut convention = Convention::Default(p.settings.default_returning_first.unwrap_or(false));
    let mut out = Vec::new();
    if let Some(header) = definition.child_named("procedureDivision").and_then(|d| d.child_named("header")) {
        if let Some(name) = header.child_named("mnemonicName") {
            convention = named(&name);
        }
        out.push(of_header(called(p), &header, convention.clone(), &described));
    }
    for entry in all_below(&definition, "entryStatement") {
        let Some(name) = entry.child_named("literal").and_then(|l| calls::unquoted(&text_of(&l))) else { continue };
        let own = entry.child_named("mnemonicName").map_or_else(|| convention.clone(), |n| named(&n));
        out.push(of_entry(name, &entry, own, &described));
    }
    out
}

fn of_header(name: String, header: &Rc<Tree>, convention: Convention, described: &dyn Fn(&Rc<Tree>) -> Described) -> Signature {
    let mut s = Signature { name, parameters: Vec::new(), repeated: None, returning: None, convention, unknown: None };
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
                s.repeated = Some(range_of(&group.children_named("integer")));
                continue;
            }
            _ => {
                s.unknown = Some(text_of(group));
                continue;
            }
        };
        for a in group.children().iter().filter(|c| c.is_node()) {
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
            let words: Vec<String> = a.child_tokens().iter().map(|t| t.text().trim().to_ascii_uppercase()).collect();
            let has = |word: &str| words.iter().any(|w| w == word);
            let delimited = has("DELIMITED").then(|| if has("SIZE") { Delimited::BySize } else { Delimited::AfterText });
            s.parameters.push(Parameter { described, by_value, delimited });
        }
    }
}

/// The nodes and words of ENTRY are in one row: `ENTRY mnemonic-name literal USING BY VALUE A B DELIMITED BY SIZE ANY REPEATED
/// 1 TO 3 RETURNING C` (HRLHLHPDF902).
fn of_entry(name: String, entry: &Rc<Tree>, convention: Convention, described: &dyn Fn(&Rc<Tree>) -> Described) -> Signature {
    let mut s = Signature { name, parameters: Vec::new(), repeated: None, returning: None, convention, unknown: None };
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

/// Checks the place of each prototype, and each `CALL literal` against the prototype of that name.
pub(crate) fn check(model: &mut Model) {
    places(model);
    let all: Vec<Signature> = (0..model.programs.len()).flat_map(|id| signatures(model, id)).collect();
    let described = program_prototypes(model);
    if all.is_empty() && described.is_empty() {
        return;
    }
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        if p.is_prototype() {
            continue;
        }
        let policy = &p.settings.rules.unspecified;
        let checker = Checker { model, id, targets: calls::resolved(p) };
        let (mut refused, mut taken) = (Vec::new(), HashMap::new());
        let mut calls = Vec::new();
        calls_of(&p.node, &mut calls);
        for call in calls {
            let Some(name) = checker.called(&call) else { continue };
            let found: Vec<&Signature> = all.iter().filter(|s| s.name == name).collect();
            let Some(&signature) = found.first() else {
                if described.contains(&name) {
                    let place = format!(
                        "CALL of the literal {name} without AS, while {name} is only a program prototype in this source (IS PROTOTYPE), which a CALL uses \
                         by AS and the Repository paragraph; the check of a CALL with a literal names only the programs with EXTERNAL (HRLHLHPDF804)"
                    );
                    if let Err(r) = registry().decide("UCA037", policy).noted() {
                        refused.push((call.clone(), r.with(&place)));
                    }
                }
                continue;
            };
            // Those which describe the same, as of a copybook which is copied twice, count as one: whichever of them the CALL
            // follows, it is executed in the same way.
            if found.iter().any(|other| !is_alike(checker.model, signature, other)) {
                let place = format!(
                    "CALL of {name}, which {} call prototypes in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way (HRLHLHDPF602, HRLHLHPDF902)",
                    found.len()
                );
                if let Err(r) = registry().decide("UCA032", policy).noted() {
                    refused.push((call.clone(), r.with(&place)));
                    continue;
                }
            }
            let (prototyped, findings) = checker.compare(&call, signature);
            let mut is_followed = true;
            for f in findings {
                let Some(code) = f.code else {
                    refused.push((f.node, f.text));
                    continue;
                };
                match code.decide(policy).noted() {
                    Ok(_) => is_followed &= code != Point::Mismatch,
                    Err(r) => refused.push((f.node, r.with(&f.text))),
                }
            }
            if is_followed {
                taken.insert(Rc::as_ptr(&call) as usize, prototyped);
            }
        }
        let p = &mut model.programs[id];
        p.refused.extend(refused);
        p.prototyped = taken;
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

/// The names which only program prototypes (IS PROTOTYPE) of the source have, also by AS literal.
fn program_prototypes(model: &Model) -> Vec<String> {
    let mut out = Vec::new();
    for p in model.programs.iter().filter(|p| p.is_prototype() && !p.is_call_prototype()) {
        out.push(called(p));
        let id = first_below(&p.node, "programPrototypeIdParagraph");
        out.extend(id.and_then(|i| i.child_named("literal")).and_then(|l| calls::unquoted(&text_of(&l))));
    }
    out.retain(|name| !model.programs.iter().any(|p| !p.is_prototype() && called(p) == *name));
    out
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
    /// SIZE.
    size: Option<u64>,
}

impl Checker<'_> {
    /// The name which a CALL gives by a literal, or by a constant of level 78, which stands for one, in upper case. `None`
    /// for `CALL ... AS`, which names its prototype itself.
    fn called(&self, call: &Rc<Tree>) -> Option<String> {
        if call.has_child("programPrototypeName") {
            return None;
        }
        let name = call.child_named("programName").filter(|n| !n.has_child("concatenatedLiteral"))?;
        if let Some(literal) = name.child_named("alphanumericLiteral") {
            return calls::unquoted(&text_of(&literal));
        }
        match calls::named(&self.targets, &name.child_named("identifier")?)?.1 {
            Target { program, definition: Definition::Constant(i) } => calls::unquoted(&self.model.programs[program].constants[i].value),
            _ => None,
        }
    }

    fn item(&self, program: ProgramId, item: ItemId) -> &DataItem {
        &self.model.programs[program].items[item]
    }

    /// Whether two items, each with its program, have the same data definition.
    fn is_same(&self, a: (ProgramId, ItemId), b: (ProgramId, ItemId)) -> bool {
        has_same_definition(self.model, a, b)
    }

    /// What `call` takes from its prototype, and what does not fit it.
    fn compare(&self, call: &Rc<Tree>, s: &Signature) -> (Prototyped, Vec<Finding>) {
        let mut out = Vec::new();
        let name = &s.name;
        if let Some(what) = &s.unknown {
            out.push(Finding { node: call.clone(), code: None, text: format!("not supported: CALL of {name}, as its call prototype has {what}, which is not followed yet") });
        }
        let returning_is_first = self.convention(call, s, &mut out);
        let arguments = match call.child_named("using") {
            None => Vec::new(),
            Some(using) => {
                // Of a copybook which was not read: how many arguments there are is not known.
                if using.children_named("copyStatement").iter().any(|c| !is_copied(c)) {
                    out.push(Finding {
                        node: using.clone(),
                        code: None,
                        text: format!("not supported: COPY among the arguments of a CALL of {name}, which has a call prototype, as the copybook was not read"),
                    });
                    return (Prototyped { name: name.clone(), returning_is_first, arguments: Vec::new(), returning: None }, out);
                }
                written(&using)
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
                out.push(mismatch(call, name, format!("it has {given} arguments, but its prototype has {wanted}"), Some(message)));
            }
        }
        let mut derived = Vec::new();
        for (i, a) in arguments.iter().enumerate() {
            let parameter = s.parameters.get(i).or_else(|| s.parameters.last().filter(|_| s.repeated.is_some()));
            derived.push(match parameter {
                Some(p) => self.argument(a, p, name, &mut out),
                None => Derived { passing: a.phrase.unwrap_or(Passing::Reference), delimited: None, size: None, binary: None },
            });
        }
        let returning = if s.unknown.is_none() { self.returning(call, s, &mut out) } else { None };
        (Prototyped { name: name.clone(), returning_is_first, arguments: derived, returning }, out)
    }

    /// "If a call convention is specified in the CALL statement, it must match that specified (implicitly or explicitly) in
    /// the prototype. If no call convention is specified in the CALL statement, the call convention specified (implicitly
    /// or explicitly) in the prototype is used" (HRLHLHDPF602): whether that is 1024.
    fn convention(&self, call: &Rc<Tree>, s: &Signature, out: &mut Vec<Finding>) -> bool {
        if let Some(own) = call.child_named("mnemonicName") {
            let word = name_of(&own);
            // A name which is none of CALL-CONVENTION is refused where the CALL is lowered.
            let number = conventions_of(self.model, self.id).into_iter().find(|(n, _)| *n == word).map(|(_, n)| n);
            if number.is_some_and(|n| s.convention.is(&n) == Some(false)) {
                out.push(mismatch(&own, &s.name, format!("its call convention is {word}, but that of its prototype is {}", s.convention.text()), Some("1056")));
            }
            return false;
        }
        let first = match &s.convention {
            Convention::Default(first) => Ok(*first),
            Convention::Named(name, None) => Err(format!("{name} of the call prototype of {}, which is not a mnemonic name of CALL-CONVENTION in its SPECIAL-NAMES paragraph (HRLHLHPDF205)", s.name)),
            Convention::Named(name, Some(number)) => call_convention_of_micro_focus(number, &self.model.programs[self.id].settings.rules)
                .map_err(|why| format!("CALL-CONVENTION {number} IS {name} of the call prototype of {}, {why}", s.name)),
        };
        first.unwrap_or_else(|why| {
            out.push(Finding { node: call.clone(), code: None, text: format!("not supported: {why}") });
            false
        })
    }

    /// How an argument is passed for a parameter of the prototype of `name`.
    fn argument(&self, a: &Written, p: &Parameter, name: &str, out: &mut Vec<Finding>) -> Derived {
        let text = text_of(&a.node);
        let to = &p.described.name;
        if let Some(phrase) = a.phrase.filter(|&phrase| (phrase == Passing::Value) != p.by_value) {
            let (own, wanted) = match phrase {
                Passing::Value => ("BY VALUE", "BY REFERENCE"),
                Passing::Content => ("BY CONTENT", "BY VALUE"),
                Passing::Reference => ("BY REFERENCE", "BY VALUE"),
            };
            out.push(mismatch(&a.node, name, format!("{text} is passed {own}, but the parameter {to} of its prototype is {wanted}"), Some("1057")));
        }
        let passing = match a.phrase {
            _ if p.by_value => Passing::Value,
            Some(Passing::Content) => Passing::Content,
            _ => Passing::Reference,
        };
        let mut derived = Derived { passing, delimited: None, size: None, binary: None };
        // "It is identical to BY VALUE 0 but is subject to the type checking of call prototypes as a BY REFERENCE
        // parameter" (HRLHLHPDF804).
        if a.node.has_child("omitted") {
            if p.by_value && a.phrase.is_none_or(|phrase| phrase == Passing::Value) {
                out.push(mismatch(&a.node, name, format!("OMITTED is a parameter BY REFERENCE (HRLHLHPDF804), but the parameter {to} of its prototype is BY VALUE"), Some("1057")));
            }
            return derived;
        }
        let unknown = |what: &str| Finding { node: a.node.clone(), code: None, text: format!("not supported: {text} as an argument of CALL of {name}, which has a call prototype, as {what}") };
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
                out.push(mismatch(&a.node, name, format!("the parameter {to} of its prototype is DELIMITED, but not alphanumeric"), Some("1060")));
                return derived;
            }
            if p.by_value {
                out.push(unknown(&format!("the parameter {to} is DELIMITED and BY VALUE")));
                return derived;
            }
            derived.delimited = p.delimited;
        }
        let given = self.given(&a.node);
        if let Given::Unknown = given {
            out.push(unknown(&format!("what it is described as is not known here, to compare it with the parameter {to}")));
            return derived;
        }
        let other = |why: &str| mismatch(&a.node, name, format!("{text} is not described as the parameter {to} of its prototype: {why}"), Some("1059"));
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
                match (least, parameter.layout.map(|l| l.total())) {
                    (Some(own), Some(wanted)) if own >= wanted => {}
                    (Some(own), Some(wanted)) if is_exact => {
                        out.push(mismatch(&a.node, name, format!("{text} has {own} bytes, fewer than the {wanted} of the parameter {to} of its prototype"), Some("1964")));
                    }
                    _ => out.push(unknown(&format!("it is not known before the run whether it is at least as long as the parameter {to} (HRLHLHDPF602)"))),
                }
            }
            // "If the parameter in the prototype is of class numeric, or it is a pointer or index data-item, then the parameter
            // in the CALL must have the same data definition."
            Class::Numeric => match given {
                Given::Item { program, item, is_part: false, .. } if self.is_same((program, item), described) => {}
                // PROTOTYPE"RELAXED" (HRCDRHCDIR7K): binary items BY VALUE only have to be binary; a value which is too large is cut.
                Given::Item { program, item, is_part: false, .. } if p.by_value && is_binary_as(self.item(program, item), parameter) => {
                    derived.binary = binary_of(parameter);
                }
                Given::Item { .. } => out.push(other("a numeric parameter needs the same data definition")),
                Given::Number { .. } | Given::Zero | Given::Length => {
                    let is_integer = !matches!(given, Given::Number { is_integer: false });
                    let size = binary_of(parameter).filter(|b| b.picture.scale == 0 && is_integer && p.by_value).map(|b| b.size);
                    match size {
                        // "by value 99 size 2" for PIC 9(4) COMP-5 (HRLHLHEXAM02, example 4).
                        Some(size) if a.size.is_none_or(|own| own == size) => derived.size = Some(size),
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
                        "{text} is an argument of CALL of {name} for the parameter {to} of its prototype, which is neither numeric, alphanumeric, a pointer nor an index \
                         data item, and is described otherwise: the rules of prototypes do not name its class (HRLHLHDPF602, HRLHLHCLANU034)"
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
                out.push(mismatch(&giving, name, format!("it has {}, but its prototype has no RETURNING", text_of(&giving)), None));
                return None;
            }
            (None, Some(wanted)) => {
                out.push(mismatch(call, name, format!("it has no RETURNING, but its prototype has {} after RETURNING", wanted.name), None));
                return None;
            }
            (Some(giving), Some(wanted)) => (giving, wanted),
        };
        let given = self.given(&giving);
        let (What::Item(program, item), false) = (wanted.what, matches!(given, Given::Unknown)) else {
            out.push(Finding { node: giving.clone(), code: None, text: format!("not supported: {} of a CALL of {name}, which has a call prototype, as the description of the item is not known here", text_of(&giving)) });
            return None;
        };
        let (described, parameter) = ((program, item), self.item(program, item));
        match given {
            Given::Item { program, item, is_part: false, .. } if self.is_same((program, item), described) => {}
            Given::Item { program, item, is_part: false, .. } if is_binary_as(self.item(program, item), parameter) => return binary_of(parameter),
            Given::Address if parameter.usage == Usage::Pointer => {}
            _ => out.push(mismatch(&giving, name, format!("the item of {} is not described as {} after RETURNING of its prototype", text_of(&giving), wanted.name), None)),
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
        let text = text_of(part);
        let inside = text.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).and_then(|t| t.split_once(':'));
        let (start, length) = inside.map_or(("", None), |(start, length)| (start.trim(), Some(length.trim()).filter(|l| !l.is_empty())));
        let start = self.known_number(part, start);
        let length = length.map(|l| self.known_number(part, l));
        let (characters, is_exact) = length_of_part(start, length, (whole.map(|w| w / width), is_exact));
        (characters.map(|n| n * width), is_exact)
    }

    /// The value of an integer or of a constant of level 78, which stands for one, in a reference modification.
    fn known_number(&self, part: &Rc<Tree>, text: &str) -> Option<u64> {
        if let Ok(n) = text.parse() {
            return Some(n);
        }
        // Only where the name is the whole of the expression.
        let expression = all_below(part, "arithmeticExpression").into_iter().find(|e| text_of(e).trim() == text)?;
        match calls::named(&self.targets, &expression)? {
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
        if COMPUTED.iter().any(|n| first_below(&identifier, n).is_some()) {
            return Given::Unknown;
        }
        match calls::named(&self.targets, &identifier) {
            Some((_, Target { program, definition: Definition::Item(i) })) => {
                let p = &self.model.programs[program];
                let whole = (least_length(p, i, first_below(&identifier, "subscript").is_some()), !calls::varies(p, i));
                let part = first_below(&identifier, "referenceModifier").map(|part| self.length_of_part(&part, &p.items[i], whole));
                let (least, is_exact) = part.unwrap_or(whole);
                Given::Item { program, item: i, least, is_exact, is_part: part.is_some() }
            }
            Some((_, Target { program, definition: Definition::Constant(i) })) => literal_text(&self.model.programs[program].constants[i].value),
            Some((_, Target { definition: Definition::Index(_), .. })) => Given::Index,
            _ => Given::Unknown,
        }
    }

    fn literal(&self, literal: &Rc<Tree>) -> Given {
        let more = literal.children_named("concatenatedLiteral");
        if more.is_empty() {
            return match first_below(literal, "figurativeConstant") {
                Some(f) if matches!(name_of(&f).as_str(), "ZERO" | "ZEROS" | "ZEROES") => Given::Zero,
                // "Literal-3, literal-4 and literal-5 cannot be figurative constants" (HRLHLHPDF804).
                Some(_) => Given::Unknown,
                None => literal_text(&text_of(literal)),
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
            match literal_text(&of_constant.unwrap_or_else(|| text_of(&piece))) {
                Given::Text { least, is_exact } => (sum, all_exact) = (sum + least, all_exact && is_exact),
                Given::National => return Given::National,
                _ => return Given::Unknown,
            }
        }
        Given::Text { least: sum, is_exact: all_exact }
    }
}

/// An error of the compiler, with the number of its message (the book of messages of Visual COBOL 12.0) if a page has one.
fn mismatch(node: &Rc<Tree>, name: &str, what: String, message: Option<&str>) -> Finding {
    let message = message.map(|m| format!("COBCH{m}, ")).unwrap_or_default();
    Finding { node: node.clone(), code: Some(Point::Mismatch), text: format!("the CALL of {name} does not fit its call prototype: {what} ({message}HRLHLHDPF602)") }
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
        for a in group.children().iter().filter(|c| c.is_node()) {
            if a.is_node_named("arg") {
                out.push(Written { node: a.clone(), phrase: phrase.take(), size: None });
            } else if let (Some(size), Some(last)) = (a.child_named("sizeIs"), out.last_mut()) {
                last.size = size.child_named("integer").and_then(|n| text_of(&n).trim().parse().ok());
            }
        }
    }
    out
}

/// What the source text of one literal is.
fn literal_text(text: &str) -> Given {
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
        "" => Given::Text { least: characters, is_exact: inner.is_ascii() },
        "Z" => Given::Text { least: characters + 1, is_exact: inner.is_ascii() },
        "X" => Given::Text { least: characters / 2, is_exact: true },
        "H" => Given::Number { is_integer: true },
        "N" | "G" | "NX" | "GX" => Given::National,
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
            let most = child.occurs.map_or(1, |o| o.max.unwrap_or(1));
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
        return if item.national_group { Class::Other } else { Class::Alphanumeric };
    }
    match &item.usage {
        u if u.is_pointer() => return Class::Pointer,
        Usage::Index => return Class::Index,
        Usage::Float | Usage::Double => return Class::Numeric,
        Usage::ObjectReference | Usage::Bit => return Class::Other,
        _ => {}
    }
    let Some(picture) = &item.picture else {
        let is_native = item.layout.is_some_and(|l| item.usage.as_native(l.size).is_some());
        return if is_native || matches!(item.usage, Usage::Binary | Usage::NativeBinary | Usage::CompX | Usage::Packed) { Class::Numeric } else { Class::Other };
    };
    match picture.category {
        // The clause makes it numeric edited (HRLHLHPDF404).
        Category::Numeric if item.blank_when_zero => Class::Alphanumeric,
        Category::Numeric | Category::ExternalFloat => Class::Numeric,
        // PIC X(n) COMP-X and COMP-5 are binary numbers.
        Category::Alphanumeric if matches!(item.usage, Usage::NativeBinary | Usage::CompX) => Class::Numeric,
        Category::Alphanumeric | Category::AlphanumericEdited | Category::NumericEdited | Category::Dbcs => Class::Alphanumeric,
        Category::Alphabetic | Category::National | Category::NationalEdited | Category::Boolean => Class::Other,
    }
}

/// Whether two elementary items have the same data definition.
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
    let clauses = |i: &DataItem| (i.sign, i.blank_when_zero, i.justified);
    !a.is_group() && !b.is_group() && pictures && a.usage == b.usage && clauses(a) == clauses(b) && size(a) == size(b)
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
/// OCCURS. Names and level numbers do not count, nor the item of DEPENDING ON.
fn has_same_definition(model: &Model, a: (ProgramId, ItemId), b: (ProgramId, ItemId)) -> bool {
    let (x, y) = (&model.programs[a.0].items[a.1], &model.programs[b.0].items[b.1]);
    if !x.is_group() && !y.is_group() {
        return is_same(x, y);
    }
    let size = |i: &DataItem| i.layout.map(|l| l.size);
    // SYNCHRONIZED and REDEFINES are in the places.
    let place = |group: &DataItem, i: &DataItem| group.layout.zip(i.layout).and_then(|(g, l)| l.offset.checked_sub(g.offset));
    x.national_group == y.national_group
        && size(x) == size(y)
        && x.children.len() == y.children.len()
        && x.children.iter().zip(&y.children).all(|(&c, &d)| {
            let (p, q) = (&model.programs[a.0].items[c], &model.programs[b.0].items[d]);
            p.occurs == q.occurs && place(x, p) == place(y, q) && has_same_definition(model, (a.0, c), (b.0, d))
        })
}

/// Whether two prototypes of a name describe the same: the names of the parameters do not count.
fn is_alike(model: &Model, a: &Signature, b: &Signature) -> bool {
    let is_described = |x: &Described, y: &Described| match (x.what, y.what) {
        (What::Any, What::Any) => true,
        (What::Item(p, i), What::Item(q, j)) => has_same_definition(model, (p, i), (q, j)),
        (What::Unknown, What::Unknown) => x.name == y.name,
        _ => false,
    };
    let returning = match (&a.returning, &b.returning) {
        (None, None) => true,
        (Some(x), Some(y)) => is_described(x, y),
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
        && parameters.into_iter().all(|(x, y)| x.by_value == y.by_value && x.delimited == y.delimited && is_described(&x.described, &y.described))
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
/// point UCA031. Where both are the same, nothing depends on it.
pub(crate) fn check_definitions(model: &mut Model) {
    let all: Vec<Signature> = (0..model.programs.len()).flat_map(|id| signatures(model, id)).collect();
    if all.is_empty() {
        return;
    }
    let mut refused = Vec::new();
    for (id, p) in model.programs.iter().enumerate().filter(|(_, p)| !p.is_prototype()) {
        for header in calls::headers(p).iter().filter(|h| !h.by_cics) {
            for s in all.iter().filter(|s| s.name == header.name.to_uppercase()) {
                let Some(how) = differs(model, id, header, s) else { continue };
                let place = format!("{} is a program of this source and has a call prototype in it, which describes it otherwise: {how} (HRLHLHDPF602)", s.name);
                if let Err(r) = registry().decide("UCA031", &p.settings.rules.unspecified).noted() {
                    refused.push((id, p.node.clone(), r.with(&place)));
                }
            }
        }
    }
    for (id, node, text) in refused {
        model.programs[id].refused.push((node, text));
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
    let own = division.and_then(|d| d.child_named("header")).filter(|_| header.name.to_uppercase() == called(p))?;
    if own.has_child("returning") != s.returning.is_some() {
        return Some(format!("only {} has RETURNING", if s.returning.is_some() { "the prototype" } else { "the program" }));
    }
    let word = own.child_named("mnemonicName").map(|n| name_of(&n));
    let number = match &word {
        Some(word) => conventions_of(model, id).into_iter().find(|(n, _)| n == word).map(|(_, n)| n),
        None => Some(if p.settings.default_returning_first == Some(true) { "1024" } else { "0" }.to_string()),
    };
    let number = number.filter(|n| s.convention.is(n) == Some(false))?;
    Some(format!("its call convention is {number}, and that of the prototype {}", s.convention.text()))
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
        let text = |t: &str| match literal_text(t) {
            Given::Text { least, is_exact } => Some((least, is_exact)),
            _ => None,
        };
        assert_eq!(text("\"Hello\""), Some((5, true)));
        assert_eq!(text("'it''s'"), Some((4, true)));
        assert_eq!(text("X\"0D0A\""), Some((2, true)));
        assert_eq!(text("Z\"ab\""), Some((3, true)));
        assert_eq!(text("\"日本\""), Some((2, false)));
        assert!(matches!(literal_text("99"), Given::Number { is_integer: true }));
        assert!(matches!(literal_text("-9.5"), Given::Number { is_integer: false }));
        assert!(matches!(literal_text("N\"ab\""), Given::National));
        assert!(matches!(literal_text("A + 1"), Given::Unknown));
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
