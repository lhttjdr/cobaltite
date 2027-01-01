//! A description of the input, which a compiled program reads from the file that
//! `COBALTITE_INPUT` names, as `cobaltite run --input` does: the date and time, the switches,
//! USE FOR DEBUGGING, the values for ACCEPT, the arguments, the environment, the files, the
//! messages of the communication module, the parameters of the first program, and what programs
//! which are not there do. What it does with them is in `cobaltite-description`, which the
//! interpreter uses too.

use std::path::{Path, PathBuf};

use cobaltite_description::cics::exec::Taken;
use cobaltite_description::given::{self, Calls, Item};
use cobaltite_description::{Call, Description, Does, ItemName, Time, Value};
use cobaltite_mcs::{Configuration, Local, Remote, Started};
use cobaltite_runtime::functions::{now, Now};
use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::Decimal;
use serde::{Deserialize, Serialize};

use crate::communication::System;
use crate::{bytes_mut, Ctx};

/// A description, and how much of it was used.
pub(crate) struct Described {
    pub(crate) description: Description,
    pub(crate) time: Time,
    accepted: usize,
    pub(crate) calls: Calls,
    /// The call of a program which is not there, which goes on.
    call: Option<(String, Call, u32)>,
    /// What that call gives back, until the item of RETURNING has it.
    returned: Option<Value>,
    /// How often each answer to SQL statements was given, and what the statements left behind.
    pub(crate) answers: Vec<usize>,
    pub(crate) sql: cobaltite_description::sql::Session<crate::sql::Spot>,
    /// How much of `cics` the run took.
    pub(crate) taken: Taken,
    /// How much of `ims` the run used.
    pub(crate) dli: cobaltite_description::dli::exec::Counts,
    /// How many values of `keys` the run took.
    pub(crate) typed: cobaltite_description::screens::Typed,
}

/// An item of a program which a description can name, as `cobaltite_ir::Datum` has it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DataMeta {
    pub name: String,
    pub groups: Vec<String>,
    pub address: usize,
    pub size: usize,
    /// In [`crate::Meta::kinds`].
    pub kind: u32,
    pub tables: Vec<(usize, u64)>,
    pub is_group: bool,
    pub redefines: bool,
    pub area: DataArea,
}

/// Where an item is.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum DataArea {
    /// The memory of its program.
    Own,
    /// An EXTERNAL record: which of all.
    External(u32),
    Parameter(u32),
    /// The memory of a program around this one: so many programs further out.
    Outer(u32),
    /// What a program around this one was called with: so many programs further out, and which.
    OuterParameter(u32, u32),
    /// Somewhere which compiled programs do not have.
    Other,
}

/// Why a compiled program does not start with `[opentp1]` in its description when the description
/// is outside the single-process base (S1), which compiled programs execute.
const OPENTP1_NOT_YET: &str = "not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, \
     or DAM/TAM files, which compiled programs do not execute yet; nothing was executed";

fn wrong(text: &str) -> ! {
    eprintln!("{text}");
    std::process::exit(2)
}

/// The description which `COBALTITE_INPUT` names, if it names one, and the message control
/// system: that of the description, or the one which `COBALTITE_MCS` names, as `--mcs` does,
/// with what `COBALTITE_STARTED_BY` or `COBALTITE_STARTED_BY_TERMINAL` tells, as
/// `--started-by` and `--started-by-terminal` do. As `cobaltite run`, a description does not go
/// with arguments or `COBALTITE_DEBUGGING`, which it has itself.
pub(crate) fn read(has_arguments: bool, encoding: Option<&str>) -> (Option<Described>, Option<System>) {
    // As `cobaltite run`: what cannot be used ends the run before it starts.
    let described = std::env::var_os("COBALTITE_INPUT").map(|path| {
        let description = Description::read(&PathBuf::from(path)).unwrap_or_else(|e| wrong(&e.to_string()));
        if has_arguments {
            wrong("With COBALTITE_INPUT the arguments are in that file, so the program cannot be given any.");
        }
        let (calls, answers) = (Calls::new(&description), vec![0; description.sql.len()]);
        let taken = Taken::new(&description);
        let dli = cobaltite_description::dli::exec::Counts::new(&description);
        Described { description, time: Time::default(), accepted: 0, calls, call: None, returned: None, answers, sql: Default::default(), taken, dli, typed: Default::default() }
    });
    let described_one = described.as_ref().and_then(|d| d.description.communication(&now, encoding).unwrap_or_else(|e| wrong(&e)));
    let variable = |name: &str| std::env::var_os(name).map(|v| v.into_string().unwrap_or_else(|v| wrong(&format!("{name} is not Unicode: {v:?}"))));
    let started = match (variable("COBALTITE_STARTED_BY"), variable("COBALTITE_STARTED_BY_TERMINAL")) {
        (Some(_), Some(_)) => wrong("COBALTITE_STARTED_BY and COBALTITE_STARTED_BY_TERMINAL cannot both be there."),
        (Some(names), None) => Some(Started::Queue(cobaltite_mcs::queue_names(&names).unwrap_or_else(|e| wrong(&format!("COBALTITE_STARTED_BY: {e}"))))),
        (None, Some(terminal)) => Some(Started::Terminal(terminal)),
        (None, None) => None,
    };
    let system = match variable("COBALTITE_MCS") {
        Some(_) if described_one.is_some() => wrong("The description of the input has communication already, so COBALTITE_MCS cannot be used."),
        Some(address) if cobaltite_mcs::is_address(&address) => Some(System::Remote(Remote::connect(&address, started).unwrap_or_else(|e| wrong(&e)))),
        Some(file) => {
            let configuration = Configuration::read(Path::new(&file)).unwrap_or_else(|e| wrong(&e.to_string()));
            let moment = cobaltite_description::moment(&now());
            Some(System::Local(Local::new(&configuration, moment, started).unwrap_or_else(|e| wrong(&e))))
        }
        None if started.is_some() => wrong("COBALTITE_STARTED_BY needs COBALTITE_MCS."),
        None => described_one.map(System::Local),
    };
    if described.is_some() && std::env::var_os("COBALTITE_DEBUGGING").is_some() {
        wrong("With COBALTITE_INPUT this is in that file, as debugging = true, so COBALTITE_DEBUGGING cannot be used.");
    }
    (described, system)
}

/// An item as a description can name it.
pub(crate) fn item<'a>(ctx: &'a Ctx, d: &'a DataMeta) -> Item<'a> {
    let parameter = match d.area {
        DataArea::Parameter(n) => Some(n as usize),
        _ => None,
    };
    Item { name: &d.name, groups: &d.groups, address: d.address, size: d.size, kind: ctx.kind(d.kind), tables: &d.tables, is_group: d.is_group, redefines: d.redefines, parameter }
}

pub(crate) fn text_of(w: Wrong) -> String {
    match w {
        Wrong::Text(t) => t,
        Wrong::Fault(f) => cobaltite_runtime::end_of_run::fault_text(&f),
    }
}

impl Ctx {
    fn description(&self) -> Option<&Description> {
        self.described.as_ref().map(|d| &d.description)
    }

    /// The time, which the program asks for: each time a `tick` of the description passes.
    pub(crate) fn time(&self) -> Result<Now, String> {
        match &self.described {
            None => Ok(now()),
            Some(d) => d.time.ask(Some(&d.description), now),
        }
    }

    /// The same, without any time passing by it.
    pub(crate) fn time_now(&self) -> Result<Now, String> {
        match &self.described {
            None => Ok(now()),
            Some(d) => d.time.now(Some(&d.description), now),
        }
    }

    /// What ACCEPT gets from the description. `None` if it reads the standard input.
    pub(crate) fn described_line(&mut self) -> Option<Vec<u8>> {
        let d = self.described.as_mut()?;
        match d.description.accepted_line_in(&mut d.accepted, self.meta.source_encoding.as_deref()) {
            Ok(line) => line,
            Err(text) => self.fail(&text),
        }
    }

    /// Whether the standard input is for the program.
    pub(crate) fn has_operator(&self) -> bool {
        self.description().is_none_or(Description::has_operator)
    }

    /// The arguments are needed: with a description it must have them.
    pub(crate) fn check_arguments(&mut self) {
        if self.description().is_some_and(|d| d.arguments.is_none()) {
            self.fail("the program needs its arguments, but there is no `arguments` in the description of the input");
        }
    }

    /// Whether the description of the input names all files which the program can use.
    pub(crate) fn is_without_other_files(&self) -> bool {
        self.description().is_some_and(|d| !d.has_other_files)
    }

    /// The value of an environment variable which no program has set: that of the
    /// description, if there is one.
    pub(crate) fn variable_outside(&self, name: &[u8]) -> Result<Option<Vec<u8>>, String> {
        let shown = self.shown_os_name(name);
        match self.description() {
            None => cobaltite_runtime::outside::os_variable(name),
            // In the encoding of the source, as a literal (see `Description::variable_in`).
            Some(d) => d.variable_in(&shown, self.meta.source_encoding.as_deref()),
        }
    }

    /// Where the file assigned to `name` is, if the description tells it.
    pub(crate) fn described_file(&mut self, name: &str) -> Option<PathBuf> {
        let file = self.description()?.file(name);
        file.unwrap_or_else(|text| self.fail(&text))
    }

    /// The switches at first: those of the description, if there is one, and else those which
    /// the program was compiled with.
    pub(crate) fn first_switches(&self) -> Vec<Option<bool>> {
        let count = self.meta.switches.len();
        match self.description().map(|d| d.switches.clone()) {
            None => self.meta.switches.iter().map(|&on| Some(on)).collect(),
            Some(None) => vec![None; count],
            Some(Some(all)) => all.into_iter().chain(std::iter::repeat(false)).take(count).map(Some).collect(),
        }
    }

    /// The switch for USE FOR DEBUGGING: that of the description, if there is one.
    pub(crate) fn first_debugging(&self, given: bool) -> Option<bool> {
        match self.description() {
            None => Some(given),
            Some(d) => d.debugging,
        }
    }

    /// Ends the run with `code`, after telling what of the description and of the messages was
    /// not used, as `cobaltite run` does after the program.
    pub(crate) fn exit(&mut self, code: i32) -> ! {
        self.console = None;
        crate::coverage::at_exit(self);
        // The points of behaviour no manual settles which the run reached and accepted, after what the
        // program wrote and before what was not used, as `cobaltite run` tells them
        // (docs/unspecified-behaviour.md): the notices which `cobaltite_description` gave while running.
        let _ = std::io::Write::flush(&mut self.out);
        for (notice, count) in cobaltite_rules::unspecified::take_reached() {
            eprintln!("warning: {} (reached {count} times)", notice.text);
        }
        cobaltite_rules::unspecified::take_told().iter().for_each(|(_, text, count)| eprintln!("warning: {text} (reached {count} times)"));
        cobaltite_description::sql::take_warnings().iter().for_each(|what| eprintln!("warning: {what}"));
        if let Some(d) = &self.described {
            let name = &d.description.name;
            d.description.unused_lines(d.accepted).iter().for_each(|what| eprintln!("{name}: not used: {what}"));
            d.typed.unused(&d.description).iter().for_each(|what| eprintln!("{name}: not used: {what}"));
            d.calls.unused(&d.description).for_each(|what| eprintln!("{name}: not used: {what}"));
            cobaltite_description::sql::unused(&d.description, &d.answers).for_each(|what| eprintln!("{name}: not used: {what}"));
            d.taken.unused(&d.description).iter().for_each(|what| eprintln!("{name}: not used: {what}"));
            d.dli.unused(&d.description).iter().for_each(|what| eprintln!("{name}: not used: {what}"));
        }
        self.mcs.iter().flat_map(|s| s.left()).for_each(|what| eprintln!("not used: {what}"));
        std::process::exit(code)
    }

    /// Ends the run before the first program starts, as `cobaltite run` does when the
    /// description does not go with it: without a place.
    pub(crate) fn not_given(&mut self, text: &str) -> ! {
        self.close_after_failure();
        eprintln!("{text}");
        self.exit(3)
    }

    /// Makes what the first program is called with, as the description tells: as
    /// `main_parameters` of the interpreter.
    fn make_parameters(&mut self) {
        let description = self.described.as_ref().map(|d| d.description.clone());
        // A compiled program executes the single-process base of `[opentp1]`; a description outside
        // it needs a service-program process or host files, so it does not start.
        if description.as_ref().is_some_and(|d| d.opentp1.as_ref().is_some_and(|o| !o.is_single_process())) {
            self.not_given(OPENTP1_NOT_YET);
        }
        // Before anything runs, also for the calls (CHARSET"EBCDIC", HRCDRHCDIR1T).
        if let Some(text) = description.as_ref().and_then(|d| given::texts_in_ebcdic(d).err()) {
            self.not_given(&text);
        }
        // The arguments in the encoding of the source, as the interpreter's `main_parameters` checks them.
        if let Some(text) = description.as_ref().and_then(|d| d.arguments_in(self.meta.source_encoding.as_deref()).err()) {
            self.not_given(&text);
        }
        // See `Program::command_line_linkage` in cobaltite-ir.
        if self.meta.programs[0].command_line_linkage {
            let p = &self.meta.programs[0];
            let elsewhere = p.cics.is_some() || description.as_ref().is_some_and(|d| d.ims.is_some());
            let by_value = |i: usize| p.by_value.get(i).copied().unwrap_or(false);
            let made = given::gets_command_line(description.as_ref(), elsewhere, &p.name, &p.parameters, &by_value, &p.unspecified)
                .and_then(|gets| gets.then(|| given::command_line_parameter(&p.name, &self.changed.line(&self.arguments))).transpose());
            match made {
                Ok(parm) => self.parameters = parm.into_iter().collect(),
                Err(text) => self.not_given(&text),
            }
            return;
        }
        let Some(description) = description else { return };
        if self.meta.programs[0].cics.is_some() {
            match self.start_task(&description) {
                Ok(all) => self.parameters = all,
                Err(text) => self.not_given(&text),
            }
            return;
        }
        if description.ims.is_some() {
            if description.parm.is_some() || !description.parameters.is_empty() {
                self.not_given("a program for IMS gets its PCBs as parameters, so the description has no `parm` or `parameters`");
            }
            // They are the masks of the PCBs: see `cbl_parameters`.
            return;
        }
        let p = &self.meta.programs[0];
        let by_value = |i: usize| p.by_value.get(i).copied().unwrap_or(false);
        let made = match given::given(&description, &p.name, &p.parameters, &by_value, self.meta.source_encoding.as_deref()) {
            Ok(Some(parm)) => Ok(vec![parm]),
            Ok(None) => self.fill_parameters(&description),
            Err(text) => Err(text),
        };
        match made {
            Ok(all) => self.parameters = all,
            Err(text) => self.not_given(&text),
        }
    }

    fn fill_parameters(&self, description: &Description) -> Result<Vec<Vec<u8>>, String> {
        let p = &self.meta.programs[0];
        let items: Vec<Item> = p.data.iter().map(|d| item(self, d)).collect();
        let mut all = Vec::new();
        for (i, given) in description.parameters.iter().enumerate() {
            let record = given::parameter_record(&items, i, given)?;
            let mut bytes = vec![0; items[record].size];
            // A parameter after this one is not there yet.
            let mut area = |_: usize, d: usize| match p.data[d].area {
                DataArea::Parameter(n) if n as usize > i => Err(Wrong::Text(statements::missing_parameter(p.parameters.get(n as usize).unwrap_or(&p.data[d].name)))),
                _ => Ok(0),
            };
            if !given::fill_parameter(i, given, record, &items, &p.name, &mut bytes, &mut area, self.meta.source_encoding.as_deref()).map_err(text_of)?.is_empty() {
                return Err(format!("not supported in compiled programs: `rest = \"unknown\"` for the parameter {}", given.name));
            }
            all.push(bytes);
        }
        Ok(all)
    }

    /// Where argument `n` of the last call of program `id` which has not come back is, if it was
    /// called with it.
    pub(crate) fn argument_of(&self, id: usize, n: usize) -> Option<usize> {
        let &(args, _, count) = self.called_with[id].last()?;
        // SAFETY: the arguments of a call which has not come back.
        (n < count as usize).then(|| unsafe { *(args as *const *const u8).add(n) } as usize)
    }

    /// Where an item is which the description names, of program `caller`, which was called
    /// with `called_with`, or of one around it; and its description.
    pub(crate) fn described_item(&self, caller: usize, name: &ItemName, called_with: &[(usize, usize)]) -> Result<(std::ops::Range<usize>, u32), String> {
        let ids: Vec<usize> = std::iter::successors(Some(caller), |&i| self.meta.programs[i].parent.map(|p| p as usize)).collect();
        let all: Vec<Vec<Item>> = ids.iter().map(|&id| self.meta.programs[id].data.iter().map(|d| item(self, d)).collect()).collect();
        let mut area = |inside: usize, i: usize| -> Result<usize, Wrong> {
            let p = &self.meta.programs[ids[inside]];
            let d = &p.data[i];
            match d.area {
                DataArea::Own => {
                    // What each call has of its own is where its last call which has not come back
                    // has it, as the interpreter's `area_at`.
                    let id = ids[inside];
                    let is_local = p.local.iter().any(|&(start, end)| (start..end).contains(&(d.address as u64)));
                    match self.activations[id].last().filter(|_| is_local) {
                        Some(a) => Ok((a.as_ptr() as usize).wrapping_sub(p.own_span().start)),
                        None => Ok(self.memories[id] as usize),
                    }
                }
                DataArea::External(g) => Ok(self.externals[g as usize] as usize),
                DataArea::Parameter(n) => {
                    // Of a program around the one which calls: its last call which has not come
                    // back, as the interpreter's `parameter` finds it.
                    let argument = match inside {
                        0 => called_with.get(n as usize).map(|&(ptr, _)| ptr),
                        _ => self.argument_of(ids[inside], n as usize),
                    };
                    // One more is the item of RETURNING (`cobaltite_ir::Program::returning_storage`).
                    let name = p.parameters.get(n as usize).unwrap_or(&d.name);
                    match argument {
                        Some(ptr) if ptr == &crate::pointers::cbl_gone as *const u8 as usize => Err(Wrong::Text(cobaltite_runtime::pointer::storage_gone(name))),
                        Some(ptr) if ptr != 0 => Ok(ptr),
                        _ => Err(Wrong::Text(statements::missing_parameter(name))),
                    }
                }
                DataArea::Outer(_) | DataArea::OuterParameter(..) | DataArea::Other => Err(Wrong::Text(format!("not supported when compiling: {} in the description of the input, whose storage compiled programs do not have", d.name))),
            }
        };
        let program = &self.meta.programs[caller].name;
        let (inside, i, range) = given::find(&all, program, name, &mut area).map_err(text_of)?;
        Ok((range, self.meta.programs[ids[inside]].data[i].kind))
    }
}

/// How many parameters the first program is called with, as the description tells, which it
/// makes. [`cbl_parameter_addresses`] and [`cbl_parameter_lengths`] tell then where they are.
/// This is the last which can fail before the first program is entered: from here on an error is one of the run (design/exit-status.md).
#[no_mangle]
pub extern "C" fn cbl_parameters(ctx: &mut Ctx) -> u64 {
    let count = first_parameters(ctx);
    let first = &ctx.meta.programs[0];
    cobaltite_runtime::end_of_run::enters(&first.rules, first.windows);
    count
}

fn first_parameters(ctx: &mut Ctx) -> u64 {
    if let Err(text) = ctx.prepare_cics() {
        ctx.not_given(&text);
    }
    if let Err(text) = ctx.prepare_dli() {
        ctx.not_given(&text);
    }
    ctx.prepare_mq_refused();
    ctx.prepare_opentp1_refused();
    ctx.prepare_opentp1();
    ctx.prepare_mq_open();
    if let Err(text) = ctx.first_needs_cics() {
        ctx.fail(&text);
    }
    ctx.make_parameters();
    ctx.addresses = ctx.parameters.iter_mut().map(|p| p.as_mut_ptr()).collect();
    ctx.lengths = ctx.parameters.iter().map(|p| p.len() as u64).collect();
    // A program for IMS gets the PCBs.
    if ctx.meta.programs[0].cics.is_none() && ctx.dli.is_on() {
        match ctx.pcb_parameters() {
            Ok(pcbs) => (ctx.addresses, ctx.lengths) = pcbs.into_iter().unzip(),
            Err(text) => ctx.not_given(&text),
        }
        return ctx.addresses.len() as u64;
    }
    // DFHCOMMAREA of a program for CICS, which can be shorter than its record, or not there.
    match ctx.cics.first {
        Some(Some(length)) => {
            ctx.lengths[0] = length as u64;
            ctx.cics.levels[0].commarea = Some((ctx.addresses[0] as usize, length));
        }
        Some(None) => {
            ctx.addresses[0] = std::ptr::null_mut();
            ctx.lengths[0] = 0;
        }
        None => {}
    }
    ctx.parameters.len() as u64
}

#[no_mangle]
pub extern "C" fn cbl_parameter_addresses(ctx: &mut Ctx) -> *mut *mut u8 {
    ctx.addresses.as_mut_ptr()
}

#[no_mangle]
pub extern "C" fn cbl_parameter_lengths(ctx: &mut Ctx) -> *mut u64 {
    ctx.lengths.as_mut_ptr()
}

/// Where the memory of each program is, and each of the `count` EXTERNAL records, for the
/// items which a description names.
#[no_mangle]
pub unsafe extern "C" fn cbl_memories(ctx: &mut Ctx, programs: *const *mut u8, externals: *const *mut u8, count: u64) {
    ctx.memories = std::slice::from_raw_parts(programs, ctx.meta.programs.len()).to_vec();
    ctx.externals = if count == 0 { Vec::new() } else { std::slice::from_raw_parts(externals, count as usize).to_vec() };
    if let Some(first) = ctx.meta.programs.first() {
        ctx.undefined.marks.mark_unset(ctx.memories[0] as usize, first.unset.iter().map(|&(a, b)| a as usize..b as usize));
    }
    // Those of the programs which were loaded before their places were known: the one which runs first.
    for (p, _) in ctx.meta.programs.iter().zip(&ctx.loaded).filter(|(_, is_loaded)| **is_loaded) {
        for (g, _, size, start) in &p.externals {
            crate::programs::start_external(ctx.externals[*g as usize], *size, start);
        }
    }
}

/// How a CALL takes what the program gives back: as [`given::Returning`].
pub const RETURNS_NONE: u32 = 0;
pub const RETURNS_NOTHING: u32 = 1;
pub const RETURNS_ITEM: u32 = 2;

/// A CALL in program `caller` of the program whose name is at `name`, which is not there.
/// Gives whether the description tells what it does and that it can be called: then the
/// program finds the arguments and calls [`cbl_described_call`]. `returning` is
/// [`RETURNS_NONE`] or one of the others, with the name of the item in [`crate::Meta::texts`].
#[no_mangle]
pub unsafe extern "C" fn cbl_described(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, returning: u32, returning_name: u32) -> bool {
    let name = crate::programs::name_in(ctx, name, len);
    // The last which is asked about a name that no program has, with ON EXCEPTION and without.
    if let Some(text) = ctx.lacks_routine(caller, &name, "CALL") {
        ctx.fail(&text);
    }
    let has_case = ctx.meta.programs[caller as usize].rules.program_names.has_case();
    // Only a CALL with RETURNING has a name there.
    let returning_name = if returning == RETURNS_ITEM { ctx.meta.texts[returning_name as usize].clone() } else { String::new() };
    let how = match returning {
        RETURNS_NONE => given::Returning::None,
        RETURNS_NOTHING => given::Returning::Nothing,
        _ => given::Returning::Item(&returning_name),
    };
    let Some(d) = ctx.described.as_mut() else { return false };
    let call = d.calls.next(&d.description, &name, has_case).cloned();
    let call = call.and_then(|call| given::check_returning(&name, &call.does, how).map(|_| call));
    match call {
        Err(text) => ctx.fail(&text),
        Ok(call) if matches!(call.does, Does::IsMissing) => false,
        Ok(call) => {
            d.call = Some((name, call, returning));
            true
        }
    }
}

/// A CALL which the description tells, after [`cbl_described`]: the arguments BY REFERENCE
/// (`count` of them, as pointers and lengths), what the program which calls was called with,
/// and its RETURN-CODE. The item of RETURNING gets its value after that, by [`cbl_described_given`], as what is set here can be
/// a subscript of it.
#[no_mangle]
pub unsafe extern "C" fn cbl_described_call(
    ctx: &mut Ctx,
    caller: u32,
    ptrs: *const *mut u8,
    lens: *const u64,
    count: u64,
    args: *const *mut u8,
    arg_lens: *const u64,
    arg_count: u64,
    code: *mut u8,
    code_len: u64,
    code_kind: u32,
) {
    let (name, call, how) = ctx.described.as_mut().and_then(|d| d.call.take()).expect("cbl_described came before");
    let Does::Returns { sets, return_code, returns } = &call.does else { unreachable!("it can be called") };
    let reached: Vec<_> = (0..count as usize).map(|i| *ptrs.add(i) as usize..*ptrs.add(i) as usize + *lens.add(i) as usize).collect();
    let called_with: Vec<(usize, usize)> = (0..arg_count as usize).map(|i| (*args.add(i) as usize, *arg_lens.add(i) as usize)).collect();
    for (item_name, value) in sets {
        let (range, kind) = match ctx.described_item(caller as usize, item_name, &called_with) {
            Ok(found) => found,
            Err(text) => ctx.fail(&text),
        };
        if !reached.iter().any(|r| r.start <= range.start && range.end <= r.end) {
            ctx.fail(&given::cannot_set(&name, item_name));
        }
        let kind = ctx.kind(kind).clone();
        // Undefined ones lost their marks before the CALL, as it is within an argument BY REFERENCE (`undefined::call_forgotten_before`).
        ctx.undefined.knows(range.start as *const u8, range.len() as u64);
        // SAFETY: it is within an argument BY REFERENCE.
        let target = bytes_mut(range.start as *mut u8, range.len() as u64);
        if let Err(w) = given::give_in(&item_name.text, &kind, target, value, ctx.meta.source_encoding.as_deref()) {
            ctx.fail(&text_of(w));
        }
    }
    if how == RETURNS_NONE {
        let kind = ctx.kind(code_kind).clone();
        ctx.undefined.defines(code, code_len);
        ctx.has_given_code[caller as usize] = true;
        if let Err(w) = given::give("RETURN-CODE", &kind, bytes_mut(code, code_len), &Value::Number(return_code.unwrap_or(Decimal::new(0, 0)))) {
            ctx.fail(&text_of(w));
        }
    }
    let returned = if how == RETURNS_ITEM { returns.clone() } else { None };
    ctx.described.as_mut().expect("cbl_described came before").returned = returned;
}

/// What the program of [`cbl_described_call`] gives back, for the item of RETURNING of the CALL.
#[no_mangle]
pub unsafe extern "C" fn cbl_described_given(ctx: &mut Ctx, to: *mut u8, len: u64, kind: u32, name: u32) {
    let Some(value) = ctx.described.as_mut().and_then(|d| d.returned.take()) else { return };
    let kind = ctx.kind(kind).clone();
    // SAFETY: the item of the program which calls.
    let target = bytes_mut(to, len);
    ctx.undefined.defines(to, len);
    if let Err(w) = given::give_in(&ctx.meta.texts[name as usize], &kind, target, &value, ctx.meta.source_encoding.as_deref()) {
        ctx.fail(&text_of(w));
    }
}
