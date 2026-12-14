//! Parameters, CALL and CANCEL.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::{Definition, ItemId, Section};

use crate::lower::Lowerer;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, only, text_of, unsupported, upper, Result};
use crate::*;

impl Lowerer<'_> {
    /// The parameters in the header of the procedure division.
    pub fn header(&self, division: &Rc<Tree>) -> Result<Vec<ItemId>> {
        let mut out = Vec::new();
        let Some(header) = division.child_named("header") else { return unsupported(division) };
        let groups = match nodes(&header).as_slice() {
            [] if upper(&header).trim_end_matches(['.', ' ']) == "PROCEDURE DIVISION" => return Ok(out),
            [using] if using.is_node_named("using") && upper(using).starts_with("USING ") => nodes(using),
            _ => return unsupported(&header),
        };
        for g in groups {
            if !g.is_node_named("byReference") {
                return unsupported(&g);
            }
            for a in nodes(&g) {
                let name = only(&*only(&a)?)?;
                if !a.is_node_named("arg") || !name.is_node_named("dataName") {
                    return unsupported(&a);
                }
                match self.definition(&name)? {
                    Some(Definition::Item(i)) if self.program.items[i].section == Section::Linkage => out.push(i),
                    _ => return error(&name, format!("{} is not in the LINKAGE SECTION", upper(&name))),
                }
            }
        }
        Ok(out)
    }

    /// The name of a program to call.
    fn name_of_program(&self, node: &Rc<Tree>) -> Result<Operand> {
        let name = if matches!(node.name(), Some("alphanumericLiteral" | "alphanumeric")) { self.literal(node)? } else { self.operand(node)? };
        match name {
            Operand::Item(p) if !matches!(&*p.kind, Kind::Text) => {
                error(node, format!("{} cannot have the name of a program", p.name))
            }
            Operand::National(t) => match cobaltite_runtime::characters_of_national(&t) {
                Ok(t) => Ok(Operand::Text(t)),
                Err(_) => unsupported(node),
            },
            Operand::Item(_) | Operand::Text(_) => Ok(name),
            _ => unsupported(node),
        }
    }

    pub fn call(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut program, mut arguments) = (None, Vec::new());
        let (mut failed, mut called) = (None, None);
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "programName" => program = Some(self.name_of_program(&only(&n)?)?),
                "using" => {
                    for group in nodes(&n) {
                        let copies = match group.name().unwrap_or_default() {
                            "byReference" => false,
                            "byContent" => true,
                            _ => return unsupported(&group),
                        };
                        for a in nodes(&group) {
                            if !a.is_node_named("arg") {
                                return unsupported(&a);
                            }
                            arguments.push(self.argument(&only(&a)?, copies, s)?);
                        }
                    }
                }
                "onException" | "onOverflow" if nodes(&n).len() == 1 => failed = Some(part(&n, "nestedStatements")?),
                "notOnException" => called = Some(part(&n, "nestedStatements")?),
                "end" => {}
                _ => return unsupported(&n),
            }
        }
        let Some(program) = program else { return unsupported(s) };
        if let Operand::Text(number) = &program {
            if self.call_for_screen(number, &arguments, s)? {
                return Ok(());
            }
        }
        if called.is_none() && failed.as_ref().and_then(misplaced).is_some() {
            self.needs("run.on-exception-after-display", s)?;
        }
        if let Some(phrase) = failed.as_ref().filter(|_| called.is_none() && !self.rules.display_has_exceptions).and_then(misplaced) {
            called = Some(part(&phrase, "nestedStatements")?);
            self.taken.push(phrase);
        }
        let after = self.block();
        let then = if called.is_some() { self.block() } else { after };
        let otherwise = failed.is_some().then(|| self.block());
        self.end(End::Call { program, arguments, then, otherwise }, s, after);
        self.body(then, called, after, s, context);
        self.body(otherwise.unwrap_or(after), failed, after, s, context);
        Ok(())
    }

    fn argument(&mut self, node: &Rc<Tree>, copies: bool, s: &Tree) -> Result<Argument> {
        let (size, from) = match self.operand(node)? {
            Operand::Item(place) if !copies => return Ok(Argument { end: self.end_of(&place), place }),
            // Its bytes as they are.
            Operand::Item(p) => (p.size, Operand::Item(Place { kind: Rc::new(Kind::Text), ..p })),
            Operand::Text(t) | Operand::National(t) => (t.len(), Operand::Text(t)),
            _ => return unsupported(node),
        };
        let place = self.temporary(&text_of(node), size);
        self.add(Operation::Move { from, to: vec![place.clone()] }, s);
        Ok(Argument { end: self.end_of(&place), place })
    }

    pub fn cancel(&mut self, s: &Rc<Tree>) -> Result<()> {
        let programs = nodes(s).iter().map(|n| self.name_of_program(n)).collect::<Result<Vec<_>>>()?;
        self.add(Operation::Cancel { programs }, s);
        Ok(())
    }
}

/// For IBM a DISPLAY does not have this phrase, so one after it belongs to the
/// CALL. The grammar, which is for all dialects, gives it to the DISPLAY.
pub(crate) fn misplaced(body: &Rc<Tree>) -> Option<Rc<Tree>> {
    let last = nodes(body).pop().filter(|n| n.is_node_named("statement"))?;
    last.child_named("displayStatement")?.child_named("notOnException")
}
