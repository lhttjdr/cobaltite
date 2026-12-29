//! The command line and the environment, as `cobaltite_runtime::outside` has them: what the
//! interpreter's `outside` does.

use cobaltite_rules::Surroundings;
use cobaltite_runtime::statements::{self, NotAccepted};
use cobaltite_runtime::{move_to, Decimal, Source};

use crate::{bytes_mut, integer, Ctx, Outcome};

/// What [`cbl_outside`] does, as the variants of `Outside` of the IR. Those with an operand have
/// it from [`cbl_outside_operand`] before.
pub const COUNT_ARGUMENTS: u32 = 0;
pub const NEXT_ARGUMENT: u32 = 1;
pub const LINE: u32 = 2;
pub const VALUE: u32 = 3;
/// The name, then the item.
pub const VARIABLE: u32 = 4;
pub const SET_LINE: u32 = 5;
pub const NAME: u32 = 6;
pub const SET_VALUE: u32 = 7;
/// The name, then the value.
pub const SET_VARIABLE: u32 = 8;

impl Ctx {
    pub(crate) fn put_outside(&mut self, kind: u32, ptr: *mut u8, len: u64, name: u32, text: &[u8]) {
        let kind = self.kind(kind).clone();
        self.undefined.knows(ptr, len);
        // SAFETY: the program gives the item with its length.
        let target = unsafe { bytes_mut(ptr, len) };
        match statements::put_converted(&kind, target, text, self.text(name)) {
            Ok(()) => {}
            Err(NotAccepted::Fault(fault)) => self.fault(fault),
            Err(NotAccepted::Text(text)) => self.fail(&text),
        }
    }

    fn set_variable(&mut self, program: u32, name: &[u8], value: Vec<u8>) -> bool {
        let surroundings = self.rules(program).surroundings;
        let shown = self.shown_os_name(name);
        if let Err(text) = self.changed.set_variable_of(name, &shown, value, surroundings) {
            self.fail(&text);
        }
        true
    }

    fn arguments_outside(&mut self, is_there: bool) {
        self.outcome = if is_there { Outcome::Succeeded } else { Outcome::Failed };
    }
}

/// The characters of an operand for the next [`cbl_outside`].
#[no_mangle]
pub unsafe extern "C" fn cbl_outside_operand(ctx: *mut Ctx, tag: u32, id: u32, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let characters = ctx.argument(tag, id, ptr, len);
    ctx.given.push(characters);
}

/// One of those above, with the item `kind`, `ptr`, `len` and `name` if it changes one.
#[no_mangle]
pub unsafe extern "C" fn cbl_outside(ctx: *mut Ctx, program: u32, what: u32, kind: u32, ptr: *mut u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    let mut given = std::mem::take(&mut ctx.given).into_iter();
    if matches!(what, COUNT_ARGUMENTS | NEXT_ARGUMENT | LINE) {
        ctx.check_arguments();
    }
    let is_there = match what {
        COUNT_ARGUMENTS => {
            let count = ctx.arguments.len() as i128;
            ctx.undefined.knows(ptr, len);
            if let Err(fault) = move_to(ctx.kind(kind), bytes_mut(ptr, len), Source::Literal(Decimal::new(count, 0), 1)) {
                ctx.fault(fault);
            }
            true
        }
        NEXT_ARGUMENT => {
            let all = std::mem::take(&mut ctx.arguments);
            let next = ctx.changed.next_argument(&all).map(|a| a.map(<[u8]>::to_vec));
            ctx.arguments = all;
            match next {
                Ok(Some(text)) => {
                    // Without an argument the item keeps its marks (`undefined::forgotten`).
                    ctx.undefined.defines(ptr, len);
                    ctx.put_outside(kind, ptr, len, name, &text);
                    true
                }
                Ok(None) => false,
                Err(text) => ctx.fail(&text),
            }
        }
        LINE => {
            let line = ctx.changed.line(&ctx.arguments);
            ctx.put_outside(kind, ptr, len, name, &line);
            true
        }
        VALUE | VARIABLE => {
            let variable = match what {
                VALUE => ctx.changed.name_bytes(),
                _ => variable_name(ctx, &given.next().expect("the name")),
            };
            let value = match ctx.changed.value_of(&variable, |n| ctx.variable_outside(n)) {
                Ok(value) => value,
                Err(text) => ctx.fail(&text),
            };
            // Format 6 of ACCEPT of Micro Focus leaves the item undefined (HRLHLHPDF801), so it is not
            // changed; cobc puts spaces.
            let keeps = what == VARIABLE && ctx.rules(program).surroundings == Surroundings::MicroFocus;
            if value.is_some() || !keeps {
                ctx.put_outside(kind, ptr, len, name, value.as_deref().unwrap_or_default());
            } else {
                // It is undefined: a use of it ends the program, see cobaltite_ir::undefined.
                ctx.undefined.mark_accepted(ptr, len);
            }
            value.is_some()
        }
        SET_LINE => {
            ctx.changed.set_line(given.next().expect("the line"));
            true
        }
        NAME => {
            let variable = variable_name(ctx, &given.next().expect("the name"));
            ctx.changed.set_name_bytes(variable);
            true
        }
        SET_VALUE => {
            let value = given.next().expect("the value");
            match ctx.changed.name_bytes_to_set() {
                Some(variable) => ctx.set_variable(program, &variable, value),
                None => false,
            }
        }
        SET_VARIABLE => {
            let variable = variable_name(ctx, &given.next().expect("the name"));
            let value = given.next().expect("the value");
            ctx.set_variable(program, &variable, value)
        }
        _ => unreachable!("is one of those above"),
    };
    ctx.arguments_outside(is_there);
}

/// Which argument is the next one: the number `h`.
#[no_mangle]
pub unsafe extern "C" fn cbl_choose_argument(ctx: *mut Ctx, program: u32, h: u32) {
    let ctx = &mut *ctx;
    let surroundings = ctx.rules(program).surroundings;
    ctx.check_arguments();
    let n = integer(ctx, h);
    let all = ctx.arguments.len();
    match ctx.changed.choose_argument(n, all, surroundings) {
        Ok(is_there) => ctx.arguments_outside(is_there),
        Err(text) => ctx.fail(&text),
    }
}

/// The bytes for the system (`cobaltite_runtime::outside::os_name`) of the name of an environment variable which
/// the program gives, without the spaces and NULs at its end, which are read in the encoding of the source, as the
/// interpreter reads them; bytes which are no character of it end the run.
fn variable_name(ctx: &mut Ctx, bytes: &[u8]) -> Vec<u8> {
    let bytes = cobaltite_runtime::outside::trimmed_name(bytes);
    let characters = ctx.decoded_name(bytes, |_| "the name of the environment variable".to_string());
    cobaltite_runtime::outside::os_name(bytes, &characters)
}
