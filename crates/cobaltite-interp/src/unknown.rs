//! Bytes whose value is not known, by the rules of [`cobaltite_ir::unknown`].

use cobaltite_ir::{unknown, End, Operand, Operation, Place};

use crate::{Machine, Problem, Result1};

impl<'a> Machine<'a> {
    /// Ends the program if an operation uses bytes which are not known. MOVE of characters to
    /// characters does not use those it moves, but its subscripts.
    pub(crate) fn check_known_in(&self, operation: &Operation) -> Result1<()> {
        if self.unknown.is_empty() {
            return Ok(());
        }
        let places = match operation {
            Operation::Move { from: Operand::Item(from), to } if to.iter().all(|t| unknown::moves_characters(from, t)) => {
                let mut uses = unknown::uses(operation);
                uses.retain(|p| !std::ptr::eq(*p, from));
                uses
            }
            // So does STRING of characters, with what it keeps of the target: `string` moves
            // what is not known on, and ends the program if a delimiter is to be found in it.
            Operation::String { items, into, .. } if matches!(*into.kind, cobaltite_runtime::Kind::Text) => {
                let moved = |p: &Place| {
                    std::ptr::eq(p, into) || items.iter().any(|(i, _)| matches!(i, Operand::Item(i) if std::ptr::eq(p, i) && unknown::moves_characters(i, into)))
                };
                let mut uses = unknown::places(operation).unwrap_or_default();
                uses.retain(|p| !moved(*p));
                uses
            }
            _ => match unknown::places(operation) {
                Some(places) => places,
                None => return Err(Problem::Text(self.unknown_somewhere())),
            },
        };
        self.check_known(&places)
    }

    pub(crate) fn check_known(&self, places: &[&Place]) -> Result1<()> {
        if self.unknown.is_empty() {
            return Ok(());
        }
        for p in places {
            self.unknown.check(self.range(p)?, &p.name).map_err(Problem::Text)?;
        }
        Ok(())
    }

    /// Why a statement which does not tell which storage it uses cannot be executed.
    pub(crate) fn unknown_somewhere(&self) -> String {
        let why = self.unknown.first().unwrap_or_default();
        format!("the statement can use storage of which part is not known, as it comes from {why}")
    }
}

impl<'a> Machine<'a> {
    /// Ends the program if the end of a block uses bytes which are not known. Those of a
    /// condition, a CALL and GOBACK are checked where they are used; EXEC CICS, EXEC DLI,
    /// INVOKE, and what SORT and XML PARSE do are not followed.
    pub(crate) fn check_known_at_end(&self, end: &End) -> Result1<()> {
        match end {
            End::Switch { .. } => self.check_known(&cobaltite_ir::undefined::end_uses(end)),
            End::Call { program, .. } => self.check_known(&unknown::operand_uses(program)),
            End::Cics { .. } | End::Dli { .. } | End::Invoke(_) | End::XmlEvent(_) | End::StopSort { .. } => Err(Problem::Text(self.unknown_somewhere())),
            _ => Ok(()),
        }
    }
}
