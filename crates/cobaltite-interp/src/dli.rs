//! DL/I of IMS: EXEC DLI, and CALL 'CBLTDLI' and 'AIBTDLI', with
//! `cobaltite_description::dli::exec`, which compiled programs use too. The masks of the PCBs
//! are in the memory, before the storage of the first program.

use std::io::Write;
use std::ops::Range;

use cobaltite_ir::{Argument, Expression, InProgram, Operand, Place, Returning};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::{Decimal, Kind, Repr};

use crate::description::cics::exec::Store;
use crate::description::dli::exec::{self, Calls, Counts, Executes, Given, Session};
use crate::memory::STORAGE;
use crate::{Machine, Problem, Result1};

fn wrong<T>(text: impl Into<String>) -> Result1<T> {
    Err(Problem::Text(text.into()))
}

impl Machine<'_> {
    /// Makes the PCBs and the databases, if the description has them. The texts of `ims` are read again in the
    /// encoding of the sources (`Description::with_ims_in`), as the programs have their data.
    pub(crate) fn prepare_dli(&mut self) -> Result1<()> {
        if self.described.as_ref().is_some_and(|d| d.description.has_ims_texts_not_yet()) {
            // They are read once, so programs whose sources are read in different encodings would need them in each.
            let encoding = self.programs[0].source_encoding.clone();
            if let Some(other) = self.programs.iter().find(|p| p.source_encoding != encoding) {
                return wrong(format!(
                    "not supported: texts of `ims` which are not ASCII with programs whose sources are read in different encodings: {} in {}, {} in {}",
                    self.programs[0].name,
                    encoding.as_deref().unwrap_or("UTF-8"),
                    other.name,
                    other.source_encoding.as_deref().unwrap_or("UTF-8")
                ));
            }
            // Before the run starts nobody else has the description, as in `prepare_cics`.
            if let Some(d) = self.described.as_mut() {
                std::rc::Rc::make_mut(&mut d.description).with_ims_in(encoding.as_deref()).map_err(|e| Problem::Text(e.to_string()))?;
            }
        }
        let Some(ims) = self.described.as_ref().and_then(|d| d.description.ims.clone()) else { return Ok(()) };
        let mut masks = Vec::new();
        for p in 0..ims.pcbs.len() {
            let start = self.memory.len();
            self.memory.extend(exec::first_mask(&ims, p));
            masks.push(start..self.memory.len());
        }
        let is_cics = self.programs[0].cics.is_some();
        self.dli = Session::new(ims, is_cics, masks).map_err(Problem::Text)?;
        Ok(())
    }

    /// The PCBs are the parameters of the first program, in their order.
    pub(crate) fn pcb_parameters(&mut self) -> Result1<()> {
        let program = &self.programs[0];
        let count = program.parameters.len();
        let masks: Vec<Range<usize>> = self.dli.areas().collect();
        if count > masks.len() {
            return wrong(format!("{} has {count} parameters, but the PSB in the description of the input has only {} PCBs", program.name, masks.len()));
        }
        if let Some(i) = program.by_value.iter().position(Option::is_some) {
            return wrong(format!("{} has {} BY VALUE, but IMS passes a PCB", program.name, program.parameters[i]));
        }
        self.current.parameters = masks[..count].iter().map(|r| Some(r.clone())).collect();
        Ok(())
    }

    /// Does a call of DL/I, if the description has `ims` and does not tell what the program does
    /// itself. Gives whether it was one.
    pub(crate) fn call_dli(&mut self, name: &str, arguments: &[Argument], returning: Option<&Returning>) -> Result1<bool> {
        if !self.described.as_ref().is_some_and(|d| exec::is_executed(name, &d.description)) {
            return Ok(false);
        }
        self.returning_from(name, returning)?;
        self.eib_outside(name, false, arguments)?;
        let mut arguments = arguments;
        let mut count = None;
        // A count of the rest can come first, as a binary fullword.
        if let Some(first) = arguments.first() {
            if matches!(&*first.place.kind, Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked | Repr::Decimal)) {
                count = Some((Given { range: self.range(&first.place)?, name: first.place.name.clone() }, &*first.place.kind));
                arguments = &arguments[1..];
            }
        }
        let given = |a: &Argument| Ok(Given { range: self.argument_range(a)?, name: a.place.name.clone() });
        let given = arguments.iter().map(given).collect::<Result1<Vec<_>>>()?;
        Calls::call_dli(self, name, count, &given)?;
        Ok(true)
    }

    /// Whether a CALL of this name, which no program has, is one of DL/I which asks itself for the bytes which it uses.
    pub(crate) fn asks_for_dli(&self, name: &str) -> bool {
        self.described.as_ref().is_some_and(|d| exec::asks_itself(name, &d.description, &self.dli))
    }
}

impl<'a> Executes for Machine<'a> {
    type Parts = InProgram;

    fn dli(&self) -> &Session {
        &self.dli
    }

    fn dli_mut(&mut self) -> &mut Session {
        &mut self.dli
    }

    fn characters(&self, name: &Operand, length: usize) -> Result1<Vec<u8>> {
        Machine::characters(self, name, length)
    }

    fn number(&self, n: &Expression) -> Result1<Decimal> {
        self.evaluate(n)
    }

    fn area(&self, a: &Argument) -> Result1<Range<usize>> {
        self.argument_range(a)
    }

    fn area_length(&self, a: &Argument) -> Result1<usize> {
        Ok(self.range(&a.place)?.len())
    }

    fn block(&self, p: &Place) -> Result1<Range<usize>> {
        self.range(p)
    }

    fn bytes(&self, r: Range<usize>) -> &[u8] {
        self.memory.during(STORAGE, || &self.memory[r])
    }

    /// Exactly the bytes sent, which can go on past the item (FROM without SEGLENGTH).
    fn sent(&self, a: &Argument, r: Range<usize>) -> Result1<()> {
        self.undefined.check(r.clone(), &a.place.name, &self.programs[self.current.program].unspecified).map_err(Problem::Text)?;
        self.check_known_at(&r, &a.place.name)
    }

    fn argument_bytes(&self, range: Range<usize>, name: &str) -> Result1<Vec<u8>> {
        Machine::argument_bytes(self, range, name).map_err(Problem::Text)
    }

    fn known_argument_bytes(&self, range: Range<usize>) -> Vec<u8> {
        Machine::known_argument_bytes(self, range)
    }

    /// What DL/I puts there is known and not undefined any more, and only that (`undefined::end_forgotten`).
    fn bytes_mut(&mut self, r: Range<usize>) -> &mut [u8] {
        self.defines(&r);
        &mut self.memory[r]
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut *self.out
    }

    fn time_now(&self) -> Result1<Now> {
        Machine::time_now(self)
    }

    fn counts(&mut self) -> Option<&mut Counts> {
        self.described.as_mut().map(|d| &mut d.dli)
    }

    fn address_of(&self, at: usize) -> Result1<u64> {
        self.address_at(at, "the PCB")
    }

    fn cics_commits(&mut self) {
        Store::cics_commits(self);
    }
}
