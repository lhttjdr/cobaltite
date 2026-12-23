//! IBM MQ: CALL 'MQCONN' and the other calls of the MQI, in the mode "ibm-mq" of `[mq]` in the
//! description of the input, with `cobaltite_description::mq`, which tells what each call does
//! with its arguments and refuses what the pages of IBM MQ do not settle.

use std::ops::Range;

use cobaltite_ir::{Argument, Passing};
use cobaltite_runtime::{is_little, Kind};

use crate::description::mq::{self, Arguments};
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

    /// Makes a call of the MQI, if the description has `[mq]` and does not tell what the program
    /// does itself (`calls`). Gives whether it was one.
    pub(crate) fn call_mq(&mut self, name: &str, arguments: &[Argument]) -> Result1<bool> {
        if self.mq.is_none() || mq::call(name).is_none() {
            return Ok(false);
        }
        if self.described.as_ref().is_some_and(|d| d.description.calls.iter().any(|c| c.program.eq_ignore_ascii_case(name.trim()))) {
            return Ok(false);
        }
        self.eib_outside(name, false, arguments)?;
        let mut client = self.mq.take().expect("it is there");
        let result = mq::execute(name, &mut Args { m: self, arguments }, &mut *client);
        self.mq = Some(client);
        result.map_err(Problem::Text)?;
        Ok(true)
    }
}

/// The arguments of a CALL of the MQI, where they are in the memory.
struct Args<'m, 'a, 'b> {
    m: &'m mut Machine<'a>,
    arguments: &'b [Argument],
}

impl Args<'_, '_, '_> {
    fn range(&self, i: usize) -> Result<Range<usize>, String> {
        self.m.argument_range(&self.arguments[i]).map_err(text)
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

impl Arguments for Args<'_, '_, '_> {
    fn count(&self) -> usize {
        self.arguments.len()
    }

    fn is_omitted(&self, i: usize) -> bool {
        let a = &self.arguments[i];
        matches!(a.passing, Passing::Omitted) || self.m.is_missing(a)
    }

    fn long(&self, i: usize) -> Result<i32, String> {
        let (range, is_little) = self.long_at(i)?;
        let bytes: [u8; 4] = self.m.memory[range].try_into().expect("4 bytes");
        Ok(if is_little { i32::from_le_bytes(bytes) } else { i32::from_be_bytes(bytes) })
    }

    fn set_long(&mut self, i: usize, value: i32) -> Result<(), String> {
        let (range, is_little) = self.long_at(i)?;
        self.m.memory[range].copy_from_slice(&if is_little { value.to_le_bytes() } else { value.to_be_bytes() });
        Ok(())
    }

    fn bytes(&self, i: usize) -> Result<Vec<u8>, String> {
        let range = self.range(i)?;
        Ok(self.m.memory[range].to_vec())
    }

    fn set_bytes(&mut self, i: usize, offset: usize, bytes: &[u8]) -> Result<(), String> {
        let range = self.range(i)?;
        let start = range.start + offset;
        if start + bytes.len() > range.end {
            return Err(format!("{} has {} bytes, not {}", self.name(i), range.len(), offset + bytes.len()));
        }
        self.m.memory[start..start + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    fn name(&self, i: usize) -> String {
        self.arguments[i].place.name.clone()
    }
}

/// The first CALL of the programs, by a literal, of a call of the MQI which the mode "ibm-mq"
/// refuses, or with another number of arguments than its page gives: so that the run does not
/// start, rather than stop at the call after other calls changed the queues.
pub(crate) fn refused_call(programs: &[cobaltite_ir::Program]) -> Option<(usize, cobaltite_ir::Position, String)> {
    for (i, program) in programs.iter().enumerate() {
        for b in &program.blocks {
            let cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(name), arguments, .. } = &b.end else { continue };
            let Some(call) = std::str::from_utf8(name).ok().and_then(mq::call) else { continue };
            let text = match call.refused {
                Some(why) => format!("not supported: CALL '{}' in the mode \"ibm-mq\" ({}): {why}", call.name, call.page),
                None if arguments.len() != call.parameters => {
                    format!("CALL '{}' has {} arguments, but {} gives it {} parameters", call.name, arguments.len(), call.page, call.parameters)
                }
                None => continue,
            };
            return Some((i, b.end_position.clone(), text));
        }
    }
    None
}
