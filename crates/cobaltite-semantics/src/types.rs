//! Sixth pass: whether statements can do what they do with items of these
//! types, and whether constants fit.
//!
//! What the dialect rejects is a problem. Where the rules do not tell, it is a
//! remark, as is what compiles but loses a part of a constant. That an item may
//! have a value which does not fit another one is not reported, as nearly
//! every program would be full of it.
//!
//! What can be moved and compared is in the rules of each compiler, see
//! `cobaltite-rules`.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::{ItemKind, StringOperands, UsageSize};

use crate::calls::{varies, Form, Passing};
use crate::moves::InTable;
use crate::picture::Category;
use crate::syntax::*;
use crate::texts_as_numbers::{characters_of, not_an_integer, refusal, text_as_number, Receiver, TextAsNumber, SIGNED_EDITED_VALUE};
use crate::uses::keywords_before;
use crate::*;
use crate::ids;

/// What an operand holds.
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Group,
    Alphabetic,
    Alphanumeric,
    AlphanumericEdited,
    Numeric(Numeric),
    Float,
    NumericEdited,
    National,
    Pointer,
    Index,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Numeric {
    form: Form,
    scale: i32,
    signed: bool,
    /// The digits before the decimal point.
    digits: i32,
    /// For binary ones, which may hold more than their picture says.
    bytes: Option<u64>,
    /// COMP-5
    native: bool,
}

/// An item, or a part of it.
#[derive(Clone, Debug)]
struct Operand {
    /// As it is written.
    text: String,
    kind: Kind,
    /// How many characters it has, if that is always the same.
    length: Option<u64>,
    justified: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Literal {
    /// `None` if we cannot tell what its characters are.
    Text(Option<String>),
    /// ALL and a text.
    Repeated(Option<String>),
    Number(Constant),
    Zero,
    /// SPACE, HIGH-VALUE, LOW-VALUE or QUOTE.
    Figurative,
}

#[derive(Clone, Debug, PartialEq)]
struct Constant {
    negative: bool,
    /// Without leading zeros.
    whole: String,
    /// Without trailing zeros.
    fraction: String,
    /// How many digits are written before the decimal point.
    written: usize,
}

/// A nonnumeric literal which a MOVE sends.
struct Sent {
    /// As the source has it, or the value of the constant.
    written: String,
    text: Vec<u8>,
    is_all: bool,
}

/// What cannot be kept of a constant.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lost {
    Sign,
    Decimals,
    Digits,
}

pub(crate) fn check(model: &mut Model) {
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        let resolved = |r: &Reference| match r.outcome {
            Outcome::Resolved(t) => Some((Rc::as_ptr(&r.node), t)),
            _ => None,
        };
        let targets = p.references.iter().filter_map(resolved).collect();
        let mut c =
            Checker { model, id, targets, issues: Vec::new(), seen: HashSet::new(), comma: p.pictures.decimal_point_is_comma, rules: &p.settings.rules, locals: HashMap::new() };
        c.section_headers(p);
        c.values(p);
        c.procedures(&p.node);
        let issues = c.issues;
        model.programs[id].issues.extend(issues);
    }
}

/// Why a MOVE of an argument `arg` of a CALL in program `id` to an item of another program is an error, by the rules of a MOVE
/// statement in `id`: [MF] CALL ... AS moves it into what is described as the parameter (HRLHLHPDF620S005).
pub(crate) fn why_not_moved(model: &Model, id: ProgramId, targets: &HashMap<*const Tree, Target>, arg: &Rc<Tree>, to: (ProgramId, ItemId)) -> Option<String> {
    let (p, owner) = (&model.programs[id], &model.programs[to.0]);
    let item = &owner.items[to.1];
    let kind = kind(item, owner.stays_characters(to.1))?;
    let to = Operand { text: item.name.clone().unwrap_or_default(), length: length(owner, to.1, &kind), justified: item.justified, kind };
    let comma = p.pictures.decimal_point_is_comma;
    let mut c = Checker { model, id, targets: targets.clone(), issues: Vec::new(), seen: HashSet::new(), comma, rules: &p.settings.rules, locals: HashMap::new() };
    if let Some(from) = arg.child_named("identifier").and_then(|n| c.operand(&n)) {
        c.move_item(arg, &from, &to, None);
    } else if let Some(node) = arg.child_named("literal") {
        let l = literal(&node, comma)?;
        c.move_literal(arg, &text_of(&node), &l, &to, None);
    }
    c.issues.into_iter().find(|i| i.certainty == Certainty::Sure).map(|i| i.text)
}

/// A type of a parameter, of a returning item, or of a DECLARE local.
#[derive(Clone)]
struct TypedKind {
    kind: Kind,
    length: Option<u64>,
    /// The TYPEDEF, if the type is one.
    typedef_of: Option<(ProgramId, ItemId)>,
}

/// A parameter of a parameterized section (GUID-5F718DAC of Visual COBOL 9.0) or its RETURNING
/// item.
#[derive(Clone)]
struct SectionParameter {
    name: String,
    name_node: Rc<Tree>,
    passing: Passing,
    default: Option<Rc<Tree>>,
    ty: Option<TypedKind>,
}

#[derive(Clone)]
struct SectionSignature {
    params: Vec<SectionParameter>,
    returning: Option<SectionParameter>,
}

/// A local of the current block: a parameter, RETURNING item or DECLARE.
#[derive(Clone)]
struct Local {
    name: String,
    ty: TypedKind,
}

/// One argument of a call of a parameterized section.
struct SectionArgument {
    node: Rc<Tree>,
    value: Rc<Tree>,
    passing: Passing,
}

struct Checker<'a> {
    model: &'a Model,
    id: ProgramId,
    targets: HashMap<*const Tree, Target>,
    issues: Vec<Issue>,
    seen: HashSet<(*const Tree, String)>,
    /// DECIMAL-POINT IS COMMA
    comma: bool,
    rules: &'a Rules,
    /// Those of the block we are in: parameters of the section, its RETURNING item, and DECLARE.
    locals: HashMap<String, Local>,
}

impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Kind::Group => "a group",
            Kind::Alphabetic => "alphabetic",
            Kind::Alphanumeric => "alphanumeric",
            Kind::AlphanumericEdited => "alphanumeric-edited",
            Kind::Numeric(_) => "numeric",
            Kind::Float => "floating point",
            Kind::NumericEdited => "numeric-edited",
            Kind::National => "national",
            Kind::Pointer => "a pointer",
            Kind::Index => "an index",
        }
    }

    /// For the table of MOVE.
    fn in_table(&self) -> InTable {
        InTable { kind: self.in_rules(), name: self.name(), sent: described(self) }
    }

    fn is_number(&self) -> bool {
        matches!(self, Kind::Numeric(_) | Kind::Float)
    }

    fn is_integer(&self) -> bool {
        match self {
            Kind::Numeric(n) => n.scale <= 0,
            Kind::Index => true,
            _ => false,
        }
    }

    /// Whether arithmetic can use it.
    fn is_calculable(&self) -> bool {
        self.is_number() || *self == Kind::Index
    }

    /// As the rules call it.
    fn in_rules(&self) -> ItemKind {
        match self {
            Kind::Group => ItemKind::Group,
            Kind::Alphabetic => ItemKind::Alphabetic,
            Kind::Alphanumeric => ItemKind::Alphanumeric,
            Kind::AlphanumericEdited => ItemKind::AlphanumericEdited,
            Kind::Numeric(n) => match (n.form, n.scale > 0) {
                (Form::Display, false) => ItemKind::Integer,
                (Form::Display, true) => ItemKind::Decimal,
                (_, false) => ItemKind::ComputationalInteger,
                (_, true) => ItemKind::ComputationalDecimal,
            },
            Kind::Float => ItemKind::FloatingPoint,
            Kind::NumericEdited => ItemKind::NumericEdited,
            Kind::National => ItemKind::National,
            Kind::Pointer => ItemKind::Pointer,
            Kind::Index => ItemKind::Index,
        }
    }
}

impl Literal {
    fn is_number(&self) -> bool {
        matches!(self, Literal::Number(_) | Literal::Zero)
    }
}

impl Constant {
    fn parse(text: &str, point: char) -> Option<Constant> {
        let digits = text.trim_start_matches(['+', '-']).trim();
        let (whole, fraction) = digits.split_once(point).unwrap_or((digits, ""));
        let are_digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
        if !are_digits(whole) || !are_digits(fraction) || whole.is_empty() && fraction.is_empty() {
            return None;
        }
        Some(Constant {
            negative: text.starts_with('-'),
            whole: whole.trim_start_matches('0').to_string(),
            fraction: fraction.trim_end_matches('0').to_string(),
            written: whole.len(),
        })
    }

    fn lost_in(&self, n: &Numeric) -> Option<Lost> {
        let is_zero = self.whole.is_empty() && self.fraction.is_empty();
        if self.negative && !n.signed && !is_zero {
            return Some(Lost::Sign);
        }
        if n.scale >= 0 && self.fraction.len() as i32 > n.scale {
            return Some(Lost::Decimals);
        }
        let is_too_big = match (n.form, n.bytes) {
            (Form::Binary, Some(bytes @ 1..=8)) if n.scale >= 0 => {
                let zeros = "0".repeat(n.scale as usize - self.fraction.len());
                let value = format!("0{}{}{zeros}", self.whole, self.fraction).parse::<u128>().unwrap_or(u128::MAX);
                let limit = 1u128 << (bytes * 8 - u64::from(n.signed));
                // The lowest one has no positive counterpart.
                value > limit - u128::from(!self.negative)
            }
            (Form::Binary, _) => false,
            _ => self.whole.len() as i32 > n.digits.max(0),
        };
        is_too_big.then_some(Lost::Digits)
    }
}

impl Checker<'_> {
    /// Whether a MOVE is possible; `None` if the rules do not tell.
    fn can_move(&self, from: &Kind, to: &Kind) -> Option<bool> {
        self.rules.moves.get(from.in_rules(), to.in_rules())
    }

    fn report(&mut self, certainty: Certainty, id: &'static str, node: &Rc<Tree>, text: String) {
        if self.seen.insert((Rc::as_ptr(node), text.clone())) {
            self.issues.push(Issue { id, certainty, text, node: node.clone() });
        }
    }

    // -- parameterized sections ----------------------------------------------

    /// A TYPEDEF with this name, before this point in the same source file.
    fn typedef_called(&self, name: &str) -> Option<(ProgramId, ItemId)> {
        let is_type = |p: &Program, i: ItemId| p.items[i].is_type() && p.items[i].name.as_deref() == Some(name);
        let mut found = Vec::new();
        let p = &self.model.programs[self.id];
        for i in 0..p.items.len() {
            if is_type(p, i) {
                found.push((self.id, i));
            }
        }
        for program in 0..self.id {
            let p = &self.model.programs[program];
            for i in 0..p.items.len() {
                if is_type(p, i) {
                    found.push((program, i));
                }
            }
        }
        match found.as_slice() {
            [one] => Some(*one),
            _ => None,
        }
    }

    /// The kind and length of the type of a parameter, of a RETURNING item or of a DECLARE
    /// (HRLHLHPDF601 of Visual COBOL 9.0, GUID-E7356F19).
    fn typed_kind(&self, node: &Rc<Tree>) -> Option<TypedKind> {
        let name = name_of(node);
        let first = name.split_whitespace().next()?;
        if matches!(first, "FLOAT" | "FLOAT-SHORT" | "FLOAT-LONG" | "DOUBLE") {
            return Some(TypedKind { kind: Kind::Float, length: None, typedef_of: None });
        }
        if matches!(first, "POINTER" | "PROCEDURE-POINTER") {
            return Some(TypedKind { kind: Kind::Pointer, length: None, typedef_of: None });
        }
        if let Some(UsageSize::Bytes(bytes)) = self.rules.storage.usage(first) {
            let usage = Usage::Other(name.clone());
            if let Some((digits, signed)) = usage.as_native(*bytes) {
                return Some(TypedKind {
                    kind: Kind::Numeric(Numeric { form: Form::Binary, scale: 0, signed, digits: digits as i32, bytes: Some(*bytes), native: true }),
                    length: None,
                    typedef_of: None,
                });
            }
        }
        let (program, item) = self.typedef_called(&name)?;
        let p = &self.model.programs[program];
        let kind = kind(&p.items[item], p.stays_characters(item))?;
        let length = length(p, item, &kind);
        Some(TypedKind { kind, length, typedef_of: Some((program, item)) })
    }

    /// What the header of a parameterized section declares (GUID-5F718DAC and HRLHLHPDF601 of
    /// Visual COBOL 9.0).
    fn section_signature(&self, section: &Rc<Tree>) -> Option<SectionSignature> {
        let header = section.child_named("sectionParameters")?;
        let mut params = Vec::new();
        let mut returning: Option<SectionParameter> = None;
        let mut after_returning = false;
        let mut ret_name: Option<Rc<Tree>> = None;
        let mut ret_type: Option<Rc<Tree>> = None;
        for c in header.children() {
            if c.is_token() {
                if let Some(t) = c.token() {
                    if t.text().trim().eq_ignore_ascii_case("RETURNING") {
                        after_returning = true;
                    }
                }
                continue;
            }
            if c.is_node_named("sectionParameter") {
                let mut name_node = None;
                let mut type_node = None;
                let mut default = None;
                let mut passing = Passing::Value;
                for ch in c.children() {
                    if ch.is_token() {
                        if let Some(t) = ch.token() {
                            let word = t.text().trim();
                            if word.eq_ignore_ascii_case("REFERENCE") {
                                passing = Passing::Reference;
                            } else if word.eq_ignore_ascii_case("VALUE") {
                                passing = Passing::Value;
                            }
                        }
                    } else if ch.is_node_named("dataName") {
                        if name_node.is_none() {
                            name_node = Some(ch);
                        }
                    } else if ch.is_node_named("typeName") {
                        if type_node.is_none() {
                            type_node = Some(ch);
                        }
                    } else {
                        default = Some(ch);
                    }
                }
                if let Some(n) = name_node {
                    params.push(SectionParameter {
                        name: name_of(&n),
                        name_node: n,
                        passing,
                        default,
                        ty: type_node.as_ref().and_then(|t| self.typed_kind(t)),
                    });
                }
            } else if after_returning {
                if c.is_node_named("dataName") && ret_name.is_none() {
                    ret_name = Some(c);
                } else if c.is_node_named("typeName") && ret_type.is_none() {
                    ret_type = Some(c);
                }
            }
        }
        if let Some(n) = ret_name {
            returning = Some(SectionParameter {
                name: name_of(&n),
                name_node: n,
                passing: Passing::Value,
                default: None,
                ty: ret_type.as_ref().and_then(|t| self.typed_kind(t)),
            });
        }
        Some(SectionSignature { params, returning })
    }

    /// Those of the parameters and RETURNING item which are known in the section.
    fn locals_of_section(&self, sig: &SectionSignature) -> HashMap<String, Local> {
        let mut out = HashMap::new();
        for p in &sig.params {
            if let Some(ty) = &p.ty {
                out.insert(p.name.clone(), Local { name: p.name.clone(), ty: ty.clone() });
            }
        }
        if let Some(r) = &sig.returning {
            if let Some(ty) = &r.ty {
                out.insert(r.name.clone(), Local { name: r.name.clone(), ty: ty.clone() });
            }
        }
        out
    }

    /// What the header of each parameterized section says about its parameters.
    fn section_headers(&mut self, p: &Program) {
        for proc in &p.procedures {
            if !proc.is_section {
                continue;
            }
            let Some(sig) = self.section_signature(&proc.node) else { continue };
            let mut optional: Option<&SectionParameter> = None;
            for param in &sig.params {
                if param.default.is_some() {
                    if optional.is_none() {
                        optional = Some(param);
                    }
                    if param.passing != Passing::Value {
                        let text = format!("{} has a default value, so it must be BY VALUE", param.name);
                        self.report(Certainty::Sure, ids::SECTIONS_DEFAULT_BY_VALUE, &param.name_node, text);
                    }
                } else if let Some(prev) = optional {
                    let text = format!("{} has no default value, so it cannot come after {}, which has one", param.name, prev.name);
                    self.report(Certainty::Sure, ids::SECTIONS_DEFAULT_ORDER, &param.name_node, text);
                }
            }
            for param in &sig.params {
                let (Some(default), Some(ty)) = (&param.default, &param.ty) else { continue };
                if let Sole::Literal(l) = self.sole(default) {
                    let to = Operand { text: param.name.clone(), kind: ty.kind.clone(), length: ty.length, justified: false };
                    self.move_literal(default, &text_of(default), &l, &to, None);
                }
            }
        }
    }

    // -- operands ------------------------------------------------------------

    /// The definition a node names, and the node of the name.
    fn target(&self, node: &Rc<Tree>) -> Option<(Target, Rc<Tree>)> {
        let mut at = node.clone();
        loop {
            if let Some(&t) = self.targets.get(&Rc::as_ptr(&at)) {
                return Some((t, at));
            }
            // Others, such as functions, LENGTH OF and ADDRESS OF, are not the item.
            const NAMES: [&str; 4] = ["identifier", "identifier_format2", "qualifiedDataName", "dataName"];
            if !NAMES.iter().any(|n| at.is_node_named(n)) {
                return None;
            }
            at = NAMES.iter().find_map(|n| at.child_named(n))?;
        }
    }

    /// The local of the current block which the node names, if it is not qualified or subscripted.
    fn local_of(&self, node: &Rc<Tree>) -> Option<&Local> {
        // ADDRESS OF one is an address, not the item.
        if node.is_node_named("addressOf") || node.is_node_named("dataAddressIdentifier") {
            return None;
        }
        if first_below(node, "qualifier").is_some()
            || first_below(node, "subscript").is_some()
            || has_part(node)
        {
            return None;
        }
        let name_node = if node.is_node_named("dataName") { node.clone() } else { first_below(node, "dataName")? };
        self.locals.get(&name_of(&name_node))
    }

    fn operand(&self, node: &Rc<Tree>) -> Option<Operand> {
        if let Some(local) = self.local_of(node) {
            return Some(Operand { text: local.name.clone(), kind: local.ty.kind.clone(), length: local.ty.length, justified: false });
        }
        let (target, _) = self.target(node)?;
        let text = text_of(node);
        let p = &self.model.programs[target.program];
        let i = match target.definition {
            Definition::Item(i) => i,
            Definition::Index(_) => return Some(Operand { text, kind: Kind::Index, length: None, justified: false }),
            Definition::Procedure(i) => {
                if target.program == self.id {
                    let sig = self.section_signature(&p.procedures[i].node)?;
                    let ty = sig.returning?.ty?;
                    return Some(Operand { text, kind: ty.kind, length: ty.length, justified: false });
                }
                return None;
            }
            _ => return None,
        };
        let kind = kind(&p.items[i], p.stays_characters(i))?;
        if let Some(part) = own_part(node) {
            let kind = if kind == Kind::National { kind } else { Kind::Alphanumeric };
            let length = part.children_named("arithmeticExpression").get(1).and_then(integer);
            return Some(Operand { text, kind, length, justified: false });
        }
        Some(Operand { text, length: length(p, i, &kind), justified: p.items[i].justified, kind })
    }

    /// The item or the literal which is all there is in a node.
    fn sole(&self, node: &Rc<Tree>) -> Sole {
        if node.is_node_named("literal") {
            return literal(node, self.comma).map_or(Sole::Other, Sole::Literal);
        }
        if let Some(o) = self.operand(node) {
            return Sole::Item(o);
        }
        let nodes: Vec<Rc<Tree>> = node.children().into_iter().filter(|c| c.is_node()).collect();
        match nodes.as_slice() {
            [one] if !has_own_text(node) => self.sole(one),
            _ => Sole::Other,
        }
    }

    // -- the data division ---------------------------------------------------

    fn values(&mut self, p: &Program) {
        for (i, item) in p.items.iter().enumerate() {
            let Some(kind) = kind(item, p.stays_characters(i)) else { continue };
            let Some(clause) = first_below(&item.node, "valueClause") else { continue };
            let name = item.name.clone().unwrap_or_else(|| "FILLER".into());
            let to = Operand { text: name, length: length(p, i, &kind), justified: item.justified, kind };
            for node in clause.children_named("literal") {
                self.signed_edited_value(&node, &text_of(&node), &to.kind);
                let Some(l) = literal(&node, self.comma) else { continue };
                self.value(&node, &l, &to);
            }
            for node in clause.children_named("constant") {
                let value = node.children().into_iter().find(|c| c.is_node()).and_then(|n| self.constant(&n).map(|(value, _)| value.to_string()));
                self.signed_edited_value(&node, &value.unwrap_or_default(), &to.kind);
            }
        }
        for entry in all_below(&p.node, "reportGroupDescriptionEntry") {
            let picture = entry.child_named("pictureClause").and_then(|c| c.children().into_iter().find(|c| c.is_node()));
            let picture = picture.and_then(|n| crate::Picture::parse(&crate::picture::string_of(&n, &p.pictures, &|_| None), &p.pictures).ok());
            let literal = entry.child_named("reportSectionValueClause").and_then(|c| c.child_named("literal"));
            if let (Some(node), true) = (literal, picture.is_some_and(|p| p.category == Category::NumericEdited)) {
                self.signed_edited_value(&node, &text_of(&node), &Kind::NumericEdited);
            }
        }
        for c in &p.conditions {
            let item = &p.items[c.item];
            let Some(clause) = first_below(&c.node, "valueClause") else { continue };
            // An undefined name is reported where names are looked up.
            for node in clause.children_named("constant") {
                let named = node.children().into_iter().find(|c| c.is_node()).and_then(|n| self.target(&n));
                if named.is_some_and(|(t, _)| matches!(t.definition, Definition::Item(_))) {
                    let text = format!("{} is no literal nor constant, which a VALUE clause needs", text_of(&node));
                    self.report(Certainty::Sure, ids::VALUE_NO_LITERAL, &node, text);
                }
            }
            let Some(kind) = kind(item, p.stays_characters(c.item)) else { continue };
            let is_range = says(&clause, "THRU") || says(&clause, "THROUGH");
            let of = item.name.clone().unwrap_or_else(|| "FILLER".into());
            let length = length(p, c.item, &kind);
            let comma = self.comma;
            for node in clause.children_named("literal") {
                self.signed_edited_value(&node, &text_of(&node), &kind);
            }
            // [MF] A constant is as its literal (HRLHLHCLANU014F005).
            let mut constants = Vec::new();
            for node in clause.children_named("constant") {
                let Some((value, entry)) = node.children().into_iter().find(|c| c.is_node()).and_then(|n| self.constant(&n)) else { continue };
                let (value, literal) = (value.to_string(), first_below(entry, "literal").filter(|l| text_of(l).trim() == value.trim()));
                self.signed_edited_value(&node, &value, &kind);
                let known = match literal {
                    Some(l) => literals(&l, comma),
                    None => Constant::parse(&value, '.').map(|n| vec![(value.clone(), Literal::Number(n))]).unwrap_or_default(),
                };
                constants.extend(known.into_iter().map(|l| (node.clone(), l)));
            }
            let all = clause.children_named("literal").into_iter();
            for (node, (what, l)) in all.flat_map(|n| literals(&n, comma).into_iter().map(move |l| (n.clone(), l))).chain(constants) {
                let is_possible = match (&l, &kind) {
                    (Literal::Figurative | Literal::Text(_) | Literal::Repeated(_), Kind::Numeric(_)) => {
                        let text = format!("{of} is numeric, but {what}, a value of {}, is not a number", c.name);
                        self.report(Certainty::Sure, ids::VALUE_NOT_A_NUMBER, &node, text);
                        continue;
                    }
                    _ => is_range || can_be(&l, &kind, length),
                };
                if !is_possible {
                    self.report(Certainty::Remark, crate::remarks::IMPOSSIBLE_VALUE, &node, format!("{of} cannot have the value {what} of {}", c.name));
                }
            }
        }
    }

    /// [MF] "If a signed numeric literal is specified, the subject of the entry must be a signed numeric data item" (HRLHLHPDF40R).
    /// `value`: the literal, or that of the constant which `node` names.
    fn signed_edited_value(&mut self, node: &Rc<Tree>, value: &str, kind: &Kind) {
        if self.rules.moved_edited_values == Some(true) && *kind == Kind::NumericEdited && value.starts_with(['+', '-']) {
            self.report(Certainty::Sure, ids::VALUE_UNSIGNED, node, SIGNED_EDITED_VALUE.into());
        }
    }

    fn value(&mut self, node: &Rc<Tree>, l: &Literal, to: &Operand) {
        let what = text_of(node);
        match (l, &to.kind) {
            (Literal::Number(c), Kind::Numeric(n)) => match c.lost_in(n) {
                Some(Lost::Sign) => {
                    self.report(Certainty::Sure, ids::VALUE_UNSIGNED, node, format!("{} is not signed, so its VALUE cannot be {what}", to.text));
                }
                Some(lost) => self.loses(node, &what, lost, to),
                None => {}
            },
            (Literal::Number(_), Kind::NumericEdited) => match self.rules.numbers_for_edited {
                Some(true) => {}
                Some(false) => {
                    self.report(Certainty::Sure, ids::VALUE_EDITED, node, format!("{} is numeric-edited, so its VALUE cannot be the number {what}", to.text));
                }
                None => {
                    let text = format!("Not all compilers can use {what} as VALUE of {}, which is numeric-edited", to.text);
                    self.report(Certainty::Remark, crate::remarks::NOT_ALL_COMPILERS, node, text);
                }
            },
            (Literal::Zero, Kind::Alphabetic) => {
                self.report(Certainty::Sure, ids::VALUE_ALPHABETIC, node, format!("{} is alphabetic, so its VALUE cannot be {what}", to.text));
            }
            (Literal::Figurative | Literal::Text(_) | Literal::Repeated(_), Kind::Numeric(_)) => {
                let is_space = *l == Literal::Figurative && what.to_uppercase().contains("SPACE");
                let certainty = if is_space { Certainty::Sure } else { Certainty::Remark };
                self.report(certainty, id_of(certainty, ids::VALUE_NOT_A_NUMBER, crate::remarks::NOT_A_NUMBER), node, format!("{} is numeric, but its VALUE {what} is not a number", to.text));
            }
            (Literal::Text(Some(t)), _) => self.too_long(node, &what, t, to),
            _ => {}
        }
    }

    fn loses(&mut self, node: &Rc<Tree>, what: &str, lost: Lost, to: &Operand) {
        let lost = match lost {
            Lost::Sign => "its sign",
            Lost::Decimals => "decimals",
            Lost::Digits => "leading digits",
        };
        self.report(Certainty::Remark, crate::remarks::TRUNCATED, node, format!("{what} loses {lost} in {}", to.text));
    }

    fn too_long(&mut self, node: &Rc<Tree>, what: &str, text: &str, to: &Operand) {
        let Some(n) = to.length.filter(|_| !to.kind.is_number()) else { return };
        let chars: Vec<char> = text.chars().collect();
        let Some(over) = chars.len().checked_sub(n as usize) else { return };
        let lost = if to.justified { &chars[..over] } else { &chars[n as usize..] };
        if lost.iter().any(|&c| c != ' ') {
            let text = format!("{what} does not fit in {}, which has {}", to.text, characters(n));
            self.report(Certainty::Remark, crate::remarks::TRUNCATED, node, text);
        }
    }

    // -- the procedure division ----------------------------------------------

    /// Those of the program itself, not of those it contains.
    fn procedures(&mut self, node: &Rc<Tree>) {
        for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
            if c.is_node_named("procedureDivision") {
                self.walk(c);
            } else {
                self.procedures(c);
            }
        }
    }

    fn walk(&mut self, node: &Rc<Tree>) {
        for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
            match c.name().unwrap_or_default() {
                // Parameters and the RETURNING item are known in their section
                // (GUID-5F718DAC of Visual COBOL 9.0).
                "section" | "declarativeSection" => {
                    let own = match self.section_signature(c) {
                        Some(sig) => self.locals_of_section(&sig),
                        None => HashMap::new(),
                    };
                    let outer = std::mem::replace(&mut self.locals, own);
                    self.walk(c);
                    self.locals = outer;
                    continue;
                }
                // A paragraph is a block, which ends what DECLARE declares in it
                // (GUID-E7356F19 of Enterprise Developer 9.0).
                "paragraph" => {
                    let outer = self.locals.clone();
                    self.walk(c);
                    self.locals = outer;
                    continue;
                }
                // What DECLARE declares is known from there on in the block.
                "declareStatement" => {
                    if let Some(type_node) = c.child_named("typeName") {
                        if let Some(ty) = self.typed_kind(&type_node) {
                            if let Some((program, item)) = ty.typedef_of {
                                if self.model.programs[program].items[item].is_group() {
                                    let typedef = self.typedef_name((program, item));
                                    let text = format!("{typedef} is a group TYPEDEF, so it cannot be the type of a local item");
                                    self.report(Certainty::Sure, ids::TYPES_GROUP_LOCAL, &type_node, text);
                                }
                            }
                            for d in c.children_named("dataName") {
                                let name = name_of(&d);
                                if !name.is_empty() {
                                    self.locals.insert(name.clone(), Local { name, ty: ty.clone() });
                                }
                            }
                        }
                    }
                    self.walk(c);
                    continue;
                }
                "moveStatement" => self.move_statement(c),
                "readStatement" | "returnStatement" => self.into(c),
                "writeStatement" | "rewriteStatement" | "releaseStatement" => self.from(c),
                "initializeStatement" => self.initialize(c),
                "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" => self.arithmetic(c),
                "computeStatement" => c.children_named("qualifiedDataName").iter().for_each(|to| self.result(to, true)),
                "arithmeticExpression" => self.expression(c),
                "qualifiedDataName" => self.subscripts(c),
                "referenceModifier" => self.part(c),
                "performStatement" => self.perform(c),
                "dependingOn" if node.is_node_named("goToStatement") => {
                    c.children_named("identifier").iter().for_each(|i| self.integer(i));
                }
                "relationCondition" => self.relation(c),
                "inspectStatement" => self.inspect(c),
                "stringStatement" => self.string(c),
                "unstringStatement" => self.unstring(c),
                "setStatement" => self.set(c),
                "function" | "functionWithoutKeyword" => self.function(c),
                _ => {}
            }
            self.walk(c);
        }
    }

    fn move_statement(&mut self, s: &Rc<Tree>) {
        if s.has_child("corresponding") {
            return;
        }
        let receivers: Vec<(Rc<Tree>, Operand)> =
            s.children_named("identifier").into_iter().filter_map(|n| self.operand(&n).map(|o| (n, o))).collect();
        if let Some(sent) = s.child_named("literal").or_else(|| s.child_named("sending")?.child_named("identifier")) {
            self.moved(&sent, receivers, None);
        }
    }

    /// FROM of WRITE, REWRITE and RELEASE is the MOVE of its operand to the record (Enterprise COBOL 6.5 Language Reference, pp. 443, 445 and 487;
    /// HRLHLHPDFC0E, HRLHLHPDFB05, HRLHLHPDFB03; X3.23-1985 VII-48, VII-53, XI-13), and what cannot be moved is told as of a MOVE. Of a dialect which has no
    /// rule `files.into-with-varying` nothing is told, as of INTO.
    fn from(&mut self, s: &Rc<Tree>) {
        if self.rules.run.into_with_varying.is_none() {
            return;
        }
        let record = s.child_named("recordName").and_then(|n| n.child_named("identifier"));
        let (Some(sent), Some(record)) = (crate::into::from_phrase(s), record) else { return };
        // A group move is one of an item. A constant of level 78 has the node of a name too, and goes through the MOVE, as `run` moves it.
        if crate::into::is_group_from(&self.model.programs[self.id], s) && self.operand(&sent).is_some() {
            return;
        }
        let Some(to) = self.operand(&record) else { return };
        self.moved(&sent, vec![(record, to)], Some(s));
    }

    /// [MF] Whether only one of the two is a pointer, which MOVE does not take: "the other operands of the MOVE statement must also be
    /// pointer data items or ADDRESS OF operands or, in the case of the sending item, NULL" (HRLHLHPDFA02 of Enterprise Developer 2.1). Of an
    /// index something else is told.
    fn is_no_address_beside_one(&self, from: &Kind, to: &Kind) -> bool {
        let is_pointer = |k: &Kind| *k == Kind::Pointer;
        crate::pointer_coercion::moves_as_set(self.settings()) && is_pointer(from) != is_pointer(to) && *from != Kind::Index && *to != Kind::Index
    }

    /// The MOVE of `sent`, an identifier or a literal, to the receivers. `from`: the statement of which it is FROM.
    fn moved(&mut self, sent: &Rc<Tree>, receivers: Vec<(Rc<Tree>, Operand)>, from: Option<&Rc<Tree>>) {
        if let Some(item) = Some(sent).filter(|n| n.is_node_named("identifier")).and_then(|n| self.operand(n)) {
            for (node, to) in receivers {
                let how = from.map(|s| crate::into::as_from(s, remedy_of_from(&item.kind, &to.kind)));
                let is_possible = if self.is_no_address_beside_one(&item.kind, &to.kind) { Some(false) } else { self.can_move(&item.kind, &to.kind) };
                self.tell_move(is_possible, &node, &item, &to, how.as_deref());
            }
            return;
        }
        // Neither SET nor another statement: "An index-name or an index data item may not be specified" (HRLHLHPDFA02).
        if self.rules.run.surroundings == Some(cobaltite_rules::Surroundings::MicroFocus) {
            for (at, to) in receivers.iter().filter(|(_, to)| to.kind == Kind::Index) {
                let text = format!("{} is an index, which cannot be an operand of MOVE, only of SET (HRLHLHPDFA02)", to.text.to_uppercase());
                self.report(Certainty::Sure, ids::MOVES_KINDS, at, text);
            }
        }
        let characters = if self.settings().texts_are_integers() { self.nonnumeric(sent) } else { None };
        let l = Some(sent).filter(|n| n.is_node_named("literal")).and_then(|n| literal(n, self.comma));
        for (at, to) in receivers {
            if characters.as_ref().is_some_and(|c| self.text_to_number(&at, c, &to)) {
                continue;
            }
            if let Some(l) = &l {
                // A literal with decimals has no remedy with PICTURE X (files.md, the table of the words of FROM).
                let has_decimals = matches!(l, Literal::Number(c) if !c.fraction.is_empty());
                let remedy = if to.kind == Kind::Alphabetic && !has_decimals { crate::into::Remedy::RecordOfCharacters } else { crate::into::Remedy::None };
                let how = from.map(|s| crate::into::as_from(s, remedy));
                if matches!(l, Literal::Number(_) | Literal::Zero) && to.kind == Kind::Pointer && crate::pointer_coercion::moves_as_set(self.settings()) {
                    self.report(Certainty::Sure, ids::MOVES_LITERAL, &at, not_to_pointer(&text_of(sent), &to.text, how.as_deref().unwrap_or_default()));
                    continue;
                }
                self.move_literal(&at, &text_of(sent), l, &to, how.as_deref());
            }
        }
    }

    /// [MF] REPLACING NUMERIC or NUMERIC-EDITED DATA BY a nonnumeric literal: a MOVE of it to each such item (HRLHLHPDF90B),
    /// of which the same is told as of a MOVE (HRLHLHPDFA02). The items are those which the lowering takes.
    fn initialize(&mut self, s: &Rc<Tree>) {
        let Some(replacing) = s.child_named("replacing").filter(|_| self.settings().texts_are_integers()) else { return };
        let of_category = |n: &Rc<Tree>| n.child_named("categoryName").map(|c| text_of(&c).to_uppercase());
        let entries: Vec<_> = replacing
            .children_named("entry")
            .into_iter()
            .filter_map(|e| {
                let value = e.child_named("literal").or_else(|| e.child_named("identifier"))?;
                let sent = self.nonnumeric(&value);
                Some((of_category(&e)?, value, sent))
            })
            .collect();
        let (by_value, fillers) = (s.child_named("toValue").and_then(|v| of_category(&v)), s.has_child("withFiller"));
        let model = self.model;
        for t in s.children_named("identifier") {
            // A part is refused with REPLACING.
            let Some((target, _)) = self.target(&t).filter(|_| !has_part(&t)) else { continue };
            let Definition::Item(first) = target.definition else { continue };
            let program = &model.programs[target.program];
            let mut waiting = vec![first];
            while let Some(i) = waiting.pop() {
                let item = &program.items[i];
                if item.is_group() {
                    waiting.extend(item.children.iter().rev().filter(|&&c| {
                        let child = &program.items[c];
                        child.redefines.is_none() && child.usage != Usage::Index && (child.name.is_some() || child.is_group() || fillers)
                    }));
                    continue;
                }
                // It keeps the value of its type, whatever the phrase (HRLHLHPDF90B).
                if item.keeps_constant {
                    continue;
                }
                let Some(kind) = kind(item, program.stays_characters(i)) else { continue };
                let category = match kind {
                    Kind::Numeric(_) => "NUMERIC",
                    Kind::NumericEdited => "NUMERIC-EDITED",
                    _ => continue,
                };
                // The VALUE phrase comes first (HRLHLHPDF90B).
                if item.value.is_some() && by_value.as_deref().is_some_and(|c| c == "ALL" || c == category) {
                    continue;
                }
                let Some((_, at, Some(sent))) = entries.iter().find(|e| e.0 == category) else { continue };
                let name = item.name.clone().unwrap_or_else(|| "FILLER".to_string());
                let to = Operand { text: name.clone(), length: length(program, i, &kind), justified: item.justified, kind };
                self.text_to_number_named(at, sent, &to, &name);
            }
        }
    }

    fn settings(&self) -> &Settings {
        &self.model.programs[self.id].settings
    }

    /// The source text of the value of the constant which a node names, and its entry.
    fn constant(&self, node: &Rc<Tree>) -> Option<(&str, &Rc<Tree>)> {
        let (target, _) = self.target(node)?;
        let Definition::Constant(c) = target.definition else { return None };
        let constant = &self.model.programs[target.program].constants[c];
        constant.unknown.is_none().then_some((constant.value.as_str(), &constant.node))
    }

    /// The nonnumeric literal which a node is, or that of the level 78 constant which it names.
    fn nonnumeric(&self, node: &Rc<Tree>) -> Option<Sent> {
        if node.is_node_named("literal") {
            return self.characters(node).map(|(text, is_all)| Sent { written: text_of(node), text, is_all });
        }
        let (value, entry) = self.constant(node)?;
        // Of a concatenation expression, whose parts are in its entry.
        let joined = first_below(entry, "literal").filter(|l| l.has_child("concatenatedLiteral"));
        let (text, is_all) = joined.map_or_else(|| characters_of(value, self.settings()), |l| self.characters(&l))?;
        Some(Sent { written: value.to_string(), text, is_all })
    }

    /// The characters of a nonnumeric literal or concatenation expression, and whether it is ALL with one.
    fn characters(&self, l: &Rc<Tree>) -> Option<(Vec<u8>, bool)> {
        if !l.has_child("concatenatedLiteral") {
            return characters_of(&text_of(l), self.settings());
        }
        let mut joined = Vec::new();
        for part in l.children().iter().filter(|c| c.is_node()) {
            let part = if part.is_node_named("concatenatedLiteral") { part.children().into_iter().find(|c| c.is_node())? } else { part.clone() };
            let text = text_of(&part);
            match text.to_uppercase().as_str() {
                // One character each: the class of the result is all that counts.
                "ZERO" | "ZEROS" | "ZEROES" => joined.push(b'0'),
                "SPACE" | "SPACES" => joined.push(b' '),
                "QUOTE" | "QUOTES" => joined.push(b'"'),
                "HIGH-VALUE" | "HIGH-VALUES" | "LOW-VALUE" | "LOW-VALUES" => joined.push(0),
                _ => {
                    let inner = if part.is_node_named("constant") { part.children().into_iter().find(|c| c.is_node())? } else { part.clone() };
                    let value = self.constant(&inner).map(|(value, _)| value.to_string());
                    joined.extend(characters_of(&value.unwrap_or(text), self.settings()).filter(|(_, is_all)| !is_all)?.0);
                }
            }
        }
        Some((joined, false))
    }

    /// [MF] A nonnumeric literal which is moved to a number or a numeric-edited item, as the lowering has it
    /// ([`crate::texts_as_numbers`]). Whether something was reported.
    fn text_to_number(&mut self, at: &Rc<Tree>, sent: &Sent, to: &Operand) -> bool {
        // As the lowering calls it.
        let name = self.target(at).and_then(|(t, _)| match t.definition {
            Definition::Item(i) => self.model.programs[t.program].items[i].name.clone(),
            _ => None,
        });
        self.text_to_number_named(at, sent, to, &name.unwrap_or_else(|| to.text.to_uppercase()))
    }

    /// The same with the name of the item, told at the node `at`.
    fn text_to_number_named(&mut self, at: &Rc<Tree>, sent: &Sent, to: &Operand, name: &str) -> bool {
        let to_kept = |n: &Numeric| {
            let is_cut = n.form == Form::Packed || n.native && n.digits > 0 && self.rules.run.cuts_comp_5_moves == Some(true);
            is_cut.then(|| n.digits.max(0) as u32)
        };
        let receiver = match &to.kind {
            Kind::Numeric(n) if n.form != Form::Display => Receiver { positions: None, kept: to_kept(n) },
            Kind::Numeric(_) | Kind::NumericEdited => match to.length {
                Some(n) => Receiver { positions: Some(n as usize), kept: None },
                None => return false,
            },
            _ => return false,
        };
        let found = text_as_number(&sent.text, sent.is_all, false, receiver);
        let (id, text) = match found {
            TextAsNumber::Integer(..) => return false,
            TextAsNumber::NoInteger => (ids::MOVES_NOT_INTEGER, not_an_integer(&sent.written, name)),
            _ => match refusal(found, &sent.written, name, &self.rules.unspecified) {
                Some(text) => (ids::MOVES_LITERAL, text),
                None => return false,
            },
        };
        self.report(Certainty::Sure, id, at, text);
        true
    }

    /// INTO of READ and RETURN moves the record as MOVE does, if the file has one description of it and it is no group move: what cannot be
    /// moved is told as of a MOVE (Table 51 of the Language Reference of Enterprise COBOL 6.5, pp. 417 and 418; HRLHLHPDFA02, rules 3a to 3c;
    /// X3.23-1985 VI-104). GnuCOBOL moves characters (measured with cobc 3.2). Of a dialect whose manual was not read for INTO, which has no rule
    /// `files.into-with-varying` (RM/COBOL, Fujitsu, Hitachi), nothing is told.
    fn into(&mut self, s: &Rc<Tree>) {
        if self.rules.run.surroundings == Some(cobaltite_rules::Surroundings::GnuCobol) {
            return;
        }
        let Some(rule) = self.rules.run.into_with_varying else { return };
        let into = s.child_named("into").unwrap_or_else(|| s.clone());
        let Some(node) = ["identifier", "identifier_format2"].iter().find_map(|n| into.child_named(n)) else { return };
        let model = self.model;
        let Some((owner, file)) = s.child_named("fileName").and_then(|n| crate::no_rewind::described(model, self.id, text_of(&n).trim())) else { return };
        let [record] = file.records[..] else { return };
        let has_lines = crate::no_rewind::is_line_sequential(owner, file);
        if crate::into::is_group_move(&model.programs[self.id], file, s, rule, has_lines) {
            return;
        }
        let item = &owner.items[record];
        let (Some(kind), Some(to)) = (kind(item, owner.stays_characters(record)), self.operand(&node)) else { return };
        let from = Operand { text: item.name.clone().unwrap_or_else(|| "the record".to_string()), length: length(owner, record, &kind), justified: item.justified, kind };
        let verb = if s.is_node_named("readStatement") { "READ" } else { "RETURN" };
        let is_number = to.kind.is_calculable() || to.kind == Kind::NumericEdited;
        // A pointer goes nowhere in another form either.
        let has_pointer = from.kind == Kind::Pointer || to.kind == Kind::Pointer;
        let how = (!has_pointer).then(|| crate::into::as_move(verb, "the record", is_number));
        self.move_item(&node, &from, &to, how.as_deref());
    }

    /// `how`: what is told behind the reason, where the move is that of another statement.
    fn move_item(&mut self, node: &Rc<Tree>, from: &Operand, to: &Operand, how: Option<&str>) {
        let is_possible = self.can_move(&from.kind, &to.kind);
        self.tell_move(is_possible, node, from, to, how);
    }

    /// The same where it is known whether the MOVE is possible.
    fn tell_move(&mut self, is_possible: Option<bool>, node: &Rc<Tree>, from: &Operand, to: &Operand, how: Option<&str>) {
        let (a, b) = (&from.text, &to.text);
        match is_possible {
            Some(true) => {}
            Some(false) => {
                let is_pointer = to.kind == Kind::Pointer;
                let what = if is_pointer { from.kind.name() } else { described(&from.kind) };
                let text = format!("{a} is {what}, so it cannot be moved to {b}, which is {}{}", to.kind.name(), how.unwrap_or_default());
                self.report(Certainty::Sure, ids::MOVES_KINDS, node, text);
            }
            None => {
                let is_pointer = to.kind == Kind::Pointer;
                let what = if is_pointer { from.kind.name() } else { described(&from.kind) };
                let text = format!("{a} is {what}, which not all compilers can move to {b}, which is {}", to.kind.name());
                self.report(Certainty::Remark, crate::remarks::NOT_ALL_COMPILERS, node, text);
            }
        }
    }

    /// `how`: as in [`Self::move_item`].
    fn move_literal(&mut self, node: &Rc<Tree>, what: &str, l: &Literal, to: &Operand, how: Option<&str>) {
        let behind = how.unwrap_or_default();
        match (l, &to.kind) {
            (Literal::Number(_) | Literal::Zero, Kind::Alphabetic) => {
                let text = format!("{what} is numeric, so it cannot be moved to {}, which is alphabetic{behind}", to.text);
                self.report(Certainty::Sure, ids::MOVES_LITERAL, node, text);
            }
            (Literal::Text(_) | Literal::Repeated(_) | Literal::Figurative, Kind::Pointer) => {
                self.report(Certainty::Sure, ids::MOVES_LITERAL, node, not_to_pointer(what, &to.text, behind));
            }
            (Literal::Number(_) | Literal::Zero, Kind::Pointer) => match self.rules.moves.get(ItemKind::Integer, ItemKind::Pointer) {
                Some(true) => {}
                Some(false) => self.report(Certainty::Sure, ids::MOVES_LITERAL, node, not_to_pointer(what, &to.text, behind)),
                None => {
                    let text = format!("Not all compilers can move {what} to {}, which is a pointer", to.text);
                    self.report(Certainty::Remark, crate::remarks::NOT_ALL_COMPILERS, node, text);
                }
            },
            (Literal::Number(c), Kind::Numeric(n)) => {
                if let Some(lost) = c.lost_in(n) {
                    self.loses(node, what, lost, to);
                }
            }
            (Literal::Number(c), Kind::Alphanumeric | Kind::AlphanumericEdited | Kind::National) => {
                if !c.fraction.is_empty() {
                    let (certainty, how) = match self.rules.move_decimal_literals {
                        Some(true) => return,
                        Some(false) => (Certainty::Sure, "so it cannot be moved"),
                        None => (Certainty::Remark, "which not all compilers can move"),
                    };
                    let behind = if certainty == Certainty::Sure { behind } else { "" };
                    let text = format!("{what} is a number with decimals, {how} to {}, which is {}{behind}", to.text, to.kind.name());
                    self.report(certainty, id_of(certainty, ids::MOVES_DECIMALS, crate::remarks::NOT_ALL_COMPILERS), node, text);
                } else {
                    self.too_long(node, what, &"9".repeat(c.written), to);
                }
            }
            (Literal::Text(Some(t)) | Literal::Repeated(Some(t)), k) if k.is_calculable() && !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) => {}
            (Literal::Text(Some(_)) | Literal::Repeated(Some(_)) | Literal::Figurative, k) if k.is_calculable() => {
                let text = format!("{what} is not a number, but it is moved to {}, which is {}", to.text, k.name());
                self.report(Certainty::Remark, crate::remarks::NOT_A_NUMBER, node, text);
            }
            (Literal::Figurative, Kind::NumericEdited) if what.to_uppercase().contains("SPACE") => {
                let (certainty, text) = match self.rules.move_spaces_to_edited {
                    Some(true) => return,
                    Some(false) => (Certainty::Sure, format!("{what} cannot be moved to {}, which is numeric-edited{behind}", to.text)),
                    None => (Certainty::Remark, format!("Not all compilers can move {what} to {}, which is numeric-edited", to.text)),
                };
                self.report(certainty, id_of(certainty, ids::MOVES_LITERAL, crate::remarks::NOT_ALL_COMPILERS), node, text);
            }
            (Literal::Text(Some(t)), _) => self.too_long(node, what, t, to),
            _ => {}
        }
    }

    /// For ADD, SUBTRACT, MULTIPLY and DIVIDE.
    fn arithmetic(&mut self, s: &Rc<Tree>) {
        if s.has_child("corresponding") {
            return;
        }
        let has_giving = s.has_child("giving");
        let operands = |n: &Rc<Tree>| {
            let is = |c: &Rc<Tree>| ["identifier", "literal", "qualifiedDataName"].iter().any(|k| c.is_node_named(k));
            n.children().into_iter().filter(is).collect::<Vec<_>>()
        };
        operands(s).iter().for_each(|n| self.number(n));
        for part in s.children().into_iter().filter(|c| c.is_node()) {
            match part.name().unwrap_or_default() {
                "to" | "from" | "by" | "into" if has_giving => operands(&part).iter().for_each(|n| self.number(n)),
                "to" | "from" | "by" | "into" => operands(&part).iter().for_each(|n| self.result(n, false)),
                "giving" | "remainder" => operands(&part).iter().for_each(|n| self.result(n, true)),
                _ => {}
            }
        }
    }

    /// Something to calculate with.
    fn number(&mut self, node: &Rc<Tree>) {
        match self.sole(node) {
            Sole::Item(o) if o.kind == Kind::Pointer => self.calculated_pointer(node, &o),
            Sole::Item(o) if !o.kind.is_calculable() => {
                self.report(Certainty::Sure, ids::ARITHMETIC_NOT_NUMERIC, node, format!("{} is {}, so it cannot be used in arithmetic", o.text, o.kind.name()));
            }
            Sole::Literal(Literal::Text(_) | Literal::Repeated(_) | Literal::Figurative) => {
                self.report(Certainty::Sure, ids::ARITHMETIC_NOT_NUMERIC, node, format!("{} is not a number, so it cannot be used in arithmetic", text_of(node)));
            }
            _ => {}
        }
    }

    fn calculated_pointer(&mut self, node: &Rc<Tree>, o: &Operand) {
        // Only that statement can do it, if any.
        let is_computed = || std::iter::successors(node.parent(), |n| n.parent()).any(|n| n.is_node_named("computeStatement"));
        if self.rules.compute_addresses == Some(true) && is_computed() {
            return;
        }
        self.report(Certainty::Remark, crate::remarks::NOT_ALL_COMPILERS, node, format!("{} is a pointer, which not all compilers can calculate with", o.text));
    }

    /// Something which gets the result.
    fn result(&mut self, node: &Rc<Tree>, can_be_edited: bool) {
        let Some(o) = self.operand(node) else { return };
        if o.kind == Kind::Pointer {
            return self.calculated_pointer(node, &o);
        }
        if !o.kind.is_calculable() && !(can_be_edited && o.kind == Kind::NumericEdited) {
            let what = if can_be_edited { "get the result of" } else { "be used in" };
            self.report(Certainty::Sure, ids::ARITHMETIC_NOT_NUMERIC, node, format!("{} is {}, so it cannot {what} arithmetic", o.text, o.kind.name()));
        }
    }

    fn expression(&mut self, node: &Rc<Tree>) {
        const OPERATIONS: [&str; 7] = ["add", "subtract", "multiply", "divide", "power", "pos", "neg"];
        // Those of bits are also for boolean items.
        if text_of(node).to_uppercase().split_whitespace().any(|w| w.trim_matches(['(', ')']).starts_with("B-")) {
            return;
        }
        let is_compute = node.parent().is_some_and(|p| p.is_node_named("computeStatement"));
        if is_compute || OPERATIONS.iter().any(|o| has_below(node, o)) {
            let mut operands = Vec::new();
            collect_operands(node, &mut operands);
            operands.iter().for_each(|o| self.number(o));
        }
    }

    /// Something which has to be an integer.
    fn integer(&mut self, node: &Rc<Tree>) {
        if let Some(o) = self.operand(node).filter(|o| !o.kind.is_integer()) {
            self.report(Certainty::Sure, ids::ARITHMETIC_NOT_INTEGER, node, format!("{} is {}, but has to be an integer", o.text, described(&o.kind)));
        }
    }

    fn perform(&mut self, s: &Rc<Tree>) {
        self.perform_call(s);
        for n in s.child_named("times").iter().flat_map(|t| t.children_named("identifier")) {
            self.integer(&n);
        }
        let Some(varying) = s.child_named("varying") else { return };
        for part in std::iter::once(varying.clone()).chain(varying.children_named("after")) {
            if let Some(n) = part.child_named("identifier") {
                self.result(&n, false);
            }
            for n in ["from", "by"].iter().filter_map(|k| part.child_named(k)) {
                n.children().iter().filter(|c| c.is_node_named("identifier") || c.is_node_named("literal")).for_each(|c| self.number(c));
            }
        }
    }

    /// The arguments of a PERFORM of a parameterized section (GUID-FF194F09 of Visual COBOL
    /// 9.0), also when it gives none.
    fn perform_call(&mut self, s: &Rc<Tree>) {
        let Some(name_node) = s.child_named("procedureName").and_then(|p| p.child_named("name")) else { return };
        let Some((target, _)) = self.target(&name_node) else { return };
        let Definition::Procedure(i) = target.definition else { return };
        if target.program != self.id {
            return;
        }
        let (is_section, section_of, section_node) = {
            let p = &self.model.programs[self.id];
            let proc = &p.procedures[i];
            (proc.is_section, proc.section, proc.node.clone())
        };
        let name = name_of(&name_node);
        if !is_section {
            if let Some(sec) = section_of {
                let p = &self.model.programs[self.id];
                if p.procedures[sec].node.has_child("sectionParameters") {
                    let text = format!("{name} cannot be PERFORMed, as it is a paragraph in the parameterized section {}", p.procedures[sec].name);
                    self.report(Certainty::Sure, ids::SECTIONS_PERFORM_PARAGRAPH, &name_node, text);
                }
            }
            return;
        }
        let Some(sig) = self.section_signature(&section_node) else { return };
        if let Some(args) = s.child_named("sectionArguments") {
            let given: Vec<SectionArgument> = args
                .children_named("sectionArgument")
                .into_iter()
                .map(|node| {
                    let mut passing = Passing::Value;
                    for t in node.child_tokens() {
                        let word = t.text().trim();
                        if word.eq_ignore_ascii_case("REFERENCE") {
                            passing = Passing::Reference;
                        } else if word.eq_ignore_ascii_case("CONTENT") {
                            passing = Passing::Content;
                        } else if word.eq_ignore_ascii_case("VALUE") {
                            passing = Passing::Value;
                        }
                    }
                    let value = node.child_named("argument").unwrap_or_else(|| node.clone());
                    SectionArgument { node, value, passing }
                })
                .collect();
            let returning = args.child_named("identifier");
            self.check_section_call(&name_node, &name, &sig, &given, returning);
        } else {
            self.check_section_call(&name_node, &name, &sig, &[], None);
        }
    }

    /// Whether the type of a parameter matches the definition of an argument BY REFERENCE
    /// (GUID-7241BE36 of Visual COBOL 9.0).
    fn check_by_reference(&mut self, node: &Rc<Tree>, op: &Operand, param: &SectionParameter, ty: &TypedKind, section_name: &str) {
        let given: Option<(Option<(ProgramId, ItemId)>, Kind, Option<u64>)> = if let Some(local) = self.local_of(node) {
            Some((local.ty.typedef_of, local.ty.kind.clone(), local.ty.length))
        } else if let Some((target, _)) = self.target(node) {
            match target.definition {
                Definition::Item(i) => {
                    let p = &self.model.programs[target.program];
                    match kind(&p.items[i], p.stays_characters(i)) {
                        Some(k) => Some((p.items[i].type_of, k.clone(), length(p, i, &k))),
                        None => None,
                    }
                }
                _ => None,
            }
        } else {
            None
        };
        let Some((given_typedef, given_kind, given_length)) = given else { return };
        if let (Some(td), Some(given)) = (ty.typedef_of, given_typedef) {
            if td == given {
                return;
            }
            let (need, has) = (self.typedef_name(td), self.typedef_name(given));
            let text = format!("{} is of the TYPEDEF {has}, but {} of {section_name} is of the TYPEDEF {need} and is passed BY REFERENCE", op.text, param.name);
            self.report(Certainty::Sure, ids::SECTIONS_TYPEDEF, node, text);
            return;
        }
        let is_one_byte_x = ty.kind == Kind::Alphanumeric && ty.length == Some(1) && op.kind == Kind::Alphanumeric && op.length == Some(1);
        let lengths_same = match (given_length, ty.length) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        };
        let same = if ty.typedef_of.is_some() && given_typedef.is_none() {
            // The TYPEDEF has one byte of PIC X: a PIC X not of a TYPEDEF can also be passed.
            is_one_byte_x || given_kind == ty.kind && lengths_same
        } else {
            given_typedef.is_none() && given_kind == ty.kind && lengths_same
        };
        if !same {
            let text = format!("{} does not have the same definition as {}, which is passed BY REFERENCE by {section_name}", op.text, param.name);
            self.report(Certainty::Sure, ids::SECTIONS_DEFINITION, node, text);
        }
    }

    fn ident_of(node: &Rc<Tree>) -> Option<Rc<Tree>> {
        match node.name() {
            Some("identifier") | Some("qualifiedDataName") | Some("dataName") => Some(node.clone()),
            _ => first_below(node, "identifier").or_else(|| first_below(node, "qualifiedDataName")),
        }
    }

    fn typedef_name(&self, (program, item): (ProgramId, ItemId)) -> String {
        self.model.programs[program].items[item].name.clone().unwrap_or_default()
    }

    fn check_section_argument(&mut self, arg: &SectionArgument, param: &SectionParameter, ty: &TypedKind, section_name: &str) {
        let what = text_of(&arg.value);
        match self.sole(&arg.value) {
            Sole::Item(op) => {
                let is_pointer = ty.kind == Kind::Pointer;
                let from = if is_pointer { op.kind.name() } else { described(&op.kind) };
                match self.can_move(&op.kind, &ty.kind) {
                    Some(true) => {}
                    Some(false) => {
                        let text = format!("{} is {from}, so it cannot be moved to {}, which is {}", op.text, param.name, ty.kind.name());
                        self.report(Certainty::Sure, ids::MOVES_KINDS, &arg.value, text);
                    }
                    None => {
                        let text = format!("{} is {from}, which not all compilers can move to {}, which is {}", op.text, param.name, ty.kind.name());
                        self.report(Certainty::Remark, crate::remarks::NOT_ALL_COMPILERS, &arg.value, text);
                    }
                }
                if param.passing == Passing::Reference {
                    if let Some(ident) = Self::ident_of(&arg.value) {
                        self.check_by_reference(&ident, &op, param, ty, section_name);
                    }
                }
            }
            Sole::Literal(l) => {
                let to = Operand { text: param.name.clone(), kind: ty.kind.clone(), length: ty.length, justified: false };
                self.move_literal(&arg.value, &what, &l, &to, None);
            }
            Sole::Other => {
                if let Some(c) = Constant::parse(&what, if self.comma { ',' } else { '.' }) {
                    let to = Operand { text: param.name.clone(), kind: ty.kind.clone(), length: ty.length, justified: false };
                    self.move_literal(&arg.value, &what, &Literal::Number(c), &to, None);
                }
            }
        }
    }

    fn check_section_call(
        &mut self,
        call_node: &Rc<Tree>,
        section_name: &str,
        sig: &SectionSignature,
        args: &[SectionArgument],
        returning: Option<Rc<Tree>>,
    ) {
        if args.len() > sig.params.len() {
            let text = format!("{section_name} has {} parameters, but {} arguments are given", sig.params.len(), args.len());
            self.report(Certainty::Sure, ids::SECTIONS_ARGUMENTS, call_node, text);
        }
        for param in sig.params.iter().skip(args.len()) {
            if param.default.is_none() {
                let text = format!("{section_name} needs an argument for {}", param.name);
                self.report(Certainty::Sure, ids::SECTIONS_MISSING, call_node, text);
            }
        }
        for (arg, param) in args.iter().zip(&sig.params) {
            if arg.passing == Passing::Content && param.passing != Passing::Reference {
                let text = format!("{} is passed BY CONTENT, but {} of {section_name} is not BY REFERENCE", text_of(&arg.value), param.name);
                self.report(Certainty::Sure, ids::SECTIONS_BY_CONTENT, &arg.node, text);
            }
            if let Some(ty) = &param.ty {
                self.check_section_argument(arg, param, ty, section_name);
            }
        }
        if let (Some(ret_node), Some(ret)) = (returning, &sig.returning) {
            let Some(ty) = &ret.ty else { return };
            let Sole::Item(to) = self.sole(&ret_node) else { return };
            let from = if ty.kind == Kind::Pointer { ty.kind.name() } else { described(&ty.kind) };
            match self.can_move(&ty.kind, &to.kind) {
                Some(true) => {}
                Some(false) => {
                    let text = format!("{} of {} is {from}, so it cannot be moved to {}, which is {}", ret.name, section_name, to.text, to.kind.name());
                    self.report(Certainty::Sure, ids::MOVES_KINDS, &ret_node, text);
                }
                None => {
                    let text = format!("{} of {} is {from}, which not all compilers can move to {}, which is {}", ret.name, section_name, to.text, to.kind.name());
                    self.report(Certainty::Remark, crate::remarks::NOT_ALL_COMPILERS, &ret_node, text);
                }
            }
        }
    }

    fn subscripts(&mut self, name: &Rc<Tree>) {
        let Some((target, _)) = self.target(name) else { return };
        if let Definition::Procedure(i) = target.definition {
            if target.program == self.id {
                let section_node = self.model.programs[self.id].procedures[i].node.clone();
                if let Some(sig) = self.section_signature(&section_node) {
                    let call_node = name.child_named("dataName").unwrap_or_else(|| name.clone());
                    let section_name = name_of(&call_node);
                    let args: Vec<SectionArgument> = name
                        .children_named("subscript")
                        .into_iter()
                        .map(|node| SectionArgument { value: node.clone(), node, passing: Passing::Value })
                        .collect();
                    self.check_section_call(&call_node, &section_name, &sig, &args, None);
                }
            }
            return;
        }
        let p = &self.model.programs[target.program];
        let item = match target.definition {
            Definition::Item(i) => i,
            Definition::Condition(c) => p.conditions[c].item,
            _ => return,
        };
        let record = &p.items[p.record_of(item)];
        if p.items[item].level == 66 || record.incomplete {
            return;
        }
        // How many occurrences there are, from the outermost table.
        let mut tables: Vec<Option<u64>> = std::iter::successors(Some(item), |&i| p.items[i].parent)
            .filter_map(|i| p.items[i].occurs.as_ref().map(|o| o.max))
            .collect();
        tables.reverse();
        let given = name.children_named("subscript");
        let text = name.child_named("dataName").map(|d| text_of(&d)).unwrap_or_default();
        if tables.is_empty() && !given.is_empty() {
            return self.report(Certainty::Sure, ids::SUBSCRIPTS_NOT_TABLE, name, format!("{text} is not in a table, so it cannot have subscripts"));
        }
        if given.len() != tables.len() {
            let many = if tables.len() == 1 { "1 subscript".into() } else { format!("{} subscripts", tables.len()) };
            let has = if given.is_empty() { "none".into() } else { given.len().to_string() };
            // Some use the first occurrence if it is not given.
            let is_more = given.len() > tables.len();
            if is_more || !is_whole_table(name) && !self.is_of_all_occurrences(name, &target, item) {
                let certainty = if is_more { Certainty::Sure } else { Certainty::Remark };
                self.report(certainty, id_of(certainty, ids::SUBSCRIPTS_COUNT, crate::remarks::SUBSCRIPTS), name, format!("{text} needs {many}, but has {has}"));
            }
            return;
        }
        let has_record_word = p.items[p.record_of(item)].file.is_some_and(|f| p.has_record_words(f));
        for (s, max) in given.iter().zip(tables) {
            let Some(s) = s.child_named("directSubscript").or_else(|| s.child_named("relativeSubscript")) else { continue };
            if let Some(n) = s.child_named("identifier") {
                self.integer(&n);
            } else if let (Some(n), Some(max)) = (integer(&s), max) {
                // [MF] With RDW it is the length of the record (HRCDRHCDIR95): `check_record_word` of cobaltite-ir.
                if n == 0 && has_record_word {
                    continue;
                }
                if n == 0 || n > max {
                    self.report(Certainty::Sure, ids::SUBSCRIPTS_RANGE, &s, format!("{text} has no occurrence {n}, only 1 to {max}"));
                }
            }
        }
    }

    /// Whether a name without subscripts in a phrase of JSON GENERATE, JSON PARSE or XML GENERATE means the item in all its occurrences
    /// (Enterprise COBOL 6.4 Language Reference SC27-8713-03):
    /// - an item of the group which the statement generates or parses: after NAME, TYPE and SUPPRESS it "cannot be reference modified
    ///   or subscripted" (pp. 376, 377, 388, 389, 484, 485); those of CONVERTING, IGNORING and INDICATING are items of that group too,
    ///   for each occurrence (pp. 374, 378, 386, 389);
    /// - the indicator of INDICATING, by its name after IN or by a condition-name, "within the same dimension as the indicated item"
    ///   (p. 387); in JSON GENERATE it is in the group as well (p. 374);
    /// - a condition-name after USING of CONVERTING, which is of the converted item (pp. 378, 389).
    fn is_of_all_occurrences(&self, name: &Rc<Tree>, target: &Target, item: ItemId) -> bool {
        const PHRASES: [&str; 6] = ["naming", "typing", "suppression", "converting", "indicating", "ignoring"];
        const STATEMENTS: [&str; 3] = ["jsonGenerateStatement", "jsonParseStatement", "xmlGenerateStatement"];
        let is_one = |n: &Rc<Tree>, of: &[&str]| of.iter().any(|x| n.is_node_named(x));
        // The operand which the name is, and the phrase or the statement which has it.
        let (mut at, mut around) = (name.clone(), name.parent());
        while let Some(p) = around.as_ref().filter(|p| !is_one(p, &PHRASES) && !is_one(p, &STATEMENTS)) {
            if is_one(p, &["statement", "subscript", "qualifiedSubscript", "plainSubscript", "referenceModifier"]) {
                return false;
            }
            (at, around) = (p.clone(), p.parent());
        }
        let Some(phrase) = around else { return false };
        let Some(statement) = (if is_one(&phrase, &STATEMENTS) { Some(phrase.clone()) } else { phrase.parent() }) else { return false };
        // JSON GENERATE text FROM group, JSON PARSE text INTO group.
        let operands = statement.children_named("identifier");
        let item_of = |n: &Rc<Tree>| match self.target(n)?.0 {
            Target { program, definition: Definition::Item(i) } => Some((program, i)),
            _ => None,
        };
        let Some(group) = operands.get(1).and_then(item_of) else { return false };
        let items = &self.model.programs[target.program].items;
        let around = |i: ItemId| std::iter::successors(Some(i), |&i| items[i].parent);
        let is_in_group = target.program == group.0 && around(item).any(|i| i == group.1);
        if Rc::ptr_eq(&phrase, &statement) {
            // SUPPRESS of JSON PARSE has no node.
            return is_in_group && statement.is_node_named("jsonParseStatement") && operands.iter().skip(2).any(|i| Rc::ptr_eq(i, &at));
        }
        let first = phrase.child_named("identifier");
        if !is_one(&phrase, &["converting", "indicating"]) || first.as_ref().is_some_and(|f| Rc::ptr_eq(f, &at)) {
            return is_in_group;
        }
        let Some((program, of)) = first.as_ref().and_then(item_of).filter(|x| x.0 == target.program) else { return false };
        let is_condition = matches!(target.definition, Definition::Condition(_));
        if phrase.is_node_named("converting") {
            return is_condition && item == of;
        }
        let tables = |i: ItemId| around(i).filter_map(|i| items[i].occurs.map(|o| o.max)).collect::<Vec<_>>();
        let (own, others) = (tables(item), tables(of));
        let is_as_long = own.iter().zip(&others).all(|(a, b)| !matches!((a, b), (Some(a), Some(b)) if a < b));
        let is_indicator = is_condition || crate::uses::keywords_before(&phrase, &at).ends_with(" IN");
        program == group.0 && is_indicator && own.len() == others.len() && is_as_long && (is_in_group || statement.is_node_named("jsonParseStatement"))
    }

    /// A reference modifier.
    fn part(&mut self, node: &Rc<Tree>) {
        let Some(of) = node.parent().filter(|p| p.is_node_named("identifier_format2")) else { return };
        let Some((Target { program, definition: Definition::Item(i) }, name)) = self.target(&of) else { return };
        let p = &self.model.programs[program];
        let Some(size) = kind(&p.items[i], p.stays_characters(i)).and_then(|k| length(p, i, &k)) else { return };
        let bounds: Vec<Option<u64>> = node.children_named("arithmeticExpression").iter().map(integer).collect();
        let name = text_of(&name);
        if bounds.get(1) == Some(&Some(0)) {
            return self.report(Certainty::Sure, ids::REFERENCE_ZERO, node, format!("the length of a part of {name} cannot be 0"));
        }
        let Some(Some(start)) = bounds.first().copied() else { return };
        let end = start.saturating_add(bounds.get(1).copied().flatten().unwrap_or(1)) - 1;
        // [MF] The compiler makes code for one of an item of LINKAGE, with a warning (COBCH1111).
        if start > 0 && crate::parts::beyond(&self.model.programs[self.id], p, i, node).is_some() {
            if end > size {
                let text = format!(
                    "{} goes beyond {name}, which has {}: it is what stands behind it in the storage which the program is given (COBCH1111)",
                    text_of(node),
                    characters(size)
                );
                self.report(Certainty::Remark, crate::remarks::PART_BEYOND_ITEM, node, text);
            }
            return;
        }
        if start == 0 || end > size {
            let text = format!("{} is not within {name}, which has {}", text_of(node), characters(size));
            self.report(Certainty::Sure, ids::REFERENCE_RANGE, node, text);
        }
    }

    fn relation(&mut self, node: &Rc<Tree>) {
        let Some(subject_node) = node.child_named("relationSubject") else { return };
        let subject = self.sole(&subject_node);
        let mut is_equality = false;
        for object in all_objects(node) {
            if let Some(r) = object.child_named("relop") {
                is_equality = ["equalToOp", "equalsOp", "unequalToOp"].iter().any(|n| r.has_child(n));
            }
            let Some(node) = object.child_named("operand") else { continue };
            match (&subject, &self.sole(&node)) {
                (Sole::Item(a), Sole::Item(b)) => {
                    let (certainty, how) = match self.rules.comparisons.get(a.kind.in_rules(), b.kind.in_rules()) {
                        Some(true) => continue,
                        Some(false) => (Certainty::Sure, "so it cannot be compared"),
                        None => (Certainty::Remark, "which not all compilers can compare"),
                    };
                    let (x, y) = (compared(&a.kind), compared(&b.kind));
                    self.report(certainty, id_of(certainty, ids::COMPARE_KINDS, crate::remarks::NOT_ALL_COMPILERS), &node, format!("{} is {x}, {how} with {}, which is {y}", a.text, b.text));
                }
                (Sole::Item(item), Sole::Literal(l)) if !l.is_number() && matches!(item.kind, Kind::Index | Kind::Pointer) => {
                    self.address_compared(&node, item, &text_of(&node));
                }
                (Sole::Literal(l), Sole::Item(item)) if !l.is_number() && matches!(item.kind, Kind::Index | Kind::Pointer) => {
                    self.address_compared(&node, item, &text_of(&subject_node));
                }
                (Sole::Item(item), Sole::Literal(l)) if is_equality && !can_be(l, &item.kind, item.length) => {
                    self.report(Certainty::Remark, crate::remarks::NEVER_EQUAL, &node, format!("{} can never be equal to {}", item.text, text_of(&node)));
                }
                (Sole::Literal(l), Sole::Item(item)) if is_equality && !can_be(l, &item.kind, item.length) => {
                    self.report(Certainty::Remark, crate::remarks::NEVER_EQUAL, &node, format!("{} can never be equal to {}", item.text, text_of(&subject_node)));
                }
                _ => {}
            }
        }
    }

    /// An index or a pointer compared with a text.
    fn address_compared(&mut self, node: &Rc<Tree>, item: &Operand, what: &str) {
        let (certainty, how) = match item.kind {
            Kind::Pointer if self.rules.comparisons.get(ItemKind::Pointer, ItemKind::Alphanumeric).is_none() => {
                (Certainty::Remark, "which not all compilers can compare")
            }
            _ => (Certainty::Sure, "so it cannot be compared"),
        };
        self.report(certainty, id_of(certainty, ids::COMPARE_KINDS, crate::remarks::NOT_ALL_COMPILERS), node, format!("{} is {}, {how} with {what}", item.text, item.kind.name()));
    }

    fn inspect(&mut self, s: &Rc<Tree>) {
        for n in s.child_named("tallyingPhrase").iter().flat_map(|t| t.children_named("qualifiedDataName")) {
            self.result(&n, false);
        }
        let mut pairs = all_below(s, "replacingAllLeadingFirstOrTrailingPhrase");
        pairs.extend(s.child_named("convertingPhrase"));
        for p in pairs {
            let is_side = |c: &Rc<Tree>| c.is_node_named("literal") || c.is_node_named("identifier");
            let sides: Vec<Rc<Tree>> = p.children().into_iter().filter(is_side).collect();
            let [from, to] = sides.as_slice() else { continue };
            let length = |n: &Rc<Tree>| match self.sole(n) {
                Sole::Item(o) => o.length,
                Sole::Literal(Literal::Text(Some(t))) if t.is_empty() && self.rules.empty_literal_is_space == Some(true) => Some(EMPTY_LITERAL.len() as u64),
                Sole::Literal(Literal::Text(Some(t))) => Some(t.len() as u64),
                _ => None,
            };
            if let (Some(a), Some(b)) = (length(from), length(to)) {
                if a != b {
                    let text = format!("{} and {} have to be of the same length, not {a} and {b}", text_of(from), text_of(to));
                    self.report(Certainty::Sure, ids::INSPECT_LENGTHS, to, text);
                }
            }
        }
    }

    fn string(&mut self, s: &Rc<Tree>) {
        let mut receiver = None;
        for n in s.children_named("identifier") {
            match keyword_of(s, &n).as_str() {
                "POINTER" => {
                    self.integer(&n);
                    let page = self.string_page(["HRLHLHPDFC07", "SC27-8713-03, p. 458", "X3.23-1985, VI-131, syntax rule 5", "RM/COBOL Language Reference 12, PDF p. 441", "ISO/IEC FCD 1989:2001, p. 542, syntax rule 5"]);
                    self.string_pointer(&n, receiver.as_ref(), "STRING", page);
                }
                "INTO" => {
                    self.string_receiver(&n);
                    self.string_part(&n, "the target of STRING", ["X3.23-1985, VI-131, syntax rule 3", "RM/COBOL Language Reference 12, PDF p. 441", "ISO/IEC FCD 1989:2001, p. 542, syntax rule 3"]);
                    receiver = Some(n);
                }
                _ => {
                    // [GC] A COMP-5 number without a sign may be the delimiter of STRING (GCX-082).
                    let words: Vec<String> = keywords_before(s, &n).split_whitespace().map(String::from).collect();
                    let is_delimiter = words.len() >= 2 && words[words.len() - 1] == "BY" && words[words.len() - 2] == "DELIMITED";
                    if is_delimiter && self.is_native_characters(&n) {
                        continue;
                    }
                    self.characters_of(&n);
                }
            }
        }
    }

    /// [GC] Whether the item is a COMP-5 number without a sign and decimals which takes characters
    /// (types.comp-5-characters = number-without-level-88).
    fn is_native_characters(&self, node: &Rc<Tree>) -> bool {
        if self.rules.comp_5_characters != Some(cobaltite_rules::Comp5Characters::NumberWithoutLevel88) {
            return false;
        }
        let is_unsigned_comp_5 = matches!(self.operand(node), Some(o) if matches!(o.kind,
            Kind::Numeric(Numeric { form: Form::Binary, native: true, signed: false, scale: 0, .. })))
            && matches!(self.target(node), Some((t, _)) if match t.definition {
                Definition::Item(i) => self.model.programs[t.program].items[i].usage == Usage::NativeBinary,
                _ => false,
            });
        is_unsigned_comp_5
    }

    /// Which operands of STRING and UNSTRING and arguments of functions of characters are errors (`run.string-operands`).
    fn string_operands(&self) -> StringOperands {
        self.rules.run.string_operands.unwrap_or(StringOperands::NotChecked)
    }

    fn checks_operands(&self) -> bool {
        self.string_operands() != StringOperands::NotChecked
    }

    /// The page of the manual of the dialect: of Micro Focus, of the Language Reference of Enterprise COBOL 6.4, of COBOL 85, of the
    /// Language Reference of RM/COBOL 12 and of the draft of the standard of 2002, which Hitachi COBOL2002 has.
    fn string_page(&self, pages: [&'static str; 5]) -> &'static str {
        pages[match self.string_operands() {
            StringOperands::NotChecked | StringOperands::Checked => 0,
            StringOperands::GroupsAllowed => 1,
            StringOperands::NoParts => 2,
            StringOperands::NoPartsAnyPointer => 3,
            StringOperands::NoPartsOfTarget => 4,
        }]
    }

    /// [ISO] "Identifier-3 must not be reference modified" (STRING, X3.23-1985, VI-131, syntax rule 3), nor what UNSTRING takes apart
    /// (VI-136, syntax rule 7); [RM] the same (Language Reference 12, PDF pp. 441, 448). [HI] Only the first: UNSTRING has no such rule in
    /// ISO/IEC FCD 1989:2001, p. 551, so it has no page here.
    fn string_part(&mut self, node: &Rc<Tree>, what: &str, pages: [&'static str; 3]) {
        let page = match self.string_operands() {
            StringOperands::NoParts => pages[0],
            StringOperands::NoPartsAnyPointer => pages[1],
            StringOperands::NoPartsOfTarget if !pages[2].is_empty() => pages[2],
            _ => return,
        };
        if has_part(node) {
            let text = format!("{} has a reference modification, which {what} cannot have ({page})", text_of(node));
            self.report(Certainty::Sure, ids::STRING_PART, node, text);
        }
    }

    /// [MF] "Identifier-3 must represent an elementary alphanumeric data item" (STRING, HRLHLHPDFC07): not a group. A part
    /// of a group is an elementary alphanumeric item (HRLHLHCLANU045F005), and a national group is as an elementary item.
    fn string_receiver(&mut self, node: &Rc<Tree>) {
        if let Some(o) = self.operand(node).filter(|o| self.string_operands() == StringOperands::Checked && o.kind == Kind::Group) {
            let text = format!("{} is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)", o.text);
            self.report(Certainty::Sure, ids::STRING_RECEIVER, node, text);
        }
    }

    /// [MF] The POINTER of STRING is "of sufficient size to contain a value equal to the size plus 1 of the area referenced by
    /// identifier-3" (HRLHLHPDFC07), that of UNSTRING "a value equal to 1 plus the size of the data item referenced by
    /// identifier-1" (HRLHLHPDFC0B). [IBM] SC27-8713-03, pp. 458 and 466. [ISO] X3.23-1985, VI-131 and VI-136, syntax rule 5. [RM]
    /// Language Reference 12, PDF p. 441, for STRING only. Nothing is told where the size is not always the same.
    fn string_pointer(&mut self, node: &Rc<Tree>, text: Option<&Rc<Tree>>, statement: &str, page: &str) {
        if !self.checks_operands() || statement == "UNSTRING" && self.string_operands() == StringOperands::NoPartsAnyPointer {
            return;
        }
        let Some(all) = text.and_then(|t| self.operand(t)) else { return };
        let (Some(o), Some(length)) = (self.operand(node), all.length) else { return };
        if self.can_hold(node, &o, length + 1) == Some(false) {
            let text = format!("{} cannot hold {}, 1 more than the size of {}, as the POINTER of {statement} has to ({page})", o.text, length + 1, all.text);
            self.report(Certainty::Sure, ids::STRING_POINTER, node, text);
        }
    }

    /// Whether an integer item can have this value: a binary one which is not cut to its picture (COMP-5, COMP-X, and COMP
    /// with NOTRUNC) has what its bytes hold. `None` for what is not an integer.
    fn can_hold(&self, node: &Rc<Tree>, o: &Operand, value: u64) -> Option<bool> {
        let Kind::Numeric(n) = &o.kind else { return None };
        if n.scale > 0 {
            return None;
        }
        let is_cut = self.rules.run.cuts_binaries == Some(true)
            && self.target(node).is_some_and(|(t, _)| match t.definition {
                Definition::Item(i) => self.model.programs[t.program].items[i].usage == Usage::Binary,
                _ => false,
            });
        Some(match n.bytes {
            Some(bytes) if !is_cut => {
                let bits = bytes * 8 - u64::from(n.signed);
                bits >= 64 || value < 1 << bits
            }
            _ => 10u64.checked_pow(n.digits.max(0) as u32).is_none_or(|limit| value < limit),
        })
    }

    /// Something STRING takes the characters of.
    fn characters_of(&mut self, node: &Rc<Tree>) {
        let Some(o) = self.operand(node) else { return };
        let form = match &o.kind {
            Kind::Numeric(Numeric { form: Form::Binary, .. }) => "binary",
            Kind::Numeric(Numeric { form: Form::Packed, .. }) => "packed decimal",
            Kind::Numeric(Numeric { form: Form::Decimal, .. }) => "decimal",
            Kind::Float => o.kind.name(),
            Kind::Index | Kind::Pointer => {
                let text = format!("{} is {}, so it cannot be used in STRING", o.text, o.kind.name());
                return self.report(Certainty::Sure, ids::STRING_OPERAND, node, text);
            }
            _ => return,
        };
        let (certainty, how) = match self.rules.string_computational {
            Some(true) => return,
            Some(false) => (Certainty::Sure, "so it cannot be used"),
            None => (Certainty::Remark, "which not all compilers can use"),
        };
        self.report(certainty, id_of(certainty, ids::STRING_OPERAND, crate::remarks::NOT_ALL_COMPILERS), node, format!("{} is {form}, {how} in STRING", o.text));
    }

    fn unstring(&mut self, s: &Rc<Tree>) {
        // What comes first is taken apart: an identifier, or in some dialects a literal.
        let from = s.children().into_iter().find(|c| c.is_node());
        let is_delimited = s.children().iter().any(|c| c.token().is_some_and(|t| t.text().eq_ignore_ascii_case("DELIMITED")));
        if let Some(from) = &from {
            self.string_part(from, "what UNSTRING takes apart", ["X3.23-1985, VI-136, syntax rule 7", "RM/COBOL Language Reference 12, PDF p. 448", ""]);
        }
        for n in s.children_named("identifier") {
            let word = keyword_of(s, &n);
            if matches!(word.as_str(), "POINTER" | "COUNT") {
                self.integer(&n);
            }
            if word == "POINTER" {
                let page = self.string_page(["HRLHLHPDFC0B", "SC27-8713-03, p. 466", "X3.23-1985, VI-136, syntax rule 5", "", "ISO/IEC FCD 1989:2001, p. 551, syntax rule 6"]);
                self.string_pointer(&n, from.as_ref(), "UNSTRING", page);
            }
            // [MF] "The DELIMITER IN phrase and the COUNT IN phrase can be specified only if the DELIMITED BY phrase is specified."
            // [IBM] SC27-8713-03, p. 467; [ISO] X3.23-1985, VI-136, syntax rule 6; [RM] Language Reference 12, PDF p. 448.
            if matches!(word.as_str(), "DELIMITER" | "COUNT") && !is_delimited && self.checks_operands() {
                let page = self.string_page(["HRLHLHPDFC0B", "SC27-8713-03, p. 467", "X3.23-1985, VI-136, syntax rule 6", "RM/COBOL Language Reference 12, PDF p. 448", "ISO/IEC FCD 1989:2001, p. 551, syntax rule 7"]);
                let text = format!("{word} IN {} is in an UNSTRING without DELIMITED BY, which it needs ({page})", text_of(&n));
                self.report(Certainty::Sure, ids::STRING_DELIMITED, &n, text);
            }
        }
    }

    /// [MF] The argument of these functions is alphabetic, alphanumeric or national, so not a number: REVERSE (HRLHLHPDF71A),
    /// UPPER-CASE (HRLHLHPDF71H), LOWER-CASE (HRLHLHPDF70S) and TRIM (GUID-9DE0BF67). [IBM] SC27-8713-03, pp. 627, 663, 589 and 657.
    /// [ISO] X3.23a-1989, A-67 and A-51, and for UPPER-CASE the draft of 2010, 15.90.2; COBOL 85 has no TRIM. RM/COBOL has no functions.
    fn function(&mut self, f: &Rc<Tree>) {
        let Some(name) = first_below(f, "functionName").map(|n| name_of(&n)).filter(|_| self.checks_operands()) else { return };
        let page = self.string_page(match name.as_str() {
            "REVERSE" => ["HRLHLHPDF71A", "SC27-8713-03, p. 627", "X3.23a-1989, A-67", "", "ISO/IEC FCD 1989:2001, p. 641"],
            "UPPER-CASE" => ["HRLHLHPDF71H", "SC27-8713-03, p. 663", "ISO/IEC FCD 1989:20xx of 2010, 15.90.2", "", "ISO/IEC FCD 1989:2001, p. 654"],
            "LOWER-CASE" => ["HRLHLHPDF70S", "SC27-8713-03, p. 589", "X3.23a-1989, A-51", "", "ISO/IEC FCD 1989:2001, p. 619"],
            "TRIM" => ["GUID-9DE0BF67", "SC27-8713-03, p. 657", "", "", ""],
            _ => return,
        });
        if page.is_empty() {
            return;
        }
        if self.is_own_function(f, &name) {
            return;
        }
        let Some(argument) = all_below(f, "argument").into_iter().next() else { return };
        if self.is_number(&argument) {
            let text = format!("{} is a number, but the argument of {name} has to be of letters or other characters ({page})", text_of(&argument));
            self.report(Certainty::Sure, ids::STRING_ARGUMENT, &argument, text);
        }
    }

    /// Whether the function called `name` is one of the user: the source defines it or its prototype, REPOSITORY names it without
    /// INTRINSIC, or it is a section. [MF] A definition alone does not make the name one: without REPOSITORY it is the intrinsic function
    /// (HRLHLHCLANU013), but for a reference with the word FUNCTION and DIALECT"ENTCOBOL" (qve1742953075164 of Visual COBOL 12.0).
    fn is_own_function(&self, f: &Rc<Tree>, name: &str) -> bool {
        let settings = &self.model.programs[self.id].settings;
        let needs_entry = settings.rules.dialect().user_functions && !(settings.mf_dialect == "ENTCOBOL" && f.is_node_named("function"));
        let is_function = |p: &Program| p.node.has_child("functionPrototype") || !needs_entry && p.node.has_child("functionDefinition");
        let is_resolved = first_below(f, "functionName").is_some_and(|n| crate::texts::target_in(&self.targets, &n).is_some());
        is_resolved || crate::user_functions::is_known(self.model, self.id, name) || self.model.programs.iter().any(|p| p.name.eq_ignore_ascii_case(name) && is_function(p))
            || all_below(&self.model.programs[self.id].node, "functionSpecifier").iter().any(|s| !says(s, "INTRINSIC") && s.children_named("functionName").iter().any(|n| name_of(n) == name))
    }

    /// Whether an argument of a function is a number: an item, a literal, a calculation, or what a function of numbers gives.
    fn is_number(&self, argument: &Rc<Tree>) -> bool {
        const OPERATIONS: [&str; 7] = ["add", "subtract", "multiply", "divide", "power", "pos", "neg"];
        // Those of Micro Focus whose result is a number (HRLHLHPDF795); that of MAX and MIN is as their arguments.
        const NUMBERS: [&str; 51] = [
            "ABS", "ACOS", "ANNUITY", "ASIN", "ATAN", "BYTE-LENGTH", "COMBINED-DATETIME", "COS", "DATE-OF-INTEGER", "DATE-TO-YYYYMMDD",
            "DAY-OF-INTEGER", "DAY-TO-YYYYDDD", "E", "EXP", "EXP10", "FACTORIAL", "FRACTION-PART", "INTEGER", "INTEGER-OF-DATE",
            "INTEGER-OF-DAY", "INTEGER-PART", "LENGTH", "LENGTH-AN", "LOG", "LOG10", "MEAN", "MEDIAN", "MIDRANGE", "MOD", "NUMVAL",
            "NUMVAL-C", "NUMVAL-F", "ORD", "ORD-MAX", "ORD-MIN", "PI", "PRESENT-VALUE", "RANDOM", "RANGE", "REM", "SIGN", "SIN", "SQRT",
            "STANDARD-DEVIATION", "SUM", "TAN", "TEST-NUMVAL", "TEST-NUMVAL-C", "TEST-NUMVAL-F", "VARIANCE", "YEAR-TO-YYYY",
        ];
        match self.sole(argument) {
            Sole::Item(o) => return o.kind.is_number(),
            Sole::Literal(l) => return matches!(l, Literal::Number(_)),
            Sole::Other => {}
        }
        if OPERATIONS.iter().any(|o| has_below(argument, o)) || has_below(argument, "lengthOf") {
            return true;
        }
        // Not one in a subscript or in the own part of the argument, which is of an item then.
        let Some(f) = own_below(argument, &["function", "functionWithoutKeyword"]) else { return false };
        match first_below(&f, "functionName").map(|n| name_of(&n)).as_deref() {
            Some("MAX" | "MIN") => all_below(&f, "argument").first().is_some_and(|a| self.is_number(a)),
            Some(name) => NUMBERS.contains(&name),
            None => false,
        }
    }

    fn set(&mut self, s: &Rc<Tree>) {
        for by in ["up", "down"].iter().filter_map(|n| s.child_named(n)) {
            by.children_named("identifier").iter().for_each(|n| self.number(n));
        }
        let Some(to) = s.child_named("to") else { return };
        let Some(node) = to.children().into_iter().find(|c| c.is_node()) else { return };
        let from = self.sole(&node);
        let what = text_of(&node);
        for receiver in s.children().into_iter().filter(|c| c.is_node()) {
            if ["qualifiedDataName", "identifier"].iter().any(|n| receiver.is_node_named(n)) {
                let Some(o) = self.operand(&receiver) else { continue };
                match &from {
                    Sole::Item(f) if f.kind == Kind::Pointer || o.kind == Kind::Pointer => self.set_pointer(&receiver, f, &o.text, &o.kind),
                    Sole::Literal(l) if o.kind == Kind::Pointer => self.move_literal(&receiver, &what, l, &o, None),
                    _ => {}
                }
            } else if let (true, Sole::Item(f)) = (receiver.is_node_named("addressOf"), &from) {
                self.set_pointer(&receiver, f, &text_of(&receiver), &Kind::Pointer);
            }
        }
    }

    /// What is set to a pointer, or the other way round.
    fn set_pointer(&mut self, node: &Rc<Tree>, from: &Operand, to: &str, kind: &Kind) {
        let is_possible = match (&from.kind, kind) {
            // A group is moved, but not to an address.
            (Kind::Group, _) => Some(false),
            (Kind::Pointer, Kind::Pointer) => Some(true),
            (a, b) => self.can_move(a, b),
        };
        let (certainty, how) = match is_possible {
            Some(true) => return,
            Some(false) => (Certainty::Sure, "so it cannot be moved"),
            None => (Certainty::Remark, "which not all compilers can move"),
        };
        self.report(certainty, id_of(certainty, ids::MOVES_KINDS, crate::remarks::NOT_ALL_COMPILERS), node, format!("{} is {}, {how} to {to}, which is {}", from.text, from.kind.name(), kind.name()));
    }
}

fn not_to_pointer(what: &str, to: &str, behind: &str) -> String {
    format!("{what} cannot be moved to {to}, which is a pointer{behind}")
}

/// The ID of a diagnostic: for a remark the rule of the linter, else the ID of `check`.
fn id_of(certainty: Certainty, id: &'static str, remark: &'static str) -> &'static str {
    if certainty == Certainty::Remark { remark } else { id }
}

enum Sole {
    Item(Operand),
    Literal(Literal),
    Other,
}

/// Whether an item can have a value. Spaces at the end do not matter.
fn can_be(l: &Literal, kind: &Kind, length: Option<u64>) -> bool {
    match (l, kind) {
        // GnuCOBOL compares these as if they were signed, so -1 is found.
        (Literal::Number(c), Kind::Numeric(Numeric { native: true, bytes: Some(8), .. })) if c.negative => true,
        (Literal::Number(c), Kind::Numeric(n)) => c.lost_in(n).is_none(),
        (_, Kind::Numeric(_) | Kind::Float | Kind::NumericEdited | Kind::Pointer | Kind::Index) => true,
        (Literal::Text(Some(t)), _) => length.is_none_or(|n| t.trim_end().len() as u64 <= n),
        _ => true,
    }
}

fn characters(n: u64) -> String {
    format!("{n} character{}", if n == 1 { "" } else { "s" })
}

/// What can be done where FROM sends an item of the kind `from` to a record of the kind `to`, which MOVE cannot do.
fn remedy_of_from(from: &Kind, to: &Kind) -> crate::into::Remedy {
    use crate::into::Remedy;
    let has_decimals = matches!(from, Kind::Numeric(n) if n.scale > 0);
    match (from, to) {
        (Kind::Alphabetic | Kind::AlphanumericEdited, Kind::Numeric(_) | Kind::NumericEdited) => Remedy::ItemOfCharacters,
        (Kind::Numeric(_) | Kind::NumericEdited, Kind::Alphabetic) if !has_decimals => Remedy::RecordOfCharacters,
        (Kind::Numeric(_), Kind::Alphabetic | Kind::Alphanumeric | Kind::AlphanumericEdited) if has_decimals => Remedy::RecordWhichIsGroup,
        _ => Remedy::None,
    }
}

fn described(kind: &Kind) -> &'static str {
    match kind {
        Kind::Numeric(n) if n.scale > 0 => "a number with decimals",
        k => k.name(),
    }
}

/// For comparisons, where it also matters how numbers are kept.
fn compared(kind: &Kind) -> &'static str {
    match kind {
        Kind::Numeric(Numeric { form: Form::Binary, .. }) => "binary",
        Kind::Numeric(Numeric { form: Form::Packed, .. }) => "packed decimal",
        Kind::Numeric(Numeric { form: Form::Decimal, .. }) => "decimal",
        k => described(k),
    }
}

/// All in a condition, also in nested parentheses, in their order.
fn all_objects(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    for c in node.children().into_iter().filter(|c| c.is_node() && !c.is_node_named("operand")) {
        if c.is_node_named("relationObject") {
            out.push(c.clone());
        }
        out.extend(all_objects(&c));
    }
    out
}

/// Whether an expression has an operation, not counting those in subscripts.
fn has_below(node: &Rc<Tree>, name: &str) -> bool {
    node.children().iter().filter(|c| c.is_node() && !c.is_node_named("identifier")).any(|c| c.is_node_named(name) || has_below(c, name))
}

/// The word right before a node, if there is no other node between them.
fn keyword_of(s: &Rc<Tree>, node: &Rc<Tree>) -> String {
    let before = s.children().into_iter().take_while(|c| !Rc::ptr_eq(c, node)).filter(|c| c.is_node()).last();
    let words = keywords_before(s, node);
    let earlier = before.map(|b| keywords_before(s, &b)).unwrap_or_default();
    words[earlier.len()..].split_whitespace().rfind(|w| *w != "IN").unwrap_or_default().to_string()
}

/// The identifiers an expression calculates with.
fn collect_operands(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        if c.is_node_named("identifierAtom") {
            out.extend(c.child_named("identifier"));
        } else if c.is_node() {
            collect_operands(&c, out);
        }
    }
}

/// Whether a table can be named here without saying which occurrence.
fn is_whole_table(name: &Rc<Tree>) -> bool {
    const PLACES: [&str; 10] = [
        "lengthOf",
        "byteLengthOf",
        "numericLiteral", // Has LENGTH OF as well.
        "function",
        "functionWithoutKeyword",
        "searchStatement",
        "sortStatement",
        "mergeStatement",
        "unknown",
        "debugDeclarative",
    ];
    let mut at = name.clone();
    while let Some(parent) = at.parent().filter(|p| !p.is_node_named("statement")) {
        if is_counted(&parent) || PLACES.iter().any(|n| parent.is_node_named(n)) || parent.has_child("corresponding") {
            return true;
        }
        at = parent;
    }
    false
}

/// [RM] COUNT, COUNT-MAX and COUNT-MIN of a table: "such subscripting is prohibited in this context" (RM/COBOL Language Reference 12,
/// pp. 14, 516). INITIAL-VALUE and the others are of an item, which can have subscripts.
fn is_counted(register: &Rc<Tree>) -> bool {
    let word = || text_of(register).split_whitespace().next().map(str::to_uppercase);
    register.is_node_named("rmSpecialRegister") && word().is_some_and(|w| ["COUNT", "COUNT-MAX", "COUNT-MIN"].contains(&w.as_str()))
}

/// `None` for what we do not know enough about.
fn kind(item: &DataItem, stays_characters: bool) -> Option<Kind> {
    if item.is_group() {
        // [MF] A bit group is as a boolean item (HRLHLHPDF40V).
        if item.bit_group {
            return None;
        }
        return Some(if item.national_group { Kind::National } else { Kind::Group });
    }
    if item.incomplete || item.level == 66 {
        return None;
    }
    if let Some((digits, signed)) = item.layout.and_then(|l| item.usage.as_native(l.size)) {
        let bytes = item.layout.map(|l| l.size);
        return Some(Kind::Numeric(Numeric { form: Form::Binary, scale: 0, signed, digits: digits as i32, bytes, native: true }));
    }
    let form = match item.usage {
        Usage::Display | Usage::National => Form::Display,
        Usage::Binary | Usage::NativeBinary | Usage::CompX => Form::Binary,
        Usage::Packed => Form::Packed,
        Usage::Decimal | Usage::Unpacked => Form::Decimal,
        Usage::Float | Usage::Double => return Some(Kind::Float),
        Usage::Pointer => return Some(Kind::Pointer),
        Usage::Index => return Some(Kind::Index),
        _ => return None,
    };
    let p = item.picture.as_ref()?;
    let native = item.usage == Usage::NativeBinary;
    Some(match p.category {
        Category::Alphabetic => Kind::Alphabetic,
        // With COMP-X and COMP-5, PIC X(n) is a number of n bytes.
        // Where the storage rules do not know it, it is wrong.
        Category::Alphanumeric if form == Form::Binary => {
            if stays_characters {
                Kind::Alphanumeric
            } else {
                let bytes = Some(item.layout?.size);
                Kind::Numeric(Numeric { form, scale: 0, signed: false, digits: 0, bytes, native })
            }
        }
        Category::Alphanumeric => Kind::Alphanumeric,
        Category::AlphanumericEdited => Kind::AlphanumericEdited,
        Category::NumericEdited => Kind::NumericEdited,
        Category::ExternalFloat => Kind::Float,
        Category::National => Kind::National,
        // "the category of the item is considered to be numeric edited" (HRLHLHPDF404, and all standards).
        Category::Numeric if item.blank_when_zero && form == Form::Display => Kind::NumericEdited,
        Category::Numeric => Kind::Numeric(Numeric {
            form,
            scale: p.scale,
            signed: p.signed,
            digits: p.digits as i32 - p.scale,
            bytes: item.layout.map(|l| l.size).filter(|_| form == Form::Binary),
            native,
        }),
        Category::NationalEdited | Category::Dbcs | Category::Boolean => return None,
    })
}

/// How many characters an item has; of a table, one occurrence.
fn length(p: &Program, i: ItemId, kind: &Kind) -> Option<u64> {
    let item = &p.items[i];
    if item.is_group() && item.national_group {
        return item.layout.map(|l| l.size / 2).filter(|_| !item.children.iter().any(|&c| varies(p, c)));
    }
    if *kind == Kind::National || item.usage == Usage::National && !item.is_group() {
        return item.picture.as_ref().map(|p| p.positions as u64);
    }
    item.layout.map(|l| l.size).filter(|_| !item.children.iter().any(|&c| varies(p, c)))
}

/// See [`crate::moves::in_table`]. A part is alphanumeric, as in [`Checker::operand`].
pub(crate) fn in_table(p: &Program, item: ItemId, has_part: bool) -> Option<InTable> {
    let kind = kind(&p.items[item], p.stays_characters(item))?;
    Some(if has_part && kind != Kind::National { Kind::Alphanumeric } else { kind }.in_table())
}

/// How many characters an item has of which reference modification takes a part, if that is always the same.
pub(crate) fn characters_in(p: &Program, item: ItemId) -> Option<u64> {
    kind(&p.items[item], p.stays_characters(item)).and_then(|k| length(p, item, &k))
}

/// The value of something which is only an integer.
pub(crate) fn integer(node: &Rc<Tree>) -> Option<u64> {
    let text = text_of(node);
    text.chars().all(|c| c.is_ascii_digit()).then(|| text.parse().ok())?
}

/// Without DECIMAL-POINT IS COMMA, `1,2` is two numbers, while the grammar has
/// one node for it.
fn literals(node: &Rc<Tree>, comma: bool) -> Vec<(String, Literal)> {
    if let Some(l) = literal(node, comma) {
        return vec![(text_of(node), l)];
    }
    let text = text_of(node);
    let parts: Option<Vec<_>> =
        text.split(',').map(|t| Some((t.to_string(), Literal::Number(Constant::parse(t, '.')?)))).collect();
    parts.filter(|_| !comma).unwrap_or_default()
}

/// `None` for constants and others we do not know the value of.
fn literal(node: &Rc<Tree>, comma: bool) -> Option<Literal> {
    if node.has_child("concatenatedLiteral") {
        return None;
    }
    let value = node.child_named("literalValue")?;
    let plain = |l: &Rc<Tree>| {
        let text = text_of(l);
        let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
        // Other characters may take more than one byte.
        inner.is_ascii().then(|| inner.replace(&format!("{quote}{quote}"), &quote.to_string()))
    };
    if let Some(l) = value.child_named("alphanumericLiteral") {
        return Some(Literal::Text(plain(&l)));
    }
    if let Some(n) = value.child_named("numericLiteral") {
        if let Some(o) = n.child_named("octalLiteral") {
            return Constant::parse(&octal_literal(&text_of(&o))?, '.').map(Literal::Number);
        }
        let n = n.child_named("integerLiteral").or_else(|| n.child_named("decimal"))?;
        return Constant::parse(&text_of(&n), if comma { ',' } else { '.' }).map(Literal::Number);
    }
    let f = value.child_named("figurativeConstant")?;
    if f.has_child("zero") {
        return Some(Literal::Zero);
    }
    if let Some(l) = f.child_named("literal") {
        return match literal(&l, comma)? {
            Literal::Text(t) => Some(Literal::Repeated(t)),
            _ => None,
        };
    }
    let text = text_of(&f).to_uppercase();
    ["SPACE", "HIGH-VALUE", "LOW-VALUE", "QUOTE"].iter().any(|w| text.contains(w)).then_some(Literal::Figurative)
}
