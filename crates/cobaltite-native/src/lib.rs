//! The runtime of COBOL programs which `cobaltite compile` made into native code, with
//! `cobaltite-llvm`. The program owns its data and its flow of control, and calls these
//! functions for what statements do. They do it with the same functions of
//! `cobaltite-runtime` as the interpreter, so that compiled programs do exactly what
//! `cobaltite run` does. docs/translation/native.md describes the interface.
//!
//! Every function takes the context which [`cbl_start`] made. Items are given as a pointer to
//! their bytes, their length, and the index of their description in [`Meta::kinds`]. Numbers
//! which are computed are kept in the context and given as a handle; a statement starts with
//! none. A program which goes wrong ends here, with the message which the interpreter gives.

#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

pub mod args;
mod calls;
mod coverage;
pub mod cics;
pub mod communication;
mod described;
pub mod dli;
mod levels;
mod letters;
pub mod library;
mod meta;
pub mod markup;
pub mod mq;
pub mod objects;
pub mod opentp1;
pub mod outside;
mod pointers;
mod programs;
pub mod screens;
pub mod sql;
mod strings;
mod undefined;
mod unit;

use std::io::{self, BufRead, BufWriter, IsTerminal, Write};
use std::path::PathBuf;

use cobaltite_rules::PerformsLeft;
use cobaltite_runtime::connection::{self, Closing, Connection, Opened, Reading};
use cobaltite_runtime::end_of_run;
use cobaltite_runtime::files::{self, Advance, Ending, OpenMode, Organization, Page, Status};
use cobaltite_runtime::keyed::Start;
use cobaltite_runtime::performs::{end_of_stack, too_deep, Ends, KeptFrames, MOST_PERFORMS};
use cobaltite_runtime::sorting::{self, Lengths, Work};
use cobaltite_runtime::output::Characters;
use cobaltite_runtime::record_locks::{self, ReadLock, ReadLocking};
use cobaltite_runtime::statements::{self, NotAccepted};
use cobaltite_runtime::{
    class_test, compare_floating, compare_for, figurative_bytes, forward_overlap, move_overlapping, move_to, nearest_to_zero, zoned_overlap_refused, zoned_source_after_move, Arithmetic, Class, Decimal, Exact, Fault, Float, Form,
    Forty, Half, Kind, Source,
};

pub use calls::CallMeta;
pub use cobaltite_description::given::can_answer;
pub use cobaltite_description::services::{is_routine, refused_with_1024};
pub use communication::CdMeta;
pub use described::{DataArea, DataMeta, RETURNS_ITEM, RETURNS_NONE, RETURNS_NOTHING};
pub use meta::{Constant, ExternalStart, FileMeta, LettersMeta, Meta, ProgramMeta, UnitMeta, VERSION};
pub use strings::NONE;

/// A number which was computed, in the kind of arithmetic of its statement.
#[derive(Clone)]
enum Num {
    Forty(Forty),
    Exact(Exact),
    Float(Float),
    Decimal(Decimal),
}

/// Which kind of arithmetic: as `cobaltite_ir::arithmetic::Numbers`.
pub const FORTY: u32 = 0;
pub const EXACT: u32 = 1;
pub const FLOAT: u32 = 2;
pub const DECIMAL: u32 = 3;

/// How a source is given: an item, or one of [`Meta::constants`].
pub const ITEM: u32 = 0;
pub const CONSTANT: u32 = 1;
/// What a function gave, see `calls`.
pub const RESULT: u32 = 2;

/// Of the last operation which can fail, as in the interpreter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Succeeded,
    Failed,
    Error,
}

/// A file, as the interpreter's connector has it. There is no SORT.
type Connector = Connection<Option<Work>>;

/// What a run of compiled programs has.
/// [MF] What `cbl_chain` asks `main` to start: the program and the pointers to the values of its parameters, which are
/// in the globals `@chainarg` of the compiled program.
#[derive(Clone)]
pub(crate) struct ChainNext {
    pub(crate) program: usize,
    pub(crate) args: Vec<*const u8>,
    pub(crate) lens: Vec<u64>,
}

pub struct Ctx {
    meta: Meta,
    /// How many files the compiled program describes. Behind them, in `meta.files` and `files`, are those of the objects which have
    /// connectors of their own, see `files_of_object`.
    described_files: usize,
    /// The name which `cbl_called` gives, of a program which is only described, in the encoding of
    /// the source, as the names in items are.
    called_name: Vec<u8>,
    input: Box<dyn BufRead>,
    out: Box<dyn Write>,
    errors: Box<dyn Write>,
    nums: Vec<Num>,
    /// A fault of arithmetic in the statement, which can be a size error. Until the statement
    /// tells, all which computes does nothing.
    fault: Option<Fault>,
    /// The statement computes something, and faults are not the end yet.
    in_arithmetic: bool,
    /// A place is asked about (`cbl_ask`): one which is not there is a fault too, and not the end.
    asks: bool,
    /// The random number and `zero_power` as they were before that.
    before_asking: (u64, bool),
    is_checked: bool,
    zero_power: bool,
    outcome: Outcome,
    /// See `Condition::AreaKept` of cobaltite-ir.
    is_area_kept: bool,
    position: u32,
    /// The source of a MOVE, copied, and its description and name.
    moved: Vec<u8>,
    moved_from: (u32, u32, u32),
    /// Where the source of the MOVE is, for `Program::byte_moves` of cobaltite-ir.
    moved_at: usize,
    /// Whether a target of the MOVE started within its source, see `cobaltite_runtime::moved_over`.
    moved_over: bool,
    /// [IBM] How far behind the start of what is moved the next target starts, if the characters up to there fill it, see
    /// `cobaltite_runtime::shared::fills_from_copy`.
    moved_fills: Option<usize>,
    /// Set by `cbl_move_rewrites`: whether the source of a MOVE statement may be rewritten where it is.
    moved_rewrites: Option<bool>,
    /// What a DISPLAY has so far.
    shown: Vec<u8>,
    files: Vec<Connector>,
    /// The declarative which a file needs, of those of the description of the file in the
    /// operation, as `declared` of the interpreter.
    declared: Option<usize>,
    /// What OPEN does when the program has worked out the LINAGE of the file.
    opening: Option<(Status, bool)>,
    /// The ADVANCING of the WRITE which goes on, and the LINAGE of its file now.
    advance: Option<(Advance, bool)>,
    page: Option<Page>,
    /// The text statement which goes on.
    stringing: Option<cobaltite_runtime::strings::Stringing>,
    unstringing: Option<cobaltite_runtime::strings::Unstringing>,
    inspecting: Option<cobaltite_runtime::strings::Inspecting>,
    /// The calls of functions whose arguments are given, and what functions gave in the
    /// operation, with whether it is national.
    frames: Vec<calls::Frame>,
    results: Vec<(Vec<u8>, bool)>,
    /// The offsets of what the subscript ALL stands for.
    every: Vec<usize>,
    /// When the run started, if that can be known without asking for the time, and the state
    /// of RANDOM.
    started: Option<cobaltite_runtime::functions::Now>,
    random: std::cell::Cell<u64>,
    /// For each program: how many of its calls have not come back yet, it was called, the next
    /// CALL starts it anew, and how a program of IBM was called.
    active: Vec<u32>,
    /// The end of the stack, whose calls of the programs grow towards it, if it is known.
    end_of_stack: Option<usize>,
    /// The programs which called those which have not come back yet, the last first.
    callers: Vec<u32>,
    /// [MF] CHAIN: what `main` starts next, with the pointers to the values of its parameters; and the arguments of
    /// the main program which runs now, the program at the start of the run (0), and the last one which ran.
    pub(crate) chain_next: Option<ChainNext>,
    pub(crate) current_args: Vec<*const u8>,
    pub(crate) current_lens: Vec<u64>,
    pub(crate) main_program: usize,
    pub(crate) last_program: usize,
    called: Vec<bool>,
    /// For each program, of each call which came before the program came back: the storage of
    /// what each call has of its own, which the first call has in the program's memory.
    activations: Vec<Vec<Box<[u8]>>>,
    /// For each program, of each call which came before it came back, and of a method: the values of the GO TOs
    /// which ALTER changed in the call around (T1351).
    altered: Vec<Vec<Vec<i32>>>,
    /// [MF] For each function of the user, whether a CALL of its activation gave its RETURN-CODE a code, as `Frame::has_given_code` of the
    /// interpreter: it has one activation at a time.
    has_given_code: Vec<bool>,
    renew: Vec<bool>,
    ways: Vec<cobaltite_runtime::programs::Ways>,
    /// [MF] The reading of names without quotation marks which a CALL has settled for the run, as the interpreter has it.
    letters: Option<cobaltite_runtime::letters::Reading>,
    has_open_names: bool,
    /// Whether the switch for USE FOR DEBUGGING is on, and for each program how many of its
    /// sections for that are performed and have not come to their end. A description of the
    /// input can leave it unknown.
    debugging: Option<bool>,
    debugs: Vec<u32>,
    /// With STICKY-PERFORM, for each program the PERFORMs which had not come back when it did.
    sticky: Vec<Vec<Performed>>,
    /// The arguments of the run, without the name of the program, what programs have done to
    /// them and to the environment, and the operands of the next `cbl_beside_table`.
    arguments: Vec<Vec<u8>>,
    changed: cobaltite_runtime::outside::Changed,
    /// [MF] What took the command line with `command_line_accept` (HRRTRHRTCF0R).
    first_input: cobaltite_runtime::configuration::FirstInput,
    given: Vec<Vec<u8>>,
    /// Which programs were called once, and for each EXTERNAL record and file what the first
    /// program which has it made: the size, and which description.
    loaded: Vec<bool>,
    /// [MF] By which of its names each program is there, as `there_by` of the interpreter.
    there_by: Vec<Option<cobaltite_runtime::programs::ByName>>,
    /// [MF] For each call which has not come back, which parameters got a copy BY CONTENT or of a literal, as the
    /// `copies` of a frame of the interpreter.
    copied_parameters: Vec<Vec<bool>>,
    /// [MF] For each program and record of its `based` whose link is kept, whether its link is to such a copy, as
    /// `kept_copies` of the interpreter.
    kept_copies: std::collections::HashSet<(u32, u32)>,
    first_records: Vec<Option<u64>>,
    first_files: Vec<Option<u32>>,
    /// The PERFORM statements of each call which has not come back, and for each program which
    /// has not come back what it was called with, for declaratives of it which programs in it
    /// perform.
    stacks: Vec<*mut Performs>,
    called_with: Vec<Vec<(*const u8, *const u8, u64)>>,
    /// The switches, which a description of the input can leave unknown; the description, and
    /// what CDs keep.
    switches: Vec<Option<bool>>,
    described: Option<described::Described>,
    mcs: Option<communication::System>,
    cds: communication::Cds,
    /// What the first program is called with, as the description tells, and where each is and
    /// how long, as the program gets them.
    parameters: Vec<Vec<u8>>,
    addresses: Vec<*mut u8>,
    lengths: Vec<u64>,
    /// Where the memory of each program is, and each EXTERNAL record.
    memories: Vec<*mut u8>,
    externals: Vec<*mut u8>,
    /// The addresses of pointers, and what ALLOCATE gave.
    storage: pointers::Storage,
    undefined: undefined::Undefined,
    /// What there is of CICS.
    cics: cics::Session,
    /// What there is of IMS, and the masks of its PCBs.
    dli: cobaltite_description::dli::exec::Session,
    /// The C client of IBM MQ, with `[mq]` in the description (`mq`).
    mq: Option<Box<dyn cobaltite_description::mq::Client>>,
    /// What there is of OpenTP1, with `[opentp1]` in the description (`opentp1`).
    opentp1: cobaltite_description::opentp1::Session,
    /// The user files of a run with `[opentp1]` (none in S1).
    opentp1_files: cobaltite_description::opentp1::data::Files,
    masks: Vec<Box<[u8]>>,
    /// What is on the screen, and what is known of it.
    on_screen: cobaltite_description::screens::OnScreen,
    /// The terminal, when the program has one, as `cobaltite run` has it: only once the screen
    /// is used is it changed, and it is as before when this is dropped.
    console: Option<cobaltite_console::Console>,
    /// The documents which XML PARSE is at.
    documents: Vec<markup::Document>,
    /// The objects of native OO COBOL of Micro Focus.
    objects: objects::Objects,
    /// [MF] The test case of the Micro Focus Unit Testing Framework which the run is for.
    unit: Option<unit::UnitTest>,
    /// Coverage: for each program, how often each of its probes was reached (`cbl_count`).
    counts: Vec<Vec<u64>>,
    /// Coverage (C2, MC/DC): what the simple conditions of the decision being evaluated gave: the
    /// decision, theirs and that.
    observed: Vec<(u32, u32, bool)>,
    /// Coverage (C2, MC/DC): for each program, how often each vector of what the simple conditions of
    /// a decision gave came with each outcome.
    vectors: Vec<std::collections::BTreeMap<(usize, Vec<Option<bool>>, bool), u64>>,
}

/// Starts the run: reads what the program has, from `meta`.
#[no_mangle]
pub unsafe extern "C" fn cbl_start(meta: *const u8, length: usize) -> *mut Ctx {
    let bytes = std::slice::from_raw_parts(meta, length);
    // The version is the first field of the metadata: it is asked before the rest is read, as a program of an earlier
    // Cobaltite has other fields behind it than this one reads.
    let version: u32 = match postcard::take_from_bytes(bytes) {
        Ok((version, _)) => version,
        Err(e) => end_before(&format!("the program cannot be started: {e}")),
    };
    if let Err(text) = check_meta_version(version) {
        end_before(&text);
    }
    let meta: Meta = match postcard::from_bytes(bytes) {
        Ok(m) => m,
        Err(e) => end_before(&format!("the program cannot be started: {e}")),
    };
    // The calling and the called program have the same CHARSET (prnals 8.11 of Server Express 2.0).
    if let Some(p) = meta.programs.iter().find(|p| p.ebcdic != meta.programs[0].ebcdic) {
        end_before(&format!("{} and {} have different characters, CHARSET\"EBCDIC\" and CHARSET\"ASCII\", which programs of the same run cannot", meta.programs[0].name, p.name));
    }
    cobaltite_runtime::charset::set(if meta.programs.first().is_some_and(|p| p.ebcdic) { cobaltite_runtime::charset::Charset::Ebcdic } else { cobaltite_runtime::charset::Charset::Ascii });
    cobaltite_runtime::set_invalid_zoned(meta.programs.first().map_or(cobaltite_rules::InvalidZoned::Error, |p| p.rules.invalid_zoned));
    cobaltite_runtime::set_zoned_moves(meta.programs.first().map_or(cobaltite_rules::ZonedMoves::ByValue, |p| p.rules.zoned_moves));
    // [GC] What `.` and `,` are in characters which are moved to a number.
    cobaltite_runtime::set_commas(meta.programs.iter().map(|p| p.comma_is_point).collect());
    cobaltite_runtime::set_signs_of_zero(meta.programs.iter().map(|p| p.rules.sign_of_zero).collect());
    cobaltite_runtime::set_first_value_untold(meta.programs.iter().map(|p| p.first_value_untold).collect());
    // [MF] What reading an item of COMP"UNPACKED" with other bytes says (UDI016), as `cobaltite run` decides it.
    cobaltite_runtime::set_unspecified(meta.programs.iter().map(|p| p.unspecified.clone()).collect());
    // [MF] The digits of characters.
    cobaltite_runtime::set_micro_focus_numbers(meta.programs.first().is_some_and(|p| p.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus));
    // A packed item with an unused half byte which is not zero.
    cobaltite_runtime::set_unused_half(meta.programs.first().map_or(cobaltite_runtime::UnusedHalf::NotTold, |p| p.unused_half));
    cobaltite_runtime::set_cuts_digits(meta.programs.first().is_none_or(|p| p.rules.cuts_digits()));
    cobaltite_runtime::set_nearest_floats(meta.programs.first().is_some_and(|p| p.rules.rounds_moved_floats));
    // [MF] The run-time configuration file, before anything else (HRRTRHRTCF01).
    if let Some(first) = meta.programs.first().filter(|p| p.rules.reads_configuration) {
        // NATIVE-FLOATING-POINT of each program decides whether MAINFRAME_FLOATING_POINT counts for it (HRCDRHCDIRBD).
        let native = cobaltite_runtime::configuration::NativeFloats::of(meta.programs.iter().map(|p| p.native_floating_point));
        if let Err(e) = cobaltite_runtime::configuration::start(first.windows, first.configuration_edition, native, &first.unspecified) {
            end_before(&e);
        }
        // [MF] A file which some statement opens, in a format of the file handler configuration file which is
        // not done here: refused before anything runs, with the file of the first name, as `cobaltite run` (HRFLRHEXFH15, GUID-D5474B13).
        let handler = cobaltite_runtime::handler::current();
        let refused = meta.files.iter().filter_map(|f| f.shape.refused_by_handler(&f.name, &handler).map(|text| (f.name.clone(), text))).min();
        if let Some((_, text)) = refused {
            end_before(&text);
        }
    }
    // As `cobaltite run` does.
    let stdout = io::stdout();
    let out: Box<dyn Write> = if stdout.is_terminal() { Box::new(Characters::new(stdout)) } else { Box::new(BufWriter::new(stdout)) };
    let stderr = io::stderr();
    let errors: Box<dyn Write> = if stderr.is_terminal() { Box::new(Characters::new(stderr)) } else { Box::new(stderr) };
    let files: Vec<_> = meta.files.iter().map(levels::fresh).collect();
    let count = meta.programs.len();
    let external_files = meta.external_files.len();
    let records = meta.programs.iter().flat_map(|p| &p.externals).map(|e| e.0 as usize + 1).max().unwrap_or(0);
    let arguments = arguments();
    let (described, mcs) = described::read(!arguments.is_empty(), meta.source_encoding.as_deref());
    // [MF] The module which converts the file statuses with COBFSTATCONV is not called (HRCDRHCDIR1W).
    let converts = meta.programs.iter().find(|p| p.converts_file_status).map(|p| p.name.clone());
    if let Err(e) = cobaltite_runtime::outside::refuse_status_converter(converts.as_deref(), described.as_ref().map(|d| &d.description.environment)) {
        end_before(&e);
    }
    let debugging = if described.is_some() { false } else { debugging() };
    // Those of a description in the encoding of the source, as its literals; one which cannot be is refused when the
    // first program starts (`make_parameters`).
    let encoding = meta.source_encoding.clone();
    let arguments = match described.as_ref().map(|d| d.description.arguments_in(encoding.as_deref())) {
        Some(Ok(Some(all))) => all,
        Some(_) => Vec::new(),
        None => arguments.into_iter().map(String::into_bytes).collect(),
    };
    let mut storage = pointers::Storage::default();
    storage.addresses.set_pointer_size(meta.pointer_size as usize);
    let has_open_names = cobaltite_runtime::letters::has_open_names(&meta.programs);
    let ctx = Ctx {
        described_files: meta.files.len(),
        meta,
        called_name: Vec::new(),
        input: Box::new(io::stdin().lock()),
        out,
        errors,
        nums: Vec::new(),
        fault: None,
        in_arithmetic: false,
        asks: false,
        before_asking: (0, false),
        is_checked: false,
        zero_power: false,
        outcome: Outcome::Succeeded,
        is_area_kept: false,
        position: u32::MAX,
        moved: Vec::new(),
        moved_from: (0, 0, 0),
        moved_at: 0,
        moved_over: false,
        moved_fills: None,
        moved_rewrites: None,
        shown: Vec::new(),
        files,
        declared: None,
        opening: None,
        advance: None,
        page: None,
        stringing: None,
        unstringing: None,
        inspecting: None,
        frames: Vec::new(),
        results: Vec::new(),
        every: Vec::new(),
        started: None,
        random: std::cell::Cell::new(0),
        // The first program runs until the end.
        active: (0..count).map(|i| (i == 0) as u32).collect(),
        end_of_stack: end_of_stack(&length as *const usize as usize),
        callers: Vec::new(),
        chain_next: None,
        current_args: Vec::new(),
        current_lens: Vec::new(),
        main_program: 0,
        last_program: 0,
        called: vec![false; count],
        activations: (0..count).map(|_| Vec::new()).collect(),
        altered: (0..count).map(|_| Vec::new()).collect(),
        has_given_code: vec![false; count],
        renew: vec![false; count],
        ways: vec![Default::default(); count],
        letters: None,
        has_open_names,
        debugging: None,
        debugs: vec![0; count],
        sticky: (0..count).map(|_| Vec::new()).collect(),
        arguments,
        changed: cobaltite_runtime::outside::Changed::of_run(converts),
        first_input: Default::default(),
        given: Vec::new(),
        loaded: vec![false; count],
        // The first program is started by its own name.
        there_by: (0..count).map(|i| (i == 0).then_some(cobaltite_runtime::programs::ByName::Own)).collect(),
        copied_parameters: Vec::new(),
        kept_copies: Default::default(),
        first_records: vec![None; records],
        first_files: vec![None; external_files],
        stacks: Vec::new(),
        called_with: vec![Vec::new(); count],
        switches: Vec::new(),
        described,
        mcs,
        cds: Default::default(),
        parameters: Vec::new(),
        addresses: Vec::new(),
        lengths: Vec::new(),
        memories: Vec::new(),
        externals: Vec::new(),
        storage,
        undefined: Default::default(),
        cics: Default::default(),
        dli: Default::default(),
        mq: None,
        opentp1: Default::default(),
        opentp1_files: Default::default(),
        masks: Vec::new(),
        observed: Vec::new(),
        vectors: Vec::new(),
        on_screen: Default::default(),
        documents: Vec::new(),
        objects: objects::Objects::default(),
        counts: Vec::new(),
        unit: match unit::UnitTest::from_environment() {
            None => None,
            Some(Ok(u)) => Some(u),
            Some(Err(e)) => {
                eprintln!("{e}");
                std::process::exit(3)
            }
        },
        console: (io::stdin().is_terminal() && io::stdout().is_terminal()).then(cobaltite_console::Console::default),
    };
    let mut ctx = Box::new(ctx);
    ctx.check_communication();
    ctx.needs_description();
    ctx.switches = ctx.first_switches();
    ctx.debugging = ctx.first_debugging(debugging);
    ctx.started = ctx.time_now().ok();
    ctx.refuse_routines();
    ctx.load(0);
    Box::into_raw(ctx)
}

/// The arguments, as `cobaltite run` has those after `--`.
fn arguments() -> Vec<String> {
    std::env::args_os()
        .skip(1)
        .map(|a| a.into_string().unwrap_or_else(|a| end_before(&format!("the argument {a:?} is not Unicode"))))
        .collect()
}

/// The switch for USE FOR DEBUGGING, as `cobaltite run --debugging` gives it.
fn debugging() -> bool {
    match std::env::var("COBALTITE_DEBUGGING").as_deref() {
        Err(std::env::VarError::NotPresent) | Ok("0") => false,
        Ok("1") => true,
        _ => end_before("COBALTITE_DEBUGGING is 1 for the switch for USE FOR DEBUGGING, or 0."),
    }
}

fn end_before(text: &str) -> ! {
    eprintln!("{text}");
    std::process::exit(3)
}

/// Why a program compiled for `version` of the runtime cannot go on with this one (`VERSION`).
pub(crate) fn check_meta_version(version: u32) -> Result<(), String> {
    match version == VERSION {
        true => Ok(()),
        false => Err(format!("the program was compiled for version {version} of the runtime, which is {VERSION}")),
    }
}

/// As `refused` of the files of the interpreter: a pipe which the end or CANCEL closed, whose command failed (UFI020).
/// `is_text_lost`: the run ends with the text of a DISPLAY which is lost, and the refusal is a line after it.
fn refused_left<E: std::fmt::Display>(why: String, closed: Result<(), E>, is_text_lost: bool, errors: &mut dyn io::Write, told: impl FnOnce(String) -> E) -> Result<(), E> {
    match closed {
        Ok(()) => Err(told(why)),
        Err(lost) if is_text_lost => Err(told(format!("{lost}\n{why}"))),
        Err(first) => {
            let _ = writeln!(errors, "{why}").and_then(|()| errors.flush());
            Err(first)
        }
    }
}

impl Ctx {
    /// The program whose statement is executed: each function of a program has its PERFORMs until it comes back.
    pub(crate) fn running(&self) -> usize {
        self.stacks.last().map_or(0, |&s| unsafe { (*s).program as usize })
    }

    /// The policy of behaviour no manual settles which a point reached while running takes: that of the source file of
    /// the statement, as `policy` of the interpreter.
    pub(crate) fn policy(&self) -> &cobaltite_rules::unspecified::Policy {
        let program = self.stacks.last().map_or(self.last_program, |&s| unsafe { (*s).program as usize });
        &self.meta.programs[program].unspecified
    }

    /// Ends the run as the interpreter does when a program goes wrong, at the position of the
    /// operation `cbl_at` set (the end of its block).
    fn fail(&mut self, text: &str) -> ! {
        self.fail_at(Some(self.position), text)
    }

    /// The same at `position` of [`Meta::positions`]; `None` prints the first place with `:0:0`,
    /// as `cobaltite run` prints a failure before the run starts (`source:0:0`).
    fn fail_at(&mut self, position: Option<u32>, text: &str) -> ! {
        self.close_after_failure();
        let where_ = match position.and_then(|p| self.meta.positions.get(p as usize)) {
            Some(&(place, line, column)) => {
                let (name, relative) = &self.meta.places[place as usize];
                let name = if *relative { cobaltite_core::sources::from_here(name) } else { name.clone() };
                format!("{name}:{line}:{column}")
            }
            None => {
                let (name, relative) = match self.meta.places.first() {
                    Some((name, relative)) => (name.as_str(), *relative),
                    None => ("", false),
                };
                let name = if relative { cobaltite_core::sources::from_here(name) } else { name.to_string() };
                format!("{name}:0:0")
            }
        };
        let told = format!("{where_}: {text}");
        if !self.failed_for_runner(&told, text.starts_with("not supported")) {
            eprintln!("{told}");
        }
        self.exit_failed(text)
    }

    /// Ends the run with the number of an error which has this text, after it was told (design/exit-status.md).
    pub(crate) fn exit_failed(&mut self, text: &str) -> ! {
        self.exit(end_of_run::status(text))
    }

    fn fault(&mut self, fault: Fault) -> ! {
        self.fail(&end_of_run::fault_text(&fault))
    }

    fn text(&self, i: u32) -> &str {
        &self.meta.texts[i as usize]
    }

    fn kind(&self, i: u32) -> &Kind {
        &self.meta.kinds[i as usize]
    }

    fn rules(&self, program: u32) -> &cobaltite_rules::RunRules {
        &self.meta.programs[program as usize].rules
    }

    /// At the end of the run: what a DISPLAY WITH NO ADVANCING left for the file of OUTDD, as `cobaltite run`.
    fn end_displayed(&mut self) -> io::Result<()> {
        let mut lost = Vec::new();
        for (c, f) in self.files.iter_mut().zip(&self.meta.files) {
            let (displayed, opened) = (&mut c.displayed, &mut c.opened);
            let ended = displayed.at_end(&f.name, |p| &self.meta.programs[p].unspecified).and_then(|records| {
                let is_written = records.iter().all(|r| opened.write(Some(r), false, None, None, &[], None).status[0] == b'0');
                if is_written { Ok(()) } else { Err(files::not_closed_text(&f.name)) }
            });
            lost.extend(ended.err());
        }
        if lost.is_empty() { Ok(()) } else { Err(io::Error::other(lost.join("\n"))) }
    }

    /// After a failure, which is told by itself afterwards, below the screen: closes the files, and tells what of a DISPLAY with OUTDD could
    /// not be written.
    pub(crate) fn close_after_failure(&mut self) {
        let lost = self.end_displayed();
        self.console = None;
        let _ = self.out.flush();
        if let Err(lost) = lost {
            eprintln!("{lost}");
        }
        let _ = self.close_all(true);
        let _ = self.out.flush();
    }

    /// Closes what is still open at the end of the run. `is_failed`: after an error, which is what the run ends with.
    fn close_all(&mut self, is_failed: bool) -> io::Result<()> {
        // [MF] The files of CBL_OPEN_FILE and CBL_CREATE_FILE (HRCLRHCALL1K).
        cobaltite_runtime::byte_files::close_all();
        let displayed = self.end_displayed();
        let is_text_lost = !is_failed && displayed.is_err();
        let mut result = if is_failed { Err(io::Error::other("the run has failed")) } else { displayed };
        for (c, f) in self.files.iter_mut().zip(&self.meta.files) {
            if c.opened.is_on_pipe() {
                result = result.and(self.out.flush()).and(self.errors.flush());
            }
            if c.opened.is_open() && c.opened.close_left() != files::OK {
                result = result.and(Err(io::Error::other(files::not_closed_text(&f.name))));
            }
            if let Some((device, bytes)) = c.opened.take_output() {
                let to = if device == files::Device::Error { &mut self.errors } else { &mut self.out };
                result = result.and(to.write_all(&bytes));
            }
            if let Some(why) = c.opened.take_refusal() {
                result = refused_left(why, result, is_text_lost, &mut self.errors, io::Error::other);
            }
        }
        self.close_retired(result, is_text_lost)
    }

    fn keep(&mut self, n: Num) -> u32 {
        self.nums.push(n);
        self.nums.len() as u32
    }

    fn num(&self, h: u32) -> &Num {
        &self.nums[h as usize - 1]
    }

    /// A fault which can be a size error, or else is the end.
    fn arithmetic_fault(&mut self, fault: Fault) -> u32 {
        if !self.in_arithmetic {
            self.fault(fault);
        }
        self.fault.get_or_insert(fault);
        0
    }

    /// A place cannot be found: the end, or nothing to ask about a pair.
    fn not_there(&mut self, text: &str) {
        if !self.asks {
            self.fail(text);
        }
        self.fault.get_or_insert(Fault::NotNumeric);
    }

    fn skips(&self) -> bool {
        self.fault.is_some()
    }

    fn source<'a>(&'a self, tag: u32, id: u32, bytes: &'a [u8]) -> Source<'a> {
        match tag {
            ITEM => Source::Item(&self.meta.kinds[id as usize], bytes),
            RESULT => match &self.results[id as usize] {
                (text, true) => Source::National(text),
                (text, false) => Source::Text(text),
            },
            _ => match &self.meta.constants[id as usize] {
                Constant::Text(t) => Source::Text(t),
                Constant::National(t) => Source::National(t),
                Constant::Number(n, digits) => Source::Literal(*n, *digits),
                Constant::Figurative(f) => Source::Figurative(f),
            },
        }
    }
}

unsafe fn bytes<'a>(ptr: *const u8, len: u64) -> &'a [u8] {
    if len == 0 { &[] } else { std::slice::from_raw_parts(ptr, len as usize) }
}

unsafe fn bytes_mut<'a>(ptr: *mut u8, len: u64) -> &'a mut [u8] {
    if len == 0 { &mut [] } else { std::slice::from_raw_parts_mut(ptr, len as usize) }
}

/// The operation which is executed now, for messages.
#[no_mangle]
pub unsafe extern "C" fn cbl_at(ctx: *mut Ctx, position: u32) {
    let ctx = &mut *ctx;
    ctx.position = position;
    ctx.nums.clear();
    ctx.results.clear();
    ctx.undefined.forgets_results();
}

/// Ends the run with one of [`Meta::texts`].
#[no_mangle]
pub unsafe extern "C" fn cbl_fail(ctx: *mut Ctx, text: u32) -> ! {
    let ctx = &mut *ctx;
    let text = ctx.text(text).to_string();
    ctx.fail(&text)
}

/// The same for a run-time error whose text the compiler makes (design/exit-status.md).
#[no_mangle]
pub unsafe extern "C" fn cbl_run_time_error(ctx: *mut Ctx, text: u32) -> ! {
    let ctx = &mut *ctx;
    let text = end_of_run::error(ctx.text(text).to_string());
    ctx.fail(&text)
}

/// What stands in a text for a number which is only known when the program is executed, see [`cbl_fail_number`].
pub const NUMBER_MARK: &str = "\u{1}";

/// Ends the run with one of [`Meta::texts`], in which [`NUMBER_MARK`] stands for `n`.
#[no_mangle]
pub unsafe extern "C" fn cbl_fail_number(ctx: *mut Ctx, text: u32, n: u64) -> ! {
    let ctx = &mut *ctx;
    let text = ctx.text(text).replace(NUMBER_MARK, &n.to_string());
    ctx.fail(&text)
}

/// Ends the run with the RETURN-CODE in this item, as STOP RUN or the end of the first program.
#[no_mangle]
pub unsafe extern "C" fn cbl_stop(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64) -> ! {
    let ctx = &mut *ctx;
    // [MF] What a routine did not tell of its status would leave the run here (UCA051, UCA053).
    let told = ctx.undefined.check_read(ptr, len as usize, "RETURN-CODE", ctx.policy());
    if let Err(text) = told {
        ctx.fail(&text);
    }
    ctx.stopped_for_runner(kind, ptr, len);
    // The run ends as it should: what it did with DL/I is committed.
    if let Err(text) = ctx.dli_ends() {
        ctx.fail(&text);
    }
    // CSPG, at the end of the task.
    if let Err(text) = crate::cics::cics_ends(ctx) {
        ctx.fail(&text);
    }
    // OpenTP1 commits a transaction which is open when the UAP ends normally (PROG0060).
    if let Err(text) = ctx.opentp1_ends() {
        ctx.fail(&text);
    }
    ctx.leave_screen();
    ctx.console = None;
    if let Err(e) = ctx.out.flush().and_then(|_| ctx.errors.flush()) {
        ctx.fail(&end_of_run::io_text(&e));
    }
    let bytes = bytes(ptr, len);
    let code = match ctx.kind(kind) {
        Kind::Number(n) => match n.get(bytes) {
            Ok(code) => code.value as i32,
            Err(_) => {
                let text = statements::not_a_number("RETURN-CODE", bytes);
                ctx.fail(&text)
            }
        },
        _ => unreachable!("RETURN-CODE is a number"),
    };
    if let Err(e) = ctx.close_all(false) {
        // As `cobaltite run` reports it, without a place.
        let _ = ctx.out.flush();
        let e = end_of_run::io_text(&e);
        if !ctx.failed_for_runner(&e, e.starts_with("not supported")) {
            eprintln!("{e}");
        }
        ctx.exit_failed(&e);
    }
    ctx.done_for_runner();
    // All of the number: Windows takes it, UNIX keeps the low 8 bits.
    ctx.exit(code)
}

// -- numbers ------------------------------------------------------------------

macro_rules! with_numbers {
    ($ty:expr, $n:ident => $body:expr) => {
        match $ty {
            crate::FORTY => { type $n = cobaltite_runtime::Forty; $body }
            crate::EXACT => { type $n = cobaltite_runtime::Exact; $body }
            crate::FLOAT => { type $n = cobaltite_runtime::Float; $body }
            _ => { type $n = cobaltite_runtime::Decimal; $body }
        }
    };
}
pub(crate) use with_numbers;

trait Kept: Arithmetic {
    fn kept(self) -> Num;
    fn of(n: &Num) -> &Self;
}

macro_rules! kept {
    ($t:ident) => {
        impl Kept for $t {
            fn kept(self) -> Num {
                Num::$t(self)
            }
            fn of(n: &Num) -> &Self {
                match n {
                    Num::$t(x) => x,
                    _ => unreachable!("a statement computes with one kind of numbers"),
                }
            }
        }
    };
}
kept!(Forty);
kept!(Exact);
kept!(Float);
kept!(Decimal);

fn literal(lo: u64, hi: u64, scale: i32) -> Decimal {
    Decimal { value: ((hi as u128) << 64 | lo as u128) as i128, scale }
}

/// A numeric literal.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_literal(ctx: *mut Ctx, ty: u32, lo: u64, hi: u64, scale: i32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let d = literal(lo, hi, scale);
    with_numbers!(ty, N => { let n: N = d.into(); ctx.keep(n.kept()) })
}

/// The number in an item which is numeric or in floating point.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_item(ctx: *mut Ctx, ty: u32, kind: u32, ptr: *const u8, len: u64, name: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let bytes = bytes(ptr, len);
    let not_a_number = |ctx: &mut Ctx| {
        let text = statements::not_a_number(ctx.text(name), bytes);
        ctx.not_there(&text);
        0
    };
    match ctx.kind(kind).clone() {
        Kind::Floating(f) => {
            let Ok(number) = f.get(bytes) else { return not_a_number(ctx) };
            with_numbers!(ty, N => match N::of_exact(number) {
                Some(n) => ctx.keep(n.kept()),
                None => ctx.arithmetic_fault(Fault::TooLarge),
            })
        }
        Kind::Number(n) => {
            let d = match n.get(bytes) {
                Ok(d) => d,
                Err(Fault::NotNumeric) => return not_a_number(ctx),
                // Such as UDI016 of COMP"UNPACKED": what the fault itself says, as `cobaltite run`.
                Err(fault) => {
                    ctx.not_there(&end_of_run::fault_text(&fault));
                    return 0;
                }
            };
            with_numbers!(ty, N => { let n: N = d.into(); ctx.keep(n.kept()) })
        }
        Kind::ExternalFloat(_) => {
            let text = format!("not yet: reading the external floating-point item {} as a number", ctx.text(name));
            ctx.not_there(&text);
            0
        }
        _ => unreachable!("expressions are made of numbers"),
    }
}

/// What `cbl_n_item` does with an item which is not a number. The code which reads an item
/// itself calls this where it finds that the bytes are not a number.
#[no_mangle]
pub unsafe extern "C" fn cbl_not_a_number(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32) -> ! {
    let ctx = &mut *ctx;
    let text = statements::not_a_number(ctx.text(name), bytes(ptr, len));
    ctx.fail(&text)
}

pub const ADD: u32 = 0;
pub const SUBTRACT: u32 = 1;
pub const MULTIPLY: u32 = 2;
pub const DIVIDE: u32 = 3;
pub const POWER: u32 = 4;

/// Two numbers with an operator, with the digits of the form at most.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_binary(ctx: *mut Ctx, program: u32, ty: u32, operator: u32, a: u32, b: u32, integer: u32, decimals: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let form = Form { integer, decimals };
    let rules = *ctx.rules(program);
    with_numbers!(ty, N => {
        let (x, y) = (N::of(ctx.num(a)).clone(), N::of(ctx.num(b)).clone());
        let result = match operator {
            ADD => x.sum(&y, form),
            SUBTRACT => x.sum(&y.opposite(), form),
            MULTIPLY => x.product(&y, form),
            DIVIDE => x.quotient(&y, form),
            _ => {
                let is_exact = rules.is_exact();
                let has_none = !is_exact && (ctx.is_checked || rules.precision == cobaltite_rules::Precision::Forty);
                statements::power(&x, &y, form, is_exact, has_none).map(|(power, zero_power)| {
                    ctx.zero_power |= zero_power;
                    power
                })
            }
        };
        match result {
            Ok(n) => ctx.keep(n.kept()),
            Err(fault) => ctx.arithmetic_fault(fault),
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn cbl_n_negate(ctx: *mut Ctx, a: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let n = match ctx.num(a).clone() {
        Num::Forty(x) => Num::Forty(x.opposite()),
        Num::Exact(x) => Num::Exact(x.opposite()),
        Num::Float(x) => Num::Float(x.opposite()),
        Num::Decimal(x) => Num::Decimal(x.opposite()),
    };
    ctx.keep(n)
}

/// The same as a decimal, where it cannot have more digits than that.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_decimal(ctx: *mut Ctx, a: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    match decimal_of(ctx.num(a)) {
        Some(d) => ctx.keep(Num::Decimal(d)),
        None => {
            ctx.not_there(TOO_MANY_DIGITS);
            0
        }
    }
}

/// A number as a decimal, as `cbl_n_decimal` makes it: `None` if it has more digits than one has.
fn decimal_of(n: &Num) -> Option<Decimal> {
    match n.clone() {
        Num::Forty(x) => x.decimal(),
        Num::Exact(x) => x.decimal(),
        Num::Float(x) => Some(x.decimal().expect("has few digits")),
        Num::Decimal(x) => Some(x),
    }
}

/// Why [`decimal_of`] gives none.
const TOO_MANY_DIGITS: &str = "a number has more than 38 digits";

/// The value of an item in floating point, computed with numbers `ty`, as a decimal: as
/// `cbl_n_item` and then `cbl_n_decimal` find it outside of arithmetic; or why it has none.
pub(crate) fn floating_decimal(ty: u32, kind: &Kind, bytes: &[u8], name: &str) -> Result<Decimal, String> {
    let Kind::Floating(f) = kind else {
        return match kind {
            Kind::ExternalFloat(_) => Err(format!("not yet: reading the external floating-point item {name} as a number")),
            _ => unreachable!("it is in floating point"),
        };
    };
    let Ok(number) = f.get(bytes) else { return Err(statements::not_a_number(name, bytes)) };
    let n = with_numbers!(ty, N => N::of_exact(number).map(|n| n.kept())).ok_or_else(|| Fault::TooLarge.to_string())?;
    decimal_of(&n).ok_or_else(|| TOO_MANY_DIGITS.to_string())
}

/// A statement starts to compute something, with ON SIZE ERROR if `checked`.
#[no_mangle]
pub unsafe extern "C" fn cbl_arithmetic(ctx: *mut Ctx, checked: bool) {
    let ctx = &mut *ctx;
    ctx.is_checked = checked;
    ctx.in_arithmetic = true;
    ctx.fault = None;
}

/// Places are looked for, those of a pair of operands or one whose bytes are looked at, until `cbl_asked`. No fault of the statement is pending
/// then, which this would forget: that is before the statement computes, or at the turn of a receiver behind `cbl_computed`, which took the fault.
#[no_mangle]
pub unsafe extern "C" fn cbl_ask(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    ctx.asks = true;
    ctx.before_asking = (ctx.random.get(), ctx.zero_power);
    ctx.in_arithmetic = true;
    ctx.fault = None;
}

/// They were looked for. Gives whether each of them is there. Nothing else stays of it: the statement gets the random numbers which it gets
/// without a look.
#[no_mangle]
pub unsafe extern "C" fn cbl_asked(ctx: *mut Ctx) -> bool {
    let ctx = &mut *ctx;
    ctx.asks = false;
    ctx.in_arithmetic = false;
    let (random, zero_power) = ctx.before_asking;
    ctx.random.set(random);
    ctx.zero_power = zero_power;
    ctx.fault.take().is_none()
}

/// It is computed. Gives 1 if there is a value, or 0 after a size error.
#[no_mangle]
pub unsafe extern "C" fn cbl_computed(ctx: *mut Ctx, program: u32, checked: bool) -> u32 {
    let ctx = &mut *ctx;
    ctx.is_checked = false;
    ctx.in_arithmetic = false;
    // It still has a value.
    if std::mem::take(&mut ctx.zero_power) && checked {
        ctx.outcome = Outcome::Failed;
    }
    let refuses = ctx.rules(program).refuses_division_by_zero();
    match ctx.fault.take().map(|fault| statements::undefined_division(fault, checked, refuses)) {
        None => 1,
        Some(fault) if statements::is_size_error(&fault, checked, ctx.rules(program).ignores_division_by_zero()) => {
            ctx.outcome = Outcome::Failed;
            0
        }
        Some(fault) => ctx.fault(fault),
    }
}

/// Puts a number into an item. `unchecked`: the bits of `statements::Unchecked`, see `statements::put_result`.
#[no_mangle]
pub unsafe extern "C" fn cbl_store(ctx: *mut Ctx, h: u32, kind: u32, ptr: *mut u8, len: u64, rounded: bool, checked: bool, unchecked: u32) {
    let ctx = &mut *ctx;
    let target = bytes_mut(ptr, len);
    let kind = ctx.kind(kind).clone();
    let unchecked = statements::Unchecked::new(unchecked as u16);
    let fits = match ctx.num(h).clone() {
        Num::Forty(x) => statements::put_result(&kind, target, x, rounded, checked, unchecked),
        Num::Exact(x) => statements::put_result(&kind, target, x, rounded, checked, unchecked),
        Num::Float(x) => statements::put_result(&kind, target, x, rounded, checked, unchecked),
        Num::Decimal(x) => statements::put_result(&kind, target, x, rounded, checked, unchecked),
    };
    // An item which has what it had is as undefined as it was.
    if !matches!(fits, Ok(false)) || !statements::keeps_value(&kind, checked, unchecked) {
        ctx.undefined.defines(ptr, len);
    }
    match fits {
        Ok(true) => {}
        Ok(false) => ctx.outcome = Outcome::Failed,
        Err(fault) => ctx.fault(fault),
    }
}

/// The start of COMPUTE and the like: gives whether one of the same statement before has
/// failed, if this one `continues` it.
#[no_mangle]
pub unsafe extern "C" fn cbl_compute_start(ctx: *mut Ctx, continues: bool) -> bool {
    let ctx = &mut *ctx;
    let failed = continues && ctx.outcome == Outcome::Failed;
    ctx.outcome = Outcome::Succeeded;
    failed
}

#[no_mangle]
pub unsafe extern "C" fn cbl_compute_end(ctx: *mut Ctx, failed: bool) {
    if failed {
        (*ctx).outcome = Outcome::Failed;
    }
}

/// Whether the last operation which can fail did so: 0 succeeded, 1 failed, 2 error.
#[no_mangle]
pub unsafe extern "C" fn cbl_outcome(ctx: *mut Ctx) -> u32 {
    match (*ctx).outcome {
        Outcome::Succeeded => 0,
        Outcome::Failed => 1,
        Outcome::Error => 2,
    }
}

/// [MF] Whether the last WRITE left the record area as it is, so that FDCLEAR does not clear it.
#[no_mangle]
pub unsafe extern "C" fn cbl_area_kept(ctx: *mut Ctx) -> bool {
    (*ctx).is_area_kept
}

#[no_mangle]
pub unsafe extern "C" fn cbl_succeed(ctx: *mut Ctx) {
    (*ctx).outcome = Outcome::Succeeded;
}

/// DIVIDE with REMAINDER where intermediate results are limited, of two decimals. Puts the
/// quotient and the remainder into `quotient` and `rest`; gives 0 after a size error. `of_stored`: see `Operation::Divide` of
/// cobaltite-ir.
#[no_mangle]
pub unsafe extern "C" fn cbl_limited_division(
    ctx: *mut Ctx,
    program: u32,
    a: u32,
    b: u32,
    kind: u32,
    rounded: bool,
    checked: bool,
    quotient: *mut u32,
    rest: *mut u32,
    of_stored: bool,
) -> u32 {
    let c = &mut *ctx;
    if c.skips() {
        return cbl_computed(ctx, program, checked);
    }
    let (x, y) = (*Decimal::of(c.num(a)), *Decimal::of(c.num(b)));
    let scale = statements::quotient_scale(c.kind(kind));
    let most = c.rules(program).most_digits().expect("is limited");
    let stored = of_stored.then(|| statements::stored_quotient(c.kind(kind)));
    cbl_arithmetic(ctx, checked);
    let c = &mut *ctx;
    match statements::limited_division(x, y, scale, rounded, most, stored) {
        Ok((q, r)) => {
            *quotient = c.keep(Num::Decimal(q));
            *rest = c.keep(Num::Decimal(r));
        }
        Err(fault) => {
            c.arithmetic_fault(fault);
        }
    }
    cbl_computed(ctx, program, checked)
}

/// The whole quotient of a DIVIDE with REMAINDER where all digits count.
#[no_mangle]
pub unsafe extern "C" fn cbl_whole_quotient(ctx: *mut Ctx, a: u32, b: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let result = match (ctx.num(a).clone(), ctx.num(b).clone()) {
        (Num::Forty(x), Num::Forty(y)) => statements::whole_quotient(&x, &y).map(Num::Forty),
        (Num::Exact(x), Num::Exact(y)) => statements::whole_quotient(&x, &y).map(Num::Exact),
        _ => unreachable!("is for Micro Focus and GnuCOBOL"),
    };
    match result {
        Ok(n) => ctx.keep(n),
        Err(fault) => ctx.arithmetic_fault(fault),
    }
}

/// The remainder after the quotient of [`cbl_whole_quotient`] is stored into an item. `of_stored`: see `Operation::Divide` of
/// cobaltite-ir.
#[no_mangle]
pub unsafe extern "C" fn cbl_remainder(ctx: *mut Ctx, a: u32, b: u32, quotient: u32, kind: u32, of_stored: bool) -> u32 {
    let ctx = &mut *ctx;
    let scale = statements::quotient_scale(ctx.kind(kind));
    let stored = of_stored.then(|| statements::stored_quotient(ctx.kind(kind)));
    let result = match (ctx.num(a).clone(), ctx.num(b).clone(), ctx.num(quotient).clone()) {
        (Num::Forty(x), Num::Forty(y), Num::Forty(q)) => statements::remainder_after(&x, &y, &q, scale, stored),
        (Num::Exact(x), Num::Exact(y), Num::Exact(q)) => statements::remainder_after(&x, &y, &q, scale, stored),
        _ => unreachable!("is for Micro Focus and GnuCOBOL"),
    };
    match result {
        Ok(n) => ctx.keep(Num::Exact(n)),
        Err(fault) => ctx.fault(fault),
    }
}

/// Whether a DIVIDE with REMAINDER puts the remainder into its item after the quotient: not
/// after a size error, but for GnuCOBOL.
#[no_mangle]
pub unsafe extern "C" fn cbl_puts_remainder(ctx: *mut Ctx, program: u32) -> bool {
    let ctx = &*ctx;
    ctx.outcome != Outcome::Failed || ctx.rules(program).is_exact()
}

fn integer(ctx: &Ctx, h: u32) -> Option<i128> {
    match ctx.num(h) {
        Num::Decimal(d) => d.to_integer(),
        _ => unreachable!("is evaluated as a decimal"),
    }
}

/// The occurrence which a subscript stands for, from 0. `is_asked`: see `statements::occurrence_of`.
#[no_mangle]
pub unsafe extern "C" fn cbl_occurrence(ctx: *mut Ctx, h: u32, max: u64, name: u32, is_asked: bool) -> u64 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    match statements::occurrence_of(integer(ctx, h), max, ctx.text(name), is_asked) {
        Ok(n) => n as u64,
        Err(text) => {
            ctx.not_there(&text);
            0
        }
    }
}

/// A subscript which the code computed, of 128 bits in two halves, is not within its table:
/// ends the run as `cbl_occurrence` does.
#[no_mangle]
pub unsafe extern "C" fn cbl_bad_occurrence(ctx: *mut Ctx, lo: u64, hi: u64, max: u64, name: u32, is_asked: bool) -> ! {
    let ctx = &mut *ctx;
    let n = ((hi as u128) << 64 | lo as u128) as i128;
    let text = statements::occurrence_of(Some(n), max, ctx.text(name), is_asked).expect_err("is not within the table");
    ctx.fail(&text)
}

/// The same as `cbl_occurrence`, but a number which is not from 1 to `max` is noted in `noted`, if it is the first one, and the
/// result is what `statements::outside` makes of it. `cbl_reached` decides about it.
#[no_mangle]
pub unsafe extern "C" fn cbl_occurrence_or_outside(ctx: *mut Ctx, h: u32, max: u64, name: u32, noted: *mut [i64; 2]) -> i64 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    match integer(ctx, h) {
        Some(n) if n < 1 || n > max as i128 => note_outside(n, max, &mut *noted),
        n => match statements::occurrence(n, max, ctx.text(name)) {
            Ok(n) => n as i64,
            Err(text) => {
                ctx.not_there(&text);
                0
            }
        },
    }
}

/// The same for a number which the code computed, of 128 bits in two halves, and which is not from 1 to `max`.
#[no_mangle]
pub unsafe extern "C" fn cbl_beside_table(_ctx: *mut Ctx, lo: u64, hi: u64, max: u64, noted: *mut [i64; 2]) -> i64 {
    note_outside(((hi as u128) << 64 | lo as u128) as i128, max, &mut *noted)
}

fn note_outside(n: i128, max: u64, noted: &mut [i64; 2]) -> i64 {
    if noted[1] == 0 {
        *noted = [n.clamp(i64::MIN as i128, i64::MAX as i128) as i64, max as i64];
    }
    statements::outside(n)
}

/// Ends the run if a place of `size` bytes at `at` in its area is not in what its subscripts reach: see [`statements::reached`].
#[no_mangle]
pub unsafe extern "C" fn cbl_reached(ctx: *mut Ctx, at: i64, size: u64, from: u64, to: u64, reach: u32, name: u32, noted: *const [i64; 2]) {
    let ctx = &mut *ctx;
    if ctx.asks && ctx.skips() {
        return;
    }
    let [n, max] = *noted;
    let within = statements::Within { from: from as usize, to: to as usize, reach: statements::Reach::of_code(reach) };
    if let Err(text) = statements::reached(at as i128, size as usize, within, n as i128, max as u64, ctx.text(name)) {
        ctx.not_there(&text);
    }
}

/// How many occurrences a table has which OCCURS DEPENDING ON, with the count `h`, from `least` to `max`: see
/// [`statements::occurrences`].
#[no_mangle]
pub unsafe extern "C" fn cbl_occurrences(ctx: *mut Ctx, h: u32, least: u64, max: u64, is_point: bool, name: u32) -> u64 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    match statements::occurrences(integer(ctx, h), least, max, is_point, ctx.text(name)) {
        Ok(n) => n as u64,
        Err(text) => {
            ctx.not_there(&text);
            0
        }
    }
}

/// Puts bytes of INITIALIZE at `offset` of an item whose length changes.
#[no_mangle]
pub unsafe extern "C" fn cbl_fill(ctx: *mut Ctx, ptr: *mut u8, len: u64, offset: u64, from: *const u8, length: u64) {
    (*ctx).undefined.defines(ptr.wrapping_add(offset as usize), length.min(len.saturating_sub(offset)));
    statements::fill(bytes_mut(ptr, len), offset as usize, bytes(from, length));
}

/// Reference modification of `size` bytes: gives the length and puts where it starts into
/// `start`. `length` is 0 if it is the rest. `may_be_empty` and `can_leave_item` are those of the part.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_part(ctx: *mut Ctx, from: u32, length: u32, size: u64, width: u64, may_be_empty: bool, can_leave_item: bool, name: u32, start: *mut u64) -> u64 {
    let ctx = &mut *ctx;
    *start = 0;
    if ctx.skips() {
        return size;
    }
    let from = integer(ctx, from).unwrap_or(0);
    let length = (length != 0).then(|| integer(ctx, length).unwrap_or(0));
    match statements::reference_part(from, length, size as usize, width as usize, may_be_empty, can_leave_item, ctx.text(name)) {
        Ok(range) => {
            *start = range.start as u64;
            range.len() as u64
        }
        Err(text) => {
            ctx.not_there(&text);
            0
        }
    }
}

/// An item of a parameter goes beyond what the program was called with.
#[no_mangle]
pub unsafe extern "C" fn cbl_beyond_parameter(ctx: *mut Ctx, name: u32, last: u64, all: u64) -> ! {
    let ctx = &mut *ctx;
    let text = statements::beyond_parameter(ctx.text(name), last as usize, all as usize);
    ctx.fail(&text)
}

/// The program was called without this parameter.
#[no_mangle]
pub unsafe extern "C" fn cbl_missing_parameter(ctx: *mut Ctx, name: u32) -> ! {
    let ctx = &mut *ctx;
    let text = statements::missing_parameter(ctx.text(name));
    ctx.fail(&text)
}

/// For GO TO ... DEPENDING ON: which of `count` targets, from 0, or `count` for none.
#[no_mangle]
pub unsafe extern "C" fn cbl_target(ctx: *mut Ctx, h: u32, count: u64) -> u64 {
    let ctx = &*ctx;
    let n = integer(ctx, h);
    n.and_then(|n| u64::try_from(n - 1).ok()).filter(|&n| n < count).unwrap_or(count)
}

fn ordering(o: std::cmp::Ordering) -> i32 {
    o as i32
}

/// How two numbers of the same kind compare: -1, 0 or 1.
#[no_mangle]
pub unsafe extern "C" fn cbl_order(ctx: *mut Ctx, a: u32, b: u32) -> i32 {
    let ctx = &*ctx;
    ordering(match (ctx.num(a), ctx.num(b)) {
        (Num::Forty(x), Num::Forty(y)) => x.order(y),
        (Num::Exact(x), Num::Exact(y)) => x.order(y),
        (Num::Float(x), Num::Float(y)) => x.order(y),
        // As the interpreter compares what it evaluated.
        (Num::Decimal(x), Num::Decimal(y)) => x.compare(*y),
        _ => unreachable!("both are computed alike"),
    })
}

/// How two numbers compare where one of them is in floating point, for GnuCOBOL. Both are
/// exact; `literal_first` if the first is a literal.
#[no_mangle]
pub unsafe extern "C" fn cbl_order_floating(ctx: *mut Ctx, a: u32, b: u32, literal_first: bool) -> i32 {
    let ctx = &*ctx;
    let value = |h| nearest_to_zero(Exact::of(ctx.num(h)));
    let (x, y) = (value(a), value(b));
    // A literal is always the second one.
    ordering(if literal_first { compare_floating(y, x).reverse() } else { compare_floating(x, y) })
}

// -- characters ---------------------------------------------------------------

/// How two sources compare as characters, in the order of the program: -1, 0 or 1. `relation` is the code of the relation, see
/// `relation_holds` in cobaltite-runtime: the order of NATIVE"EBCDIC" is asked for only where it needs one.
#[no_mangle]
pub unsafe extern "C" fn cbl_compare(
    ctx: *mut Ctx,
    program: u32,
    at: u32,
    ai: u32,
    ap: *const u8,
    al: u64,
    bt: u32,
    bi: u32,
    bp: *const u8,
    bl: u64,
    name: u32,
    relation: u32,
) -> i32 {
    let ctx = &mut *ctx;
    let (a, b) = (ctx.source(at, ai, bytes(ap, al)), ctx.source(bt, bi, bytes(bp, bl)));
    let result = compare_for(a, b, ctx.meta.programs[program as usize].collation.as_ref(), |o| cobaltite_runtime::relation_holds(relation, o));
    match result {
        Ok(o) => ordering(o),
        // One of the two at most is a number: `name` is that of it.
        Err(Fault::NotNumeric) if matches!(a, Source::Item(Kind::Number(_), _)) => cbl_not_a_number(ctx, ap, al, name),
        Err(Fault::NotNumeric) if matches!(b, Source::Item(Kind::Number(_), _)) => cbl_not_a_number(ctx, bp, bl, name),
        Err(fault) => ctx.fault(fault),
    }
}

/// [MF] [`cbl_compare`] with DBSPACE"MIXED" (HRCDRHCDIR2J): `space` is the DBCS space, its first byte high;
/// `defined` is 1 if the page defines the comparison (see `Mixed` in cobaltite-runtime); `relation` is the code of the
/// relation, see `relation_holds` there.
#[no_mangle]
pub unsafe extern "C" fn cbl_compare_mixed(
    ctx: *mut Ctx,
    program: u32,
    at: u32,
    ai: u32,
    ap: *const u8,
    al: u64,
    bt: u32,
    bi: u32,
    bp: *const u8,
    bl: u64,
    space: u32,
    defined: u32,
    relation: u32,
) -> i32 {
    let ctx = &mut *ctx;
    let mixed = cobaltite_runtime::Mixed { space: (space as u16).to_be_bytes(), defined: defined != 0 };
    let result = cobaltite_runtime::compare_mixed(ctx.source(at, ai, bytes(ap, al)), ctx.source(bt, bi, bytes(bp, bl)), ctx.meta.programs[program as usize].collation.as_ref(), mixed, |o| cobaltite_runtime::relation_holds(relation, o));
    match result {
        Ok(o) => ordering(o),
        Err(fault) => ctx.fault(fault),
    }
}

/// [MF] Whether the subject of a THRU can be in it with the order of NATIVE"EBCDIC" (`may_be_between` in cobaltite-runtime). `low` and `high`
/// are its two halves, each as the operands of [`cbl_compare`] with the name of the number, which one of the two at most is, and the DBCS
/// space of [`cbl_compare_mixed`], 0 without DBSPACE"MIXED". With `has_high` 0 those of `high` are not read.
#[no_mangle]
pub unsafe extern "C" fn cbl_may_be_between(
    ctx: *mut Ctx,
    program: u32,
    low_at: u32,
    low_ai: u32,
    low_ap: *const u8,
    low_al: u64,
    low_bt: u32,
    low_bi: u32,
    low_bp: *const u8,
    low_bl: u64,
    low_name: u32,
    low_space: u32,
    has_high: u32,
    high_at: u32,
    high_ai: u32,
    high_ap: *const u8,
    high_al: u64,
    high_bt: u32,
    high_bi: u32,
    high_bp: *const u8,
    high_bl: u64,
    high_name: u32,
    high_space: u32,
) -> bool {
    let ctx = &mut *ctx;
    let space = |space: u32| (space != 0).then(|| (space as u16).to_be_bytes());
    let low = Half {
        subject: ctx.source(low_at, low_ai, bytes(low_ap, low_al)),
        bound: ctx.source(low_bt, low_bi, bytes(low_bp, low_bl)),
        space: space(low_space),
    };
    let high = (has_high != 0).then(|| Half {
        subject: ctx.source(high_at, high_ai, bytes(high_ap, high_al)),
        bound: ctx.source(high_bt, high_bi, bytes(high_bp, high_bl)),
        space: space(high_space),
    });
    let (fault, is_high) = match cobaltite_runtime::may_be_between(low, high, ctx.meta.programs[program as usize].collation.as_ref()) {
        Ok(may) => return may,
        Err(why) => why,
    };
    let is_number = |s: Source<'_>| matches!(s, Source::Item(Kind::Number(_), _));
    let (half, a, b, name) = match high.filter(|_| is_high) {
        Some(high) => (high, (high_ap, high_al), (high_bp, high_bl), high_name),
        None => (low, (low_ap, low_al), (low_bp, low_bl), low_name),
    };
    match fault {
        Fault::NotNumeric if is_number(half.subject) => cbl_not_a_number(ctx, a.0, a.1, name),
        Fault::NotNumeric if is_number(half.bound) => cbl_not_a_number(ctx, b.0, b.1, name),
        fault => ctx.fault(fault),
    }
}

/// The LIKE condition of RM/COBOL. `how` has 1 for TRIMMED LEFT, 2 for TRIMMED RIGHT, 4 for
/// CASE-INSENSITIVE and 8 if the pattern is an item, whose trailing spaces are not part of it.
#[no_mangle]
pub unsafe extern "C" fn cbl_like(ctx: *mut Ctx, at: u32, ai: u32, ap: *const u8, al: u64, bt: u32, bi: u32, bp: *const u8, bl: u64, how: u32) -> bool {
    let ctx = &mut *ctx;
    let text = |s: Source<'_>| match s {
        Source::Item(_, b) | Source::Text(b) => b.to_vec(),
        _ => unreachable!("LIKE has alphanumeric items and literals"),
    };
    let (subject, pattern) = (text(ctx.source(at, ai, bytes(ap, al))), text(ctx.source(bt, bi, bytes(bp, bl))));
    let how = cobaltite_runtime::pattern::Like { left: how & 1 != 0, right: how & 2 != 0, any_case: how & 4 != 0, strip: how & 8 != 0 };
    match cobaltite_runtime::pattern::like(&subject, &pattern, how) {
        Ok(matches) => matches,
        Err(why) => ctx.fail(&why),
    }
}

/// A class condition: 0 NUMERIC, 1 ALPHABETIC, 2 ALPHABETIC-LOWER, 3 ALPHABETIC-UPPER.
#[no_mangle]
pub unsafe extern "C" fn cbl_class(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64, class: u32) -> bool {
    let ctx = &mut *ctx;
    let class = [Class::Numeric, Class::Alphabetic, Class::AlphabeticLower, Class::AlphabeticUpper][class as usize];
    if let (Kind::Number(n), Class::Numeric) = (ctx.kind(kind), class) {
        if let Err(fault) = n.refuses_unused_half(bytes(ptr, len)) {
            ctx.fail(&end_of_run::fault_text(&fault));
        }
    }
    class_test(ctx.kind(kind), bytes(ptr, len), class)
}

/// [GC] An item of a comparison in which its unused half byte has to be zero (`Number::refuses_compared`).
#[no_mangle]
pub unsafe extern "C" fn cbl_half_compared(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let Kind::Number(n) = ctx.kind(kind) else { return };
    if let Err(fault) = n.refuses_compared(bytes(ptr, len)) {
        ctx.fail(&end_of_run::fault_text(&fault));
    }
}

/// The source of a MOVE, which is copied first, as a target can overlap it.
#[no_mangle]
pub unsafe extern "C" fn cbl_move_from(ctx: *mut Ctx, tag: u32, id: u32, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    ctx.moved = bytes(ptr, len).to_vec();
    ctx.moved_from = (tag, id, name);
    ctx.moved_at = ptr as usize;
    ctx.moved_over = false;
    ctx.moved_fills = None;
    ctx.moved_rewrites = None;
}

/// After [`cbl_move_from`] of a part of an item which starts at the character `start`, of which a copy of `size` bytes is made: that has to have room for it.
#[no_mangle]
pub unsafe extern "C" fn cbl_copy_fits(ctx: *mut Ctx, name: u32, start: u32, width: u64, size: u64) {
    let ctx = &mut *ctx;
    let (width, size) = (width as usize, size as usize);
    if ctx.moved.len() > size {
        let start = integer(ctx, start).unwrap_or(1);
        let text = cobaltite_runtime::shared::copy_too_short(ctx.text(name), start, ctx.moved.len() / width, size / width);
        ctx.fail(&text)
    }
}

/// [GC] run.zoned-moves: after [`cbl_move_from`] of a MOVE statement, as the interpreter does it there: the sign of the
/// source is made valid where it was, if no target can change that place (`fixed`), and a target which shares bytes
/// with the source is refused.
#[no_mangle]
pub unsafe extern "C" fn cbl_move_rewrites(ctx: *mut Ctx, fixed: bool) {
    (*ctx).moved_rewrites = Some(fixed);
}

/// [`cbl_move_to`] for Micro Focus, which moves to an item which starts within the source as
/// `Program::byte_moves` of cobaltite-ir tells.
#[no_mangle]
pub unsafe extern "C" fn cbl_move_to_mf(ctx: *mut Ctx, kind: u32, ptr: *mut u8, len: u64, by_bytes: bool, to_name: u32) {
    let c = &mut *ctx;
    let (tag, id, name) = c.moved_from;
    let (at, size) = (c.moved_at, c.moved.len());
    if c.moved_over && tag == ITEM {
        let text = cobaltite_runtime::moved_over(c.text(name));
        c.fail(&text)
    }
    let overlap = if tag == ITEM { forward_overlap(c.kind(id), at..at + size, c.kind(kind), ptr as usize) } else { None };
    // A copy of what is still there has the same characters.
    let of_copy = c.moved_fills.take();
    let Some(distance) = of_copy.or(overlap) else { return cbl_move_to(ctx, kind, ptr, len, to_name) };
    c.undefined.defines(ptr, len);
    // What is there now: an earlier target can have changed it.
    let now = bytes(at as *const u8, size as u64).to_vec();
    c.undefined.moves_over(at, size, distance);
    c.moved_over = true;
    if let Err(text) = move_overlapping(by_bytes, &now, distance, c.kind(kind), bytes_mut(ptr, len), c.text(name)) {
        c.fail(&text)
    }
}

/// [`cbl_move_to`] for IBM: characters go from left to right to an item which starts within them, so that they fill it with
/// what is before it, see `Program::fills_forward` of cobaltite-ir.
#[no_mangle]
pub unsafe extern "C" fn cbl_move_to_ibm(ctx: *mut Ctx, kind: u32, ptr: *mut u8, len: u64, to_name: u32) {
    let c = &mut *ctx;
    let (tag, id, name) = c.moved_from;
    let (at, size) = (c.moved_at, c.moved.len());
    if let Some(distance) = c.moved_fills.take() {
        c.undefined.moves_over(at, size, distance);
        if matches!(c.kind(kind), Kind::Text) {
            c.undefined.defines(ptr, len);
            let now = c.moved.clone();
            if let Err(text) = move_overlapping(true, &now, distance, c.kind(kind), bytes_mut(ptr, len), c.text(name)) {
                c.fail(&text)
            }
            return;
        }
        // One character fills a justified item; else it gets what is sent as it was.
        if !cobaltite_runtime::shared::fills(&c.moved[..distance]) || len as usize > size {
            return cbl_move_to(ctx, kind, ptr, len, to_name);
        }
        let fill = vec![c.moved[0]; size];
        let moved = std::mem::replace(&mut c.moved, fill);
        cbl_move_to(ctx, kind, ptr, len, to_name);
        (*ctx).moved = moved;
        return;
    }
    let overlap = if tag == ITEM && matches!(c.kind(kind), Kind::Text) { forward_overlap(c.kind(id), at..at + size, c.kind(kind), ptr as usize) } else { None };
    let Some(distance) = overlap else { return cbl_move_to(ctx, kind, ptr, len, to_name) };
    c.undefined.defines(ptr, len);
    let now = bytes(at as *const u8, size as u64).to_vec();
    c.undefined.moves_over(at, size, distance);
    if let Err(text) = move_overlapping(true, &now, distance, c.kind(kind), bytes_mut(ptr, len), c.text(name)) {
        c.fail(&text)
    }
}

/// Before a statement: two of its operands must not share a byte (the point URR061), but as `allows` tells, one of the codes of
/// `cobaltite_runtime::shared::Allows`. `statement`, `a` and `b` are the texts of their names.
#[no_mangle]
pub unsafe extern "C" fn cbl_shares(ctx: *mut Ctx, allows: u32, statement: u32, a: u32, a_ptr: *const u8, a_len: u64, b: u32, b_ptr: *const u8, b_len: u64) {
    use cobaltite_runtime::shared::{fills_from_copy, is_undefined, undefined, within_copy, Allows};
    let ctx = &mut *ctx;
    let is_copy = Allows::ALL[allows as usize] == Allows::Fill;
    let range = |ptr: *const u8, len: u64| ptr as usize..ptr as usize + len as usize;
    let (from, to) = (range(a_ptr, a_len), range(b_ptr, b_len));
    // [IBM] Whether the characters before the receiver are all the same has to be known; one is. Those of a copy are what is moved.
    if (is_copy || Allows::ALL[allows as usize] == Allows::Characters) && from.start + 1 < to.start && to.start < from.end && to.len() <= from.len() {
        if let Err(text) = ctx.undefined.check_known(if is_copy { ctx.moved_at as *const u8 } else { a_ptr }, to.start - from.start, ctx.text(a)) {
            ctx.fail(&text)
        }
    }
    if Allows::ALL[allows as usize] == Allows::Copy {
        // Behind one which the characters went to one by one, `moved_over` stops for each.
        if !ctx.moved_over {
            match within_copy(Allows::Copy, &from, &to, ctx.text(a), || bytes(a_ptr, a_len) != &ctx.moved[..]) {
                Err(text) => ctx.fail(&text),
                Ok(distance) => ctx.moved_fills = distance,
            }
        }
        return;
    }
    if is_copy {
        ctx.moved_fills = fills_from_copy(Allows::Fill, &from, &to, &ctx.moved, || bytes(a_ptr, a_len) != &ctx.moved[..]);
    }
    let sent = |n: usize| if is_copy { ctx.moved[..n].to_vec() } else { bytes(a_ptr, n as u64).to_vec() };
    if is_undefined(Allows::ALL[allows as usize], &from, &to, sent) {
        if let Err(text) = undefined(ctx.text(statement), ctx.text(a), ctx.text(b), ctx.policy()) {
            ctx.fail(&text)
        }
    }
}

/// Moves the source of [`cbl_move_from`] to an item.
#[no_mangle]
pub unsafe extern "C" fn cbl_move_to(ctx: *mut Ctx, kind: u32, ptr: *mut u8, len: u64, to_name: u32) {
    let ctx = &mut *ctx;
    ctx.undefined.defines(ptr, len);
    let (tag, id, name) = ctx.moved_from;
    let rewrites = ctx.moved_rewrites.filter(|_| tag == ITEM);
    if rewrites.is_some() {
        let (at, size, to) = (ctx.moved_at, ctx.moved.len(), ptr as usize);
        if at < to + len as usize && to < at + size && zoned_overlap_refused(ctx.kind(id), ctx.kind(kind)) {
            ctx.fail(cobaltite_runtime::ZONED_OVERLAP)
        }
    }
    let target = bytes_mut(ptr, len);
    let from_name = if tag == ITEM { ctx.text(name) } else { "" };
    let to_label = ctx.text(to_name);
    let result = cobaltite_runtime::external_float::with_names(from_name, to_label, || {
        move_to(ctx.kind(kind), target, ctx.source(tag, id, &ctx.moved))
    });
    match result {
        // [GC] run.zoned-moves: cobc 3.2 makes a sign which is not valid valid in the source.
        Ok(()) if rewrites.is_some() => {
            if let Some(changed) = zoned_source_after_move(ctx.kind(id), &ctx.moved, ctx.kind(kind)) {
                if rewrites == Some(false) {
                    ctx.fail(cobaltite_runtime::ZONED_MOVED_SOURCE)
                }
                bytes_mut(ctx.moved_at as *mut u8, changed.len() as u64).copy_from_slice(&changed);
                ctx.moved = changed;
            }
        }
        Ok(()) => {}
        Err(Fault::NotNumeric) if tag == ITEM => {
            let text = statements::not_a_number(ctx.text(name), &ctx.moved);
            ctx.fail(&text)
        }
        Err(fault) => ctx.fault(fault),
    }
}

// -- DISPLAY and ACCEPT ------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cbl_display_item(ctx: *mut Ctx, program: u32, kind: u32, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    let bytes = bytes(ptr, len);
    let style = statements::style(ctx.rules(program));
    let comma_is_point = ctx.meta.programs[program as usize].comma_is_point;
    match statements::displayed_item(style, ctx.kind(kind), bytes, comma_is_point) {
        Ok(shown) => ctx.shown.extend(shown),
        Err(Fault::NotNumeric) => {
            let text = statements::not_a_number(ctx.text(name), bytes);
            ctx.fail(&text)
        }
        Err(fault) => ctx.fault(fault),
    }
}

#[no_mangle]
pub unsafe extern "C" fn cbl_display_constant(ctx: *mut Ctx, id: u32) {
    let ctx = &mut *ctx;
    let shown = match &ctx.meta.constants[id as usize] {
        Constant::Text(t) | Constant::National(t) => t.clone(),
        Constant::Figurative(cobaltite_runtime::Figurative::All(t) | cobaltite_runtime::Figurative::AllNational(t)) => t.clone(),
        Constant::Figurative(f) => figurative_bytes(f, 1),
        Constant::Number(..) => unreachable!("is displayed as it is written"),
    };
    ctx.shown.extend(shown);
}

#[no_mangle]
pub unsafe extern "C" fn cbl_display_end(ctx: *mut Ctx, program: u32, newline: bool, to_errors: bool) {
    let ctx = &mut *ctx;
    let text = std::mem::take(&mut ctx.shown);
    let mut text = statements::written(&text);
    if newline {
        text.push(b'\n');
    }
    if !to_errors && ctx.uses_screen(program) {
        return ctx.print_on_screen(program, &text);
    }
    let out = if to_errors { &mut ctx.errors } else { &mut ctx.out };
    if let Err(e) = out.write_all(&text) {
        ctx.close_after_failure();
        eprintln!("{e}");
        ctx.exit_failed(&end_of_run::io_text(&e));
    }
}

/// [MF] The end of a DISPLAY with OUTDD (HRCDRHCDIR4Z), which writes `width` characters in a record. The first one opens the file, to write
/// behind what is there.
#[no_mangle]
pub unsafe extern "C" fn cbl_display_file(ctx: *mut Ctx, program: u32, file: u32, areas: *const Areas, newline: bool, width: u64) {
    if !(&*ctx).files[file as usize].opened.is_open() {
        cbl_open(ctx, file, areas, 3, false, 0);
    }
    let (ctx, areas) = (&mut *ctx, &*areas);
    let text = std::mem::take(&mut ctx.shown);
    let shape = &ctx.meta.files[file as usize].shape;
    for record in ctx.files[file as usize].displayed.records(program as usize, &text, newline, width as usize, shape.largest, shape.rules.cuts_longer) {
        ctx.pass_displayed(file);
        let wrote = ctx.files[file as usize].opened.write(Some(&record), false, None, None, &[], None);
        refuse_change(ctx, file, "DISPLAY");
        ctx.done("writing", file, areas, wrote.status, false);
    }
}

/// STOP with a literal, which [`cbl_display_item`] and the like gave: shows it and waits for a
/// line, also an empty one, or the end of the input, as the interpreter does for an operator.
#[no_mangle]
pub unsafe extern "C" fn cbl_pause(ctx: *mut Ctx, program: u32) {
    let ctx = &mut *ctx;
    let text = std::mem::take(&mut ctx.shown);
    let mut text = statements::written(&text);
    text.push(b'\n');
    if ctx.uses_screen(program) && ctx.has_screens_of_gnucobol(program) {
        ctx.fail("not supported: STOP with a literal while the screen is used, as it was not measured");
    }
    if ctx.uses_screen(program) {
        ctx.print_on_screen(program, &text);
        if ctx.types_on_screen(program) && ctx.has_operator() {
            ctx.line_on_screen(program);
        }
        return;
    }
    let has_operator = ctx.has_operator();
    let waited = ctx.out.write_all(&text).and_then(|()| ctx.out.flush()).and_then(|()| if has_operator { ctx.input.read_until(b'\n', &mut Vec::new()).map(|_| ()) } else { Ok(()) });
    if let Err(e) = waited {
        ctx.close_after_failure();
        eprintln!("{e}");
        ctx.exit_failed(&end_of_run::io_text(&e));
    }
}

/// ACCEPT from the standard input: a line, or with a `record` length for IBM, records of so many
/// characters until the item is filled.
#[no_mangle]
pub unsafe extern "C" fn cbl_accept(ctx: *mut Ctx, program: u32, kind: u32, ptr: *mut u8, len: u64, name: u32, record: u64) {
    let ctx = &mut *ctx;
    if ctx.uses_screen(program) && ctx.has_screens_of_gnucobol(program) {
        return ctx.accept_plain(program, kind, ptr, len, name);
    }
    if cobaltite_runtime::configuration::FirstInput::is_on() {
        let who = cobaltite_runtime::configuration::Taker::Accept { program: program as usize };
        match ctx.first_input.takes_command_line(true, who, false) {
            Ok(false) => {}
            Ok(true) if !matches!(ctx.kind(kind), Kind::Text | Kind::RightText) => {
                let text = cobaltite_runtime::configuration::not_alphanumeric(ctx.text(name));
                ctx.fail(&text)
            }
            Ok(true) => {
                ctx.check_arguments();
                let line = ctx.changed.line(&ctx.arguments);
                return ctx.put_outside(kind, ptr, len, name, &line);
            }
            Err(text) => ctx.fail(&text),
        }
    }
    // What was displayed before can be a question.
    if let Err(e) = ctx.out.flush() {
        ctx.fail(&end_of_run::io_text(&e));
    }
    let converts = ctx.rules(program).accepts_numbers;
    let line = match ctx.described_line() {
        Some(line) => line,
        None if ctx.types_on_screen(program) => ctx.line_on_screen(program),
        None => {
            let mut line = Vec::new();
            match ctx.input.read_until(b'\n', &mut line) {
                Ok(0) if !converts => ctx.fail("there is nothing more to ACCEPT"),
                Ok(_) => {}
                Err(e) => ctx.fail(&end_of_run::io_text(&e)),
            }
            if record > 0 {
                if let Err(e) = statements::more_records(&mut *ctx.input, &mut line, len as usize, record as usize) {
                    ctx.fail(&end_of_run::io_text(&e));
                }
            }
            line
        }
    };
    let kind = ctx.kind(kind).clone();
    ctx.undefined.defines(ptr, len);
    match statements::accept_line(&kind, bytes_mut(ptr, len), &line, converts, ctx.text(name)) {
        Ok(()) => {}
        Err(NotAccepted::Fault(fault)) => ctx.fault(fault),
        Err(NotAccepted::Text(text)) => ctx.fail(&text),
    }
}

// -- files ---------------------------------------------------------------------

/// An item which an operation with a file sets or reads, or none if `ptr` is null and it can
/// be reached.
#[repr(C)]
pub struct Item {
    pub ptr: *mut u8,
    pub len: u64,
    /// The index of its description in [`Meta::kinds`].
    pub kind: u32,
    /// Its name, in [`Meta::texts`].
    pub name: u32,
    pub reach: Reach,
}

impl Item {
    /// Whether the file has it.
    fn is_there(&self) -> bool {
        !self.ptr.is_null() || self.reach.wrong != 0
    }
}

/// Whether an item in a parameter can be used: the program was called with it, and it is all
/// in what the program was called with. The run ends when it is used otherwise, as in the
/// interpreter, which finds where it is only then. Or else the item is found only when it is
/// used, with [`Areas::locate`]: one which is subscripted, reference-modified, moved by OCCURS
/// DEPENDING ON or not at a fixed place.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reach {
    /// 1 if the program was called without the parameter, 2 if the item is not all in it,
    /// [`LOCATED`] if it is found when it is used, or else 0. The pointer to the item is null
    /// then.
    pub wrong: u32,
    /// The name for the message: that of the parameter for 1, and of the item for 2. For
    /// [`LOCATED`] which item of the file it is: [`ASSIGNED`] and so on.
    pub name: u32,
    /// The end of the item in the parameter, and the length of the parameter.
    pub last: u64,
    pub all: u64,
}

/// [`Reach::wrong`] of an item which is found when it is used.
pub const LOCATED: u32 = 3;

/// The items of a file which [`Areas::locate`] finds.
pub const ASSIGNED: u32 = 0;
pub const STATUS: u32 = 1;
pub const RECORD: u32 = 2;
pub const NUMBER: u32 = 3;
pub const LENGTH: u32 = 4;
pub const LENGTH_READ: u32 = 5;
pub const COUNTER: u32 = 6;
pub const RECORD_WORD: u32 = 7;

/// A function of the program which finds where an item of a file is, as the interpreter does
/// when it uses it: it gets [`Areas::env`] and which item it is, and puts where it is and its
/// length at the last two pointers. The run ends there if the item cannot be used.
pub type Locate = unsafe extern "C" fn(*mut Ctx, *const u8, u32, *mut *mut u8, *mut u64);

/// The FILE STATUS of a file, and its record area: the program gives them with each operation.
#[repr(C)]
pub struct Areas {
    /// Where the name of the file is: the bytes of the literal or item after ASSIGN.
    pub assigned: *const u8,
    pub assigned_length: u64,
    pub assigned_reach: Reach,
    /// The FILE STATUS, or null.
    pub status: *mut u8,
    pub status_reach: Reach,
    /// The area of the records, with the longest.
    pub record: *mut u8,
    pub record_reach: Reach,
    /// The RELATIVE KEY.
    pub number: Item,
    /// The item of RECORD VARYING DEPENDING ON, and the one which is only set by READ.
    pub length: Item,
    pub length_read: Item,
    /// [MF] The length before the record area of RDW.
    pub record_word: Item,
    /// LINAGE-COUNTER.
    pub counter: Item,
    /// The modes of the declaratives of the description of the file, in [`Meta::declaratives`].
    pub declaratives: u32,
    /// What finds the items which are [`LOCATED`], and what it gets for that; null if there are
    /// none.
    pub locate: Option<Locate>,
    pub env: *const u8,
}

/// How a mode is told in [`Meta::declaratives`]: one of the modes of OPEN, or this for any.
pub const ANY_MODE: u8 = 4;

impl Ctx {
    /// Where an item of a file is, and its length: as the program gave it, or as
    /// [`Areas::locate`] finds it now. The run ends if it cannot be used.
    fn reached(&mut self, areas: Option<&Areas>, ptr: *mut u8, len: u64, reach: &Reach) -> (*mut u8, u64) {
        if reach.wrong == LOCATED {
            let areas = areas.expect("only the items of files are found when they are used");
            let locate = areas.locate.expect("the program gives it with such items");
            let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
            // SAFETY: the function of the program for this file, with what it gets.
            unsafe { locate(self, areas.env, reach.name, &mut ptr, &mut len) };
            return (ptr, len);
        }
        self.reach(reach);
        (ptr, len)
    }

    /// Where the record area of a file is.
    fn record(&mut self, areas: &Areas) -> *mut u8 {
        self.reached(Some(areas), areas.record, 0, &areas.record_reach).0
    }

    /// Where the file is, a path or a device of Micro Focus, or the status of OPEN if it cannot be found out, as
    /// `located` of the interpreter: `cobaltite_runtime::files::assigned_os_path`, with the bytes of the program on
    /// UNIX.
    fn located(&mut self, file: u32, areas: &Areas, creating: bool) -> Result<Result<PathBuf, files::Device>, files::Status> {
        let (bytes, name) = self.assigned_name(file, areas);
        let of_file = &self.meta.files[file as usize];
        let (mapping, whose) = (of_file.mapping, format!("the file {}", of_file.name));
        self.located_name(&bytes, name, mapping, &whose, creating)
    }

    /// The same for the bytes of a name, whose characters are `name`; `whose` is what it is the name of.
    pub(crate) fn located_name(&mut self, bytes: &[u8], name: String, mapping: files::Mapping, whose: &str, creating: bool) -> Result<Result<PathBuf, files::Device>, files::Status> {
        if let Some(path) = self.described_file(&name) {
            return Ok(Ok(path));
        }
        // The value of a variable which the program has set is in the encoding of the source too, as
        // in the interpreter.
        let refused = std::cell::RefCell::new(None);
        let value = |n: &[u8]| {
            let decode = |bytes: &[u8]| {
                let n = self.shown_os_name(n);
                self.name_in_source(bytes, &format!("the value of the environment variable {n}, which gives {whose}"))
            };
            self.changed.os_value(n, decode).unwrap_or_else(|why| {
                refused.borrow_mut().get_or_insert(why);
                None
            })
        };
        // On UNIX the names are the bytes of the program, whose characters the decoder of the encoding tells; on
        // Windows UTF-8.
        let system = if cfg!(unix) { self.meta.source_encoding.as_deref() } else { None };
        let starts = |b: &[u8]| cobaltite_core::util::character_starts_with(b, system);
        let bytes_of = |c: char| cobaltite_core::util::encode_with(&c.to_string(), system).ok();
        let shown = |b: &[u8]| self.shown_os_name(b);
        let policy = &self.meta.programs[self.running()].unspecified;
        let names = files::SystemNames { starts: &starts, bytes_of: &bytes_of, shown: &shown, policy, whose };
        let located = files::assigned_os_path(&cobaltite_runtime::outside::os_name(bytes, &name), mapping, &value, &names, creating);
        if let Some(why) = refused.into_inner() {
            self.fail(&why);
        }
        match located {
            Ok(path) => Ok(Ok(path)),
            Err(files::Unlocated::Device(device)) => Ok(Err(device)),
            Err(files::Unlocated::Status(status)) => Err(status),
            Err(files::Unlocated::Refused(why)) => self.fail(&why),
        }
    }

    /// OPEN on a device of Micro Focus; the run ends if it cannot be.
    fn open_device(&mut self, file: u32, mut device: files::Device, mode: OpenMode) -> Status {
        let name = self.meta.files[file as usize].name.clone();
        if let files::Device::Pipe(pipe) = &mut device {
            pipe.variables = self.changed.variables();
            self.flush_displayed();
        }
        let policy = &self.meta.programs[self.running()].unspecified;
        match self.files[file as usize].open_device(&name, device, mode, policy) {
            Ok(status) => status,
            Err(why) => self.fail(&why),
        }
    }

    /// What a file wrote to a device, to where DISPLAY writes, or DISPLAY UPON SYSERR for the standard error.
    fn pass_output(&mut self, file: u32) {
        if let Some((device, bytes)) = self.files[file as usize].opened.take_output() {
            let to = if device == files::Device::Error { &mut self.errors } else { &mut self.out };
            if let Err(e) = to.write_all(&bytes) {
                self.fail(&end_of_run::io_text(&e));
            }
        }
        // What no page tells about a pipe of Micro Focus, where it happened (UFI020 to UFI022), and a READ which waited too long.
        if let Some(why) = self.files[file as usize].opened.take_refusal() {
            self.fail(&why);
        }
    }

    /// Before an operation on a file whose process has the standard streams of the run: what was displayed before goes
    /// there first.
    fn pass_displayed(&mut self, file: u32) {
        if self.files[file as usize].opened.is_on_pipe() {
            self.flush_displayed();
        }
    }

    fn flush_displayed(&mut self) {
        if let Err(e) = self.out.flush().and(self.errors.flush()) {
            self.fail(&end_of_run::io_text(&e));
        }
    }

    /// Before READ of a file on the standard input: its next record from what ACCEPT reads, or the command line for
    /// `command_line_accept` (HRRTRHRTCF0R).
    fn feed(&mut self, file: u32) {
        let line = match cobaltite_runtime::configuration::FirstInput::is_on() {
            true => {
                self.check_arguments();
                Some(self.changed.line(&self.arguments))
            }
            false => None,
        };
        if let Err(e) = self.files[file as usize].opened.feed_first(&mut *self.input, &mut self.first_input, file as usize, line.as_deref()) {
            self.fail(&e);
        }
    }

    /// Where the file is, for messages: the name it is assigned to if that cannot be found out. A path of the system
    /// is shown in the characters of the encoding of the source, as in the interpreter.
    fn path(&mut self, file: u32, areas: &Areas) -> PathBuf {
        // The file of a path list which OPEN OUTPUT made (`files::Search`).
        let creating = self.files[file as usize].mode == Some(OpenMode::Output);
        match self.located(file, areas, creating) {
            Ok(Ok(path)) => self.shown_path(path),
            _ => self.assigned_name(file, areas).1.into(),
        }
    }

    #[cfg(unix)]
    fn shown_path(&self, path: PathBuf) -> PathBuf {
        use std::os::unix::ffi::OsStrExt;
        self.shown_os_name(path.as_os_str().as_bytes()).into()
    }

    #[cfg(not(unix))]
    fn shown_path(&self, path: PathBuf) -> PathBuf {
        path
    }

    /// The bytes of the name a file is assigned to, without the spaces and NULs at the end, and its characters in
    /// the encoding of the source: bytes which are no character of it end the run, never U+FFFD, with which another
    /// file would be opened.
    fn assigned_name(&mut self, file: u32, areas: &Areas) -> (Vec<u8>, String) {
        let (ptr, len) = self.reached(Some(areas), areas.assigned as *mut u8, areas.assigned_length, &areas.assigned_reach);
        // SAFETY: the program gives the area of the name with its length.
        let name = unsafe { bytes(ptr, len) };
        // The name is in the characters of the run unit (8.11.1 of prnals).
        let name = cobaltite_runtime::charset::to_ascii_bytes(name);
        let if_blank = self.meta.files[file as usize].if_blank.as_deref().map(|b| cobaltite_runtime::charset::to_ascii_bytes(b).to_vec());
        let name = cobaltite_runtime::outside::named_or(&name, if_blank.as_deref());
        let cut = if self.meta.files[file as usize].mapping == files::Mapping::AsWritten {
            files::name_as_written(name)
        } else {
            cobaltite_runtime::outside::trimmed_name(name)
        };
        let name = cut.to_vec();
        let characters = self.decoded_name(&name, |c| format!("the name to which the file {} is assigned", c.meta.files[file as usize].name));
        (name, characters)
    }

    /// As `done` of the interpreter.
    fn done(&mut self, what: &str, file: u32, areas: &Areas, status: Status, handled: bool) {
        self.pass_output(file);
        let modes = self.meta.declaratives[areas.declaratives as usize].iter().map(|&(m, outer)| (mode_of(m), outer as usize));
        let (mode, opening) = self.files[file as usize].modes();
        let second = opening.filter(|_| self.rules_of(file).lines_of_micro_focus);
        let done = match connection::done(status, handled, modes, mode, second) {
            Ok(done) => done,
            Err(case) => {
                let text = files::not_known_text(what, &self.meta.files[file as usize].name, case);
                self.fail(&text)
            }
        };
        if let Some(second) = done.second {
            let f = &self.meta.files[file as usize];
            let policy = &self.meta.programs[f.program as usize].unspecified;
            if let Err(why) = connection::second_open(&f.name, mode, second, policy) {
                self.fail(&why);
            }
        }
        self.outcome = match done.ending {
            Ending::Succeeded => Outcome::Succeeded,
            Ending::Failed => Outcome::Failed,
            Ending::Error => Outcome::Error,
        };
        self.declared = done.declared;
        self.is_area_kept = files::leaves_record_area(status);
        let (at, _) = self.reached(Some(areas), areas.status, 2, &areas.status_reach);
        if !at.is_null() {
            // [MF] FILETYPE"21": the statuses of RM/COBOL (BKCGCGRMSCS003).
            let f = &self.meta.files[file as usize];
            let told = if f.rm_statuses { cobaltite_runtime::rm_statuses::told(what, &f.name, f.shape.keyed.is_some(), status) } else { Ok(status) };
            let told = match told {
                Ok(told) => told,
                Err(text) => self.fail(&text),
            };
            self.undefined.defines(at, 2);
            // SAFETY: a FILE STATUS has two bytes.
            unsafe { bytes_mut(at, 2) }.copy_from_slice(&files::status_bytes(told));
        }
        let stops = at.is_null() || connection::stops_despite_status(status, self.meta.files[file as usize].rm_file_errors);
        if stops && done.is_open && self.declared.is_none() {
            let path = self.path(file, areas);
            let f = &self.meta.files[file as usize];
            let text = files::failed_text(what, &f.name, &path, status, f.rm_statuses);
            self.fail(&text);
        }
    }

    /// If only another program writes an EXTERNAL file with ADVANCING, this one can do less with
    /// it than it looks like.
    fn check_print(&mut self, file: u32, what: &str, is_possible: bool) {
        let f = &self.meta.files[file as usize];
        if f.shape.organization == Organization::Print && !is_possible {
            let text = files::print_only_text(what, &f.name);
            self.fail(&text);
        }
    }

    /// Ends the run if an item in a parameter cannot be used.
    fn reach(&mut self, r: &Reach) {
        match r.wrong {
            1 => self.fail(&statements::missing_parameter(self.text(r.name))),
            2 => self.fail(&statements::beyond_parameter(self.text(r.name), r.last as usize, r.all as usize)),
            _ => {}
        }
    }

    /// The value of an item which counts, as `integer` of the interpreter.
    fn integer_of(&mut self, areas: Option<&Areas>, item: &Item) -> i128 {
        let (ptr, len) = self.reached(areas, item.ptr, item.len, &item.reach);
        // SAFETY: the program gives the item with its length.
        let bytes = unsafe { bytes(ptr, len) };
        match statements::integer_of(self.kind(item.kind), bytes, self.text(item.name)) {
            Ok(n) => n,
            Err(text) => self.fail(&text),
        }
    }

    /// As `set_integer` of the interpreter.
    fn set_integer(&mut self, areas: &Areas, item: &Item, value: i128) {
        let (ptr, len) = self.reached(Some(areas), item.ptr, item.len, &item.reach);
        self.undefined.defines(ptr, len);
        // SAFETY: as above.
        let bytes = unsafe { bytes_mut(ptr, len) };
        let kind = self.kind(item.kind).clone();
        if let Err(text) = statements::put_integer(&kind, bytes, value, self.text(item.name)) {
            self.fail(&text);
        }
    }

    /// The number in the RELATIVE KEY, if the file has one.
    fn record_number(&mut self, areas: &Areas) -> Option<u64> {
        areas.number.is_there().then(|| connection::record_number(self.integer_of(Some(areas), &areas.number)))
    }

    /// [MF] After READ NEXT or PREVIOUS found the record `number` of a relative file locked, as `check_number_of_locked` of the interpreter: UFI037.
    /// `follows`: the uses of the RELATIVE KEY are followed, so that it is marked.
    fn check_number_of_locked(&mut self, file: u32, areas: &Areas, number: Option<u64>, follows: bool) {
        if !areas.number.is_there() {
            return;
        }
        let (ptr, len) = self.reached(Some(areas), areas.number.ptr, areas.number.len, &areas.number.reach);
        // SAFETY: the program gives the item with its length.
        let item = unsafe { bytes(ptr, len) };
        // What the item has need not be a number.
        let has = statements::integer_of(self.kind(areas.number.kind), item, self.text(areas.number.name)).ok().map(connection::record_number);
        if has == number {
            return;
        }
        let f = &self.meta.files[file as usize];
        if follows {
            return self.undefined.locked(ptr, len, &f.name);
        }
        if let Err(why) = record_locks::check_number_of_locked(&f.name, self.policy()) {
            self.fail(&why);
        }
    }

    /// Sets the RELATIVE KEY, as `set_number` of the interpreter.
    fn set_number(&mut self, areas: &Areas, number: Option<u64>) {
        let (Some(n), true) = (number, areas.number.is_there()) else { return };
        let (ptr, len) = self.reached(Some(areas), areas.number.ptr, areas.number.len, &areas.number.reach);
        self.undefined.defines(ptr, len);
        // SAFETY: the program gives the item with its length.
        let target = unsafe { bytes_mut(ptr, len) };
        let kind = self.kind(areas.number.kind).clone();
        match statements::put_number(&kind, target, Decimal::new(n as i128, 0), false, false) {
            Ok(true) => {}
            Ok(false) => self.outcome = Outcome::Failed,
            Err(fault) => self.fault(fault),
        }
    }

    /// Sets LINAGE-COUNTER after OPEN and WRITE.
    fn set_line(&mut self, file: u32, areas: &Areas, status: Status, line: usize) {
        let f = &self.meta.files[file as usize];
        if status == files::WRONG_PAGE && !f.shape.rules.has_gnucobol_statuses {
            let text = connection::wrong_page_text(&f.name);
            self.fail(&text);
        }
        self.set_integer(areas, &areas.counter, line as i128);
    }

    /// The record area of a keyed file and its RELATIVE KEY, for a record which is written.
    fn keyed_operands(&mut self, file: u32, areas: &Areas, is_written: bool) -> (Vec<u8>, Option<u64>) {
        let f = &self.meta.files[file as usize];
        if f.shape.keyed.is_none() || !is_written {
            return (Vec::new(), None);
        }
        let largest = f.shape.largest as u64;
        // SAFETY: the area of the records has the longest.
        let area = unsafe { bytes(self.record(areas), largest) }.to_vec();
        (area, self.number_for_update(file, areas))
    }

    /// The RELATIVE KEY for WRITE, REWRITE and DELETE, which only use it if the access is not sequential. Otherwise it is
    /// not read, as it may have anything in it then.
    fn number_for_update(&mut self, file: u32, areas: &Areas) -> Option<u64> {
        let keyed = self.meta.files[file as usize].shape.keyed.as_ref();
        match keyed.is_some_and(|k| k.access == cobaltite_runtime::keyed::Access::Sequential) {
            true => None,
            false => self.record_number(areas),
        }
    }

    /// What WRITE and REWRITE write of the record at `from`.
    /// `whole`: see [`connection::record_bytes`].
    fn record_bytes(&mut self, file: u32, areas: &Areas, from: *const u8, length: u64, rewrites: bool, whole: bool) -> Option<Vec<u8>> {
        let given = areas.length.is_there().then(|| usize::try_from(self.integer_of(Some(areas), &areas.length)).ok());
        let at = self.record(areas);
        let f = &self.meta.files[file as usize];
        // SAFETY: the program gives the record and the area with their lengths.
        let (record, area) = unsafe { (bytes(from, length), bytes(at, f.shape.largest as u64)) };
        let written = connection::record_bytes(record, area, &f.shape, given, f.cuts_lengths, rewrites, whole);
        self.check_written(from, length, written.as_ref().map(Vec::len));
        written
    }
}

fn mode_of(m: u8) -> Option<OpenMode> {
    [OpenMode::Input, OpenMode::Output, OpenMode::Both, OpenMode::Extend].get(m as usize).copied()
}

pub const INPUT: u32 = 0;
pub const OUTPUT: u32 = 1;
pub const BOTH: u32 = 2;
pub const EXTEND: u32 = 3;
/// [MF] INPUT with REVERSED.
pub const INPUT_REVERSED: u32 = 4;

/// OPEN. If it gives `true` the file has LINAGE, and the program calls [`cbl_page`] and then
/// [`cbl_open_page`], which end it.
#[no_mangle]
pub unsafe extern "C" fn cbl_open(ctx: *mut Ctx, file: u32, areas: *const Areas, mode: u32, no_rewind: bool, locking: u32) -> bool {
    use cobaltite_runtime::one_path::Locking;
    let (ctx, areas) = (&mut *ctx, &*areas);
    let locking = [
        None,
        Some(Locking::Exclusive),
        Some(Locking::Records { is_manual: false }),
        Some(Locking::NoOther),
        Some(Locking::ReadOnly),
        Some(Locking::AllOther),
        Some(Locking::Records { is_manual: true }),
    ][locking as usize];
    let is_reversed = mode == INPUT_REVERSED;
    let mode = [OpenMode::Input, OpenMode::Output, OpenMode::Both, OpenMode::Extend, OpenMode::Input][mode as usize];
    ctx.files[file as usize].reversed(is_reversed);
    ctx.files[file as usize].starts_opening(mode);
    let path = ctx.located(file, areas, mode == OpenMode::Output);
    let assigned = if path.as_ref().is_ok_and(Result::is_ok) { ctx.assigned_name(file, areas).0 } else { Vec::new() };
    ctx.check_print(file, "reading", matches!(mode, OpenMode::Output | OpenMode::Extend));
    let status = match path {
        Ok(Ok(path)) => match ctx.files[file as usize].open(&ctx.meta.files[file as usize].name, &assigned, &path, mode, locking) {
            Ok(status) => status,
            Err(why) => ctx.fail(&why),
        },
        Ok(Err(device)) => ctx.open_device(file, device, mode),
        Err(status) => status,
    };
    // [MF] NOKEYCHECK, as `cobaltite run` (HRCDRHCDIR3Z).
    if status == *b"39" {
        if let Some(why) = ctx.files[file as usize].opened.refused_open(&ctx.meta.files[file as usize].name) {
            ctx.fail(&why);
        }
    }
    if status[0] == b'0' && ctx.meta.files[file as usize].has_linage {
        ctx.opening = Some((status, no_rewind));
        return true;
    }
    opened(ctx, file, areas, status, no_rewind);
    false
}

/// The end of an OPEN of a file with LINAGE, see [`cbl_open`].
#[no_mangle]
pub unsafe extern "C" fn cbl_open_page(ctx: *mut Ctx, file: u32, areas: *const Areas) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let (mut status, no_rewind) = ctx.opening.take().expect("OPEN was started");
    let page = ctx.page.take().expect("the program gave it");
    let (started, line) = ctx.files[file as usize].opened.start_page(page);
    if started != files::OK {
        status = started;
    }
    ctx.set_line(file, areas, status, line);
    opened(ctx, file, areas, status, no_rewind);
}

fn opened(ctx: &mut Ctx, file: u32, areas: &Areas, mut status: Status, no_rewind: bool) {
    if no_rewind && status == files::OK {
        status = files::NO_TAPE;
    }
    ctx.done("opening", file, areas, status, false);
    let has_modes = ctx.meta.files[file as usize].closed_files_have_modes;
    ctx.files[file as usize].forget_mode(has_modes);
    // [MF] HOSTFD (HRCDRHCDIR8S): with a successful OPEN, nothing has filled the record area since it was opened.
    if status[0] == b'0' && ctx.meta.files[file as usize].area_while_open {
        let size = ctx.meta.files[file as usize].shape.largest;
        let name = ctx.meta.files[file as usize].name.clone();
        let at = ctx.record(areas) as usize;
        ctx.undefined.opened(file, at..at + size, &name);
    }
}

/// Whether the WRITE which [`cbl_write_begin`] started goes to the next page of a file with LINAGE: the program then works out
/// what LINAGE has, and calls [`cbl_page`].
#[no_mangle]
pub unsafe extern "C" fn cbl_turns_page(ctx: *mut Ctx, file: u32) -> bool {
    let ctx = &*ctx;
    ctx.files[file as usize].opened.turns_page(ctx.advance)
}

/// What LINAGE has now, for the OPEN or WRITE which follows: numbers, and 0 for a footing which
/// it does not have.
#[no_mangle]
pub unsafe extern "C" fn cbl_page(ctx: *mut Ctx, lines: u32, footing: u32, top: u32, bottom: u32) {
    let ctx = &mut *ctx;
    let footing = (footing != 0).then(|| integer(ctx, footing));
    ctx.page = Some(connection::page(integer(ctx, lines), footing, integer(ctx, top), integer(ctx, bottom)));
}

pub const SIMPLE: u32 = 0;
pub const LOCK: u32 = 1;
pub const NO_REWIND: u32 = 2;
pub const REEL: u32 = 3;

#[no_mangle]
pub unsafe extern "C" fn cbl_close(ctx: *mut Ctx, file: u32, areas: *const Areas, how: u32) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let how = [Closing::Simple, Closing::Lock, Closing::NoRewind, Closing::Reel][how as usize];
    let forgives_locked = ctx.meta.files[file as usize].shape.rules.has_gnucobol_statuses;
    ctx.pass_displayed(file);
    let (status, how) = ctx.files[file as usize].close(how, forgives_locked);
    ctx.done("closing", file, areas, status, false);
    let has_modes = ctx.meta.files[file as usize].closed_files_have_modes;
    ctx.files[file as usize].closed(how, has_modes);
    // [MF] HOSTFD (HRCDRHCDIR8S): after CLOSE the record area is no longer there, and its marks are gone.
    if ctx.meta.files[file as usize].area_while_open && !ctx.files[file as usize].opened.is_open() {
        ctx.undefined.closed_file(file);
    }
}

pub const NEXT: u32 = 0;
pub const PREVIOUS: u32 = 1;
pub const BY_KEY: u32 = 2;

/// READ: the next record, the one before, or by the key `key`. `lock` is its phrase for locks, in the order of [`ReadLock`],
/// and `retries` whether RETRYLOCK has it repeated.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_read(ctx: *mut Ctx, file: u32, areas: *const Areas, by: u32, key: u32, handled: bool, lock: u32, retries: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let by = match by {
        NEXT => Reading::Next,
        PREVIOUS => Reading::Previous,
        _ => Reading::Key(key as usize),
    };
    let phrase = [ReadLock::None, ReadLock::NoLock, ReadLock::Lock, ReadLock::Wait, ReadLock::Ignore][lock as usize];
    let lock = ReadLocking { phrase, retries };
    // As the interpreter: the record area first.
    let size = ctx.meta.files[file as usize].shape.largest;
    let at = ctx.record(areas);
    let number = match by {
        Reading::Key(_) => ctx.record_number(areas),
        Reading::Next | Reading::Previous => None,
    };
    let area = bytes_mut(at, size as u64);
    let mut record = area.to_vec();
    ctx.feed(file);
    let (status, length, number) = ctx.files[file as usize].opened.read_locking(&mut record, by, number, lock);
    refuse_change(ctx, file, "READ");
    ctx.undefined.read = None;
    let follows = ctx.undefined.follows_number();
    // Otherwise the record stays as it is. One which another file has locked is there too (BKFHFHSHAFS010), but as the READ failed, not the
    // items which only a successful one sets.
    let is_locked = status == files::RECORD_LOCKED;
    if is_locked && !matches!(by, Reading::Key(_)) {
        ctx.check_number_of_locked(file, areas, number, follows);
    }
    if status[0] == b'0' || is_locked {
        ctx.undefined.defines(at, size as u64);
        ctx.undefined.has_read(at, size, length, file);
        area.copy_from_slice(&record);
    }
    if status[0] == b'0' {
        if areas.length.is_there() {
            ctx.set_integer(areas, &areas.length, length as i128);
        }
        if areas.record_word.is_there() {
            // As `RECORD_WORD` of cobaltite-ir.
            ctx.set_integer(areas, &areas.record_word, length as i128 + 4);
        }
        if areas.length_read.is_there() {
            ctx.set_integer(areas, &areas.length_read, length.min(size) as i128);
        }
        if !matches!(by, Reading::Key(_)) {
            ctx.set_number(areas, number);
        }
    }
    // With GnuCOBOL this is the end of a file which is not there. INVALID KEY is not for that.
    let is_end = connection::is_end_of_missing(status, by);
    ctx.done("reading", file, areas, status, handled && !is_end);
    if is_end {
        ctx.outcome = Outcome::Error;
    }
}

/// [MF] ACCEPT with INDD (HRCDRHCDIR3O). The first one opens the file.
#[no_mangle]
pub unsafe extern "C" fn cbl_accept_file(ctx: *mut Ctx, program: u32, file: u32, areas: *const Areas, ptr: *mut u8, len: u64, name: u32) {
    if !(&*ctx).files[file as usize].opened.is_open() {
        cbl_open(ctx, file, areas, 0, false, 0);
    }
    let (ctx, areas) = (&mut *ctx, &*areas);
    let size = ctx.meta.files[file as usize].shape.largest;
    let given = statements::accept_from_file(bytes_mut(ptr, len), size, |record| {
        ctx.pass_displayed(file);
        ctx.feed(file);
        let (status, ..) = ctx.files[file as usize].opened.read(record, Reading::Next, None);
        refuse_change(ctx, file, "ACCEPT");
        if status[0] == b'1' || status == *b"46" {
            ctx.pass_output(file);
            return Ok::<_, std::convert::Infallible>(false);
        }
        ctx.done("reading", file, areas, status, false);
        Ok(true)
    });
    let Ok(given) = given;
    ctx.undefined.defines(ptr, given as u64);
    if (given as u64) < len {
        let ended = statements::accept_at_end(ctx.text(name), &ctx.meta.files[file as usize].name, &ctx.meta.programs[program as usize].unspecified);
        if let Err(text) = ended {
            ctx.fail(&text);
        }
    }
}

pub const NO_ADVANCING: u32 = 0;
pub const LINES: u32 = 1;
pub const PAGE: u32 = 2;

/// `PlainWrite` of cobaltite-ir for [`cbl_write_begin`].
pub const PLAIN_WRITTEN: u32 = 0;
pub const PLAIN_POINT: u32 = 1;
pub const PLAIN_REFUSED: u32 = 2;

/// The start of WRITE: its ADVANCING, with `lines` a decimal for ADVANCING lines. The program
/// then works out the LINAGE of the file, if it has one and [`cbl_turns_page`] tells so, and calls [`cbl_write`]. `plain`: what it does without
/// ADVANCING to an EXTERNAL file which another program writes with it, one of [`PLAIN_WRITTEN`] and those after it, as
/// `program` describes the file.
#[no_mangle]
pub unsafe extern "C" fn cbl_write_begin(ctx: *mut Ctx, file: u32, advance: u32, lines: u32, before: bool, plain: u32, program: u32) {
    let ctx = &mut *ctx;
    let advance = match advance {
        NO_ADVANCING => None,
        PAGE => Some(Advance::Page),
        _ => match integer(ctx, lines).and_then(|n| usize::try_from(n).ok()) {
            Some(lines) => Some(Advance::Lines(lines)),
            None => ctx.fail("the number of lines to advance is not valid"),
        },
    };
    // [MF] Then a page tells what is written (HRLHLHPDFC0E), and UFI052 is not asked.
    let plain = if advance.is_none() && ctx.files[file as usize].writes_area_alone() { PLAIN_WRITTEN } else { plain };
    // For IBM the first byte could then be one which tells how to advance.
    let refused = match plain {
        PLAIN_POINT if ctx.meta.files[file as usize].shape.organization == Organization::Print => {
            let policy = &ctx.meta.programs[program as usize].unspecified;
            cobaltite_rules::unspecified::registry().decide("UFI052", policy).noted().err()
        }
        _ => None,
    };
    if let Some(r) = refused {
        let text = r.with(&files::print_only_text("writing without ADVANCING to", &ctx.meta.files[file as usize].name));
        ctx.fail(&text);
    }
    ctx.check_print(file, "writing without ADVANCING to", plain != PLAIN_REFUSED);
    ctx.advance = advance.map(|a| (a, before));
}

/// WRITE of the record at `from`, after [`cbl_write_begin`].
#[no_mangle]
pub unsafe extern "C" fn cbl_write(ctx: *mut Ctx, file: u32, areas: *const Areas, from: *const u8, length: u64, handled: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let (advance, next) = (ctx.advance.take(), ctx.page.take());
    let page = ctx.meta.files[file as usize].has_linage.then_some(next);
    let whole = advance.is_none() && ctx.files[file as usize].writes_area_alone();
    let bytes = ctx.record_bytes(file, areas, from, length, false, whole);
    let (area, number) = ctx.keyed_operands(file, areas, bytes.is_some());
    let has_control_byte = ctx.meta.files[file as usize].has_control_byte;
    ctx.pass_displayed(file);
    refuse_state(ctx, file, "WRITE", bytes.as_deref());
    let wrote = ctx.files[file as usize].opened.write(bytes.as_deref(), has_control_byte, advance, page, &area, number);
    refuse_change(ctx, file, "WRITE");
    if let Some(line) = wrote.line {
        ctx.set_line(file, areas, wrote.status, line);
    }
    if wrote.number.is_some() {
        ctx.set_number(areas, wrote.number);
    }
    ctx.done("writing", file, areas, wrote.status, handled);
    // For the phrases it is the same as another end.
    if wrote.at_end_of_page && wrote.status[0] == b'0' {
        ctx.outcome = Outcome::Failed;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cbl_rewrite(ctx: *mut Ctx, file: u32, areas: *const Areas, from: *const u8, length: u64, handled: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let bytes = ctx.record_bytes(file, areas, from, length, true, false);
    let (area, number) = ctx.keyed_operands(file, areas, bytes.is_some());
    refuse_state(ctx, file, "REWRITE", bytes.as_deref());
    let status = ctx.files[file as usize].opened.rewrite(bytes.as_deref(), &area, number);
    refuse_change(ctx, file, "REWRITE");
    ctx.done("rewriting", file, areas, status, handled);
}

/// The end of the run where no manual tells which of two states of the `statement` counts, UFI056, as `cobaltite run`.
fn refuse_state(ctx: &mut Ctx, file: u32, statement: &str, bytes: Option<&[u8]>) {
    let meta = &ctx.meta.files[file as usize];
    if let Some(why) = ctx.files[file as usize].opened.refused_state(&meta.name, statement, bytes, &meta.shape.rules) {
        ctx.fail(&why);
    }
}

/// The end of the run where no manual tells the status of the `statement`, UFI028 and UFI030, or whether another file has locked the record, UFI034 to
/// UFI036, or where a READ would wait for ever, as `cobaltite run`.
fn refuse_change(ctx: &mut Ctx, file: u32, statement: &str) {
    if let Some(why) = ctx.files[file as usize].opened.refused_change(&ctx.meta.files[file as usize].name, statement) {
        ctx.fail(&why);
    }
}

/// [MF] DELETE FILE (HRLHLHPDF80C).
#[no_mangle]
pub unsafe extern "C" fn cbl_delete_file(ctx: *mut Ctx, file: u32, areas: *const Areas) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    ctx.pass_displayed(file);
    let status = match ctx.located(file, areas, false) {
        Ok(Ok(path)) => match ctx.files[file as usize].delete_file(&ctx.meta.files[file as usize].name, &path) {
            Ok(status) => status,
            Err(why) => ctx.fail(&why),
        },
        Ok(Err(_)) => {
            let text = connection::delete_device(&ctx.meta.files[file as usize].name);
            ctx.fail(&text)
        }
        Err(status) => status,
    };
    ctx.done("deleting", file, areas, status, false);
}

/// [MF] The value `size` of WITH SIZE of a START in `program`.
#[no_mangle]
pub unsafe extern "C" fn cbl_key_size(ctx: *mut Ctx, file: u32, key: u32, size: u32, program: u32) -> u64 {
    let ctx = &mut *ctx;
    let size = integer(ctx, size);
    let meta = &ctx.meta.files[file as usize];
    let length = meta.shape.keyed.as_ref().and_then(|k| k.keys.get(key as usize)).map_or(0, |k| k.length());
    match cobaltite_runtime::connection::key_size(size, length, &meta.name, &ctx.meta.programs[program as usize].unspecified) {
        Ok(size) => size as u64,
        Err(why) => ctx.fail(&why),
    }
}

/// The record area of a keyed file, for DELETE and START.
fn keyed_area(ctx: &mut Ctx, file: u32, areas: &Areas) -> Vec<u8> {
    let size = ctx.meta.files[file as usize].shape.largest;
    // SAFETY: the area of the records has the longest.
    unsafe { bytes(ctx.record(areas), size as u64) }.to_vec()
}

#[no_mangle]
pub unsafe extern "C" fn cbl_delete(ctx: *mut Ctx, file: u32, areas: *const Areas, handled: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let (area, number) = (keyed_area(ctx, file, areas), ctx.number_for_update(file, areas));
    let status = ctx.files[file as usize].opened.delete(&area, number);
    refuse_change(ctx, file, "DELETE");
    ctx.done("deleting from", file, areas, status, handled);
}

/// [MF] Before a READ by a key or a START which has no KEY, of a file with NOKEYCHECK, see [`Opened::by_unnamed_key`].
#[no_mangle]
pub unsafe extern "C" fn cbl_unnamed_key(ctx: *mut Ctx, file: u32) {
    let ctx = &mut *ctx;
    ctx.files[file as usize].opened.by_unnamed_key();
}

/// START by the key `key`, of which `length` bytes count; `relation` as [`Start`], from 0.
#[no_mangle]
pub unsafe extern "C" fn cbl_start_key(ctx: *mut Ctx, file: u32, areas: *const Areas, key: u32, length: u64, relation: u32, handled: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let relation = [Start::Less, Start::LessOrEqual, Start::Equal, Start::GreaterOrEqual, Start::Greater][relation as usize];
    let (area, number) = (keyed_area(ctx, file, areas), ctx.record_number(areas));
    let status = ctx.files[file as usize].opened.start(&area, key as usize, length as usize, relation, number);
    refuse_change(ctx, file, "START");
    ctx.done("starting", file, areas, status, handled);
}

// -- the report writer ---------------------------------------------------------

impl Ctx {
    /// The statements for reports have no FILE STATUS of their own, so an error ends the
    /// program, as `printed` of the interpreter.
    fn printed(&mut self, file: u32, areas: &Areas, status: files::Status) {
        if status != files::OK {
            let path = self.path(file, areas);
            let f = &self.meta.files[file as usize];
            let text = files::failed_text("printing a report to", &f.name, &path, status, f.rm_statuses);
            self.fail(&text);
        }
    }
}

/// A line of a report, `lines` (a number) after the one before, with the text `ptr` and `len`,
/// or only that many lines if `ptr` is null.
#[no_mangle]
pub unsafe extern "C" fn cbl_print(ctx: *mut Ctx, file: u32, areas: *const Areas, lines: u32, ptr: *const u8, len: u64) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let Some(lines) = integer(ctx, lines).and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0) else {
        ctx.fail("a line of a report would be above the one before it")
    };
    let text = (!ptr.is_null()).then(|| bytes(ptr, len).to_vec());
    ctx.pass_displayed(file);
    let Opened::Sequential(f) = &mut ctx.files[file as usize].opened else { unreachable!("has reports") };
    let status = f.print(lines, text.as_deref());
    ctx.printed(file, areas, status);
}

/// The next page of a report; with `starts` only if something was printed before.
#[no_mangle]
pub unsafe extern "C" fn cbl_print_page(ctx: *mut Ctx, file: u32, areas: *const Areas, starts: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    ctx.pass_displayed(file);
    let Opened::Sequential(f) = &mut ctx.files[file as usize].opened else { unreachable!("has reports") };
    let status = f.print_page(starts);
    ctx.printed(file, areas, status);
}

#[no_mangle]
pub unsafe extern "C" fn cbl_unlock(ctx: *mut Ctx, file: u32, areas: *const Areas, open_needed: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    if open_needed && ctx.files[file as usize].mode.is_none() {
        let text = files::not_known_text("unlocking", &ctx.meta.files[file as usize].name, files::UNLOCK_NOT_OPEN);
        ctx.fail(&text);
    }
    ctx.files[file as usize].opened.unlock();
    ctx.done("unlocking", file, areas, files::OK, false);
}

/// [MF] COMMIT and ROLLBACK: no file of the run unit has a record locked any more (HRLHLHPDF808, HRLHLHPDFB06).
#[no_mangle]
pub unsafe extern "C" fn cbl_free_record_locks(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    ctx.files.iter_mut().for_each(|c| c.opened.free_locks());
}

/// The declarative which the last operation with a file needs, of those of the description of
/// the file, or -1; and it is not needed any more.
#[no_mangle]
pub unsafe extern "C" fn cbl_declared(ctx: *mut Ctx) -> i32 {
    let ctx = &mut *ctx;
    ctx.declared.take().map_or(-1, |i| i as i32)
}

// -- PERFORM ---------------------------------------------------------------------

/// What [`cbl_return`] gives at the end of a declarative for a program in this one, as -2.
pub const DECLARED: u32 = u32::MAX - 1;

/// The PERFORM statements of a call of the program `program` which have not come back yet. If
/// the call is for a declarative of it which a program in it needs, the last procedure of that.
pub struct Performs {
    all: Vec<Performed>,
    /// Where those are, if the end of any of them comes back (`run.performs-left`).
    ends: Option<Ends>,
    ctx: *mut Ctx,
    program: u32,
    declarative: Option<u32>,
    /// What cbl_save_frame kept.
    frames: KeptFrames,
}

/// A PERFORM: the block at the end of which it is, the last procedure, and where it goes on.
/// For USE FOR DEBUGGING also the conditions about the last operation before, as they are
/// those again after it.
struct Performed {
    by: u32,
    last: u32,
    then: u32,
    debugs: Option<Box<(Outcome, Option<usize>)>>,
}

impl Performs {
    fn push(&mut self, by: u32, last: u32, then: u32) {
        self.start(Performed { by, last, then, debugs: None });
    }

    fn start(&mut self, performed: Performed) {
        if let Some(ends) = &mut self.ends {
            ends.add(self.all.len(), performed.last as usize);
        }
        self.all.push(performed);
    }

    /// With `any-end-comes-back`, the last of those which end with `procedure`: all after it are ended.
    unsafe fn returned_at_any_end(&mut self, procedure: u32) -> Option<Performed> {
        let all = &self.all;
        let found = self.ends.as_mut()?.find(procedure as usize, |i| all.get(i).map(|x| x.last as usize));
        if let Some(i) = found {
            self.cut(i + 1);
            return self.all.pop();
        }
        None
    }

    /// Leaves all after the first `len`.
    unsafe fn cut(&mut self, len: usize) {
        let left = self.all.drain(len.min(self.all.len())..).filter(|p| p.debugs.is_some()).count() as u32;
        let ctx = &mut *self.ctx;
        ctx.debugs[self.program as usize] -= left;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cbl_performs(ctx: *mut Ctx, program: u32) -> *mut Performs {
    let ctx = &mut *ctx;
    // Not for a call before it came back, or one of its declaratives.
    let all = match ctx.stacks.iter().any(|&s| (*s).program == program) {
        false => std::mem::take(&mut ctx.sticky[program as usize]),
        true => Vec::new(),
    };
    let any_end = ctx.meta.programs[program as usize].rules.performs_left == PerformsLeft::AnyEndComesBack;
    let ends = any_end.then(Ends::default);
    let p = Box::into_raw(Box::new(Performs { all, ends, ctx, program, declarative: None, frames: KeptFrames::default() }));
    ctx.stacks.push(p);
    cobaltite_runtime::set_running(program as usize);
    p
}

#[no_mangle]
pub unsafe extern "C" fn cbl_performs_end(p: *mut Performs) {
    let ctx = &mut *(*p).ctx;
    if let Some(i) = ctx.stacks.iter().rposition(|&s| s == p) {
        ctx.stacks.remove(i);
    }
    cobaltite_runtime::set_running(ctx.running());
    let mut p = Box::from_raw(p);
    let program = p.program as usize;
    let is_sticky = ctx.meta.programs[program].buckets.as_ref().is_some_and(|b| b.sticky);
    if is_sticky && !ctx.stacks.iter().any(|&s| (*s).program == p.program) {
        let (debugs, kept) = std::mem::take(&mut p.all).into_iter().partition(|x| x.debugs.is_some());
        (p.all, ctx.sticky[program]) = (debugs, kept);
    }
    p.cut(0);
}

/// Coverage: one more for probe `probe` of `program`, as `cobaltite_ir::Operation::Count` counts.
#[no_mangle]
pub unsafe extern "C" fn cbl_count(ctx: *mut Ctx, program: i32, probe: i32) {
    coverage::count(&mut (*ctx).counts, program as usize, probe as usize);
}

/// Coverage (C2, MC/DC): what a simple condition of a decision gave, as it was evaluated.
#[no_mangle]
pub unsafe extern "C" fn cbl_observe(ctx: *mut Ctx, _program: i32, decision: i32, index: i32, holds: bool) {
    (*ctx).observed.push((decision as u32, index as u32, holds));
}

/// Coverage (C2, MC/DC): the outcome of a decision, with what its simple conditions gave.
#[no_mangle]
pub unsafe extern "C" fn cbl_decide(ctx: *mut Ctx, program: i32, decision: i32, holds: bool) {
    let ctx = &mut *ctx;
    coverage::decide(ctx, program as usize, decision as usize, holds);
}

/// [MF] Before a PERFORM of a parameterized section: keeps frame `frame` of the program's memory
/// `memory`, as `cobaltite_ir::Operation::SaveFrame`.
#[no_mangle]
pub unsafe extern "C" fn cbl_save_frame(p: *mut Performs, memory: *const u8, frame: u32) {
    let p = &mut *p;
    let ctx = &*p.ctx;
    let id = p.program as usize;
    let program = &ctx.meta.programs[id];
    let local = match ctx.activations[id].last() {
        Some(a) => a.as_ptr().wrapping_sub(program.own_span().start),
        None => memory,
    };
    let at = |start: u64| if program.is_local(start) { local.add(start as usize) } else { memory.add(start as usize) };
    let ranges = &program.frames[frame as usize];
    let parts = ranges.iter().map(|&(start, end)| std::slice::from_raw_parts(at(start), (end - start) as usize));
    p.frames.keep(frame as usize, p.all.len(), parts);
    p.frames.keep_marks(ctx.undefined.of_frame(ranges.iter().map(|&(start, end)| {
        let ptr = at(start);
        ptr as usize..ptr as usize + (end - start) as usize
    })));
}

/// After it: gives back what the last cbl_save_frame of the frame kept. What a PERFORM which
/// did not come back kept is left.
#[no_mangle]
pub unsafe extern "C" fn cbl_restore_frame(p: *mut Performs, memory: *mut u8, frame: u32) {
    let p = &mut *p;
    let ctx = &mut *p.ctx;
    let id = p.program as usize;
    let span = ctx.meta.programs[id].own_span();
    let local = match ctx.activations[id].last() {
        Some(a) => a.as_ptr().wrapping_sub(span.start),
        None => memory as *const u8,
    };
    p.frames.give_back(frame as usize, p.all.len(), |kept, marks| {
        let mut at = 0;
        let program = &ctx.meta.programs[id];
        let ranges = &program.frames[frame as usize];
        let mut actual = Vec::with_capacity(ranges.len());
        for &(start, end) in ranges {
            let len = (end - start) as usize;
            let to = if program.is_local(start) { local.add(start as usize) as *mut u8 } else { memory.add(start as usize) };
            std::ptr::copy_nonoverlapping(kept[at..].as_ptr(), to, len);
            actual.push(to as usize..to as usize + len);
            at += len;
        }
        ctx.undefined.frame_is_back(marks, actual.into_iter());
    });
}

/// The warning of an index of each call which was read before this call gave it a value (T1350); the program goes on.
#[no_mangle]
pub unsafe extern "C" fn cbl_index_unset(ctx: *mut Ctx, text: u32) {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return;
    }
    let text = ctx.text(text).to_string();
    cobaltite_rules::unspecified::tell(cobaltite_runtime::undefined::UNDEFINED_BYTES, text);
}

/// A subscript of a table whose value is an index of each call which this call has not SET (T1350): outside the table the
/// run stops with the words for the table (a run-time error, or a limit with NOBOUND); inside it tells them and goes on.
unsafe fn index_subscript(ctx: &mut Ctx, n: Option<i128>, max: u64, is_asked: bool, text: u32) {
    if ctx.skips() {
        return;
    }
    let text = ctx.text(text).to_string();
    if n.is_some_and(|n| n >= 1 && n <= max as i128) {
        cobaltite_rules::unspecified::tell(cobaltite_runtime::undefined::UNDEFINED_BYTES, text);
    } else {
        let text = if is_asked { end_of_run::error(text) } else { end_of_run::limit(text) };
        ctx.fail(&text);
    }
}

/// The same for a subscript which the code evaluated as a handle of `DECIMAL`.
#[no_mangle]
pub unsafe extern "C" fn cbl_index_subscript(ctx: *mut Ctx, h: u32, max: u64, is_asked: bool, text: u32) {
    let ctx = &mut *ctx;
    let n = integer(ctx, h);
    index_subscript(ctx, n, max, is_asked, text);
}

/// The same for a subscript which the code computed, of 128 bits in two halves.
#[no_mangle]
pub unsafe extern "C" fn cbl_index_subscript_bits(ctx: *mut Ctx, lo: u64, hi: u64, max: u64, is_asked: bool, text: u32) {
    let ctx = &mut *ctx;
    let n = ((hi as u128) << 64 | lo as u128) as i128;
    index_subscript(ctx, Some(n), max, is_asked, text);
}

/// The call is for the declarative whose last procedure is `last`, for a program in this one.
#[no_mangle]
pub unsafe extern "C" fn cbl_declaring(p: *mut Performs, last: u32) {
    (*p).declarative = Some(last);
}

/// The program `program` was called with these arguments; with `declarative` 0 or more the
/// call is for a declarative, and it was called before.
#[no_mangle]
pub unsafe extern "C" fn cbl_frame_enter(ctx: *mut Ctx, program: u32, args: *const u8, lens: *const u8, count: u64, declarative: i32) {
    let ctx = &mut *ctx;
    if declarative < 0 {
        ctx.called_with[program as usize].push((args, lens, count));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cbl_frame_leave(ctx: *mut Ctx, program: u32, declarative: i32) {
    let ctx = &mut *ctx;
    if declarative < 0 {
        ctx.called_with[program as usize].pop();
    }
}

/// What the last call of the program `program` which has not come back was called with, for one
/// of its declaratives; none if there is no such call.
#[no_mangle]
pub unsafe extern "C" fn cbl_frame(ctx: *mut Ctx, program: u32, args: *mut *const u8, lens: *mut *const u8, count: *mut u64) {
    let ctx = &*ctx;
    let (a, l, c) = ctx.called_with[program as usize].last().copied().unwrap_or((std::ptr::null(), std::ptr::null(), 0));
    (*args, *lens, *count) = (a, l, c);
}

/// PERFORM at the end of the block `by`.
#[no_mangle]
pub unsafe extern "C" fn cbl_perform(p: *mut Performs, by: u32, last: u32, then: u32) {
    let p = &mut *p;
    let ctx = &mut *p.ctx;
    if let Some(buckets) = &ctx.meta.programs[p.program as usize].buckets {
        let active = p.all.iter().map(|x| (x.by as usize, x.last as usize));
        if let Some(text) = buckets.refused(active, by as usize, last as usize) {
            ctx.fail(&text);
        }
        p.push(by, last, then);
        return;
    }
    // If this one is still active it was left by a GO TO, where a PERFORM must not be executed
    // within itself. So all since then were left as well.
    if let Some(i) = p.all.iter().position(|x| x.by == by) {
        p.cut(i);
    }
    p.push(by, last, then);
}

/// PERFORM of what can perform itself, see `again` of `cobaltite_ir::End::Perform`: what is active is not left by it.
#[no_mangle]
pub unsafe extern "C" fn cbl_perform_again(p: *mut Performs, by: u32, last: u32, then: u32) {
    let p = &mut *p;
    if p.all.len() >= MOST_PERFORMS {
        (*p.ctx).fail(&too_deep());
    }
    p.push(by, last, then);
}

/// A declarative, after the block `by`. It is not one which is performed already.
#[no_mangle]
pub unsafe extern "C" fn cbl_perform_declarative(p: *mut Performs, by: u32, last: u32, then: u32) {
    (*p).push(by, last, then);
}

/// USE FOR DEBUGGING, at the end of the block `by`: the conditions about the last operation are
/// kept until it comes back.
#[no_mangle]
pub unsafe extern "C" fn cbl_debug(p: *mut Performs, by: u32, last: u32, then: u32) {
    let p = &mut *p;
    let ctx = &mut *p.ctx;
    ctx.debugs[p.program as usize] += 1;
    p.start(Performed { by, last, then, debugs: Some(Box::new((ctx.outcome, ctx.declared.take()))) });
}

/// Whether the switch for USE FOR DEBUGGING is on, and no section for it is performed in the
/// program already.
#[no_mangle]
pub unsafe extern "C" fn cbl_debugs(p: *mut Performs) -> bool {
    let p = &*p;
    let ctx = &mut *p.ctx;
    let Some(debugging) = ctx.debugging else {
        ctx.fail("the program has USE FOR DEBUGGING, but there is no `debugging` in the description of the input")
    };
    debugging && ctx.debugs[p.program as usize] == 0
}

/// Whether a PERFORM in the program `program` which ends with `last`, or the declarative which
/// does, has not come to its end yet, as a declarative must not be performed again then.
#[no_mangle]
pub unsafe extern "C" fn cbl_performing(ctx: *mut Ctx, program: u32, last: u32) -> bool {
    let ctx = &*ctx;
    ctx.stacks.iter().map(|&s| &*s).filter(|s| s.program == program).any(|s| s.declarative == Some(last) || s.all.iter().any(|x| x.last == last))
}

/// The end of the procedure `procedure`: gives the block where the PERFORM goes on, or `next` if
/// none ends there; or [`DECLARED`] at the end of the declarative which the call is for.
#[no_mangle]
pub unsafe extern "C" fn cbl_return(p: *mut Performs, procedure: u32, next: u32) -> u32 {
    let p = &mut *p;
    // With PERFORM-TYPE"OSVS" and the like the last of those which end there, see
    // `cobaltite_runtime::performs`.
    let ctx = &*p.ctx;
    let returned = match &ctx.meta.programs[p.program as usize].buckets {
        None if p.ends.is_some() => p.returned_at_any_end(procedure),
        None => p.all.pop_if(|x| x.last == procedure),
        Some(buckets) => buckets.returning(p.all.iter().map(|x| x.last as usize), procedure as usize).map(|i| p.all.remove(i)),
    };
    match returned {
        Some(Performed { then, debugs, .. }) => {
            if let Some((outcome, declared)) = debugs.map(|d| *d) {
                let ctx = &mut *p.ctx;
                ctx.debugs[p.program as usize] -= 1;
                (ctx.outcome, ctx.declared) = (outcome, declared);
            }
            then
        }
        None if p.declarative == Some(procedure) => DECLARED,
        None => next,
    }
}

// -- SORT and MERGE -------------------------------------------------------------

impl Ctx {
    fn rules_of(&self, file: u32) -> cobaltite_rules::RunRules {
        self.meta.programs[self.meta.files[file as usize].program as usize].rules
    }

    fn lengths(&self, file: u32) -> Lengths {
        let f = &self.meta.files[file as usize];
        Lengths { smallest: f.shape.smallest, size: f.shape.largest, sorts_whole_area: self.rules_of(file).sorts_whole_area }
    }

    fn work(&mut self, file: u32) -> &mut Option<Work> {
        match &mut self.files[file as usize].opened {
            Opened::Sort(s) => s,
            _ => unreachable!("is for SORT"),
        }
    }

    /// SORT-RETURN, if the program has it.
    fn set_sort_return(&mut self, item: &Item, code: i128) {
        if item.ptr.is_null() {
            return;
        }
        self.undefined.defines(item.ptr, item.len);
        // SAFETY: the program gives the item with its length.
        let target = unsafe { bytes_mut(item.ptr, item.len) };
        let kind = self.kind(item.kind).clone();
        if let Err(fault) = statements::put_number(&kind, target, Decimal::new(code, 0), false, false) {
            self.fault(fault);
        }
    }

    /// The program has put 16 in SORT-RETURN.
    fn is_stopped(&mut self, file: u32, item: &Item) -> bool {
        !item.ptr.is_null() && !self.rules_of(file).sorts_without_files && self.integer_of(None, item) == sorting::FAILED
    }

    fn not_stopped(&mut self, file: u32, item: &Item, when: &str) {
        if self.is_stopped(file, item) {
            self.fail(&sorting::stopped_text(when));
        }
    }

    /// [MF] After a RELEASE or RETURN which SORT did itself, as in the interpreter: whether 16 in SORT-RETURN ends it there (HRLHLHPDFC04).
    fn stops_itself(&mut self, file: u32, item: &Item, is_merge: bool) -> bool {
        let stops = !is_merge && self.rules_of(file).lines_of_micro_focus && self.is_stopped(file, item);
        if let Some(work) = self.work(file).as_mut().filter(|_| stops) {
            work.is_stopped = true;
        }
        stops
    }

    fn sort_failed<T>(&mut self, sorted: Result<T, String>) -> T {
        sorted.unwrap_or_else(|text| self.fail(&text))
    }

    fn add(&mut self, file: u32, record: Vec<u8>) {
        let lengths = self.lengths(file);
        let name = self.meta.files[file as usize].name.clone();
        let added = sorting::add(self.work(file), record, &lengths, &name);
        self.sort_failed(added);
    }

    /// [MF] The USE procedures are for the files of USING and GIVING too, and SORT goes on after them, as in the interpreter
    /// (HRLHLHPDFC04, HRLHLHPDFA01).
    fn performs_for_sort(&self, file: u32) -> bool {
        self.rules_of(file).lines_of_micro_focus
    }

    /// For what SORT does with a file of USING or GIVING itself. There is no phrase for errors. `false`: a USE procedure is needed, and the rest of
    /// what is done with the file is left out. For Micro Focus [`cbl_sort_declared`] goes on after it.
    fn sort_file_done(&mut self, what: &'static str, file: u32, areas: &Areas, status: Status) -> bool {
        if self.rules_of(file).sort_sets_status {
            self.done(what, file, areas, status, false);
        }
        if self.performs_for_sort(file) {
            let connection = &mut self.files[file as usize];
            match what {
                "opening" => connection.forget_mode(false),
                "closing" => connection.closed(Closing::Simple, false),
                _ => {}
            }
        }
        if status[0] == b'0' {
            return true;
        }
        if self.rules_of(file).sort_performs_use() && self.declared.is_some() {
            if self.performs_for_sort(file) {
                self.files[file as usize].sorting = Some((what, status));
            }
            return false;
        }
        let f = &self.meta.files[file as usize];
        let text = sorting::failed_text(what, &f.name, status, f.rm_statuses);
        self.fail(&text)
    }

    fn sort_close(&mut self, file: u32, areas: &Areas) {
        self.pass_displayed(file);
        let status = self.files[file as usize].opened.close();
        self.pass_output(file);
        self.sort_file_done("closing", file, areas, status);
    }

    /// Closes a file of USING or GIVING whose reading or writing failed. What counts is that status. [MF] It is closed after the procedure.
    fn sort_leaves(&mut self, file: u32) {
        if self.performs_for_sort(file) {
            return;
        }
        self.pass_displayed(file);
        self.files[file as usize].opened.close();
        self.pass_output(file);
    }

    /// Opens a file of USING or GIVING. `false` if it is left out, or a USE procedure is needed.
    fn sort_open(&mut self, file: u32, areas: &Areas, mode: OpenMode, sort_return: &Item) -> bool {
        if self.performs_for_sort(file) {
            self.files[file as usize].starts_opening(mode);
        }
        self.check_print(file, "SORT with", false);
        let path = self.located(file, areas, mode == OpenMode::Output);
        let status = match path {
            _ if self.files[file as usize].is_locked => *b"38",
            Ok(Ok(path)) => match self.files[file as usize].open_for_sort(&self.meta.files[file as usize].name, &path, mode) {
                Ok(status) => status,
                Err(why) => self.fail(&why),
            },
            Ok(Err(device)) => self.open_device(file, device, mode),
            Err(status) => status,
        };
        // [MF] NOKEYCHECK, as OPEN and `cobaltite run` (HRCDRHCDIR3Z).
        if status == *b"39" {
            if let Some(why) = self.files[file as usize].opened.refused_open(&self.meta.files[file as usize].name) {
                self.fail(&why);
            }
        }
        self.pass_output(file);
        if status[0] != b'0' && self.rules_of(file).sorts_without_files {
            self.set_sort_return(sort_return, sorting::FAILED);
            return false;
        }
        self.sort_file_done("opening", file, areas, status)
    }

    /// After USING and GIVING: the mode of the file for the USE procedures is that from before. [MF] OPEN and CLOSE of the SORT set it.
    fn puts_mode_back(&mut self, file: u32, before: Option<OpenMode>) {
        if !self.performs_for_sort(file) {
            let has_modes = self.meta.files[file as usize].closed_files_have_modes;
            self.files[file as usize].sorted(before, has_modes);
        }
    }

    /// USING.
    fn used_by_sort(&mut self, file: u32, from: u32, areas: &Areas, merges: i32, sort_return: &Item) {
        let (lengths, to) = (self.lengths(from), self.lengths(file));
        if !self.sort_open(from, areas, OpenMode::Input, sort_return) {
            return;
        }
        let keys = usize::try_from(merges).ok().map(|i| self.meta.sort_keys[i].clone());
        let name = self.meta.files[from as usize].name.clone();
        let mut last: Option<Vec<u8>> = None;
        loop {
            let mut record = vec![cobaltite_runtime::charset::local(b' '); lengths.size];
            self.feed(from);
            let (status, length, _) = self.files[from as usize].opened.read_next(&mut record);
            if status == files::AT_END {
                break;
            }
            refuse_change(self, from, "READ");
            if !self.sort_file_done("reading", from, areas, status) {
                return self.sort_leaves(from);
            }
            match sorting::used(record, length, &lengths, &to, keys.as_deref(), &mut last, &name) {
                Ok(record) => self.add(file, record),
                Err(text) => self.fail(&text),
            }
            if self.stops_itself(file, sort_return, keys.is_some()) {
                break;
            }
        }
        self.sort_close(from, areas);
    }

    /// GIVING, the same.
    fn given_by_sort(&mut self, file: u32, to: u32, areas: &Areas, sort_return: &Item, is_merge: bool) {
        let lengths = self.lengths(to);
        if is_merge || !self.performs_for_sort(file) {
            self.not_stopped(file, sort_return, "and GIVING");
        }
        if !self.sort_open(to, areas, OpenMode::Output, sort_return) {
            return;
        }
        // The first RETURN, also where there are no records.
        if self.stops_itself(file, sort_return, is_merge) {
            return self.sort_close(to, areas);
        }
        let records = self.work(file).as_mut().map(Work::take_records).unwrap_or_default();
        let whole = self.rules_of(to).sorts_whole_area;
        let mut is_done = true;
        for (i, record) in records.iter().enumerate() {
            let given = (areas.length.is_there() && whole).then(|| self.integer_of(Some(areas), &areas.length));
            self.pass_displayed(to);
            let status = sorting::give(&mut self.files[to as usize].opened, record, i, &lengths, given);
            self.pass_output(to);
            is_done = self.sort_file_done("writing", to, areas, status);
            if !is_done {
                break;
            }
        }
        if let Some(work) = self.work(file) {
            work.put_back(records);
        }
        if !is_done {
            return self.sort_leaves(to);
        }
        self.sort_close(to, areas);
    }
}

/// SORT and MERGE of the work file `file` begin; `after` is the block after the statement.
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_begin(ctx: *mut Ctx, p: *mut Performs, file: u32, after: u32, sort_return: *const Item) {
    let (ctx, sort_return) = (&mut *ctx, &*sort_return);
    ctx.not_stopped(file, sort_return, "from before");
    if !ctx.rules_of(file).sorts_without_files {
        let all = &ctx.meta.files;
        let of_program = all[file as usize].program;
        let is_sorted = |i: usize| i != file as usize && all[i].program == of_program && matches!(ctx.files[i].opened, Opened::Sort(Some(_)));
        if let Some(other) = (0..all.len()).find(|&i| is_sorted(i)) {
            let text = sorting::nested_text(&all[file as usize].name, &all[other].name);
            ctx.fail(&text);
        }
    }
    let work = Work::new(after as usize, (*p).all.len());
    if ctx.work(file).replace(work).is_some() {
        let text = sorting::sorted_again_text(&ctx.meta.files[file as usize].name);
        ctx.fail(&text);
    }
    if ctx.rules_of(file).sorts_without_files {
        ctx.set_sort_return(sort_return, 0);
    }
}

/// USING: adds the records of the file `from`. `merges` is the index of the keys of MERGE, or -1.
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_using(ctx: *mut Ctx, file: u32, from: u32, areas: *const Areas, merges: i32, sort_return: *const Item) {
    let (ctx, areas, sort_return) = (&mut *ctx, &*areas, &*sort_return);
    let before = ctx.files[from as usize].mode;
    ctx.used_by_sort(file, from, areas, merges, sort_return);
    ctx.puts_mode_back(from, before);
}

/// After a USE procedure which the file `file` of USING or GIVING needed.
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_declared(ctx: *mut Ctx, file: u32, areas: *const Areas, is_merge: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let Some((what, status)) = ctx.files[file as usize].sorting.take() else { unreachable!("SORT needed the declarative") };
    let f = &ctx.meta.files[file as usize];
    match sorting::ends_file(&f.name, what, status, is_merge, &ctx.meta.programs[f.program as usize].unspecified) {
        Ok(true) => ctx.sort_close(file, areas),
        Ok(false) => {}
        Err(why) => ctx.fail(&why),
    }
}

/// All records are there: puts them in the order of the keys `keys`.
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_records(ctx: *mut Ctx, file: u32, keys: u32) {
    let ctx = &mut *ctx;
    let keys = ctx.meta.sort_keys[keys as usize].clone();
    let Some(work) = ctx.work(file) else { unreachable!("SORT began") };
    let sorted = work.sorted(&keys);
    ctx.sort_failed(sorted);
}

/// GIVING: writes all records to the file `to`.
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_giving(ctx: *mut Ctx, file: u32, to: u32, areas: *const Areas, sort_return: *const Item, is_merge: bool) {
    let (ctx, areas, sort_return) = (&mut *ctx, &*areas, &*sort_return);
    let before = ctx.files[to as usize].mode;
    ctx.given_by_sort(file, to, areas, sort_return, is_merge);
    ctx.puts_mode_back(to, before);
}

#[no_mangle]
pub unsafe extern "C" fn cbl_sort_end(ctx: *mut Ctx, file: u32, sort_return: *const Item) {
    let (ctx, sort_return) = (&mut *ctx, &*sort_return);
    *ctx.work(file) = None;
    if !ctx.rules_of(file).sorts_without_files {
        if ctx.rules_of(file).lines_of_micro_focus && ctx.is_stopped(file, sort_return) {
            let program = ctx.meta.files[file as usize].program as usize;
            let decided = sorting::none_left(&ctx.meta.programs[program].unspecified);
            return ctx.sort_failed(decided);
        }
        ctx.not_stopped(file, sort_return, "after the last RETURN");
        ctx.set_sort_return(sort_return, 0);
    }
}

/// SORT of a table at `ptr`, whose occurrences have `stride` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_table(ctx: *mut Ctx, ptr: *mut u8, len: u64, stride: u64, keys: u32) {
    let ctx = &mut *ctx;
    let sorted = sorting::table_in_order(bytes_mut(ptr, len), stride as usize, &ctx.meta.sort_keys[keys as usize]);
    let from = ctx.sort_failed(sorted);
    ctx.undefined.reorder(ptr as usize, stride as usize, &from);
}

/// RELEASE of the bytes at `ptr`: the record, or the record area, as the rules say. `areas` is null if the file has no RECORD VARYING DEPENDING
/// ON, whose item gives the length of the record.
#[no_mangle]
pub unsafe extern "C" fn cbl_release(ctx: *mut Ctx, file: u32, areas: *const Areas, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let record = match areas.as_ref() {
        Some(areas) => ctx.record_bytes(file, areas, ptr, len, false, false),
        None => Some(bytes(ptr, len).to_vec()),
    };
    match record {
        Some(record) => ctx.add(file, record),
        None => {
            let text = sorting::no_length_text(&ctx.meta.files[file as usize].name);
            ctx.fail(&text)
        }
    }
}

/// RETURN into the record area at `ptr`. Fails at the end. With `areas` the item of RECORD VARYING DEPENDING ON gets the length of the record.
#[no_mangle]
pub unsafe extern "C" fn cbl_return_record(ctx: *mut Ctx, file: u32, areas: *const Areas, ptr: *mut u8, len: u64) {
    let ctx = &mut *ctx;
    let again = ctx.rules_of(file).returns_after_end;
    let name = ctx.meta.files[file as usize].name.clone();
    let record = match sorting::next_record(ctx.work(file), again, &name) {
        Ok(record) => record,
        Err(text) => ctx.fail(&text),
    };
    ctx.outcome = if record.is_some() { Outcome::Succeeded } else { Outcome::Failed };
    if let Some(mut record) = record {
        let length = record.len();
        record.resize(len as usize, cobaltite_runtime::charset::local(b' '));
        ctx.undefined.defines(ptr, len);
        bytes_mut(ptr, len).copy_from_slice(&record);
        if let Some(areas) = areas.as_ref() {
            ctx.set_integer(areas, &areas.length, length as i128);
        }
    }
}

/// After RELEASE and RETURN: if the program put 16 in SORT-RETURN, ends the SORT, leaves what is
/// performed for it, and gives the block after it; or else -1. `implied`: after a file of USING or GIVING, if it was found there.
#[no_mangle]
pub unsafe extern "C" fn cbl_stop_sort(ctx: *mut Ctx, p: *mut Performs, file: u32, sort_return: *const Item, implied: bool) -> i32 {
    let (ctx, sort_return) = (&mut *ctx, &*sort_return);
    let is_stopped = match implied {
        true => ctx.work(file).as_ref().is_some_and(|w| w.is_stopped),
        false => ctx.is_stopped(file, sort_return),
    };
    if !is_stopped {
        return -1;
    }
    let Some(work) = ctx.work(file).take() else { unreachable!("RELEASE, RETURN, USING and GIVING need it") };
    (*p).cut(work.performs);
    work.after as i32
}

// -- switches -----------------------------------------------------------------

/// Whether a switch is on.
#[no_mangle]
pub unsafe extern "C" fn cbl_switch(ctx: *mut Ctx, number: u32) -> bool {
    let ctx = &mut *ctx;
    match ctx.switches[number as usize] {
        Some(on) => on,
        None => ctx.fail(&format!("the program needs switch {number}, but there are no `switches` in the description of the input")),
    }
}

/// SET of a switch.
#[no_mangle]
pub unsafe extern "C" fn cbl_set_switch(ctx: *mut Ctx, number: u32, on: bool) {
    let ctx = &mut *ctx;
    ctx.switches[number as usize] = Some(on);
}

// -- the date and time, and classes of the program ---------------------------

/// ACCEPT FROM DATE and the like: `what` as [`cobaltite_runtime::functions::Clock`], from 0.
#[no_mangle]
pub unsafe extern "C" fn cbl_accept_clock(ctx: *mut Ctx, what: u32, kind: u32, ptr: *mut u8, len: u64) {
    use cobaltite_runtime::functions::Clock;
    let ctx = &mut *ctx;
    let clock = [Clock::Date, Clock::LongDate, Clock::Day, Clock::LongDay, Clock::DayOfWeek, Clock::Time][what as usize];
    let now = ctx.time().unwrap_or_else(|text| ctx.fail(&text));
    let (number, digits) = clock.of(&now);
    ctx.undefined.defines(ptr, len);
    if let Err(fault) = move_to(ctx.kind(kind), bytes_mut(ptr, len), Source::Literal(Decimal::new(number, 0), digits)) {
        ctx.fault(fault);
    }
}

/// A class condition for a CLASS of the program, whose characters are the text constant `class`.
#[no_mangle]
pub unsafe extern "C" fn cbl_characters(ctx: *mut Ctx, ptr: *const u8, len: u64, class: u32) -> bool {
    let ctx = &*ctx;
    match &ctx.meta.constants[class as usize] {
        Constant::Text(all) => statements::in_class(bytes(ptr, len), all),
        _ => unreachable!("a class is a text"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// OTP-124: the version of a compiled program, and why a program compiled for the one before does not start.
    /// A program which asks the runtime with the metadata of version 60 ends before anything runs, with status 3 and
    /// these words (docs/using/compiled.md, "Compiled by an earlier Cobaltite").
    #[test]
    fn old_meta_version_is_refused() {
        assert_eq!(VERSION, 61);
        assert_eq!(check_meta_version(60), Err("the program was compiled for version 60 of the runtime, which is 61".to_string()));
        assert_eq!(check_meta_version(61), Ok(()));
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::start_of_an_old_program", "--ignored", "--nocapture"])
            .env("COBALTITE_OLD_META", "60")
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(3), "{errors}");
        assert!(errors.contains("the program was compiled for version 60 of the runtime, which is 61"), "{errors}");
    }

    /// The other process of [`old_meta_version_is_refused`]: [`cbl_start`] ends it before anything runs.
    #[test]
    #[ignore = "run by old_meta_version_is_refused in a process of its own, as cbl_start ends the process"]
    fn start_of_an_old_program() {
        let version: u32 = std::env::var("COBALTITE_OLD_META").unwrap().parse().unwrap();
        let bytes = postcard::to_allocvec(&Meta { version, ..Default::default() }).unwrap();
        // SAFETY: the metadata is the bytes which `cbl_start` reads.
        unsafe { cbl_start(bytes.as_ptr(), bytes.len()) };
        unreachable!("cbl_start ends the process for another version");
    }
}
