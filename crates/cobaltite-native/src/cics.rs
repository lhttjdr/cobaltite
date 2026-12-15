//! EXEC CICS, with `cobaltite_description::cics::exec`, which the interpreter uses too. As for
//! EXEC SQL, the code gives with each command a function which finds where an option of it is,
//! when the command uses it ([`CicsLocate`]).
//!
//! The task is the run, and its first program is at link level 0. What changes where control
//! goes in other ways than RETURN and ABEND is not compiled yet: RETURN ends the task, and so
//! does an abend.

use std::collections::BTreeSet;
use std::io::Write;

use cobaltite_description::cics::exec::{by_default, eib, Commands, Executes, State, Stop, Stores, Taken, Target};
use cobaltite_description::executing::Problem;
use cobaltite_description::given::{self, Item};
use cobaltite_description::{Description, ItemName, Value as Given};
use cobaltite_runtime::cics::{CicsCommand, Command, Parts, EIB_SIZE};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::pointer as addresses;
use cobaltite_runtime::statements;
use cobaltite_runtime::{display_as, Decimal, Kind};
use serde::{Deserialize, Serialize};

use crate::described::text_of;
use crate::{bytes, bytes_mut, Ctx};

/// What the options of a command have in a compiled program: indexes into [`CicsMeta::places`],
/// which [`CicsLocate`] finds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Compiled;

impl Parts for Compiled {
    type Name = NameOf;
    type Area = u32;
    type Number = NumberOf;
    type Target = u32;
}

/// A name: characters which are known when the program is compiled, or an item.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum NameOf {
    Bytes(Vec<u8>),
    Item(u32),
}

/// A number, and the item which it is, if it is one.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NumberOf {
    pub value: u32,
    pub item: Option<u32>,
}

/// A command, whose places are indexes into [`CicsMeta::places`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CicsMeta {
    pub command: Command<Compiled>,
    /// The program which has it.
    pub program: u32,
    pub places: Vec<CicsPlace>,
    /// For SEND MAP: the fields of the record of FROM which can be sent, in the order in which
    /// the interpreter's `fields` takes them.
    pub fields: Vec<MapField>,
}

/// A place of a command: [`CicsLocate`] finds where it is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CicsPlace {
    pub name: String,
    /// In [`crate::Meta::kinds`].
    pub kind: u32,
    pub size: u64,
}

/// A field of a map, which is sent if it does not have LOW-VALUES.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapField {
    /// From the start of the record.
    pub offset: u64,
    pub size: u64,
    pub kind: u32,
    /// With its subscripts.
    pub name: String,
}

/// What a program has of CICS.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProgramCics {
    /// The first of its parameters is DFHCOMMAREA.
    pub has_commarea: bool,
    /// The fields of the EIB which it uses.
    pub uses: Vec<String>,
}

/// The function of the program which finds place `which` of a command, when the runtime uses
/// it, with what the call of the program has (`env`). As the third argument tells, it puts at the
/// last two pointers: with [`PLACE`] where the place is and its length; with [`ARGUMENT`] where
/// it is and how many bytes there are from there to the end of its record, as the
/// interpreter's `argument_range`; with [`NUMBER`] at the last the number which the program
/// evaluates, as a number of the runtime; with [`ADDRESS`] at the last the address of the place.
/// The run ends there if the place cannot be used.
pub type CicsLocate = unsafe extern "C" fn(*mut Ctx, *const u8, u32, u32, *mut *mut u8, *mut u64);

/// What [`CicsLocate`] finds.
pub const PLACE: u32 = 0;
pub const ARGUMENT: u32 = 1;
pub const NUMBER: u32 = 2;
pub const ADDRESS: u32 = 3;

/// What [`cbl_cics`] gives: the program goes on, or the task has ended.
pub const GOES_ON: u32 = 0;
pub const ENDS: u32 = 1;

/// The name of the EXTERNAL record which stands for the EIB.
const EIB_NAME: &str = "DFHEIBLK";

/// What there is of CICS in the run.
#[derive(Default)]
pub(crate) struct Session {
    /// Where the EIB is: the EXTERNAL record, or `own` if no program has it.
    eib: Option<*mut u8>,
    own: Option<Box<[u8]>>,
    state: State,
    /// The task was started: the first program is at link level 0.
    is_started: bool,
    /// What the first program gets for DFHCOMMAREA: its length, or `None` if it is not there.
    pub(crate) first: Option<Option<usize>>,
    /// Where the COMMAREA of the first program is, and its length.
    pub(crate) commarea: Option<(usize, usize)>,
    /// Where the storage of GETMAIN is which is not given back, and the copies which GET
    /// CONTAINER SET gave.
    task_storage: BTreeSet<usize>,
    copies: BTreeSet<usize>,
}

impl Session {
    /// The storage which starts there is given back.
    pub(crate) fn not_task_storage(&mut self, at: usize) {
        self.task_storage.remove(&at);
        self.copies.remove(&at);
    }
}

fn text_of_problem(p: Problem) -> String {
    match p {
        Problem::Text(t) => t,
        Problem::Fault(f) => f.to_string(),
        Problem::Output(e) => e.to_string(),
    }
}

impl Ctx {
    /// Makes the EIB, if a program needs one, as the interpreter's `prepare_cics`.
    pub(crate) fn prepare_cics(&mut self) {
        let cics = self.described.as_ref().and_then(|d| d.description.cics.clone());
        let Some(cics) = cics.filter(|_| self.meta.programs.iter().any(|p| p.cics.is_some())) else { return };
        let external = self.meta.programs.iter().flat_map(|p| &p.externals).find(|e| e.1 == EIB_NAME).map(|e| self.externals[e.0 as usize]);
        let at = match external {
            Some(at) => at,
            None => self.cics.own.insert(vec![0; EIB_SIZE].into_boxed_slice()).as_mut_ptr(),
        };
        self.cics.eib = Some(at);
        self.cics.state.stores = Stores::new(&cics);
        let now = self.time_now().ok();
        // SAFETY: the EIB has its size.
        let eib = unsafe { bytes_mut(at, EIB_SIZE as u64) };
        self.cics.state.unknown = eib::first(eib, &cics, now.as_ref());
    }

    fn eib(&self) -> Result<*mut u8, Problem> {
        self.cics.eib.ok_or_else(|| Problem::Text("the program needs CICS, but there is no `cics` in the description of the input".into()))
    }

    /// Whether what program `id` uses of the EIB is known.
    pub(crate) fn needs_eib(&self, id: usize) -> Result<(), Problem> {
        let program = &self.meta.programs[id];
        let Some(cics) = &program.cics else { return Ok(()) };
        self.eib()?;
        let uses: Vec<&str> = cics.uses.iter().map(String::as_str).collect();
        eib::known(&program.name, &uses, &self.cics.state.unknown, self.cics.state.starts.is_started())
    }

    /// The first program starts as the program of a transaction, as the interpreter's
    /// `start_task`: what it is called with. Its DFHCOMMAREA has the size of its record, and
    /// [`Session::first`] its length.
    pub(crate) fn start_task(&mut self, description: &Description) -> Result<Vec<Vec<u8>>, String> {
        if description.parm.is_some() || !description.parameters.is_empty() {
            return Err("a program for CICS has no `parm` or `parameters`, but `cics.commarea`".into());
        }
        self.needs_eib(0).map_err(text_of_problem)?;
        let p = &self.meta.programs[0];
        let has_commarea = p.cics.as_ref().is_some_and(|c| c.has_commarea);
        let items: Vec<Item> = p.data.iter().map(|d| crate::described::item(self, d)).collect();
        let record = items.iter().position(|d| d.parameter == Some(0) && d.groups.is_empty() && !d.redefines).filter(|_| has_commarea);
        let commarea = match description.cics.as_ref().and_then(|c| c.commarea.as_ref()) {
            None => None,
            Some(c) => match &c.given.value {
                Some(Given::Bytes(b)) => {
                    // What is after them in the record is not there for the program.
                    let mut bytes = b.clone();
                    bytes.resize(b.len().max(record.map_or(0, |r| items[r].size)), 0);
                    Some((bytes, b.len()))
                }
                _ => {
                    let Some(record) = record else {
                        return Err("the program has no DFHCOMMAREA, so `cics.commarea` can only have a value".into());
                    };
                    let size = items[record].size;
                    let length = c.length.unwrap_or(size);
                    if length > size {
                        return Err(format!("the length of `cics.commarea` is {length}, but DFHCOMMAREA has {size} bytes"));
                    }
                    let mut bytes = vec![0; size];
                    // The items which can be named are in the record, which is at 0.
                    let mut area = |_: usize, _: usize| Ok(0);
                    given::fill_parameter(0, &c.given, record, &items, &p.name, &mut bytes, &mut area).map_err(text_of)?;
                    Some((bytes, length))
                }
            },
        };
        let length = commarea.as_ref().map_or(0, |c| c.1);
        let at = self.eib().map_err(text_of_problem)?;
        // SAFETY: the EIB has its size.
        eib::put_number(unsafe { bytes_mut(at, EIB_SIZE as u64) }, "EIBCALEN", length as i128);
        self.cics.is_started = true;
        if !has_commarea {
            return Ok(Vec::new());
        }
        self.cics.first = Some(commarea.as_ref().map(|c| c.1));
        Ok(vec![commarea.map_or_else(Vec::new, |c| c.0)])
    }

    /// GETMAIN and GET CONTAINER SET: new storage of the task, as ALLOCATE has it.
    fn task_storage(&mut self, size: u128, is_copy: bool) -> Option<(usize, u64)> {
        let (ptr, _, address) = self.allocate(Decimal::new(size as i128, 0))?;
        let at = ptr as usize;
        if is_copy { self.cics.copies.insert(at) } else { self.cics.task_storage.insert(at) };
        Some((at, address))
    }
}

/// The places of a command, and what the function of the program which finds them gets.
struct Run<'a> {
    ctx: *mut Ctx,
    meta: &'a CicsMeta,
    locate: CicsLocate,
    env: *const u8,
}

impl Run<'_> {
    fn ctx(&self) -> &Ctx {
        // SAFETY: see `cbl_cics`.
        unsafe { &*self.ctx }
    }

    #[allow(clippy::mut_from_ref)]
    fn ctx_mut(&self) -> &mut Ctx {
        // SAFETY: see `cbl_cics`: a command is executed by one function at a time.
        unsafe { &mut *self.ctx }
    }

    /// What [`CicsLocate`] puts at its last two pointers for place `which`.
    fn located(&self, which: u32, mode: u32) -> (*mut u8, u64) {
        let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: the function of the program for this command, with what it gets.
        unsafe { (self.locate)(self.ctx, self.env, which, mode, &mut ptr, &mut len) };
        (ptr, len)
    }

    fn place(&self, which: u32) -> (usize, usize) {
        let (ptr, len) = self.located(which, PLACE);
        (ptr as usize, len as usize)
    }

    fn kind_of(&self, which: u32) -> &Kind {
        &self.ctx().meta.kinds[self.meta.places[which as usize].kind as usize]
    }

    fn put(&mut self, which: u32, value: Decimal) -> Result<(), Problem> {
        let (at, len) = self.place(which);
        let kind = self.kind_of(which).clone();
        // SAFETY: the place, which the program found.
        statements::put_number(&kind, unsafe { bytes_mut(at as *mut u8, len as u64) }, value, false, false)?;
        Ok(())
    }

    /// What the program was called with, as the description finds items by it.
    fn called_with(&self) -> Vec<(usize, usize)> {
        // SAFETY: what the function of the program gets is `{ ptr args, ptr lens, i64 count }`.
        unsafe {
            let env = self.env as *const (*const *const u8, *const u64, u64);
            let (args, lens, count) = *env;
            (0..count as usize).map(|i| (*args.add(i) as usize, *lens.add(i) as usize)).collect()
        }
    }

    /// Executes the command: gives whether the task goes on, as [`GOES_ON`] and [`ENDS`].
    fn execute(&mut self) -> Result<u32, Problem> {
        let c = &self.meta.command;
        self.ctx().eib()?;
        self.begins(c)?;
        let result = match self.forced(c)? {
            Some((condition, resp2)) => Err(Stop::Raised(condition, resp2)),
            None => match c.command {
                CicsCommand::Return => match self.return_command(c) {
                    Ok(()) => return Ok(ENDS),
                    Err(stop) => Err(stop),
                },
                CicsCommand::Abend => {
                    let code = self.name_in(c, "ABCODE")?.unwrap_or_else(|| "????".into());
                    let why = format!("{}: EXEC CICS {}", self.ctx().meta.programs[self.meta.program as usize].name, c.text);
                    return Err(abend(&code, &why));
                }
                _ => self.common_command(c),
            },
        };
        let (condition, resp2) = match result {
            Ok(()) => ("NORMAL", 0),
            Err(Stop::Raised(condition, resp2)) => (condition, resp2),
            Err(Stop::Problem(p)) => return Err(p),
        };
        self.ends(c, condition, resp2)?;
        if c.handled || condition == "NORMAL" {
            return Ok(GOES_ON);
        }
        match by_default(&c.text, condition)? {
            None => Ok(GOES_ON),
            Some(code) => Err(abend(code, &format!("{condition} after {}", c.text))),
        }
    }
}

/// The task ends with an abend, which nothing handles.
fn abend(code: &str, why: &str) -> Problem {
    Problem::Text(format!("the task ends with the abend {code}: {why}"))
}

impl Executes for Run<'_> {
    type Parts = Compiled;
    type At = usize;

    fn characters(&self, name: &NameOf, _: usize) -> Result<Vec<u8>, Problem> {
        Ok(match name {
            NameOf::Bytes(b) => b.clone(),
            NameOf::Item(which) => {
                let (at, len) = self.place(*which);
                self.bytes(at, len).to_vec()
            }
        })
    }

    fn number(&self, n: &NumberOf) -> Result<Decimal, Problem> {
        let (_, h) = self.located(n.value, NUMBER);
        Ok(self.ctx().decimal(h as u32))
    }

    fn is_item(&self, n: &NumberOf) -> bool {
        n.item.is_some()
    }

    fn set_count(&mut self, n: &NumberOf, value: Decimal) -> Result<(), Problem> {
        match n.item {
            Some(which) => self.put(which, value),
            None => Ok(()),
        }
    }

    fn area_size(&self, a: &u32) -> Result<usize, Problem> {
        Ok(self.place(*a).1)
    }

    fn area_at(&self, a: &u32, _: usize) -> Result<(usize, usize), Problem> {
        let (ptr, room) = self.located(*a, ARGUMENT);
        Ok((ptr as usize, room as usize))
    }

    fn target<'t>(&'t self, t: &'t u32) -> Target<'t> {
        let p = &self.meta.places[*t as usize];
        Target { name: &p.name, kind: self.kind_of(*t), size: p.size as usize }
    }

    fn target_at(&self, t: &u32) -> Result<(usize, usize), Problem> {
        Ok(self.place(*t))
    }

    fn set_number(&mut self, t: &u32, value: Decimal) -> Result<(), Problem> {
        self.put(*t, value)
    }

    fn bytes(&self, at: usize, length: usize) -> &[u8] {
        // SAFETY: what the program found, which goes on for so many bytes.
        unsafe { bytes(at as *const u8, length as u64) }
    }

    fn bytes_mut(&mut self, at: usize, length: usize) -> &mut [u8] {
        // SAFETY: as `bytes`.
        unsafe { bytes_mut(at as *mut u8, length as u64) }
    }

    fn eib_bytes(&mut self) -> &mut [u8] {
        let at = self.ctx().cics.eib.expect("the run has an EIB");
        // SAFETY: the EIB has its size.
        unsafe { bytes_mut(at, EIB_SIZE as u64) }
    }

    fn time(&self) -> Result<Now, Problem> {
        self.ctx().time().map_err(Problem::Text)
    }

    fn description(&self) -> Option<&Description> {
        self.ctx().described.as_ref().map(|d| &d.description)
    }

    fn delay(&mut self, seconds: u64) {
        if let Some(d) = &self.ctx().described {
            d.time.delayed.set(d.time.delayed.get() + seconds);
        }
    }

    fn state_mut(&mut self) -> &mut State {
        &mut self.ctx_mut().cics.state
    }

    fn put_pointer(&mut self, t: &u32, address: u64) -> Result<(), Problem> {
        let Kind::Pointer(p) = self.kind_of(*t).clone() else { unreachable!("it is a pointer") };
        let (at, len) = self.place(*t);
        if p.put(self.bytes_mut(at, len), address) {
            return Ok(());
        }
        Err(Problem::Text(addresses::no_more_addresses(&self.meta.places[*t as usize].name)))
    }

    fn pointer_in(&self, t: &u32) -> Result<u64, Problem> {
        let Kind::Pointer(p) = self.kind_of(*t) else { unreachable!("it is a pointer") };
        let (at, len) = self.place(*t);
        Ok(p.get(self.bytes(at, len)))
    }

    fn address_of(&self, a: &u32) -> Result<u64, Problem> {
        Ok(self.located(*a, ADDRESS).1)
    }

    fn get_storage(&mut self, size: u128) -> Option<(usize, u64)> {
        self.ctx_mut().task_storage(size, false)
    }

    fn free_storage(&mut self, address: u64) -> bool {
        let ctx = self.ctx_mut();
        let is_storage = ctx.storage.storage_at(address, "it").is_ok_and(|r| ctx.cics.task_storage.contains(&r.start));
        is_storage && ctx.give_back(address).is_some()
    }

    fn commarea_address(&self) -> Result<Option<u64>, Problem> {
        let commarea = self.ctx().cics.commarea.filter(|c| c.1 > 0);
        commarea.map(|(at, _)| self.ctx_mut().address_at(at, "DFHCOMMAREA").map_err(Problem::Text)).transpose()
    }

    fn eib_address(&self) -> Result<u64, Problem> {
        let at = self.ctx().eib()? as usize;
        self.ctx_mut().address_at(at, EIB_NAME).map_err(Problem::Text)
    }

    fn state(&self) -> &State {
        &self.ctx().cics.state
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut *self.ctx_mut().out
    }

    fn ends_sql_unit(&mut self, rolls_back: bool) {
        if let Some(d) = &mut self.ctx_mut().described {
            d.sql.ends_unit(rolls_back);
        }
    }

    fn dli_syncs(&mut self, _: bool) -> Result<(), Problem> {
        // Nor do they have DL/I.
        Ok(())
    }

    fn is_eib_used(&self, field: &str) -> bool {
        self.ctx().meta.programs.iter().any(|p| p.cics.as_ref().is_some_and(|c| c.uses.iter().any(|u| u == field)))
    }

    fn program_uses(&self, field: &str) -> bool {
        let p = &self.ctx().meta.programs[self.meta.program as usize];
        p.cics.as_ref().is_some_and(|c| c.uses.iter().any(|u| u == field))
    }

    fn taken(&mut self) -> Option<(&Description, &mut Taken)> {
        self.ctx_mut().described.as_mut().map(|d| (&d.description, &mut d.taken))
    }

    fn map_fields(&self, a: &u32) -> Result<Vec<String>, Problem> {
        let (start, _) = self.place(*a);
        let rules = &self.ctx().meta.programs[self.meta.program as usize].rules;
        let style = statements::style(rules);
        let (mut lines, mut end) = (Vec::new(), 0);
        for f in &self.meta.fields {
            let (offset, size) = (f.offset as usize, f.size as usize);
            let bytes = self.bytes(start + offset, size);
            if offset < end || bytes.iter().all(|b| *b == 0) {
                continue;
            }
            end = offset + size;
            let kind = &self.ctx().meta.kinds[f.kind as usize];
            let shown = match kind {
                Kind::Number(_) => match display_as(style, kind, bytes) {
                    Ok(t) => String::from_utf8_lossy(&t).into_owned(),
                    Err(_) => cobaltite_description::cics::exec::quoted(bytes),
                },
                _ => cobaltite_description::cics::exec::quoted(bytes),
            };
            lines.push(format!("{} = {shown}", f.name));
        }
        Ok(lines)
    }

    fn item_named(&self, name: &ItemName) -> Result<(usize, usize, Kind), Problem> {
        let (range, kind) = self.ctx().described_item(self.meta.program as usize, name, &self.called_with()).map_err(Problem::Text)?;
        Ok((range.start, range.len(), self.ctx().meta.kinds[kind as usize].clone()))
    }

    fn link_level(&self) -> Option<usize> {
        self.ctx().cics.is_started.then_some(0)
    }

    fn depth(&self) -> usize {
        self.ctx().callers.len()
    }

    fn is_nested(&self) -> bool {
        self.ctx().meta.programs[self.meta.program as usize].parent.is_some()
    }

    fn level_depths(&self) -> Vec<usize> {
        // The task is the first program, which nothing called.
        if self.ctx().cics.is_started { vec![0] } else { Vec::new() }
    }

    fn program_of(&self, _: usize) -> String {
        self.ctx().meta.programs[0].name.clone()
    }

    fn invoked_by(&self, _: usize) -> String {
        String::new()
    }

    fn program_named(&self, name: &str) -> Option<(usize, bool)> {
        let all = &self.ctx().meta.programs;
        let found = all.iter().position(|p| p.parent.is_none() && p.name.eq_ignore_ascii_case(name))?;
        Some((found, all[found].cics.is_some()))
    }

    fn delayed(&self) -> u64 {
        self.ctx().described.as_ref().map_or(0, |d| d.time.delayed.get())
    }

    fn time_now(&self) -> Result<Now, Problem> {
        self.ctx().time_now().map_err(Problem::Text)
    }
    fn current_channel(&self) -> Option<u64> {
        // That of the first program, which the task was not started with.
        None
    }

    fn copy_storage(&mut self, size: u128) -> Option<(usize, u64)> {
        self.ctx_mut().task_storage(size, true)
    }

    fn give_back_copy(&mut self, address: u64) {
        self.ctx_mut().give_back(address);
    }
}

/// EXEC CICS: command `index` of [`crate::Meta::cics`], with the function of the program which
/// finds where its places are, and what that gets. Gives [`GOES_ON`] or [`ENDS`].
///
/// # Safety
///
/// `locate` is the function of the program for this command, and `env` what it gets. While the
/// command is executed, the metadata is read through `ctx` and other fields of the context are
/// changed; `locate` gets the context too, and the functions of the runtime which it calls only
/// change the numbers and the frames of calls of functions, or end the run.
#[no_mangle]
pub unsafe extern "C" fn cbl_cics(ctx: *mut Ctx, index: u32, locate: CicsLocate, env: *const u8) -> u32 {
    let all = &(*ctx).meta;
    let meta = &all.cics[index as usize];
    let mut run = Run { ctx, meta, locate, env };
    match run.execute() {
        Ok(next) => next,
        Err(p) => (*ctx).fail(&text_of_problem(p)),
    }
}

/// Program `id`, which went through the translator of CICS, is called: whether what it uses of
/// the EIB is known, and that it is called with the EIB first, as the interpreter's
/// `without_eib`, if it is the first program of its source (`is_outermost`). `first` is the first
/// argument, and `count` how many there are.
#[no_mangle]
pub extern "C" fn cbl_cics_called(ctx: &mut Ctx, id: u32, is_outermost: bool, first: *const u8, count: u64) {
    let checked = ctx.needs_eib(id as usize).and_then(|_| {
        if !is_outermost {
            return Ok(());
        }
        let eib = ctx.eib()?;
        if count < 2 || first != eib as *const u8 {
            let name = &ctx.meta.programs[id as usize].name;
            return Err(Problem::Text(format!("{name} is a program for CICS, so it has to be called with {EIB_NAME} and DFHCOMMAREA first")));
        }
        Ok(())
    });
    if let Err(p) = checked {
        ctx.fail(&text_of_problem(p));
    }
}
