//! ACCEPT and DISPLAY on the screen, with `cobaltite_description::screens`, which the
//! interpreter uses too. As for EXEC CICS, the code gives with each statement a function of its
//! own, which finds where an item of it is, or the value of a number, when the runtime uses it
//! ([`CicsLocate`]).

use std::io::Write;

use cobaltite_description::executing::Problem;
use cobaltite_description::screens::{Executes, ItemOf, OnScreen, Screens, Source};
use cobaltite_runtime::screen::program::{Form, Parts, ScreenCall, Showing};
use cobaltite_runtime::screen::{Key, Terminal};
use cobaltite_runtime::{figurative_bytes, move_to, statements, Decimal, Fault, Figurative, Kind};
use serde::{Deserialize, Serialize};

use crate::cics::{CicsLocate, CicsPlace, NUMBER, PLACE};
use crate::{bytes, bytes_mut, Ctx, Outcome};

/// What the statements have in a compiled program: indexes into [`ScreenMeta::places`], which
/// [`CicsLocate`] finds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Located;

impl Parts for Located {
    type Text = TextOf;
    type Number = ScreenNumber;
    type Item = u32;
}

/// What DISPLAY shows.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TextOf {
    Item(u32),
    /// A figurative constant with ALL.
    All(Vec<u8>),
    /// A literal.
    Bytes(Vec<u8>),
    Figurative(Figurative),
}

/// A number: which place has its value, and whether it is a literal.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScreenNumber {
    pub value: u32,
    pub is_literal: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ScreenStatement {
    Display(Vec<Showing<Located>>),
    Accept(Box<Form<Located>>),
    Call(ScreenCall<Located>),
}

/// A statement, whose places are indexes into [`ScreenMeta::places`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScreenMeta {
    pub statement: ScreenStatement,
    /// The program which has it.
    pub program: u32,
    pub places: Vec<CicsPlace>,
}

/// The item of ACCEPT from the console while the screen is used, which the runtime has.
const DIRECT: u32 = u32::MAX;

/// What executes a statement: with the function of the program which finds its places and
/// what that gets, or what goes on the screen from DISPLAY and ACCEPT of the console.
struct ScreenRun<'a> {
    ctx: *mut Ctx,
    program: u32,
    command: Option<(&'a ScreenMeta, CicsLocate, *const u8)>,
    /// The item of [`DIRECT`]: where it is, how long, its kind and name.
    direct: Option<(*mut u8, u64, u32, String)>,
}

impl ScreenRun<'_> {
    fn ctx(&self) -> &Ctx {
        // SAFETY: see `cbl_screen`.
        unsafe { &*self.ctx }
    }

    #[allow(clippy::mut_from_ref)]
    fn ctx_mut(&self) -> &mut Ctx {
        // SAFETY: see `cbl_screen`: a statement is executed by one function at a time.
        unsafe { &mut *self.ctx }
    }

    /// What [`CicsLocate`] puts at its last two pointers for place `which`.
    fn located(&self, which: u32, mode: u32) -> (*mut u8, u64) {
        if which == DIRECT {
            let (ptr, len, ..) = self.direct.as_ref().expect("the runtime has it");
            return (*ptr, *len);
        }
        let (_, locate, env) = self.command.expect("only a statement uses its places");
        let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: the function of the program for this statement, with what it gets.
        unsafe { locate(self.ctx, env, which, mode, &mut ptr, &mut len) };
        (ptr, len)
    }
}

impl Executes for ScreenRun<'_> {
    type Parts = Located;

    fn on_screen(&self) -> &OnScreen {
        &self.ctx().on_screen
    }

    fn on_screen_mut(&mut self) -> &mut OnScreen {
        &mut self.ctx_mut().on_screen
    }

    fn has_screens_of_gnucobol(&self) -> bool {
        self.ctx().rules(self.program).screens == cobaltite_rules::Screens::GnuCobol
    }

    fn terminal(&mut self) -> Option<&mut dyn Terminal> {
        self.ctx_mut().console.as_mut().map(|c| c as &mut dyn Terminal)
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut *self.ctx_mut().out
    }

    fn screen_encoding(&self) -> Option<&str> {
        self.ctx().meta.source_encoding.as_deref()
    }

    fn has_described_keys(&self) -> bool {
        self.ctx().described.as_ref().is_some_and(|d| d.description.keys.is_some())
    }

    fn keys_for_accept(&mut self) -> Result<Option<Vec<Key>>, Problem> {
        match &mut self.ctx_mut().described {
            Some(d) => d.typed.next(&d.description),
            None => Ok(None),
        }
    }

    fn item<'a>(&'a self, i: &'a u32) -> ItemOf<'a> {
        if *i == DIRECT {
            let (_, len, kind, name) = self.direct.as_ref().expect("the runtime has it");
            return ItemOf { name, kind: self.ctx().kind(*kind), size: *len as usize };
        }
        let place = &self.command.expect("only a statement uses its places").0.places[*i as usize];
        ItemOf { name: &place.name, kind: self.ctx().kind(place.kind), size: place.size as usize }
    }

    fn bytes(&self, i: &u32) -> Result<Vec<u8>, Problem> {
        let (ptr, len) = self.located(*i, PLACE);
        let policy = &self.ctx().meta.programs[self.program as usize].unspecified;
        self.ctx().undefined.check_read(ptr, len as usize, self.item(i).name, policy).map_err(Problem::Text)?;
        // SAFETY: what the program found, which goes on for so many bytes.
        Ok(unsafe { bytes(ptr, len) }.to_vec())
    }

    fn contents(&self, i: &u32) -> Result<Vec<u8>, Problem> {
        let (ptr, len) = self.located(*i, PLACE);
        self.ctx().undefined.check_known(ptr, len as usize, self.item(i).name).map_err(Problem::Text)?;
        // SAFETY: as `bytes`.
        Ok(unsafe { bytes(ptr, len) }.to_vec())
    }

    fn length_of(&self, i: &u32) -> Result<usize, Problem> {
        Ok(self.located(*i, PLACE).1 as usize)
    }

    fn put_first(&mut self, i: &u32, put: &[u8]) -> Result<(), Problem> {
        let (ptr, len) = self.located(*i, PLACE);
        assert!(put.len() as u64 <= len, "internal error: more than the item has");
        self.ctx_mut().undefined.defines(ptr, put.len() as u64);
        // SAFETY: as `bytes`, of which it is the start.
        unsafe { bytes_mut(ptr, put.len() as u64) }.copy_from_slice(put);
        Ok(())
    }

    fn put_bytes(&mut self, i: &u32, put: &[u8]) -> Result<(), Problem> {
        let (ptr, len) = self.located(*i, PLACE);
        self.ctx_mut().undefined.defines(ptr, len);
        // SAFETY: as `bytes`.
        unsafe { bytes_mut(ptr, len) }.copy_from_slice(put);
        Ok(())
    }

    fn number_in(&self, i: &u32) -> Result<Decimal, Problem> {
        let bytes = self.bytes(i)?;
        let item = self.item(i);
        match item.kind {
            Kind::Number(n) => n.get(&bytes).map_err(|f| Problem::Text(statements::why_not_read(f, item.name, &bytes))),
            _ => unreachable!("is a number"),
        }
    }

    fn number(&self, n: &ScreenNumber) -> Result<Decimal, Problem> {
        let (_, h) = self.located(n.value, NUMBER);
        Ok(self.ctx().decimal(h as u32))
    }

    fn is_literal(&self, n: &ScreenNumber) -> bool {
        n.is_literal
    }

    fn source<'a>(&'a self, t: &'a TextOf) -> Source<'a, u32> {
        match t {
            TextOf::Item(i) => Source::Item(i),
            TextOf::All(t) => Source::All(t),
            TextOf::Bytes(_) | TextOf::Figurative(_) => Source::Other,
        }
    }

    fn characters(&self, t: &TextOf, length: usize) -> Result<Vec<u8>, Problem> {
        Ok(match t {
            TextOf::Item(i) => self.bytes(i)?,
            TextOf::All(t) | TextOf::Bytes(t) => t.clone(),
            TextOf::Figurative(f) => figurative_bytes(f, length),
        })
    }

    fn move_item(&mut self, from: &u32, to: &[u32]) -> Result<(), Problem> {
        // As `cbl_move_from` and `cbl_move_to`.
        let moved = self.bytes(from)?;
        let from_kind = self.item(from).kind.clone();
        for t in to {
            let (ptr, len) = self.located(*t, PLACE);
            let ctx = self.ctx_mut();
            ctx.undefined.defines(ptr, len);
            let kind = self.item(t).kind.clone();
            // SAFETY: as `bytes`.
            let target = unsafe { bytes_mut(ptr, len) };
            match move_to(&kind, target, cobaltite_runtime::Source::Item(&from_kind, &moved)) {
                Ok(()) => {}
                Err(Fault::NotNumeric) => return Err(Problem::Text(statements::not_a_number(self.item(from).name, &moved))),
                Err(fault) => return Err(Problem::Fault(fault)),
            }
        }
        Ok(())
    }

    fn set_failed(&mut self, failed: bool) {
        self.ctx_mut().outcome = if failed { Outcome::Failed } else { Outcome::Succeeded };
    }
}

impl Ctx {
    /// What the runtime uses of the screen for the console of program `program`.
    fn screen_run(&mut self, program: u32) -> ScreenRun<'static> {
        ScreenRun { ctx: self, program, command: None, direct: None }
    }

    pub(crate) fn uses_screen(&mut self, program: u32) -> bool {
        self.screen_run(program).uses_screen()
    }

    /// The run ends as the interpreter's does: with what was ended by a problem.
    fn screen_ends(&mut self, p: Problem) -> ! {
        match p {
            Problem::Text(t) => self.fail(&t),
            Problem::Fault(f) => self.fault(f),
            Problem::Output(e) => {
                self.close_after_failure();
                eprintln!("{e}");
                self.exit_failed(&cobaltite_runtime::end_of_run::io_text(&e))
            }
        }
    }

    /// DISPLAY on the console while the screen is used.
    pub(crate) fn print_on_screen(&mut self, program: u32, text: &[u8]) {
        if let Err(p) = self.screen_run(program).print_on_screen(text) {
            self.screen_ends(p);
        }
    }

    /// At the end of the run.
    pub(crate) fn leave_screen(&mut self) {
        // The rules of the screen are not used there.
        if let Err(p) = self.screen_run(0).leave_screen() {
            self.screen_ends(p);
        }
    }

    /// ACCEPT from the console while the screen is used, by the rules of GnuCOBOL.
    pub(crate) fn accept_plain(&mut self, program: u32, kind: u32, ptr: *mut u8, len: u64, name: u32) {
        let name = self.text(name).to_string();
        let mut run = ScreenRun { ctx: self, program, command: None, direct: Some((ptr, len, kind, name)) };
        if let Err(p) = run.accept_plain(&DIRECT) {
            self.screen_ends(p);
        }
    }

    pub(crate) fn has_screens_of_gnucobol(&mut self, program: u32) -> bool {
        self.screen_run(program).has_screens_of_gnucobol()
    }

    pub(crate) fn types_on_screen(&mut self, program: u32) -> bool {
        self.screen_run(program).types_on_screen()
    }

    /// A line typed on the screen, for ACCEPT from the console.
    pub(crate) fn line_on_screen(&mut self, program: u32) -> Vec<u8> {
        match self.screen_run(program).line_on_screen() {
            Ok(line) => line,
            Err(p) => self.screen_ends(p),
        }
    }

    pub(crate) fn escape_key(&mut self) -> i128 {
        self.screen_run(0).escape_key()
    }
}

/// ACCEPT or DISPLAY on the screen, or a call of the runtime system for it: statement `index`
/// of [`crate::Meta::screens`], with the function of the program which finds where its places
/// are, and what that gets. The program goes on after it, or the run ends.
///
/// # Safety
///
/// As for [`crate::cics::cbl_cics`].
#[no_mangle]
pub unsafe extern "C" fn cbl_screen(ctx: *mut Ctx, index: u32, locate: CicsLocate, env: *const u8) {
    let all = &(*ctx).meta;
    let meta = &all.screens[index as usize];
    let mut run = ScreenRun { ctx, program: meta.program, command: Some((meta, locate, env)), direct: None };
    let done = match &meta.statement {
        ScreenStatement::Display(all) => run.display_on_screen(all),
        ScreenStatement::Accept(form) => run.accept_on_screen(form),
        ScreenStatement::Call(call) => run.call_for_screen(call),
    };
    if let Err(p) = done {
        (*ctx).screen_ends(p);
    }
}

/// ACCEPT FROM ESCAPE KEY of GnuCOBOL: what ended the last ACCEPT on the screen.
///
/// # Safety
///
/// `ptr` is that of the item, `len` bytes, whose kind is `kind`.
#[no_mangle]
pub unsafe extern "C" fn cbl_accept_escape_key(ctx: *mut Ctx, kind: u32, ptr: *mut u8, len: u64) {
    let ctx = &mut *ctx;
    // As the interpreter, which asks for the time first, as for the date.
    if let Err(text) = ctx.time() {
        ctx.fail(&text);
    }
    let number = ctx.escape_key();
    ctx.undefined.defines(ptr, len);
    if let Err(fault) = move_to(ctx.kind(kind), bytes_mut(ptr, len), cobaltite_runtime::Source::Literal(Decimal::new(number, 0), 4)) {
        ctx.fault(fault);
    }
}
