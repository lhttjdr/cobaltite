//! The command line and the environment: ACCEPT and DISPLAY with ARGUMENT-NUMBER,
//! ARGUMENT-VALUE, COMMAND-LINE, ENVIRONMENT-NAME and ENVIRONMENT-VALUE, and
//! those with ENVIRONMENT of GnuCOBOL. See [`Surroundings`].

use std::fmt;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::Surroundings;

use crate::calls::misplaced;
use crate::lower::Lowerer;
use crate::statements::Context;
use crate::syntax::{error, nodes, only, parts, unsupported, Part, Result};
use crate::*;

/// Those which fail are for ON EXCEPTION.
#[derive(Debug)]
pub enum Outside {
    /// How many arguments there are, without the name of the program.
    CountArguments(Place),
    /// The next one. Fails if there is none; then the item is not changed.
    NextArgument(Place),
    /// All of them, with a space between them, or what SetLine has put there.
    Line(Place),
    /// The variable which Name has chosen. Fails if there is none; then the item gets
    /// spaces, or zero.
    Value(Place),
    Variable { name: Operand, to: Place },
    /// Which argument is the next one. Fails if there are not that many.
    ChooseArgument(Expression),
    SetLine(Operand),
    Name(Operand),
    /// Fails if Name has not chosen a variable.
    SetValue(Operand),
    SetVariable { name: Operand, value: Operand },
}

impl Outside {
    /// What it changes.
    pub fn to(&self) -> Option<&Place> {
        match self {
            Outside::CountArguments(p) | Outside::NextArgument(p) | Outside::Line(p) | Outside::Value(p) | Outside::Variable { to: p, .. } => Some(p),
            _ => None,
        }
    }
}

impl fmt::Display for Outside {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Outside::CountArguments(p) => write!(f, "accept {p} from the number of arguments"),
            Outside::NextArgument(p) => write!(f, "accept {p} from the next argument"),
            Outside::Line(p) => write!(f, "accept {p} from the command line"),
            Outside::Value(p) => write!(f, "accept {p} from the variable"),
            Outside::Variable { name, to } => write!(f, "accept {to} from the variable {name}"),
            Outside::ChooseArgument(n) => write!(f, "choose argument {n}"),
            Outside::SetLine(o) => write!(f, "set the command line to {o}"),
            Outside::Name(o) => write!(f, "choose the variable {o}"),
            Outside::SetValue(o) => write!(f, "set the variable to {o}"),
            Outside::SetVariable { name, value } => write!(f, "set the variable {name} to {value}"),
        }
    }
}

fn last_word(node: &Tree) -> String {
    let words = parts(node).into_iter().filter_map(|p| if let Part::Word(w) = p { Some(w) } else { None });
    words.last().unwrap_or_default()
}

impl Lowerer<'_> {
    /// Whether ACCEPT is for one of these. If so it is done.
    pub fn accept_from_outside(&mut self, phrase: &Rc<Tree>, s: &Rc<Tree>, context: Context) -> Result<bool> {
        let inner = nodes(phrase);
        let from = match (phrase.name().unwrap_or_default(), inner.get(1)) {
            ("acceptFromMnemonic", Some(name)) => self.device(name)?,
            ("acceptFromCommandLine" | "acceptFromOther", _) => last_word(phrase),
            _ => return Ok(false),
        };
        let rule = self.rules.surroundings;
        let is_there = match from.as_str() {
            "ARGUMENT-NUMBER" | "ARGUMENT-VALUE" | "COMMAND-LINE" | "ENVIRONMENT-VALUE" => rule != Surroundings::None,
            // Format 6 of ACCEPT for Micro Focus (GUID-8DFE6307 of Enterprise Developer 4.0 to 11.0).
            "ENVIRONMENT" => matches!(rule, Surroundings::GnuCobol | Surroundings::MicroFocus),
            _ => false,
        };
        if !is_there {
            return Ok(false);
        }
        let Some(target) = inner.first() else { return unsupported(s) };
        let to = self.changed(target)?;
        let is_number = matches!(&*to.kind, Kind::Number(_));
        if from == "ARGUMENT-NUMBER" && !is_number {
            return error(target, format!("{} has to be a number here", to.name));
        }
        if matches!(&*to.kind, Kind::Floating(_)) {
            return error(target, format!("not supported: ACCEPT for {}, which is in floating point", to.name));
        }
        if crate::external_float::place_external_float(&to) {
            return error(target, format!("not yet: ACCEPT with the external floating-point item {}: the page allows it (HRLHLHPDF801); slice 2", to.name));
        }
        if from != "ARGUMENT-NUMBER" && rule == Surroundings::MicroFocus && !matches!(&*to.kind, Kind::Text) {
            return error(target, format!("{} has to be alphanumeric here", to.name));
        }
        let what = match (from.as_str(), inner.get(1)) {
            ("ARGUMENT-NUMBER", _) => Outside::CountArguments(to),
            ("ARGUMENT-VALUE", _) => Outside::NextArgument(to),
            ("COMMAND-LINE", _) => Outside::Line(to),
            ("ENVIRONMENT-VALUE", _) => Outside::Value(to),
            (_, Some(name)) => {
                // Syntax rule 6 of ACCEPT for Micro Focus: the name is an alphanumeric data item
                // or a string object, not a literal.
                let operand = self.name_outside(name)?;
                let is_item = matches!(&operand, Operand::Item(p) if matches!(&*p.kind, Kind::Text | Kind::RightText));
                if rule == Surroundings::MicroFocus && !is_item {
                    return error(name, "the name of the environment variable has to be an alphanumeric data item here");
                }
                Outside::Variable { name: operand, to }
            }
            _ => return unsupported(s),
        };
        // The item is undefined after ON EXCEPTION of format 6 of Micro Focus (HRLHLHPDF801), so its
        // statements must not read it. Those after the ACCEPT, and those of what they perform, are
        // not looked at.
        if let Outside::Variable { to, .. } = &what {
            if rule == Surroundings::MicroFocus {
                self.undefined_on_failure = Some(to.clone());
            }
        }
        self.add(Operation::Outside(what), s);
        self.exceptions(phrase, "onException", "notOnException", s, context);
        self.undefined_on_failure = None;
        if let Some(read) = self.undefined_read.take() {
            return error(s, format!("not supported: {read} after ON EXCEPTION of ACCEPT ... FROM ENVIRONMENT, which leaves the item undefined"));
        }
        Ok(true)
    }

    /// What is after UPON. The names for these are words for the grammar, unless they are
    /// names of the program.
    pub fn device_upon(&self, upon: &Rc<Tree>) -> Result<String> {
        match &nodes(upon)[..] {
            [name] => self.device(name),
            _ => Ok(last_word(upon)),
        }
    }

    /// The same for DISPLAY.
    pub fn display_outside(&mut self, s: &Rc<Tree>, context: Context) -> Result<bool> {
        let Some(upon) = s.child_named("uponClause") else { return Ok(false) };
        let device = self.device_upon(&upon)?;
        let is_one = matches!(device.as_str(), "ARGUMENT-NUMBER" | "COMMAND-LINE" | "ENVIRONMENT-NAME" | "ENVIRONMENT-VALUE");
        if !is_one || self.rules.surroundings == Surroundings::None {
            return Ok(false);
        }
        let items: Vec<_> = nodes(s).into_iter().filter(|n| !matches!(n.name(), Some("uponClause" | "end" | "onException" | "notOnException"))).collect();
        let [item] = &items[..] else { return error(s, format!("DISPLAY can only have one item for {device}")) };
        if !matches!(item.name(), Some("identifier" | "literal")) {
            return unsupported(s);
        }
        let what = match device.as_str() {
            "ARGUMENT-NUMBER" => Outside::ChooseArgument(self.integer_of(self.number_value(item)?, item)?),
            "COMMAND-LINE" => Outside::SetLine(self.name_outside(item)?),
            "ENVIRONMENT-NAME" => Outside::Name(self.name_outside(item)?),
            _ => Outside::SetValue(self.name_outside(item)?),
        };
        self.add(Operation::Outside(what), s);
        self.exceptions(s, "onException", "notOnException", s, context);
        Ok(true)
    }

    /// `SET ENVIRONMENT`
    pub fn set_outside(&mut self, s: &Rc<Tree>) -> Result<bool> {
        let Some(name) = s.child_named("environment") else { return Ok(false) };
        // [ACU] More pairs (format 6, p. 6-328).
        if s.children().iter().filter(|c| c.is_node_named("environment")).count() > 1 {
            return unsupported(s);
        }
        let Some(value) = s.child_named("to").filter(|_| self.rules.surroundings == Surroundings::GnuCobol) else { return unsupported(s) };
        let what = Outside::SetVariable { name: self.name_outside(&only(&name)?)?, value: self.name_outside(&only(&value)?)? };
        self.add(Operation::Outside(what), s);
        Ok(true)
    }

    /// Something which has characters.
    fn name_outside(&self, node: &Rc<Tree>) -> Result<Operand> {
        let operand = if node.is_node_named("alphanumericLiteral") { self.literal(node)? } else { self.operand(node)? };
        match operand {
            Operand::Number(..) => error(node, "this has to be alphanumeric"),
            o => Ok(o),
        }
    }

    /// The statements after ON EXCEPTION and the like, if there are any.
    pub fn exceptions(&mut self, phrase: &Rc<Tree>, failed: &str, succeeded: &str, s: &Rc<Tree>, context: Context) {
        let cases = crate::statements::Cases::both(&crate::statements::case_of(failed), &crate::statements::case_of(succeeded));
        let phrase_of = |n: &str| phrase.child_named(n).filter(|p| !self.taken.iter().any(|t| Rc::ptr_eq(t, p)));
        let (failed, succeeded) = (phrase_of(failed), phrase_of(succeeded));
        let body = |p: Option<Rc<Tree>>| p.and_then(|p| p.child_named("nestedStatements"));
        let (failed, mut succeeded) = (body(failed), body(succeeded));
        if let Some(p) = failed.as_ref().filter(|_| succeeded.is_none() && !self.rules.display_has_exceptions).and_then(misplaced) {
            succeeded = p.child_named("nestedStatements");
            self.taken.push(p);
        }
        if failed.is_some() || succeeded.is_some() {
            self.cases = Some(cases);
            self.branch(Condition::Failed, failed, succeeded, s, context);
        }
    }
}
