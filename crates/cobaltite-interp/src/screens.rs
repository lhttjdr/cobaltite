//! ACCEPT and DISPLAY on the screen, with `cobaltite_description::screens`, which compiled
//! programs use too.

use std::io::Write;
use std::ops::Range;

use cobaltite_ir::{undefined, unknown, Expression, InProgram, Operand, Operation, Place};
use cobaltite_runtime::screen::{Key, Terminal};
use cobaltite_runtime::{Decimal, Figurative};

use crate::description::screens::{Executes, ItemOf, OnScreen, Source};
use crate::{Machine, Outcome, Result1};

impl Machine<'_> {
    pub(crate) fn has_screens_of_gnucobol(&self) -> bool {
        self.rules().screens == cobaltite_ir::Screens::GnuCobol
    }
}

impl Machine<'_> {
    /// Where an item of a statement for the screen is. What finds it is used, whether the item is then read, filled or only measured: asked here,
    /// where it is found, and not before the statement, as ACCEPT can fill what finds its next item (HRLHLHPDF801).
    fn find_on_screen(&self, i: &Place) -> Result1<Range<usize>> {
        let finds = undefined::finds(i);
        self.check_all(&finds)?;
        self.check_known(&finds)?;
        self.range(i)
    }
}

impl<'m> Executes for Machine<'m> {
    type Parts = InProgram;

    fn on_screen(&self) -> &OnScreen {
        &self.on_screen
    }

    fn on_screen_mut(&mut self) -> &mut OnScreen {
        &mut self.on_screen
    }

    fn has_screens_of_gnucobol(&self) -> bool {
        Machine::has_screens_of_gnucobol(self)
    }

    fn terminal(&mut self) -> Option<&mut dyn Terminal> {
        self.terminal.as_mut().map(|t| &mut **t as &mut dyn Terminal)
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut *self.out
    }

    fn screen_encoding(&self) -> Option<&str> {
        self.programs[self.current.program].source_encoding.as_deref()
    }

    fn has_described_keys(&self) -> bool {
        self.described.as_ref().is_some_and(|d| d.description().keys.is_some())
    }

    fn keys_for_accept(&mut self) -> Result1<Option<Vec<Key>>> {
        Machine::keys_for_accept(self)
    }

    fn item<'a>(&'a self, i: &'a Place) -> ItemOf<'a> {
        ItemOf { name: &i.name, kind: &i.kind, size: i.size }
    }

    fn bytes(&self, i: &Place) -> Result1<Vec<u8>> {
        let range = self.find_on_screen(i)?;
        self.check_known_at(&range, &i.name)?;
        self.check_defined(&range, &i.name)?;
        Ok(self.memory[range].to_vec())
    }

    fn contents(&self, i: &Place) -> Result1<Vec<u8>> {
        let range = self.find_on_screen(i)?;
        self.check_known_at(&range, &i.name)?;
        Ok(self.memory[range].to_vec())
    }

    fn length_of(&self, i: &Place) -> Result1<usize> {
        Ok(self.find_on_screen(i)?.len())
    }

    fn put_bytes(&mut self, i: &Place, bytes: &[u8]) -> Result1<()> {
        let range = self.find_on_screen(i)?;
        self.defines(&range);
        self.memory[range].copy_from_slice(bytes);
        Ok(())
    }

    fn put_first(&mut self, i: &Place, bytes: &[u8]) -> Result1<()> {
        let start = self.find_on_screen(i)?.start;
        let range = start..start + bytes.len();
        self.defines(&range);
        self.memory[range].copy_from_slice(bytes);
        Ok(())
    }

    fn number_in(&self, i: &Place) -> Result1<Decimal> {
        self.bytes(i)?;
        Machine::number(self, i)
    }

    fn number(&self, n: &Expression) -> Result1<Decimal> {
        let uses = unknown::expression_uses(n);
        self.check_all(&uses)?;
        self.check_known(&uses)?;
        self.evaluate(n)
    }

    fn is_literal(&self, n: &Expression) -> bool {
        matches!(n, Expression::Number(_))
    }

    fn source<'a>(&'a self, t: &'a Operand) -> Source<'a, Place> {
        match t {
            Operand::Item(p) => Source::Item(p),
            Operand::Figurative(Figurative::All(t)) => Source::All(t),
            _ => Source::Other,
        }
    }

    fn characters(&self, t: &Operand, length: usize) -> Result1<Vec<u8>> {
        let uses = unknown::operand_uses(t);
        self.check_all(&uses)?;
        self.check_known(&uses)?;
        Machine::characters(self, t, length)
    }

    fn move_item(&mut self, from: &Place, to: &[Place]) -> Result1<()> {
        let store = Operation::Move { from: Operand::Item(from.clone()), to: to.to_vec() };
        self.operation(&store, None, &Default::default())
    }

    fn set_failed(&mut self, failed: bool) {
        self.outcome = if failed { Outcome::Failed } else { Outcome::Succeeded };
    }
}
