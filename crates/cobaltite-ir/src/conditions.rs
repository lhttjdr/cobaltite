//! Conditions, with their abbreviations.
//!
//! In `X = 9 AND A = 1 OR 2` the tree has `A = 1 OR 2` as one relation, but
//! AND goes before OR also there. In `NOT A = 1 OR 2` the NOT is only for the
//! first one. So conditions are first made into a flat list, and then put
//! together by the rules of precedence.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_core::util::DoubleByteCode;
use cobaltite_rules::of_dialect::{ConditionNames, InParentheses, OmittedArguments};
use cobaltite_runtime::{Class, DbcsForm, Decimal, Figurative, Kind, Mixed, Number, Repr, SignPlace};
use cobaltite_semantics::{Category, Definition, ProgramId, Target};

use crate::activations::two_functions;
use crate::length::Length;
use crate::lower::Lowerer;
use crate::national::{as_bytes, DbcsLiteral};
use crate::operands::{decimals, is_floating, number_of, unquoted, Value};
use crate::syntax::{error, internal, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

/// [MF] The class condition of a WHEN without the identifier, for a subject which is no item. "If identifier-1 is a function-identifier,
/// it must reference an alphanumeric or national function" (HRLHLHPDF60H); that is not executed, as in IF.
fn no_item(value: &Value, node: &Rc<Tree>) -> Result<Condition> {
    match value {
        Value::Operand(Operand::Function(_)) => error(node, "not supported: a class condition for the function which is the subject of this WHEN"),
        _ => error(node, "the subject of this WHEN is neither an item nor a function which gives characters, and cannot have a class condition (HRLHLHPDF60H)"),
    }
}

type Part = crate::syntax::Part;

enum Item {
    Not,
    And,
    Or,
    /// With the condition in parentheses which it opens.
    Open(Rc<Tree>),
    Close,
    /// With the source node it was lowered from.
    Condition(Condition, Rc<Tree>),
    /// A condition-name or switch written where an abbreviated relation could have its object, as `C` in `A = 1 OR C`;
    /// with where it is written. Right after a subject or an operator it is an object, which is refused (T0423).
    /// With whether it is the name of a switch status.
    Named(Condition, Rc<Tree>, bool),
    /// With whether it is a DBCS literal of Micro Focus, and which, and where it is written.
    Subject(Value, DbcsLiteral, Rc<Tree>),
    Relation(Operator),
    Object(Value, DbcsLiteral, Rc<Tree>),
}

/// A condition as `Reader` builds it, with its simple conditions apart, so that an activation stands in the block of its own.
#[derive(Clone)]
pub(crate) enum Shape {
    And(Box<Shape>, Box<Shape>),
    Or(Box<Shape>, Box<Shape>),
    Not(Box<Shape>),
    Leaf(Leaf),
}

/// A simple condition: its lowered condition, its own source nodes, the subject which it leaves out if it is a relation, and the
/// node where its branch stands.
#[derive(Clone)]
pub(crate) struct Leaf {
    pub condition: Condition,
    pub nodes: Vec<Rc<Tree>>,
    pub subject: Option<Rc<Tree>>,
    pub at: Rc<Tree>,
}

impl Shape {
    /// The condition which the same reader gives without the split.
    pub(crate) fn condition(&self) -> Condition {
        match self {
            Shape::And(a, b) => and(a.condition(), b.condition()),
            Shape::Or(a, b) => or(a.condition(), b.condition()),
            Shape::Not(a) => not(a.condition()),
            Shape::Leaf(l) => l.condition.clone(),
        }
    }

    /// Whether a simple condition has a reference which the statement prepared.
    pub(crate) fn has_activation(&self, l: &Lowerer) -> bool {
        match self {
            Shape::And(a, b) | Shape::Or(a, b) => a.has_activation(l) || b.has_activation(l),
            Shape::Not(a) => a.has_activation(l),
            Shape::Leaf(leaf) => l.prepared_under(&leaf.nodes).next().is_some() || l.prepared_under(leaf.subject.as_slice()).next().is_some(),
        }
    }
}

/// A condition with a reference: `Split` when it is lowered simple condition by simple condition, `One` as today.
#[derive(Clone)]
pub(crate) enum Plan {
    One(Condition),
    Split(Shape),
}

/// The operator of a relation.
struct Operator {
    /// Without its NOT.
    relation: Relation,
    has_not: bool,
    /// GREATER, `>`, LESS, `<`, EQUAL or `=`: a NOT before it is always part of it.
    is_simple: bool,
    node: Rc<Tree>,
}

/// The subject of an `EVALUATE` as read before the first WHEN, with the node of a condition subject, which is not lowered yet.
pub(crate) enum SubjectForm {
    Truth(bool),
    Value(Value, DbcsLiteral),
    Condition(Rc<Tree>),
}

/// What an EVALUATE is about.
#[derive(Clone)]
pub(crate) enum Subject {
    Truth(bool),
    Condition(Condition),
    /// [MF] With whether it is a DBCS literal (HRLHLHDBCS01S014), and which.
    Value(Value, DbcsLiteral),
}

/// A value of a level 88, or the first and last one of a range.
pub(crate) struct ConditionValue {
    pub low: Operand,
    pub high: Option<Operand>,
    pub node: Rc<Tree>,
    /// [MF] Whether they are DBCS literals.
    pub dbcs: bool,
}

/// A constant-name in the place of a literal, and the literal of its entry, if that is all of the entry.
struct Named {
    name: Rc<Tree>,
    literal: Option<Rc<Tree>>,
}

impl Lowerer<'_> {
    pub fn condition(&self, node: &Rc<Tree>) -> Result<Condition> {
        self.condition_about(node, None)
    }

    /// With coverage, a simple condition as one which tells what it gave (C2, MC/DC), at its node;
    /// the decision which it is in numbers it, see `Lowerer::counted`.
    pub fn observed(&self, c: Condition, node: &Tree) -> Condition {
        match self.coverage {
            true => Condition::Observed { decision: usize::MAX, index: usize::MAX, position: self.source_place(node), inner: Box::new(c) },
            false => c,
        }
    }

    fn condition_about(&self, node: &Rc<Tree>, subject: Option<(Value, DbcsLiteral)>) -> Result<Condition> {
        self.condition_about_in(node, subject, false)
    }

    /// `opened`: the condition is in parentheses which the caller has read, as an object of a WHEN is in `WHEN (= C)`.
    fn condition_about_in(&self, node: &Rc<Tree>, subject: Option<(Value, DbcsLiteral)>, opened: bool) -> Result<Condition> {
        Ok(self.shape_about(node, subject, None, opened)?.condition())
    }

    /// The condition of a statement, with its simple conditions apart: `IF`, `PERFORM UNTIL`, `SEARCH WHEN` and a condition
    /// subject of `EVALUATE`.
    pub(crate) fn condition_shape(&self, node: &Rc<Tree>) -> Result<Shape> {
        self.shape_about(node, None, None, false)
    }

    /// A partial-expression object of `EVALUATE` with the subject it is compared with. `subject_node`: of a subject which each simple
    /// condition evaluates again.
    pub(crate) fn condition_shape_about(&self, node: &Rc<Tree>, subject: (Value, DbcsLiteral), subject_node: Option<Rc<Tree>>, opened: bool) -> Result<Shape> {
        self.shape_about(node, Some(subject), subject_node, opened)
    }

    fn shape_about(&self, node: &Rc<Tree>, subject: Option<(Value, DbcsLiteral)>, subject_node: Option<Rc<Tree>>, opened: bool) -> Result<Shape> {
        let mut items = Vec::new();
        self.flatten(node, &mut items)?;
        let evaluated = subject.is_some();
        let mut r = Reader {
            lowerer: self,
            node,
            items: items.into_iter().peekable(),
            subject,
            subject_node,
            relation: None,
            relation_node: None,
            evaluated,
            opened,
            ended: None,
            unsettled_not: None,
        };
        let out = r.or()?;
        match r.items.next() {
            None => Ok(out),
            // A condition read by `Reader::or` ends where only AND, OR or a closing parenthesis may follow, and the
            // grammar gives no tree with anything else after it.
            Some(_) => internal(node, "a condition with more after its end"),
        }
    }

    /// Whether a condition is lowered simple condition by simple condition: when one of them has a reference.
    pub(crate) fn plan_of(&self, shape: Shape) -> Plan {
        match shape.has_activation(self) {
            true => Plan::Split(shape),
            false => Plan::One(shape.condition()),
        }
    }

    /// Compiles a shape to blocks with its two targets. `next`: the block after the last branch. `outside`: what an `EVALUATE` has
    /// beside the condition which a function can change (design/mf-user-functions.md, "`EVALUATE` without points").
    pub(crate) fn compile_shape(&mut self, shape: Shape, yes: BlockId, no: BlockId, next: BlockId, outside: &[Rc<Tree>]) -> Result<()> {
        match shape {
            Shape::Leaf(leaf) => {
                self.emit_leaf(&leaf, outside)?;
                self.end(End::Branch { condition: leaf.condition, yes, no }, &leaf.at, next);
                Ok(())
            }
            Shape::And(a, b) => {
                let mid = self.block();
                self.compile_shape(*a, mid, no, mid, outside)?;
                self.current = mid;
                self.compile_shape(*b, yes, no, next, outside)
            }
            Shape::Or(a, b) => {
                let mid = self.block();
                self.compile_shape(*a, yes, mid, mid, outside)?;
                self.current = mid;
                self.compile_shape(*b, yes, no, next, outside)
            }
            Shape::Not(a) => self.compile_shape(*a, no, yes, next, outside),
        }
    }

    /// The activations of a simple condition: that of the subject which it leaves out, again each time ("as if the last preceding
    /// stated subject were inserted", fti1742953047321), then that of what is written in it.
    fn emit_leaf(&mut self, leaf: &Leaf, outside: &[Rc<Tree>]) -> Result<()> {
        let subject = leaf.subject.as_slice();
        let of_subject = self.prepared_under(subject).next();
        let own = self.prepared_under(&leaf.nodes).next();
        // No page tells the order of two functions of one relation; it cannot be seen where one only computes.
        if let (Some(a), Some(b)) = (of_subject, own) {
            if !self.computes_only(a) && !self.computes_only(b) {
                return error(&leaf.at, two_functions(&self.prepared_name(a), &self.prepared_name(b)));
            }
        }
        if let Some(key) = of_subject {
            let outside: Vec<Rc<Tree>> = leaf.nodes.iter().chain(outside).cloned().collect();
            self.emit_activation(key, subject, &outside, &leaf.at)?;
        }
        if let Some(key) = own {
            let outside: Vec<Rc<Tree>> = subject.iter().chain(outside).cloned().collect();
            self.emit_activation(key, &leaf.nodes, &outside, &leaf.at)?;
        }
        Ok(())
    }

    /// Compiles a plan: `One` as the `End::Branch` of today, `Split` simple condition by simple condition.
    pub(crate) fn compile_plan(&mut self, plan: Plan, yes: BlockId, no: BlockId, next: BlockId, node: &Tree) -> Result<()> {
        match plan {
            Plan::One(condition) => {
                self.end(End::Branch { condition, yes, no }, node, next);
                Ok(())
            }
            Plan::Split(shape) => {
                self.cases = None;
                self.compile_shape(shape, yes, no, next, &[])
            }
        }
    }

    fn flatten(&self, node: &Rc<Tree>, out: &mut Vec<Item>) -> Result<()> {
        match node.name().unwrap_or_default() {
            "condition" | "disjunction" | "conjunction" | "negation" | "parenthesizedCondition" | "relationCondition"
            | "abbreviatedDisjunction" | "abbreviatedConjunction" | "abbreviatedNegation" | "relationObject" => {
                for p in parts(node) {
                    match p {
                        Part::Node(n) => self.flatten(&n, out)?,
                        Part::Word(w) => out.push(match w.as_str() {
                            "NOT" => Item::Not,
                            "AND" => Item::And,
                            "OR" => Item::Or,
                            "(" => Item::Open(node.clone()),
                            ")" => Item::Close,
                            // [GC] The grammar takes XOR for GnuCOBOL, but GnuCOBOL 3.2 does not implement it: "XOR ... No"
                            // in its list of reserved words (GnuCOBOL Manual 3.2-dev, Appendix B, p. 64), and cobc 3.2 says
                            // "'XOR' is a reserved word, but isn't supported" (measured 2026-12-25, -std=default, mf, ibm).
                            "XOR" => {
                                return error(node, "XOR is a reserved word which GnuCOBOL does not implement (GnuCOBOL Manual 3.2-dev, \
                                                    Appendix B, p. 64; cobc 3.2: \"'XOR' is a reserved word, but isn't supported\")")
                            }
                            // NOT, AND, OR, XOR and parentheses are the only words of these rules.
                            _ => return internal(node, "a word of a condition"),
                        }),
                    }
                }
            }
            "true" => out.push(Item::Condition(Condition::Always(true), node.clone())),
            "false" => out.push(Item::Condition(Condition::Always(false), node.clone())),
            "relationSubject" => {
                let inner = self.parenthesized_operand(&only(node)?)?;
                let (value, is_dbcs) = self.relation_operand(&inner)?;
                out.push(Item::Subject(value, is_dbcs, node.clone()));
            }
            "relop" => out.push(Item::Relation(operator(node)?)),
            "operand" => {
                let inner = only(node)?;
                if let Some(c) = self.switch_condition(&inner)? {
                    out.push(Item::Named(self.observed(c, &inner), inner.clone(), true));
                    return Ok(());
                }
                // It looks like an abbreviation, but the name is a condition.
                match self.condition_name(&inner) {
                    Some(i) => out.push(Item::Named(self.observed(self.named_condition(&inner, i)?, &inner), inner.clone(), false)),
                    None => {
                        let inner = self.parenthesized_operand(&inner)?;
                        let (value, is_dbcs) = self.relation_operand(&inner)?;
                        out.push(Item::Object(value, is_dbcs, inner.clone()));
                    }
                }
            }
            "signCondition" => {
                // A sign condition starts with an arithmetic expression in the grammar.
                let Some(e) = node.child_named("arithmeticExpression") else { return internal(node, "a sign condition without its expression") };
                out.push(Item::Condition(self.observed(self.sign(Value::Expression(self.raw(&e)?), node)?, node), node.clone()));
            }
            "classCondition" => out.push(Item::Condition(self.observed(self.class(node)?, node), node.clone())),
            "likeCondition" => out.push(Item::Condition(self.observed(self.like(node)?, node), node.clone())),
            "conditionNameCondition" => {
                let name = only(node)?;
                if let Some(c) = self.switch_condition(&name)? {
                    out.push(Item::Condition(self.observed(c, &name), node.clone()));
                    return Ok(());
                }
                match self.condition_name(&name) {
                    Some(i) => out.push(Item::Condition(self.observed(self.named_condition(&name, i)?, &name), node.clone())),
                    // [MF] A bit data item of one position (HHPTCHPTIP05).
                    None => match self.bit_value(&name)? {
                        Some(value) => {
                            let c = self.written_boolean_condition(node, &value)?;
                            out.push(Item::Condition(self.observed(c, &name), node.clone()));
                        }
                        None => return error(node, format!("{} is not a condition", text_of(node))),
                    },
                }
            }
            // [MF] A boolean expression of one position.
            "booleanCondition" => {
                let e = only(node)?;
                let c = match self.boolean_operand(&e)? {
                    Some(value) => self.written_boolean_condition(node, &value)?,
                    None => return error(node, format!("{} is not a condition, as its operands are not boolean (HRLHLHPDF903)", upper(node))),
                };
                out.push(Item::Condition(self.observed(c, node), node.clone()));
            }
            "omittedArgumentCondition" => out.push(Item::Condition(self.observed(self.omitted(node)?, node), node.clone())),
            "instanceCondition" => out.push(Item::Condition(self.observed(self.instance_condition(node)?, node), node.clone())),
            // The kinds of simple conditions which are not executed, each with its page.
            "containsCondition" => {
                return error(node, format!(
                    "not supported: {}, a contains-expression of managed COBOL (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16), as Cobaltite does \
                     not execute managed COBOL",
                    upper(node)
                ))
            }
            "databaseCondition" => {
                return error(node, format!(
                    "not supported: {}, a database condition of the XDM/SD simulation of Hitachi (19.1.2 (12), pp. 372-373 of 3021-3-605-60), \
                     as Cobaltite has no such database",
                    upper(node)
                ))
            }
            // The rules above are all which simpleCondition and relationCondition have.
            _ => return internal(node, "a kind of condition"),
        }
        Ok(())
    }

    /// The omitted-argument condition, `data-name-1 IS [NOT] OMITTED` (ISO/IEC FCD 1989:2001 8.8.4.1.7), by the rules of:
    /// - Micro Focus: HRLHLHPDF60L, from level 12 (see `before_net_express_4`); data-name-1 is a formal
    ///   parameter of the source element (syntax rule 1);
    /// - GnuCOBOL: no manual of 3.2 tells it. The OpenCOBOL 1.1 Programmers Guide (2009) has it as a class condition,
    ///   whose identifier "must be a LINKAGE SECTION item defined on the USING clause" (6.1.4.2.2, note 6, p. 6-6), and
    ///   cobc 3.2 (measured 2026-12-25, -std=default and mf) finds omitted what OMITTED and a trailing argument left out
    ///   give, as Micro Focus and the FCD tell (general rule 1). A parameter passed on while omitted, and a null address,
    ///   which no document tells, are the points UCA001 and UCA002, decided where they happen in the interpreter.
    ///
    /// Others are refused, as only these manuals were read for it. So is the condition in a program for CICS, which CICS
    /// gives DFHEIBLK and DFHCOMMAREA. In a program with an ENTRY statement it is that of the entry point which was called
    /// (HRLHLHPDF902): a parameter which its USING does not have got no argument.
    fn omitted(&self, node: &Rc<Tree>) -> Result<Condition> {
        use cobaltite_semantics::{Definition, Target};
        let text = upper(node);
        let family = self.program.settings.rules.dialect_for_texts().0;
        let rule = match self.dialect().omitted_arguments {
            OmittedArguments::MicroFocus => "HRLHLHPDF60L, syntax rule 1",
            OmittedArguments::GnuCobol => "OpenCOBOL 1.1 Programmers Guide, 6.1.4.2.2, note 6, p. 6-6",
            OmittedArguments::Refused => {
                return error(node, format!(
                    "not supported: the omitted-argument condition {text} (ISO/IEC FCD 1989:2001 8.8.4.1.7) by the rules of {}, as \
                     Cobaltite executes it only by those of Micro Focus (HRLHLHPDF60L) and GnuCOBOL",
                    if family.is_empty() { "no dialect" } else { family }
                ))
            }
        };
        if let Some(why) = self.before_net_express_4("the omitted-argument condition", &text, self.dialect().omitted_and_instance_conditions, "lrpdf6") {
            return error(node, why);
        }
        if self.cics_area.is_some() {
            return error(node, format!(
                "not supported: the omitted-argument condition {text} in a program for CICS, which CICS gives DFHEIBLK and DFHCOMMAREA, \
                 while the condition is told for the arguments of a CALL (HRLHLHPDF60L)"
            ));
        }
        let Some(name) = node.child_named("dataName") else { return internal(node, "an omitted-argument condition without its data-name") };
        let n = match self.resolved(&name)? {
            Some(Target { program, definition: Definition::Item(i) }) if program == self.id => self.number_of_parameter(i),
            _ => None,
        };
        let Some(n) = n else {
            return error(&name, format!(
                "{} is not a formal parameter of this program, which the data-name of the omitted-argument condition {text} has to be ({rule})",
                upper(&name)
            ));
        };
        let c = Condition::Omitted(n);
        Ok(if node.has_child("not") { Condition::Not(Box::new(c)) } else { c })
    }

    /// A condition-name (or the name of a switch status) written as the object of a relation condition, as in `IF A = C`,
    /// `A = 1 OR = C` or `EVALUATE A WHEN = C`: the operands of a relation condition are identifiers, literals,
    /// arithmetic expressions and index-names, and a condition-name is none of them. Refused before anything runs,
    /// instead of taking the condition alone and dropping the comparison (T0423).
    ///
    /// [GC] No manual of GnuCOBOL tells it; cobc 3.2 was measured (2026-12-25, -std=default, mf, ibm, cobol85;
    /// docs/evidence/README.md). Where it takes the condition alone, dropping the operator and its NOT without a warning,
    /// that is the point UDT044, which `measured` follows; where it refuses or stops, Cobaltite refuses with what it did.
    fn condition_name_as_object(&self, c: Condition, at: &Rc<Tree>, form: Form) -> Result<Condition> {
        let (family, version) = self.program.settings.rules.dialect_for_texts();
        let name = upper(at);
        let refused = |pages: &str| error(at, format!("{name} is a condition-name, and cannot be the object of a relation condition: {pages}"));
        let pages = match family {
            "MF" => "the operands of a relation condition are identifiers, literals and arithmetic expressions (HRLHLHPDF60A)",
            "ISO" if version == Some("1985") => {
                "the operands of a relation condition are identifiers, literals, arithmetic expressions and index-names (ANSI X3.23-1985 \
                 6.3.1.1, VI-54)"
            }
            "ISO" => {
                "the operands of a relation condition are identifiers, literals, arithmetic expressions and index-names (ISO/IEC FCD \
                 1989:2001 8.8.4.1.1.1)"
            }
            "IBM" => {
                "the operands of a general relation condition are identifiers, literals, arithmetic expressions and index-names \
                 (Enterprise COBOL 4.2 Language Reference, \"General relation conditions\", p. 279)"
            }
            "ACU" => {
                "the operands of a relation condition are arithmetic expressions, data names and literals (ACUCOBOL-GT 8.1.3 Reference \
                 Manual, 6.3.1, pp. 6-8 to 6-9)"
            }
            _ if self.dialect().condition_names_as_operands == ConditionNames::GnuCobol => return self.condition_name_as_object_of_gnucobol(c, at, form, &name),
            _ => {
                "Cobaltite does not take one there, as the rules were looked up only in the manuals of Micro Focus, ISO, IBM, \
                 ACUCOBOL-GT and GnuCOBOL"
            }
        };
        refused(pages)
    }

    /// [GC] What cobc 3.2 does with each form, measured 2026-12-25 with -std=default, mf, ibm and cobol85:
    /// - it takes the condition alone, dropping the operator, NOT included: a condition-name after an abbreviation, as
    ///   `A = 3 OR = C`, `A = 3 OR NOT = C`, `A > 3 OR < C`; a switch status in every form but the two below, as `A = S`,
    ///   `NOT A = S`, `(A = S)`, `A NOT = S`, `A = 3 OR = S`, `EVALUATE A WHEN = S`, `WHEN NOT = S`;
    /// - "invalid expression: unfinished expression": the first in parentheses without its subject, as `A = 3 OR (= C)`; a
    ///   condition-name with its subject, as `A = C`, `A NOT = C`, `A = 3 OR A = C`, `A = 3 OR NOT A = C`,
    ///   `A = 3 OR (A = C)`, or after the operator of a WHEN, as `WHEN = C`, `WHEN NOT = C`;
    /// - "unknown (signal)", the compiler stops: a condition-name with its subject where the condition begins with NOT or
    ///   a parenthesis, as `NOT A = C`, `NOT (A = C)`, `(A = C)`, `((A = C))`;
    /// - "unknown (signal)" also for any object of a WHEN in parentheses, as `WHEN (= C)`, `WHEN (= S)`, `WHEN (= 2)`;
    /// - "syntax error": an abbreviation in a WHEN, as `WHEN = 3 OR = C`, whatever the object.
    fn condition_name_as_object_of_gnucobol(&self, c: Condition, at: &Rc<Tree>, form: Form, name: &str) -> Result<Condition> {
        let did = |what: &str| format!("{name} is a condition-name as the object of a relation condition, which no manual of GnuCOBOL tells; {what} (measured 2026-12-25)");
        if form.evaluated && form.abbreviated {
            return error(at, did("cobc 3.2 gives \"syntax error\" for an abbreviation in a WHEN, as WHEN = 3 OR = C"));
        }
        if form.evaluated && form.opened {
            return error(at, did("cobc 3.2 stops with \"unknown (signal)\" on an object of a WHEN in parentheses, as WHEN (= C), and on WHEN (= 2) too"));
        }
        if form.opened && !form.subject {
            return error(at, did("cobc 3.2 says \"invalid expression: unfinished expression\" when it is the first in parentheses without its subject"));
        }
        if !form.switch && form.evaluated {
            return error(at, did("cobc 3.2 says \"invalid expression: unfinished expression\" after the operator of a WHEN"));
        }
        if !form.switch && form.subject {
            return error(at, did(
                "cobc 3.2 says \"invalid expression: unfinished expression\" when the relation has its subject, and stops with \"unknown \
                 (signal)\" when the condition begins with NOT or a parenthesis before it",
            ));
        }
        let place = did("cobc 3.2 takes the condition alone, dropping the operator and its NOT");
        match self.decide("UDT044", &place) {
            Ok(_) => Ok(c),
            Err(text) => error(at, text),
        }
    }

    /// An abbreviated relation after a condition-name or switch status in the same sequence, as `3` in
    /// `A = 1 OR F-ON AND = 3` or `A = 1 OR F-ON OR 3`: the insertion of an omitted subject and relational operator ends
    /// at a complete simple condition, so this relation has no subject. Refused before anything runs, instead of
    /// comparing A with 3 (T0427). `at` is where the relation is written, `ended` the condition-name.
    ///
    /// [GC] No manual of GnuCOBOL tells it; cobc 3.2 carries the subject and the operator past the condition-name in
    /// every form measured (2026-12-25, -std=default, mf, ibm, cobol85; docs/evidence/README.md), which is the point
    /// UDT045, which `measured` follows.
    fn carried_past_condition_name(&self, at: &Rc<Tree>, ended: &Rc<Tree>) -> Result<()> {
        let (family, version) = self.program.settings.rules.dialect_for_texts();
        let (object, name) = (upper(at), upper(ended));
        let pages = match family {
            "MF" => "HRLHLHPDF60Q",
            "ISO" if version == Some("1985") => "ANSI X3.23-1985 6.3.3, VI-61",
            "ISO" => "ISO/IEC FCD 1989:2001 8.8.4.2.4.3, general rule 1",
            "IBM" => "Enterprise COBOL 4.2 Language Reference, \"Abbreviated combined relation conditions\", rule 10b, p. 297",
            "ACU" => "ACUCOBOL-GT 8.1.3 Reference Manual, 6.3.8, p. 6-16",
            _ if self.dialect().condition_names_as_operands == ConditionNames::GnuCobol => {
                let place = format!(
                    "the relation of {object} after the condition-name {name} leaves out its subject, which no manual of GnuCOBOL tells \
                     how to insert; cobc 3.2 inserts the subject and operator stated before {name} (measured 2026-12-25)"
                );
                return match self.decide("UDT045", &place) {
                    Ok(_) => Ok(()),
                    Err(text) => error(at, text),
                };
            }
            _ => {
                return error(at, format!(
                    "the relation of {object} after the condition-name {name} leaves out its subject, and Cobaltite does not insert one \
                     past a condition-name, as the rules were looked up only in the manuals of Micro Focus, ISO, IBM, ACUCOBOL-GT and \
                     GnuCOBOL"
                ))
            }
        };
        error(at, format!(
            "the relation of {object} after the condition-name {name} has no subject: the insertion of an omitted subject and \
             relational operator ends at a complete simple condition ({pages})"
        ))
    }

    /// `node` has the sign, and maybe a NOT.
    fn sign(&self, value: Value, node: &Rc<Tree>) -> Result<Condition> {
        let sign = node.child_named("signType").map(|s| upper(&s)).unwrap_or_default();
        let relation = match sign.as_str() {
            "POSITIVE" => Relation::Greater,
            "NEGATIVE" => Relation::Less,
            _ => Relation::Equal,
        };
        let relation = if node.has_child("not") { relation.inverse() } else { relation };
        compared(self, value, relation, Value::Operand(Operand::Figurative(Figurative::Zero)), node)
    }

    /// [RM] The LIKE condition (Language Reference Manual of RM/COBOL 12, pp. 209-217): the subject
    /// is an alphanumeric item or literal, the pattern one as well. A literal pattern which is not
    /// one is an error here; that of an item makes the condition false when it is executed.
    fn like(&self, node: &Rc<Tree>) -> Result<Condition> {
        let operands: Vec<_> = nodes(node).into_iter().filter(|n| !n.is_node_named("not")).collect();
        let [subject, pattern] = operands.as_slice() else { return unsupported(node) };
        let words: Vec<String> = parts(node).into_iter().filter_map(|p| match p {
            Part::Word(w) => Some(w.to_uppercase()),
            Part::Node(_) => None,
        }).collect();
        let says = |word: &str| words.iter().any(|w| w == word);
        let (left, right) = match (says("TRIMMED"), says("LEFT"), says("RIGHT")) {
            (false, ..) => (false, false),
            (true, true, _) => (true, false),
            (true, _, true) => (false, true),
            (true, false, false) => (true, true),
        };
        let alphanumeric = |n: &Rc<Tree>, what: &str| match self.operand(n)? {
            Operand::Item(p) if matches!(*p.kind, Kind::Text | Kind::RightText) => Ok(Operand::Item(p)),
            Operand::Item(p) if matches!(*p.kind, Kind::Pointer(_)) && what == "pattern" => {
                error(n, format!("not supported: the pattern in the pointer {}, which only C$CompilePattern of RM/COBOL makes", p.name))
            }
            Operand::Text(t) => Ok(Operand::Text(t)),
            _ => error(n, format!("the {what} of LIKE has to be an alphanumeric item or a nonnumeric literal, not {}", text_of(n))),
        };
        let (subject, pattern) = (alphanumeric(subject, "subject")?, alphanumeric(pattern, "pattern")?);
        if let Operand::Text(t) = &pattern {
            match cobaltite_runtime::pattern::Pattern::compile(t) {
                Ok(_) => {}
                Err(cobaltite_runtime::pattern::Wrong::Invalid(why)) => return error(node, format!("the pattern of LIKE is not valid: {why}")),
                Err(cobaltite_runtime::pattern::Wrong::Unknown(why)) => return error(node, why),
            }
        }
        let how = cobaltite_runtime::pattern::Like { left, right, any_case: says("CASE-INSENSITIVE"), strip: matches!(pattern, Operand::Item(_)) };
        let like = Condition::Like(subject, pattern, how);
        Ok(if node.has_child("not") { Condition::Not(Box::new(like)) } else { like })
    }

    fn class(&self, node: &Rc<Tree>) -> Result<Condition> {
        let Some(item) = node.child_named("identifier") else { return unsupported(node) };
        let place = self.place(&item, Length::Sent)?;
        self.class_of(place, node)
    }

    /// [MF] WHEN with a class condition without the identifier: the text after the selection subject has to be a valid
    /// conditional expression (HRLHLHPDF903, syntax rule 8), and a class condition is of an identifier only (HRLHLHPDF60H).
    fn class_of_subject(&self, value: Value, node: &Rc<Tree>) -> Result<Condition> {
        // The grammar takes it in every dialect.
        if self.rules.surroundings != cobaltite_rules::Surroundings::MicroFocus {
            return unsupported(node);
        }
        match value {
            Value::Operand(Operand::Item(place)) => self.class_of(place, node),
            other => no_item(&other, node),
        }
    }

    /// The class condition `node`, which has the class and NOT, of `place`.
    fn class_of(&self, place: Place, node: &Rc<Tree>) -> Result<Condition> {
        // [MF] "Class conditions cannot be used for external floating-point items" (HRLHLHPDF60H).
        if matches!(&*place.kind, Kind::ExternalFloat(_)) {
            return error(node, format!("{} cannot be used in a class condition, as class conditions cannot be used for external floating-point items", place.name));
        }
        let Some(class) = node.child_named("classType") else { return unsupported(node) };
        let is_micro_focus = self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus;
        // Of Micro Focus, the class tests of DBCS items are DBCS, KANJI and JAPANESE; with CHARSET"ASCII" DBCS
        // and KANJI ask the operating system which characters are valid, and JAPANESE only names double-byte
        // Japanese and single-byte katakana (HRLHLHDBCS0ZU903).
        match *place.kind {
            // NCHAR: IS JAPANESE is true if all characters are "valid single-byte Katakana or double-byte characters,
            // or if the data item contains all spaces" (lhedbc0u.htm of Net Express 5.1 WP1); Visual COBOL names
            // double-byte Japanese characters and half-width katakana, without the spaces (HRLHLHEDBC0U). Neither
            // tells which pairs of bytes are valid characters, nor which spaces.
            Kind::Dbcs(Some(_), _, Some(_)) => {
                let why = "as no page tells which pairs of bytes are valid double-byte characters, and Net Express 5.1 WP1 counts an item of \
                           spaces only while Visual COBOL does not (lhedbc0u.htm, HRLHLHEDBC0U)";
                return error(node, format!("not supported: a class condition for {}, which is of class NCHAR, {why}", place.name));
            }
            Kind::Dbcs(Some(_), ..) => {
                let why = "as the operating system tells which characters are valid for DBCS and KANJI, and the page does not tell which are for JAPANESE (HRLHLHDBCS0ZU903)";
                return error(node, format!("not supported: a class condition for {}, which has DBCS characters, {why}", place.name));
            }
            Kind::Dbcs(None, ..) => return error(node, format!("not supported: a class condition for {}, which has DBCS characters", place.name)),
            _ => {}
        }
        if let Some(name) = class.child_named("name") {
            let place = if self.is_native_number(&place) { self.bytes_of_native(&place) } else { place };
            let test = self.class_by_name(&place, &name, node)?;
            return Ok(if node.has_child("not") { not(test) } else { test });
        }
        let class = match upper(&class).as_str() {
            "NUMERIC" => Class::Numeric,
            "ALPHABETIC" if self.program.settings.alphabetic_is_upper_case() => Class::AlphabeticUpper,
            "ALPHABETIC" => Class::Alphabetic,
            "ALPHABETIC-LOWER" => Class::AlphabeticLower,
            "ALPHABETIC-UPPER" => Class::AlphabeticUpper,
            _ => return unsupported(node),
        };
        if is_floating(&place) {
            return error(node, format!("not supported: a class condition for {}, which is in floating point", place.name));
        }
        if self.is_native_number(&place) {
            if class == Class::Numeric {
                return Ok(Condition::Always(!node.has_child("not")));
            }
            let place = self.bytes_of_native(&place);
            let test = self.unless_empty(&place, Condition::Class(place.clone(), class), node)?;
            return Ok(if node.has_child("not") { not(test) } else { test });
        }
        if let Kind::Number(n) = &*place.kind {
            let is_binary = matches!(n.repr, Repr::Binary | Repr::WholeBinary | Repr::Native { .. } | Repr::Wrapped { .. });
            if class != Class::Numeric || (is_binary && !is_micro_focus) {
                return error(node, format!("{} cannot have this class condition", place.name));
            }
            if is_binary {
                let test = self.binary_is_numeric(&place, *n)?;
                return Ok(if node.has_child("not") { not(test) } else { test });
            }
        }
        // [MF] "The NUMERIC test cannot be used with an item whose data description describes the item as alphabetic" (HRLHLHPDF60H).
        // A part of one is alphanumeric.
        if class == Class::Numeric && is_micro_focus && place.part.is_none() && self.is_elementary_alphabetic(&place) {
            return error(node, format!("{} cannot have this class condition", place.name));
        }
        let test = self.unless_empty(&place, Condition::Class(place.clone(), class), node)?;
        Ok(if node.has_child("not") { not(test) } else { test })
    }

    /// The test for the class `name` of the CLASS clause.
    fn class_by_name(&self, place: &Place, name: &Rc<Tree>, node: &Rc<Tree>) -> Result<Condition> {
        if place.kind.is_national() {
            return error(node, format!("{} has national characters, and cannot have this class condition", place.name));
        }
        // [MF] "The class-name-1 test must not be used with an item whose data description describes the item as numeric" (HRLHLHPDF60H).
        if self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus && matches!(&*place.kind, Kind::Number(_)) {
            return error(node, format!("{} cannot have this class condition", place.name));
        }
        self.unless_empty(place, self.class_of_program(place.clone(), name)?, node)
    }

    /// [MF] The class of a WHEN which is only a name of the CLASS clause, a class condition without the identifier (HRLHLHPDF903):
    /// the grammar takes it for the name of an item.
    fn class_name_of_when(&self, condition: &Rc<Tree>) -> Option<Rc<Tree>> {
        let name = only(condition).ok()?;
        let is_class = self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus && self.special(&name).is_some_and(|s| s.1.kind == "class name");
        is_class.then_some(name)
    }

    /// `test` of the class of [`Self::class_name_of_when`] for the subject.
    fn named_class_of_subject(&self, value: Value, name: &Rc<Tree>, node: &Rc<Tree>) -> Result<Condition> {
        match value {
            Value::Operand(Operand::Item(place)) => self.class_by_name(&place, name, node),
            other => no_item(&other, node),
        }
    }

    fn is_elementary_alphabetic(&self, place: &Place) -> bool {
        place.item.is_some_and(|i| {
            let item = &self.owner(place).program.items[i];
            !item.is_group() && item.renames.is_none() && item.picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic)
        })
    }

    /// [MF] NUMERIC of a COMP, COMP-5 or COMP-X item (HRLHLHPDF60H names them). Each number which the PICTURE can have
    /// is numeric. No page tells whether one is which only the bytes can have, UDT068.
    fn binary_is_numeric(&self, place: &Place, n: Number) -> Result<Condition> {
        let what = format!("not supported: {} tested for the class NUMERIC, with a value which its PICTURE cannot have", place.name);
        let Err(text) = self.decide("UDT068", &what) else { return Ok(Condition::Always(true)) };
        let most = Decimal::new(10i128.pow(n.digits.min(38)) - 1, n.scale);
        let is = |relation: Relation, limit: Decimal| Condition::Numbers(Expression::Item(place.clone()), relation, Expression::Number(limit));
        let least = if n.signed { most.negated() } else { Decimal::new(0, 0) };
        Ok(or(and(is(Relation::GreaterOrEqual, least), is(Relation::LessOrEqual, most)), Condition::Fail(text)))
    }

    /// [MF] A class condition of a group which can have the length 0. Without NOT it is false then, and ZEROLENGTHFALSE
    /// reverses it (HRLHLHPDF60H); without ZEROLENGTHFALSE it is true (HRCDRHCDIR7G). So it is refused where the program
    /// comes to it with that length.
    fn unless_empty(&self, place: &Place, test: Condition, node: &Rc<Tree>) -> Result<Condition> {
        if !self.program.settings.rules.has_point("UDT060") || !(place.varies() || place.size == 0) || !(self.is_plain_group(place) || self.is_any_length(place)) {
            return Ok(test);
        }
        let Err(text) = self.decide("UDT060", &format!("not supported: a class condition for {}, a group which has the length 0", place.name)) else {
            return Ok(test);
        };
        let length = self.length(Operand::Item(place.clone()), node)?;
        Ok(and(or(Condition::Numbers(length, Relation::NotEqual, Expression::Number(Decimal::new(0, 0))), Condition::Fail(text)), test))
    }

    /// Whether the item has one of the values of a level 88.
    fn named_condition(&self, name: &Rc<Tree>, condition: (ProgramId, usize)) -> Result<Condition> {
        let place = self.conditional_variable(name, condition, Length::Sent)?;
        // [MF] Testing a condition-name defined on an external floating-point item: slice 2.
        if matches!(&*place.kind, Kind::ExternalFloat(_)) {
            let cname = self.around(condition.0).map_or_else(|| upper(name), |(_, there)| there.program.conditions[condition.1].name.clone());
            let item = place.item.and_then(|id| self.owner(&place).program.items[id].name.clone()).unwrap_or_else(|| place.name.clone());
            return error(name, format!("not yet: testing the condition-name {cname}, which is defined on {item}"));
        }
        let is_dbcs = matches!(*place.kind, Kind::Dbcs(Some(_), ..));
        let is_bits = matches!(*place.kind, Kind::Bits(_));
        let item = Value::Operand(Operand::Item(place));
        let values = self.condition_values(condition)?;
        // Coverage counts each value too, if there are several or a range.
        let several = values.len() > 1 || values.iter().any(|v| v.high.is_some());
        let mut tests: Vec<Condition> = Vec::new();
        for v in values {
            // [MF] Those of an item of class DBCS are DBCS literals, and only theirs are (HRLHLHDBCS0X);
            // SPACE is then one (HRLHLHDBCS01U777).
            let is_space = matches!(v.low, Operand::Figurative(Figurative::Space)) && v.high.is_none();
            if is_dbcs && !v.dbcs && !is_space {
                return error(&v.node, "the values of a level 88 of an item of class DBCS are DBCS literals (HRLHLHDBCS0X)");
            }
            if !is_dbcs && v.dbcs {
                return error(&v.node, "a DBCS literal can only be a value of a level 88 of an item of class DBCS (HRLHLHDBCS0X)");
            }
            // [MF] Not a comparison which DBSPACE"MIXED" names, but the condition of a level 88 (HRCDRHCDIR2J).
            let compare = |r: Relation, x: Operand| self.with_mixed(false, || compared_with_literals(self, (item.clone(), DbcsLiteral::No), r, (Value::Operand(x), if is_bits { DbcsLiteral::Boolean } else { v.dbcs.into() }), &v.node));
            let test = match v.high {
                None => compare(Relation::Equal, v.low)?,
                Some(high) => self.range(compare(Relation::GreaterOrEqual, v.low)?, compare(Relation::LessOrEqual, high)?),
            };
            tests.push(if several { self.observed(test, &v.node) } else { test });
        }
        // [MF] With the order of NATIVE"EBCDIC" the single values come before the ranges: they are asked for by equality, which never needs
        // the place of a byte (UDI084). One with DBSPACE"MIXED" stays at its place, as it can stop too.
        if tests.iter().any(has_range) {
            tests.sort_by_key(|t| has_range(t) || has_mixed(t));
        }
        tests.into_iter().reduce(or).map_or_else(|| unsupported(name), Ok)
    }

    /// THRU in a level 88 and in EVALUATE: `first` is that the subject is not below the lower end, `second` that it is not above the higher
    /// one. [MF] With the order of NATIVE"EBCDIC" it is one question, which stops only where one place of a byte puts the subject inside and
    /// another one outside (design/mf-native-ebcdic.md, "A range").
    fn range(&self, first: Condition, second: Condition) -> Condition {
        match self.halves(&first, &second) {
            Some((mut low, mut high)) => {
                low.checks.extend(low.has_length.take());
                high.checks.extend(high.has_length.take());
                within(&low, &high)
            }
            None => and(first, second),
        }
    }

    /// NOT ... THRU of EVALUATE: `first` is that the subject is below the lower end, `second` that it is above the higher one.
    fn outside_range(&self, first: Condition, second: Condition) -> Condition {
        let Some((low, high)) = self.halves(&first, &second) else { return or(first, second) };
        let inside = within(&low, &high);
        let lengths = match (&low.has_length, &high.has_length) {
            (None, None) => return not(inside),
            (Some(a), Some(b)) => and(a.clone(), b.clone()),
            (Some(n), None) | (None, Some(n)) => n.clone(),
        };
        // [MF] A comparison with a length of 0 is false, whatever its relation is (ZEROLENGTHFALSE, HRCDRHCDIR7G): these tests stay outside
        // the NOT. In the last part one of the two is false by its length, so that one relation is left.
        let below = not(Condition::MayBeBetween { low: low.half.clone(), high: None });
        let below = match low.has_length {
            Some(n) => and(n, below),
            None => below,
        };
        or(or(below, and(lengths.clone(), not(inside))), and(not(lengths), or(first, second)))
    }

    /// The two comparisons of a THRU taken apart, if they are of characters and in the order of NATIVE"EBCDIC".
    fn halves(&self, first: &Condition, second: &Condition) -> Option<(Compared, Compared)> {
        self.order.as_ref().filter(|o| o.is_native())?;
        Some((Compared::of(first)?, Compared::of(second)?))
    }

    pub fn condition_values(&self, (program, condition): (ProgramId, usize)) -> Result<Vec<ConditionValue>> {
        let Some((_, there)) = self.around(program) else { unreachable!("it was found there") };
        let node = &there.program.conditions[condition].node;
        let Some(clause) = node.child_named("valueClause") else { return unsupported(node) };
        let mut out: Vec<ConditionValue> = Vec::new();
        let mut range = false;
        for p in parts(&clause) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "VALUE" | "VALUES" | "IS" | "ARE") => {}
                Part::Word(w) if matches!(w.as_str(), "THRU" | "THROUGH") && !out.is_empty() => range = true,
                // What SET ... TO FALSE moves is not one of them.
                Part::Word(w) if matches!(w.as_str(), "WHEN" | "SET" | "TO" | "FALSE") && !out.is_empty() => break,
                Part::Node(node) if matches!(node.name(), Some("literal" | "cicsValue" | "constant")) => {
                    let (value, dbcs) = there.value_of_condition(condition, &node)?;
                    match out.last_mut() {
                        Some(last) if std::mem::take(&mut range) => {
                            last.high = Some(value);
                            last.dbcs |= dbcs;
                        }
                        _ => out.push(ConditionValue { low: value, high: None, node, dbcs }),
                    }
                }
                _ => return unsupported(&clause),
            }
        }
        Ok(out)
    }

    /// What the literal `node` of the VALUE clause of a level 88 of this program is, and whether it is a DBCS literal.
    fn value_of_condition(&self, condition: usize, node: &Rc<Tree>) -> Result<(Operand, bool)> {
        // [MF] Where a DBCS literal can be (HRLHLHDBCS0X), see `named_condition`. A quoted literal of DBCS
        // characters only, an NCHAR literal up to level 15 (`old_nchar_literal`), is one only for an item of
        // class NCHAR: for another item it is an alphanumeric literal (Net Express 5.1 WP1 lhedbc0s.htm
        // "Condition-name"; the Japanese HRLHLHEDBC01 of 2.3 Update 2), so it is not looked at there.
        let constant = if node.is_node_named("constant") { Some(self.constant_as_literal(node)?) } else { None };
        let written = constant.as_ref().and_then(|c| c.literal.as_ref()).unwrap_or(node);
        let text = text_of(written);
        let upper = text.trim().to_uppercase();
        let quoted = unquoted(upper.strip_prefix("ALL ").unwrap_or(&upper).trim_start()).is_some();
        let item = self.program.conditions[condition].item;
        if self.is_bits(item) {
            return Ok((self.boolean_value(written)?, false));
        }
        // [MF] That of a COMP-1 or COMP-2 item can be a floating-point literal (HRLHLHPDF40R), as its VALUE.
        if let Some(number) = self.floating_literal(node).filter(|_| self.kind_of(item).is_ok_and(|k| matches!(k, Kind::Floating(_)))) {
            return Ok((Operand::Number(number?, 1), false));
        }
        let of_dbcs = || self.kind_of(item).is_ok_and(|k| matches!(k, Kind::Dbcs(Some(_), ..)));
        let before = self.dbcs_literals.replace((!quoted || of_dbcs()).then_some(false));
        // [MF] A b"" literal is a number for a numeric item (GUID-9B910ADC), and for a numeric-edited one, to which it is as if
        // moved (HRLHLHPDF40R).
        let is_number = self.kind_of(item).is_ok_and(|k| matches!(k, Kind::Number(_) | Kind::Floating(_)) || k.numeric_editing().is_some());
        let binary = if is_number { self.binary_number(written) } else { Ok(None) };
        let value = match (binary, &constant) {
            (Ok(Some(number)), _) => Ok(number),
            (Err(e), _) => Err(e),
            (_, Some(c)) => self.value_of_constant(c),
            _ if node.is_node_named("cicsValue") => self.cics_value(node),
            _ => self.literal(node),
        };
        let dbcs = self.dbcs_literals.replace(before) == Some(true);
        Ok((self.edited_value(item, value?, node)?, dbcs))
    }

    /// [MF] A number as the value of a numeric-edited item, also of a condition-name of one, is what the item has "as if the numeric
    /// literal were moved to the numeric edited item" (HRLHLHPDF40R, the general rules for formats 1, 2 and 4).
    fn edited_value(&self, item: usize, value: Operand, node: &Rc<Tree>) -> Result<Operand> {
        if self.program.settings.rules.moved_edited_values != Some(true) || !matches!(value, Operand::Number(..)) {
            return Ok(value);
        }
        let Some(kind) = self.kind_of(item).ok().and_then(|k| crate::lower::edited_for_value(&k)) else { return Ok(value) };
        self.unsigned_value(&value, node)?;
        let mut bytes = vec![0; self.layout(item, node)?.size as usize];
        match cobaltite_runtime::move_to(&kind, &mut bytes, crate::lower::source_of(&value)) {
            Ok(()) => Ok(Operand::Text(bytes)),
            Err(_) => unsupported(node),
        }
    }

    /// What the clause has after FALSE.
    pub fn false_value(&self, condition: (ProgramId, usize)) -> Result<Option<Operand>> {
        Ok(self.false_condition_value(condition)?.map(|v| v.low))
    }

    /// The same, for SET ... TO FALSE.
    pub fn false_condition_value(&self, (program, condition): (ProgramId, usize)) -> Result<Option<ConditionValue>> {
        let Some((_, there)) = self.around(program) else { unreachable!("it was found there") };
        let node = &there.program.conditions[condition].node;
        let clause = node.child_named("whenSetToFalseClause").or_else(|| node.child_named("valueClause"));
        let all = clause.map(|c| parts(&c)).unwrap_or_default();
        let mut after = all.into_iter().skip_while(|p| !matches!(p, Part::Word(w) if w == "FALSE"));
        let Some(node) = after.find_map(|p| if let Part::Node(n) = p { Some(n) } else { None }) else { return Ok(None) };
        let (low, dbcs) = there.value_of_condition(condition, &node)?;
        Ok(Some(ConditionValue { low, high: None, node, dbcs }))
    }

    /// [MF] A constant-name in the place of a literal: "Its effect is as if the literal in the VALUE clause of its data
    /// description had been written instead" (HRLHLHCLANU014F005). A data item is no literal.
    fn constant_as_literal(&self, node: &Rc<Tree>) -> Result<Named> {
        let name = only(node)?;
        let Some(Target { program, definition: Definition::Constant(i) }) = self.resolved(&self.name(&name)?.node)? else {
            // It can be a symbolic character, which `named` has.
            return match self.named(&name)? {
                Operand::Item(_) | Operand::Function(_) => error(node, format!("{} is no literal nor constant, which a VALUE clause needs", text_of(node))),
                _ => Ok(Named { name, literal: None }),
            };
        };
        let Some((_, owner)) = self.around(program) else { return unsupported(node) };
        let constant = &owner.program.constants[i];
        // Of an expression, or of $SET CONSTANT, there is no literal which is all of it.
        let literal = crate::syntax::below(&constant.node, "literal").filter(|l| text_of(l).trim() == constant.value.trim());
        Ok(Named { name, literal })
    }

    /// The literal or constant `node` of the VALUE clause of a level 88 as it is written, not edited.
    pub(crate) fn literal_of_condition(&self, node: &Rc<Tree>) -> Result<Operand> {
        match node.is_node_named("constant") {
            true => self.value_of_constant(&self.constant_as_literal(node)?),
            false => self.literal(node),
        }
    }

    fn value_of_constant(&self, constant: &Named) -> Result<Operand> {
        match &constant.literal {
            Some(literal) => self.with_codes_of(literal, || self.literal(literal)),
            None => self.named(&constant.name),
        }
    }

    /// An operand of a relation in parentheses around one identifier, as `(A OF T1)`, is an arithmetic expression
    /// (item 6 of its definition), whose identifiers "must represent either numeric elementary items or numeric
    /// literals"; of operands only a nonnumeric literal may be enclosed in parentheses ([MF] OSVS VSC2, which the
    /// grammar takes as a literal). An identifier which is not numeric there is refused with the pages of the dialect,
    /// but for GnuCOBOL, and for Micro Focus where the policy accepts it:
    ///
    /// - [MF] HRLHLHPDF60A (relation condition: "the value resulting from an arithmetic expression"; "A nonnumeric
    ///   literal can be enclosed in parentheses", ED 2.1 to 2.3 U2, VC 12.0 vhwR3haDc2wyc8Tsy9uNTA) and HRLHLPDF603
    ///   (arithmetic expressions, VC 12.0 q0PTTUfJimHFzCIkocBJFw).
    /// - [ISO] ANSI X3.23-1985 6.2.1 (VI-51) and 6.3.1.1 (VI-54); ISO/IEC FCD 1989:2001 8.8.1 and 8.8.4.1.1.1.
    /// - [IBM] Enterprise COBOL 4.2 Language Reference, "Arithmetic expressions", p. 270.
    /// - [GC] cobc 3.2 takes it with every -std and compares as without the parentheses: (A OF R) NOT = (B OF R),
    ///   (X) = (Y) with spaces after the shorter, (X) = 'AB', (Z) = N and (Z) = 12 with Z PIC XX VALUE '12' (measured
    ///   2026-12-25 with -std=default, mf, ibm and cobol85). For GnuCOBOL the measurement is the evidence, so this is
    ///   its rule.
    /// - [MF] No page tells what the compiler does with such a program: the books of messages give no severity, as it
    ///   depends on directives (HRERRHSERR01), and none names this case. It is the point UDT042 of the registry:
    ///   refused by default, compared as without the parentheses with `unguaranteed`.
    ///
    /// The node to lower in place of `node`: the identifier where the parentheses are taken away.
    fn parenthesized_operand(&self, node: &Rc<Tree>) -> Result<Rc<Tree>> {
        let Some(atom) = parenthesized_identifier(node) else { return Ok(node.clone()) };
        Ok(if self.parenthesized_is_numeric(node, &atom)? { node.clone() } else { atom })
    }

    /// [EVALUATE] A selection subject or object which is a name in parentheses, as `(X)` or `((A OF R))`, which the
    /// grammar reads as a condition in parentheses: it is an arithmetic expression, which must be a valid operand for
    /// comparison as in a relation condition and is assigned the value of an arithmetic expression (HRLHLHPDF903, syntax
    /// rule 6a and general rule 1c), so it is checked as [`Self::parenthesized_operand`] does. Its value: that of the
    /// arithmetic expression if the name is numeric, else that of the name where the parentheses are taken away.
    /// `None` if `node` is no such name; a condition in parentheses stays one.
    fn parenthesized_name(&self, node: &Rc<Tree>) -> Option<Result<(Value, DbcsLiteral)>> {
        let written = match nodes(node).as_slice() {
            [n] if node.is_node_named("condition") => n.clone(),
            _ => node.clone(),
        };
        if !written.is_node_named("parenthesizedCondition") {
            return None;
        }
        let mut inner = written.clone();
        while inner.is_node_named("parenthesizedCondition") {
            inner = only(&inner).ok()?;
        }
        let name = only(&inner).ok().filter(|_| self.is_value(&inner))?;
        Some(match self.parenthesized_is_numeric(&written, &name) {
            Ok(true) => self.raw(&name).map(|e| (Value::Expression(e), DbcsLiteral::No)),
            Ok(false) => self.named_value(&name),
            Err(e) => Err(e),
        })
    }

    /// The value of a name which is no condition; [MF] also a bit data item, and a constant whose b"" literal is a number.
    fn named_value(&self, name: &Rc<Tree>) -> Result<(Value, DbcsLiteral)> {
        match self.bit_value(name)? {
            Some((operand, literal)) => Ok((Value::Operand(operand), literal)),
            None => self.compared_value(name),
        }
    }

    /// Whether the identifier `atom`, written in parentheses at `node`, is numeric; if it is not, whether the dialect (or
    /// the policy, for Micro Focus) takes it as without the parentheses (`false`), else the refusal with its pages.
    fn parenthesized_is_numeric(&self, node: &Rc<Tree>, atom: &Rc<Tree>) -> Result<bool> {
        // [MF] Parentheses are those of a boolean expression too (HRLHLPDF603U007).
        if self.bit_value(atom)?.is_some() {
            return Ok(false);
        }
        let numeric = match self.value(atom)? {
            Value::Operand(Operand::Item(p)) => matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)),
            Value::Operand(Operand::Figurative(f)) => matches!(f, Figurative::Zero),
            // A constant of level 78, or a function of characters.
            Value::Operand(Operand::Text(_) | Operand::National(_) | Operand::Function(_)) => false,
            _ => true,
        };
        if numeric {
            return Ok(true);
        }
        let (family, version) = self.program.settings.rules.dialect_for_texts();
        let name = upper(atom);
        let refused = |pages: &str| format!("({name}) is an arithmetic expression, as an operand in parentheses is one, and {name} is not numeric: {pages}");
        let text = match family {
            _ if self.dialect().operands_in_parentheses == InParentheses::Any => return Ok(false),
            _ if self.dialect().operands_in_parentheses == InParentheses::Point => {
                let place = refused(
                    "an identifier in an arithmetic expression must be a numeric elementary item (HRLHLPDF603), and of the operands of a \
                     relation condition only a nonnumeric literal may be enclosed in parentheses (HRLHLHPDF60A)",
                );
                match self.decide("UDT042", &place) {
                    Ok(_) => return Ok(false),
                    Err(text) => text,
                }
            }
            "ISO" if version == Some("1985") => refused(
                "the identifiers in an arithmetic expression must be numeric elementary items (ANSI X3.23-1985 6.2.1, VI-51; the operands \
                 of a relation condition, 6.3.1.1, VI-54)",
            ),
            "ISO" => refused(
                "the identifiers in an arithmetic expression must be numeric elementary items (ISO/IEC FCD 1989:2001 8.8.1; the operands of \
                 a relation condition, 8.8.4.1.1.1)",
            ),
            "IBM" => refused(
                "identifiers in arithmetic expressions must be numeric elementary items (Enterprise COBOL 4.2 Language Reference, \
                 \"Arithmetic expressions\", p. 270)",
            ),
            _ => refused("Cobaltite takes there only a numeric one, as the rules for others were looked up only in the manuals of Micro Focus, ISO, IBM and GnuCOBOL"),
        };
        error(node, text)
    }

    // -- EVALUATE ------------------------------------------------------------

    pub fn subject(&self, node: &Rc<Tree>) -> Result<Subject> {
        let inner = only(node)?;
        if !inner.is_node_named("condition") {
            let (value, is_dbcs) = self.relation_operand(&self.parenthesized_operand(&inner)?)?;
            return Ok(Subject::Value(value, is_dbcs));
        }
        // `(X)` of a name X which is no condition.
        if let Some(value) = self.parenthesized_name(&inner) {
            let (value, is_dbcs) = value?;
            return Ok(Subject::Value(value, is_dbcs));
        }
        match nodes(&inner).as_slice() {
            [n] if n.is_node_named("true") => Ok(Subject::Truth(true)),
            [n] if n.is_node_named("false") => Ok(Subject::Truth(false)),
            // Any name is taken for that of a condition.
            [n] if self.is_value(n) => {
                let (value, is_dbcs) = self.named_value(&only(n)?)?;
                Ok(Subject::Value(value, is_dbcs))
            }
            _ => Ok(Subject::Condition(self.condition(&inner)?)),
        }
    }

    fn is_value(&self, node: &Rc<Tree>) -> bool {
        node.is_node_named("conditionNameCondition") && only(node).is_ok_and(|n| self.condition_name(&n).is_none() && !self.is_switch_condition(&n))
    }

    /// Whether an object is a class-name alone or after NOT, which a WHEN has for the class of its subject.
    pub(crate) fn is_class_name_object(&self, condition: &Rc<Tree>) -> bool {
        if !condition.is_node_named("condition") {
            return false;
        }
        match nodes(condition).as_slice() {
            [c] if self.is_value(c) => self.class_name_of_when(c).is_some(),
            [c] if c.is_node_named("negation") => only(c).is_ok_and(|x| self.is_value(&x) && self.class_name_of_when(&x).is_some()),
            _ => false,
        }
    }

    /// The subject of an `EVALUATE` without lowering its condition, for the lowering with activations, which emits them first.
    pub(crate) fn subject_form(&self, node: &Rc<Tree>) -> Result<SubjectForm> {
        let inner = only(node)?;
        if !inner.is_node_named("condition") {
            let (value, is_dbcs) = self.relation_operand(&self.parenthesized_operand(&inner)?)?;
            return Ok(SubjectForm::Value(value, is_dbcs));
        }
        if let Some(value) = self.parenthesized_name(&inner) {
            let (value, is_dbcs) = value?;
            return Ok(SubjectForm::Value(value, is_dbcs));
        }
        match nodes(&inner).as_slice() {
            [n] if n.is_node_named("true") => Ok(SubjectForm::Truth(true)),
            [n] if n.is_node_named("false") => Ok(SubjectForm::Truth(false)),
            [n] if self.is_value(n) => {
                let (value, is_dbcs) = self.named_value(&only(n)?)?;
                Ok(SubjectForm::Value(value, is_dbcs))
            }
            _ => Ok(SubjectForm::Condition(inner)),
        }
    }

    /// Whether an object of a WHEN is true of its subject.
    pub fn selection(&self, subject: &Subject, node: &Rc<Tree>) -> Result<Condition> {
        self.selection_in(subject, node, false)
    }

    /// `parenthesized`: the object is in parentheses, as `WHEN (= C)`.
    fn selection_in(&self, subject: &Subject, node: &Rc<Tree>, parenthesized: bool) -> Result<Condition> {
        let is = |c: Condition| match subject {
            Subject::Truth(true) => Ok(c),
            Subject::Truth(false) => Ok(not(c)),
            Subject::Condition(s) => Ok(or(and(s.clone(), c.clone()), and(not(s.clone()), not(c)))),
            Subject::Value(..) => error(node, "a condition cannot be compared with a value"),
        };
        let value = || match subject {
            Subject::Value(s, is_dbcs) => Ok((s.clone(), *is_dbcs)),
            _ => error(node, "a value cannot be compared with a condition"),
        };
        // [MF] DBCS literals as in relation conditions (HRLHLHDBCS01S014, HRLHLHDBCS0ZU902).
        // An error of the comparison is told at the operand it is with, which in a range is not where the object starts.
        // An operand in parentheses is checked as in a relation condition (HRLHLHPDF903, syntax rule 6a), see
        // `parenthesized_operand`; `named` is the value of a name in parentheses, see `parenthesized_name`.
        let compare = |relation: Relation, n: &Rc<Tree>, named: Option<(Value, DbcsLiteral)>| {
            let whole = crate::syntax::position(node);
            let a = value()?;
            let b = match named {
                Some(b) => b,
                None => self.relation_operand(&self.parenthesized_operand(n)?)?,
            };
            compared_with_literals(self, a, relation, b, node).map_err(|mut e| {
                if e.position == whole {
                    e.position = crate::syntax::position(n);
                }
                e
            })
        };
        // [MF] With the subject TRUE or FALSE a boolean value of one position is a boolean condition, and it is one as the subject
        // with the object TRUE or FALSE (HRLHLHPDF903, general rule 1).
        let relation = |relation: Relation, n: &Rc<Tree>| {
            if let (Subject::Truth(_), Relation::Equal | Relation::NotEqual) = (subject, relation) {
                if let Some(value) = self.boolean_operand(n)? {
                    let c = self.observed(self.written_boolean_condition(n, &value)?, n);
                    return is(if relation == Relation::Equal { c } else { not(c) });
                }
            }
            compare(relation, n, None)
        };
        let truth = |is_true: bool| match subject {
            Subject::Value(Value::Operand(o), literal) => match self.boolean_condition(&(o.clone(), *literal)) {
                Some(c) => Ok(if is_true { c } else { not(c) }),
                None => is(Condition::Always(is_true)),
            },
            _ => is(Condition::Always(is_true)),
        };
        let no_word = |n: &Rc<Tree>| parts(n).iter().all(|p| matches!(p, Part::Node(_)));
        // `(X)` and `NOT (X)` of a name X which is no condition, compared with a value.
        let named = |n: &Rc<Tree>| matches!(subject, Subject::Value(..)).then(|| self.parenthesized_name(n)).flatten();

        match parts(node).as_slice() {
            [Part::Word(w)] if w == "ANY" => Ok(Condition::Always(true)),
            [Part::Word(a), Part::Node(n), Part::Word(b)] if a == "(" && b == ")" => self.selection_in(subject, n, true),
            [Part::Word(w), Part::Node(n)] if w == "NOT" => relation(Relation::NotEqual, n),
            // [ACU] "[=] cond-obj": a conditional expression, whose truth value is compared with that of the subject,
            // which must be TRUE, FALSE or a condition (ACUCOBOL-GT 8.1.3 Reference Manual, EVALUATE, pp. 6-221 to 6-223,
            // syntax rules 2 and 9b, general rules 1c and 2b).
            [Part::Word(w), Part::Node(n)] if w == "=" && n.is_node_named("condition") => is(self.condition(n)?),
            [Part::Node(n)] => match n.name().unwrap_or_default() {
                "true" => truth(true),
                "false" => truth(false),
                "condition" => match nodes(n).as_slice() {
                    [c] if self.is_value(c) && self.class_name_of_when(c).is_some() => {
                        self.named_class_of_subject(value()?.0, &only(c)?, n)
                    }
                    [c] if self.is_value(c) => relation(Relation::Equal, &only(c)?),
                    [c] if c.is_node_named("negation") && !no_word(c) && only(c).is_ok_and(|x| self.is_value(&x)) => {
                        if let Some(name) = self.class_name_of_when(&only(c)?) {
                            return Ok(not(self.named_class_of_subject(value()?.0, &name, n)?));
                        }
                        relation(Relation::NotEqual, &only(&*only(c)?)?)
                    }
                    [c] if c.is_node_named("parenthesizedCondition") => match named(c) {
                        Some(b) => compare(Relation::Equal, c, Some(b?)),
                        None => is(self.condition(n)?),
                    },
                    [c] if c.is_node_named("negation") && !no_word(c) => match only(c).ok().and_then(|x| named(&x)) {
                        Some(b) => compare(Relation::NotEqual, c, Some(b?)),
                        None => is(self.condition(n)?),
                    },
                    _ => is(self.condition(n)?),
                },
                "rangeExpression" => match parts(n).as_slice() {
                    [Part::Node(a), Part::Word(_), Part::Node(b)] => {
                        Ok(self.range(relation(Relation::GreaterOrEqual, a)?, relation(Relation::LessOrEqual, b)?))
                    }
                    [Part::Word(_), Part::Node(a), Part::Word(_), Part::Node(b)] => {
                        Ok(self.outside_range(relation(Relation::Less, a)?, relation(Relation::Greater, b)?))
                    }
                    // [NOT] operand THROUGH operand is all the grammar gives.
                    _ => internal(n, "a range of an EVALUATE other than [NOT] operand THROUGH operand"),
                },
                // WHEN ZERO, for example.
                "abbreviatedSignCondition" => self.sign(value()?.0, n),
                "abbreviatedClassCondition" => self.class_of_subject(value()?.0, n),
                "relationObject" | "abbreviatedDisjunction" | "abbreviatedConjunction" | "abbreviatedNegation" => {
                    self.condition_about_in(n, Some(value()?), parenthesized)
                }
                _ => relation(Relation::Equal, n),
            },
            // ANY, one node, NOT or (ACU) = before one, and an object in parentheses are all which the rule object has.
            _ => internal(node, "a selection object"),
        }
    }
}

/// Puts a flat condition together.
struct Reader<'a, 'b> {
    lowerer: &'a Lowerer<'b>,
    node: &'a Rc<Tree>,
    items: std::iter::Peekable<std::vec::IntoIter<Item>>,
    /// Those which an abbreviation leaves out.
    subject: Option<(Value, DbcsLiteral)>,
    /// The item node where the subject was last written, which an abbreviated condition inherits for `check_beside`.
    subject_node: Option<Rc<Tree>>,
    relation: Option<Relation>,
    /// The node of the operator, for the leaf it belongs to.
    relation_node: Option<Rc<Tree>>,
    /// Whether the subject is that of an EVALUATE, not written in the condition.
    evaluated: bool,
    /// Whether a parenthesis was just opened: the next simple condition is the first in it.
    opened: bool,
    /// The condition-name or switch status, a complete simple condition, read since a subject was last written: the
    /// insertion of an omitted subject and operator ends there (HRLHLHPDF60Q; T0427).
    ended: Option<Rc<Tree>>,
    /// The operator which an abbreviation takes over had NOT before `>=`, `<=` or `<>`, and whether the NOT belongs to it is not known
    /// for the dialect (`run.abbreviated-not`). `Some(true)`: it is `<>`.
    unsettled_not: Option<bool>,
}

impl Reader<'_, '_> {
    fn or(&mut self) -> Result<Shape> {
        let mut out = self.and()?;
        while self.items.next_if(|i| matches!(i, Item::Or)).is_some() {
            let right = self.and()?;
            out = Shape::Or(Box::new(out), Box::new(right));
        }
        Ok(out)
    }

    fn and(&mut self) -> Result<Shape> {
        let mut out = self.negation()?;
        while self.items.next_if(|i| matches!(i, Item::And)).is_some() {
            let right = self.negation()?;
            out = Shape::And(Box::new(out), Box::new(right));
        }
        Ok(out)
    }

    fn negation(&mut self) -> Result<Shape> {
        if self.items.next_if(|i| matches!(i, Item::Not)).is_none() {
            return self.simple(false);
        }
        // Right before an operator it is a part of that.
        if matches!(self.items.peek(), Some(Item::Relation(_))) {
            return self.simple(true);
        }
        Ok(Shape::Not(Box::new(self.simple(false)?)))
    }

    /// `negated`: a NOT was read right before an operator.
    fn simple(&mut self, mut negated: bool) -> Result<Shape> {
        // Where the relation is written: from its subject, or, where an abbreviation leaves that out,
        // at its object. An error of the comparison is told there, not at the start of the whole
        // condition, which may be lines before it (T0407).
        let mut written = None;
        let opened = std::mem::take(&mut self.opened);
        let abbreviated = self.relation.is_some();
        if let Some(Item::Subject(s, is_dbcs, at)) = self.items.next_if(|i| matches!(i, Item::Subject(..))) {
            self.subject = Some((s, is_dbcs));
            self.subject_node = Some(at.clone());
            self.relation = None;
            self.relation_node = None;
            self.ended = None;
            self.unsettled_not = None;
            written = Some(at);
            negated = self.items.next_if(|i| matches!(i, Item::Not)).is_some();
        }
        let mut stated = written.is_some();
        if let Some(Item::Relation(o)) = self.items.next_if(|i| matches!(i, Item::Relation(_))) {
            negated ^= o.has_not;
            stated = true;
            self.relation_node = Some(o.node.clone());
            let inverse = if negated { o.relation.inverse() } else { o.relation };
            let is_unsettled = negated && !o.is_simple && !self.lowerer.knows("run.abbreviated-not");
            self.unsettled_not = is_unsettled.then_some(o.relation == Relation::NotEqual);
            // What is in the parenthesis takes the operator over.
            if let (Some(is_unequal), Some(Item::Open(_))) = (self.unsettled_not, self.items.peek()) {
                return Err(self.unsettled(is_unequal, &o.node));
            }
            // The NOT is a logical one: what comes after an AND or OR takes over the operator without it, and before a
            // parenthesis it negates all in there (run.abbreviated-not).
            let is_logical = match self.lowerer.rules.negates_relations {
                cobaltite_rules::AbbreviatedNot::BeforeAnyOperator => false,
                cobaltite_rules::AbbreviatedNot::BeforeSimpleOperators => true,
                // 3021-3-605-60, pp. 455, 456 and 564 (item 4): NOT belongs to >= and <=, and is logical before <>.
                cobaltite_rules::AbbreviatedNot::BeforeAnyButUnequal => o.relation == Relation::NotEqual,
            };
            if negated && is_logical && !o.is_simple {
                let opens = matches!(self.items.peek(), Some(Item::Open(_)));
                self.relation = Some(if opens { o.relation } else { inverse });
                let c = self.object(written, stated, opened, abbreviated)?;
                self.relation = Some(o.relation);
                return Ok(if opens { Shape::Not(Box::new(c)) } else { c });
            }
            self.relation = Some(inverse);
        }
        self.object(written, stated, opened, abbreviated)
    }

    /// NOT before `>=`, `<=` or `<>` where an operand leaves the operator out: with the NOT in the operator it is another condition than
    /// with a logical one. The subject and operator written again are the same by both.
    fn unsettled(&self, is_unequal: bool, node: &Tree) -> crate::Error {
        let operators = if is_unequal { "<> or UNEQUAL TO" } else { ">= or <=" };
        self.lowerer.unknown_rule("run.abbreviated-not", &format!("NOT before {operators} counts for an operand which leaves the operator out"), node)
    }

    /// The rest of a simple condition, after its subject and operator, if it has them. `written`: its subject;
    /// `stated`: it has one of them; `opened`: it is the first in a parenthesis; `abbreviated`: a relation came before it.
    fn object(&mut self, written: Option<Rc<Tree>>, stated: bool, opened: bool, abbreviated: bool) -> Result<Shape> {
        let relation_node = self.relation_node.clone();
        let leaf = |condition: Condition, nodes: Vec<Rc<Tree>>, subject: Option<Rc<Tree>>, at: Rc<Tree>| -> Shape {
            Shape::Leaf(Leaf { condition, nodes, subject, at })
        };
        // `A = 1 OR F-ON AND = 3`: the subject, and the operator where it is left out too, would come from before the
        // condition-name, where their insertion ended.
        if let (None, Some(ended), Some(Item::Object(_, _, at))) = (&written, &self.ended, self.items.peek()) {
            self.lowerer.carried_past_condition_name(at, ended)?;
        }
        match self.items.next() {
            Some(Item::Condition(c, at)) => {
                let mut nodes = Vec::new();
                if let Some(w) = &written {
                    nodes.push(w.clone());
                }
                if let Some(r) = &relation_node {
                    nodes.push(r.clone());
                }
                nodes.push(at.clone());
                let first = written.unwrap_or_else(|| at.clone());
                Ok(leaf(c, nodes, None, first))
            }
            // `A = C` or `A = 1 OR = C` of a condition-name C: the object of a relation, which it cannot be.
            Some(Item::Named(c, at, switch)) if stated => {
                let form = Form { switch, subject: written.is_some(), opened, evaluated: self.evaluated, abbreviated };
                let c = self.lowerer.condition_name_as_object(c, &at, form)?;
                // [GC] Taken alone (UDT044), it is a complete simple condition too, as `F-ON` in `A = 1 OR = F-ON AND = 4`.
                self.ended = Some(at.clone());
                let mut nodes = Vec::new();
                if let Some(w) = &written {
                    nodes.push(w.clone());
                }
                if let Some(r) = &relation_node {
                    nodes.push(r.clone());
                }
                nodes.push(at.clone());
                let first = written.unwrap_or_else(|| at.clone());
                Ok(leaf(c, nodes, None, first))
            }
            Some(Item::Named(c, at, _)) => {
                self.ended = Some(at.clone());
                Ok(leaf(c, vec![at.clone()], None, at))
            }
            // The grammar gives none of the orders below which are internal errors: a condition in parentheses is closed,
            // a relation has its subject and its operator before its first object (relationCondition looks ahead for the
            // operator, also in the OSVS form `X (= A OR > B)`; a partial expression of EVALUATE starts with it), and a
            // subject comes only first. No program reaches them, so they are no refusals; they are told where they are.
            Some(Item::Open(within)) => {
                self.opened = true;
                let out = self.or()?;
                match self.items.next() {
                    Some(Item::Close) => Ok(out),
                    _ => internal(&within, "a condition in parentheses without its closing parenthesis"),
                }
            }
            Some(Item::Object(_, _, at)) if !stated && self.unsettled_not.is_some() => Err(self.unsettled(self.unsettled_not == Some(true), &at)),
            Some(Item::Object(object, b_dbcs, at)) => match (&self.subject, self.relation) {
                (Some((s, a_dbcs)), Some(r)) => {
                    let whole = crate::syntax::position(self.node);
                    let compared = compared_with_literals(self.lowerer, (s.clone(), *a_dbcs), r, (object, b_dbcs), self.node).map_err(|mut e| {
                        if e.position == whole {
                            e.position = crate::syntax::position(written.as_ref().unwrap_or(&at));
                        }
                        e
                    })?;
                    let mut nodes = Vec::new();
                    if let Some(w) = &written {
                        nodes.push(w.clone());
                    }
                    if let Some(r) = &relation_node {
                        nodes.push(r.clone());
                    }
                    nodes.push(at.clone());
                    // A relation which leaves its subject out evaluates it again.
                    let left_out = if written.is_none() { self.subject_node.clone() } else { None };
                    let first = written.unwrap_or_else(|| at.clone());
                    Ok(leaf(self.lowerer.observed(compared, &at), nodes, left_out, first))
                }
                _ => internal(&at, "an object of a relation without its subject or operator"),
            },
            Some(Item::Subject(_, _, at)) => internal(&at, "a subject of a relation after its operator"),
            _ => internal(written.as_ref().unwrap_or(self.node), "a relation without its object"),
        }
    }
}


/// The identifier of an arithmetic expression which is one in parentheses, as `(A OF T1)` or `((A))`.
fn parenthesized_identifier(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    if !node.is_node_named("arithmeticExpression") {
        return None;
    }
    let mut inner = only(node).ok().filter(|n| n.is_node_named("nested"))?;
    while inner.is_node_named("nested") {
        inner = only(&inner).ok()?;
    }
    inner.is_node_named("identifierAtom").then_some(inner)
}

/// A comparison of characters with what `compared_with_literals` and `zero_length_false` put in front of it.
struct Compared {
    /// Those of HOST-NUMCOMPARE, each of which stops the program where it does not hold.
    checks: Vec<Condition>,
    /// ZEROLENGTHFALSE: that the length is not 0.
    has_length: Option<Condition>,
    half: Half,
    /// The comparison itself, with the relation of a THRU: not below the lower end, not above the higher one.
    within: Condition,
}

impl Compared {
    fn of(condition: &Condition) -> Option<Compared> {
        let (mut checks, mut has_length, mut rest) = (Vec::new(), None, condition);
        while let Condition::And(a, b) = rest {
            match &**a {
                Condition::Or(_, stops) if matches!(**stops, Condition::Fail(_)) => checks.push((**a).clone()),
                Condition::Not(_) if has_length.is_none() => has_length = Some((**a).clone()),
                _ => return None,
            }
            rest = b;
        }
        let inside = |r: Relation| match r {
            Relation::Less => Relation::GreaterOrEqual,
            Relation::Greater => Relation::LessOrEqual,
            r => r,
        };
        let (half, within) = match rest {
            // By their bytes, whatever the order of characters is.
            Condition::Texts(a, _, b) if a.is_national() || b.is_national() => return None,
            Condition::Texts(a, r, b) => ((a.clone(), b.clone(), None), Condition::Texts(a.clone(), inside(*r), b.clone())),
            Condition::MixedTexts(a, r, b, mixed) => ((a.clone(), b.clone(), Some(*mixed)), Condition::MixedTexts(a.clone(), inside(*r), b.clone(), *mixed)),
            _ => return None,
        };
        Some(Compared { checks, has_length, half, within })
    }
}

/// Whether the subject is in a THRU, with the checks of the two halves but not their tests of the length.
fn within(low: &Compared, high: &Compared) -> Condition {
    let mut all = low.checks.clone();
    all.push(Condition::MayBeBetween { low: low.half.clone(), high: None });
    all.extend(high.checks.iter().cloned());
    all.push(Condition::MayBeBetween { low: low.half.clone(), high: Some(high.half.clone()) });
    all.extend([low.within.clone(), high.within.clone()]);
    all.into_iter().reduce(and).expect("has the comparisons")
}

/// Whether a leaf of a condition is one of these.
fn has_leaf(c: &Condition, is_it: fn(&Condition) -> bool) -> bool {
    match c {
        Condition::Not(c) => has_leaf(c, is_it),
        Condition::And(a, b) | Condition::Or(a, b) => has_leaf(a, is_it) || has_leaf(b, is_it),
        Condition::Observed { inner, .. } => has_leaf(inner, is_it),
        c => is_it(c),
    }
}

fn has_range(c: &Condition) -> bool {
    has_leaf(c, |c| matches!(c, Condition::MayBeBetween { .. }))
}

fn has_mixed(c: &Condition) -> bool {
    has_leaf(c, |c| matches!(c, Condition::MixedTexts(..)))
}

pub(crate) fn not(c: Condition) -> Condition {
    Condition::Not(Box::new(c))
}

pub(crate) fn and(a: Condition, b: Condition) -> Condition {
    Condition::And(Box::new(a), Box::new(b))
}

pub(crate) fn or(a: Condition, b: Condition) -> Condition {
    Condition::Or(Box::new(a), Box::new(b))
}

/// The relation of an operator, with its NOT.
pub(crate) fn relation(relop: &Rc<Tree>) -> Result<Relation> {
    let o = operator(relop)?;
    Ok(if o.has_not { o.relation.inverse() } else { o.relation })
}

fn operator(relop: &Rc<Tree>) -> Result<Operator> {
    // Each alternative of relop in the grammar has one of the operators below.
    let Some(word) = nodes(relop).into_iter().find(|n| !n.is_node_named("not")) else { return internal(relop, "a relational operator") };
    let name = word.name().unwrap_or_default();
    let relation = match name {
        "greaterThanOp" | "exceedsOp" => Relation::Greater,
        "lessThanOp" => Relation::Less,
        "equalToOp" | "equalsOp" => Relation::Equal,
        "greaterOrEqualOp" => Relation::GreaterOrEqual,
        "lessOrEqualOp" => Relation::LessOrEqual,
        "unequalToOp" => Relation::NotEqual,
        _ => return internal(relop, "a relational operator"),
    };
    let is_simple = matches!(name, "greaterThanOp" | "lessThanOp" | "equalToOp");
    Ok(Operator { relation, has_not: relop.has_child("not"), is_simple, node: relop.clone() })
}

/// NOZWB of IBM: a signed zoned integer is compared with characters as it is stored,
/// with the sign in a digit, which is what DISPLAY shows of it. An item with P in its
/// picture loses its sign also then ("ZWB" in the Programming Guide of 6.4).
fn with_sign(operand: Operand, node: &Rc<Tree>) -> Result<Operand> {
    let Operand::Item(p) = &operand else { return Ok(operand) };
    let Kind::Number(n) = &*p.kind else { return Ok(operand) };
    if !n.signed || n.scale != 0 {
        return Ok(operand);
    }
    match n.repr {
        Repr::Zoned(SignPlace::First | SignPlace::Last) => {
            let arguments = vec![Given::One(operand)];
            Ok(Operand::Function(Box::new(TextCall { function: TextFunction::AsStored, arguments, numbers: Vec::new(), part: None, is_national: false })))
        }
        Repr::Zoned(SignPlace::Leading | SignPlace::Trailing) => error(
            node,
            format!("not supported: comparing {} with characters with NOZWB, as its sign is a character of its own, and the manual does not tell what is compared then", p.name),
        ),
        _ => Ok(operand),
    }
}

/// Numbers are compared by their value, anything else by its characters. With HOST-NUMCOMPARE of
/// Micro Focus a numeric item of USAGE DISPLAY in the comparison stops the program if its
/// characters are not a valid number, as the page tells only that it is like the mainframe for "a
/// subset" of such comparisons (HRCDRHCDIR8T): what they give is not known.
fn compared(lowerer: &Lowerer, a: Value, relation: Relation, b: Value, node: &Rc<Tree>) -> Result<Condition> {
    compared_with_literals(lowerer, (a, DbcsLiteral::No), relation, (b, DbcsLiteral::No), node)
}

/// The statement which a condition is in, for the message of an external floating-point item.
fn statement_of_condition(node: &Rc<Tree>) -> &'static str {
    let mut at = Some(node.clone());
    while let Some(n) = at {
        match n.name().unwrap_or_default() {
            "ifStatement" => return "IF",
            "evaluateStatement" => return "EVALUATE",
            "performStatement" => return "PERFORM",
            "searchStatement" => return "SEARCH",
            _ => {}
        }
        at = n.parent();
    }
    "comparison"
}

/// [MF] Refuses a comparison which has an external floating-point item (slice 2; HRLHLHPDF903 allows it in EVALUATE for
/// VSC2 and MF and tells no precision).
fn refuse_external_float_comparison(lowerer: &Lowerer, a: &Value, b: &Value, node: &Rc<Tree>) -> Result<()> {
    let Some(p) = crate::external_float::value_external_float(a).or_else(|| crate::external_float::value_external_float(b)) else {
        return Ok(());
    };
    let _ = lowerer;
    let text = match statement_of_condition(node) {
        "EVALUATE" => format!(
            "not yet: EVALUATE with the external floating-point item {}: HRLHLHPDF903 allows it for VSC2 and MF and tells no precision",
            p.name
        ),
        "SEARCH" => format!("not yet: SEARCH with the external floating-point item {} (HRLHLHPDFC01)", p.name),
        verb => format!("not yet: {verb} with the external floating-point item {}: {}", p.name, crate::external_float::COMPARISON),
    };
    error(node, text)
}

/// [`compared`], with whether each is a DBCS literal of Micro Focus.
fn compared_with_literals(lowerer: &Lowerer, (a, a_dbcs): (Value, DbcsLiteral), relation: Relation, (b, b_dbcs): (Value, DbcsLiteral), node: &Rc<Tree>) -> Result<Condition> {
    refuse_external_float_comparison(lowerer, &a, &b, node)?;
    let ((a, a_dbcs), (b, b_dbcs)) = {
        let (a, b) = ((a, a_dbcs), (b, b_dbcs));
        lowerer.takes_binary(&a, &b, node)?;
        if let Some(c) = lowerer.compared_bits(&a, relation, &b, node)? {
            return Ok(c);
        }
        (a, b)
    };
    let mut checked = Vec::new();
    if lowerer.program.settings_at(node).host_num_compare {
        zoned_items(&a, &mut checked);
        zoned_items(&b, &mut checked);
    }
    let mut c = compared_as_is(lowerer, (a, a_dbcs), relation, (b, b_dbcs), node)?;
    for p in checked.into_iter().rev() {
        let text = format!("not supported: comparing {} with HOST-NUMCOMPARE, as its characters are not a valid number", p.name);
        c = and(or(Condition::Class(p.clone(), Class::Numeric), Condition::Fail(text)), c);
        // [MF] With SPZERO too: no page tells which of the two counts for spaces (HRCDRHCDIR8T, HRCDRHCDIR64).
        if lowerer.spaces_zero == Some(true) {
            let text = format!("not supported: comparing {} with spaces in it, with HOST-NUMCOMPARE and SPZERO of Micro Focus, as no page tells which of the two counts then (HRCDRHCDIR8T, HRCDRHCDIR64)", p.name);
            c = and(or(Condition::Not(Box::new(has_space(lowerer.is_ebcdic(), &p))), Condition::Fail(text)), c);
        }
    }
    Ok(c)
}

/// [MF] SPZERO: whether a numeric item of USAGE DISPLAY has a space in it, in the characters of the program.
pub(crate) fn has_space(is_ebcdic: bool, p: &Place) -> Condition {
    let space = if is_ebcdic { 0x40 } else { b' ' };
    let others: Vec<u8> = (0..=255u8).filter(|b| *b != space).collect();
    Condition::Not(Box::new(Condition::Characters(p.clone(), others.into())))
}

/// The numeric items of USAGE DISPLAY in a value, but not those in the arguments of functions.
fn zoned_items(value: &Value, out: &mut Vec<Place>) {
    fn walk(e: &Expression, out: &mut Vec<Place>) {
        match e {
            Expression::Item(p) if is_zoned(p) => out.push(p.clone()),
            Expression::Negate(e) => walk(e, out),
            Expression::Binary { left, right, .. } => {
                walk(left, out);
                walk(right, out);
            }
            _ => {}
        }
    }
    match value {
        Value::Operand(Operand::Item(p)) if is_zoned(p) => out.push(p.clone()),
        Value::Expression(e) => walk(e, out),
        _ => {}
    }
}

pub(crate) fn is_zoned(p: &Place) -> bool {
    matches!(&*p.kind, Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)))
}

fn compared_as_is(lowerer: &Lowerer, (a, a_dbcs): (Value, DbcsLiteral), relation: Relation, (b, b_dbcs): (Value, DbcsLiteral), node: &Rc<Tree>) -> Result<Condition> {
    let rules = &lowerer.rules;
    let is_number = |v: &Value| match v {
        Value::Expression(_) | Value::Operand(Operand::Number(..)) => true,
        Value::Operand(Operand::Item(p)) => matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)),
        _ => false,
    };
    if let Some(c) = lowerer.compared_objects(&a, relation, &b, node)? {
        return Ok(c);
    }
    if lowerer.as_address(&a).is_some() || lowerer.as_address(&b).is_some() {
        return lowerer.compared_addresses(&a, relation, &b, node);
    }
    let is_zero = |v: &Value| matches!(v, Value::Operand(Operand::Figurative(Figurative::Zero)));
    let is_figurative = |v: &Value| matches!(v, Value::Operand(Operand::Figurative(_)));
    if is_figurative(&a) && is_figurative(&b) {
        return error(node, "two figurative constants cannot be compared");
    }
    // [GC] A COMP-5 number without a sign and decimals compared with a figurative constant: ZERO and ALL '0' as numbers,
    // the others by its bytes (design/gc-comp5-characters.md, GCX-060, 061).
    let native_item = |v: &Value| match v {
        Value::Operand(Operand::Item(p)) if lowerer.is_native_number(p) => Some(p.clone()),
        _ => None,
    };
    let all_zero = |v: &Value| matches!(v, Value::Operand(Operand::Figurative(Figurative::All(t))) if !t.is_empty() && t.iter().all(|b| *b == b'0'));
    let bytes_of_native = |v: Value| match v {
        Value::Operand(Operand::Item(p)) if lowerer.is_native_number(&p) => Value::Operand(Operand::Item(lowerer.bytes_of_native(&p))),
        other => other,
    };
    let (a, b) = match (native_item(&a).is_some(), native_item(&b).is_some()) {
        (true, false) if is_figurative(&b) => match &b {
            _ if is_zero(&b) || all_zero(&b) => (a, Value::Operand(Operand::Figurative(Figurative::Zero))),
            _ => (bytes_of_native(a), b),
        },
        (false, true) if is_figurative(&a) => match &a {
            _ if is_zero(&a) || all_zero(&a) => (Value::Operand(Operand::Figurative(Figurative::Zero)), b),
            _ => (a, bytes_of_native(b)),
        },
        _ => (a, b),
    };
    // [GC] A function of a COMP-5 number without a sign and decimals (UPPER-CASE, LOWER-CASE, REVERSE, TRIM): read by the other
    // side, as its digits for characters or as a number (design/gc-comp5-characters.md, Reading).
    let native_function = |v: &Value| match v {
        Value::Operand(Operand::Function(call)) => lowerer.native_function_item(call).map(|(digits, _, _)| (digits, (**call).clone())),
        _ => None,
    };
    let as_number = |call: &crate::TextCall, digits: u32| -> Value {
        let Some(wrapped) = lowerer.wrapped_native_function(call, digits, true) else { return Value::Operand(Operand::Function(Box::new(call.clone()))) };
        let comma = lowerer.program.pictures.decimal_point_is_comma;
        Value::Expression(Expression::Function(Box::new(NumberCall {
            function: NumberFunction::Numval { comma },
            text: Some(wrapped),
            numbers: Vec::new(),
            texts: Vec::new(),
            form: cobaltite_runtime::Form { integer: 18, decimals: 0 },
            copies: Vec::new(),
        })))
    };
    let (a, b) = {
        let (mut a, mut b) = (a, b);
        if let Some((m, call)) = native_function(&a) {
            a = if is_number(&b) || is_zero(&b) {
                as_number(&call, m)
            } else {
                lowerer.wrapped_native_function(&call, m, true).map_or(Value::Operand(Operand::Function(Box::new(call))), Value::Operand)
            };
        }
        if let Some((m, call)) = native_function(&b) {
            b = if is_number(&a) || is_zero(&a) {
                as_number(&call, m)
            } else {
                lowerer.wrapped_native_function(&call, m, true).map_or(Value::Operand(Operand::Function(Box::new(call))), Value::Operand)
            };
        }
        (a, b)
    };
    if (is_number(&a) || is_zero(&a)) && (is_number(&b) || is_zero(&b)) {
        let (mut a, mut b) = (number_of(rules, lowerer, a, node)?, number_of(rules, lowerer, b, node)?);
        // A floating-point literal or external floating-point item makes the comparison one in extended precision
        // ("Arithmetic expressions in nonarithmetic statements", Programming Guide of 6.4, SC27-8714-03, p. 801);
        // COMP-1 and COMP-2 items are refused by `number_of` already.
        if lowerer.ibm_arith_extend() && (a.is_float() || b.is_float()) {
            return error(node, format!("not supported: comparing in floating point with ARITH(EXTEND), {}", crate::statements::EXTENDED_FLOATS));
        }
        let wanted = decimals(&a).max(decimals(&b));
        lowerer.shaped(&mut a, wanted, node)?;
        lowerer.shaped(&mut b, wanted, node)?;
        lowerer.host_arithmetic(&a, node)?;
        lowerer.host_arithmetic(&b, node)?;
        // [GC] Not yet: the unused half bytes of a whole table.
        if lowerer.dialect().unused_half == cobaltite_runtime::UnusedHalf::LeftOut {
            if let Some(why) = crate::unused_half::refused(&a, &b) {
                return error(node, why);
            }
        }
        return Ok(Condition::Numbers(a, relation, b));
    }
    // [MF] "Numeric and nonnumeric operands can be compared when their usage is not the same. The numeric operand is treated
    // as if it were moved to a USAGE DISPLAY item of the same size" (HRLHLHPDF60C; lrpdf6 of Net Express 3.0 to 4.0). For
    // IBM a binary or packed item cannot be compared with characters (6.4, "General relation conditions"). The page tells of
    // items of characters: national and DBCS ones have pages of their own.
    let is_wide = |v: &Value| matches!(v, Value::Operand(o) if o.is_national() || o.is_dbcs() || o.dbcs_space().is_some());
    let any_usage = rules.surroundings == cobaltite_rules::Surroundings::MicroFocus && !is_wide(&a) && !is_wide(&b) && !a_dbcs.is() && !b_dbcs.is();
    let characters = |v: Value| match v {
        Value::Operand(o) => {
            let allowed = match &o {
                Operand::Item(p) => match &*p.kind {
                    Kind::Number(n) => {
                        n.scale <= 0
                            && match n.repr {
                                Repr::Zoned(_) | Repr::National(_) => true,
                                Repr::Packed | Repr::UnsignedPacked | Repr::Decimal | Repr::Binary | Repr::WholeBinary | Repr::Wrapped { .. } => any_usage,
                                // BINARY-LONG and the like, see below, and indexes and counters of the program's own.
                                // [GC] A COMP-5 integer without a sign and decimals is compared by its m digits.
                                Repr::Native { .. } => lowerer.is_native_number(p),
                                Repr::Integer { .. } => false,
                            }
                    }
                    Kind::Floating(_) => false,
                    _ => true,
                },
                Operand::Number(n, _) => n.scale <= 0,
                _ => true,
            };
            if let (true, Operand::Item(p)) = (allowed && any_usage, &o) {
                lowerer.digits_of_eight_bytes(p, "compared with characters", node)?;
            }
            match allowed {
                true => Ok(o),
                // Compared as if moved, but "identifier-2 must be a numeric or numeric-edited item" for them (HRLHLHPDFA02).
                false if any_usage && matches!(&o, Operand::Item(p) if matches!(&*p.kind, Kind::Number(n) if n.scale <= 0)) => error(
                    node,
                    "an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE cannot be compared with characters, as it can \
                     only be moved to a numeric or numeric-edited item (HRLHLHPDF60C, HRLHLHPDFA02)",
                ),
                false if any_usage => error(node, "only an integer can be compared with characters (HRLHLHPDF60C)"),
                false => error(node, "only an integer with USAGE DISPLAY can be compared with characters"),
            }
        }
        Value::Address(_) => unreachable!("was looked at before"),
        // A numeric operand compared with characters "must be an integer data item or an integer literal": Micro Focus
        // HRLHLHPDF60C (ED 2.1-2.3, VC 3.0-11.0; ja body HRLHLHDPF608 of ED 2.3; VC 12.0 ijW50SIhwvZIpfrdytckiQ),
        // ANSI X3.23-1985 6.3.1.1.2 (VI-55), ISO/IEC FCD 1989:2001 8.8.4.1.1.4; Enterprise COBOL 4.2 Table 24 allows
        // no comparison of an arithmetic expression with alphanumeric items. cobc 3.2 accepts it (T0422, GC only).
        Value::Expression(_) => error(
            node,
            format!(
                "an arithmetic expression cannot be compared with characters: a numeric operand compared with characters must be \
                 an integer data item or an integer literal (Micro Focus HRLHLHPDF60C; ANSI X3.23-1985 6.3.1.1.2; ISO/IEC FCD 1989:2001 8.8.4.1.1.4; \
                 IBM Enterprise COBOL 4.2 Language Reference, Table 24, p. 282){}",
                lowerer.remedy_beside_activation()
            ),
        ),
    };
    let (mut a, mut b) = (characters(a)?, characters(b)?);
    if !lowerer.program.settings.removes_signs {
        (a, b) = (with_sign(a, node)?, with_sign(b, node)?);
    }
    if a.dbcs_space().is_some() || b.dbcs_space().is_some() || a_dbcs.is() || b_dbcs.is() {
        lowerer.check_micro_focus_dbcs(&a, a_dbcs, &b, b_dbcs, node)?;
    } else if a.is_national() || b.is_national() || a.is_dbcs() || b.is_dbcs() {
        lowerer.needs_plain_groups(&a, &b, node)?;
        let is_group = |o: &Operand| matches!(o, Operand::Item(p) if lowerer.is_plain_group(p));
        if is_group(&a) || is_group(&b) {
            (a, b) = (as_bytes(a), as_bytes(b));
        } else if a.is_dbcs() || b.is_dbcs() {
            lowerer.check_dbcs(&a, &b, node)?;
        } else {
            lowerer.check_characters(&a, node)?;
            lowerer.check_characters(&b, node)?;
        }
    }
    if lowerer.program.settings_at(node).zero_length_false {
        return lowerer.zero_length_false(a, relation, b, node);
    }
    lowerer.texts(a, relation, b, node)
}

impl Lowerer<'_> {
    /// [MF] Lowers with the comparisons which DBSPACE"MIXED" defines, or without (HRCDRHCDIR2J), see [`Self::texts`].
    pub(crate) fn with_mixed<T>(&self, defined: bool, f: impl FnOnce() -> T) -> T {
        let before = self.mixed_defined.replace(defined);
        let out = f();
        self.mixed_defined.set(before);
        out
    }

    /// A comparison of characters. [MF] With DBSPACE"MIXED" (HRCDRHCDIR2J) one which its rules can change is
    /// [`Condition::MixedTexts`]: with SPACE, or of two whose lengths can differ, each SPACE, an item of characters,
    /// a literal or a function. Of these the page defines those which are equal or not equal, in IF, EVALUATE or
    /// PERFORM UNTIL (`mixed_defined`), of a data item with SPACE or with another data item, each alphanumeric (a
    /// group, or a part of an item, too) or PIC G or N (class DBCS, not edited); the others stop the program where
    /// its rules would give another result than the general one. The DBCS space is that of the system, of the code
    /// page of the source, which needs to be known.
    pub(crate) fn texts(&self, a: Operand, relation: Relation, b: Operand, node: &Tree) -> Result<Condition> {
        if !self.program.settings.dbcs_space_mixed {
            return Ok(Condition::Texts(a, relation, b));
        }
        let is_space = |o: &Operand| matches!(o, Operand::Figurative(Figurative::Space));
        let is_characters = |o: &Operand| match o {
            Operand::Item(p) => !p.kind.is_national() && !matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_) | Kind::Pointer(_) | Kind::Object),
            Operand::Text(_) => true,
            Operand::Function(f) => !f.is_national,
            _ => false,
        };
        let length = |o: &Operand| match o {
            Operand::Item(p) if p.part.is_none() && p.has_fixed_length() => Some(p.size),
            Operand::Text(t) => Some(t.len()),
            _ => None,
        };
        let changes = match (is_space(&a), is_space(&b)) {
            (true, false) => is_characters(&b),
            (false, true) => is_characters(&a),
            (false, false) => is_characters(&a) && is_characters(&b) && (length(&a).is_none() || length(&a) != length(&b)),
            (true, true) => false,
        };
        if !changes {
            return Ok(Condition::Texts(a, relation, b));
        }
        let Some(code) = DoubleByteCode::of_source() else {
            return error(
                node,
                "not supported: this comparison with DBSPACE\"MIXED\", as its DBCS space is that of the system, of the code page, which is \
                 not known: give the encoding of the source, Shift_JIS or EUC-JP (HRCDRHCDIR2J)",
            );
        };
        self.needs_plain_groups(&a, &b, node)?;
        let is_alphanumeric = |p: &Place| {
            let item = p.item.map(|i| &self.owner(p).program.items[i]);
            // What a function gives is a data item, elementary or a group (HRLHLHCLANU045F004, vka1742953022502).
            p.part.is_some() || self.result_is_group(p).is_some() || self.is_plain_group(p) || item.and_then(|i| i.picture.as_ref()).is_some_and(|picture| picture.category == Category::Alphanumeric)
        };
        let is_item = |o: &Operand| match o {
            Operand::Item(p) => match &*p.kind {
                Kind::Dbcs(_, DbcsForm::Left | DbcsForm::Right, _) => true,
                Kind::Text | Kind::RightText => is_alphanumeric(p),
                _ => false,
            },
            _ => false,
        };
        let defined = self.mixed_defined.get()
            && matches!(relation, Relation::Equal | Relation::NotEqual)
            && (is_space(&a) || is_item(&a))
            && (is_space(&b) || is_item(&b));
        Ok(Condition::MixedTexts(a, relation, b, Mixed { space: code.space(), defined }))
    }

    /// ZEROLENGTHFALSE of Micro Focus: all comparisons between two groups of length 0, and
    /// between an item of length 0 and a figurative constant, return false, whatever the
    /// relation (HRCDRHCDIR7G). Without it they are true, as such items are equal. A group can
    /// have the length 0 if its length depends on an OCCURS DEPENDING ON, or if it has no size.
    fn zero_length_false(&self, a: Operand, relation: Relation, b: Operand, node: &Rc<Tree>) -> Result<Condition> {
        let is_empty_group = |o: &Operand| matches!(o, Operand::Item(p) if (p.varies() || p.size == 0) && self.is_plain_group(p));
        let is_empty_any = |o: &Operand| matches!(o, Operand::Item(p) if p.part.is_none() && self.is_any_length(p));
        let can_be_empty = |o: &Operand| is_empty_group(o) || is_empty_any(o);
        let is_figurative = |o: &Operand| matches!(o, Operand::Figurative(_));
        // For ANY LENGTH only against a figurative constant, as the page names groups for the other pair.
        let pair = is_empty_group(&a) && (can_be_empty(&b) || is_figurative(&b))
            || is_empty_group(&b) && is_figurative(&a)
            || is_empty_any(&a) && is_figurative(&b)
            || is_empty_any(&b) && is_figurative(&a);
        if !pair {
            return self.texts(a, relation, b, node);
        }
        let empty = |o: &Operand| -> Result<Condition> {
            let zero = Expression::Number(Decimal::new(0, 0));
            Ok(Condition::Numbers(self.length(o.clone(), node)?, Relation::Equal, zero))
        };
        let both = match (can_be_empty(&a), can_be_empty(&b)) {
            (true, true) => Condition::And(Box::new(empty(&a)?), Box::new(empty(&b)?)),
            (true, false) => empty(&a)?,
            _ => empty(&b)?,
        };
        // If one of them has a length, then the comparison is as it is; if not, it is false.
        Ok(Condition::And(Box::new(Condition::Not(Box::new(both))), Box::new(self.texts(a, relation, b, node)?)))
    }
}

/// Where a condition-name is written as the object of a relation condition (T0423).
#[derive(Clone, Copy)]
struct Form {
    /// It is the name of a switch status.
    switch: bool,
    /// The relation has its subject written.
    subject: bool,
    /// It is the first in parentheses.
    opened: bool,
    /// The subject is that of an EVALUATE.
    evaluated: bool,
    /// An operator came before in the same condition: the relation is an abbreviation.
    abbreviated: bool,
}

impl Lowerer<'_> {
    /// [MF] Why `what` is refused at a level of Micro Focus before 12: the omitted-argument and instance-of conditions came
    /// with Net Express 4.0 and Server Express 4.0, whose Language Reference has them (lrpdf6: "The simple conditions are
    /// the relation, class, condition-name, switch-status, sign and omitted-argument conditions"; lhpdf60l and lhpdf60m of
    /// Server Express 4.0 SP1 and later). Those of Net Express 3.0 and 3.1, Server Express 1.0 to 2.2 SP1 and Object
    /// COBOL 4.1 have neither: their simple conditions are "the relation, class, condition-name, switch-status, and sign
    /// conditions" (lrpdf6), and no page tells of an instance-of condition.
    ///
    /// `has`: whether the release has it. `page`: that of the Language Reference which would.
    pub(crate) fn before_net_express_4(&self, what: &str, text: &str, has: bool, page: &str) -> Option<String> {
        // The level is for the message.
        let level = self.program.settings.rules.mf_level().filter(|_| !has)?;
        Some(format!(
            "not supported: {what} {text} at level {level} of Micro Focus, as it came with Net Express 4.0 and Server Express 4.0 \
             (level 12): the Language Reference of Net Express 3.1 and Server Express 2.2 SP1 does not have it ({page})"
        ))
    }
}
