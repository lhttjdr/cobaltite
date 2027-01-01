//! The arguments of a CALL of a program which a description of the input tells: IBM MQ
//! (`mq`) and OpenTP1 (`opentp1`). They are the interpreter's `Args`: the items as the program
//! passes them, and where the storage of its items is.

use cobaltite_description::mq::{Arguments, WholeArguments};
use cobaltite_runtime::{is_little, Kind};

use crate::{bytes, bytes_mut, Ctx, DataArea};

/// The bit of an argument of [`crate::mq::cbl_mq_call`] and [`crate::opentp1::cbl_opentp1_call`]
/// in `omitted`: OMITTED, or no storage.
pub const OMITTED: u64 = 1;

/// One argument of such a CALL: what the called program can reach from the item on (`ptrs`,
/// `lens`), the item itself (`sizes`), its kind and the index of its name in [`crate::Meta::texts`].
pub struct Argument {
    pub(crate) ptr: *mut u8,
    pub(crate) len: u64,
    pub(crate) size: u64,
    pub(crate) kind: u32,
    pub(crate) name: u32,
    pub(crate) omitted: bool,
}

/// The arguments of a CALL of the MQI or of a program of OpenTP1, where they are in the memory,
/// as the interpreter's `Args`.
pub struct Args<'c, 'a> {
    ctx: &'c mut Ctx,
    caller: usize,
    arguments: &'a [Argument],
    called_with: &'a [usize],
}

impl<'c, 'a> Args<'c, 'a> {
    pub(crate) fn new(ctx: &'c mut Ctx, caller: usize, arguments: &'a [Argument], called_with: &'a [usize]) -> Self {
        Args { ctx, caller, arguments, called_with }
    }

    /// Where the MQLONG of an argument is, and whether its first byte is the last: an elementary
    /// item of 4 bytes of binary, as `PIC S9(9) BINARY` of the COBOL declarations of the calls.
    fn long_at(&self, i: usize) -> Result<(*mut u8, bool), String> {
        let a = &self.arguments[i];
        let name = self.name(i);
        match self.ctx.kind(a.kind) {
            Kind::Number(n) if a.size == 4 => match is_little(n) {
                Some(little) => Ok((a.ptr, little)),
                None => Err(format!("{name} is no binary item, as an MQLONG is PIC S9(9) BINARY")),
            },
            _ => Err(format!("{name} is no binary item of 4 bytes, as an MQLONG is PIC S9(9) BINARY")),
        }
    }

    /// Where `count` bytes from `offset` of an argument on are.
    fn part(&self, i: usize, offset: usize, count: usize) -> Result<*mut u8, String> {
        let a = &self.arguments[i];
        if offset + count > a.len as usize {
            return Err(format!("{} has {} bytes, not {}", self.name(i), a.len, offset + count));
        }
        // SAFETY: within what the called program can reach of the argument.
        Ok(unsafe { a.ptr.add(offset) })
    }

    /// These bytes, which are used as `name`.
    fn asked(&self, ptr: *const u8, count: usize, name: &str) -> Result<Vec<u8>, String> {
        let policy = &self.ctx.meta.programs[self.caller].unspecified;
        // SAFETY: within what the called program can reach of an argument, or an item of 4 bytes.
        unsafe { self.ctx.undefined.argument_bytes(ptr, count, name, policy) }
    }

    /// The program `up` programs around program `caller`.
    fn outer(&self, up: u32) -> usize {
        (0..up).fold(self.caller, |i, _| self.ctx.meta.programs[i].parent.expect("there are as many") as usize)
    }

    /// Where the storage of an item of program `caller` starts, as the interpreter's `area_at`
    /// finds it; none for storage which compiled programs do not have (records where a pointer
    /// says, and the storage of an SQLDA).
    fn base(&self, area: DataArea, address: usize) -> Option<usize> {
        // What each call has of its own is where its last call which has not come back has it.
        let memory = |id: usize| {
            let is_local = self.ctx.meta.programs[id].local.iter().any(|&(start, end)| (start..end).contains(&(address as u64)));
            match self.ctx.activations[id].last().filter(|_| is_local) {
                Some(a) => (a.as_ptr() as usize).wrapping_sub(self.ctx.meta.programs[id].own_span().start),
                None => self.ctx.memories[id] as usize,
            }
        };
        match area {
            DataArea::Own => Some(memory(self.caller)),
            DataArea::Outer(up) => Some(memory(self.outer(up))),
            DataArea::External(g) => Some(self.ctx.externals[g as usize] as usize),
            DataArea::Parameter(n) => self.called_with.get(n as usize).copied().filter(|&p| p != 0),
            DataArea::OuterParameter(up, n) => self.ctx.argument_of(self.outer(up), n as usize).filter(|&p| p != 0),
            DataArea::Other => None,
        }
    }
}

impl WholeArguments for Args<'_, '_> {
    fn bytes(&self, i: usize) -> Result<Vec<u8>, String> {
        let a = &self.arguments[i];
        // SAFETY: what the called program can reach of the argument.
        Ok(unsafe { bytes(a.ptr, a.len) }.to_vec())
    }
}

impl Arguments for Args<'_, '_> {
    fn count(&self) -> usize {
        self.arguments.len()
    }

    fn is_omitted(&self, i: usize) -> bool {
        self.arguments[i].omitted
    }

    fn is_long(&self, i: usize) -> Result<(), String> {
        self.long_at(i).map(|_| ())
    }

    fn long(&self, i: usize) -> Result<i32, String> {
        let (ptr, is_little) = self.long_at(i)?;
        let bytes: [u8; 4] = self.asked(ptr, 4, &self.name(i))?.try_into().expect("4 bytes");
        Ok(if is_little { i32::from_le_bytes(bytes) } else { i32::from_be_bytes(bytes) })
    }

    fn set_long(&mut self, i: usize, value: i32) -> Result<(), String> {
        let (ptr, is_little) = self.long_at(i)?;
        self.ctx.undefined.defines(ptr, 4);
        // SAFETY: an item of 4 bytes.
        unsafe { bytes_mut(ptr, 4) }.copy_from_slice(&if is_little { value.to_le_bytes() } else { value.to_be_bytes() });
        Ok(())
    }

    /// Only where the code follows it ([`crate::Meta::follows_not_known`]), as the interpreter: else the item has what it had.
    fn set_not_known(&mut self, i: usize, why: &str) -> Result<(), String> {
        let (ptr, _) = self.long_at(i)?;
        if self.ctx.meta.follows_not_known {
            self.ctx.undefined.defines(ptr, 4);
            self.ctx.undefined.not_known(ptr as usize..ptr as usize + 4, why);
        }
        Ok(())
    }

    fn size(&self, i: usize) -> Result<usize, String> {
        Ok(self.arguments[i].len as usize)
    }

    fn bytes_at(&self, i: usize, from: usize, count: usize, name: &str) -> Result<Vec<u8>, String> {
        let ptr = self.part(i, from, count)?;
        self.asked(ptr, count, name)
    }

    fn known_at(&self, i: usize, from: usize, count: usize) -> Result<Option<Vec<u8>>, String> {
        let ptr = self.part(i, from, count)?;
        // SAFETY: within what the called program can reach of the argument.
        Ok(self.ctx.undefined.has_nothing(ptr, count).then(|| unsafe { bytes(ptr, count as u64) }.to_vec()))
    }

    fn set_bytes(&mut self, i: usize, offset: usize, data: &[u8]) -> Result<(), String> {
        let ptr = self.part(i, offset, data.len())?;
        self.ctx.undefined.defines(ptr, data.len() as u64);
        // SAFETY: within what the called program can reach of the argument.
        unsafe { bytes_mut(ptr, data.len() as u64) }.copy_from_slice(data);
        Ok(())
    }

    fn name(&self, i: usize) -> String {
        self.ctx.text(self.arguments[i].name).to_string()
    }

    /// From the items of the calling program: those of `size` bytes of binary which start at that
    /// byte, also as an occurrence of a table, as the interpreter's `is_little`.
    fn is_little(&self, i: usize, offset: usize, size: usize) -> Result<bool, String> {
        let a = &self.arguments[i];
        if let (0, Kind::Number(n)) = (offset, self.ctx.kind(a.kind)) {
            if let Some(little) = is_little(n).filter(|_| a.size as usize == size) {
                return Ok(little);
            }
        }
        let at = a.ptr as usize + offset;
        let mut found = None;
        // An item which could be there, but whose storage compiled programs do not have.
        let mut elsewhere = None;
        for d in &self.ctx.meta.programs[self.caller].data {
            let Kind::Number(n) = self.ctx.kind(d.kind) else { continue };
            let Some(little) = is_little(n).filter(|_| !d.is_group && d.size == size) else { continue };
            let Some(base) = self.base(d.area, d.address) else {
                elsewhere = elsewhere.or(Some(&d.name));
                continue;
            };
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
                return Err(format!("the items at byte {offset} of {} have their bytes in different orders", self.name(i)));
            }
            found = Some(little);
        }
        match (found, elsewhere) {
            (Some(little), _) => Ok(little),
            // The interpreter can find it there; a compiled program refuses rather than say that none is declared.
            (None, Some(other)) => Err(format!(
                "not supported when compiling: the binary item at byte {offset} of {} can be {other}, whose storage (where a pointer says, or of an SQLDA) compiled programs do not have",
                self.name(i)
            )),
            (None, None) => Err(format!("no binary item of {size} bytes is declared at byte {offset} of {}", self.name(i))),
        }
    }
}
