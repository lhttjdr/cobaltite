//! IBM MQ: CALL 'MQCONN' and the other calls of the MQI, in the mode "ibm-mq" of `[mq]` in the
//! description of the input, with `cobaltite_description::mq`, which tells what each call does
//! with its arguments and refuses what the pages of IBM MQ do not settle.

use std::ops::Range;

use cobaltite_ir::{undefined, unknown, Argument, Passing, Returning};
use cobaltite_runtime::{is_little, Kind};

use crate::description::mq::{self, Arguments, WholeArguments};
use crate::memory::STORAGE;
use crate::{Machine, Problem, Result1};

fn text(p: Problem) -> String {
    match p {
        Problem::Text(t) => t,
        p => format!("{p:?}"),
    }
}

impl Machine<'_> {
    /// Loads the C client of IBM MQ if the description has `[mq]`, before the program runs: a run
    /// which cannot have it does not start.
    pub(crate) fn prepare_mq(&mut self) -> Result1<()> {
        let Some(m) = self.described.as_ref().and_then(|d| d.description.mq.clone()) else { return Ok(()) };
        self.mq = Some(mq::open_client(&m).map_err(Problem::Text)?);
        Ok(())
    }

    /// Whether a CALL of this name, which no program and no entry point has, is one of the MQI which the run makes and which asks itself for its
    /// bytes ([`mq::asks_itself`]).
    pub(crate) fn asks_for_mq(&self, name: &str) -> bool {
        self.described.as_ref().is_some_and(|d| mq::asks_itself(name, &d.description))
    }

    /// Makes a call of the MQI, if the description has `[mq]` and does not tell what the program
    /// does itself (`calls`). Gives whether it was one.
    pub(crate) fn call_mq(&mut self, name: &str, arguments: &[Argument], returning: Option<&Returning>) -> Result1<bool> {
        if !self.asks_for_mq(name) {
            return Ok(false);
        }
        self.look_for_arguments(arguments)?;
        self.returning_from(name, returning)?;
        self.eib_outside(name, false, arguments)?;
        let mut client = self.mq.take().expect("`prepare_mq` loaded it, as the description has `[mq]`");
        let result = mq::execute(name, &mut Args { m: self, arguments }, &mut *client);
        self.mq = Some(client);
        result.map_err(Problem::Text)?;
        Ok(true)
    }

    /// Before a CALL of the MQI or of OpenTP1, which finds each argument when it needs it, and an argument filled before can have moved it:
    /// while some bytes are undefined or not known, each has to be there now, as nothing looks at it later. Without such bytes nothing is
    /// asked: the CALL need not come to the argument (CHK-136, 137 of design/cases/checks-of-operations.tsv).
    pub(crate) fn look_for_arguments(&self, arguments: &[Argument]) -> Result1<()> {
        let program = &self.programs[self.current.program];
        for a in arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)) {
            if !self.unknown.is_empty() || self.had_undefined && undefined::is_watched(program, &a.place) {
                self.range(&a.place)?;
            }
        }
        Ok(())
    }
}

/// The arguments of a CALL of the MQI, where they are in the memory.
pub(crate) struct Args<'m, 'a, 'b> {
    pub(crate) m: &'m mut Machine<'a>,
    pub(crate) arguments: &'b [Argument],
}

impl Args<'_, '_, '_> {
    fn range(&self, i: usize) -> Result<Range<usize>, String> {
        self.m.argument_range(&self.arguments[i]).map_err(text)
    }

    /// Where `count` bytes from `offset` on are.
    fn part(&self, i: usize, offset: usize, count: usize) -> Result<Range<usize>, String> {
        let range = self.range(i)?;
        let start = range.start + offset;
        if start + count > range.end {
            return Err(format!("{} has {} bytes, not {}", self.arguments[i].place.name, range.len(), offset + count));
        }
        Ok(start..start + count)
    }

    /// Where the MQLONG of an argument is, and whether its first byte is the last: an elementary
    /// item of 4 bytes of binary, as `PIC S9(9) BINARY` of the COBOL declarations of the calls.
    fn long_at(&self, i: usize) -> Result<(Range<usize>, bool), String> {
        let place = &self.arguments[i].place;
        let range = self.m.range(place).map_err(text)?;
        match &*place.kind {
            Kind::Number(n) if range.len() == 4 => match is_little(n) {
                Some(little) => Ok((range, little)),
                None => Err(format!("{} is no binary item, as an MQLONG is PIC S9(9) BINARY", place.name)),
            },
            _ => Err(format!("{} is no binary item of 4 bytes, as an MQLONG is PIC S9(9) BINARY", place.name)),
        }
    }
}

impl WholeArguments for Args<'_, '_, '_> {
    fn bytes(&self, i: usize) -> Result<Vec<u8>, String> {
        let range = self.range(i)?;
        Ok(self.m.memory.during(STORAGE, || self.m.memory[range].to_vec()))
    }
}

impl Arguments for Args<'_, '_, '_> {
    fn count(&self) -> usize {
        self.arguments.len()
    }

    fn is_omitted(&self, i: usize) -> bool {
        let a = &self.arguments[i];
        matches!(a.passing, Passing::Omitted) || self.m.is_missing(a)
    }

    fn is_long(&self, i: usize) -> Result<(), String> {
        self.long_at(i).map(|_| ())
    }

    fn long(&self, i: usize) -> Result<i32, String> {
        let (range, is_little) = self.long_at(i)?;
        let bytes: [u8; 4] = self.m.argument_bytes(range, &self.name(i))?.try_into().expect("4 bytes");
        Ok(if is_little { i32::from_le_bytes(bytes) } else { i32::from_be_bytes(bytes) })
    }

    fn set_long(&mut self, i: usize, value: i32) -> Result<(), String> {
        let (range, is_little) = self.long_at(i)?;
        self.m.defines(&range);
        self.m.memory[range].copy_from_slice(&if is_little { value.to_le_bytes() } else { value.to_be_bytes() });
        Ok(())
    }

    /// Only where compiled programs would follow it too ([`unknown::can_arise`]): else the item has what it had, in both.
    fn set_not_known(&mut self, i: usize, why: &str) -> Result<(), String> {
        let (range, _) = self.long_at(i)?;
        if *self.m.follows_not_known.get_or_init(|| unknown::can_arise(self.m.programs)) {
            self.m.defines(&range);
            self.m.unknown.mark(range, why);
        }
        Ok(())
    }

    fn size(&self, i: usize) -> Result<usize, String> {
        Ok(self.range(i)?.len())
    }

    fn bytes_at(&self, i: usize, from: usize, count: usize, name: &str) -> Result<Vec<u8>, String> {
        self.m.argument_bytes(self.part(i, from, count)?, name)
    }

    fn known_at(&self, i: usize, from: usize, count: usize) -> Result<Option<Vec<u8>>, String> {
        let range = self.part(i, from, count)?;
        let is_known = self.m.unknown.first(&range).is_none() && self.m.undefined.first(&range).is_none();
        Ok(is_known.then(|| self.m.memory.during(STORAGE, || self.m.memory[range].to_vec())))
    }

    fn set_bytes(&mut self, i: usize, offset: usize, bytes: &[u8]) -> Result<(), String> {
        let range = self.part(i, offset, bytes.len())?;
        self.m.defines(&range);
        self.m.memory[range].copy_from_slice(bytes);
        Ok(())
    }

    fn name(&self, i: usize) -> String {
        self.arguments[i].place.name.clone()
    }

    /// From the items of the calling program (`cobaltite_ir::Program::data`): those of `size` bytes of
    /// binary which start at that byte, also as an occurrence of a table.
    fn is_little(&self, i: usize, offset: usize, size: usize) -> Result<bool, String> {
        let place = &self.arguments[i].place;
        if let (0, Kind::Number(n)) = (offset, &*place.kind) {
            if let Some(little) = is_little(n).filter(|_| place.size == size) {
                return Ok(little);
            }
        }
        let at = self.range(i)?.start + offset;
        let mut found = None;
        for d in &self.m.programs[self.m.current.program].data {
            let Kind::Number(n) = &*d.kind else { continue };
            let Some(little) = is_little(n).filter(|_| !d.is_group && d.size == size) else { continue };
            let Ok((base, _)) = self.m.area_at(d.area, d.address) else { continue };
            let Some(mut rest) = at.checked_sub(base + d.address) else { continue };
            for &(stride, count) in &d.tables {
                let k = rest.checked_div(stride).unwrap_or(0);
                if k as u64 >= count {
                    rest = usize::MAX;
                    break;
                }
                rest -= k * stride;
            }
            if rest != 0 {
                continue;
            }
            if found.is_some_and(|f| f != little) {
                return Err(format!("the items at byte {offset} of {} have their bytes in different orders", place.name));
            }
            found = Some(little);
        }
        found.ok_or_else(|| format!("no binary item of {size} bytes is declared at byte {offset} of {}", place.name))
    }
}

/// The first CALL of the programs, by a literal, of a call of the MQI which the mode "ibm-mq"
/// refuses, or with another number of arguments than its page gives: so that the run does not
/// start, rather than stop at the call after other calls changed the queues.
/// A call which `calls` of the description answers, or which finds a program or an entry point of
/// the run, is not one of the MQI, as at the CALL (`Machine::call`).
pub(crate) fn refused_call(programs: &[cobaltite_ir::Program], described: &[&str]) -> Option<(usize, cobaltite_ir::Position, String)> {
    use cobaltite_ir::programs::can_find;
    use cobaltite_runtime::programs::By;
    for (i, program) in programs.iter().enumerate() {
        for b in &program.blocks {
            let cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(name), arguments, letters, .. } = &b.end else { continue };
            let Ok(name) = std::str::from_utf8(name) else { continue };
            let Some(call) = mq::call(name) else { continue };
            let (name, dynamic) = (name.trim(), !program.calls_statically);
            let is_program = can_find(programs, i, By::Call, (name, cobaltite_ir::second_name(letters)), dynamic);
            if is_program || described.iter().any(|c| c.trim().eq_ignore_ascii_case(name)) {
                continue;
            }
            if let Some(text) = mq::refused_before(call, arguments.len()) {
                return Some((i, b.end_position.clone(), text));
            }
        }
    }
    None
}
