//! IBM MQ: CALL 'MQCONN' and the other calls of the MQI in a compiled program, with `[mq]` in the
//! description of the input, as `cobaltite run` makes them: both go through
//! `cobaltite_description::mq`, which tells what each call does with its arguments (the byte
//! order of each integer, the CCSID and the Encoding of a message, the versions of the
//! structures) and refuses what the pages of IBM MQ do not settle (communication.md, "IBM MQ: the
//! mode \"ibm-mq\"").

use cobaltite_description::mq;

use crate::args::{Args, OMITTED};
use crate::Ctx;

/// What the compiler needs to know of the calls, so that it refuses the same as the interpreter.
pub use cobaltite_description::mq::{call, refused_before};

/// Why a compiled program does not start with `[mq]` when its runtime was built without the
/// feature `mq`.
pub const NEEDS_FEATURE: &str = "not supported: the mode \"ibm-mq\" of [mq] needs the runtime of compiled programs, cobaltite-native, built with the feature mq \
(cargo build -p cobaltite-native --features mq), on Linux, with the C client of IBM MQ (communication.md, \"IBM MQ: the mode \\\"ibm-mq\\\"\")";

impl Ctx {
    /// Whether a CALL of this name, which no program and no entry point has, is one of the MQI which the run makes and which asks itself for its
    /// bytes ([`mq::asks_itself`]).
    pub(crate) fn asks_for_mq(&self, name: &str) -> bool {
        self.described.as_ref().is_some_and(|d| mq::asks_itself(name, &d.description))
    }

    /// With `[mq]` in the description: the first CALL of the MQI by a literal which is refused
    /// ends the run before it starts, as `cobaltite run` does before the first program starts.
    pub(crate) fn prepare_mq_refused(&mut self) {
        if self.described.as_ref().and_then(|d| d.description.mq.as_ref()).is_none() {
            return;
        }
        let calls: Vec<String> = self.described.as_ref().map(|d| d.description.calls.iter().map(|c| c.program.trim().to_string()).collect()).unwrap_or_default();
        let refused = self.meta.mq_refused.iter().find(|(_, name, _)| !calls.iter().any(|c| c.eq_ignore_ascii_case(name.trim()))).cloned();
        if let Some((position, _, text)) = refused {
            self.fail_at(Some(position), &text);
        }
    }

    /// With `[mq]` in the description: the C client is loaded, as `cobaltite run` does before
    /// the first program starts.
    pub(crate) fn prepare_mq_open(&mut self) {
        let Some(m) = self.described.as_ref().and_then(|d| d.description.mq.clone()) else { return };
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
    let name = crate::programs::name_in(ctx, name, len);
    ctx.asks_for_mq(&name)
}

/// A CALL of the MQI after [`cbl_is_mq_call`], in program `caller`: `count` arguments, each at
/// `ptrs` with `lens` bytes which the called program can reach (as `argument_range`), the item
/// itself `sizes` bytes long, of the kind `kinds` and the name `names` (in [`crate::Meta::texts`]);
/// those which are OMITTED have their bit [`OMITTED`] in `omitted` (the `i`th at bit `i`) and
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
    let arguments: Vec<crate::args::Argument> = (0..count as usize)
        .map(|i| crate::args::Argument {
            ptr: *ptrs.add(i),
            len: *lens.add(i),
            size: *sizes.add(i),
            kind: *kinds.add(i),
            name: *names.add(i),
            omitted: (i < 64 && omitted >> i & OMITTED != 0) || (*ptrs.add(i)).is_null(),
        })
        .collect();
    let called_with: Vec<usize> = (0..arg_count as usize).map(|i| *args.add(i) as usize).collect();
    let mut client = ctx.mq.take().expect("cbl_is_mq_call came before");
    let result = mq::execute(&name, &mut Args::new(ctx, caller as usize, &arguments, &called_with), &mut *client);
    ctx.mq = Some(client);
    if let Err(text) = result {
        ctx.fail(&text);
    }
}
