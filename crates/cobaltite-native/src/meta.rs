//! What a compiled program has besides its code: the descriptions of its items, its rules and
//! its constants. `cobaltite-llvm` writes it into the program with postcard, and the runtime
//! reads it when the program starts. Code refers to its parts by their index.

use cobaltite_rules::RunRules;
use cobaltite_runtime::connection::Shape;
use cobaltite_runtime::{Decimal, Figurative, Kind};
use serde::{Deserialize, Serialize};

/// Changes whenever [`Meta`] or the functions of the runtime change in a way which programs that
/// were compiled before cannot go with.
pub const VERSION: u32 = 61;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Meta {
    pub version: u32,
    pub kinds: Vec<Kind>,
    pub programs: Vec<ProgramMeta>,
    pub constants: Vec<Constant>,
    /// Names of items and programs, and texts of errors which the code knows when it is compiled.
    pub texts: Vec<String>,
    /// The files which positions are in, as the interpreter shows them. With `true` the name is
    /// shown without the current folder, if it is in there.
    pub places: Vec<(String, bool)>,
    /// The place, line and column of each operation.
    pub positions: Vec<(u32, i32, i32)>,
    pub files: Vec<FileMeta>,
    /// What the switches are at first, UPSI-0 or SWITCH-0 and those after it.
    pub switches: Vec<bool>,
    /// Each call of a function.
    pub calls: Vec<crate::CallMeta>,
    /// The modes of the declaratives of each description of a file which has some, as
    /// [`crate::INPUT`] and the like, or [`crate::ANY_MODE`], each with how many programs further out it is. The first has
    /// none.
    pub declaratives: Vec<Vec<(u8, u32)>>,
    /// The keys of each SORT, MERGE and SORT of a table.
    pub sort_keys: Vec<Vec<cobaltite_runtime::sorting::SortKey>>,
    /// Each EXTERNAL file which several descriptions of files have, in the order of the
    /// programs: for each two of those why the second cannot be what the first has made, if it
    /// cannot.
    pub external_files: Vec<Vec<Vec<Option<String>>>>,
    /// Each EXEC SQL statement.
    pub sql: Vec<crate::sql::SqlMeta>,
    /// If a program has EXEC CICS, EXEC DLI or EXEC SQL: the position of the statement which
    /// `cobaltite run` tells of, and why the run needs a description of the input.
    pub needs: Option<(u32, String)>,
    /// Each CALL of the MQI by a literal which a description with `[mq]` refuses before the run
    /// starts, in the order of the programs: its position, the name called, and why
    /// (`cobaltite_description::mq::refused_before`). Calls of programs of the run and of their
    /// entry points are not among them; those which `calls` of the description answers are left
    /// out when the run starts, as `cobaltite run` does.
    #[serde(default)]
    pub mq_refused: Vec<(u32, String, String)>,
    /// Each CALL of a program of OpenTP1 by a literal which a description with `[opentp1]` refuses
    /// before the run starts, in the order of the programs: the CALL's position, the name called,
    /// and why (`cobaltite_description::opentp1::refused_program`). Calls of programs of the run
    /// and of their entry points are not among them; those which `calls` of the description
    /// answers are left out when the run starts, as `cobaltite run` does.
    #[serde(default)]
    pub opentp1_refused: Vec<(u32, String, String)>,
    /// [MF] The first CHAIN of the programs, which a description with `[opentp1]` refuses before the run
    /// starts, after [`Meta::opentp1_refused`]: its position, and why
    /// (`cobaltite_ir::chains::refused_with_opentp1`).
    #[serde(default)]
    pub opentp1_chain: Option<(u32, String)>,
    /// [MF] The CALLs by a literal whose readings with CASE do not agree (`cobaltite_runtime::letters`).
    #[serde(default)]
    pub letters: Vec<LettersMeta>,
    /// [MF] Each CALL which can be one of a routine of the library which is executed.
    #[serde(default)]
    pub library: Vec<crate::library::LibraryMeta>,
    /// [MF] Those by a literal which are refused before the run.
    #[serde(default)]
    pub library_refused: Vec<crate::library::RefusedRoutine>,
    /// Whether the code follows what is not known after a statement of SQL (`cobaltite_ir::unknown::can_arise`): else
    /// the statement which would leave it so ends the run.
    #[serde(default)]
    pub follows_not_known: bool,
    /// The bytes of the smallest pointer of the programs, which tells how many addresses there are.
    pub pointer_size: u32,
    /// Each EXEC CICS command.
    pub cics: Vec<crate::cics::CicsMeta>,
    /// Each EXEC DLI command.
    pub dli: Vec<crate::dli::DliMeta>,
    /// Each ACCEPT and DISPLAY on the screen, and each call of the runtime system for it.
    pub screens: Vec<crate::screens::ScreenMeta>,
    /// Each JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE.
    pub markup: Vec<crate::markup::MarkupMeta>,
    /// With `cobaltite compile --coverage`: for each program, its JSON record of coverage, with
    /// `"@COUNT:<probe>@"` where each count goes; see `crate::coverage`.
    #[serde(default)]
    pub coverage: Vec<String>,
    /// With coverage: for each program, how many simple conditions each of its decisions has.
    #[serde(default)]
    pub coverage_decisions: Vec<Vec<u32>>,
    /// The encoding which the source is read in, as `cobaltite_ir::Program::source_encoding`
    /// (None: UTF-8): names which items and literals give at run time, of programs, files and
    /// methods, are characters in it.
    pub source_encoding: Option<String>,
}

/// What an EXTERNAL record has when the first program of the run makes it, as `External` of cobaltite-ir.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExternalStart {
    /// What each byte has.
    pub first: u8,
    /// Where it has the bytes 0 of null instead, and how many.
    pub nulls: Vec<(u64, u64)>,
}

impl ExternalStart {
    /// Puts it into the record.
    pub(crate) fn fill(&self, record: &mut [u8]) {
        record.fill(self.first);
        for &(at, size) in &self.nulls {
            record[at as usize..(at + size) as usize].fill(0);
        }
    }
}

/// What `cbl_letters` has to know of such a CALL.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LettersMeta {
    pub is_dynamic: bool,
    /// Whether the name is that of a CHAIN (By::Chain) or of a CALL.
    pub by: cobaltite_runtime::programs::By,
    /// It has ON EXCEPTION or ON OVERFLOW.
    pub has_phrase: bool,
    /// The second name of a program prototype which is called.
    pub in_capitals: Option<cobaltite_runtime::letters::InCapitals>,
    /// The call prototype which counts by this reading alone, its name and its second one.
    pub prototype: Option<(cobaltite_runtime::letters::Reading, String, cobaltite_runtime::letters::InCapitals)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProgramMeta {
    pub name: String,
    /// See `Program::name_in_capitals` in cobaltite-ir.
    #[serde(default)]
    pub name_in_capitals: Option<cobaltite_runtime::letters::InCapitals>,
    /// See `Program::file_name` in cobaltite-ir.
    #[serde(default)]
    pub file_name: Option<String>,
    /// See `Program::file_without_id` in cobaltite-ir.
    #[serde(default)]
    pub file_without_id: Option<String>,
    /// See `Program::name_without_as` in cobaltite-ir.
    #[serde(default)]
    pub name_without_as: Option<String>,
    pub rules: RunRules,
    /// See `Program::library` in cobaltite-ir.
    #[serde(default)]
    pub library: Option<cobaltite_rules::libraries::Library>,
    /// It is a program of Pro*COBOL.
    #[serde(default)]
    pub is_oracle: bool,
    /// See `Program::name_mapping` in cobaltite-ir.
    #[serde(default)]
    pub name_mapping: Option<cobaltite_runtime::files::Mapping>,
    /// See `Program::unspecified` in cobaltite-ir.
    pub unspecified: cobaltite_rules::unspecified::Policy,
    /// See `Program::windows` in cobaltite-ir.
    pub windows: Option<bool>,
    /// See `Program::native_floating_point` in cobaltite-ir.
    pub native_floating_point: bool,
    /// See `Program::converts_file_status` in cobaltite-ir.
    pub converts_file_status: bool,
    /// See `Program::configuration_edition` in cobaltite-ir.
    #[serde(default)]
    pub configuration_edition: cobaltite_runtime::configuration::Edition,
    /// DECIMAL-POINT IS COMMA.
    pub comma_is_point: bool,
    /// See `Program::first_value_untold` in cobaltite-ir.
    #[serde(default)]
    pub first_value_untold: bool,
    /// See `Program::unused_half` in cobaltite-ir.
    pub unused_half: cobaltite_runtime::UnusedHalf,
    /// Its data and literals are EBCDIC, as `cobaltite_ir::Program::ebcdic`.
    pub ebcdic: bool,
    /// PROGRAM COLLATING SEQUENCE.
    pub collation: Option<cobaltite_runtime::Collation>,
    /// The program which contains it.
    pub parent: Option<u32>,
    /// The first program of the same source, as `cobaltite_ir::Program::source`.
    #[serde(default)]
    pub source: u32,
    pub is_common: bool,
    /// As `cobaltite_ir::Program::is_seen_inside`.
    pub is_seen_inside: bool,
    pub is_initial: bool,
    /// It can be called again before it came back.
    pub is_recursive: bool,
    /// It has pointers or records which are where a pointer says.
    pub has_pointers: bool,
    /// The parts of its memory which are as at first in every call, and which each call has of
    /// its own, as `cobaltite_ir::Program::local`.
    pub local: Vec<(u64, u64)>,
    /// [MF] Those of LOCAL-STORAGE which have no value when a call begins.
    pub unset: Vec<(u64, u64)>,
    /// What a PERFORM of a parameterized section keeps, as `cobaltite_ir::Program::frames`.
    #[serde(default)]
    pub frames: Vec<Vec<(u64, u64)>>,
    /// PERFORM-TYPE"OSVS" and the like, as `cobaltite_ir::Program::buckets`.
    #[serde(default)]
    pub buckets: Option<cobaltite_runtime::performs::Buckets>,
    /// [MF] The names of the entry points of its ENTRY statements, as `cobaltite_ir::Program::entries`.
    #[serde(default)]
    pub entries: Vec<String>,
    /// How many bytes its memory has, and where its records are in it, as
    /// `cobaltite_ir::Program::records`: each is a piece of storage of its own for pointers.
    pub size: u64,
    pub records: Vec<(u64, u64)>,
    /// The binary items of the records of which it takes an address, as `cobaltite_ir::Program::numbers_of_records`.
    #[serde(default)]
    pub numbers_of_records: Vec<Vec<cobaltite_runtime::pointer::RecordNumber>>,
    /// Its EXTERNAL records: which of all it is, its name, its size and what it has at first.
    pub externals: Vec<(u32, String, u64, ExternalStart)>,
    /// Its EXTERNAL files, in the order of its files: which of [`Meta::external_files`], and
    /// which of the descriptions there.
    pub external_files: Vec<(u32, u32)>,
    /// How it shares each of those with other files, locks its records and writes it: which of [`Meta::files`], and `File::shares_file`,
    /// `File::record_locks` and `File::writes_through` of cobaltite-ir.
    #[allow(clippy::type_complexity)]
    pub external_shares: Vec<(u32, Option<cobaltite_runtime::one_path::Shares>, Option<cobaltite_runtime::record_locks::RecordLocks>, bool)>,
    /// Its CDs.
    pub cds: Vec<crate::communication::CdMeta>,
    /// The names of its parameters, and whether each is BY VALUE.
    pub parameters: Vec<String>,
    /// For each of these, how many bytes it describes at most, as `Program::parameter_sizes` in cobaltite-ir.
    #[serde(default)]
    pub parameter_sizes: Vec<Option<u64>>,
    /// The name of the item after RETURNING in the header, as `Program::returned_by_header` in cobaltite-ir.
    #[serde(default)]
    pub returning: Option<String>,
    /// See `Program::eib_parameters` in cobaltite-ir.
    pub eib_parameters: Vec<Option<Vec<(u64, u64)>>>,
    pub by_value: Vec<bool>,
    /// See `Program::command_line_linkage` in cobaltite-ir.
    pub command_line_linkage: bool,
    /// Its items, for a description of the input which names them: only for a program which
    /// can get them so, else none.
    pub data: Vec<crate::DataMeta>,
    /// What it has of CICS, if it went through the translator.
    pub cics: Option<crate::cics::ProgramCics>,
    /// How many paragraphs it has whose GO TO ALTER can change: see `cbl_alters`.
    pub alters: u32,
    /// What it is of object-oriented COBOL, as `cobaltite_ir::Unit`.
    pub unit: UnitMeta,
    /// [MF] Where its RETURN-CODE is, for the system exception handler of the class library,
    /// which ends the run as STOP RUN does: which memory, where in it, its size and its kind.
    /// Only for a program of native OO COBOL of Micro Focus whose RETURN-CODE is at a fixed place.
    #[serde(default)]
    pub return_code: Option<(u32, u64, u64, u32)>,
}

impl ProgramMeta {
    /// The storage which a call has of its own: from the first to the last byte of [`ProgramMeta::local`].
    pub fn own_span(&self) -> std::ops::Range<usize> {
        let start = self.local.iter().map(|&(s, _)| s as usize).min().unwrap_or(0);
        let end = self.local.iter().map(|&(_, e)| e as usize).max().unwrap_or(0);
        start..end
    }

    /// Whether what is at this address is one of [`ProgramMeta::local`].
    pub fn is_local(&self, address: u64) -> bool {
        self.local.iter().any(|&(s, e)| (s..e).contains(&address))
    }
}

/// A program, or what it is of native OO COBOL of Micro Focus, as `cobaltite_ir::Unit` has it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitMeta {
    #[default]
    Program,
    /// [MF] A function of the user (FUNCTION-ID), which only a reference to it activates.
    Function,
    /// A class, by the file which CLASS-CONTROL gives it and that of the class it inherits
    /// from, its name in CLASS-ID, and for a class extension the file of the class it extends.
    /// It has a PROCEDURE DIVISION of its own, `initializes`, and its data begins with a copy
    /// of the definitions of that of the class it inherits from or extends, `with_data`.
    Class { name: String, parent: String, word: String, extends: Option<String>, initializes: bool, with_data: bool, is_abstract: bool },
    Factory,
    Object,
    /// A method, by the name of METHOD-ID, with whether it has RETURNING, and parameters, and
    /// the name and size of the item after RETURNING, and whether it is a number or an object
    /// reference.
    Method {
        name: String,
        is_factory: bool,
        returns: bool,
        has_parameters: bool,
        #[serde(default)]
        given: Option<(String, u64, bool)>,
        /// [MF] The item after RETURNING is an object reference.
        #[serde(default)]
        gives_object: bool,
    },
}

/// A literal or figurative constant.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Constant {
    Text(Vec<u8>),
    National(Vec<u8>),
    /// With the digits it is written with.
    Number(Decimal, u32),
    Figurative(Figurative),
}

/// A file of a program, as the interpreter's connector has it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileMeta {
    pub name: String,
    pub shape: Shape,
    /// The rules of its program, see [`RunRules::closed_files_have_modes`] and
    /// [`RunRules::cuts_lengths`].
    pub closed_files_have_modes: bool,
    pub cuts_lengths: bool,
    /// NOADV of IBM, for a file which is written with ADVANCING.
    pub has_control_byte: bool,
    pub has_linage: bool,
    /// The program which has it, in [`Meta::programs`]: for an EXTERNAL one the first of those
    /// which have it.
    pub program: u32,
    /// All programs which have it.
    pub programs: Vec<u32>,
    pub is_external: bool,
    /// It is the work file of SORT and MERGE.
    pub is_for_sort: bool,
    /// [MF] HOSTFD (HRCDRHCDIR8S): its record area is there only while the file is open, and nothing has filled it since
    /// a successful OPEN. See `File::area_while_open` in cobaltite-ir.
    pub area_while_open: bool,
    /// RM-FILE-ERRORS of Micro Focus, see `Program::rm_file_errors` in cobaltite-ir.
    pub rm_file_errors: u8,
    /// [MF] FILETYPE"21", see `File::rm_statuses` in cobaltite-ir.
    pub rm_statuses: bool,
    /// See `File::if_blank` in cobaltite-ir.
    pub if_blank: Option<Vec<u8>>,
    /// See `File::mapping` in cobaltite-ir.
    pub mapping: cobaltite_runtime::files::Mapping,
}
