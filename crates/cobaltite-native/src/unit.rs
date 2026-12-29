//! [MF] A compiled test suite of the Micro Focus Unit Testing Framework, run by `cobaltite test
//! --compiled`. With `-process:separate`, the default, the runner has "multiple separate processes
//! (one for the test runner and one for each test case within the run)", and "the parent test
//! runner process can log errors and continue with the test run in the event of a test case
//! failure" (GUID-E3D17BF8 of Visual COBOL 9.0 and 11.0): each test case is one run of the
//! program, which `COBALTITE_UNIT_TEST` tells. As `run_entries` of the interpreter, it calls the
//! program, and then the entry points of the test case, one after the other, and tells in the file
//! of `COBALTITE_UNIT_RESULTS` what came of each and what the unit test routines (GUID-D6AC86CD)
//! said: a line `back <code>` or `stopped <code>` for each call, `said <call> <hex>` for each
//! message, `failed <0 or 1> <hex>` for what went wrong (1 for what Cobaltite does not do), as `cobaltite run` would tell it, and `done` at the
//! end.

use std::io::Write;

use cobaltite_runtime::library::{text_up_to, End};
use cobaltite_runtime::statements;
use cobaltite_runtime::unit_test::{routine, ROUTINES};
use cobaltite_runtime::Kind;

use crate::{bytes, Ctx};

/// The test case which the run is for.
pub(crate) struct UnitTest {
    /// The entry points to call after the program, in this order.
    entries: Vec<String>,
    /// Where to tell what came of the calls.
    results: std::fs::File,
    /// The number of calls which came back.
    calls: usize,
    /// Whether all calls came back, so that the run ends as after the last program.
    finished: bool,
}

impl UnitTest {
    /// The test case of the environment, if the run is for one.
    pub(crate) fn from_environment() -> Option<Result<UnitTest, String>> {
        let entries = std::env::var("COBALTITE_UNIT_TEST").ok()?;
        let Ok(file) = std::env::var("COBALTITE_UNIT_RESULTS") else {
            return Some(Err("COBALTITE_UNIT_TEST without COBALTITE_UNIT_RESULTS".into()));
        };
        let entries = entries.split(',').filter(|e| !e.is_empty()).map(String::from).collect();
        Some(match std::fs::File::create(&file) {
            Ok(results) => Ok(UnitTest { entries, results, calls: 0, finished: false }),
            Err(e) => Err(format!("{file}: {e}")),
        })
    }

    fn tell(&mut self, line: &str) -> Result<(), String> {
        writeln!(self.results, "{line}").and_then(|_| self.results.flush()).map_err(|e| e.to_string())
    }
}

impl Ctx {
    /// Tells a line to the runner, if the run is for a test case.
    fn tell_runner(&mut self, line: &str) {
        let Some(unit) = &mut self.unit else { return };
        if let Err(e) = unit.tell(line) {
            self.fail(&e);
        }
    }

    /// The RETURN-CODE of the first program, as `cbl_stop` reads it.
    unsafe fn return_code(&mut self, kind: u32, ptr: *const u8, len: u64) -> i32 {
        let bytes = bytes(ptr, len);
        match self.kind(kind) {
            Kind::Number(n) => match n.get(bytes) {
                Ok(code) => code.value as i32,
                Err(_) => {
                    let text = statements::not_a_number("RETURN-CODE", bytes);
                    self.fail(&text)
                }
            },
            _ => unreachable!("RETURN-CODE is a number"),
        }
    }

    /// STOP RUN in a test case: the runner is told, and the run ends.
    pub(crate) unsafe fn stopped_for_runner(&mut self, kind: u32, ptr: *const u8, len: u64) {
        if self.unit.as_ref().is_some_and(|u| !u.finished) {
            let code = self.return_code(kind, ptr, len);
            self.tell_runner(&format!("stopped {code}"));
        }
    }

    /// The run of the test case ends as it should, after all calls came back.
    pub(crate) fn done_for_runner(&mut self) {
        if self.unit.as_ref().is_some_and(|u| u.finished) {
            self.tell_runner("done");
        }
    }

    /// What went wrong in a test case, which the runner tells, as the interpreter's runner tells a
    /// failure, with whether it is something which Cobaltite does not do: whether the run is for one.
    pub(crate) fn failed_for_runner(&mut self, text: &str, refused: bool) -> bool {
        let Some(unit) = &mut self.unit else { return false };
        // Should the file not take it, the runner says that the run told nothing.
        let _ = unit.tell(&format!("failed {} {}", refused as u8, hex(text.as_bytes())));
        true
    }

    /// A message of a unit test routine, in the call which has not come back yet.
    fn said(&mut self, message: &[u8]) {
        let call = self.unit.as_ref().map_or(0, |u| u.calls);
        self.tell_runner(&format!("said {call} {}", hex(message)));
    }
}

/// Bytes as two hexadecimal digits each.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Runs the test case of the environment, if the run is for one, and ends the run; otherwise does
/// nothing. `enter` calls the first program with -1 and its entry points by their number.
#[no_mangle]
pub unsafe extern "C" fn cbl_unit_test(ctx: *mut Ctx, enter: unsafe extern "C" fn(*mut Ctx, i32), kind: u32, ptr: *const u8, len: u64) {

    let ctx_ref = &mut *ctx;
    let Some(unit) = &ctx_ref.unit else { return };
    let entries = unit.entries.clone();
    for name in [None].into_iter().chain(entries.iter().map(Some)) {
        let k = match name {
            None => -1,
            Some(name) => match ctx_ref.meta.programs[0].entries.iter().position(|e| e == name) {
                Some(k) => k as i32,
                None => {
                    let text = format!("{} has no entry point {name}", ctx_ref.meta.programs[0].name);
                    ctx_ref.fail(&text)
                }
            },
        };
        enter(ctx, k);
        let ctx_ref = &mut *ctx;
        // The program ran as the main program, which `cbl_enter` does not note; its entry points
        // can be called after it, as in the interpreter (HRPGRHPROG03).
        ctx_ref.called[0] = true;
        let code = ctx_ref.return_code(kind, ptr, len);
        ctx_ref.tell_runner(&format!("back {code}"));
        if let Some(u) = &mut ctx_ref.unit {
            u.calls += 1;
        }
    }
    if let Some(u) = &mut (*ctx).unit {
        u.finished = true;
    }
    // The run ends as at the end of the program.
    crate::cbl_stop(ctx, kind, ptr, len)
}

/// Which of [`ROUTINES`] the name of a CALL in an item is, or -1 for none.
#[no_mangle]
pub unsafe extern "C" fn cbl_unit_is(ctx: &mut Ctx, name: *const u8, len: u64) -> i32 {
    let name = crate::programs::name_in(ctx, name, len);
    routine(&name).and_then(|r| ROUTINES.iter().position(|o| o.name == r.name)).map_or(-1, |i| i as i32)
}

/// CALL of routine `which` of [`ROUTINES`], which only a test case which the runner runs can
/// call, as in the interpreter.
#[no_mangle]
pub extern "C" fn cbl_unit_routine(ctx: &mut Ctx, which: u32) {
    if ctx.unit.is_none() {
        let text = ROUTINES[which as usize].outside();
        ctx.fail(&text);
    }
}

/// The message of MFU_ASSERT_FAIL or MFUFMSG (GUID-4F11D926, GUID-7412461D), which is routine
/// `which`: its length is in the item of `kind` at `length`, which is BY VALUE. `what` names the
/// item of the message.
#[no_mangle]
pub unsafe extern "C" fn cbl_unit_fail(ctx: *mut Ctx, which: u32, message: *const u8, message_len: u64, what: *const u8, what_len: u64, kind: u32, length: *const u8, length_len: u64) {
    let ctx = &mut *ctx;
    let routine = &ROUTINES[which as usize];
    let given = match ctx.kind(kind) {
        Kind::Number(n) => n.get(bytes(length, length_len)).map(|v| v.to_integer()),
        _ => Ok(None),
    };
    let given = match given {
        // UDI016 of COMP"UNPACKED", and 16 bytes without a sign, as `cobaltite run` says it.
        Err(fault @ (cobaltite_runtime::Fault::Unpacked(_) | cobaltite_runtime::Fault::HighestBit)) => ctx.fault(fault),
        given => given.ok().flatten(),
    };
    let Some(given) = given.and_then(|n| usize::try_from(n).ok()) else {
        ctx.fail(&routine.not_a_length())
    };
    if given > message_len as usize {
        let what = String::from_utf8_lossy(bytes(what, what_len)).into_owned();
        ctx.fail(&routine.too_long(given, message_len as usize, &what));
    }
    let what = String::from_utf8_lossy(bytes(what, what_len)).into_owned();
    match ctx.undefined.argument_bytes(message, given, &what, ctx.policy()) {
        Ok(message) => ctx.said(&message),
        Err(text) => ctx.fail(&text),
    }
}

/// The message of MFU_ASSERT_FAIL_Z or MFUFMSGZ (GUID-E42A30E9, GUID-655B7E7E), which is routine
/// `which`, and ends with a null.
#[no_mangle]
pub unsafe extern "C" fn cbl_unit_fail_z(ctx: *mut Ctx, which: u32, message: *const u8, message_len: u64, what: *const u8, what_len: u64) {
    let ctx = &mut *ctx;
    let what = String::from_utf8_lossy(bytes(what, what_len)).into_owned();
    // SAFETY: only what is within the item is read.
    let read = |from: usize, count: usize| unsafe { ctx.undefined.argument_bytes(message.add(from), count, &what, ctx.policy()) };
    let known = |from: usize, most: usize| unsafe { ctx.undefined.known_argument_bytes(message.add(from), most) };
    match text_up_to(End::Null, message_len as usize, &read, &known, &|b| vec![true; b.len()]) {
        Ok(mut text) => match text.pop() {
            Some(0) => ctx.said(&text),
            _ => ctx.fail(&ROUTINES[which as usize].no_null(&what)),
        },
        Err(text) => ctx.fail(&text),
    }
}
