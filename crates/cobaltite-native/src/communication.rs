//! The communication module, as the interpreter's `communication` has it: what is in the area of
//! a CD becomes a request to the message control system of the description of the input, and
//! its answer is put there, by `cobaltite_mcs::cd`. The program gives the area with each
//! statement; [`ProgramMeta::cds`](crate::ProgramMeta) has what else the CD is.

use cobaltite_description::moment;
use cobaltite_mcs::cd::{self, Cd, Terminals};
use cobaltite_mcs::{Advance, Answer, Control, End, Local, Remote, Request};
use serde::{Deserialize, Serialize};

use crate::{bytes, bytes_mut, integer, Ctx, Outcome};

/// A CD of a program.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CdMeta {
    pub name: String,
    pub direction: cd::Direction,
    /// Where it is described, in [`crate::Meta::positions`].
    pub position: u32,
}

/// How SEND ends what it sends: as `Ending` of the IR, with [`END_ITEM`] for the digit of an
/// item.
pub const END_NOTHING: u32 = 0;
pub const END_SEGMENT: u32 = 1;
pub const END_MESSAGE: u32 = 2;
pub const END_GROUP: u32 = 3;
pub const END_ITEM: u32 = 4;

/// The message control system: one for this run only, or a service.
pub(crate) enum System {
    Local(Local),
    Remote(Remote),
}

impl System {
    fn control(&mut self) -> &mut dyn Control {
        match self {
            System::Local(l) => l,
            System::Remote(r) => r,
        }
    }

    fn sees(&self) -> &dyn Control {
        match self {
            System::Local(l) => l,
            System::Remote(r) => r,
        }
    }

    /// What became of the messages which nobody got, in one for this run.
    pub(crate) fn left(&self) -> Vec<String> {
        match self {
            System::Local(l) => l.left(),
            System::Remote(_) => Vec::new(),
        }
    }
}

/// What SEND and the like keep between the calls of a statement and of the run.
#[derive(Default)]
pub(crate) struct Cds {
    terminals: Terminals,
    /// The lines of the ADVANCING of the SEND which goes on.
    lines: Option<u32>,
}

impl Ctx {
    /// As the interpreter's start: a program with a CD needs a message control system.
    pub(crate) fn check_communication(&mut self) {
        if self.mcs.is_some() {
            return;
        }
        let first = self.meta.programs.iter().flat_map(|p| &p.cds).next().map(|c| (c.position, cd::needs_system(&c.name)));
        if let Some((position, text)) = first {
            self.position = position;
            self.fail(&text);
        }
    }

    /// The CD `cd` of the program `program`: how it is used, its name, and the encoding which the
    /// source is read in, in which the names in its area are ([`Cd`]).
    fn cd_of(&self, program: u32, cd: u32) -> (cd::Direction, String, Option<String>) {
        let c = &self.meta.programs[program as usize].cds[cd as usize];
        (c.direction, c.name.clone(), self.meta.source_encoding.clone())
    }

    /// What a function of `cobaltite_mcs::cd` gave; a name which it refused ends the run, as in the
    /// interpreter.
    fn named<T>(&mut self, given: Result<T, String>) -> T {
        match given {
            Ok(t) => t,
            Err(text) => self.fail(&text),
        }
    }

    /// The area of a CD which a statement reads has to be known.
    fn known_cd(&mut self, area: *const u8, size: usize, name: &str) {
        if let Err(text) = self.undefined.check_known(area, size, name) {
            self.fail(&text);
        }
    }

    fn ask(&mut self, request: Request) -> Answer {
        let needs_time = self.mcs.as_ref().expect("was there at the start").sees().needs_time();
        let now = match needs_time {
            true => Some(self.time_now().unwrap_or_else(|text| self.fail(&text))),
            false => None,
        };
        // What was displayed before may be what somebody waits for.
        if matches!(&request, Request::Receive { waits: true, .. }) {
            if let Err(e) = self.out.flush() {
                self.fail(&cobaltite_runtime::end_of_run::io_text(&e));
            }
        }
        let m = self.mcs.as_mut().expect("was there at the start").control();
        now.into_iter().for_each(|now| m.set_time(moment(&now)));
        match m.ask(request) {
            Ok(answer) => answer,
            Err(text) => self.fail(&text),
        }
    }
}

/// The area of a CD with INITIAL, in a program which is made anew: with `started`, the program
/// which the run started with, it gets what the run was started for, and else spaces.
#[no_mangle]
pub unsafe extern "C" fn cbl_initial_cd(ctx: *mut Ctx, program: u32, cd: u32, area: *mut u8, started: bool) {
    let ctx = &mut *ctx;
    let (direction, name, encoding) = ctx.cd_of(program, cd);
    let started = match started {
        true => ctx.mcs.as_ref().and_then(|m| m.sees().started()).cloned(),
        false => None,
    };
    let at = Cd { name: &name, encoding: encoding.as_deref() };
    let put = cd::put_initial(at, direction, bytes_mut(area, direction.size() as u64), started);
    ctx.named(put);
}

/// Whether the program `program` is made anew when it is called now: the first time, or after
/// it was cancelled or came back as an INITIAL program.
#[no_mangle]
pub extern "C" fn cbl_is_new(ctx: &mut Ctx, program: u32) -> bool {
    !ctx.loaded[program as usize] || ctx.renew[program as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cbl_receive(ctx: *mut Ctx, program: u32, cd: u32, area: *mut u8, into: *mut u8, length: u64, segment: bool, waits: bool) {
    let ctx = &mut *ctx;
    let (direction, name, encoding) = ctx.cd_of(program, cd);
    let at = Cd { name: &name, encoding: encoding.as_deref() };
    ctx.known_cd(area, direction.size(), &name);
    let area = bytes_mut(area, direction.size() as u64);
    let key = (program as usize, cd as usize);
    let request = ctx.cds.terminals.receive(key, at, direction, area, length as usize, segment, waits);
    let request = ctx.named(request);
    let answer = ctx.ask(request);
    let received = ctx.cds.terminals.received(key, at, direction, area, answer);
    let (got, text) = ctx.named(received);
    ctx.undefined.defines(area.as_ptr(), area.len() as u64);
    ctx.outcome = if got { Outcome::Succeeded } else { Outcome::Failed };
    if let Some(text) = text {
        ctx.undefined.defines(into, text.len() as u64);
        bytes_mut(into, text.len() as u64).copy_from_slice(&text);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cbl_message_count(ctx: *mut Ctx, program: u32, cd: u32, area: *mut u8) {
    let ctx = &mut *ctx;
    let (direction, name, encoding) = ctx.cd_of(program, cd);
    ctx.known_cd(area, direction.size(), &name);
    let area = bytes_mut(area, direction.size() as u64);
    let request = Terminals::count(Cd { name: &name, encoding: encoding.as_deref() }, area);
    let request = ctx.named(request);
    let answer = ctx.ask(request);
    Terminals::counted(area, answer);
    ctx.undefined.defines(area.as_ptr(), area.len() as u64);
}

/// Whether the ADVANCING of a SEND which ends with the digit at `end` counts: it does not for a
/// text which goes on.
#[no_mangle]
pub unsafe extern "C" fn cbl_send_advances(end: *const u8) -> bool {
    cd::end_of(*end) != End::Nothing
}

/// ADVANCING so many lines, the number `h`, for the next [`cbl_send`].
#[no_mangle]
pub unsafe extern "C" fn cbl_send_lines(ctx: *mut Ctx, h: u32) {
    let ctx = &mut *ctx;
    match cd::lines(integer(ctx, h)) {
        Ok(lines) => ctx.cds.lines = Some(lines),
        Err(text) => ctx.fail(&text),
    }
}

/// SEND: `from` is null without FROM, `end` one of those above with the digit at `end_item`,
/// and the ADVANCING a page, or the lines of [`cbl_send_lines`] before, or none.
#[no_mangle]
pub unsafe extern "C" fn cbl_send(
    ctx: *mut Ctx,
    program: u32,
    cd: u32,
    area: *mut u8,
    from: *const u8,
    from_length: u64,
    end: u32,
    end_item: *const u8,
    page: bool,
    before: bool,
    replaces: bool,
) {
    let ctx = &mut *ctx;
    let (direction, name, encoding) = ctx.cd_of(program, cd);
    let at = Cd { name: &name, encoding: encoding.as_deref() };
    ctx.known_cd(area, direction.size(), &name);
    let area = bytes_mut(area, direction.size() as u64);
    let end = match end {
        END_NOTHING => End::Nothing,
        END_SEGMENT => End::Segment,
        END_MESSAGE => End::Message,
        END_GROUP => End::Group,
        END_ITEM => cd::end_of(*end_item),
        _ => unreachable!("is one of those above"),
    };
    let lines = ctx.cds.lines.take();
    let advance = match (page, lines) {
        _ if end == End::Nothing => None,
        (true, _) => Some(Advance::Page),
        (false, lines) => lines.map(Advance::Lines),
    };
    let from = (!from.is_null()).then(|| bytes(from, from_length));
    let key = (program as usize, cd as usize);
    let request = ctx.cds.terminals.send(key, at, direction, area, from, end, advance, before, replaces);
    let request = ctx.named(request);
    let answer = ctx.ask(request);
    let sent = ctx.cds.terminals.sent(key, at, direction, area, &answer);
    ctx.named(sent);
    ctx.undefined.defines(area.as_ptr(), area.len() as u64);
}

#[no_mangle]
pub unsafe extern "C" fn cbl_purge(ctx: *mut Ctx, program: u32, cd: u32, area: *mut u8) {
    let ctx = &mut *ctx;
    let (direction, name, encoding) = ctx.cd_of(program, cd);
    let at = Cd { name: &name, encoding: encoding.as_deref() };
    ctx.known_cd(area, direction.size(), &name);
    let area = bytes_mut(area, direction.size() as u64);
    let key = (program as usize, cd as usize);
    let request = ctx.cds.terminals.purge(key, at, direction, area);
    let request = ctx.named(request);
    let answer = ctx.ask(request);
    let sent = ctx.cds.terminals.sent(key, at, direction, area, &answer);
    ctx.named(sent);
    ctx.undefined.defines(area.as_ptr(), area.len() as u64);
}

/// ENABLE and DISABLE, `paths` as [`cd::PathKind`] from 0, with the characters of the key, which
/// [`crate::outside::cbl_outside_operand`] gave before.
#[no_mangle]
pub unsafe extern "C" fn cbl_switch_paths(ctx: *mut Ctx, program: u32, cd: u32, area: *mut u8, on: bool, paths: u32) {
    let ctx = &mut *ctx;
    let (direction, name, encoding) = ctx.cd_of(program, cd);
    let at = Cd { name: &name, encoding: encoding.as_deref() };
    ctx.known_cd(area, direction.size(), &name);
    let area = bytes_mut(area, direction.size() as u64);
    let key = ctx.given.pop().expect("the key");
    let key = ctx.decoded_name(&key, |_| "the KEY of ENABLE or DISABLE".to_string());
    let paths = PATHS[paths as usize];
    let place = (program as usize, cd as usize);
    let request = ctx.cds.terminals.switch(place, at, direction, area, on, paths, key);
    let request = ctx.named(request);
    let answer = ctx.ask(request);
    let switched = ctx.cds.terminals.switched(place, at, direction, area, &answer);
    ctx.named(switched);
    ctx.undefined.defines(area.as_ptr(), area.len() as u64);
}

/// The kinds of paths, in the order which the program gives them.
pub const PATHS: [cd::PathKind; 4] = [cd::PathKind::Queue, cd::PathKind::Source, cd::PathKind::Terminal, cd::PathKind::Destinations];
