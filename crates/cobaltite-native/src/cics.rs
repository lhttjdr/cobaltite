//! EXEC CICS, with `cobaltite_description::cics::exec`, which the interpreter uses too. As for
//! EXEC SQL, the code gives with each command a function which finds where an option of it is,
//! when the command uses it ([`CicsLocate`]).
//!
//! The run is a task, and those which START started come after it, one at a time. The program of
//! a task is at link level 0. LINK calls a program, which starts a level, with storage of its
//! own (see `crate::levels`). XCTL and RETURN make the programs leave up to the LINK of their
//! level, or to the start of the run, as STOP RUN does when another task comes: the functions of
//! the programs see that in what the runtime gives, and leave. HANDLE goes to labels: the
//! runtime gives the number of the block, and an abend can make the programs leave up to the one
//! whose label of HANDLE ABEND it goes to.

use std::collections::BTreeSet;
use std::io::Write;

use cobaltite_description::cics::exec::{eib, has, option, Commands, Containers, Control, Done, Executes, Exit, Maps, Raise, Spools, State, Stop, Store, Stores, Taken, Target, Tasks, Webs};
use cobaltite_description::executing::Problem;
use cobaltite_description::given::{self, Item};
use cobaltite_description::{Description, Does, ItemName, Value as Given};
use cobaltite_runtime::cics::{CicsCommand, Command, Parts, Value, EIB_SIZE};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::pointer as addresses;
use cobaltite_runtime::statements;
use cobaltite_runtime::{display_as, Decimal, Kind};
use serde::{Deserialize, Serialize};

use crate::described::text_of;
use crate::levels::{Holders, Level};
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
    /// See `CicsArea::linkage` in cobaltite-ir: with NOLINKAGE CALL passes the arguments as they are, and CICS
    /// cannot enter it if it has parameters.
    pub linkage: bool,
    /// The fields of the EIB which it uses.
    pub uses: Vec<String>,
    /// Where its RETURN-CODE is, with which the task ends if it is at link level 0: the program
    /// in whose memory it is, where it is there, its size and its kind.
    pub return_code: (u32, u64, u64, u32),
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

/// What [`cbl_cics`] and the functions after LINK give: the program goes on, or leaves, as a
/// program which LINK started, or the task, ends; or [`CALLS`] less the number of a program,
/// which LINK or XCTL starts.
pub const GOES_ON: i32 = -1;
pub const LEAVES: i32 = -2;
pub const CALLS: i32 = -16;

/// The name of the EXTERNAL record which stands for the EIB.
const EIB_NAME: &str = "DFHEIBLK";

/// What there is of CICS in the run.
#[derive(Default)]
pub(crate) struct Session {
    /// Where the EIB is: the EXTERNAL record, or `own` if no program has it.
    eib: Option<*mut u8>,
    own: Option<Box<[u8]>>,
    state: State,
    /// What the first program gets for DFHCOMMAREA: its length, or `None` if it is not there.
    pub(crate) first: Option<Option<usize>>,
    /// Where the storage of GETMAIN is which is not given back, and the copies which GET
    /// CONTAINER SET gave.
    task_storage: BTreeSet<usize>,
    copies: BTreeSet<usize>,
    /// The programs which were started by LINK, from the first one of the task on, which is one
    /// as well.
    pub(crate) levels: Vec<Level>,
    pub(crate) holders: Holders,
    /// The programs leave, up to the LINK of a level, or to the start of the run.
    unwinding: Option<Unwinding>,
}

/// The programs of a level after `level` and those of this one leave, and then:
struct Unwinding {
    level: usize,
    then: Then,
}

enum Then {
    /// The level ends.
    Back,
    /// It starts again with a program, which gets a COMMAREA, as XCTL says, and was started by
    /// the program which is named. After an abend it is the exit of the level, whose name is
    /// that of HANDLE ABEND PROGRAM.
    Transfer(usize, Passed, String, Option<String>),
    /// The program which so many programs called goes to its label of HANDLE ABEND.
    Label(usize, usize),
}

/// The COMMAREA which XCTL passes.
enum Passed {
    None,
    /// That which the level got.
    Same,
    Copy(Box<[u8]>),
}

impl Session {
    /// The storage which starts there is given back.
    pub(crate) fn not_task_storage(&mut self, at: usize) {
        self.task_storage.remove(&at);
        self.copies.remove(&at);
    }

    /// A program which so many programs called came back: what those after it said is over.
    pub(crate) fn left(&mut self, depth: usize) {
        self.state.left(depth);
    }

    /// Whether GETMAIN gave the storage which starts there, or GET CONTAINER SET.
    pub(crate) fn is_task_storage(&self, at: usize) -> bool {
        self.task_storage.contains(&at) || self.copies.contains(&at)
    }
}

fn text_of_problem(p: Problem) -> String {
    match p {
        Problem::Text(t) => t,
        Problem::Fault(f) => cobaltite_runtime::end_of_run::fault_text(&f),
        Problem::Output(e) => cobaltite_runtime::end_of_run::io_text(&e),
    }
}

impl Ctx {
    /// Makes the EIB, if a program needs one, as the interpreter's `prepare_cics`.
    /// The texts of `cics` are read again in the encoding of the source (`Description::with_cics_in`). Gives why
    /// the task cannot start.
    pub(crate) fn prepare_cics(&mut self) -> Result<(), String> {
        if !self.meta.programs.iter().any(|p| p.cics.is_some()) {
            return Ok(());
        }
        let encoding = self.meta.source_encoding.clone();
        if let Some(d) = self.described.as_mut() {
            d.description.with_cics_in(encoding.as_deref()).map_err(|e| e.to_string())?;
        }
        let cics = self.described.as_ref().and_then(|d| d.description.cics.clone());
        let Some(cics) = cics else { return Ok(()) };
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
        self.cics.state.unknown = eib::first(eib, &cics, now.as_ref(), encoding.as_deref()).map_err(text_of_problem)?;
        Ok(())
    }

    fn eib(&self) -> Result<*mut u8, Problem> {
        self.cics.eib.ok_or_else(|| Problem::Text("the program needs CICS, but there is no `cics` in the description of the input".into()))
    }

    /// Whether there is an EIB if the first program has one, also without EXEC CICS, as for DFHCOMMAREA: the interpreter
    /// finds it when it loads the program.
    pub(crate) fn first_needs_cics(&self) -> Result<(), String> {
        match self.meta.programs[0].externals.iter().any(|e| e.1 == EIB_NAME) {
            true => self.eib().map(|_| ()).map_err(text_of_problem),
            false => Ok(()),
        }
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
        if let Some(c) = description.cics.as_ref() {
            eib::in_ebcdic(c).map_err(text_of_problem)?;
        }
        self.needs_eib(0).map_err(text_of_problem)?;
        let p = &self.meta.programs[0];
        eib::entered(&p.name, p.cics.as_ref().is_none_or(|c| c.linkage), !p.parameters.is_empty()).map_err(text_of_problem)?;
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
                    given::fill_parameter(0, &c.given, record, &items, &p.name, &mut bytes, &mut area, self.meta.source_encoding.as_deref()).map_err(text_of)?;
                    Some((bytes, length))
                }
            },
        };
        let length = commarea.as_ref().map_or(0, |c| c.1);
        let at = self.eib().map_err(text_of_problem)?;
        // SAFETY: the EIB has its size.
        eib::put_number(unsafe { bytes_mut(at, EIB_SIZE as u64) }, "EIBCALEN", length as i128);
        self.first_level(Level::new(0, None, 0, String::new(), 0, None));
        if !has_commarea {
            return Ok(Vec::new());
        }
        self.cics.first = Some(commarea.as_ref().map(|c| c.1));
        Ok(vec![commarea.map_or_else(Vec::new, |c| c.0)])
    }

    /// Which of the EXTERNAL records the EIB is, if a program has it.
    pub(crate) fn eib_record(&self) -> Option<usize> {
        self.meta.programs.iter().flat_map(|p| &p.externals).find(|e| e.1 == EIB_NAME).map(|e| e.0 as usize)
    }

    /// The program of the current level starts, with a COMMAREA or none, as the interpreter's
    /// `enters`: what it is called with.
    fn enters(&mut self, id: usize, commarea: Option<(usize, usize)>) -> Result<(), Problem> {
        let p = &self.meta.programs[id];
        eib::entered(&p.name, p.cics.as_ref().is_none_or(|c| c.linkage), !p.parameters.is_empty())?;
        let at = self.eib()?;
        // SAFETY: the EIB has its size.
        eib::put_number(unsafe { bytes_mut(at, EIB_SIZE as u64) }, "EIBCALEN", commarea.map_or(0, |c| c.1) as i128);
        let has_commarea = self.meta.programs[id].cics.as_ref().is_some_and(|c| c.has_commarea);
        self.there_by[id] = Some(cobaltite_runtime::programs::ByName::Own);
        let level = self.cics.levels.last_mut().expect("there is a level");
        (level.program, level.commarea) = (id, commarea);
        let (args, lens): (Box<[*mut u8]>, Box<[u64]>) = match (has_commarea, commarea) {
            (false, _) => (vec![].into_boxed_slice(), vec![].into_boxed_slice()),
            (true, Some((at, length))) => (vec![at as *mut u8].into_boxed_slice(), vec![length as u64].into_boxed_slice()),
            (true, None) => (vec![std::ptr::null_mut()].into_boxed_slice(), vec![0].into_boxed_slice()),
        };
        (level.args, level.lens) = (args, lens);
        Ok(())
    }

    /// The task ends. If START started one which comes after it, the programs leave, and `main`
    /// starts that: this gives [`LEAVES`] then. Otherwise the run ends, as [`Ctx::stops`] ends it.
    fn ends_task(&mut self) -> i32 {
        // CSPG, at the end of the task, can start the transaction of a chain request.
        if !self.cics.state.starts.is_pending() && self.cics.state.paged.is_none() {
            self.stops();
        }
        self.cics.unwinding = Some(Unwinding { level: 0, then: Then::Back });
        LEAVES
    }

    /// The task has ended, and another one starts: what the programs and EXTERNAL records of
    /// this one had is gone, as at the end of a level, and so is all the storage which it got.
    fn ends_level_0(&mut self) {
        debug_assert_eq!(self.cics.levels.len(), 1, "the levels of LINK are gone");
        self.cics.task_storage.clear();
        self.cics.copies.clear();
        if let Some(copy) = self.cics.levels[0].copy.take() {
            self.forget(copy.as_ptr() as usize..copy.as_ptr() as usize + copy.len());
        }
        self.restart_level();
    }

    /// The run ends, with the RETURN-CODE of the program at link level 0, as the interpreter
    /// ends when that comes back.
    fn stops(&mut self) -> ! {
        let program = self.cics.levels.first().map_or(0, |l| l.program);
        let Some((of, at, size, kind)) = self.meta.programs[program].cics.as_ref().map(|c| c.return_code) else {
            unreachable!("the program at link level 0 is one for CICS")
        };
        // SAFETY: the RETURN-CODE, in the memory of a program.
        unsafe { crate::cbl_stop(self, kind, self.memories[of as usize].add(at as usize), size) }
    }

    /// XCTL or the end of the program which LINK started: the current level starts again with
    /// another program, or ends. Gives what the function after the LINK of the level gives.
    fn next_in_level(&mut self, then: Then) -> Result<i32, Problem> {
        let Then::Transfer(id, passed, invoked_by, exit) = then else { return Ok(GOES_ON) };
        let level = self.cics.levels.last().expect("there is a level");
        let commarea = match passed {
            Passed::None => None,
            Passed::Same => level.commarea,
            Passed::Copy(bytes) => {
                if let Some(copy) = self.cics.levels.last_mut().expect("there is a level").copy.take() {
                    self.forget(copy.as_ptr() as usize..copy.as_ptr() as usize + copy.len());
                }
                let level = self.cics.levels.last_mut().expect("there is a level");
                let copy = level.copy.insert(bytes);
                Some((copy.as_mut_ptr() as usize, copy.len()))
            }
        };
        self.restart_level();
        let level = self.cics.levels.last_mut().expect("there is a level");
        level.invoked_by = invoked_by;
        // Only here, as what the programs of the level said is dropped when they come back.
        if let Some(exit) = exit {
            self.cics.state.entered_exit(level.depth, exit);
        }
        self.enters(id, commarea)?;
        Ok(CALLS - id as i32)
    }

    /// LINK or XCTL of a program which is not there, but which the description of the input
    /// tells of: it sets what it sets, as the interpreter's `call_described`. False if it does
    /// not tell of it.
    fn described_link(&mut self, caller: usize, name: &str, commarea: Option<(usize, usize)>, called_with: &[(usize, usize)]) -> Result<bool, Problem> {
        let has_case = self.meta.programs[caller].rules.program_names.has_case();
        let Some(d) = self.described.as_mut() else { return Ok(false) };
        let call = d.calls.next(&d.description, name, has_case).cloned();
        let call = call.and_then(|call| given::check_returning(name, &call.does, given::Returning::None).map(|_| call)).map_err(Problem::Text)?;
        let Does::Returns { sets, return_code, .. } = &call.does else { return Ok(false) };
        let reached: Vec<_> = commarea.iter().map(|&(at, length)| at..at + length).collect();
        for (item_name, value) in sets {
            let (range, kind) = self.described_item(caller, item_name, called_with).map_err(Problem::Text)?;
            if !reached.iter().any(|r| r.start <= range.start && range.end <= r.end) {
                return Err(Problem::Text(given::cannot_set(name, item_name)));
            }
            let kind = self.meta.kinds[kind as usize].clone();
            // Undefined ones lost their marks before the LINK, as it is within the COMMAREA (`undefined::call_forgotten_before`).
            self.undefined.knows(range.start as *const u8, range.len() as u64);
            // SAFETY: it is within the COMMAREA.
            let target = unsafe { bytes_mut(range.start as *mut u8, range.len() as u64) };
            given::give_in(&item_name.text, &kind, target, value, self.meta.source_encoding.as_deref()).map_err(|w| Problem::Text(text_of(w)))?;
        }
        if let Some((of, at, size, kind)) = self.meta.programs[caller].cics.as_ref().map(|c| c.return_code) {
            let kind = self.meta.kinds[kind as usize].clone();
            // SAFETY: the RETURN-CODE, in the memory of a program.
            let code = unsafe { bytes_mut(self.memories[of as usize].add(at as usize), size) };
            let value = Given::Number(return_code.unwrap_or(Decimal::new(0, 0)));
            given::give("RETURN-CODE", &kind, code, &value).map_err(|w| Problem::Text(text_of(w)))?;
        }
        Ok(true)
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
    /// Of the command, in [`crate::Meta::cics`].
    index: u32,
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
        self.ctx_mut().undefined.defines(at as *const u8, len as u64);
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

    /// Executes the command: gives what [`cbl_cics`] gives.
    fn execute(&mut self) -> Result<i32, Problem> {
        let c = &self.meta.command;
        self.ctx().eib()?;
        self.begins(c)?;
        self.state_mut().key = None;
        let result = match self.forced(c)? {
            Some((condition, resp2)) => Err(Stop::Raised(condition, resp2)),
            None => match self.command(c) {
                Ok(Some(next)) => return Ok(next),
                Ok(None) => Ok(()),
                Err(stop) => Err(stop),
            },
        };
        let (condition, resp2) = match result {
            Ok(()) => ("NORMAL", 0),
            Err(Stop::Raised(condition, resp2)) => (condition, resp2),
            Err(Stop::Problem(p)) => return Err(p),
        };
        self.ends(c, condition, resp2)?;
        if c.handled {
            return Ok(GOES_ON);
        }
        // HANDLE AID goes before any condition.
        if let Some(label) = self.state_mut().key.take() {
            return Ok(label as i32);
        }
        if condition == "NORMAL" {
            return Ok(GOES_ON);
        }
        match self.raising(c, condition)? {
            Raise::To(to) => Ok(to as i32),
            Raise::On => Ok(GOES_ON),
            Raise::Abend(code, why) => self.abends(code, false, &why),
        }
    }

    /// Goes to the label of HANDLE ABEND: that of the current program, or of one of those which
    /// started it by LINK, which the programs after it leave for. Without one the task ends.
    fn abends(&mut self, code: &str, cancels: bool, why: &str) -> Result<i32, Problem> {
        let (depth, to) = match self.exit_for(code, cancels, why)? {
            (depth, Exit::Label(to)) => (depth, to),
            // As the interpreter's `abends`: the level starts again with the program, as XCTL.
            (depth, Exit::Program(name)) => {
                let Some((id, _)) = self.program_named(&name) else {
                    return Err(Problem::Text(format!("not supported: HANDLE ABEND PROGRAM('{name}'), which is not among the sources, after the abend {code}: {why}")));
                };
                let level = self.ctx().cics.levels.iter().rposition(|l| l.depth <= depth).expect("the program is in a level");
                let invoked_by = self.program_of(level);
                let (level_depth, channel) = (self.ctx().cics.levels[level].depth, self.ctx().cics.levels[level].channel);
                self.state_mut().left(level_depth);
                self.state_mut().handles.retain(|h| h.depth < level_depth);
                self.leave_channels(level, channel);
                self.ctx_mut().cics.unwinding = Some(Unwinding { level, then: Then::Transfer(id, Passed::Same, invoked_by, Some(name)) });
                return Ok(LEAVES);
            }
        };
        if depth == self.ctx().callers.len() {
            return Ok(to as i32);
        }
        self.ctx_mut().cics.unwinding = Some(Unwinding { level: 0, then: Then::Label(depth, to) });
        Ok(LEAVES)
    }

    /// Where control goes after the command, if it does not go on after it as it ends.
    fn command(&mut self, c: &Command<Compiled>) -> Done<Option<i32>> {
        match c.command {
            CicsCommand::Link => self.link(c),
            CicsCommand::Xctl => self.transfer(c),
            CicsCommand::Return => {
                self.return_command(c)?;
                Ok(Some(self.comes_back()?))
            }
            CicsCommand::Abend => {
                let code = self.name_in(c, "ABCODE")?.unwrap_or_else(|| "????".into());
                let why = format!("{}: EXEC CICS {}", self.ctx().meta.programs[self.meta.program as usize].name, c.text);
                Ok(Some(self.abends(&code, has(c, "CANCEL"), &why)?))
            }
            CicsCommand::HandleCondition | CicsCommand::IgnoreCondition | CicsCommand::HandleAid | CicsCommand::HandleAbend | CicsCommand::Push | CicsCommand::Pop => {
                self.handle(c)?;
                Ok(None)
            }
            CicsCommand::Assign => {
                self.assigns(c)?;
                Ok(None)
            }
            // The task ends, as by RETURN at link level 0, and CSPG shows the pages (dfhp320).
            CicsCommand::SendPage if has(c, "RELEASE") => {
                let had = self.state().message.is_some();
                self.common_command(c)?;
                Ok((had && self.state().paged.is_some()).then(|| self.ctx_mut().ends_task()))
            }
            CicsCommand::Start => self.starts(c).map(|_| None),
            _ => self.common_command(c).map(|_| None),
        }
    }

    /// READ must not have left undefined what LINK and XCTL pass, as many bytes as LENGTH tells: as the interpreter's `commarea_is_defined`.
    fn commarea_is_defined(&self, c: &Command<Compiled>, commarea: Option<(usize, usize)>) -> Result<(), Problem> {
        if let (Some((at, length)), Some(Value::Area(a))) = (commarea, option(c, "COMMAREA")) {
            if let Some(file) = self.ctx().undefined.left_by_read(at, length) {
                return Err(Problem::Text(cobaltite_runtime::undefined::text(&self.meta.places[*a as usize].name, file)));
            }
        }
        Ok(())
    }

    /// The program which LINK and XCTL start. `None` if the description tells what it did.
    fn program_for(&mut self, c: &Command<Compiled>, commarea: Option<(usize, usize)>) -> Done<Option<usize>> {
        let name = self.name_in(c, "PROGRAM")?.unwrap_or_default();
        match self.program_named(&name) {
            Some((_, false)) => Err(Stop::Problem(Problem::Text(format!("not supported: {} starts {name}, which has nothing of CICS", c.text)))),
            Some((id, true)) => {
                self.ctx().needs_eib(id)?;
                Ok(Some(id))
            }
            None => {
                let called_with = self.called_with();
                if self.ctx_mut().described_link(self.meta.program as usize, &name, commarea, &called_with)? {
                    Ok(None)
                } else {
                    Err(Stop::Raised("PGMIDERR", 1))
                }
            }
        }
    }

    /// LINK: the program starts a new level. The function after the LINK calls it.
    fn link(&mut self, c: &Command<Compiled>) -> Done<Option<i32>> {
        let commarea = self.commarea_in(c)?;
        self.commarea_is_defined(c, commarea)?;
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let Some(id) = self.program_for(c, commarea)? else { return Ok(None) };
        let invoked_by = self.link_level().map_or(String::new(), |l| self.program_of(l));
        let length = i16::from_be_bytes(self.eib_field("EIBCALEN")[..2].try_into().expect("it has two bytes")) as i128;
        let ctx = self.ctx_mut();
        let depth = ctx.callers.len() + 1;
        ctx.push_level(Level::new(depth, Some(self.index), id, invoked_by, length, channel));
        ctx.enters(id, commarea)?;
        Ok(Some(CALLS - id as i32))
    }

    /// XCTL: the programs of the level leave, and it starts again with another one.
    fn transfer(&mut self, c: &Command<Compiled>) -> Done<Option<i32>> {
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let commarea = self.commarea_in(c)?;
        self.commarea_is_defined(c, commarea)?;
        let Some(id) = self.program_for(c, commarea)? else {
            // It does not come back here, but where it would go.
            return Ok(Some(self.comes_back()?));
        };
        let Some(level) = self.link_level() else { return Err(Stop::Problem(Problem::Text("XCTL in a program which CICS did not start".into()))) };
        let invoked_by = self.program_of(level);
        let depth = self.ctx().cics.levels[level].depth;
        self.state_mut().left(depth);
        self.state_mut().handles.retain(|h| h.depth < depth);
        // The channels of the program are gone, but the one which it passes.
        self.leave_channels(level, channel);
        let ctx = self.ctx_mut();
        ctx.cics.levels[level].channel = channel;
        // The one which the program got stays where it is, so that the one before gets what is
        // put into it.
        // A copy could not tell what of it is not known.
        if let Some((at, length)) = commarea.filter(|c| Some(*c) != ctx.cics.levels[level].commarea) {
            ctx.undefined.check_known(at as *const u8, length, "the COMMAREA").map_err(Problem::Text)?;
        }
        let passed = match commarea {
            None => Passed::None,
            Some(c) if Some(c) == ctx.cics.levels[level].commarea => Passed::Same,
            // SAFETY: the COMMAREA, which the program found.
            Some((at, length)) => Passed::Copy(unsafe { bytes(at as *const u8, length as u64) }.into()),
        };
        ctx.cics.unwinding = Some(Unwinding { level, then: Then::Transfer(id, passed, invoked_by, None) });
        Ok(Some(LEAVES))
    }

    /// RETURN, or XCTL of a program which the description tells of: the program which LINK
    /// started is done, and those of its level leave; or the task ends.
    fn comes_back(&mut self) -> Result<i32, Problem> {
        let ctx = self.ctx_mut();
        let Some(level) = ctx.cics.levels.len().checked_sub(1) else { return Err(Problem::Text("the program was not started by CICS".into())) };
        if ctx.cics.levels[level].command.is_none() {
            return Ok(ctx.ends_task());
        }
        ctx.cics.unwinding = Some(Unwinding { level, then: Then::Back });
        Ok(LEAVES)
    }

    /// After the LINK which started the current level, which its programs left: as the
    /// interpreter's `comes_back`, or XCTL starts the level again.
    fn after_link(&mut self) -> Result<i32, Problem> {
        let ctx = self.ctx_mut();
        let top = ctx.cics.levels.len() - 1;
        match ctx.cics.unwinding.take() {
            Some(Unwinding { then: Then::Label(depth, to), .. }) => {
                self.leaves_level();
                let ctx = self.ctx_mut();
                if depth == ctx.callers.len() {
                    return Ok(to as i32);
                }
                ctx.cics.unwinding = Some(Unwinding { level: 0, then: Then::Label(depth, to) });
                return Ok(LEAVES);
            }
            Some(Unwinding { level, then }) if level == top => {
                if matches!(then, Then::Transfer(..)) {
                    return ctx.next_in_level(then);
                }
            }
            Some(further) => {
                ctx.cics.unwinding = Some(further);
                self.leaves_level();
                return Ok(LEAVES);
            }
            None => {}
        }
        self.leaves_level();
        let c = &self.meta.command;
        self.begins(c)?;
        self.ends(c, "NORMAL", 0)?;
        Ok(GOES_ON)
    }

    /// The current level is gone, as the interpreter's `unwind`.
    fn leaves_level(&mut self) {
        let level = self.ctx_mut().pop_level();
        let index = self.ctx().cics.levels.len();
        self.leave_channels(index, None);
        self.eib_number("EIBCALEN", level.length);
        self.state_mut().left(level.depth - 1);
    }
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

    /// Exactly the bytes sent, which can go on past the item (FROM with FROMLENGTH).
    fn sent(&self, a: &u32, at: usize, length: usize) -> Result<(), Problem> {
        let name = &self.meta.places[*a as usize].name;
        let ctx = self.ctx();
        ctx.undefined.check_read(at as *const u8, length, name, &ctx.meta.programs[self.meta.program as usize].unspecified).map_err(Problem::Text)
    }

    fn bytes_mut(&mut self, at: usize, length: usize) -> &mut [u8] {
        // What CICS puts there is not undefined any more, and only that.
        self.ctx_mut().undefined.defines(at as *const u8, length as u64);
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
        let commarea = self.ctx().cics.levels.last().and_then(|l| l.commarea).filter(|c| c.1 > 0);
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

    fn dli_syncs(&mut self, rolls_back: bool) -> Result<(), Problem> {
        self.ctx_mut().dli_sync_point(rolls_back)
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
            if offset < end {
                continue;
            }
            // Exactly the bytes of the fields which are read are sent, not FILLER, as `run` has it.
            self.sent(a, start + offset, size)?;
            let bytes = self.bytes(start + offset, size);
            if bytes.iter().all(|b| *b == 0) {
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
        self.ctx().cics.levels.len().checked_sub(1)
    }

    fn depth(&self) -> usize {
        self.ctx().callers.len()
    }

    fn is_nested(&self) -> bool {
        self.ctx().meta.programs[self.meta.program as usize].parent.is_some()
    }

    fn level_depths(&self) -> Vec<usize> {
        self.ctx().cics.levels.iter().map(|l| l.depth).collect()
    }

    fn program_of(&self, level: usize) -> String {
        self.ctx().meta.programs[self.ctx().cics.levels[level].program].name.clone()
    }

    fn invoked_by(&self, level: usize) -> String {
        self.ctx().cics.levels[level].invoked_by.clone()
    }

    fn program_named(&self, name: &str) -> Option<(usize, bool)> {
        let all = &self.ctx().meta.programs;
        let found = all.iter().position(|p| p.parent.is_none() && p.name.eq_ignore_ascii_case(name))?;
        Some((found, all[found].cics.is_some()))
    }

    fn source_encoding(&self) -> Option<&str> {
        self.ctx().meta.source_encoding.as_deref()
    }

    fn delayed(&self) -> u64 {
        self.ctx().described.as_ref().map_or(0, |d| d.time.delayed.get())
    }

    fn time_now(&self) -> Result<Now, Problem> {
        self.ctx().time_now().map_err(Problem::Text)
    }

    fn current_channel(&self) -> Option<u64> {
        self.ctx().cics.levels.last().and_then(|l| l.channel)
    }

    fn copy_storage(&mut self, size: u128) -> Option<(usize, u64)> {
        self.ctx_mut().task_storage(size, true)
    }

    fn give_back_copy(&mut self, address: u64) {
        self.ctx_mut().give_back(address);
    }
}

/// EXEC CICS: command `index` of [`crate::Meta::cics`], with the function of the program which
/// finds where its places are, and what that gets. Gives [`GOES_ON`], [`LEAVES`], or for LINK
/// [`CALLS`] less the program which it starts: the function calls it, and then
/// [`cbl_cics_linked`].
///
/// # Safety
///
/// `locate` is the function of the program for this command, and `env` what it gets. While the
/// command is executed, the metadata is read through `ctx` and other fields of the context are
/// changed; `locate` gets the context too, and the functions of the runtime which it calls only
/// change the numbers and the frames of calls of functions, or end the run.
#[no_mangle]
pub unsafe extern "C" fn cbl_cics(ctx: *mut Ctx, index: u32, locate: CicsLocate, env: *const u8) -> i32 {
    let all = &(*ctx).meta;
    let meta = &all.cics[index as usize];
    let mut run = Run { ctx, meta, locate, env, index };
    match run.execute() {
        Ok(next) => next,
        Err(p) => (*ctx).fail(&text_of_problem(p)),
    }
}

/// After the program which LINK `index` called came back: [`GOES_ON`] after the LINK,
/// [`LEAVES`] as the programs leave further, or [`CALLS`] less the program which XCTL started
/// in the level instead, which the function calls then, and this again.
///
/// # Safety
///
/// As for [`cbl_cics`], with what the LINK had.
#[no_mangle]
pub unsafe extern "C" fn cbl_cics_linked(ctx: *mut Ctx, index: u32, locate: CicsLocate, env: *const u8) -> i32 {
    let all = &(*ctx).meta;
    let meta = &all.cics[index as usize];
    let mut run = Run { ctx, meta, locate, env, index };
    match run.after_link() {
        Ok(next) => next,
        Err(p) => (*ctx).fail(&text_of_problem(p)),
    }
}

/// After a program which was called came back: [`GOES_ON`], or [`LEAVES`] if the program leaves
/// too, as XCTL, RETURN or an abend want, or the block of its label of HANDLE ABEND.
#[no_mangle]
pub extern "C" fn cbl_unwinding(ctx: &mut Ctx) -> i32 {
    // [MF] CHAIN makes every program which called the chaining program leave.
    if ctx.chain_next.is_some() {
        return LEAVES;
    }
    match ctx.cics.unwinding {
        None => GOES_ON,
        Some(Unwinding { then: Then::Label(depth, to), .. }) if depth == ctx.callers.len() => {
            ctx.cics.unwinding = None;
            to as i32
        }
        Some(_) => LEAVES,
    }
}

/// After the first program, or the one which XCTL started at link level 0, or that of a task
/// which START started, came back, or the programs left as the task ended: [`GOES_ON`] to end the
/// run with its RETURN-CODE, or [`CALLS`] less the program which XCTL started, or of the next
/// task, which `main` calls then, and this again. If the program at link level 0 is not the
/// first one, or the task not the first, the run ends here, with its RETURN-CODE.
///
/// # Safety
///
/// As for [`cbl_cics`].
#[no_mangle]
pub unsafe extern "C" fn cbl_cics_main(ctx: *mut Ctx) -> i32 {
    let next = match (*ctx).cics.unwinding.take() {
        Some(Unwinding { then: then @ Then::Transfer(..), .. }) => (*ctx).next_in_level(then).map(Some),
        Some(Unwinding { then: Then::Label(..), .. }) => unreachable!("the label of HANDLE ABEND is in a program"),
        Some(Unwinding { then: Then::Back, .. }) | None => next_task(ctx),
    };
    let ctx = &mut *ctx;
    match next {
        Ok(Some(next)) => next,
        Ok(None) if ctx.cics.levels.first().is_some_and(|l| l.program != 0) || ctx.cics.state.starts.is_started() => ctx.stops(),
        Ok(None) => GOES_ON,
        Err(p) => ctx.fail(&text_of_problem(p)),
    }
}

/// The task has ended. If START started one which comes after it, that starts, as the
/// interpreter's `next_task`: the programs and the storage of the one before are gone, and its
/// program starts at link level 0. Gives [`CALLS`] less that program, which `main` calls.
///
/// # Safety
///
/// As for [`cbl_cics`].
unsafe fn next_task(ctx: *mut Ctx) -> Result<Option<i32>, Problem> {
    // What the task does when it ends is not that of a command: no place of one is used.
    let all = &(*ctx).meta;
    let start = all.cics.iter().position(|m| m.command.command == CicsCommand::Start);
    let open = || all.cics.iter().position(|m| matches!(m.command.command, CicsCommand::SpoolOpen | CicsCommand::WebSend | CicsCommand::SendPage));
    let Some(index) = start.or_else(open) else { return Ok(None) };
    let meta = &all.cics[index];
    let mut run = Run { ctx, meta, locate: no_places, env: std::ptr::null(), index: index as u32 };
    run.ends_web()?;
    run.no_open_report("the end of the task")?;
    run.cspg_after_task()?;
    // A transaction which the chain request of CSPG named comes next, as those of START do.
    if start.is_none() && !run.state().starts.is_pending() {
        return Ok(None);
    }
    let Some(s) = run.next_started() else { return Ok(None) };
    let program = s.program;
    (*ctx).ends_level_0();
    let channel = run.begins_started(s);
    let ctx = &mut *ctx;
    ctx.cics.levels[0] = Level::new(0, None, program, String::new(), 0, channel);
    ctx.needs_eib(program)?;
    ctx.enters(program, None)?;
    Ok(Some(CALLS - program as i32))
}

/// A sync point of CICS which is not a command of it, as EXEC DLI TERM: no place of a command is
/// used. Without commands of CICS nothing was done which it would commit.
///
/// # Safety
///
/// As for [`cbl_cics`].
pub(crate) unsafe fn cics_commits(ctx: *mut Ctx) {
    let all = &(*ctx).meta;
    let Some(meta) = all.cics.first() else { return };
    let mut run = Run { ctx, meta, locate: no_places, env: std::ptr::null(), index: 0 };
    run.cics_commits();
}

/// The end of the run: CSPG shows what SEND PAGE left for it, as at the end of a task.
///
/// # Safety
///
/// As for [`cbl_cics`].
pub(crate) unsafe fn cics_ends(ctx: *mut Ctx) -> Result<(), String> {
    let all = &(*ctx).meta;
    let Some(meta) = all.cics.first() else { return Ok(()) };
    let mut run = Run { ctx, meta, locate: no_places, env: std::ptr::null(), index: 0 };
    run.cspg_after_task().map_err(text_of_problem)
}

/// The [`CicsLocate`] of what is not a command.
unsafe extern "C" fn no_places(_: *mut Ctx, _: *const u8, _: u32, _: u32, _: *mut *mut u8, _: *mut u64) {
    unreachable!("no place of a command is used")
}

/// STOP RUN, in a run which has START or SEND PAGE: as [`crate::cbl_stop`], or if a task comes
/// after this one, or CSPG has messages, whose chain request can start one, the programs leave, as
/// for RETURN at link level 0, and this comes back.
///
/// # Safety
///
/// As for [`crate::cbl_stop`].
#[no_mangle]
pub unsafe extern "C" fn cbl_stop_task(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64) {
    if !(*ctx).cics.state.starts.is_pending() && (*ctx).cics.state.paged.is_none() {
        crate::cbl_stop(ctx, kind, ptr, len);
    }
    (*ctx).cics.unwinding = Some(Unwinding { level: 0, then: Then::Back });
}

/// What the program of the current level is called with: where the arguments and their lengths
/// are go to `args` and `lens`, and it gives how many there are.
///
/// # Safety
///
/// `args` and `lens` can be written.
#[no_mangle]
pub unsafe extern "C" fn cbl_cics_arguments(ctx: &mut Ctx, args: *mut *mut *mut u8, lens: *mut *mut u64) -> u64 {
    let level = ctx.cics.levels.last_mut().expect("there is a level");
    *args = level.args.as_mut_ptr();
    *lens = level.lens.as_mut_ptr();
    level.args.len() as u64
}

/// Where the GO TOs which ALTER changes go: for each program an array of pointers to them, in
/// the order of the paragraphs, as many as [`crate::ProgramMeta::alters`] says.
///
/// # Safety
///
/// `table` has an array for each program which has some.
#[no_mangle]
pub unsafe extern "C" fn cbl_alters(ctx: &mut Ctx, table: *const *mut i32) {
    ctx.alters(table);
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

/// Program `id` is called with `count` arguments at `ptrs`: what it reads of the EIB which it gets as one of them,
/// `CALL ... USING DFHEIBLK` or `USING EIBTRNID`, has to be known, as the interpreter's `eib_arguments` (see `Program::eib_parameters`
/// in cobaltite-ir).
///
/// # Safety
///
/// `ptrs` has `count` pointers.
#[no_mangle]
pub unsafe extern "C" fn cbl_eib_arguments(ctx: &mut Ctx, id: u32, ptrs: *const *const u8, count: u64) {
    let Some(eib) = ctx.cics.eib else { return };
    let program = &ctx.meta.programs[id as usize];
    let mut failed = None;
    for (k, bytes) in program.eib_parameters.iter().enumerate().take(count as usize) {
        // SAFETY: there are `count` of them.
        let at = unsafe { *ptrs.add(k) };
        let offset = (at as usize).wrapping_sub(eib as usize);
        if bytes.as_ref().is_some_and(Vec::is_empty) || at.is_null() || offset >= EIB_SIZE {
            continue;
        }
        let state = &ctx.cics.state;
        if let Err(p) = eib::through_argument(&program.name, offset, bytes.as_deref(), &state.unknown, state.starts.is_started()) {
            failed = Some(text_of_problem(p));
            break;
        }
    }
    if let Some(text) = failed {
        ctx.fail(&text);
    }
}

/// The EIB, or a part of it, passed BY REFERENCE, at one of the `count` pointers at `ptrs`, by CALL to a routine which
/// is not a program of this run, or by INVOKE to a method (`invoked`), whose name is at `name`: what is read of it
/// there cannot be told, as the interpreter's `eib_outside` (see `eib::outside`).
///
/// # Safety
///
/// `ptrs` has `count` pointers; `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_eib_outside(ctx: &mut Ctx, invoked: bool, name: *const u8, len: u64, is_national: bool, ptrs: *const *const u8, count: u64) {
    let Some(eib) = ctx.cics.eib else { return };
    // SAFETY: there are `count` of them.
    let into = (0..count as usize).map(|k| unsafe { *ptrs.add(k) }).any(|at| !at.is_null() && (at as usize).wrapping_sub(eib as usize) < EIB_SIZE);
    if !into {
        return;
    }
    let name = match invoked {
        true => ctx.name_of_maybe_national(bytes(name, len).to_vec(), is_national, |_| "the name of the method".to_string()).trim_end_matches(' ').to_string(),
        false => crate::programs::name_in(ctx, name, len),
    };
    if let Err(p) = eib::outside(&name, invoked, &ctx.cics.state.unknown) {
        ctx.fail(&text_of_problem(p));
    }
}
