//! A semantic model of COBOL programs, built from their syntax trees.
//!
//! [`analyze`] gives a [`Model`] with, for every program in a source file:
//! * its data items as a hierarchy, with analysed pictures and usages, and
//!   the offset and length of each item ([`DataItem::layout`]);
//! * its files, sections and paragraphs;
//! * every name used in it, resolved to what it stands for
//!   ([`Program::references`]);
//! * the flow of control through its statements ([`Program::flow`]);
//! * where data items are given a value, and where that is used
//!   ([`Program::uses`]);
//! * what it calls other programs with ([`Program::calls`]), and what it
//!   does when called itself ([`Program::entries`]). See [`calls`];
//! * whether items are of the right type for what is done with them.
//!
//! The parser is an island parser, and copybooks may be missing. What cannot be
//! known for sure is left out (a `None` layout) or reported as uncertain
//! ([`Certainty::Unsure`]), never guessed.

mod address_size;
pub mod assigned;
mod boolean_tables;
mod build;
pub mod class_body;
pub use counts::{counted_from_outside, lowest_place, moved, Moved, ANYWHERE};
pub use build::{differs_by_platform, integer_value, is_unclear_condition, oracle_option, whole_program_name};
pub use embedded::sets_sqlcode;
mod constant_expressions;
mod count_items;
mod counts;
pub use constant_expressions::{compile_date, why_constant_has_no_value};
pub use forbidden::why_reserved_word;
pub mod calls;
pub mod chart;
mod cobsql;
pub mod cics;
pub mod dataflow;
pub mod described;
pub mod dli;
mod embedded;
pub mod flow;
mod forbidden;
mod functions;
pub mod given;
mod index_items;
mod initialize;
pub mod inherited;
pub mod into;
pub mod invoked;
pub mod hirdb;
pub mod ids;
mod layout;
pub mod letters;
pub mod moves;
mod moved_use;
mod never;
mod no_rewind;
mod number_clauses;
mod number_signs;
pub mod line_endings;
pub mod open_esql;
mod options;
mod overlaps;
mod parts;
pub mod picture;
pub mod pointer_coercion;
mod plain_write;
pub mod pro_cobol;
pub mod prototypes;
mod resolve;
mod sort_places;
pub mod source_units;
pub mod areas;
pub mod registers;
mod report_groups;
pub mod return_code;
pub mod sqlca;
pub mod storage;
pub mod water;
pub mod without_set;
pub use without_set::indexes_without_set;
mod syntax;
mod table_elements;
mod texts;
pub mod texts_as_numbers;
mod types;
mod uses;
pub mod user_functions;
pub mod with_data;
mod xml_syntax;
#[cfg(test)]
mod rm_dialect_tests;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::data::{SourceLine, TokenRef};
use cobaltite_core::trees::{is_include, is_sql_area, left_as_words, LeftKind, Tree};

pub use options::names_terminal_format;
pub use flow::Flow;
pub use picture::{Category, CurrencyString, Picture, PictureSettings};
pub use cobaltite_rules::directives::Directives;
pub use cobaltite_rules::options::Settings;
pub use cobaltite_rules::{Dialect, EmbeddedSign, NumericArguments, Platform, ResultOfCall, Rules, UsageSize};
pub use index_items::with_index_names;
pub use initialize::initialized;
pub use report_groups::{facts as report_facts, Facts as ReportFacts};
pub use storage::{given_binary_size, Sign, SqlPseudo, Usage};
pub use uses::{access_of, answer_of, by_place, correspond, first_there, is_name_kind, is_of_old_contents, leaves_its_table, measures, place, share_storage, undecided, Access, Answer, Place, NAME_KINDS, Use};
pub use cobaltite_core::trees::is_left;
pub use cobaltite_parser::preprocessing::debugging::Misread;
pub use syntax::{is_program_address, at_pointer, operator_symbol, control_literal, control_literal_refused, EMPTY_LITERAL, hexadecimal_bytes, high_low_modifier, high_low_names, is_member_called, member_names, is_copied, screen_at, not_understood, octal_literal, octal_literal_refused, own_name, qualifier_names, sql_calls_without_parentheses, NotUnderstood, OddDigits, text_of, text_with_places, word_count, whole_word_of, without_passwords};

#[derive(Clone, Debug)]
pub struct Options {
    /// Those of the compiler, before the options in the source: see [`Program::settings`].
    pub rules: Arc<Rules>,
    /// Whether the SQL is for the preprocessor of HiRDB.
    pub hirdb: bool,
    /// Whether the SQL is for the precompiler of Db2, `--sql db2`: without it no precompiler is told.
    pub db2: bool,
    /// Whether the SQL is for Pro*COBOL, which takes some host variables
    /// without a colon.
    pub pro_cobol: bool,
    /// Whether the SQL is for OpenESQL of Micro Focus.
    pub open_esql: bool,
    /// The options of its precompiler, if it is for Pro*COBOL.
    pub oracle: cobaltite_rules::oracle::OracleOptions,
    /// Items without a VALUE clause have a value from the start, as with
    /// GnuCOBOL.
    pub initialized: bool,
    /// The program which each transaction of CICS starts, upper case. That is
    /// not in the sources, but in the definitions of CICS.
    pub transactions: Arc<HashMap<String, String>>,
    /// The directives of Micro Focus from outside the source, which come before its `$SET`, and
    /// where the files which `DIRECTIVES` and `USE` name are found.
    pub directives: Arc<Directives>,
    /// Whether the file of the source began with a byte order mark, which the reader takes away:
    /// see [`Settings::with_byte_order_mark`]. `None` if that is not known.
    pub byte_order_mark: Option<bool>,
    /// The codes of the characters of the source and its members which their encoding has more
    /// than one code for, as the reader found them (`ParseResults::source_bytes`): literals keep the
    /// code of the source (T0273). Empty for text not read from a file, whose codes are not known.
    pub source_bytes: Arc<cobaltite_core::sources::SourceBytes>,
    /// The encoding of the program file, for its text where it was not read from a file (as from an editor):
    /// [`Options::source_bytes`] has the encoding in which each file which was read was read, and that is taken for
    /// its text, so that nothing depends on the thread which analyses (GUID-8D8BB85B: a byte order mark of UTF-8
    /// makes its file UTF-8, as [`cobaltite_core::util::program_encoding`] gives it). Its label, UTF-8 by its name too;
    /// an empty one is UTF-8, as for [`cobaltite_core::util::check_encoding`]. `None` where it is not given, as
    /// [`Options::of`] has it: the bytes of such text are then not known, and what needs them is refused (a currency
    /// string with characters other than ASCII, a hexadecimal currency sign), not taken as UTF-8. Those which analyse
    /// what they read give it: `cobaltite` check, lint, run and java, and the backend (`Retained::encoding`).
    pub encoding: Option<String>,
}

impl Default for Options {
    fn default() -> Options {
        Options::of(Dialect::default())
    }
}

impl Options {
    /// The options of a dialect, with nothing taken from the thread which makes them: no encoding is given
    /// ([`Options::encoding`] is `None`), so that a caller which analyses text it read gives it.
    pub fn of(dialect: Dialect) -> Options {
        Options { rules: Rules::of(dialect), hirdb: false, db2: false, pro_cobol: false, open_esql: false, oracle: Default::default(), initialized: false, transactions: Arc::default(), directives: Arc::default(), byte_order_mark: None, source_bytes: Arc::default(), encoding: None }
    }
}

pub type ProgramId = usize;
pub type ItemId = usize;

/// The programs of one source file, in source order. Nested programs follow
/// the program which contains them. Functions, classes and methods count as
/// programs.
#[derive(Clone, Debug, Default)]
pub struct Model {
    /// The whole source. A node only knows its parent while that is kept, so that the programs before one in the source are found from it.
    pub tree: Option<Rc<Tree>>,
    pub programs: Vec<Program>,
    /// What the preprocessor of HiRDB adds to each of them.
    pub sqlca: AddedSqlca,
    /// Its SQL is for the preprocessor of HiRDB.
    pub hirdb: bool,
    /// Its SQL is for the precompiler of Db2.
    pub db2: bool,
    /// Its SQL is for Pro*COBOL, of Oracle.
    pub pro_cobol: bool,
    /// Its SQL is for OpenESQL of Micro Focus.
    pub open_esql: bool,
    /// The options of the precompiler of Pro*COBOL.
    pub oracle: cobaltite_rules::oracle::OracleOptions,
    /// See [`Options::source_bytes`].
    pub source_bytes: Arc<cobaltite_core::sources::SourceBytes>,
    /// The directives of Micro Focus from outside the source, which come before its `$SET`: see [`Options::directives`].
    pub directives: Arc<Directives>,
    /// With Pro*COBOL, the COPY statements which were done.
    pub(crate) copies: pro_cobol::SourceStatements,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AddedSqlca {
    #[default]
    None,
    /// With addresses of 32 bits, and of 64 bits or of a size which is not known.
    ThirtyTwo,
    SixtyFour,
}

/// [MF] Pointer Dereferencing (6fVuN8Enwj7ZJXsKAYELdw of Visual COBOL 12.0, la9sNSuv1cVrJ577_SFSKA
/// of 10.0): a name of an item of a TYPEDEF, or DATA, which is the storage of that TYPEDEF at the
/// address in a pointer, as `P1::BUFF1`, `BUFF1 AT P1` and `DATA AT P1`.
#[derive(Clone, Debug)]
pub struct Dereference {
    /// The name, resolved to the item in the TYPEDEF; for DATA the `pointerDereference`, resolved
    /// to the TYPEDEF.
    pub node: Rc<Tree>,
    /// The name of the pointer, resolved to it.
    pub pointer: Rc<Tree>,
    /// The TYPEDEF, of this program, which is at the address.
    pub record: ItemId,
}

/// [`Program::is_unbounded_group`] for one of these items.
pub fn is_unbounded_group(items: &[DataItem], item: ItemId) -> bool {
    items[item].children.iter().any(|&c| items[c].occurs.is_some_and(|o| o.unbounded) || is_unbounded_group(items, c))
}

impl DataItem {
    /// See [`Program::most_occurrences`].
    pub fn most_occurrences(&self) -> Option<u64> {
        self.occurs.and_then(|o| if o.unbounded { self.layout.map(|l| l.occurrences) } else { o.max })
    }
}

/// [MF] When the record area of a file may be cleared by a FDCLEAR which is refused (HRCDRHCDIR35).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MayClear {
    pub after_write: bool,
    /// FDCLEAR"2": also after "the first OPEN", of which the page does not tell more.
    pub after_open: bool,
}

/// [MF] Where an item with STATIC has more than one copy, see [`static_in_copies`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaticInCopies {
    /// The object storage of the OBJECT paragraph: "Each new instance object is allocated its own unique storage"
    /// (HRLHLHPDF305).
    Object,
    /// "A separate copy of the Local-Storage Section is created each time the runtime element is activated" (HRLHLHPDF306).
    LocalStorage,
    /// The WORKING-STORAGE of a program with INITIAL, which each call finds in its initial state (HRLHLHPDFX02).
    Initial,
}

/// [MF] The storage of an item with STATIC of which each object, or each call, has a copy of its own. No page has STATIC
/// there (GUID-718D1097 draws it for a field of a class): whether there is then one item for all of them is not known.
/// `None` where there is one item anyway, as in the WORKING-STORAGE of an object with OOCTRL(-W).
pub fn static_in_copies(programs: &[Program], id: ProgramId, item: ItemId) -> Option<StaticInCopies> {
    let p = &programs[id];
    let x = &p.items[item];
    if x.copy_of.is_some() || !x.node.child_tokens().iter().any(|w| w.text().eq_ignore_ascii_case("STATIC")) {
        return None;
    }
    let is_object_storage = p.settings.working_storage_of_objects() == Some(true);
    match x.section {
        Section::LocalStorage => Some(StaticInCopies::LocalStorage),
        Section::WorkingStorage if p.node.is_node_named("instanceDefinition") => (is_object_storage || x.node.ancestor("objectStorageSection").is_some()).then_some(StaticInCopies::Object),
        // With OOCTRL(+W) that of a method is its Local-Storage Section.
        Section::WorkingStorage if p.node.is_node_named("methodDefinition") => is_object_storage.then_some(StaticInCopies::LocalStorage),
        // "it and any programs contained within it are placed in their initial state".
        Section::WorkingStorage => std::iter::successors(Some(id), |&id| programs[id].parent).any(|id| programs[id].is_initial).then_some(StaticInCopies::Initial),
        _ => None,
    }
}

/// [MF] A dereference of a pointer whose storage is not known, as the pointer has no type, or the type is of a program
/// which contains this one, or does not have the name.
#[derive(Clone, Debug)]
pub struct UnknownDereference {
    /// The `pointerDereference`, or the name with `::`.
    pub node: Rc<Tree>,
    pub pointer: Rc<Tree>,
}

#[derive(Clone, Debug)]
pub struct Program {
    pub name: String,
    pub parent: Option<ProgramId>,
    pub node: Rc<Tree>,
    /// The rules for it, and what else the options in the source say.
    pub settings: Arc<Settings>,
    /// The rules for the names in ASSIGN clauses after a directive in the program which changed
    /// them, by the node of the name: `$SET ASSIGN` of GnuCOBOL counts for those after it, also
    /// in the same program, measured with cobc 3.2. The programs in it have the same list. So do ASSIGN-PRINTER and
    /// PRINT-EXT of Micro Focus ("$SET: Any", HRCDRHCDIR1E, HRCDRHCDIR58), for the `diskClause` of ASSIGN TO PRINTER.
    pub assigned: Rc<Vec<(Rc<Tree>, Arc<Settings>)>>,
    /// [MF] The settings of the statements and descriptions of data after a directive in the program which counts from its place
    /// on, by the address of their node (`Rc::as_ptr`): see [`Program::settings_at`]. The programs in it have the same.
    pub turned: Rc<HashMap<usize, Arc<Settings>>>,
    /// [MF] The statements compiled with SPZERO, by the address of their node (`Rc::as_ptr`), such as `moveStatement`:
    /// those after a `$SET SPZERO`, before the program or in it, up to a `$SET NOSPZERO` ("$SET: Any", Phase Both,
    /// HRCDRHCDIR64). The programs in it have the same set.
    pub spaces_zero: Rc<std::collections::HashSet<usize>>,
    /// [MF] The statements and data description entries compiled with the other setting of DBSPACE than `settings` has,
    /// by the address of their node (`Rc::as_ptr`), such as `moveStatement` and `dataDescriptionEntry`: those after a
    /// `$SET DBSPACE` or `NODBSPACE` in the program, where the page of DBSPACE has "$SET: 任意" (HRCDRHCDIR2J of 2.1 to
    /// 2.3), up to one which sets it back: a later $SET counts for what is compiled after it (HHBUCHCOMP08 of Enterprise
    /// Developer 2.3). The programs in it have the same set.
    pub dbcs_space_turned: Rc<std::collections::HashSet<usize>>,
    /// [MF] The level 78 entries, nodes `constantEntry`, whose operators have the order of arithmetic expressions, by the address of
    /// their node: those after LEVEL78-PREC, before the program or in it, up to NOLEVEL78-PREC ("$SET: Any", chq1747658133654 of Visual
    /// COBOL 11.0). The programs in it have the same set.
    pub normal_order: Rc<std::collections::HashSet<usize>>,
    /// [MF] The b"" literals, nodes `booleanLiteral`, which are booleans and not numbers, by the address of their node: BINLIT,
    /// which an item of PICTURE 1 sets as well (GUID-9B910ADC). The programs in it have the same set.
    pub boolean_literals: Rc<std::collections::HashSet<usize>>,
    /// Options and other directives which are not supported, and why. They are in the program, before
    /// it, or after it if it is the last one.
    pub refused: Vec<(Rc<Tree>, String)>,
    /// Why options are refused which come before the end of the program, also those before an earlier one: what they would
    /// change is not known.
    pub refused_options: Vec<String>,
    /// [MF] What a FDCLEAR among them may clear.
    pub may_clear: MayClear,
    /// A class, or an object, factory or property in it: its methods, which are
    /// programs as well, see all of its data.
    pub is_object: bool,
    /// [MF] It is only text before the program of a source which does not start the run, so no CALL finds it: see
    /// [`source_units::is_not_the_start`].
    pub is_text: bool,
    /// [MF] The name of its file, by which a CALL finds it where nothing else has that name: see [`build::name_files`].
    pub file_name: Option<String>,
    /// [MF] The same of a program without PROGRAM-ID, which tells only which of several programs of one name a CALL finds.
    pub file_without_id: Option<String>,
    /// Its data is as new in every call (INITIAL).
    pub is_initial: bool,
    /// It can be called again before its call came back: RECURSIVE or a method, and for Micro Focus a LOCAL-STORAGE SECTION
    /// in the program or one around it (HRLHLHPDF40F, HRLHLHPDFX02; Enterprise COBOL 6.4 Language Reference, p. 103).
    pub is_recursive: bool,
    /// Whether the names of intrinsic functions do not need the word FUNCTION.
    pub(crate) all_intrinsic: bool,
    pub pictures: PictureSettings,
    /// Whether a CURRENCY SIGN clause of this program has been seen: the first one takes the place of the default
    /// currency symbols, the next ones add theirs (the clause can be repeated).
    pub(crate) currency_by_clause: bool,
    /// Names from ALPHABET clauses which stand for UTF-32.
    utf32_alphabets: Vec<String>,
    pub items: Vec<DataItem>,
    /// Level 88.
    pub conditions: Vec<Condition>,
    pub indexes: Vec<Index>,
    pub constants: Vec<Constant>,
    pub files: Vec<File>,
    pub procedures: Vec<Procedure>,
    /// [MF] The items which blocks of the procedure division declare, in the order of the source.
    pub locals: Vec<BlockLocal>,
    /// Names from SPECIAL-NAMES, the report, screen and communication sections,
    /// keys of files made of several items, and items which the compiler adds.
    pub others: Vec<OtherName>,
    pub references: Vec<Reference>,
    /// [MF] What stands for the storage at the address in a pointer.
    pub dereferences: Vec<Dereference>,
    /// [MF] Those of which the storage is not known: each has an issue, and only the pointer is known to be read.
    pub unknown_dereferences: Vec<UnknownDereference>,
    pub flow: Flow,
    /// Those of the program's items, also in the programs it contains.
    pub uses: Vec<Use>,
    /// The same for the index-names: [`Use::item`] is the number in [`Program::indexes`].
    pub index_uses: Vec<Use>,
    /// Its CALL statements, and those commands of CICS which do the same.
    pub calls: Vec<calls::Call>,
    /// [MF] Its references to functions of the user, in the order of the source.
    pub activations: Vec<user_functions::Activation>,
    /// The programs whose address its SET ... TO ENTRY statements take.
    pub addressed: Vec<calls::Addressed>,
    /// Where others can call it.
    pub entries: Vec<calls::Entry>,
    /// Remarks which depend on the programs it calls, see [`calls::link`].
    pub pending: Vec<calls::Pending>,
    /// [MF] The storage which its statements give away, in the order of the text (HRLHLHEXAM04, design/mf-linkage-parts.md).
    pub gives_away: Vec<given::Given>,
    /// [MF] A part in it can go beyond an item of LINKAGE, or it invokes a method, which can do so. What its CALLs do is not in it.
    pub can_leave: bool,
    /// [MF] Parameters of the header (by `ItemId`) whose storage the function can leave.
    pub leaves_parameters: BTreeSet<ItemId>,
    /// [MF] The function can leave its returning item: a part beyond it, or a table in it whose subscript is not checked.
    pub leaves_returning: bool,
    /// [MF] What its CALL statements take from the call prototype of the name they call, by the address of the
    /// `callStatement` (`Rc::as_ptr`): see [`prototypes`].
    pub prototyped: HashMap<usize, prototypes::Prototyped>,
    /// [MF] Whether a prototype of its name in the source specifies the call convention 1024 (sjz1742952238557).
    pub has_first_prototype: bool,
    /// Only of the model of a graph: what stands for the special register RETURN-CODE ([`return_code::add_return_code`]).
    pub return_code: return_code::ReturnCode,
    /// The same for the other special registers ([`registers::add_registers`]).
    pub registers: Vec<registers::Register>,
    /// The same: the items which something outside gives a value before the first statement ([`areas::add_areas`]).
    pub from_outside: Vec<ItemId>,
    /// The same: statements which use something that is not known, each with the reason that `unknown` gets.
    pub untold: Vec<(Rc<Tree>, &'static str)>,
    pub issues: Vec<Issue>,
    /// A debugging line of its source unit which was read as a comment or as text, and is the other one.
    pub debugging: Option<Misread>,
    /// RM/COBOL, whose rule for debugging lines is not done yet: a run refuses what it always refused of them.
    pub debugging_as_run: bool,
    /// The COPY or REPLACE statement which was not done, and in which WITH DEBUGGING MODE can be for its debugging lines.
    pub(crate) unread_clause: Option<Rc<Tree>>,
    /// Places where definitions may be missing: COPY and REPLACE statements which were left in the text
    /// ([`is_left`]), REPLACE also in a program around it, and source text the grammar did not understand. Also WITH DEBUGGING MODE,
    /// or the unit without it, where a debugging line was read wrongly, and the statement in which that clause can be. In the order
    /// in which the program is read: what is found wrong before the first one is certain.
    pub gaps: Vec<Rc<Tree>>,
    pub(crate) names: HashMap<String, Vec<Definition>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    File,
    WorkingStorage,
    LocalStorage,
    Linkage,
    /// The area of a communication description (CD), and the records for it.
    Communication,
    Other,
    /// [MF] What a block of the procedure division declares: see [`BlockLocal`].
    Block,
}

/// [MF] An item which a block of the procedure division declares: a parameter or the RETURNING
/// item of a parameterized section (GUID-5F718DAC and HRLHLHPDF601 of Visual COBOL 9.0), or one
/// of DECLARE (GUID-E7356F19). Paragraphs and sections are blocks, and it is known from where it
/// is declared to the end of its block. It is a record of its own, with [`Section::Block`].
#[derive(Clone, Debug)]
pub struct BlockLocal {
    pub item: ItemId,
    /// The paragraph or section, in [`Program::procedures`], whose block it is in; `None` before
    /// the first of them.
    pub block: Option<usize>,
    pub role: LocalRole,
}

#[derive(Clone, Debug)]
pub enum LocalRole {
    /// A parameter, with its default value, in the order of the header.
    Parameter { passing: calls::Passing, default: Option<Rc<Tree>> },
    Returning,
    /// Of this DECLARE statement, with the value it is given, if any.
    Declared { statement: Rc<Tree>, value: Option<Rc<Tree>> },
}

/// Whether an index is of each call: the table is in LOCAL-STORAGE (every program), in the WORKING-STORAGE of a Micro Focus
/// method with OOCTRL(+W), which means LOCAL-STORAGE there, or in LINKAGE of a recursive program or a method. It is not for
/// WORKING-STORAGE or a file, nor for LINKAGE of another program, nor for an index of an EXTERNAL record with EXTINDEX
/// (HRLHLHPDF40F, ED 7.0 en; Enterprise COBOL 6.4 Language Reference, p. 203).
pub fn index_is_of_each_call(items: &[DataItem], indexes: &[Index], settings: &Settings, node: &Tree, is_recursive: bool, index: usize) -> bool {
    let Some(x) = indexes.get(index) else { return false };
    let mut record = x.item;
    while let Some(p) = items[record].parent {
        record = p;
    }
    let item = &items[record];
    if settings.external_indexes && item.external {
        return false;
    }
    match item.section {
        Section::LocalStorage => true,
        Section::WorkingStorage => {
            let is_method = node.is_node_named("methodDefinition") || node.is_node_named(crate::class_body::INITIALIZATION);
            is_method && settings.rules.run.objects == Some(cobaltite_rules::Objects::MicroFocus) && settings.working_storage_of_objects() == Some(true)
        }
        Section::Linkage => is_recursive,
        _ => false,
    }
}

/// See [`Program::settings_at`]: the settings in `turned` of the innermost node around `node` which has some, or `settings`.
pub fn settings_around<'a>(settings: &'a Settings, turned: &'a HashMap<usize, Arc<Settings>>, node: &Tree) -> &'a Settings {
    if turned.is_empty() {
        return settings;
    }
    let at = |node: &Tree| turned.get(&(std::ptr::from_ref(node) as usize));
    if let Some(settings) = at(node) {
        return settings;
    }
    let mut up = node.parent();
    while let Some(n) = up {
        if let Some(settings) = at(&n) {
            return settings;
        }
        up = n.parent();
    }
    settings
}

impl Program {
    /// Whether the REPOSITORY paragraph of this program lets the word FUNCTION be left out before `name`: by FUNCTION ALL INTRINSIC, or
    /// by naming that function with INTRINSIC. That of a program around it counts too, which the caller asks.
    pub fn takes_without_function(&self, name: &str) -> bool {
        functions::is_intrinsic(name) && (self.all_intrinsic || self.others.iter().any(|o| o.kind == "intrinsic function" && o.name == name))
    }

    /// [MF] Whether it is a call prototype (`PROGRAM-ID. X IS EXTERNAL.`) or a program prototype (`IS PROTOTYPE`), which
    /// describes a program and is none: "In a call prototype the Procedure Division is never executed" (HRLHLHPDF601).
    /// `false` in the other dialects, whose prototypes are not executed yet.
    pub fn is_prototype(&self) -> bool {
        self.is_call_prototype() || self.settings.prototypes_are_no_programs && self.node.has_child("programPrototype")
    }

    /// [MF] Whether it is a call prototype, which `CALL` with a literal is checked against (HRLHLHPDF804).
    pub fn is_call_prototype(&self) -> bool {
        self.settings.prototypes_are_no_programs && self.node.has_child("callPrototypeDefinition")
    }

    /// The locals of a block: of a section, also those of its paragraphs.
    pub fn locals_of(&self, block: usize) -> impl Iterator<Item = &BlockLocal> + '_ {
        let p = &self.procedures;
        self.locals.iter().filter(move |l| l.block.is_some_and(|b| b == block || p[b].section == Some(block)))
    }

    /// The parameters of a parameterized section, in order, and its RETURNING item.
    pub fn signature(&self, section: usize) -> (Vec<&BlockLocal>, Option<&BlockLocal>) {
        let own = || self.locals.iter().filter(move |l| l.block == Some(section));
        let params = own().filter(|l| matches!(l.role, LocalRole::Parameter { .. })).collect();
        (params, own().find(|l| matches!(l.role, LocalRole::Returning)))
    }

    /// Whether a section has parameters or a RETURNING item in its header.
    pub fn is_parameterized(&self, procedure: usize) -> bool {
        let p = &self.procedures[procedure];
        p.is_section && p.node.has_child("sectionParameters")
    }
}

/// A data description entry, except for levels 88 (see [`Condition`]) and 78
/// (see [`Constant`]).
#[derive(Clone, Debug)]
pub struct DataItem {
    pub level: u32,
    /// Upper case; `None` for FILLER.
    pub name: Option<String>,
    /// The entry, and the name in it.
    pub node: Rc<Tree>,
    pub name_node: Option<Rc<Tree>>,
    pub parent: Option<ItemId>,
    pub children: Vec<ItemId>,
    pub section: Section,
    /// For records: the index in [`Program::files`].
    pub file: Option<usize>,
    pub picture: Option<Picture>,
    /// Including the usage inherited from a group.
    pub usage: Usage,
    /// The number of bytes of `BINARY (4)`, `COMP (4)`, `COMP-4 (4)` and `COMP-5 (4)` which counts for the item, its own or that of a group,
    /// 1 to 16 (HRLHLHPDF40Q; RM/COBOL Language Reference 12, pp. 140-141). It gives the bytes and nothing else: who asks for the
    /// bytes asks the layout.
    pub usage_bytes: Option<u64>,
    pub sign: Option<Sign>,
    pub occurs: Option<Occurs>,
    pub redefines: Option<ItemId>,
    /// Level 66: the first and last item renamed.
    pub renames: Option<(ItemId, ItemId)>,
    pub synchronized: bool,
    /// It has the clause itself or by its type, not only a group around it.
    pub synchronized_itself: bool,
    /// National characters take 4 bytes instead of 2 (ENCODING of Fujitsu).
    pub utf32: bool,
    /// GROUP-USAGE NATIONAL, its own or that of a group around it.
    pub national_group: bool,
    /// [MF] GROUP-USAGE BIT, its own or that of a group around it (HRLHLHPDF40V).
    pub bit_group: bool,
    pub justified: bool,
    pub blank_when_zero: bool,
    pub global: bool,
    pub external: bool,
    /// The source text of the VALUE clause's literals.
    pub value: Option<String>,
    /// The VALUE clause, which may be that of its type.
    pub value_clause: Option<Rc<Tree>>,
    /// The TYPEDEF it has by TYPE or USAGE, or the item it is the SAME AS.
    pub type_of: Option<(ProgramId, ItemId)>,
    /// [MF] The TYPEDEF of a typed pointer, USAGE POINTER [TO] typedef-name-1 (USAGE,
    /// orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0): what is at its address (see [`Dereference`]).
    pub points_to: Option<(ProgramId, ItemId)>,
    /// What is in such an item is a copy, with the same nodes as this one:
    /// where it is written in the source.
    pub copy_of: Option<(ProgramId, ItemId)>,
    /// [MF] Its elementary type is described with CONSTANT, so INITIALIZE of a group around it leaves it out: the item is no valid
    /// receiving operand of a MOVE (HRLHLHPDF90B, HRLHLHPDF40Q). Not for an item of a group type, which is the point UDT075.
    pub keeps_constant: bool,
    /// [GC] A level 88 directly below it, so that `PIC X(n)` with COMP-5 stays characters where the rule says so.
    pub has_conditions: bool,
    /// Something may be missing inside of it (see [`Program::gaps`]).
    pub incomplete: bool,
    /// Clauses may be missing in its own entry, or in that of its type: a COPY in it was not done.
    pub lacks_clauses: bool,
    /// Something may be missing right before it.
    pub after_gap: bool,
    /// `None` if it cannot be told; there is an [`Issue`] saying why, or a
    /// gap in the record.
    pub layout: Option<Layout>,
}

impl DataItem {
    pub fn is_group(&self) -> bool {
        !self.children.is_empty()
    }

    /// Whether Pro*COBOL made it of `PIC X(n) VARYING`, as NAME-LEN or NAME-ARR: then its node is
    /// the picture clause, and not an entry.
    pub fn is_varying_part(&self) -> bool {
        self.node.is_node_named("pictureClause")
    }

    /// Whether it is an elementary number: COMP-1 and COMP-2, what has a numeric picture, and BINARY-LONG and the like, which have none. No index,
    /// pointer or object reference. `text_is_binary`: so is `PIC X(n)` with COMP-5 or COMP-X, see [`Program::is_number`], which is to be asked.
    pub(crate) fn is_number(&self, text_is_binary: bool) -> bool {
        if self.is_group() || self.usage.is_pointer() || matches!(self.usage, Usage::Index | Usage::ObjectReference) {
            return false;
        }
        match &self.picture {
            _ if matches!(self.usage, Usage::Float | Usage::Double) => true,
            Some(p) => match p.category {
                Category::Numeric | Category::ExternalFloat => true,
                Category::Alphanumeric => text_is_binary && matches!(self.usage, Usage::NativeBinary | Usage::CompX),
                _ => false,
            },
            None => matches!(self.usage, Usage::Binary | Usage::NativeBinary | Usage::CompX | Usage::Packed) || self.layout.is_some_and(|l| self.usage.as_native(l.size).is_some()),
        }
    }

    /// Whether it is a TYPEDEF.
    pub fn is_type(&self) -> bool {
        self.node.has_child("typedefClause")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// From the start of the level 01 or 77 item. For an item in a table,
    /// that of its first occurrence.
    pub offset: u64,
    /// Bytes taken by one occurrence.
    pub size: u64,
    /// Occurrences; 1 outside of tables, the maximum if variable.
    pub occurrences: u64,
    /// Whether an OCCURS DEPENDING ON before it makes the item move. The
    /// offset is then that for the maximum number of occurrences.
    pub moves: bool,
    /// Whether it depends on rules which are only assumed, or on a point which no manual settles (UDT066).
    pub assumed: bool,
    /// Of an item which follows others bit by bit: which bits of these bytes it has.
    pub bits: Option<BitSpan>,
}

/// The bits of one occurrence of a bit data item or bit group, in the bytes of its [`Layout`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitSpan {
    /// The first one in the first byte: 0 for the high-order one.
    pub first: u8,
    pub length: u8,
}

impl BitSpan {
    /// `None` for one with more bits than Micro Focus allows by far, 64, which no other dialect needs here.
    pub(crate) fn new(first: u64, length: u64) -> Option<BitSpan> {
        Some(BitSpan { first: first.try_into().ok()?, length: length.try_into().ok()? })
    }
}

impl Layout {
    /// Bytes taken by all occurrences.
    pub fn total(&self) -> u64 {
        self.size * self.occurrences
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occurs {
    /// `None` if not a number we know.
    pub min: Option<u64>,
    pub max: Option<u64>,
    /// Has a DEPENDING ON phrase.
    pub variable: bool,
    /// OCCURS UNBOUNDED: there is no greatest number. The occurrences of its [`Layout`] are the most which fit into
    /// [`MOST_UNBOUNDED`] bytes, so that places and lengths are counted back from there as for any table with DEPENDING ON.
    pub unbounded: bool,
}

/// "The total dimension of an unbounded group at run time must be less than 999,999,999 bytes" (Enterprise COBOL 6.5 Language
/// Reference, p. 209). The pages of Micro Focus have no limit.
pub const MOST_UNBOUNDED: u64 = 999_999_998;

#[derive(Clone, Debug)]
pub struct Condition {
    pub name: String,
    pub node: Rc<Tree>,
    pub name_node: Rc<Tree>,
    /// The conditional variable.
    pub item: ItemId,
    /// The source text of the values.
    pub values: String,
}

#[derive(Clone, Debug)]
pub struct Index {
    pub name: String,
    pub name_node: Rc<Tree>,
    /// The table it belongs to.
    pub item: ItemId,
}

#[derive(Clone, Debug)]
pub struct Constant {
    pub name: String,
    pub node: Rc<Tree>,
    pub name_node: Rc<Tree>,
    pub global: bool,
    /// The source text of the value.
    pub value: String,
    /// It is from a directive, and holds until the next one with its name.
    pub(crate) by_directive: bool,
    /// [MF] The point of the registry (docs/unspecified-behaviour.md) for which a constant expression of level 78 has
    /// no value: `UDT047` for `NEXT` and `START OF` which count from a place no page tells, `UDT048` for `LENGTH OF` an
    /// item with `OCCURS`, `UDT059` for a logical operator beside another one with LEVEL78-PREC (see
    /// `constant_expressions::after_layout`).
    pub unknown: Option<&'static str>,
    /// [MF] Whether it is in [`Program::normal_order`].
    pub(crate) in_normal_order: bool,
}

#[derive(Clone, Debug)]
pub struct File {
    pub name: String,
    pub name_node: Rc<Tree>,
    /// The SELECT statement.
    pub select: Option<Rc<Tree>>,
    /// The FD, SD or XD entry.
    pub description: Option<Rc<Tree>>,
    pub is_sort_file: bool,
    pub global: bool,
    /// Its level 01 items, which share their storage.
    pub records: Vec<ItemId>,
    /// The first record in that storage: its own, or that of an earlier file with SAME RECORD AREA, or with SAME AREA where that does the
    /// same.
    pub first_record: Option<ItemId>,
    /// The first file which has its records in that storage.
    pub area: usize,
}

impl File {
    /// Whether ORGANIZATION is INDEXED or RELATIVE.
    pub fn is_keyed(&self) -> bool {
        let clause = self.select.as_ref().and_then(|s| s.child_named("organizationClause"));
        clause.is_some_and(|c| ["INDEXED", "RELATIVE"].iter().any(|w| text_of(&c).to_uppercase().ends_with(w)))
    }
}

/// A section or a paragraph.
#[derive(Clone, Debug)]
pub struct Procedure {
    pub name: String,
    pub node: Rc<Tree>,
    pub name_node: Rc<Tree>,
    pub is_section: bool,
    /// The section a paragraph is in.
    pub section: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct OtherName {
    pub name: String,
    pub name_node: Rc<Tree>,
    /// E.g. "mnemonic name".
    pub kind: &'static str,
    /// For the condition of a switch, the name of that, which can qualify it; for a split key, that of its file.
    pub switch: Option<String>,
    /// Whether the contained programs can use it.
    pub global: bool,
    /// For an entry of a report, where it is there.
    pub in_report: Option<InReport>,
}

/// Where a named entry of the REPORT SECTION is, by the places in [`Program::others`].
#[derive(Clone, Debug)]
pub struct InReport {
    /// The RD which it follows.
    pub report: usize,
    /// The named entries which contain it, innermost first.
    pub groups: Vec<usize>,
    /// Whether a statement or clause can name it, and so qualify it: a report group, which is an entry of level 01, or an item
    /// with SUM. The name of any other entry only qualifies those (HRLHLHRWRI0Q; X3.23-1985, XIII-22).
    pub is_named: bool,
}

/// Something with a name; indices into the vectors of [`Program`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Definition {
    Item(ItemId),
    Condition(usize),
    Index(usize),
    Constant(usize),
    File(usize),
    Procedure(usize),
    Other(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub program: ProgramId,
    pub definition: Definition,
}

/// A use of a name.
#[derive(Clone, Debug)]
pub struct Reference {
    /// Upper case, without qualifiers.
    pub name: String,
    pub qualifiers: Vec<String>,
    /// The name itself, without qualifiers and subscripts.
    pub node: Rc<Tree>,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Resolved(Target),
    /// Provided by the compiler, e.g. RETURN-CODE.
    BuiltIn,
    Ambiguous(Vec<Target>),
    Undefined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certainty {
    /// The program is wrong.
    Sure,
    /// It may be us: something was missing, or is not supported.
    Unsure,
    /// The program can be compiled, but has something which does not do
    /// anything, or may not do what it seems to: a lint, whose ID in [`Issue::id`]
    /// is one of [`remarks::ALL`] (docs/using/lint.md).
    Remark,
}

impl Certainty {
    pub fn is_remark(self) -> bool {
        matches!(self, Certainty::Remark)
    }
}

/// The IDs of the rules of the remarks, which the linter can turn off or make errors (docs/using/lint.md,
/// "The rules of check's remarks"). An ID is never changed nor used again.
pub mod remarks {
    /// A paragraph, section or statement which no path reaches.
    pub const NEVER_EXECUTED: &str = "lint.flow.never-executed";
    /// A value given to an item and never used after.
    pub const NEVER_USED: &str = "lint.data.never-used";
    /// An item used before any statement gives it a value.
    pub const USED_BEFORE_SET: &str = "lint.data.used-before-set";
    /// An item used, which nothing gives a value.
    pub const NEVER_SET: &str = "lint.data.never-set";
    /// A value of a condition name which its item cannot have.
    pub const IMPOSSIBLE_VALUE: &str = "lint.data.impossible-value";
    /// A comparison for equality with a literal which the item can never hold.
    pub const NEVER_EQUAL: &str = "lint.data.never-equal";
    /// A value which loses its sign, decimals, leading digits or characters where it goes.
    pub const TRUNCATED: &str = "lint.data.truncated";
    /// A value which is not a number, for a numeric item.
    pub const NOT_A_NUMBER: &str = "lint.data.not-a-number";
    /// An item of a table with fewer subscripts than it needs, which some compilers take as the first occurrence.
    pub const SUBSCRIPTS: &str = "lint.data.subscripts";
    /// A name which is not defined, after a condition on constants, which cobc only warns about.
    pub const UNDEFINED_AFTER_CONSTANT: &str = "lint.data.undefined-after-constant";
    /// A CALL whose programs are not all known.
    pub const UNKNOWN_PROGRAM: &str = "lint.call.unknown-program";
    /// A CALL or SET ... TO ENTRY of a routine of the library of the compiler which Cobaltite does not have (`cobaltite_rules::libraries`).
    pub const LIBRARY_ROUTINE: &str = "lint.call.library-routine";
    /// Arguments which may not fit the parameters of the program called, as far as is known.
    pub const ARGUMENTS: &str = "lint.call.arguments";
    /// What not all compilers can do: move, compare, calculate with or pass some kinds of data.
    pub const NOT_ALL_COMPILERS: &str = "lint.portability.not-all-compilers";
    /// What CICS passes in a COMMAREA, a container or the data of START, which may not fit.
    pub const COMMAREA: &str = "lint.cics.commarea";
    /// Symbols of EXEC ORACLE IFDEF and IFNDEF which nothing defines.
    pub const ORACLE_IFDEF: &str = "lint.sql.oracle-ifdef";
    /// Host tables and scalars together in VALUES, of which only the first element is used.
    pub const VALUES_FIRST_ELEMENT: &str = "lint.sql.values-first-element";
    /// Pro*COBOL: a literal in FOR, which one page calls illegal and others have in the syntax (10.2, 7-13, E-40).
    pub const FOR_LITERAL: &str = "lint.sql.for-literal";
    /// A wrong value of the last COBSQLTYPE of PREPROCESS(cobsql), for which COBSQL uses Oracle (CSQL-I-003).
    pub const COBSQL_TYPE: &str = "lint.sql.cobsql-type";
    /// A directive of cobol.dir which the compiler of the chosen level does not have, and goes on without.
    pub const COBOL_DIR_REJECTED: &str = "lint.portability.cobol-dir-rejected";
    /// A directive in $SET whose page does not let it be there, and which changes nothing that matters.
    pub const NOT_IN_SET: &str = "lint.portability.not-in-set";
    /// A word which only ASSIGN has and which is the name of the file, though it is a data item in other versions.
    pub const ASSIGNED_WORD: &str = "lint.portability.assigned-word";
    /// A group without subordinate items, which has length zero, with DIALECT"RM" (COBCH0217, COBCH0256).
    pub const EMPTY_GROUP: &str = "lint.data.empty-group";
    /// A data-name which is not defined and for which DIALECT"RM" assumes an item in the Working-Storage Section.
    pub const IMPLICIT_DATA_NAME: &str = "lint.names.implicit-data-name";
    /// A hexadecimal literal of Micro Focus with an odd number of digits, which has one zero before them (message 1080).
    pub const ODD_HEXADECIMAL: &str = "lint.data.odd-hexadecimal";
    /// An alphanumeric literal of Micro Focus without a character, which is one space (message 1010).
    pub const EMPTY_LITERAL: &str = "lint.data.empty-literal";

    /// CLOSE WITH NO REWIND of a line sequential file, which Micro Focus has for record sequential files only (HRLHLHPDF807).
    pub const CLOSE_NO_REWIND: &str = "lint.file.close-no-rewind";
    /// WRITE without ADVANCING in a record sequential file of Micro Focus which other WRITEs write with it (HRLHLHPDFC0E).
    pub const PLAIN_WRITE: &str = "lint.file.plain-write";
    /// Reference modification with numbers which go beyond the end of an item of LINKAGE, which Micro Focus lets a program do.
    pub const PART_BEYOND_ITEM: &str = "lint.data.part-beyond-item";

    pub const ALL: &[&str] = &[
        NEVER_EXECUTED,
        NEVER_USED,
        USED_BEFORE_SET,
        NEVER_SET,
        IMPOSSIBLE_VALUE,
        NEVER_EQUAL,
        TRUNCATED,
        NOT_A_NUMBER,
        SUBSCRIPTS,
        UNDEFINED_AFTER_CONSTANT,
        UNKNOWN_PROGRAM,
        ARGUMENTS,
        LIBRARY_ROUTINE,
        NOT_ALL_COMPILERS,
        COMMAREA,
        ORACLE_IFDEF,
        VALUES_FIRST_ELEMENT,
        FOR_LITERAL,
        COBSQL_TYPE,
        COBOL_DIR_REJECTED,
        NOT_IN_SET,
        ASSIGNED_WORD,
        EMPTY_GROUP,
        IMPLICIT_DATA_NAME,
        ODD_HEXADECIMAL,
        EMPTY_LITERAL,
        CLOSE_NO_REWIND,
        PLAIN_WRITE,
        PART_BEYOND_ITEM,
    ];
}

#[derive(Clone, Debug)]
pub struct Issue {
    /// See [`ids`]; for a remark, one of [`remarks::ALL`].
    pub id: &'static str,
    pub certainty: Certainty,
    pub text: String,
    pub node: Rc<Tree>,
}

impl Program {
    /// The library of run-time routines of its dialect.
    pub fn library(&self) -> Option<cobaltite_rules::libraries::Library> {
        self.settings.rules.library()
    }

    /// The name of a program or an entry point which a literal of this program gives, upper case, as a CALL finds it. `None`
    /// where it is not known.
    pub fn name_in_literal(&self, literal: &str) -> Option<String> {
        calls::name_in(self, literal)
    }

    /// The routine of the library which `call` names by `name`, which Cobaltite does not have, or which it executes
    /// ([`Program::executes_routine`]), and whether it is before a program of that name.
    pub fn library_routine(&self, call: &calls::Call, name: &str) -> Option<(&'static cobaltite_rules::libraries::Routine, bool)> {
        let written = calls::written_name(&call.text);
        let name = written.as_deref().filter(|w| w.eq_ignore_ascii_case(name)).unwrap_or(name);
        let executed = || cobaltite_rules::libraries::executed(self.library(), name).map(|e| &e.routine);
        let routine = cobaltite_rules::libraries::routine(self.library(), name).or_else(executed).filter(|_| !call.by_cics)?;
        Some((routine, cobaltite_rules::libraries::is_before_programs(self.library(), name)))
    }

    /// Whether the routine is executed for this CALL, or some functions of it: those of X"AF" by a literal.
    pub fn executes_routine(&self, call: &calls::Call, routine: &cobaltite_rules::libraries::Routine) -> bool {
        if cobaltite_rules::libraries::executed(Some(routine.library), routine.name).is_some() {
            return true;
        }
        call.text.contains(['"', '\'']) && cobaltite_rules::libraries::has_functions(routine.name)
    }

    /// The rules for the name in an ASSIGN clause: see [`Program::assigned`].
    pub fn rules_of_assigned(&self, name: &Rc<Tree>) -> &Rules {
        &self.settings_of_assigned(name).rules
    }

    /// The settings for the name, or the `diskClause`, in an ASSIGN clause: see [`Program::assigned`].
    pub fn settings_of_assigned(&self, node: &Rc<Tree>) -> &Settings {
        self.assigned.iter().find(|(n, _)| Rc::ptr_eq(n, node)).map_or(&self.settings, |(_, settings)| settings)
    }

    /// The settings where this SELECT begins, for the directives which count for single files: see [`Program::assigned`].
    pub fn settings_of_select(&self, select: &Rc<Tree>) -> &Settings {
        select.child_named("selectClause").map_or(&self.settings, |clause| self.settings_of_assigned(&clause))
    }

    /// [MF] The settings with which the statement or the description of data around this node is compiled, for the directives with
    /// "$SET: 任意" which change them within a program: APOST and QUOTE (HRCDRHCDIR19, HRCDRHCDIR5E), FP-ROUNDING (HRCDRHCDIR8R),
    /// ZEROLENGTHFALSE (HRCDRHCDIR7G), FILETYPE and IDXFORMAT (HRCDRHCDIR37, HRCDRHCDIR3N), REMAINDER and SWITCH-TYPE (HRCDRHCDIR96, HRCDRHCDIR6V), and the others which `counts_by_place` of
    /// cobaltite-rules names. A directive in a later $SET counts for
    /// what is compiled after that $SET (HHBUCHCOMP08 of Enterprise Developer 2.3).
    pub fn settings_at(&self, node: &Tree) -> &Settings {
        settings_around(&self.settings, &self.turned, node)
    }

    /// [MF] RDW (HRCDRHCDIR95), by the place of the FD: "$SET: 任意", see [`Program::settings_at`].
    pub fn has_record_words(&self, file: usize) -> bool {
        self.files[file].description.as_ref().map_or(&*self.settings, |d| self.settings_at(d)).record_words
    }

    /// All settings with which something of the program is compiled, see [`Program::settings_at`].
    pub fn all_settings(&self) -> impl Iterator<Item = &Settings> {
        std::iter::once(&*self.settings).chain(self.turned.values().map(|s| &**s))
    }

    /// An item's name with that of the items and the file containing it, for
    /// display: `A OF B OF C`.
    pub fn qualified_name(&self, item: ItemId) -> String {
        let mut out = self.items[item].name.clone().unwrap_or_else(|| "FILLER".into());
        for q in self.containers(item) {
            out.push_str(" OF ");
            out.push_str(q);
        }
        out
    }

    /// The names which can qualify an item, innermost first.
    pub(crate) fn containers(&self, item: ItemId) -> Vec<&str> {
        let mut out = Vec::new();
        let mut top = item;
        while let Some(p) = self.items[top].parent {
            out.extend(self.items[p].name.as_deref());
            top = p;
        }
        out.extend(self.items[top].file.map(|f| self.files[f].name.as_str()));
        // The records after a CD are for its area.
        if let Some(area) = self.items[top].redefines.filter(|_| self.items[top].section == Section::Communication) {
            out.extend(self.items[area].name.as_deref());
        }
        out
    }

    /// Whether an index is of each call: the table is in LOCAL-STORAGE (every program), in the WORKING-STORAGE of a Micro Focus
    /// method with OOCTRL(+W), which means LOCAL-STORAGE there, or in LINKAGE of a recursive program or a method. It is not for
    /// WORKING-STORAGE or a file, nor for LINKAGE of another program, nor for an index of an EXTERNAL record with EXTINDEX
    /// (HRLHLHPDF40F, ED 7.0 en; Enterprise COBOL 6.4 Language Reference, p. 203).
    pub fn index_is_of_each_call(&self, index: usize) -> bool {
        index_is_of_each_call(&self.items, &self.indexes, &self.settings, &self.node, self.is_recursive, index)
    }

    /// The level 01 or 77 item an item is in.
    pub fn record_of(&self, mut item: ItemId) -> ItemId {
        while let Some(p) = self.items[item].parent {
            item = p;
        }
        item
    }

    /// Whether a table with OCCURS UNBOUNDED is in an item, or is the item: all of its occurrences have no length which is known.
    pub fn is_unbounded(&self, item: ItemId) -> bool {
        self.items[item].occurs.is_some_and(|o| o.unbounded) || self.is_unbounded_group(item)
    }

    /// Whether a table with OCCURS UNBOUNDED is in an item: "an unbounded group is a group that contains at least one unbounded table"
    /// (HRLHLHPDF40F; Enterprise COBOL 6.5 Language Reference, p. 209).
    pub fn is_unbounded_group(&self, item: ItemId) -> bool {
        is_unbounded_group(&self.items, item)
    }

    /// Whether an item is an elementary number. The analysis and the lowering ask this alone. `PIC X(n)` with COMP-5 is a number
    /// by `types.comp-5-characters` (Micro Focus and GnuCOBOL; the latter not with a level 88), and COMP-X by `run.comp-5`
    /// (Micro Focus; not GnuCOBOL, whose COMP-X is refused).
    pub fn is_number(&self, item: ItemId) -> bool {
        let d = &self.items[item];
        if d.picture.as_ref().is_some_and(|p| p.category == crate::Category::Alphanumeric) {
            return match d.usage {
                Usage::NativeBinary => match self.settings.rules.comp_5_characters {
                    Some(cobaltite_rules::Comp5Characters::Number) => true,
                    Some(cobaltite_rules::Comp5Characters::NumberWithoutLevel88) => !d.has_conditions,
                    _ => false,
                },
                Usage::CompX => self.settings.rules.run.wraps_binaries == Some(true),
                _ => false,
            };
        }
        d.is_number(self.settings.rules.run.wraps_binaries == Some(true))
    }

    /// [GC] A `PIC X(n)` with COMP-5 which has a level 88 directly below it stays characters.
    pub fn stays_characters(&self, item: ItemId) -> bool {
        let d = &self.items[item];
        self.settings.rules.comp_5_characters == Some(cobaltite_rules::Comp5Characters::NumberWithoutLevel88)
            && d.has_conditions
            && d.usage == Usage::NativeBinary
            && d.picture.as_ref().is_some_and(|p| p.category == crate::Category::Alphanumeric)
    }

    /// The USAGE of an item for a message, as it is written at the item or at the nearest group which has one. Where the number of bytes of
    /// `BINARY (4)` counts and is not in that text, it stands behind it: `BINARY(4)`.
    pub fn usage_text(&self, item: ItemId) -> String {
        let clause = std::iter::successors(Some(item), |&i| self.items[i].parent).find_map(|i| self.items[i].node.child_named("usageClause"));
        let written = clause.and_then(|c| syntax::first_below(&c, "usageOperand")).map_or_else(|| user_functions::usage_text(&self.items[item].usage), |u| syntax::name_of(&u));
        // Only a word which takes a number of bytes has it added: not `COMP-1`, which RM/COBOL makes two bytes of.
        let takes_number = crate::storage::bytes_from_text(&format!("{written} (1)")).is_some();
        match self.items[item].usage_bytes.filter(|_| !written.contains('(') && takes_number) {
            Some(bytes) => format!("{written}({bytes})"),
            None => written,
        }
    }

    /// The most occurrences which an item has: with OCCURS UNBOUNDED those of its [`Layout`]. None without OCCURS.
    pub fn most_occurrences(&self, item: ItemId) -> Option<u64> {
        self.items[item].most_occurrences()
    }

    /// Whether an item is after a table with OCCURS UNBOUNDED, so that its [`Layout`] does not tell where it is.
    pub fn is_after_unbounded(&self, item: ItemId) -> bool {
        let Some(place) = self.items[item].layout else { return false };
        let record = self.record_of(item);
        let is_before = |t: ItemId| self.items[t].occurs.is_some_and(|o| o.unbounded) && self.items[t].layout.is_some_and(|l| l.offset + l.total() <= place.offset);
        (record..item).any(|t| is_before(t) && self.record_of(t) == record)
    }

    /// The bytes of all occurrences of an item at most, if there is a greatest number.
    pub fn greatest_length(&self, item: ItemId) -> Option<u64> {
        self.items[item].layout.filter(|_| !self.is_unbounded(item)).map(|l| l.total())
    }

    /// The area of a communication description, which is one of
    /// [`others`](Self::others): an item of level 01 with its fields.
    pub fn communication_area(&self, other: usize) -> Option<ItemId> {
        let name = &self.others[other].name_node;
        self.items.iter().position(|i| {
            i.section == Section::Communication && i.parent.is_none() && i.name_node.as_ref().is_some_and(|n| Rc::ptr_eq(n, name))
        })
    }

    /// The item a definition belongs to.
    pub(crate) fn item_of(&self, definition: Definition) -> Option<ItemId> {
        match definition {
            Definition::Item(i) => Some(i),
            Definition::Condition(i) => Some(self.conditions[i].item),
            Definition::Index(i) => Some(self.indexes[i].item),
            _ => None,
        }
    }

    /// Whether the contained programs can use it.
    pub(crate) fn is_global(&self, definition: Definition) -> bool {
        match definition {
            Definition::Procedure(_) => false,
            Definition::Other(i) => self.others[i].global,
            _ if self.is_object => true,
            Definition::File(i) => self.files[i].global,
            Definition::Constant(i) => self.constants[i].global,
            _ => self.item_of(definition).is_some_and(|i| {
                let record = &self.items[self.record_of(i)];
                record.global || record.file.is_some_and(|f| self.files[f].global)
            }),
        }
    }

    /// Whether it is in a TYPEDEF. The statements cannot name such items, only
    /// their copies where the type is used.
    pub fn is_in_type(&self, item: ItemId) -> bool {
        let record = self.record_of(item);
        record != item && self.items[record].is_type()
    }

    /// All items for display, each with its nesting depth: records in source
    /// order, the items of a group below it, and a record's level 66 items
    /// after the others.
    pub fn outline(&self) -> Vec<(ItemId, usize)> {
        fn add(p: &Program, id: ItemId, depth: usize, out: &mut Vec<(ItemId, usize)>) {
            out.push((id, depth));
            for &c in &p.items[id].children {
                add(p, c, depth + 1, out);
            }
        }
        let mut renaming: HashMap<ItemId, Vec<ItemId>> = HashMap::new();
        for (i, _) in self.items.iter().enumerate().filter(|(_, x)| x.level == 66 && x.parent.is_some()) {
            renaming.entry(self.record_of(i)).or_default().push(i);
        }
        let mut out = Vec::new();
        for (id, _) in self.items.iter().enumerate().filter(|(_, x)| x.parent.is_none()) {
            add(self, id, 0, &mut out);
            out.extend(renaming.remove(&id).unwrap_or_default().into_iter().map(|i| (i, 1)));
        }
        out
    }

    /// The source text of the clauses which shape an item's storage, and for
    /// a record, the file it belongs to.
    pub fn clauses(&self, item: ItemId) -> String {
        const CLAUSES: [&str; 10] = [
            "redefinesClause",
            "renamesClause",
            "typedefClause",
            "typeNameTypeClause",
            "sameAsClause",
            "pictureClause",
            "usageClause",
            "signClause",
            "synchronizedClause",
            "occursClause",
        ];
        let item = &self.items[item];
        // What a precompiler makes out of a clause has no entry to read, nor have
        // the fields of a CD.
        let is_field = item.section == Section::Communication && !item.node.has_child("levelNumber");
        if let (true, Some(p)) = (is_field || matches!(item.node.name(), Some("pictureClause" | "usageClause")), &item.picture) {
            let usage = match item.usage {
                Usage::Binary => " COMP",
                Usage::NativeBinary => " COMP-5",
                Usage::Display1 => " DISPLAY-1",
                _ => "",
            };
            return format!("PIC {}{usage}", p.text);
        }
        let mut out: Vec<String> =
            CLAUSES.iter().filter_map(|c| item.node.child_named(c)).map(|c| text_of(&c)).collect();
        if item.parent.is_none() {
            out.extend(item.file.map(|f| format!("in file {}", self.files[f].name)));
        }
        out.join(" ")
    }

    pub fn name_node(&self, definition: Definition) -> Option<&Rc<Tree>> {
        match definition {
            Definition::Item(i) => self.items[i].name_node.as_ref(),
            Definition::Condition(i) => Some(&self.conditions[i].name_node),
            Definition::Index(i) => Some(&self.indexes[i].name_node),
            Definition::Constant(i) => Some(&self.constants[i].name_node),
            Definition::File(i) => Some(&self.files[i].name_node),
            Definition::Procedure(i) => Some(&self.procedures[i].name_node),
            Definition::Other(i) => Some(&self.others[i].name_node),
        }
    }

    /// Marks what is not the same in `other`, which was made of the same tree.
    fn doubt(&mut self, other: &Program) {
        for (i, item) in self.items.iter_mut().enumerate() {
            if let Some(l) = &mut item.layout {
                l.assumed |= other.items.get(i).and_then(|o| o.layout) != Some(*l);
            }
        }
        for (c, o) in self.calls.iter_mut().zip(&other.calls) {
            for (a, o) in c.arguments.iter_mut().flatten().zip(o.arguments.iter().flatten()) {
                a.assumed = (a.size, a.room, a.number) != (o.size, o.room, o.number);
            }
        }
        for (e, o) in self.entries.iter_mut().zip(&other.entries) {
            for (p, o) in e.parameters.iter_mut().flatten().zip(o.parameters.iter().flatten()) {
                p.assumed = (p.size, p.number) != (o.size, o.number);
            }
        }
        let sure = |i: &&Issue| i.certainty == Certainty::Sure;
        let others: HashSet<(*const Tree, &str)> = other.issues.iter().filter(sure).map(|i| (Rc::as_ptr(&i.node), i.text.as_str())).collect();
        // BLANK WHEN ZERO is wrong with and without such a rule: without the picture by VALUE the item has none at all.
        for i in self.issues.iter_mut().filter(|i| i.certainty == Certainty::Sure && i.id != ids::DATA_BLANK_WHEN_ZERO) {
            if !others.contains(&(Rc::as_ptr(&i.node), i.text.as_str())) {
                i.certainty = Certainty::Unsure;
                i.text.push_str(" (if rules hold which are only assumed)");
            }
        }
    }

    pub(crate) fn issue(&mut self, certainty: Certainty, id: &'static str, node: &Rc<Tree>, text: String) {
        self.issues.push(Issue { id, certainty, text, node: node.clone() });
    }
}

/// Builds the model for a syntax tree (that of a compilation group, or any
/// tree with `sourceUnit` nodes in it).
pub fn analyze(tree: &Rc<Tree>, options: Options) -> Model {
    let mut model = analyze_by(tree, &options);
    // What is different without the rules which are only assumed is not certain. When none of
    // them can change the analysis, there is nothing to compare with.
    if options.rules.analysis_uncertain() {
        if let Some(rules) = options.rules.without_assumed() {
            let without = analyze_by(tree, &Options { rules: Arc::new(rules), ..options });
            model.programs.iter_mut().zip(&without.programs).for_each(|(p, w)| p.doubt(w));
        }
    }
    model
}

/// The ENVIRONMENT DIVISION and the file and sort description entries end with a recovery which skips
/// what the grammar does not know ([`crate::water`]): that is an error, in every dialect.
fn skipped_clauses(tree: &Rc<Tree>, model: &mut Model) {
    for s in crate::water::skipped(tree) {
        let mut up = Some(s.at.clone());
        while let Some(node) = up {
            if let Some(p) = model.programs.iter_mut().find(|p| Rc::ptr_eq(&p.node, &node)) {
                // The heading of the unit, which is told with its cause (source_units).
                if !source_units::is_own_heading(p, &s.text) {
                    p.issue(Certainty::Sure, ids::SYNTAX_SKIPPED, &s.at, format!("{} is not known in {}: the grammar skips it", s.text, s.place));
                }
                break;
            }
            up = node.parent();
        }
    }
}

fn is_data_entry(node: &Tree) -> bool {
    node.is_node_named("dataDescriptionEntry") || node.is_node_named("constantEntry")
}

/// The data description or constant entry which has the node, or is it.
pub(crate) fn data_entry(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    std::iter::successors(Some(node.clone()), |n| n.parent()).find(|n| is_data_entry(n))
}

/// Text of data entries which the grammar skipped, in the words and at the place of the lowering, once for each place of a source: a
/// copybook copied twice has it twice (design/program-structure.md, "Text skipped in a data entry"). [`settle_skipped_entries`] tells which
/// are certain.
fn skipped_entries(tree: &Rc<Tree>, model: &mut Model) {
    let mut told = HashSet::new();
    for n in syntax::not_understood(tree).into_iter().filter(|n| data_entry(&n.within).is_some()) {
        let owner = std::iter::successors(Some(n.within.clone()), |n| n.parent()).find_map(|n| model.programs.iter().position(|p| Rc::ptr_eq(&p.node, &n)));
        let Some(owner) = owner else { continue };
        let text = format!("not understood: {}{}", n.text(), n.advice());
        let start = n.tokens[0].start();
        if told.insert((start.resource().cloned(), start.linenumber, start.column(), text.clone())) {
            let at = n.within.find(&n.tokens[0]).expect("the skipped text is in the node which has it");
            model.programs[owner].issue(Certainty::Sure, ids::SYNTAX_NOT_UNDERSTOOD, &at, text);
        }
    }
}

/// Leaves an error of [`skipped_entries`] certain only where nothing was reported up to the end of its entry, of whatever kind: the entry of the
/// program could be another (HRLHLHCOMP02, HRLHLHCOMP03). Once all is reported.
fn settle_skipped_entries(tree: &Rc<Tree>, model: &mut Model, options: &Options) {
    if !model.programs.iter().any(|p| p.issues.iter().any(|i| i.id == ids::SYNTAX_NOT_UNDERSTOOD)) {
        return;
    }
    let order = Order::of(tree, model, options);
    for i in model.programs.iter_mut().flat_map(|p| &mut p.issues).filter(|i| i.id == ids::SYNTAX_NOT_UNDERSTOOD) {
        if !data_entry(&i.node).is_some_and(|entry| order.is_certain(&entry)) {
            i.certainty = Certainty::Unsure;
        }
    }
}

/// The data entries of a source, and what its reading reported, by the number of tokens before them.
#[derive(Default)]
struct Order {
    tokens: usize,
    /// The first token of each entry, and the one behind its last.
    entries: HashMap<*const Tree, (usize, usize)>,
    /// The first place which was reported, or has a statement which was not done.
    first_not_done: Option<usize>,
    /// Tokens whose own text is not known here.
    unknown: Vec<usize>,
    /// What the options and directives report: the directive, or the tree for those from outside the source.
    reported: HashSet<*const Tree>,
    /// Where the lines of a file do not end alike.
    lines: HashSet<SourceLine>,
    /// The first token of the first statement which the grammar left as words.
    left: Option<TokenRef>,
}

impl Order {
    fn of(tree: &Rc<Tree>, model: &Model, options: &Options) -> Order {
        // What is refused is an issue by now, as `Program::refused` becomes one.
        let is_of_reading = |node: &&Rc<Tree>| node.is_node_named("directive") || Rc::ptr_eq(node, tree);
        // The compiler goes on without a directive of cobol.dir which it rejects (HHBUCHCOMP09), so it reads the same text.
        let counts = |i: &&Issue| i.id != remarks::COBOL_DIR_REJECTED;
        let reported = model.programs.iter().flat_map(|p| p.issues.iter().filter(counts).map(|i| &i.node)).filter(is_of_reading);
        let endings = line_endings::decide(&model.source_bytes, &options.rules, names_terminal_format(tree, &options.directives));
        let places = endings.refused.iter().map(|(at, _)| at).chain(endings.accepted.iter().map(|(_, at)| at)).chain(endings.warnings.iter().map(|(at, _)| at));
        let lines = places.map(|at| (at.file.as_deref().map(str::to_string), at.line)).collect();
        // The items of SQLCA and SQLDA are known without their file.
        let left = left_as_words(tree).into_iter().find(|l| l.kind != LeftKind::Include || !is_sql_area(&l.name)).map(|l| l.start);
        let mut order = Order { reported: reported.map(Rc::as_ptr).collect(), lines, left, ..Order::default() };
        order.walk(tree);
        order
    }

    /// Whether the text of the entry is that of the program: up to its end nothing was reported, and each of its tokens is known.
    fn is_certain(&self, entry: &Rc<Tree>) -> bool {
        let (start, end) = self.entries[&Rc::as_ptr(entry)];
        self.first_not_done.is_none_or(|first| end <= first) && !self.unknown.iter().any(|at| (start..end).contains(at))
    }

    fn token(&mut self, node: &Tree, t: &TokenRef) {
        let has_other_end = self.lines.iter().any(|(file, line)| *line == t.start().linenumber && file.as_deref() == t.start().resource_name());
        if node.is_reported() || has_other_end || self.left.as_ref().is_some_and(|left| Rc::ptr_eq(left, t)) {
            self.first_not_done.get_or_insert(self.tokens);
        }
        // A byte which is no character of the encoding is read as U+FFFD.
        if syntax::counts(t) && t.text().contains('\u{FFFD}') {
            self.unknown.push(self.tokens);
        }
        self.tokens += 1;
    }

    fn walk(&mut self, node: &Rc<Tree>) {
        if let Some(t) = node.token() {
            return self.token(node, t);
        }
        if self.reported.contains(&Rc::as_ptr(node)) || is_left(node) || is_include(node) {
            self.first_not_done.get_or_insert(self.tokens);
        }
        let start = self.tokens;
        for c in node.children() {
            self.walk(&c);
        }
        if is_data_entry(node) {
            self.entries.insert(Rc::as_ptr(node), (start, self.tokens));
        }
    }
}

/// [MF] The values of the constants of the programs around one which it can use, the nearest first (HRLHLHCLANU909).
fn constants_around(programs: &[Program], id: ProgramId) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if programs[id].constants.is_empty() || !programs[id].settings.rules.forbids_constants_which_change() {
        return out;
    }
    for p in std::iter::successors(programs[id].parent, |&i| programs[i].parent).map(|i| &programs[i]) {
        for c in p.constants.iter().rev().filter(|c| c.global || p.is_object) {
            out.entry(c.name.clone()).or_insert_with(|| c.value.clone());
        }
    }
    out
}

fn analyze_by(tree: &Rc<Tree>, options: &Options) -> Model {
    class_body::to_class_object_paragraphs(tree);
    let mut model = Model { tree: Some(tree.clone()), ..Model::default() };
    model.hirdb = options.hirdb;
    model.db2 = options.db2;
    model.pro_cobol = options.pro_cobol;
    model.open_esql = options.open_esql;
    model.oracle = options.oracle;
    model.source_bytes = options.source_bytes.clone();
    model.directives = options.directives.clone();
    build::programs(tree, &mut model, &options.rules, &options.directives, options.byte_order_mark, options.encoding.as_deref());
    table_elements::to_elements(&model);
    pointer_coercion::to_coercions(&model);
    user_functions::names(&mut model);
    skipped_clauses(tree, &mut model);
    skipped_entries(tree, &mut model);
    cobsql::refuse(&mut model, tree, &options.directives);
    let mut areas_comp5 = Vec::new();
    if options.pro_cobol {
        model.copies = pro_cobol::SourceStatements::of(tree);
        pro_cobol::included_areas(&mut model, &options.oracle);
        areas_comp5 = pro_cobol::native_binaries(&mut model, &options.oracle);
    }
    for id in 0..model.programs.len() {
        // The programs around come before, so what their constants measure is known.
        let around = constants_around(&model.programs, id);
        let p = &mut model.programs[id];
        layout::compute(p, &p.settings.clone().rules);
        number_clauses::check(p);
        p.tell_untold_addresses();
        boolean_tables::check(p, &p.settings.clone().rules);
        constant_expressions::after_layout(p, &|name| around.get(name).cloned());
        constant_expressions::refuse_in_data(p);
        constant_expressions::refuse_wrong_date(p);
        constant_expressions::refuse_signs_as_operators(p);
        forbidden::check(p);
    }
    resolve::references(&mut model, options);
    count_items::check(&mut model);
    xml_syntax::check(&mut model, tree);
    forbidden::names_before_their_entries(&mut model);
    invoked::check(&mut model);
    prototypes::check(&mut model);
    user_functions::check(&mut model, options);
    user_functions::check_programs(&mut model);
    address_size::tell_return_code_digits(&mut model);
    // Pro*COBOL: WHENEVER holds to the end of the source file, across program units (G 8-15, E-69).
    let whenevers = options.pro_cobol.then(|| pro_cobol::whenevers(tree));
    for (id, p) in model.programs.iter_mut().enumerate() {
        flow::analyze(p, id, whenevers.as_ref());
        sort_places::check(p);
        p.check_file_ids();
    }
    if let Some(all) = &whenevers {
        pro_cobol::check_whenever_targets(&mut model, all);
    }
    for id in 0..model.programs.len() {
        model.programs[id].calls = calls::find(&model, id, options);
    }
    prototypes::check_definitions(&mut model);
    if options.pro_cobol {
        pro_cobol::check_declare_sections(&mut model, &options.oracle);
        pro_cobol::refuse_bytes_of_areas(&mut model, &areas_comp5);
        pro_cobol::refuse_host_variables_in_copybooks(&mut model);
        pro_cobol::refuse_justified_host_variables(&mut model, &options.oracle);
        pro_cobol::refuse_q_quotes(&mut model);
        pro_cobol::warn_of_mixed_values(&mut model);
        pro_cobol::warn_of_literals_in_for(&mut model, options.oracle.release);
    }
    forbidden::mark_constants(&mut model);
    uses::analyze(&mut model, options);
    forbidden::check_uses(&mut model);
    overlaps::check(&mut model);
    for id in 0..model.programs.len() {
        model.programs[id].addressed = calls::addressed(&model, id);
    }
    sqlca::warn_of_copies(&mut model, options.hirdb);
    for id in 0..model.programs.len() {
        calls::check_data_lengths(&mut model, id);
    }
    types::check(&mut model);
    no_rewind::remark(&mut model);
    plain_write::remark(&mut model);
    for p in &mut model.programs {
        p.remark_assigned_words();
        calls::check_literals(p, &p.settings.clone().rules);
        for (node, why) in p.refused.clone() {
            // The refusal of a point of behaviour no manual settles, whose code its text names (as INVOKED in a call
            // prototype, UCA017): an error, as `run` refuses the program for it; the rest is not supported, or not told.
            let certainty = if cobaltite_rules::unspecified::registry().named_in(&why).is_some() { Certainty::Sure } else { Certainty::Unsure };
            p.issue(certainty, ids::UNSUPPORTED, &node, why);
        }
    }
    source_units::check(&mut model);
    number_signs::check(&mut model, tree);
    settle_skipped_entries(tree, &mut model, options);
    model
}
