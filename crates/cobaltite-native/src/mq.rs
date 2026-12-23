//! IBM MQ: CALL 'MQCONN' and the other calls of the MQI in a compiled program, with `[mq]` in the
//! description of the input, as `cobaltite run` makes them: both go through
//! `cobaltite_description::mq`, which tells what each call does with its arguments (the byte
//! order of each integer, the CCSID and the Encoding of a message, the versions of the
//! structures) and refuses what the pages of IBM MQ do not settle (communication.md, "IBM MQ: the
//! mode \"ibm-mq\"").

use cobaltite_description::mq::{self, Arguments};
use cobaltite_runtime::{is_little, Kind};

use crate::{bytes, bytes_mut, Ctx, DataArea};

/// What the compiler needs to know of the calls, so that it refuses the same as the interpreter.
pub use cobaltite_description::mq::{call, refused_before};

/// Why a compiled program does not start with `[mq]` when its runtime was built without the
/// feature `mq`.
pub const NEEDS_FEATURE: &str = "not supported: the mode \"ibm-mq\" of [mq] needs the runtime of compiled programs, cobaltite-native, built with the feature mq \
(cargo build -p cobaltite-native --features mq), on Linux, with the C client of IBM MQ (communication.md, \"IBM MQ: the mode \\\"ibm-mq\\\"\")";

/// The bit of an argument of [`cbl_mq_call`] in `omitted`: OMITTED, or no storage.
pub const MQ_OMITTED: u64 = 1;

impl Ctx {
    /// With `[mq]` in the description: the first CALL of the MQI by a literal which is refused
    /// ends the run before it starts, and the C client is loaded, as `cobaltite run` does before
    /// the first program starts.
    pub(crate) fn prepare_mq(&mut self) {
        let Some(m) = self.described.as_ref().and_then(|d| d.description.mq.clone()) else { return };
        let calls: Vec<String> = self.described.as_ref().map(|d| d.description.calls.iter().map(|c| c.program.trim().to_string()).collect()).unwrap_or_default();
        let refused = self.meta.mq_refused.iter().find(|(_, name, _)| !calls.iter().any(|c| c.eq_ignore_ascii_case(name.trim()))).cloned();
        if let Some((position, _, text)) = refused {
            self.position = position;
            self.fail(&text);
        }
        match mq::open_client(&m) {
            Ok(client) => self.mq = Some(client),
            // What is missing is the runtime of compiled programs built with the feature, not cobaltite.
            Err(_) if !cfg!(all(feature = "mq", target_os = "linux")) => self.not_given(NEEDS_FEATURE),
            Err(text) => self.not_given(&text),
        }
    }
}

/// Whether a CALL of a program which is not there, whose name is at `name`, is one of the MQI
/// which the run makes: the description has `[mq]`, and its `calls` do not answer the name, as
/// the interpreter's `call_mq`.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_is_mq_call(ctx: *mut Ctx, name: *const u8, len: u64) -> bool {
    let ctx = &mut *ctx;
    if ctx.mq.is_none() {
        return false;
    }
    let name = crate::programs::name_in(ctx, name, len);
    if mq::call(&name).is_none() {
        return false;
    }
    !ctx.described.as_ref().is_some_and(|d| d.description.calls.iter().any(|c| c.program.trim().eq_ignore_ascii_case(name.trim())))
}

/// A CALL of the MQI after [`cbl_is_mq_call`], in program `caller`: `count` arguments, each at
/// `ptrs` with `lens` bytes which the called program can reach (as `argument_range`), the item
/// itself `sizes` bytes long, of the kind `kinds` and the name `names` (in [`crate::Meta::texts`]);
/// those which are OMITTED have their bit [`MQ_OMITTED`] in `omitted` (the `i`th at bit `i`) and
/// a null address. `args` and `arg_count` are what program `caller` was called with, for the items
/// of its LINKAGE SECTION. The program goes on after the call.
///
/// # Safety
///
/// The arrays have `count` places each, and `args` has `arg_count`, as the program gives them.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_mq_call(
    ctx: *mut Ctx,
    caller: u32,
    name: *const u8,
    len: u64,
    ptrs: *const *mut u8,
    lens: *const u64,
    sizes: *const u64,
    kinds: *const u32,
    names: *const u32,
    count: u64,
    omitted: u64,
    args: *const *mut u8,
    arg_count: u64,
) {
    let ctx = &mut *ctx;
    let name = crate::programs::name_in(ctx, name, len);
    let arguments: Vec<Argument> = (0..count as usize)
        .map(|i| Argument {
            ptr: *ptrs.add(i),
            len: *lens.add(i),
            size: *sizes.add(i),
            kind: *kinds.add(i),
            name: *names.add(i),
            omitted: (i < 64 && omitted >> i & MQ_OMITTED != 0) || (*ptrs.add(i)).is_null(),
        })
        .collect();
    let called_with: Vec<usize> = (0..arg_count as usize).map(|i| *args.add(i) as usize).collect();
    let mut client = ctx.mq.take().expect("cbl_is_mq_call came before");
    let result = mq::execute(&name, &mut Args { ctx, caller: caller as usize, arguments: &arguments, called_with: &called_with }, &mut *client);
    ctx.mq = Some(client);
    if let Err(text) = result {
        ctx.fail(&text);
    }
}

struct Argument {
    ptr: *mut u8,
    len: u64,
    size: u64,
    kind: u32,
    name: u32,
    omitted: bool,
}

/// The arguments of a CALL of the MQI, where they are in the memory, as the interpreter's `Args`.
struct Args<'c, 'a> {
    ctx: &'c mut Ctx,
    caller: usize,
    arguments: &'a [Argument],
    called_with: &'a [usize],
}

impl Args<'_, '_> {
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
                Some(a) => a.as_ptr() as usize,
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

impl Arguments for Args<'_, '_> {
    fn count(&self) -> usize {
        self.arguments.len()
    }

    fn is_omitted(&self, i: usize) -> bool {
        self.arguments[i].omitted
    }

    fn long(&self, i: usize) -> Result<i32, String> {
        let (ptr, is_little) = self.long_at(i)?;
        // SAFETY: an item of 4 bytes.
        let bytes: [u8; 4] = unsafe { bytes(ptr, 4) }.try_into().expect("4 bytes");
        Ok(if is_little { i32::from_le_bytes(bytes) } else { i32::from_be_bytes(bytes) })
    }

    fn set_long(&mut self, i: usize, value: i32) -> Result<(), String> {
        let (ptr, is_little) = self.long_at(i)?;
        // SAFETY: an item of 4 bytes.
        unsafe { bytes_mut(ptr, 4) }.copy_from_slice(&if is_little { value.to_le_bytes() } else { value.to_be_bytes() });
        Ok(())
    }

    fn bytes(&self, i: usize) -> Result<Vec<u8>, String> {
        let a = &self.arguments[i];
        // SAFETY: what the called program can reach of the argument.
        Ok(unsafe { bytes(a.ptr, a.len) }.to_vec())
    }

    fn set_bytes(&mut self, i: usize, offset: usize, data: &[u8]) -> Result<(), String> {
        let a = &self.arguments[i];
        if offset + data.len() > a.len as usize {
            return Err(format!("{} has {} bytes, not {}", self.name(i), a.len, offset + data.len()));
        }
        // SAFETY: within what the called program can reach of the argument.
        unsafe { bytes_mut(a.ptr.add(offset), data.len() as u64) }.copy_from_slice(data);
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
