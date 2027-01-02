//! From the semantic model to the intermediate representation: the data, and
//! what holds the rest together.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::Tag;
use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::{ElementsAsNumbers, OmittedArguments};
use cobaltite_rules::{AfterTable, FirstValue, ProgramNames};
use cobaltite_runtime::charset::{self, Charset};
use cobaltite_runtime::{move_to, DbcsForm, Editing, ExternalFloat, Floating, Kind, Number, PointChar, Signs, SignChar, Pointer, Repr, SignPlace, Source};
use cobaltite_semantics as sem;
use sem::calls::outside_name;
use sem::{Category, Certainty, Definition, ItemId, Outcome, ProgramId, Section, SqlPseudo, Target, Usage};

use crate::files::wrong_files;
use crate::length::{ByCount, Length};
use crate::nested::{agree_on_files, elsewhere, Outer};
use crate::syntax::{*, Part};
use crate::*;

#[derive(Clone, Debug)]
pub struct Options {
    /// Whether the source is in UTF-8. If not, the bytes of characters other
    /// than ASCII are not known, and they are not accepted in literals.
    pub utf8: bool,
    /// Coverage: [`Operation::Count`] at each statement and procedure, and on the edges of each branch, see
    /// [`Program::probes`].
    pub coverage: bool,
}

/// What is not known of how programs are executed, in the dialect `name`, and the
/// rule for storage which matters there.
pub(crate) struct Unknown {
    name: String,
    /// That of the registry for the dialect ([`cobaltite_rules::Rules::scope`]).
    scope: Option<&'static str>,
    keys: Vec<&'static str>,
    /// Of those, the ones whose point of the registry the resolver refused (docs/unspecified-behaviour.md):
    /// their refusal says how the user can accept them.
    refused: Vec<(&'static str, cobaltite_rules::unspecified::Refusal)>,
    /// The points of rules without a value which the policy accepted, with their warnings.
    notices: Vec<cobaltite_rules::unspecified::Notice>,
    after_table: Option<AfterTable>,
    /// The bytes of an address.
    address: Option<u64>,
    pub(crate) addresses: Rc<crate::one_storage::Addresses>,
}

impl Unknown {
    /// Whether the rule `key` is not known.
    pub(crate) fn lacks(&self, key: &str) -> bool {
        self.keys.contains(&key)
    }

    /// Whether the rule `key` is a point of the registry for this dialect, whatever was decided.
    pub(crate) fn has_point(&self, key: &str) -> bool {
        self.scope.is_some_and(|s| cobaltite_rules::point_of(s, key).is_some())
    }

    /// Whether it is one which the resolver refused.
    pub(crate) fn is_refused(&self, key: &str) -> bool {
        self.refused.iter().any(|(k, _)| *k == key)
    }

    /// Whether the manuals of the dialect tell the order of the bytes of BINARY, COMP and COMP-4 alone, and not that of USAGE INDEX,
    /// BINARY-LONG and the like: Hitachi COBOL2002 (3021-3-602-50, p. 824).
    pub(crate) fn tells_no_native_form(&self) -> bool {
        self.scope == Some("HI")
    }

    /// Why what depends on the rule `key` is refused, if it is not known.
    pub(crate) fn without_rule(&self, key: &str) -> Option<String> {
        self.lacks(key).then(|| self.told(&[key], format!("it is not known how {} executes this: there is no rule for {key}", self.name)))
    }

    /// `text` with the reasons why `keys` have no value yet ([`cobaltite_rules::NOT_YET`]), each once, and then with the refusals of
    /// the points of `keys` which the resolver refused, which say how the user can accept them (`Refusal::with`,
    /// docs/unspecified-behaviour.md).
    fn told(&self, keys: &[&str], mut text: String) -> String {
        let mut reasons: Vec<&str> = Vec::new();
        for why in keys.iter().filter_map(|k| cobaltite_rules::not_yet(self.scope?, k)) {
            if !reasons.contains(&why) {
                reasons.push(why);
            }
        }
        if !reasons.is_empty() {
            text += &format!(" ({})", reasons.join("; "));
        }
        let refusals: Vec<&str> = keys.iter().filter_map(|k| self.refused.iter().find(|(r, _)| r == k)).map(|(_, r)| r.text.as_str()).collect();
        match refusals.as_slice() {
            [] => text,
            all => format!("{text} ({})", all.join("; ")),
        }
    }
}

/// More than any compiler allows.
const MAX_MEMORY: u64 = 1 << 31;

pub(crate) struct Lowerer<'a> {
    pub program: &'a sem::Program,
    pub(crate) model: &'a sem::Model,
    /// [MF] Of an outermost unit: what it and the units in it give away, once a reference to a function of the user asks for it (`reach.rs`).
    pub(crate) kept: std::cell::OnceCell<sem::given::Kept>,
    /// Whether the SQL is for the preprocessor of HiRDB.
    pub hirdb: bool,
    /// Whether the SQL is for the precompiler of Db2.
    pub db2: bool,
    /// The options of the precompiler, if the SQL is for Pro*COBOL.
    pub oracle: Option<cobaltite_rules::oracle::OracleOptions>,
    /// If the SQL is for OpenESQL of Micro Focus, by `sql = "openesql"` or the SQL directive in the
    /// source: what the options of that change.
    pub open_esql: Option<cobaltite_rules::options::OpenEsqlOptions>,
    /// ERRORMAP of OpenESQL.
    pub error_map: Option<String>,
    pub id: sem::ProgramId,
    /// The names of all programs of the source.
    pub programs_named: Vec<NamedProgram>,
    /// [MF] The programs of the source whose word IDENTIFIERLEN cuts: as it is written, and the name they have.
    pub cut_programs: Vec<crate::CutName>,
    /// [MF] See [`Program::called_names`].
    pub(crate) called_names: std::cell::RefCell<Vec<crate::CalledName>>,
    /// The names of the programs of the source which are in others.
    pub nested_named: Vec<&'a str>,
    /// The program which contains it.
    pub outer: Outer<'a>,
    utf8: bool,
    /// The codes of the characters of the source which its encoding has more than one code for, see
    /// [`Lowerer::bytes_of`].
    source_bytes: &'a cobaltite_core::sources::SourceBytes,
    /// See [`Options::coverage`].
    pub coverage: bool,
    /// What [`Operation::Count`] counts, see [`crate::Program::probes`].
    pub probes: Vec<crate::Probe>,
    /// The decisions of C2 and MC/DC, see [`crate::Program::decisions`].
    pub decisions: Vec<crate::Decision>,
    /// For each place of a statement, its index in `statements`.
    pub statement_at: HashMap<(Option<Rc<str>>, i32, i32), usize>,
    /// With coverage, the number of each statement in its section or paragraph, see [`crate::Statement::number`].
    pub numbers: HashMap<*const Tree, usize>,
    /// The statements being lowered, the innermost last.
    pub within: Vec<usize>,
    /// Which cases the edges of the next branch are, for coverage: see [`crate::statements::Cases`].
    pub cases: Option<crate::statements::Cases>,
    pub rules: Rules,
    pub(crate) unknown: &'a Unknown,
    outcomes: HashMap<*const Tree, &'a Outcome>,
    /// Where level 01 and 77 items start. Not for those of the LINKAGE SECTION
    /// which are not parameters.
    pub(crate) records: HashMap<ItemId, (Area, usize)>,
    /// Where records of the program itself end, by where they start.
    pub(crate) extents: HashMap<usize, usize>,
    pub externals: Vec<External>,
    pub based: Vec<Based>,
    /// [MF] The names which stand for the storage at the address in a pointer: the record of
    /// [`Self::based`] they are in, and the name of the pointer (see `pointers.rs`).
    pub(crate) dereferenced: HashMap<*const Tree, (usize, Rc<Tree>)>,
    pub uses_pointers: Cell<bool>,
    /// [MF] The kind of switches which the statements of the program use, and the first name of one, see `Lowerer::switch_kind`.
    #[allow(clippy::type_complexity)]
    pub(crate) switches: std::cell::RefCell<Option<((bool, bool), Rc<Tree>)>>,
    /// See [`Program::holds_host_variables`].
    pub holds_host_variables: Cell<bool>,
    /// See [`Program::numbers_of_records`].
    pub(crate) numbers_of_records: std::cell::RefCell<Vec<crate::RecordNumbers>>,
    /// [MF] Where EXIT PROGRAM closes the files of the program: with RM.
    pub closing_exits: Vec<Position>,
    /// [MF] Where a DBCS literal can be: `None` where it cannot, else whether one was lowered.
    pub(crate) dbcs_literals: Cell<Option<bool>>,
    /// [MF] The MOVE being lowered moves a DBCS literal.
    pub(crate) moved_dbcs_literal: Cell<bool>,
    /// [MF] `old_nchar_literal` has taken a quoted literal for an NCHAR literal, see `value_or_dbcs_literal`.
    pub(crate) quoted_dbcs_literal: Cell<bool>,
    /// [MF] Whether DBSPACE is turned, the other setting than the program has, for the statement or data description which
    /// is lowered (`sem::Program::dbcs_space_turned`, HHBUCHCOMP08): what [`Self::micro_focus_dbcs`] gives for the DBCS
    /// space of items and SPACE there. The programs it is in share it, as the same statement is lowered for all of them: a
    /// GLOBAL item of one around it, used in a statement of this one, has the setting of that statement.
    pub(crate) dbcs_space_turned: Rc<Cell<bool>>,
    /// Where the literal being lowered is written, when that is not the node which uses it: the
    /// definition of a constant, the VALUE of an item. [`Lowerer::bytes_of`] finds the codes of its
    /// characters there; see [`Lowerer::with_codes_of`].
    pub(crate) codes_of: std::cell::RefCell<Option<Rc<Tree>>>,
    /// [MF] The condition being lowered is that of IF, EVALUATE or PERFORM UNTIL, whose comparisons DBSPACE"MIXED"
    /// defines (HRCDRHCDIR2J), see `Lowerer::texts`.
    pub(crate) mixed_defined: Cell<bool>,
    /// [MF] The warning of the point UDI007 (the default of DBCS, `Settings::dbcs_level`) where the
    /// policy accepted it and a DBCS item or literal needed the level.
    pub(crate) dbcs_notice: std::cell::RefCell<Option<cobaltite_rules::unspecified::Notice>>,
    /// The warnings of the other points of the registry which the policy accepted while the program was lowered
    /// (docs/unspecified-behaviour.md), as UDT042 and UDT043.
    pub(crate) notices: std::cell::RefCell<Vec<cobaltite_rules::unspecified::Notice>>,
    /// See [`crate::Program::as_first`].
    pub(crate) as_first: std::cell::RefCell<AsFirst>,
    /// See [`crate::Program::is_suite`].
    pub(crate) is_suite: bool,
    /// See [`crate::Program::reported`].
    pub(crate) reported: std::cell::RefCell<Vec<Error>>,
    /// See [`crate::Program::moves_floats`]: a VALUE or INITIALIZE gives a COMP-1 or COMP-2 item a number.
    pub(crate) moves_floats: Cell<bool>,
    /// See [`crate::Program::unsettled`].
    pub(crate) unsettled: std::cell::RefCell<std::collections::BTreeSet<&'static str>>,
    pub parameters: Vec<ItemId>,
    /// [MF] The copies BY CONTENT and BY VALUE of a whole formal parameter, see [`crate::Program::parameter_copies`].
    pub(crate) parameter_copies: Vec<(usize, usize)>,
    /// See [`crate::Program::any_lengths`].
    pub(crate) any_lengths: Vec<crate::AnyLengthParameter>,
    /// The first bytes of the hidden counts of parameters with ANY LENGTH, which are -1.
    pub(crate) any_length_values: Vec<(usize, Vec<u8>)>,
    /// The place of each parameter with ANY LENGTH, by its item.
    pub(crate) any_length_places: HashMap<ItemId, Place>,
    /// Whether this unit is a function of the user.
    pub(crate) is_function: bool,
    /// See [`crate::Program::copied_parameters`].
    pub(crate) copied_parameters: Vec<crate::CopiedParameter>,
    /// See [`crate::Program::prototype_copies`].
    pub(crate) prototype_copies: Vec<Position>,
    /// See [`crate::Program::bit_items`].
    pub(crate) bit_items: Vec<(Position, String)>,
    /// See [`crate::Program::untold_arguments`].
    pub(crate) untold_arguments: Vec<(String, Position, String)>,
    /// [MF] The bit data item or bit group whose place is being lowered as bits, see `bits.rs`; elsewhere it is refused.
    pub(crate) bits_shown: Cell<Option<ItemId>>,
    /// [MF] Set where BOOLEAN-OF-INTEGER, which is lowered next, can be, see `booleans.rs`: whether its argument-2 has to be a
    /// literal there. Elsewhere it is refused.
    pub(crate) takes_boolean: Cell<Option<bool>>,
    /// [MF] The VALUE clauses of bit data items.
    pub(crate) bit_values: Vec<crate::bits::BitValue>,
    /// The names after USING of the header, and whether they are BY VALUE.
    pub(crate) names: Vec<(ItemId, bool)>,
    /// See [`Program::entry_parameters`].
    pub(crate) entry_parameters: Vec<ItemId>,
    /// The records which others redefine whose storage has several parameters, for which UCA078 is accepted: a statement which gives
    /// one of the records an address gives it to all, see `one_storage.rs`.
    pub(crate) moved_together: HashSet<ItemId>,
    /// [MF] The records which a parameter redefines, and which keep a link of their own with STICKY-LINKAGE, see `one_storage.rs`.
    pub(crate) kept_apart: HashSet<ItemId>,
    /// [MF] The names after USING of each ENTRY statement, see `names_of_entries`; `None`: their error is told.
    pub(crate) entry_names: HashMap<*const Tree, Option<crate::taking::Named>>,
    /// What is after RETURNING in the header.
    pub returning: Option<ItemId>,
    /// See [`Program::returning_storage`].
    returning_storage: Option<Range<usize>>,
    /// See [`Program::has_giving`].
    pub has_giving: bool,
    /// See [`Program::returning_is_first`].
    pub returning_is_first: bool,
    /// [MF] The mnemonic names of CALL-CONVENTION, see `conventions_of`.
    pub call_conventions: Vec<(String, String)>,
    local: Vec<Range<usize>>,
    /// See [`Program::is_recursive`].
    pub is_recursive: bool,
    /// For each file of the program; `None` if it is not supported. Then
    /// `outer_files`, which are those of programs around it.
    pub files: Vec<Option<File>>,
    pub outer_files: Vec<(sem::ProgramId, FileId)>,
    /// Its declaratives for files of these programs, and for modes; with
    /// whether they are GLOBAL.
    pub by_file: Vec<((sem::ProgramId, FileId), Declarative, bool)>,
    pub by_mode: Vec<(Declarative, bool)>,
    /// Where its index names are: in its own area, or with EXTINDEX of Micro Focus in an EXTERNAL one.
    pub(crate) indexes: Vec<(Area, usize)>,
    /// The indexes of each call which the program can read before a call gave them a value (T1350).
    pub(crate) unset_indexes: Vec<crate::UnsetIndex>,
    /// By the address of an index of this program which `unset_indexes` has: its name and the address of its byte.
    pub(crate) unset_by_address: HashMap<usize, (String, usize)>,
    size: usize,
    pub return_code: Place,
    pub sort_return: Option<Place>,
    /// MS: the special registers LIN and COL.
    pub lin_col: Option<(Place, Place)>,
    /// Those of XML and JSON, in the outermost program.
    pub registers: crate::markup::Registers,
    /// Which programs of the source unit read JSON-STATUS, known in the outermost one.
    pub(crate) status_readers: crate::markup::StatusReaders,
    pub asks_exceptions: std::cell::Cell<bool>,
    /// The arithmetic statement being lowered rounds all its receivers, see
    /// `rounds_after_floating` of the settings.
    pub rounds_all: Cell<bool>,
    /// [MF] The COMP-1 and COMP-2 items which were looked at: see `floating_stores.rs`.
    pub(crate) moved_without_decimals: std::cell::RefCell<HashMap<ItemId, bool>>,
    /// An arithmetic statement with ARITH(EXTEND) is being lowered: its operands and receivers can be COMP-1 or
    /// COMP-2 items, which `Lowerer::extended_floats` checks for the whole statement.
    pub floats_by_statement: Cell<bool>,
    /// In DIVIDE with CHECKDIV"ACOS", where the divisor is known not to be zero, see `Lowerer::divide`.
    pub divides_by_not_zero: Cell<bool>,
    /// How many operations more than the source the multiplications into which `**` by integral literals was
    /// expanded have (n - 2 for each, as `**` was one), since it was set to 0, so that
    /// ARITHMETIC"OSVS" can tell a single pair of operands in the source (GC26-3857-3, p. 419).
    pub power_products: Cell<isize>,
    /// Those of the expression of the COMPUTE being lowered, for `compute_for`.
    pub computed_products: Cell<Option<isize>>,
    /// An item whose value is undefined in the statements being lowered, and the first of them
    /// which reads it: see `accept_from_outside`.
    pub undefined: Option<(Place, Option<String>)>,
    /// The item which is undefined in the statements of the next [`Lowerer::branch`] for its
    /// first phrase, as ON EXCEPTION; and what in them read it.
    pub undefined_on_failure: Option<Place>,
    pub undefined_read: Option<String>,
    /// The order of characters.
    pub order: crate::environment::Order,
    /// For each file the first one with its records at the same place.
    areas: Vec<FileId>,
    pub blocks: Vec<Block>,
    /// The one which operations are added to.
    pub current: BlockId,
    /// For each section and paragraph.
    pub starts: Vec<BlockId>,
    pub ends: Vec<BlockId>,
    /// The paragraphs of which ALTER changes the GO TO.
    pub altered: HashSet<ProcedureId>,
    /// DEBUG-ITEM and what it is for, with WITH DEBUGGING MODE.
    pub debugging: Option<Rc<crate::debugging::Debugging>>,
    /// The sections with USE FOR DEBUGGING.
    pub debug_sections: HashSet<ProcedureId>,
    /// Whether these sections can be run: see [`lower_debugging`].
    pub debugs: bool,
    /// Whether what is lowered is in one of these, or in another declarative.
    pub is_debugging: bool,
    pub is_declarative: bool,
    /// Of the statement which is lowered, until a section was told of it.
    pub mentions: Option<crate::debugging::Mentions>,
    /// What new blocks have for [`Block::segment`].
    pub segment: Option<u8>,
    /// [MF] SPZERO of the statement which is lowered, `None` outside statements: what [`crate::Block::spaces_zero`] has for the
    /// operations it adds (HRCDRHCDIR64).
    pub spaces_zero: Option<bool>,
    /// Where the checks of the operands of the statement which is lowered go, see `shared.rs`: a block, and before which operation.
    pub shared_at: Option<(BlockId, usize)>,
    /// What the statement which is lowered has changed so far, see `when.rs`.
    pub(crate) turn: Option<crate::when::Turn>,
    /// What the MOVE which is lowered sends, if it is kept, and the items of all which were, by the addresses of their bytes: `held.rs`.
    pub(crate) sender: Option<crate::held::Sender>,
    /// The COMP-5 item behind each packed number of TRUNC"ACU", by the address of that (`cut_numbers`).
    pub(crate) cut_receivers: HashMap<usize, Place>,
    pub(crate) sender_items: Vec<(usize, Place)>,
    /// What the INITIALIZE which was lowered last has held, for the sections of USE FOR DEBUGGING behind it.
    pub(crate) now_held: Option<crate::held::NowHeld>,
    /// The addresses of the copies of arguments.
    pub(crate) argument_copies: Vec<usize>,
    /// By which statements the lines of copied files came in: see [`crate::syntax::copied_lines`].
    pub(crate) copied_lines: crate::syntax::CopiedLines,
    /// The statements so far, see [`crate::Program::statements`].
    pub statements: Vec<crate::Statement>,
    /// Phrases which belong to another statement than the one they are in.
    pub taken: Vec<Rc<Tree>>,
    pub reports: Vec<crate::reports::Report>,
    /// The one which is being described.
    pub current_report: Option<usize>,
    /// The sections and paragraphs, and what was added for reports.
    pub procedures: Vec<String>,
    /// The entries of the SCREEN SECTION.
    pub screens: Vec<crate::screens::Entry>,
    pub cursors: Vec<Cursor>,
    /// The DECLARE of each of `cursors`, by its index, for the codes of its query which OPEN sends.
    pub(crate) declarations: Vec<Rc<Tree>>,
    /// The statements which DECLARE STATEMENT puts at a database: the name, AT, and whether
    /// it is in this program.
    pub statements_at: Vec<(String, Rc<Tree>, bool)>,
    /// What EXEC SQL VAR gives each host variable, by its item (Pro*COBOL Programmer's Guide
    /// 10.2, chapter 4).
    pub sql_vars: HashMap<(ProgramId, ItemId), cobaltite_runtime::sql::External>,
    /// The dimension of each host table from EXEC SQL ARRAYLEN, by its item: the host variable,
    /// its name, and whether it has EXECUTE (G 6-12, 6-13).
    pub arraylens: HashMap<(ProgramId, ItemId), (Target, Rc<Tree>, bool)>,
    /// The parts of the SQLCA which HiRDB adds, or GEN-SQLCA of OpenESQL.
    pub sqlca: Vec<Place>,
    /// The starting values of that of GEN-SQLCA, which is in the memory of the program.
    pub(crate) sqlca_values: Vec<(usize, Vec<u8>)>,
    pub communications: Vec<Communication>,
    /// For parameterized sections.
    pub(crate) sections: crate::sections::Sections,
    /// [MF] The functions of the user which the unit refers to.
    pub(crate) callees: HashMap<ProgramId, Rc<Lowerer<'a>>>,
    /// [MF] The results of functions of the user in the statement which is lowered, by the node of the reference.
    pub(crate) activated: HashMap<*const Tree, crate::activations::Activated>,
    /// [MF] The activations prepared for the statement which is lowered, by the node of the reference.
    pub(crate) prepared: HashMap<crate::activations::PreparedKey, crate::activations::Prepared>,
    pub cics_area: Option<CicsArea>,
    /// The DL/I interface block, in a program with EXEC DLI.
    pub dib: Option<Place>,
    /// The program starts at its ENTRY 'DLITCBL', which is its first statement.
    pub starts_at_entry: bool,
    /// [MF] The entry points of its ENTRY statements.
    pub entries: Vec<crate::Entry>,
    /// For each SQL statement.
    pub whenever: HashMap<*const Tree, crate::sql::Whenever>,
    /// For each SQL statement: the CONTEXT USE before it.
    pub contexts: HashMap<*const Tree, crate::sql::ContextUse>,
    /// For each SQL statement after an EXEC ORACLE OPTION of ORACA, SELECT_ERROR, PREFETCH or MEMFORPREFETCH: what they set.
    pub inline_options: HashMap<*const Tree, crate::sql::InlineOptions>,
    pub errors: Vec<Error>,
}

/// Makes programs from those of the model: one for each, in the same order.
pub fn lower(model: &sem::Model, options: Options) -> std::result::Result<Vec<Program>, Vec<Error>> {
    lower_debugging(model, options, true)
}

/// As [`lower`], but if `debugs` is false, sections with USE FOR DEBUGGING are left out, as
/// if the debugging switch is never on when the program runs: they are comments, and nothing
/// is done for them after the statements.
pub fn lower_debugging(model: &sem::Model, options: Options, debugs: bool) -> std::result::Result<Vec<Program>, Vec<Error>> {
    lower_as(model, options, debugs, false)
}

/// As [`lower_debugging`], with the points which lowering accepted also for a program whose lowering failed: they are not
/// in a [`Program`], and tell what would be done where it was accepted (as UAR012 with another function which is refused).
pub fn lower_debugging_noting(model: &sem::Model, options: Options, debugs: bool) -> (std::result::Result<Vec<Program>, Vec<Error>>, Vec<cobaltite_rules::unspecified::Notice>) {
    let mut lost = Vec::new();
    let lowering = lower_as_noting(model, options, debugs, false, &mut lost);
    (lowering, lost)
}

/// As [`lower_debugging`], of a source whose first program is a test suite of Micro Focus, see [`Program::is_suite`].
pub fn lower_suite(model: &sem::Model, options: Options, debugs: bool) -> std::result::Result<Vec<Program>, Vec<Error>> {
    lower_as(model, options, debugs, true)
}

/// As [`lower_suite`], with what [`lower_debugging_noting`] adds.
pub fn lower_suite_noting(model: &sem::Model, options: Options, debugs: bool) -> (std::result::Result<Vec<Program>, Vec<Error>>, Vec<cobaltite_rules::unspecified::Notice>) {
    let mut lost = Vec::new();
    let lowering = lower_as_noting(model, options, debugs, true, &mut lost);
    (lowering, lost)
}

fn lower_as(model: &sem::Model, options: Options, debugs: bool, has_suite: bool) -> std::result::Result<Vec<Program>, Vec<Error>> {
    lower_as_noting(model, options, debugs, has_suite, &mut Vec::new())
}

fn lower_as_noting(model: &sem::Model, options: Options, debugs: bool, has_suite: bool, lost: &mut Vec<cobaltite_rules::unspecified::Notice>) -> std::result::Result<Vec<Program>, Vec<Error>> {
    // [MF] A condition which differs by the platform, which is not known: the text of one platform was read, or of both side by side, so
    // nothing else which would be told is about the program as it is meant.
    let by_platform = model.programs.iter().flat_map(|p| &p.refused).filter(|(node, _)| sem::differs_by_platform(node));
    let by_platform: Vec<Error> = by_platform.map(|(node, why)| Error { position: position(node), text: why.clone() }).collect();
    if !by_platform.is_empty() {
        return Err(by_platform);
    }
    let whole = |text: &str| vec![Error { position: Position::default(), text: text.into() }];
    let addresses = Rc::new(crate::one_storage::Addresses::of(model));
    let known = |settings: &cobaltite_rules::options::Settings| {
        let rules = &settings.rules;
        match rules.for_programs() {
            Ok(decided) => Ok((decided.rules, Unknown { name: rules.name.clone(), scope: rules.scope(), keys: decided.unknown, refused: decided.refused, notices: decided.notices, after_table: rules.storage.after_variable_table, address: rules.storage.address, addresses: addresses.clone() })),
            Err(missing) => {
                let what = match missing.as_slice() {
                    all if all.len() <= 3 => format!("there is no rule for {}", all.join(", ")),
                    [first, second, rest @ ..] => format!("there are no rules for {first}, {second} and {} others", rest.len()),
                    _ => unreachable!("there are more than three"),
                };
                // [MF] Why P64 left RETURN-CODE not known (HRCDRHCDIR92, HRCDRHCDIR5S).
                let why = match (missing.contains(&"run.return-code"), &settings.return_code_unknown) {
                    (true, Some(why)) => format!(": {why}"),
                    _ => String::new(),
                };
                Err(whole(&format!("it is not known how {} executes programs: {what}{why}", rules.name)))
            }
        }
    };
    crate::operands::fill_binaries(model.pro_cobol && model.programs.iter().any(|p| {
        use cobaltite_rules::unspecified::{registry, Decision};
        matches!(registry().decide("USQ097", &p.settings.rules.unspecified), Decision::Accept { .. })
    }));
    let rules = model.programs.iter().map(|p| known(&*p.settings)).collect::<std::result::Result<Vec<_>, _>>()?;
    if model.programs.is_empty() {
        return Err(whole(sem::source_units::NO_PROGRAM));
    }
    // [MF] A name such as A#C was read as two, so nothing else which would be told is about the program as it is meant.
    let no_names = model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == sem::ids::NAMES_NUMBER_SIGN);
    let no_names: Vec<Error> = no_names.map(|i| Error { position: position(&i.node), text: i.text.clone() }).collect();
    if !no_names.is_empty() {
        return Err(no_names);
    }
    // [MF] The same of a source whose functions are told of.
    if let Some(errors) = Lowerer::of_functions(model) {
        return Err(errors);
    }
    // The first values of the items are computed while the programs are lowered, for which their descriptions have to be right.
    let is_of_data = |i: &sem::Issue| i.certainty == Certainty::Sure && (i.id.starts_with("check.data.") || i.id.starts_with("check.types."));
    if model.programs.iter().flat_map(|p| &p.issues).any(is_of_data) {
        let mut all: Vec<Error> = Vec::new();
        for e in model.programs.iter().flat_map(crate::prototypes::errors) {
            if !all.contains(&e) {
                all.push(e);
            }
        }
        return Err(all);
    }
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    // Pro*COBOL: WHENEVER holds to the end of the source file, also in the program units after
    // the one in which it is (Pro*COBOL Programmer's Guide 10.2, 8-15, E-69).
    let whenever = model.pro_cobol.then(|| {
        let root = std::iter::successors(Some(model.programs[0].node.clone()), |n| n.parent()).last().expect("it has a root");
        crate::sql::whenever_across_units(&root)
    });
    // Those which contain others come before these.
    let mut known: Vec<Outer> = Vec::new();
    // [MF] Where each program of the model is in `out`: a prototype is left out, see `prototypes.rs`.
    let mut places: Vec<Option<usize>> = Vec::new();
    for id in 0..model.programs.len() {
        if model.programs[id].is_prototype() {
            known.push(None);
            places.push(None);
            for e in crate::prototypes::errors(&model.programs[id]) {
                if !errors.contains(&e) {
                    errors.push(e);
                }
            }
            continue;
        }
        places.push(Some(places.iter().flatten().count()));
        if let Some(why) = model.programs[id].settings.why_not_run().filter(|_| model.programs[id].parent.is_none()) {
            errors.push(Error { position: position(&model.programs[id].node), text: why.into() });
        }
        let outer = model.programs[id].parent.and_then(|p| known[p].clone());
        let callees = model.programs[id].activations.iter().filter_map(|a| Some((a.function, known.get(a.function)?.clone()?))).collect();
        let is_not_started = |q: &sem::Program| q.is_prototype() || sem::user_functions::is_function(q);
        let is_first = !is_not_started(&model.programs[id]) && model.programs[..id].iter().all(is_not_started);
        let mut lowerer = None;
        // What the runtime makes of constants, as the values of items, is in the characters of the program.
        let charset = if model.programs[id].settings.rules.storage.ebcdic == Some(true) { Charset::Ebcdic } else { Charset::Ascii };
        let lowered = charset::within(charset, || program(model, id, options.utf8, options.coverage, debugs, has_suite && is_first, (rules[id].0, &rules[id].1), (outer, callees), whenever.as_ref(), &mut lowerer));
        let lowered = match lowered {
            Ok(p) if p.ebcdic => match crate::ebcdic::refused(&p) {
                refused if refused.is_empty() => Ok(p),
                refused => Err(refused),
            },
            other => other,
        };
        let lowered = match (lowered, &lowerer) {
            (Ok(mut p), Some(l)) => match crate::looked_at::settle(&mut p, &rules[id].1, l) {
                errors if errors.is_empty() => Ok(p),
                errors => Err(errors),
            },
            (lowered, _) => lowered,
        };
        let failed_notices = match &lowered {
            Err(_) => lowerer.as_ref().map(|l| l.unspecified_notices()).unwrap_or_default(),
            Ok(_) => Vec::new(),
        };
        known.push(lowerer.map(Rc::new));
        match lowered {
            Ok(p) => out.push(p),
            Err(all) => {
                for notice in failed_notices {
                    if !lost.iter().any(|n| n.code == notice.code) {
                        lost.push(notice);
                    }
                }
                // What is in a program is in the one which contains it as well.
                for e in all {
                    if !errors.contains(&e) {
                        errors.push(e);
                    }
                }
            }
        }
    }
    if errors.is_empty() && out.is_empty() {
        return Err(whole("there is no program, only prototypes, which are never executed (HRLHLHPDF601)"));
    }
    // [MF] A source of functions only: nothing starts them (HRLHLHPDFX08).
    if let (true, Some(first)) = (errors.is_empty() && out.iter().all(|p: &Program| matches!(p.unit, Unit::Function)), model.programs.iter().find(|p| !p.is_prototype())) {
        let text = "not supported: there is no program to start, only functions, which run where a program refers to them (HRLHLHPDFX08)";
        errors.push(Error { position: position(&first.node), text: text.into() });
    }
    if errors.is_empty() {
        out = crate::activations::behind_programs(out, &mut places);
        for p in &mut out {
            p.parent = p.parent.and_then(|parent| places[parent]);
        }
    }
    if errors.is_empty() && agree_on_files(&mut out) {
        errors.extend(out.iter().flat_map(|p| wrong_files(&p.blocks, |f| Some(&p.files[f]), p.rewrites_lines)));
    }
    // Not with an error: then the parents are not yet the places in `out`, and a program could be its own parent.
    if errors.is_empty() {
        crate::library::follow_statuses(&mut out);
        errors.extend(crate::chains::lowering_refused(&out).into_iter().map(|(_, position, text)| Error { position, text }));
        if errors.is_empty() {
            errors.extend(crate::chains::refused(&out).into_iter().map(|(_, position, text)| Error { position, text }));
        }
        // Each program lowered and only their CHAINs are refused: what was accepted in them is told with the refusal.
        if !errors.is_empty() {
            for notice in out.iter().flat_map(|p| &p.unspecified_notices) {
                if !lost.iter().any(|n| n.code == notice.code) {
                    lost.push(notice.clone());
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

/// Puts the programs of several source files together.
pub fn join(files: Vec<Vec<Program>>) -> Vec<Program> {
    let mut out: Vec<Program> = Vec::new();
    for programs in files {
        let before = out.len();
        out.extend(programs.into_iter().map(|p| Program { parent: p.parent.map(|i| i + before), source: p.source + before, ..p }));
        // Only the first program of the run starts it, see [`crate::undefined::not_first`].
        out[before.max(1)..].iter_mut().for_each(crate::undefined::not_first);
    }
    crate::library::follow_statuses(&mut out);
    out
}

/// `lowerer` gets what the programs in this one need of it.
fn program<'a>(
    model: &'a sem::Model,
    id: sem::ProgramId,
    utf8: bool,
    coverage: bool,
    debugs: bool,
    is_suite: bool,
    (rules, unknown): (Rules, &'a Unknown),
    (outer, callees): (Outer<'a>, HashMap<ProgramId, Rc<Lowerer<'a>>>),
    whenever: Option<&HashMap<*const Tree, crate::sql::Whenever>>,
    lowerer: &mut Option<Lowerer<'a>>,
) -> std::result::Result<Program, Vec<Error>> {
    let p = &model.programs[id];
    let wrong = |text: String| vec![Error { position: position(&p.node), text }];
    if let Some((node, text)) = sem::source_units::cause(p) {
        return Err(vec![Error { position: position(node), text: text.into() }]);
    }
    // Told with the program before it.
    if sem::source_units::is_rest(model, id) {
        return Err(Vec::new());
    }
    // [MF] FUNCTION-ID; the other dialects do not execute it.
    let is_function = sem::user_functions::is_function(p) && p.settings.rules.dialect().user_functions;
    let unit = if is_function { Some("function") } else { crate::objects::unit_node(&p.node) };
    // [MF] A program without PROGRAM-ID has the name of its file (HRLHLHPDFX01), if it is the first one there: the others have none.
    let by_file = !p.name.is_empty() && p.node.has_child("programDefinition") && below(&p.node, "programIdParagraph").is_none();
    let heading = match unit {
        None => below(&p.node, "programIdParagraph").filter(|_| !p.is_object).or_else(|| by_file.then(|| p.node.clone())),
        Some("class") => below(&p.node, "classIdParagraph"),
        // [MF] The class initialization code has no header of its own.
        Some("method") if crate::objects::is_class_initialization(&p.node) => Some(p.node.clone()),
        Some("method") => below(&p.node, "methodIdParagraph"),
        Some("function") => below(&p.node, "functionIdParagraph"),
        Some("factory" | "object") => Some(p.node.clone()),
        _ => None,
    };
    let Some(heading) = heading else {
        // A COPY or REPLACE between two programs makes such a unit, and tells more than that it is none. Then what the
        // analysis refused in it, as INVOKED in a call prototype (the point UCA017, refused by default), so that a refusal
        // of a point names its code here too.
        let mut errors = crate::syntax::errors_of_gaps(p);
        errors.extend(p.refused.iter().map(|(node, why)| Error { position: position(node), text: why.clone() }));
        let text = match (sem::operator_symbol(&p.node), p.name.as_str()) {
            (Some(symbol), _) => format!("not supported: OPERATOR-ID {symbol}, as only managed COBOL has operators and Cobaltite does not execute managed COBOL (HRLHLHPDFX11)"),
            (None, "") => sem::source_units::why_no_program(model, id),
            (None, name) => format!("not supported: {name} is not a program"),
        };
        errors.push(Error { position: position(&sem::source_units::first_word(p)), text });
        return Err(errors);
    };
    // "PGMNAME(LONGMIXED)" in the Programming Guide of IBM: "all program-name definitions must be
    // specified using the literal format of the program-name in the PROGRAM-ID paragraph".
    let is_literal = || below(&heading, "programName").or_else(|| below(&heading, "name")).is_some_and(|n| text_of(&n).starts_with(['"', '\'']));
    if unit.is_none() && rules.program_names == cobaltite_rules::ProgramNames::IbmLongMixed && !is_literal() {
        return Err(wrong(format!("{} is not a literal, which PROGRAM-ID needs with PGMNAME(LONGMIXED)", p.name)));
    }
    // A class, and its factory and object definitions, only have data; for Micro Focus a class
    // may have a PROCEDURE DIVISION, which initializes it (11.4.2).
    let is_data = matches!(unit, Some("class" | "factory" | "object"));
    let division = below(&p.node, "procedureDivision").filter(|_| !is_data || unit == Some("class") && rules.objects == cobaltite_rules::Objects::MicroFocus);
    // [MF] An ABSTRACT method can be without one: its "PROCEDURE DIVISION must be empty" (HRLHLHPDFX06).
    let is_abstract = || unit == Some("method") && rules.objects == cobaltite_rules::Objects::MicroFocus && crate::objects::is_abstract_method(&heading);
    // [MF] "The Procedure Division is optional" in a program (HRLHLHPDF601): one without it does nothing.
    let can_be_without = unit.is_none() && p.settings.rules.optional_procedure_division == Some(true);
    if let Some(why) = sem::source_units::sentences_alone(p) {
        return Err(vec![Error { position: position(&sem::source_units::first_word(p)), text: why }]);
    }
    if division.is_none() && !is_data && !can_be_without && !is_abstract() {
        // It can be in a copybook which was not read.
        let mut errors = crate::syntax::errors_of_gaps(p);
        // Text behind a comment-entry tells what became of the header, if that is in the comment.
        let behind: Vec<Error> = p.issues.iter().filter(|i| i.id == sem::ids::SYNTAX_TEXT_BEHIND_COMMENT).map(|i| Error { position: position(&i.node), text: i.text.clone() }).collect();
        errors.extend(match sem::source_units::why_no_statements(p) {
            _ if !behind.is_empty() => behind,
            Some((node, text)) => vec![Error { position: position(&node), text }],
            None => wrong(format!("{} has no PROCEDURE DIVISION", p.name)),
        });
        return Err(errors);
    }
    let says = |word: &str| unit.is_none() && parts(&heading).iter().any(|p| matches!(p, crate::syntax::Part::Word(w) if w == word));
    // For Micro Focus a LOCAL-STORAGE SECTION makes a program recursive, even without records,
    // and so does a recursive program which contains it (HRLHLHPDFX02, HRLHLHPDF306). The one around it counts even
    // where it was refused and so has no lowering: `Program::is_recursive` of the analysis has it.
    let by_storage = rules.recursion == cobaltite_rules::Recursion::MicroFocus
        && (below(&p.node, "localStorageSection").is_some()
            || outer.as_ref().is_some_and(|o| o.is_recursive)
            || p.parent.and_then(|q| model.programs.get(q)).is_some_and(|o| o.is_recursive));
    // Moved to cobaltite-semantics (`Program::is_recursive`), which `index_is_of_each_call` asks there too.
    let is_recursive = p.is_recursive;
    let dbcs_space_turned = outer.as_ref().map_or_else(Rc::default, |o| o.dbcs_space_turned.clone());
    let l = lowerer.insert(Lowerer {
        program: p,
        model,
        kept: Default::default(),
        hirdb: model.hirdb,
        db2: model.db2,
        oracle: model.pro_cobol.then_some(model.oracle),
        source_bytes: &model.source_bytes,
        open_esql: p.settings.open_esql.or(model.open_esql.then(Default::default)),
        error_map: p.settings.error_map.clone(),
        id,
        programs_named: model.programs.iter().filter(|q| !q.is_prototype()).flat_map(NamedProgram::of).collect(),
        cut_programs: model.programs.iter().filter(|q| !q.is_prototype()).filter_map(cut_name).collect(),
        called_names: Default::default(),
        nested_named: model.programs.iter().filter(|q| q.parent.is_some()).map(|q| q.name.as_str()).collect(),
        externals: outer.as_ref().map_or(Vec::new(), |o| o.externals.clone()),
        outer,
        outer_files: Vec::new(),
        by_file: Vec::new(),
        by_mode: Vec::new(),
        utf8,
        coverage,
        probes: Vec::new(),
        decisions: Vec::new(),
        statement_at: HashMap::new(),
        numbers: if coverage { p.flow.statement_numbers(&p.node) } else { HashMap::new() },
        within: Vec::new(),
        cases: None,
        rules,
        unknown,
        outcomes: p.references.iter().map(|r| (Rc::as_ptr(&r.node), &r.outcome)).collect(),
        records: HashMap::new(),
        extents: HashMap::new(),
        based: Vec::new(),
        dereferenced: HashMap::new(),
        uses_pointers: Cell::new(false),
        switches: std::cell::RefCell::new(None),
        holds_host_variables: Cell::new(false),
        numbers_of_records: Default::default(),
        closing_exits: Vec::new(),
        dbcs_literals: Cell::new(None),
        moved_dbcs_literal: Cell::new(false),
        quoted_dbcs_literal: Cell::new(false),
        dbcs_space_turned,
        codes_of: Default::default(),
        mixed_defined: Cell::new(false),
        dbcs_notice: std::cell::RefCell::new(None),
        notices: Default::default(),
        as_first: Default::default(),
        is_suite,
        reported: Default::default(),
        moves_floats: Cell::new(false),
        unsettled: Default::default(),
        parameters: Vec::new(),
        parameter_copies: Vec::new(),
        any_lengths: Vec::new(),
        any_length_values: Vec::new(),
        any_length_places: HashMap::new(),
        is_function: false,
        copied_parameters: Vec::new(),
        prototype_copies: Vec::new(),
        bit_items: Vec::new(),
        untold_arguments: Vec::new(),
        bits_shown: Cell::new(None),
        takes_boolean: Cell::new(None),
        bit_values: Vec::new(),
        names: Vec::new(),
        entry_parameters: Vec::new(),
        moved_together: HashSet::new(),
        kept_apart: HashSet::new(),
        entry_names: HashMap::new(),
        returning: None,
        returning_storage: None,
        has_giving: false,
        returning_is_first: false,
        call_conventions: crate::conventions::conventions_of(model, id),
        local: Vec::new(),
        is_recursive,
        files: Vec::new(),
        indexes: Vec::new(),
        unset_indexes: Vec::new(),
        unset_by_address: HashMap::new(),
        size: 0,
        return_code: hidden("RETURN-CODE", 0, crate::rules::return_code(&rules, p.settings.return_code_comp5).digits),
        sort_return: None,
        lin_col: None,
        registers: Vec::new(),
        status_readers: Default::default(),
        asks_exceptions: Default::default(),
        rounds_all: Cell::new(false),
        moved_without_decimals: Default::default(),
        floats_by_statement: Cell::new(false),
        divides_by_not_zero: Cell::new(false),
        power_products: Cell::new(0),
        computed_products: Cell::new(None),
        undefined: None,
        undefined_on_failure: None,
        undefined_read: None,
        order: None,
        areas: Vec::new(),
        blocks: Vec::new(),
        current: 0,
        starts: Vec::new(),
        ends: Vec::new(),
        altered: HashSet::new(),
        debugging: None,
        debug_sections: HashSet::new(),
        debugs,
        is_debugging: false,
        is_declarative: false,
        mentions: None,
        segment: None,
        spaces_zero: None,
        shared_at: None,
        turn: None,
        sender: None,
        cut_receivers: HashMap::new(),
        sender_items: Vec::new(),
        now_held: None,
        argument_copies: Vec::new(),
        copied_lines: crate::syntax::copied_lines(&p.node.root()),
        statements: Vec::new(),
        taken: Vec::new(),
        reports: Vec::new(),
        current_report: None,
        procedures: p.procedures.iter().map(|x| x.name.clone()).collect(),
        screens: Vec::new(),
        cursors: Vec::new(),
        declarations: Vec::new(),
        statements_at: Vec::new(),
        sql_vars: HashMap::new(),
        arraylens: HashMap::new(),
        sqlca: Vec::new(),
        sqlca_values: Vec::new(),
        communications: Vec::new(),
        sections: Default::default(),
        callees,
        activated: HashMap::new(),
        prepared: HashMap::new(),
        cics_area: None,
        dib: None,
        starts_at_entry: false,
        entries: Vec::new(),
        whenever: HashMap::new(),
        contexts: HashMap::new(),
        inline_options: HashMap::new(),
        errors: Vec::new(),
    });
    l.check();
    l.names_of_functions();
    if let Err(e) = is_recursive.then(|| l.recursion(&heading, unit == Some("method") || by_storage)).unwrap_or(Ok(())) {
        l.fail(e);
    }
    if let Err(e) = l.check_debugging_lines() {
        l.fail(e);
    }
    l.order = l.program_order().unwrap_or_else(|e| {
        l.fail(e);
        l.native_order()
    });
    l.areas = l.record_areas().unwrap_or_else(|e| {
        l.fail(e);
        (0..p.files.len()).collect()
    });
    // [MF] Only managed COBOL describes the parameters and the returned item in the header itself (HRLHLHDPF602, boxed NET and
    // JVM; in parentheses HRLHLHPDFX06). `check` knows them; nothing of managed COBOL is executed.
    let in_header = cobaltite_semantics::described::in_header(p);
    for d in &in_header {
        let text = format!(
            "not supported: {} AS {} in the header, as only managed COBOL describes an item there and Cobaltite does not execute \
             managed COBOL: describe it in the LINKAGE SECTION (HRLHLHDPF602)",
            upper(&d.name),
            upper(&d.ty)
        );
        l.fail(Error { position: position(&d.name), text });
    }
    let header = match division.as_ref().filter(|_| in_header.is_empty()) {
        Some(division) => l.header(division).unwrap_or_else(|e| {
            l.fail(e);
            Default::default()
        }),
        None => Default::default(),
    };
    (l.parameters, l.names, l.returning, l.has_giving) = (header.parameters, header.names, header.returning, header.has_giving);
    l.returning_is_first = header.returning_is_first;
    l.copied_parameters = header.copied;
    if let Some(division) = &division {
        if l.parameters.is_empty() && l.returning.is_none() {
            match l.dli_entry(division) {
                Ok(Some(pcbs)) => (l.parameters, l.starts_at_entry) = (pcbs, true),
                Ok(None) => {}
                Err(e) => l.fail(e),
            }
        }
        (l.cics_area, l.parameters) = l.cics_header(division, l.parameters.clone());
        if let (true, Some(c)) = (l.cics_area.is_some(), l.copied_parameters.first()) {
            let name = p.items[c.item].name.as_deref().unwrap_or("FILLER");
            let text = format!("not supported: the parameter {name}, which is not in the LINKAGE SECTION, in a program for CICS, which gives it DFHEIBLK and DFHCOMMAREA");
            l.fail(Error { position: position(division), text });
        }
        for e in l.without_linkage() {
            l.fail(e);
        }
        if l.cics_area.is_some() && l.returning_is_first && l.has_giving {
            // CICS calls the program, with the EIB and the COMMAREA as its first parameters.
            let e = l.no_returning_first::<()>(division, "RETURNING in the header of a program for CICS").unwrap_err();
            l.fail(e);
        }
        if l.cics_area.is_some() {
            let (uses, errors) = l.eib_overlays(division);
            errors.into_iter().for_each(|e| l.fail(e));
            if let Some(area) = &mut l.cics_area {
                area.uses.extend(uses.into_iter().filter(|f| !area.uses.contains(f)).collect::<Vec<_>>());
            }
        }
        // The translator of CICS and IMS have parameters of their own.
        let parameters = l.parameters.clone();
        l.names.retain(|(i, _)| parameters.contains(i));
        if l.cics_area.is_some() {
            if let Err(e) = l.no_repeated_names(division) {
                l.fail(e);
            }
            // DFHCOMMAREA is the first argument after the EIB, wherever the header has it, and also where it does not name it.
            let of_header = std::mem::take(&mut l.names);
            l.names = parameters.iter().map(|&p| (p, of_header.iter().any(|n| n.0 == p && n.1))).collect();
        }
        l.names_of_entries(division);
    }
    l.is_function = is_function;
    l.decide_addresses();
    l.storage(model);
    if let Some(division) = &division {
        l.describe_dib(division);
    }
    if l.cics_area.is_some() {
        l.describe_eib();
    }
    let (mut by_value, returning) = l.passed_in_header().unwrap_or_else(|e| {
        l.fail(e);
        Default::default()
    });
    l.keep_values_of_method(&mut by_value);
    let takes = l.takes_of(&l.names).unwrap_or_else(|e| {
        l.fail(e);
        Default::default()
    });
    let unit = match unit {
        None => Ok(Unit::Program),
        Some("function") => Ok(Unit::Function),
        Some("class") => l.class_unit(),
        Some("factory") => l.objects_allowed(&p.node).and_then(|_| l.class_body_format(&p.node)).map(|_| Unit::Factory),
        Some("object") => l.objects_allowed(&p.node).map(|_| Unit::Object),
        _ => l.method_unit(&by_value, &returning),
    };
    let unit = unit.unwrap_or_else(|e| {
        l.fail(e);
        Unit::Program
    });
    if let Err(e) = l.object_working_storage(&unit) {
        l.fail(e);
    }
    if let Err(e) = l.file_section_of_paragraph(&unit) {
        l.fail(e);
    }
    l.static_in_copies(model);
    let shared = l.shared_by_objects(&unit);
    let mut values = l.markup_registers(model);
    let markup = values.len();
    values.extend(l.cleared());
    let first_given = values.len();
    values.extend(l.initial_values());
    values.extend(std::mem::take(&mut l.any_length_values));
    values.extend(std::mem::take(&mut l.sqlca_values));
    l.describe_files();
    l.check_wide_currency();
    l.describe_communications();
    values.extend(l.describe_debugging().unwrap_or_else(|e| {
        l.fail(e);
        None
    }));
    values.extend(l.describe_screens());
    // Every value the lowering gives, after `cleared`: the markup registers, VALUE clauses, ANY LENGTH, the SQLCA,
    // the DEBUGGING items and the screen items. The bytes after `cleared` are not "given" (DEFAULTBYTE does not count).
    let mut given: Vec<Range<usize>> = values[..markup].iter().map(|(a, b)| *a..*a + b.len()).collect();
    given.extend(values[first_given..].iter().map(|(a, b)| *a..*a + b.len()));
    let unset = if matches!(unit, Unit::Program) { l.unset(given) } else { Vec::new() };
    l.describe_outer_files();
    l.statements_at(model);
    // VAR and ARRAYLEN first, which the hosts of the query of a cursor have too (G 4-34).
    l.host_declarations(&p.node);
    l.declared_cursors(&p.node);
    l.foreign_cursors(model);
    l.declared_before_use(&std::iter::successors(Some(p.node.clone()), |n| n.parent()).last().expect("it has a root"));
    match &division {
        Some(division) => {
            match whenever {
                Some(all) => l.whenever = all.clone(),
                None => crate::sql::whenever(division, &mut Vec::new(), &mut l.whenever),
            }
            crate::sql::context_use(division, &mut None, &mut l.contexts);
            if l.oracle.is_some() {
                let root = std::iter::successors(Some(p.node.clone()), |n| n.parent()).last().expect("it has a root");
                l.inline_options = crate::sql::inline_options(&root);
            }
            l.entry_and_procedures(division);
            l.cursor_locators();
        }
        None => {
            l.current = l.block();
            l.leave_at_end();
        }
    }
    let sql_area = l.sql_area().unwrap_or_else(|e| {
        l.fail(e);
        SqlArea::default()
    });
    for e in wrong_files(&l.blocks, |f| l.files[f].as_ref(), rewrites_lines(&l.rules, &l.program.settings)) {
        l.fail(e);
    }
    l.numbers_into_floats();
    // LINK and XCTL find the program in the description of the input by the letters of its name as CALL does.
    if l.blocks.iter().any(|b| matches!(&b.end, End::Cics { command, .. } if matches!(command.command, CicsCommand::Link | CicsCommand::Xctl))) {
        l.uses_unsettled("run.program-names");
    }
    // [MF] HOSTFD (HRCDRHCDIR8S): what reaches a record area which is there only while its file is open in ways which
    // are not followed.
    crate::hostfd::refuse_in_blocks(l);
    crate::hostfd::refuse_select_items(l);
    // [MF] The files of INDD and OUTDD are external, too, and an ACCEPT or DISPLAY after the EXIT PROGRAM can be the first to name them.
    if l.files.iter().flatten().any(|f| f.by_directive) {
        for position in std::mem::take(&mut l.closing_exits) {
            let text = "not supported: EXIT PROGRAM with RM in a program whose ACCEPT or DISPLAY uses the file of INDD or OUTDD, as the page does not tell whether it closes external files";
            l.fail(Error { position, text: text.into() });
        }
    }
    // [MF] STICKY-LINKAGE without a value, as DIALECT sets it from 2.1 to 2.2 Update 1.
    if l.program.settings.links_untold && !(l.parameters.is_empty() && l.entry_parameters.is_empty()) {
        let place = format!(
            "not supported: a program with parameters with STICKY-LINKAGE without a value, which DIALECT\"{}\" of this release sets: its page has only \
             \"1\" and \"2\", which differ in a parameter which the caller leaves out (HRCDRHCDIR6S); give STICKY-LINKAGE\"1\" or \"2\" after DIALECT",
            l.program.settings.mf_dialect
        );
        let text = crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UDI075", &l.program.settings.rules.unspecified), &place);
        l.fail(Error { position: position(&p.node), text });
    }
    // NOQUAL and NOQUALPROC of Micro Focus: the source has no qualified names, or no qualified procedure names
    // (HRCDRHCDIR5B, 5C); what one does then the pages do not tell.
    for r in l.program.references.iter().filter(|r| !r.qualifiers.is_empty()) {
        let is_procedure = matches!(r.outcome, Outcome::Resolved(Target { definition: Definition::Procedure(_), .. }));
        let flags = l.program.settings_at(&r.node).flags;
        let directive = match (flags.qual, flags.qual_proc) {
            (false, _) => "NOQUAL",
            (true, false) if is_procedure => "NOQUALPROC",
            _ => continue,
        };
        let name = std::iter::once(&r.name).chain(&r.qualifiers).cloned().collect::<Vec<_>>().join(" OF ");
        let text = format!("not supported: the qualified name {name}, with {directive}, whose page tells only that the source then has none (HRCDRHCDIR5B, 5C)");
        l.fail(Error { position: position(&r.node), text });
    }
    if !l.errors.is_empty() {
        let mut errors = std::mem::take(&mut l.errors);
        l.with_copies(&mut errors);
        return Err(errors);
    }
    let mut eib_parameters = division.as_ref().map(|d| l.eib_parameters(d)).unwrap_or_default();
    // What is read through a parameter of an ENTRY is not looked at, so all fields have to be told.
    if !l.entry_parameters.is_empty() {
        eib_parameters.resize(l.parameters.len() + 1 + l.entry_parameters.len(), None);
    }
    let mut memory = vec![0; l.size];
    for (address, bytes) in values {
        memory[address..address + bytes.len()].copy_from_slice(&bytes);
    }
    l.put_bit_values(&mut memory);
    let mut records: Vec<_> = l.extents.iter().map(|(&start, &end)| start..end).collect();
    records.sort_by_key(|r| r.start);
    let written_name = match &unit {
        // [MF] Text before the program of another source of the run is as no program of that name: no name which a statement gives
        // begins with a space.
        Unit::Program if by_file && p.is_text => format!(" {}", p.name),
        Unit::Program if by_file && rules.program_names.has_case() => sem::calls::letters_of_name(p),
        Unit::Program if by_file => p.name.clone(),
        Unit::Program => match l.name_with_prefix(&heading).map_err(|e| vec![e])? {
            Some(name) if rules.program_names.has_case() => name,
            Some(name) => name.to_uppercase(),
            None => written_name(&heading, &p.name, rules.program_names),
        },
        Unit::Function => p.name.clone(),
        Unit::Class { name, .. } => name.clone(),
        Unit::Factory => "FACTORY".into(),
        Unit::Object => "OBJECT".into(),
        Unit::Method(m) if m.is_class_initialization() => "class initialization".into(),
        Unit::Method(m) => m.name.clone(),
    };
    if matches!(unit, Unit::Program) {
        // MAPNAME tells of the names in PROGRAM-ID (HRCDRHCDIR8X), and nothing of a literal after AS.
        if let Some(outside) = outside_name(p).filter(|n| p.settings.maps_names && cobaltite_rules::options::mapped_name(n) != *n) {
            return Err(wrong(format!("not supported: PROGRAM-ID {} AS \"{outside}\" with MAPNAME, which would make it {}", p.name, cobaltite_rules::options::mapped_name(&outside))));
        }
        if p.settings.maps_names && p.parent.is_none() {
            let bytes = l.bytes_of_name(&written_name, "PROGRAM-ID", &heading).map_err(|e| vec![e])?;
            l.refuses_mapname(&bytes, &written_name, "PROGRAM-ID", &heading).map_err(|e| vec![e])?;
        }
        if let Some(other) = same_by_mapname(model, id) {
            return Err(wrong(format!("not supported: {} and {other}, which MAPNAME gives the same name {}", p.name, by_mapname(p, &p.name.to_uppercase()))));
        }
    }
    let name = match &unit {
        Unit::Program => match outside_name(p) {
            Some(outside) => rules.program_names.defined(outside.trim(), p.parent.is_none()),
            None => rules.program_names.defined(&by_mapname(p, &written_name), p.parent.is_none()),
        },
        _ => written_name.clone(),
    };
    let name_in_capitals = sem::calls::open_capitals(p).filter(|_| matches!(unit, Unit::Program)).map(|capitals| crate::InCapitals {
        name: by_mapname(p, &capitals),
        program_id: written_name.clone(),
    });
    // MAPNAME can have made both the same, as it cuts the name.
    let name_in_capitals = name_in_capitals.filter(|c| c.name != name);
    let name_without_as = outside_name(p).filter(|_| matches!(unit, Unit::Program)).map(|_| rules.program_names.defined(&by_mapname(p, &written_name), p.parent.is_none()));
    if matches!(unit, Unit::Program) && p.parent.is_some() {
        // Which CALL sees it from where, and whether it can have AS, depends on the rule.
        l.needs("run.finding-programs", &heading).map_err(|e| vec![e])?;
        // HRLHLHPDFX02 of Micro Focus; not in the message, as other dialects have it too.
        if let Some(literal) = heading.child_named("literal").filter(|_| name_without_as.is_none()) {
            return Err(wrong(format!("AS {} in the PROGRAM-ID of {}, which is in another program and cannot have it", text_of(&literal).trim(), p.name)));
        }
    }
    // [MF] HOSTFD (HRCDRHCDIR8S): the implicit MOVE of WRITE and REWRITE FROM and of READ INTO, and the FILL of FDCLEAR.
    let hostfd_implicit: Vec<(Position, FileId)> = l
        .blocks
        .iter()
        .flat_map(|b| &b.operations)
        .filter_map(|(o, at)| match o {
            Operation::Write { file, .. } | Operation::Rewrite { file, .. } | Operation::Read { file, .. } => Some((at.clone(), *file)),
            _ => None,
        })
        .collect();
    l.keeps_numbers_of_based();
    // Without a use of a switch it does not matter which kind the program has.
    let (own_switches, iso_switches) = l.switches.borrow().as_ref().map_or((p.settings.own_switches, p.settings.iso_switches), |(kind, _)| *kind);
    let local = crate::lower::merged(std::mem::take(&mut l.local));
    let declared_counts = l.declared_counts();
    let frames = l.frame_ranges(&local);
    let mut program = Program {
        called_names: l.called_names.take(),
        cut_name: matches!(unit, Unit::Program).then(|| cut_name(p)).flatten(),
        name,
        name_in_capitals,
        file_name: p.file_name.clone(),
        file_without_id: p.file_without_id.clone(),
        written_name,
        name_without_as,
        parent: p.parent,
        source: 0,
        is_common: says("COMMON"),
        // For GnuCOBOL it need not be RECURSIVE (measured with cobc 3.2).
        is_seen_inside: rules.finds_like_gnucobol || is_recursive,
        is_initial: p.is_initial,
        is_recursive,
        calls_statically: p.settings.calls_statically(),
        exit_closes_files: p.settings.rm == Some(false),
        own_switches,
        iso_switches,
        comp_overflow_undefined: p.settings.comp_overflow_is_undefined(),
        rewrites_lines: rewrites_lines(&l.rules, &p.settings),
        command_line_linkage: p.settings.command_line_linkage,
        checks_parameter_count: p.settings.checks_parameter_count,
        unit,
        parameters: l.parameters.iter().map(|&i| p.items[i].name.clone().unwrap_or_default()).collect(),
        parameter_sizes: l.parameter_sizes(),
        any_lengths: std::mem::take(&mut l.any_lengths),
        parameter_places: l.parameter_places(),
        takes,
        entry_parameters: l.entry_parameters.iter().map(|&i| crate::EntryParameter { name: p.items[i].name.clone().unwrap_or_default(), item: i }).collect(),
        // Only by the rules of the dialects which execute the omitted-argument condition (see `Lowerer::omitted`).
        parameter_items: match p.settings.rules.dialect().omitted_arguments {
            OmittedArguments::Refused => Vec::new(),
            OmittedArguments::MicroFocus | OmittedArguments::GnuCobol => l.parameters.clone(),
        },
        copied_parameters: l.copied_parameters.clone(),
        parameter_copies: l.parameter_copies.clone(),
        prototype_copies: std::mem::take(&mut l.prototype_copies),
        bit_items: std::mem::take(&mut l.bit_items),
        untold_arguments: std::mem::take(&mut l.untold_arguments),
        library: p.library(),
        gnucobol_omitted: p.settings.rules.dialect().omitted_arguments == OmittedArguments::GnuCobol,
        by_value,
        has_giving: l.has_giving,
        returning_is_first: l.returning_is_first,
        returning_storage: l.returning_storage.as_ref().map(|r| r.start),
        returning,
        externals: l.externals.clone(),
        data: l.data(),
        cursors: std::mem::take(&mut l.cursors),
        communications: std::mem::take(&mut l.communications),
        cics: l.cics_area.take(),
        eib_parameters,
        sql_area,
        files: l.files.iter().flatten().cloned().collect(),
        memory,
        records,
        based: l.based.clone(),
        uses_pointers: l.uses_pointers.get(),
        holds_host_variables: l.holds_host_variables.get(),
        numbers_of_records: l.numbers_of_records.take(),
        comma_is_point: p.pictures.decimal_point_is_comma,
        first_value_untold: rules.first_value == FirstValue::LowValues && p.settings.rules.assumed().any(|k| k == "run.data-without-value"),
        unused_half: p.settings.rules.dialect().unused_half,
        ebcdic: p.settings.rules.storage.ebcdic == Some(true),
        source_encoding: l.source_encoding(),
        local,
        unset_indexes: std::mem::take(&mut l.unset_indexes),
        shared,
        declared_counts,
        frames,
        count_frames: l.count_frames(),
        blocks: std::mem::take(&mut l.blocks),
        hostfd_implicit,
        entry: 0,
        entries: std::mem::take(&mut l.entries),
        procedures: std::mem::take(&mut l.procedures),
        procedure_starts: std::mem::take(&mut l.starts),
        procedure_positions: p.procedures.iter().map(|x| l.source_place(&x.node)).collect(),
        procedure_sections: p.procedures.iter().map(|x| (x.is_section, x.section)).collect(),
        parameterized_sections: (0..p.procedures.len()).map(|i| p.is_parameterized(i)).collect(),
        statements: std::mem::take(&mut l.statements),
        probes: std::mem::take(&mut l.probes),
        decisions: std::mem::take(&mut l.decisions),
        asks_exceptions: l.asks_exceptions.get(),
        system_area: (rules.by_value == ByValue::SystemArea).then(|| l.address_size()).flatten(),
        pointer_size: {
            let items = p.items.iter().filter(|i| i.usage.is_pointer()).filter_map(|i| i.layout.map(|l| l.size as usize));
            items.chain(l.based.iter().map(|b| b.pointer.size)).filter(|&size| size > 0).min().unwrap_or(8)
        },
        // [MF] What a PERFORM left open does not stay for the next activation of a function (HRLHLHCPRO01U955).
        buckets: buckets(p).map(|b| cobaltite_runtime::performs::Buckets { sticky: b.sticky && !is_function, ..b }),
        byte_moves: p.settings.moves_overlapping(),
        unstring_reads_again: rules.surroundings == crate::Surroundings::GnuCobol,
        fills_forward: p.settings.overlapping_operands() == Some(cobaltite_rules::options::Overlapping::Ibm),
        return_code: l.return_code.clone(),
        own_return_code: l.has_own_return_code(),
        sort_return: l.sort_return.clone(),
        collation: l.order.clone(),
        report_storage: l.report_storage(),
        rules,
        windows: l.program.settings.rules.platform.map(|p| p == cobaltite_rules::Platform::Windows),
        native_floating_point: l.program.settings.native_floats,
        converts_file_status: l.program.settings.converts_file_status,
        configuration_edition: l.program.settings.rules.configuration_edition(),
        oracle: l.oracle,
        unspecified: l.program.settings.rules.unspecified.clone(),
        watched: Vec::new(),
        unset,
        unset_uses: Vec::new(),
        carries_undefined: false,
        global_storage: Vec::new(),
        given_storage: Vec::new(),
        addresses_linkage: false,
        followed_numbers: Vec::new(),
        name_mapping: l.mapping_of_micro_focus(false, false),
        byte_file_calls: Vec::new(),
        follows_statuses: false,
        unspecified_notices: l.unspecified_notices(),
        as_first: l.as_first.take(),
        is_suite,
        reported: l.reported.take(),
        moves_floats: l.moves_floats.get(),
        unsettled: l.unsettled.take(),
    };
    // The records of its own storage which programs in it use too: GLOBAL ones and those of a GLOBAL
    // file, EXTERNAL ones if one is there, and those whose address a statement takes, which another
    // program can use with it.
    let size = |i: ItemId| p.items[i].layout.map_or(0, |l| l.total() as usize);
    program.global_storage = (l.records.iter())
        .filter(|(&i, r)| r.0 == Area::Own && (p.items[i].global || p.items[i].external || p.files.iter().any(|f| f.global && f.records.contains(&i)) || l.unknown.addresses.addressed.contains(&(l.id, i))))
        .map(|(&i, r)| r.1..r.1 + size(i))
        .collect();
    // Each record of a storage which is given away begins where that does.
    let given = &l.unknown.addresses.given_away[l.id];
    program.given_storage = (l.records.iter()).filter(|(&i, r)| r.0 == Area::Own && given.contains(&cobaltite_semantics::first_there(p, i))).map(|(&i, r)| r.1..r.1 + size(i)).collect();
    // What a pointer or another program reaches is not followed.
    program.unset = crate::undefined::without(&program.unset, &program.global_storage);
    program.addresses_linkage = (l.unknown.addresses.addressed.iter()).any(|&(of, i)| of == l.id && p.items[i].section == Section::Linkage);
    crate::shared::keep_possible(&mut program);
    // Of the files of `program`, which are those of `l` in their order; one of another program is no file of `p`.
    let global: Vec<bool> = l.files.iter().enumerate().filter(|(_, f)| f.is_some()).map(|(i, _)| p.files.get(i).is_none_or(|f| f.global)).collect();
    program.followed_numbers = crate::undefined::followed_numbers(&program, &global);
    program.carries_undefined = crate::undefined::has_tracked(&program) && crate::undefined::carries_marks(&program);
    program.unset = crate::undefined::unset_which_is_read(&program);
    // The first which is no prototype and no function starts the run.
    if is_function || model.programs[..id].iter().any(|q| !q.is_prototype() && !sem::user_functions::is_function(q)) {
        crate::undefined::not_first(&mut program);
    }
    program.watched = crate::undefined::watched(&program);
    program.unset_uses = crate::undefined::unset_uses(&program);
    Ok(program)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Within {
    /// The header of the division, or DECLARATIVES and END DECLARATIVES.
    Header,
    /// The name of a paragraph or section, before its first word.
    Name,
    Sentence,
    Other,
}

/// What the word before was.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    Period,
    /// In a sentence.
    Sentence,
    /// Of a header, after which OS/VS COBOL can leave out the period (HRLHLHPDF601).
    Header,
}

/// AREACHECK of Micro Focus: a word of the procedure division which starts in area A is taken for
/// the name of a paragraph or section, whatever is before it (HRCDRHCDIR8F of Visual COBOL 11.0;
/// cyadir of Server Express 2.0). So any other word there is not supported, and neither is such a
/// name after a sentence without its period, for which the page only tells that the message is
/// less severe than without AREACHECK. Free format has no area A.
fn area_check(node: &Rc<Tree>, within: Within, (last, seen): (&mut Last, &mut (usize, i32)), errors: &mut Vec<(Rc<Tree>, Error)>) {
    if let Some(t) = node.token().filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT)) {
        let text = t.text().trim();
        if text.is_empty() {
            return;
        }
        // Only the first word of a line can start there, as `P.` and `S SECTION.` show.
        let line = t.start().linenumber;
        if !t.has_tag(Tag::FREE) && t.start().column() <= 11 && line != seen.1 {
            let text = match within {
                Within::Name if *last == Last::Sentence => Some(format!("not supported: no period before {text}, which AREACHECK takes for the name of a paragraph or section, as the manual does not tell how severe the message is")),
                Within::Name | Within::Header => None,
                _ => Some(format!("not supported: {text} in area A with AREACHECK, which takes it for the name of a paragraph or section")),
            };
            errors.extend(text.map(|text| (node.clone(), Error { position: position(node), text })));
        }
        *seen = (seen.0 + 1, line);
        *last = match (text, within) {
            (".", _) => Last::Period,
            (_, Within::Sentence) => Last::Sentence,
            _ => Last::Header,
        };
        return;
    }
    let within = match node.name() {
        Some("copyStatement" | "replaceStatement" | "directive" | "compilerDirective") => return,
        Some("header" | "declaratives") => Within::Header,
        Some("paragraphName" | "sectionName") => Within::Name,
        Some("sentence") => Within::Sentence,
        Some("declarativeSection" | "section" | "paragraph") => Within::Other,
        _ => within,
    };
    let (mut within, before) = (within, seen.0);
    for c in node.children() {
        area_check(&c, within, (&mut *last, &mut *seen), errors);
        // Only the first word of the name.
        if within == Within::Name && seen.0 > before {
            within = Within::Other;
        }
    }
}

/// PERFORM-TYPE of Micro Focus other than "MF". The end of a section and that of its last
/// paragraph can be the same place only with depth 2, see [`cobaltite_runtime::performs`].
fn buckets(p: &sem::Program) -> Option<cobaltite_runtime::performs::Buckets> {
    let depth = p.settings.perform_depth?;
    let is_one_place = depth > 1 && p.settings.rules.mf_section_ends_with_its_last_paragraph();
    let mut last_paragraphs = std::collections::BTreeMap::new();
    for (i, procedure) in p.procedures.iter().enumerate() {
        if let (Some(section), true) = (procedure.section, is_one_place) {
            last_paragraphs.insert(section, i);
        }
    }
    Some(cobaltite_runtime::performs::Buckets { depth, sections: last_paragraphs.into_iter().collect(), sticky: p.settings.sticky_perform })
}

/// It can be written as a literal.
/// The name of the program as MAPNAME makes it, if it is outermost.
fn by_mapname(p: &sem::Program, name: &str) -> String {
    match p.settings.maps_names && p.parent.is_none() {
        true => cobaltite_rules::options::mapped_name(name),
        false => name.to_string(),
    }
}

/// Where a zoned item with this SIGN clause has its sign.
pub(crate) fn sign_place(sign: Option<sem::Sign>) -> SignPlace {
    match sign.map(|s| (s.leading, s.separate)) {
        None | Some((false, false)) => SignPlace::Last,
        Some((true, true)) => SignPlace::Leading,
        Some((false, true)) => SignPlace::Trailing,
        Some((true, false)) => SignPlace::First,
    }
}

/// [MF] The name of a program, if IDENTIFIERLEN has cut the word of PROGRAM-ID. With AS that word is no name for other programs.
fn cut_name(p: &sem::Program) -> Option<crate::CutName> {
    let written = sem::whole_program_name(p).filter(|_| outside_name(p).is_none())?;
    Some(crate::CutName { written, cut: p.name.clone(), most: p.settings.identifier_length.unwrap_or_default() })
}

/// The name of a program of the source, as CALL finds it but for MAPNAME.
pub(crate) struct NamedProgram {
    pub name: String,
    /// It is not in another program.
    pub is_outer: bool,
}

impl NamedProgram {
    /// Both names, if it has a second one: the point UCA082.
    fn of(p: &sem::Program) -> Vec<NamedProgram> {
        let is_outer = p.parent.is_none();
        let letters = sem::calls::outside_letters(p);
        // For a dialect without a rule a CALL is refused before anything asks for these.
        let name = p.settings.rules.run.program_names.map_or_else(|| letters.to_uppercase(), |names| names.defined(&letters, is_outer));
        [Some(name), sem::calls::open_capitals(p)].into_iter().flatten().map(|name| NamedProgram { name, is_outer }).collect()
    }
}

/// Another outermost program of the source to which MAPNAME gives the same name.
fn same_by_mapname<'m>(model: &'m sem::Model, id: sem::ProgramId) -> Option<&'m str> {
    let p = &model.programs[id];
    let named = |q: &sem::Program| outside_name(q).map_or_else(|| by_mapname(q, &q.name.to_uppercase()), |n| n.to_uppercase());
    let changes = |q: &sem::Program| outside_name(q).is_none() && named(q) != q.name.to_uppercase();
    let others = model.programs.iter().enumerate().filter(|(i, q)| *i != id && q.parent.is_none() && !q.is_object && !q.is_prototype());
    others.map(|(_, q)| q).find(|q| (changes(p) || changes(q)) && named(q) == named(p)).map(|q| q.name.as_str())
}

fn written_name(heading: &Rc<Tree>, name: &str, names: ProgramNames) -> String {
    let clean = |name: &str| name.trim_matches(['"', '\'']).trim().to_string();
    match below(heading, "programName").or_else(|| below(heading, "name")) {
        Some(n) if names.has_case() => clean(&text_of(&n)),
        _ => clean(name).to_uppercase(),
    }
}

/// [MF] A subscript with BOUNDOPT: an item of USAGE DISPLAY has only as many digits as the number of occurrences, `max`: "for a
/// table with 50 entries, a PIC 9(3) subscript is treated as PIC 9(2), with the most significant digit ignored" (HRCDRHCDIR1I).
/// One whose sign is before its digits stays as it is, so that a number which is too large ends the run.
fn last_digits(value: Expression, max: u64) -> Expression {
    let Expression::Item(mut p) = value else { return value };
    let digits = max.max(1).ilog10() + 1;
    let number = match &*p.kind {
        Kind::Number(n) if n.digits > digits && n.scale == 0 && p.size == n.digits as usize && p.part.is_none() => match n.repr {
            Repr::Zoned(sign) if !n.signed || sign == SignPlace::Last => Some(Number { digits, ..n.clone() }),
            _ => None,
        },
        _ => None,
    };
    if let Some(number) = number {
        let less = p.size - digits as usize;
        p.kind = Rc::new(Kind::Number(number));
        p.address += less;
        p.size -= less;
    }
    Expression::Item(p)
}

/// Whether the value is 0, or a figurative constant, of which a COMP-1 or COMP-2 item can get no other.
fn is_zero_or_figurative(value: &Operand) -> bool {
    matches!(value, Operand::Figurative(_)) || matches!(value, Operand::Number(n, _) if n.is_zero())
}

/// Whose a place which is made without an item of the program is (T1350).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifetime {
    /// What a statement keeps while it is executed: each call has its own if the program is recursive.
    Statement,
    /// As at first at the start of each CALL: each call has its own at all times.
    Call,
    /// One for all calls.
    Program,
}

/// The ranges of a list which touch or overlap joined, in the order of their starts.
pub(crate) fn merged(mut all: Vec<Range<usize>>) -> Vec<Range<usize>> {
    all.sort_by_key(|r| r.start);
    let mut out: Vec<Range<usize>> = Vec::with_capacity(all.len());
    for r in all {
        match out.last_mut() {
            Some(last) if last.end >= r.start => last.end = last.end.max(r.end),
            _ => out.push(r),
        }
    }
    out
}

pub(crate) fn hidden(name: &str, address: usize, digits: u32) -> Place {
    let kind = Rc::new(Kind::Number(Number::counter(digits)));
    let size = if digits <= 4 { 2 } else if digits <= 9 { 4 } else { 8 };
    Place { name: name.into(), area: Area::Own, address, size, kind, subscripts: Vec::new(), cut: None, slides: None, part: None, item: None }
}

impl<'a> Lowerer<'a> {
    /// An error if `key` is not known. To be asked where a program depends on
    /// one of the rules which [`cobaltite_rules::Run::for_programs`] can leave open.
    pub fn needs(&self, key: &str, node: &Tree) -> Result<()> {
        match key {
            "run.program-names" => self.uses_unsettled("run.program-names"),
            // In the order of the machine are the bytes of what is passed or given back, and in the class library hash values and the numbers which
            // it passes to methods and gets from them, in several places of cobaltite-runtime (`is_little_endian` of objects.rs).
            // GIVING of RM/COBOL is one more argument by reference: no bytes are made for it.
            "run.by-value" if self.rules.by_value == ByValue::GivingByReference => {}
            // The length fields and buffers of SQL which ask for the order itself.
            "run.by-value" | "run.objects" | "run.byte-order" => self.uses_unsettled("run.byte-order"),
            _ => {}
        }
        self.has_rule(key, node)
    }

    /// The same where the program does not depend on what of the rule no page settles: nothing is kept for [`crate::Program::unsettled`].
    pub(crate) fn has_rule(&self, key: &str, node: &Tree) -> Result<()> {
        match self.unknown.without_rule(key) {
            Some(text) => error(node, text),
            None => Ok(()),
        }
    }

    /// Keeps that the program uses this rule in a part which no page settles, so that it is told where the rule is only assumed
    /// (docs/execution/semantic-rules.md, "Where a rule comes from").
    pub(crate) fn uses_unsettled(&self, rule: &'static str) {
        self.unsettled.borrow_mut().insert(rule);
    }

    /// Keeps that the program uses the order of the machine, if an item of this kind has its bytes in it.
    fn keeps_order_of_machine(&self, kind: &Kind) {
        let is_of_machine = match kind {
            Kind::Number(n) => cobaltite_runtime::is_little(n) == Some(self.rules.is_little_endian),
            Kind::Pointer(_) => true,
            _ => false,
        };
        if is_of_machine {
            self.uses_unsettled("run.byte-order");
        }
    }

    /// Asks for the rule `run.moved-floats`, and keeps that it is used, where `value` goes into an item of this kind before the
    /// program starts or by INITIALIZE: into a COMP-1 or COMP-2 item, unless it is 0, which each such item holds.
    pub(crate) fn moves_into_float(&self, kind: &Kind, value: &Operand, node: &Tree) -> Result<()> {
        if !matches!(kind, Kind::Floating(_)) || is_zero_or_figurative(value) {
            return Ok(());
        }
        self.moves_floats.set(true);
        self.needs("run.moved-floats", node)
    }

    /// The same for the statements: MOVE, and what puts a number into its receivers as MOVE does. Of the statements whose receivers are
    /// not looked at here, for SQL, XML, JSON, screens, CICS and DL/I, it is taken for used if the program has such an item at all.
    /// Not for the SQL of Pro*COBOL, which gives such an item the number of the client of Oracle whatever the rule is (`Floating::put_as_oracle`).
    fn numbers_into_floats(&mut self) {
        let is_float = |p: &Place| matches!(*p.kind, Kind::Floating(_));
        let has_items = self.program.items.iter().any(|i| matches!(i.usage, Usage::Float | Usage::Double));
        let uses = |operation: &Operation| match operation {
            Operation::Move { from, to } => to.iter().any(is_float) && !is_zero_or_figurative(from),
            Operation::Accept { to, .. } => is_float(to),
            Operation::Unstring { into, .. } => into.iter().any(|f| is_float(&f.to)),
            Operation::Sql(_) => has_items && self.oracle.is_none(),
            Operation::Markup(_) | Operation::Outside(_) | Operation::AcceptOnScreen(_) => has_items,
            // Arithmetic rounds or cuts by its own rules, and the others put no number into an item.
            Operation::Count(_) | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Display { .. }
            | Operation::Pause { .. } | Operation::Unlock { .. } | Operation::FreeRecordLocks | Operation::ForgetException
            | Operation::CheckOccurrences { .. } | Operation::Switch { .. } | Operation::SetObject { .. }
            | Operation::SetClass { .. } | Operation::Point { .. } | Operation::PointBy { .. } | Operation::Allocate { .. }
            | Operation::Free { .. } | Operation::Fill { .. } | Operation::String { .. } | Operation::Tally { .. }
            | Operation::Replace { .. } | Operation::Convert { .. } | Operation::Alter { .. } | Operation::Open { .. }
            | Operation::Close { .. } | Operation::DeleteFile { .. } | Operation::Read { .. } | Operation::Write { .. } | Operation::Print { .. }
            | Operation::PrintPage { .. } | Operation::Fail(_) | Operation::SaveFrame(_) | Operation::RestoreFrame(_)
            | Operation::Rewrite { .. } | Operation::Delete { .. } | Operation::Start { .. } | Operation::SortBegin { .. }
            | Operation::SortUsing { .. } | Operation::SortRecords { .. } | Operation::SortGiving { .. } | Operation::SortDeclared { .. }
            | Operation::SortEnd { .. } | Operation::SortTable { .. } | Operation::Release { .. } | Operation::Return { .. }
            | Operation::Cancel { .. } | Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. }
            | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } | Operation::DisplayOnScreen(_)
            | Operation::CallForScreen(_) | Operation::Shares { .. } => false,
        };
        let by_statement = self.blocks.iter().flat_map(|b| &b.operations).find(|(o, _)| uses(o)).map(|(_, at)| at.clone());
        let by_end = self.blocks.iter().any(|b| has_items && matches!(b.end, End::Cics { .. } | End::Dli { .. }));
        if by_statement.is_none() && !by_end {
            return;
        }
        self.moves_floats.set(true);
        let node = self.program.node.clone();
        if let Err(mut e) = self.needs("run.moved-floats", &node) {
            e.position = by_statement.unwrap_or(e.position);
            self.fail(e);
        }
    }

    /// The error of [`needs`](Self::needs) for `key`, with what makes it needed here.
    pub(crate) fn unknown_rule(&self, key: &str, why: &str, node: &Tree) -> Error {
        let text = format!("it is not known how {} executes this: there is no rule for {key}, and {why}", self.unknown.name);
        error::<()>(node, self.unknown.told(&[key], text)).unwrap_err()
    }

    /// Why an expression which raises to a power needs the rule `run.arithmetic`. RM/COBOL has a point for it, as it only guarantees
    /// digits (User's Guide, second edition, p. 448).
    pub(crate) fn why_power(&self) -> &'static str {
        match self.unknown.has_point("run.arithmetic") {
            true => "it raises to a power, of which 18 digits are guaranteed",
            false => "it raises to a power",
        }
    }

    /// Asks the registry at the point `code` (docs/unspecified-behaviour.md) with the policy of the program: the value
    /// it accepts, whose warning is kept for the program, or `place` with what the registry adds to a refusal.
    pub(crate) fn decide(&self, code: &str, place: &str) -> std::result::Result<&'static str, String> {
        self.decide_telling(code, place, &mut self.notices.borrow_mut())
    }

    /// As [`decide`](Self::decide), of a point which only a run that starts with this program reaches: its warning is one of
    /// [`Program::as_first`], but with CICS, where EXEC CICS LINK and XCTL start a program too, it is one of every run.
    pub(crate) fn decide_as_first(&self, code: &str, place: &str) -> std::result::Result<&'static str, String> {
        match self.cics_area.is_some() {
            true => self.decide(code, place),
            false => self.decide_telling(code, place, &mut self.as_first.borrow_mut().notices),
        }
    }

    fn decide_telling(&self, code: &str, place: &str, notices: &mut Vec<cobaltite_rules::unspecified::Notice>) -> std::result::Result<&'static str, String> {
        use cobaltite_rules::unspecified::{registry, Decision};
        match registry().decide(code, &self.program.settings.rules.unspecified) {
            Decision::Accept { value, notice } => {
                if !notices.iter().any(|n| n.code == notice.code) {
                    notices.push(notice);
                }
                Ok(value)
            }
            Decision::Refuse(refusal) => Err(refusal.with(place)),
        }
    }

    /// The points of rules without a value which the policy accepted, with their warnings.
    pub(crate) fn unspecified_notices(&self) -> Vec<cobaltite_rules::unspecified::Notice> {
        let mut notices = self.unknown.notices.clone();
        notices.extend(self.dbcs_notice.borrow().clone());
        notices.extend(self.notices.borrow().iter().cloned());
        notices
    }

    /// Whether the rule `key` is known, as [`needs`](Self::needs) asks.
    pub(crate) fn knows(&self, key: &str) -> bool {
        !self.unknown.lacks(key)
    }

    /// An error with all of `keys` which are not known, where `what` depends on all of them.
    pub(crate) fn needs_all(&self, keys: &[&str], what: &str, node: &Tree) -> Result<()> {
        let unknown: Vec<&str> = keys.iter().copied().filter(|k| !self.knows(k)).collect();
        match unknown.as_slice() {
            [] => Ok(()),
            [one] => error(node, self.unknown.told(&unknown, format!("it is not known how {} executes {what}: there is no rule for {one}", self.unknown.name))),
            [all @ .., last] => error(node, self.unknown.told(&unknown, format!("it is not known how {} executes {what}: there are no rules for {} and {last}", self.unknown.name, all.join(", ")))),
        }
    }

    pub fn fail(&mut self, e: Error) {
        if !self.errors.iter().any(|x| x.position == e.position && x.text == e.text) {
            self.errors.push(e);
        }
    }

    /// Gives an error which is in a copied file the statements which copied it in, which the
    /// errors of the statements already have (docs/using/json.md, Positions).
    pub fn with_copies(&self, errors: &mut [Error]) {
        for e in errors {
            if e.position.copied_at.is_none() {
                if let Some(at) = self.copied_lines.at(&e.position) {
                    e.position.copied_at = Some(at);
                }
            }
        }
    }

    /// What was found wrong or not understood before.
    fn check(&mut self) {
        for (node, why) in &self.program.refused {
            self.fail(Error { position: position(node), text: why.clone() });
        }
        let p = &self.program;
        let items = p.items.iter().filter_map(|i| Some((i.name.as_ref()?, i.name_node.as_ref()?)));
        let others = p.conditions.iter().map(|c| (&c.name, &c.name_node)).chain(p.indexes.iter().map(|i| (&i.name, &i.name_node)));
        let data_names: Vec<_> = items.chain(others).chain(p.constants.iter().map(|c| (&c.name, &c.name_node))).collect();
        let files = p.files.iter().map(|f| (&f.name, &f.name_node));
        let procedures = p.procedures.iter().map(|q| (&q.name, &q.name_node));
        let names = data_names.iter().copied().chain(files).chain(procedures).chain(p.others.iter().map(|o| (&o.name, &o.name_node)));
        let mut all = Vec::new();
        if p.settings.allows_only_30_characters() {
            all.extend(names.clone().filter(|(name, _)| name.chars().count() > 30).map(|(name, node)| Error {
                position: position(node),
                text: format!("not supported: the name {name}, which has more than 30 characters, the most a word has in the books of the products up to level 10 (lrclan of Object COBOL 4.1)"),
            }));
        } else if p.settings.no_mf {
            // LANGLEVEL"10" and below cut data names to 30 characters (HRCDRHCDIR4E), but its page
            // does not say which level NOLANGLEVEL is.
            let long = data_names.iter().filter(|(name, _)| name.chars().count() > 30);
            all.extend(long.map(|(name, node)| Error { position: position(node), text: format!("not supported: the name {name}, which has more than 30 characters, with NOMF, as it is not known whether it is cut") }));
        } else if p.settings.cuts_data_names() {
            // Two names which are the same up to there would be one; and XML GENERATE writes the names.
            let long = data_names.iter().filter(|(name, _)| name.chars().count() > 30);
            all.extend(long.map(|(name, node)| Error {
                position: position(node),
                text: format!("not supported: the name {name}, which has more than 30 characters, of which only so many count with MF, MFLEVEL or LANGLEVEL \"10\" and below (HRCDRHCDIR4E)"),
            }));
        }
        // IDENTIFIERLEN: only so much of a word counts, and the parser has cut the longer ones (long_words.rs of
        // cobaltite-grammars), by the encoding of their file. The versions without the directive do not cut, and their
        // pages tell no length: 128 bytes are taken there too, and longer names are refused.
        if let Some(n) = p.settings.identifier_length {
            // 30 and 31 are characters, 62 and 128 bytes (GUID-E0DE015B).
            let is_cut = p.settings.cuts_long_words();
            let length = |name: &str| if n < 62 || is_cut { name.chars().count() } else { name.len() };
            let what = if n < 62 { "characters" } else { "bytes" };
            all.extend(names.filter(|(name, _)| length(name) > n).map(|(name, node)| Error {
                position: position(node),
                text: format!("not supported: the name {name}, which has more than {n} {what}, of which only so many count with IDENTIFIERLEN\"{n}\""),
            }));
        } else if let Some(n) = p.settings.rules.name_length {
            // Other compilers do not take such a name at all (names.length).
            all.extend(names.filter(|(name, _)| name.chars().count() > n).map(|(name, node)| Error {
                position: position(node),
                text: format!("the name {name} has more than {n} characters, the most which the dialect allows"),
            }));
        }
        // Their storage has no size. Those of the LINKAGE SECTION have none in the program: a statement which uses one is refused.
        all.extend(self.circular_tables());
        for e in all {
            self.fail(e);
        }
        // CALL P :N is of OpenESQL alone; for the others its parameters are as text which the grammar does not read.
        let of_calls = if self.open_esql.is_none() { sem::sql_calls_without_parentheses(&self.program.node) } else { Vec::new() };
        for n in sem::not_understood(&self.program.node).iter().chain(&of_calls).filter(|n| !crate::sql::is_only_text(n) && !n.is_told_by_itself()) {
            let at = n.tokens.first().map(|t| {
                let p = t.start();
                Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line, copied_at: None }
            });
            let text = self.unread_subscript(n).unwrap_or_else(|| format!("not understood: {}{}", n.text(), n.advice()));
            self.fail(Error { position: at.unwrap_or_default(), text });
        }
        for e in crate::syntax::errors_of_gaps(self.program) {
            self.fail(e);
        }
        // A literal which is no integer is an error whose result the manual tells, so the program is executed ([`crate::Program::reported`]).
        for i in self.program.issues.iter().filter(|i| i.certainty == Certainty::Sure && i.id != sem::ids::MOVES_NOT_INTEGER) {
            self.fail(Error { position: position(&i.node), text: i.text.clone() });
        }
        self.missing_periods(&self.program.node.clone(), &mut None);
        if self.program.all_settings().any(|s| s.area_check) {
            let mut errors = Vec::new();
            let divisions = ["procedureDivision", "procedureDivisionBodyWithoutHeader"].into_iter().filter_map(|name| below(&self.program.node, name));
            for division in divisions {
                area_check(&division, Within::Other, (&mut Last::Header, &mut (0, -1)), &mut errors);
            }
            for (_, e) in errors.into_iter().filter(|(node, _)| self.program.settings_at(node).area_check) {
                self.fail(e);
            }
        }
    }

    /// The tables outside of the LINKAGE SECTION whose OCCURS DEPENDING ON names a group whose length depends on itself: it has such a
    /// table, whose number is that group again, or a group of which the same is so. The object has to be an integer (HRLHLHPDF40F; cobc 3.2: "is not numeric").
    fn circular_tables(&self) -> Vec<Error> {
        let items = &self.program.items;
        let is_stored = |i: &ItemId| items[*i].section != Section::Linkage && items[*i].copy_of.is_none();
        let tables = (0..items.len()).filter(|&i| items[i].occurs.is_some_and(|o| o.variable)).filter(is_stored);
        let circular = tables.filter_map(|t| self.object_of(t)).filter(|(_, group)| self.is_circular(*group, &mut Vec::new()));
        circular.map(|(on, _)| Error { position: position(&on), text: format!("{} is not an integer", upper(&on)) }).collect()
    }

    /// The name after DEPENDING ON of a table, and the item which it names.
    fn object_of(&self, table: ItemId) -> Option<(Rc<Tree>, (ProgramId, ItemId))> {
        let item = &self.program.items[table];
        let on = item.node.descendant(&["occursClause", "dependingOn", "qualifiedDataName"])?;
        let (_, there) = self.around(item.copy_of.map_or(self.id, |c| c.0))?;
        let name = there.name(&on).ok()?;
        match there.resolved(&name.node).ok()?? {
            Target { program, definition: Definition::Item(id) } => Some((on, (program, id))),
            _ => None,
        }
    }

    /// Whether the length of an item depends on that of one in `above`, or on its own.
    fn is_circular(&self, item: (ProgramId, ItemId), above: &mut Vec<(ProgramId, ItemId)>) -> bool {
        if above.contains(&item) {
            return true;
        }
        let Some((_, owner)) = self.around(item.0) else { return false };
        above.push(item);
        let mut below = owner.program.items[item.1].children.clone();
        let mut found = false;
        while let Some(i) = below.pop().filter(|_| !found) {
            let of = &owner.program.items[i];
            below.extend(&of.children);
            let number = if of.occurs.is_some_and(|o| o.variable) { owner.object_of(i) } else { None };
            found = number.is_some_and(|(_, n)| owner.is_circular(n, above));
        }
        above.pop();
        found
    }

    /// The grammar takes `EXIT X.` for a paragraph X after a sentence without a period. But
    /// compilers forgive that only if the name is the first one on its line. `last`: the last
    /// text before, unless it is a period.
    fn missing_periods(&mut self, node: &Rc<Tree>, last: &mut Option<Position>) {
        if matches!(node.name(), Some("paragraph" | "section")) {
            let at = position(node);
            if last.as_ref().is_some_and(|l| l.line == at.line && l.file == at.file) {
                let name = node.child_named("paragraphName").or_else(|| node.child_named("sectionName"));
                let name = name.map_or_else(|| text_of(node), |n| text_of(&n));
                self.fail(Error { position: at, text: format!("{name} is not understood here, or there is no period before it") });
            }
        }
        if let Some(t) = node.token().filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT)) {
            match t.text().trim() {
                "" => {}
                "." => *last = None,
                _ => *last = Some(position(node)),
            }
        }
        for c in node.children() {
            self.missing_periods(&c, last);
        }
    }

    // -- memory --------------------------------------------------------------

    /// A number for the program's own use. `lifetime`: whose it is, which decides if each call has one of its own.
    pub fn counter(&mut self, name: &str, digits: u32, lifetime: Lifetime) -> Place {
        let place = hidden(name, self.size, digits);
        self.extents.insert(self.size, self.size + place.size);
        self.size += place.size;
        self.own(&place, lifetime);
        place
    }

    /// Puts a place which each call has of its own into `local`.
    fn own(&mut self, place: &Place, lifetime: Lifetime) {
        let is_own = match lifetime {
            Lifetime::Statement => self.is_recursive,
            Lifetime::Call => true,
            Lifetime::Program => false,
        };
        if is_own && place.size > 0 {
            self.local.push(place.address..place.address + place.size);
        }
    }

    /// Whether the address of the item is set or taken, see [`crate::one_storage::Addresses`].
    pub(crate) fn is_addressed(&self, item: ItemId) -> bool {
        self.unknown.addresses.addressed.contains(&(self.id, item))
    }

    /// Whether RETURN-CODE of the program is its own, and not that of the outermost one, see [`Program::own_return_code`].
    fn has_own_return_code(&self) -> bool {
        let is_program = |l: &Lowerer| crate::objects::unit_node(&l.program.node).is_none();
        self.program.parent.is_none() || self.rules.by_value == ByValue::SystemArea && self.outwards().all(is_program)
    }

    /// A special register.
    fn register(&mut self, name: &str) -> Place {
        let make = if name == "SORT-RETURN" { crate::rules::sort_return } else { crate::rules::return_code };
        let number = make(&self.rules, self.program.settings.return_code_comp5);
        Place { kind: Rc::new(Kind::Number(number)), ..self.counter(name, number.digits, Lifetime::Program) }
    }

    /// MS: LIN and COL, each PIC S9(4) COMP, which the system declares (HRLHLHDMSO01U902).
    fn screen_register(&mut self, name: &str) -> Place {
        let repr = if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary };
        Place { kind: Rc::new(Kind::Number(Number { repr, ..Number::counter(4) })), ..self.counter(name, 4, Lifetime::Program) }
    }

    /// How much of its own memory the program has so far.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Characters for the program's own use. `lifetime`: whose it is, which decides if each call has one of its own.
    pub fn temporary(&mut self, name: &str, size: usize, lifetime: Lifetime) -> Place {
        let place = Place { size, kind: Rc::new(Kind::Text), ..hidden(name, self.size, 4) };
        if size > 0 {
            self.extents.insert(self.size, self.size + size);
        }
        self.size += size;
        self.own(&place, lifetime);
        place
    }

    /// A byte of one byte which says whether an index of this program was SET in this call: true as "1".
    pub fn flag_place(&self, name: &str, flag: usize, owner: usize) -> Place {
        let area = if owner == 0 { Area::Own } else { Area::Outer(owner) };
        Place { name: format!("(set {name})"), area, address: flag, size: 1, kind: Rc::new(Kind::Text), subscripts: Vec::new(), cut: None, slides: None, part: None, item: None }
    }

    /// The name and flag of an index of a unit which is looked at, for the place of that index as this program sees it.
    pub(crate) fn unset_of_place(&self, p: &Place) -> Option<(String, usize, usize)> {
        if p.item.is_some() {
            return None;
        }
        let up = match p.area {
            Area::Own => 0,
            Area::Outer(up) => up,
            _ => return None,
        };
        let owner = self.outwards().nth(up)?;
        let (name, flag) = owner.unset_by_address.get(&p.address)?;
        Some((name.clone(), *flag, up))
    }

    /// The index of each call which a subscript value is, or begins with, when it is looked at.
    fn unset_index_of_expression(&self, e: &Expression) -> Option<crate::UnsetIndexRef> {
        let index = match e {
            Expression::Item(p) if p.item.is_none() => p,
            Expression::Binary { operator: Operator::Add | Operator::Subtract, left, right, .. }
                if matches!(**right, Expression::Number(_)) =>
            {
                match &**left {
                    Expression::Item(p) if p.item.is_none() => p,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let (name, flag, owner) = self.unset_of_place(index)?;
        Some(crate::UnsetIndexRef { name, flag, owner })
    }

    /// Sets in each subscript of the place the index of a call it is or begins with, where that index is looked at.
    pub(crate) fn with_unset(&self, mut place: Place) -> Place {
        for s in &mut place.subscripts {
            s.index = self.unset_index_of_expression(&s.value);
        }
        place
    }



    /// The SQLCA of HiRDB is EXTERNAL, so it is the same one in all programs.
    fn added_sqlca(&mut self, model: &sem::Model) {
        if self.open_esql.is_some_and(|o| o.gen_sqlca) {
            return self.generated_sqlca(model);
        }
        let has_own = self.program.items.iter().any(|i| i.parent.is_none() && i.name.as_deref() == Some("SQLCA"));
        match model.sqlca {
            sem::AddedSqlca::None => {}
            _ if has_own => {}
            // S9(9) is S9(18) there on UNIX, but not on Windows.
            sem::AddedSqlca::SixtyFour => {
                let text = "not supported: the SQLCA which HiRDB adds in 64-bit mode, as it depends on the operating system; EXEC SQL INCLUDE SQLCA tells it";
                self.fail(Error { position: position(&self.program.node), text: text.into() });
            }
            sem::AddedSqlca::ThirtyTwo => {
                if let Some(outer) = self.outer.as_ref().filter(|o| !o.sqlca.is_empty()) {
                    self.sqlca = outer.sqlca.clone();
                    return;
                }
                let repr = if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary };
                self.externals.push(External { name: "SQLCA".into(), external_name: "SQLCA".into(), size: 0, of_file: false, first: 0, nulls: Vec::new() });
                let (size, parts) = crate::sql::hirdb_area(self.last_external(), repr);
                self.externals.last_mut().expect("it was added").size = size;
                self.sqlca = parts;
            }
        }
    }

    fn storage(&mut self, model: &sem::Model) {
        let p = self.program;
        let own = self.has_own_return_code();
        self.return_code = match self.shared(|l| Some(l.return_code.clone())).filter(|_| !own) {
            Some(place) => place,
            None => self.register("RETURN-CODE"),
        };
        if p.settings.ms {
            self.lin_col = Some((self.screen_register("LIN"), self.screen_register("COL")));
        }
        let uses = |p: &sem::Program| p.references.iter().any(|r| r.name == "SORT-RETURN" && r.outcome == Outcome::BuiltIn);
        let id = self.id;
        let is_in = |i: usize| std::iter::successors(Some(i), |&i| model.programs[i].parent).any(|i| i == id);
        let is_alone = p.parent.is_none() && model.programs.iter().all(|x| x.parent != Some(self.id));
        if uses(p) && !is_alone {
            self.needs("run.sort.sort-return", &p.node).unwrap_or_else(|e| self.fail(e));
        }
        let is_used = match self.rules.shares_sort_return {
            true => p.parent.is_none() && model.programs.iter().enumerate().any(|(i, p)| is_in(i) && uses(p)),
            false => uses(p),
        };
        self.sort_return = match is_used {
            true => Some(self.register("SORT-RETURN")),
            false if self.rules.shares_sort_return => self.shared(|l| l.sort_return.clone()),
            false => None,
        };
        self.added_sqlca(model);
        let mut file_records: HashMap<FileId, (Area, usize)> = HashMap::new();
        let is_method = self.is_method();
        let keeps_at_entries = self.keeps_links_at_entries();
        // Where the records of a storage of LINKAGE are whose first record has no place, by that record: at one pointer.
        let mut without_first: HashMap<ItemId, (Area, usize)> = HashMap::new();
        for (i, item) in p.items.iter().enumerate() {
            if item.parent.is_some() || item.section == Section::Other {
                continue;
            }
            let name = item.name.as_deref().unwrap_or("FILLER");
            // Those of a file share their storage, also with other files.
            let area = item.file.map(|f| self.areas[f]);
            // Of an item whose address is used and which a parameter redefines: that parameter, whose storage it has.
            let redefining = self.redefining_parameter(i);
            let number = self.number_of_parameter(redefining.unwrap_or(i)).filter(|_| item.section == Section::Linkage);
            // [MF] Nothing can redefine an item which has ANY LENGTH.
            if item.section == Section::Linkage {
                if let Some(r) = item.redefines.filter(|&r| p.items[r].node.has_child("anyLengthClause") && (self.number_of_parameter(r).is_some() || self.returning == Some(r))) {
                    let upper_name = name.to_uppercase();
                    let rname = p.items[r].name.as_deref().unwrap_or("FILLER").to_uppercase();
                    self.fail(Error { position: position(&item.node), text: format!("{upper_name} cannot redefine {rname}, which has ANY LENGTH (HRLHLHPDF40K)") });
                    continue;
                }
            }
            // [MF] A parameter `ANY LENGTH`, or an item of LINKAGE with the clause which is no parameter (left alone).
            if item.section == Section::Linkage && item.node.has_child("anyLengthClause") {
                let upper_name = name.to_uppercase();
                if number.is_some() || self.returning == Some(i) {
                    match self.any_length_parameter(i, &upper_name, number) {
                        Ok(()) => {}
                        Err(e) => self.fail(e),
                    }
                }
                continue;
            }
            let first = self.redefined_record(i);
            let shared = match (item.redefines, area) {
                // The storage of the item which it redefines has its number, see `one_storage.rs`.
                _ if number.is_some() && self.redefining_parameter(first) == Some(i) => self.records.get(&first).copied(),
                // A parameter has its own argument, also beside the item which it redefines, see `taking.rs`.
                _ if number.is_some() && !is_method => None,
                (Some(r), _) => self.records.get(&r).or_else(|| without_first.get(&first).filter(|_| number.is_none() && self.is_addressed(i))).copied(),
                (None, Some(area)) => file_records.get(&area).copied(),
                (None, None) => None,
            };
            let place = match (item.section, shared) {
                (_, Some(place)) => place,
                // [MF] With STICKY-LINKAGE"2" a parameter which a call does not pass keeps its link from the call before
                // (HRCDRHCDIR6S), which the address of a based record keeps (`Based::kept`), and with "1" at a CALL of an ENTRY.
                _ if self.is_based(i)
                    || self.is_by_reference_local(i)
                    || item.section == Section::Linkage
                        && (self.is_addressed(i)
                            || redefining.is_some()
                            || self.shares_address_gc(i)
                            || number.is_some() && self.is_moved_with_others(i)
                            || (self.program.settings.keeps_all_links || keeps_at_entries) && number.is_some())
                        && self.returning != Some(i) =>
                {
                    match self.based_record(redefining.unwrap_or(i), number) {
                        Ok(area) => {
                            if item.section == Section::LocalStorage {
                                let p = &self.based[self.based.len() - 1].pointer;
                                self.local.push(p.address..p.address + p.size);
                            }
                            if item.redefines.is_some() && number.is_none() && self.has_given_address(first) {
                                without_first.insert(first, (area, 0));
                            }
                            (area, 0)
                        }
                        Err(e) => {
                            self.fail(e);
                            continue;
                        }
                    }
                }
                (Section::Linkage, None) => match number {
                    // Each invocation has its own, BY VALUE; for Micro Focus they are as those of a
                    // program: "Usually parameters are passed by reference" (11.6.1).
                    Some(_) if is_method && !self.is_micro_focus_objects() => (Area::Own, self.size),
                    Some(n) => (Area::Parameter(n), 0),
                    // [MF] "in COBOL, the storage for the returning item is allocated in the activating source unit"
                    // (HRLHLHDPF602, HRLHLHPDF307): one more parameter after those of USING.
                    None if self.returning == Some(i) && self.rules.by_value == ByValue::SystemArea => (Area::Parameter(self.parameters.len()), 0),
                    None if self.returning == Some(i) => (Area::Own, self.size),
                    None => continue,
                },
                _ if item.file.is_some_and(|f| self.external_name(f).is_some()) => {
                    let file = item.file.expect("it has one");
                    let name = self.external_name(file).expect("it is EXTERNAL");
                    let size = p.files[file].records.iter().filter_map(|&r| p.items[r].layout).map(|l| l.total() as usize).max();
                    let size = size.unwrap_or(0).max(self.longest_by_clause(file));
                    let nulls = match self.nulls_of(&p.files[file].records) {
                        Ok(nulls) => nulls,
                        Err(e) => {
                            self.fail(e);
                            continue;
                        }
                    };
                    self.externals.push(External { external_name: name.clone(), name, size, of_file: true, first: self.first_of_external(), nulls });
                    (Area::External(self.last_external()), 0)
                }
                _ if item.external => match self.external(i) {
                    Ok(n) => (Area::External(n), 0),
                    Err(e) => {
                        self.fail(e);
                        continue;
                    }
                },
                _ => {
                    // [MF] RDW: the length of the record comes right before the record area (HRCDRHCDIR95).
                    if item.file.is_some_and(|f| p.has_record_words(f)) {
                        self.temporary("(length of the record, by RDW)", RECORD_WORD, Lifetime::Program);
                    }
                    (Area::Own, self.size)
                }
            };
            if let Some(bits) = self.bits_in(i) {
                let found = &p.items[bits];
                let holds = if bits == i { String::new() } else { format!("{name}, as ") };
                let what = format!("{holds}{} has USAGE BIT (HRLHLHPDF40Q)", found.name.as_deref().unwrap_or("FILLER"));
                if let Some(why) = self.bits_refused() {
                    self.fail(Error { position: position(&item.node), text: format!("not supported: {what}{why}") });
                    continue;
                }
                if let Some(text) = self.justified_bits(i) {
                    self.fail(Error { position: position(&item.node), text });
                    continue;
                }
                self.bit_items.push((position(&found.node), what));
            }
            let Some(layout) = item.layout else {
                if let Some(copy) = self.copy_left_in_record(i) {
                    self.fail(crate::syntax::missing(&copy));
                    continue;
                }
                let string = item.node.descendant(&["pictureClause", "pictureString"]);
                // Why its picture is not understood.
                let why = string.as_ref().and_then(|s| self.program.issues.iter().find(|i| Rc::ptr_eq(&i.node, s)));
                // What Cobaltite does not do with SYNCHRONIZED of RM/COBOL in this record, or with SYNCHRONIZED or COMP-6 and the
                // directives MFSYNC, ACUSYNC and COMP-6 of Micro Focus (`layout.rs` of cobaltite-semantics).
                let not_done = self.program.issues.iter().find(|x| {
                    let is_in_record = || (0..p.items.len()).any(|n| Rc::ptr_eq(&p.items[n].node, &x.node) && p.record_of(n) == i);
                    x.certainty == Certainty::Unsure && matches!(x.id, sem::ids::LAYOUT_ALIGNMENT | sem::ids::LAYOUT_LENGTH) && x.text.starts_with("not supported: ") && is_in_record()
                });
                let dynamic = self.dynamic_length_refused(i);
                // Why a table with OCCURS UNBOUNDED in this record cannot be.
                let unbounded = p.issues.iter().find(|x| {
                    let is_it = |n: usize| Rc::ptr_eq(&p.items[n].node, &x.node) && p.items[n].occurs.is_some_and(|o| o.unbounded) && p.record_of(n) == i;
                    x.id == sem::ids::LAYOUT_OCCURRENCES && (0..p.items.len()).any(is_it)
                });
                // [MF] Why it is not known where a bit data item in it is, or how long a bit group is.
                let bits = self.bits_in(i).and_then(|_| {
                    let is_in_record = |x: &sem::Issue| (0..p.items.len()).any(|n| Rc::ptr_eq(&p.items[n].node, &x.node) && p.record_of(n) == i);
                    p.issues.iter().find(|x| matches!(x.id, sem::ids::LAYOUT_BITS | sem::ids::LAYOUT_LENGTH) && is_in_record(x))
                });
                let text = match (string.map(|p| upper(&p)), why) {
                    // PIC U DYNAMIC LENGTH as well: its length is that of DYNAMIC LENGTH, whatever its class.
                    _ if dynamic.is_some() => dynamic.expect("it is some"),
                    _ if unbounded.is_some() => unbounded.expect("it is some").text.clone(),
                    _ if self.managed_array_refused(i).is_some() => self.managed_array_refused(i).expect("it is some"),
                    (Some(p), _) if p.starts_with('U') => format!("not supported: {name}, which has USAGE UTF-8: {}", self.utf8_refused()),
                    (_, Some(why)) => format!("the length of {name} is not known: {}", why.text),
                    _ if not_done.is_some() => not_done.expect("it is some").text.clone(),
                    _ if bits.is_some_and(|x| x.text.starts_with("not supported: ") || x.text.starts_with("the length of ")) => bits.expect("it is some").text.clone(),
                    _ if bits.is_some() => format!("the length of {name} is not known: {}", bits.expect("it is some").text),
                    _ => self.why_without_length(i, &name),
                };
                self.fail(Error { position: position(&item.node), text });
                continue;
            };
            if self.returning == Some(i) && p.is_unbounded(i) {
                let text = format!("{name}, which has OCCURS UNBOUNDED, cannot be after RETURNING in the header (HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, p. 209)");
                self.fail(Error { position: position(&item.node), text });
                continue;
            }
            if place.1 as u64 + layout.total() > MAX_MEMORY {
                self.fail(Error { position: position(&item.node), text: "there is too much data".into() });
                return;
            }
            self.records.insert(i, place);
            if self.returning == Some(i) && place.0 != Area::Own {
                let storage = self.size..self.size + layout.total() as usize;
                self.size = storage.end;
                self.extents.insert(storage.start, storage.end);
                self.local.push(storage.clone());
                self.returning_storage = Some(storage);
            }
            if let Some(area) = area.filter(|a| !file_records.contains_key(a)) {
                file_records.insert(area, place);
                // The records of the other files can come after other data.
                if place.0 == Area::Own {
                    let all = p.items.iter().filter(|x| x.parent.is_none() && x.file.is_some_and(|f| self.areas[f] == area));
                    let longest = all.filter_map(|x| x.layout).map(|l| l.total()).max().unwrap_or(0);
                    let files = (0..p.files.len()).filter(|&f| self.areas[f] == area);
                    let by_clause = files.map(|f| self.longest_by_clause(f)).max().unwrap_or(0);
                    let end = place.1 + longest.max(by_clause as u64).min(MAX_MEMORY) as usize;
                    self.size = self.size.max(end);
                    self.extents.insert(place.1, end);
                }
            }
            if place.0 == Area::Own {
                let end = place.1 + layout.total() as usize;
                self.size = self.size.max(end);
                let extent = self.extents.entry(place.1).or_default();
                *extent = end.max(*extent);
                // Those of DECLARE and of parameterized sections are allocated for each time
                // the block is entered (DECLARE"2", the default, GUID-E7356F19), or in
                // LOCAL-STORAGE (DECLARE"1"): either way each call has its own.
                let is_block_local = self.is_recursive && p.locals.iter().any(|l| l.item == i);
                // [MF] With OOCTRL(+W) that of a method is "Working-Storage to mean Local-Storage in methods"
                // (cyadir of Server Express 1.0 to 4.0 SP2; those of Visual COBOL do not tell of it).
                let is_local_working = is_method && item.section == Section::WorkingStorage && self.is_micro_focus_objects() && self.program.settings.working_storage_of_objects() == Some(true);
                if item.section == Section::LocalStorage || is_local_working || self.returning == Some(i) || is_method && self.parameters.contains(&i) || is_block_local {
                    self.local.push(place.1..end);
                }
            }
        }
        let looked_at = cobaltite_semantics::indexes_without_set(self.model, self.id);
        for i in 0..p.indexes.len() {
            // With OLDINDEX of Micro Focus an index reaches 65535, and longer tables are not to have
            // one (HRCDRHCDIR4P). One with OCCURS UNBOUNDED has as many as fit into the greatest storage.
            let most = p.most_occurrences(p.indexes[i].item);
            if self.index_size() == 2 && most.is_some_and(|n| n > 65535) {
                let text = format!("not supported: the index {} of a table of more than 65535, with OLDINDEX", p.indexes[i].name.to_uppercase());
                self.fail(Error { position: position(&p.indexes[i].name_node), text });
            }
            // [MF] With EXTINDEX those of the tables of an EXTERNAL record are EXTERNAL as well, each by its name
            // (cyadir of Object COBOL 4.1, 0107), and so have what that record has.
            let in_external = self.records.get(&p.record_of(p.indexes[i].item)).is_some_and(|r| matches!(r.0, Area::External(_)));
            if p.settings.external_indexes && in_external {
                let name = format!("INDEX-NAME {}", p.indexes[i].name.to_uppercase());
                self.externals.push(External { external_name: name.clone(), name, size: self.index_size(), of_file: false, first: self.first_of_external(), nulls: Vec::new() });
                self.indexes.push((Area::External(self.last_external()), 0));
                continue;
            }
            let of_each_call = p.index_is_of_each_call(i);
            let lifetime = if of_each_call { Lifetime::Call } else { Lifetime::Program };
            let address = self.counter(&p.indexes[i].name, self.index().digits, lifetime).address;
            if of_each_call && looked_at.contains(&i) {
                let upper_name = p.indexes[i].name.to_uppercase();
                let flag = self.temporary(&format!("(set {upper_name})"), 1, Lifetime::Call).address;
                self.unset_indexes.push(crate::UnsetIndex { address, name: upper_name.clone(), flag, index: i });
                self.unset_by_address.insert(address, (upper_name, flag));
            }
            self.indexes.push((Area::Own, address));
        }
        self.note_records();
        self.dereferencing();
        self.transfers();
    }

    pub fn parameters(&self) -> &[ItemId] {
        &self.parameters
    }

    /// See [`Program::parameter_sizes`]. A record which redefines a parameter is at its place, unless it is a parameter itself.
    fn parameter_sizes(&self) -> Vec<Option<usize>> {
        let size = |i: ItemId, address: usize| {
            let layout = self.program.items[i].layout.filter(|_| !self.program.is_unbounded(i))?;
            Some(address + layout.total() as usize)
        };
        let of = |n: usize| {
            let there = self.records.iter().filter(|(_, r)| r.0 == Area::Parameter(n)).map(|(&i, r)| size(i, r.1));
            // One with no record of its own there, as its address is set, has no size which is known.
            there.reduce(|a, b| Some(a?.max(b?))).flatten()
        };
        (0..self.parameters.len()).map(of).collect()
    }

    /// Adds an EXTERNAL record to [`Program::externals`].
    fn external(&mut self, id: ItemId) -> Result<ExternalId> {
        let item = &self.program.items[id];
        let Some(name) = item.name.clone().filter(|_| item.section == Section::WorkingStorage) else {
            return error(&item.node, "not supported: EXTERNAL here");
        };
        let (name, external_name) = match item.node.child_named("externalClause").map(|c| nodes(&c)).as_deref() {
            // "Folding the name to upper case" (HRLHLHCLANU005) is done: the names of items are in capitals from the parser on.
            None | Some([]) => (name.clone(), name),
            Some([literal]) => match self.literal(literal)? {
                Operand::Text(t) => {
                    self.needs("run.external-record-names", literal)?;
                    let name = self.name_of(&t, "EXTERNAL", literal)?;
                    (name.clone(), name)
                }
                _ => return unsupported(literal),
            },
            _ => return unsupported(&item.node),
        };
        // RM/COBOL fills the read-write memory of the run unit with its fill character, also the items of
        // WORKING-STORAGE without a VALUE (User's Guide, second edition, pp. 205, 367), which EXTERNAL
        // records are; the run starts them as LOW-VALUES.
        if self.dialect().fill_character {
            return error(
                &item.node,
                format!(
                    "not supported: the EXTERNAL record {name}, which RM/COBOL fills with its fill character, a space unless the F \
                     Option or FILL-CHARACTER says otherwise (User's Guide, second edition, pp. 205, 367), as other data without a VALUE"
                ),
            );
        }
        let size = self.size_of_external(id)?;
        // Those of the records which redefine it too, whose storage it is.
        let items = &self.program.items;
        let is_of_it = |&i: &ItemId| items[i].parent.is_none() && std::iter::successors(Some(i), |&i| items[i].redefines).last() == Some(id);
        let nulls = self.nulls_of(&(0..items.len()).filter(is_of_it).collect::<Vec<_>>())?;
        self.externals.push(External { name, external_name, size, of_file: false, first: self.first_of_external(), nulls });
        Ok(self.last_external())
    }

    /// Which record the one is that was described last.
    pub(crate) fn last_external(&self) -> ExternalId {
        crate::externals::last(&self.rules, &self.externals)
    }

    /// How many bytes an EXTERNAL record has. [MF] A record which redefines it can be longer, and is storage of it then: the other programs
    /// need the same one (HRLHLHPDF409, HRLHLHPDF40K). For the others it must not be longer (X3.23-1985, VI-38, syntax rule 6; p. 226
    /// of the Language Reference of Enterprise COBOL 6.4; cobc 3.2).
    fn size_of_external(&self, id: ItemId) -> Result<usize> {
        let items = &self.program.items;
        let own = self.layout(id, &items[id].node)?.total();
        let mut size = own;
        for (i, item) in items.iter().enumerate().filter(|(_, x)| x.redefines.is_some() && x.parent.is_none()) {
            let redefined = std::iter::successors(Some(i), |&i| items[i].redefines).last();
            let Some(total) = item.layout.map(|l| l.total()).filter(|&n| redefined == Some(id) && n > own) else { continue };
            if self.rules.surroundings != cobaltite_rules::Surroundings::MicroFocus {
                let name = |i: ItemId| items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
                return error(&item.node, format!("{} has {total} bytes, and cannot have more than the EXTERNAL record {}, which it redefines and which has {own}", name(i), name(id)));
            }
            size = size.max(total);
        }
        Ok(size as usize)
    }

    /// Where the object references of these records are in their storage, and how many bytes each has: "A data item of class object is
    /// initialized to null", also "when storage for the data item is allocated" (HRLHLHPDF40R). So for the null bytes of COMP-6"1".
    fn nulls_of(&self, records: &[ItemId]) -> Result<Vec<(usize, usize)>> {
        let mut nulls = Vec::new();
        for (i, item) in self.program.items.iter().enumerate() {
            if item.usage == Usage::ObjectReference && records.contains(&self.program.record_of(i)) {
                let size = item.layout.map_or(0, |l| l.size as usize);
                nulls.extend(self.offsets(i)?.into_iter().map(|at| (at, size)));
            }
        }
        nulls.extend(self.null_bytes_of(records)?.into_iter().map(|(_, at)| (at, 1)));
        Ok(nulls)
    }

    /// [MF] The null bytes of COMP-6"1" in these records, each with its record and where it is in it: "a byte containing a zero"
    /// (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0). That it is there in a redefinition too, where it lies behind what is
    /// redefined, is ours, as is that the bytes of what is redefined stay (SHS-185). Each occurrence is looked at by itself.
    pub(crate) fn null_bytes_of(&self, records: &[ItemId]) -> Result<Vec<(ItemId, usize)>> {
        let items = &self.program.items;
        let mut out = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let record = self.program.record_of(i);
            if item.parent.is_none() || !sem::storage::null_byte_before(item, &self.program.settings.rules) || !records.contains(&record) {
                continue;
            }
            // Where the occurrences of what the groups around it redefine start, in order, and how long one is.
            let mut redefined = Vec::new();
            for group in std::iter::successors(item.parent, |&i| items[i].parent) {
                let Some(first) = std::iter::successors(items[group].redefines, |&i| items[i].redefines).last() else { continue };
                let mut starts = self.offsets(first)?;
                starts.sort_unstable();
                redefined.push((starts, self.layout(first, &items[first].node)?.size as usize));
            }
            let is_redefined = |at: usize| redefined.iter().any(|(starts, size)| starts[..starts.partition_point(|&s| s <= at)].last().is_some_and(|s| at < s + size));
            out.extend(self.offsets(i)?.into_iter().map(|at| at - 1).filter(|&at| !is_redefined(at)).map(|at| (record, at)));
        }
        Ok(out)
    }

    /// [MF] What the bytes of an EXTERNAL record have when the run unit starts, that of a file too: DEFAULTBYTE "initializes each otherwise
    /// undefined byte of the Data Division" (cyadir of Object COBOL 4.1 and Server Express 2.0), of the Working-Storage Section by the later
    /// page (HRCDRHCDIR2L), so "all data items [...] except for those items given
    /// a VALUE clause", and INIT-BY-TYPE leaves those which are EXTERNAL out (GUID-FC6FFD2F). They are as at first only "when the run unit
    /// is activated" (HRLHLHCPRO01U961), so CANCEL and INITIAL do not set them again. Bytes 0 for the other dialects: for IBM what they have
    /// is undefined (Enterprise COBOL 6.4 Programming Guide, p. 608).
    fn first_of_external(&self) -> u8 {
        match self.rules.first_value {
            FirstValue::Byte(byte) if self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus => byte,
            _ => 0,
        }
    }

    /// Whether another file has its records at the same place.
    pub fn shares_record(&self, file: FileId) -> bool {
        self.areas.iter().filter(|&&a| a == self.areas[file]).count() > 1
    }

    /// If one of the files of the program is EXTERNAL, its name as SELECT has it.
    pub fn external_name(&self, file: FileId) -> Option<String> {
        let file = &self.program.files[file];
        file.description.as_ref().filter(|d| d.has_child("externalClause"))?;
        Some(text_of(&*file.select.as_ref()?.child_named("selectClause")?.child_named("fileName")?))
    }

    /// Where the record of an item starts, if it has storage.
    pub fn record_at(&self, id: ItemId) -> Option<(Area, usize)> {
        self.records.get(&self.program.record_of(id)).copied()
    }

    fn index(&self) -> Number {
        crate::rules::index(&self.rules, self.program.settings.rules.storage.index)
    }

    /// How many bytes an index name has.
    fn index_size(&self) -> usize {
        hidden("", 0, self.index().digits).size
    }

    /// COMP-5 with a sign and so many digits, in the order of the bytes of the machine.
    pub(crate) fn native(&self, digits: u32) -> Number {
        Number { repr: Repr::Native { is_little: self.rules.is_little_endian }, ..Number::counter(digits) }
    }

    /// [MF] The bytes of LOCAL-STORAGE which have no value at the start of an activation (HRLHLHCPRO01U052).
    fn unset(&self, mut given: Vec<Range<usize>>) -> Vec<Range<usize>> {
        let p = self.program;
        if self.rules.surroundings != cobaltite_rules::Surroundings::MicroFocus {
            return Vec::new();
        }
        for (i, item) in p.items.iter().enumerate() {
            let size = item.layout.map_or(0, |l| l.size as usize);
            if p.items[p.record_of(i)].section == Section::LocalStorage && (item.usage == Usage::ObjectReference || is_sql_handle(&item.usage)) {
                given.extend(self.everywhere(i, Vec::new()).unwrap_or_default().into_iter().map(|(a, _)| a..a + size));
            }
        }
        given.sort_by_key(|r| r.start);
        let mut out: Vec<Range<usize>> = Vec::new();
        let mut records: Vec<Range<usize>> = self.records.iter().filter(|(&i, r)| r.0 == Area::Own && p.items[i].section == Section::LocalStorage && !p.items[i].global && !p.items[i].external && p.items[i].redefines.is_none())
            .map(|(&i, r)| r.1..r.1 + p.items[i].layout.map_or(0, |l| l.total() as usize)).collect();
        records.sort_by_key(|r| r.start);
        for r in records {
            let mut at = r.start;
            for g in given.iter().filter(|g| g.start < r.end && r.start < g.end) {
                if g.start > at {
                    out.push(at..g.start);
                }
                at = at.max(g.end);
            }
            if at < r.end {
                match out.last_mut().filter(|l| l.end == at) {
                    Some(l) => l.end = r.end,
                    None => out.push(at..r.end),
                }
            }
        }
        out
    }

    /// What items have which are without a VALUE. Those which redefine others
    /// do not count, nor do the records of files, but for Micro Focus.
    fn cleared(&mut self) -> Vec<(usize, Vec<u8>)> {
        let p = self.program;
        let mut out = Vec::new();
        match self.rules.first_value {
            FirstValue::LowValues if !self.rules.separate_signs_are_zero && !p.settings.init_by_type => return out,
            FirstValue::LowValues | FirstValue::Initialized => {}
            FirstValue::Spaces | FirstValue::Byte(_) => {
                let byte = self.rules.first_value.byte(charset::local).unwrap_or_default();
                let records = self.records.iter().filter(|(&i, r)| r.0 == Area::Own && p.items[i].file.is_none() && p.items[i].redefines.is_none());
                // Also what is behind the first description, where a longer one redefines the record: DEFAULTBYTE initializes "each
                // undefined byte" of the Working-Storage Section (HRCDRHCDIR2L). Not for GnuCOBOL: cobc 3.2 has X"00" there with
                // each -std (design/probes/shared-storage/behind-3.2.txt).
                let is_all = self.rules.surroundings != cobaltite_rules::Surroundings::GnuCobol;
                for (&i, r) in records {
                    let first = p.items[i].layout.map_or(0, |l| l.total() as usize);
                    let size = if is_all { self.extents.get(&r.1).map_or(first, |end| end - r.1) } else { first };
                    out.push((r.1, vec![byte; size]));
                }
                // [MF] "Internal data items in the File Section are initialized in accordance with the setting of the DEFAULTBYTE
                // Compiler directive" (HRLHLHCPRO01U052): the whole record area, which the RECORD clause can make longer than each
                // record. That of an EXTERNAL file has it once, see `first_of_external`.
                if self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus {
                    for (&i, r) in &self.records {
                        let Some(file) = p.items[i].file.filter(|_| r.0 == Area::Own) else { continue };
                        let size = p.items[i].layout.map_or(0, |l| l.total() as usize).max(self.longest_by_clause(file));
                        // As the storage which was reserved for it, which MAX_MEMORY limits.
                        out.push((r.1, vec![byte; size.min(self.size - r.1)]));
                    }
                }
                // [MF] The null bytes of COMP-6"1", also in the record area of a file.
                let own: Vec<ItemId> = self.records.iter().filter(|(_, r)| r.0 == Area::Own).map(|(&i, _)| i).collect();
                match self.null_bytes_of(&own) {
                    Ok(places) => out.extend(places.into_iter().map(|(record, at)| (self.records[&record].1 + at, vec![0]))),
                    Err(e) => self.fail(e),
                }
                out.extend(self.indexes.iter().filter(|i| i.0 == Area::Own).map(|&(_, address)| (address, vec![byte; self.index_size()])));
                let has_object = p.items.iter().enumerate().any(|(i, item)| item.usage == Usage::ObjectReference && self.returning == Some(p.record_of(i)));
                if let Some(storage) = self.returning_storage.clone().filter(|_| !has_object) {
                    out.push((storage.start, vec![byte; storage.len()]));
                }
                // "A data item of class object is initialized to null" (lrpdf4 of Server Express
                // 2.0, HRLHLHPDF40R), which ISO2002"2" does not change, as it does for pointers
                // (HRCDRHCDIR3V). Also in the record area of a file.
                for (i, item) in p.items.iter().enumerate() {
                    let is_own = self.records.get(&p.record_of(i)).is_some_and(|r| r.0 == Area::Own);
                    if item.usage == Usage::ObjectReference && item.value.is_none() && is_own {
                        let size = item.layout.map_or(0, |l| l.size as usize);
                        match self.everywhere(i, vec![0; size]) {
                            Ok(values) => out.extend(values),
                            Err(e) => self.fail(e),
                        }
                    }
                }
            }
        }
        for (i, item) in p.items.iter().enumerate() {
            let record = p.record_of(i);
            let is_own = self.records.get(&record).is_some_and(|r| r.0 == Area::Own) && p.items[record].file.is_none();
            if item.is_group() || item.renames.is_some() || item.value.is_some() || !is_own {
                continue;
            }
            let around = std::iter::successors(Some(i), |&i| p.items[i].parent);
            if around.clone().any(|i| p.items[i].redefines.is_some()) || around.skip(1).any(|i| p.items[i].value.is_some()) {
                continue;
            }
            if p.settings.init_by_type && p.items[record].section == Section::WorkingStorage {
                out.extend(self.by_type(i));
                continue;
            }
            // What is all zero anyway, with the handles of Pro*COBOL, which are pointers (see `kind_with_any_characters`).
            if matches!(item.usage, Usage::Float | Usage::Double | Usage::Index | Usage::ObjectReference) || self.pointer_usage(&item.usage).is_some() || is_sql_handle(&item.usage) {
                continue;
            }
            let is_separate = item.sign.is_some_and(|s| s.separate);
            match self.rules.first_value {
                FirstValue::Initialized => {}
                _ if is_separate && self.rules.separate_signs_are_zero => {}
                _ => continue,
            }
            if self.rules.first_value == FirstValue::Initialized {
                out.extend(self.slack_after(i));
            }
            match self.cleared_value(i) {
                Ok(values) => out.extend(values),
                Err(e) => self.fail(e),
            }
        }
        out
    }

    /// [MF] INIT-BY-TYPE: what an item of the WORKING-STORAGE SECTION without a VALUE has. "Alphabetic,
    /// alphanumeric, alphanumeric edited and numeric edited items are initialized to spaces", numeric
    /// edited ones to zero for OSVS; "numeric items are initialized to zero"; "pointer items are initialized
    /// to null" (GUID-FC6FFD2F). The index names of its tables are 1, see `initial_values`. "Index items are
    /// initialized to the value 1": whether that is also for USAGE INDEX items the page does not tell.
    fn by_type(&mut self, i: ItemId) -> Vec<(usize, Vec<u8>)> {
        let item = &self.program.items[i];
        let size = item.layout.map_or(0, |l| l.size as usize);
        let found = match item.usage {
            Usage::Index => {
                let name = item.name.clone().unwrap_or_default();
                Err(Error { position: position(&item.node), text: format!("not supported: {name}, a USAGE INDEX item without a VALUE with INIT-BY-TYPE, as its page does not tell whether its \"index items\" are such items") })
            }
            // The point UDT057, which no level accepts, as no value is recorded for it.
            Usage::Bit if self.is_bits(i) => {
                let place = format!("not supported: {}, a bit data item without a VALUE with INIT-BY-TYPE", item.name.as_deref().unwrap_or("FILLER"));
                match self.decide("UDT057", &place) {
                    Err(text) => Err(Error { position: position(&item.node), text }),
                    Ok(value) => unreachable!("UDT057 has no value, so the registry accepts none: {value}"),
                }
            }
            Usage::ObjectReference | Usage::Float | Usage::Double => self.everywhere(i, vec![0; size]),
            ref u if self.pointer_usage(u).is_some() || is_sql_handle(u) => self.everywhere(i, vec![0; size]),
            _ => match self.kind_of(i) {
                Ok(k) if k.numeric_editing().is_some() && !self.program.settings.osvs => self.everywhere(i, vec![charset::local(b' '); size]),
                Ok(Kind::Dbcs(..)) => {
                    let name = item.name.clone().unwrap_or_default();
                    Err(Error { position: position(&item.node), text: format!("not supported: {name}, a DBCS item without a VALUE with INIT-BY-TYPE, as its page does not tell what such items have (GUID-FC6FFD2F)") })
                }
                Ok(_) => self.cleared_value(i),
                Err(e) => Err(e),
            },
        };
        found.unwrap_or_else(|e| {
            self.fail(e);
            Vec::new()
        })
    }

    /// The bytes which SYNCHRONIZED leaves free after an item without a VALUE, as
    /// cobc fills them: like a text or number which is right before them.
    pub fn slack_after(&self, id: ItemId) -> Vec<(usize, Vec<u8>)> {
        let items = &self.program.items;
        let Some(byte) = self.filler(id) else { return Vec::new() };
        let mut at = id;
        loop {
            let (Some(parent), Some(l)) = (items[at].parent, items[at].layout) else { return Vec::new() };
            let behind = items[parent].children.iter().skip_while(|&&c| c != at).skip(1);
            let end = (l.offset + l.total()) as usize;
            if let Some(&next) = behind.clone().find(|&&c| items[c].redefines.is_none()) {
                let Some(start) = items[next].layout.map(|l| l.offset as usize).filter(|&s| s > end) else { return Vec::new() };
                let (Ok(groups), Some(group)) = (self.everywhere(parent, Vec::new()), items[parent].layout) else { return Vec::new() };
                let from = end - group.offset as usize;
                return groups.into_iter().map(|(a, _)| (a + from, vec![byte; start - end])).collect();
            }
            if self.filler(parent) != Some(byte) {
                return Vec::new();
            }
            at = parent;
        }
    }

    /// The character which all of an item has, if there is no VALUE in it.
    fn filler(&self, id: ItemId) -> Option<u8> {
        let item = &self.program.items[id];
        if item.value.is_some() {
            return None;
        }
        if item.is_group() {
            let mut all = item.children.iter().filter(|&&c| self.program.items[c].redefines.is_none()).map(|&c| self.filler(c));
            let first = all.next()??;
            return all.all(|b| b == Some(first)).then_some(first);
        }
        match self.kind_of(id).ok()? {
            Kind::Text | Kind::RightText => Some(charset::local(b' ')),
            // Zero has a sign in a digit with the signs of IBM.
            Kind::Number(n) if matches!(n.repr, Repr::Zoned(SignPlace::First | SignPlace::Last)) && !(n.signed && n.signs.in_positive_digits()) => Some(charset::local(b'0')),
            _ => None,
        }
    }

    pub fn cleared_value(&self, id: ItemId) -> Result<Vec<(usize, Vec<u8>)>> {
        let node = &self.program.items[id].node;
        let (kind, layout) = (self.kind_of(id)?, self.layout(id, node)?);
        let mut bytes = vec![0; layout.size as usize];
        if move_to(&kind, &mut bytes, Source::Figurative(zero_or_space(&kind))).is_err() {
            return unsupported(node);
        }
        self.everywhere(id, bytes)
    }

    /// The same bytes for all occurrences of an item.
    pub(crate) fn everywhere(&self, id: ItemId, bytes: Vec<u8>) -> Result<Vec<(usize, Vec<u8>)>> {
        let record = self.records[&self.program.record_of(id)].1;
        Ok(self.offsets(id)?.into_iter().map(|a| (record + a, bytes.clone())).collect())
    }

    /// Where each occurrence of an item is in its record.
    fn offsets(&self, id: ItemId) -> Result<Vec<usize>> {
        let mut offsets = vec![self.layout(id, &self.program.items[id].node)?.offset as usize];
        for (_, stride, max) in self.tables(id)? {
            offsets = offsets.iter().flat_map(|a| (0..max as usize).map(move |n| a + n * stride)).collect();
        }
        Ok(offsets)
    }

    /// [MF] "Intrinsic-function-name-1 must not be specified as a user-defined word within the scope of this Repository paragraph", nor
    /// with ALL the name of any intrinsic function (HRLHLHPDF206): those of Micro Focus at the version set. A name which only another
    /// dialect or a later version has as a function is a name as any other.
    fn names_of_functions(&mut self) {
        if self.program.settings.rules.functions_by_repository != Some(true) {
            return;
        }
        let p = self.program;
        let items = p.items.iter().filter_map(|i| Some((i.name.clone()?, i.node.clone())));
        let conditions = p.conditions.iter().map(|c| (c.name.clone(), c.node.clone()));
        let indexes = p.indexes.iter().map(|i| (i.name.clone(), i.name_node.clone()));
        let constants = p.constants.iter().map(|c| (c.name.clone(), c.name_node.clone()));
        let procedures = p.procedures.iter().map(|q| (q.name.clone(), q.name_node.clone()));
        let files = p.files.iter().map(|f| (f.name.clone(), f.name_node.clone()));
        // Mnemonic names, alphabets, classes and the like. The REPOSITORY paragraph itself names functions, and a counter is no word of
        // the user.
        let is_of_user = |kind: &str| !matches!(kind, "intrinsic function" | "function" | "counter");
        let others = p.others.iter().filter(|o| is_of_user(o.kind)).map(|o| (o.name.clone(), o.name_node.clone()));
        let named: Vec<(String, Rc<Tree>)> =
            items.chain(conditions).chain(indexes).chain(constants).chain(procedures).chain(files).chain(others).collect();
        for (name, node) in named {
            if !self.outwards().any(|l| l.program.takes_without_function(&name)) {
                continue;
            }
            let text = match self.micro_focus_has_function(&name) {
                Some(false) => continue,
                Some(true) => format!("{name} cannot be a name of the program, as the REPOSITORY paragraph has it as an intrinsic function (HRLHLHPDF206)"),
                None => format!(
                    "not supported: {name} as a name of the program, as the REPOSITORY paragraph has the intrinsic functions (HRLHLHPDF206), \
                     and whether the version set has {name} as one is not known"
                ),
            };
            self.fail(Error { position: position(&node), text });
        }
    }

    fn initial_values(&mut self) -> Vec<(usize, Vec<u8>)> {
        let p = self.program;
        let mut out = Vec::new();
        let mut first = vec![0; self.index_size()];
        self.index().put(&mut first, cobaltite_runtime::Decimal::new(1, 0), false, false);
        for (index, &(area, address)) in p.indexes.iter().zip(&self.indexes) {
            if area != Area::Own {
                continue;
            }
            // [MF] With INIT-BY-TYPE those of the tables of the WORKING-STORAGE SECTION (GUID-FC6FFD2F).
            let is_by_type = p.settings.init_by_type && p.items[p.record_of(index.item)].section == Section::WorkingStorage;
            if self.rules.first_value == FirstValue::Initialized || is_by_type {
                out.push((address, first.clone()));
            }
        }
        for (i, item) in p.items.iter().enumerate() {
            let is_own = self.records.get(&p.record_of(i)).is_some_and(|r| r.0 == Area::Own);
            if item.value.is_some() && p.items[p.record_of(i)].external && self.rules.first_value == FirstValue::LowValues {
                self.fail(Error { position: position(&item.node), text: "not supported: VALUE in an EXTERNAL record".into() });
            }
            if item.value.is_none() || !is_own {
                continue;
            }
            // [MF] Bit by bit, when the bytes around them are there.
            if self.is_bits(i) {
                match self.initial_bits(i) {
                    Ok(values) => self.bit_values.extend(values),
                    Err(e) => self.fail(e),
                }
                continue;
            }
            match self.initial_value(i) {
                Ok(values) => out.extend(values),
                Err(e) => self.fail(e),
            }
        }
        out
    }

    /// The bytes of all occurrences.
    pub fn initial_value(&self, id: ItemId) -> Result<Vec<(usize, Vec<u8>)>> {
        // [MF] By the setting of DBSPACE where the item is described (HHBUCHCOMP08), see `sem::Program::dbcs_space_turned`.
        let is_turned = self.program.dbcs_space_turned.contains(&(Rc::as_ptr(&self.program.items[id].node) as usize));
        let outer = self.dbcs_space_turned.replace(is_turned);
        let clause = self.program.items[id].value_clause.clone().expect("the clause of the value");
        let is_of_table = self.program.settings.rules.table_values == Some(true) && parts(&clause).iter().any(|p| matches!(p, Part::Word(w) if w == "FROM"));
        let value = match (is_of_table, &nodes(&clause)[..]) {
            (true, _) => self.values_of_table(id, &clause),
            (false, [one]) => self.initial_value_of(id, &clause, one),
            _ => unsupported(&clause),
        };
        self.dbcs_space_turned.set(outer);
        value
    }

    /// [MF] The VALUE of a table (HRLHLHPDF40R, format 4 there): the literals in turn for one occurrence after the other from the one
    /// of FROM on, the innermost subscript first, and again from the first literal, to that of TO, or to the last one. Of two parts
    /// for an occurrence the last one holds, so the pieces are in the order of the source. No part, no value: such an occurrence is
    /// as one of an item without VALUE.
    fn values_of_table(&self, id: ItemId, clause: &Rc<Tree>) -> Result<Vec<(usize, Vec<u8>)>> {
        const PAGE: &str = "(HRLHLHPDF40R)";
        let tables = self.tables(id)?;
        if tables.is_empty() {
            return error(clause, format!("VALUE with FROM is for an item with OCCURS or in one {PAGE}"));
        }
        // The place of an occurrence among all, as `everywhere` has them.
        let place = |subscripts: &[Rc<Tree>], word: &str| -> Result<usize> {
            if subscripts.len() != tables.len() {
                return error(clause, format!("{word} needs a subscript for each OCCURS of the item, which are {} {PAGE}", tables.len()));
            }
            let mut at = 0;
            for (subscript, (_, _, max)) in subscripts.iter().zip(&tables) {
                let text = text_of(subscript);
                let Some(n) = text.parse::<u64>().ok().filter(|n| (1..=*max).contains(n)) else {
                    return error(subscript, format!("the subscript {text} of {word} is not an integer from 1 to {max}, as OCCURS has it {PAGE}"));
                };
                at = at * *max as usize + (n - 1) as usize;
            }
            Ok(at)
        };
        let all: usize = tables.iter().map(|t| t.2 as usize).product();
        // The literals of a part, the subscripts of FROM and of TO.
        let mut given: Vec<(Vec<Rc<Tree>>, Vec<Rc<Tree>>, Vec<Rc<Tree>>)> = Vec::new();
        let mut word = String::new();
        for p in parts(clause) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "VALUE" | "VALUES" | "IS" | "ARE" | "(" | ")") => {}
                Part::Word(w) if matches!(w.as_str(), "FROM" | "TO") => word = w,
                Part::Word(_) => return unsupported(clause),
                Part::Node(n) if n.is_node_named("subscript") => match (given.last_mut(), word.as_str()) {
                    (Some(part), "FROM") => part.1.push(n),
                    (Some(part), "TO") => part.2.push(n),
                    _ => return unsupported(clause),
                },
                Part::Node(n) => match given.last_mut() {
                    Some(part) if part.1.is_empty() => part.0.push(n),
                    _ => given.push((vec![n], Vec::new(), Vec::new())),
                },
            }
        }
        let mut out = Vec::new();
        for (literals, from, to) in given {
            let first = place(&from, "FROM")?;
            let last = if to.is_empty() { all - 1 } else { place(&to, "TO")? };
            if last < first {
                return error(clause, format!("the occurrence of TO is before that of FROM {PAGE}"));
            }
            let values = literals.iter().map(|one| self.initial_value_of(id, clause, one)).collect::<Result<Vec<_>>>()?;
            out.extend((first..=last).map(|at| values[(at - first) % values.len()][at].clone()));
        }
        Ok(out)
    }

    /// What the literal `one` of the VALUE clause gives each occurrence.
    fn initial_value_of(&self, id: ItemId, clause: &Rc<Tree>, one: &Rc<Tree>) -> Result<Vec<(usize, Vec<u8>)>> {
        let item = &self.program.items[id];
        // [MF] "A constant-name may be used wherever a literal appears in a format. Its effect is
        // as if the literal in the VALUE clause of its data description had been written instead"
        // (Constant-names, GUID-286A88B5 of Visual COBOL 11.0): VALUE objectReferenceSize in
        // bag.cbl of Personal COBOL 1.1. A data item is no literal.
        let named_constant = match one.is_node_named("constant") {
            true => match self.named(&only(one)?)? {
                Operand::Item(_) | Operand::Function(_) => return error(one, format!("{} is no literal nor constant, which a VALUE clause needs", text_of(one))),
                constant => Some(constant),
            },
            false => None,
        };
        let (kind, layout) = (self.kind(id)?, self.layout(id, &item.node)?);
        match (&*kind, crate::pointers::is_null(one)) {
            (Kind::Pointer(_) | Kind::Object, true) => return self.everywhere(id, vec![0; layout.size as usize]),
            (Kind::Pointer(_) | Kind::Object, false) | (_, true) => {
                return error(clause, "only a pointer or an object reference can have the VALUE NULL, and it cannot have another one")
            }
            _ => {}
        }
        // [MF] An item of class DBCS has a DBCS literal (HRLHLHDBCS0X).
        let before = self.dbcs_literals.replace(matches!(*kind, Kind::Dbcs(Some(_), ..)).then_some(false));
        // [MF] A b"" literal which is a number (GUID-9B910ADC).
        let is_number = matches!(&*kind, Kind::Number(_) | Kind::Floating(_)) || kind.numeric_editing().is_some();
        let named_constant = match named_constant {
            None if is_number => self.binary_number(one)?,
            constant => constant,
        };
        let lowered = (|| -> Result<Operand> { Ok(match (self.floating_literal(one), &*kind) {
            _ if named_constant.is_some() => named_constant.clone().expect("a constant"),
            (Some(number), Kind::Floating(_)) => Operand::Number(number?, 1),
            (Some(_), _) if self.rules.is_limited() => {
                return error(clause, "only COMP-1 and COMP-2 can have a floating-point literal as their VALUE");
            }
            (Some(_), _) => self.operand(one)?,
            (None, Kind::Floating(_)) if self.rules.is_limited() => match self.literal(one)? {
                Operand::Number(n, _) if !n.is_zero() => {
                    return error(clause, "COMP-1 and COMP-2 need a floating-point literal as their VALUE, such as 1.5E0");
                }
                other => other,
            },
            _ => self.literal(one)?,
        }) })();
        let is_dbcs_literal = self.dbcs_literals.replace(before) == Some(true);
        // [MF] NCHAR: the VALUE of an item of class NCHAR is an NCHAR literal (HRLHLHEDBC0P); which others are one,
        // by the version, `nchar_value` tells.
        let literal = match (&*kind, lowered?) {
            (Kind::Dbcs(Some(_), _, Some(code)), literal) if !is_dbcs_literal && !matches!(literal, Operand::Figurative(Figurative::Space)) => {
                self.nchar_value(&literal, one, item, *code, clause)?
            }
            (_, literal) => literal,
        };
        // [MF] VALUE of an external floating-point item: only a text literal of the exact external form, and not zero
        // (HRLHLHPDF40R, later than HRLHLHPDF40G which forbids the clause; DAT-151).
        if let Kind::ExternalFloat(ef) = &*kind {
            let name = item.name.clone().unwrap_or_else(|| "FILLER".to_string());
            let Operand::Text(text) = &literal else {
                return error(clause, format!("not yet: the VALUE of {name} is not yet a text literal of its external form (HRLHLHPDF40R)"));
            };
            if let Err(why) = ef.check_from(text, &name) {
                return match why {
                    cobaltite_runtime::external_float::ParseError::Zero => {
                        error(clause, format!("not yet: a VALUE of zero for {name} (HRLHLHPDF40R)"))
                    }
                    cobaltite_runtime::external_float::ParseError::Invalid(why) => error(
                        clause,
                        format!(
                            "not yet: the VALUE \"{}\" of {name} is not the external form of its picture {}: {why}",
                            String::from_utf8_lossy(text),
                            ef.picture()
                        ),
                    ),
                };
            }
            let mut bytes = vec![0; layout.size as usize];
            bytes[..text.len()].copy_from_slice(text);
            return self.everywhere(id, bytes);
        }
        let mut bytes = vec![0; layout.size as usize];
        // It is not edited, nor put to the right.
        let kind = match &*kind {
            // [MF] "If the item is numeric edited, the value can be a numeric literal or a nonnumeric literal. If the value is a
            // numeric literal, the value contained in the item will be the same as if the numeric literal were moved"
            // (HRLHLHPDF40R).
            k if self.program.settings.rules.moved_edited_values == Some(true) && k.numeric_editing().is_some() && matches!(literal, Operand::Number(..)) => {
                self.unsigned_value(&literal, one)?;
                edited_for_value(k)
            }
            Kind::Floating(_) if matches!(literal, Operand::Number(..) | Operand::Figurative(cobaltite_runtime::Figurative::Zero)) => {
                Some((*kind).clone())
            }
            Kind::Floating(_) => return error(clause, "a number needs a numeric VALUE"),
            Kind::Dbcs(None, ..) => return error(clause, "not supported: a VALUE for DBCS characters, as their code page is not known"),
            // Not edited, nor put to the right.
            Kind::Dbcs(Some(space), _, code) => match &literal {
                Operand::Text(_) if is_dbcs_literal => Some(Kind::Dbcs(Some(*space), DbcsForm::Left, *code)),
                Operand::Figurative(Figurative::Space) => Some(Kind::Dbcs(Some(*space), DbcsForm::Left, *code)),
                // [MF] NCHAR: an NCHAR literal which `nchar_value` has taken.
                _ if code.is_some() => Some(Kind::Dbcs(Some(*space), DbcsForm::Left, *code)),
                // [MF] A quoted literal is alphanumeric, also with DBCS characters (HRLHLHDBCS01S015);
                // quoted NCHAR literals need NCHAR, which excludes DBCS (HRCDRHCDIR4J).
                _ => return error(
                    clause,
                    "an item of class DBCS needs a DBCS literal (G\"...\" or N\"...\") or SPACE as its VALUE (HRLHLHDBCS0X, \
                     HRLHLHDBCS01U777): a quoted literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015), and \
                     quoted NCHAR literals need the directive NCHAR, which excludes DBCS (HRCDRHCDIR4J)",
                ),
            },
            Kind::National | Kind::RightNational | Kind::NationalEdited(_) => {
                self.check_characters(&literal, clause)?;
                Some(Kind::National)
            }
            Kind::Number(n) => {
                // [GC] PIC X(n) or 9(m) COMP-5 without a sign and decimals: a VALUE of characters or of a figurative constant
                // puts the bytes of a PIC X as long as the storage, spaces behind (GCX-076).
                let is_native = self.dialect().unused_half == cobaltite_runtime::UnusedHalf::LeftOut
                    && n.scale == 0
                    && !n.signed
                    && matches!(n.repr, Repr::Native { .. });
                if is_native && !matches!(literal, Operand::Number(..) | Operand::Figurative(cobaltite_runtime::Figurative::Zero | cobaltite_runtime::Figurative::Space)) {
                    if let Operand::Text(t) = &literal {
                        if t.len() > bytes.len() {
                            return error(clause, "the VALUE is longer than the item");
                        }
                    }
                    if cobaltite_runtime::with_nearest_floats(self.rules.rounds_moved_floats, || move_to(&Kind::Text, &mut bytes, source_of(&literal))).is_err() {
                        return unsupported(clause);
                    }
                    return self.everywhere(id, bytes);
                }
                let number = match &literal {
                    Operand::Number(n, _) => *n,
                    Operand::Figurative(cobaltite_runtime::Figurative::Zero) => cobaltite_runtime::Decimal::ZERO,
                    _ => return error(clause, "a number needs a numeric VALUE"),
                };
                // [MF] COMP-5 and COMP-X: "the value that can be stored is limited to the largest
                // binary number for which the allocated storage has space" (HRLHLHCLANU943), and a
                // VALUE must be "within the range of values indicated by the PICTURE clause or the
                // USAGE clause" without "truncation of non-zero digits" (HRLHLHPDF40R). So the
                // bytes, not the 9s, are the limit: PIC 9(4) COMP-5 VALUE H"8AE9" is 35561.
                if let Repr::Wrapped { .. } = n.repr {
                    if number.is_negative() && !n.signed {
                        return error(clause, "the VALUE is negative, and the PICTURE has no sign (HRLHLHPDF40R)");
                    }
                    let dropped = u32::try_from(number.scale - n.scale).ok().filter(|&d| d > 0);
                    let loses = dropped.is_some_and(|d| 10i128.checked_pow(d).map_or(number.value != 0, |unit| number.value % unit != 0));
                    if loses {
                        return error(clause, "the VALUE has more decimal digits than the PICTURE, and they are not zeros (HRLHLHPDF40R)");
                    }
                    let value = number.rescaled(n.scale, false);
                    let bits = 8 * bytes.len() as u32;
                    let (low, high) = match n.signed {
                        true => (-(num_bigint::BigInt::from(1u8) << (bits - 1)), num_bigint::BigInt::from(1u8) << (bits - 1)),
                        false => (num_bigint::BigInt::ZERO, num_bigint::BigInt::from(1u8) << bits),
                    };
                    if value < low || value >= high {
                        let size = match bytes.len() {
                            1 => "1 byte".to_string(),
                            n => format!("{n} bytes"),
                        };
                        return error(clause, format!("the VALUE does not fit the {size} of the COMP-5 or COMP-X item (HRLHLHCLANU943)"));
                    }
                    // Not checked by the picture: it wraps only what does not fit the bytes.
                    n.put(&mut bytes, number, false, false);
                    return self.everywhere(id, bytes);
                }
                if (number.is_negative() && !n.signed) || !n.put(&mut bytes, number, false, true) {
                    return error(clause, "the VALUE does not fit the PICTURE");
                }
                None
            }
            _ => Some(Kind::Text),
        };
        if let Some(kind) = kind {
            match &literal {
                Operand::Number(..) if matches!(kind, Kind::Text | Kind::National) => {
                    return error(clause, "only a number can have a numeric VALUE");
                }
                Operand::National(_) | Operand::Figurative(Figurative::AllNational(_)) if kind != Kind::National => {
                    return error(clause, "only items with USAGE NATIONAL can have a national literal as their VALUE");
                }
                Operand::National(t) if t.len() > bytes.len() => return error(clause, "the VALUE is longer than the item"),
                Operand::Text(t) if kind == Kind::National => {
                    if cobaltite_runtime::national(t).is_ok_and(|t| t.len() > bytes.len()) {
                        return error(clause, "the VALUE is longer than the item");
                    }
                }
                Operand::Text(t) if t.len() > bytes.len() => return error(clause, "the VALUE is longer than the item"),
                _ => {}
            }
            self.moves_into_float(&kind, &literal, clause)?;
            if cobaltite_runtime::with_nearest_floats(self.rules.rounds_moved_floats, || move_to(&kind, &mut bytes, source_of(&literal))).is_err() {
                return unsupported(clause);
            }
        }
        self.everywhere(id, bytes)
    }

    /// [MF] A numeric-edited item cannot have a VALUE with a sign: "If a signed numeric literal is specified, the subject of the
    /// entry must be a signed numeric data item" (HRLHLHPDF40R).
    pub(crate) fn unsigned_value(&self, literal: &Operand, node: &Rc<Tree>) -> Result<()> {
        let is_negative = matches!(literal, Operand::Number(n, _) if n.is_negative());
        // Of a constant the sign is in its value.
        let written = match node.is_node_named("constant") {
            true => only(node).ok().and_then(|n| match self.resolved(&self.name(&n).ok()?.node) {
                Ok(Some(Target { program, definition: Definition::Constant(i) })) => self.around(program).map(|(_, l)| l.program.constants[i].value.clone()),
                _ => None,
            }),
            false => Some(text_of(node)),
        };
        match is_negative || written.is_some_and(|w| w.trim_start().starts_with(['+', '-'])) {
            true => error(node, sem::texts_as_numbers::SIGNED_EDITED_VALUE),
            false => Ok(()),
        }
    }

    /// The tables an item is in, from the outermost, with the size and number of
    /// occurrences.
    pub fn tables(&self, id: ItemId) -> Result<Vec<(ItemId, usize, u64)>> {
        let items = &self.program.items;
        let mut out = Vec::new();
        let mut at = Some(id);
        while let Some(i) = at {
            if items[i].occurs.is_some() {
                let l = self.layout(i, &items[i].node)?;
                out.push((i, l.size as usize, l.occurrences));
            }
            at = items[i].parent;
        }
        out.reverse();
        Ok(out)
    }

    /// [MF] Why a record with a bit data item, USAGE BIT (HRLHLHPDF40Q) or an item of a bit group (HRLHLHPDF40V), is refused
    /// whatever is done with it.
    fn bits_refused(&self) -> Option<&'static str> {
        // Without a rule for their place it is a level before 14, see `Rules::with_syntax`.
        match self.program.settings.rules.storage.bit {
            None => Some(", which no book before level 14 has (REUZE Developer 6.0d)"),
            _ if self.is_ebcdic() => Some(", and boolean data items cannot be used with CHARSET\"EBCDIC\" (GUID-653C3E8B)"),
            _ => None,
        }
    }

    /// Why the record `record` is refused if it is, or holds, an item with DYNAMIC LENGTH: its length varies at run
    /// time, from zero to its LIMIT, and a group which holds one is a dynamic-length group (Enterprise COBOL 6.4
    /// Language Reference, pp. 177, 195-196; the DYNAMIC LENGTH clause of Micro Focus from Visual COBOL 7.0,
    /// GUID-281996F7; the dynamic-length items of Hitachi COBOL2002, 言語 拡張仕様編 3021-3-605-60, chapter 22, DYNAMIC
    /// LENGTH clause 22.5.1, p. 435; ISO/IEC 1989:2014, 13.18.19). The semantics give such items no layout, and no back end has them.
    pub(crate) fn dynamic_length_refused(&self, record: ItemId) -> Option<String> {
        let items = &self.program.items;
        let mut todo = vec![record];
        let mut found = None;
        while let Some(i) = todo.pop() {
            if items[i].node.has_child("dynamicLengthClause") {
                found = Some(i);
                break;
            }
            todo.extend(items[i].children.iter().rev());
        }
        let found = found?;
        let name = |i: ItemId| items[i].name.clone().unwrap_or_else(|| "FILLER".into());
        let source = match self.program.settings.rules.dialect_for_texts().0 {
            "IBM" => "Enterprise COBOL 6.4 Language Reference, pp. 195-196",
            "MF" => "the DYNAMIC LENGTH clause of Visual COBOL 7.0 and later, GUID-281996F7",
            "HITACHI" => "COBOL2002 言語 拡張仕様編 3021-3-605-60, 22.5.1, p. 435",
            _ => "ISO/IEC 1989:2014, 13.18.19",
        };
        let what = format!(
            "{} has DYNAMIC LENGTH, so its length varies at run time from zero to its LIMIT, in storage which is \
             allocated as it grows ({source}), and Cobaltite does not execute such items yet",
            name(found)
        );
        Some(if found == record {
            format!("not supported: {what}")
        } else {
            let group = if source.starts_with("Enterprise") { ", a dynamic-length group (p. 177)" } else { "" };
            format!("not supported: {}{group}, as {what}", name(record))
        })
    }

    /// [MF] Why an item is refused which is an array of managed COBOL, or has one in it: OCCURS ANY, more than one length, or OCCURS
    /// more than once (format 3 of HRLHLHPDF40F). Such an array is an object, which has no place in a record.
    fn managed_array_refused(&self, record: ItemId) -> Option<String> {
        let items = &self.program.items;
        let mut todo = vec![record];
        while let Some(i) = todo.pop() {
            if items[i].node.child_named("occursClause").is_some_and(|o| ["any", "jagged", "dimensions"].iter().any(|form| o.has_child(form))) {
                let name = items[i].name.as_deref().unwrap_or("FILLER");
                return Some(format!("not supported: the OCCURS clause of {name} is that of an array of managed COBOL (HRLHLHPDF40F)"));
            }
            todo.extend(items[i].children.iter().rev());
        }
        None
    }

    pub fn layout(&self, id: ItemId, node: &Tree) -> Result<sem::Layout> {
        let item = &self.program.items[id];
        let name = item.name.as_deref().unwrap_or("FILLER");
        match item.layout {
            None if self.is_bits(id) => error(
                node,
                format!("not supported: {name}, a bit data item, or bit group, in a table whose occurrences do not start at a byte, or whose place is not known (HHPFCHPERF1K)"),
            ),
            None => self.unless_copy_left(id, || error(node, self.why_without_length(id, name))),
            Some(_) if item.picture.as_ref().is_some_and(|p| p.variable) => {
                error(node, format!("not supported: the picture of {name}, which is of variable length"))
            }
            Some(l) if l.moves && self.after_table().is_none() => error(node, format!("not supported: {name} is after an OCCURS DEPENDING ON")),
            Some(l) => Ok(l),
        }
    }

    /// The COPY in an entry of the record of an item which was left in the text, if that is why the item has no length or no
    /// place: it is told of the COPY, once, and not of each item and statement too.
    fn copy_left_in_record(&self, id: ItemId) -> Option<Rc<Tree>> {
        let p = &self.program;
        let entries: Vec<&Rc<Tree>> = (0..p.items.len()).filter(|&n| p.items[n].lacks_clauses && p.record_of(n) == p.record_of(id)).map(|n| &p.items[n].node).collect();
        let is_in_entry = |g: &Rc<Tree>| std::iter::successors(g.parent(), |n| n.parent()).any(|n| entries.iter().any(|e| Rc::ptr_eq(e, &n)));
        p.gaps.iter().find(|g| !entries.is_empty() && is_in_entry(g)).cloned()
    }

    /// The error of the COPY which was left in the record of the item, if there is one, else `other`.
    fn unless_copy_left<T>(&self, id: ItemId, other: impl FnOnce() -> Result<T>) -> Result<T> {
        match self.copy_left_in_record(id) {
            Some(copy) => Err(crate::syntax::missing(&copy)),
            None => other(),
        }
    }

    /// For an item whose record has no place in the storage of the program.
    fn without_storage<T>(&self, id: ItemId, name: &Tree) -> Result<T> {
        self.unless_copy_left(id, || {
            if self.program.items[id].node.has_child("anyLengthClause") {
                let text = self.any_length_clause_refusal(id, &upper(name), false).unwrap_or_else(|| {
                    format!("{} cannot have ANY LENGTH: it is not in the PROCEDURE DIVISION header of {} (HRLHLHPDF403)", upper(name), self.program.name)
                });
                // At the position of the item, so that the error of its description is told once.
                return Err(Error { position: position(&self.program.items[id].node), text });
            }
            let instead = self.use_in_its_place(self.program.record_of(id), name).unwrap_or_default();
            error(name, format!("not supported: {}, as it does not have storage of its own, nor is it a parameter{instead}", upper(name)))
        })
    }

    /// The message for an item without a length: what the semantics found, for it or for an item in it, as a USAGE whose size
    /// is not known.
    fn why_without_length(&self, id: ItemId, name: &str) -> String {
        let items = &self.program.items;
        let is_in_it = |n: ItemId| std::iter::successors(Some(n), |&n| items[n].parent).any(|n| n == id);
        let found = self.program.issues.iter().find(|x| {
            x.id == sem::ids::LAYOUT_LENGTH && x.text.starts_with("the length of ") && (0..items.len()).any(|n| Rc::ptr_eq(&items[n].node, &x.node) && is_in_it(n))
        });
        match found {
            Some(issue) => issue.text.clone(),
            None if items[id].node.has_child("anyLengthClause") => self.any_length_clause_refusal(id, name, false).unwrap_or_else(|| {
                format!("{name} cannot have ANY LENGTH: it is not in the PROCEDURE DIVISION header of {} (HRLHLHPDF403)", self.program.name)
            }),
            None => format!("the length of {name} is not known"),
        }
    }

    /// Whether the length of a group depends on a number of occurrences.
    pub(crate) fn varies(&self, id: ItemId) -> bool {
        self.program.items[id].children.iter().any(|&c| self.has_depending(c))
    }

    /// Whether an item, or one in it, has OCCURS DEPENDING ON.
    pub(crate) fn has_depending(&self, id: ItemId) -> bool {
        self.program.items[id].occurs.is_some_and(|o| o.variable) || self.varies(id)
    }

    /// The bytes of an address.
    pub fn address_size(&self) -> Option<usize> {
        self.unknown.address.map(|n| n as usize)
    }

    /// Where items are which follow a table with OCCURS DEPENDING ON.
    pub fn after_table(&self) -> Option<AfterTable> {
        self.unknown.after_table
    }

    /// How the place and the length of an item follow from the numbers of occurrences:
    /// the first of the two if it only has a table at its end, and with NOODOSLIDE of Micro Focus nothing in its record follows.
    pub fn slides(&self, id: ItemId, name: &Tree) -> Result<(Option<Cut>, Option<Slides>)> {
        let no = |why: &str| error(name, format!("not supported: {}, as {why}", upper(name)));
        let within = "an OCCURS DEPENDING ON is in another table";
        let items = &self.program.items;
        let layout = self.layout(id, name)?;
        if items[id].renames.is_some() {
            let record = self.program.record_of(id);
            let is_in_it = |i: ItemId| {
                let l = items[i].layout.filter(|_| items[i].occurs.is_some_and(|o| o.variable) && self.program.record_of(i) == record);
                l.is_some_and(|l| l.offset < layout.offset + layout.size && layout.offset < l.offset + l.total())
            };
            return match layout.moves || (0..items.len()).any(is_in_it) {
                true => no("there is an OCCURS DEPENDING ON before or in what it renames"),
                false => Ok((None, None)),
            };
        }
        let rule = self.after_table();
        let before = if layout.moves { self.left_out_before(id, name)? } else { Vec::new() };
        let size = self.left_out_in(id, id, name)?;
        let mut strides = Vec::new();
        for (table, ..) in self.tables(id)? {
            strides.push(if rule == Some(AfterTable::Stays) { Vec::new() } else { self.left_out_in(table, id, name)? });
        }
        let is_even = strides.iter().all(Vec::is_empty);
        let record = self.program.record_of(id);
        // [MF] "all group items containing the table", also one which ends with it: see below.
        let is_whole = rule == Some(AfterTable::Stays) && self.has_more_behind(id);
        if before.is_empty() && is_even && !is_whole {
            match &size[..] {
                [] => return Ok((None, None)),
                [one] if one.within.is_empty() && self.is_at_end(id) => return Ok((size.into_iter().next(), None)),
                _ => {}
            }
        }
        // cobc counts the bytes of both then, so that neither places nor lengths are right.
        let is_redefined = |i: usize| items[i].redefines.is_some() && items[i].parent.is_some() && self.program.record_of(i) == record;
        if rule == Some(AfterTable::MovesAsGnuCobol) && (0..items.len()).any(is_redefined) {
            return no("there are both REDEFINES and something after an OCCURS DEPENDING ON in the record");
        }
        let is_nested = |cuts: &[Cut]| cuts.iter().any(|c| !c.within.is_empty());
        match rule {
            None if !is_even || is_nested(&size) => return no(within),
            None => return no("there is something after an OCCURS DEPENDING ON"),
            // [MF] "When you use nested OCCURS DEPENDING clauses you must set the ODOSLIDE Compiler directive".
            Some(AfterTable::Stays) if size.iter().any(has_two_counts) || !size.is_empty() && self.is_in_variable_table(id)? => {
                return no("an OCCURS DEPENDING ON is in another one, which needs ODOSLIDE (GUID-C0AA0079-7BA3-4751-8DDB-5B2578DA5EB6)");
            }
            // [MF] "If the NOODOSLIDE Compiler directive is set, all group items containing the table are considered as always
            // having the maximum number of occurrences, irrespective of the value of data-name-1 and therefore the position of
            // the data items following the table is not changed" (HRLHLHPDF40F). Occurrences of a table around it follow too.
            // With OCCURS UNBOUNDED there is no such number.
            Some(AfterTable::Stays) if self.is_unbounded_up_to(id) => {
                return no("something follows a table with OCCURS UNBOUNDED, which has no maximum number of occurrences for NOODOSLIDE to place it by (HRLHLHPDF40F)");
            }
            Some(AfterTable::Stays) => return Ok((None, None)),
            // See the rule.
            Some(AfterTable::MovesAsGnuCobol) if !is_even || is_nested(&size) || is_nested(&before) => return no(within),
            Some(_) => {}
        }
        // Of any usage where the boundary is an even byte for all, and USAGE INDEX without the clause too: RM/COBOL.
        let is_even = self.program.settings.rules.storage.sync.boundaries == Some(cobaltite_rules::Boundaries::Even);
        let is_aligned = |i: &sem::DataItem| match is_even {
            true => i.synchronized || i.usage == Usage::Index,
            false => i.synchronized && !matches!(i.usage, Usage::Display | Usage::Packed | Usage::Decimal | Usage::Unpacked),
        };
        if (0..items.len()).any(|i| is_aligned(&items[i]) && !items[i].is_group() && self.program.record_of(i) == record) {
            return no("there are both SYNCHRONIZED and something after an OCCURS DEPENDING ON in the record");
        }
        Ok((None, Some(Slides { before, strides, size })))
    }

    /// Whether a table with OCCURS UNBOUNDED is in an item, or before it in its record.
    fn is_unbounded_up_to(&self, id: ItemId) -> bool {
        let items = &self.program.items;
        let Some(end) = items[id].layout.map(|l| l.offset + l.size) else { return false };
        let around: Vec<ItemId> = std::iter::successors(Some(id), |&i| items[i].parent).collect();
        (0..items.len()).any(|t| {
            items[t].occurs.is_some_and(|o| o.unbounded)
                && !around.contains(&t)
                && self.program.record_of(t) == self.program.record_of(id)
                && items[t].layout.is_some_and(|l| l.offset < end)
        })
    }

    /// Whether `place` is all of a group with a table with OCCURS UNBOUNDED in it. A part of it by reference modification is not.
    pub(crate) fn is_unbounded_group(&self, place: &Place) -> bool {
        place.part.is_none() && place.item.is_some_and(|i| self.owner(place).program.is_unbounded_group(i))
    }

    /// Whether something is behind an item in its record: another item, or an occurrence of a table which it is in.
    fn has_more_behind(&self, id: ItemId) -> bool {
        let items = &self.program.items;
        let is_placed = |&c: &ItemId| items[c].redefines.is_none() && items[c].renames.is_none();
        std::iter::successors(Some(id), |&i| items[i].parent).any(|at| {
            let around = items[at].parent.map_or(&[][..], |p| &items[p].children);
            items[at].occurs.is_some() || around.iter().skip_while(|&&c| c != at).skip(1).any(is_placed)
        })
    }

    /// Whether an item is an occurrence of a table with OCCURS DEPENDING ON, or in one.
    fn is_in_variable_table(&self, id: ItemId) -> Result<bool> {
        Ok(self.tables(id)?.iter().any(|(table, ..)| self.program.items[*table].occurs.is_some_and(|o| o.variable)))
    }

    /// Whether the one table with an OCCURS DEPENDING ON in a group is the last in it.
    fn is_at_end(&self, id: ItemId) -> bool {
        let items = &self.program.items;
        let mut at = id;
        loop {
            let Some(&last) = items[at].children.iter().rfind(|&&c| items[c].redefines.is_none()) else { return false };
            if items[last].occurs.is_some() {
                return items[last].occurs.is_some_and(|o| o.variable);
            }
            at = last;
        }
    }

    /// The items of a group one after the other.
    fn in_turn(&self, group: ItemId, name: &Tree) -> Result<Vec<ItemId>> {
        let items = &self.program.items;
        let is_variable = |i: ItemId| items[i].occurs.is_some_and(|o| o.variable) || self.varies(i);
        let (others, out): (Vec<ItemId>, _) = items[group].children.iter().partition(|&&c| items[c].redefines.is_some());
        match others.iter().any(|&c| is_variable(c) || items[c].redefines.is_some_and(is_variable)) {
            true => error(name, format!("not supported: {}, as there are both REDEFINES and OCCURS DEPENDING ON for an item of the record", upper(name))),
            false => Ok(out),
        }
    }

    /// What is left out of one occurrence of an item. `whole` is the item which is used.
    fn left_out_in(&self, id: ItemId, whole: ItemId, name: &Tree) -> Result<Vec<Cut>> {
        if !self.varies(id) {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for c in self.in_turn(id, name)? {
            out.extend(self.left_out_of(c, whole, name)?);
        }
        Ok(out)
    }

    /// What is left out of all occurrences.
    fn left_out_of(&self, id: ItemId, whole: ItemId, name: &Tree) -> Result<Vec<Cut>> {
        let within = self.left_out_in(id, whole, name)?;
        Ok(match self.program.items[id].occurs {
            Some(o) if o.variable => vec![Cut { within, ..self.cut_of(id, whole, name)? }],
            Some(_) if !within.is_empty() => {
                let l = self.layout(id, name)?;
                let count = Expression::Number(cobaltite_runtime::Decimal::new(l.occurrences as i128, 0));
                vec![Cut { count, max: l.occurrences, min: l.occurrences, least: 0, is_point: false, stride: l.size as usize, is_inside: false, within }]
            }
            _ => within,
        })
    }

    /// What is left out before an item, in its record and the first occurrences
    /// of the tables around it.
    fn left_out_before(&self, id: ItemId, name: &Tree) -> Result<Vec<Cut>> {
        let items = &self.program.items;
        let (mut out, mut at) = (Vec::new(), id);
        while let Some(parent) = items[at].parent {
            let place = std::iter::successors(Some(at), |&i| items[i].redefines).last();
            for c in self.in_turn(parent, name)?.into_iter().take_while(|&c| Some(c) != place) {
                out.extend(self.left_out_of(c, id, name)?);
            }
            at = parent;
        }
        Ok(out)
    }

    /// What is left out of `table`, which has an OCCURS DEPENDING ON, and is
    /// in the group `id`.
    pub fn cut_of(&self, table: ItemId, id: ItemId, name: &Tree) -> Result<Cut> {
        let items = &self.program.items;
        let count = self.depending_on(table, name)?;
        let mut around = count.item.filter(|_| std::ptr::eq(self.owner(&count), self));
        while let Some(i) = around.filter(|&i| i != id) {
            around = items[i].parent;
        }
        let layout = self.layout(table, name)?;
        let min = items[table].occurs.and_then(|o| o.min).unwrap_or(0).min(layout.occurrences);
        self.needs("run.occurs-count", name)?;
        Ok(Cut {
            count: Expression::Item(count),
            max: layout.occurrences,
            min,
            least: self.rules.occurs_count.least(min),
            is_point: self.rules.occurs_count.below_is_point(),
            stride: layout.size as usize,
            is_inside: around.is_some(),
            within: Vec::new(),
        })
    }

    /// What the number of occurrences of a table depends on.
    pub fn depending_on(&self, table: ItemId, name: &Tree) -> Result<Place> {
        let no = |why: &str| error(name, format!("not supported: {}, as {why}", upper(name)));
        let on = self.program.items[table].node.descendant(&["occursClause", "dependingOn", "qualifiedDataName"]);
        let Some(on) = on else { return no("the number of occurrences is not known") };
        let Some(count) = self.count_of(table, &on)? else {
            return no("it is not clear which copy of what is in a TYPEDEF has the number of occurrences");
        };
        if !matches!(&*count.kind, Kind::Number(n) if n.scale == 0) {
            return error(&on, format!("{} is not an integer", count.name));
        }
        Ok(count)
    }

    /// Refuses an item with a number of occurrences which is in a table whose occurrences differ in length, as its place would depend on such a
    /// number too: it "cannot be variably located", and no name in the clause can be subscripted (Enterprise COBOL 6.4 Language Reference, PDF p. 233); it
    /// "must have a fixed location" (HRLHLHPDF40F). For the dialects which `is_table_element` and this page do not settle, with a subscript only where that
    /// number is the item itself again, by whatever way: such a place has no end.
    fn fixed_enough(&self, id: ItemId, on: &Tree, has_subscripts: bool) -> Result<()> {
        let is_even = self.after_table() == Some(AfterTable::Stays) || !self.tables(id)?.iter().any(|t| self.varies(t.0));
        if is_even || has_subscripts && self.dialect().elements_as_numbers != ElementsAsNumbers::FixedPlace && !self.is_placed_by_itself((self.id, id), &mut Vec::new()) {
            return Ok(());
        }
        error(on, format!("{} cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON", upper(on)))
    }

    /// Whether an item is one which DEPENDING ON cannot name as it is in a table, wherever that is. IBM: a table element has to be subscripted, and names in the
    /// clause "cannot be subscripted or indexed" (Enterprise COBOL 6.4 Language Reference, PDF pp. 101, 233). RM: "must not be table element" (RM/COBOL 12
    /// Language Reference, message 0438, PDF p. 527). cobc 3.2 has a syntax error for a subscript there, with each `-std`.
    fn is_table_element(&self, id: ItemId, has_subscripts: bool) -> Result<bool> {
        let is_refused = match self.dialect().elements_as_numbers {
            ElementsAsNumbers::Refused => true,
            ElementsAsNumbers::WithoutSubscripts => has_subscripts,
            ElementsAsNumbers::FixedPlace | ElementsAsNumbers::NotTold => false,
        };
        Ok(is_refused && !self.tables(id)?.is_empty())
    }

    /// Whether the place of an item in a table depends on that of one in `above`, or on its own, by the numbers of occurrences in the table.
    fn is_placed_by_itself(&self, item: (ProgramId, ItemId), above: &mut Vec<(ProgramId, ItemId)>) -> bool {
        if above.contains(&item) {
            return true;
        }
        let Some((_, owner)) = self.around(item.0) else { return false };
        let items = &owner.program.items;
        // The outermost table has all which is in the others.
        let Some(table) = std::iter::successors(Some(item.1), |&i| items[i].parent).filter(|&i| items[i].occurs.is_some()).last() else { return false };
        above.push(item);
        let mut below = items[table].children.clone();
        let mut found = false;
        while let Some(i) = below.pop().filter(|_| !found) {
            below.extend(&items[i].children);
            let number = if items[i].occurs.is_some_and(|o| o.variable) { owner.object_of(i) } else { None };
            found = number.is_some_and(|(_, n)| owner.is_placed_by_itself(n, above));
        }
        above.pop();
        found
    }

    /// The item with the number of occurrences. In a TYPEDEF the clause names
    /// the one which is written there, which only stands for a copy if there
    /// is no other one.
    fn count_of(&self, table: ItemId, on: &Rc<Tree>) -> Result<Option<Place>> {
        let items = &self.program.items;
        let written = items[table].copy_of.map_or(self.id, |c| c.0);
        let Some((_, there)) = self.around(written) else { return Ok(None) };
        let name = there.name(on)?;
        let target = there.resolved(&name.node)?;
        let Some(Target { program, definition: Definition::Item(id) }) = target else {
            return self.place(on, Length::Sent).map(Some);
        };
        let (_, owner) = self.around(program).expect("it is this one or around it");
        if owner.program.items[id].layout.is_some_and(|l| l.moves) {
            return error(on, format!("{} cannot have a number of occurrences, as it is after an OCCURS DEPENDING ON itself", upper(on)));
        }
        let has_subscripts = !name.subscripts.is_empty();
        owner.fixed_enough(id, on, has_subscripts)?;
        if owner.is_table_element(id, has_subscripts)? {
            return error(on, format!("{} cannot have a number of occurrences, as it is an element of a table", upper(on)));
        }
        // A group with such a table, whose length would depend on itself if this is the table.
        if owner.varies(id) {
            return error(on, format!("{} is not an integer", upper(on)));
        }
        let is_copied = items[table].copy_of.is_some() || owner.program.is_in_type(id);
        if !is_copied {
            return self.place(on, Length::Sent).map(Some);
        }
        if !name.subscripts.is_empty() || name.modifier.is_some() {
            return unsupported(on);
        }
        if program != self.id && !owner.program.is_in_type(id) {
            let is_clear = owner.copies(owner.origin(id)).count() == 1;
            return if is_clear { self.place_in(target, &name.node, Vec::new(), Length::Sent).map(Some) } else { Ok(None) };
        }
        // What is in a type is as if written in each item of it (HRLHLHPDF40Q), and the type
        // itself is not a data item: the name stands for the one copy here, or is ambiguous.
        let mut all = self.copies(owner.origin(id));
        match (all.next(), all.next()) {
            (Some(one), None) => self.fixed_enough(one, on, false).and_then(|()| self.place_of(Some(Definition::Item(one)), &name.node, Vec::new(), Length::Sent)).map(Some),
            (Some(_), Some(_)) => error(on, format!("{} is ambiguous: it is in a TYPEDEF which is used more than once", upper(on))),
            (None, _) => Ok(None),
        }
    }

    /// Where an item is written: somewhere else if it is in a TYPE.
    pub fn origin(&self, id: ItemId) -> (ProgramId, ItemId) {
        self.program.items[id].copy_of.unwrap_or((self.id, id))
    }

    /// The items which are written there, and are not only part of a TYPEDEF.
    pub fn copies(&self, origin: (ProgramId, ItemId)) -> impl Iterator<Item = ItemId> + '_ {
        (0..self.program.items.len()).filter(move |&i| self.origin(i) == origin && !self.program.is_in_type(i))
    }

    fn kind(&self, id: ItemId) -> Result<Rc<Kind>> {
        self.kind_of(id).map(Rc::new)
    }

    pub fn kind_of(&self, id: ItemId) -> Result<Kind> {
        let kind = self.kind_with_any_characters(id)?;
        self.keeps_order_of_machine(&kind);
        let what = match &kind {
            _ if !self.is_ebcdic() => None,
            Kind::National | Kind::RightNational | Kind::NationalEdited(_) | Kind::Number(Number { repr: Repr::National(_), .. }) => Some("national items"),
            Kind::Dbcs(..) => Some("DBCS items"),
            _ => None,
        };
        match what {
            Some(what) => error(&self.program.items[id].node, crate::ebcdic::not_yet(what)),
            None => Ok(kind),
        }
    }

    /// [RM] An index data item whose bytes `id` has, as a group which holds it or an item which redefines
    /// it or what holds it: RM/COBOL tells only that it "treats index data items as if they contained
    /// occurrence numbers" (LRM p. 407), in four bytes (UG p. 168), and a group is moved without
    /// conversion (LRM p. 145), so what these bytes are is not known.
    fn index_bytes_shown(&self, id: ItemId) -> Option<ItemId> {
        if !self.dialect().index_bytes_untold {
            return None;
        }
        let items = &self.program.items;
        let within = |top: ItemId| {
            let mut stack = vec![top];
            while let Some(i) = stack.pop() {
                if items[i].usage == Usage::Index {
                    return Some(i);
                }
                stack.extend(items[i].children.iter().copied().filter(|&c| items[c].renames.is_none()));
            }
            None
        };
        if items[id].is_group() {
            if let Some(i) = within(id) {
                return Some(i);
            }
        }
        // What this or one around it redefines.
        let mut around = Some(id);
        while let Some(a) = around {
            if let Some(i) = items[a].redefines.and_then(within) {
                return Some(i);
            }
            around = items[a].parent;
        }
        None
    }

    pub(crate) fn kind_with_any_characters(&self, id: ItemId) -> Result<Kind> {
        let item = &self.program.items[id];
        let name = item.name.as_deref().unwrap_or("FILLER");
        let no = |what: String| error(&item.node, format!("not supported: {name} {what}"));
        if let Some((first, last)) = item.renames {
            return match self.bits_renamed((first, last)).filter(|_| first != last) {
                Some(why) => no(format!("here, as it {why}")),
                None if first == last => self.kind_of(first),
                None => Ok(Kind::Text),
            };
        }
        if self.is_bits(id) {
            return error(&item.node, self.bits_not_here(id));
        }
        if let Some(index) = self.index_bytes_shown(id) {
            let index = self.program.items[index].name.as_deref().unwrap_or("FILLER");
            return no(format!(
                "here, as its bytes are those of the index data item {index}, which RM/COBOL moves without conversion (Language \
                 Reference Manual, second edition, p. 145) but whose bytes it does not tell"
            ));
        }
        if item.is_group() && item.national_group {
            self.needs_national(&format!("{name}, and other national groups"), &item.node)?;
            // All that is in it has national characters.
            for &c in item.children.iter().filter(|&&c| self.program.items[c].renames.is_none()) {
                if self.program.items[c].usage != Usage::National {
                    return error(&self.program.items[c].node, format!("{name} has GROUP-USAGE NATIONAL, so this has to be national"));
                }
                self.kind_of(c)?;
            }
            return Ok(Kind::National);
        }
        if item.is_group() {
            return Ok(Kind::Text);
        }
        if matches!(item.usage, Usage::National | Usage::Display1) || crate::national::is_nchar_usage(&item.usage) {
            return self.national_kind(item);
        }
        if item.usage == Usage::Index {
            return Ok(Kind::Number(self.index()));
        }
        if let Some(pseudo) = item.usage.sql_pseudo() {
            return Ok(match pseudo {
                // SQL-CONTEXT is as long as the S9(9) COMP items which the manual passes for
                // one to a subprogram (G 12-5, 12-6), and a handle is what they hold.
                SqlPseudo::Context => Kind::Number(Number {
                    repr: if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary },
                    digits: 9,
                    scale: 0,
                    signed: true,
                    signs: Signs::Ascii,
                }),
                // The others are handles to the memory which ALLOCATE gives (G E-7, E-37): no
                // value which COBOL moves, as pointer items of the length of an address.
                _ => Kind::Pointer(Pointer { is_little: self.rules.has_little_pointers(), of_program: false }),
            });
        }
        if let Some(pointer) = self.pointer_usage(&item.usage) {
            return Ok(Kind::Pointer(pointer));
        }
        if item.usage == Usage::ObjectReference {
            self.objects_allowed(&item.node)?;
            return Ok(Kind::Object);
        }
        if let Some((digits, signed)) = item.layout.and_then(|l| item.usage.as_native(l.size)) {
            self.needs("run.binary-byte-order", &item.node)?;
            return Ok(Kind::Number(Number { repr: Repr::Native { is_little: self.rules.is_little_endian }, digits, scale: 0, signed, signs: Signs::Ascii }));
        }
        if matches!(item.usage, Usage::Float | Usage::Double) {
            self.needs("run.floating-point", &item.node)?;
        }
        match item.usage {
            Usage::Float if self.rules.has_binary_floats => return Ok(Kind::Floating(Floating::Short)),
            Usage::Double if self.rules.has_binary_floats => return Ok(Kind::Floating(Floating::Long)),
            Usage::Float => return Ok(Kind::Floating(Floating::HexadecimalShort)),
            Usage::Double => return Ok(Kind::Floating(Floating::HexadecimalLong)),
            _ => {}
        }
        let usage = || match &item.usage {
            Usage::Other(text) => text.clone(),
            _ => self.program.usage_text(id),
        };
        let Some(picture) = &item.picture else { return no(format!("has USAGE {}", usage())) };
        if matches!(item.usage, Usage::NativeBinary | Usage::CompX) {
            self.needs("run.comp-5", &item.node)?;
        }
        if item.usage == Usage::Binary {
            self.needs("run.binary-byte-order", &item.node)?;
        }
        // [MF] No page tells whether the point byte of an external floating-point picture with an actual decimal
        // point is a comma with DECIMAL-POINT IS COMMA (docs/evidence/README.md#mf-external-floating-point).
        if self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus
            && crate::external_float::comma_point(picture, self.program.pictures.decimal_point_is_comma)
        {
            return error(&item.node, crate::external_float::comma_point_refusal(name));
        }
        // `BINARY (n)` of Micro Focus, of n bytes (HRLHLHPDF40Q): a binary item as any other where
        // the bytes hold every value of the picture. No page tells what happens to a number which
        // does not fit into them, which fewer bytes than the picture needs allow.
        // With IBMCOMP the bytes are those of the next word.
        if let Some(bytes) = item.usage_bytes.and_then(|n| sem::given_binary_size(n, &self.program.settings.rules)) {
            let largest = 10u128.checked_pow(picture.digits).map(|p| p - 1);
            let bits = 8 * bytes as u32 - u32::from(picture.signed);
            let room = 1u128.checked_shl(bits);
            // Without room the bytes are 16, which hold any number of 38 digits.
            let fits = match (largest, room) {
                (Some(l), Some(r)) => l < r,
                (Some(_), None) => true,
                (None, _) => false,
            };
            // The point UDT046, which no level accepts, as no value is recorded for it.
            if picture.category == Category::Numeric && !fits {
                let place = format!(
                    "has USAGE {}, with fewer bytes than its picture needs, and the manual does not tell what happens to numbers which do not fit (HRLHLHPDF40Q)",
                    usage()
                );
                return match self.decide("UDT046", &place) {
                    Err(text) => no(text),
                    Ok(value) => unreachable!("UDT046 has no value, so the registry accepts none: {value}"),
                };
            }
        }
        let repr = match item.usage {
            Usage::Display => Repr::Zoned(sign_place(item.sign)),
            Usage::Packed => Repr::Packed,
            // The table of the signs of COMP-2 in the Reference Manual of ACUCOBOL-GT 8.1.3
            // (5-70) leaves out -Dcv, so it is not known which SIGN"VAX" gives them.
            Usage::Decimal if self.signs(Repr::Decimal).decimal(false).is_none() => {
                let place = "has USAGE COMP-2 with COMP2\"DECIMAL\" and SIGN\"VAX\", whose signs no manual tells";
                return no(crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UAR003", &self.program.settings.rules.unspecified), place));
            }
            Usage::Decimal => Repr::Decimal,
            // COMP"UNPACKED" of Micro Focus: the bytes of COMP of RM/COBOL 12, whose sign bytes are 0Dh and 0Ch, which SIGN
            // does not change (zms1742952256573, ldo1742952238637; RM/COBOL User's Guide 12, pp. 461-462); other bytes
            // are refused where they are read (`Signs::Unpacked`, UDI016).
            Usage::Unpacked => {
                return Ok(match self.kind_by_picture(picture, Repr::Decimal, item.blank_when_zero, item.justified).or_else(no)? {
                    Kind::Number(n) => Kind::Number(Number { signs: Signs::Unpacked, ..n }),
                    other => other,
                });
            }
            Usage::Binary | Usage::NativeBinary | Usage::CompX => match binary_repr(&item.usage, self.rules.cuts_binaries, self.rules.wraps_binaries, self.rules.is_little_endian) {
                Some(repr) => repr,
                None => return no(format!("has USAGE {}", usage())),
            },
            // [MF] COMP-6 as well, where a signed one is `Usage::Packed` with COMP-6"2" (HRCDRHCDIR21).
            // Packed without a sign, as the rules say of COMP-6 of RM/COBOL (p. 144 of its Language
            // Reference Manual), whose picture has no S.
            Usage::Other(ref u) if matches!(self.program.settings.rules.storage.usage(u), Some(cobaltite_rules::UsageSize::TwoDigitsPerByte | cobaltite_rules::UsageSize::PackedBySign)) => {
                if picture.signed {
                    return no(format!("has USAGE {u}, which has no sign, and S in its picture"));
                }
                Repr::UnsignedPacked
            }
            // [MF] COMP-6"1": COMP, in the bytes which the layout has.
            Usage::Other(ref u) if self.program.settings.rules.storage.usage(u) == Some(&cobaltite_rules::UsageSize::AsComp) => {
                if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary }
            }
            _ => return no(format!("has USAGE {}", usage())),
        };
        // PIC X(2) COMP-X is a number with 2 bytes, which holds all they hold; DISPLAY shows 4 digits (Number::digits_shown).
        // For GnuCOBOL (run.comp-5 = "by-bytes") PIC X(n) COMP-5 has the m digits of the table 2, 4, 7, 9, 12, 14, 16, 18.
        if picture.category == Category::Alphanumeric && self.program.is_number(id) {
            return match picture.positions {
                n @ 1..=16 => {
                    let digits = if self.rules.wraps_binaries { Number::digits_held(n as usize) } else { Number::digits_of_alphanumeric(n as usize).unwrap_or(Number::digits_held(n as usize)) };
                    Ok(Kind::Number(Number { repr, digits, scale: 0, signed: false, signs: Signs::Ascii }))
                }
                n => no(format!("is a binary number of {n} bytes")),
            };
        }
        self.kind_by_picture(picture, repr, item.blank_when_zero, item.justified).or_else(no)
    }

    /// Whether its data and literals are EBCDIC (`CHARSET"EBCDIC"`).
    pub(crate) fn is_ebcdic(&self) -> bool {
        self.program.settings.rules.storage.ebcdic == Some(true)
    }

    /// How a zoned, packed or decimal item has its sign: see `storage.embedded-sign` in
    /// cobaltite-rules. With EBCDIC data they are those of EBCDIC, which `CHARSET"EBCDIC"` sets at
    /// the end. Those of `SIGN` count for COMP-2 with COMP2"DECIMAL" too: they are the options
    /// `-Dca` to `-Dcv` of ACUCOBOL-GT (GUID-B64330E4 and HRCDRHCDIR61, Visual COBOL 8.0, have the
    /// same words for them), which set its signs (5-70 of its Reference Manual of 8.1.3).
    pub(crate) fn signs(&self, repr: Repr) -> Signs {
        use cobaltite_rules::EmbeddedSign as E;
        if !matches!(repr, Repr::Zoned(_) | Repr::Packed | Repr::Decimal) {
            return Signs::Ascii;
        }
        if self.is_ebcdic() {
            return Signs::Ebcdic;
        }
        match self.program.settings.rules.storage.embedded_sign {
            None | Some(E::Ascii) => Signs::Ascii,
            Some(E::Ebcdic) => Signs::Ebcdic,
            Some(E::Acu) => Signs::Acu,
            Some(E::Mbp) => Signs::Mbp,
            Some(E::Realia) => Signs::Realia,
            Some(E::Ncr) => Signs::Ncr,
            Some(E::Vax) => Signs::Vax,
        }
    }

    /// What an item with a picture holds, or why that is not supported.
    pub fn kind_by_picture(
        &self,
        picture: &sem::Picture,
        repr: Repr,
        blank_when_zero: bool,
        justified: bool,
    ) -> std::result::Result<Kind, String> {
        // NOBWZSTAR of Micro Focus rejects BLANK WHEN ZERO with `*` (HRCDRHCDIR1L): see `check.data.bwz-star`.
        let numeric = || crate::currency::numeric_editing(self.program, picture, blank_when_zero).map(Kind::Edited);
        Ok(match picture.category {
            Category::Numeric if picture.digits > self.rules.max_digits => {
                return Err(format!("has more than {} digits", self.rules.max_digits));
            }
            // The clause makes it numeric-edited.
            Category::Numeric if blank_when_zero => numeric()?,
            Category::Numeric => {
                Kind::Number(Number { repr, digits: picture.digits, scale: picture.scale, signed: picture.signed, signs: self.signs(repr) })
            }
            Category::NumericEdited => numeric()?,
            Category::Alphabetic | Category::Alphanumeric if justified => Kind::RightText,
            Category::Alphabetic | Category::Alphanumeric => Kind::Text,
            Category::AlphanumericEdited => Kind::Edited(Editing::text(&picture.text)?),
            // [MF] An external floating-point item (HRLHLHPDF40G): the form was checked with the picture; the other
            // dialects keep their refusal, and Micro Focus surroundings are needed for the item to exist.
            Category::ExternalFloat if self.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus => {
                let sign = if picture.text.starts_with('-') { SignChar::Minus } else { SignChar::Plus };
                let after_e = picture.text.split_once('E').map_or("", |(_, after)| after);
                let exponent_sign = if after_e.starts_with('-') { SignChar::Minus } else { SignChar::Plus };
                let before = picture.digits as i32 - picture.scale;
                let (Some(digits), Some(before)) = (u8::try_from(picture.digits).ok(), u8::try_from(before).ok()) else {
                    return Err(format!("has the picture {}", picture.text));
                };
                let point = if picture.text.contains('.') || picture.text.contains(',') { PointChar::Actual } else { PointChar::Assumed };
                if point == PointChar::Actual && self.program.pictures.decimal_point_is_comma {
                    return Err("is an external floating-point item with an actual decimal point, and the program has DECIMAL-POINT IS COMMA: no page tells whether its point byte is a comma (HRLHLHPDF40G)".to_string());
                }
                Kind::ExternalFloat(ExternalFloat::new(digits, before, point, sign, exponent_sign))
            }
            _ => return Err(format!("has the picture {}", picture.text)),
        })
    }

    // -- names ---------------------------------------------------------------

    pub fn outcome(&self, name: &Tree) -> Option<&'a Outcome> {
        self.outcomes.get(&std::ptr::from_ref(name)).copied()
    }

    /// What a name stands for, if it is in this program and not built in.
    pub fn definition(&self, name: &Tree) -> Result<Option<Definition>> {
        match self.outcome(name) {
            Some(Outcome::Resolved(t)) if t.program == self.id => Ok(Some(t.definition)),
            Some(Outcome::Resolved(_)) => elsewhere(name),
            Some(Outcome::BuiltIn) => Ok(None),
            Some(Outcome::Ambiguous(_)) => error(name, format!("{} is ambiguous", upper(name))),
            _ => {
                let word = upper(name);
                match cobaltite_semantics::class_body::why_not_used(&self.program.node, &word) {
                    Some(why) => error(name, why),
                    None => {
                        // [MF] A name which is a word newly reserved in 9.0, or the TO of `MOVE FREE TO X`, says so
                        // (ppu1743704978514; design/mf-9-names.md, texts 2 and 3).
                        let why = match self.outcome(name) {
                            Some(Outcome::Undefined) => cobaltite_semantics::why_reserved_word(self.model, self.program, name, &word),
                            _ => None,
                        };
                        match why {
                            Some(why) => error(name, format!("{word} is not defined: {why}")),
                            None => error(name, format!("{word} is not defined")),
                        }
                    }
                }
            }
        }
    }

    /// An item or an index of this program, with subscripts, and the length for what it is used for.
    pub fn place_of(&self, definition: Option<Definition>, name: &Tree, subscripts: Vec<Expression>, length: Length) -> Result<Place> {
        self.by_length(self.place_by_count(definition, name, subscripts)?, length, name)
    }

    /// The same without a length: [`Self::length_of`] takes it.
    pub(crate) fn place_by_count(&self, definition: Option<Definition>, name: &Tree, subscripts: Vec<Expression>) -> Result<ByCount> {
        self.storage_of(definition, name, subscripts).map(ByCount::new)
    }

    fn storage_of(&self, definition: Option<Definition>, name: &Tree, subscripts: Vec<Expression>) -> Result<Place> {
        let text = upper(name);
        let alone = |place: Place| {
            if subscripts.is_empty() { Ok(place) } else { error(name, format!("{text} cannot have subscripts")) }
        };
        let id = match definition {
            Some(Definition::Item(i)) => i,
            Some(Definition::Index(i)) => {
                let kind = Rc::new(Kind::Number(self.index()));
                let (area, address) = self.indexes[i];
                return alone(Place { kind, area, ..hidden(&text, address, self.index().digits) });
            }
            // PROGRAM-STATUS of NetCOBOL is another name of it (Language Reference V11.1, 2.3.12, p. 67).
            None if matches!(text.as_str(), "RETURN-CODE" | "PROGRAM-STATUS") => {
                // [MF] With RTNCODE-TYPE"COMP5" as an item of COMP-5: a program which gets it, and a group to which it is moved, have its bytes.
                self.keeps_order_of_machine(&self.return_code.kind);
                return alone(self.return_code.clone());
            }
            None if matches!(text.as_str(), "LIN" | "COL") && self.lin_col.is_some() => {
                let (lin, col) = self.lin_col.clone().expect("it is there");
                return alone(if text == "LIN" { lin } else { col });
            }
            None if text == "SORT-RETURN" && self.sort_return.is_some() => {
                return alone(self.sort_return.clone().expect("it is used"));
            }
            None if self.sqlca.iter().any(|p| p.name == text) => {
                let mut place = self.sqlca.iter().find(|p| p.name == text).cloned().expect("it is there");
                if place.subscripts.len() != subscripts.len() {
                    let text = format!("{text} needs {} subscripts, not {}", place.subscripts.len(), subscripts.len());
                    return error(name, text);
                }
                place.subscripts.iter_mut().zip(subscripts).for_each(|(s, value)| s.value = value);
                return Ok(place);
            }
            None if self.eib(&text).is_some() => return alone(self.eib(&text).expect("it is there")),
            None if self.dib_field(&text).is_some() => return alone(self.dib_field(&text).expect("it is there")),
            None if text == "JNIENVPTR" => {
                return error(name, "not supported: JNIENVPTR, which points to the services of JNI, as Java is not executed");
            }
            None if text == "DFHCOMMAREA" => return error(name, "not supported: DFHCOMMAREA, which the program does not declare"),
            // National items are refused for Micro Focus, but XML PARSE has these.
            None if text.starts_with("XML-N") && self.markup_of_micro_focus() && self.markup_register(&text).is_some() => {
                return error(name, format!("not supported: {text}, as national items are refused for Micro Focus"));
            }
            None if self.markup_register(&text).is_some() => return alone(self.markup_register(&text).expect("it is there")),
            None if self.debug_item(&text).is_some() => return alone(self.debug_item(&text).expect("it is there")),
            Some(Definition::Other(i)) => match self.sum_counter(i, name)? {
                Some(counter) => return alone(counter),
                None if self.program.others[i].kind == "record key" => {
                    return error(name, format!("{text} is the name of a split key, which only the KEY phrase of a READ and START can have (HRLHLHPDF209)"));
                }
                None => return error(name, format!("not supported: {text} here")),
            },
            _ => return error(name, format!("not supported: {text} here")),
        };
        let Some(&(area, record)) = self.records.get(&self.program.record_of(id)).filter(|_| !self.is_only_asked_for(self.program.record_of(id), name)) else {
            return self.without_storage(id, name);
        };
        // [MF] A parameter `ANY LENGTH`: its length is the hidden count of the call which it is in.
        if let Some(template) = self.any_length_places.get(&id) {
            if !subscripts.is_empty() {
                return error(name, format!("{text} needs 0 subscripts, not {}", subscripts.len()));
            }
            self.any_length_gate(&text, name)?;
            return Ok(Place { name: text, ..template.clone() });
        }
        let ends = self.slides(id, name)?;
        self.placed(id, name, subscripts, (area, record), ends)
    }

    /// The item `id` for a statement which uses the items of a group one by one, as those for JSON and XML do. With
    /// NOODOSLIDE a group with something after an OCCURS DEPENDING ON is all of its room then: such a table always has
    /// "the maximum number of occurrences" and "the position of the data items following the table is not changed"
    /// (HRLHLHPDF40F of Enterprise Developer 2.1). Other statements have the same length of the group from `slides`. A table
    /// in another one needs ODOSLIDE (GUID-C0AA0079 of Visual COBOL 11.0).
    pub(crate) fn place_by_items(&self, id: ItemId, name: &Tree, subscripts: Vec<Expression>) -> Result<Place> {
        let stays = self.after_table() == Some(AfterTable::Stays) && self.program.items[id].renames.is_none();
        let Some(&at) = self.records.get(&self.program.record_of(id)).filter(|_| stays && !self.is_only_asked_for(self.program.record_of(id), name)) else {
            return self.place_of(Some(Definition::Item(id)), name, subscripts, Length::Sent);
        };
        let left_out = self.left_out_in(id, id, name)?;
        let is_last = matches!(&left_out[..], [one] if one.within.is_empty()) && self.is_at_end(id);
        if left_out.is_empty() || is_last {
            return self.place_of(Some(Definition::Item(id)), name, subscripts, Length::Sent);
        }
        if left_out.iter().any(|c| !c.within.is_empty()) || self.tables(id)?.iter().any(|t| self.varies(t.0)) {
            return error(name, format!("not supported: {}, as an OCCURS DEPENDING ON is in another table, which needs ODOSLIDE", upper(name)));
        }
        self.placed(id, name, subscripts, at, (None, None))
    }

    /// Whether an item is behind a table with an OCCURS DEPENDING ON in its record, wherever the items there are.
    pub(crate) fn follows_variable_table(&self, id: ItemId) -> bool {
        let items = &self.program.items;
        let Some(at) = items[id].layout.map(|l| l.offset) else { return false };
        let record = self.program.record_of(id);
        let is_before = |i: ItemId| items[i].layout.is_some_and(|l| l.offset + l.total() <= at);
        (0..items.len()).any(|i| items[i].occurs.is_some_and(|o| o.variable) && self.program.record_of(i) == record && is_before(i))
    }

    /// The item `id` of the record at `at`, whose place and length vary as `ends` tells.
    fn placed(&self, id: ItemId, name: &Tree, subscripts: Vec<Expression>, at: (Area, usize), ends: (Option<Cut>, Option<Slides>)) -> Result<Place> {
        let (text, (area, record), (cut, slides)) = (upper(name), at, ends);
        let tables = self.tables(id)?;
        if tables.len() != subscripts.len() {
            let text = format!("{text} needs {} subscripts, not {}", tables.len(), subscripts.len());
            return error(name, text);
        }
        let layout = self.layout(id, name)?;
        let kind = match self.is_bits(id) {
            true if self.bits_shown.get() == Some(id) => Rc::new(Kind::Bits(self.bits_of(id, name)?)),
            true => return error(name, self.bits_not_here(id)),
            false => self.kind(id)?,
        };
        let is_checked = slides.is_some() || self.is_bits(id);
        let subscripts = self.numbered(tables, subscripts, (area, record), is_checked, name)?;
        self.check_record_word(id, name, &subscripts, record)?;
        Ok(Place {
            name: text,
            area,
            address: record + layout.offset as usize,
            size: layout.size as usize,
            kind,
            subscripts,
            cut: cut.map(Box::new),
            slides: slides.map(Box::new),
            part: None,
            item: Some(id),
        })
    }

    /// The items of USAGE INDEX, BINARY-LONG and the like, each with its name, its usage and the bytes which all its occurrences have.
    pub(crate) fn native_items(&self) -> Vec<(ItemId, String, String, (Area, std::ops::Range<usize>))> {
        let of = |i: ItemId| {
            let item = &self.program.items[i];
            let layout = item.layout.filter(|_| !item.is_group())?;
            let usage = match &item.usage {
                Usage::Index => "INDEX".to_string(),
                Usage::Other(text) if item.usage.as_native(layout.size).is_some() => text.clone(),
                _ => return None,
            };
            let &(area, record) = (self.records.get(&self.program.record_of(i)))?;
            let others: usize = self.tables(i).ok()?.iter().map(|(_, stride, occurrences)| stride * (*occurrences as usize - 1)).sum();
            let start = record + layout.offset as usize;
            Some((i, item.name.clone().unwrap_or_else(|| "FILLER".into()), usage, (area, start..start + layout.size as usize + others)))
        };
        (0..self.program.items.len()).filter_map(of).collect()
    }

    /// The subscripts of a place in these tables, whose record is at `record`. `is_checked`: each has to be from 1 to the number of
    /// occurrences, whatever BOUND says.
    ///
    /// [MF] With BOUND "only the composite subscript is checked. If any of the individual subscripts or indices is beyond its limit,
    /// but the reference remains within the table, no error is produced" (HRCDRHCDIR1H). NOBOUND checks nothing, and with BOUNDOPT "any
    /// digits in a subscript above the size of the table" are ignored, of USAGE DISPLAY as the pages of 2.1 to 4.0 say (HRCDRHCDIR1I).
    /// With RDW a table at the start of a record also reaches the length before the record area (HRCDRHCDIR95).
    fn numbered(&self, tables: Vec<(ItemId, usize, u64)>, values: Vec<Expression>, record: (Area, usize), is_checked: bool, name: &Tree) -> Result<Vec<Subscript>> {
        use cobaltite_runtime::statements::{Reach, Within};
        let settings = &self.program.settings;
        let is_composite = settings.rules.composite_subscripts == Some(true);
        let is_free = is_composite && !settings.checks_bounds;
        let (area, start) = record;
        let within = match tables.first() {
            Some(&(table, stride, max)) if is_composite && !is_checked && (is_free || tables.len() > 1 || self.record_word(table, start, name)? > 0) => {
                let word = self.record_word(table, start, name)?;
                Some(if is_free && !settings.cuts_subscripts {
                    let end = match area {
                        Area::Own | Area::Outer(_) => self.extents.get(&start).copied(),
                        Area::External(n) => Some(self.externals[n.own].size),
                        // The storage which is passed or addressed can go on, and its end is checked.
                        _ => Some(i64::MAX as usize),
                    };
                    Within { from: start - word, to: end.unwrap_or(start), reach: Reach::Record }
                } else {
                    let from = start + self.layout(table, name)?.offset as usize;
                    Within { from: from - word, to: from + stride * max as usize, reach: if is_free { Reach::Assumed } else { Reach::Table } }
                })
            }
            _ => None,
        };
        let is_cut = is_free && settings.cuts_subscripts;
        let one = |((_, stride, max), value)| Subscript { index: None, value: if is_cut { last_digits(value, max) } else { value }, max, stride, within, is_asked: settings.checks_bounds };
        Ok(tables.into_iter().zip(values).map(one).collect())
    }

    /// [MF] The bytes before the record at `start` which RDW fills, where a table at its start reaches them (HRCDRHCDIR95).
    fn record_word(&self, table: ItemId, start: usize, name: &Tree) -> Result<usize> {
        let file = self.program.items[self.program.record_of(table)].file;
        let has_word = file.and_then(|f| self.files.get(f)).and_then(Option::as_ref).is_some_and(|f| f.record_word.is_some());
        Ok(if has_word && start >= RECORD_WORD && self.layout(table, name)?.offset == 0 { RECORD_WORD } else { 0 })
    }

    /// [MF] A subscript 0 with RDW, which `types.rs` of cobaltite-semantics leaves to this, where no length is before the table.
    fn check_record_word(&self, id: ItemId, name: &Tree, subscripts: &[Subscript], start: usize) -> Result<()> {
        let is_outside = |s: &Subscript| matches!(&s.value, Expression::Number(n) if n.to_integer().is_some_and(|n| n < 1));
        let has_word = subscripts.first().and_then(|s| s.within).is_some_and(|w| w.from < start);
        let file = self.program.items[self.program.record_of(id)].file.filter(|&f| !has_word && self.program.has_record_words(f));
        match file.filter(|_| subscripts.iter().any(is_outside)) {
            Some(f) => error(
                name,
                format!(
                    "{} has no occurrence 0: RDW has the length of a record only before the record area of a sequential file with records of \
                     varying length which is not EXTERNAL (HRCDRHCDIR95), and here {} has none before the table",
                    upper(name),
                    self.program.files[f].name
                ),
            ),
            None => Ok(()),
        }
    }

    /// All occurrences of a table, with the subscripts for the tables which it
    /// is in, and the bytes of each.
    pub fn whole_table(&self, id: ItemId, name: &Tree, subscripts: Vec<Expression>) -> Result<(Place, usize)> {
        let text = upper(name);
        let Some(occurs) = self.program.items[id].occurs else { return error(name, format!("{text} is not a table")) };
        if self.is_bits(id) {
            return error(name, self.bits_not_here(id));
        }
        let Some(&(area, record)) = self.records.get(&self.program.record_of(id)).filter(|_| !self.is_only_asked_for(self.program.record_of(id), name)) else {
            return self.without_storage(id, name);
        };
        if self.varies(id) {
            return error(name, format!("not supported: {text}, as an OCCURS DEPENDING ON is in another table"));
        }
        let mut tables = self.tables(id)?;
        let Some((_, stride, max)) = tables.pop() else { unreachable!("is a table") };
        if tables.len() != subscripts.len() {
            return error(name, format!("{text} needs {} subscripts here, not {}", tables.len(), subscripts.len()));
        }
        let cut = if occurs.variable { Some(self.cut_of(id, id, name)?) } else { None };
        let (cut, slides) = match self.slides(id, name)?.1 {
            // The last one is for the table itself.
            Some(mut s) => {
                s.strides.pop();
                s.size = cut.into_iter().collect();
                (None, Some(Box::new(s)))
            }
            None => (cut.map(Box::new), None),
        };
        let is_checked = slides.is_some();
        let place = Place {
            name: text,
            area,
            address: record + self.layout(id, name)?.offset as usize,
            size: stride * max as usize,
            kind: Rc::new(Kind::Text),
            subscripts: self.numbered(tables, subscripts, (area, record), is_checked, name)?,
            cut,
            slides,
            part: None,
            item: Some(id),
        };
        Ok((place, stride))
    }

    /// A whole record.
    pub fn record(&self, id: ItemId, node: &Tree, length: Length) -> Result<Place> {
        self.place_of(Some(Definition::Item(id)), node, Vec::new(), length).map(|p| Place {
            name: self.program.items[id].name.clone().unwrap_or_else(|| "FILLER".into()),
            ..p
        })
    }

    /// Where the record ends which a place is in, see [`Argument::end`].
    pub fn end_of(&self, place: &Place) -> Option<usize> {
        match place.area {
            Area::Own | Area::Outer(_) => {}
            Area::External(n) => return Some(self.externals[n.own].size),
            Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_) => return None,
        }
        let owner = self.owner(place);
        let record = place.item.map(|i| owner.records[&owner.program.record_of(i)].1);
        Some(record.map_or(place.address + place.size, |r| owner.extents[&r]))
    }

    /// Those of alphanumeric text, which SOURCE-ENCODING and RUNTIME-ENCODING of Micro Focus
    /// can convert, see [`cobaltite_rules::options::Settings::converts_text`].
    pub fn alphanumeric_bytes_of(&self, text: &str, node: &Tree) -> Result<Vec<u8>> {
        if self.program.settings.converts_text() && !text.is_ascii() {
            return error(node, "not supported: characters other than ASCII in alphanumeric literals when RUNTIME-ENCODING is not the encoding of the source, as the code pages of the system to convert them are not known here (GUID-12D27CD2)");
        }
        self.bytes_of(text, node)
    }

    /// The encoding of the source, which `--encoding` gives, if it is not UTF-8.
    pub fn source_encoding(&self) -> Option<String> {
        (!self.utf8).then(cobaltite_core::util::source_encoding).flatten().filter(|e| !cobaltite_core::util::is_utf8(Some(e)))
    }

    /// The bytes of a literal are those which it has in the source, in its encoding.
    pub fn bytes_of(&self, text: &str, node: &Tree) -> Result<Vec<u8>> {
        if self.is_ebcdic() {
            // As the literals of the mainframe (prnals 8.11 of Server Express 2.0).
            // The source is taken to be in the code page 437 there (8.11), whose characters beyond
            // ASCII are not known from UTF-8 here.
            if !text.is_ascii() {
                return error(node, "not supported: characters other than ASCII in literals with CHARSET\"EBCDIC\", as the manual takes the source in the code page 437, and which of its characters these are is not known here");
            }
            return Ok(text.bytes().map(charset::to_ebcdic).collect());
        }
        // Reading the source makes bytes which are no character of its encoding U+FFFD, so that
        // the bytes of the literal are not known, as when a file in Shift_JIS is read as UTF-8.
        let encoding = self.source_encoding();
        if text.contains('\u{FFFD}') {
            let name = encoding.as_deref().unwrap_or("UTF-8");
            return error(node, format!("the literal has bytes which are no character of {name}, the encoding in which the source is read: --encoding (or `encoding` of a project) tells another one"));
        }
        let Some(encoding) = encoding.filter(|_| !text.is_ascii()) else { return Ok(text.as_bytes().to_vec()) };
        match cobaltite_core::util::encode_with(text, Some(&encoding)) {
            Ok(bytes) => Ok(bytes),
            Err(_) => self.bytes_with_codes(text, &encoding, node),
        }
    }

    /// [`Lowerer::bytes_of`] for a text with characters which more than one code of the encoding
    /// stands for: each has the code which the source has, as the reader recorded it by its place
    /// (`sem::Model::source_bytes`), through continuation, COPY and REPLACING. ≒ is X'8790' (NEC row
    /// 13) and X'81E0' (JIS X 0208) in Shift_JIS, 纊 X'ED40' and X'FA5C'; for Micro Focus the two
    /// codes are two characters, compared by their bytes (HRLHLHDBCS0ZU902, HRLHLHDBCS01S007), and
    /// a literal is not converted while RUNTIME-ENCODING is the encoding of the source
    /// (SOURCE-ENCODING GUID-8D8BB85B, RUNTIME-ENCODING GUID-12D27CD2).
    ///
    /// The codes are those of the tokens of the node (or of [`Lowerer::with_codes_of`]): if their
    /// characters are those of the text, one for one, each takes its own; else a character takes
    /// the one code which all its places there have. Refused, as which code the source has is not
    /// known: a character not recorded (text not read from a file, as from an editor, a value from
    /// outside the source, a file in another encoding) and one with two codes in the node.
    fn bytes_with_codes(&self, text: &str, encoding: &str, node: &Tree) -> Result<Vec<u8>> {
        let encode = |c: char| cobaltite_core::util::encode_with(c.encode_utf8(&mut [0; 4]), Some(encoding)).ok();
        let origin = self.codes_of.borrow().clone();
        let recorded = self.recorded_codes(origin.as_deref().unwrap_or(node), encoding);
        let unknown: Vec<char> = text.chars().filter(|c| encode(*c).is_none()).collect();
        let one_for_one = recorded.len() == unknown.len() && recorded.iter().zip(&unknown).all(|((r, bytes), c)| r == &Some(*c) && !bytes.is_empty());
        let mut next = recorded.iter();
        let mut out = Vec::with_capacity(text.len() * 2);
        for c in text.chars() {
            if let Some(bytes) = encode(c) {
                out.extend(bytes);
                continue;
            }
            if one_for_one {
                out.extend_from_slice(&next.next().expect("one for each").1);
                continue;
            }
            // A character whose bytes were not known may be this one too.
            let mut codes: Vec<&[u8]> = recorded.iter().filter(|(r, _)| r.is_none_or(|r| r == c)).map(|(_, b)| &**b).collect();
            codes.sort();
            codes.dedup();
            match codes[..] {
                [one] if !one.is_empty() => out.extend_from_slice(one),
                _ if codes.iter().all(|b| !b.is_empty()) && codes.len() > 1 => {
                    let hex = codes.iter().map(|b| format!("X'{}'", b.iter().map(|x| format!("{x:02X}")).collect::<String>())).collect::<Vec<_>>();
                    return error(node, format!("not supported: the character {c} (U+{:04X}) in a literal, which the source has here as {}, different characters of {encoding} (HRLHLHDBCS0ZU902), so that which of them this literal has is not known", u32::from(c), hex.join(" and ")));
                }
                _ => {
                    return error(node, format!("not supported: the character {c} (U+{:04X}) in a literal, as more than one sequence of bytes of {encoding} is that character, or none, and which the source has is not known: it was not read from a file in {encoding}", u32::from(c)))
                }
            }
        }
        Ok(out)
    }

    /// The characters of the tokens of `node` which the reader recorded the codes of, in order, from
    /// files read in `encoding`: each character (`None` where the reader did not know its own bytes)
    /// and its bytes (empty then).
    pub(crate) fn recorded_codes(&self, node: &Tree, encoding: &str) -> Vec<(Option<char>, Box<[u8]>)> {
        let same = |e: Option<&str>| {
            let normal = |e: &str| e.trim().to_ascii_lowercase().replace('_', "-");
            e.is_some_and(|e| normal(e) == normal(encoding))
        };
        let mut out = Vec::new();
        for token in node.tokens_after_preprocessing() {
            for (at, bytes) in self.source_bytes.codes_in(&token) {
                if !same(self.source_bytes.of(at.resource_name()).and_then(|c| c.encoding())) {
                    continue;
                }
                let decoded = cobaltite_core::util::decode_strict_with(bytes, Some(encoding)).ok();
                let mut chars = decoded.iter().flat_map(|d| d.chars());
                let c = match (chars.next(), chars.next()) {
                    (Some(c), None) if !bytes.is_empty() => Some(c),
                    _ => None,
                };
                out.push((c, if c.is_some() { bytes.into() } else { Box::default() }));
            }
        }
        out
    }

    /// Lowers with the codes of the characters of literals taken from `origin`, where the literal is
    /// written, instead of from the node which uses it (a constant, the VALUE of an item): see
    /// [`Lowerer::bytes_with_codes`].
    pub(crate) fn with_codes_of<T>(&self, origin: &Rc<Tree>, lower: impl FnOnce() -> T) -> T {
        let before = self.codes_of.replace(Some(origin.clone()));
        let out = lower();
        self.codes_of.replace(before);
        out
    }

    /// The name which a literal gives, of an entry point, EXTERNAL data, a method, the file of a
    /// class, a class of Java or a map, from the bytes which [`Lowerer::bytes_of`] gives it: they
    /// are read in the encoding of the source, so that a name in Shift_JIS is the same characters
    /// as the program names, which the source has as text. With `CHARSET"EBCDIC"` they are made
    /// ASCII first, as CALL does with its literal. Bytes which are no character of the encoding,
    /// as a hexadecimal literal can have, are refused, naming them: as U+FFFD the name would be
    /// another one.
    pub fn name_of(&self, bytes: &[u8], what: &str, node: &Tree) -> Result<String> {
        if self.is_ebcdic() {
            // CALL makes the bytes of its literal ASCII (prnals 8.11 of Server Express 2.0), and so is
            // the name here. Which characters EBCDIC bytes beyond ASCII are no page tells: the
            // source is taken to be in the code page 437 there (8.11), CHARSET"EBCDIC" names CCSID
            // 37 for data (HRCDRHCDIR1T), and neither says it of names.
            let ascii = bytes.iter().map(|b| charset::to_ascii(*b)).collect::<Vec<_>>();
            return match String::from_utf8(ascii).ok().filter(|n| n.is_ascii()) {
                Some(name) => Ok(name),
                None => error(node, format!("not supported: {what} {} with CHARSET\"EBCDIC\", a name with bytes which are no ASCII character, as no page tells which characters they are in a name: HRCDRHCDIR1T (CCSID 37 for data) and prnals 8.11 of Server Express 2.0 (the source in code page 437, CALL literals in ASCII) were read", text_of(node).trim())),
            };
        }
        match cobaltite_core::util::decode_strict_with(bytes, self.source_encoding().as_deref()) {
            Ok(name) => Ok(name),
            Err(e) => error(node, format!("{what} {}: {e}, the encoding in which the source is read", text_of(node).trim())),
        }
    }

    /// [MF] MAPNAME keeps the "first eight characters" of a name (HRCDRHCDIR8X of Visual COBOL 11.0;
    /// the same in cyadir of Object COBOL 4.1 and Server Express 2.0 to 5.0). No page tells whether a
    /// character of more than one byte counts as one or as its bytes, so a name of characters other
    /// than ASCII with more than 8 bytes, which one count cuts and the other does not, or cuts
    /// elsewhere, is refused. `bytes` are those of the name in the encoding of the source.
    pub fn refuses_mapname(&self, bytes: &[u8], name: &str, what: &str, node: &Tree) -> Result<()> {
        let from = bytes.iter().position(|b| !matches!(b, b' ' | 0)).unwrap_or(bytes.len());
        let to = bytes.iter().rposition(|b| !matches!(b, b' ' | 0)).map_or(from, |i| i + 1);
        let bytes = &bytes[from..to];
        if !self.program.settings.maps_names || bytes.is_ascii() || bytes.len() <= 8 {
            return Ok(());
        }
        error(node, mapname_refusal(what, name.trim_matches([' ', '\0']), bytes.len()))
    }

    /// The bytes of a name in the encoding of the source, as CALL passes it and [`Lowerer::name_of`]
    /// reads it: for a name which MAPNAME changes, or which a national literal gives.
    pub fn bytes_of_name(&self, name: &str, what: &str, node: &Tree) -> Result<Vec<u8>> {
        let Some(encoding) = self.source_encoding().filter(|_| !name.is_ascii()) else { return Ok(name.as_bytes().to_vec()) };
        match cobaltite_core::util::encode_with(name, Some(&encoding)) {
            Ok(bytes) => Ok(bytes),
            Err(c) => error(node, format!("not supported: {what} {name}, as {encoding} has no single sequence of bytes for the character {c} (U+{:04X}) of its name", u32::from(c))),
        }
    }
}

/// How a binary number is stored: COMP, COMP-4 and BINARY cut to the picture or not, COMP-5 and COMP-X which keep the last bytes, or
/// COMP-5 as the machine has it. The number of bytes of `BINARY (4)` changes nothing of it (HRLHLHPDF40Q). An item, a parameter of
/// another program and Java ask this alone. `None` for COMP-X where the rules do not keep the last bytes, and for what is not binary.
pub fn binary_repr(usage: &Usage, cuts: bool, wraps: bool, is_little: bool) -> Option<Repr> {
    match usage {
        Usage::Binary => Some(if cuts { Repr::Binary } else { Repr::WholeBinary }),
        Usage::NativeBinary if wraps => Some(Repr::Wrapped { is_little }),
        Usage::NativeBinary => Some(Repr::Native { is_little }),
        Usage::CompX if wraps => Some(Repr::Wrapped { is_little: false }),
        _ => None,
    }
}

/// A pseudotype of Pro*COBOL other than SQL-CONTEXT: a handle, which is a pointer item here,
/// and so null where pointers are, without a VALUE.
fn is_sql_handle(usage: &Usage) -> bool {
    usage.sql_pseudo().is_some_and(|p| p != SqlPseudo::Context)
}

/// [MF] The kind by which a numeric VALUE goes into a numeric-edited item: "Initialization takes place independent of any
/// BLANK WHEN ZERO or JUSTIFIED clause that can be specified" (HRLHLHPDF40R).
pub(crate) fn edited_for_value(kind: &Kind) -> Option<Kind> {
    match kind {
        Kind::Edited(e) if e.is_numeric => Some(Kind::Edited(e.clone().without_blank_when_zero())),
        Kind::NationalEdited(e) if e.is_numeric => Some(Kind::NationalEdited(e.clone().without_blank_when_zero())),
        _ => None,
    }
}

/// What INITIALIZE puts into an item.
pub(crate) fn zero_or_space(kind: &Kind) -> &'static cobaltite_runtime::Figurative {
    match kind {
        Kind::Number(_) | Kind::Floating(_) => &cobaltite_runtime::Figurative::Zero,
        k if k.numeric_editing().is_some() => &cobaltite_runtime::Figurative::Zero,
        _ => &cobaltite_runtime::Figurative::Space,
    }
}

pub(crate) fn source_of(operand: &Operand) -> Source<'_> {
    match operand {
        Operand::Item(_) | Operand::Function(_) => unreachable!("not a constant"),
        Operand::Text(t) => Source::Text(t),
        Operand::National(t) => Source::National(t),
        Operand::Number(n, digits) => Source::Literal(*n, *digits),
        Operand::Figurative(f) => Source::Figurative(f),
    }
}

/// A LINE SEQUENTIAL file can be opened I-O, see `Program::rewrites_lines`.
fn rewrites_lines(rules: &Rules, settings: &cobaltite_rules::options::Settings) -> bool {
    rules.has_gnucobol_statuses || rules.lines_of_micro_focus && settings.flags.rewrite_ls
}

/// [MF] Why MAPNAME is refused with a name of characters other than ASCII of more than 8 bytes: see
/// [`Lowerer::refuses_mapname`].
pub(crate) fn mapname_refusal(what: &str, name: &str, bytes: usize) -> String {
    format!(
        "not supported: {what} {name} with MAPNAME, a name of characters other than ASCII in {bytes} bytes: MAPNAME keeps its \"first eight characters\", and no page tells whether a character of more than one byte counts as one or as its bytes (HRCDRHCDIR8X of Visual COBOL 11.0, and cyadir of Object COBOL 4.1 and Server Express 2.0 to 5.0, were read)"
    )
}

/// Whether an OCCURS DEPENDING ON is within another one.
fn has_two_counts(cut: &Cut) -> bool {
    fn has_count(cut: &Cut) -> bool {
        matches!(cut.count, Expression::Item(_)) || cut.within.iter().any(has_count)
    }
    match cut.count {
        Expression::Item(_) => cut.within.iter().any(has_count),
        _ => cut.within.iter().any(has_two_counts),
    }
}
