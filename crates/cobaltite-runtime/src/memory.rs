//! [MF] CBL_ALLOC_MEM and CBL_FREE_MEM (HRCLRHCALL1B, HRCLRHCALL27; design/mf-library-memory.md): what their numbers ask for, and the
//! points which no page tells. The interpreter and compiled programs give the storage. `CobolLibrary.java` has the same rules.

use std::ops::Range;

use cobaltite_rules::libraries::Executed;
use cobaltite_rules::unspecified::{registry, Policy};

use crate::library::place;
use crate::pointer::{no_storage, Addresses};

/// "Unable to allocate memory" and "Contradictory flags specification" (prcblr of Server Express 2.0).
pub const NO_MEMORY: u16 = 157;
pub const CONTRADICTORY: u16 = 181;

/// "around 64000 bytes" (rhcall1b of Server Express 5.1), all shared memory together (HRCLRHCALL1C).
pub const MOST_SHARED: i128 = 64000;

/// What a refusal says after the name of the routine; Java has the same texts.
pub const NO_SIZE: &str = "with a size of 0, and no page tells what it gives";
pub const RESERVED: &str = "with a reserved bit in flags, which \"must be set to zero\"; bit 1 is for fixed memory of DOS in older pages";
pub const TOO_MUCH_SHARED: &str = "for more than 64000 bytes of shared memory, all together";
pub const CONTENTS: &str = "whose memory \"is not initialized to any value\"";
pub const POINTER: &str = "with a status which is not 0, and no page tells what mem-pointer has then";
pub const OF_NULL: &str = "with a pointer which is NULL";
pub const NOT_OF_ROUTINE: &str = "with a pointer which does not have the address of memory from CBL_ALLOC_MEM, or of memory which is freed";

/// A number which is passed BY VALUE, and its bytes.
#[derive(Clone, Copy, Debug)]
pub struct Value {
    pub number: i128,
    pub bytes: usize,
}

impl Value {
    /// A parameter without a sign: a negative number is a large one (HRLHLHPDF804).
    fn unsigned(self) -> i128 {
        self.number & ((1i128 << (8 * self.bytes.min(8))) - 1)
    }
}

/// What a CALL of CBL_ALLOC_MEM asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Nothing: this status.
    Status(u16),
    /// So many bytes. `is_of_run`: a CANCEL of the program which calls does not free them.
    Memory { size: i128, is_shared: bool, is_of_run: bool },
}

/// `shared`: the bytes of the shared memory which is there.
pub fn asked(e: &Executed, size: Value, flags: Value, shared: usize, policy: &Policy) -> Result<Asked, String> {
    let decide = |code: &str, what: &str| registry().decide(code, policy).noted().map(|_| ()).map_err(|r| r.with(&place(e, what)));
    let (size, flags) = (size.unsigned(), flags.unsigned());
    // "Bit 1 and bit 2 or bit 3 are mutually exclusive".
    if flags & 0b10 != 0 && flags & 0b1100 != 0 {
        return Ok(Asked::Status(CONTRADICTORY));
    }
    if flags & !0b1101 != 0 {
        decide("UCA070", RESERVED)?;
    }
    if size == 0 {
        decide("UCA069", NO_SIZE)?;
    }
    let is_shared = flags & 1 != 0;
    if is_shared && size + shared as i128 > MOST_SHARED {
        decide("UCA071", TOO_MUCH_SHARED)?;
    }
    // Only "standard memory" is freed at a CANCEL; bit 3 changes nothing with one thread.
    Ok(Asked::Memory { size: size.max(1), is_shared, is_of_run: flags & 0b101 != 0 })
}

/// Why the bytes of the memory are not known, or those of a pointer after a status which is not 0; `None` where a level accepts
/// what they have. If the run does not follow such bytes (`cobaltite_ir::library::can_allocate`) the CALL is refused.
pub fn not_known(e: &Executed, is_pointer: bool, follows: bool, policy: &Policy) -> Result<Option<String>, String> {
    let (decision, what) = if is_pointer { (registry().decide("UCA073", policy), POINTER) } else { (registry().decide("UCA072", policy), CONTENTS) };
    match decision.noted() {
        Ok(_) => Ok(None),
        Err(r) if follows => Ok(Some(r.with(&source(e, is_pointer)))),
        Err(r) => Err(r.with(&place(e, what))),
    }
}

/// What the bytes come from, for the refusal of their use.
pub fn source(e: &Executed, is_pointer: bool) -> String {
    let from = if is_pointer { "a CALL of CBL_ALLOC_MEM whose status is not 0" } else { "memory of CBL_ALLOC_MEM which nothing was put into" };
    format!("{from} ({})", e.routine.page)
}

/// Whether CBL_FREE_MEM of this address frees something: with NULL it does not. `status`: where the item after RETURNING is, and its
/// name. One in the memory which is freed could not get the status, so the run ends before that.
pub fn frees<P: PartialEq>(e: &Executed, address: u64, addresses: &Addresses<P>, status: Option<(Range<usize>, &str)>, policy: &Policy) -> Result<bool, String> {
    let decide = |code: &str, what: &str| registry().decide(code, policy).noted().map(|_| ()).map_err(|r| r.with(&place(e, what)));
    if address == 0 {
        return decide("UCA075", OF_NULL).map(|()| false);
    }
    if !addresses.is_of_routine(address)? {
        decide("UCA076", NOT_OF_ROUTINE)?;
        return Ok(false);
    }
    let block = addresses.storage_at(address, "mem-pointer")?;
    match status.filter(|(at, _)| at.start < block.end && block.start < at.end) {
        Some((_, name)) => Err(no_storage(name)),
        None => Ok(true),
    }
}

/// The refusal of a use of memory whose INITIAL program `program` has ended, or `None` where a level accepts that it is there.
pub fn after_initial(program: &str, policy: &Policy) -> Option<String> {
    let refusal = registry().decide("UCA077", policy).noted().err()?;
    Some(refusal.with(&of_initial(program)))
}

pub fn of_initial(program: &str) -> String {
    format!("not supported: memory of CBL_ALLOC_MEM is used after its program {program}, which is INITIAL, has ended (HRCLRHCALL1B)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::libraries::{executed, Library};
    use cobaltite_rules::unspecified::Level;

    fn ask(size: i128, flags: i128, shared: usize, policy: &Policy) -> Result<Asked, String> {
        let e = executed(Some(Library::MicroFocus), "CBL_ALLOC_MEM").unwrap();
        asked(e, Value { number: size, bytes: 4 }, Value { number: flags, bytes: 4 }, shared, policy)
    }

    /// HRCLRHCALL1B: the flags of MLM-035, 036, 038 to 041; HRCLRHCALL1C: MLM-101.
    #[test]
    fn flags() {
        let strict = Policy::default();
        let memory = |is_shared, is_of_run| Ok(Asked::Memory { size: 64, is_shared, is_of_run });
        for (flags, expected) in [(0, memory(false, false)), (8, memory(false, false)), (4, memory(false, true)), (12, memory(false, true)), (1, memory(true, true)), (5, memory(true, true))] {
            assert_eq!(ask(64, flags, 0, &strict), expected, "{flags}");
        }
        for flags in [6, 7, 10, 14, -1] {
            assert_eq!(ask(0, flags, 0, &strict), Ok(Asked::Status(181)), "{flags}");
        }
        let loose = Policy::all(Level::Unguaranteed);
        for (size, flags, shared, code) in [(64, 2, 0, "UCA070"), (64, 16, 0, "UCA070"), (0, 0, 0, "UCA069"), (64001, 1, 0, "UCA071"), (30000, 1, 40000, "UCA071")] {
            assert!(ask(size, flags, shared, &strict).is_err_and(|text| text.contains(code)), "{code}");
            assert!(ask(size, flags, shared, &loose).is_ok(), "{code}");
        }
        assert_eq!(ask(0, 0, 0, &loose), Ok(Asked::Memory { size: 1, is_shared: false, is_of_run: false }));
        assert!(ask(64000, 1, 0, &strict).is_ok());
    }

    /// HRLHLHPDF804, MLM-030: the size has no sign.
    #[test]
    fn negative_size() {
        assert_eq!(ask(-1, 0, 0, &Policy::default()), Ok(Asked::Memory { size: 4294967295, is_shared: false, is_of_run: false }));
    }
}
