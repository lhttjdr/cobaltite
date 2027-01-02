//! An intermediate representation of COBOL programs.
//!
//! [`lower`] makes it from the semantic model. What the program does is made
//! explicit: names are places in memory, conditions and expressions are trees
//! of operations with the precision of each, and control flow is a graph of
//! [`Block`]s. It can be interpreted (`cobaltite-interp`), and has what is needed
//! to compile it.
//!
//! Unlike the semantic model this is all or nothing. Whatever is not
//! supported, or not understood by the grammar, is an [`Error`]; a program is
//! never executed without some of its parts.

pub mod arithmetic;
pub mod checks;
pub mod hostfd;
pub mod programs;
pub mod undefined;
pub mod activations;
mod any_length;
pub mod unknown;
pub mod unused_half;
mod bits;
mod bitwise;
mod booleans;
mod calls;
pub mod chains;
mod conventions;
mod cics;
mod dli;
mod entries;
mod currency;
mod exhibit;
mod communication;
mod conditions;
mod data;
mod debugging;
mod declaratives;
mod ebcdic;
mod environment;
mod external_float;
pub mod externals;
pub mod line_endings;
mod files;
mod floating_stores;
mod functions;
pub mod held;
mod initialize;
pub mod library;
mod length;
pub(crate) mod looked_at;
mod lower;
mod markup;
pub mod moved;
mod national;
mod nested;
mod objects;
mod one_storage;
mod operands;
mod os_vs;
mod outside;
mod pointers;
pub use pointers::pointer_size;
mod prototypes;
mod reach;
mod registers;
mod reports;
mod rules;
mod screens;
mod searching;
mod sections;
pub mod shared;
mod sorting;
mod show;
mod sql;
mod statements;
mod strings;
mod syntax;
mod taking;
pub mod when;

use std::fmt;
use std::ops::Range;
use std::rc::Rc;

use cobaltite_runtime::files::{OpenMode, Organization, PlainRecord};
pub use cobaltite_runtime::keyed::{Access, Key, Start};
use cobaltite_runtime::text::Search;
use cobaltite_runtime::{Class, Collation, DateTimeFormat, Decimal, Figurative, Form, Kind};

pub use currency::editing_of;
pub use communication::{Communication, Direction, Ending, PathKind};
pub use conventions::{check_called_by_system, refused_calls, returning_first, open_letters, shared_names, untold_arguments, Convention, ReturningFirst, SharedName};
/// The temporary which gets characters and the results of functions before RETURN-CODE does, where its size is not told.
pub const RETURN_CODE_NUMBER: &str = "(number for RETURN-CODE)";
/// [MF] How the text of an [`Operation::Fail`] begins which ends a run where a number beyond 4 bytes goes to a RETURN-CODE whose size is
/// not told (HRCDRHCDIR5S).
pub const RETURN_CODE_BEYOND: &str = "not supported: a RETURN-CODE which does not fit in 4 bytes";
pub use any_length::{not_told_for, AnyLengthParameter, ArgumentLength};
pub use calls::{beyond_system_area, check_main_program, check_parameter_count, check_return_codes, check_returning, end_of_returned, given_size, holds_returning_subscripts, is_little, is_of_type, is_integer_given, is_register_code, is_same_number, misplaced, not_of_size, not_of_type, omitted_value, passed, refused_given, refused_return_code, refused_returning_item, returned_size, returns_bytes, system_area, with_giving, Passed};
pub use taking::{taken, Ask, EntryParameter, Taken, Takes};
pub use syntax::{end_of_statements, source_place};
pub use data::Datum;
pub use lower::{binary_repr, join, lower, lower_debugging, lower_debugging_noting, lower_suite, lower_suite_noting, Options};
pub use cobaltite_runtime::letters::InCapitals;
pub use cobaltite_rules::{ByValue, Objects, Pointers, ProgramNames, Screens, Surroundings};
pub use markup::{Element, Flag, Generate, Indicator, Markup, ParseJson, ParseXml, Role, Shape, XmlForm, XmlItems};
pub use objects::{check_classes, class_initialization, ClassFaults, Invoke, Invoked, Java, Method, Sent, Unit, BASE, ROOT};
pub use outside::Outside;
pub use pointers::{Address, Based, RecordNumbers};
pub use rules::{file_rules, handled_files, HandledFile, shape, style, DivisionByZero, FirstValue, IntoWithVarying, MissingForUpdate, Precision, RestOfArea, Rules};
pub use screens::{Blank, Colours, Corner, Erase, Form as ScreenForm, Input as ScreenInput, Piece, ScreenCall, Showing, Spot, Step, What};
pub use statements::{is_not_all_digits, not_all_digits};
pub use sql::{declared_uses, declared_uses_among, occurrence, AreasUse, ArrayLen, Cursor, Descriptor, FetchFrom, Host, HostValue, Query, Sql, SqlAction, SqlArea, SqlNumber, SqlOutcome, SqlRows, SqlText};
pub use dli::{Dli, DliCommand, DliCondition, DliSegment, DliValue, DIB_FIELDS, DIB_SIZE};
pub use cics::{Cics, CicsArea, CicsCommand, CicsValue, EibKind, InProgram, ANY_KEY, CONDITIONS, EIB, EIB_FIELDS, EIB_SIZE, KEYS};

pub use cobaltite_runtime::LAST_SWITCH;

pub type BlockId = usize;
/// Index into [`Program::procedures`].
pub type ProcedureId = usize;
/// Index into [`Program::files`].
pub type FileId = usize;

/// The places which the statements for reports use, and which belong to no item: see `reports.rs`.
#[derive(Clone, Debug, Default)]
pub struct ReportStorage {
    /// Numbers, such as LINE-COUNTER, PAGE-COUNTER and those of SUM, and what is known of the
    /// controls.
    pub places: Vec<Place>,
    /// Each line of a group, which is printed, with the items which are put into it.
    pub lines: Vec<(Place, Vec<Place>)>,
}

/// [MF] A name with which a program calls, cancels or points to another one, for [`check_classes`].
#[derive(Clone, Debug, PartialEq)]
pub struct CalledName {
    pub name: NameGiven,
    /// The statement, as a message has it.
    pub what: &'static str,
    pub position: Position,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NameGiven {
    /// The text of a literal, without the spaces at its ends.
    Text(String),
    /// An item, whose contents only the run has: its name, its bytes, and the encoding which they are in.
    Item(String, usize, Option<String>),
}

/// [MF] The word of PROGRAM-ID as it is written, of which only so many characters or bytes count with IDENTIFIERLEN.
#[derive(Clone, Debug, PartialEq)]
pub struct CutName {
    pub written: String,
    pub cut: String,
    pub most: usize,
}

/// [MF] A parameter after USING of the header which is a level 01 or 77 of the WORKING-STORAGE or FILE SECTION: the program
/// "operates as if a data item had been declared in the Linkage Section with the same data declaration as data-name-1 and the
/// contents of that data item were moved to data-name-1 prior to executing the first statement" (HRLHLHDPF602). So
/// [`Area::Parameter`] is that item in the LINKAGE SECTION, which has no name, and the entry of the program copies its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopiedParameter {
    /// Its number in [`Program::parameters`].
    pub number: usize,
    pub item: cobaltite_semantics::ItemId,
    /// "In an initial program, these values are overwritten by the initialization of the program's working storage data":
    /// nothing is copied.
    pub is_overwritten: bool,
}

#[derive(Debug)]
pub struct Program {
    /// [MF] The names of other programs in its statements, each once.
    pub called_names: Vec<CalledName>,
    /// [MF] Its name, if IDENTIFIERLEN has cut it.
    pub cut_name: Option<CutName>,
    /// As CALL finds it, see [`ProgramNames::defined`](cobaltite_rules::ProgramNames::defined).
    pub name: String,
    /// [MF] The name which it has if names without quotation marks are in capitals with CASE, where that is another one: the point UCA082.
    pub name_in_capitals: Option<cobaltite_runtime::letters::InCapitals>,
    /// [MF] The name of its file, by which a CALL finds it where nothing else has that name (`cobaltite_runtime::programs::by_file`).
    pub file_name: Option<String>,
    /// [MF] The same of a program without PROGRAM-ID, whose name is that of the file: only `ranked` of `cobaltite_runtime::programs` asks for it.
    pub file_without_id: Option<String>,
    /// The name as it is written, in upper case if the case does not count. That of a module
    /// can be cut.
    pub written_name: String,
    /// What `name` would be without AS in the PROGRAM-ID paragraph, whose literal it is otherwise (HRLHLHPDFX02).
    pub name_without_as: Option<String>,
    /// The program which contains it: an index into what [`lower`] gives.
    pub parent: Option<usize>,
    /// The first program of the same source.
    pub source: usize,
    /// Programs next to it, and in these, can call it as well.
    pub is_common: bool,
    /// See `cobaltite_runtime::programs::is_in_scope`.
    pub is_seen_inside: bool,
    /// Every call starts with the data as it was at first.
    pub is_initial: bool,
    /// It can be called again before it came back: RECURSIVE, and methods.
    pub is_recursive: bool,
    /// CALL with a literal makes the program which it calls a part of this one: see
    /// [`Settings::calls_statically`](cobaltite_rules::options::Settings::calls_statically).
    pub calls_statically: bool,
    /// RM of Micro Focus, but not RM"ANSI": EXIT PROGRAM, when it goes back to the program which called this
    /// one, closes the files which this one has open (HRLHLHDRMF01U912). With EXTERNAL files it is refused.
    pub exit_closes_files: bool,
    /// SWITCH-TYPE"1" of Micro Focus: the switches it sets and tests are its own, see
    /// [`Settings::own_switches`](cobaltite_rules::options::Settings::own_switches). By the directive before the statements which use a
    /// switch (`Lowerer::switch_kind`), as is `iso_switches`.
    pub own_switches: bool,
    /// SWITCH-TYPE"2" of Micro Focus: the switches of the run unit are shared, and a switch which a program that has
    /// ended since set is refused where a program called after that reads it (HRCDRHCDIR6V), see
    /// [`Settings::iso_switches`](cobaltite_rules::options::Settings::iso_switches).
    pub iso_switches: bool,
    /// COMP of Micro Focus without a value: a store of a number which does not fit a binary item (USAGE COMP, COMP-4,
    /// BINARY) is refused when it happens, MOVE as well as arithmetic, with ON SIZE ERROR or without (HRCDRHCDIR1Z), see
    /// [`Settings::comp_overflow_undefined`](cobaltite_rules::options::Settings::comp_overflow_undefined).
    pub comp_overflow_undefined: bool,
    /// A LINE SEQUENTIAL file can be opened I-O: GnuCOBOL, and Micro Focus without NOREWRITE-LS (HRCDRHCDIR5Q).
    pub rewrites_lines: bool,
    /// COMMAND-LINE-LINKAGE of Micro Focus (GUID-5C6BEF2F, HRRTRHRTCF05): as the first program of the run it gets
    /// the command line as its one parameter, the length in two bytes and then the text, as `parm` of a
    /// description of the input. Called by another program it is as without.
    pub command_line_linkage: bool,
    /// PARAMCOUNTCHECK of Micro Focus, the default (HRCDRHCDIR51): without it a CALL with fewer arguments than the
    /// parameters of its USING is refused when it happens, and so is a run which starts with it when parameters of
    /// its USING get no storage (see [`check_main_program`]).
    pub checks_parameter_count: bool,
    /// A program, or what object-oriented COBOL has.
    pub unit: Unit,
    /// The names of what it is called with.
    pub parameters: Vec<String>,
    /// For each of these, how many bytes it describes at most, with all records which redefine it and all occurrences of its tables. `None`:
    /// there is no most, as with OCCURS UNBOUNDED. See [`undefined::reach_behind`].
    pub parameter_sizes: Vec<Option<usize>>,
    /// [MF] The parameters `ANY LENGTH` of its header, one for each which can be.
    pub any_lengths: Vec<AnyLengthParameter>,
    /// For each of these, the place which describes it, if it has a layout: what a CHAIN USING moves into.
    pub parameter_places: Vec<Option<moved::Described>>,
    /// For each name after USING of the header, which can be there twice: its parameter.
    pub takes: Takes,
    /// [MF] The parameters which only ENTRY statements name (HRLHLHPDF902). The first has the number after that of
    /// `returning_storage`, two after the last of `parameters`: what counts `parameters` tells of the header alone.
    pub entry_parameters: Vec<EntryParameter>,
    /// The items of these, in the items of the semantic model's program: a CALL which passes one of them whole, BY
    /// REFERENCE, while it is omitted, passes it on as omitted (HRLHLHPDF60L, general rule 1c; for GnuCOBOL the point
    /// UCA001). Empty by the rules of dialects other than Micro Focus and GnuCOBOL, which do not execute the
    /// omitted-argument condition: there such a CALL fails, as before.
    pub parameter_items: Vec<cobaltite_semantics::ItemId>,
    /// [MF] The parameters which are items of the WORKING-STORAGE or FILE SECTION, see [`CopiedParameter`].
    pub copied_parameters: Vec<CopiedParameter>,
    /// [MF] The copies BY CONTENT and BY VALUE which a CALL makes of a whole formal parameter: where each copy is, and
    /// the number of the parameter. While the parameter is omitted, the copy is not made, and the program which is
    /// called finds its parameter omitted: general rule 1c of HRLHLHPDF60L names no way of passing. Empty by the rules
    /// of other dialects (cobc 3.2 stops with a signal on such a copy, measured 2026-12-25). The copy for DELIMITED of a call
    /// prototype too.
    pub parameter_copies: Vec<(usize, usize)>,
    /// [MF] Where a CALL passes a copy which only its call prototype asks for: DELIMITED, or a binary item BY VALUE or after
    /// RETURNING of another size or usage than in the prototype (HRLHLHDPF602, HRCDRHCDIR7K). Java has no such copies yet.
    pub prototype_copies: Vec<Position>,
    /// [MF] The records with a bit data item (USAGE BIT, HRLHLHPDF40Q; GROUP-USAGE BIT, HRLHLHPDF40V): where the first in each
    /// is described, and what it is. Only the interpreter has places which are bits; the other back ends refuse them.
    pub bit_items: Vec<(Position, String)>,
    /// [MF] The groups with a pointer whose size is not told which are given to MQOPEN, MQPUT or MQPUT1 of IBM MQ, which reads
    /// and sets only what is before the first pointer: the name of the call, where, and why it is refused where a program of the
    /// run has that name (`untold_arguments`).
    pub untold_arguments: Vec<(String, Position, String)>,
    /// [GC] By the rules of GnuCOBOL: a parameter passed on while omitted, and a null address as an argument, are the
    /// points UCA001 and UCA002, as no document of GnuCOBOL tells them.
    pub gnucobol_omitted: bool,
    /// The library of run-time routines of its dialect.
    pub library: Option<cobaltite_rules::libraries::Library>,
    /// For each of these, if it is BY VALUE: what it is described as.
    pub by_value: Vec<Option<Place>>,
    /// With [`ByValue::GivingByReference`]: the last of `parameters` is the item of GIVING of the
    /// header, see [`with_giving`]. With `returning_is_first`: the first is that of RETURNING.
    pub has_giving: bool,
    /// [MF] Its call convention has bit 10, 1024 (HHMXCHMIXL19), see [`returning_first`]. With `has_giving` the first of
    /// `parameters` is the item of RETURNING of the header.
    pub returning_is_first: bool,
    /// What it gives back, with RETURNING in the header. It is in its own data, and as at
    /// first in every call, or, with `returning_storage`, where the program which calls has it.
    pub returning: Option<Place>,
    /// [MF] The item of RETURNING of the header is that of the CALL or INVOKE: "in COBOL, the storage for the returning
    /// item is allocated in the activating source unit" (HRLHLHDPF602, HRLHLHPDF307). It is [`Area::Parameter`] with the
    /// number after the last one of `parameters`. Where nothing in COBOL activates it, as for a method which the class
    /// library calls, it is at this address of its own data, as at first in every call.
    pub returning_storage: Option<usize>,
    /// The records which are where a pointer says, instead of at a fixed place.
    pub based: Vec<Based>,
    /// It has pointers, and uses them.
    pub uses_pointers: bool,
    /// It has a SET DESCRIPTOR with REF, which keeps the address of a host variable for the statements after it, also
    /// those of other programs (Pro*COBOL Programmer's Guide 10.2, 10-6).
    pub holds_host_variables: bool,
    /// The binary items of each storage of which the program takes an address, and of each of [`Program::based`], if it describes an SQLDA and its rules are
    /// little-endian: where an SQLDA then has the other order of bytes, the run tells the item (design/openesql-sqlda.md).
    pub numbers_of_records: Vec<RecordNumbers>,
    /// DECIMAL-POINT IS COMMA: DISPLAY shows numbers with a comma for the point.
    pub comma_is_point: bool,
    /// An item without a VALUE has X'00' in each byte, and `run.data-without-value` is only assumed: the fault which reads
    /// its bytes as a number says that X'00' is what such an item has (3021-3-602-50, p. 358).
    pub first_value_untold: bool,
    /// What becomes of the half byte which no digit of a packed item uses, where it is not zero. That of the first program counts for
    /// the run.
    pub unused_half: cobaltite_rules::of_dialect::UnusedHalf,
    /// Its data and literals are EBCDIC (`CHARSET"EBCDIC"` of Micro Focus); see
    /// [`cobaltite_runtime::charset`]. All programs of a run unit have the same.
    pub ebcdic: bool,
    /// The encoding in which the source was read (`--encoding`, or `encoding` of a project), as it
    /// was given, such as `Shift_JIS`; `None` for UTF-8. Literals have the bytes of their
    /// characters in it, so the names which they give, of programs, entry points, EXTERNAL data
    /// and methods, are those bytes read in it: see [`Program::name_of_bytes`]. With
    /// [`Program::ebcdic`] the literals are EBCDIC, and names are ASCII.
    pub source_encoding: Option<String>,
    /// Data which all programs with the same names for it share. Those of the
    /// program which contains it are first, in the same order.
    pub externals: Vec<External>,
    /// Its items, in the order of the source.
    pub data: Vec<Datum>,
    pub files: Vec<File>,
    /// Those of the communication module.
    pub communications: Vec<Communication>,
    /// For CICS, if the program has to go through its translator.
    pub cics: Option<CicsArea>,
    /// For each of `parameters`: the bytes from its start which the program reads through it, `(start, end)`; None
    /// where that cannot be told. If a caller passes the EIB or a field of it there, `CALL ... USING DFHEIBLK` or
    /// `USING EIBTRNID`, the fields of the EIB which these bytes cover, all of them for None, have to be told by the
    /// description of the input, as for the names of the EIB. Subscripts and reference modification stay within
    /// their item, as they are always checked. See `Lowerer::eib_parameters`.
    pub eib_parameters: Vec<Option<Vec<(u64, u64)>>>,
    /// Those of SQL, also of the other programs in the source.
    pub cursors: Vec<Cursor>,
    /// Where SQL statements tell how they ended.
    pub sql_area: SqlArea,
    /// Its own data, as it is when the program starts.
    pub memory: Vec<u8>,
    /// Where its records are in that, in this order. Each is a piece of storage of its own
    /// for pointers.
    pub records: Vec<Range<usize>>,
    /// The parts of the memory which are as at first in every call, and which each call has of
    /// its own: LOCAL-STORAGE, the item after RETURNING, the parameters of a method, and the
    /// copies for programs which a RECURSIVE program calls.
    pub local: Vec<Range<usize>>,
    /// The indexes of each call which the program can read before a call gave them a value (design/control-flow.md, "An index
    /// which was not SET in this call"): its address, its name and the place of one byte more of `Lifetime::Call`, which is 0
    /// until the call gives the index a value.
    pub unset_indexes: Vec<UnsetIndex>,
    /// [MF] The parts of the memory of an OBJECT or CLASS-OBJECT paragraph which all its objects
    /// share, not each object with its own copy: its WORKING-STORAGE with OOCTRL(-W), "restricted
    /// to the factory (class object) or instance object in which the section appears" (opmfdi of
    /// Server Express 4.0 SP2). They are in the memory of the paragraph itself.
    pub shared: Vec<Range<usize>>,
    /// What [`Operation::SaveFrame`] keeps: the locals of parameterized sections, and what
    /// their statements use; or how often a PERFORM with TIMES is still executed, see `count_frames`.
    pub frames: Vec<Vec<Range<usize>>>,
    /// Those of `frames` which keep the count of a PERFORM with TIMES whose range can come to it again: the count is
    /// that of each execution of the PERFORM (HRLHLHPDFB01).
    pub count_frames: Vec<usize>,
    /// The one of `frames` with the counts of all PERFORMs with TIMES, in a program with declaratives: while a GLOBAL one is
    /// executed for a program in this one, which is as a call of this one, the PERFORMs in it have counts of their own
    /// (measured with cobc 3.2: CTL-248 of design/cases/control-flow.tsv).
    pub declared_counts: Option<usize>,
    pub blocks: Vec<Block>,
    /// [MF] HOSTFD (HRCDRHCDIR8S): the file and position of each WRITE and REWRITE, whose implicit MOVE
    /// (FROM) and FILL (FDCLEAR) at that position reach the record area of that file, not as a use of it.
    pub hostfd_implicit: Vec<(Position, FileId)>,
    pub entry: BlockId,
    /// [MF] The entry points which its ENTRY statements set, in the order of the source.
    pub entries: Vec<Entry>,
    /// The names of the sections and paragraphs.
    pub procedures: Vec<String>,
    /// The first block of each of them, in their order.
    pub procedure_starts: Vec<BlockId>,
    /// Where the header of each of them is, in their order.
    pub procedure_positions: Vec<Position>,
    /// For each of them, whether it is a section, and the section which a paragraph is in.
    pub procedure_sections: Vec<(bool, Option<usize>)>,
    /// For each of them, whether it is a parameterized section.
    pub parameterized_sections: Vec<bool>,
    /// Its statements in the order of the source, also those which execute nothing, as CONTINUE.
    pub statements: Vec<Statement>,
    /// With [`Options::coverage`](crate::Options::coverage): what [`Operation::Count`] counts.
    pub probes: Vec<Probe>,
    /// With [`Options::coverage`](crate::Options::coverage): the decisions whose simple conditions are
    /// [`Condition::Observed`].
    pub decisions: Vec<Decision>,
    /// It uses EXCEPTION-STATUS or EXCEPTION-FILE.
    pub asks_exceptions: bool,
    /// For Micro Focus, the number of bytes of the system area, which is where a program
    /// without RETURNING gives back its value: those of an address (HRLHLHPDF804). `None` for
    /// others, or if the length of addresses is not known.
    pub system_area: Option<usize>,
    /// The bytes of its smallest pointer, those of ADDRESS OF its records included; 8 without one. It tells how many addresses
    /// there are (`cobaltite_runtime::pointer::Addresses::set_pointer_size`).
    pub pointer_size: usize,
    /// PERFORM-TYPE"OSVS", "RM" and those like them of Micro Focus, with which the end of a
    /// procedure comes back from any PERFORM which ends there, see [`cobaltite_runtime::performs`].
    /// `None` with PERFORM-TYPE"MF", and for others, where only the innermost one does.
    pub buckets: Option<cobaltite_runtime::performs::Buckets>,
    /// How a MOVE of characters to an item which starts within the source is made, for Micro Focus:
    /// `Some(true)` with BYTE-MODE-MOVE, one byte after the other, so that what was moved is moved
    /// again; `Some(false)` without it, when it ends the program, as several bytes are moved at once,
    /// how many depends on the system (HRCDRHCDIR8G). `None` for others, where the source is taken
    /// before it is moved.
    pub byte_moves: Option<bool>,
    /// [IBM] A MOVE of characters to an item which starts within them goes from left to right, one byte after the other, so that it
    /// fills the item with what is before it (APAR PI92022, "overlapping MOVE to initialize"). Other such MOVEs are the point URR061.
    pub fills_forward: bool,
    /// [GC] UNSTRING takes each piece from what the sender is then, and by what the delimiters are then, as measured with cobc 3.2, and not by what
    /// they were at the start.
    pub unstring_reads_again: bool,
    /// The special register RETURN-CODE.
    pub return_code: Place,
    /// It is the register of this program alone, or of this one and those in it: that of an outermost program, and [MF] of each
    /// contained one too. "A program's RETURN-CODE" is zero when "that program is first entered", and gets what a called program
    /// gives back (HRLHLHCLANU020, HRLHLHPDF804), and no page has it GLOBAL, as it has JSON-CODE. For IBM the contained programs
    /// share it (Enterprise COBOL 6.4 Language Reference, p. 24), and for GnuCOBOL (measured with cobc 3.2).
    pub own_return_code: bool,
    /// The special register SORT-RETURN, if the program uses it.
    pub sort_return: Option<Place>,
    /// The order of characters, if it is not that of their bytes. HIGH-VALUE and
    /// LOW-VALUE are already what they are by it.
    pub collation: Option<Rc<Collation>>,
    /// The places of its reports, which no item has.
    pub report_storage: ReportStorage,
    pub rules: Rules,
    /// The policy of the user for behaviour no manual settles, for the file of the program
    /// (docs/unspecified-behaviour.md): what the places which are reached while it runs ask
    /// [`cobaltite_rules::unspecified::Registry::decide`] with, as the class library does.
    pub unspecified: cobaltite_rules::unspecified::Policy,
    /// Whether the platform of its rules is Windows, or UNIX; `None` if it is not known.
    pub windows: Option<bool>,
    /// [MF] Compiled with NATIVE-FLOATING-POINT: its COMP-1 and COMP-2 are IEEE whatever MAINFRAME_FLOATING_POINT and
    /// the tuner mainframe_floating_point say (HRCDRHCDIRBD, HCOMCMFLTPS002). A run of programs which all have it is
    /// not refused for those (`configuration::start` of cobaltite-runtime).
    pub native_floating_point: bool,
    /// [MF] Compiled with COBFSTATCONV: the module which the environment variable COBFSTATCONV names would convert its file
    /// statuses (HRCDRHCDIR1W). A run with such a program is refused where the variable is set
    /// (`outside::refuse_status_converter` of cobaltite-runtime).
    pub converts_file_status: bool,
    /// [MF] Which run-time system reads the run-time configuration file, by the version of the syntax: where it is
    /// without COBCONFIG (`configuration::Edition` of cobaltite-runtime).
    pub configuration_edition: cobaltite_runtime::configuration::Edition,
    /// For Pro*COBOL: the options of its precompiler, which tell what the SQLLIB routines do
    /// (Pro*COBOL Programmer's Guide 10.2, chapter 14).
    pub oracle: Option<cobaltite_rules::oracle::OracleOptions>,
    /// The storage which can have undefined bytes, see [`undefined::watched`].
    pub watched: Vec<(Area, Range<usize>)>,
    /// [MF] The bytes of the LOCAL-STORAGE SECTION which no VALUE gives a value: undefined in each activation until something is stored there.
    pub unset: Vec<Range<usize>>,
    /// [MF] Where each operation and the end of each block use bytes of `unset`, for `run` ([`undefined::unset_uses`]).
    pub unset_uses: Vec<undefined::UnsetUses>,
    /// Whether MOVE carries the marks of undefined bytes, see [`undefined::carries_marks`].
    pub carries_undefined: bool,
    /// The records of its own storage which other programs use too: GLOBAL ones, and EXTERNAL ones
    /// if they are there. A MOVE does not carry marks into them, see [`undefined::carries`].
    pub global_storage: Vec<Range<usize>>,
    /// [IBM, MF] The records of its own storage which a statement gives away, so that a parameter or an item at an address can be one of them:
    /// for [`shared::keep_possible`] alone.
    pub given_storage: Vec<Range<usize>>,
    /// Whether a statement of it takes or sets the address of a LINKAGE item, see
    /// [`undefined::refused_calls`].
    pub addresses_linkage: bool,
    /// [MF] The relative files whose RELATIVE KEY is followed after READ NEXT or PREVIOUS came to a locked record, see
    /// [`undefined::followed_numbers`].
    pub followed_numbers: Vec<FileId>,
    /// [MF] How the names of files are mapped which the routines of the library get.
    pub name_mapping: cobaltite_runtime::files::Mapping,
    /// [MF] The blocks whose CALL is one of a routine for byte-stream files, by a literal which no program has
    /// ([`library::follow_statuses`]).
    pub byte_file_calls: Vec<BlockId>,
    /// [MF] The run can have such a CALL: what a status of it does not tell is followed in RETURN-CODE
    /// ([`library::follow_statuses`]).
    pub follows_statuses: bool,
    /// The points of behaviour no manual settles which the policy accepted when the program was lowered,
    /// each with its warning (docs/unspecified-behaviour.md): those of run-time rules without a value.
    pub unspecified_notices: Vec<cobaltite_rules::unspecified::Notice>,
    /// What counts only for a run which starts with this program.
    pub as_first: AsFirst,
    /// It gives a COMP-1 or COMP-2 item a number as MOVE does, so it depends on the rule `run.moved-floats`.
    pub moves_floats: bool,
    /// The run-time rules which it uses in a part that no page settles: `run.program-names`, `run.byte-order`, `run.display-comp-5` and
    /// `run.display-numbers`. If such a rule is only assumed, that is told of the program; see `Lowerer::uses_unsettled`.
    pub unsettled: std::collections::BTreeSet<&'static str>,
    /// [MF] It is the test suite which `cobaltite test` runs: the test runner calls it and its entry points, so it starts no run, and
    /// what it gives back is for the runner, which gets it as the RETURN-CODE of a program whose CALL has no GIVING (HRLHLHPDF804,
    /// GUID-338FFB06).
    pub is_suite: bool,
    /// [MF] What the manual has the compiler report as an error and tells the result of, so that the program is executed: a
    /// text literal which is no integer, moved to a number (HRLHLHPDFA02).
    pub reported: Vec<Error>,
}

/// What only a run which starts with the program meets, known before it: the status of the run from an item after GIVING
/// or RETURNING of GOBACK, or of EXIT PROGRAM with EXITPROGRAM"GOBACK" ([MF] HRLHLHPDFC06). For a program which is
/// called it does not count.
#[derive(Clone, Debug, Default)]
pub struct AsFirst {
    /// Why such a run is refused, before anything is executed.
    pub refused: Vec<Error>,
    /// The points which the policy accepted for it, with their warnings.
    pub notices: Vec<cobaltite_rules::unspecified::Notice>,
}

/// [MF] An entry point which an ENTRY statement sets, another way into the program which is called
/// (HRLHLHPDF902 of Visual COBOL 11.0).
#[derive(Debug)]
pub struct Entry {
    /// As CALL finds it, as [`Program::name`].
    pub name: String,
    /// The next executable statement after the ENTRY statement (HRLHLHPDF902).
    pub start: BlockId,
    /// What happens when control reaches the ENTRY statement from the statement before it.
    pub reached: String,
    /// The names after its USING.
    pub takes: Takes,
}

/// Whether a value is the index itself or a sum or difference which begins with it: it does not give the index a value (T1350).
pub fn value_begins_with(to: &Place, value: &Expression) -> bool {
    let is_it = |p: &Place| p.item.is_none() && p.area == to.area && p.address == to.address;
    match value {
        Expression::Item(p) => is_it(p),
        Expression::Binary { operator: Operator::Add | Operator::Subtract, left, .. } => value_begins_with(to, left),
        _ => false,
    }
}

impl Program {
    /// The record of [`Program::based`] at whose pointer this one is, if any.
    pub fn based_with(&self, record: cobaltite_semantics::ItemId) -> Option<&Based> {
        self.based.iter().find(|b| b.has(record))
    }

    /// The characters of a name in these bytes, read in [`Program::source_encoding`]: the name of a
    /// program which CALL or CANCEL gives at run time, of a file, of a method. A literal has the
    /// bytes of its characters in that encoding, and so has an item to which one was moved; bytes of
    /// EBCDIC data are made ASCII before this. Bytes which are no character of the encoding are an
    /// error, "bytes X'81FD' at offset 2 are no character of Shift_JIS", never U+FFFD, as a name
    /// with U+FFFD would find another program or file, or none.
    pub fn name_of_bytes(&self, bytes: &[u8]) -> std::result::Result<String, String> {
        cobaltite_core::util::decode_strict_with(bytes, self.source_encoding.as_deref())
    }

    /// The name of a program in these bytes, as [`Program::name_of_bytes`], or the number of a routine of the library,
    /// `X"91"` (`cobaltite_rules::libraries::called_name`), without the spaces and NULs around it.
    pub fn called_name(&self, bytes: &[u8]) -> std::result::Result<String, String> {
        let name = cobaltite_rules::libraries::called_name(bytes, self.library, |b| self.name_of_bytes(b))?;
        Ok(name.trim_matches([' ', '\0']).to_string())
    }

    /// [MF] The value of STICKY-LINKAGE with which a parameter which a call does not pass can keep the link of the call
    /// before (HRCDRHCDIR6S): "2", or "1" if the program has an ENTRY statement.
    pub fn keeps_links(&self) -> Option<&'static str> {
        let has = |f: fn(&Based) -> bool| self.based.iter().any(f);
        has(|b| b.kept).then_some("2").or(has(|b| b.kept_at_entry).then_some("1"))
    }

    /// [MF] Whether a record which is longer than parameter `n` redefines it: how much storage a CHAIN gives it is then known only when that is
    /// executed ([`moved::Value::storage`]).
    pub fn is_under_longer_record(&self, n: usize) -> bool {
        let own = self.parameter_places.get(n).and_then(|p| p.as_ref()).map(|p| p.place.size);
        self.chain_parameter_size(n).zip(own).is_some_and(|(longest, own)| longest > own)
    }

    /// [MF] For CHAIN (D1): how many bytes parameter `n` can have in the new run unit. That is [`Program::parameter_sizes`], or
    /// for a parameter in WORKING-STORAGE or the FILE SECTION ([`Program::copied_parameters`]) the size of its place.
    pub fn chain_parameter_size(&self, n: usize) -> Option<usize> {
        self.parameter_sizes.get(n).copied().flatten().or_else(|| {
            self.copied_parameters
                .iter()
                .any(|c| c.number == n)
                .then(|| self.parameter_places.get(n).and_then(|p| p.as_ref()).map(|p| p.place.size))
                .flatten()
        })
    }

    /// The name of parameter `n`, which can be the one of RETURNING, see [`Program::returning_storage`].
    pub fn parameter_name(&self, n: usize) -> &str {
        let of_entry = n.checked_sub(self.parameters.len() + 1).and_then(|k| self.entry_parameters.get(k)).map(|p| &p.name);
        self.parameters.get(n).or(of_entry).or(self.returning.as_ref().map(|r| &r.name)).map_or("", String::as_str)
    }

    /// Whether what is at this address of its memory is one of [`Program::local`]: each call
    /// has it of its own, also one before the program came back.
    pub fn is_local(&self, address: usize) -> bool {
        self.local.iter().any(|r| r.contains(&address))
    }

    /// The storage which a call has of its own: from the first to the last byte of [`Program::local`].
    pub fn own_span(&self) -> Range<usize> {
        let start = self.local.iter().map(|r| r.start).min().unwrap_or(0);
        let end = self.local.iter().map(|r| r.end).max().unwrap_or(0);
        start..end
    }

    /// The byte of [`UnsetIndex::flag`] at `address` of the program itself.
    pub fn unset_index_at(&self, address: usize) -> Option<&UnsetIndex> {
        self.unset_indexes.iter().find(|u| u.address == address)
    }

    /// The byte which says whether the index at `address` was SET in this call, if the index is looked at.
    pub fn unset_flag_at(&self, address: usize) -> Option<usize> {
        self.unset_index_at(address).map(|u| u.flag)
    }

    /// Whether `address` is the byte which says whether an index was SET in this call.
    pub fn is_unset_flag(&self, address: usize) -> bool {
        self.unset_indexes.iter().any(|u| u.flag == address)
    }

    /// Whether what is at this address of its memory is one of [`Program::shared`].
    pub fn is_shared(&self, address: usize) -> bool {
        self.shared.iter().any(|r| r.contains(&address))
    }
}

/// An EXTERNAL record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct External {
    /// For messages; of a file or of storage made here, also what it is found by.
    pub name: String,
    /// The external name of a record: the literal of AS or BY as it is written, or the name of the record in capitals.
    pub external_name: String,
    pub size: usize,
    /// It is that of the EXTERNAL file with this name.
    pub of_file: bool,
    /// What each of its bytes has when the first program of the run makes it, see `first_of_external` in `lower.rs`.
    pub first: u8,
    /// Where it has the bytes 0 of null instead, and how many: its object references.
    pub nulls: Vec<(usize, usize)>,
}

/// A file.
#[derive(Clone, Debug)]
pub struct File {
    pub name: String,
    /// As it is written in SELECT.
    pub written: String,
    /// It is that of a program around this one: how many programs further out,
    /// and which of its files.
    pub outer: Option<(usize, FileId)>,
    /// It is the same file in all programs which have an EXTERNAL one with this
    /// name, as it is written in SELECT.
    pub external: Option<String>,
    /// OPTIONAL: it does not have to be there.
    pub is_optional: bool,
    /// NOT OPTIONAL: it has to be there, also where [`MissingForUpdate::Created`](cobaltite_rules::MissingForUpdate) would have it made.
    pub is_not_optional: bool,
    /// What it is assigned to: a text, or an item which has it.
    pub assigned: Operand,
    /// [MF] DISK FROM: the name which counts while the item in `assigned` is all spaces, that after SELECT (HRLHLHPDF209).
    pub if_blank: Option<Vec<u8>>,
    /// How its records are kept one after the other.
    pub organization: Organization,
    /// What a WRITE without ADVANCING does if another one of the file has it, by the description of the file alone, before
    /// ADVANCING changes the organization. For an EXTERNAL file see [`externals::agreed`].
    pub plain_write: PlainRecord,
    /// If it is indexed or relative.
    pub keyed: Option<Keyed>,
    /// It is the work file of SORT or MERGE.
    pub is_for_sort: bool,
    /// [MF] HOSTFD (HRCDRHCDIR8S): its record area is there only while the file is open, not for EXTERNAL and SORT
    /// files and those of SAME RECORD AREA. See [`crate::hostfd`].
    pub area_while_open: bool,
    /// Where records are read to, with the length of the longest.
    pub record: Place,
    /// SAME RECORD AREA: there is another file with its records at this place.
    pub shares_record: bool,
    /// The length of the shortest. A record of the program can have less: if all
    /// have this length, what comes after it in the area belongs to it as well.
    pub smallest: usize,
    /// Gets the length of a record, and gives it.
    pub length: Option<Place>,
    /// Gets the length of a record which was read, for INTO. Only where the rest of the area is kept or
    /// undefined, see [`Rules::rest_of_area`], or where it is cleared and INTO is a group move by RECORD VARYING,
    /// which sends no more than was read; not for the files of SORT.
    pub length_read: Option<Place>,
    /// [MF] RDW (HRCDRHCDIR95): the first two of the four bytes before the record area, which get the length of a record which
    /// was read and four more, for a sequential file with records of varying length.
    pub record_word: Option<Place>,
    pub status: Option<Place>,
    pub linage: Option<Linage>,
    /// REPORT: only reports are written to it, by [`Operation::Print`].
    pub has_reports: bool,
    /// NOADV of IBM: if it is written with ADVANCING, the first byte of each record
    /// is for the control character of the printer, and not printed.
    pub has_control_byte: bool,
    /// RM-FILE-ERRORS of Micro Focus: see `stops_despite_status` in cobaltite-runtime.
    pub rm_file_errors: u8,
    /// [MF] FILETYPE"21", which DIALECT"RM" sets: the program gets the file statuses of RM/COBOL (BKCGCGRMSCS003), see `rm_statuses` in
    /// cobaltite-runtime.
    pub rm_statuses: bool,
    /// [MF] Some statement opens it, for the check of the file handler configuration file when the run starts.
    pub is_opened: bool,
    /// AUTOLOCK or FILESHARE of Micro Focus (HRCDRHCDIR1F, HRCDRHCDIR36), LOCKING with MS (HRLHLHDMSO01U913), or LOCK MODE and SHARING
    /// (HRLHLHPDF209), see `one_path` in cobaltite-runtime.
    pub shares_file: Option<cobaltite_runtime::one_path::Shares>,
    /// [MF] How a file which is not line sequential locks its records, in the versions which have the files of one run unit see that (HRFLRHEXFH1W); see
    /// `record_locks` in cobaltite-runtime.
    pub record_locks: Option<cobaltite_runtime::record_locks::RecordLocks>,
    /// [MF] WRITETHROUGH (HRCDRHCDIR7D): each change is on the disk before its statement has ended.
    pub writes_through: bool,
    /// Whether the platform of the rules is Windows, or UNIX; `None` if they do not tell it. LINE SEQUENTIAL files of
    /// Micro Focus end their lines by it (BKFHFHORGSS005), see `FileRules::windows` in cobaltite-runtime.
    pub windows: Option<bool>,
    /// How environment variables map the name it is assigned to, by the rule run.files.variable-contents; see
    /// `assigned_path` in cobaltite-runtime.
    pub mapping: cobaltite_runtime::files::Mapping,
    /// For a sequential file whose records have different lengths: those of records
    /// which READ takes without telling that the length is wrong, by VLR of IBM.
    /// `None`: those which fit the area.
    pub fits: Option<(usize, usize)>,
    /// Those which can be for it. The first one for its mode is taken.
    pub declaratives: Vec<Declarative>,
    /// [MF] It is that of INDD or OUTDD, which the source does not describe: it has no SELECT, and comes after the files which have one.
    pub by_directive: bool,
    /// [MF] Of such a file: what does not fit into a record is dropped (`run.files.longer-in-indd-outdd`).
    pub cuts_longer: bool,
}

/// [MF] The characters in a line of the file of OUTDD, where the directive does not tell them (HRCDRHCDIR4Z).
pub(crate) const OUTPUT_LINE: usize = 132;
/// [MF] The length of the records of OUTDD in the dialects of the mainframe (HRCDRHCDIR4Z).
pub(crate) const CONTROLLED: usize = 121;

/// LINAGE: what can be written on a page, all numbers of lines.
#[derive(Clone, Debug)]
pub struct Linage {
    pub lines: Expression,
    /// Where the footing starts.
    pub footing: Option<Expression>,
    pub top: Expression,
    pub bottom: Expression,
    /// LINAGE-COUNTER
    pub counter: Place,
}

/// USE AFTER ERROR: what is performed if there is an error for which the
/// statement has no phrase.
#[derive(Clone, Debug)]
pub struct Declarative {
    /// How the file has to be opened for it. `None` if this does not matter.
    pub mode: Option<OpenMode>,
    /// How many programs further out it is, if it is GLOBAL.
    pub outer: usize,
    pub first: BlockId,
    pub last: ProcedureId,
}

#[derive(Clone, Debug)]
pub struct Keyed {
    pub access: Access,
    /// RECORD KEY, and then those of ALTERNATE RECORD KEY. None if the file is
    /// relative.
    pub keys: Vec<Key>,
    /// [MF] For each of them, the name of a split key (HRLHLHPDF209).
    pub split_names: Vec<Option<String>>,
    /// RELATIVE KEY
    pub number: Option<Place>,
    /// KEYCHECK of Micro Focus, the default: keys of an indexed file which do not match those of the file give 39 at
    /// OPEN. With NOKEYCHECK such an OPEN is refused when it happens (HRCDRHCDIR3Z), see
    /// [`Settings::checks_keys`](cobaltite_rules::options::Settings::checks_keys).
    pub checks_keys: bool,
    /// [MF] KEYCHECK was written: a file which does not tell its keys is told then.
    pub asks_for_key_check: bool,
    /// [MF] IDXFORMAT, if it is given, for an indexed file (HRCDRHCDIR3N); see
    /// [`Settings::index_format`](cobaltite_rules::options::Settings::index_format). With "0" or "8" the format of the
    /// file handler configuration file does not count for it (HRFLRHEXFH15); with "21" an OPEN of it warns; with another value it is
    /// refused where it is (`Lowerer::open` and SORT and MERGE with USING and GIVING).
    pub index_format: Option<u8>,
    /// Some statement opens it: OPEN, or SORT or MERGE with USING or GIVING. The run is refused when it starts if
    /// the file handler configuration file has a format of indexed files which is not done here (HRFLRHEXFH15;
    /// `cobaltite_runtime::handler`).
    pub is_opened: bool,
    /// [MF] The run-time system of the program: COBOL 3.2 and level 10 alone check the keys of an indexed file at OPEN
    /// only with the run-time tunable isam_open_key_check TRUE (BB243390046.15153/19), see
    /// `cobaltite_runtime::connection::KeyedShape::unchecked`.
    pub edition: cobaltite_runtime::configuration::Edition,
    /// [MF] What its IDXFORMAT is against that of the file handler configuration file, and what KEYCHECK=ON of that file is for it, by the release.
    pub against_handler: cobaltite_runtime::handler::Directive,
    pub key_check_of_handler: cobaltite_runtime::handler::KeyCheck,
    /// [MF] What NOKEYCHECK does with a file which has the record of its keys, by the release.
    pub unchecked_as: cobaltite_runtime::keyed::UncheckedKeys,
}

/// How READ finds a record: by one of [`Keyed::keys`] for a key.
pub use cobaltite_runtime::connection::Reading;

/// A key of SORT: a part of the record, or of an occurrence.
pub use cobaltite_runtime::sorting::SortKey;

/// [MF] What Java and compiled code say when they refuse a program with [`Block::spaces_zero`].
pub const SPACES_ZERO: &str = "SPZERO of Micro Focus, by which statements take spaces in numeric items of USAGE DISPLAY as zeros (HRCDRHCDIR64), which only the interpreter does";

/// Operations which are executed one after the other.
#[derive(Debug)]
pub struct Block {
    pub operations: Vec<(Operation, Position)>,
    pub end: End,
    /// Of the statement which `end` comes from.
    pub end_position: Position,
    /// The number of the section it is in, if that is an independent segment and
    /// has to be renewed, see [`Rules::renews_segments`].
    pub segment: Option<u8>,
    /// [MF] Its statements were compiled with SPZERO: a space in a numeric item of USAGE DISPLAY whose value they use is
    /// the digit 0 (HRCDRHCDIR64), see `cobaltite_runtime::set_spaces_zero`. Blocks are split where it changes.
    pub spaces_zero: bool,
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Operation {
    /// Coverage: one more for the probe of [`Program::probes`] with this index. Only with
    /// [`Options::coverage`](crate::Options::coverage).
    Count(usize),
    /// The source is evaluated once, and each target right before it is set.
    Move { from: Operand, to: Vec<Place> },
    /// Evaluates `value`, and then sets the targets in turn. Tells whether
    /// there was a size error, see [`Condition::Failed`].
    Compute {
        value: Expression,
        stores: Vec<Store>,
        /// On a size error targets keep their values. Otherwise they lose
        /// their first digits, and division by zero ends the program.
        checked: bool,
        /// It is one of several of the same statement, and fails if one of those
        /// before it has, see [`Condition::Failed`].
        continues: bool,
        /// [MF] Without `checked`: which targets end the program instead of being set when there is a size
        /// error, as their value would be undefined. [`Unchecked::CUT`] for the other dialects, and for
        /// what is not an arithmetic statement.
        unchecked: Unchecked,
    },
    /// DIVIDE with REMAINDER.
    Divide {
        dividend: Expression,
        divisor: Expression,
        quotient: Store,
        remainder: Place,
        /// The remainder is computed with the quotient as its item has it, see
        /// [`Remainder::StoredQuotient`](cobaltite_rules::Remainder::StoredQuotient). [MF] REMAINDER can be between two statements ("$SET:
        /// 任意", HRCDRHCDIR96), so it is not asked of the rules of the program.
        of_stored: bool,
        checked: bool,
        unchecked: Unchecked,
    },
    /// Goes to the standard input for a line, or gets the date or time.
    Accept { to: Place, from: Input },
    /// With `file` it writes to that of OUTDD, as many characters in a record as the number tells ([MF], HRCDRHCDIR4Z).
    Display { items: Vec<Operand>, newline: bool, to_errors: bool, file: Option<(FileId, usize)> },
    /// STOP with a literal: displays it, and waits for the operator.
    Pause { text: Operand },
    /// Sets the FILE STATUS, and frees the locks for records of Micro Focus. With `open_needed` (Micro Focus) a file which is not
    /// open ends the run, as the page of UNLOCK (HRLHLHPDFC0A) only says that it has to be open.
    Unlock { file: FileId, open_needed: bool },
    /// [MF] COMMIT and ROLLBACK: no file of the run unit has a record locked any more (HRLHLHPDF808, HRLHLHPDFB06).
    FreeRecordLocks,
    /// SET LAST EXCEPTION TO OFF.
    ForgetException,
    /// Ends the run if the number of occurrences of the table `name` is none which it can have. For statements which need
    /// it for something else than the length of a place: SEARCH, and INITIALIZE of all occurrences.
    CheckOccurrences { cut: Cut, name: String },
    /// Sets one of the switches, which all programs share.
    Switch { number: u8, on: bool },
    /// SET for an object reference, to the object of another one or to none. With a class the
    /// object has to be one of that class, or of one which inherits from it.
    /// [MF] `returned`: no SET, but the check of the reference after RETURNING of a CALL or INVOKE which came back, whose
    /// `from` is `to` (HRLHLHPDF620S008). The item is where the CALL or INVOKE put it, whatever its subscripts are now. It is
    /// not made for a class which is not in the run, as one of the class library.
    SetObject { to: Place, from: Option<Place>, class: Option<String>, returned: bool },
    /// [MF] SET for an object reference, to the class object of a class, which the data item of
    /// its name in CLASS-CONTROL refers to (5.1.2 of "OO Programming with Object COBOL"). The
    /// class is the file which names it at run time.
    SetClass { to: Place, class: String },
    /// SET for pointers. The address is found once, before.
    Point { to: Vec<Place>, at: Address },
    /// SET ... UP BY for a pointer, also for DOWN. What `by` has after the point is cut off.
    PointBy { pointer: Place, by: Expression },
    /// ALLOCATE: so many bytes, rounded up. All are zero, then `first` is moved to them, or
    /// `pieces` are put at these offsets. The pointers get the address, or NULL if there is
    /// no room.
    Allocate { size: Expression, first: Option<Operand>, pieces: Vec<(usize, Vec<u8>)>, to: Vec<Place> },
    /// FREE, which makes the pointer NULL.
    Free { pointer: Place },
    /// INITIALIZE: puts constant bytes at these offsets.
    Fill { to: Place, pieces: Vec<(usize, Vec<u8>)> },
    /// STRING. Each item is taken up to its delimiter, or all of it. Fails on
    /// an overflow.
    String { items: Vec<(Operand, Option<Operand>)>, into: Place, pointer: Option<Place> },
    /// UNSTRING. Fails on an overflow.
    Unstring {
        /// An item, or [MF] a function.
        from: Operand,
        /// With ALL or not.
        delimiters: Vec<(Operand, bool)>,
        into: Vec<Field>,
        pointer: Option<Place>,
        tally: Option<Place>,
    },
    /// INSPECT TALLYING: adds to a counter for each phrase. The item only sends, so it can be a function.
    Tally { item: Operand, phrases: Vec<(Phrase, Place)> },
    /// INSPECT REPLACING
    Replace { item: Place, phrases: Vec<(Phrase, Operand)> },
    /// INSPECT CONVERTING
    Convert { item: Place, from: Operand, to: Operand, region: Region },
    /// ALTER: where the GO TO in a paragraph goes from now on.
    /// See also [`Block::segment`].
    Alter { paragraph: ProcedureId, to: BlockId },
    /// `no_rewind`: the FILE STATUS tells that it is not a tape.
    /// `locking`: that of the OPEN itself, of Micro Focus: LOCKING with MS, SHARING or WITH LOCK. `reversed`: the last record is read first.
    Open { file: FileId, mode: OpenMode, no_rewind: bool, locking: Option<cobaltite_runtime::one_path::Locking>, reversed: bool },
    Close { file: FileId, how: Closing },
    /// [MF] DELETE FILE: removes the file itself.
    DeleteFile { file: FileId },
    /// Fails at the end of the file, or if there is no such record. `handled`:
    /// there is a phrase for it, AT END or INVALID KEY; so in what follows. `lock`: the phrase for locks, of Micro Focus, and whether RETRYLOCK
    /// has it wait.
    /// `is_named`: KEY names the key.
    Read { file: FileId, by: Reading, handled: bool, lock: cobaltite_runtime::record_locks::ReadLocking, is_named: bool },
    /// `before`: advances after the line is written, not before.
    Write { file: FileId, record: Place, advance: Option<Advance>, before: bool, handled: bool },
    /// For a report: goes so many lines on from the one which was printed last,
    /// and prints the text there. Without one the lines stay empty, which is only
    /// by the rule [`Rules::report_pages_are_lines`].
    Print { file: FileId, lines: Expression, text: Option<Place> },
    /// For a report: goes to the next page of the printer. With `starts` only if
    /// something was printed before.
    PrintPage { file: FileId, starts: bool },
    /// Before everything which a statement does: the operands of each pair must not share a byte, unless the pair allows it. Else it is
    /// the point URR061. `statement` is its word.
    Shares { statement: String, pairs: Vec<shared::Pair> },
    /// Ends the program with an error.
    Fail(String),
    /// Before a PERFORM of a parameterized section: keeps what this one of
    /// [`Program::frames`] has, as the section can perform itself.
    SaveFrame(usize),
    /// After it: gives back what the last SaveFrame of the same frame kept.
    RestoreFrame(usize),
    Rewrite { file: FileId, record: Place, handled: bool },
    Delete { file: FileId, handled: bool },
    /// Compares the first `length` bytes of a key.
    /// `is_named`: it has KEY. `size`: of Micro Focus, WITH SIZE, how many of these bytes are compared.
    Start { file: FileId, key: usize, length: usize, size: Option<Expression>, relation: Start, handled: bool, is_named: bool },
    /// SORT and MERGE: from here on records can be added to the work file.
    /// `after` is where the program goes on after the statement.
    SortBegin { file: FileId, after: BlockId },
    /// USING: opens the file `from`, adds its records, and closes it. With
    /// `merges` for MERGE, they have to be in order.
    SortUsing { file: FileId, from: FileId, merges: Option<Rc<[SortKey]>> },
    /// All records are there, and can be returned.
    SortRecords { file: FileId, keys: Rc<[SortKey]> },
    /// GIVING: writes all records to the file `to`.
    SortGiving { file: FileId, to: FileId, is_merge: bool },
    /// [MF] After a declarative which SortUsing or SortGiving needed for this file: ends what is done with the file, or
    /// refuses to go on. It can need the declarative again.
    SortDeclared { file: FileId, is_merge: bool },
    SortEnd { file: FileId },
    /// SORT for a table: puts its occurrences in order, each of which has
    /// `stride` bytes. The keys are parts of an occurrence.
    SortTable { table: Place, stride: usize, keys: Rc<[SortKey]> },
    Release { file: FileId, record: Place },
    /// Fails if there are no more records.
    Return { file: FileId },
    /// The next call of these programs starts them anew.
    Cancel { programs: Vec<Operand> },
    /// RECEIVE, for this one of [`Program::communications`]; so in what follows.
    /// Fails if there is no message. `waits`: it goes on only when there is one.
    Receive { cd: usize, into: Place, segment: bool, waits: bool },
    /// SEND. Without `advance` it is as if AFTER ADVANCING 1 LINE was there.
    Send { cd: usize, from: Option<Place>, end: Ending, advance: Option<Advance>, before: bool, replacing: bool },
    Purge { cd: usize },
    /// ENABLE and DISABLE, with a key of characters.
    SwitchPaths { cd: usize, on: bool, paths: PathKind, key: Operand },
    /// ACCEPT MESSAGE COUNT
    MessageCount { cd: usize },
    /// DISPLAY on the screen: for each operand.
    DisplayOnScreen(Vec<Showing>),
    /// ACCEPT on the screen. Fails if it was not ended in the usual way.
    AcceptOnScreen(Box<ScreenForm>),
    CallForScreen(ScreenCall),
    /// For the command line and the environment.
    Outside(Outside),
    /// XML and JSON.
    Markup(Box<Markup>),
    /// EXEC SQL. Sets [`Program::sql_area`].
    Sql(Box<Sql>),
}

/// What UNSTRING puts a piece of the text into.
#[derive(Debug)]
pub struct Field {
    pub to: Place,
    pub delimiter: Option<Place>,
    pub count: Option<Place>,
}

/// What INSPECT looks for.
#[derive(Debug)]
pub struct Phrase {
    pub search: Search,
    /// `None` for CHARACTERS.
    pub pattern: Option<Operand>,
    pub region: Region,
}

/// BEFORE and AFTER
#[derive(Debug, Default)]
pub struct Region {
    pub before: Option<Operand>,
    pub after: Option<Operand>,
}

#[derive(Debug)]
pub enum Advance {
    Page,
    Lines(Expression),
}

#[derive(Clone, Debug)]
pub struct Store {
    pub to: Place,
    pub rounded: bool,
    /// If not simply the value: has [`Expression::Value`] in it.
    pub with: Option<Expression>,
    /// [HI] It is a target of an arithmetic statement, and the program looks at its bytes, so that whether zero has a minus sign is
    /// asked when it is stored (URR071): see [`looked_at`].
    pub asks_sign_of_zero: bool,
}

impl Store {
    /// The bits for this target, from those `of` the statement.
    pub fn unchecked(&self, of: Unchecked) -> Unchecked {
        let mut bits = of.bits() | if self.asks_sign_of_zero { Unchecked::SIGN_OF_ZERO } else { 0 };
        if bits & Unchecked::ADDS_SMALL_PACKED != 0 {
            bits &= !Unchecked::ADDS_SMALL_PACKED;
            if matches!(&*self.to.kind, Kind::Number(n) if matches!(n.repr, cobaltite_runtime::Repr::Packed | cobaltite_runtime::Repr::UnsignedPacked)) {
                bits |= Unchecked::ADDS_SMALL;
            }
        }
        Unchecked::new(bits)
    }
}

pub use cobaltite_runtime::connection::Closing;
pub use cobaltite_runtime::statements::Unchecked;

/// Where control goes at the end of a block.
#[derive(Clone, Debug)]
pub enum End {
    Jump(BlockId),
    Branch { condition: Condition, yes: BlockId, no: BlockId },
    /// A GO TO which ALTER can change: to where the last [`Operation::Alter`] for
    /// the paragraph says. Without one, goes to `otherwise`.
    Altered { paragraph: ProcedureId, otherwise: BlockId },
    /// GO TO ... DEPENDING ON: to the first target for 1.
    Switch { on: Expression, targets: Vec<BlockId>, otherwise: BlockId },
    /// Goes to `first`, and to `then` from the end of the procedure `last`.
    /// `again`: it can be executed within itself, as a parameterized section can perform
    /// itself, and any procedure with `run.performs-left` which says so; so what is active is not left by it.
    Perform { first: BlockId, last: ProcedureId, then: BlockId, again: bool },
    /// USE FOR DEBUGGING: puts the occurrence numbers into these places, and goes to
    /// `first`, and to `then` from the end of the section `last`. After that the
    /// conditions about the last operation are what they were.
    Debug { first: BlockId, last: ProcedureId, then: BlockId, subscripts: Vec<(Place, Expression)> },
    /// The end of a section or paragraph: back to where it was performed
    /// from, or on to what follows it.
    Return { procedure: ProcedureId, next: BlockId },
    /// After an operation with a file: if that failed, in a way for which the
    /// statement has no phrase, and there is one of [`File::declaratives`] for
    /// it, performs that, and goes to `then`. If not, goes to `otherwise`.
    Declare { file: FileId, then: BlockId, otherwise: BlockId },
    /// After RELEASE and RETURN: goes to `next`, or if there is 16 in
    /// SORT-RETURN, ends the SORT and goes on after it. [MF] `implied`: after a file of USING or GIVING, if the 16 was found
    /// at a RELEASE or RETURN which the SORT did itself.
    StopSort { file: FileId, implied: bool, next: BlockId },
    /// XML PARSE: performs the processing procedure for the next event, and comes back
    /// here. At the end of the document goes on elsewhere; failed if there was an
    /// exception.
    XmlEvent(Rc<ParseXml>),
    /// Goes to `then` when the program comes back, and to `otherwise` if it
    /// cannot be called. Without that it is an error. `convention`: [MF] see [`returning_first`].
    Call { program: Operand, arguments: Vec<Argument>, returning: Option<Returning>, convention: Convention, then: BlockId, otherwise: Option<BlockId>, letters: Option<Box<CallLetters>> },
    /// [MF] CHAIN: passes control to another program as the main program of a new run unit, without return. The values of
    /// `arguments` are moved into the storage of the new run unit, and every program of the run is cancelled first. A target
    /// which is not found goes to `otherwise` if it is there, and ends the run otherwise (HRLHLHPDF806).
    /// `moves`: how MOVE takes them.
    Chain { program: Operand, arguments: Vec<Argument>, moves: Box<ChainMoves>, otherwise: Option<BlockId> },
    /// [MF] A reference to a function of the user ([`Unit::Function`], by its name): goes to `then` when the function comes back, whose
    /// returning item is `result`. An end of its own, as nothing of what a CALL can reach, as a library or a name in an item, is for it
    /// (HRLHLHCLANU045F004).
    Activate { function: String, arguments: Vec<Argument>, result: Place, then: BlockId },
    /// EXEC CICS. Goes to `then` if it does not go elsewhere.
    Cics { command: Box<Cics>, then: BlockId },
    /// EXEC DLI. Goes to `then` if it does not go elsewhere.
    Dli { command: Box<Dli>, then: BlockId },
    /// INVOKE of a method, or NEW.
    Invoke(Box<Invoke>),
    /// Back to the program which called this one. A main program stops, or
    /// with `or` goes there. With `given`, GIVING of GOBACK or EXIT PROGRAM of Micro
    /// Focus, that is what is in the system area, and not the RETURN-CODE of the
    /// program, which it does not change (HRLHLHPDF907). Its kind is the type and usage
    /// which it has for the program which called (HRLHLHPDF804).
    Leave { or: Option<BlockId>, given: Option<Place> },
    /// Ends all programs. With `given`, GIVING of STOP RUN of Micro Focus, the system gets that system area,
    /// and not the RETURN-CODE (HRLHLHPDFC06).
    Stop { given: Option<Place> },
}

/// The second name which a CALL has by its call prototype, if names without quotation marks are in capitals.
pub fn second_name(letters: &Option<Box<CallLetters>>) -> Option<&InCapitals> {
    letters.as_ref()?.name_in_capitals.as_ref()
}

/// [MF] What a CALL has for the two readings of a name without quotation marks with CASE (`cobaltite_runtime::letters`).
#[derive(Clone, Debug)]
pub struct CallLetters {
    /// The second name of what is called: that of a program prototype.
    pub name_in_capitals: Option<InCapitals>,
    /// The call prototype has the name of the CALL by this reading alone, and the CALL is another one without it.
    pub prototype: Option<CallPrototype>,
}

/// The names of such a prototype.
#[derive(Clone, Debug)]
pub struct CallPrototype {
    pub counts: cobaltite_runtime::letters::Reading,
    pub name: String,
    pub in_capitals: InCapitals,
}

/// RETURNING in a CALL. RETURN-CODE is then not that of the program which was called.
#[derive(Clone, Debug)]
pub enum Returning {
    /// What the program gives back goes into this. Without RETURNING in its header that is
    /// its RETURN-CODE, unless [`ByValue::AsDescribed`].
    Item(Place),
    /// RETURNING OMITTED or NOTHING.
    Nothing,
}

/// [MF] What the MOVE of each operand of CHAIN USING to its parameter asks, but the parameter ([`chains::values`]).
#[derive(Clone, Debug)]
pub struct ChainMoves {
    /// Of each operand.
    pub senders: Vec<moved::Traits>,
    /// Those at the statement.
    pub rules: moved::MoveRules,
}

/// What a program is called with. BY CONTENT is a copy, made before.
#[derive(Clone, Debug)]
pub struct Argument {
    pub place: Place,
    pub passing: Passing,
    /// Where the record ends which it is in: the program which is called can
    /// go that far. Not set for parameters, which know it themselves.
    pub end: Option<usize>,
    /// It was made for the call.
    pub is_copy: bool,
    /// [GC] It is NULL, which is passed as a null address, as OMITTED is (calls.null-arguments = "null-address"):
    /// whether the parameter is then omitted is the point UCA002.
    pub null: bool,
    /// It is a pointer below level 01, which CBL_ALLOC_MEM of Micro Focus does not take (UCA074).
    pub below_01: bool,
    /// [MF] How long the argument is, where its place does not tell it (ANY LENGTH).
    pub length: ArgumentLength,
}

/// How a program gets an argument.
#[derive(Clone, Debug)]
pub enum Passing {
    /// Also BY CONTENT.
    Reference,
    /// BY VALUE. The place has a copy, made before, and this is what it was made from. With
    /// [`ByValue::Integers`] a number there is an integer of 8 bytes, and with
    /// [`ByValue::SystemArea`] a literal or a length is one of COMP-5.
    Value(Operand),
    /// OMITTED: the place has nothing in it.
    Omitted,
}

#[derive(Clone, Debug)]
pub enum Operand {
    Item(Place),
    Text(Vec<u8>),
    /// A national literal, in UTF-16 with the first byte first.
    National(Vec<u8>),
    /// A numeric literal, and the number of its digits.
    Number(Decimal, u32),
    Figurative(Figurative),
    Function(Box<TextCall>),
}

/// Arguments of a function.
#[derive(Clone, Debug)]
pub enum Given<T> {
    One(T),
    Every(Every),
}

/// What an item with the subscript ALL stands for: one argument for each
/// occurrence, where the last table is the fastest to go on.
#[derive(Clone, Debug)]
pub struct Every {
    /// The first one.
    pub place: Place,
    /// Those with the subscript, from the outermost.
    pub tables: Vec<Table>,
    /// For each table around the item, from the outermost, whether it has the subscript
    /// ALL. Those which do not have theirs in `place`.
    pub all: Vec<bool>,
}

#[derive(Clone, Debug)]
pub struct Table {
    /// The number of occurrences, from `least`, which is not 0, to `max`.
    pub count: Expression,
    pub least: u64,
    /// Whether a count below `least` is the point URR060.
    pub is_point: bool,
    /// The fewest which JSON and XML take, below which `is_point` counts for them. The subscript ALL does not look at it.
    pub min: u64,
    pub max: u64,
    /// Bytes from one occurrence to the next.
    pub stride: usize,
}

/// An intrinsic function which gives characters.
#[derive(Clone, Debug)]
pub struct TextCall {
    pub function: TextFunction,
    /// Of characters.
    pub arguments: Vec<Given<Operand>>,
    /// One of `Character`, `ShownNumber` and `ShownArgument`, and two of `BooleanOfInteger`. Those of `Formatted` are
    /// the date, the seconds and the minutes of the offset. If there are none, it is
    /// the time now.
    pub numbers: Vec<Expression>,
    /// Reference modification.
    pub part: Option<Part>,
    /// Whether it gives national characters.
    pub is_national: bool,
}

pub use cobaltite_runtime::calls::{BitOperator, NumberFunction, PositionRule, TextFunction};

/// An intrinsic function which gives a number.
#[derive(Clone, Debug)]
pub struct NumberCall {
    pub function: NumberFunction,
    /// The argument of those up to `FormattedError`.
    pub text: Option<Operand>,
    /// The arguments of the others.
    pub numbers: Vec<Given<Expression>>,
    /// The same for `PlaceOfMaximum` and `PlaceOfMinimum` if they are not
    /// numbers. For `Numval` and `NumvalError`, the currency sign if there can
    /// be one.
    pub texts: Vec<Given<Operand>>,
    /// The digits it can have, for the precision of what is computed with it.
    pub form: Form,
    /// The addresses of the copies which its arguments are read from, if the statement evaluates it once and can change them (`held.rs`).
    /// Java, which has no such copies, tells it by this from the same function evaluated at the turn of a receiver.
    pub copies: Vec<usize>,
}

impl NumberCall {
    /// For IBM: whether it is computed in floating point.
    pub fn computes_float(&self) -> bool {
        self.function.is_float()
            || self.numbers.iter().any(|n| match n {
                Given::One(e) => e.is_float(),
                Given::Every(e) => e.place.is_float(),
            })
    }

    /// For IBM: whether the result is in floating point.
    pub fn is_float(&self) -> bool {
        self.function.is_float() || self.function.is_mixed() && self.computes_float()
    }

    /// What is found for the function, in this order, by the interpreter and by compiled
    /// programs alike: see `cobaltite_runtime::calls::NumberArguments`.
    pub fn steps(&self) -> &'static [Found] {
        use NumberFunction::*;
        if matches!(self.function, PlaceOfMaximum | PlaceOfMinimum) && !self.texts.is_empty() {
            return &[Found::Texts];
        }
        match self.function {
            Numval { .. } => &[Found::Numbers, Found::Text, Found::Currency],
            NumvalError { .. } => &[Found::Numbers, Found::Currency, Found::Text],
            Length | NationalLength | Ord | NumvalFloat { .. } | NumvalFloatError { .. } | StoredLength | OfBoolean | IntegerOfFormatted(_)
            | SecondsOfFormatted(_) | FormattedError(_) => &[Found::Numbers, Found::Text],
            _ => &[Found::Numbers],
        }
    }

    /// Whether `texts` are national.
    pub fn texts_are_national(&self) -> bool {
        match self.texts.first() {
            Some(Given::One(a)) => a.is_national(),
            Some(Given::Every(e)) => e.place.kind.is_national(),
            None => false,
        }
    }
}

/// See [`NumberCall::steps`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// All of `texts`, for `PlaceOfMaximum` and `PlaceOfMinimum`.
    Texts,
    /// All of `numbers`.
    Numbers,
    /// The characters of `text`.
    Text,
    /// The last of `texts`, which [`cobaltite_runtime::calls::currency_sign`] checks.
    Currency,
}

/// Where ACCEPT gets something from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Line,
    /// For IBM, records of the system input device with [`Input::RECORD`]
    /// characters, until all of the item is filled. Only for items which can be
    /// longer than that, as for others it is the same as a line.
    Records,
    Date,
    LongDate,
    Day,
    LongDay,
    DayOfWeek,
    Time,
    /// For GnuCOBOL: the CRT STATUS of the last ACCEPT on the screen.
    EscapeKey,
    /// [MF] INDD: the next records of this file, one of [`File::by_directive`], until all of the item is filled (HRCDRHCDIR3O).
    File(FileId),
}

impl Input {
    /// As they were on cards.
    pub const RECORD: usize = 80;

    /// The date or the time which it is, if it is one.
    pub fn clock(self) -> Option<cobaltite_runtime::functions::Clock> {
        use cobaltite_runtime::functions::Clock;
        Some(match self {
            Input::Date => Clock::Date,
            Input::LongDate => Clock::LongDate,
            Input::Day => Clock::Day,
            Input::LongDay => Clock::LongDay,
            Input::DayOfWeek => Clock::DayOfWeek,
            Input::Time => Clock::Time,
            Input::Line | Input::Records | Input::EscapeKey | Input::File(_) => return None,
        })
    }
}

/// A description of an EXTERNAL record, by its index in [`Program::externals`]. A contained program can describe the record of one around
/// it again ([MF] HRLHLHPDF409): two descriptions, but one storage. So two of these are equal when they are the same record, and who
/// needs the description itself (its size, its owner, its address in the machine) takes `own`.
#[derive(Clone, Copy, Debug)]
pub struct ExternalId {
    pub own: usize,
    /// The first description of the same record there.
    pub first: usize,
}

impl PartialEq for ExternalId {
    fn eq(&self, other: &ExternalId) -> bool {
        self.first == other.first
    }
}

impl Eq for ExternalId {}

impl std::hash::Hash for ExternalId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.first.hash(state);
    }
}

/// What addresses count from. Two which are equal are one storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Area {
    /// [`Program::memory`]
    Own,
    /// What the program was called with; an index into [`Program::parameters`].
    Parameter(usize),
    /// A record of [`Program::externals`].
    External(ExternalId),
    /// The memory of a program around this one: so many programs further out.
    Outer(usize),
    /// What a program around this one was called with.
    OuterParameter(usize, usize),
    /// Where a pointer says; an index into [`Program::based`].
    Based(usize),
    /// The same of a program around this one.
    OuterBased(usize, usize),
    /// Storage at this address, which only comes up when the program runs: where an SQLDA
    /// says that a host variable is.
    Address(u64),
}

impl Operand {
    /// [GC] Whether a MOVE of this to several items reads it again for each of them: an item without a subscript or reference
    /// modification, as measured with cobc 3.2 (CALLS-603 to 605 of design/cases/calls.tsv). Where it is and how long, which an
    /// OCCURS DEPENDING ON can tell, is found again too (CALLS-616, 617). The others are taken once (CALLS-606, 618).
    pub fn is_read_again(&self, rules: &Rules, to: &[Place]) -> bool {
        let is_plain = |p: &Place| p.subscripts.is_empty() && p.part.is_none();
        to.len() > 1 && rules.surroundings == Surroundings::GnuCobol && matches!(self, Operand::Item(p) if is_plain(p))
    }
}

impl Area {
    /// Whether both are one description. Two of these which are equal are one storage, but it can be described in two programs, and the
    /// numbers, the names and the kinds of items count in one of them.
    pub fn is_same_description(self, other: Area) -> bool {
        match (self, other) {
            (Area::External(a), Area::External(b)) => a.own == b.own,
            (a, b) => a == b,
        }
    }
}

/// A data description entry of one program, by which two places are compared: the number of an item alone, or beside an area, does not tell it.
#[derive(Clone, Copy, Debug)]
pub struct ItemEntry {
    area: Area,
    item: cobaltite_semantics::ItemId,
}

impl PartialEq for ItemEntry {
    fn eq(&self, other: &ItemEntry) -> bool {
        self.item == other.item && self.area.is_same_description(other.area)
    }
}

impl Eq for ItemEntry {}

impl ItemEntry {
    /// The entry of the item `item` of the description `area`.
    pub(crate) fn new(area: Area, item: cobaltite_semantics::ItemId) -> ItemEntry {
        ItemEntry { area, item }
    }
}

impl Place {
    /// The data description entry which it has, if it is an item of the source.
    pub fn item_entry(&self) -> Option<ItemEntry> {
        self.item.map(|item| ItemEntry::new(self.area, item))
    }

    /// Whether both have one data description entry.
    pub fn is_same_item(&self, other: &Place) -> bool {
        self.item_entry().is_some() && self.item_entry() == other.item_entry()
    }

    /// Whether both begin at one address and have one data description entry, or none: an operand which is named twice, without its subscripts
    /// and its part.
    pub fn is_same_start(&self, other: &Place) -> bool {
        self.item_entry() == other.item_entry() && (self.area, self.address) == (other.area, other.address)
    }

    pub fn is_float(&self) -> bool {
        matches!(&*self.kind, Kind::Floating(_))
    }

    /// Whether where it is, or how long, depends on an OCCURS DEPENDING ON.
    pub fn varies(&self) -> bool {
        self.cut.is_some() || self.slides.is_some()
    }

    /// How many bytes it has with all occurrences. With reference modification those of the part, if its length is told by
    /// numbers in the program: None if it is only known when the program is executed.
    pub fn known_size(&self) -> Option<usize> {
        let Some(part) = &self.part else { return Some(self.size) };
        let number = |e: &Expression| match e {
            Expression::Number(n) => n.to_integer().and_then(|n| usize::try_from(n).ok()),
            _ => None,
        };
        let characters = match &part.length {
            Some(length) => number(length)?,
            None => (self.size / part.width + 1).checked_sub(number(&part.start)?)?,
        };
        Some(characters.saturating_mul(part.width))
    }

    pub(crate) fn has_fixed_length(&self) -> bool {
        self.cut.is_none() && self.slides.as_ref().is_none_or(|s| s.size.is_empty())
    }

    /// The length with as few occurrences as OCCURS allows.
    pub(crate) fn shortest(&self) -> usize {
        fn missing(cuts: &[Cut]) -> usize {
            cuts.iter().map(|c| c.max as usize * c.stride - c.min as usize * (c.stride - missing(&c.within))).sum()
        }
        let cuts = self.cut.as_deref().map(std::slice::from_ref).or(self.slides.as_ref().map(|s| &s.size[..]));
        self.size - missing(cuts.unwrap_or_default())
    }
}

impl Place {
    /// The bytes which it can have: with all occurrences of the tables it is in, and what its subscripts reach besides them. A part
    /// which can go beyond its item has no end which is known here.
    pub fn extent(&self) -> std::ops::Range<usize> {
        let tables: usize = self.subscripts.iter().map(|s| s.stride * (s.max.max(1) as usize - 1)).sum();
        let end = match self.part.as_ref().is_some_and(|part| part.can_leave_item) {
            true => shared::OPEN,
            false => self.address + self.size.max(1) + tables,
        };
        let all = self.address..end;
        match self.subscripts.first().and_then(|s| s.within) {
            Some(w) => all.start.min(w.from)..all.end.max(w.to),
            None => all,
        }
    }
}

/// A piece of memory.
#[derive(Clone, Debug)]
pub struct Place {
    pub name: String,
    pub area: Area,
    pub address: usize,
    pub size: usize,
    pub kind: Rc<Kind>,
    pub subscripts: Vec<Subscript>,
    /// For a group with an OCCURS DEPENDING ON at its end: `size` is the longest.
    pub cut: Option<Box<Cut>>,
    /// For anything else whose place or length depends on an OCCURS DEPENDING ON.
    /// `address`, `size` and the strides are those with all occurrences.
    pub slides: Option<Box<Slides>>,
    /// Reference modification.
    pub part: Option<Box<Part>>,
    /// The item it belongs to, in the items of the semantic model's program
    /// which has the area.
    /// `None` for indexes and what else is not declared as an item.
    pub item: Option<cobaltite_semantics::ItemId>,
}

/// [MF] The bytes which RDW has before the record area of a file (HRCDRHCDIR95).
pub const RECORD_WORD: usize = 4;

/// How much nearer and shorter a place is than with all occurrences of the
/// tables with an OCCURS DEPENDING ON.
#[derive(Clone, Debug)]
pub struct Slides {
    /// What is left out before it, in its record and the first occurrence of
    /// each table around it.
    pub before: Vec<Cut>,
    /// What is left out of one occurrence, for each of the subscripts.
    pub strides: Vec<Vec<Cut>>,
    /// What is left out of the place itself.
    pub size: Vec<Cut>,
}

/// What a table leaves out of a group: all occurrences after `count`, which is
/// from `least` to `max`, and what is left out `within` each of the others.
#[derive(Clone, Debug)]
pub struct Cut {
    pub count: Expression,
    pub max: u64,
    /// As OCCURS says, for the shortest length there can be.
    pub min: u64,
    /// The least count, with which the program goes on: see `run.occurs-count`.
    pub least: u64,
    /// Whether a count below `least` is the point URR060.
    pub is_point: bool,
    pub stride: usize,
    /// The count is in the group itself.
    pub is_inside: bool,
    /// For tables in the table.
    pub within: Vec<Cut>,
}

impl Cut {
    /// Of the `size` characters of a record as many as `length` says, which READ set.
    pub(crate) fn of_length(length: &Place, size: usize) -> Cut {
        Cut { count: Expression::Item(length.clone()), max: size as u64, min: 0, least: 0, is_point: false, stride: 1, is_inside: false, within: Vec::new() }
    }

    /// Adds whether each of the counts is in the group.
    pub(crate) fn are_inside(&self, out: &mut Vec<bool>) {
        if let Expression::Item(_) = self.count {
            out.push(self.is_inside);
        }
        self.within.iter().for_each(|c| c.are_inside(out));
    }
}

/// An index of each call which the program can read before a call gave it a value: its address, its name, and the address of
/// the byte which says whether this call has given it one (0: not yet, "1": yes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsetIndex {
    pub address: usize,
    pub name: String,
    pub flag: usize,
    /// Which of the program's [`Program::indexes`].
    pub index: usize,
}

/// See [`Subscript::index`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsetIndexRef {
    pub name: String,
    /// The address of the byte in the program which has the index.
    pub flag: usize,
    /// How many programs further out that program is: 0 for this one.
    pub owner: usize,
}

#[derive(Clone, Debug)]
pub struct Subscript {
    /// From 1 to `max`.
    pub value: Expression,
    /// The index of each call which the value is, or begins with, where the program looks at such an index.
    pub index: Option<UnsetIndexRef>,
    pub max: u64,
    /// Bytes from one occurrence to the next.
    pub stride: usize,
    /// For Micro Focus: where the place may be with a number which is not from 1 to `max`. It is the same for all subscripts of a
    /// place, which has no `slides` then. `None`: each number has to be from 1 to `max`.
    pub within: Option<cobaltite_runtime::statements::Within>,
    /// Whether the program asks for the check of the subscript: not with NOBOUND of Micro Focus (HRCDRHCDIR1I). A number which is not from 1
    /// to `max` then ends the run by a limit of ours, not by a run-time error (`statements::occurrence_of`).
    pub is_asked: bool,
}

#[derive(Clone, Debug)]
pub struct Part {
    pub start: Expression,
    pub length: Option<Expression>,
    /// The bytes of a character: 1, or 2 for national and DBCS ones.
    pub width: usize,
    /// The length can be 0 when the program is executed: SSRANGE(ZLEN) of IBM. Then the
    /// part is an item of no characters.
    pub may_be_empty: bool,
    /// [MF] The part can end behind the item, in the storage which that is in: one of an item of LINKAGE, see
    /// `Settings::lets_parts_leave_linkage` of cobaltite-rules. Not set where its numbers tell that it does not.
    pub can_leave_item: bool,
}

#[derive(Clone, Debug)]
pub enum Expression {
    Number(Decimal),
    /// For IBM: a literal in floating point.
    Float(Decimal),
    /// Is of [`Kind::Number`] or [`Kind::Floating`].
    Item(Place),
    /// In a [`Store`]: what was computed.
    Value(Form),
    Function(Box<NumberCall>),
    Negate(Box<Expression>),
    /// The result has the digits of the form at most; further decimals are
    /// cut off.
    Binary { operator: Operator, left: Box<Expression>, right: Box<Expression>, form: Form },
}

impl Expression {
    /// For IBM: whether something in it is in floating point. Then all of it is
    /// computed with that, and the forms do not matter.
    pub fn is_float(&self) -> bool {
        match self {
            Expression::Number(_) | Expression::Value(_) => false,
            Expression::Float(_) => true,
            Expression::Item(p) => p.is_float(),
            Expression::Function(f) => f.is_float(),
            Expression::Negate(e) => e.is_float(),
            // Also with decimals in an exponent.
            Expression::Binary { operator: Operator::Power, left, right, .. } => {
                left.is_float() || right.is_float() || operands::decimals(right) > 0
            }
            Expression::Binary { left, right, .. } => left.is_float() || right.is_float(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    /// Only what repeated multiplication does not do.
    Power,
}

#[derive(Clone, Debug)]
pub enum Condition {
    Always(bool),
    Not(Box<Condition>),
    /// The second one is evaluated only if it matters.
    And(Box<Condition>, Box<Condition>),
    Or(Box<Condition>, Box<Condition>),
    Numbers(Expression, Relation, Expression),
    /// Compares characters.
    Texts(Operand, Relation, Operand),
    /// [MF] Compares characters with DBSPACE"MIXED", by `compare_mixed` of cobaltite-runtime (HRCDRHCDIR2J).
    MixedTexts(Operand, Relation, Operand, cobaltite_runtime::Mixed),
    /// [MF] Of a THRU with the order of NATIVE"EBCDIC": whether the subject can be in it by any place which the pages leave open for a byte,
    /// by `may_be_between` of cobaltite-runtime. Without `high` only the lower end is looked at. The comparisons with the two ends are
    /// behind it.
    MayBeBetween { low: Half, high: Option<Half> },
    Addresses(Address, Relation, Address),
    /// Whether an object reference refers to the same object as another one, or with `None`
    /// to none.
    Same(Place, Option<Place>),
    Class(Place, Class),
    /// Whether all characters are among those of a CLASS of the program.
    Characters(Place, Rc<[u8]>),
    /// Whether the switch with this number is on, such as UPSI-0, or whether it
    /// is off.
    Switch(u8, bool),
    /// Whether the switch for debugging is on, and no section for that is performed
    /// in this program already.
    Debugging,
    /// Whether the last [`Operation`] which can fail did so, in the way which
    /// the statement has a phrase for: a size error, an overflow, the end of
    /// the file, an invalid key, or the end of the page.
    Failed,
    /// After a READ: not the same as not failed, as there can be errors.
    Succeeded,
    /// [MF] After a WRITE: whether it left the record area as it is
    /// ([`cobaltite_runtime::files::leaves_record_area`]), so that FDCLEAR does not clear it.
    AreaKept,
    /// How the last SQL statement ended.
    Sql(SqlOutcome),
    /// Stops the program with this text: what the condition gives is not known.
    Fail(String),
    /// The LIKE condition of RM/COBOL: whether the subject matches the pattern, a regular
    /// expression (see [`cobaltite_runtime::pattern`]). Both are alphanumeric items or literals.
    Like(Operand, Operand, cobaltite_runtime::pattern::Like),
    /// The omitted-argument condition (HRLHLHPDF60L; ISO/IEC FCD 1989:2001 8.8.4.1.7): whether the formal parameter with
    /// this number in [`Program::parameters`] got no argument from the CALL which activated the program: OMITTED, a
    /// trailing argument left out, or a parameter which was itself omitted, passed on BY REFERENCE.
    Omitted(usize),
    /// Whether the program was called: EXIT PROGRAM in the one which runs first goes on (HRLHLHPDF907), and so
    /// evaluates nothing of its GIVING.
    Called,
    /// [MF] The instance-of condition (HRLHLHPDF60M): whether the object which `object` refers to is one of `class`,
    /// by the file which CLASS-CONTROL gives it, in lower case; `None` for NIL. FACTORY tests the class object, ONLY
    /// leaves out the subclasses.
    InstanceOf { object: Option<Place>, class: String, factory: bool, only: bool },
    /// Coverage (C2, MC/DC): a simple condition of a decision, which tells what it gave. `decision` is
    /// an index into [`Program::decisions`], `index` into its conditions; both are set when the decision
    /// is made, and are `usize::MAX` before. Only with [`Options::coverage`](crate::Options::coverage).
    Observed { decision: usize, index: usize, position: Position, inner: Box<Condition> },
}

/// Half of [`Condition::MayBeBetween`]: the subject, one end, and what [`Condition::MixedTexts`] has.
pub type Half = (Operand, Operand, Option<cobaltite_runtime::Mixed>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Less,
    LessOrEqual,
    Equal,
    NotEqual,
    GreaterOrEqual,
    Greater,
}

impl Relation {
    pub fn holds(self, order: std::cmp::Ordering) -> bool {
        match self {
            Relation::Less => order.is_lt(),
            Relation::LessOrEqual => order.is_le(),
            Relation::Equal => order.is_eq(),
            Relation::NotEqual => order.is_ne(),
            Relation::GreaterOrEqual => order.is_ge(),
            Relation::Greater => order.is_gt(),
        }
    }

    pub fn inverse(self) -> Relation {
        match self {
            Relation::Less => Relation::GreaterOrEqual,
            Relation::LessOrEqual => Relation::Greater,
            Relation::Equal => Relation::NotEqual,
            Relation::NotEqual => Relation::Equal,
            Relation::GreaterOrEqual => Relation::Less,
            Relation::Greater => Relation::LessOrEqual,
        }
    }
}

/// A place in the source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Position {
    /// If it is in a copybook, for example.
    pub file: Option<Rc<str>>,
    pub line: i32,
    pub column: i32,
    /// Of text which COPY, EXEC SQL INCLUDE, `-INC` or `++INCLUDE` copied in: where that statement is,
    /// itself with the one which copied it in if it is in a copied file too. Coverage counts the lines of a copybook for
    /// the copybook and for the program which copied it (docs/execution/coverage.md).
    pub copied_at: Option<Rc<Position>>,
}

impl Position {
    /// With `file`, that of the program, where the position has none, as it is not in a copybook; and so for the
    /// statements which copied its text in: for an error which is told beside those of other sources.
    pub fn in_file(self, file: &str) -> Position {
        let copied_at = self.copied_at.map(|c| Rc::new((*c).clone().in_file(file)));
        Position { file: self.file.or_else(|| Some(file.into())), copied_at, line: self.line, column: self.column }
    }
}

/// [`Position`]s of the places of a program's source which are executed: each statement, and the
/// header of each procedure, which coverage and a debugger need also where nothing is executed.
#[derive(Clone, Debug, Default)]
pub struct Statement {
    /// The name of its node in the grammar, as `moveStatement`.
    pub kind: String,
    pub position: Position,
    /// Where its last token ends.
    pub end: Position,
    /// The section or paragraph which it is in, an index into [`Program::procedures`], or `None`
    /// before the first of them.
    pub procedure: Option<usize>,
    /// Which one it is there, from 1 in the order of the text, as in its id in the graph
    /// ([`cobaltite_semantics::Flow::statements_in_text`]); the lowering can come to them in another order.
    /// Only with [`Options::coverage`](crate::Options::coverage).
    pub number: Option<usize>,
    /// A PERFORM WITH TEST AFTER: what is in it is executed before its condition is looked at.
    pub tests_after: bool,
    /// Behind which edge of the statement around it: that statement, and the case as [`Probe::Branch`] has it. None where the phrase has no
    /// edge which is counted, as WHEN of SEARCH.
    pub behind: Option<(usize, String)>,
    /// The sections or paragraphs to whose start it brings control whenever it is executed: a PERFORM without TIMES, UNTIL and VARYING
    /// (also with arguments or as a function), and a GO TO without DEPENDING ON which no ALTER changes. A statement can call several
    /// sections as functions; every one is here. For a parameterized section the coverage rules use its own statements: one of them can
    /// end the run before another call of the same statement is made.
    pub enters: Vec<ProcedureId>,
}

/// Coverage: a place in a program which is counted each time control gets there.
#[derive(Clone, Debug, PartialEq)]
pub enum Probe {
    /// The start of the statement with this index into [`Program::statements`] (C0).
    Statement(usize),
    /// The start of the section or paragraph with this index into [`Program::procedures`].
    Procedure(usize),
    /// An edge of a branch (C1): of the statement with this index, which case it is, as the CFG
    /// export names it (docs/ai/graph-export/README.md, "Control flow"): `true`, `false`, `when:<n>`,
    /// `when:other`, `at-end`, `not-at-end`, `invalid-key`, `size-error`, `exception`, `loop`,
    /// `loop-exit`, `go-to:<n>`, `go-to:other` and others, and where the phrase or WHEN is.
    Branch { statement: usize, case: String, position: Position },
}

/// Coverage (C2, MC/DC): the condition of a branch, with its simple conditions, which are counted as
/// true, false and not evaluated, in the order in which they are written.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    /// The statement, an index into [`Program::statements`].
    pub statement: usize,
    /// Where the condition is: of the IF, the WHEN, the UNTIL.
    pub position: Position,
    pub conditions: Vec<DecisionCondition>,
}

/// A simple condition of a [`Decision`].
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionCondition {
    pub position: Position,
    /// The one which it is a value of: a value of a condition-name with several values, or with THRU,
    /// is counted as well as the condition-name, but MC/DC is of the condition-name.
    pub within: Option<usize>,
}

/// Why a program cannot be executed.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub position: Position,
    pub text: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}", self.position.line, self.position.column, self.text)
    }
}

impl Error {
    /// A point of behaviour no manual settles which the policy refuses (docs/unspecified-behaviour.md):
    /// the text of the place, `place`, with what the registry adds, which names the point.
    pub fn refused(position: Position, place: &str, refusal: &cobaltite_rules::unspecified::Refusal) -> Error {
        Error { position, text: refusal.with(place) }
    }

    /// The code of the point of behaviour no manual settles which this refuses, if it is such a refusal
    /// ([`Error::refused`]): `run --json` gives it the kind `unspecified` and the code as its ID.
    pub fn code(&self) -> Option<&'static str> {
        cobaltite_rules::unspecified::registry().named_in(&self.text).map(|p| p.code.as_str())
    }
}

#[cfg(test)]
mod error_tests {
    use super::*;
    use cobaltite_rules::unspecified::{registry, Decision, Policy};

    /// UDI006 (HRCDRHCDIR2J of Visual COBOL): a refusal of the resolver keeps its code on the error of
    /// the IR; an error of anything else has none.
    #[test]
    fn refused_point_keeps_its_code_hrcdrhcdir2j() {
        let code = "UDI006";
        let Decision::Refuse(r) = registry().decide(code, &Policy::default()) else { panic!("refused") };
        let e = Error::refused(Position::default(), "DBSPACE\"MIXED\" with CHARSET\"EBCDIC\"", &r);
        assert_eq!(e.code(), Some(code));
        assert!(e.text.starts_with("DBSPACE\"MIXED\" with CHARSET\"EBCDIC\" (UDI006 "), "{}", e.text);
        assert_eq!(Error { position: Position::default(), text: "there is no rule for run.arithmetic".into() }.code(), None);
    }
}
