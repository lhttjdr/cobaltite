//! Part of `options.rs`: the types of the Settings, the Flags and the Effect, and reading them into a program (docs/execution/semantic-rules.md).

#[allow(unused_imports)]
use super::*;
use std::collections::BTreeSet;

/// A directive which can have options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// What is after `CBL` or `PROCESS`.
    Process(String),
    /// What is after `$SET` or `>>SET`.
    Set(String),
    /// Another one, by its name: `PROPAGATE`.
    Other(String),
}

/// An encoding of SOURCE-ENCODING and RUNTIME-ENCODING of Micro Focus, by what it does to
/// characters other than ASCII: the code pages ANSI and OEM of the system, and UTF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Ansi,
    Oem,
    Utf,
}

/// CURRENT-DATE of Micro Focus: the form of the special register with that name (HRCDRHCDIR2C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrentDate {
    /// "MMDDYY", its default: MM/DD/YY (HRLHLHCLANU020).
    MonthFirst,
    /// "DDMMYY", "in European format": DD/MM/YY.
    DayFirst,
    /// "MMDDYYYY", the default of Server Express 2.0 and 2.2 (cyadir), and "DDMMYYYY": how the 8 characters have a year of four digits is
    /// the point UDI082.
    MonthFirstLongYear,
    DayFirstLongYear,
}

/// DISPSIGN of Micro Focus: where DISPLAY has the sign with a dialect of the IBM mainframe (GUID-D16C5A95, gwe1742953112886).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplaySign {
    /// "COMPAT", its default: unformatted, as on the mainframe.
    Compat,
    /// "SEP": always in front.
    Sep,
    /// "ROCKET", from 11.0 on: by the data definition, as without such a dialect.
    Rocket,
}

/// Where a directive is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// From outside the source: the command line, the files of directives. As before all, but
    /// for those which cannot be in `$SET`.
    Outside,
    BeforeAll,
    BetweenPrograms,
    InProgram,
}

/// DB and PASS of the SQL directive of Micro Focus, as they are written: with INIT the data source of ODBC and the login of
/// the connection at the start (njx1742952484881, kwt1742952485167 of Visual COBOL 12.0).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SqlLogin {
    pub source: Option<String>,
    /// `userid.password`, `password`, or the name of a secret of the vault, `MFV_...`.
    pub login: Option<String>,
}

/// PROTOTYPE of Micro Focus (HRCDRHCDIR7K): how a CALL is compared with its call prototype.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrototypeCheck {
    pub level: PrototypeLevel,
    /// REQUIRED: a CALL needs a prototype.
    pub is_required: bool,
    /// Of the messages on what does not fit.
    pub severity: PrototypeSeverity,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrototypeLevel {
    /// Binary items BY VALUE and after RETURNING can have another size than in the prototype.
    #[default]
    Relaxed,
    Normal,
    /// The attributes of the parameters are not taken from the prototype either.
    Strict,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrototypeSeverity {
    Info,
    Warning,
    #[default]
    Error,
    Severe,
}

/// What a program is compiled with.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub rules: Arc<Rules>,
    /// [MF] Why RETURN-CODE is not known, where P64 left `run.return-code` so (see `p64_return_code`), for the
    /// message which refuses the run.
    pub return_code_unknown: Option<String>,
    /// [MF] Whether an address has 4 or 8 bytes is not told: P64 is the default on 64-bit UNIX, NOP64 on Windows
    /// (HRCDRHCDIR92, sfv1742952353399), and neither a directive nor a rule file nor the platform says which. The rules have the
    /// 4 of NOP64, with which a program goes on as long as the size does not show; where it does it is refused with
    /// [`Settings::address_untold_why`].
    pub address_untold: bool,
    /// [MF] The same for RETURN-CODE, which P64 gives 8 bytes (HRCDRHCDIR92, HRCDRHCDIR5S).
    pub return_code_untold: bool,
    /// All programs are INITIAL.
    pub is_initial: bool,
    /// The symbol in pictures, if the program does not tell one.
    pub currency: Option<char>,
    /// PIC N without a USAGE is DISPLAY-1. `None`: nothing was told.
    pub n_is_dbcs: Option<bool>,
    /// DBCS of Micro Focus: its level, 0 with NODBCS. `None` if no directive gave it, when the
    /// default is that of the platform, see [`Settings::dbcs_level`] (HRCDRHCDIR2I).
    pub dbcs: Option<u8>,
    /// DBSPACE of Micro Focus: a DBCS space is the one of the system, which is that of the code set;
    /// with NODBSPACE it is x"2020". The default from MF"8" on (HRCDRHCDIR2J).
    pub dbcs_space: bool,
    /// A directive has turned DBSPACE on or off, so that MF"7" and below, whose default is NODBSPACE, leave it (HRCDRHCDIR2J).
    pub dbcs_space_given: bool,
    /// DBSPACE"MIXED" of Micro Focus, which sets DBSPACE: in IF, EVALUATE and PERFORM UNTIL a data item is equal to
    /// SPACE also with DBCS spaces and spaces of one byte mixed, and of two data items of different lengths the rest
    /// of the longer is compared with SPACE so (HRCDRHCDIR2J). DBSPACE and NODBSPACE turn it off.
    pub dbcs_space_mixed: bool,
    /// DBCSSOSI of Micro Focus: DBCS literals have shift-out and shift-in characters around them
    /// (HRCDRHCDIR8M). NODBCSSOSI is the default.
    pub dbcs_sosi: bool,
    /// DBCHECK of Micro Focus, the default: a DBCS literal with an invalid 16-bit DBCS character is
    /// syntax error 1048; NODBCHECK turns the check off (HRCDRHCDIR2H).
    pub dbcs_check: bool,
    /// NCHAR"2" of Micro Focus, which JAPANESE is the same as: PIC N is of class NCHAR, of the code set of the
    /// locale, and DBSPACE is set (HRCDRHCDIR4J, HRCDRHCDIR8V, HRCDRHCDIR2J). NONCHAR is the default.
    pub nchar: bool,
    /// The directive DBCS of Micro Focus with a level is in effect, which NCHAR excludes (HRCDRHCDIR4J). Other
    /// directives which set DBCS "immediately" (see [`Settings::take_dbcs`]) do not count: the default
    /// LANGLEVEL"24" itself sets DBCS"3" and DBSPACE at once, as every level above 7 does (HRCDRHCDIR4E), so
    /// the exclusion can only be of a DBCS which the program or the user gives.
    pub dbcs_given: bool,
    /// `QUALIFY(EXTEND)` of IBM: a name with the names of all the groups which it is in, none
    /// for an item of level 01, is the one meant, even if another has these names among more.
    /// Otherwise a name must be unique by the rules of the standard of 1985, as with
    /// `QUALIFY(COMPAT)`, IBM's default, and as cobc 3.2 does with any `-std`.
    pub completes_qualifiers: bool,
    /// DYNAM of IBM: CALL with a literal loads the program, as CALL with an item does.
    pub is_dynamic: bool,
    /// ZWB of IBM, its default: a signed zoned integer is compared with characters
    /// without its sign. With NOZWB its sign stays in the last digit ("ZWB" in the
    /// Programming Guide of 6.4, "Alphanumeric comparisons" in the Language Reference).
    pub removes_signs: bool,
    /// NOADV of IBM: the first byte of each record of a file which is written with
    /// ADVANCING is the place of the control character for the printer, and not
    /// printed. With ADV, the default, the compiler adds that byte ("ADV" in the
    /// Programming Guide of 6.4).
    pub has_control_byte: bool,
    /// VLR of IBM: `Some(true)` with VLR(COMPAT), when READ tells a record of another
    /// length by the RECORD VARYING clause, `Some(false)` with VLR(STANDARD), its default,
    /// when it does by the records of the program ("VLR" in the Programming Guide of 6.4).
    /// `None` for others.
    pub checks_varying: Option<bool>,
    /// SSRANGE(ZLEN) of IBM: reference modification can have the length 0 when the program
    /// is executed. Otherwise the length has to be at least 1, as the Language Reference wants
    /// ("SSRANGE" in the Programming Guide of 6.4, "Reference modification" in the Language
    /// Reference of 6.4).
    pub allows_empty_parts: bool,
    /// SSRANGE"2" and "3" of Micro Focus, and SSRANGE without a value from 3.0 on: a reference modification has to end
    /// within its item (HRCDRHCDIR6Q). With "1" and NOSSRANGE, the default, one of an item of LINKAGE only has to stay in the
    /// storage which the item is in; see [`Settings::lets_parts_leave_linkage`].
    pub checks_part_ends: bool,
    /// BOUND of Micro Focus, its default: a subscript which leaves its table ends the run (HRCDRHCDIR1H). CHECK and SSRANGE set it
    /// too, and NOCHECK sets NOBOUND (HRCDRHCDIR8E, HRCDRHCDIR6Q).
    pub checks_bounds: bool,
    /// BOUNDOPT of Micro Focus, its default: with NOBOUND, a subscript of USAGE DISPLAY has only as many digits as the number of
    /// occurrences (HRCDRHCDIR1I).
    pub cuts_subscripts: bool,
    /// INITPTR or NOINITPTR of Micro Focus, if one is given: see [`Settings::initializes_pointers`].
    pub init_pointers_given: Option<bool>,
    /// FASTINIT of Micro Focus, its default from 3.0 on, which DIALECT"MF" sets as well from 3.0 on (HRCDRHCDIRB7; not in 2.1 to 2.3 Update 2): in a table of groups
    /// which INITIALIZE goes through, the FILLER items, pointers and object references of the
    /// first element are given to the others (HRLHLHPDF90B, and the page FASTINIT in Visual
    /// COBOL 8.0). NOFASTINIT is the default up to 2.3 Update 2 (GUID-4ADDAE29 of 2.1 to 2.3 Update 2), and
    /// the levels before 16 have no FASTINIT (see `directives/MF.toml`). False for others.
    pub fast_init: bool,
    /// OOCTRL W of Micro Focus: `Some(true)` with +W, by which the WORKING-STORAGE of an object or
    /// class object is its object storage, `Some(false)` with -W. `None` when no OOCTRL gives it,
    /// as the manuals do not agree on the default (see `object_controls`).
    pub object_working_storage: Option<bool>,
    /// OOCTRL P of Micro Focus: +P "make[s] parameter type information available to the run-time
    /// system", for COM, and so "the number of parameters in any method called or declared is
    /// limited to 31, plus an optional return value" (optrbl of Server Express 4.0 SP2,
    /// HRCDRHCDIR4U of Visual COBOL 8.0 and 11.0). Its default is -P.
    pub parameter_types: bool,
    /// OOCTRL N of Micro Focus: `Some(true)` with +N, by which the class methods are in a CLASS-OBJECT
    /// paragraph (format 1 of the class body), `Some(false)` with -N, by which they and the class
    /// data are in the class body itself (format 2; 17.4 "Class-body" of lrooxt in Object COBOL 4.1,
    /// Net Express 3.0 to 4.0 and Server Express 2.0 and 2.2 SP1). `None` when no OOCTRL gives it: a
    /// class body is then read in the format which it has, as the two cannot be mistaken.
    pub class_object_paragraph: Option<bool>,
    /// NATIVE"EBCDIC" of Micro Focus: comparisons are in the order of EBCDIC (HRCDRHCDIR4I).
    /// CHARSET"EBCDIC" sets it at the end (HRCDRHCDIR1T), and then the data is EBCDIC and the
    /// order that of its bytes; otherwise it is not supported.
    pub native_ebcdic: bool,
    /// MS of Micro Focus, also IBM-MS and PC1: the syntax and behaviour of Microsoft COBOL V1.0 and
    /// V2.0 (HRLHLHDMSO01 of Visual COBOL 3.0 to 11.0; lhdmso01 of Net Express 5.0). The special
    /// registers LIN and COL are declared, each `PIC S9(4) COMP` (HRLHLHDMSO01U902).
    pub ms: bool,
    /// The SQL directive of Micro Focus, which is OpenESQL, as DBMAN=ODBC is its default for native code
    /// (HRDBRHSQLO0H of Visual COBOL 11.0), with what its options change. `None`: NOSQL, the default.
    pub open_esql: Option<OpenEsqlOptions>,
    /// ERRORMAP of the SQL directive: the name of the error map of OpenESQL (GUID-E6B632EE).
    pub error_map: Option<String>,
    /// DB and PASS of the SQL directive, for INIT.
    pub sql_login: SqlLogin,
    /// ACCEPTREFRESH of Micro Focus (HRCDRHCDIR10): before ACCEPT of an item of the SCREEN
    /// SECTION, the items in it with USING get the value of their item, and those with TO are
    /// emptied. MS, IBM-MS and PC1 set it.
    pub accept_refresh: bool,
    /// FLAG and FLAGAS of Micro Focus: the dialect of which it flags what it lacks, and how.
    /// The grammars know what OSVS, DOSVS and VSC2 lack; with the others such flags as errors
    /// are refused, as what fails to compile is not known.
    pub flag: Option<String>,
    pub flag_as: Option<char>,
    /// FLAGSTD of Micro Focus with the subset of the standard of 1985 it names, `M`, `I` or `H`, or
    /// NOFLAGSTD: what is not of that subset and the optional modules it names is flagged
    /// (HRCDRHCDIR3E).
    pub flag_std: Option<char>,
    /// FLAGCD of Micro Focus up to level 12, which flags directives in conflict with the dialect of FLAG
    /// (cyadir of Object COBOL 4.1 and Server Express 1.0 to 4.0 SP2): its severity, `Some(None)` without
    /// one, when that of FLAGAS counts. `None`: NOFLAGCD.
    pub flag_cd: Option<Option<char>>,
    /// ZEROLENGTHFALSE of Micro Focus: two groups of length 0, or one and a figurative
    /// constant, are not equal (HRCDRHCDIR7G). Otherwise they are.
    pub zero_length_false: bool,
    /// FP-ROUNDING of Micro Focus, but with "ISO2002": all receivers of an arithmetic statement are
    /// rounded if one of the sending items is in floating point (HRCDRHCDIR8R).
    pub rounds_after_floating: bool,
    /// FP-ROUNDING of Micro Focus, but with "ISO2002" and "OSVS": all receivers of an arithmetic statement are
    /// rounded if one of them is in floating point (HRCDRHCDIR8R).
    pub rounds_with_floating_receiver: bool,
    /// TRUNCCALLNAME of Micro Focus: the names which CALL and CANCEL call are cut to so many
    /// characters (HRCDRHCDIR99).
    pub call_names_cut: Option<usize>,
    /// DPC-IN-SUBSCRIPT of Micro Focus: with DECIMAL-POINT IS COMMA, a comma in a subscript is a
    /// decimal point (HRCDRHCDIRCG).
    pub comma_in_subscripts: bool,
    /// DPC-IN-DATA of Micro Focus: whether DECIMAL-POINT IS COMMA counts for the numbers which XML
    /// GENERATE and JSON GENERATE write (GUID-CBAA6E54 of Visual COBOL 11.0). Its default, "XML", is
    /// that of Enterprise COBOL, whose JSON GENERATE writes a period "regardless of" the clause, and whose
    /// XML GENERATE writes numbers as if moved to numeric-edited items (Language Reference of 6.4).
    pub comma_in_xml: bool,
    pub comma_in_json: bool,
    /// RTNCODE-TYPE"COMP5" of Micro Focus: RETURN-CODE is COMP-5, not COMP (GUID-A34A0AD2 of Visual
    /// COBOL 11.0), in the size which RTNCODE-SIZE gives.
    pub return_code_comp5: bool,
    /// NOMF of Micro Focus, or NOLANGLEVEL: none of its own reserved words, which the grammars
    /// do (HRCDRHCDIR4E).
    pub no_mf: bool,
    /// The level which LANGLEVEL, MFLEVEL or MF of Micro Focus gives (HRCDRHCDIR4E); none is that of the release.
    pub given_mf_level: Option<u8>,
    /// FOLD-CALL-NAME"UPPER" of Micro Focus: the names of CALL, CANCEL and PROGRAM-ID are in upper
    /// case (HRCDRHCDIR3F). They are with NOCASE anyway, see [`ProgramNames::AnyCase`](crate::ProgramNames); with
    /// CASE they are [`ProgramNames::UpperCaseButSet`](crate::ProgramNames).
    pub folds_call_names: bool,
    /// FOLD-CALL-NAME"LOWER": the same in lower case, which makes [`ProgramNames::LowerCase`](crate::ProgramNames)
    /// of `AnyCase`, and `LowerCaseButSet` with CASE.
    pub folds_to_lower: bool,
    /// What the rule `run.program-names` was before FOLD-CALL-NAME changed it, which it is again without the directive. `None` for a
    /// folded value of a rule file, which stays.
    pub names_before_folding: Option<ProgramNames>,
    /// FDCLEAR of Micro Focus, or FDCLEAR"1", before the first SELECT: after each WRITE the
    /// record area of its file has the value of DEFAULTBYTE, unless the file has SAME RECORD AREA
    /// (HRCDRHCDIR35). Where it is set between SELECT clauses it is refused.
    pub clears_after_write: bool,
    /// ACU of Micro Focus, which DIALECT"ACU" sets: the syntax of ACUCOBOL-GT, where it means
    /// something else than for Micro Focus (GUID-338E190E, GUID-E09B1605).
    pub acu: bool,
    /// The dialect which DIALECT of Micro Focus set last, as named in `directive-sets/MF.toml`; empty without one. With
    /// DIALECT"ACU" a name with a sub-path is looked for in the locations of COBDATA (HRENRHENVV01).
    pub mf_dialect: &'static str,
    /// DISPLAY"CRT" of Micro Focus, which DIALECT"ACU" and DIALECT"RM" set: a DISPLAY without UPON is
    /// as with UPON CRT (GUID-4A9B6F3D). DISPLAY"CONSOLE", its default, sets it back.
    pub displays_on_crt: bool,
    /// HOST-NUMMOVE of Micro Focus: a MOVE from a numeric item of USAGE DISPLAY whose
    /// characters are not valid stops the program, as the page tells only that it is like the
    /// mainframe for "a subset" of such moves (HRCDRHCDIR8U). Valid numbers are moved as without it.
    pub host_num_move: bool,
    /// DE-EDIT"1" of Micro Focus: a MOVE from a numeric-edited item to a number or another such item takes its digits as they
    /// stand, not by its picture (HRCDRHCDIR2K).
    pub de_edit_ignores_picture: bool,
    /// HOST-NUMCOMPARE of Micro Focus: the same for comparisons of such items (HRCDRHCDIR8T).
    pub host_num_compare: bool,
    /// SPZERO of Micro Focus, at this place of the source: a space in a numeric item of USAGE DISPLAY is the digit 0 where a
    /// statement compiled with it uses the value of the item (HRCDRHCDIR64). "$SET: Any", Phase Both: each statement has
    /// its own, see `Program::spaces_zero` of cobaltite-semantics.
    pub spaces_zero: bool,
    /// LEVEL78-PREC of Micro Focus, at this place of the source: the operators in the VALUE of a level 78 have the order of
    /// arithmetic expressions, not one after the other from left to right (chq1747658133654 of Visual COBOL 11.0). "$SET: Any":
    /// each level 78 has its own, see `Program::normal_order` of cobaltite-semantics.
    pub constants_in_normal_order: bool,
    /// BINLIT of Micro Focus, at this place of the source: `Some(true)` if b"" literals are booleans, `Some(false)` if numbers;
    /// `None`, not given, is NUMERIC, but an item of PICTURE 1 sets BOOLEAN from there on (GUID-9B910ADC), see
    /// `Program::boolean_literals` of cobaltite-semantics.
    pub binary_literals_are_boolean: Option<bool>,
    /// CURRENT-DATE of Micro Focus, at this place of the source.
    pub current_date: CurrentDate,
    /// ACUSYNC of Micro Focus: SYNCHRONIZED puts binary items on the boundaries of ACUCOBOL-GT, and groups with them on that of
    /// their most restrictive one, a multiple of which is their length (GUID-363C40C7), see `layout.rs` of cobaltite-semantics.
    pub synchronizes_groups: bool,
    /// PERFORM-TYPE of Micro Focus other than "MF": how many PERFORMs which end at the same place
    /// can be active at once, 2 for "OSVS" and those like it, 1 for "RM" (HRCDRHCDIR53). `None`
    /// with "MF", the default.
    pub perform_depth: Option<usize>,
    /// STICKY-PERFORM of Micro Focus, which counts only with PERFORM-TYPE"OSVS" and "RM"
    /// (HRCDRHCDIR6T).
    pub sticky_perform: bool,
    /// AREACHECK of Micro Focus: a word of the procedure division in area A is the name of a
    /// paragraph or section (HRCDRHCDIR8F), see cobaltite-ir.
    pub area_check: bool,
    /// STICKY-LINKAGE of Micro Focus: `Some(true)` with STICKY-LINKAGE"1", when a call unlinks only
    /// the parameters of the records of the LINKAGE SECTION, `Some(false)` without it, when it
    /// unlinks all (HRCDRHCDIR6S). `None` for others.
    pub keeps_links: Option<bool>,
    /// STICKY-LINKAGE"2" of Micro Focus: a call keeps the links of all records of the LINKAGE SECTION, also of the
    /// parameters which it does not pass, unless the program is in its initial state, at its first call or after a
    /// CANCEL (HRCDRHCDIR6S). [`Settings::keeps_links`] is then `Some(true)` as well.
    pub keeps_all_links: bool,
    /// IDENTIFIERLEN of Micro Focus: how much of a name counts, 30 or 31 characters, or 62 or 128
    /// bytes, its default (GUID-E0DE015B). `None` for others.
    pub identifier_length: Option<usize>,
    /// NODYNAM of Micro Focus: CANCEL does nothing, whether the program was called with a literal or
    /// an item (HRCDRHCDIR8O). DYNAM is its default.
    pub ignores_cancel: bool,
    /// MAPNAME of Micro Focus: the names of the outermost programs and those of CALL with a literal
    /// are made those of OS/VS COBOL (HRCDRHCDIR8X), see [`mapped_name`].
    pub maps_names: bool,
    /// PROGID-INT-NAME of Micro Focus: the executable file has the name in PROGRAM-ID, and not that of the source (HRCDRHCDIR9H).
    pub executable_has_program_id: bool,
    /// PROGID-COMMENT of Micro Focus: the text behind the program name is a comment of its own (HRCDRHCDIR94). The parser asks the
    /// directive itself; this is for what is told of the comment.
    pub program_id_comment: bool,
    /// [MF] What GNT, INT and OBJ name as the executable file, each with its directive (HRCDRHCDIR3R). Not those without a value.
    pub executable_files: Vec<(String, String)>,
    /// BYTE-MODE-MOVE of Micro Focus: a MOVE of characters to an item which starts within the source
    /// moves one byte after the other, so that what was moved is moved again (HRCDRHCDIR8G).
    pub byte_mode_move: bool,
    /// HOSTCONTZERO of Micro Focus: with RECORD CONTAINS 0 the length of the records is that of
    /// the catalog of Enterprise Server (HRCDRHCDIRCT), so such files are refused.
    pub length_from_catalog: bool,
    /// RDW of Micro Focus: the 4 bytes before the record area of a sequential file with records of varying length have the
    /// length of the record which READ gave (HRCDRHCDIR95), which a subscript of 0 or less reaches; see `Reach` of
    /// cobaltite-ir. Pointers, which could point to a record of another program, cannot go up or down.
    pub record_words: bool,
    /// MFSYNC of Micro Focus: the largest boundary, 2, 4 or 8, of a binary item of 2, 4 or 8 bytes with SYNCHRONIZED, which goes on
    /// one of its size up to this (HRCDRHCDIR83); 0: NOMFSYNC, the default.
    pub synchronizes_up_to: u64,
    /// NATIVE-FLOATING-POINT of Micro Focus: COMP-1 and COMP-2 are IEEE whatever the environment variable
    /// MAINFRAME_FLOATING_POINT and the run-time tuner mainframe_floating_point say; with NONATIVE-FLOATING-POINT, its
    /// default, they decide (HRCDRHCDIRBD of Visual COBOL 8.0 and 11.0; HCOMCMFLTPS002 and HCOMCMFLTPS007 of Enterprise
    /// Developer 11.0). IEEE is the only format here, so all it changes is that a run can start which those would
    /// have refused: see `configuration::start` of cobaltite-runtime.
    pub native_floats: bool,
    /// COBFSTATCONV of Micro Focus: the module which the environment variable COBFSTATCONV names converts the file statuses
    /// (HRCDRHCDIR1W). That module is not called here, so a run of such a program is refused where the variable is set: see
    /// `outside::refuse_status_converter` of cobaltite-runtime. Without the variable nothing is converted.
    pub converts_file_status: bool,
    /// HOSTFD of Micro Focus: the record area of a file is there only while the file is open, not for EXTERNAL and SORT
    /// files and those of SAME RECORD AREA (HRCDRHCDIR8S). With NOHOSTFD, its default, the area is there always.
    pub hostfd: bool,
    /// INDD of Micro Focus, as it was given or set by DIALECT: ACCEPT without FROM or from SYSIN reads a file (HRCDRHCDIR3O).
    /// `None` with NOINDD, its default.
    pub indd: Option<String>,
    /// OUTDD of Micro Focus: DISPLAY without UPON or upon SYSOUT, EXHIBIT and TRACE write to a file (HRCDRHCDIR4Z).
    pub outdd: Option<String>,
    /// STICKY-LINKAGE without a value, which its page does not have (HRCDRHCDIR6S), but the lists of some dialects from 2.1 to
    /// 2.2 Update 1: whether it is that with "1" or "2" is not told. `keeps_links` is then that of both.
    pub links_untold: bool,
    /// DISPSIGN of Micro Focus. It counts with the dialects of the IBM mainframe only (GUID-D16C5A95), see `Settings::show_signs`.
    pub display_sign: DisplaySign,
    /// [MF] Which of `MAINFRAME_WORDS` are on without a DIALECT, see `Settings::show_signs`.
    pub mainframe_words: BTreeSet<&'static str>,
    /// The rule `run.display-numbers` without a dialect or directive of the IBM mainframe, while one of them decides it, and where it is
    /// from: a rule file may have it.
    pub shown_before_dialect: Option<(crate::run::Shown, Option<Known>)>,
    /// TRACE of Micro Focus: READY TRACE shows the names of the paragraphs and sections as they are
    /// executed, in a way which is not told, so that it is refused. With NOTRACE, its default, READY
    /// TRACE and RESET TRACE do nothing (HRCDRHCDIR71).
    pub traces: bool,
    /// IGNOREEXEC of Micro Focus: the EXEC statements of the procedure division are comments
    /// (GUID-BD48A3B0). The parser takes them out, see `Dialect::drop_ignored_exec` in
    /// cobaltite-grammars; here it only counts as a change.
    pub ignores_exec: bool,
    /// Directives of Micro Focus which are on by default, and what their NO forms change: see [`Flag`].
    pub flags: Flags,
    /// SOURCE-ENCODING of Micro Focus: the encoding of the source, ANSI by default (OEM up to 2.3 Update 1, see
    /// `directives/MF.toml`), which a byte order mark makes UTF (GUID-8D8BB85B). The source is read as the
    /// project tells here.
    pub source_encoding: Encoding,
    /// RUNTIME-ENCODING of Micro Focus: how alphanumeric data is encoded (GUID-12D27CD2). Without
    /// it as the source, but UTF-8 for any UTF.
    pub runtime_encoding: Option<Encoding>,
    /// Whether the encoding of the source is not known, as it is not known whether the file began
    /// with a byte order mark.
    pub source_unknown: bool,
    /// SOURCETABSTOP of Micro Focus: `Some(Some(n))` with stops every n columns, `Some(None)`
    /// with NO-SOURCETABSTOP, `None` without either, which is "8". A tab is padded with spaces to
    /// its stop, also in a literal, but with NO-SOURCETABSTOP, where it stays x"09" (HRCDRHCDIRCE).
    /// The parser does that, see `Dialect::characters` in cobaltite-grammars; this only tells
    /// whether `$SET` with it changes something.
    pub tab_stop: Option<Option<u32>>,
    /// REPORT-LINE of Micro Focus: how long a line of a report can be, 256 by default (HRCDRHCDIR5M).
    pub report_line: usize,
    /// RM of Micro Focus: `Some(false)` with RM, `Some(true)` with RM"ANSI", `None` with NORM, its default
    /// (HRCDRHCDIR5R). What it changes besides the directives it sets is in cobaltite-ir.
    pub rm: Option<bool>,
    /// The sign which a numeric item had without SIGN before RM set it, which NORM sets back.
    pub sign_before_rm: Option<Option<crate::DefaultSign>>,
    /// SEQUENTIAL"LINE" of Micro Focus, which RM sets: files whose organization is sequential,
    /// told or not, are line sequential (HRCDRHCDIR5X). SEQUENTIAL"RECORD" is its default.
    pub sequential_lines: bool,
    /// SEQUENTIAL"ADVANCING" of Micro Focus (HRCDRHCDIR5X): a sequential file, told so or not, is a line advancing
    /// file, as with LINE ADVANCING FILE.
    pub sequential_advancing: bool,
    /// ASSIGN-PRINTER with the empty value, `()` or `""`, of Micro Focus: a file which is ASSIGN TO PRINTER without the
    /// name of a file is one with the file-name of its SELECT, "the same behavior as including" `select filename-1 assign
    /// to printer filename-1` (HRCDRHCDIR1E; sej1742953123279). It counts for the clauses after it ("$SET: Any"), see
    /// `Program::assigned` of cobaltite-semantics.
    pub names_printer_files: bool,
    /// ASSIGN-PRINTER with the name of a file, of Micro Focus, as it is written: the file of such a clause, "directed to the
    /// filename specified" (HRCDRHCDIR1E; sej1742953123279). It counts as [`Settings::names_printer_files`] does, and the later
    /// of the two alone.
    pub printer_file: Option<String>,
    /// PRINT-EXT of Micro Focus, as it is written: the extension which that name gets (HRCDRHCDIR58). Without
    /// [`Settings::names_printer_files`] it does nothing.
    pub print_extension: Option<String>,
    /// EXITPROGRAM"GOBACK" of Micro Focus: EXIT PROGRAM is as GOBACK, so that in the main program it
    /// ends the run (GUID-4C982429). EXITPROGRAM"ANSI", its default, goes on there.
    pub exit_program_goes_back: bool,
    /// RESTRICT-GOTO of Micro Focus: a GO TO out of the section it is in is an error (GUID-52D8FC04).
    pub restricts_go_to: bool,
    /// OLDNEXTSENTENCE of Micro Focus: NEXT SENTENCE does what CONTINUE does (HRCDRHCDIR4Q).
    pub next_sentence_continues: bool,
    /// SWITCH-TYPE"1" of Micro Focus, its default: each program has switches of its own. They are as the run
    /// started when it is first called and after a CANCEL, and what it does to them is kept for its next
    /// call; what other programs do to theirs it does not see (HRCDRHCDIR6V). Otherwise all programs share them.
    pub own_switches: bool,
    /// SWITCH-TYPE"2" of Micro Focus: the switches are those of ISO 2002, which all programs of the run unit share; but
    /// "if A ends before B is called, what A changed is lost" (HRCDRHCDIR6V), and what is left then the page does not
    /// tell, so that a program which reads such a switch is refused when it does, see `Program::iso_switches` in
    /// cobaltite-ir. [`Settings::own_switches`] is then false.
    pub iso_switches: bool,
    /// NOKEYCHECK of Micro Focus: the file handler does not check at OPEN that the keys of an indexed file are those
    /// of the program, and only I/O which names a key that does not match gets 3/9 (HRCDRHCDIR3Z); see
    /// `Keyed::checks_keys` in cobaltite-ir. KEYCHECK, the default, gives 3/9 at OPEN.
    pub checks_keys: bool,
    /// KEYCHECK was written: a file which does not tell its keys is told when it is opened.
    pub key_check_given: bool,
    /// AUTOLOCK of Micro Focus, or FILESHARE, which is AUTOLOCK with WRITELOCK: files opened INPUT, I-O or EXTEND are shared
    /// with all others (HRCDRHCDIR1F, HRCDRHCDIR36), see `one_path` in cobaltite-runtime.
    pub shares_files: bool,
    /// WRITELOCK of Micro Focus, or FILESHARE: WRITE and REWRITE lock the record too, for a file which locks several records (HRCDRHCDIR7C,
    /// HRCDRHCDIR36), see `record_locks` in cobaltite-runtime.
    pub write_locks: bool,
    /// WRITETHROUGH or WRITETHRU of Micro Focus: each change of a file is on the disk before its statement has ended (HRCDRHCDIR7D), see
    /// `Connection` in cobaltite-runtime. It counts for the files whose SELECT is after it: see `Program::settings_of_select` in
    /// cobaltite-semantics.
    pub writes_through: bool,
    /// DETECTLOCK of Micro Focus, the default: a READ which locks nothing gets 9/068 too for a record which another file has locked
    /// (HRCDRHCDIR2N).
    pub detects_locks: bool,
    /// RETRYLOCK of Micro Focus: a READ is repeated until the record is free (HRCDRHCDIR5P). RM sets it. For which files:
    /// [`Settings::repeats_reads`].
    pub retries_locks: bool,
    /// The page of RETRYLOCK has it without effect only where three things come together, RM is one of them. No option changes it.
    pub retries_unless_rm: bool,
    /// The files of one run unit see the locks of each other for records: RUNITLOCKDETECT, whose default is ON from Server Express 5.0 on
    /// (HRFLRHEXFH1W). It is OFF up to Server Express 4.0 SP2 and in Net Express 3, and of the other products of that time no page is
    /// here. No option changes it.
    pub sees_record_locks: bool,
    /// LOCK MODE, SHARING, OPEN WITH LOCK, the phrases of READ for locks, COMMIT and ROLLBACK are those of Micro Focus (HRLHLHPDF209, HRLHLHPDFA07,
    /// HRLHLHPDFB03, HRLHLHPDF808, HRLHLHPDFB06). No option changes it.
    pub locks_files: bool,
    /// IDXFORMAT of Micro Focus, if it is given: the format in which indexed files are made or opened, which wins over
    /// that of the file handler configuration file (HRCDRHCDIR3N, HRFLRHEXFH15 of Visual COBOL 2.3 Update 2). Indexed
    /// files are kept here in a format of their own, which stands for the default, "0", and for "8", which the page
    /// makes the same; an OPEN of an indexed file with another format is refused, see `Keyed::index_format` in
    /// cobaltite-ir.
    pub index_format: Option<u8>,
    /// FILETYPE of Micro Focus: 0, its default, or 21, with which the statuses of files are those of RM/COBOL
    /// (BKCGCGRMSCS003). The format of indexed files, which it sets as well, is `index_format`.
    pub file_type: u8,
    /// COMP of Micro Focus without a value: what the code for COMP items does when a number does not fit them is not
    /// that of ANSI, and the page does not tell what it is (HRCDRHCDIR1Z), so that such a store is refused when it
    /// happens; see `Program::comp_overflow_undefined` in cobaltite-ir.
    pub comp_overflow_undefined: bool,
    /// ALPHASTART of Micro Focus: the number of the first character in the order of the computer, which the
    /// numbers in an ALPHABET clause count from, 1 (the default, as ANSI has it), 0 or any other integer the directive
    /// gives, "the number to be used": with 0 `66` is B, not A, with 2 it is @ (HRCDRHCDIR15; cyadir of Object COBOL
    /// 4.1 and Server Express 4.0 SP2). The numbers of a CLASS clause count from 1 whatever it is (HRLHLHPDF205).
    pub alphabet_start: u8,
    /// SYMBSTART of Micro Focus: the number of the first character in the collating sequence, which the numbers of
    /// SYMBOLIC CHARACTERS count from, 1 (the default, as ANSI has it), 0 (for older products) or any other integer
    /// the directive gives, "the number to use": with 0 `bee is 67` is C, not B, with 2 it is A (HRCDRHCDIR6W).
    pub symbol_start: u8,
    /// OLDBLANKLINE of Micro Focus: BLANK LINE in the screen section clears what is right of the item, as ERASE EOL
    /// does, not the whole line (HRCDRHCDIR4O).
    pub old_blank_line: bool,
    /// EXTINDEX of Micro Focus up to level 12: the index names of the tables of an EXTERNAL record are EXTERNAL
    /// themselves, the same in all programs which have them (cyadir of Object COBOL 4.1, 0107).
    pub external_indexes: bool,
    /// INIT-BY-TYPE of Micro Focus: the items of the WORKING-STORAGE SECTION without a VALUE have
    /// one by their type (GUID-FC6FFD2F), see cobaltite-ir.
    pub init_by_type: bool,
    /// OSVS of Micro Focus, which DIALECT"OSVS" sets: with INIT-BY-TYPE numeric edited items are zero.
    pub osvs: bool,
    /// RM-FILE-ERRORS of Micro Focus: 1 or 2, or 0 with NORM-FILE-ERRORS, its default (GUID-E8684D0C).
    /// See `stops_despite_status` in cobaltite-runtime.
    pub rm_file_errors: u8,
    /// SIGNDISCARD of Micro Focus (GUID-FC4EC52A): MOVE of a signed numeric item of USAGE DISPLAY to a group is as
    /// to an alphanumeric item, so the sign is left out.
    pub sign_discard: bool,
    /// COMMAND-LINE-LINKAGE of Micro Focus (GUID-5C6BEF2F): the first program of the run gets the command line as
    /// its parameter, see `Program::command_line_linkage` in cobaltite-ir.
    pub command_line_linkage: bool,
    /// PARAMCOUNTCHECK of Micro Focus, its default: a program can be called with fewer parameters than its USING
    /// has, and run as the main program with a LINKAGE SECTION. NOPARAMCOUNTCHECK is for programs which are called
    /// with all of them and are not main programs then (HRCDRHCDIR51); see `Program::checks_parameter_count` in
    /// cobaltite-ir.
    pub checks_parameter_count: bool,
    /// DEFAULTCALLS of Micro Focus (HRCDRHCDIR2M): whether the call convention of a CALL and of a PROCEDURE DIVISION
    /// header which name none has bit 10, 1024, "The first parameter is always the RETURNING item for the CALL"
    /// (HHMXCHMIXL19, rmz1742952253454). `Some(false)` is the default, 0; `None` is DEFAULTCALLS without a value: the
    /// convention which the header of the program names. Other conventions are refused, see
    /// [`call_convention_of_micro_focus`].
    pub default_returning_first: Option<bool>,
    /// The item of RETURNING in a PROCEDURE DIVISION header has the storage of that after RETURNING or GIVING of the CALL, so
    /// the program can read it or leave it as it was: Micro Focus (HRLHLHDPF602). Otherwise the CALL only gives it a value.
    pub passes_returning: bool,
    /// PROTOTYPE of Micro Focus.
    pub prototype: PrototypeCheck,
    /// PRESERVECASE of Micro Focus, its default from 2.3 Update 1 on: the names of XML GENERATE keep the case of the
    /// data names. With NOPRESERVECASE, the default up to 2.3 unless DIALECT"ENTCOBOL" is set, they are upper case, "as
    /// COBOL normally does" (HRCDRHCDIRC9; see `directives/MF.toml`).
    pub preserves_case: bool,
    /// Whether PRESERVECASE or NOPRESERVECASE was given, not the default by the release and the dialect.
    pub preserve_case_given: bool,
    /// The translator of CICS puts the EIB and DFHCOMMAREA into the LINKAGE SECTION and the USING phrase: LINKAGE,
    /// the default, of the translator of CICS TS (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 89), or
    /// LINKAGE=YES of CICSECM of Enterprise Developer (HRCORHCPRE04). `false` with NOLINKAGE (p. 91) or LINKAGE=NO.
    /// See `cics_header` in cobaltite-ir.
    pub cics_linkage: bool,
    /// LENGTH of the translator of CICS TS, the default: it makes a length for a command which leaves out LENGTH but
    /// has a data area (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 89; Application Programming
    /// Reference SC34-7402-00, p. 10). `false` with NOLENGTH (p. 91): then such a command is refused, see `cics` in
    /// cobaltite-ir.
    pub cics_default_length: bool,
    /// FUNCTION of CICSECM of Enterprise Developer (HRCORHCPRE02): what becomes of a command which its preprocessor
    /// does not support. `None`, the default, is an error of the compiler; such a command is refused here then.
    pub cics_ecm_function: Option<CicsUnsupported>,
    /// DECLARE"1" of Micro Focus (GUID-7A717371): the items of DECLARE are in the LOCAL-STORAGE SECTION, and keep what
    /// they have from one entry into their section or paragraph to the next. DECLARE"2", the default, allocates them
    /// anew at each.
    pub declare_in_local_storage: bool,
    /// DISPLAY-AT of Micro Focus (GUID-3EEF8A6D): the foreground and background colours of DISPLAY and ACCEPT with
    /// AT which tell none.
    pub display_at: Option<(u8, u8)>,
    /// PREPROCESS(cobsql) of Micro Focus, which runs Pro*COBOL (qfm1742952511753); `None` without it.
    pub cobsql: Option<crate::cobsql::Cobsql>,
    /// PREPROCESS(PREXML) of Micro Focus, the XML preprocessor (BKDIDIXMLOS002), until NOPREPROCESS: the restrictions
    /// of HRLHLHXMLS16 hold for the program.
    pub prexml: bool,
    /// INITIAL"1" of Micro Focus was given, its default (GUID-757FB533). The page makes it an error together
    /// with INIT-BY-TYPE, so each refuses the other.
    pub initial_given: bool,
    /// LITVAL-SIZE of Micro Focus, if it was given: the bytes, 1 to 4, in which a numeric literal BY VALUE without
    /// SIZE is passed (HRCDRHCDIR47). `None` passes it in the system area (HRLHLHPDF804), see `number_to_pass` in
    /// cobaltite-ir, which is the default of 4 bytes where addresses have 4 bytes. A given "4" stays `Some(4)`, so
    /// that addresses of 8 bytes refuse it as they refuse "1" to "3" (HRCDRHCDIR47, HRLHLHPDF804).
    pub literal_value_size: Option<usize>,
    /// `PROGRAM-ID. X IS EXTERNAL` and `IS PROTOTYPE` describe a program and are none, which is never executed, as with
    /// Micro Focus (HRLHLHPDF601). `false` for the others, whose prototypes are not executed yet. No option changes it.
    pub prototypes_are_no_programs: bool,
}

/// FUNCTION of CICSECM of Enterprise Developer 11.0: a command which the preprocessor does not support abends at run
/// time (ABEND) or is a comment (NOOP) (HRCORHCPRE02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CicsUnsupported {
    Abend,
    Noop,
}

/// What CICSECM(...) gives: LINKAGE and FUNCTION, each if it is given (HRCORHCPRE01).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CicsEcm {
    pub(crate) linkage: Option<bool>,
    pub(crate) function: Option<CicsUnsupported>,
}

/// Whose rule for operands which share storage counts, see [`Settings::overlapping_operands`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlapping {
    /// Not between operands of one data description entry, unless the page of the statement says otherwise (HRLHLHDPF60RU031).
    MicroFocus,
    /// "share a part of their storage" (pp. 326 and 327 of the Language Reference of 6.4).
    Ibm,
}

/// The compilers whose options are known here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    Ibm,
    MicroFocus,
    GnuCobol,
    Standard,
}

impl Family {
    pub(crate) fn of(rules: &Rules) -> Option<Family> {
        let syntax = rules.syntax.as_deref().unwrap_or_default();
        let is = |name: &str| syntax.strip_prefix(name).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric()));
        match () {
            _ if is("IBM") => Some(Family::Ibm),
            _ if is("MF") => Some(Family::MicroFocus),
            _ if is("GC") => Some(Family::GnuCobol),
            _ if is("ISO") => Some(Family::Standard),
            _ => None,
        }
    }
}

/// Directives of Micro Focus which are on by default, whose NO forms change what a program does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flags {
    /// ALTER: with NOALTER the program has no ALTER, and one is refused, as the page tells nothing else (HRCDRHCDIR16).
    pub alter: bool,
    /// BWZSTAR: BLANK WHEN ZERO counts for items with `*` in the picture; with NOBWZSTAR it does not (HRCDRHCDIR1L).
    pub bwz_star: bool,
    /// IOCONV: READ INTO and WRITE FROM move as MOVE does; with NOIOCONV as a move of groups (HRCDRHCDIR3U).
    pub io_conv: bool,
    /// QUAL: with NOQUAL the source has no qualified names, and one is refused (HRCDRHCDIR5B).
    pub qual: bool,
    /// QUALPROC: with NOQUALPROC it has no qualified procedure names, and one is refused (HRCDRHCDIR5C).
    pub qual_proc: bool,
    /// REWRITE-LS: REWRITE of a LINE SEQUENTIAL file; with NOREWRITE-LS OPEN I-O of one is refused (HRCDRHCDIR5Q; cyadir of
    /// Server Express 2.0: "Allows REWRITE statements on line sequential files").
    pub rewrite_ls: bool,
    /// TERMPAGE: the last page of a report with PAGE is filled with empty lines up to its last line (HRCDRHCDIR6Y).
    pub term_page: bool,
    /// RWHARDPAGE: after the last line of a page the report writer writes a form feed, not empty lines up to the end of
    /// the page; NORWHARDPAGE is the default (HRCDRHCDIR5T).
    pub rw_hard_page: bool,
}

impl Default for Flags {
    fn default() -> Flags {
        Flags { alter: true, bwz_star: true, io_conv: true, qual: true, qual_proc: true, rewrite_ls: true, term_page: true, rw_hard_page: false }
    }
}

/// One of [`Flags`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    Alter,
    BwzStar,
    IoConv,
    Qual,
    QualProc,
    RewriteLs,
    TermPage,
    RwHardPage,
}

impl Flags {
    pub(crate) fn set(&mut self, flag: Flag, on: bool) {
        *match flag {
            Flag::Alter => &mut self.alter,
            Flag::BwzStar => &mut self.bwz_star,
            Flag::IoConv => &mut self.io_conv,
            Flag::Qual => &mut self.qual,
            Flag::QualProc => &mut self.qual_proc,
            Flag::RewriteLs => &mut self.rewrite_ls,
            Flag::TermPage => &mut self.term_page,
            Flag::RwHardPage => &mut self.rw_hard_page,
        } = on;
    }
}

pub(crate) enum Effect {
    None,
    /// One of [`Flags`], on or off.
    OnOff(Flag, bool),
    /// Taken only from outside the source; the text is why not in it.
    OnlyOutside(&'static str),
    /// Keys of rules, and values in TOML.
    Rules(Vec<(&'static str, &'static str)>, Evidence),
    Initial(bool),
    /// INITIAL"1" of Micro Focus, its default.
    InitialOne,
    /// LITVAL-SIZE of Micro Focus: 1 to 4 bytes ("4" is the default, but kept as given, see `literal_value_size`).
    LiteralSize(Option<usize>),
    CompleteQualifiers(bool),
    Dynamic(bool),
    RemoveSigns(bool),
    ControlByte(bool),
    CheckVarying(bool),
    EmptyParts(bool),
    /// SSRANGE and NOSSRANGE of Micro Focus: whether a part can have the length 0, whether it has to end within its item, and
    /// whether it is SSRANGE, which sets BOUND too.
    PartChecks { empty: bool, ends: bool, bounds: bool },
    Bounds(bool),
    CutsSubscripts(bool),
    InitializePointers(bool),
    FastInit(bool),
    /// OOCTRL: W, if it is given, and P, if it is given.
    ObjectControls(Option<bool>, Option<bool>, Option<bool>),
    DisplayOnCrt(bool),
    IdentifierLength(usize),
    NativeEbcdic(bool),
    /// FDCLEAR or NOFDCLEAR.
    ClearAfterWrite(bool),
    /// MS or NOMS.
    Ms(bool),
    /// SQL of Micro Focus with its options, which are known; or NOSQL.
    OpenEsql(Option<Vec<SqlOption>>),
    /// ACCEPTREFRESH or NOACCEPTREFRESH.
    AcceptRefresh(bool),
    /// FLAG with its dialect, or NOFLAG.
    Flag(Option<String>),
    /// FLAGAS with its severity, or NOFLAGAS.
    FlagAs(Option<char>),
    /// FLAGSTD with its subset, or NOFLAGSTD.
    FlagStd(Option<char>),
    FlagCd(Option<Option<char>>),
    Currency(Option<char>),
    DbcsForN(bool),
    ZeroLengthFalse(bool),
    /// LEVEL78-PREC and NOLEVEL78-PREC.
    ConstantsInNormalOrder(bool),
    /// FP-ROUNDING: `sending` sets `rounds_after_floating`, `receiving` `rounds_with_floating_receiver`.
    RoundsAfterFloating { sending: bool, receiving: bool },
    CallNamesCut(Option<usize>),
    CommaInSubscripts(bool),
    /// For XML, for JSON.
    CommaInData(bool, bool),
    ReturnCodeComp5(bool),
    NoMf(bool),
    /// MF"n", MFLEVEL"n" or LANGLEVEL"n".
    MfLevel(u8),
    /// MF, MFLEVEL or LANGLEVEL without a level.
    MfAlone,
    FoldCallNames(bool),
    FoldCallNamesToLower,
    HostNumMove(bool),
    /// DE-EDIT"1", and DE-EDIT"2".
    DeEditIgnoresPicture(bool),
    HostNumCompare(bool),
    /// SPZERO or NOSPZERO.
    SpacesZero(bool),
    /// BINLIT: whether b"" literals are booleans.
    BinaryLiterals(bool),
    CurrentDate(CurrentDate),
    SynchronizesGroups(bool),
    PerformDepth(Option<usize>),
    StickyPerform(bool),
    AreaCheck(bool),
    KeepLinks(bool),
    IgnoreCancel(bool),
    MapNames(bool),
    ByteModeMove(bool),
    LengthFromCatalog(bool),
    RecordWords(bool),
    /// BOUND and CHECK, or with NO
    SynchronizesUpTo(u64),
    NativeFloats(bool),
    ConvertsFileStatus(bool),
    HostFd(bool),
    /// The directive as it was given, `None` for its form with NO.
    InDd(Option<String>),
    OutDd(Option<String>),
    ExecutableHasProgramId(bool),
    /// [`Settings::program_id_comment`].
    ProgramIdComment(bool),
    /// GNT, INT or OBJ, and what it names.
    ExecutableFile(String, Option<String>),
    LinksUntold,
    DisplaySign(DisplaySign),
    Trace(bool),
    IgnoreExec(bool),
    SourceEncoding(Encoding),
    RuntimeEncoding(Encoding),
    TabStop(Option<u32>),
    ReportLine(usize),
    /// RM of Micro Focus, with RM"ANSI" `Some(true)`, or NORM, `None`, with the directives they set.
    Rm(Option<bool>),
    SequentialLines(bool),
    SequentialAdvancing,
    ExitProgramGoesBack(bool),
    RestrictGoTo(bool),
    NextSentenceContinues(bool),
    AlphabetStart(u8),
    SymbolStart(u8),
    OldBlankLine(bool),
    InitByType(bool),
    ExternalIndexes(bool),
    Osvs(bool),
    RmFileErrors(u8),
    SignDiscard(bool),
    CommandLineLinkage(bool),
    ParameterCountCheck(bool),
    /// DEFAULTCALLS, see [`Settings::default_returning_first`].
    DefaultCalls(Option<bool>),
    /// PROTOTYPE (HRCDRHCDIR7K).
    Prototype(PrototypeCheck),
    /// STICKY-LINKAGE"2" (HRCDRHCDIR6S).
    KeepAllLinks,
    /// SWITCH-TYPE"2" (`true`) or "1" (HRCDRHCDIR6V).
    IsoSwitches(bool),
    /// KEYCHECK and NOKEYCHECK (HRCDRHCDIR3Z).
    KeyCheck(bool),
    /// AUTOLOCK, and with NO (HRCDRHCDIR1F).
    SharesFiles(bool),
    /// FILESHARE: AUTOLOCK and WRITELOCK.
    FileShare(bool),
    WriteLocks(bool),
    /// See [`Settings::writes_through`].
    WritesThrough(bool),
    DetectsLocks(bool),
    RetriesLocks(bool),
    /// ASSIGN-PRINTER with the empty value, and NOASSIGN-PRINTER (HRCDRHCDIR1E).
    NamesPrinterFiles(bool),
    /// ASSIGN-PRINTER with the name of a file (HRCDRHCDIR1E).
    PrinterFile(String),
    /// PRINT-EXT with its extension, and NOPRINT-EXT (HRCDRHCDIR58).
    PrintExtension(Option<String>),
    /// IDXFORMAT with its value (HRCDRHCDIR3N).
    IndexFormat(u8),
    /// FILETYPE with its value, which sets IDXFORMAT with the same (HRCDRHCDIR37).
    FileType(u8),
    /// COMP without a value (`true`) and NOCOMP (HRCDRHCDIR1Z).
    CompOverflow(bool),
    PreserveCase(bool),
    /// LINKAGE or NOLINKAGE, and LENGTH or NOLENGTH, of the translator of CICS, if they are given.
    CicsTranslator { linkage: Option<bool>, length: Option<bool> },
    /// CICSECM of Enterprise Developer, with LINKAGE=YES or NO, FUNCTION and OPTION if they are given, or NOCICSECM
    /// (`None`, which makes them the defaults again); neither can be in `$SET`.
    CicsEcm(Option<CicsEcm>),
    DeclareInLocalStorage(bool),
    DisplayAt(Option<(u8, u8)>),
    /// DIALECT of Micro Focus: its name, and the directives which it sets, as after `$SET`.
    Dialect(&'static str, &'static str),
    /// ACU of Micro Focus, with the directives it sets, or NOACU.
    Acu(bool),

    /// Why it is not supported, if there is more to say.
    Refused(&'static str),
    /// Why it is not supported, with what the registry of unspecified behaviour adds (its code, name and class).
    Unsettled(String),
    Unknown,
}

impl Settings {
    /// [MF] OOCTRL W as it is for the program, see `object_working_storage`: given, or else -W up
    /// to level 11, where all pages agree: the directives of Server Express 1.0, 2.0 and 2.2 SP1
    /// (cyadir: OOCTRL"-W") and the references of Object COBOL 4.1, Net Express 3.0 and 3.1 and
    /// Server Express 2.0 and 2.2 SP1 (lrooxt: OOCTRL(-G-N-P+Q-W), (+F-G-P+Q-W)). From level 12 on
    /// the pages of one version disagree: of Server Express 4.0 SP2 the OO book gives +W (optrbl:
    /// "The default is OOCTRL(+F-G-P+Q+W)") and the directives -W (cyadir: OOCTRL"-W"); of Visual
    /// COBOL 8.0 and 11.0 the page of the directive gives +W (HRCDRHCDIR4U: OOCTRL(+A+F-G+L-P+Q+W))
    /// and the reference of native OO COBOL -W (HRLHLHOOXT01: OOCTRL(+F-G-P+Q-W)), as do those of
    /// Net Express 4.0 and 5.0 and Enterprise Developer 2.1 to 11.0, whose pages of the directive
    /// are not here. So there, and for `MF` without a level, it is `None`.
    pub fn working_storage_of_objects(&self) -> Option<bool> {
        self.object_working_storage.or_else(|| self.rules.mf_level().filter(|&l| l <= 11).map(|_| false))
    }

    /// [MF] Whether a nonnumeric literal which is moved to a number is an unsigned integer, or zero where it is none
    /// (HRLHLHPDFA02). With RM its characters go to the number as to an item which is JUSTIFIED (HRLHLHDRMF01U917).
    pub fn texts_are_integers(&self) -> bool {
        self.rules.texts_as_integers == Some(true) && self.rm.is_none()
    }

    pub fn new(rules: Arc<Rules>) -> Settings {
        // For Micro Focus NSYMBOL"DBCS" is the default (HRCDRHCDIR8A in Visual COBOL 8.0).
        let n_is_dbcs = (Family::of(&rules) == Some(Family::MicroFocus)).then_some(true);
        // QUALIFY(COMPAT) is the default of IBM ("QUALIFY" in the Programming Guide of 6.4).
        // VLR(STANDARD) is its default.
        let checks_varying = (Family::of(&rules) == Some(Family::Ibm)).then_some(false);
        // SWITCH-TYPE"1" is the default of Micro Focus (HRCDRHCDIR6V), and FASTINIT from 3.0 on (GUID-4ADDAE29).
        let is_micro_focus = Family::of(&rules) == Some(Family::MicroFocus);
        let fast_init = is_micro_focus && default_form("FASTINIT", &rules) != Some("NOFASTINIT");
        let sees_record_locks = is_micro_focus && sees_record_locks(&rules);
        let retries_unless_rm = is_micro_focus && retries_unless_rm(&rules);
        let keeps_links = is_micro_focus.then_some(false);
        // NOPRESERVECASE up to 2.3 (HRCDRHCDIRC9), SOURCE-ENCODING"OEM" up to 2.3 Update 1 (GUID-8D8BB85B).
        let preserves_case = !(is_micro_focus && default_form("PRESERVECASE", &rules) == Some("NOPRESERVECASE"));
        let is_oem = is_micro_focus && default_form("SOURCE-ENCODING", &rules) == Some("SOURCE-ENCODING\"OEM\"");
        let source_encoding = if is_oem { Encoding::Oem } else { Encoding::Ansi };
        // Server Express 2.0 and 2.2 have CURRENT-DATE"MMDDYYYY" as their default (cyadir), the others "MMDDYY" (HRCDRHCDIR2C).
        let has_long_year = is_micro_focus && default_form("CURRENTDATE", &rules).is_some_and(|d| d.contains("MMDDYYYY"));
        let current_date = if has_long_year { CurrentDate::MonthFirstLongYear } else { CurrentDate::MonthFirst };
        // NOBWZSTAR up to level 11 (directives/MF.toml).
        let bwz_star = !(is_micro_focus && default_form("BWZSTAR", &rules) == Some("NOBWZSTAR"));
        // IDENTIFIERLEN"128" is the default of Micro Focus (GUID-E0DE015B).
        let identifier_length = (Family::of(&rules) == Some(Family::MicroFocus)).then_some(128);
        let dbcs_space = dbspace_at_first(rules.mf_level().map(u32::from));
        let defaults_to_p64 = is_micro_focus && p64_by_platform(&rules) && rules.storage.address == Some(4) && is_built_in(&rules, "storage.address");
        let address_untold = defaults_to_p64 && rules.platform.is_none();
        let return_code_untold = defaults_to_p64 && rules.platform.is_none() && is_built_in(&rules, "run.return-code");
        let mut settings = Settings {
            rules,
            return_code_unknown: None,
            address_untold,
            return_code_untold,
            is_initial: false,
            currency: None,
            n_is_dbcs,
            dbcs: None,
            dbcs_space,
            dbcs_space_given: false,
            dbcs_space_mixed: false,
            dbcs_sosi: false,
            dbcs_check: true,
            nchar: false,
            dbcs_given: false,
            completes_qualifiers: false,
            is_dynamic: false,
            removes_signs: true,
            has_control_byte: false,
            checks_varying,
            allows_empty_parts: false,
            checks_bounds: true,
            cuts_subscripts: true,
            checks_part_ends: false,
            init_pointers_given: None,
            fast_init,
            object_working_storage: None,
            parameter_types: false,
            class_object_paragraph: None,
            ms: false,
            open_esql: None,
            error_map: None,
            sql_login: SqlLogin::default(),
            accept_refresh: false,
            flag: None,
            flag_as: None,
            flag_std: None,
            flag_cd: None,
            zero_length_false: false,
            rounds_after_floating: false,
            rounds_with_floating_receiver: false,
            call_names_cut: None,
            comma_in_subscripts: false,
            comma_in_xml: true,
            comma_in_json: false,
            return_code_comp5: false,
            no_mf: false,
            given_mf_level: None,
            folds_call_names: false,
            folds_to_lower: false,
            names_before_folding: None,
            clears_after_write: false,
            acu: false,
            displays_on_crt: false,
            host_num_move: false,
            de_edit_ignores_picture: false,
            host_num_compare: false,
            spaces_zero: false,
            constants_in_normal_order: false,
            binary_literals_are_boolean: None,
            current_date,
            synchronizes_groups: false,
            perform_depth: None,
            sticky_perform: false,
            area_check: false,
            keeps_links,
            keeps_all_links: false,
            identifier_length,
            ignores_cancel: false,
            maps_names: false,
            executable_has_program_id: false,
            program_id_comment: false,
            executable_files: Vec::new(),
            byte_mode_move: false,
            length_from_catalog: false,
            record_words: false,
            synchronizes_up_to: 0,
            native_floats: false,
            converts_file_status: false,
            hostfd: false,
            indd: None,
            outdd: None,
            links_untold: false,
            display_sign: DisplaySign::Compat,
            mainframe_words: BTreeSet::new(),
            preserve_case_given: false,
            traces: false,
            ignores_exec: false,
            flags: Flags { bwz_star, ..Flags::default() },
            source_encoding,
            runtime_encoding: None,
            source_unknown: false,
            tab_stop: None,
            report_line: 256,
            rm: None,
            sign_before_rm: None,
            shown_before_dialect: None,
            mf_dialect: "",
            sequential_lines: false,
            sequential_advancing: false,
            names_printer_files: false,
            printer_file: None,
            print_extension: None,
            native_ebcdic: false,
            exit_program_goes_back: false,
            restricts_go_to: false,
            next_sentence_continues: false,
            own_switches: is_micro_focus,
            locks_files: is_micro_focus,
            iso_switches: false,
            checks_keys: true,
            key_check_given: false,
            shares_files: false,
            write_locks: false,
            writes_through: false,
            detects_locks: true,
            retries_locks: false,
            retries_unless_rm,
            sees_record_locks,
            index_format: None,
            file_type: 0,
            comp_overflow_undefined: false,
            alphabet_start: 1,
            symbol_start: 1,
            old_blank_line: false,
            external_indexes: false,
            init_by_type: false,
            osvs: false,
            rm_file_errors: 0,
            sign_discard: false,
            command_line_linkage: false,
            checks_parameter_count: true,
            default_returning_first: Some(false),
            passes_returning: is_micro_focus,
            prototype: PrototypeCheck::default(),
            preserves_case,
            cics_linkage: true,
            cics_default_length: true,
            cics_ecm_function: None,
            declare_in_local_storage: false,
            display_at: None,
            cobsql: None,
            prexml: false,
            initial_given: false,
            literal_value_size: None,
            prototypes_are_no_programs: is_micro_focus,
        };
        // The default stands before all directives which are given, so that NOP64, RTNCODE-SIZE and XOPEN win over it. A
        // rule file which gives storage.address says itself which of the two it is.
        if defaults_to_p64 && settings.rules.platform == Some(Platform::Unix) {
            let mut changes = p64(&settings.rules);
            changes.retain(|(key, _)| is_built_in(&settings.rules, key));
            settings.change(&changes, Evidence::Manual, "P64");
        }
        // CASE is the default of run.program-names on UNIX from level 16 on and with MF alone (HRCDRHCDIR1R; docs/evidence/micro-focus.md#mf-case-default).
        // It stands before all directives which are given, as CASE written does, and a user rule file which names the rule keeps its value.
        let case_by_default = is_micro_focus
            && case_is_default(&settings.rules)
            && settings.rules.platform == Some(Platform::Unix)
            && is_built_in(&settings.rules, "run.program-names")
            && settings.rules.run.program_names == Some(ProgramNames::AnyCase);
        if case_by_default {
            settings.change(&[("run.program-names", ProgramNames::OuterCase.value())], Evidence::Manual, "CASE");
        }
        settings
    }

    /// [MF] Why what depends on the size of an address is refused where [`Settings::address_untold`].
    pub fn address_untold_why() -> String {
        format!(
            "as addresses and RETURN-CODE have 8 bytes with P64, the default on 64-bit UNIX, and 4 with NOP64, the default on Windows \
             (HRCDRHCDIR92, HRCDRHCDIR5S), and the platform is not known: give NOP64 for 4 bytes, or {}",
            Platform::HOW_TO_SET
        )
    }

    /// CALL with a literal makes the program which it calls a part of this one, and
    /// CANCEL of it does nothing: IBM with NODYNAM, its default ("DYNAM" in its Programming
    /// Guide of 6.4, and the CANCEL statement in its Language Reference).
    pub fn calls_statically(&self) -> bool {
        Family::of(&self.rules) == Some(Family::Ibm) && !self.is_dynamic
    }

    /// ARITHMETIC"OSVS", "VSC2", "ENTCOBOL" or "OS390" of Micro Focus, whose intermediate results are those of
    /// the mainframe but for those with more than 18 digits before or after the point and those in
    /// floating point (HRLHLPDF603S005), see `host_arithmetic` in cobaltite-ir.
    pub fn has_host_arithmetic(&self) -> bool {
        Family::of(&self.rules) == Some(Family::MicroFocus) && matches!(self.rules.run.precision, Some(crate::Precision::Limited | crate::Precision::Limited31 | crate::Precision::OsVs))
    }

    /// READY TRACE and RESET TRACE do nothing: Micro Focus with NOTRACE (HRCDRHCDIR71), IBM, where the statement "has no effect on
    /// your program" (Enterprise COBOL 6.4 Language Reference, p. 699), and GnuCOBOL (measured with cobc 3.2 without -ftrace).
    pub fn ignores_trace(&self) -> bool {
        match Family::of(&self.rules) {
            Some(Family::MicroFocus) => !self.traces,
            Some(Family::Ibm | Family::GnuCobol) => true,
            _ => false,
        }
    }

    /// ENTER is a comment: Micro Focus, in all its dialects (HRLHLHPDF901), and IBM, where it has "no effect" (Enterprise COBOL 6.4
    /// Language Reference, p. 698).
    pub fn ignores_enter(&self) -> bool {
        matches!(Family::of(&self.rules), Some(Family::MicroFocus | Family::Ibm))
    }

    /// ORGANIZATION RECORD SEQUENTIAL: Micro Focus, in all releases (from 1.2 by its Compatibility Guide), and GnuCOBOL (measured with cobc 3.2).
    pub fn has_record_sequential(&self) -> bool {
        matches!(Family::of(&self.rules), Some(Family::MicroFocus | Family::GnuCobol))
    }

    /// ORGANIZATION BINARY SEQUENTIAL of Micro Focus (HRLHLHDRMF01U904), see [`crate::Rules::mf_has_binary_sequential`].
    pub fn has_binary_sequential(&self) -> bool {
        Family::of(&self.rules) == Some(Family::MicroFocus)
    }

    /// How long a line of a report can be: REPORT-LINE of Micro Focus. What Micro Focus does with longer
    /// ones is not told, so that they are refused.
    pub fn longest_report_line(&self) -> Option<usize> {
        (Family::of(&self.rules) == Some(Family::MicroFocus)).then_some(self.report_line)
    }

    /// See `Program::byte_moves` of cobaltite-ir: BYTE-MODE-MOVE for Micro Focus.
    pub fn moves_overlapping(&self) -> Option<bool> {
        (Family::of(&self.rules) == Some(Family::MicroFocus)).then_some(self.byte_mode_move)
    }

    /// Whose rule for operands which share storage counts: both call the result undefined (HRLHLHDPF60RU031; pp. 326 and 327 of the
    /// Language Reference of Enterprise COBOL 6.4).
    pub fn overlapping_operands(&self) -> Option<Overlapping> {
        match Family::of(&self.rules)? {
            Family::MicroFocus => Some(Overlapping::MicroFocus),
            Family::Ibm => Some(Overlapping::Ibm),
            _ => None,
        }
    }

    /// Whether options are for the program which follows them, and in place of those
    /// for the one before: so it is with IBM. Elsewhere they add to what was there.
    /// Whether alphanumeric data is encoded otherwise than the source, by SOURCE-ENCODING and
    /// RUNTIME-ENCODING of Micro Focus, so that characters other than ASCII are converted from
    /// one code page to another, which is not known here; ASCII is the same in all of them.
    /// Without RUNTIME-ENCODING the data is encoded as the source (GUID-12D27CD2).
    pub fn converts_text(&self) -> bool {
        Family::of(&self.rules) == Some(Family::MicroFocus) && self.runtime_encoding.is_some_and(|r| self.source_unknown || r != self.source_encoding)
    }

    /// Whether the file of the source began with a byte order mark, which makes it UTF whatever
    /// SOURCE-ENCODING says (GUID-8D8BB85B); `None` if that is not known, and so the encoding,
    /// unless it is UTF anyway.
    pub fn with_byte_order_mark(&mut self, mark: Option<bool>) {
        match mark {
            Some(true) => self.source_encoding = Encoding::Utf,
            None => self.source_unknown = self.source_encoding != Encoding::Utf,
            Some(false) => {}
        }
    }

    /// [MF] Whether RETRYLOCK has the READ of a file repeated until its record is free. Up to 2.3, and in Server Express, it "affects a file only
    /// if the file has a FILE STATUS item but there is no declarative specifically for that file" (cyadir of Server Express 2.0; HRCDRHCDIR5P of
    /// Enterprise Developer 2.1 to 2.3). From 2.3 Update 1 on it has no effect if the file has FILE STATUS, and has declaratives, and RM is set, all three
    /// (HRCDRHCDIR5P). `is_declared`: a USE names the file; one for a mode is not "specifically for that file".
    pub fn repeats_reads(&self, has_status: bool, is_declared: bool) -> bool {
        self.retries_locks
            && match self.retries_unless_rm {
                true => !(has_status && is_declared && self.rm.is_some()),
                false => has_status && !is_declared,
            }
    }

    /// COMP without a value counts while COMP items are binary: with COMP"DISPLAY", "PACKED" or "UNPACKED" it does not
    /// ("COMP は無効", HRCDRHCDIR1Z), see [`Settings::comp_overflow_undefined`].
    pub fn comp_overflow_is_undefined(&self) -> bool {
        self.comp_overflow_undefined && !matches!(self.rules.storage.comp, Some(crate::Comp::Display | crate::Comp::Packed | crate::Comp::Decimal | crate::Comp::Unpacked))
    }

    /// [MF] Why a program with DIALECT"RM" does not run: the directives of its list are done (GUID-FFB75D4D), but not all of
    /// what only the dialect does (sjz1742952238557). Some of that would give another result without a word, as the
    /// comparison does.
    pub fn why_not_run(&self) -> Option<&'static str> {
        (self.mf_dialect == "RM").then_some(
            "not supported: running a program with DIALECT\"RM\", as what it changes besides setting the directives of its list is not all \
             done here, such as the comparison of a literal of digits with an unsigned number of USAGE DISPLAY, and ACCEPT and DISPLAY \
             (sjz1742952238557)",
        )
    }

    /// [MF] Keeps which directives with the name of a compiler of the mainframe are on: each NO form takes its own out, DOSVS
    /// sets OSVS too (HRCDRHCDIR4Y), and OSVS sets NODOSVS (HRCDRHCDIR8N). The pages of the others name none of the seven.
    fn keep_mainframe_word(&mut self, name: &str) {
        if let Some(word) = MAINFRAME_WORDS.iter().find(|w| **w == name) {
            self.mainframe_words.insert(word);
            if *word == "DOSVS" {
                self.mainframe_words.insert("OSVS");
            } else if *word == "OSVS" {
                self.mainframe_words.remove("DOSVS");
            }
        } else if let Some(word) = name.strip_prefix("NO") {
            self.mainframe_words.remove(word);
        }
    }

    /// [MF] What DISPLAY does with signs, by the first of these which holds:
    /// - DISPSIGN, which "has an effect only when an IBM mainframe dialect is used", where "COMPAT" is its default (GUID-D16C5A95), and only
    ///   in the releases which have it, from 4.0 on;
    /// - at 3.0 such a dialect has an included sign shown as it is stored (release notes of Visual COBOL 3.0, 2879364);
    /// - before, and with a directive of the mainframe alone, the sign is separate (HRLHLHPDF80D), but of COMP-3 the vendor tells
    ///   otherwise (KB 2315), which is the point UDT078.
    ///
    /// A rule file which has another value than those of Micro Focus keeps it. Any value of a rule file holds until DIALECT or DISPSIGN
    /// changes what is shown, and again when the dialect is gone; the last two take only the place of `micro-focus`.
    fn show_signs(&mut self, s: &Setting) {
        use crate::run::Shown;
        if Family::of(&self.rules) != Some(Family::MicroFocus) || !self.rules.run.shown.is_some_and(Shown::follows_micro_focus) {
            return;
        }
        let own = self.shown_before_dialect.as_ref().map_or(self.rules.run.shown, |(shown, _)| Some(*shown));
        let is_dialect = is_mainframe_dialect(self.mf_dialect);
        let is_told = is_dialect && missing_at_level("DISPSIGN", &self.rules).is_none();
        let is_from_3_0 = || releases::micro_focus().descends(release_of_micro_focus(&self.rules), "VC-3.0");
        let new = match self.display_sign {
            DisplaySign::Compat if is_told => Some((Shown::MicroFocusCompat, "\"micro-focus-compat\"", Evidence::Manual)),
            DisplaySign::Sep if is_told => Some((Shown::MicroFocusSep, "\"micro-focus-sep\"", Evidence::Manual)),
            DisplaySign::Rocket if is_told => Some((Shown::MicroFocus, "\"micro-focus\"", Evidence::Assumed)),
            _ if own != Some(Shown::MicroFocus) => None,
            _ if is_dialect && is_from_3_0() => Some((Shown::MicroFocusAsStored, "\"micro-focus-as-stored\"", Evidence::Assumed)),
            _ if is_dialect || !self.mainframe_words.is_empty() => Some((Shown::MicroFocusComp3Compat, "\"micro-focus-comp-3-compat\"", Evidence::Assumed)),
            _ => None,
        };
        // By what holds now, as the list of a DIALECT may have changed it on the way.
        let old = self.shown_before_dialect.as_ref().and(self.rules.run.shown);
        if old == new.map(|(shown, ..)| shown) {
            return;
        }
        if let Some((_, value, evidence)) = new {
            if let (None, Some(shown)) = (&self.shown_before_dialect, self.rules.run.shown) {
                self.shown_before_dialect = Some((shown, self.rules.known.get("run.display-numbers").cloned()));
            }
            return self.change(&[("run.display-numbers", value)], evidence, &s.text);
        }
        // That of rules/MF-run.toml, or of the rule file, which is told as its place again.
        if let Some((shown, known)) = self.shown_before_dialect.take() {
            let mut rules = Rules::clone(&self.rules);
            rules.run.shown = Some(shown);
            match known {
                Some(known) => rules.known.insert("run.display-numbers".into(), known),
                None => rules.known.remove("run.display-numbers"),
            };
            self.rules = Arc::new(rules);
        }
    }

    pub fn start_anew(&self) -> bool {
        Family::of(&self.rules) == Some(Family::Ibm)
    }

    /// Why DEFINE in a CBL or PROCESS line was not taken as these rules take it when the source was read: `ignored`
    /// tells whether the reader ignored it. GnuCOBOL ignores the whole line (cobc 3.2, measured), so its DEFINE gives
    /// no parameter; for IBM it gives one ("DEFINE" in the Programming Guide of 6.4, SC27-8714-03, pp. 360-361). The
    /// reader does so by the dialect it is given (`ignoring_process_defines` of cobaltite-cobol), which a library
    /// caller may not give, or give another one than these rules are for; the other families refuse the line anyway.
    pub fn process_defines_read_otherwise(&self, ignored: bool) -> Option<&'static str> {
        match (Family::of(&self.rules), ignored) {
            (Some(Family::GnuCobol), false) => Some(
                "not supported: DEFINE or NODEFINE in a CBL or PROCESS line which counted when the source was read, as cobc 3.2 \
                 ignores the line (measured); the parser has to read the source with the dialect GC",
            ),
            (Some(Family::Ibm), true) => Some(
                "not supported: DEFINE or NODEFINE in a CBL or PROCESS line which was ignored when the source was read, as for IBM they \
                 count (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, pp. 360-361); the parser has to \
                 read the source with the dialect IBM",
            ),
            _ => None,
        }
    }

    /// Takes the options of a line. Gives why some are refused.
    pub fn apply(&mut self, line: &Line, place: Place) -> Vec<String> {
        self.apply_in_source(line, place).0
    }

    /// As [`Settings::apply`], for a line of the source. Gives also the warnings: [MF] of a directive which is taken here
    /// though its page does not let it be in `$SET` ([`InSource::Never`]).
    pub fn apply_in_source(&mut self, line: &Line, place: Place) -> (Vec<String>, Vec<String>) {
        let mut warnings = Vec::new();
        let refused = self.apply_passing(line, place, None, &mut warnings);
        (refused, warnings)
    }

    /// [MF] Takes the directives of `cobol.dir` as [`Settings::apply`] takes those from outside the source; `own` tells
    /// of each directive of `text` whether it is in `cobol.dir` itself, not in a file which it names. Gives why some
    /// are refused, and the texts which tell of those passed over. Where the compiler goes on without a directive of
    /// `cobol.dir` which it rejects (see [`passes_over_rejected_in_cobol_dir`]), such a directive is passed over: one
    /// which the books of the level do not have (`missing_at_level`). What the compiler takes and Cobaltite does not
    /// do stays refused, and so do wrong values, as their checks here follow the pages of later levels.
    pub fn apply_cobol_dir(&mut self, text: &str, own: &[bool]) -> (Vec<String>, Vec<String>) {
        let mut passed = Vec::new();
        let own = passes_over_rejected_in_cobol_dir(&self.rules).then_some(own);
        let refused = self.apply_passing(&Line::Set(text.to_string()), Place::Outside, own, &mut passed);
        (refused, passed)
    }

    /// As [`Settings::apply`]; a directive which the books of the level do not have, and which `own` marks, goes to
    /// `passed` and not to the refusals (see [`Settings::apply_cobol_dir`]), as do the warnings of [`Settings::apply_in_source`].
    pub(crate) fn apply_passing(&mut self, line: &Line, place: Place, own: Option<&[bool]>, passed: &mut Vec<String>) -> Vec<String> {
        // Of the others nothing is known, and their programs are not executed.
        let Some(family) = Family::of(&self.rules) else { return Vec::new() };
        let (text, by) = match line {
            Line::Process(text) => (text, by_process(family)),
            Line::Set(text) => (text, by_set(family)),
            Line::Other(name) => return other(family, name).map(|why| refused(&format!("the directive {name}"), why)).into_iter().collect(),
        };
        // PREPROCESS(cobsql) has options of its own and of Pro*COBOL, such as `CSQLT=ORA` and `MODE=ANSI`, which are
        // no directives of the compiler (qfm1742952511753).
        if let (Family::MicroFocus, Line::Set(_), Some((start, end))) = (family, line, crate::cobsql::find(text)) {
            return self.apply_cobsql(text, start, end, place, passed);
        }
        let all = match settings(text) {
            Ok(all) => all,
            Err(rest) => return vec![format!("not understood as options: {rest}")],
        };
        let is_micro_focus = family == Family::MicroFocus;
        if let Some(s) = all.iter().find(|s| s.slashed && !is_micro_focus) {
            return vec![format!("not understood as options: /{}", crate::password::in_directive(&s.text))];
        }
        // "The $SET statement cannot end with a period" (HHBUCHCOMP08 of Visual COBOL 11.0).
        if is_micro_focus && matches!(line, Line::Set(_)) && text.trim_end().ends_with('.') {
            return vec![refused(&format!("$SET {}", text.trim()), "as it ends with a period, which Micro Focus does not allow")];
        }
        let own = own.filter(|own| own.len() == all.len());
        let mut out = Vec::new();
        let mut rest = all.iter();
        while let Some(s) = rest.next() {
            let at = all.len() - rest.len() - 1;
            // NOPREPROCESS ends the preprocessors (HRCDRHCDIR56); its effect otherwise is that of the default.
            if is_micro_focus && matches!(s.name.as_str(), "NOPREPROCESS" | "NOP") {
                self.prexml = false;
            }
            // The pages which do not let a directive be in $SET do not tell what the compiler does with one there: one which changes
            // the program is refused, one which changes nothing is taken with a warning. A low INTLEVEL is taken too: after P64 or a
            // higher one from outside it takes the longer items away, which are then refused where they are, and changes no other.
            let never = match is_micro_focus && place != Place::Outside {
                true => not_in_source(&s.name, in_source_of(&s.name, &s.arguments, s.parenthesized, &self.rules), &self.rules),
                false => None,
            };
            // Hyphens do not count in the names of the directives.
            let bare = s.name.replace('-', "");
            let (intlevel_never, never) = match bare.as_str() {
                "INTLEVEL" | "NOINTLEVEL" => (never, None),
                _ => (None, never),
            };
            // Where every value is ignored none changes the program.
            let is_long = intlevel_counts(&self.rules) && is_long_intlevel(s.argument());
            if let Some((page, to_do)) = intlevel_never.as_ref().filter(|_| !s.apostrophe && !is_long) {
                passed.push(format!("the directive {} in the source is taken here, but {page}{to_do}", s.text));
            }
            if is_micro_focus && s.apostrophe {
                out.push(refused(&format!("the option {}", s.text), APOSTROPHES));
            } else if is_micro_focus && matches!(s.name.as_str(), "CONSTANT" | "DEFINE") && matches!(line, Line::Set(_)) {
                // CONSTANT and DEFINE of Micro Focus, each with a name and a value: they count when the
                // source is read, and are no options. See `definition_of_micro_focus`.
                if let Some(named) = in_parentheses_together(s) {
                    let alone = Setting { name: s.name.clone(), text: s.name.clone(), arguments: Vec::new(), whole: Vec::new(), ..*s };
                    out.extend(definition_of_micro_focus(&alone, Some(&named)));
                    continue;
                }
                let named = rest.next();
                if named.is_some_and(|n| n.whole.is_empty()) {
                    // `CONSTANT A 1`: the value, which is refused, goes with it.
                    rest.next();
                }
                if let Some(why) = definition_of_micro_focus(s, named) {
                    out.push(why);
                }
            } else if s.name == "CONSTANT" && matches!(line, Line::Set(_)) {
                // `CONSTANT A(1)`, `CONSTANT A 1`: it counts when the source is read, and is no option.
                if rest.next().is_some_and(|name| name.arguments.is_empty()) {
                    rest.next();
                }
            } else if family == Family::MicroFocus && matches!(s.name.as_str(), "PREPROCESS" | "P") {
                // The directives up to ENDP are for the preprocessor (HRCDRHCDIR56).
                if s.argument().is_some_and(|a| a.eq_ignore_ascii_case("PREXML")) {
                    self.prexml = true;
                }
                let mut given = Vec::new();
                for p in rest.by_ref() {
                    if p.name == "ENDP" {
                        break;
                    }
                    given.push(p);
                }
                out.extend(preprocessor(s, &given, place, &self.rules.unspecified));
            } else if let Some(why) = is_micro_focus.then(|| missing_at_level(&s.name, &self.rules)).flatten() {
                // Not of the level: only those which are given are refused so, not those which DIALECT
                // and the like set, which are of the pages of the product (DIALECT, see micro_focus_dialect_of) or of 11.0.
                if own.is_some_and(|own| own[at]) {
                    passed.push(format!("the directive {} of cobol.dir is passed over: the compiler of this level rejects it, {why}, and goes on without it ({PASSES_OVER})", crate::password::in_directive(&s.text)));
                } else {
                    out.push(refused(&format!("the option {}", s.text), why));
                }
            } else if let Some(why) = is_micro_focus.then(|| value_missing_at_level(s, &self.rules)).flatten() {
                // A value or form which came with a later product: refused wherever it is given, cobol.dir too, as
                // no page tells what the compiler of an earlier product does with a value it does not have.
                out.push(refused(&format!("the option {}", s.text), why));
            } else if let Some(why) = is_micro_focus.then(|| value_untold_at_level(s, &self.rules)).flatten() {
                out.push(refused(&format!("the option {}", s.text), &why));
            } else if let Some((page, to_do)) = &never {
                // Only the one given in $SET, not one which a DIALECT there sets.
                let mut then = self.clone();
                match then.take(s, by(s, &self.rules), family, Place::Outside) {
                    // Such as a value which the page does not have.
                    Err(why) => out.push(why),
                    Ok(()) if then.does_same(self) => {
                        // INT: the name by which another program can call it (HRCDRHCDIR3R).
                        self.executable_files = then.executable_files;
                        passed.push(format!("the directive {} in the source is taken here, but {page}{to_do}", crate::password::in_directive(&s.text)));
                    }
                    Ok(()) => {
                        let changes = if bare == "ARITHMETIC" { "how arithmetic expressions are evaluated" } else { "what the program does" };
                        out.push(refused(&format!("the option {}", s.text), &format!("in the source, as {page}, and it changes {changes}: give it outside the source, as with --directives")));
                    }
                }
            } else if let Some((page, _)) = intlevel_never.as_ref().filter(|_| is_long) {
                // Only the one given in $SET, not one which P64 or a DIALECT there sets.
                out.push(refused(&format!("the option {}", s.text), &format!("in the source, as {page}, and it changes how many digits numbers can have: give it outside the source, as with --directives")));
            } else if is_for_file(family, s) && !(family == Family::MicroFocus && place == Place::Outside) {
                // Taken by apply_to_file; here only why it is refused. [MF] Those from outside the source are taken here.
                match by(s, &self.rules) {
                    Refused(why) => out.push(refused(&format!("the option {}", s.text), why)),
                    Effect::Unsettled(why) => out.push(refused(&format!("the option {}", s.text), &why)),
                    _ => {}
                }
            } else {
                out.extend(self.take(s, by(s, &self.rules), family, place).err());
            }
        }
        out
    }

    /// [MF] Why both FLAG and FLAGSTD are refused where they hold and their flags are errors: "FLAG and FLAGSTD provide similar
    /// functionality and thus only one can be used" (HRCDRHCDIR3E). As long as the flags are no errors they change nothing
    /// here. To be asked once all the directives before a program are taken, as a later one can end the pair.
    pub fn flags_by_both(&self) -> Option<String> {
        let (Some(flag), Some(_), Some(severity @ ('S' | 'E'))) = (&self.flag, &self.flag_std, self.flag_as) else { return None };
        (Family::of(&self.rules) == Some(Family::MicroFocus)).then(|| {
            refused(&format!("FLAG\"{flag}\" with FLAGSTD and FLAGAS\"{severity}\""), "as only one of FLAG and FLAGSTD can be used (HRCDRHCDIR3E): give NOFLAG or NOFLAGSTD")
        })
    }

    /// A line of `$SET` with PREPROCESS(cobsql) between `start` and `end`: the directives before it and those
    /// after ENDP are for the compiler, those up to END-COBSQL, END-C or END for COBSQL, and those up to ENDP
    /// for Pro*COBOL. Without ENDP COBSQL takes all that follows (qfm1742952511753, vso1742952352784).
    pub(crate) fn apply_cobsql(&mut self, text: &str, start: usize, end: usize, place: Place, passed: &mut Vec<String>) -> Vec<String> {
        // "The $SET statement cannot end with a period" (HHBUCHCOMP08 of Visual COBOL 11.0).
        if text.trim_end().ends_with('.') {
            return vec![refused(&format!("$SET {}", text.trim()), "as it ends with a period, which Micro Focus does not allow")];
        }
        let mut out = Vec::new();
        let before = text[..start].trim();
        if !before.is_empty() {
            out.extend(self.apply_passing(&Line::Set(before.to_string()), place, None, passed));
        }
        let (own, precompiler, after) = crate::cobsql::split(&text[end..]);
        if matches!(place, Place::Outside | Place::BeforeAll) {
            let mut cobsql = self.cobsql.take().unwrap_or_default();
            out.extend(crate::cobsql::take(&mut cobsql, &own, &precompiler, self.rules.platform));
            self.cobsql = Some(cobsql);
        } else {
            out.push(refused(&format!("the option {}", &text[start..end]), "which is only allowed before the program (HRCDRHCDIR56)"));
        }
        if let Some(after) = after.map(str::trim).filter(|a| !a.is_empty()) {
            out.extend(self.apply_passing(&Line::Set(after.to_string()), place, None, passed));
        }
        out
    }

    /// Takes those options of a line which count for the whole source file wherever they
    /// are, so that the last one counts, even behind the last program: COMP1 of cobc 3.2.
    /// The others are taken by [`Settings::apply`], in order.
    pub fn apply_to_file(&mut self, line: &Line) {
        let (Some(family), Line::Set(text)) = (Family::of(&self.rules), line) else { return };
        let Ok(all) = settings(text) else { return };
        for s in all.iter().filter(|s| is_for_file(family, s)) {
            // What is refused is told by apply.
            let _ = self.take(s, by_set(family)(s, &self.rules), family, Place::BeforeAll);
        }
    }

    /// Refuses flags which are errors for a dialect of which the grammars do not know what it lacks.
    pub(crate) fn flags_known(&self, s: &Setting) -> Result<(), String> {
        let as_errors = matches!(self.flag_as, Some('S' | 'E'));
        // OSVS, DOSVS and VSC2 by the marks of the grammar, the others by the icons on the boxes
        // of the Language Reference (HRLHLHNOTN), ANS74 all that is boxed. SAA, MVS and the rest
        // have no icon, and no manual lists FLAG"XOPEN".
        let known = ["OSVS", "DOSVS", "VSC2", "ANS74", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"];
        match self.flag.as_deref().filter(|f| as_errors && !known.contains(f)) {
            Some(flag) => {
                let what = format!("the option {} with FLAG\"{flag}\" and FLAGAS\"{}\"", s.text, self.flag_as.unwrap_or_default());
                let why = format!("as what {flag} lacks is not known");
                Err(refused(&what, &unsettled_why(crate::unspecified::registry().decide("UDI003", &self.rules.unspecified), &why)))
            }
            // Only flags are told which directives conflict, as the page does not list them.
            None if self.flag.is_some() && (matches!(self.flag_cd, Some(Some('S' | 'E'))) || self.flag_cd == Some(None) && as_errors) => {
                let severity = match self.flag_cd {
                    Some(Some(c)) => format!("FLAGCD\"{c}\""),
                    _ => format!("FLAGCD and FLAGAS\"{}\"", self.flag_as.unwrap_or_default()),
                };
                let what = format!("the option {} with FLAG\"{}\" and {severity}", s.text, self.flag.as_deref().unwrap_or_default());
                Err(refused(&what, "as the page of FLAGCD does not list which settings conflict with a dialect"))
            }
            None => Ok(()),
        }
    }

    pub(crate) fn take(&mut self, s: &Setting, effect: Effect, family: Family, place: Place) -> Result<(), String> {
        let before = self.clone();
        match effect {
            Effect::None => {}
            Effect::Rules(changes, evidence) => {
                // CHARSET"ASCII" sets NATIVE"ASCII" at once (the page NATIVE, HRCDRHCDIR4I); with
                // CHARSET"EBCDIC" the order is that of the bytes in any case.
                if changes.iter().any(|(key, _)| *key == "storage.charset") {
                    self.native_ebcdic = false;
                }
                // Only P64 leaves RETURN-CODE not known; the next size given makes it known again.
                if let Some((_, value)) = changes.iter().find(|(key, _)| *key == "run.return-code") {
                    self.return_code_unknown = (*value == "\"unknown\"").then(|| p64_unknown_why(&self.rules));
                    self.return_code_untold = false;
                }
                if changes.iter().any(|(key, _)| *key == "storage.address") {
                    self.address_untold = false;
                }
                self.change(&changes, evidence, &s.text)
            }
            Effect::Initial(is_initial) => self.is_initial = is_initial,
            // GUID-757FB533: INITIAL and INIT-BY-TYPE together are an error of the syntax checker.
            Effect::InitialOne if self.init_by_type => {
                return Err(refused(&format!("the option {}", s.text), "with INIT-BY-TYPE, as its page makes the two together an error (GUID-757FB533)"));
            }
            Effect::InitialOne => self.initial_given = true,
            Effect::InitByType(true) if self.initial_given => {
                return Err(refused(&format!("the option {}", s.text), "with INITIAL, as the page of INITIAL makes the two together an error (GUID-757FB533)"));
            }
            Effect::LiteralSize(bytes) => self.literal_value_size = bytes,
            Effect::CompleteQualifiers(completes) => self.completes_qualifiers = completes,
            Effect::Dynamic(is_dynamic) => self.is_dynamic = is_dynamic,
            Effect::RemoveSigns(removes) => self.removes_signs = removes,
            Effect::ControlByte(has) => self.has_control_byte = has,
            Effect::CheckVarying(checks) => self.checks_varying = Some(checks),
            Effect::EmptyParts(allows) => self.allows_empty_parts = allows,
            Effect::PartChecks { empty, ends, bounds } => {
                (self.allows_empty_parts, self.checks_part_ends) = (empty, ends);
                self.checks_bounds |= bounds;
            }
            Effect::Bounds(checks) => self.checks_bounds = checks,
            Effect::CutsSubscripts(cuts) => self.cuts_subscripts = cuts,
            Effect::InitializePointers(does) => self.init_pointers_given = Some(does),
            Effect::FastInit(is_fast) => self.fast_init = is_fast,
            Effect::ObjectControls(w, p, n) => {
                self.object_working_storage = w.or(self.object_working_storage);
                self.class_object_paragraph = n.or(self.class_object_paragraph);
                self.parameter_types = p.unwrap_or(self.parameter_types);
            }
            Effect::DisplayOnCrt(is_crt) => self.displays_on_crt = is_crt,
            Effect::IdentifierLength(n) => self.identifier_length = Some(n),
            Effect::NativeEbcdic(is_ebcdic) => self.native_ebcdic = is_ebcdic,
            Effect::ClearAfterWrite(clears) => self.clears_after_write = clears,
            // It sets DEFAULTBYTE"0" and ACCEPTREFRESH "immediately" (cyadir of Object COBOL 4.1,
            // HRCDRHCDIR4H of Visual COBOL 8.0).
            Effect::Ms(true) => {
                self.ms = true;
                for each in settings(directive_sets::micro_focus().of_directive("MS")).expect("these are directives") {
                    let effect = by_set(family)(&each, &self.rules);
                    self.take(&each, effect, family, Place::BeforeAll)?;
                }
            }
            Effect::Ms(false) => self.ms = false,
            Effect::OpenEsql(None) => (self.open_esql, self.error_map, self.sql_login) = (None, None, SqlLogin::default()),
            Effect::OpenEsql(Some(options)) => {
                let o = self.open_esql.get_or_insert_with(OpenEsqlOptions::default);
                for option in options {
                    if let SqlOption::ErrorMap(name) = &option {
                        self.error_map = Some(name.clone());
                    }
                    match &option {
                        SqlOption::Db(source) => self.sql_login.source.clone_from(source),
                        SqlOption::Pass(login) => self.sql_login.login.clone_from(login),
                        _ => {}
                    }
                    if let Err(why) = o.take(option) {
                        let why = match why {
                            ESQLVERSION_TAKEN_BACK => unsettled_why(crate::unspecified::registry().decide("UDI010", &self.rules.unspecified), why),
                            other => other.to_string(),
                        };
                        return Err(refused(&format!("the option {}", s.text), &why));
                    }
                }
                if o.allow_null_char && o.picx_binding != PicxBinding::Default {
                    let why = "as ALLOWNULLCHAR goes only with PICXBINDING=DEFAULT (GUID-B62C5427)";
                    return Err(refused(&format!("the option {}", s.text), why));
                }
                // ANSI92ENTRY closes the cursors which are not WITH HOLD when a transaction ends (HRDBRHSQLO05), and
                // UNOPTIMIZED keeps them open after COMMIT and ROLLBACK (GUID-A6D23CA1, GUID-773F494B); no page
                // tells which one wins.
                if o.ansi92_entry && o.unoptimized {
                    let why = "as with ANSI92ENTRY the cursors which are not WITH HOLD are closed when a transaction ends (HRDBRHSQLO05), with BEHAVIOR=UNOPTIMIZED they stay open after COMMIT and ROLLBACK (GUID-A6D23CA1, GUID-773F494B), and no page tells which one wins";
                    return Err(refused(&format!("the option {}", s.text), why));
                }
            }
            Effect::AcceptRefresh(refreshes) => self.accept_refresh = refreshes,
            Effect::Flag(flag) => {
                self.flag = flag;
                self.flags_known(s)?;
            }
            Effect::FlagAs(severity) => {
                self.flag_as = severity;
                self.flags_known(s)?;
            }
            Effect::FlagStd(subset) => {
                self.flag_std = subset;
                self.flags_known(s)?;
            }
            Effect::FlagCd(severity) => {
                self.flag_cd = severity;
                self.flags_known(s)?;
            }
            Effect::Currency(sign) => self.currency = sign,
            Effect::DbcsForN(is_dbcs) => self.n_is_dbcs = Some(is_dbcs),
            Effect::ZeroLengthFalse(is_false) => self.zero_length_false = is_false,
            Effect::RoundsAfterFloating { sending, receiving } => {
                self.rounds_after_floating = sending;
                self.rounds_with_floating_receiver = receiving;
            }
            Effect::CallNamesCut(length) => self.call_names_cut = length,
            Effect::CommaInSubscripts(is_point) => self.comma_in_subscripts = is_point,
            Effect::CommaInData(xml, json) => (self.comma_in_xml, self.comma_in_json) = (xml, json),
            Effect::ReturnCodeComp5(is_comp5) => self.return_code_comp5 = is_comp5,
            Effect::NoMf(no) => self.no_mf = no,
            Effect::MfAlone => {
                if let Err(why) = self.take_mf_alone() {
                    *self = before;
                    return Err(refused(&format!("the option {}", s.text), &why));
                }
            }
            Effect::MfLevel(level) => (self.no_mf, self.given_mf_level) = (false, Some(level)),
            Effect::FoldCallNames(folds) => (self.folds_call_names, self.folds_to_lower) = (folds, false),
            Effect::FoldCallNamesToLower => (self.folds_call_names, self.folds_to_lower) = (true, true),
            Effect::HostNumMove(checks) => self.host_num_move = checks,
            Effect::DeEditIgnoresPicture(ignores) => self.de_edit_ignores_picture = ignores,
            Effect::HostNumCompare(checks) => self.host_num_compare = checks,
            Effect::SpacesZero(on) => self.spaces_zero = on,
            Effect::ConstantsInNormalOrder(on) => self.constants_in_normal_order = on,
            Effect::CurrentDate(form) => self.current_date = form,
            Effect::SynchronizesGroups(on) => self.synchronizes_groups = on,
            Effect::BinaryLiterals(are_boolean) => self.binary_literals_are_boolean = Some(are_boolean),
            Effect::PerformDepth(depth) => self.perform_depth = depth,
            Effect::StickyPerform(is_sticky) => self.sticky_perform = is_sticky,
            Effect::AreaCheck(checks) => self.area_check = checks,
            Effect::KeepLinks(keeps) => (self.keeps_links, self.keeps_all_links, self.links_untold) = (Some(keeps), false, false),
            Effect::KeepAllLinks => (self.keeps_links, self.keeps_all_links, self.links_untold) = (Some(true), true, false),
            Effect::IsoSwitches(iso) => (self.own_switches, self.iso_switches) = (!iso, iso),
            // The settings of a program are those before it: what is asked for in it is what it has.
            Effect::KeyCheck(true) if place == Place::InProgram && self.checks_keys => {}
            Effect::KeyCheck(checks) => (self.checks_keys, self.key_check_given) = (checks, checks),
            Effect::SharesFiles(shares) => self.shares_files = shares,
            Effect::FileShare(shares) => (self.shares_files, self.write_locks) = (shares, shares),
            Effect::WriteLocks(locks) => self.write_locks = locks,
            Effect::WritesThrough(through) => self.writes_through = through,
            Effect::DetectsLocks(detects) => self.detects_locks = detects,
            Effect::RetriesLocks(retries) => self.retries_locks = retries,
            Effect::NamesPrinterFiles(names) => (self.names_printer_files, self.printer_file) = (names, None),
            Effect::PrinterFile(name) => (self.names_printer_files, self.printer_file) = (false, Some(name)),
            Effect::PrintExtension(extension) => self.print_extension = extension,
            Effect::IndexFormat(format) => self.index_format = Some(format),
            // "FILETYPE"integer" sets IDXFORMAT"integer" immediately", "$SET: 任意" (HRCDRHCDIR37). In a program the settings
            // are those before it here, as for IDXFORMAT; FILETYPE"0" changed nothing there before FILETYPE set IDXFORMAT
            // with it, and a program with it runs as before, so it changes nothing there either.
            Effect::FileType(format) => (self.file_type, self.index_format) = (format, Some(format)),
            Effect::CompOverflow(undefined) => self.comp_overflow_undefined = undefined,
            Effect::IgnoreCancel(ignores) => self.ignores_cancel = ignores,
            Effect::MapNames(maps) => self.maps_names = maps,
            Effect::ExecutableHasProgramId(has) => self.executable_has_program_id = has,
            Effect::ProgramIdComment(is) => self.program_id_comment = is,
            Effect::ExecutableFile(directive, name) => {
                self.executable_files.retain(|(d, _)| *d != directive);
                self.executable_files.extend(name.map(|name| (directive, name)));
            }
            Effect::ByteModeMove(by_bytes) => self.byte_mode_move = by_bytes,
            Effect::ExitProgramGoesBack(goes_back) => self.exit_program_goes_back = goes_back,
            Effect::RestrictGoTo(restricts) => self.restricts_go_to = restricts,
            Effect::NextSentenceContinues(continues) => self.next_sentence_continues = continues,
            Effect::AlphabetStart(start) => self.alphabet_start = start,
            Effect::SymbolStart(start) => self.symbol_start = start,
            Effect::OldBlankLine(old) => self.old_blank_line = old,
            Effect::ExternalIndexes(external) => self.external_indexes = external,
            Effect::InitByType(by_type) => self.init_by_type = by_type,
            Effect::Osvs(osvs) => self.osvs = osvs,
            Effect::RmFileErrors(level) => self.rm_file_errors = level,
            Effect::SignDiscard(discards) => self.sign_discard = discards,
            Effect::CommandLineLinkage(gets) => self.command_line_linkage = gets,
            Effect::ParameterCountCheck(checks) => self.checks_parameter_count = checks,
            Effect::DefaultCalls(first) => self.default_returning_first = first,
            Effect::Prototype(check) => self.prototype = check,
            Effect::PreserveCase(keeps) => (self.preserves_case, self.preserve_case_given) = (keeps, true),
            Effect::CicsTranslator { linkage, length } => {
                self.cics_linkage = linkage.unwrap_or(self.cics_linkage);
                self.cics_default_length = length.unwrap_or(self.cics_default_length);
            }
            // "$SET: なし" (HRCDRHCDIR9K of Enterprise Developer 11.0).
            Effect::CicsEcm(_) if place != Place::Outside => {
                return Err(refused(&format!("the option {}", s.text), "in the source, as its page does not let it be in $SET (HRCDRHCDIR9K)"));
            }
            Effect::CicsEcm(Some(ecm)) => {
                self.cics_linkage = ecm.linkage.unwrap_or(self.cics_linkage);
                self.cics_ecm_function = ecm.function.or(self.cics_ecm_function);
            }
            // NOCICSECM is the default (HRCDRHCDIR9K), and so are LINKAGE=YES and no FUNCTION or OPTION with it: what
            // CICSECM(...) set before is gone.
            Effect::CicsEcm(None) => (self.cics_linkage, self.cics_ecm_function) = (true, None),
            Effect::DeclareInLocalStorage(keeps) => self.declare_in_local_storage = keeps,
            Effect::DisplayAt(colours) => self.display_at = colours,
            Effect::LengthFromCatalog(from_catalog) => self.length_from_catalog = from_catalog,
            Effect::RecordWords(has_them) => self.record_words = has_them,
            Effect::SynchronizesUpTo(most) => self.synchronizes_up_to = most,
            Effect::NativeFloats(native) => self.native_floats = native,
            Effect::ConvertsFileStatus(converts) => self.converts_file_status = converts,
            Effect::HostFd(hostfd) => self.hostfd = hostfd,
            Effect::InDd(directive) => self.indd = directive,
            Effect::OutDd(directive) => self.outdd = directive,
            Effect::LinksUntold => (self.keeps_links, self.keeps_all_links, self.links_untold) = (Some(true), false, true),
            Effect::DisplaySign(sign) => self.display_sign = sign,
            Effect::Trace(traces) => self.traces = traces,
            Effect::IgnoreExec(ignores) => self.ignores_exec = ignores,
            // HRCDRHCDIR5Q: REWRITE-LS cannot be in $SET.
            Effect::OnOff(Flag::RewriteLs, _) if place != Place::Outside => {
                return Err(refused(&format!("the option {}", s.text), "in the source, as its page does not let it be in $SET (HRCDRHCDIR5Q)"));
            }
            Effect::OnOff(flag, on) => self.flags.set(flag, on),
            Effect::OnlyOutside(why) if place != Place::Outside => return Err(refused(&format!("the option {}", s.text), why)),
            Effect::OnlyOutside(_) => {}
            Effect::SourceEncoding(_) if place != Place::Outside => {
                return Err(refused(&format!("the option {}", s.text), "in the source, as it can only be given outside it (GUID-8D8BB85B)"));
            }
            Effect::SourceEncoding(encoding) => self.source_encoding = encoding,
            Effect::RuntimeEncoding(encoding) => self.runtime_encoding = Some(encoding),
            Effect::TabStop(stop) => self.tab_stop = Some(stop),
            Effect::ReportLine(length) => self.report_line = length,
            Effect::SequentialLines(are_lines) => (self.sequential_lines, self.sequential_advancing) = (are_lines, false),
            Effect::SequentialAdvancing => (self.sequential_lines, self.sequential_advancing) = (false, true),
            // Each as if it were by itself; where DIALECT can be is checked below. What a directive
            // in the page of a dialect sets in turn does not count, as the page gives what is set in
            // the end: that of ANS85 has NOOPTIONAL-FILE before NORM, which sets OPTIONAL-FILE.
            // ACU, RM and NORM set their directives in the same way, and ACU or RM in such a list,
            // as RM"ANSI" in that of DIALECT"RM", only itself.
            Effect::Dialect(..) | Effect::Acu(true) | Effect::Rm(_) => {
                if matches!(effect, Effect::Acu(_)) {
                    self.acu = true;
                }
                let sets = directive_sets::micro_focus();
                let directives = match effect {
                    Effect::Dialect(_, directives) => directives,
                    Effect::Rm(None) => sets.of_directive("NORM"),
                    Effect::Rm(Some(false)) => sets.of_directive("RM"),
                    Effect::Rm(Some(true)) => sets.of_directive("RM\"ANSI\""),
                    _ => sets.of_directive("ACU"),
                };
                let list = settings(directives).expect("the lists of DIALECT, NORM, RM and ACU are directives");
                // MF in the list is the level of the release, NOMF none: a level given before is gone.
                if matches!(effect, Effect::Dialect(..)) && list.iter().any(|each| matches!(each.name.as_str(), "MF" | "NOMF")) {
                    self.given_mf_level = None;
                }
                for each in list {
                    // As IBMCOMP of DIALECT"RM", only a subset of what it does when given directly (GUID-FFB75D4D, byc1742952256386).
                    let instead = match effect {
                        Effect::Dialect(dialect, _) => sets.instead(dialect, &each.text),
                        _ => None,
                    };
                    let effect = match by_set(family)(&each, &self.rules) {
                        // The lists of some dialects from 2.1 to 2.2 Update 1 have it without the value which its page asks for.
                        _ if each.text == "STICKYLINKAGE" => Effect::LinksUntold,
                        _ if instead.is_some() => rules(instead.expect("it is there")),
                        // Only the list of DIALECT"MF" of level 11 has these two (cyadir of Server Express 2.0 and 2.2 SP1).
                        // NOAPOST is no directive there: the opposite of APOST is QUOTE, which the list sets as well.
                        // MF"11" is not the default, which is MF"10", and by the page of MF it needs EARLY-RELEASE, which the
                        // list does not have. It changes nothing here: the grammars read these products with the words of
                        // level 11 with or without it, and the list has DBCS"3" and DBSPACE, which MF"11" sets, as well.
                        _ if each.text == "NOAPOST" || each.text == "MF\"11\"" => Effect::None,
                        Effect::Dialect(..) => Effect::None,
                        Effect::Acu(on) => {
                            self.acu = on;
                            Effect::None
                        }
                        Effect::Rm(rm) => {
                            self.rm = rm;
                            Effect::None
                        }
                        // The level was reset above.
                        Effect::MfAlone => Effect::NoMf(false),
                        effect => effect,
                    };
                    if let Err(why) = self.take(&each, effect, family, Place::BeforeAll) {
                        *self = before;
                        return Err(refused(&format!("the option {}", s.text), &format!("as it sets {}: {why}", each.text)));
                    }
                }
                if let Effect::Dialect(dialect, _) = effect {
                    // DIALECT"MF" sets the defaults again, so it is as none.
                    self.mf_dialect = if dialect == "MF" { "" } else { dialect };
                    // Its list has given each of them, and what it is for, the dialect itself tells.
                    self.mainframe_words.clear();
                    // Those of a dialect given before are gone, as is the dialect.
                    let own = |dialect: &str| sets.dialect(dialect).map_or(&[][..], |d| &d.rules[..]);
                    if !own(before.mf_dialect).is_empty() {
                        self.change(&sets.without_dialect, Evidence::Manual, &s.text);
                    }
                    self.change(own(dialect), Evidence::Manual, &s.text);
                    // "NOPRESERVECASE (or PRESERVECASE if the DIALECT"ENTCOBOL" compiler directive is set)" is the default up to
                    // 2.3 (HRCDRHCDIRC9).
                    if !self.preserve_case_given && default_form("PRESERVECASE", &self.rules) == Some("NOPRESERVECASE") {
                        self.preserves_case = dialect == "ENTCOBOL";
                    }
                    if eight_byte_procedure_pointers(dialect, self.rules.mf_level()) {
                        let eight = rules(&[("storage.procedure-pointer", "8"), ("storage.usage.PROGRAM-POINTER", "8")]);
                        if let Err(why) = self.take(s, eight, family, Place::BeforeAll) {
                            *self = before;
                            return Err(refused(&format!("the option {}", s.text), &why));
                        }
                    }
                }
                // The sign which RM takes is its own, and NORM gives back the one before (HRCDRHCDIR5R).
                if let Effect::Rm(rm) = effect {
                    self.rm = rm;
                    match rm {
                        Some(_) if before.rm.is_none() => self.sign_before_rm = Some(before.rules.storage.default_sign),
                        Some(_) => {}
                        None => {
                            if let Some(sign) = self.sign_before_rm.take() {
                                let mut rules = Rules::clone(&self.rules);
                                rules.storage.default_sign = sign;
                                self.rules = Arc::new(rules);
                            }
                        }
                    }
                }
            }
            // Its default; after ACU its page does not tell what it sets back.
            Effect::Acu(false) if self.acu => {
                let why = "after ACU, as its page does not tell which directives it sets back";
                return Err(refused(&format!("the option {}", s.text), &unsettled_why(crate::unspecified::registry().decide("UDI004", &self.rules.unspecified), why)));
            }
            Effect::Acu(false) => {}

            Refused(why) => return Err(refused(&format!("the option {}", s.text), why)),
            Effect::Unsettled(why) => {
                // It sets ODOSLIDE (HRCDRHCDIR8Z), for what check tells of the records.
                if s.name == "ODOOSVS" {
                    self.change(&[("storage.after-variable-table", "\"moves\"")], Evidence::Manual, "ODOOSVS");
                }
                return Err(refused(&format!("the option {}", s.text), &why));
            }
            Effect::Unknown => return Err(format!("there is no option {}", crate::password::in_directive(&s.text))),
        }
        if family == Family::MicroFocus {
            self.keep_mainframe_word(&s.name);
        }
        self.show_signs(s);
        self.fold_names_of_programs(&s.text);
        if family == Family::MicroFocus {
            if let Err(why) = self.take_dbcs(s) {
                *self = before;
                return Err(refused(&format!("the option {}", s.text), &why));
            }
            // "The behavior of a program compiled with DBSPACE(MIXED) and CHARSET(EBCDIC) is undefined" (HRCDRHCDIR2J),
            // in either order.
            if self.dbcs_space_mixed && self.rules.storage.ebcdic == Some(true) {
                *self = before;
                let why = "as with DBSPACE\"MIXED\" and CHARSET\"EBCDIC\" together what a program does is undefined (HRCDRHCDIR2J)";
                return Err(refused(&format!("the option {}", s.text), &unsettled_why(crate::unspecified::registry().decide("UDI006", &self.rules.unspecified), why)));
            }
            // "NCHAR and DBCS are mutually exclusive directives" (HRCDRHCDIR4J), in either order.
            if self.nchar && self.dbcs_given {
                *self = before;
                return Err(refused(&format!("the option {}", s.text), "as NCHAR and DBCS exclude each other (HRCDRHCDIR4J)"));
            }
        }
        let can_be = (family == Family::MicroFocus).then(|| in_source_of(&s.name, &s.arguments, s.parenthesized, &before.rules));
        let is_for_all = match family {
            Family::Ibm => s.is_definition(),
            Family::MicroFocus => can_be != Some(InSource::Anywhere),
            _ => false,
        };
        let is_late = place == Place::InProgram || is_for_all && !matches!(place, Place::Outside | Place::BeforeAll);
        // Those which can only be before the first line of COBOL code are refused there also where they change no setting, which
        // `does_same` below would let pass: DIALECT sets the format too, which the reader would take (that meaning of Initial is
        // in cyadir of Object COBOL 4.1), and TRUNCINC is taken by the reader of ++INCLUDE.
        if let Some(why) = can_be.filter(|_| is_late).and_then(|can_be| late_initial(&s.name, can_be, &before.rules)) {
            *self = before;
            return Err(refused(&format!("the option {}", s.text), &why));
        }
        // SPZERO and NOSPZERO: "$SET: Any", Phase Both, each statement after them has its setting (HRCDRHCDIR64), see
        // `Program::spaces_zero` of cobaltite-semantics.
        // DBSPACE and NODBSPACE where their page has "$SET: 任意" (HRCDRHCDIR2J of 2.1 to 2.3; cyadir of Object COBOL
        // 4.1, Server Express 2.2 SP1 and 4.0 SP2): between programs they are for the programs after them, in a program
        // for what is compiled after their $SET (HHBUCHCOMP08 of Enterprise Developer 2.3), each statement and data
        // description, see `Program::dbcs_space_turned` of cobaltite-semantics.
        // LEVEL78-PREC and NOLEVEL78-PREC: each level 78 after them has its setting ("$SET: Any", chq1747658133654), see
        // `Program::normal_order` of cobaltite-semantics.
        // BINLIT: each literal B"..." after it has its setting (GUID-9B910ADC), see `Program::boolean_literals` of
        // cobaltite-semantics.
        // APOST and QUOTE (HRCDRHCDIR19, HRCDRHCDIR5E), FP-ROUNDING (HRCDRHCDIR8R) and ZEROLENGTHFALSE (HRCDRHCDIR7G), each
        // "$SET: 任意": see `Program::settings_at` of cobaltite-semantics.
        // IGNOREEXEC and NOIGNOREEXEC: the EXEC statements after it (GUID-BD48A3B0), see `Dialect::drop_ignored_exec` of
        // cobaltite-grammars.
        // The others of `COUNTS_BY_PLACE`, as OLDNEXTSENTENCE ("$SET: Any", HRCDRHCDIR4Q; cyadir of Object COBOL 4.1): see
        // `Program::settings_at` too.
        let is_anywhere = can_be == Some(InSource::Anywhere);
        let is_for_statements_after = is_anywhere && counts_by_place(&s.name);
        if is_late && !is_for_clauses_after(family, s) && !is_for_statements_after && (s.is_definition() || !self.does_same(&before)) {
            *self = before;
            let what = if is_for_all { "the first program" } else { "a program" };
            let why = match is_anywhere {
                true => format!("which is not before {what}: its page lets it be in any $SET ({}), but only one before a program is done here", page_of(&s.name, &self.rules)),
                false => format!("which is not before {what}"),
            };
            return Err(refused(&format!("the option {}", s.text), &why));
        }
        Ok(())
    }

    /// [MF] MF, MFLEVEL or LANGLEVEL without a level. "Specifying MF without a parameter ... sets MF"10"" unless EARLY-RELEASE is
    /// set, which is not supported (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1, the levels 10 and 11).
    /// Elsewhere no page tells it, the point UDI070, asked where something would change: a level, DBCS or DBSPACE was given.
    pub(crate) fn take_mf_alone(&mut self) -> Result<(), String> {
        self.no_mf = false;
        let (sets, is_told) = mf_alone(self.rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")));
        let mut after = self.clone();
        after.given_mf_level = Some(sets);
        after.take_dbcs(&settings(&format!("MF\"{sets}\""))?[0])?;
        if !is_told {
            // As `dbspace_by_mf_alone`, which the reading of the source asks.
            after.dbcs_space_given = self.dbcs_space_given || self.dbcs_space != after.dbcs_space;
            let is_other = |level: u8| level != sets;
            let changes = self.given_mf_level.is_some_and(is_other) || self.dbcs.is_some() && self.dbcs != after.dbcs || self.dbcs_space != after.dbcs_space;
            if !changes {
                return Ok(());
            }
            if let Err(refusal) = crate::unspecified::registry().decide("UDI070", &self.rules.unspecified).noted() {
                return Err(refusal.with("after a level, DBCS or DBSPACE which it could change, as no page tells what it sets without a level (HRCDRHCDIR4E)"));
            }
        }
        *self = after;
        Ok(())
    }

    /// [MF] Whether a part of an item of LINKAGE can go beyond the end of the item, as long as it stays in the storage which
    /// the item is in: that of the argument, to the end of its level 01, or that at the address. Without SSRANGE"2" or "3"
    /// (HRCDRHCDIR6Q) the end is not checked and the result is undefined (HRLHLHCLANU045F005), and the examples of the vendor
    /// have the bytes behind such an item (HRLHLHEXAM04).
    pub fn lets_parts_leave_linkage(&self) -> bool {
        is_micro_focus(&self.rules) && !self.checks_part_ends
    }

    /// [MF] Whether what a statement gives away, as an argument by reference, can be used beside the item which is named: the examples of
    /// Micro Focus do so (HRLHLHEXAM04). SSRANGE of this source does not count, as it checks only the parts in its own text.
    pub fn gives_storage_around_items(&self) -> bool {
        is_micro_focus(&self.rules)
    }

    /// [MF] Whether INITIALIZE sets data pointers, program pointers and object references.
    /// - INITPTR and NOINITPTR tell it, whatever the level is (GUID-71314EC2). By the same page INITPTR is "on by default for MF15
    ///   and ISO2002, off by default for the mainframe dialects", as INITIALIZE leaves such items out "except ... when dialect
    ///   specified is MF15 or ISO2002" (HRLHLHPDF90B from 2.1 on); ISO2002 is refused as a directive.
    /// - The books of level 12 have neither directive and no such condition: they are set (lhpdf90b). Those of level 14 do not
    ///   agree: the point UDI071, whose value is that of level 12 ([`Settings::initialize_asks`]).
    /// - Up to level 11 "index and pointer data items" are not affected (lrpdf9); object references are the point UDI072, whose
    ///   value is the same.
    pub fn initializes_pointers(&self) -> bool {
        let own = self.rules.mf_level().unwrap_or(24);
        match own {
            ..=11 => false,
            12..=14 => true,
            _ => self.init_pointers_given.unwrap_or(!self.no_mf && self.given_mf_level.unwrap_or(own) >= 15),
        }
    }

    /// [MF] Why INITIALIZE of an item called `name` cannot be done, which is or has pointers or object references that it would
    /// set or leave, where the books do not tell which:
    /// - UDI071: at level 14 REUZE Developer 6.0d sets them (lhpdf90b), Studio Enterprise Edition 6.0 for UNIX leaves them unless
    ///   the dialect is MF15 or ISO2002 (HRLHLHPDF90B). Level 13, of which there is no book, is between that and level 12.
    /// - UDI072: up to level 11 the page names index and pointer items as not affected, not object references (lrpdf9).
    pub fn initialize_asks(&self, name: &str, pointers: bool, objects: bool) -> Result<(), String> {
        let own = self.rules.mf_level().unwrap_or(24);
        let policy = &self.rules.unspecified;
        if matches!(own, 13 | 14) && (pointers || objects) {
            if let Err(refusal) = crate::unspecified::registry().decide("UDI071", policy).noted() {
                return Err(refusal.with(&format!("not supported: INITIALIZE of {name}, which is or has a pointer or an object reference, as the books of level 14 do not agree on whether it sets it (lhpdf90b, HRLHLHPDF90B)")));
            }
        }
        if own <= 11 && objects {
            if let Err(refusal) = crate::unspecified::registry().decide("UDI072", policy).noted() {
                return Err(refusal.with(&format!("not supported: INITIALIZE of {name}, which is or has an object reference, as the books up to level 11 do not tell whether it sets it (lrpdf9)")));
            }
        }
        Ok(())
    }

    /// [MF] Whether NOBWZSTAR holds if neither form is given: up to level 11 (directives/MF.toml).
    pub fn is_without_bwz_star_by_default(&self) -> bool {
        Family::of(&self.rules) == Some(Family::MicroFocus) && default_form("BWZSTAR", &self.rules) == Some("NOBWZSTAR")
    }

    /// [MF] Whether the external names of the EXTERNAL entries of a program have to differ (HRLHLHPDF409).
    pub fn external_names_differ(&self) -> bool {
        Family::of(&self.rules) == Some(Family::MicroFocus)
    }

    /// [MF] Whether `#` can be before a data name and nowhere else in a word (MAiFIN4xY6iPJGWv~M5oZA, HRLHLHCLANU002).
    pub fn number_sign_is_only_first(&self) -> bool {
        Family::of(&self.rules) == Some(Family::MicroFocus)
    }

    /// [MF] The products up to level 10: a word has "not more than 30 characters" (lrclan of Object COBOL 4.1). A longer name is
    /// refused, whatever the directives are.
    pub fn allows_only_30_characters(&self) -> bool {
        self.rules.mf_level().is_some_and(|level| level <= 10)
    }

    /// [MF] LANGLEVEL"10" and below, also as MF and MFLEVEL: data names are cut to 30 characters (HRCDRHCDIR4E, rhcdir4e of the
    /// products of level 12). Not with the products of level 11: their page of MF, whose default is MF"10", does not say so
    /// (cyadir), and "the character-string may contain 31 characters" (lrclan). Those before take no longer name at all, see
    /// [`Settings::allows_only_30_characters`].
    pub fn cuts_data_names(&self) -> bool {
        self.given_mf_level.is_some_and(|level| level <= 10) && !matches!(self.rules.mf_level(), Some(..=11))
    }

    /// [MF] The class test ALPHABETIC takes no lower-case letters with `--dialect MF:LEVEL-1` and `MF:LEVEL-2`: MF"3" "changes behavior of
    /// ALPHABETIC test to include lower-case ... MF"n", n>3, includes MF"3"" (compatibility-guide-90 of COBOL for UNIX for HP
    /// MPE/iX, level 5). Not with the directive in a later product: there ANS85, the default, "regards lower case as alphabetic"
    /// at every level (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1, HRCDRHCDIR18).
    pub fn alphabetic_is_upper_case(&self) -> bool {
        self.rules.mf_level().is_some_and(|level| level < 3)
    }

    /// [MF] DBCS and DBSPACE, also those which other directives set "immediately" ([`dbcs_by`], [`dbspace_by`]). The directives refused
    /// are not here.
    pub(crate) fn take_dbcs(&mut self, s: &Setting) -> Result<(), String> {
        let name = s.name.replace('-', "").to_uppercase();
        let level = s.whole.first().and_then(|a| a.parse::<u8>().ok());
        let arguments: Vec<&str> = s.whole.iter().map(String::as_str).collect();
        let product = self.rules.mf_level().map(u32::from);
        match (name.as_str(), arguments.len()) {
            ("DBCSSOSI", _) => self.dbcs_sosi = true,
            ("NODBCSSOSI", _) => self.dbcs_sosi = false,
            ("DBCHECK" | "NODBCHECK", 0) => self.dbcs_check = name == "DBCHECK",
            _ => {}
        }
        let dbcs = mf::dbcs_by(&name, &arguments, product);
        self.dbcs = dbcs.or(self.dbcs);
        match (name.as_str(), s.whole.len(), level) {
            ("DBCS", 1, Some(1..=3)) => self.dbcs_given = true,
            ("NODBCS", 0, _) => self.dbcs_given = false,
            _ => {}
        }
        // NCHAR without a value is NCHAR"2", and JAPANESE the same as NCHAR (HRCDRHCDIR4J, HRCDRHCDIR8V).
        match (name.as_str(), s.whole.len(), level) {
            ("NCHAR" | "JAPANESE", 0, _) | ("NCHAR" | "JAPANESE", 1, Some(2)) => self.nchar = true,
            ("NONCHAR" | "NOJAPANESE", 0, _) => self.nchar = false,
            _ => {}
        }
        let dbcs_space = dbspace_by(&name, &arguments, self.dbcs_space_given, product);
        self.dbcs_space = dbcs_space.unwrap_or(self.dbcs_space);
        self.dbcs_space_given |= dbcs_space.is_some();
        // DBSPACE"MIXED" sets DBSPACE and its rules for SPACE; DBSPACE and NODBSPACE, the other forms of the directive,
        // turn the rules off (HRCDRHCDIR2J). Whether a directive which sets DBSPACE as its dependency, such as NCHAR"2"
        // or MF"8", keeps them, no page tells.
        match (name.as_str(), arguments.as_slice()) {
            ("DBSPACE", [m]) if is_mixed(m) => self.dbcs_space_mixed = true,
            ("DBSPACE" | "NODBSPACE", []) => self.dbcs_space_mixed = false,
            _ if dbcs_space.is_some() && self.dbcs_space_mixed => {
                return Err(unsettled_why(crate::unspecified::registry().decide("UDI065", &self.rules.unspecified), "after DBSPACE\"MIXED\", as it sets DBSPACE, and no page tells whether the rules of MIXED for SPACE stay (HRCDRHCDIR2J)"));
            }
            _ => {}
        }
        Ok(())
    }

    /// [MF] The level of DBCS, 0 for NODBCS: given, or else the default of the platform, DBCS"3" on
    /// Windows (HRCDRHCDIR2I). On UNIX the page of DBCS gives NODBCS, but DIALECT"MF", the default
    /// dialect (HRCDRHCDIR2P), sets DBCS"3" (HRCDRHCDIRB7), so there it is not known. The error is why.
    /// The pages of DBCS of 2.1 to 4.0 give NODBCS as the default with no platform (HRCDRHCDIR2I of ED21, ED22,
    /// ED22U1, ED22U2, ED23, ED23U1, VC23U2, VC30, ED30, VC40); DBCS"3" on Windows came with 5.0. DIALECT"MF" is their
    /// default dialect too, and sets DBCS"3" (HRCDRHCDIR2P, HRCDRHCDIRB7 of the same books), so with these products
    /// the default is not known on any platform: the point UDI007 of the registry of behaviour no manual settles, which
    /// the policy of the rules decides (refused by default; `unguaranteed` takes DBCS"3" with a warning).
    /// With the other products from level 12 on the point is there on UNIX only: rhcdir2i gives DBCS"3" for Net Express 5.1
    /// WrapPack 1 (level 12) and REUZE Developer 6.0d (level 14), both for Windows, and NODBCS for Server Express 4.0 to 5.1
    /// WrapPack 2, for UNIX, whose DIALECT"MF" (rhcdirb7) sets DBCS"3"; from 5.0 on HRCDRHCDIR2I has the two platforms.
    /// Level 11 on UNIX has NODBCS: the page of DBCS and DIALECT"ANS85", the default dialect there, which has NOMF too, so that
    /// the default of MF counts for nothing (cyadir of Server Express 1.0 to 2.2 SP1).
    /// Levels 8 to 10 are in the point on every platform: they have no DIALECT, and the default of MF, the level itself, sets
    /// DBCS"3" as it is above 7, against the page of DBCS, "Environment: All" (DBCS and MF of the System Reference Volume 2,
    /// B2433-90046, MF"9"; cyadir of Object COBOL 4.1, MF"10"). No page of the products of level 8 is used: by these pages MF"8" sets DBCS"3" too.
    /// Level 11 on Windows, Net Express 3.0 and 3.1, is as level 10: NODIALECT is the default there, and all defaults are those
    /// of Object COBOL 4.0 (mcdire). Up to level 7 nothing is accepted: by the same pages MF"7" sets
    /// DBCS"2", and nothing below it sets DBCS, so DBCS"3" would be wrong.
    pub fn dbcs_level(&self) -> Result<u8, String> {
        self.dbcs_level_noticed().map(|(level, _)| level)
    }

    /// [MF] [`Settings::dbcs_level`], with the warning of the point UDI007 where the policy accepted it.
    pub fn dbcs_level_noticed(&self) -> Result<(u8, Option<crate::unspecified::Notice>), String> {
        use crate::unspecified::{registry, Decision};
        let version = self.rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")).unwrap_or_default();
        let nodbcs_everywhere = default_form("DBCS", &self.rules) == Some("NODBCS");
        let label = version.strip_prefix("LEVEL-").map_or_else(|| version.to_string(), |level| format!("level {level}"));
        // The point UDI007, with the pages which contradict each other.
        let decided = |why: &str| match registry().decide("UDI007", &self.rules.unspecified) {
            Decision::Accept { value, notice } => Ok((value.parse::<u8>().expect("the values of UDI007 are levels"), Some(notice))),
            Decision::Refuse(r) => Err(r.with(&format!(
                "as {why}: give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N, PIC G and DBCS literals"
            ))),
        };
        let dialect = "(HRCDRHCDIR2I), but DIALECT\"MF\", the default dialect, sets DBCS\"3\" (HRCDRHCDIR2P, HRCDRHCDIRB7)";
        let mf_level = level_of_micro_focus(&self.rules);
        let of_mf = "gives NODBCS as the default on every platform, but the default of MF, above 7, sets DBCS\"3\"";
        match (self.dbcs, self.rules.platform) {
            (Some(level), _) => Ok((level, None)),
            (None, _) if nodbcs_everywhere => decided(&format!("the page of DBCS of {label} gives NODBCS as the default on every platform {dialect}")),
            (None, _) if mf_level.is_some_and(|l| l < 8) => Err(String::from(
                "as DBCS\"3\" is not the default up to level 7: later pages have MF\"7\" set DBCS\"2\", and no lower level set DBCS (DBCS and MF of the System Reference Volume 2, B2433-90046): give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N, PIC G and DBCS literals",
            )),
            (None, _) if mf_level.is_some_and(|l| l < 11) => decided(&format!(
                "the page of DBCS of {label} {of_mf} (DBCS and MF of the System Reference Volume 2, B2433-90046, and of cyadir of Object COBOL 4.1)"
            )),
            (None, Some(Platform::Windows)) if mf_level == Some(11) => decided(&format!(
                "Net Express 3.0 and 3.1 have the defaults of Object COBOL 4.0 (mcdire), and the page of DBCS of level 10 {of_mf} (cyadir of Object COBOL 4.1)"
            )),
            (None, Some(Platform::Windows)) => Ok((3, None)),
            (None, Some(Platform::Unix)) if mf_level == Some(11) => Ok((0, None)),
            (None, Some(Platform::Unix)) => decided(&format!("on UNIX the page of DBCS gives NODBCS as the default {dialect}")),
            (None, None) if mf_level == Some(11) => Err(String::from(
                "as at level 11 NODBCS is the default on UNIX (DBCS and DIALECT\"ANS85\" of cyadir of Server Express 1.0 to 2.2 SP1), on Windows the pages contradict each other (mcdire of Net Express 3.0 and 3.1, cyadir of Object COBOL 4.1), and the rules do not tell the platform: give DBCS\"3\" in the program if it is to have PIC N, PIC G and DBCS literals",
            )),
            (None, None) => Err(format!(
                "as the default of DBCS is DBCS\"3\" on Windows and NODBCS on UNIX (HRCDRHCDIR2I), and the rules do not tell the platform: {}",
                Platform::HOW_TO_SET
            )),
        }
    }

    pub(crate) fn change(&mut self, changes: &[(&'static str, &'static str)], evidence: Evidence, text: &str) {
        let mut rules = Rules::clone(&self.rules);
        for &(key, value) in changes {
            let parsed: Value = value.parse().expect("it is TOML");
            file::set(&mut rules, key, &parsed).expect("the rule has this value");
            if parsed.as_str() == Some("unknown") {
                rules.known.remove(key);
            } else {
                rules.known.insert(key.into(), Known { value: value.into(), file: text.into(), evidence: Some(evidence) });
            }
        }
        self.rules = Arc::new(rules);
    }

    /// CASE or NOCASE, and FOLD-CALL-NAME, together, in any order (HRCDRHCDIR3F). A value of a rule file for which the directive has none stays.
    fn fold_names_of_programs(&mut self, text: &str) {
        let Some(now) = self.rules.run.program_names else { return };
        let is_folded = matches!(now, ProgramNames::LowerCase | ProgramNames::UpperCaseButSet | ProgramNames::LowerCaseButSet);
        let before = self.names_before_folding.filter(|_| is_folded).unwrap_or(now);
        let names = if self.folds_call_names { before.folded(self.folds_to_lower) } else { before };
        self.names_before_folding = Some(before).filter(|_| names != before);
        if names != now {
            self.change(&[("run.program-names", names.value())], Evidence::Manual, text);
        }
    }

    /// Whether programs do the same with both.
    /// DIALECT"MF" sets the defaults again (HRCDRHCDIR2P), among them DBCS"3" and DBSPACE (HRCDRHCDIRB7),
    /// which are those of the default dialect, so DBCS"3" is the same as no level given. On UNIX, where the
    /// page of DBCS disagrees (the point UDI007, see `dbcs_level`), DIALECT"MF" in the program still gives DBCS"3", as its
    /// page says.
    pub(crate) fn does_same(&self, other: &Settings) -> bool {
        let dbcs = |s: &Settings| if s.dbcs == Some(3) && s.dbcs_space { None } else { s.dbcs };
        // LITVAL-SIZE"4" is the system area where addresses have 4 bytes (HRCDRHCDIR47, HRLHLHPDF804).
        let literal = |s: &Settings| s.literal_value_size.filter(|&n| n != 4 || s.rules.storage.address == Some(8));
        let plain = |s: &Settings| Settings {
            rules: Arc::new(Rules { known: Default::default(), ..Rules::clone(&s.rules) }),
            dbcs: dbcs(s),
            dbcs_given: false,
            dbcs_space_given: false,
            literal_value_size: literal(s),
            // From 11 on a level changes here only what INITIALIZE does with pointers.
            given_mf_level: s.given_mf_level.filter(|&level| level <= 10),
            init_pointers_given: Some(s.initializes_pointers()),
            preserve_case_given: false,
            // What DISPLAY does by it is in the rules.
            display_sign: DisplaySign::Compat,
            mainframe_words: BTreeSet::new(),
            shown_before_dialect: None,
            names_before_folding: None,
            // By which name another program can call it, and not what it does (HRCDRHCDIR3R).
            executable_files: Vec::new(),
            ..s.clone()
        };
        plain(self) == plain(other)
    }
}
