//! Executes the intermediate representation of `cobaltite-ir` directly.
//!
//! This is the reference for what programs do: compiled code has to give the
//! same results. Subscripts and reference modification are always checked,
//! and so are numbers when they are used.

mod cics;
mod communication;
mod described;
mod dli;
mod entries;
mod testing;
pub use testing::{run_entries, run_entries_counted, Came, Called};
mod exceptions;
pub use cobaltite_description as description;
mod files;
mod sorting;
mod functions;
mod letters;
mod library;
mod markup;
mod memory;
use memory::RETURNING;
pub use memory::{named, statement_of, Below, Flow, Named, OfItem, Reached, ReportPlaces, Unlisted, Used};
mod mq;
mod opentp1;
mod objects;
mod outside;
mod pointers;
mod screens;
mod sql;
mod strings;
mod unknown;
mod unspecified;
pub use unspecified::reached;

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, Mutex};
use std::io::{self, BufRead, Write};
use std::ops::Range;

use cobaltite_ir::{
    CallLetters,
    Area, Argument, Block, BlockId, ByValue, Condition, Cut, Declarative, End, External, Expression, Operand, Operation, Operator, Place, Part, Position, Precision, ProcedureId,
    Half, Passing, Program, Returning, Rules, Store, LAST_SWITCH,
};
use cobaltite_rules::PerformsLeft;
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::performs::{no_room_for_call, too_deep, Ends, KeptFrames, KeptMarks, MOST_FOR_CALLS, MOST_PERFORMS};
use cobaltite_runtime::statements::{self, Unchecked};
use cobaltite_ir::arithmetic::{self, Evaluated, Numbers, Ordered};
use cobaltite_ir::checks::{self, Moment};
use cobaltite_ir::undefined;
use cobaltite_runtime::undefined::Register;
use cobaltite_ir::when::first_at_turn;

use crate::exceptions::{Exception, Exceptions};
use cobaltite_runtime::{
    class_test, compare_for, Collation, compare_floating, figurative_bytes, may_be_between, move_to, nearest_to_zero, Arithmetic, Decimal,
    Exact, Fault, Figurative, Float, Form, Forty, Kind, Source,
};

pub use cobaltite_description::moment;
pub use described::Described;
use pointers::Callable;
pub use cobaltite_runtime::screen::{Terminal, Waited};
use cobaltite_description::screens::Screens;
pub use sql::Statement;

/// Why a program did not come to its end.
#[derive(Debug)]
pub enum Failure {
    /// Something which a program did wrong; `program` is its index.
    Program { program: usize, position: Position, text: String },
    /// The description of the input does not fit the programs. Nothing was
    /// executed.
    Input(String),
    /// What it displays could not be written.
    Output(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Failure::Program { position, text, .. } => write!(f, "{}:{}: {text}", position.line, position.column),
            Failure::Input(text) => write!(f, "{text}"),
            Failure::Output(e) => write!(f, "{e}"),
        }
    }
}

impl Failure {
    /// The number which the system gets of a run which ends so: 255 for a run-time error of Micro Focus, 32 on Windows, and 3 for
    /// everything else (design/exit-status.md). It is asked for on the thread of the run, before another one starts.
    pub fn status(&self) -> i32 {
        use cobaltite_runtime::end_of_run;
        match self {
            Failure::Input(_) => end_of_run::OURS,
            Failure::Program { text, .. } => end_of_run::status(text),
            Failure::Output(e) => end_of_run::status(&end_of_run::io_text(e)),
        }
    }

    /// The code of the point of behaviour no manual settles which the run refused, if it ended so:
    /// the text has the refusal of the resolver (docs/unspecified-behaviour.md), as
    /// [`Refusal::with`](cobaltite_rules::unspecified::Refusal::with) made it. `run --json` gives it as
    /// `failure.id`.
    pub fn id(&self) -> Option<&'static str> {
        let text = match self {
            Failure::Program { text, .. } | Failure::Input(text) => text.clone(),
            // A pipe which the end of the run closed (UFI020).
            Failure::Output(e) => e.to_string(),
        };
        cobaltite_rules::unspecified::registry().named_in(&text).map(|p| p.code.as_str())
    }
}

/// What programs have around them, besides files.
pub struct World<'a> {
    /// For ACCEPT.
    pub input: &'a mut dyn BufRead,
    /// For DISPLAY.
    pub out: &'a mut dyn Write,
    /// For DISPLAY UPON SYSERR.
    pub errors: &'a mut dyn Write,
    pub now: &'a dyn Fn() -> Now,
    /// What switches are at first, such as UPSI-0 and those after it. The others
    /// are off. A description has its own.
    pub switches: Vec<bool>,
    /// What the program was called with. A description has its own.
    pub arguments: Vec<String>,
    /// What the statements of the communication module are for. Programs which
    /// have a CD need one.
    pub mcs: Option<&'a mut dyn cobaltite_mcs::Control>,
    /// The switch for USE FOR DEBUGGING: COB_SET_DEBUG of GnuCOBOL, and DEBUG of IBM. A
    /// description has its own.
    pub debugging: bool,
    /// With this, `input` and `now` are only for what it leaves to them.
    pub described: Option<&'a mut Described>,
    /// For ACCEPT and DISPLAY on the screen. With `keys` in a description it is not used.
    pub terminal: Option<&'a mut dyn Terminal>,
}

/// The time of this computer.
pub use cobaltite_runtime::functions::now;

/// Executes the first program, without any input. See [`run_in`].
pub fn run(programs: &[Program], out: &mut dyn Write, errors: &mut dyn Write) -> Result<i32, Failure> {
    run_in(programs, World { input: &mut io::empty(), out, errors, now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None })
}

/// Executes the first program, which can call the others. Gives the
/// RETURN-CODE. With EXEC SQL in one of them nothing is executed without a
/// description.
pub fn run_in<'a>(programs: &'a [Program], world: World<'a>) -> Result<i32, Failure> {
    let mut m = start(programs, world)?;
    let result = m.run();
    m.finish(result)
}

/// What coverage counted, for each program: how often each of its [`probes`](cobaltite_ir::Program::probes)
/// was reached, and for each of its [`decisions`](cobaltite_ir::Program::decisions) how often each
/// vector of what its simple conditions gave (`None` where one was not evaluated) came with each outcome.
#[derive(Clone, Debug, Default)]
pub struct Coverage {
    pub counts: Vec<Vec<u64>>,
    pub vectors: Vec<std::collections::BTreeMap<(usize, Vec<Option<bool>>, bool), u64>>,
}

impl Coverage {
    /// Makes room for the counts of these programs, keeping what was counted.
    pub(crate) fn fit(&mut self, programs: &[Program]) {
        self.counts.resize(programs.len(), Vec::new());
        self.vectors.resize(programs.len(), Default::default());
        for (c, p) in self.counts.iter_mut().zip(programs) {
            c.resize(p.probes.len(), 0);
        }
    }
}

/// As [`run_in`], counting coverage, added to what `coverage` has. The programs have to be lowered
/// with [`coverage`](cobaltite_ir::Options::coverage).
pub fn run_counted<'a>(programs: &'a [Program], world: World<'a>, coverage: &'a mut Coverage) -> Result<i32, Failure> {
    coverage.fit(programs);
    let mut m = start(programs, world)?;
    m.coverage = Some(coverage);
    let result = m.run();
    m.finish(result)
}
/// As [`run_counted`], with the counts in a shared place, which another thread may read and clear while
/// the program runs (`cobaltite coverage dump`).
pub fn run_counted_shared<'a>(programs: &'a [Program], world: World<'a>, coverage: &Arc<Mutex<Coverage>>) -> Result<i32, Failure> {
    {
        let mut c = coverage.lock().unwrap();
        c.counts.resize(programs.len(), Vec::new());
        c.vectors.resize(programs.len(), Default::default());
        for (counts, p) in c.counts.iter_mut().zip(programs) {
            counts.resize(p.probes.len(), 0);
        }
    }
    let mut m = start(programs, world)?;
    m.coverage_shared = Some(coverage.clone());
    let result = m.run();
    m.finish(result)
}


/// As [`run_in`], recording what each statement read and wrote (design/flow-trace.md). `reports` is of each program, or empty for programs
/// without reports.
pub fn run_recording<'a>(programs: &'a [Program], world: World<'a>, reports: Vec<ReportPlaces>, flow: &mut Flow) -> Result<i32, Failure> {
    let mut m = start(programs, world)?;
    m.memory.record(programs, reports);
    let result = m.run();
    *flow = m.memory.recorded();
    m.finish(result)
}

/// Whether something else than a program can answer a CALL of this name in a run of the program: for `cobaltite_ir::open_letters` and
/// `cobaltite_ir::shared_names`.
pub fn can_answer(program: &Program, name: &str) -> bool {
    description::given::can_answer(program.library, program.oracle.is_some(), name)
}

/// What a run of these programs refuses before the first statement because of the programs alone, whichever of them starts
/// it, for `cobaltite check --for run`: for each the index of the program, the position and why. A run ends with the first.
pub fn refused(programs: &[Program]) -> Vec<(usize, Position, String)> {
    let mut out = Vec::new();
    // The calling and the called program have the same CHARSET (prnals 8.11 of Server Express 2.0).
    for (i, p) in programs.iter().enumerate().filter(|(_, p)| p.ebcdic != programs[0].ebcdic) {
        let text = format!("{} and {} have different characters, CHARSET\"EBCDIC\" and CHARSET\"ASCII\", which programs of the same run cannot", programs[0].name, p.name);
        out.push((i, Position::default(), text));
    }
    out.extend(undefined::refused_calls(programs));
    out.extend(cobaltite_ir::externals::refused_records(programs));
    // [MF] A group with a pointer given to a program with the name of a call of IBM MQ (HRCDRHCDIR92).
    out.extend(cobaltite_ir::untold_arguments(programs));
    // [MF] The call conventions of a CALL and of what it calls (HRLHLHPDF804, HHMXCHMIXL19).
    out.extend(cobaltite_ir::refused_calls(programs, &description::services::refused_with_1024, &can_answer, &description::services::is_routine));
    // [MF] What the page of a routine of the library does not have (HRCLRHCALL53 and others). A run leaves out those which
    // the description of its input answers.
    out.extend(cobaltite_ir::library::refused_routines(programs).into_iter().map(|r| (r.program, r.position, r.text)));
    // [MF] CHAIN in a run with CICS, EXTERNAL data or files, or EXEC SQL (D2).
    out.extend(cobaltite_ir::chains::refused(programs));
    out
}

/// The machine for the first program, which is loaded, with the parameters of its PROCEDURE
/// DIVISION, before it is executed.
fn start<'a>(programs: &'a [Program], world: World<'a>) -> Result<Machine<'a>, Failure> {
    let World { input, out, errors, now, switches, arguments, debugging, mcs, described, terminal } = world;
    unspecified::begin();
    cobaltite_runtime::end_of_run::begins();
    let terminal = terminal.map(|t| -> &mut dyn Terminal { t });
    // It does not have to live as long as the world lets it.
    let mcs = mcs.map(|m| -> &mut dyn cobaltite_mcs::Control { m });
    // [MF] The run-time configuration file, before anything else (HRRTRHRTCF01).
    if let Some(first) = programs.first().filter(|p| p.rules.reads_configuration) {
        // NATIVE-FLOATING-POINT of each program decides whether MAINFRAME_FLOATING_POINT counts for it (HRCDRHCDIRBD).
        let native = cobaltite_runtime::configuration::NativeFloats::of(programs.iter().map(|p| p.native_floating_point));
        cobaltite_runtime::configuration::start(first.windows, first.configuration_edition, native, &first.unspecified).map_err(Failure::Input)?;
        // [MF] A format of the file handler configuration file which is not done here: a run with a statement which opens such a file is refused
        // before anything runs (HRFLRHEXFH15 for indexed files, GUID-D5474B13 for all; `cobaltite_runtime::handler`).
        // Of several, that with the first name, as compiled programs tell (`cbl_start` of cobaltite-native).
        use cobaltite_runtime::handler::FileKind;
        let handler = cobaltite_runtime::handler::current();
        let (all, parents): (Vec<_>, Vec<_>) = programs.iter().map(|p| (p, p.parent)).unzip();
        let refused = cobaltite_ir::handled_files(&all, &parents)
            .into_iter()
            .filter_map(|f| {
                let (name, policy) = (&programs[f.program].files[f.file].name, &programs[f.program].unspecified);
                let key_check = || handler.refused_key_check(name, f.key_check, policy);
                let of_indexed = || (f.kind == FileKind::Indexed).then(|| handler.refused_open(name, f.directive, policy).or_else(key_check)).flatten();
                handler.refused_interop(name, f.kind, policy).or_else(of_indexed).map(|text| (name.clone(), text))
            })
            .min();
        if let Some((_, text)) = refused {
            return Err(Failure::Input(text));
        }
    }
    // [MF] The module which converts the file statuses with COBFSTATCONV is not called (HRCDRHCDIR1W).
    let environment = described.as_ref().map(|d| &d.description.environment);
    cobaltite_runtime::outside::refuse_status_converter(converts_file_status(programs), environment).map_err(Failure::Input)?;
    if mcs.is_none() {
        let mut all = programs.iter().enumerate().flat_map(|(i, p)| p.communications.iter().map(move |c| (i, c)));
        if let Some((program, c)) = all.next() {
            return Err(Failure::Program { program, position: c.position.clone(), text: communication::needs_system(c) });
        }
    }
    if described.is_none() {
        for (program, p) in programs.iter().enumerate() {
            if let Some(b) = p.blocks.iter().find(|b| matches!(b.end, End::Cics { .. })) {
                let text = "EXEC CICS is only executed with a description of the input, which has what it gives".into();
                return Err(Failure::Program { program, position: b.end_position.clone(), text });
            }
            if let Some(b) = p.blocks.iter().find(|b| matches!(b.end, End::Dli { .. })) {
                let text = "EXEC DLI is only executed with a description of the input, which has what IMS gives".into();
                return Err(Failure::Program { program, position: b.end_position.clone(), text });
            }
        }
        for (program, p) in programs.iter().enumerate() {
            let mut all = p.blocks.iter().flat_map(|b| &b.operations);
            if let Some((_, position)) = all.find(|(o, _)| matches!(o, Operation::Sql(_))) {
                let text = "EXEC SQL is only executed with a description of the input, which has what it gives".into();
                return Err(Failure::Program { program, position: position.clone(), text });
            }
        }
    }
    let is_answered = |program: usize, position: &Position, text: &str| {
        let Some(d) = &described else { return false };
        let has_case = programs[program].rules.program_names.has_case();
        let mut all = cobaltite_ir::library::refused_routines(programs).into_iter();
        all.any(|r| r.program == program && r.position == *position && r.text == text && description::given::tells_of(&d.description, &r.name, has_case))
    };
    if let Some((program, position, text)) = refused(programs).into_iter().find(|(program, position, text)| !is_answered(*program, position, text)) {
        return Err(Failure::Program { program, position, text });
    }
    cobaltite_runtime::charset::set(if programs.first().is_some_and(|p| p.ebcdic) { cobaltite_runtime::charset::Charset::Ebcdic } else { cobaltite_runtime::charset::Charset::Ascii });
    cobaltite_runtime::set_invalid_zoned(programs.first().map_or(cobaltite_rules::InvalidZoned::Error, |p| p.rules.invalid_zoned));
    cobaltite_runtime::set_zoned_moves(programs.first().map_or(cobaltite_rules::ZonedMoves::ByValue, |p| p.rules.zoned_moves));
    // [GC] What `.` and `,` are in characters which are moved to a number.
    cobaltite_runtime::set_commas(programs.iter().map(|p| p.comma_is_point).collect());
    cobaltite_runtime::set_signs_of_zero(programs.iter().map(|p| p.rules.sign_of_zero).collect());
    cobaltite_runtime::set_first_value_untold(programs.iter().map(|p| p.first_value_untold).collect());
    // [MF] What reading an item of COMP"UNPACKED" with other bytes says (UDI016) is decided with this policy.
    cobaltite_runtime::set_unspecified(programs.iter().map(|p| p.unspecified.clone()).collect());
    // [MF] The digits of characters.
    cobaltite_runtime::set_micro_focus_numbers(programs.first().is_some_and(|p| p.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus));
    // A packed item with an unused half byte which is not zero.
    cobaltite_runtime::set_unused_half(programs.first().map_or(cobaltite_runtime::UnusedHalf::NotTold, |p| p.unused_half));
    cobaltite_runtime::set_cuts_digits(programs.first().is_none_or(|p| p.rules.cuts_digits()));
    cobaltite_runtime::set_nearest_floats(programs.first().is_some_and(|p| p.rules.rounds_moved_floats));
    cobaltite_runtime::set_spaces_zero(false);
    if !matches!(programs.first().map(|p| &p.unit), None | Some(cobaltite_ir::Unit::Program)) {
        let text = format!("{} is not a program, and a run starts with the first program", programs[0].name);
        return Err(Failure::Program { program: 0, position: Position::default(), text });
    }
    let mut m = machine(programs, World { input, out, errors, now, switches: Vec::new(), arguments, debugging, mcs, described, terminal });
    m.set_switches(switches);
    // [MF] A run starts with the system exception handler of the class library.
    cobaltite_runtime::objects::set_own_system_handler(false);
    m.set_debugging(debugging);
    m.started = m.time_now().ok();
    m.prepare_cics().map_err(|p| match p {
        Problem::Text(text) => Failure::Input(text),
        p => p.at(0, &Position::default()),
    })?;
    m.prepare_dli().map_err(|p| match p {
        Problem::Text(text) => Failure::Input(text),
        p => p.at(0, &Position::default()),
    })?;
    let refused = m.described.as_ref().filter(|d| d.description.mq.is_some()).and_then(|d| {
        let calls: Vec<&str> = d.description.calls.iter().map(|c| c.program.as_str()).collect();
        mq::refused_call(programs, &calls)
    });
    let refused = refused.or_else(|| {
        let d = m.described.as_ref().filter(|d| d.description.opentp1.is_some())?;
        let calls: Vec<&str> = d.description.calls.iter().map(|c| c.program.as_str()).collect();
        opentp1::refused_call(programs, d.description.opentp1.as_ref().expect("it is there"), &calls)
            // [MF] CHAIN beside the process of OpenTP1, which no page tells of.
            .or_else(|| cobaltite_ir::chains::refused_with_opentp1(programs))
    });
    if let Some((program, position, text)) = refused {
        return Err(Failure::Program { program, position, text });
    }
    m.prepare_opentp1().map_err(Failure::Input)?;
    m.prepare_mq().map_err(|p| match p {
        Problem::Text(text) => Failure::Input(text),
        p => p.at(0, &Position::default()),
    })?;
    // What CICS has is before the storage of the first program.
    m.current.base = m.memory.len();
    m.current.local = m.current.base;
    m.load(0).map_err(|p| p.at(0, &Position::default()))?;
    if let Some(r) = programs[0].returned_by_header() {
        let text = format!("{} gives back {r} with RETURNING, so it has to be called by another program", programs[0].name);
        return Err(Failure::Program { program: 0, position: Position::default(), text });
    }
    if let Some(p) = programs[0].any_lengths.first() {
        let name = programs[0].parameter_name(p.number);
        let text = format!("{} has the parameter {name} with ANY LENGTH, so it has to be called by another program (HRLHLHPDF403)", programs[0].name);
        return Err(Failure::Program { program: 0, position: p.position.clone(), text });
    }
    // [MF] The status which GOBACK cannot give (HRLHLHPDFC06, UCA041).
    if let Some(e) = programs[0].as_first.refused.first() {
        return Err(Failure::Program { program: 0, position: e.position.clone(), text: e.text.clone() });
    }
    m.main_parameters()?;
    let given = m.current.parameters.iter().filter(|p| p.is_some()).count();
    if let Err(text) = cobaltite_ir::check_main_program(&programs[0], given) {
        return Err(Failure::Program { program: 0, position: Position::default(), text });
    }
    Ok(m)
}

/// [MF] The first program which was compiled with COBFSTATCONV.
fn converts_file_status(programs: &[Program]) -> Option<&str> {
    programs.iter().find(|p| p.converts_file_status).map(|p| p.name.as_str())
}

/// A machine in which nothing is loaded yet.
fn machine<'a>(programs: &'a [Program], world: World<'a>) -> Machine<'a> {
    let World { input, out, errors, now, arguments, mcs, described, terminal, .. } = world;
    let terminal = terminal.map(|t| -> &mut dyn Terminal { t });
    let mcs = mcs.map(|m| -> &mut dyn cobaltite_mcs::Control { m });
    let loaded = programs.iter().map(|_| None).collect();
    // The first program is started by its own name.
    let there_by = programs.iter().enumerate().map(|(i, _)| (i == 0).then_some(ByName::Own)).collect();
    let current = Frame { program: 0, base: 0, parameters: Vec::new(), returning: None, performs: Vec::new(), ends: Ends::default(), then: 0, declarative: None, copies: Vec::new(), object: None, local: 0, saved: KeptFrames::default(), again: None, given_null: Vec::new(), omitted_values: Vec::new(), first_returned: None, held: Vec::new(), invoke_held: Vec::new(), has_given_code: false, altered: None };
    let chain_buffer = 0..0;
    let outcome = Outcome::Succeeded;
    let (memory, callers) = (Default::default(), Vec::new());
    let (started, random) = (None, Cell::new(0));
    let declared = None;
    let (exceptions, asks_exceptions) = (Exceptions::default(), programs.iter().any(|p| p.asks_exceptions));
    let addresses: RefCell<pointers::Addresses> = Default::default();
    addresses.borrow_mut().set_pointer_size(cobaltite_ir::pointer_size(programs.iter()));
    Machine { late_shares: Vec::new(), exceptions, asks_exceptions, programs, memory, loaded, there_by, files: Vec::new(), externals: Vec::new(), current, callers, looks: Default::default(), had_undefined: false, chain_buffer, for_calls: 0, outcome, is_area_kept: false, declared, input, out, errors, now, switches: [None; LAST_SWITCH as usize + 1], first_switches: [None; LAST_SWITCH as usize + 1], switch_setters: [None; LAST_SWITCH as usize + 1], kept_copies: Default::default(), debugging: None, is_back: false, block: 0, repeats: false, given: None, described, started, random, is_checked: Cell::new(false), zero_power: Cell::new(false), quiet_index: Cell::new(false), sql: Default::default(), addresses, follows_not_known: OnceCell::new(), is_quiet: false, cics: Default::default(), dli: Default::default(), mq: None, opentp1: Default::default(), opentp1_files: Default::default(), documents: Vec::new(), mcs, terminals: Default::default(), terminal, on_screen: Default::default(), arguments, changed: outside::Changed::of_run(converts_file_status(programs).map(str::to_string)), first_input: Default::default(), objects: Vec::new(), class_objects: HashMap::new(), extensions: Vec::new(), initialized: Vec::new(), delegates: HashMap::new(), dependents: Default::default(), notifying: Vec::new(), shared: HashMap::new(), not_understood: Vec::new(), handlers: Vec::new(), system_handler: None, is_stopping: false, has_stopped: false, unit_test: false, asserted: Vec::new(), sortings: Default::default(), finalizings: Vec::new(), iterations: Default::default(), askings: Default::default(), ways: Default::default(), letters: Cell::new(None), has_open_names: cobaltite_runtime::letters::has_open_names(programs), undefined: Default::default(), unknown: Default::default(), components: Default::default(), signalling: Vec::new(), coverage: None, coverage_shared: None, observed: Default::default(), returned_at: None, pending_returned: None, pending_held: None, pending_nulls: Vec::new(), pending_omitted: Vec::new(), pending_lengths: Vec::new(), servers: Vec::new(), others_open: Vec::new(), serving: None, has_given_back: false, group: None, service_areas: Vec::new(), failed_inside: None }
}

impl Machine<'_> {
    /// What comes at the end of the run, also after a failure.
    fn finish(mut self, result: Result<i32, Failure>) -> Result<i32, Failure> {
        // [MF] SPZERO is per statement (see `run_at`); nothing after the run, on this thread, keeps it.
        cobaltite_runtime::set_spaces_zero(false);
        // CSPG, at the end of the task, also by STOP RUN.
        let result = result.and_then(|code| crate::description::cics::exec::Maps::cspg_after_task(&mut self).map(|_| code).map_err(|p| p.at(0, &Position::default())));
        let result = result.and_then(|code| crate::description::dli::exec::Units::dli_ends(&mut self).map(|_| code).map_err(|p| p.at(0, &Position::default())));
        // OpenESQL through ODBC: changes no COMMIT ended are rolled back (USQ055). After a failure
        // the session is dropped with the machine, which rolls them back as well.
        let result = result.and_then(|code| self.odbc_ends().map(|_| code).map_err(|p| p.at(0, &Position::default())));
        // OpenTP1: a transaction which is still open is committed.
        let result = result.and_then(|code| self.opentp1_ends().map(|_| code).map_err(|p| p.at(0, &Position::default())));
        let result = result.and_then(|code| self.leave_screen().map(|_| code).map_err(|p| p.at(0, &Position::default())));
        // Also after a failure, so that they have what was written before it.
        let is_failed = result.is_err();
        if is_failed {
            self.tell_lost_text();
        }
        let closed = self.close_all(is_failed);
        let closed = self.close_servers(is_failed, closed);
        cobaltite_runtime::keyed::forget_unsaved();
        // [MF] The files of CBL_OPEN_FILE and CBL_CREATE_FILE (HRCLRHCALL1K).
        cobaltite_runtime::byte_files::close_all();
        let code = result?;
        closed.map_err(Failure::Output)?;
        Ok(code)
    }
}

/// A PERFORM which has not come back yet.
struct Performed {
    /// The block it is at the end of.
    by: BlockId,
    last: ProcedureId,
    then: BlockId,
    /// It is a section for debugging: what the last operation came to before it.
    debugs: Option<Box<(Outcome, Option<usize>)>>,
}

/// A program which was called at least once.
struct Loaded {
    /// Where its data starts in the memory.
    base: usize,
    /// Which of [`Machine::files`] its files are.
    files: Vec<usize>,
    /// Where its EXTERNAL records are in the memory.
    externals: Vec<usize>,
    /// Where the GO TO of paragraphs go which ALTER changed.
    altered: HashMap<ProcedureId, BlockId>,
    /// The next call starts it anew.
    is_cancelled: bool,
    /// Storage for calls which come before it came back, which is not used now.
    spare: Vec<usize>,
    /// With STICKY-PERFORM, the PERFORMs which had not come back when it did, see
    /// [`cobaltite_runtime::performs`].
    sticky: Vec<Performed>,
    /// Its own switches, with [`Program::own_switches`](cobaltite_ir::Program::own_switches).
    switches: [Option<bool>; LAST_SWITCH as usize + 1],
}

/// A program which is executed, and has not come back yet.
struct Frame<'a> {
    program: usize,
    base: usize,
    /// Where they are in the memory, up to the end of the record. `None` for OMITTED, and
    /// for a COMMAREA which is not there.
    parameters: Vec<Option<Range<usize>>>,
    /// [GC] Which of them were omitted as a null address was given, NULL or an item without an address, or passed on
    /// from such a parameter: whether the omitted-argument condition is then true is the point UCA002.
    given_null: Vec<bool>,
    /// The parameters BY VALUE which got 0 for OMITTED (`cobaltite_ir::omitted_value`).
    omitted_values: Vec<usize>,
    /// Where the CALL takes what this program gives back.
    returning: Option<&'a Returning>,
    performs: Vec<Performed>,
    /// Where those are, if the end of any of them comes back, see [`Machine::start_perform`].
    ends: Ends,
    /// Where the program which called it goes on.
    then: BlockId,
    /// It was not called, but only executes this GLOBAL declarative for a
    /// program in it.
    declarative: Option<ProcedureId>,
    /// What was made for this call, and is gone after it.
    copies: Vec<Range<usize>>,
    /// For an instance method: the object it was invoked on.
    object: Option<usize>,
    /// Where what each call of the program has of its own is, LOCAL-STORAGE and the like: as
    /// `base`, unless the program was called again before it came back.
    local: usize,
    /// What [`Operation::SaveFrame`] kept, with the frame and how many PERFORMs were active: the bytes, then who wrote each.
    saved: KeptFrames,
    /// [MF] The block of the caller whose INVOKE is executed again when this frame, the initialization of a class
    /// or a method which the class library asked, comes back.
    again: Option<BlockId>,
    /// [MF] With the call convention 1024: where the object reference after RETURNING of the CALL is, which is no item to
    /// give something back to, see `Machine::returned_at`.
    first_returned: Option<Range<usize>>,
    /// What the subscripts of the item of `returning` were when the CALL was made, less one, if they count then:
    /// `cobaltite_ir::holds_returning_subscripts`. Else nothing.
    held: Vec<usize>,
    /// [MF] The same for the item after RETURNING of the last INVOKE which this program executed, also for what the class library gives back.
    /// It is found once, when the INVOKE starts, and stays with the program which waits: the INVOKE is executed again after each
    /// method which the class library asks, and after the initialization of a class ([`Frame::again`]), and those can change
    /// the subscripts and execute INVOKEs of their own.
    invoke_held: Vec<usize>,
    /// [MF] A CALL of this activation gave RETURN-CODE a code. Asked for a function of the user alone, whose register is not that of the unit
    /// which refers to it ([`cobaltite_runtime::undefined::Marks::code_of_function`]).
    has_given_code: bool,
    /// [MF] The GO TOs which ALTER changed in the call around, for a call which came before it came back, or a method: at the
    /// entry of that call the map went out of `Loaded` and an empty one was left for this one (T1351).
    altered: Option<HashMap<ProcedureId, BlockId>>,
}

/// Of the last operation which can fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Succeeded,
    /// With a size error, an overflow, the end of a file, or an invalid key.
    Failed,
    /// Something else was wrong with a file.
    Error,
}

/// The operation which is executed, and the first of its receivers whose looks wait for its turn.
#[derive(Clone, Copy)]
struct Turns<'o> {
    operation: &'o Operation,
    first: usize,
}

/// What [`Machine::look_before`] looks at of an operation, worked out when it is first asked and kept: the operation is executed again
/// and again, and nothing of this changes.
struct Looks<'a> {
    first: usize,
    passes_over: bool,
    /// The watched places which may not be undefined.
    defined: std::cell::OnceCell<Vec<std::borrow::Cow<'a, Place>>>,
    /// The places which have to be known.
    known: std::cell::OnceCell<Vec<&'a Place>>,
}

/// A pair which an operation asks when the turn of a receiver comes: the name of the statement, and where the first operand is, once
/// it was found.
type LateShares = (String, cobaltite_ir::shared::Pair, Option<Range<usize>>);

struct Machine<'a> {
    /// The pairs of the next operation which it asks when the turn of a receiver comes.
    late_shares: Vec<LateShares>,
    /// [MF] Where the item after RETURNING of the CALL or INVOKE which came back last is, if that was settled when it was
    /// made ([`Machine::place_returning`], [`Machine::returned_first`]): the program or method can have changed a subscript of
    /// the item since.
    returned_at: Option<Range<usize>>,
    /// For the next frame: its `Frame::first_returned`.
    pending_returned: Option<Range<usize>>,
    /// [MF] What `held_subscripts` gave for the item after RETURNING when the CALL or INVOKE was checked, for the frame which it makes.
    pending_held: Option<Vec<usize>>,
    /// For the next frame, from `parameters_for`: which parameters were given a null address, see `Frame::given_null`.
    pending_nulls: Vec<bool>,
    /// For the next frame, from `parameters_for`: see `Frame::omitted_values`.
    pending_omitted: Vec<usize>,
    /// [MF] For the next frame, from `parameters_for`: for each parameter with ANY LENGTH, the address of its count in
    /// the own memory of the program and the length of the argument (`ArgumentLength`).
    pending_lengths: Vec<(usize, usize)>,
    /// Coverage: what is counted (see [`run_counted`]).
    coverage: Option<&'a mut Coverage>,
    /// Coverage shared with a thread which dumps it while the program runs (`cobaltite coverage dump`).
    coverage_shared: Option<Arc<Mutex<Coverage>>>,
    /// Coverage: what the simple conditions of the decision being evaluated gave: its index, theirs and that.
    observed: RefCell<Vec<(usize, usize, bool)>>,
    programs: &'a [Program],
    /// The data of all programs.
    memory: memory::Memory,
    loaded: Vec<Option<Loaded>>,
    /// [MF] By which of its names each program is there, for those whose file has a name of its own ([`cobaltite_runtime::programs::by_file`]).
    there_by: Vec<Option<ByName>>,
    /// The files of all programs.
    files: Vec<files::Connector<'a>>,
    /// The EXTERNAL records of all programs, and where they are.
    externals: Vec<(&'a External, usize)>,
    current: Frame<'a>,
    callers: Vec<Frame<'a>>,
    /// [MF] The storage of the new run unit which CHAIN makes, for the parameters of its main program (D1).
    chain_buffer: Range<usize>,
    /// How many bytes `activation` gave to calls which have not come back.
    for_calls: usize,
    outcome: Outcome,
    /// See [`Condition::AreaKept`].
    is_area_kept: bool,
    exceptions: Exceptions,
    /// Whether some program uses them.
    asks_exceptions: bool,
    /// Which declarative of its file the last operation needs.
    declared: Option<usize>,
    input: &'a mut dyn BufRead,
    out: &'a mut dyn Write,
    errors: &'a mut dyn Write,
    now: &'a dyn Fn() -> Now,
    /// `None` if nothing tells what one is.
    switches: [Option<bool>; LAST_SWITCH as usize + 1],
    /// The switches as the run started, which a program with switches of its own starts with.
    first_switches: [Option<bool>; LAST_SWITCH as usize + 1],
    /// [MF] SWITCH-TYPE"2": for each shared switch which a program with it set last, the number of programs before
    /// it then, and the fewest there were since; fewer means that it has ended (HRCDRHCDIR6V), see `switch`.
    switch_setters: [Option<(usize, usize)>; LAST_SWITCH as usize + 1],
    /// [MF] STICKY-LINKAGE"2": the linkage records, by program and number, whose kept link is to a copy BY CONTENT
    /// of the call which passed it last (HRCDRHCDIR6S), see `tell_addresses`.
    pub(crate) kept_copies: HashSet<(usize, usize)>,
    /// `None` if nothing tells it.
    debugging: Option<bool>,
    /// Control just came back from what was performed, or from a SORT. This leaves an
    /// independent segment as it was.
    is_back: bool,
    /// The block whose end is executed: for [`Frame::again`] while an INVOKE enters a method.
    block: BlockId,
    /// The INVOKE at the end of the block which comes next is executed again, without what is before it.
    repeats: bool,
    /// What GIVING of GOBACK put into the system area, if the program which runs first
    /// ended so: then it is what the run gives back, and not RETURN-CODE.
    given: Option<&'a Place>,
    described: Option<&'a mut Described>,
    /// `None` if the description does not tell the time.
    started: Option<Now>,
    /// What FUNCTION RANDOM goes on from.
    random: Cell<u64>,
    /// Whether the statement which computes something has ON SIZE ERROR.
    is_checked: Cell<bool>,
    /// Whether it had zero to the power of zero, for GnuCOBOL.
    zero_power: Cell<bool>,
    /// Reading the index of a subscript, whose warning for a table is told by the subscript itself (T1350).
    quiet_index: Cell<bool>,
    sql: sql::Session<cobaltite_ir::Place>,
    addresses: RefCell<pointers::Addresses>,
    /// The [`Looks`] of the operations of the blocks, by where the operation is.
    looks: HashMap<*const Operation, std::rc::Rc<Looks<'a>>, std::hash::BuildHasherDefault<cobaltite_core::util::FastHasher>>,
    /// Whether some bytes were undefined when the end of the block began.
    had_undefined: bool,
    /// Whether compiled programs would follow what is not known (`cobaltite_ir::unknown::can_arise`), found when it is asked for.
    follows_not_known: OnceCell<bool>,
    is_quiet: bool,
    cics: cics::Session<'a>,
    dli: crate::description::dli::exec::Session,
    /// The C client of IBM MQ, for the mode "ibm-mq" of `[mq]`.
    mq: Option<Box<dyn crate::description::mq::Client>>,
    /// What the process has done with OpenTP1, with `[opentp1]`.
    opentp1: crate::description::opentp1::Session,
    /// The DAM files and TAM tables of OpenTP1, which are with the process that runs.
    opentp1_files: crate::description::opentp1::data::Files,
    /// The processes of the service groups of OpenTP1 whose service programs the run executed.
    servers: Vec<opentp1::Server<'a>>,
    /// The files which the processes that wait for this one have open.
    others_open: Vec<files::OpenFile>,
    /// While a service program of OpenTP1 is executed: how many programs had not come back before it.
    serving: Option<usize>,
    /// The service program of XATMI has called TPRETURN, and has only to come back.
    has_given_back: bool,
    /// The service group of OpenTP1 whose process it is, if it is not the run itself.
    group: Option<String>,
    /// The data areas which OpenTP1 passes to the service program which is executed.
    service_areas: Vec<Range<usize>>,
    /// A failure inside of a service program of OpenTP1, with its position there: the CALL which
    /// had it executed fails with it.
    failed_inside: Option<Failure>,
    /// Those of XML PARSE, the last one started at the end.
    documents: Vec<markup::Reading>,
    mcs: Option<&'a mut dyn cobaltite_mcs::Control>,
    /// The terminal of a CD for input and output, by the program and which of its
    /// CDs it is, after the first statement.
    terminals: cobaltite_mcs::cd::Terminals,
    terminal: Option<&'a mut dyn Terminal>,
    on_screen: cobaltite_description::screens::OnScreen,
    arguments: Vec<String>,
    changed: outside::Changed,
    /// [MF] What took the command line with `command_line_accept` (HRRTRHRTCF0R).
    first_input: cobaltite_runtime::configuration::FirstInput,
    objects: Vec<objects::Instance>,
    /// [MF] The class object of each class which got a message, by the program of the class.
    class_objects: HashMap<usize, usize>,
    /// [MF] Where the one copy is of [`cobaltite_ir::Program::shared`] of an OBJECT or CLASS-OBJECT
    /// paragraph, by the paragraph, once it has an object.
    shared: HashMap<usize, usize>,
    /// [MF] For "whatdidntIUnderstand": each "doesNotUnderstand" which Base sent and which still
    /// runs, as where its frame is (the number of callers then), its object and the message.
    not_understood: Vec<(usize, usize, String)>,
    /// [MF] The components of the component framework of Base, and the signals which are being
    /// sent, see `to_component`.
    components: cobaltite_runtime::components::Components,
    signalling: Vec<crate::objects::Signalling>,
    /// [MF] The class extensions which a CALL registered, by their programs (17.3).
    extensions: Vec<usize>,
    /// [MF] The classes whose PROCEDURE DIVISION was executed, or is being executed (11.4.2).
    initialized: Vec<usize>,
    /// [MF] The delegate of each object which "setDelegate" gave one (clbase1x).
    delegates: HashMap<usize, usize>,
    /// [MF] The dependents of objects which inherit from Dependent (cldepn01).
    dependents: cobaltite_runtime::objects::Dependents,
    /// [MF] The objects which sent "changed" or "deleted" on to their dependents, while it goes on.
    notifying: Vec<usize>,
    /// [MF] The exception handlers which "register" of the ExceptionManager registered: each
    /// object or class object, with its Callback.
    handlers: Vec<(usize, usize)>,
    /// [MF] The system exception handler, which "setSystemHandler" of the ExceptionManager set
    /// (clexpt09): an object or null; none until it is asked for or set, which is the Callback of
    /// the class library, see `default_handler` in cobaltite-runtime.
    system_handler: Option<Option<usize>>,
    /// [MF] The system exception handler of the class library ends the run as STOP RUN does.
    is_stopping: bool,
    /// The run ended with STOP RUN, not with the first program coming back.
    has_stopped: bool,
    /// [MF] It runs tests, for `cobaltite test`: the unit test routines can be called.
    unit_test: bool,
    /// [MF] The messages of the unit test routines, since `cobaltite test` took them.
    asserted: Vec<Vec<u8>>,
    /// [MF] The sorts of SortedCollections which wait for methods written in COBOL, the last one
    /// started at the end, and the storage which they used and which can be used again.
    sortings: objects::sorted::Sortings<'a>,
    /// [MF] The collections which send "finalize" to the elements which
    /// "removeFirstandFinalize" or "removeLastandFinalize" removed, the last one at the end.
    finalizings: Vec<objects::Finalizing<'a>>,
    iterations: objects::iterating::Iterations<'a>,
    /// [MF] The INVOKEs whose methods of the class library wait for methods written in COBOL.
    askings: objects::asking::Askings<'a>,
    /// How programs which are not in others were called, if they are of IBM.
    ways: RefCell<HashMap<usize, Ways>>,
    /// [MF] The reading of names without quotation marks which a CALL has settled for the run: the point UCA082 (letters.rs).
    letters: Cell<Option<Reading>>,
    /// Whether a name of a program of the run is open.
    has_open_names: bool,
    /// Bytes of record areas which READ left undefined, with the name of the file. Using them
    /// is an error, by the rules of [`cobaltite_ir::undefined`].
    undefined: cobaltite_runtime::undefined::Marks,
    /// Bytes whose value is not known, by the rules of [`cobaltite_ir::unknown`].
    unknown: cobaltite_runtime::unknown::Unknown,
}

// How a program of IBM was called, see [`Program::calls_statically`]. A pointer to it
// is to the one which SET found in the same way.
use cobaltite_runtime::letters::{Reading, Wanted};
use cobaltite_runtime::programs::{self, By, ByName, Ways};

// A problem is without the position, which `Machine::run` knows.
use cobaltite_description::executing::Problem;

type Result1<T> = Result<T, Problem>;

/// A problem where it was.
trait At {
    fn at(self, program: usize, position: &Position) -> Failure;
}

impl At for Problem {
    fn at(self, program: usize, position: &Position) -> Failure {
        let text = match self {
            Problem::Output(e) => return Failure::Output(e),
            Problem::Text(text) => text,
            Problem::Fault(f) => cobaltite_runtime::end_of_run::fault_text(&f),
        };
        Failure::Program { program, position: position.clone(), text }
    }
}

impl<'a> Machine<'a> {
    fn run(&mut self) -> Result<i32, Failure> {
        // What failed before executed nothing. The first program decides for all of the run (design/exit-status.md).
        cobaltite_runtime::end_of_run::enters(&self.programs[0].rules, self.programs[0].windows);
        let result = self.run_at(self.programs[0].entry);
        cobaltite_runtime::set_spaces_zero(false);
        result
    }

    /// Executes from `at` until the run ends, or the program which nothing called comes back.
    fn run_at(&mut self, mut at: BlockId) -> Result<i32, Failure> {
        // A program which a statement executes within it, as a method when an object is deleted.
        let _again = cobaltite_runtime::running_again();
        // The end of the block which ended the run: the position of the end-of-run checks of RETURN-CODE, as in a compiled program.
        let mut ended_at;
        loop {
            let id = self.current.program;
            cobaltite_runtime::set_running(id);
            let block = &self.programs[id].blocks[at];
            if self.has_given_back {
                self.after_tpreturn(block).map_err(|(p, position)| p.at(id, position))?;
            }
            // The INVOKE which waited for a method, with its own position for what it tells and not that of the method's end.
            let repeats = std::mem::take(&mut self.repeats);
            let depth = self.callers.len();
            // [MF] SPZERO is compiled into each statement (HRCDRHCDIR64: Phase Both, $SET Any), so it is set again
            // after anything which can run other statements.
            let unset = self.programs[id].unset_uses.get(at);
            for (n, (operation, position)) in block.operations.iter().enumerate().filter(|_| !repeats) {
                self.is_quiet = unset.is_some_and(|u| self.is_quiet_for(&u.operations[n]));
                cobaltite_runtime::set_spaces_zero(block.spaces_zero);
                self.memory.at(id, self.callers.len(), position);
                let done = self.operation(operation, Some(operation), position);
                self.is_quiet = false;
                // The points it reached and accepted, before a failure too.
                unspecified::place(id, position);
                done.map_err(|p| p.at(id, position))?;
            }
            cobaltite_runtime::set_spaces_zero(block.spaces_zero);
            self.memory.at(id, self.callers.len(), &block.end_position);
            self.block = at;
            ended_at = block.end_position.clone();
            self.is_quiet = unset.and_then(|u| u.end.as_ref()).is_some_and(|u| self.is_quiet_for(u));
            let next = match &block.end {
                End::Invoke(invoke) if repeats => self.invoke_again(invoke).and_then(|then| self.after_invoke(then)),
                end => self.next(at, end),
            };
            self.is_quiet = false;
            unspecified::place(id, &block.end_position);
            match next.map_err(|p| self.failed_inside.take().unwrap_or_else(|| p.at(id, &block.end_position)))? {
                Some(next) => {
                    if self.current.program == id && !std::mem::take(&mut self.is_back) && !self.repeats && self.callers.len() == depth {
                        self.renew_segment(block.segment, next);
                    }
                    at = next;
                }
                // Or the next task of CICS starts.
                None => match self.next_task().map_err(|p| p.at(id, &block.end_position))? {
                    Some(entry) => at = entry,
                    None => {
                        self.has_stopped = matches!(block.end, End::Stop { .. });
                        break;
                    }
                },
            }
        }
        self.out.flush().and_then(|_| self.errors.flush()).map_err(Failure::Output)?;
        // A service program of OpenTP1 came back: OpenTP1 does not look at what it gives back (PCBL0030).
        if self.serving.is_some() {
            return Ok(0);
        }
        let id = self.current.program;
        // The system gets the area as COMP-5 of its size, as RETURN-CODE would get it.
        let program = &self.programs[id];
        let area = match self.given {
            Some(g) => {
                let (_, number) = cobaltite_ir::system_area(program).map_err(|t| Problem::Text(t).at(id, &ended_at))?;
                Place { kind: std::rc::Rc::new(Kind::Number(number)), ..g.clone() }
            }
            None => {
                // [MF] What a routine did not tell of its status would leave the run here (UCA051, UCA053).
                self.check_all(&[&program.return_code]).map_err(|p| p.at(id, &ended_at))?;
                program.return_code.clone()
            }
        };
        // The system reads it now, behind the checks of the last statement: an item which a NULL left not known, or RETURN-CODE.
        self.check_known(&[&area]).map_err(|p| p.at(id, &ended_at))?;
        let code = self.number(&area).map_err(|p| p.at(id, &ended_at))?;
        Ok(code.value as i32)
    }

    /// See [`Rules::renews_segments`].
    fn renew_segment(&mut self, from: Option<u8>, next: BlockId) {
        let blocks = &self.programs[self.current.program].blocks;
        let segment = blocks[next].segment;
        if segment.is_none() || segment == from {
            return;
        }
        // The GO TO is in the segment of its paragraph.
        let of = |p: &ProcedureId| {
            let is_it = |b: &&Block| matches!(b.end, End::Altered { paragraph, .. } if paragraph == *p);
            blocks.iter().find(is_it).and_then(|b| b.segment)
        };
        self.current_program().altered.retain(|p, _| of(p) != segment);
    }

    pub(crate) fn rules(&self) -> &Rules {
        &self.programs[self.current.program].rules
    }

    fn current_program(&mut self) -> &mut Loaded {
        self.loaded[self.current.program].as_mut().expect("it was called")
    }

    // -- programs ------------------------------------------------------------

    /// Makes the data of a program what it is at the start of a call. Gives
    /// where it is.
    fn load(&mut self, id: usize) -> Result1<usize> {
        let is_new = self.loaded[id].as_ref().is_none_or(|l| l.is_cancelled);
        let base = self.load_data(id)?;
        if is_new {
            self.set_initial(id)?;
        }
        Ok(base)
    }

    fn load_data(&mut self, id: usize) -> Result1<usize> {
        let programs = self.programs;
        let p = &programs[id];
        let first_switches = self.first_switches;
        match &mut self.loaded[id] {
            Some(l) => {
                let base = l.base;
                if std::mem::take(&mut l.is_cancelled) {
                    l.altered.clear();
                    l.sticky.clear();
                    l.switches = first_switches;
                    for &f in &l.files {
                        self.files[f].renew(p);
                    }
                    self.memory.renewed(base..base + p.memory.len()).copy_from_slice(&p.memory);
                }
                // A call before it came back has its own, see `activation`.
                if !self.is_active(id) {
                    for part in &p.local {
                        self.memory.renewed(base + part.start..base + part.end).copy_from_slice(&p.memory[part.clone()]);
                    }
                    self.undefined.mark_unset(base, p.unset.iter().cloned());
                }
                Ok(base)
            }
            None => {
                let base = self.memory.len();
                self.memory.extend(&p.memory);
                // This tells if an EXTERNAL file is not described as before.
                let files = p.files.iter().map(|f| self.connector(id, f)).collect::<Result1<_>>()?;
                let externals = p.externals.iter().map(|e| self.external(p, e)).collect::<Result1<_>>()?;
                self.loaded[id] = Some(Loaded { base, files, externals, altered: HashMap::new(), is_cancelled: false, spare: Vec::new(), sticky: Vec::new(), switches: first_switches });
                self.undefined.mark_unset(base, p.unset.iter().cloned());
                Ok(base)
            }
        }
    }

    /// Where an EXTERNAL record is. The first program which has it makes it.
    fn external(&mut self, program: &Program, e: &'a External) -> Result1<usize> {
        if e.name == cobaltite_ir::EIB {
            return self.eib();
        }
        let Some((first, base)) = self.externals.iter().find(|x| cobaltite_ir::externals::is_same_record(&program.rules, e, x.0)) else {
            let base = self.memory.len();
            self.memory.resize(base + e.size, e.first);
            for &(at, size) in &e.nulls {
                self.memory[base + at..base + at + size].fill(0);
            }
            self.externals.push((e, base));
            return Ok(base);
        };
        cobaltite_runtime::programs::external_record(&e.name, e.size, &program.name, first.size, program.rules.externals_can_be_shorter).map_err(Problem::Text)?;
        Ok(*base)
    }

    /// The program which is so many further out than the current one.
    fn outer(&self, up: usize) -> usize {
        (0..up).fold(self.current.program, |i, _| self.programs[i].parent.expect("there are as many"))
    }

    /// Where an area starts, and if it is known, where it ends.
    fn area_of(&self, area: Area) -> Result1<(usize, Option<usize>)> {
        let loaded = |id: usize| self.loaded[id].as_ref().expect("it and those around it were called");
        let (id, n) = match area {
            Area::Own => return Ok((self.current.base, None)),
            Area::Outer(up) if self.is_object_data(self.outer(up)) => {
                return Ok((self.object_data(self.outer(up))?, None));
            }
            Area::Outer(up) => return Ok((loaded(self.outer(up)).base, None)),
            Area::External(n) => return Ok((loaded(self.current.program).externals[n.own], None)),
            Area::Parameter(n) => (self.current.program, n),
            Area::OuterParameter(up, n) => (self.outer(up), n),
            Area::Based(n) => {
                return self.based(self.current.program, n).map_err(|p| match (p, self.programs[self.current.program].based[n].parameter) {
                    (Problem::Text(text), Some(i)) if self.current.parameters.get(i).is_some_and(Option::is_none) => Problem::Text(self.of_service_data(text)),
                    (p, _) => p,
                });
            }
            Area::OuterBased(up, n) => return self.based(self.outer(up), n),
            Area::Address(a) => {
                let range = self.memory_at(a, "the storage of the SQLDA")?;
                return Ok((range.start, Some(range.end)));
            }
        };
        match self.parameter(id, n) {
            Some(p) if *p == pointers::GONE => {
                Err(Problem::Text(cobaltite_runtime::pointer::storage_gone(self.programs[id].parameter_name(n))))
            }
            Some(p) => Ok((p.start, Some(p.end))),
            None => {
                let text = statements::missing_parameter(self.programs[id].parameter_name(n));
                Err(Problem::Text(self.of_service_data(text)))
            }
        }
    }

    /// The same for a place at `address` of the area: what each call of a program has of its
    /// own is where its last call which has not come back has it.
    fn area_at(&self, area: Area, address: usize) -> Result1<(usize, Option<usize>)> {
        let program = match area {
            Area::Own => self.current.program,
            Area::Outer(up) => self.outer(up),
            _ => return self.area_of(area),
        };
        if let Some(&base) = self.shared.get(&program).filter(|_| self.programs[program].is_shared(address)) {
            return Ok((base, None));
        }
        match self.programs[program].is_local(address) {
            true => Ok((self.local_of(program), None)),
            false => self.area_of(area),
        }
    }

    /// Where the parts of a program which each call has of its own are for its last call which
    /// has not come back.
    fn local_of(&self, program: usize) -> usize {
        let mut frames = std::iter::once(&self.current).chain(self.callers.iter().rev());
        match frames.find(|f| f.program == program) {
            Some(f) => f.local,
            None => self.loaded[program].as_ref().expect("it was called").base,
        }
    }

    /// Whether a program is called again before it came back, which only one which is RECURSIVE
    /// can be. Such a call has its own LOCAL-STORAGE.
    fn is_called_again(&self, id: usize) -> Result1<bool> {
        if !self.is_active(id) {
            return Ok(false);
        }
        let p = &self.programs[id];
        if matches!(p.unit, cobaltite_ir::Unit::Function) {
            return Err(Problem::Text(cobaltite_runtime::programs::activated_again(&p.name, &self.programs[self.current.program].name)));
        }
        if !p.is_recursive {
            return Err(Problem::Text(statements::called_again(&p.name)));
        }
        if p.uses_pointers || !p.based.is_empty() {
            return Err(Problem::Text(statements::called_again_with_pointers(&p.name)));
        }
        // The frames of all which have not come back, what `activation` gave them, and what it gives this one.
        let own = if p.local.is_empty() { 0 } else { p.own_span().len() };
        let frames = self.callers.len().saturating_mul(std::mem::size_of::<Frame>());
        if frames.saturating_add(self.for_calls).saturating_add(own) > MOST_FOR_CALLS {
            return Err(Problem::Text(no_room_for_call(&p.name)));
        }
        Ok(true)
    }

    /// [MF] Whether what comes next uses nothing which is undefined: there are no marks but those of LOCAL-STORAGE, and none where it looks.
    fn is_quiet_for(&self, uses: &[Range<usize>]) -> bool {
        let local = self.current.local;
        self.undefined.has_only_unset() && !uses.iter().any(|r| self.undefined.is_unset(&(local + r.start..local + r.end)))
    }

    /// The storage of a call of a program which was called again before it came back: where
    /// it has what each call has of its own, as at first.
    fn activation(&mut self, id: usize) -> usize {
        let programs = self.programs;
        let p = &programs[id];
        if p.local.is_empty() {
            return self.loaded[id].as_ref().expect("it was called").base;
        }
        let span = p.own_span();
        self.for_calls += span.len();
        let spare = self.loaded[id].as_mut().expect("it was called").spare.pop();
        // As if the storage began at address 0: `local` is its start less `span.start`, so address arithmetic stays.
        let local = spare.unwrap_or_else(|| {
            let start = self.memory.len();
            self.memory.resize(start + span.len(), 0);
            start - span.start
        });
        for part in &p.local {
            self.memory.renewed(local + part.start..local + part.end).copy_from_slice(&p.memory[part.clone()]);
        }
        self.undefined.mark_unset(local, p.unset.iter().cloned());
        local
    }

    fn parameter(&self, program: usize, n: usize) -> Option<&Range<usize>> {
        let mut frames = std::iter::once(&self.current).chain(self.callers.iter().rev());
        frames.find(|f| f.program == program)?.parameters.get(n)?.as_ref()
    }

    /// The omitted-argument condition of the formal parameter `n` of the current program (HRLHLHPDF60L; ISO/IEC FCD
    /// 1989:2001 8.8.4.1.7, general rule 1): true if the CALL gave OMITTED, left out the trailing argument, or passed on
    /// a parameter of its own which was omitted (see `parameters_for`). [GC] A null address, NULL or an item without an
    /// address, and an address which SET ADDRESS changed, are the point UCA002: no document of GnuCOBOL tells them, and
    /// `measured` follows the address the parameter has now, as cobc
    /// 3.2 does (measured 2026-12-25). A storage which is gone was passed. The main program was activated by no
    /// statement, of whose arguments the rules speak, and cobc 3.2 makes no executable program of one with USING
    /// ("executable program requested but PROCEDURE/ENTRY has USING clause"), so it is refused there.
    fn is_omitted(&self, n: usize) -> Result1<bool> {
        let program = self.current.program;
        if self.callers.is_empty() {
            let name = self.programs[program].parameter_name(n);
            return Err(Problem::Text(format!(
                "not supported: {name} IS OMITTED in the main program, which no CALL activated: the omitted-argument condition \
                 is told for the arguments of the activating statement (HRLHLHPDF60L; ISO/IEC FCD 1989:2001 8.8.4.1.7)"
            )));
        }
        let omitted = self.parameter(program, n).is_none() || self.current.omitted_values.contains(&n);
        let given_null = self.current.given_null.get(n).copied().unwrap_or(false);
        // [GC] What its address is now, which SET ADDRESS can have changed (cobc 3.2, measured 2026-12-25); Micro Focus
        // tells the condition of the argument of the activating statement.
        let now = match self.parameter_address(n) {
            Some(has) if self.programs[program].gnucobol_omitted => !has,
            _ => omitted || given_null,
        };
        if given_null || now != omitted {
            use cobaltite_rules::unspecified::registry;
            let name = self.programs[program].parameter_name(n);
            let why = match (given_null, now) {
                (true, true) => format!("{name} was given a null address"),
                (true, false) => format!("{name} was given a null address, and then an address by SET ADDRESS"),
                (false, true) => format!("SET ADDRESS made the address of {name} null"),
                (false, false) => format!("{name} was omitted, and then given an address by SET ADDRESS"),
            };
            let place = format!(
                "{name} IS OMITTED, where {why}, which no document of GnuCOBOL tells; cobc 3.2 makes the condition {} (measured \
                 2026-12-25)",
                if now { "true" } else { "false" }
            );
            registry().decide("UCA002", self.policy()).noted().map_err(|r| Problem::Text(r.with(&place)))?;
        }
        Ok(now)
    }

    fn parameter_is_missing(&self, area: Area) -> bool {
        match area {
            Area::Parameter(n) => self.parameter(self.current.program, n).is_none(),
            Area::OuterParameter(up, n) => self.parameter(self.outer(up), n).is_none(),
            _ => false,
        }
    }

    /// Which program a name stands for: one in this program, a COMMON one in
    /// those around it, or one which is not in another.
    /// `is_dynamic`: for a CALL which loads the program, or a CANCEL.
    fn find(&self, by: By, name: &str, is_dynamic: bool) -> Result1<Option<usize>> {
        cobaltite_ir::programs::find_program(self.programs, self.current.program, by, name, is_dynamic, self.reading()).map_err(Problem::Text)
    }

    /// Whether a CALL of a program by this name, or a SET to its address, loads it.
    fn is_dynamic(&self, name: &Operand) -> bool {
        !matches!(name, Operand::Text(_)) || !self.programs[self.current.program].calls_statically
    }

    /// Notes how a program is called by its name, or SET finds it: see [`Ways::note`].
    fn called_as(&self, id: usize, program: &Operand) -> Result1<()> {
        if self.programs[id].parent.is_some() || !is_ibm(&self.programs[id]) {
            return Ok(());
        }
        let is_dynamic = self.is_dynamic(program);
        let mut all = self.ways.borrow_mut();
        all.entry(id).or_default().note(&self.programs[id].name, is_dynamic).map_err(Problem::Text)
    }

    /// [MF] The program whose file has the name of a CALL or CANCEL, if nothing of a description of the input tells of it.
    fn found_by_file(&self, name: &str, is_dynamic: bool) -> Result<Option<usize>, String> {
        if self.is_described(name) {
            return Ok(None);
        }
        let caller = cobaltite_ir::programs::caller(&self.programs[self.current.program]);
        cobaltite_runtime::programs::by_file(self.programs, caller, name, is_dynamic, description::services::is_routine)
    }

    /// [MF] Before a CALL or CANCEL of a program by one of its names: the run ends if it is there by the other one (UCA083).
    fn has_one_name(&self, id: usize, verb: &str, by: ByName) -> Result1<()> {
        cobaltite_runtime::programs::one_name(&self.programs[id], verb, by, self.there_by[id], self.policy()).map_err(Problem::Text)
    }

    /// [MF] Before a CALL or CANCEL of a program by its own name: the run ends if another program of that name is there, which the name of a file
    /// told apart (`no_other_copy` of `cobaltite_runtime::programs`).
    fn has_no_other(&self, id: usize, verb: &str) -> Result1<()> {
        cobaltite_runtime::programs::no_other_copy(self.programs, id, verb, |i| self.there_by[i].is_some()).map_err(Problem::Text)
    }

    /// CANCEL of a program, which does nothing for a program of IBM which is not in
    /// another one and has not been called dynamically: see the CANCEL statement in its
    /// Language Reference of 6.4.
    fn cancel(&mut self, id: usize) -> Result1<()> {
        if self.programs[id].parent.is_none() && is_ibm(&self.programs[id]) {
            let ways = self.ways.borrow().get(&id).copied().unwrap_or_default();
            if !ways.dynamically {
                return Ok(());
            }
        }
        self.unload(id)?;
        self.forget_program(id);
        self.there_by[id] = None;
        Ok(())
    }

    fn name_of_program(&self, name: &Operand) -> Result1<String> {
        let bytes = self.characters(name, 1)?;
        // A literal is in ASCII already; an item is converted (prnals 8.11 of Server Express 2.0).
        let bytes = match name {
            Operand::Item(_) => statements::written(&bytes),
            _ => bytes,
        };
        let what = match name {
            Operand::Item(p) => format!("the name of the program in {}", p.name),
            _ => "the name of the program".to_string(),
        };
        let library = self.programs[self.current.program].library;
        let name = match self.ebcdic_name(name)? {
            Some(raw) => cobaltite_rules::libraries::called_name_in_ebcdic(&raw, library, || self.name_in_source(&bytes, &what))?,
            None => cobaltite_rules::libraries::called_name(&bytes, library, |b| self.name_in_source(b, &what))?,
        };
        Ok(name.trim_matches([' ', '\0']).to_string())
    }

    /// The bytes of the name of a program in an item, if they are EBCDIC.
    fn ebcdic_name(&self, name: &Operand) -> Result1<Option<Vec<u8>>> {
        let is_ebcdic = matches!(name, Operand::Item(_)) && self.programs[self.current.program].ebcdic;
        if is_ebcdic { self.characters(name, 1).map(Some) } else { Ok(None) }
    }

    /// The number of a routine of the library which the byte of the letter `name` in an item of EBCDIC data is as well, if
    /// the description of the input answers the number and nothing has the name of the letter. The run ends if nothing
    /// answers either: ON EXCEPTION is not taken, as in [`Self::lacks_routine`].
    pub(crate) fn number_for_letter(&self, operand: &Operand, name: &str, statement: &str) -> Result1<Option<String>> {
        let library = self.programs[self.current.program].library;
        let Some(number) = self.ebcdic_name(operand)?.and_then(|raw| cobaltite_rules::libraries::listed_in_ebcdic(&raw, library)) else { return Ok(None) };
        let is_extension = cobaltite_ir::programs::is_extension(self.programs, name);
        // A byte which is no character has its number already.
        if number == name || is_extension || self.is_described(name) || self.entry_number(By::Call, name, true)?.is_some() {
            return Ok(None);
        }
        if self.is_described(&number) {
            return Ok(Some(number));
        }
        match cobaltite_rules::libraries::refused_in_ebcdic(library, &number, name, statement) {
            Some(text) => Err(Problem::Text(text)),
            None => Ok(None),
        }
    }

    /// The characters of a name which the program gives at run time, of a program, a file, a method or a
    /// variable, read in the encoding of the source of the program which runs (`Program::name_of_bytes`): a
    /// literal has the bytes of its characters in it, and so has an item to which one was moved. Bytes which are
    /// no character of it are refused, as the name would find another program or file, or none.
    pub(crate) fn name_in_source(&self, bytes: &[u8], what: &str) -> Result1<String> {
        let program = &self.programs[self.current.program];
        program.name_of_bytes(bytes).map_err(|why| Problem::Text(format!("not supported: {what}: {why}, the encoding in which the source is read")))
    }

    /// Why the run ends at a CALL or SET ... TO ENTRY of a name which no program has: it is a routine of the library
    /// which Cobaltite does not have, and the description of the input does not answer it. ON EXCEPTION is not taken, as
    /// it is not known whether the system of the program has the routine.
    pub(crate) fn lacks_routine(&self, name: &str, statement: &str) -> Option<String> {
        if self.is_described(name) {
            return None;
        }
        let library = self.programs[self.current.program].library;
        let is_given = cobaltite_ir::programs::is_given(self.programs, name);
        match statement {
            "CHAIN" => cobaltite_rules::libraries::chain_refused(library, name, is_given),
            _ => cobaltite_rules::libraries::refused(library, name, statement, is_given, cobaltite_rules::libraries::Way::Run),
        }
    }

    /// Whether a section for debugging is to be performed: not for what one does
    /// itself.
    fn debugs(&self) -> Result1<bool> {
        let program = self.current.program;
        let mut frames = self.callers.iter().chain([&self.current]).filter(|f| f.program == program);
        Ok(self.is_debugging()? && !frames.any(|f| f.performs.iter().any(|p| p.debugs.is_some())))
    }

    fn is_active(&self, id: usize) -> bool {
        self.current.program == id || self.callers.iter().skip(self.cics.depth()).any(|f| f.program == id)
    }

    /// Where to go on. `then` and `otherwise` are in the program which calls. `convention`: [MF] see
    /// `cobaltite_ir::returning_first`.
    #[allow(clippy::too_many_arguments, reason = "they are the parts of the statement")]
    /// [MF] The slots in the new-run-unit buffer for the parameters of the program which CHAIN passes control to: each
    /// with the size of its value. The buffer is at the end of the memory, outside every program, and is
    /// reused at the next CHAIN (D1).
    fn chain_slots(&mut self, sizes: &[usize]) -> Vec<Range<usize>> {
        let total: usize = sizes.iter().sum();
        if total == 0 {
            return Vec::new();
        }
        let start = if self.chain_buffer.len() >= total {
            self.chain_buffer.start
        } else {
            let start = self.memory.len();
            self.memory.resize(start + total, 0);
            self.chain_buffer = start..start + total;
            start
        };
        let mut at = start;
        sizes
            .iter()
            .map(|&size| {
                let range = at..at + size;
                at += size;
                range
            })
            .collect()
    }

    /// [MF] Cancels every program which is not cancelled yet, for CHAIN (HRLHLHPDF805, HRLHLHPDF806): the chaining
    /// program and every program it called. Unlike CANCEL it also cancels programs which are active: their frames are
    /// dropped by CHAIN, and their data is as at first when they run again (D1, P3).
    fn cancel_all_for_chain(&mut self) -> Result1<()> {
        let all: Vec<(usize, usize)> = (0..self.programs.len())
            .filter_map(|id| {
                let l = self.loaded[id].as_ref()?;
                (!l.is_cancelled).then_some((id, l.base))
            })
            .collect();
        for (id, base) in all {
            if let Some(l) = self.loaded[id].as_mut() {
                l.is_cancelled = true;
                l.altered.clear();
                l.sticky.clear();
                l.spare.clear();
            }
            self.kept_copies.retain(|&(program, _)| program != id);
            self.close_files(id)?;
            let own = base..base + self.programs[id].memory.len();
            self.forget(own);
            for address in self.addresses.get_mut().owned_by(id) {
                self.give_back(address);
            }
        }
        self.callers.clear();
        // Each program can come in by either of its names again.
        self.there_by.fill(None);
        self.given = None;
        self.has_stopped = false;
        self.letters.set(None);
        self.outcome = Outcome::Succeeded;
        self.for_calls = 0;
        self.returned_at = None;
        self.pending_returned = None;
        self.pending_held = None;
        self.pending_nulls.clear();
        self.pending_omitted.clear();
        self.is_back = false;
        self.repeats = false;
        self.is_area_kept = false;
        self.cics.left(0);
        self.close_files_of_objects()?;
        self.objects.clear();
        self.class_objects.clear();
        self.initialized.clear();
        self.shared.clear();
        self.delegates.clear();
        self.dependents = Default::default();
        Ok(())
    }

    /// [MF] The bytes which a MOVE of `bytes`, of the operand `a` of a CHAIN, gives an item of this kind and size, in storage of its own.
    fn chained(&self, a: &Argument, (from, bytes): (&Kind, &[u8]), (to, size): (&Kind, usize), parameter: &str) -> Result1<Vec<u8>> {
        // The refusals of external floating-point items name both items, as those of a MOVE.
        use cobaltite_runtime::external_float::with_names;
        let source = Source::Item(from, bytes);
        let wrong = |f| not_valid(f, &Operand::Item(a.place.clone()), bytes);
        let mut new = vec![0; size];
        if self.programs[self.current.program].comp_overflow_undefined
            && with_names(&a.place.name, parameter, || cobaltite_runtime::comp_overflows_by_move(to, &new, source)).map_err(wrong)?
        {
            return Err(Problem::Text(cobaltite_runtime::comp_overflow_text(parameter)));
        }
        with_names(&a.place.name, parameter, || move_to(to, &mut new, source)).map_err(wrong)?;
        Ok(new)
    }

    /// [MF] CHAIN (HRLHLHPDF806): passes control to another program as the main program of a new run unit, without
    /// return. The values of the arguments are moved into storage of the new run unit, every program of the run is
    /// cancelled, and the new main program starts there (design/calls.md, "CHAIN and the CHAINING header").
    fn chain(&mut self, program: &Operand, arguments: &[Argument], moves: &cobaltite_ir::ChainMoves, otherwise: Option<BlockId>) -> Result1<BlockId> {
        if self.unit_test {
            return Err(Problem::Text(cobaltite_runtime::statements::chain_unit_test()));
        }
        self.settles_call(program, otherwise.is_some(), None, By::Chain)?;
        let name = self.name_of_program(program)?;
        let name = self.called_by(name, None);
        let is_dynamic = self.is_dynamic(program);
        let id = match self.find(By::Chain, &name, is_dynamic)? {
            Some(id) => id,
            None => {
                // A routine of the library ends the run, even with ON EXCEPTION.
                if let Some(text) = self.lacks_routine(&name, "CHAIN") {
                    return Err(Problem::Text(text));
                }
                // An item of EBCDIC data whose byte is also the number of a routine.
                let routine_number = self.number_for_letter(program, &name, "CHAIN")?;
                let found = match &routine_number {
                    Some(number) => self.find(By::Chain, number, true)?,
                    None => None,
                };
                if let Some(id) = found {
                    id
                } else {
                    let looked = routine_number.as_deref().unwrap_or(&name);
                    if let Some((id, _)) = self.entry_number(By::Chain, looked, is_dynamic)? {
                        return Err(Problem::Text(cobaltite_runtime::statements::chain_entry(looked, &self.programs[id].name)));
                    }
                    if routine_number.is_some() {
                        if let Some(text) = self.lacks_routine(looked, "CHAIN") {
                            return Err(Problem::Text(text));
                        }
                    }
                    let caller = cobaltite_ir::programs::caller(&self.programs[self.current.program]);
                    if let Some(text) = cobaltite_runtime::programs::chain_by_file(self.programs, caller, looked, is_dynamic) {
                        return Err(Problem::Text(text));
                    }
                    // Not a program: the phrase runs, and nothing is cancelled; or the run ends.
                    return match otherwise {
                        Some(phrase) => Ok(phrase),
                        None => Err(Problem::Text(cobaltite_runtime::statements::chain_no_program(&name))),
                    };
                }
            }
        };
        // What the program and its parameters refuse, before the value of any operand is looked at.
        let values = cobaltite_ir::chains::values(self.programs, self.current.program, id, arguments, moves).map_err(Problem::Text)?;
        let target = &self.programs[id];
        // Every value is made before the first one is written: an operand can be a parameter of a CHAIN before, whose storage is used again.
        let mut made = Vec::new();
        for (i, (a, value)) in arguments.iter().zip(&values).enumerate() {
            self.check_all(&[&a.place])?;
            if !self.unknown.is_empty() {
                self.check_known(&[&a.place])?;
            }
            for (condition, text) in &value.stops {
                if self.condition(condition)? {
                    return Err(Problem::Text(text.clone()));
                }
            }
            let mut bytes = self.memory[self.range(&a.place)?].to_vec();
            let mut kind = &value.from;
            let steps = value.through.iter().map(|(kind, size)| (kind, *size)).chain([(&value.to, value.storage(bytes.len()))]);
            for (to, size) in steps {
                bytes = self.chained(a, (kind, &bytes), (to, size), target.parameter_name(i))?;
                kind = to;
            }
            made.push(bytes);
        }
        let sizes: Vec<usize> = made.iter().map(Vec::len).collect();
        let slots = self.chain_slots(&sizes);
        for (slot, bytes) in slots.iter().zip(made) {
            self.memory[slot.clone()].copy_from_slice(&bytes);
            self.defines(slot);
        }
        self.cancel_all_for_chain()?;
        let base = self.load(id)?;
        self.there_by[id] = Some(ByName::Own);
        let parameters = slots.into_iter().map(Some).collect();
        let frame = Frame {
            program: id,
            base,
            parameters,
            returning: None,
            performs: Vec::new(),
            ends: Ends::default(),
            then: 0,
            declarative: None,
            copies: Vec::new(),
            object: None,
            local: base,
            saved: KeptFrames::default(),
            again: None,
            given_null: Vec::new(),
            omitted_values: Vec::new(),
            first_returned: None,
            held: Vec::new(),
            invoke_held: Vec::new(),
            has_given_code: false,
            altered: None,
        };
        self.current = frame;
        self.tell_addresses_at(None, &[])?;
        Ok(self.programs[id].entry)
    }

    fn call(
        &mut self,
        program: &Operand,
        arguments: &[Argument],
        returning: Option<&'a Returning>,
        convention: cobaltite_ir::Convention,
        then: BlockId,
        otherwise: Option<BlockId>,
        letters: Option<&CallLetters>,
    ) -> Result1<BlockId> {
        self.returned_at = None;
        self.pending_held = None;
        self.settles_call(program, otherwise.is_some(), letters, By::Call)?;
        let id = match self.callable(program, letters)? {
            Callable::Unavailable(why) => unreachable!("`called` refuses it: {why}"),
            Callable::Entry(id, k) => return self.call_entry_with(id, k, arguments, returning, convention, then),
            Callable::Program(id) => {
                self.counts_prototype(program, letters)?;
                if !matches!(program, Operand::Item(p) if matches!(&*p.kind, Kind::Pointer(_))) {
                    self.has_no_other(id, "CALL")?;
                    self.has_one_name(id, "CALL", ByName::Own)?;
                    self.called_as(id, program)?;
                }
                // A pointer finds one which is there by whichever name.
                self.there_by[id].get_or_insert(ByName::Own);
                id
            }
            Callable::Described(name) => {
                self.is_no_function("CALL", &name)?;
                if let Some((id, entry)) = self.entry_number(By::Call, &name, self.is_dynamic(program))? {
                    self.counts_prototype(program, letters)?;
                    return self.call_entry_with(id, entry, arguments, returning, convention, then);
                }
                // [MF] The name of a class extension is that of its file, which CLASS-CONTROL gives
                // (17.3), as that of a class.
                let extension = self.programs.iter().position(|p| matches!(&p.unit, cobaltite_ir::Unit::Class { name: n, extends: Some(_), .. } if *n == name.to_lowercase()));
                if let Some(id) = extension {
                    self.register_extension(id, arguments, returning)?;
                    return Ok(then);
                }
                // [MF] The program whose file has the name, before anything looks at the arguments.
                if let Some(id) = self.found_by_file(&name, self.is_dynamic(program)).map_err(Problem::Text)? {
                    self.counts_prototype(program, letters)?;
                    self.has_one_name(id, "CALL", ByName::File)?;
                    self.there_by[id] = Some(ByName::File);
                    return self.call_program(id, arguments, returning, convention, then);
                }
                if self.answers(&name) {
                    self.counts_prototype(program, letters)?;
                    if !self.is_routine(&name) {
                        self.check_behind_answered(&name, arguments)?;
                    }
                }
                if convention.returning_is_first {
                    if let Some(text) = description::services::refused_with_1024(&name, self.policy()) {
                        return Err(Problem::Text(text));
                    }
                }
                // A routine which is executed asks itself for what it reads of the others.
                let is_routine = self.is_routine(&name);
                for a in arguments {
                    let is_whole = match a.passing {
                        Passing::Omitted => false,
                        Passing::Value(_) => true,
                        Passing::Reference => !is_routine,
                    };
                    if is_whole {
                        self.check_known(&[&a.place])?;
                    }
                }
                if self.call_library(&name, arguments, returning)? {
                    return Ok(then);
                }
                if self.call_unit_test(&name, arguments, returning)? {
                    return Ok(then);
                }
                if self.call_dli(&name, arguments, returning)? {
                    return Ok(then);
                }
                if self.call_oracle(&name, arguments, returning)? {
                    return Ok(then);
                }
                if self.call_opentp1(&name, arguments, returning)? {
                    return Ok(then);
                }
                if self.call_mq(&name, arguments, returning)? {
                    return Ok(then);
                }
                if let Some(text) = self.lacks_routine(&name, "CALL") {
                    return Err(Problem::Text(text));
                }
                if self.described.is_some() && self.call_described(&name, arguments, returning)? {
                    return Ok(then);
                }
                self.raise(Exception::NoProgram);
                return otherwise.ok_or_else(|| Problem::Text(statements::no_program(&name)));
            }
        };
        self.call_program(id, arguments, returning, convention, then)
    }

    /// The CALL of a program which was found.
    fn call_program(&mut self, id: usize, arguments: &[Argument], returning: Option<&'a Returning>, convention: cobaltite_ir::Convention, then: BlockId) -> Result1<BlockId> {
        let with_first = self.returning_first(id, self.programs[id].has_giving, convention, arguments, returning)?;
        self.pending_returned = with_first.as_ref().and_then(|_| self.returned_first(returning));
        let (arguments, returning) = match &with_first {
            Some(all) => (all.arguments.as_slice(), all.returning(returning)),
            None => (arguments, returning),
        };
        if matches!(returning, Some(Returning::Item(to)) if to.part.is_some()) {
            let held = self.held_subscripts(returning)?;
            self.check_part_in_area(returning, &held)?;
            self.pending_held = Some(held);
        }
        self.check_call(id, returning)?;
        // RM/COBOL: the item of GIVING is one more argument, and nothing is given back.
        let giving;
        // Which argument is the item after RETURNING or GIVING.
        let mut returned = with_first.as_ref().map(|_| 0);
        let (arguments, returning) = match self.rules().by_value {
            cobaltite_ir::ByValue::GivingByReference => {
                giving = cobaltite_ir::with_giving(self.rules().by_value, &self.programs[id], arguments, returning).map_err(Problem::Text)?;
                returned = giving.len().checked_sub(1).filter(|_| returning.is_some() && giving.len() > arguments.len());
                (giving.as_slice(), None)
            }
            _ => (arguments, returning),
        };
        cobaltite_ir::check_parameter_count(&self.programs[id], None, arguments.len()).map_err(Problem::Text)?;
        let (parameters, left_out) = self.arguments_for(id, None, arguments, returned)?;
        let copies = self.copies_for(id, arguments)?;
        self.enter_program_at(id, parameters, copies, returning, then, None, &left_out)
    }

    /// [MF] A CALL or CANCEL whose item has the name of a function of the source: the point UCA079.
    fn is_no_function(&self, verb: &str, name: &str) -> Result1<()> {
        let source = self.programs[self.current.program].source;
        match cobaltite_runtime::programs::is_function_named(self.programs, name, |i| self.programs[i].source == source) {
            true => cobaltite_runtime::programs::function_called(verb, name, self.policy()).map_err(Problem::Text),
            false => Ok(()),
        }
    }

    /// [MF] Enters a function of the user as a called program: its WORKING-STORAGE is as it was left, and the ranges of PERFORM and
    /// what ALTER changed are as at first (HRLHLHCPRO01U955, lyz1742953030681). Its returning item is `result`, which has no value until the
    /// function gives it one.
    fn activate(&mut self, function: &str, arguments: &[Argument], result: &Place, then: BlockId) -> Result1<BlockId> {
        const NOTHING: &Returning = &Returning::Nothing;
        (self.returned_at, self.pending_held) = (None, None);
        let id = cobaltite_ir::programs::function_named(self.programs, self.current.program, function).expect("the function is in the source, or it is refused");
        let (parameters, left_out) = self.arguments_for(id, None, arguments, None)?;
        let copies = self.copies_for(id, arguments)?;
        let result = self.range(result)?;
        let first = self.enter_program_at(id, parameters, copies, Some(NOTHING), then, None, &left_out)?;
        self.current.performs.clear();
        self.current_program().altered.clear();
        let callee = &self.programs[id];
        self.current.parameters[callee.parameters.len()] = Some(result.clone());
        self.undefined.mark_point(result, "UCA081", &undefined::no_value_text(callee), false);
        Ok(first)
    }

    /// [MF] `function` came back to the current unit, and its RETURN-CODE, at `at`, got a code from what it called. If the unit is a function too,
    /// that code came from what it called as well.
    fn code_of_function(&mut self, function: &Program, at: Range<usize>) -> Result1<()> {
        let unit = &self.programs[self.current.program];
        let own = self.range(&unit.return_code)?;
        let given = Register { unit: &function.name, at: at.clone(), kind: &function.return_code.kind, bytes: &self.memory[at] };
        let kept = Register { unit: &unit.name, at: own.clone(), kind: &unit.return_code.kind, bytes: &self.memory[own] };
        self.undefined.code_of_function(&given, &kept).map_err(Problem::Text)?;
        self.current.has_given_code = true;
        Ok(())
    }

    /// The policy of behaviour no manual settles which a point reached while running takes: that of the source file of the
    /// statement, which is in the current program (docs/unspecified-behaviour.md).
    pub(crate) fn policy(&self) -> &'a cobaltite_rules::unspecified::Policy {
        &self.programs[self.current.program].unspecified
    }

    /// Before a routine of the run-time system does anything: an item after RETURNING of its CALL, for which it has no
    /// value, ends the run, or keeps its value with the warning of the point UCA040 if a level accepts it.
    pub(crate) fn returning_from(&self, name: &str, returning: Option<&Returning>) -> Result1<()> {
        if let Some(Returning::Item(to)) = returning {
            let notice = description::services::returning_from(name, &to.name, self.policy()).map_err(Problem::Text)?;
            cobaltite_rules::unspecified::note(&notice);
        }
        Ok(())
    }

    /// [MF] The arguments of a CALL with the call convention 1024, as `cobaltite_ir::returning_first`
    /// gives them, with the warning of the point UCA018 if a level accepts it.
    fn returning_first(&self, id: usize, gives: bool, convention: cobaltite_ir::Convention, arguments: &[Argument], returning: Option<&Returning>) -> Result1<Option<cobaltite_ir::ReturningFirst>> {
        let all = cobaltite_ir::returning_first(&self.programs[id], gives, convention, arguments, returning, self.policy()).map_err(Problem::Text)?;
        if let Some(notice) = all.as_ref().and_then(|a| a.notice.as_ref()) {
            cobaltite_rules::unspecified::note(notice);
        }
        Ok(all)
    }

    /// Whether a program can be called with this RETURNING, or without.
    fn check_call(&mut self, id: usize, returning: Option<&Returning>) -> Result1<()> {
        self.check_returning(id, returning)?;
        cobaltite_ir::check_return_codes(&self.programs[self.current.program], &self.programs[id], returning).map_err(Problem::Text)
    }

    /// Calls a program with its parameters where they are.
    fn enter_program(
        &mut self,
        id: usize,
        parameters: Vec<Option<Range<usize>>>,
        copies: Vec<Range<usize>>,
        returning: Option<&'a Returning>,
        then: BlockId,
    ) -> Result1<BlockId> {
        self.pending_lengths.clear();
        self.enter_program_at(id, parameters, copies, returning, then, None, &[])
    }

    /// [MF] With the call convention 1024: where the object reference after RETURNING of a CALL is, for the check of what is
    /// in it when the program comes back. It is the first argument, or is not passed (UCA018). `None` too for one which is
    /// nowhere, whose check then says so.
    fn returned_first(&self, returning: Option<&Returning>) -> Option<Range<usize>> {
        match returning {
            Some(Returning::Item(to)) if matches!(&*to.kind, Kind::Object) => self.memory.during(RETURNING, || self.range(to)).ok(),
            _ => None,
        }
    }

    /// [MF] Where the item of RETURNING of the header is, as one more parameter (`Program::returning_storage`): in the
    /// item `to` of the program which calls, the current one, or in the data of program `id` itself, if nothing in COBOL
    /// activates it; `local` is where this call has its own data. True if it is in `to`, which then gets nothing when the
    /// program comes back. `held` is that of [`Machine::held_subscripts`].
    fn place_returning(&self, id: usize, parameters: &mut Vec<Option<Range<usize>>>, returning: Option<&Returning>, local: usize, held: &[usize]) -> Result1<bool> {
        let program = &self.programs[id];
        let (Some(own), Some(from)) = (program.returning_storage, &program.returning) else { return Ok(false) };
        let to = match returning {
            // "For an operand that is described as a variable-occurrence data item, the maximum length is used"
            // (HRLHLHPDF620S007).
            Some(Returning::Item(to)) => {
                let start = self.memory.during(RETURNING, || self.range_at(&Place { cut: None, ..to.clone() }, held))?.start;
                let end = start + held_length(to, held).unwrap_or_else(|| cobaltite_ir::returned_size(to));
                // [MF] A part of the item of the header can go beyond it, to the end of the storage there (HRLHLHEXAM04).
                let caller = if let Area::Outer(up) = to.area { self.outer(up) } else { self.current.program };
                let (base, known) = self.memory.during(RETURNING, || self.area_at(to.area, to.address))?;
                let all = cobaltite_ir::end_of_returned(&self.programs[caller], to).map(|n| base + n).or(known);
                Some(start..all.unwrap_or(end))
            }
            _ => None,
        };
        let is_shared = to.is_some();
        // Those of ENTRY statements are after it.
        let number = program.parameters.len();
        match program.entry_parameters.is_empty() {
            true => parameters.resize(number + 1, None),
            false => parameters.resize(parameters.len().max(number + 1), None),
        }
        parameters[number] = Some(to.unwrap_or(local + own..local + own + from.size));
        Ok(is_shared)
    }

    /// Calls a program where its procedure division starts, or at the entry point `entry`. `left_out`: see `cobaltite_ir::Taken`.
    #[allow(clippy::too_many_arguments)]
    fn enter_program_at(
        &mut self,
        id: usize,
        mut parameters: Vec<Option<Range<usize>>>,
        copies: Vec<Range<usize>>,
        returning: Option<&'a Returning>,
        then: BlockId,
        entry: Option<usize>,
        left_out: &[usize],
    ) -> Result1<BlockId> {
        let is_called_again = self.is_called_again(id)?;
        let base = self.load(id)?;
        let local = if is_called_again { self.activation(id) } else { base };
        let altered = is_called_again.then(|| std::mem::take(&mut self.loaded[id].as_mut().expect("it was called").altered));
        const NOTHING: &Returning = &Returning::Nothing;
        let held = self.take_held(returning)?;
        let returning = match self.place_returning(id, &mut parameters, returning, local, &held)? {
            true => Some(NOTHING),
            false => returning,
        };
        let performs = match is_called_again {
            false => std::mem::take(&mut self.loaded[id].as_mut().expect("it was loaded").sticky),
            true => Vec::new(),
        };
        let lengths = std::mem::take(&mut self.pending_lengths);
        let frame = Frame { program: id, base, parameters, returning, performs, ends: Ends::default(), then, declarative: None, copies, object: None, local, saved: KeptFrames::default(), again: None, given_null: std::mem::take(&mut self.pending_nulls), omitted_values: std::mem::take(&mut self.pending_omitted), first_returned: self.pending_returned.take(), held, invoke_held: Vec::new(), has_given_code: false, altered };
        self.callers.push(std::mem::replace(&mut self.current, frame));
        let is_little = self.programs[id].rules.is_little_endian;
        for (address, length) in lengths {
            let at = local + address;
            let bytes = if is_little { (length as u64).to_le_bytes() } else { (length as u64).to_be_bytes() };
            self.memory[at..at + 8].copy_from_slice(&bytes);
        }
        self.tell_addresses_at(entry, left_out)?;
        let program = &self.programs[id];
        Ok(entry.map_or(program.entry, |k| program.entries[k].start))
    }

    /// Both programs need RETURNING, with the same description. For GnuCOBOL programs do not
    /// have it, and give their RETURN-CODE. For Micro Focus a program without it gives what is
    /// in the system area, which has the size of an address, to an item of the same size
    /// (HRLHLHPDF804).
    fn check_returning(&mut self, id: usize, returning: Option<&Returning>) -> Result1<()> {
        let mut length = None;
        if let Some(Returning::Item(to)) = returning.filter(|r| matches!(r, Returning::Item(to) if to.part.is_some())) {
            let held = self.take_held(returning)?;
            length = held_length(to, &held);
            self.pending_held = Some(held);
        }
        cobaltite_ir::check_returning(self.rules().by_value, &self.programs[id], returning, length).map_err(Problem::Text)
    }

    /// [MF] A part of an item after RETURNING of a CALL whose length is only known now has to fit into the system area (UCA022), as the lowering
    /// wants it of the others.
    fn check_part_in_area(&self, returning: Option<&Returning>, held: &[usize]) -> Result1<()> {
        let program = &self.programs[self.current.program];
        match (returning, program.system_area) {
            (Some(Returning::Item(to)), Some(size)) => match held_length(to, held) {
                Some(own) if own > size => Err(Problem::Text(cobaltite_ir::beyond_system_area(&to.name, own, size, &program.unspecified))),
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }

    /// What [`Machine::held_subscripts`] gives, or gave when the CALL or INVOKE was checked: it is evaluated once.
    fn take_held(&mut self, returning: Option<&Returning>) -> Result1<Vec<usize>> {
        match self.pending_held.take() {
            Some(held) => Ok(held),
            None => self.held_subscripts(returning),
        }
    }

    /// Where the parameters of a program are. Those BY VALUE are in the copies which were
    /// made for them, as they are described by `values`, one for each parameter. `returned`: which of the arguments is the item after RETURNING or GIVING.
    fn parameters_for(&mut self, id: usize, arguments: &[Argument], values: &[Option<Place>], returned: Option<usize>) -> Result1<Vec<Option<Range<usize>>>> {
        self.eib_arguments(id, arguments)?;
        let program = &self.programs[id];
        let mut out = Vec::new();
        let mut nulls = Vec::new();
        let mut omitted_values = Vec::new();
        let mut lengths = Vec::new();
        self.pending_lengths.clear();
        for (i, a) in arguments.iter().enumerate() {
            let omitted_value = cobaltite_ir::omitted_value(values, i, a);
            let a = omitted_value.as_ref().unwrap_or(a);
            // The omitted-argument condition of the parameter is true all the same, and of one it is passed on for.
            if omitted_value.is_some() || self.whole_parameter(a).is_some_and(|n| self.current.omitted_values.contains(&n)) {
                omitted_values.push(i);
            }
            let mut null = false;
            let range = match a.passing {
                Passing::Omitted => {
                    null = a.null;
                    None
                }
                // For GnuCOBOL what has no address is the same.
                _ if self.is_missing(a) => None,
                _ => match self.passes_omitted(a)? {
                    Some(n) => {
                        null = self.passes_on(n, a)?;
                        None
                    }
                    None if self.rules().has_gnucobol_pointers() && a.place.address == 0 && self.has_no_address(a.place.area) => {
                        null = true;
                        None
                    }
                    None if returned == Some(i) => Some(self.memory.during(RETURNING, || self.argument_range(a))?),
                    None => Some(self.argument_range(a)?),
                },
            };
            nulls.push(null);
            let passed = cobaltite_ir::passed(self.rules().by_value, program, values, i, a, range.is_some()).map_err(Problem::Text)?;
            if let Some(entry) = program.any_length_parameter(i) {
                if range.is_some() && !matches!(a.passing, Passing::Omitted) {
                    let length = match &a.length {
                        cobaltite_ir::ArgumentLength::OfPlace => self.range(&a.place)?.len(),
                        cobaltite_ir::ArgumentLength::Of(place) => self.range(place)?.len(),
                        cobaltite_ir::ArgumentLength::NotTold(_) => 0,
                    };
                    lengths.push((entry.count, length));
                }
            }
            out.push(match (passed, range) {
                // Where a parameter BY VALUE is in the copy for it, which is changed if its
                // bytes are to be in the other order.
                (cobaltite_ir::Passed::Value { size, reverses }, Some(range)) => {
                    let range = range.start..range.start + size;
                    if reverses {
                        self.memory[range.clone()].reverse();
                    }
                    Some(range)
                }
                (_, range) => range,
            });
        }
        self.pending_nulls = nulls;
        self.pending_omitted = omitted_values;
        self.pending_lengths = lengths;
        Ok(out)
    }

    /// The formal parameter of the calling program which the argument is, whole, or is the copy of, if the
    /// omitted-argument condition of that parameter is true: the program which is called finds its parameter omitted
    /// too (HRLHLHPDF60L; ISO/IEC FCD 1989:2001 8.8.4.1.7, general rule 1c, which names no way of passing).
    /// - BY REFERENCE: the parameter itself, also as the record of ADDRESS OF it; a part of it uses its storage, which
    ///   it does not have. Only by the rules of Micro Focus and GnuCOBOL (`Program::parameter_items`).
    /// - [MF] BY CONTENT and BY VALUE: the copy of it, which was not made (`Program::parameter_copies`).
    fn passes_omitted(&self, a: &Argument) -> Result1<Option<usize>> {
        let program = &self.programs[self.current.program];
        let Some(n) = self.whole_parameter(a) else { return Ok(None) };
        let omitted = self.parameter(self.current.program, n).is_none();
        match self.parameter_address(n) {
            // [MF] The page tells only of the condition, not of the storage which SET ADDRESS gave the parameter.
            Some(true) if omitted && !program.gnucobol_omitted => Err(Problem::Text(format!(
                "not supported: {}, a formal parameter which was omitted and then given an address by SET ADDRESS, passed on in a CALL, \
                 as HRLHLHPDF60L (general rule 1c) tells only of its omitted-argument condition, not of what the program which is called \
                 then gets",
                self.programs[self.current.program].parameter_name(n)
            ))),
            // What its address is now: [GC] as cobc 3.2 (measured 2026-12-25), the storage which SET ADDRESS gave it; a null
            // address which SET ADDRESS gave it is passed as one (`has_no_address`), and for Micro Focus it has none.
            Some(true) => Ok(None),
            Some(false) if !omitted => Ok(None),
            _ => Ok(omitted.then_some(n)),
        }
    }

    /// The formal parameter of the current program which the argument is, whole, or is the copy of.
    fn whole_parameter(&self, a: &Argument) -> Option<usize> {
        let program = &self.programs[self.current.program];
        match a.place.area {
            _ if a.is_copy && matches!(a.place.area, Area::Own) => program.parameter_copies.iter().find(|(at, _)| *at == a.place.address).map(|&(_, n)| n),
            _ if !matches!(a.passing, Passing::Reference) || a.place.address != 0 || a.place.part.is_some() || !a.place.subscripts.is_empty() => None,
            Area::Parameter(n) => program.parameter_item(n).filter(|&i| a.place.item == Some(i)).map(|_| n),
            Area::Based(b) => program.based.get(b).filter(|b| a.place.item.is_some_and(|i| b.has(i))).and_then(|b| b.parameter).filter(|&n| program.parameter_item(n).is_some()),
            _ => None,
        }
    }

    /// Whether the formal parameter `n` of the current program has an address now, if ADDRESS OF it is used (its based
    /// record), which SET ADDRESS can change.
    fn parameter_address(&self, n: usize) -> Option<bool> {
        let program = self.current.program;
        let b = self.programs[program].based.iter().position(|b| b.parameter == Some(n))?;
        Some(self.address_of_based(program, b) != 0)
    }

    /// [GC] The omitted formal parameter `n` of the calling program is passed on as `a`: the point UCA001, as no
    /// document of GnuCOBOL tells it; `measured` passes it on omitted, as cobc 3.2 does (measured 2026-12-25). Whether it
    /// was a null address (UCA002) goes with it.
    fn passes_on(&self, n: usize, a: &Argument) -> Result1<bool> {
        if self.programs[self.current.program].gnucobol_omitted {
            use cobaltite_rules::unspecified::registry;
            let place = format!(
                "{} is a formal parameter which is omitted, passed on BY REFERENCE in a CALL, which no document of GnuCOBOL tells; \
                 cobc 3.2 passes it on as omitted (measured 2026-12-25)",
                a.place.name
            );
            registry().decide("UCA001", self.policy()).noted().map_err(|r| Problem::Text(r.with(&place)))?;
        }
        Ok(self.current.given_null.get(n).copied().unwrap_or(false))
    }

    /// [MF] Whether the operation is the copy BY CONTENT or BY VALUE of a whole formal parameter which is omitted, for a
    /// CALL, which passes it on as omitted (see [`Self::passes_omitted`]), or puts x"00" into the copy for DELIMITED of a
    /// call prototype (HRLHLHDPF602): it is not made.
    fn copies_omitted(&self, operation: &Operation) -> bool {
        let program = &self.programs[self.current.program];
        if program.parameter_copies.is_empty() {
            return false;
        }
        let to = match operation {
            Operation::Move { from: Operand::Item(_), to } if to.len() == 1 => &to[0],
            Operation::String { into, .. } => into,
            _ => return false,
        };
        matches!(to.area, Area::Own)
            && program.parameter_copies.iter().any(|&(at, n)| at == to.address && self.parameter(self.current.program, n).is_none() && self.parameter_address(n) != Some(true))
    }

    /// What a program can use of an argument.
    fn argument_range(&self, a: &Argument) -> Result1<Range<usize>> {
        let range = self.range(&a.place)?;
        let (start, known) = self.area_at(a.place.area, a.place.address)?;
        let end = a.end.map(|end| start + end).or(known).unwrap_or(range.end);
        Ok(range.start..end)
    }

    /// Whether the end of the range of any active PERFORM of the program which is executed comes back, not only that of
    /// the innermost one (run.performs-left).
    fn any_end_comes_back(&self) -> bool {
        self.programs[self.current.program].rules.performs_left == PerformsLeft::AnyEndComesBack
    }

    /// Where a range of the current program's frames is: in the storage of the call if it is `is_local`, else in the program's memory.
    fn frame_range(&self, r: &Range<usize>) -> Range<usize> {
        let p = &self.programs[self.current.program];
        if p.is_local(r.start) {
            self.current.local + r.start..self.current.local + r.end
        } else {
            self.current.base + r.start..self.current.base + r.end
        }
    }

    /// Keeps one of the frames of the program which is executed.
    fn save_frame(&mut self, n: usize) {
        let ranges = self.programs[self.current.program].frames[n].clone();
        let memory = &self.memory;
        let actual: Vec<Range<usize>> = ranges.iter().map(|r| self.frame_range(r)).collect();
        let parts = actual.iter().map(|r| memory.peek(r.clone()));
        self.current.saved.keep(n, self.current.performs.len(), parts);
        for r in &actual {
            memory.writers(r.clone()).iter().for_each(|w| self.current.saved.add(&w.to_ne_bytes()));
        }
        let marks = KeptMarks::of(&self.undefined, &self.unknown, actual.iter().cloned());
        self.current.saved.keep_marks(marks);
    }

    /// Gives it back. What was kept by a PERFORM which did not come back is left.
    fn restore_frame(&mut self, n: usize) {
        let ranges = self.programs[self.current.program].frames[n].clone();
        let actual: Vec<Range<usize>> = ranges.iter().map(|r| self.frame_range(r)).collect();
        let (memory, undefined, unknown) = (&mut self.memory, &mut self.undefined, &mut self.unknown);
        self.current.saved.give_back(n, self.current.performs.len(), |kept, marks| {
            let (kept, writers) = kept.split_at(actual.iter().map(|r| r.len()).sum());
            let writers: Vec<u32> = writers.chunks_exact(4).map(|w| u32::from_ne_bytes(w.try_into().unwrap())).collect();
            let mut at = 0;
            for r in &actual {
                let writers = writers.get(at..at + r.len()).unwrap_or_default();
                memory.put_back(r.clone(), writers).copy_from_slice(&kept[at..at + r.len()]);
                at += r.len();
            }
            KeptMarks::give_back(marks, undefined, unknown, actual.iter().cloned());
        });
    }

    /// The PERFORM is active from now on.
    fn start_perform(&mut self, performed: Performed) {
        if self.any_end_comes_back() {
            self.current.ends.add(self.current.performs.len(), performed.last);
        }
        self.current.performs.push(performed);
    }

    /// The PERFORM which comes back at the end of `procedure`, if one does: the innermost one, if
    /// it ends there, or with PERFORM-TYPE"OSVS" and the like the last of those which do, see
    /// [`cobaltite_runtime::performs`]. With `any-end-comes-back` it is the last of those which do too, and ends all after it.
    fn returned(&mut self, procedure: ProcedureId) -> Option<Performed> {
        let (any_end, program) = (self.any_end_comes_back(), self.current.program);
        let Frame { performs, ends, .. } = &mut self.current;
        if let Some(buckets) = &self.programs[program].buckets {
            let i = buckets.returning(performs.iter().map(|p| p.last), procedure);
            return i.map(|i| performs.remove(i));
        }
        if !any_end {
            return performs.pop_if(|p| p.last == procedure);
        }
        if let Some(i) = ends.find(procedure, |i| performs.get(i).map(|p| p.last)) {
            performs.truncate(i + 1);
            return performs.pop();
        }
        // One of the call around this one, as of a GLOBAL declarative, does not come back here (measured, CTL-242).
        None
    }

    /// Back to the program which called this one. `giving` is what GIVING put into the
    /// system area, instead of RETURN-CODE.
    /// `by_exit`: by EXIT PROGRAM, which can close the files of the program, see
    /// `Program::exit_closes_files` in cobaltite-ir.
    fn leave(&mut self, giving: Option<&'a Place>, by_exit: bool) -> Result1<Option<BlockId>> {
        if self.current.declarative.is_some() {
            return Err(Problem::Text("the program cannot come back while it executes a GLOBAL declarative for another one".into()));
        }
        if let Some(then) = self.leaves_level()? {
            return Ok(Some(then));
        }
        let Some(caller) = self.callers.pop() else {
            // The runner called this test suite.
            if by_exit && self.programs[self.current.program].exit_closes_files {
                self.close_files(self.current.program)?;
            }
            self.given = giving;
            return Ok(None);
        };
        if by_exit && self.programs[self.current.program].exit_closes_files {
            if let Err(problem) = self.close_files(self.current.program) {
                self.callers.push(caller);
                return Err(problem.into());
            }
        }
        let program = &self.programs[self.current.program];
        let is_area = program.rules.by_value == ByValue::SystemArea && program.returning.is_none();
        let (from, given) = match self.given_back(program, giving, is_area) {
            Ok(back) => back,
            Err(problem) => {
                self.callers.push(caller);
                return Err(problem);
            }
        };
        // What GIVING of the CALL names has the type and usage of what was given (HRLHLHPDF804).
        if let (Some(Returning::Item(to)), true) = (self.current.returning, is_area) {
            if let Some(text) = cobaltite_ir::refused_given(program, &from, to) {
                self.callers.push(caller);
                return Err(Problem::Text(text));
            }
        }
        if let (None, true) = (self.current.returning, is_area) {
            if let Some(text) = cobaltite_ir::refused_return_code(program, &from, &self.programs[caller.program].unspecified) {
                self.callers.push(caller);
                return Err(Problem::Text(text));
            }
        }
        // [GC, ISO 1985] The item of RETURNING in the header goes to RETURN-CODE as its bytes, which have to be as many.
        if self.current.returning.is_none() {
            if let Some(text) = cobaltite_ir::refused_returning_item(&self.programs[caller.program], program, given.len()) {
                self.callers.push(caller);
                return Err(Problem::Text(text));
            }
        }
        // [MF] It gives its RETURN-CODE back, of which a routine for byte-stream files need not have told what it is (UCA051, UCA053).
        let is_code = program.follows_statuses && giving.is_none() && program.returning.is_none();
        let untold = if is_code { Some(self.range(&program.return_code)?) } else { None };
        if let (Some(_), Some(Returning::Item(_))) = (&untold, self.current.returning) {
            if let Err(problem) = self.check_all(&[&program.return_code]) {
                self.callers.push(caller);
                return Err(problem);
            }
        }
        self.cics.left(self.callers.len());
        let depth = self.callers.len();
        self.not_understood.retain(|n| n.0 <= depth);
        self.came_back_to(depth);
        // The item which `place_returning` found, and not the program's own data, which it takes if nothing in COBOL called it. [MF] The result of
        // a function of the user keeps the marks of what the function gave no value.
        let is_function = matches!(program.unit, cobaltite_ir::Unit::Function);
        let code_of_function = if is_function && self.current.has_given_code { Some((program, self.range(&program.return_code)?)) } else { None };
        let settled = program.returning_storage.filter(|_| !is_function && matches!(self.current.returning, Some(Returning::Nothing))).and_then(|own| {
            let at = self.current.parameters.get(program.parameters.len())?.clone()?;
            // The item alone, and not all which a part of it could reach.
            let size = program.returning.as_ref().map_or(at.len(), |from| from.size);
            (at.start != self.current.local + own).then_some(at.start..at.end.min(at.start + size))
        });
        self.returned_at = settled.or_else(|| self.current.first_returned.take());
        let left = std::mem::replace(&mut self.current, caller);
        if let Some(altered) = &left.altered {
            self.loaded[left.program].as_mut().expect("it was called").altered = altered.clone();
        }
        if self.programs[left.program].buckets.as_ref().is_some_and(|b| b.sticky) {
            let sticky = left.performs.into_iter().filter(|p| p.debugs.is_none()).collect();
            self.loaded[left.program].as_mut().expect("it was called").sticky = sticky;
        }
        // Where the item of the CALL is now, with the subscripts of before it if those count (`holds_returning_subscripts`).
        let gives_to = match left.returning {
            Some(Returning::Item(to)) => Some(self.range_at(to, &left.held)?),
            _ => None,
        };
        if let Some(range) = &gives_to {
            self.defines(range);
        } else if let Some(at) = self.returned_at.clone() {
            self.undefined.defines(at);
        }
        let is_other_number = program.returning.is_none() && !cobaltite_ir::is_same_number(&program.return_code, &self.programs[self.current.program].return_code);
        match left.returning {
            // The bytes of the system area, as the item is described as what is given.
            Some(Returning::Item(to)) if is_area => {
                let range = gives_to.expect("an item has a place");
                // RETURN-CODE is COMP, and gets it as without GIVING, by a MOVE.
                if cobaltite_ir::is_register_code(to) {
                    let moved = cobaltite_runtime::external_float::with_names(&from.name, &to.name, || {
                        move_to(&to.kind, &mut self.memory[range], Source::Item(&from.kind, &given))
                    });
                    moved.map_err(|f| not_valid(f, &Operand::Item(from.clone()), &given))?;
                } else {
                    // Of an integer a shorter alphanumeric item gets the first bytes.
                    let size = range.len();
                    self.memory[range].copy_from_slice(&given[..size]);
                }
            }
            Some(Returning::Item(to)) if cobaltite_ir::returns_bytes(program.rules.by_value, &to.kind) => {
                let range = gives_to.expect("an item has a place");
                let operand = Operand::Item(from.clone());
                move_to(&Kind::Text, &mut self.memory[range], Source::Item(&Kind::Text, &given)).map_err(|f| not_valid(f, &operand, &given))?;
            }
            Some(Returning::Item(to)) => {
                let range = gives_to.expect("an item has a place");
                let operand = Operand::Item(from.clone());
                // [MF] COMP without a value: CALL RETURNING into a binary item (HRCDRHCDIR1Z).
                self.comp_fits(to, &range, Source::Item(&from.kind, &given))?;
                let moved = cobaltite_runtime::external_float::with_names(&from.name, &to.name, || {
                    move_to(&to.kind, &mut self.memory[range], Source::Item(&from.kind, &given))
                });
                moved.map_err(|f| not_valid(f, &operand, &given))?;
            }
            Some(Returning::Nothing) => {}
            // RETURN-CODE gets the system area as a MOVE of COMP-5 of its size (HRLHLHPDF804), and so that of a program whose RETURN-CODE is
            // described otherwise, as in another dialect.
            None if is_area || is_other_number => {
                let return_code = &self.programs[self.current.program].return_code;
                let range = self.range(return_code)?;
                self.defines(&range);
                let operand = Operand::Item(from.clone());
                self.current.has_given_code = true;
                self.comp_fits(return_code, &range, Source::Item(&from.kind, &given))?;
                let moved = cobaltite_runtime::external_float::with_names(&from.name, &return_code.name, || {
                    move_to(&return_code.kind, &mut self.memory[range], Source::Item(&from.kind, &given))
                });
                moved.map_err(|f| not_valid(f, &operand, &given))?;
            }
            None => {
                let to = self.range(&self.programs[self.current.program].return_code)?;
                self.defines(&to);
                self.memory[to].copy_from_slice(&given);
                self.current.has_given_code = true;
            }
        }
        if let Some((function, at)) = code_of_function {
            self.code_of_function(function, at)?;
        }
        // [MF] What its RETURN-CODE does not tell goes with it: it is asked where that is looked at (UCA051, UCA053).
        if let (None, Some(from)) = (left.returning, untold) {
            let to = self.range(&self.programs[self.current.program].return_code)?;
            self.undefined.pass(from, to);
        }
        for part in &self.programs[left.program].local {
            self.forget(left.local + part.start..left.local + part.end);
        }
        if left.local != left.base {
            self.for_calls -= self.programs[left.program].own_span().len();
            self.loaded[left.program].as_mut().expect("it was called").spare.push(left.local);
        }
        for copy in left.copies {
            self.forget(copy);
        }
        if self.programs[left.program].is_initial {
            self.memory_outlives(left.program);
            self.unload(left.program)?;
        }
        if let Some(block) = left.again {
            self.repeats = true;
            return Ok(Some(block));
        }
        Ok(Some(left.then))
    }

    /// What a program gives back when it comes back, and its bytes. For Micro Focus, if it has no
    /// RETURNING in its header, that is the system area, which has the size of an address: as
    /// GIVING of GOBACK or EXIT PROGRAM left it, or else with the RETURN-CODE of the program,
    /// as a MOVE to COMP-5 of that size would put it there (HRLHLHPDF804, HRLHLHPDF907).
    /// Otherwise the item after RETURNING, or the RETURN-CODE.
    fn given_back(&self, program: &Program, giving: Option<&Place>, is_area: bool) -> Result1<(Place, Vec<u8>)> {
        let return_code = &program.return_code;
        if !is_area {
            let from = program.returning.as_ref().unwrap_or(return_code);
            // [MF] It is in the storage of the program which called.
            if program.returning_storage.is_some() && matches!(self.current.returning, Some(Returning::Nothing)) {
                return Ok((from.clone(), Vec::new()));
            }
            self.check_known(&[from])?;
            return Ok((from.clone(), self.memory[self.range(from)?].to_vec()));
        }
        if let Some(given) = giving {
            self.check_known(&[given])?;
            return Ok((given.clone(), self.memory[self.range(given)?].to_vec()));
        }
        self.check_known(&[return_code])?;
        let (size, number) = cobaltite_ir::system_area(program).map_err(Problem::Text)?;
        let area = Place { kind: std::rc::Rc::new(Kind::Number(number)), size, ..return_code.clone() };
        let (code, mut bytes) = (&self.memory[self.range(return_code)?], vec![0; area.size]);
        move_to(&area.kind, &mut bytes, Source::Item(&return_code.kind, code)).map_err(|f| not_valid(f, &Operand::Item(return_code.clone()), code))?;
        Ok((area, bytes))
    }

    /// The next call of a program starts it anew, and those in it.
    fn unload(&mut self, id: usize) -> Result1<()> {
        if self.is_active(id) {
            return Err(Problem::Text(programs::cancelled_before_it_came_back(&self.programs[id].name)));
        }
        if let Some(l) = self.loaded[id].as_mut().filter(|l| !l.is_cancelled) {
            l.is_cancelled = true;
            let base = l.base;
            // [MF] STICKY-LINKAGE"2": in the initial state links are NULL again (HRCDRHCDIR6S).
            self.kept_copies.retain(|&(program, _)| program != id);
            self.close_files(id)?;
            let own = base..base + self.programs[id].memory.len();
            // What the next CALL finds there is as at first: nothing of it is undefined.
            self.forget(own);
            // [MF] What it has from CBL_ALLOC_MEM goes with it (HRCLRHCALL1B).
            for address in self.addresses.get_mut().owned_by(id) {
                self.give_back(address);
            }
        }
        for i in 0..self.programs.len() {
            if self.programs[i].parent == Some(id) {
                self.unload(i)?;
            }
        }
        Ok(())
    }

    /// Where the run goes on after INVOKE, `then`, unless the INVOKE ends it.
    fn after_invoke(&mut self, then: BlockId) -> Result1<Option<BlockId>> {
        if self.is_stopping {
            self.stops_service()?;
            return Ok(None);
        }
        Ok(Some(then))
    }

    fn next(&mut self, at: BlockId, end: &'a End) -> Result1<Option<BlockId>> {
        // [MF] HOSTFD (HRCDRHCDIR8S): files whose record area is there only while they are open.
        self.check_hostfd_end(end)?;
        self.memory.passes(self.callers.len(), end);
        self.memory.listed(self.callers.len(), end, || {
            let program = &self.programs[self.current.program];
            [undefined::end_uses_before_call(program, end), cobaltite_ir::unknown::end_places(end, program)]
        });
        // [MF] A routine which is executed asks itself for the bytes which it reads, and forgets only the marks of those which it puts.
        let mut is_routine = false;
        // The marks can be forgotten before the CALL is executed.
        self.had_undefined = !self.is_quiet && !self.undefined.is_empty();
        if self.had_undefined {
            let program = &self.programs[self.current.program];
            if let End::Call { program: Operand::Item(name), .. } = end {
                self.check_all(&cobaltite_ir::unknown::place_uses(name))?;
            }
            is_routine = self.calls_routine(end);
            if !is_routine && !self.programs[self.current.program].unset.is_empty() {
                let passed: Vec<Range<usize>> = undefined::called(end).into_iter().flat_map(|c| c.arguments).filter(|(_, r)| *r).filter_map(|(p, _)| self.range_if_there(p).ok().flatten()).collect();
                passed.into_iter().for_each(|r| self.undefined.passed_on(r));
            }
            let used = if is_routine { undefined::end_uses_of_routine(program, end) } else { undefined::end_uses_before_call(program, end) };
            self.check_places(&used, checks::end_passes_over(end))?;
        }
        if undefined::called(end).is_some() {
            if !self.undefined.is_empty() && !is_routine {
                self.forget_called(end);
            }
        }
        if !self.unknown.is_empty() {
            self.check_known_at_end(end)?;
        }
        Ok(Some(match *end {
            End::Jump(b) => b,
            End::Branch { ref condition, yes, no } => {
                let holds = self.condition(condition)?;
                self.decided(holds);
                if holds { yes } else { no }
            }
            End::Altered { paragraph, otherwise } => {
                self.current_program().altered.get(&paragraph).copied().unwrap_or(otherwise)
            }
            End::Switch { ref on, ref targets, otherwise } => {
                let n = self.evaluate(on)?.to_integer();
                n.and_then(|n| usize::try_from(n - 1).ok()).and_then(|n| targets.get(n)).copied().unwrap_or(otherwise)
            }
            End::Perform { first, last, then, again } => {
                if let Some(buckets) = &self.programs[self.current.program].buckets {
                    let active = self.current.performs.iter().map(|p| (p.by, p.last));
                    if let Some(text) = buckets.refused(active, at, last) {
                        return Err(Problem::Text(text));
                    }
                    self.start_perform(Performed { by: at, last, then, debugs: None });
                    return Ok(Some(first));
                }
                // If this one is still active it was left by a GO TO, where a
                // PERFORM must not be executed within itself. So all since
                // then were left as well.
                // With `again` nothing is looked for: the search would take longer with each which is active.
                let left = if again { None } else { self.current.performs.iter().position(|p| p.by == at) };
                if let Some(i) = left {
                    self.current.performs.truncate(i);
                }
                if again && self.current.performs.len() >= MOST_PERFORMS {
                    return Err(Problem::Text(too_deep()));
                }
                self.start_perform(Performed { by: at, last, then, debugs: None });
                first
            }
            End::Debug { first, last, then, ref subscripts } => {
                let debugs = Some(Box::new((self.outcome, self.declared.take())));
                for (to, n) in subscripts {
                    let n = self.evaluate(n)?;
                    self.put(to, n, false, false)?;
                }
                self.start_perform(Performed { by: at, last, then, debugs });
                first
            }
            End::Return { procedure, next } => match self.returned(procedure) {
                Some(p) => {
                    if let Some(before) = p.debugs {
                        (self.outcome, self.declared) = *before;
                    }
                    self.is_back = true;
                    p.then
                }
                None if self.current.declarative == Some(procedure) => {
                    if let Some(n) = self.programs[self.current.program].declared_counts {
                        self.restore_frame(n);
                    }
                    let needed_by = self.callers.pop().expect("the program which had the error");
                    self.came_back_to(self.callers.len());
                    std::mem::replace(&mut self.current, needed_by).then
                }
                None => next,
            },
            End::Declare { file, then, otherwise } => match self.declared.take() {
                None => otherwise,
                Some(i) => {
                    let Declarative { outer, first, last, .. } = self.programs[self.current.program].files[file].declaratives[i];
                    let program = self.outer(outer);
                    let is_it = |f: &Frame| f.declarative == Some(last) || f.performs.iter().any(|p| p.last == last);
                    if self.callers.iter().chain([&self.current]).any(|f| f.program == program && is_it(f)) {
                        let name = &self.programs[program].procedures[last];
                        return Err(Problem::Text(format!("the declarative {name} is needed again before it has come to its end")));
                    }
                    if outer == 0 {
                        self.start_perform(Performed { by: at, last, then, debugs: None });
                        return Ok(Some(first));
                    }
                    let (base, _) = self.area_of(Area::Outer(outer))?;
                    let around = self.callers.iter().rev().find(|f| f.program == program);
                    let (parameters, given_null, omitted_values) = around.map_or_else(Default::default, |f| (f.parameters.clone(), f.given_null.clone(), f.omitted_values.clone()));
                    let local = self.local_of(program);
                    let frame = Frame { program, base, parameters, returning: None, performs: Vec::new(), ends: Ends::default(), then, declarative: Some(last), copies: Vec::new(), object: None, local, saved: KeptFrames::default(), again: None, given_null, omitted_values, first_returned: None, held: Vec::new(), invoke_held: Vec::new(), has_given_code: false, altered: None };
                    self.callers.push(std::mem::replace(&mut self.current, frame));
                    if let Some(n) = self.programs[program].declared_counts {
                        self.save_frame(n);
                    }
                    first
                }
            },
            End::XmlEvent(ref p) => self.xml_event(at, p)?,
            End::StopSort { file, implied, next } => match self.stop_sort(file, implied)? {
                Some(after) => {
                    self.is_back = true;
                    after
                }
                None => next,
            },
            End::Call { ref program, ref arguments, ref returning, convention, then, otherwise, ref letters } => {
                self.call(program, arguments, returning.as_ref(), convention, then, otherwise, letters.as_deref())?
            }
            End::Chain { ref program, ref arguments, ref moves, otherwise } => self.chain(program, arguments, moves, otherwise)?,
            End::Activate { ref function, ref arguments, ref result, then } => self.activate(function, arguments, result, then)?,
            End::Cics { ref command, then } => return self.cics(command, then),
            End::Dli { ref command, then } => {
                crate::description::dli::exec::Commands::exec_dli(self, command)?;
                return Ok(Some(then));
            }
            End::Invoke(ref invoke) => {
                let then = self.invoke(invoke)?;
                return self.after_invoke(then);
            }
            End::Leave { or: Some(or), .. } if self.callers.len() == self.cics.depth() && !self.programs[self.current.program].is_suite => or,
            End::Leave { ref given, or } => {
                let then = self.leave(given.as_ref(), or.is_some())?;
                // The service program of OpenTP1 came back, and not one which it called.
                return Ok(then.filter(|_| self.serving != Some(self.callers.len())));
            }
            End::Stop { ref given } => {
                self.stops_service()?;
                self.given = given.as_ref();
                return Ok(None);
            }
        }))
    }

    // -- operations ----------------------------------------------------------

    /// `lasting`: the same operation, if it is one of a block; one which is made where it is executed has none.
    fn operation(&mut self, operation: &Operation, lasting: Option<&'a Operation>, position: &Position) -> Result1<()> {
        if self.copies_omitted(operation) {
            return Ok(());
        }
        // [MF] HOSTFD (HRCDRHCDIR8S): files whose record area is there only while they are open.
        self.check_hostfd_operation(operation, position)?;
        self.memory.listed(self.callers.len(), operation, || {
            let program = &self.programs[self.current.program];
            [undefined::uses(program, operation), cobaltite_ir::unknown::places(operation, Some(program)).unwrap_or_default()]
        });
        // None can come up later in the operation: a MOVE only moves on what is there.
        let looks = !self.is_quiet && !self.undefined.is_empty();
        let has_bytes = looks || !self.unknown.is_empty();
        let first = if has_bytes { self.look_before(operation, lasting)? } else { usize::MAX };
        let turns = Turns { operation, first };
        match operation {
            Operation::SortBegin { .. } | Operation::SortTable { .. } | Operation::Return { .. } | Operation::SortEnd { .. } => {
                self.raise(Exception::Unknown("SORT and MERGE"));
            }
            Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } => {
                self.raise(Exception::Unknown("a statement for messages"));
            }
            Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) => {
                self.raise(Exception::Unknown("a statement for the screen"));
            }
            Operation::Sql(_) => self.raise(Exception::Unknown("a statement of SQL")),
            Operation::Markup(_) => self.raise(Exception::Unknown("a statement for XML or JSON")),
            _ => {}
        }
        match operation {
            Operation::Count(probe) => {
                if let Some(coverage) = self.coverage.as_mut() {
                    coverage.counts[self.current.program][*probe] += 1;
                }
                if let Some(shared) = self.coverage_shared.as_ref() {
                    shared.lock().unwrap().counts[self.current.program][*probe] += 1;
                }
            }
            Operation::Move { from, to } => {
                let mut late = std::mem::take(&mut self.late_shares);
                // Of a function, which `check_known_in` let it use: before it is settled.
                let of_function = match from {
                    Operand::Function(f) => self.unknown_of_function(f)?,
                    _ => Vec::new(),
                };
                let again = from.is_read_again(self.rules(), to);
                let settled = self.settled(from)?;
                let from = settled.as_ref().unwrap_or(from);
                // A copy, as a target can overlap it.
                // Where the source is, found once: [GC] run.zoned-moves makes its sign valid there.
                let mut source_at = match from {
                    Operand::Item(p) => Some(self.range(p)?),
                    _ => None,
                };
                if let (Some((p, size)), Some(at)) = (cobaltite_ir::held::copied_part(operation), &source_at) {
                    let width = p.part.as_ref().map_or(1, |part| part.width);
                    if at.len() > size {
                        // The rest of the item can be more than what was passed, so nothing looks at that.
                        let start = p.part.as_ref().map(|part| self.evaluate(&part.start)).transpose()?.and_then(|n| n.to_integer()).unwrap_or(1);
                        let text = cobaltite_runtime::shared::copy_too_short(&p.name, start, at.len() / width, size / width);
                        return Err(Problem::Text(text));
                    }
                }
                let mut copy = source_at.clone().map_or_else(Vec::new, |at| self.memory[at].to_vec());
                // Whether no target can change where the source is.
                let fixed = to.len() <= 1 || matches!(from, Operand::Item(p) if p.subscripts.is_empty() && p.slides.is_none() && p.cut.is_none() && p.part.is_none());
                // What is not known of the characters it moves, which `check_known_in` let it move.
                let mut taken = match from {
                    Operand::Item(p) if !self.unknown.is_empty() => self.unknown.taken(&self.range(p)?),
                    _ => of_function,
                };
                // The marks of the bytes it moves as they are, see [`cobaltite_ir::undefined::carries`].
                // [MF] FASTINIT copies the FILLER items of the first element of a table to the other elements: their marks go with the
                // bytes, also those of ACCEPT ... FROM ENVIRONMENT, and the source is no use of its bytes (HRLHLHPDF90B).
                let fast_copy = !self.undefined.is_empty() && undefined::first_element_copy(operation).is_some();
                let mut carried = match from {
                    Operand::Item(p) if fast_copy => Some(self.undefined.kept(&self.range(p)?)),
                    Operand::Item(p) if looks && undefined::carries(&self.programs[self.current.program], p, to) => {
                        Some(self.undefined.take(self.range(p)?, &p.name).map_err(Problem::Text)?)
                    }
                    _ => None,
                };
                let mut moved_over = false;
                for (i, t) in to.iter().enumerate() {
                    // [MF] Behind one which the characters went to one by one, `moved_over` stops for each.
                    let sent_at = source_at.as_ref().filter(|_| !moved_over).map(|at| (&copy[..], at.start));
                    self.look_at_turn(turns, i)?;
                    let filled = self.shares_late(&mut late, i, sent_at)?;
                    // [GC] What is there now, as an earlier target can have changed it, or the number of occurrences which tells
                    // how long it is and where.
                    if let (Operand::Item(p), true) = (from, again && i > 0) {
                        let at = self.range(p)?;
                        copy = self.memory[at.clone()].to_vec();
                        if !self.unknown.is_empty() {
                            taken = self.unknown.taken(&at);
                        }
                        if let Some(carried) = &mut carried {
                            *carried = self.undefined.take(at.clone(), &p.name).map_err(Problem::Text)?;
                        }
                        source_at = Some(at);
                    }
                    // [IBM] One character fills a justified item too.
                    let fill = filled.filter(|_| !matches!(&*t.kind, Kind::Text)).map(|_| vec![copy[0]; copy.len()]);
                    let source = match from {
                        Operand::Item(p) => Source::Item(&p.kind, fill.as_ref().unwrap_or(&copy)),
                        other => constant(other),
                    };
                    let range = self.range(t)?;
                    // [GC] run.zoned-moves: cobc 3.2 gives zeros or bytes of the source where the target shares bytes with it.
                    if let (Operand::Item(p), Some(at)) = (from, &source_at) {
                        if at.start < range.end && range.start < at.end && cobaltite_runtime::zoned_overlap_refused(&p.kind, &t.kind) {
                            return Err(Problem::Text(cobaltite_runtime::ZONED_OVERLAP.to_string()));
                        }
                    }
                    // [MF] COMP without a value: a MOVE of a number which does not fit a binary item (HRCDRHCDIR1Z).
                    if self.programs[self.current.program].comp_overflow_undefined
                        && cobaltite_runtime::comp_overflows_by_move(&t.kind, self.memory.peek(range.clone()), source).map_err(|f| not_valid(f, from, &copy))?
                    {
                        return Err(Problem::Text(cobaltite_runtime::comp_overflow_text(&t.name)));
                    }
                    // [MF] A bit item changes only its own bits: what is not known of the others of its bytes stays so.
                    if !matches!(&*t.kind, Kind::Bits(b) if !b.is_whole()) {
                        self.defines(&range);
                    }
                    let byte_moves = self.programs[self.current.program].byte_moves;
                    if let (true, Operand::Item(p)) = (moved_over, from) {
                        return Err(Problem::Text(cobaltite_runtime::moved_over(&p.name)));
                    }
                    let fills = self.programs[self.current.program].fills_forward && matches!(&*t.kind, Kind::Text);
                    let overlap = match (byte_moves, from) {
                        // They go there one by one as if no copy was made: it has the characters which are still there, or fills it.
                        (_, Operand::Item(p)) if filled.is_some() && (byte_moves.is_some() || fills) => source_at.clone().zip(filled).map(|(at, d)| (at, d, p)),
                        // Where it was: an earlier target can have changed a subscript of it.
                        (_, Operand::Item(p)) if byte_moves.is_some() || fills => {
                            let at = source_at.clone().expect("an item has a place");
                            cobaltite_runtime::forward_overlap(&p.kind, at.clone(), &t.kind, range.start).map(|d| (at, d, p))
                        }
                        _ => None,
                    };
                    // What is not known of characters which go one by one.
                    let mut over = filled.filter(|_| !taken.is_empty()).map(|distance| cobaltite_runtime::unknown::moved_over(&taken, distance, copy.len()));
                    if let Some((at, distance, p)) = overlap {
                        let by_bytes = byte_moves.unwrap_or(fills);
                        // What is there now: an earlier target can have changed it.
                        let now = self.memory[at.clone()].to_vec();
                        if !self.unknown.is_empty() {
                            over = Some(cobaltite_runtime::unknown::moved_over(&self.unknown.taken(&at), distance, at.len()));
                        }
                        cobaltite_runtime::move_overlapping(by_bytes, &now, distance, &t.kind, &mut self.memory[range.clone()], &p.name).map_err(Problem::Text)?;
                        // [IBM] The items after it get what was there, as the sender was taken before.
                        moved_over = !fills;
                    } else {
                        let from_name = match from {
                            Operand::Item(p) => p.name.as_str(),
                            _ => "",
                        };
                        let moved = cobaltite_runtime::external_float::with_names(from_name, &t.name, || {
                            move_to(&t.kind, &mut self.memory[range.clone()], source)
                        });
                        moved.map_err(|f| not_valid(f, from, &copy))?;
                        // [GC] run.zoned-moves: cobc 3.2 makes a sign which is not valid valid in the source.
                        if let (Operand::Item(p), Some(at)) = (from, &source_at) {
                            if let Some(changed) = cobaltite_runtime::zoned_source_after_move(&p.kind, &copy, &t.kind) {
                                if !fixed {
                                    return Err(Problem::Text(cobaltite_runtime::ZONED_MOVED_SOURCE.to_string()));
                                }
                                self.memory[at.clone()].copy_from_slice(&changed);
                                copy = changed;
                            }
                        }
                    }
                    if let Some(carried) = carried.as_ref().filter(|c| !c.is_empty()) {
                        self.undefined.carry(carried, range.clone(), undefined::is_justified(t));
                    }
                    if let Some(over) = over {
                        self.unknown.put(&over, range);
                    } else if !taken.is_empty() {
                        match from {
                            // Another form of a number of the SQLCA: nothing of it is known.
                            Operand::Item(p) if cobaltite_ir::unknown::moves_number(&self.programs[self.current.program], p, t) => self.unknown.mark(range, &taken[0].1),
                            _ => self.unknown.put(&taken, range),
                        }
                    }
                }
            }
            Operation::Compute { value, stores, checked, continues, unchecked } => {
                let failed = *continues && self.outcome == Outcome::Failed;
                self.outcome = Outcome::Succeeded;
                match arithmetic::computed_with(self.rules(), value, stores) {
                    Numbers::Forty => self.compute::<Forty>(turns, value, stores, *checked, *unchecked)?,
                    Numbers::Exact => self.compute::<Exact>(turns, value, stores, *checked, *unchecked)?,
                    Numbers::Float => self.compute::<Float>(turns, value, stores, *checked, *unchecked)?,
                    Numbers::Decimal => self.compute::<Decimal>(turns, value, stores, *checked, *unchecked)?,
                }
                if failed {
                    self.outcome = Outcome::Failed;
                }
            }
            Operation::Divide { dividend, divisor, quotient, remainder, of_stored, checked, unchecked } => {
                self.outcome = Outcome::Succeeded;
                match arithmetic::divided_with(self.rules()) {
                    Some(Numbers::Forty) => return self.divide::<Forty>(turns, dividend, divisor, quotient, remainder, *of_stored, *checked, *unchecked),
                    Some(_) => return self.divide::<Exact>(turns, dividend, divisor, quotient, remainder, *of_stored, *checked, *unchecked),
                    None => {}
                }
                let mut late = std::mem::take(&mut self.late_shares);
                let values = self.arithmetic(*checked, |m| {
                    Ok((m.evaluate(dividend)?, m.evaluate(divisor)?))
                })?;
                let Some((a, b)) = values else { return Ok(()) };
                let scale = statements::quotient_scale(&quotient.to.kind);
                let most = self.rules().most_digits().expect("is limited");
                let stored = of_stored.then(|| statements::stored_quotient(&quotient.to.kind));
                let result = self.arithmetic(*checked, |_| Ok(statements::limited_division(a, b, scale, quotient.rounded, most, stored)?))?;
                let Some((rounding, rest)) = result else { return Ok(()) };
                self.look_at_turn(turns, 0)?;
                self.shares_late(&mut late, 0, None)?;
                self.store(quotient, rounding, *checked, *unchecked)?;
                if self.outcome == Outcome::Succeeded {
                    self.look_at_turn(turns, 1)?;
                    self.shares_late(&mut late, 1, None)?;
                    self.put_result(remainder, rest, false, *checked, *unchecked)?;
                }
            }
            Operation::Display { items, newline, to_errors, file } => {
                let mut text = Vec::new();
                for i in items {
                    text.extend(self.displayed(i)?);
                }
                if let Some((id, width)) = *file {
                    return self.display_in_file(id, &text, *newline, width);
                }
                let mut text = statements::written(&text);
                if *newline {
                    text.push(b'\n');
                }
                if !to_errors && self.uses_screen() {
                    return self.print_on_screen(&text);
                }
                let out = if *to_errors { &mut self.errors } else { &mut self.out };
                out.write_all(&text)?;
            }
            Operation::Point { to, at } => self.point(turns, to, at)?,
            Operation::SetObject { to, class: Some(c), returned: true, .. } => {
                if self.class(c).is_some() {
                    self.check_returned(to, c)?;
                }
            }
            Operation::SetObject { to, from, class, .. } => self.set_object(to, from.as_ref(), class.as_deref())?,
            Operation::SetClass { to, class } => self.set_class(to, class)?,
            Operation::PointBy { pointer, by } => self.point_by(pointer, by)?,
            Operation::Allocate { size, first, pieces, to } => self.allocate(size, first.as_ref(), pieces, to)?,
            Operation::Free { pointer } => self.free(pointer)?,
            Operation::Unlock { file, open_needed } => self.unlock(*file, *open_needed)?,
            Operation::FreeRecordLocks => self.files.iter_mut().for_each(|c| c.free_locks()),
            Operation::ForgetException => self.forget_exception(),
            Operation::Switch { number, on } => {
                *self.switch_of_program(*number) = Some(*on);
                self.set_by_program(*number);
            }
            Operation::CheckOccurrences { cut, name } => {
                self.left_out(std::slice::from_ref(cut), name)?;
            }
            Operation::Pause { text } => self.pause(text)?,
            Operation::Accept { to, from } => self.accept(to, *from)?,
            Operation::Fill { to, pieces } => {
                let range = self.range(to)?;
                self.undefined.pass_over(range.clone(), &to.name);
                for (offset, bytes) in pieces {
                    let at = range.start + *offset;
                    // INITIALIZE leaves FILLER as it was, so that no value is there (Language Reference of 6.4, p. 351; HRLHLHPDF90B). There is less of
                    // a table with fewer occurrences.
                    self.defines(&(at..range.end.min(at + bytes.len()).max(at)));
                }
                let target = self.memory.part(range.clone());
                for (offset, bytes) in pieces {
                    statements::fill(target, *offset, bytes);
                }
                for (offset, bytes) in pieces {
                    self.memory.wrote(range.start + *offset..range.start + *offset + bytes.len());
                }
            }
            Operation::String { items, into, pointer } => {
                self.string(items, into, pointer.as_ref())?;
                if self.outcome == Outcome::Failed {
                    self.raise(Exception::String);
                }
            }
            Operation::Unstring { from, delimiters, into, pointer, tally } => {
                self.unstring(from, delimiters, into, pointer.as_ref(), tally.as_ref())?;
                if self.outcome == Outcome::Failed {
                    self.raise(Exception::Unstring);
                }
            }
            Operation::Tally { item, phrases } => self.tally(item, phrases)?,
            Operation::Replace { item, phrases } => self.replace(item, phrases)?,
            Operation::Convert { item, from, to, region } => self.convert(item, from, to, region)?,
            Operation::Open { file, mode, no_rewind, locking, reversed } => {
                self.home(*file).connection.reversed(*reversed);
                self.open(*file, *mode, *no_rewind, *locking)?;
            }
            Operation::Alter { paragraph, to } => {
                self.current_program().altered.insert(*paragraph, *to);
            }
            Operation::Close { file, how } => self.close(*file, *how)?,
            Operation::DeleteFile { file } => self.delete_file(*file)?,
            Operation::Read { file, by, handled, lock, is_named } => {
                if !is_named && matches!(by, cobaltite_ir::Reading::Key(_)) {
                    self.file(*file).by_unnamed_key();
                }
                self.read(*file, *by, *handled, *lock)?
            }
            Operation::Write { file, record, advance, before, handled } => {
                self.write(*file, record, advance.as_ref(), *before, *handled)?;
            }
            Operation::Print { file, lines, text } => self.print(*file, lines, text.as_ref())?,
            Operation::PrintPage { file, starts } => self.print_page(*file, *starts)?,
            Operation::Shares { statement, pairs } => {
                for p in pairs.iter() {
                    if let Some(late) = p.late {
                        let first = if late.first.is_none() { self.range_if_there(&p.a)? } else { None };
                        self.late_shares.push((statement.clone(), p.clone(), first));
                        continue;
                    }
                    if let (Some(a), Some(b)) = (self.range_if_there(&p.a)?, self.range_if_there(&p.b)?) {
                        self.shares(statement, p, &a, &b, None)?;
                    }
                }
            }
            Operation::Fail(text) => return Err(Problem::Text(text.clone())),
            Operation::SaveFrame(n) => self.save_frame(*n),
            Operation::RestoreFrame(n) => self.restore_frame(*n),
            Operation::Rewrite { file, record, handled } => self.rewrite(*file, record, *handled)?,
            Operation::Delete { file, handled } => self.delete(*file, *handled)?,
            Operation::Start { file, key, length, size, relation, handled, is_named } => {
                let length = match size {
                    Some(size) => self.key_size(*file, *key, size)?,
                    None => *length,
                };
                if !is_named {
                    self.file(*file).by_unnamed_key();
                }
                self.start_reading(*file, *key, length, *relation, *handled)?;
            }
            Operation::SortBegin { file, after } => self.sort_begin(*file, *after)?,
            Operation::SortUsing { file, from, merges } => self.sort_using(*file, *from, merges.as_deref())?,
            Operation::SortRecords { file, keys } => self.sort_records(*file, keys)?,
            Operation::SortGiving { file, to, is_merge } => self.sort_giving(*file, *to, *is_merge)?,
            Operation::SortDeclared { file, is_merge } => self.sort_declared(*file, *is_merge)?,
            Operation::SortEnd { file } => self.sort_end(*file)?,
            Operation::SortTable { table, stride, keys } => self.sort_table(table, *stride, keys)?,
            Operation::Receive { cd, into, segment, waits } => self.receive(*cd, into, *segment, *waits)?,
            Operation::Send { cd, from, end, advance, before, replacing } => {
                self.send(*cd, from.as_ref(), end, advance.as_ref(), *before, *replacing)?;
            }
            Operation::Purge { cd } => self.purge(*cd)?,
            Operation::SwitchPaths { cd, on, paths, key } => self.switch_paths(*cd, *on, *paths, key)?,
            Operation::MessageCount { cd } => self.message_count(*cd)?,
            Operation::DisplayOnScreen(all) => self.display_on_screen(all)?,
            Operation::AcceptOnScreen(form) => self.accept_on_screen(form)?,
            Operation::Outside(what) => self.outside(what)?,
            Operation::Markup(what) => self.markup(what)?,
            Operation::CallForScreen(call) => self.call_for_screen(call)?,
            Operation::Sql(s) => self.sql(s, position)?,
            Operation::Release { file, record } => self.release(*file, record)?,
            Operation::Return { file } => self.return_record(*file)?,
            Operation::Cancel { programs } => {
                for p in programs {
                    let name = self.name_of_program(p)?;
                    if !self.settles(&Wanted { name: &name, in_capitals: None, by: By::Cancel, is_dynamic: true }, false)? {
                        continue;
                    }
                    match self.find(By::Cancel, &name, true)? {
                        Some(id) => {
                            self.has_no_other(id, "CANCEL")?;
                            self.has_one_name(id, "CANCEL", ByName::Own)?;
                            self.cancel(id)?;
                        }
                        None => {
                            self.is_no_function("CANCEL", &name)?;
                            // Of two files with the name no CALL can have found one. A program which is not there is not cancelled.
                            if let Ok(Some(id)) = self.found_by_file(&name, true) {
                                self.has_one_name(id, "CANCEL", ByName::File)?;
                                if self.there_by[id].is_some() {
                                    self.cancel(id)?;
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Asks the point URR061 if two operands which start and end there share a byte. [IBM] Gives how far behind the start of what is sent the
    /// receiver starts, if the characters go there one by one although a copy is sent (`cobaltite_runtime::shared::fills_from_copy`), and [MF]
    /// the same (`within_copy`).
    fn shares(&self, statement: &str, p: &cobaltite_ir::shared::Pair, a: &Range<usize>, b: &Range<usize>, copy: Option<(&[u8], usize)>) -> Result1<Option<usize>> {
        use cobaltite_runtime::shared::Allows;
        // [IBM] Whether they are all the same has to be known; one is.
        if p.allows == Allows::Characters && a.start + 1 < b.start && b.start < a.end && b.len() <= a.len() {
            self.check_known_at(&(a.start..b.start), &p.a.name)?;
        }
        let is_changed = || copy.is_none_or(|(bytes, _)| self.memory.peek(a.clone()) != bytes);
        if p.allows == Allows::Copy {
            return match copy {
                Some(_) => cobaltite_runtime::shared::within_copy(p.allows, a, b, &p.a.name, is_changed).map_err(Problem::Text),
                None => Ok(None),
            };
        }
        // [IBM] What is sent is in the copy, not where it was.
        if let (Allows::Fill, Some((_, at))) = (p.allows, copy) {
            if a.start + 1 < b.start && b.start < a.end && b.len() <= a.len() {
                self.check_known_at(&(at..at + b.start - a.start), &p.a.name)?;
            }
        }
        let sent = |n: usize| match copy {
            Some((bytes, _)) if p.allows == Allows::Fill => bytes[..n].to_vec(),
            _ => self.memory.peek(a.start..a.start + n).to_vec(),
        };
        if cobaltite_runtime::shared::is_undefined(p.allows, a, b, sent) {
            cobaltite_runtime::shared::undefined(statement, &p.a.name, &p.b.name, self.policy()).map_err(Problem::Text)?;
        }
        // [IBM] A justified item gets what is sent as it was, if one character does not fill it.
        let is_text = matches!(&*p.b.kind, Kind::Text);
        Ok(copy.and_then(|(bytes, _)| cobaltite_runtime::shared::fills_from_copy(p.allows, a, b, bytes, || !is_text || is_changed())))
    }

    /// Where a place is, or nothing if it is not there: it has no address, its argument was left out, or a subscript or a part is out of
    /// range. Such a place shares nothing and has no bytes to look at, and what uses it tells that, if the statement comes to it. Nothing
    /// stays of looking for it: the statement gets the random numbers which it gets without that.
    pub(crate) fn range_if_there(&self, place: &Place) -> Result1<Option<Range<usize>>> {
        let (random, zero_power) = (self.random.get(), self.zero_power.get());
        let found = self.range(place);
        self.random.set(random);
        self.zero_power.set(zero_power);
        match found {
            Ok(range) => Ok(Some(range)),
            Err(Problem::Text(_) | Problem::Fault(_)) => Ok(None),
            Err(e @ Problem::Output(_)) => Err(e),
        }
    }

    /// The looks of an operation before it begins, while some bytes are undefined or not known. Gives its
    /// [`first_at_turn`].
    #[inline(never)]
    fn look_before(&mut self, operation: &Operation, lasting: Option<&'a Operation>) -> Result1<usize> {
        let looks = self.looks_of(operation, lasting);
        let programs = self.programs;
        let program = &programs[self.current.program];
        if !self.is_quiet && !self.undefined.is_empty() {
            match lasting {
                Some(lasting) => {
                    let used = looks.defined.get_or_init(|| {
                        let mut used = undefined::used_at(program, lasting, looks.first, Moment::Before);
                        used.retain(|p| undefined::is_watched(program, p));
                        used
                    });
                    let filled = undefined::unset_filled(program, lasting);
                    for p in used {
                        if let Some(range) = self.range_to_look_at(p, looks.passes_over)? {
                            if filled.iter().any(|f| std::ptr::eq(*f, &**p)) {
                                self.check_defined_without_unset(&range, &p.name)?;
                            } else {
                                self.check_defined(&range, &p.name)?;
                            }
                        }
                    }
                }
                None => {
                    let used = undefined::used_at(program, operation, looks.first, Moment::Before);
                    let filled = undefined::unset_filled(program, operation);
                    self.check_used(&used, &filled, looks.passes_over)?;
                }
            }
        }
        if !self.unknown.is_empty() {
            match lasting {
                Some(lasting) => {
                    let places = looks.known.get_or_init(|| cobaltite_ir::unknown::checked(lasting, program, looks.first, Moment::Before));
                    self.check_known_places(places, looks.passes_over)?;
                }
                None => self.check_known_in(Turns { operation, first: looks.first }, Moment::Before)?,
            }
        }
        Ok(looks.first)
    }

    fn looks_of(&mut self, operation: &Operation, lasting: Option<&'a Operation>) -> std::rc::Rc<Looks<'a>> {
        let key = lasting.map(std::ptr::from_ref);
        if let Some(looks) = key.and_then(|k| self.looks.get(&k)) {
            return looks.clone();
        }
        let passes_over = checks::passes_over(operation, self.rules());
        let looks = std::rc::Rc::new(Looks { first: first_at_turn(operation), passes_over, defined: Default::default(), known: Default::default() });
        if let Some(k) = key {
            self.looks.insert(k, looks.clone());
        }
        looks
    }

    /// Before the receiver `n` of an operation is found, if its looks wait for its turn (`cobaltite_ir::when::first_at_turn`): none of the
    /// bytes which it uses may be undefined or not known. An earlier receiver has said by now where it is.
    #[inline(always)]
    pub(crate) fn look_at_turn(&self, turns: Turns, n: usize) -> Result1<()> {
        if n < turns.first {
            return Ok(());
        }
        self.look_in_turn(turns, n)
    }

    #[inline(never)]
    fn look_in_turn(&self, turns: Turns, n: usize) -> Result1<()> {
        if !self.undefined.is_empty() {
            let program = &self.programs[self.current.program];
            let used = undefined::used_at(program, turns.operation, turns.first, Moment::Turn(n));
            let filled = undefined::unset_filled(program, turns.operation);
            self.check_used(&used, &filled, true)?;
        }
        self.check_known_in(turns, Moment::Turn(n))
    }

    /// Before the receiver `n` of an operation is changed: the pairs which are asked then, see `cobaltite_ir::shared::Late`. `copy`: what
    /// the operation sends, and where it is. Gives what [`Self::shares`] does.
    pub(crate) fn shares_late(&self, late: &mut [LateShares], n: usize, copy: Option<(&[u8], usize)>) -> Result1<Option<usize>> {
        let mut fills = None;
        for (statement, p, first) in late {
            let when = p.late.expect("asked late");
            if when.first == Some(n) {
                *first = self.range_if_there(&p.a)?;
            }
            if let (true, Some(a)) = (when.second == n, &*first) {
                if let Some(b) = self.range_if_there(&p.b)? {
                    fills = self.shares(statement, p, a, &b, copy)?.or(fills);
                }
            }
        }
        Ok(fills)
    }

    /// Evaluates the value of an arithmetic statement, and sets the receivers in turn.
    fn compute<N: Arithmetic>(&mut self, turns: Turns, value: &Expression, stores: &[Store], checked: bool, unchecked: Unchecked) -> Result1<()> {
        let mut late = std::mem::take(&mut self.late_shares);
        let Some(value) = self.arithmetic(checked, |m| m.value_of::<N>(value, None))? else { return Ok(()) };
        for (n, s) in stores.iter().enumerate() {
            self.look_at_turn(turns, n)?;
            self.shares_late(&mut late, n, None)?;
            let number = match &s.with {
                None => Some(value.clone()),
                Some(e) => self.arithmetic(checked, |m| m.value_of(e, Some(&value)))?,
            };
            if let Some(number) = number {
                self.store(s, number, checked, unchecked)?;
            }
        }
        Ok(())
    }

    /// DIVIDE with REMAINDER.
    #[allow(clippy::too_many_arguments)]
    fn divide<N: Arithmetic>(&mut self, turns: Turns, a: &Expression, b: &Expression, quotient: &Store, rest: &Place, of_stored: bool, checked: bool, unchecked: Unchecked) -> Result1<()> {
        let mut late = std::mem::take(&mut self.late_shares);
        let values = self.arithmetic(checked, |m| {
            let (a, b) = (m.value_of::<N>(a, None)?, m.value_of::<N>(b, None)?);
            let all = statements::whole_quotient(&a, &b)?;
            Ok((a, b, all))
        })?;
        let Some((a, b, all)) = values else { return Ok(()) };
        let scale = statements::quotient_scale(&quotient.to.kind);
        let stored = of_stored.then(|| statements::stored_quotient(&quotient.to.kind));
        let remainder = statements::remainder_after(&a, &b, &all, scale, stored)?;
        // GnuCOBOL sets the remainder even if the quotient is too large.
        self.look_at_turn(turns, 0)?;
        self.shares_late(&mut late, 0, None)?;
        self.store(quotient, all, checked, unchecked)?;
        if self.outcome == Outcome::Failed && !self.rules().is_exact() {
            return Ok(());
        }
        self.look_at_turn(turns, 1)?;
        self.shares_late(&mut late, 1, None)?;
        self.put_result(rest, remainder, false, checked, unchecked)
    }

    /// With `checked`, a problem with the result is a size error.
    fn arithmetic<T>(&mut self, checked: bool, f: impl FnOnce(&Self) -> Result1<T>) -> Result1<Option<T>> {
        self.is_checked.set(checked);
        let result = f(self);
        self.is_checked.set(false);
        // It still has a value.
        if self.zero_power.take() && checked {
            self.outcome = Outcome::Failed;
        }
        match result {
            Ok(x) => Ok(Some(x)),
            // [MF] CHECKDIV"ANSI" and the like: the result is undefined (Z6vC1BSsRIsd7rmAXRBZ4A), so it is refused.
            Err(Problem::Fault(Fault::DivisionByZero)) if !checked && self.rules().refuses_division_by_zero() => {
                Err(Problem::Fault(Fault::UndefinedDivision))
            }
            Err(Problem::Fault(fault)) if statements::is_size_error(&fault, checked, self.rules().ignores_division_by_zero()) => {
                self.raise(match fault {
                    Fault::DivisionByZero => Exception::DivisionByZero,
                    _ => Exception::Unknown("a size error for which there is no result"),
                });
                self.outcome = Outcome::Failed;
                Ok(None)
            }
            Err(p) => Err(p),
        }
    }

    /// What DISPLAY shows.
    fn displayed(&self, operand: &Operand) -> Result1<Vec<u8>> {
        Ok(match operand {
            Operand::Function(f) => self.text_function(f)?,
            Operand::Item(p) => {
                let bytes = &self.memory[self.range(p)?];
                let style = cobaltite_ir::style(self.rules());
                let comma_is_point = self.programs[self.current.program].comma_is_point;
                statements::displayed_item(style, &p.kind, bytes, comma_is_point).map_err(|f| not_valid(f, operand, bytes))?
            }
            Operand::Figurative(Figurative::All(t) | Figurative::AllNational(t)) | Operand::Text(t) | Operand::National(t) => t.clone(),
            Operand::Figurative(f) => figurative_bytes(f, 1),
            Operand::Number(..) => unreachable!("is displayed as it is written"),
        })
    }

    /// [MF] COMP without a value: refuses a store by the rules of MOVE of `source` into `to`, a
    /// binary item, which does not fit it (HRCDRHCDIR1Z). A source which is not valid is told
    /// by the MOVE which follows, with what it says of it.
    pub(crate) fn comp_fits(&self, to: &Place, range: &std::ops::Range<usize>, source: Source) -> Result1<()> {
        if !self.programs[self.current.program].comp_overflow_undefined {
            return Ok(());
        }
        match cobaltite_runtime::comp_overflows_by_move(&to.kind, self.memory.peek(range.clone()), source) {
            Ok(true) => Err(Problem::Text(cobaltite_runtime::comp_overflow_text(&to.name))),
            Ok(false) | Err(_) => Ok(()),
        }
    }

    /// The same for what was typed or found outside, which is a number if `to` is numeric, see
    /// [`statements::put_converted`].
    pub(crate) fn comp_fits_typed(&self, to: &Place, range: &std::ops::Range<usize>, line: &[u8]) -> Result1<()> {
        if self.programs[self.current.program].comp_overflow_undefined && statements::converted_overflows(&to.kind, self.memory.peek(range.clone()), line) {
            return Err(Problem::Text(cobaltite_runtime::comp_overflow_text(&to.name)));
        }
        Ok(())
    }

    fn store(&mut self, store: &Store, number: impl Arithmetic, checked: bool, unchecked: Unchecked) -> Result1<()> {
        self.put_result(&store.to, number, store.rounded, checked, store.unchecked(unchecked))
    }

    fn put(&mut self, to: &Place, number: impl Arithmetic, rounded: bool, checked: bool) -> Result1<()> {
        self.put_result(to, number, rounded, checked, Unchecked::CUT)
    }

    /// The same for a target of an arithmetic statement, see [`statements::put_result`].
    fn put_result(&mut self, to: &Place, number: impl Arithmetic, rounded: bool, checked: bool, unchecked: Unchecked) -> Result1<()> {
        let range = self.range(to)?;
        // [MF] COMP without a value: a number which does not fit a binary item, also with ON SIZE ERROR (HRCDRHCDIR1Z).
        if self.programs[self.current.program].comp_overflow_undefined && cobaltite_runtime::comp_overflows(&to.kind, self.memory.peek(range.clone()), number.clone(), rounded) {
            return Err(Problem::Text(cobaltite_runtime::comp_overflow_text(&to.name)));
        }
        // Before anything is raised, defined or stored.
        statements::check_result(&to.kind, range.len(), &number, rounded, checked, unchecked)?;
        statements::check_sign_of_zero(&to.kind, range.len(), &number, rounded, checked, unchecked)?;
        if self.asks_exceptions && !checked {
            let mut copy = self.memory.peek(range.clone()).to_vec();
            let would_fit = match &*to.kind {
                Kind::Number(n) => n.put(&mut copy, number.clone(), rounded, true),
                Kind::Edited(e) => e.put(&mut copy, number.clone(), rounded, true),
                _ => true,
            };
            if !would_fit {
                // For cobc that depends on the statement and on the item.
                self.raise(Exception::Unknown("a number which was too large, without ON SIZE ERROR"));
            }
        }
        let fits = statements::store_result(&to.kind, &mut self.memory[range.clone()], number, rounded, checked, unchecked)?;
        // An item which has what it had is as undefined as it was.
        if fits || !statements::keeps_value(&to.kind, checked, unchecked) {
            self.defines(&range);
        }
        if !fits {
            self.raise(Exception::SizeError);
            self.outcome = Outcome::Failed;
        }
        Ok(())
    }

    // -- values --------------------------------------------------------------

    /// The bytes of a place.
    fn range(&self, place: &Place) -> Result1<Range<usize>> {
        self.range_at(place, &[])
    }

    /// The same with other values, less one (below 0 as an `isize`), for the first of the subscripts, and after all of them for the start and the length of the part.
    fn range_at(&self, place: &Place, numbers: &[usize]) -> Result1<Range<usize>> {
        let (start, end) = self.area_at(place.area, place.address)?;
        let (offset, size) = self.within(place, numbers)?;
        let address = start + offset;
        if let Some(end) = end.filter(|&end| address + size > end) {
            let (last, all) = (offset + size, end - start);
            // Of a parameter whose address the program uses, and did not change.
            let is_parameter = |b: usize| self.programs[self.current.program].based[b].parameter.is_some_and(|n| matches!(self.current.parameters.get(n), Some(Some(p)) if p.start == start));
            let text = match place.area {
                Area::Based(b) if is_parameter(b) => self.of_service_data(cobaltite_runtime::pointer::beyond_address(&place.name, last, all)),
                Area::Based(_) | Area::OuterBased(..) | Area::Address(_) => {
                    cobaltite_runtime::pointer::beyond_address(&place.name, last, all)
                }
                Area::Parameter(_) => self.of_service_data(statements::beyond_parameter(&place.name, last, all)),
                _ => statements::beyond_parameter(&place.name, last, all),
            };
            return Err(Problem::Text(text));
        }
        self.memory.found(self.callers.len(), place, start, &(address..address + size), || memory::owner(self.programs, self.current.program, place));
        Ok(address..address + size)
    }

    /// What the subscripts of the item after RETURNING of a CALL are now, less one, for `range_at` when the program has come back; nothing
    /// where they are evaluated only then. After them the same for the start of its reference modification, which has to be within the item, and
    /// how many characters it has if no number in the program tells that. A subscript which may leave its table (`Subscript::within`) is held
    /// too, and where it leads to is looked at here, before the CALL does anything.
    fn held_subscripts(&self, returning: Option<&Returning>) -> Result1<Vec<usize>> {
        self.memory.during(RETURNING, || match returning {
            Some(Returning::Item(to)) if cobaltite_ir::holds_returning_subscripts(self.rules()) => {
                let mut is_outside = false;
                let mut held = Vec::new();
                for s in &to.subscripts {
                    let prev = self.quiet_index.replace(s.index.is_some());
                    let n = self.evaluate(&s.value).map(|d| d.to_integer());
                    self.quiet_index.set(prev);
                    let n = n?;
                    if let Some(index) = &s.index {
                        self.check_unset_subscript(index, n, s.max, s.is_asked, &to.name)?;
                    }
                    held.push(match n.filter(|&n| s.within.is_some() && (n < 1 || n > s.max as i128)) {
                        Some(n) => {
                            is_outside = true;
                            statements::outside(n) as usize
                        }
                        None => statements::occurrence_of(n, s.max, &to.name, s.is_asked).map_err(Problem::Text)?,
                    });
                }
                if is_outside {
                    self.range(&Place { part: None, ..to.clone() })?;
                }
                if let Some(part) = &to.part {
                    let range = self.part(part, to.size, &to.name, &[])?;
                    held.push(range.start / part.width);
                    if to.known_size().is_none() {
                        held.push(range.len() / part.width);
                    }
                    // One which goes beyond the item has to be in the storage there, also before the CALL does anything.
                    if part.can_leave_item {
                        self.range(to)?;
                    }
                }
                Ok(held)
            }
            _ => Ok(Vec::new()),
        })
    }

    /// Where in its area a place starts, and how many bytes it has.
    fn within(&self, place: &Place, numbers: &[usize]) -> Result1<(usize, usize)> {
        let (mut address, mut outside) = (place.address as i128, None);
        for (i, s) in place.subscripts.iter().enumerate() {
            let n = match numbers.get(i) {
                Some(&n) => Some(n as isize as i128 + 1),
                None => {
                    let prev = self.quiet_index.replace(s.index.is_some());
                    let n = self.evaluate(&s.value).map(|d| d.to_integer());
                    self.quiet_index.set(prev);
                    let n = n?;
                    if let Some(index) = &s.index {
                        self.check_unset_subscript(index, n, s.max, s.is_asked, &place.name)?;
                    }
                    n
                }
            };
            if let (Some(within), Some(n)) = (s.within, n.filter(|&n| n < 1 || n > s.max as i128)) {
                outside = outside.or(Some((within, n, s.max)));
                address += statements::outside(n) as i128 * s.stride as i128;
                continue;
            }
            let n = statements::occurrence_of(n, s.max, &place.name, s.is_asked).map_err(Problem::Text)?;
            address += (n * s.stride) as i128;
            if let Some(stride) = place.slides.as_ref().map(|s| &s.strides[i]).filter(|s| !s.is_empty()) {
                address -= (n * self.left_out(stride, &place.name)?) as i128;
            }
        }
        let mut size = place.size;
        if let Some(cut) = &place.cut {
            size -= self.left_out(std::slice::from_ref(cut), &place.name)?;
        }
        if let Some((within, n, max)) = outside {
            statements::reached(address, size, within, n, max, &place.name).map_err(Problem::Text)?;
        }
        let mut address = address as usize;
        if let Some(slides) = &place.slides {
            address -= self.left_out(&slides.before, &place.name)?;
            size -= self.left_out(&slides.size, &place.name)?;
        }
        if let Some(part) = &place.part {
            let range = self.part(part, size, &place.name, numbers.get(place.subscripts.len()..).unwrap_or_default())?;
            address += range.start;
            size = range.len();
        }
        Ok((address, size))
    }

    /// The bytes which are not there, as the tables have fewer occurrences than they can have.
    fn left_out(&self, cuts: &[Cut], name: &str) -> Result1<usize> {
        let mut all = 0;
        for cut in cuts {
            let n = statements::occurrences(self.memory.counting(|| self.evaluate(&cut.count))?.to_integer(), cut.least, cut.max, cut.is_point, name).map_err(Problem::Text)?;
            all += cut.max as usize * cut.stride - n * (cut.stride - self.left_out(&cut.within, name)?);
        }
        Ok(all)
    }

    /// What reference modification takes of `all` bytes. `held` is where it starts, less one, and its length, if they were found before.
    fn part(&self, part: &Part, all: usize, name: &str, held: &[usize]) -> Result1<Range<usize>> {
        let integer = |e: &Expression| Ok::<_, Problem>(self.evaluate(e)?.to_integer().unwrap_or(0));
        let start = match held.first() {
            Some(&n) => n as i128 + 1,
            None => integer(&part.start)?,
        };
        let length = match held.get(1) {
            Some(&n) => Some(n as i128),
            None => part.length.as_ref().map(integer).transpose()?,
        };
        statements::reference_part(start, length, all, part.width, part.may_be_empty, part.can_leave_item, name).map_err(Problem::Text)
    }

    /// The bytes of an operand as they are, and of a bit data item its characters 0 and 1. `length` is for figurative
    /// constants.
    fn characters(&self, operand: &Operand, length: usize) -> Result1<Vec<u8>> {
        Ok(match operand {
            Operand::Item(p) => {
                let bytes = &self.memory[self.range(p)?];
                // "Each bit or character has a value of 0 or 1" (HRLHLHPDF40G).
                if let Kind::Bits(bits) = &*p.kind { bits.characters(bytes) } else { bytes.to_vec() }
            }
            Operand::Text(t) | Operand::National(t) => t.clone(),
            Operand::Function(_) => match self.settled(operand)? {
                Some(Operand::Text(t) | Operand::National(t)) => t,
                _ => unreachable!("functions give a text"),
            },
            Operand::Figurative(f) => figurative_bytes(f, length),
            Operand::Number(..) => unreachable!("only those in quotes have characters"),
        })
    }

    /// Whether the byte of the index at `flag` in program `owner` is 0 (not SET in this call). The byte is in its
    /// LOCAL-STORAGE, which `local_of` gives as a base for addresses of that program.
    fn index_unset(&self, owner: usize, flag: usize) -> bool {
        let base = self.local_of(owner);
        let at = base + flag;
        self.memory[at..at + 1][0] != b'1'
    }

    /// Tells that an index of each call was read without SET in this call, unless a subscript tells of it itself.
    fn tell_unset_read(&self, place: &Place) {
        if place.item.is_some() || self.quiet_index.get() {
            return;
        }
        let owner = match place.area {
            Area::Own => self.current.program,
            Area::Outer(up) => self.outer(up),
            _ => return,
        };
        let Some(u) = self.programs[owner].unset_index_at(place.address) else { return };
        if self.index_unset(owner, u.flag) {
            cobaltite_rules::unspecified::tell(cobaltite_runtime::undefined::UNDEFINED_BYTES, statements::index_not_set(&u.name, None));
        }
    }

    /// A subscript whose value is an index of each call which this call has not SET: outside its table the run stops
    /// with the words for the table (a run-time error, or a limit with NOBOUND); inside it tells them and goes on.
    fn check_unset_subscript(&self, index: &cobaltite_ir::UnsetIndexRef, n: Option<i128>, max: u64, is_asked: bool, table: &str) -> Result1<()> {
        let owner = if index.owner == 0 { self.current.program } else { self.outer(index.owner) };
        if !self.index_unset(owner, index.flag) {
            return Ok(());
        }
        let text = statements::index_not_set(&index.name, Some(table));
        if n.is_some_and(|n| n >= 1 && n <= max as i128) {
            cobaltite_rules::unspecified::tell(cobaltite_runtime::undefined::UNDEFINED_BYTES, text);
            Ok(())
        } else {
            let text = if is_asked { cobaltite_runtime::end_of_run::error(text) } else { cobaltite_runtime::end_of_run::limit(text) };
            Err(Problem::Text(text))
        }
    }

    fn number(&self, place: &Place) -> Result1<Decimal> {
        self.tell_unset_read(place);
        let bytes = &self.memory[self.range(place)?];
        match &*place.kind {
            Kind::Number(n) => n.get(bytes).map_err(|f| if f == Fault::NotNumeric { not_a_number(&place.name, bytes) } else { Problem::Fault(f) }),
            _ => unreachable!("expressions are made of numbers"),
        }
    }

    /// For what does not need more digits than a [`Decimal`] can have.
    fn evaluate(&self, e: &Expression) -> Result1<Decimal> {
        let too_many = || Problem::Text("a number has more than 38 digits".into());
        match (arithmetic::evaluated_with(self.rules(), e), e) {
            (Evaluated::Literal, Expression::Number(n) | Expression::Float(n)) => Ok(*n),
            (Evaluated::Item, Expression::Item(p)) => self.number(p),
            (Evaluated::With(Numbers::Forty), _) => self.value_of::<Forty>(e, None)?.decimal().ok_or_else(too_many),
            (Evaluated::With(Numbers::Exact), _) => self.value_of::<Exact>(e, None)?.decimal().ok_or_else(too_many),
            (Evaluated::With(Numbers::Float), _) => Ok(self.value_of::<Float>(e, None)?.decimal().expect("has few digits")),
            (Evaluated::With(Numbers::Decimal), _) => self.value_of(e, None),
            _ => unreachable!("is decided by the kind of expression"),
        }
    }

    /// `value`: for [`Expression::Value`].
    fn value_of<N: Arithmetic>(&self, e: &Expression, value: Option<&N>) -> Result1<N> {
        Ok(match e {
            Expression::Number(n) | Expression::Float(n) => (*n).into(),
            Expression::Item(p) => match &*p.kind {
                Kind::Floating(f) => {
                    let bytes = &self.memory[self.range(p)?];
                    let number = f.get(bytes).map_err(|_| not_a_number(&p.name, bytes))?;
                    N::of_exact(number).ok_or(Problem::Fault(Fault::TooLarge))?
                }
                Kind::ExternalFloat(_) => {
                    return Err(Problem::Fault(Fault::ExternalFloat(format!(
                        "not yet: reading the external floating-point item {} as a number",
                        p.name
                    ))))
                }
                _ => self.number(p)?.into(),
            },
            Expression::Value(_) => value.expect("is only used after something was computed").clone(),
            Expression::Function(f) if !self.rules().is_limited() => self.number_function(f)?,
            // How it is computed does not depend on what it is used in.
            Expression::Function(f) if f.computes_float() => {
                self.number_function::<Float>(f)?.decimal().expect("has few digits").into()
            }
            Expression::Function(f) => self.number_function::<Decimal>(f)?.into(),
            Expression::Negate(e) => self.value_of(e, value)?.opposite(),
            Expression::Binary { operator, left, right, form } => {
                let (a, b) = (self.value_of(left, value)?, self.value_of(right, value)?);
                match operator {
                    Operator::Add => a.sum(&b, *form)?,
                    Operator::Subtract => a.sum(&b.opposite(), *form)?,
                    Operator::Multiply => a.product(&b, *form)?,
                    Operator::Divide => a.quotient(&b, *form)?,
                    Operator::Power => self.raised(&a, &b, *form)?,
                }
            }
        })
    }

    /// `base ** exponent`. What IBM has without ON SIZE ERROR if there is no
    /// result: see "SIZE ERROR phrases" in the Language Reference. For Micro Focus
    /// it is as if there was one.
    fn raised<N: Arithmetic>(&self, base: &N, exponent: &N, form: Form) -> Result1<N> {
        let is_exact = self.rules().is_exact();
        let has_none = !is_exact && (self.is_checked.get() || self.rules().precision == Precision::Forty);
        let (power, zero_power) = statements::power(base, exponent, form, is_exact, has_none)?;
        if zero_power {
            self.zero_power.set(true);
        }
        Ok(power)
    }

    fn order(&self, a: &Expression, b: &Expression) -> Result1<std::cmp::Ordering> {
        Ok(match arithmetic::ordered_with(self.rules(), a, b) {
            Ordered::Floating => {
                let value = |e| Ok::<_, Problem>(nearest_to_zero(&self.value_of::<Exact>(e, None)?));
                let (x, y) = (value(a)?, value(b)?);
                // A literal is always the second one.
                match a {
                    Expression::Number(_) => compare_floating(y, x).reverse(),
                    _ => compare_floating(x, y),
                }
            }
            Ordered::With(Numbers::Forty) => self.value_of::<Forty>(a, None)?.order(&self.value_of(b, None)?),
            Ordered::With(Numbers::Exact) => self.value_of::<Exact>(a, None)?.order(&self.value_of(b, None)?),
            Ordered::With(Numbers::Float) => self.value_of::<Float>(a, None)?.order(&self.value_of(b, None)?),
            Ordered::With(Numbers::Decimal) => self.value_of::<Decimal>(a, None)?.order(&self.value_of(b, None)?),
            Ordered::Evaluated => self.evaluate(a)?.compare(self.evaluate(b)?),
        })
    }

    /// Coverage (C2, MC/DC): what the simple conditions of the decision of a branch gave, with what
    /// the branch did.
    fn decided(&mut self, holds: bool) {
        let observed = std::mem::take(&mut *self.observed.borrow_mut());
        if self.coverage.is_none() && self.coverage_shared.is_none() {
            return;
        }
        let Some(&(decision, _, _)) = observed.first() else { return };
        let program = self.current.program;
        let mut vector = vec![None; self.programs[program].decisions[decision].conditions.len()];
        for (d, i, gave) in observed {
            if d == decision {
                vector[i] = Some(gave);
            }
        }
        if let Some(coverage) = self.coverage.as_mut() {
            *coverage.vectors[program].entry((decision, vector, holds)).or_insert(0) += 1;
        } else if let Some(shared) = self.coverage_shared.as_ref() {
            *shared.lock().unwrap().vectors[program].entry((decision, vector, holds)).or_insert(0) += 1;
        }
    }
    fn condition(&self, c: &Condition) -> Result1<bool> {
        // [MF] HOSTFD (HRCDRHCDIR8S): files whose record area is there only while they are open.
        self.check_hostfd_condition(c)?;
        self.memory.listed(self.callers.len(), c, || [undefined::condition_uses(c), undefined::condition_uses(c)]);
        if !self.is_quiet && !self.undefined.is_empty() {
            // [MF] Of a status which is not 0 this is known without its number (UCA053).
            match undefined::compared_with_zero(c).filter(|p| undefined::is_watched(&self.programs[self.current.program], p)) {
                Some(p) => {
                    let uses = undefined::condition_uses(c);
                    self.check_all(&uses.into_iter().filter(|u| !std::ptr::eq(*u, p)).collect::<Vec<_>>())?;
                    let program = &self.programs[self.current.program];
                    if let Some(range) = self.range_if_there(p)? {
                        self.undefined.check_as(range, &p.name, &program.unspecified, true).map_err(Problem::Text)?;
                    }
                }
                None => self.check_all(&undefined::condition_uses(c))?,
            }
        }
        self.check_known(&undefined::condition_uses(c))?;
        Ok(match c {
            Condition::Always(b) => *b,
            Condition::Not(c) => !self.condition(c)?,
            Condition::Observed { decision, index, inner, .. } => {
                let holds = self.condition(inner)?;
                if *decision != usize::MAX && self.coverage.is_some() {
                    self.observed.borrow_mut().push((*decision, *index, holds));
                }
                holds
            }
            Condition::And(a, b) => self.condition(a)? && self.condition(b)?,
            Condition::Or(a, b) => self.condition(a)? || self.condition(b)?,
            Condition::Numbers(a, relation, b) => {
                let order = self.order(a, b)?;
                if self.programs[self.current.program].unused_half == cobaltite_runtime::UnusedHalf::LeftOut {
                    for p in cobaltite_ir::unused_half::compared(a, b) {
                        if let Kind::Number(n) = &*p.kind {
                            n.refuses_compared(&self.memory[self.range(p)?])?;
                        }
                    }
                }
                relation.holds(order)
            }
            Condition::Texts(a, relation, b) => {
                let (x, y) = (self.settled(a)?, self.settled(b)?);
                let (a, b) = (x.as_ref().unwrap_or(a), y.as_ref().unwrap_or(b));
                let (from, to) = (self.source(a)?, self.source(b)?);
                // One of the two at most is a number, whose name is told.
                let order = compare_for(from, to, self.collation(), |o| relation.holds(o)).map_err(|fault| match (from, to) {
                    (Source::Item(Kind::Number(_), bytes), _) => not_valid(fault, a, bytes),
                    (_, Source::Item(Kind::Number(_), bytes)) => not_valid(fault, b, bytes),
                    _ => Problem::Fault(fault),
                })?;
                relation.holds(order)
            }
            // [MF] DBSPACE"MIXED" (HRCDRHCDIR2J).
            Condition::MixedTexts(a, relation, b, mixed) => {
                let (x, y) = (self.settled(a)?, self.settled(b)?);
                let (x, y) = (self.source(x.as_ref().unwrap_or(a))?, self.source(y.as_ref().unwrap_or(b))?);
                relation.holds(cobaltite_runtime::compare_mixed(x, y, self.collation(), *mixed, |o| relation.holds(o))?)
            }
            // [MF] A THRU in the order of NATIVE"EBCDIC".
            Condition::MayBeBetween { low, high } => {
                let settled = |half: &Half| Ok::<_, Problem>((self.settled(&half.0)?, self.settled(&half.1)?));
                let (low_values, high_values) = (settled(low)?, high.as_ref().map(settled).transpose()?);
                let from = self.half(low, &low_values)?;
                let to = high.as_ref().zip(high_values.as_ref()).map(|(half, values)| self.half(half, values)).transpose()?;
                may_be_between(from, to, self.collation()).map_err(|(fault, is_high)| {
                    // One of the two at most is a number, whose name is told.
                    let (operands, sources) = if is_high { (high.as_ref().unwrap_or(low), to.unwrap_or(from)) } else { (low, from) };
                    match (sources.subject, sources.bound) {
                        (Source::Item(Kind::Number(_), bytes), _) => not_valid(fault, &operands.0, bytes),
                        (_, Source::Item(Kind::Number(_), bytes)) => not_valid(fault, &operands.1, bytes),
                        _ => Problem::Fault(fault),
                    }
                })?
            }
            Condition::Addresses(a, relation, b) => relation.holds(self.address(a)?.cmp(&self.address(b)?)),
            Condition::Same(a, b) => self.same(a, b.as_ref())?,
            Condition::Omitted(n) => self.is_omitted(*n)?,
            Condition::InstanceOf { object, class, factory, only } => self.instance_of(object.as_ref(), class, *factory, *only)?,
            Condition::Class(p, class) => {
                let bytes = &self.memory[self.range(p)?];
                // [MF] SPZERO: no page tells whether a numeric item with spaces is NUMERIC then (HRCDRHCDIR64).
                if let (Kind::Number(n), cobaltite_runtime::Class::Numeric) = (&*p.kind, class) {
                    n.refuses_spaces(bytes, "tested for the class NUMERIC")?;
                    n.refuses_unused_half(bytes)?;
                }
                class_test(&p.kind, bytes, *class)
            }
            Condition::Characters(p, all) => statements::in_class(&self.memory[self.range(p)?], all),
            Condition::Switch(number, on) => self.switch(*number)? == *on,
            Condition::Debugging => self.debugs()?,
            Condition::Called => self.callers.len() != self.cics.depth(),
            Condition::Failed => self.outcome == Outcome::Failed,
            Condition::Succeeded => self.outcome == Outcome::Succeeded,
            Condition::AreaKept => self.is_area_kept,
            Condition::Sql(outcome) => self.sql.ended_if_known(*outcome).map_err(Problem::Text)?,
            Condition::Fail(text) => return Err(Problem::Text(text.clone())),
            Condition::Like(a, b, how) => {
                let bytes = |o: &Operand| -> Result1<Vec<u8>> {
                    Ok(match o {
                        Operand::Item(p) => self.memory[self.range(p)?].to_vec(),
                        Operand::Text(t) => t.clone(),
                        _ => unreachable!("LIKE has alphanumeric items and literals"),
                    })
                };
                cobaltite_runtime::pattern::like(&bytes(a)?, &bytes(b)?, *how).map_err(Problem::Text)?
            }
        })
    }

    /// The order of characters, if the program has one of its own.
    fn collation(&self) -> Option<&Collation> {
        self.programs[self.current.program].collation.as_deref()
    }

    /// Half of a THRU; `settled` has what [`Self::settled`] gave for its operands.
    fn half<'b>(&'b self, (subject, bound, mixed): &'b Half, settled: &'b (Option<Operand>, Option<Operand>)) -> Result1<cobaltite_runtime::Half<'b>> {
        Ok(cobaltite_runtime::Half {
            subject: self.source(settled.0.as_ref().unwrap_or(subject))?,
            bound: self.source(settled.1.as_ref().unwrap_or(bound))?,
            space: mixed.map(|m| m.space),
        })
    }

    fn source<'b>(&'b self, operand: &'b Operand) -> Result1<Source<'b>> {
        Ok(match operand {
            Operand::Item(p) => Source::Item(&p.kind, &self.memory[self.range(p)?]),
            other => constant(other),
        })
    }
}

/// The bytes of a part of an item after RETURNING whose length no number in the program tells, by what [`Machine::held_subscripts`] gave.
fn held_length(to: &Place, held: &[usize]) -> Option<usize> {
    let part = to.part.as_ref()?;
    held.get(to.subscripts.len() + 1).map(|characters| characters * part.width)
}

fn constant(operand: &Operand) -> Source<'_> {
    match operand {
        Operand::Item(_) | Operand::Function(_) => unreachable!("not a constant"),
        Operand::Text(t) => Source::Text(t),
        Operand::National(t) => Source::National(t),
        Operand::Number(n, digits) => Source::Literal(*n, *digits),
        Operand::Figurative(f) => Source::Figurative(f),
    }
}

fn not_valid(fault: Fault, operand: &Operand, bytes: &[u8]) -> Problem {
    match operand {
        Operand::Item(p) if fault == Fault::NotNumeric => not_a_number(&p.name, bytes),
        _ => Problem::Fault(fault),
    }
}

fn not_a_number(name: &str, bytes: &[u8]) -> Problem {
    Problem::Text(statements::not_a_number(name, bytes))
}

/// Whether a program has the PGMNAME options of IBM.
fn is_ibm(p: &Program) -> bool {
    programs::has_names_of_ibm(p.rules.program_names)
}
