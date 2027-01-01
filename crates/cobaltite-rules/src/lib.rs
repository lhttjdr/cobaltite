//! What compilers do differently with the same program, as files.
//!
//! A rule file says how one environment behaves: a compiler with its options.
//! It can extend others, and then only has what is different. The built-in
//! dialects are such files as well, in `rules`. See `docs/execution/semantic-rules.md`.
//!
//! What no file says is `None` here: not known, and never guessed.

pub mod cobsql;
mod common_directives;
pub mod device_names;
pub mod directive_files;
pub mod directive_sets;
pub mod directives;
mod file;
pub mod intrinsics;
mod kinds;
mod layers;
pub mod libraries;
pub mod of_dialect;
pub mod options;
pub mod oracle;
pub mod oracle_config;
pub mod pro_cobol_text;
pub use cobaltite_core::password;
pub mod probe;
pub mod releases;
mod run;
pub mod run_time_files;
pub mod unspecified;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};

pub use file::{check_format, files_read, line_at, Evidence, Known, Problem, RuleError, FORMAT};
pub use kinds::{ItemKind, Pairs};
pub use layers::{has_releases, Has, Layers, Named, OfDirective, Origin};
pub use run::{not_yet, point_of, Decided, NOT_YET, FILE_RULES, IntoWithVarying, POINTS, AbbreviatedNot, AdvancingNames, ByValue, DivisionByZero, FirstValue, InitializeDepending, InvalidZoned, ZonedMoves, MissingForUpdate, NotAlone, Objects, OccursCount, PerformsLeft, Pointed, Pointers, Precision, ProgramNames, RecordHeader, RecordLengths, Recursion, Remainder, RestOfArea, ReturnCode, Run, Reports, RunRules, SameArea, Screens, Shown, SignOfZero, SizeErrors, Surroundings, VariableContents, NumvalFSign, FractionalPosition, NumvalComma, StringOperands, UnstringItems};

/// Which rule on BLANK WHEN ZERO, see [`Rules::page_of_blank_when_zero`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlankWhenZero {
    /// It is for an elementary item, numeric or numeric-edited, of USAGE DISPLAY.
    Clause,
    /// It is not for a picture with S.
    Sign,
    /// S is no symbol of the picture of a numeric-edited item, with or without the clause.
    EditedSign,
}

/// How a compiler behaves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rules {
    pub name: String,
    /// The dialect whose syntax it has, as the grammars name them: `MF:LEVEL-12`.
    pub syntax: Option<String>,
    /// The release which a rule file of a user adds (`[release]`), as `VC-2.3-U2-OURS`, where these rules are for one: `syntax`
    /// then names the release of `releases/*.toml` from which it comes.
    pub own_release: Option<String>,
    /// The dialect by which the source is read, where it is another one than that of `syntax`, as with `--dialect iso:2002 --rules IBM`
    /// ([`Rules::with_syntax`]).
    pub read_as: Option<String>,
    /// The dialect of the source, as `ACU`, where nobody named the rules and there are none for it, so that these of another
    /// compiler stand in for it in what only reads a program. The library is then that of the dialect ([`Rules::library`]).
    pub stands_in_for: Option<String>,
    /// What the rule files say by release, from which the values here were made.
    pub layers: Arc<Layers>,
    /// The operating system the programs were compiled and executed on, where a compiler has other
    /// defaults for each, as Micro Focus has for DBCS (HRCDRHCDIR2I) and EOF-1A (GUID-F58A04C3).
    /// `None`: not known, and what depends on it is refused. No rules here tell it: it is the
    /// user's.
    pub platform: Option<Platform>,
    pub storage: Storage,
    /// The most characters of a user-defined word, which is wrong if longer. For Micro Focus see
    /// IDENTIFIERLEN in [`Settings`](crate::options::Settings).
    pub name_length: Option<usize>,
    /// ASSIGN TO can have the name of an item with the file's name in it.
    /// Otherwise such a name is only for the operating system.
    pub assign_to_items: Option<bool>,
    /// A name in ASSIGN TO or VALUE OF FILE-ID which is not declared is made an
    /// item.
    pub assign_defines_items: Option<bool>,
    /// The device words of RM/COBOL in ASSIGN, see [`AssignDevices`].
    pub assign_devices: Option<AssignDevices>,
    /// The data-names of some clauses which the compiler assumes, see [`ImplicitItems`].
    pub implicit_items: Option<ImplicitItems>,
    /// The key names of RECORD KEY, ALTERNATE RECORD KEY, READ and START have the file-name as their last qualifier
    /// where the program does not write it.
    pub keys_qualified_by_file: Option<bool>,
    /// RENAMES can have the name of the whole record.
    pub rename_records: Option<bool>,
    /// How words are reserved where it differs from what the syntax has, as the options
    /// `-freserved` and `-fnot-reserved` of cobc make it. By the word, in upper case. Each
    /// word is a rule of its own.
    pub words: BTreeMap<String, Word>,
    /// The list of reserved words of cobc which the option `-freserved-words` names, one of
    /// [`RESERVED_WORD_LISTS`]. The words above are changed after it.
    pub reserved_words: Option<&'static str>,
    /// A name which is not defined only gets a warning after a condition on constants, as
    /// with cobc 3.2: see `never.rs` in cobaltite-semantics.
    pub warns_after_constant_conditions: Option<bool>,
    pub provided: Provided,
    /// An item with TYPE or SAME AS can also have clauses which describe its
    /// storage, such as PICTURE, and items in it.
    pub add_to_types: Option<bool>,
    /// TYPEDEF and USAGE with the name of a type are as the manual of Micro Focus has them
    /// (HRLHLHPDF40P and HRLHLHPDF40Q of Visual COBOL 11.0), which is not as GnuCOBOL has them.
    pub micro_focus_types: Option<bool>,
    /// COMPUTE can set and change addresses.
    pub compute_addresses: Option<bool>,
    /// How numeric literals are passed to programs.
    pub numeric_arguments: Option<NumericArguments>,
    /// What CALL does with the figurative constant NULL as an argument.
    pub null_arguments: Option<NullArguments>,
    /// What can be moved to what.
    pub moves: Pairs,
    /// What can be compared. The order of the two does not matter.
    pub comparisons: Pairs,
    /// Number literals with decimals can be moved to characters.
    pub move_decimal_literals: Option<bool>,
    pub move_spaces_to_edited: Option<bool>,
    /// `PIC X(n)` with COMP-5 is a number: never (`text`), always (`number`, Micro Focus), or but for an item with a level 88
    /// (`number-without-level-88`, GnuCOBOL).
    pub comp_5_characters: Option<Comp5Characters>,
    /// The VALUE of a numeric-edited item can be a number.
    pub numbers_for_edited: Option<bool>,
    /// Such a VALUE is as if the number were moved, and has no sign.
    pub moved_edited_values: Option<bool>,
    /// A text literal, and ALL with one, are unsigned integers where they are moved to a number. What is no integer, and an
    /// edited item whose characters do not fit its picture, give zero.
    pub texts_as_integers: Option<bool>,
    /// STRING takes binary, packed and floating point items.
    pub string_computational: Option<bool>,
    /// What AND, OR and the like do in the expression of a level 78 constant.
    /// Those expressions are of integers and taken from left to right; without
    /// this rule none is worked out.
    pub constant_logic: Option<ConstantLogic>,
    /// `**`, `B-AND`, `B-OR` and `B-XOR` are operators of the expression of a level 78 constant.
    pub constant_powers_and_bits: Option<bool>,
    /// `%377` is an octal literal of HP COBOL, the number 255, as with the option
    /// `-fhp-octal-literals` of cobc.
    pub hp_octal_literals: Option<bool>,
    /// A hexadecimal literal of characters can have an odd number of digits, as `X"0"`: one zero is taken before them.
    pub odd_hexadecimal_digits: Option<bool>,
    /// An alphanumeric literal without a character, `""`, is one space.
    pub empty_literal_is_space: Option<bool>,
    /// STOP RUN takes an integer literal or an integer item of USAGE DISPLAY, which it stores in RETURN-CODE. RM and
    /// RM"ANSI" of Micro Focus, which take an integer item of any usage, are in [`Settings`](crate::options::Settings).
    pub stop_run_number: Option<bool>,
    /// What a subscript which is an arithmetic expression can have in it.
    pub computed_subscripts: Option<ComputedSubscripts>,
    /// SORT of a table which is in another one and has no subscripts sorts the occurrence which the indexes of the tables around it
    /// have. Otherwise the subscripts have to be written.
    pub sort_table_by_indexes: Option<bool>,
    /// SORT and MERGE of files cannot be in the declaratives nor in a procedure of a SORT or MERGE, and MERGE names a file once.
    pub restricts_sort_places: Option<bool>,
    /// What the registers SORT-CONTROL, SORT-CORE-SIZE, SORT-FILE-SIZE, SORT-MESSAGE and SORT-MODE-SIZE are. Without this rule it is not
    /// known what sets and reads them.
    pub sort_registers: Option<SortRegisters>,
    /// How long a group with OCCURS UNBOUNDED and the number of its occurrences in it is where it receives something.
    pub unbounded_receiver: Option<UnboundedReceiver>,
    /// There is OCCURS UNBOUNDED.
    pub has_occurs_unbounded: Option<bool>,
    /// A group with OCCURS UNBOUNDED can be the argument of BYTE-LENGTH too, not only of LENGTH.
    pub byte_length_takes_unbounded: Option<bool>,
    /// LENGTH OF an element of a table needs no subscripts, and is the length of one occurrence.
    pub length_of_element_alone: Option<bool>,
    /// The subscripts of an item are checked together: the place has to be within the table, not each subscript within its own limit.
    pub composite_subscripts: Option<bool>,
    /// INITIALIZE takes the phrases FILLER, VALUE and DEFAULT.
    pub initialize_phrases: Option<bool>,
    /// Whether INSPECT has TRAILING, and in which form.
    pub inspect_trailing: Option<InspectTrailing>,
    /// A sign with its digits right after it, which follows an operand in the VALUE of a level 78, as in `10 -1`, is a second number.
    /// Otherwise it is an operator there.
    pub constant_signs_are_numbers: Option<bool>,
    /// COLLATING SEQUENCE of SORT and MERGE takes an alphabet which IS EBCDIC.
    pub sort_by_ebcdic_alphabet: Option<bool>,
    /// The REPOSITORY paragraph lets the word FUNCTION be left out before the intrinsic functions which it names, and the program cannot give
    /// its own names those of them.
    pub functions_by_repository: Option<bool>,
    /// A program can be without a Procedure Division, and does nothing then.
    pub optional_procedure_division: Option<bool>,
    /// The first program of a file has the name of the file if it has no PROGRAM-ID.
    pub programs_named_by_file: Option<bool>,
    /// VALUE takes FROM and TO, with literals for the elements of a table.
    pub table_values: Option<bool>,
    /// An item in a group with COMP or COMP-3, or an edited one with COMP-5, whose picture is no number is DISPLAY.
    pub texts_in_binary_groups: Option<bool>,
    /// A level 66 can rename another one before it.
    pub renames_of_renames: Option<bool>,
    pub run: Run,
    /// What was read for each rule which has a value, by its key.
    pub known: BTreeMap<String, Known>,
    /// The policy of the user for behaviour no manual settles (docs/unspecified-behaviour.md): not
    /// a rule of a rule file, but carried here so that every place which has the rules can ask
    /// [`unspecified::Registry::decide`] with it.
    pub unspecified: unspecified::Policy,
}

/// The lists of reserved words which `-freserved-words` of cobc 3.2 takes. `default` is the
/// list without the option.
pub const RESERVED_WORD_LISTS: [&str; 12] =
    ["default", "acu", "bs2000", "cobol2002", "cobol2014", "cobol85", "gcos", "ibm", "mf", "mvs", "realia", "rm"];

/// Names which nobody declares, beside those which all compilers have. In upper
/// case.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Provided {
    /// Special registers.
    pub registers: Vec<String>,
    /// Those of which each file has one: `FH--FCD OF file`.
    pub file_registers: Vec<String>,
    /// For DISPLAY UPON and ACCEPT FROM.
    pub devices: Vec<String>,
    /// For CALL, before the name of the program.
    pub call_conventions: Vec<String>,
    pub alphabets: Vec<String>,
    /// Intrinsic functions whose names do not need the word FUNCTION, as with the option
    /// `-fintrinsics` of cobc. `ALL` stands for all of them. Such a name is the function even
    /// where an item has it.
    pub intrinsics: Vec<String>,
}

impl Provided {
    /// The name of this intrinsic function does not need the word FUNCTION.
    pub fn is_intrinsic_without_function(&self, name: &str) -> bool {
        is_intrinsic(name) && self.intrinsics.iter().any(|n| n == "ALL" || n == name)
    }
}

/// The intrinsic functions: those of ISO 2023, IBM Enterprise COBOL 6.4 and GnuCOBOL 3.2.
/// Any other function belongs to the user.
const INTRINSIC: &[&str] = &[
    "ABS", "ACOS", "ANNUITY", "ASIN", "ATAN", "BASECONVERT", "BIT-OF", "BIT-TO-CHAR", "BOOLEAN-OF-INTEGER",
    "BYTE-LENGTH", "CHAR", "CHAR-NATIONAL", "COMBINED-DATETIME", "COMPILED-INFO", "CONCAT", "CONCATENATE",
    "CONTENT-LENGTH", "CONTENT-OF", "CONVERT", "COS", "CURRENCY-SYMBOL", "CURRENT-DATE", "DATE-OF-INTEGER",
    "DATE-TO-YYYYMMDD", "DAY-OF-INTEGER", "DAY-TO-YYYYDDD", "DISPLAY-OF", "E", "EXCEPTION-FILE",
    "EXCEPTION-FILE-N", "EXCEPTION-LOCATION", "EXCEPTION-LOCATION-N", "EXCEPTION-STATEMENT", "EXCEPTION-STATUS",
    "EXP", "EXP10", "FACTORIAL", "FIND-STRING", "FORMATTED-CURRENT-DATE", "FORMATTED-DATE", "FORMATTED-DATETIME",
    "FORMATTED-TIME", "FRACTION-PART", "HEX-OF", "HEX-TO-CHAR", "HIGHEST-ALGEBRAIC", "INTEGER",
    "INTEGER-OF-BOOLEAN", "INTEGER-OF-DATE", "INTEGER-OF-DAY", "INTEGER-OF-FORMATTED-DATE", "INTEGER-PART",
    "LENGTH", "LENGTH-AN", "LOCALE-COMPARE", "LOCALE-DATE", "LOCALE-TIME", "LOCALE-TIME-FROM-SECONDS",
    "LOCALE-TIME-FROM-SECS", "LOG", "LOG10", "LOWER-CASE", "LOWEST-ALGEBRAIC", "MAX", "MEAN", "MEDIAN",
    "MIDRANGE", "MIN", "MOD", "MODULE-CALLER-ID", "MODULE-DATE", "MODULE-FORMATTED-DATE", "MODULE-ID",
    "MODULE-NAME", "MODULE-PATH", "MODULE-SOURCE", "MODULE-TIME", "MONETARY-DECIMAL-POINT",
    "MONETARY-THOUSANDS-SEPARATOR", "NATIONAL-OF", "NUMERIC-DECIMAL-POINT", "NUMERIC-THOUSANDS-SEPARATOR",
    "NUMVAL", "NUMVAL-C", "NUMVAL-F", "ORD", "ORD-MAX", "ORD-MIN", "PI", "PRESENT-VALUE", "RANDOM", "RANGE",
    "REM", "REVERSE", "SECONDS-FROM-FORMATTED-TIME", "SECONDS-PAST-MIDNIGHT", "SIGN", "SIN", "SQRT",
    "STANDARD-COMPARE", "STANDARD-DEVIATION", "STORED-CHAR-LENGTH", "SUBSTITUTE", "SUBSTITUTE-CASE", "SUM",
    "TAN", "TEST-DATE-YYYYMMDD", "TEST-DAY-YYYYDDD", "TEST-FORMATTED-DATETIME", "TEST-NUMVAL", "TEST-NUMVAL-C",
    "TEST-NUMVAL-F", "TRIM", "ULENGTH", "UPOS", "UPPER-CASE", "USUBSTR", "USUPPLEMENTARY", "UUID4", "UVALID",
    "UWIDTH", "VARIANCE", "WHEN-COMPILED", "YEAR-TO-YYYY",
];

/// The external name in an assignment-name which is a word, for IBM: what comes after the last hyphen, as
/// `label-` and the organization `S-` or `AS-` come before it (p. 142 of SC27-8713-03), and of ASSIGN TO EXTERNAL of Micro Focus (HRLHLHPDF209). Nothing if there is none.
pub fn external_name(word: &str) -> Option<&str> {
    word.rsplit('-').next().filter(|name| !name.is_empty())
}

/// Whether there is an intrinsic function of this name, in upper case.
pub fn is_intrinsic(name: &str) -> bool {
    INTRINSIC.contains(&name)
}

/// How much storage items take, and where they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Storage {
    pub placing: Option<Placing>,
    pub after_variable_table: Option<AfterTable>,
    /// An item can have a literal of characters as its VALUE in place of a PICTURE.
    pub picture_from_value: Option<bool>,
    /// The bytes of a pointer or an object reference.
    pub address: Option<u64>,
    pub index: Option<u64>,
    pub procedure_pointer: Option<u64>,
    pub bit: Option<Bits>,
    /// What COMP-1 is. Without the rule a floating-point item of four bytes.
    pub comp_1: Option<Comp1>,
    /// What COMP-2 is. Without the rule a floating-point item of eight bytes.
    pub comp_2: Option<Comp2>,
    /// What COMP and COMPUTATIONAL are. Without the rule the same as BINARY.
    pub comp: Option<Comp>,
    /// The bytes of COMP, COMP-4 and BINARY, by their digits.
    pub signed_binary: Option<Sizes>,
    pub unsigned_binary: Option<Sizes>,
    /// The bytes of `BINARY (2)` and the like, which give the number of bytes of each binary item.
    pub given_binary_bytes: Option<GivenBytes>,
    /// To which items of a group with `BINARY (n)` and the like its number of bytes goes.
    pub group_binary_bytes: Option<GroupBytes>,
    /// How the sign is in the first or the last digit of a zoned item, and in the last half byte
    /// of a packed one: the conventions of `SIGN` of Micro Focus, see [`EmbeddedSign`].
    pub embedded_sign: Option<EmbeddedSign>,
    /// The characters of data and literals are EBCDIC, of CCSID 37 (Micro Focus with
    /// `CHARSET"EBCDIC"`, HRCDRHCDIR1T); they are converted to ASCII only for DISPLAY, from it for
    /// ACCEPT, and for names which go to the system (prnals 8.11 of Server Express 2.0).
    pub ebcdic: Option<bool>,
    /// Where the sign of a zoned item is if neither it nor a group which it is in has a SIGN
    /// clause, and there is no NUMERIC SIGN clause (`SIGN"LEADING"` of Micro Focus). Otherwise
    /// in its last digit.
    pub default_sign: Option<DefaultSign>,
    /// Those of COMP-5, which can have a picture of characters as well.
    pub signed_native: Option<Sizes>,
    pub unsigned_native: Option<Sizes>,
    pub native_characters: Option<Sizes>,
    pub comp_x_digits: Option<Sizes>,
    pub comp_x_characters: Option<Sizes>,
    /// Usages which have no entry of their own above.
    pub usages: BTreeMap<String, Option<UsageSize>>,
    pub sync: Sync,
    /// A group without subordinate items has length zero. Otherwise its entry lacks a PICTURE.
    pub empty_groups: Option<bool>,
}

/// See [`Rules::mf_unchecked_keys`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UncheckedKeys {
    /// READ and START which name a key that is none of the file: 39.
    AtUse,
    /// 39 at OPEN for a key of the program which is none of the file.
    AtOpen,
}

/// See [`Rules::mf_handler_entries`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandlerEntries {
    /// The directive counts, and the entry only without one.
    AfterDirectives,
    /// The directive counts, but not IDXFORMAT"0".
    AfterDirectivesButZero,
    /// The entry counts, whatever the program has.
    BeforeDirectives,
    /// No page of the release tells: UFI050.
    Untold,
}

/// To which binary items of a group the number of bytes in the USAGE of the group goes. An item with a number of its own keeps that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupBytes {
    /// To each one without a number, also one with a USAGE clause: Micro Focus (HRLHLHPDF40Q).
    BinaryItems,
    /// To those without a USAGE clause which are in no nearer group with one: RM/COBOL (Language Reference 12, p. 141) and
    /// DIALECT"RM" of Micro Focus (HRLHLHDRMF01U909).
    ItemsWithoutUsage,
}

/// How many bytes `BINARY (n)` and the like take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GivenBytes {
    /// There is no such usage.
    None,
    /// Just n: Micro Focus without IBMCOMP and with DIALECT"RM" (sjz1742952238557), RM/COBOL (Language Reference 12, p. 143).
    Exact,
    /// The next word of 2, 4, 8 or 16 bytes: Micro Focus with IBMCOMP, where "the value is adjusted, if necessary, to the
    /// next word storage number of bytes that is equal or greater" (HRLHLHPDF40Q; the words are those of HRLHLHCLANU935).
    NextWord,
}

/// What SYNCHRONIZED aligns items to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundaries {
    /// To the boundary which the other rules of [`Sync`] give for the usage of the item.
    ByUsage,
    /// To an even byte, whatever the usage. An item of an odd length gets a FILLER of one byte, after it, or before it with
    /// RIGHT. USAGE INDEX is so without the clause, and a group cannot have it. RM/COBOL (Language Reference 12,
    /// pp. 139-140, 145), and so Micro Focus with DIALECT"RM" (sjz1742952238557). The other rules of [`Sync`] do not count
    /// but `groups_unchanged`.
    Even,
}

/// The boundaries on which SYNCHRONIZED puts items.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sync {
    pub boundaries: Option<Boundaries>,
    /// Whether the clause of a group holds for the items in it.
    pub inherited: Option<bool>,
    /// That groups get no boundary and no padding of their own from the items with the clause in
    /// them. Unknown where a rule file says so; then every item with the clause which it can align is uncertain.
    pub groups_unchanged: Option<bool>,
    pub binary: Option<Alignment>,
    pub comp_x: Option<Alignment>,
    pub address: Option<Alignment>,
    pub index: Option<Alignment>,
    pub procedure_pointer: Option<Alignment>,
    pub float: Option<Alignment>,
    pub double: Option<Alignment>,
    /// For DISPLAY, NATIONAL, packed and decimal items.
    pub characters: Option<Alignment>,
    /// For other usages with a size, unless they are in `usages`.
    pub other: Option<Alignment>,
    pub usages: BTreeMap<String, Option<Alignment>>,
}

/// An operating system, as far as compilers have other defaults for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Unix,
}

impl Platform {
    /// How to tell the platform, at the end of the reasons of what is refused without it. The interpreter, the
    /// parser and Java have the same text, which their tests check.
    pub const HOW_TO_SET: &'static str =
        "set `platform = 'windows'` or `'unix'` in a rule file, given by `--rules` or by `rules = [...]` in cobaltite.toml";
}

/// Where slack bytes go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placing {
    /// Those for the first item of a group go before the group. The
    /// occurrences of a table are padded at their end.
    SlackBeforeGroup,
    /// Always directly before the item. The last item of a table moves to the
    /// end of the occurrence. As GnuCOBOL does.
    SlackInGroup,
}

/// The conventions of `SIGN` of Micro Focus (HRCDRHCDIR61). `Ascii`: the digit for positive
/// numbers, the digit with the bit 0x40 for negative ones. `Ebcdic`: `{`, `A` to `I` and `}`, `J`
/// to `R`, as for IBM. The others are those of other compilers, see `Signs` in cobaltite-runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbeddedSign {
    Ascii,
    Ebcdic,
    Acu,
    Mbp,
    Realia,
    Ncr,
    Vax,
}

/// Where the sign of a zoned item is, as by a SIGN clause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefaultSign {
    pub leading: bool,
    pub separate: bool,
}

/// Where items are which follow a table with OCCURS DEPENDING ON in its record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterTable {
    /// Directly behind the occurrences which there are, so they move with their number.
    Moves,
    /// So as well, as in GnuCOBOL: a group with the number in it also is only as long as
    /// the number says when it gets a value. Where the occurrences of a table have
    /// different lengths, cobc does not place items in it as their groups.
    MovesAsGnuCobol,
    /// Always behind the room for all occurrences.
    Stays,
}

/// What COMP-1 is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comp1 {
    /// A floating-point item of four bytes.
    Float,
    /// A binary item of two bytes with a sign, as BINARY-SHORT SIGNED, and its picture does not
    /// count: cobc 3.2 with `$SET COMP1"BINARY"`.
    BinaryShort,
    /// As S9(4) COMP, whatever its picture: Micro Focus with COMP1"BINARY" (GUID-45C29E5B).
    Comp4Digits,
    /// A binary item of two bytes with a sign, the highest byte first, whose digits are those of
    /// its picture: as COMP-4 of two bytes, RM/COBOL (User's Guide 12, pp. 168 and 463).
    TwoByteBinary,
}

/// What COMP is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comp {
    /// The same as BINARY.
    Binary,
    /// A digit in each byte, and a byte for the sign after them if it has one: RM/COBOL
    /// (User's Guide 12, pp. 461-462).
    Decimal,
    /// The same as DISPLAY: Micro Focus with COMP"DISPLAY" (HRCDRHCDIR1Z).
    Display,
    /// Packed decimal, two digits a byte and a sign nibble after them if it is signed: Micro Focus with
    /// COMP"PACKED" (HRCDRHCDIR1Z). Signed it is COMP-3; unsigned, without a sign nibble, it is refused.
    Packed,
    /// The bytes of [`Comp::Decimal`], 00h to 09h for the digits and a sign byte of 0Dh (minus) or 0Ch (plus) after
    /// them if the item is signed: Micro Focus with COMP"UNPACKED", from 2.3 Update 2 on (zms1742952256573,
    /// HRCDRHCDIR1Z; the RM data types of ldo1742952238637 and BKCGCGRMDF, RM/COBOL User's Guide 12, pp. 461-462;
    /// docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer). A byte which is none of those is refused where
    /// it is read (UDI016).
    Unpacked,
}

/// What COMP-2 is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comp2 {
    /// A floating-point item of eight bytes.
    Float,
    /// A digit in each byte, the behaviour of ACUCOBOL-GT: Micro Focus with COMP2"DECIMAL".
    Decimal,
}

/// Where USAGE BIT items start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bits {
    /// After the bits of the item before, unless it is SYNCHRONIZED.
    Packed,
    /// The same, but tables start with a byte.
    PackedExceptTables,
    OwnBytes,
}

/// What a word is, in place of what the syntax makes it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Word {
    Reserved,
    NotReserved,
    /// It stands for this reserved word, in upper case.
    Alias(String),
}

/// What AND, OR, EXCLUSIVE OR and NOT do in the expression of a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstantLogic {
    /// They act on each bit of the numbers, which are not below zero.
    Bits,
    /// They take 0 as false and other numbers as true, and give 1 or 0.
    Truth,
}

/// What CALL does with numeric literals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericArguments {
    /// They can only be passed BY VALUE.
    OnlyByValue,
    /// As COMP-5 of 4 or 8 bytes.
    GnuCobol,
    /// As Micro Focus passes them BY REFERENCE and BY CONTENT: an integer of 32 bits, without
    /// the decimal point, in COMP-X if it is not negative and in COMP if it is (HRLHLHPDF804 of
    /// Visual COBOL and Enterprise Developer 4.0 to 11.0), also with addresses of 64 bits.
    MicroFocus,
    /// As COBOL2002 has them: BY CONTENT and BY VALUE, none BY REFERENCE; an integer of up to 9
    /// digits without a decimal point, or floating-point. BY CONTENT the program which is called
    /// gets an integer as a binary item of 4 bytes and a floating-point one as COMP-2 (言語
    /// 拡張仕様編 of 04-70, 25.4.5, syntax rule 1 and general rule 3, p. 502); BY VALUE they are
    /// 4 bytes in binary and double precision (使用の手引 手引編 3021-3-602-50, 17.1.3 (2)).
    Hitachi,
    /// NetCOBOL has no numeric literal among the arguments of CALL (6.4.6 of the Language
    /// Reference, syntax rule 8, of V11.0 to V12.2; the same rule in the COBOL文法書 of V10.2,
    /// p. 262, and V10.5, p. 264).
    Fujitsu,
}

/// Which words in ASSIGN are the device types of RM/COBOL (`names.assign-devices`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignDevices {
    /// None of them.
    None,
    /// Those of RM/COBOL: SORT-WORK, CARD-PUNCH, CARD-READER, CASSETTE and DISC, and PRINTER and PRINTER-1, which are
    /// documentary (Language Reference Manual, second edition, p. 79).
    Rm,
    /// [MF] The first five, and PRINTER with one character more, as DIALECT"RM" has them (sjz1742952238557).
    RmAndPrinters,
}

/// Whether a data-name which is not defined in the Data Division gets an item in some clauses, such as FILE STATUS and
/// OCCURS DEPENDING ON (`names.implicit-items`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImplicitItems {
    /// It is not defined.
    None,
    /// RM/COBOL assumes one, in ASSIGN too (Language Reference Manual, second edition, pp. 69, 70, 78, 79, 81, 83, 88,
    /// 105, 107, 120).
    Assumed,
    /// [MF] DIALECT"RM" assumes the same with a message (sjz1742952238557); ASSIGN has the rules of Micro Focus.
    AssumedWithMessage,
}

/// Whether INSPECT has TRAILING (`types.inspect-trailing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectTrailing {
    /// It has none, or it is not executed.
    None,
    /// A phrase as ALL and LEADING.
    Phrase,
    /// A format of its own: one phrase without BEFORE and AFTER, for a single character.
    Format,
}

/// What a subscript which is an arithmetic expression can have in it (`types.computed-subscripts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComputedSubscripts {
    /// There are none, or it is not told what they do: only `+` and `-` with an integer literal.
    None,
    /// Any numbers; the final result is truncated.
    Truncated,
    /// Only integers; the final result is truncated.
    OfIntegers,
}

/// How long a group with OCCURS UNBOUNDED is which has the number of its occurrences in it and receives something
/// (`types.unbounded-receiver`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnboundedReceiver {
    /// No page tells it: a receiver has its greatest length then, and such a group has none. The point URR069.
    NotTold,
    /// As that number says.
    ActualLength,
    /// As long as what is sent, also over what is behind its storage: refused.
    BeyondStorage,
}

/// What SORT-CONTROL, SORT-CORE-SIZE, SORT-FILE-SIZE, SORT-MESSAGE and SORT-MODE-SIZE are (`types.sort-registers`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortRegisters {
    /// SORT and MERGE of files take what the program moved to them.
    ReadBySort,
    /// They hold only spaces or zeros, whatever the program does, and no statement reads them by itself.
    Constant,
}

/// What CALL does with the figurative constant NULL as an argument
/// (`calls.null-arguments`). The dialects which have no such rule refuse it by their pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NullArguments {
    /// A null address, as for OMITTED: cobc 3.2 with -std=default, mf, ibm, mvs, gcos, cobol2002,
    /// cobol2014, bs2000 and rm.
    NullAddress,
    /// NULL is no argument: cobc 3.2 -std=cobol85 ("'NULL' is not defined, but is a reserved word
    /// in another dialect"), and COBOL 85 has no NULL among its figurative constants (ANSI
    /// X3.23-1985, 4.2.2.2.3, IV-10).
    Refused,
    /// A pointer whose value is NULL, passed BY CONTENT as literals are: RM/COBOL allows NULL "in
    /// the USING phrase of the CALL statement" (Language Reference Manual, second edition, p. 26),
    /// a literal without a phrase is passed BY CONTENT (p. 282), and a pointer is a 24-byte
    /// structure whose fields are implementation-dependent (p. 145).
    PointerByContent,
    /// Only BY VALUE, as a pointer whose value is NULL, of the length of addresses: COBOL2002
    /// takes NULL as `定数4`, the constant BY VALUE, and no constant BY REFERENCE (言語 拡張仕様編
    /// of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e)), and passes it as a pointer of
    /// 4 bytes on AIX(32) and Linux(x86) and of 8 on AIX(64) and Linux(x64) (使用の手引 手引編
    /// 3021-3-602-50, 17.1.3 (2), p. 345).
    PointerByValue,
}

/// Bytes by a number of digits or characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sizes {
    /// There are no such items.
    None,
    OneByteEach,
    /// The most digits for which a size holds, and that size; in ascending
    /// order. Then the size for more than all of them.
    Table(Vec<(u64, u64)>, Option<u64>),
}

impl Sizes {
    /// `None` if there are no items with so many.
    pub fn get(&self, n: u64) -> Option<u64> {
        match self {
            _ if n == 0 => None,
            Sizes::None => None,
            Sizes::OneByteEach => Some(n),
            Sizes::Table(steps, more) => steps.iter().find(|s| n <= s.0).map(|s| s.1).or(*more),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UsageSize {
    Bytes(u64),
    /// As COMP-X.
    CompX,
    /// Packed, without a sign.
    TwoDigitsPerByte,
    /// COMP-6"2" of Micro Focus (HRCDRHCDIR21): as `TwoDigitsPerByte` without S in the picture, and as COMP-3 with it.
    PackedBySign,
    /// COMP-6"1" of Micro Focus: as COMP, with null bytes on the left up to the bytes which RM/COBOL gives the item
    /// (HRLHLHDRMF01U909 of Enterprise Developer 2.1; compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0).
    AsComp,
    /// Two bytes for each position of a picture of N, B, / and 0, as USAGE
    /// NCHAR of Micro Focus.
    TwoBytesEach,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alignment {
    Bytes(u64),
    /// By the size of the item.
    BySize(Sizes),
    /// The size of the item if that is a power of two, else none.
    Size,
}

impl Alignment {
    pub fn get(&self, size: u64) -> Option<u64> {
        match self {
            Alignment::Bytes(n) => Some(*n),
            Alignment::BySize(s) => s.get(size),
            Alignment::Size => Some(if size.is_power_of_two() { size } else { 1 }),
        }
    }
}

impl Storage {
    /// The size of a usage by its name; `None` if it is not known.
    pub fn usage(&self, name: &str) -> Option<&UsageSize> {
        self.usages.get(&short(name))?.as_ref()
    }
}

impl Sync {
    pub fn usage(&self, name: &str) -> Option<&Alignment> {
        match self.usages.get(&short(name)) {
            Some(a) => a.as_ref(),
            None => self.other.as_ref(),
        }
    }
}

/// COMPUTATIONAL-6 and COMP-6 are the same.
fn short(usage: &str) -> String {
    let usage = usage.to_uppercase();
    match usage.strip_prefix("COMPUTATIONAL") {
        Some(rest) => format!("COMP{rest}"),
        None => usage,
    }
}

const BUILT_IN: &[(&str, &str)] = &[
    ("common", include_str!("../rules/common.toml")),
    ("IBM-run", include_str!("../rules/IBM-run.toml")),
    ("GC-run", include_str!("../rules/GC-run.toml")),
    ("MF-run", include_str!("../rules/MF-run.toml")),
    ("RM-run", include_str!("../rules/RM-run.toml")),
    ("HITACHI-run", include_str!("../rules/HITACHI-run.toml")),
    ("FUJITSU-run", include_str!("../rules/FUJITSU-run.toml")),
    ("IBM", include_str!("../rules/IBM.toml")),
    ("MF", include_str!("../rules/MF.toml")),
    ("FUJITSU", include_str!("../rules/FUJITSU.toml")),
    ("FUJITSU64", include_str!("../rules/FUJITSU64.toml")),
    ("HITACHI", include_str!("../rules/HITACHI.toml")),
    ("HITACHI64", include_str!("../rules/HITACHI64.toml")),
    ("GC", include_str!("../rules/GC.toml")),
    ("ISO1985", include_str!("../rules/ISO1985.toml")),
    ("RM", include_str!("../rules/RM.toml")),
    ("GC+IBM", include_str!("../rules/GC+IBM.toml")),
    ("GC+MF", include_str!("../rules/GC+MF.toml")),
    ("GC+COBOL85", include_str!("../rules/GC+COBOL85.toml")),
    ("GC+MVS", include_str!("../rules/GC+MVS.toml")),
    ("GC+BS2000", include_str!("../rules/GC+BS2000.toml")),
    ("GC+ACU", include_str!("../rules/GC+ACU.toml")),
    ("GC+RM", include_str!("../rules/GC+RM.toml")),
    ("GC+GCOS", include_str!("../rules/GC+GCOS.toml")),
    ("GC-LP64", include_str!("../rules/GC-LP64.toml")),
    ("GC-LLP64", include_str!("../rules/GC-LLP64.toml")),
];

/// The names of the built-in rule files, and what is in them.
pub fn built_in() -> impl Iterator<Item = (&'static str, &'static str)> {
    BUILT_IN.iter().copied()
}

/// Whether the built-in storage rules of a dialect hold at the syntax `syntax`, a full name as `MF:VC-2.3-U2` (that of
/// cobaltite_grammars, so a level is the product of the level): without a version they do, with one only where its pages on
/// storage were read, which `checked` of `releases/*.toml` says (docs/dialects/dialect-versions.md).
pub fn storage_checked(syntax: &str) -> bool {
    let Some((dialect, version)) = syntax.split_once(':') else { return true };
    releases::vendor(dialect).and_then(|v| v.find(version)).is_some_and(|r| r.storage_checked.is_some())
}

/// Why the storage rules of the syntax `title` (`syntax` by its full name) are not known, and what gives them:
/// `setting`, as `--rules`. None are made up for it. For a version, the versions where they are known.
pub fn storage_unknown(title: &str, syntax: &str, setting: &str) -> String {
    let mut text = format!(
        "The storage rules of {title} are not known: give them with {setting}, as a rule file or the built-in rules of a dialect \
         (IBM, MF, FUJITSU, FUJITSU64, HITACHI, HITACHI64, GC, ISO1985, RM)."
    );
    let name = syntax.split(':').next().unwrap_or_default().to_ascii_uppercase();
    let vendors = ["MF", "IBM", "FUJITSU"];
    if syntax.contains(':') && vendors.contains(&name.as_str()) {
        let checked: Vec<String> = vendors.iter().filter_map(|v| releases::vendor(v)).flat_map(|v| v.storage_checked()).collect();
        text += &format!(" The built-in ones are known to hold only at {}, whose storage pages were read.", checked.join(", "));
    }
    text
}

/// The warning of `check` at a version where the storage rules are not known, `why` as [`storage_unknown`] tells it:
/// it goes on with the built-in ones of the dialect, which may not be those of that version.
pub fn storage_unchecked(why: &str) -> String {
    format!("{why} check uses the built-in ones of the dialect, which may lay out data otherwise at this version.")
}

/// The level of `MFLEVEL` (`LANGLEVEL`) which a version of Micro Focus is: a level by its number, as `12` and as the
/// marks of the grammars name it, or that of a product, as `NE-4.0` (`releases/MF.toml`).
pub fn micro_focus_level(version: &str) -> Option<u32> {
    let all = releases::micro_focus();
    version.parse().ok().filter(|l| all.has_level(*l)).or_else(|| all.find(version)?.level)
}

/// [MF] Whether `version` is a product of Micro Focus that came before the product `first` but has its level, as
/// 2.3 before 2.3 Update 2 (both 18). A level alone, as `18`, stands for its latest product, so it is never before.
pub fn micro_focus_product_before(version: &str, first: &str) -> bool {
    releases::micro_focus().is_before_at_level(version, first)
}

impl Rules {
    /// The level of MFLEVEL in `syntax`, as in `MF:LEVEL-12`, or that of its product, as `MF:NE-4.0`;
    /// none for `MF` alone, which is the last level, and for the other dialects.
    pub fn mf_level(&self) -> Option<u8> {
        self.level_of_micro_focus().and_then(|l| l.try_into().ok())
    }

    /// [MF] Why a pointer cannot be in a MOVE at the level of the dialect; none where it can.
    pub fn pointer_in_move_refused(&self) -> Option<String> {
        if self.dialect().pointers_in_move != of_dialect::PointersInMove::NotAllowed {
            return None;
        }
        let level = self.mf_level().map_or_else(|| "an old level".to_string(), |l| format!("level {l}"));
        Some(format!("not supported: a pointer in a MOVE at {level} of Micro Focus, as it came with Visual COBOL and Enterprise Developer 2.1: the Language Reference of Net Express and Server Express does not allow it (lrpdfa, lhpdfa02); use SET"))
    }

    /// The page with the format of VALUE of a data item, which has one literal; none where no page was read.
    pub fn page_of_one_value(&self) -> Option<&'static str> {
        let syntax = self.syntax.as_deref().unwrap_or_default();
        match syntax.split(':').next().unwrap_or_default() {
            "MF" => Some("HRLHLHPDF40R"),
            "IBM" => Some("SC27-8713-03, p. 245"),
            "ISO" if syntax == "ISO:1985" => Some("X3.23-1985, VI-48"),
            "RM" => Some("RM/COBOL Language Reference 12, PDF p. 162"),
            _ => None,
        }
    }

    /// The page with the rule on BLANK WHEN ZERO, or on S in a picture; none where no page was read, or none tells it.
    pub fn page_of_blank_when_zero(&self, which: BlankWhenZero) -> Option<&'static str> {
        use BlankWhenZero::{Clause, EditedSign, Sign};
        let syntax = self.syntax.as_deref().unwrap_or_default();
        Some(match (syntax.split(':').next().unwrap_or_default(), which) {
            ("MF", Clause) => "HRLHLHPDF404, HRLHLHPDF40Q",
            // Message 0212 of Server Express 4.0 SP2 (emsynt) has S taken away.
            ("MF", Sign) => "HRLHLHPDF404; message 0212",
            ("MF", EditedSign) => "HRLHLHPDF40G",
            ("IBM", Clause | Sign) => "SC27-8713-03, p. 195",
            ("IBM", EditedSign) => "SC27-8713-03, p. 218",
            ("GC", _) => "cobc 3.2, measured",
            ("ISO", Clause) if syntax == "ISO:1985" => "X3.23-1985, VI-22",
            // The point UDT072.
            ("ISO", Sign) if syntax == "ISO:1985" => return None,
            ("ISO", EditedSign) if syntax == "ISO:1985" => "X3.23-1985, VI-30",
            ("ISO", Clause | Sign) => "ISO/IEC FCD 1989:2001, 13.16.8.2",
            ("ISO", EditedSign) => "ISO/IEC FCD 1989:2001, 13.16.38",
            ("RM", Clause) => "RM/COBOL Language Reference 12, p. 117",
            ("RM", Sign) => "RM/COBOL Language Reference 12, p. 117; not yet: the compile option S, with which the sign is a trailing +",
            ("RM", EditedSign) => "RM/COBOL Language Reference 12, p. 125",
            ("ILE", Clause | Sign) => "SC09-2539-11, p. 164",
            ("ILE", EditedSign) => "SC09-2539-11, p. 188",
            ("ACU", Clause | Sign) => "BKRFRFDATAS048",
            ("ACU", EditedSign) => "BKRFRFDATAS041",
            ("FUJITSU", Clause | Sign) => "B1WD-3304-05, p. 155",
            ("FUJITSU", EditedSign) => "B1WD-3304-05, p. 167",
            // It does not name S for the clause.
            ("TANDEM", Clause) => "HPE NonStop COBOL Manual, p. 229",
            ("TANDEM", EditedSign) => "HPE NonStop COBOL Manual, p. 206",
            _ => return None,
        })
    }

    /// Whether the standard does not tell if BLANK WHEN ZERO can be given with S: the point UDT072.
    pub fn blank_when_zero_with_sign_is_untold(&self) -> bool {
        self.syntax.as_deref() == Some("ISO:1985")
    }

    /// Whether BLANK WHEN ZERO is only for USAGE DISPLAY and not for NATIONAL, by the page of a dialect which has both.
    pub fn blank_when_zero_is_not_national(&self) -> bool {
        matches!(self.syntax.as_deref().unwrap_or_default().split(':').next(), Some("ILE" | "TANDEM"))
    }

    /// [MF] Whether CONSTANT is a clause of an item, and whether it, REDEFINES and the names of level 78 are refused where the pages of Micro
    /// Focus forbid them (GUID-7F6B6B3B, HRLHLHPDF40K, HRLHLHPDF40R, HRLHLHCLANU014F005).
    pub fn forbids_constants_which_change(&self) -> bool {
        options::is_micro_focus(self)
    }

    /// [MF] Whether the pages name constants where a format requires an integer (HRLHLHCLANU014F005, HRLHLHNOTN), which the refusal of
    /// something else there then tells.
    pub fn pages_name_constants_for_integers(&self) -> bool {
        options::is_micro_focus(self)
    }

    /// Whether H"nn" in the value of a constant is an integer: where a literal is (HRLHLHCLANU014F002), and with GnuCOBOL, which takes it in
    /// RECORD CONTAINS and OCCURS by the constant (cobc 3.2, design/probes/record-clause/cobc-3.2.txt).
    pub fn has_hexadecimal_constants(&self) -> bool {
        self.dialect().z_and_h_literals || options::is_gnucobol(self)
    }

    /// [MF] Whether an entry whose word behind the level-number is CONSTANT has no name, as the word is a reserved word from level 21 on
    /// (fac1742952204520 of Visual COBOL 10.0 to 12.0). The source is Micro Focus: its words decide the parse, also with `--rules` of
    /// an older release.
    pub fn mf_constant_is_reserved(&self) -> bool {
        self.source_is_of_micro_focus()
    }

    /// Whether a page tells what a comma or a period at the end of a picture is which has spaces and the period of the entry behind it:
    /// that of IBM (Enterprise COBOL 6.4 Language Reference, p. 794). Else it is the point UDT076 where the parser leaves it. As the parser
    /// does, this goes by the dialect of the source, and not by that of the rules.
    pub fn space_before_period_of_picture_is_told(&self) -> bool {
        self.read_as.as_deref().or(self.syntax.as_deref()).is_some_and(|s| s.split(':').next().is_some_and(|name| name.eq_ignore_ascii_case("IBM")))
    }

    /// Whether the source is one of Micro Focus. With `--dialect ACU --rules MF`, or where these rules stand in for a dialect without
    /// rules, it is not, and what the pages of Micro Focus say of a source is not told of it.
    pub fn source_is_of_micro_focus(&self) -> bool {
        let dialect = self.stands_in_for.as_deref().or(self.read_as.as_deref()).or(self.syntax.as_deref());
        dialect.is_some_and(|s| s.split(':').next().is_some_and(|name| name.eq_ignore_ascii_case("MF")))
    }

    /// How the item after RETURNING or GIVING of a CALL comes back from the program called, by the dialect of the source as in
    /// [`Rules::source_is_of_micro_focus`]: rules which stand in for those of another compiler do not tell it.
    pub fn result_of_call(&self) -> ResultOfCall {
        let dialect = self.stands_in_for.as_deref().or(self.read_as.as_deref()).or(self.syntax.as_deref());
        dialect.and_then(ResultOfCall::of).unwrap_or(ResultOfCall::Unknown)
    }

    /// Micro Focus up to level 12 has the communication module of the standard of 1974, and with
    /// COMS85 what the standard of 1985 added to it (atcomm of Server Express 4.0 SP2, cyadir);
    /// later levels do not support it (COBCH1895).
    pub fn mf_has_communication(&self) -> bool {
        self.mf_level().is_some_and(|l| l <= 12)
    }

    /// [MF] Whether qualification with `::` is there, which came with 9.0, level 22 (Cumulative Changes 10.0, p. 22). 8.0 has that
    /// level too, so the product tells it.
    pub fn mf_has_qualification_with_colons(&self) -> bool {
        self.dialect().colons != of_dialect::Colons::None
    }

    /// [MF] Whether PIC X(8) COMP-X and COMP-5 are told to have 18 digits: up to 3.0, whose page has 8 numbers of digits for 8
    /// sizes. From 4.0 on it has 18 and 19 among 17 numbers for 16 sizes (HRLHLHPDF40Q).
    pub fn mf_eight_bytes_have_18_digits(&self) -> bool {
        self.level_of_micro_focus().is_some_and(|l| l < 19) || options::product_before(self, "VC-4.0")
    }

    /// [MF] Whether bit data items and bit groups are those of Micro Focus: a picture and a group of up to 64 bits (HRLHLHPDF40G,
    /// HRLHLHPDF40V), which SYNCHRONIZED does not move (HHPFCHPERF1K). With them come the bitwise operators of COMPUTE and of
    /// conditions (HRLHLPDF603S002).
    pub fn has_micro_focus_bits(&self) -> bool {
        options::is_micro_focus(self)
    }

    /// [MF] Whether CALL has AS and takes a program prototype: from Net Express 4.0 and Server Express 4.0 on, level 12; the books
    /// before do not have this format of CALL (HRLHLHPDF804).
    pub fn mf_has_call_as(&self) -> bool {
        !self.mf_level().is_some_and(|l| l < 12)
    }

    /// [MF] Whether the size of the status of a run, from an item after GIVING of STOP RUN or GOBACK, is that which RTNCODE-SIZE gives:
    /// from Visual COBOL 3.0 on, level 19 (HRLHLHPDFC06). The page of 2.3 Update 2 and of Enterprise Developer 2.1 to 2.3, Net Express
    /// and Server Express only has "typically" S9(9) COMP-5; that of Enterprise Developer 3.0 and 4.0 names the directive in its
    /// edition for Visual Studio 2017.
    pub fn mf_status_has_rtncode_size(&self) -> bool {
        !self.mf_level().is_some_and(|l| l < 19)
    }

    /// [MF] Whether the end of a section is the same place as that of its last paragraph with PERFORM-TYPE"OSVS" and those like it:
    /// so in the books up to Server Express 4.0 (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1, rhcdir53 of
    /// Server Express 4.0), between which are Net Express 3.0 to 4.0. From Server Express 4.0 SP2 on they are separate (rhcdir53
    /// of it, Net Express and Server Express 5.1 and REUZE Developer 6.0d; HRCDRHCDIR53 of the Remote Development Option and of
    /// Visual COBOL 3.0, in English, and 5.0 to 11.0). The Japanese HRCDRHCDIR53 of 2.1 to 4.0 has the same point, in the words of the Japanese page
    /// of Server Express 5.1, whose English original has separate ones, see docs/evidence/micro-focus.md#mf-perform-type-section-ends.
    pub fn mf_section_ends_with_its_last_paragraph(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return false };
        self.mf_level().is_some_and(|l| l < 12) || releases::micro_focus().meant(version).is_some_and(|r| matches!(r.name, "NE-4.0" | "SX-4.0-SP1"))
    }

    /// [MF] Whether ODOSLIDE is on, with which a record cannot have boolean data items after a variable-length table, nor data after
    /// such a table which holds boolean data items (GUID-653C3E8B).
    pub fn mf_odoslide(&self) -> bool {
        options::is_micro_focus(self) && self.storage.after_variable_table == Some(AfterTable::Moves)
    }

    /// [MF] Whether a program with an item of DEPENDING ON behind a table of a variable length is refused, as with ODOSLIDE, or only
    /// told; `None` where no rule says where the item can be (HRLHLHPDF40F).
    pub fn refuses_count_after_table(&self) -> Option<bool> {
        options::is_micro_focus(self).then(|| self.mf_odoslide())
    }

    /// [MF] Whether ODOSLIDE allows no variable-length table after a boolean data item in the same record either: from 5.0 on, level
    /// 20; up to 4.0 the page has no such note (HRCDRHCDIR4N).
    pub fn mf_odoslide_has_no_table_after_booleans(&self) -> bool {
        self.mf_level().is_none_or(|level| level >= 20)
    }

    /// [MF] What NOKEYCHECK does with an indexed file whose keys are others, by the release. Up to level 11 the directive leaves out only the
    /// check of the number of keys (cyadir of Object COBOL 4.1 and Server Express 2.0), and the file handler looks at the keys which the
    /// program has (fhexfh of Object COBOL 4.1, fhcnfg of Server Express 2.0). The pages of Net Express 3.0 and 3.1 tell only that the
    /// definitions of the keys are checked (fhcnfg); they are taken as Server Express 2.0, of the same level. From Server Express 2.2
    /// on OPEN looks at nothing (cyadir; rhcdir3z of 4.0 to 5.1; HRCDRHCDIR3Z). So has Net Express 5.1 (rhcdir3z), and
    /// 4.0 and 5.0, which have no page of the directive, are taken as Server Express of the same generation.
    pub fn mf_unchecked_keys(&self) -> UncheckedKeys {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return UncheckedKeys::AtUse };
        let name = releases::micro_focus().meant(version).map(|r| r.name);
        match name {
            // Of level 11 as Server Express 2.0 is.
            Some("SX-2.2") => UncheckedKeys::AtUse,
            _ if self.mf_level().is_some_and(|l| l <= 11) => UncheckedKeys::AtOpen,
            _ => UncheckedKeys::AtUse,
        }
    }

    /// [MF] Whether the entry IDXFORMAT of the file handler configuration file or the directive counts, by the release. For KEYCHECK only the sentence of
    /// Server Express holds; in all other releases that is UFI051:
    /// - Object COBOL 4.1: IDXFORMAT with "a non-zero value ... took priority over the IDXFORMAT entry" (mgdirs of each Server Express, 2.0 to 5.1);
    /// - Server Express: "all applicable entries in extfh.cfg, including the idxformat entry, take priority over the equivalent Compiler
    ///   directives" (the same pages);
    /// - Net Express: ours: mgdirs of 5.1 WrapPack 1 has the sentence on Server Express and none on Net Express, and 3.0 to 5.0 have no such page, so the
    ///   file handler of the same generation is taken for it;
    /// - Enterprise Developer and Visual COBOL: the directive (HRCDRHCDIR3N of Enterprise Developer 2.1; HRFLRHEXFH15 of Visual COBOL 2.3 Update 2).
    ///
    /// No page tells it for the levels 13 to 15, between the two, and for COBOL 3.2 and the levels before it.
    pub fn mf_handler_entries(&self) -> HandlerEntries {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return HandlerEntries::AfterDirectives };
        let all = releases::micro_focus();
        match all.meant(version).map(|r| r.name) {
            None => HandlerEntries::AfterDirectives,
            Some("OC-4.1") => HandlerEntries::AfterDirectivesButZero,
            Some(name) if all.descends(name, "VC-2.1") => HandlerEntries::AfterDirectives,
            Some(name) if all.descends(name, "SX-2.0") || matches!(name, "NE-3.0" | "NE-3.1" | "NE-4.0" | "NE-5.0" | "NE-5.1") => HandlerEntries::BeforeDirectives,
            Some(_) => HandlerEntries::Untold,
        }
    }

    /// [MF] Whether 21 is a value of IDXFORMAT: with FILETYPE"21", which sets it, it came with 2.2 Update 2 (HRCDRHCDIR37); before, in
    /// Object COBOL and Server Express up to 2.2 (cyadir), and in Server Express 4.0 to 5.1 and Net Express 5.1 (rhcdir3n), it is
    /// reserved. The earlier Net Express has no page of the directive.
    pub fn mf_index_format_has_rm(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return true };
        let all = releases::micro_focus();
        all.meant(version).is_none_or(|r| all.descends(r.name, "VC-2.2-U2"))
    }

    /// [MF] Whether CODE-SET in the SELECT and WITH NO REWIND in the CLOSE of a line sequential file are there only with DIALECT"RM"
    /// (GUID-B364669E, sjz1742952238557), and the program has another one.
    pub fn mf_lacks_clauses_of_rm(&self, dialect: &str) -> bool {
        options::is_micro_focus(self) && !self.mf_is_dialect_of_rm(dialect)
    }

    /// [MF] Whether DIALECT, as `dialect`, is that of RM/COBOL (HRCDRHCDIR2P).
    pub fn mf_is_dialect_of_rm(&self, dialect: &str) -> bool {
        options::is_micro_focus(self) && dialect == "RM"
    }

    /// [MF] Whether IDXFORMAT"16" is documentary: from 6.0 on, level 21; before, it is the format of extended ESDS files (HRCDRHCDIR3N).
    pub fn mf_index_format_16_is_documentary(&self) -> bool {
        self.mf_level().is_none_or(|level| level >= 21)
    }

    /// [MF] Whether the pages of the version disagree on KEYBOARD and DISPLAY before the name of a file in ASSIGN: Object COBOL
    /// 4.1 and Server Express 2.0 to 5.1 have a chapter on devices (prdevc) by which such a file is line sequential, and a
    /// language reference (lrpdf2, lhpdf209) by which the word is ignored. The other versions have only the latter: COBOL for
    /// UNIX of 1994 (for 3.2), Net Express, and Enterprise Developer and Visual COBOL (HRLHLHPDF209); a version with neither
    /// page is as the nearest one which has it, those before 3.2 as 3.2 and level 15 as 14. The levels 13 and
    /// 14 have that of REUZE Developer 6.0d (lhpdf209), whose table of reserved words goes up to MF14.
    pub fn mf_console_devices_disagree(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return false };
        let all = releases::micro_focus();
        all.meant(version).is_some_and(|r| r.name == "OC-4.1" || all.descends(r.name, "SX-2.0"))
    }

    /// [MF] Whether WRITE may have BEFORE or AFTER for a file which is LINE SEQUENTIAL: format 1 is for these files too (HRLHLHPDFC0E, and
    /// language-reference-65 of COBOL for UNIX 5.0), but in COBOL 3.2 such a file "must not use the BEFORE or AFTER clause in the WRITE
    /// statement" (File Formats, file.1). No page is there for the versions before, which are taken as 3.2.
    pub fn mf_line_sequential_may_advance(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return true };
        let all = releases::micro_focus();
        all.meant(version).is_none_or(|r| all.descends(r.name, "OC-4.1"))
    }

    /// [MF] Whether RECORDING MODE S is documentary only, as U is: "The "U" and "S" options are documentary only" (language-reference-37 of COBOL for
    /// UNIX 5.0, which is for COBOL 3.2). The release notes of Object COBOL 4.1 (dun) take S out of that rule, and no later page has it (HRLHLHPDF40J). No
    /// page is there for the versions before 3.2, which are taken as 3.2.
    pub fn mf_recording_mode_s_is_documentary(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return false };
        let all = releases::micro_focus();
        all.meant(version).is_some_and(|r| !all.descends(r.name, "OC-4.1"))
    }

    /// [MF] Whether an alternate key can be sparse, by SUPPRESS of ALTERNATE RECORD KEY (HRLHLHPDF209, fhmisc). No page of another product tells what its
    /// files do with the clause.
    pub fn mf_keys_can_be_sparse(&self) -> bool {
        self.syntax.as_deref().is_some_and(|s| s.split(':').next() == Some("MF"))
    }

    /// [MF] Whether ORGANIZATION BINARY SEQUENTIAL is there: it came with language level 2.0, COBOL/2 1.0 (compatibility-guide-102), and
    /// level 3 is the last one before (language-reference-81; the levels of the versions in compatibility-guide-84 and -85).
    pub fn mf_has_binary_sequential(&self) -> bool {
        !self.mf_level().is_some_and(|l| l <= 3)
    }

    /// [MF] Whether the pages of the version disagree on RECORD DELIMITER IS LINE-SEQUENTIAL or BINARY-SEQUENTIAL: from 4.0 on the
    /// language reference makes it another way to tell the organization (HRLHLHPDF209), and the pages on RM/COBOL have it do so only
    /// with DIALECT"RM" (GUID-DE0AF376, GUID-C343BC7C). Up to 3.0 "the RECORD DELIMITER clause is documentary only".
    pub fn mf_record_delimiter_disagrees(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return options::is_micro_focus(self) };
        let all = releases::micro_focus();
        all.meant(version).is_none_or(|r| all.descends(r.name, "VC-4.0"))
    }

    /// [MF] Whether a page of the version tells where DISPLAY puts the sign of a number of USAGE DISPLAY which has it in a digit: "a leading or
    /// trailing separate sign, depending on the data definition" (release notes of Visual COBOL 11.0, p. 9, and of Enterprise Developer 11.0,
    /// pp. 10, 25; gwe1742953112886_2 of 12.0). Those before have only that the sign is separate (HRLHLHPDF80D, lrpdf8). A level alone is
    /// the latest of its products.
    pub fn mf_page_places_included_sign(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return options::is_micro_focus(self) };
        let all = releases::micro_focus();
        all.meant(version).is_none_or(|r| all.descends(r.name, "VC-11.0"))
    }

    /// [MF] Whether the length item of level 49 of SQLTYPE 448 and 456 is COMP-5 in the release of these rules: true from Server
    /// Express 2.0 on; false for rules without a release of Micro Focus. Also the SQLTYPE of a fixed-length character item of the
    /// release's table: 454 in Server Express 2.2 and the Server Express 4.0 SP2 group (Net Express 4.0 and 5.0, Server Express
    /// 4.0 SP1 and 5.0), 452 elsewhere (design/openesql-sqlda.md).
    pub fn sqlda_length_of_release(&self) -> (bool, u16) {
        if !options::is_micro_focus(self) {
            return (false, 452);
        }
        let all = releases::micro_focus();
        let release = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")).and_then(|v| all.meant(v)).map_or(all.latest, |r| r.name);
        let place = |name: &str| all.versions().iter().position(|&v| v == name);
        let settled = match (place(release), place("SX-2.0")) {
            (Some(here), Some(first)) => here >= first,
            _ => false,
        };
        let fixed = matches!(release, "SX-2.2" | "NE-4.0" | "SX-4.0-SP1" | "SX-4.0-SP2" | "NE-5.0" | "SX-5.0");
        (settled, if fixed { 454 } else { 452 })
    }

    /// [MF] Whether DISPSIGN has the value "ROCKET", which came with 11.0 (its release notes; gwe1742953112886), by directives/MF.toml.
    pub fn mf_has_dispsign_rocket(&self) -> bool {
        options::has_value(self, "DISPSIGN", "ROCKET")
    }

    /// [MF] The PICTURE of the item which the compiler makes for a word after ASSIGN TO which the program does not declare: PIC
    /// X(255) (fhname from Net Express 3.0 and Server Express 1.0 on, BKFHFHNAMES005), and up to level 10 PIC X(65) (Dynamic File
    /// Assignment of B2433-90044; 2.2.2 of fhname of Object COBOL 4.1).
    pub fn assigned_item_picture(&self) -> &'static str {
        if self.mf_level().is_some_and(|l| l <= 10) { "X(65)" } else { "X(255)" }
    }

    /// [MF] Whether a page tells the size of that item: not in the levels before 10, which is the point UFI032.
    pub fn knows_assigned_item_size(&self) -> bool {
        !self.mf_level().is_some_and(|l| l < 10)
    }

    /// [MF] The product, by its title, whose HRCDRHCDIR1D has an external file reference in the clause with ASSIGN"DYNAMIC", so that a
    /// word which only ASSIGN has is the name of the file. A level alone is the latest of its products (`releases/MF.toml`).
    pub fn assigned_word_is_file(&self) -> Option<&'static str> {
        let version = self.syntax.as_deref()?.strip_prefix("MF:")?;
        match releases::micro_focus().meant(version)?.name {
            "VC-2.3-U1" => Some("Enterprise Developer 2.3 Update 1"),
            "VC-2.3-U2" => Some("Visual COBOL and Enterprise Developer 2.3 Update 2"),
            "VC-6.0" => Some("Visual COBOL and Enterprise Developer 6.0"),
            _ => None,
        }
    }

    /// [MF] Whether the rules are those of Visual COBOL and Enterprise Developer 9.0 (level 22): `MF:VC-9.0`, or
    /// `MF:LEVEL-22`, which stands for it; not `MF` alone, nor another release.
    pub fn mf_is_9_0(&self) -> bool {
        let Some(version) = self.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return false };
        releases::micro_focus().meant(version).is_some_and(|r| r.name == "VC-9.0")
    }

    /// Those of one of the [`Dialect`]s.
    pub fn of(dialect: Dialect) -> Arc<Rules> {
        // Each when it is first asked for: a run needs one or two. The tests read them all.
        static ALL: [OnceLock<Arc<Rules>>; Dialect::ALL.len()] = [const { OnceLock::new() }; Dialect::ALL.len()];
        let load = || Arc::new(Rules::load(&[dialect.name().into()], Path::new("")).expect("the built-in rules are valid"));
        ALL[dialect as usize].get_or_init(load).clone()
    }

    /// Puts rules together, where later ones win: names of built-in ones, and
    /// paths of files ending in `.toml`, relative to `folder`.
    pub fn load(names: &[String], folder: &Path) -> Result<Rules, RuleError> {
        file::load(names, folder)
    }

    /// The level of Micro Focus whose syntax these rules have, as `MF:LEVEL-12` (see [`Rules::with_syntax`]);
    /// `None` without one, which is the last, or for another dialect.
    pub fn level_of_micro_focus(&self) -> Option<u32> {
        micro_focus_level(self.syntax.as_deref()?.strip_prefix("MF:")?)
    }

    /// These rules with the version of `syntax`, as `--dialect MF:LEVEL-12` tells it, if they are for
    /// the syntax of that dialect: the options in the source and the intrinsic functions depend
    /// on it, and the rules which the built-in files have by release (`since`), where they are those of the release before:
    /// what an option gave is left as it is, and what a rule file gives without `since` holds at every release. Otherwise, or without a version, they are left as they are, but for `read_as`.
    pub fn with_syntax(self: &Arc<Rules>, syntax: &str) -> Arc<Rules> {
        let name = |s: &str| s.split(':').next().unwrap_or_default().to_ascii_uppercase();
        let own = self.syntax.as_deref().unwrap_or_default();
        let read_as = (!syntax.is_empty() && name(syntax) != name(own)).then(|| syntax.to_string());
        if read_as != self.read_as {
            return Arc::new(Rules { read_as, ..(**self).clone() }).with_syntax(syntax);
        }
        if !syntax.contains(':') || read_as.is_some() {
            return self.clone();
        }
        let (syntax, own_release) = match self.named_release(syntax) {
            Some(named) => (named.syntax, named.own),
            None => (syntax.to_string(), None),
        };
        if own == syntax && own_release == self.own_release {
            return self.clone();
        }
        let mut rules = Rules { syntax: Some(syntax), own_release, ..(**self).clone() };
        layers::for_release(&mut rules, self.release_in_layers());
        Arc::new(rules)
    }

    /// Whether they stand in for those of another dialect, which has none, so that what they say of programs is not told of its
    /// sources. A version of the same dialect whose storage rules are not known has them as its own.
    pub fn stand_in(&self) -> bool {
        let family = |name: &str| name.split(':').next().unwrap_or_default().to_ascii_uppercase();
        self.stands_in_for.as_deref().is_some_and(|name| family(name) != family(self.syntax.as_deref().unwrap_or_default()))
    }

    /// The library of run-time routines of the compiler.
    pub fn library(&self) -> Option<libraries::Library> {
        libraries::Library::of(self.stands_in_for.as_deref().or(self.syntax.as_deref()))
    }

    /// The keys of the rules which have no value.
    pub fn missing(&self) -> Vec<&'static str> {
        // With even boundaries those of the usages, and where slack bytes go, do not count.
        let is_even = self.storage.sync.boundaries == Some(Boundaries::Even);
        let counts = |k: &str| !is_even || matches!(k, "storage.sync.boundaries" | "storage.sync.groups") || !(k.starts_with("storage.sync.") || k == "storage.placing");
        file::keys().filter(|k| !self.known.contains_key(*k) && counts(k)).collect()
    }

    /// The keys of those which are only assumed. Not `run.program-names` where the page of CASE has the value of the built-in file.
    pub fn assumed(&self) -> impl Iterator<Item = &str> {
        let is_told = self.known.get("run.program-names").is_some_and(|k| k.file == "MF-run") && self.mf_page_has_nocase();
        self.with_evidence(&[Evidence::Assumed]).filter(move |k| *k != "run.program-names" || !is_told)
    }

    /// [MF] Whether NOCASE is the default of CASE by the page of the version (docs/evidence/micro-focus.md#mf-case-default): up to level
    /// 15 it is, on UNIX too (cyadir of Object COBOL 4.1 and Server Express, rhcdir1r of Reuze Developer 6.0d); levels 16 and 17, 2.1 to 2.2
    /// Update 1, have CASE and name no platform; from 2.2 Update 2 on it is NOCASE on Windows and CASE on UNIX (HRCDRHCDIR1R).
    fn mf_page_has_nocase(&self) -> bool {
        match self.mf_level() {
            Some(..=15) => true,
            Some(16 | 17) => false,
            _ => self.platform == Some(Platform::Windows),
        }
    }

    fn with_evidence(&self, which: &'static [Evidence]) -> impl Iterator<Item = &str> {
        self.known.iter().filter(|(_, k)| k.evidence.is_some_and(|e| which.contains(&e))).map(|(key, _)| key.as_str())
    }

    /// Whether a rule which is only assumed, or left open, can change what the semantic analysis
    /// finds. These are all but those of what programs do at run time, and of those only the four
    /// which the analysis reads: `run.pointers` matters only where it is that of GnuCOBOL (see
    /// `uses.rs`), and the others wherever they are known.
    pub fn analysis_uncertain(&self) -> bool {
        self.with_evidence(&[Evidence::Assumed, Evidence::Open]).any(|key| match key {
            "run.pointers" => self.run.pointers == Some(Pointers::GnuCobol),
            "run.quote" => self.run.quote_is_apostrophe.is_some(),
            "run.objects" => self.run.objects.is_some(),
            "run.files.variable-contents" => self.run.variable_contents.is_some(),
            key => !key.starts_with("run."),
        })
    }

    /// These rules as if nothing was known of what is only assumed, or left open.
    /// `None` if there is no such rule. What is different with them is not certain.
    pub fn without_assumed(&self) -> Option<Rules> {
        let mut uncertain = self.with_evidence(&[Evidence::Assumed, Evidence::Open]).peekable();
        uncertain.peek()?;
        let mut rules = self.clone();
        uncertain.for_each(|key| file::forget(&mut rules, key));
        Some(rules)
    }
}

/// How the item after RETURNING or GIVING of a CALL comes back between two programs: see [`Rules::result_of_call`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultOfCall {
    /// [MF] The item of the header has the storage of that of the CALL (HRLHLHDPF602, HRLHLHPDF804).
    Storage,
    /// [RM] It is one more argument of USING (RM/COBOL Language Reference 12, p. 283).
    Argument,
    /// It is only output: the CALL gets the final value of the item of the header (Enterprise COBOL 6.4 Language Reference SC27-8713-03,
    /// p. 323; ILE COBOL Reference 6.1, p. 323; NetCOBOL B1WD-3304-05ENZ0, p. 64; COBOL2002 3021-3-605-50, pp. 324, 326 of the PDF;
    /// ISO/IEC FCD 1989:20xx (2010), p. 419).
    Back,
    /// No page tells what comes back. ACUCOBOL-GT moves RETURN-CODE to the item (Reference Manual 8.1.3, p. 6-116).
    Unknown,
}

impl ResultOfCall {
    /// By the name of a dialect, with or without its version. `None`: nobody has decided it for this one, which the test
    /// `result_of_call_of_each_dialect` of cobaltite-grammars finds.
    pub fn of(dialect: &str) -> Option<ResultOfCall> {
        let (name, version) = dialect.split_once(':').map_or((dialect, None), |(name, version)| (name, Some(version)));
        Some(match (name.to_ascii_uppercase().as_str(), version) {
            ("MF", _) => ResultOfCall::Storage,
            ("RM", _) => ResultOfCall::Argument,
            // The standard of 1985 has no RETURNING.
            ("ISO", Some("1985")) => ResultOfCall::Unknown,
            ("IBM" | "ILE" | "FUJITSU" | "HITACHI" | "ISO", _) => ResultOfCall::Back,
            ("GC" | "ACU" | "TANDEM", _) => ResultOfCall::Unknown,
            _ => return None,
        })
    }

    /// As the summary of a program in the graph has it.
    pub fn name(self) -> &'static str {
        match self {
            ResultOfCall::Storage => "storage",
            ResultOfCall::Argument => "argument",
            ResultOfCall::Back => "back",
            ResultOfCall::Unknown => "unknown",
        }
    }
}

/// Whether `PIC X(n)` with COMP-5 is a number, see [`Rules::comp_5_characters`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comp5Characters {
    Text,
    Number,
    NumberWithoutLevel88,
}

/// The compilers whose rules are built in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dialect {
    /// IBM Enterprise COBOL for z/OS, 31-bit addressing.
    #[default]
    Ibm,
    MicroFocus,
    /// Fujitsu NetCOBOL, 32-bit.
    Fujitsu,
    Fujitsu64,
    /// Hitachi COBOL2002, 32-bit.
    Hitachi,
    Hitachi64,
    /// GnuCOBOL with `-std=default`, 64-bit.
    GnuCobol,
    /// The COBOL 85 standard. What it leaves open is as with `GnuCobol`.
    Iso1985,
    /// RM/COBOL 12.
    Rm,
}

impl Dialect {
    /// In the order of their declaration.
    pub const ALL: [Dialect; 9] = [
        Dialect::Ibm,
        Dialect::MicroFocus,
        Dialect::Fujitsu,
        Dialect::Fujitsu64,
        Dialect::Hitachi,
        Dialect::Hitachi64,
        Dialect::GnuCobol,
        Dialect::Iso1985,
        Dialect::Rm,
    ];

    /// That of its rule file.
    pub fn name(self) -> &'static str {
        match self {
            Dialect::Ibm => "IBM",
            Dialect::MicroFocus => "MF",
            Dialect::Fujitsu => "FUJITSU",
            Dialect::Fujitsu64 => "FUJITSU64",
            Dialect::Hitachi => "HITACHI",
            Dialect::Hitachi64 => "HITACHI64",
            Dialect::GnuCobol => "GC",
            Dialect::Iso1985 => "ISO1985",
            Dialect::Rm => "RM",
        }
    }
}
