//! Options of compilers which are in the source: `CBL` and `PROCESS` of IBM, `$SET`
//! of Micro Focus, and the same and `>>SET` in GnuCOBOL.
//!
//! One which changes what a program does changes the [`Rules`] for it. Those which
//! only are for the listing, the speed or how a program is linked have no effect. All
//! others are refused, so that none is ignored silently.

use std::sync::Arc;

use toml_edit::Value;

use crate::file;
use crate::{Evidence, Known, Platform, ProgramNames, Rules};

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
    /// INITPTR or NOINITPTR of Micro Focus, if one is given: see [`Settings::initializes_pointers`].
    pub init_pointers_given: Option<bool>,
    /// FASTINIT of Micro Focus, its default from 3.0 on, which DIALECT"MF" sets as well from 3.0 on (HRCDRHCDIRB7; not in 2.1 to 2.3 Update 2): in a table of groups
    /// which INITIALIZE goes through, the FILLER items, pointers and object references of the
    /// first element are given to the others (HRLHLHPDF90B, and the page FASTINIT in Visual
    /// COBOL 8.0). NOFASTINIT is the default up to 2.3 Update 2 (GUID-4ADDAE29 of 2.1 to 2.3 Update 2), and
    /// the levels before 16 have no FASTINIT (see `nofastinit_by_default`). False for others.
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
    /// CASE it is refused.
    pub folds_call_names: bool,
    /// FOLD-CALL-NAME"LOWER": the same in lower case, which makes [`ProgramNames::LowerCase`](crate::ProgramNames)
    /// of `AnyCase`.
    pub folds_to_lower: bool,
    /// FDCLEAR of Micro Focus, or FDCLEAR"1", before the first SELECT: after each WRITE the
    /// record area of its file has the value of DEFAULTBYTE, unless the file has SAME RECORD AREA
    /// (HRCDRHCDIR35). Where it is set between SELECT clauses it is refused.
    pub clears_after_write: bool,
    /// ACU of Micro Focus, which DIALECT"ACU" sets: the syntax of ACUCOBOL-GT, where it means
    /// something else than for Micro Focus (GUID-338E190E, GUID-E09B1605).
    pub acu: bool,
    /// The dialect which DIALECT of Micro Focus set last, as named in [`MF_DIALECTS`]; empty without one. With
    /// DIALECT"ACU" a name with a sub-path is looked for in the locations of COBDATA (HRENRHENVV01).
    pub mf_dialect: &'static str,
    /// DISPLAY"CRT" of Micro Focus, which DIALECT"ACU" and DIALECT"RM" set: a DISPLAY without UPON is
    /// as with UPON CRT (GUID-4A9B6F3D). DISPLAY"CONSOLE", its default, sets it back.
    pub displays_on_crt: bool,
    /// HOST-NUMMOVE of Micro Focus: a MOVE from a numeric item of USAGE DISPLAY whose
    /// characters are not valid stops the program, as the page tells only that it is like the
    /// mainframe for "a subset" of such moves (HRCDRHCDIR8U). Valid numbers are moved as without it.
    pub host_num_move: bool,
    /// HOST-NUMCOMPARE of Micro Focus: the same for comparisons of such items (HRCDRHCDIR8T).
    pub host_num_compare: bool,
    /// SPZERO of Micro Focus, at this place of the source: a space in a numeric item of USAGE DISPLAY is the digit 0 where a
    /// statement compiled with it uses the value of the item (HRCDRHCDIR64). "$SET: Any", Phase Both: each statement has
    /// its own, see `Program::spaces_zero` of cobaltite-semantics.
    pub spaces_zero: bool,
    /// BINLIT of Micro Focus, at this place of the source: `Some(true)` if b"" literals are booleans, `Some(false)` if numbers;
    /// `None`, not given, is NUMERIC, but an item of PICTURE 1 sets BOOLEAN from there on (GUID-9B910ADC), see
    /// `Program::boolean_literals` of cobaltite-semantics.
    pub binary_literals_are_boolean: Option<bool>,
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
    /// BYTE-MODE-MOVE of Micro Focus: a MOVE of characters to an item which starts within the source
    /// moves one byte after the other, so that what was moved is moved again (HRCDRHCDIR8G).
    pub byte_mode_move: bool,
    /// HOSTCONTZERO of Micro Focus: with RECORD CONTAINS 0 the length of the records is that of
    /// the catalog of Enterprise Server (HRCDRHCDIRCT), so such files are refused.
    pub length_from_catalog: bool,
    /// RDW of Micro Focus: the 4 bytes before the record area of a file have the length of the
    /// record which READ gave (HRCDRHCDIR95). They are not kept: subscripts which reach them end the
    /// program as all subscripts out of range, and pointers, which could point to a record of another
    /// program, cannot go up or down.
    pub record_words: bool,
    /// NATIVE-FLOATING-POINT of Micro Focus: COMP-1 and COMP-2 are IEEE whatever the environment variable
    /// MAINFRAME_FLOATING_POINT and the run-time tuner mainframe_floating_point say; with NONATIVE-FLOATING-POINT, its
    /// default, they decide (HRCDRHCDIRBD of Visual COBOL 8.0 and 11.0; HCOMCMFLTPS002 and HCOMCMFLTPS007 of Enterprise
    /// Developer 11.0). IEEE is the only format here, so all it changes is that a run can start which those would
    /// have refused: see `configuration::start` of cobaltite-runtime.
    pub native_floats: bool,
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
    /// `oem_source_by_default`), which a byte order mark makes UTF (GUID-8D8BB85B). The source is read as the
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
    /// PROTOTYPE of Micro Focus.
    pub prototype: PrototypeCheck,
    /// PRESERVECASE of Micro Focus, its default from 2.3 Update 1 on: the names of XML GENERATE keep the case of the
    /// data names. With NOPRESERVECASE, the default up to 2.3 unless DIALECT"ENTCOBOL" is set, they are upper case, "as
    /// COBOL normally does" (HRCDRHCDIRC9; see `nopreservecase_by_default`).
    pub preserves_case: bool,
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
struct CicsEcm {
    linkage: Option<bool>,
    function: Option<CicsUnsupported>,
}

/// The compilers whose options are known here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Ibm,
    MicroFocus,
    GnuCobol,
    Standard,
}

/// The levels of Micro Focus (`LANGLEVEL`, HRCDRHCDIR4E of Visual COBOL 11.0) whose books list a directive, for
/// those which not all of them list: bit 0 the levels up to 12, by the books of the directives of Object COBOL 4.1
/// and Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2 (cyadir); bits 1 to 5 the levels 20 to 24, by the contents
/// (`mf-toc.html`) of Visual COBOL and Enterprise Developer 5.0; 6.0 and 7.0; 8.0 and 9.0; 10.0; and 11.0, with the
/// pages of its directives. A level has what one of its products has. Levels 13 to 19 are in MF_LEVELS_16_TO_19.
/// The names are without hyphens.
const MF_LEVELS: &[(&str, u8)] = &[
    ("64KPARA", 0b000001), ("64KSECT", 0b000001), ("ACU", 0b111110), ("ACUCOMMENT", 0b111110), ("ACUOPT", 0b111110),
    ("ACUSYNC", 0b111110), ("ACUUNDERSCORE", 0b111110), ("ALPHALITCONT", 0b111000), ("ANALYZE", 0b000001),
    ("ARITH", 0b111110), ("ASMLIST", 0b000001), ("ASSUME", 0b000001), ("BADSIGNS", 0b000001), ("BINLIT", 0b111110),
    ("BROWSE", 0b000001), ("CALLADIS", 0b000001), ("CALLMAP", 0b000001), ("CALLMCS", 0b000001), ("CANCEL", 0b111110),
    ("CHECKREFMOD", 0b111110), ("CHECKSTACK", 0b000001), ("CHIP", 0b000001), ("CICSCPY", 0b000001),
    ("CICSOPT", 0b000001), ("CICSOPTIMIZE", 0b000001), ("COLLECTION", 0b111110), ("COMMANDLINELINKAGE", 0b111110),
    ("COMP1", 0b111110), ("COMP2", 0b111110), ("COMP5BYTEORDER", 0b000000), ("COMS85", 0b000001), ("CONVERTPTR", 0b000001), ("COPYPATH", 0b111110),
    ("COPYSEARCH", 0b111110), ("DATA", 0b111110), ("DATALIT", 0b000001), ("DECLARE", 0b111110), ("DEFFILE", 0b000001),
    ("DEFFILETYPE", 0b000001), ("DEFINE", 0b111110), ("DISPLAY", 0b111110), ("DISPLAYAT", 0b111100),
    ("DISPLAYPICU", 0b111000), ("DISPSIGN", 0b111110), ("DLL", 0b000001), ("DOTNET", 0b111110),
    ("DPCINDATA", 0b111100), ("DPCINSUBSCRIPT", 0b111110), ("EANIM", 0b000001), ("EARLYRELEASE", 0b000001),
    ("EBCCOLSEQ", 0b111110), ("EDITOR", 0b000001), ("ENSUITE", 0b000001), ("EOF1A", 0b111110), ("ERRFORMAT", 0b111110),
    ("EXECSQLFLAG", 0b111100), ("EXITPROGRAM", 0b111110), ("EXPANDDATA", 0b000001), ("EXTINDEX", 0b000001),
    ("FASTINIT", 0b111110), ("FAULTFIND", 0b000001), ("FCDALIGN", 0b111110), ("FCDCAT", 0b111110),
    ("FIXING", 0b000001), ("FLAGCD", 0b000001), ("FLAGCHIP", 0b000001), ("FLAGEUC", 0b111110), ("GANIM", 0b000001),
    ("GNTANLZ", 0b000001), ("GNTLEVEL", 0b000001), ("GNTLITLINKSTD", 0b111110), ("HOSTCONTZERO", 0b111110),
    ("HOSTRW", 0b111110), ("HOSTSIGNS", 0b000001), ("IDENTIFIERLEN", 0b111110), ("IDYSRCPATH", 0b111110),
    ("IGNOREEXEC", 0b111110), ("ILARRAYPROPERTY", 0b111110), ("ILASSEMBLY", 0b111110), ("ILCLR", 0b111110),
    ("ILCOMPANY", 0b111110), ("ILCONDITIONPARAM", 0b111100), ("ILCOPYRIGHT", 0b111110), ("ILCULTURE", 0b111110),
    ("ILCUTPREFIX", 0b111110), ("ILDELAYSIGN", 0b111110), ("ILDESCRIPTION", 0b111110), ("ILDOC", 0b111110),
    ("ILDYNCALL", 0b111110), ("ILEXPONENTIATION", 0b111110), ("ILEXPOSEALPHA", 0b111000), ("ILEXPOSEGROUP", 0b111000),
    ("ILFILEVERSION", 0b111110), ("ILGEN", 0b111110), ("ILICON", 0b111110), ("ILINCREMENTALBUILD", 0b111110),
    ("ILKEYFILE", 0b111110), ("ILKEYNAME", 0b111110), ("ILMAIN", 0b111110), ("ILMANIFEST", 0b111110),
    ("ILNAMESPACE", 0b111110), ("ILNATIVE", 0b111110), ("ILNATIVERESOURCE", 0b111110), ("ILNORMALIZENAMES", 0b111110),
    ("ILOPTIMIZEDATA", 0b111110), ("ILOUTPUT", 0b111110), ("ILPARAMS", 0b111110), ("ILPINVOKE", 0b111110),
    ("ILPRODUCT", 0b111110), ("ILPRODUCTVERSION", 0b111110), ("ILREF", 0b111110), ("ILRESOURCE", 0b111110),
    ("ILSHOWPERFORMOVERLAP", 0b111110), ("ILSMARTLINKAGE", 0b111110), ("ILSMARTNEST", 0b111110),
    ("ILSMARTRESTRICT", 0b111110), ("ILSMARTSERIAL", 0b111110), ("ILSMARTTRIM", 0b111110), ("ILSOURCE", 0b111110),
    ("ILSTACKSIZE", 0b111110), ("ILSTATIC", 0b111110), ("ILSTRINGLOAD", 0b111000), ("ILTARGET", 0b111110),
    ("ILTITLE", 0b111110), ("ILTRADEMARK", 0b111110), ("ILUSING", 0b111110), ("ILVERIFY", 0b111110),
    ("ILVERSION", 0b111110), ("INCFORMAT", 0b111000), ("INCLUDEFILLER", 0b000001), ("INITBYTYPE", 0b111110),
    ("INITIAL", 0b111110), ("INITPTR", 0b111110), ("ISO2000", 0b000001), ("JAVACALLABLE", 0b111000),
    ("JAVAGENPROGS", 0b111000), ("JAVAGENSTRG", 0b111000), ("JAVAOUTPUTPATH", 0b111000), ("JAVAPACKAGENAME", 0b111000),
    ("JVMDECIMAL", 0b111110), ("JVMGEN", 0b111110), ("JVMSOURCEBASE", 0b111110), ("JVMTARGET", 0b111110),
    ("KEEPINT", 0b000001), ("LANGLEVEL", 0b111110), ("LINKALIAS", 0b111110), ("LINKCOUNT", 0b000001),
    ("LINKLIB", 0b000001), ("LOCALSOURCEFORMAT", 0b111110), ("LOGICOPT", 0b000001),
    ("MAINFRAMEFLOATINGPOINT", 0b111110), ("MANAGEDFNCPARAMBY", 0b111000), ("MASM", 0b000001),
    ("METHODDEFAULT", 0b111110), ("MFOO", 0b000001), ("MFSCCS", 0b000001), ("MFSYNC", 0b111110), ("MODEL", 0b000001),
    ("NATIONAL", 0b111110), ("NESTCALL", 0b000001), ("NESTLOCALSTORAGE", 0b000001), ("NULLESCAPE", 0b111110),
    ("NUMPROC", 0b111110), ("OBJLITE", 0b000001), ("OLDFILEIO", 0b000001), ("OLDSTRSUB", 0b000001),
    ("OPTSIZE", 0b000001), ("OPTSPEED", 0b000001), ("P", 0b111110), ("PANVALETINCLUDESINCOMMENTS", 0b111100),
    ("PARAS", 0b000001), ("PCOMP", 0b111110), ("PPLITLINK", 0b111110), ("PRESERVECASE", 0b111110),
    ("PROGIDINTNAME", 0b111110), ("PROTMODE", 0b000001), ("PUBLICENTRY", 0b000001), ("RDEFPTR", 0b000001),
    ("REALOVL", 0b000001), ("REGPARM", 0b000001), ("RESTRICTGOTO", 0b111110), ("RMFILEERRORS", 0b111100),
    ("RNIM", 0b000001), ("RTNCODETYPE", 0b111110), ("RUNTIMEENCODING", 0b111110), ("SCHEDULER", 0b111110),
    ("SEGCROSS", 0b000001), ("SEGSIZE", 0b000001), ("SETTINGS", 0b111110), ("SHAREOUTDD", 0b111110),
    ("SHOWPERFORMOVERLAP", 0b111000), ("SHOWSHUFFLE", 0b000001), ("SIGNCOMPARE", 0b000001), ("SIGNDISCARD", 0b111110),
    ("SMALLDD", 0b000001), ("SORTTYPE", 0b111110), ("SOURCEENCODING", 0b111110), ("SOURCEEXT", 0b000001),
    ("SOURCETABSTOP", 0b111110), ("STRUCT", 0b000001), ("SYSIN", 0b000001), ("TABLESEGCROSS", 0b000001),
    ("TARGET", 0b000001), ("TESTCOVER", 0b111110), ("TRICKLECHECK", 0b000001), ("TRUNCALLNAME", 0b000001),
    ("TRUNCCALLNAME", 0b111110), ("TRUNCINC", 0b111110), ("WARNINGS", 0b111110), ("WRITETHRU", 0b111110),
    ("XMLGEN", 0b111110), ("XMLPARSE", 0b111110), ("XNIM", 0b000001),
];

/// Levels 16 to 19 of the directives of MF_LEVELS: bit 0 level 16 (Enterprise Developer 2.1
/// and 2.2), bit 1 level 17 (2.2 Update 1), bit 2 level 18 (2.2 Update 2 and 2.3), bit 3 level 19 (Visual COBOL
/// and Enterprise Developer 3.0 and 4.0). A level has a directive if the alphabetical list of the directives
/// (HRCDRHCDIR0W) of one of its products on amc.rocketsoftware.co.jp has it, or if the page of the directive (its
/// ID in Visual COBOL 11.0) is there for one of them (2026-12-17): the lists leave some out, as all the IL
/// directives up to 2.2 Update 1 and DISPSIGN in 4.0. Levels 13 to 15, of which nothing is here, are taken to have
/// what levels 12 and 16 both have.
const MF_LEVELS_16_TO_19: &[(&str, u8)] = &[
    ("64KPARA", 0b0000), ("64KSECT", 0b0000), ("ACU", 0b1111), ("ACUCOMMENT", 0b1111), ("ACUOPT", 0b1111),
    ("ACUSYNC", 0b1111), ("ACUUNDERSCORE", 0b1111), ("ALPHALITCONT", 0b0000), ("ANALYZE", 0b0000), ("ARITH", 0b1000),
    ("ASMLIST", 0b0000), ("ASSUME", 0b0000), ("BADSIGNS", 0b0000), ("BINLIT", 0b1111), ("BROWSE", 0b0000),
    ("CALLADIS", 0b0000), ("CALLMAP", 0b0000), ("CALLMCS", 0b1111), ("CANCEL", 0b1111), ("CHECKREFMOD", 0b1111),
    ("CHECKSTACK", 0b0000), ("CHIP", 0b0000), ("CICSCPY", 0b0000), ("CICSOPT", 0b0000), ("CICSOPTIMIZE", 0b0000),
    ("COLLECTION", 0b1000), ("COMMANDLINELINKAGE", 0b1000), ("COMP1", 0b1111), ("COMP2", 0b1111), ("COMP5BYTEORDER", 0b0111), ("COMS85", 0b1111),
    ("CONVERTPTR", 0b0000), ("COPYPATH", 0b1111), ("COPYSEARCH", 0b1111), ("DATA", 0b1111), ("DATALIT", 0b0000),
    ("DECLARE", 0b0000), ("DEFFILE", 0b0000), ("DEFFILETYPE", 0b0000), ("DEFINE", 0b0000), ("DISPLAY", 0b1111),
    ("DISPLAYAT", 0b0000), ("DISPLAYPICU", 0b0000), ("DISPSIGN", 0b1000), ("DLL", 0b1111), ("DOTNET", 0b1111),
    ("DPCINDATA", 0b0000), ("DPCINSUBSCRIPT", 0b1111), ("EANIM", 0b0000), ("EARLYRELEASE", 0b0000),
    ("EBCCOLSEQ", 0b1000), ("EDITOR", 0b0111), ("ENSUITE", 0b0111), ("EOF1A", 0b1100), ("ERRFORMAT", 0b1111),
    ("EXECSQLFLAG", 0b0000), ("EXITPROGRAM", 0b1111), ("EXPANDDATA", 0b0000), ("EXTINDEX", 0b0000),
    ("FASTINIT", 0b1111), ("FAULTFIND", 0b0001), ("FCDALIGN", 0b1111), ("FCDCAT", 0b1111), ("FIXING", 0b0000),
    ("FLAGCD", 0b0001), ("FLAGCHIP", 0b0000), ("FLAGEUC", 0b1111), ("GANIM", 0b0000), ("GNTANLZ", 0b0001),
    ("GNTLEVEL", 0b0000), ("GNTLITLINKSTD", 0b1000), ("HOSTCONTZERO", 0b1111), ("HOSTRW", 0b1111),
    ("HOSTSIGNS", 0b0111), ("IDENTIFIERLEN", 0b1111), ("IDYSRCPATH", 0b1111), ("IGNOREEXEC", 0b1111),
    ("ILARRAYPROPERTY", 0b1111), ("ILASSEMBLY", 0b1111), ("ILCLR", 0b1111), ("ILCOMPANY", 0b1111),
    ("ILCONDITIONPARAM", 0b0000), ("ILCOPYRIGHT", 0b1111), ("ILCULTURE", 0b1111), ("ILCUTPREFIX", 0b1111),
    ("ILDELAYSIGN", 0b1111), ("ILDESCRIPTION", 0b1111), ("ILDOC", 0b1111), ("ILDYNCALL", 0b1111),
    ("ILEXPONENTIATION", 0b1111), ("ILEXPOSEALPHA", 0b0000), ("ILEXPOSEGROUP", 0b0000), ("ILFILEVERSION", 0b1111),
    ("ILGEN", 0b1111), ("ILICON", 0b1111), ("ILINCREMENTALBUILD", 0b1100), ("ILKEYFILE", 0b1111), ("ILKEYNAME", 0b1111),
    ("ILMAIN", 0b1111), ("ILMANIFEST", 0b1111), ("ILNAMESPACE", 0b1111), ("ILNATIVE", 0b1111),
    ("ILNATIVERESOURCE", 0b1111), ("ILNORMALIZENAMES", 0b0000), ("ILOPTIMIZEDATA", 0b1100), ("ILOUTPUT", 0b1111),
    ("ILPARAMS", 0b1110), ("ILPINVOKE", 0b1111), ("ILPRODUCT", 0b1111), ("ILPRODUCTVERSION", 0b1111), ("ILREF", 0b1111),
    ("ILRESOURCE", 0b1111), ("ILSHOWPERFORMOVERLAP", 0b1111), ("ILSMARTLINKAGE", 0b1110), ("ILSMARTNEST", 0b1111),
    ("ILSMARTRESTRICT", 0b1111), ("ILSMARTSERIAL", 0b1100), ("ILSMARTTRIM", 0b1000), ("ILSOURCE", 0b1111),
    ("ILSTACKSIZE", 0b1111), ("ILSTATIC", 0b1111), ("ILSTRINGLOAD", 0b0000), ("ILTARGET", 0b1111), ("ILTITLE", 0b1111),
    ("ILTRADEMARK", 0b1111), ("ILUSING", 0b1111), ("ILVERIFY", 0b1111), ("ILVERSION", 0b1111), ("INCFORMAT", 0b0000),
    ("INCLUDEFILLER", 0b0000), ("INITBYTYPE", 0b1111), ("INITIAL", 0b0000), ("INITPTR", 0b1111), ("ISO2000", 0b0000),
    ("JAVACALLABLE", 0b0000), ("JAVAGENPROGS", 0b0000), ("JAVAGENSTRG", 0b0000), ("JAVAOUTPUTPATH", 0b0000),
    ("JAVAPACKAGENAME", 0b0000), ("JVMDECIMAL", 0b1100), ("JVMGEN", 0b1111), ("JVMSOURCEBASE", 0b1000),
    ("JVMTARGET", 0b0000), ("KEEPINT", 0b0111), ("LANGLEVEL", 0b1111), ("LINKALIAS", 0b1111), ("LINKCOUNT", 0b0000),
    ("LINKLIB", 0b0000), ("LOCALSOURCEFORMAT", 0b1111), ("LOGICOPT", 0b0000), ("MAINFRAMEFLOATINGPOINT", 0b1000),
    ("MANAGEDFNCPARAMBY", 0b0000), ("MASM", 0b0000), ("METHODDEFAULT", 0b1111), ("MFOO", 0b0000), ("MFSCCS", 0b0000),
    ("MFSYNC", 0b1111), ("MODEL", 0b0000), ("NATIONAL", 0b1000), ("NESTCALL", 0b0000), ("NESTLOCALSTORAGE", 0b0000),
    ("NULLESCAPE", 0b1100), ("NUMPROC", 0b1000), ("OBJLITE", 0b0000), ("OLDFILEIO", 0b0000), ("OLDSTRSUB", 0b0000),
    ("OPTSIZE", 0b0000), ("OPTSPEED", 0b0000), ("P", 0b1111), ("PANVALETINCLUDESINCOMMENTS", 0b0000), ("PARAS", 0b0000),
    ("PCOMP", 0b1111), ("PPLITLINK", 0b1111), ("PRESERVECASE", 0b1111), ("PROGIDINTNAME", 0b1111), ("PROTMODE", 0b0000),
    ("PUBLICENTRY", 0b0000), ("RDEFPTR", 0b0000), ("REALOVL", 0b0000), ("REGPARM", 0b0000), ("RESTRICTGOTO", 0b1111),
    ("RMFILEERRORS", 0b0000), ("RNIM", 0b0000), ("RTNCODETYPE", 0b1000), ("RUNTIMEENCODING", 0b1111),
    ("SCHEDULER", 0b1111), ("SEGCROSS", 0b0000), ("SEGSIZE", 0b0000), ("SETTINGS", 0b1111), ("SHAREOUTDD", 0b1111),
    ("SHOWPERFORMOVERLAP", 0b0000), ("SHOWSHUFFLE", 0b0000), ("SIGNCOMPARE", 0b0000), ("SIGNDISCARD", 0b1111),
    ("SMALLDD", 0b0000), ("SORTTYPE", 0b1111), ("SOURCEENCODING", 0b1111), ("SOURCEEXT", 0b0000),
    ("SOURCETABSTOP", 0b1111), ("STRUCT", 0b0000), ("SYSIN", 0b0000), ("TABLESEGCROSS", 0b0000), ("TARGET", 0b0000),
    ("TESTCOVER", 0b1111), ("TRICKLECHECK", 0b0000), ("TRUNCALLNAME", 0b0111), ("TRUNCCALLNAME", 0b1111),
    ("TRUNCINC", 0b1111), ("WARNINGS", 0b1111), ("WRITETHRU", 0b1111), ("XMLGEN", 0b1100), ("XMLPARSE", 0b1111),
    ("XNIM", 0b0000),
];

/// The directives of Micro Focus which came with a product of levels 13 to 19 after the one whose list of
/// directives is here (see MF_LEVELS_16_TO_19), by the lists of changes: the name without hyphens, the first level,
/// the first level, the first product (refused at the products of that level before it), and why it is refused
/// before. The list of the directives of 2.3 Update 2 (HRCDRHCDIR0W of VC23U2) has NATIONAL, COMMAND-LINE-LINKAGE and
/// EBC-COL-SEQ; those of 2.2 Update 2, 2.3 and 2.3 Update 1 (ED22U2, ED23, ED23U1) do not.
const MF_CAME_WITH: &[(&str, u32, &str, &str)] = &[
    ("NATIONAL", 18, "VC-2.3-U2", CAME_WITH_2_3_UPDATE_2),
    ("COMMANDLINELINKAGE", 18, "VC-2.3-U2", CAME_WITH_2_3_UPDATE_2),
    ("EBCCOLSEQ", 18, "VC-2.3-U2", CAME_WITH_2_3_UPDATE_2),
    ("CHECKREFMOD", 16, "VC-2.2", CHECKREFMOD_CAME_WITH_2_2),
];

/// [MF] CHECKREFMOD is in the list of the directives (HRCDRHCDIR0W) of Enterprise Developer 2.2, not in that of 2.1.
const CHECKREFMOD_CAME_WITH_2_2: &str = "which came with Visual COBOL and Enterprise Developer 2.2: the list of the directives of Enterprise Developer 2.1 (HRCDRHCDIR0W) does not have it, nor do the books of the levels before 16";

const CAME_WITH_2_3_UPDATE_2: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 2, of level 18 (Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0, p. 72; the lists of the directives, HRCDRHCDIR0W, of 2.3 and 2.3 Update 1 do not have it)";

/// [MF] Why COMP5-BYTE-ORDER"PORTABLE" is refused where the directive is there (levels 16 to 18, up to 2.2 Update 2).
const COMP5_PORTABLE: &str = "which makes COMP-5 items big-endian, as on the mainframe, whatever the machine (HRCDRHCDIRCD of Enterprise Developer 2.1 to 2.2 Update 2): COMP-5 items are in the order of the bytes of the machine here (COMP5-BYTE-ORDER\"NATIVE\", the default), and the other order is not made";

/// The directives of Micro Focus which went with a product of levels 16 to 18 after the first one of their level which
/// has them, by the pages of each Japanese edition (tools/mf-manuals/ja-editions-directives.tsv): the name without hyphens,
/// the level, the first product without it (refused there and at the later products of that level, and at level 18
/// alone, which stands for 2.3 Update 2), and why. The later levels do not have it either (MF_LEVELS_16_TO_19, MF_LEVELS).
const MF_GONE_WITH: &[(&str, u32, &str, &str)] = &[("COMP5BYTEORDER", 18, "VC-2.3", COMP5_BYTE_ORDER_GONE_WITH_2_3)];

/// [MF] HRCDRHCDIRCD, the page of COMP5-BYTE-ORDER, is in the books of the directives of Enterprise Developer 2.1 to 2.2
/// Update 2 and in none from 2.3 on (tools/mf-manuals/ja-editions-directives.tsv: absent in 2.3, 2.3 Update 1, 2.3 Update 2
/// and 3.0 to 11.0; the list of the directives, HRCDRHCDIR0W, of 2.3 does not have it).
const COMP5_BYTE_ORDER_GONE_WITH_2_3: &str = "which went with Visual COBOL and Enterprise Developer 2.3: its page (HRCDRHCDIRCD) is in the books of the directives of Enterprise Developer 2.1 to 2.2 Update 2 only, not in those of 2.3, 2.3 Update 1 and 2.3 Update 2, nor in their lists of the directives (HRCDRHCDIR0W)";

/// [MF] The products whose page of DBCS gives NODBCS as the default with no platform (see [`Settings::dbcs_level`]), and the
/// levels which stand for the latest of them, 16 to 19 (2.2, 2.2 Update 1, 2.3 Update 2, 4.0).
const NODBCS_ON_EVERY_PLATFORM: [&str; 13] = ["VC-2.1", "VC-2.2", "VC-2.2-U1", "VC-2.2-U2", "VC-2.3", "VC-2.3-U1", "VC-2.3-U2", "VC-3.0", "VC-4.0", "LEVEL-16", "LEVEL-17", "LEVEL-18", "LEVEL-19"];

/// [MF] DBSPACE"MIXED", which the page of DBSPACE of Enterprise Developer 2.3 does not have (HRCDRHCDIR2J of ED23: only
/// DBSPACE and NODBSPACE), and that of 2.3 Update 1 has (HRCDRHCDIR2J of ED23U1), as all later ones.
const MIXED_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of DBSPACE of 2.3 (HRCDRHCDIR2J of Enterprise Developer 2.3) has only DBSPACE and NODBSPACE, and those of the levels before 18 have no MIXED either";

/// [MF] Whether the rules are for a product of Micro Focus which came before `first` and has its level (see
/// [`crate::micro_focus_product_before`]).
pub(crate) fn product_before(rules: &Rules, first: &str) -> bool {
    rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")).is_some_and(|version| crate::micro_focus_product_before(version, first))
}

/// [MF] Whether COPYPATH has no effect for native code: before 2.3 Update 2 its page says that it is for .NET in Visual
/// Studio and "無効" otherwise (HRCDRHCDIRCQ of 2.1 to 2.3 Update 1). `MF` alone is the latest.
fn copy_path_without_effect(rules: &Rules) -> bool {
    rules.mf_level().is_some_and(|level| level < 18) || product_before(rules, "VC-2.3-U2")
}

/// [MF] Whether DBSPACE and NODBSPACE may be in any $SET: "$SET: Any" in cyadir of Object COBOL 4.1 (level 10) and
/// Server Express 2.2 SP1 (level 11), "$SET 任意の行" in that of Server Express 4.0 SP2 (level 12), "$SET: 任意" on the
/// page of DBSPACE of 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3, "初期" from 2.3 Update 1 (HRCDRHCDIR2J of each).
/// The levels 13 to 15, of which no book is here, have what 12 and 16 both have; the levels before 10 have what the
/// books up to 12 have (see MF_LEVELS). The levels 16 and 17 are 2.2 and 2.2 Update 1; level 18 alone stands for 2.3
/// Update 2.
fn dbspace_is_anywhere(rules: &Rules) -> bool {
    level_of_micro_focus(rules).is_some_and(|l| l <= 17) || product_before(rules, "VC-2.3-U1")
}

/// [MF] Whether NOPRESERVECASE is the default: "NOPRESERVECASE (or PRESERVECASE if the DIALECT"ENTCOBOL" compiler
/// directive is set)" on the page of PRESERVECASE of Enterprise Developer 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3
/// (HRCDRHCDIRC9 of each), PRESERVECASE from 2.3 Update 1 on (HRCDRHCDIRC9 of ED23U1, ED23U2, 3.0 to 11.0). The levels
/// 16 and 17 are 2.2 and 2.2 Update 1; level 18 alone stands for 2.3 Update 2. The levels before 16 have no such
/// directive (MF_LEVELS) and stay as they were. DIALECT"ENTCOBOL", with which the default would be PRESERVECASE, is
/// refused here in any case, as it sets COBFSTATCONV.
fn nopreservecase_by_default(rules: &Rules) -> bool {
    matches!(level_of_micro_focus(rules), Some(16 | 17)) || product_before(rules, "VC-2.3-U1")
}

/// [MF] Whether NOFASTINIT is the default: "省略値： NOFASTINIT" on the page of FASTINIT (GUID-4ADDAE29) of Enterprise
/// Developer 2.1, 2.2, 2.2 Update 1, 2.2 Update 2, 2.3, 2.3 Update 1 and 2.3 Update 2, "FASTINIT" from 3.0 (GUID-4ADDAE29
/// of ED30, ED40, ED50 and ED110). Up to level 12 the books of the directives (cyadir of Object COBOL 4.1 and Server
/// Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2) have no FASTINIT, and INITIALIZE leaves elementary FILLER items as they are
/// (the Language Reference of Object COBOL 4.1, lrpdf9.htm): as NOFASTINIT. Levels 13 to 15, whose directive lists are
/// not here, take what levels 12 and 16 both have (as in missing_at_level): NOFASTINIT.
fn nofastinit_by_default(rules: &Rules) -> bool {
    level_of_micro_focus(rules).is_some_and(|l| l <= 18)
}

/// [MF] See [`Settings::repeats_reads`]: HRCDRHCDIR5P has other words from 2.3 Update 1 on. Level 18 alone stands for 2.3 Update 2.
fn retries_unless_rm(rules: &Rules) -> bool {
    !(level_of_micro_focus(rules).is_some_and(|l| l <= 17) || product_before(rules, "VC-2.3-U1"))
}

/// [MF] See [`Settings::sees_record_locks`]: Server Express 5.0, and the levels after it, 13 on.
fn sees_record_locks(rules: &Rules) -> bool {
    level_of_micro_focus(rules).is_none_or(|l| l >= 13) || rules.syntax.as_deref().is_some_and(|s| s.eq_ignore_ascii_case("MF:SX-5.0"))
}

/// [MF] Whether SOURCE-ENCODING"OEM" is the default: the page of SOURCE-ENCODING (GUID-8D8BB85B) of Enterprise
/// Developer 2.1, 2.2, 2.2 Update 1, 2.2 Update 2, 2.3 and 2.3 Update 1 gives "OEM", that of 2.3 Update 2 and the later
/// ones "ANSI". Level 18 alone stands for 2.3 Update 2. The levels before 16 have no such directive (MF_LEVELS).
fn oem_source_by_default(rules: &Rules) -> bool {
    matches!(level_of_micro_focus(rules), Some(16 | 17)) || product_before(rules, "VC-2.3-U2")
}

/// [MF] Whether ARITHMETIC may not be in $SET: "$SET: No" in cyadir of Object COBOL 4.1 (level 10), as in the System Reference
/// of 1994, and of Server Express 1.0 to 2.2 SP1 (level 11), "$SET 不可" in that of 4.0 SP2 to 5.1 (level 12), "$SET: No" in rhcdir1a of
/// REUZE Developer 6.0d (level 14) and HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 (level 15), "$SET: 不可" on its page of Enterprise Developer 2.2 and 2.2 Update 1 (HRCDRHCDIR1A of ED22 and ED22U1); "初期" in 2.1, 2.2 Update 2, 2.3 and
/// its updates, 3.0 and 4.0, "最初の行" from 5.0. The levels 16 and 17 alone stand for 2.2 and 2.2 Update 1; 2.1, of level 16,
/// came before 2.2. Level 13, of which no page is here, takes what levels 12 and 14 both have.
fn arithmetic_not_in_set(rules: &Rules) -> bool {
    level_of_micro_focus(rules).is_some_and(|l| l <= 17) && !(level_of_micro_focus(rules) == Some(16) && product_before(rules, "VC-2.2"))
}

/// [MF] The pages where ARITHMETIC may not be in $SET, see [`arithmetic_not_in_set`]. They do not tell what the compiler does
/// with one: a value which changes how expressions are evaluated is refused, one which changes nothing is taken with a warning.
const ARITHMETIC_NOT_IN_SET: &str = "its page does not let it be in $SET (HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 and of Enterprise Developer 2.2 and 2.2 Update 1, rhcdir1a of REUZE Developer 6.0d, cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1)";

/// [MF] Whether INTLEVEL tells how many digits there are: "2", the default, at most 18, and "4" up to 38, "PIC beyond
/// 9(18)" (HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2 Update 1; HRLHLHCLANU943, lrclan and lhclan of Net Express and
/// Server Express). "5", which P64 sets, and "6" have them too: the new syntax needs "INTLEVEL"4" or above", and with any
/// value but "2" there are items of more than 18 digits (INTLEVEL and ARITHMETIC in cyadir of Server Express 4.0 SP2 to 5.1).
/// From 2.2 Update 2 on only "7" can be set, and any other value is ignored (HRCDRHCDIR3T of 2.2 Update 2 to 2.3 Update 2). Object COBOL 4.1, level 10, has no such sentence.
fn intlevel_counts(rules: &Rules) -> bool {
    matches!(level_of_micro_focus(rules), Some(11..=17))
}

/// [MF] Whether this INTLEVEL gives items of more than 18 digits where [`intlevel_counts`].
fn is_long_intlevel(value: Option<&str>) -> bool {
    value.and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n >= 4)
}

/// [MF] The pages where INTLEVEL may not be in $SET, at each level where [`intlevel_counts`]: "$SET: No" (cyadir of Server
/// Express 1.0 to 2.2 SP1) and "$SET: 不可" (cyadir of 4.0 SP2 to 5.1; HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2 Update
/// 1). They do not tell what the compiler does with one: a value which gives more digits is refused, any other is taken with
/// a warning.
const INTLEVEL_NOT_IN_SET: &str = "its page does not let it be in $SET (HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2 Update 1, cyadir of Server Express 1.0 to 5.1)";

/// [MF] The sizes of COMP and COMP-5 (HRLHLHCLANU935). `by_words`: in the word-storage mode of IBMCOMP, else in the
/// byte-storage mode. `is_long`: with up to 38 digits, else with up to 18.
fn binary_sizes(by_words: bool, is_long: bool) -> [(&'static str, &'static str); 4] {
    let (signed, unsigned) = match (by_words, is_long) {
        (true, true) => ("{ 4 = 2, 9 = 4, 18 = 8, 38 = 16 }", "{ 4 = 2, 9 = 4, 19 = 8, 38 = 16 }"),
        (true, false) => ("{ 4 = 2, 9 = 4, 18 = 8 }", "{ 4 = 2, 9 = 4, 18 = 8 }"),
        (false, true) => (
            "{ 2 = 1, 4 = 2, 6 = 3, 9 = 4, 11 = 5, 14 = 6, 16 = 7, 18 = 8, 21 = 9, 23 = 10, 26 = 11, 28 = 12, 31 = 13, 33 = 14, 35 = 15, 38 = 16 }",
            "{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 19 = 8, 21 = 9, 24 = 10, 26 = 11, 28 = 12, 31 = 13, 33 = 14, 36 = 15, 38 = 16 }",
        ),
        (false, false) => (
            "{ 2 = 1, 4 = 2, 6 = 3, 9 = 4, 11 = 5, 14 = 6, 16 = 7, 18 = 8 }",
            "{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 18 = 8 }",
        ),
    };
    [("storage.binary.signed", signed), ("storage.binary.unsigned", unsigned), ("storage.comp-5.signed", signed), ("storage.comp-5.unsigned", unsigned)]
}

/// [MF] Whether COMP-X, and so COMP and COMP-5, have more than 18 digits by these rules: IBMCOMP and NOIBMCOMP leave it so.
fn has_long_binaries(rules: &Rules) -> bool {
    rules.storage.comp_x_digits.as_ref().is_some_and(|s| s.get(19).is_some())
}

/// [MF] What INTLEVEL"4" or above (`is_long`) and "2" set where [`intlevel_counts`]: the sizes of COMP, COMP-5 and COMP-X, X(n)
/// too (HRLHLHCLANU943, HRLHLHCLANU935). IBMCOMP, which COMP-X does not follow, stays in effect.
fn intlevel(given: &Rules, is_long: bool) -> Vec<(&'static str, &'static str)> {
    let by_words = given.storage.given_binary_bytes == Some(crate::GivenBytes::NextWord);
    let (digits, characters) = match is_long {
        true => (
            "{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 19 = 8, 21 = 9, 24 = 10, 26 = 11, 28 = 12, 31 = 13, 33 = 14, 36 = 15, 38 = 16 }",
            "{ 1 = 1, 2 = 2, 3 = 3, 4 = 4, 5 = 5, 6 = 6, 7 = 7, 8 = 8, 9 = 9, 10 = 10, 11 = 11, 12 = 12, 13 = 13, 14 = 14, 15 = 15, 16 = 16 }",
        ),
        false => ("{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 18 = 8 }", "{ 1 = 1, 2 = 2, 3 = 3, 4 = 4, 5 = 5, 6 = 6, 7 = 7, 8 = 8 }"),
    };
    let others = [("storage.comp-x.digits", digits), ("storage.comp-x.characters", characters), ("storage.comp-5.characters", characters)];
    [&binary_sizes(by_words, is_long)[..], &others].concat()
}

/// [MF] Why CHECKREFMOD is refused, by the page of each product (GUID-874F9C72): that of 2.3 (and the levels 16 and
/// 17, 2.2 and 2.2 Update 1, whose list names it, HRCDRHCDIR0W) has no restriction but does not tell what a failed
/// check does; those of 2.3 Update 1 to 5.0 support it only for managed COBOL (GUID-874F9C72 of 2.3 Update 1 and 2,
/// HRCDRHCDIR0D and 0W of 3.0, 4.0 and 5.0), and those from 6.0 on only for JVM COBOL (HRCDRHCDIR0D of 6.0 to 10.0,
/// GUID-874F9C72 of 11.0), neither of which is made here. Before 2.2 it is not there (MF_CAME_WITH).
/// Where the page of 2.3 leaves it open, it is the point UDI008 of the registry, which has no value to take: refused at
/// every level of the policy.
fn checkrefmod_refused(rules: &Rules) -> Effect {
    use crate::unspecified::{registry, Decision};
    let is_untold = level_of_micro_focus(rules).is_some_and(|l| l < 18 || (l == 18 && product_before(rules, "VC-2.3-U1")));
    if is_untold {
        return match registry().decide("UDI008", &rules.unspecified) {
            Decision::Refuse(r) => Effect::Unsettled(r.with(CHECKREFMOD_UNTOLD)),
            // UDI008 has no values (unspecified/directives.toml), so no level of the policy takes one.
            Decision::Accept { .. } => unreachable!("UDI008 has no value to accept"),
        };
    }
    match level_of_micro_focus(rules) {
        Some(18..=20) => Refused("which its page tells is supported only for managed COBOL (GUID-874F9C72 of Enterprise Developer 2.3 Update 1 and 2.3 Update 2; HRCDRHCDIR0D of 3.0, 4.0 and 5.0), which is not made here"),
        _ => Refused("which its page tells is supported only for JVM COBOL (HRCDRHCDIR0D of 6.0 to 10.0, GUID-874F9C72 of 11.0)"),
    }
}

/// PROTOTYPE of Micro Focus (HRCDRHCDIR7K).
fn prototype_check(value: &str, rules: &Rules) -> Effect {
    let words: Vec<String> = value.split_whitespace().map(str::to_ascii_uppercase).collect();
    let (mut level, mut is_required, mut severity) = (None, None, None);
    for word in &words {
        let is_first = match word.as_str() {
            "RELAXED" => level.replace(PrototypeLevel::Relaxed).is_none(),
            "NORMAL" => level.replace(PrototypeLevel::Normal).is_none(),
            "STRICT" => level.replace(PrototypeLevel::Strict).is_none(),
            "OPTIONAL" => is_required.replace(false).is_none(),
            "REQUIRED" => is_required.replace(true).is_none(),
            "INFO" => severity.replace(PrototypeSeverity::Info).is_none(),
            "WARNING" => severity.replace(PrototypeSeverity::Warning).is_none(),
            "ERROR" => severity.replace(PrototypeSeverity::Error).is_none(),
            "SEVERE" => severity.replace(PrototypeSeverity::Severe).is_none(),
            _ => false,
        };
        if !is_first {
            return Refused("which takes one of RELAXED, NORMAL and STRICT, one of OPTIONAL and REQUIRED, and one of INFO, WARNING, ERROR and SEVERE (HRCDRHCDIR7K)");
        }
    }
    if words.is_empty() {
        return Refused("without a value, which its page does not have (HRCDRHCDIR7K)");
    }
    if (is_required.is_some() || severity.is_some()) && level_of_micro_focus(rules).is_some_and(|l| l < 21) {
        return Refused("as REQUIRED, OPTIONAL and the severity came with Visual COBOL and Enterprise Developer 6.0 (level 21): the pages of 2.1 to 5.0 have the level alone (HRCDRHCDIR7K)");
    }
    Effect::Prototype(PrototypeCheck { level: level.unwrap_or_default(), is_required: is_required.unwrap_or_default(), severity: severity.unwrap_or_default() })
}

const CHECKREFMOD_UNTOLD: &str = "as the page of CHECKREFMOD of 2.3 (GUID-874F9C72 of Enterprise Developer 2.3) turns on the check of the bounds of reference modification but does not tell what a failed check does";

/// [MF] Why a value or a form of a directive of Micro Focus which its product does not have is refused, where the
/// directive itself is there (see [`missing_at_level`]): those which came with 2.3 Update 1, 2.3 Update 2 or 4.0, by the
/// pages of each Japanese Enterprise Developer edition (tools/mf-manuals/ja-23-directive-changes.tsv, T0395), and the
/// parameter ROCKET, which came with 11.0 (Cumulative Changes 12.0, p. 28). Each is
/// refused at the products of its level before the first one which has it and at all lower levels, whose books do not
/// have it either (the pages of 2.1 to 2.3, cyadir of Object COBOL 4.1 and Server Express 4.0 SP2). A level alone stands
/// for its latest product, so `MF:LEVEL-18` has what 2.3 Update 2 has and `MF:LEVEL-19` what 4.0 has. Only what is given is checked,
/// not what a DIALECT sets (DIALECT"ACU" sets SIGN"ACU").
fn value_missing_at_level(s: &Setting, rules: &Rules) -> Option<&'static str> {
    let before = |level: u32, first: &str| level_of_micro_focus(rules).is_some_and(|l| l < level) || product_before(rules, first);
    let up_to_11 = level_of_micro_focus(rules).is_some_and(|l| l <= 11);
    let name = s.name.replace('-', "");
    let argument = match s.whole.as_slice() {
        [] => None,
        [one] => Some(one.as_str()),
        _ => return None,
    };
    match (name.as_str(), argument) {
        ("NOSOURCETABSTOP", None) if before(18, "VC-2.3-U1") => Some(NO_SOURCETABSTOP_CAME_WITH_2_3_UPDATE_1),
        // The parameter ROCKET, a new name of MF, came with 11.0, the only product of level 24 before 12.0.
        ("SIGN" | "DIALECT" | "ARITHMETIC" | "PERFORMTYPE" | "FLAG", Some("ROCKET")) if before(24, "VC-11.0") => Some(ROCKET_CAME_WITH_11_0),
        ("SIGN", Some(value)) if !matches!(value, "ASCII" | "EBCDIC") && before(18, "VC-2.3-U1") => Some(SIGN_CAME_WITH_2_3_UPDATE_1),
        ("COMP", Some(_)) if before(18, "VC-2.3-U2") => Some(COMP_VALUE_CAME_WITH_2_3_UPDATE_2),
        ("RECMODE", Some("RMCOBOL")) if before(18, "VC-2.3-U1") => Some(RMCOBOL_CAME_WITH_2_3_UPDATE_1),
        ("CHECKDIV", Some("ACOS" | "ISO2002")) if before(19, "VC-4.0") => Some(CHECKDIV_CAME_WITH_4_0),
        ("SSRANGE", Some("3")) if before(19, "VC-3.0") => Some(SSRANGE_3_FROM_3_0),
        ("DIALECT", Some("ACU")) if before(18, "VC-2.3-U1") => Some(DIALECT_ACU_CAME_WITH_2_3_UPDATE_1),
        ("NOPRINTEXT", None) if before(18, "VC-2.3-U1") => Some(NOPRINT_EXT_CAME_WITH_2_3_UPDATE_1),
        // `()` is no value here (`Setting::whole`), so only `""`.
        ("ASSIGNPRINTER", Some("")) if before(18, "VC-2.3-U1") => Some(ASSIGN_PRINTER_QUOTES_CAME_WITH_2_3_UPDATE_1),
        // The names of the dialect of COBOL/370 by product (T0401): COB370 for DIALECT in 2.1 to 2.3 Update 2 (HRCDRHCDIRB3), for
        // RECMODE up to 2.3 (HRCDRHCDIR5H) and for PERFORM-TYPE up to 4.0 (HRCDRHCDIR53), from level 12 on (rhcdir5h and rhcdir53
        // of Server Express 4.0 to 5.1 and REUZE Developer 6.0d, T0420); COBOL370 after them.
        ("DIALECT", Some("COB370" | "COB371" | "COB372")) if !level_of_micro_focus(rules).is_some_and(|l| (16..=18).contains(&l)) => Some(COB370_NAME_OF_2X),
        ("RECMODE", Some("COB370")) if !matches!(level_of_micro_focus(rules), Some(12..=18)) || !before(18, "VC-2.3-U1") => Some(RECMODE_COB370_UP_TO_2_3),
        ("RECMODE", Some("COBOL370")) if before(18, "VC-2.3-U1") => Some(RECMODE_COBOL370_CAME_WITH_2_3_UPDATE_1),
        ("PERFORMTYPE", Some("COB370")) if !matches!(level_of_micro_focus(rules), Some(12..=19)) => Some(PERFORM_TYPE_COB370_UP_TO_4_0),
        ("PERFORMTYPE", Some("COBOL370" | "OS390")) if before(20, "VC-5.0") => Some(PERFORM_TYPE_CAME_WITH_5_0),
        // Up to level 11 the page of RECMODE gives F, V and OSVS as parameters and describes VSC23 too, under Comments, with the
        // rule of rhcdir5h (cyadir of Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1): VSC23 is taken there. The
        // page of PERFORM-TYPE describes MF, OSVS and RM; the DIALECT tables of the same books set PERFORM-TYPE"VSC2" and "COB370",
        // which no page of theirs describes. The others came with level 12 (rhcdir5h and rhcdir53 of Server Express 4.0, T0420).
        ("RECMODE", Some("ENTCOBOL" | "MVS" | "OS390" | "VSC21" | "VSC22" | "VSC24")) if up_to_11 => Some(RECMODE_CAME_WITH_LEVEL_12),
        ("PERFORMTYPE", Some("ENTCOBOL" | "VSC2")) if up_to_11 => Some(PERFORM_TYPE_CAME_WITH_LEVEL_12),
        _ => None,
    }
}

const RECMODE_COB370_UP_TO_2_3: &str = "which is the name on the page of RECMODE of Enterprise Developer 2.1 to 2.3 only (HRCDRHCDIR5H): from 2.3 Update 1 on it is COBOL370 (HRCDRHCDIR5H of 2.3 Update 1 to 11.0); the pages of level 12 (rhcdir5h of Server Express 4.0 to 5.1) and of REUZE Developer 6.0d name it COB370 too, while those up to level 11 have F, V and OSVS, and VSC23 under Comments (cyadir of Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1)";

const RECMODE_COBOL370_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of RECMODE of 2.1 to 2.3 (HRCDRHCDIR5H of Enterprise Developer 2.1 to 2.3) names this format COB370, as do those of level 12 (rhcdir5h of Server Express 4.0 to 5.1), and those up to level 11 have F, V and OSVS, and VSC23 under Comments (cyadir of Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1)";

const PERFORM_TYPE_COB370_UP_TO_4_0: &str = "which is the name on the page of PERFORM-TYPE of Visual COBOL and Enterprise Developer 2.1 to 4.0 only (HRCDRHCDIR53): from 5.0 on it is COBOL370 (HRCDRHCDIR53 of 5.0 to 11.0); the pages of level 12 (rhcdir53 of Server Express 4.0 to 5.1) and of REUZE Developer 6.0d name it COB370 too, while the pages up to level 11 describe only MF, OSVS and RM (cyadir of Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1): the DIALECT tables of the same books set PERFORM-TYPE\"VSC2\" and \"COB370\", which none of their pages describes";

const PERFORM_TYPE_CAME_WITH_5_0: &str = "which came with Visual COBOL and Enterprise Developer 5.0: the page of PERFORM-TYPE of 2.1 to 4.0 (HRCDRHCDIR53 of Enterprise Developer 2.1 to 4.0) has MF, RM, COB370, ENTCOBOL, OSVS and VSC2, as have those of level 12 (rhcdir53 of Server Express 4.0 to 5.1), and the pages up to level 11 describe only MF, OSVS and RM (cyadir of Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1): the DIALECT tables of the same books set PERFORM-TYPE\"VSC2\" and \"COB370\", which none of their pages describes";

const RECMODE_CAME_WITH_LEVEL_12: &str = "which came with level 12: the pages of RECMODE up to level 11 have F, V and OSVS, and VSC23 under Comments (cyadir of Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1), that of Server Express 4.0 (rhcdir5h) has also COB370, ENTCOBOL, MVS, OS390, VSC21, VSC22 and VSC24";

const PERFORM_TYPE_CAME_WITH_LEVEL_12: &str = "which came with level 12: the pages of PERFORM-TYPE up to level 11 describe only MF, OSVS and RM (cyadir of Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1 and 2.2 SP1): the DIALECT tables of the same books set PERFORM-TYPE\"VSC2\" and \"COB370\", which none of their pages describes; that of Server Express 4.0 (rhcdir53) describes also COB370, ENTCOBOL and VSC2";

const NO_SOURCETABSTOP_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SOURCETABSTOP of 2.3 (HRCDRHCDIRCE of Enterprise Developer 2.3) has only SOURCETABSTOP\"number\", as those of the products before it have";

const ROCKET_CAME_WITH_11_0: &str = "which came with Visual COBOL and Enterprise Developer 11.0, which renamed the parameter MF to ROCKET (\"What was new in 11.0\", p. 28 of the Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0: DIALECT, SIGN, PERFORM-TYPE, FLAG, COPYSEARCH, FP-ROUNDING and ARITHMETIC); the products before it do not have ROCKET";

const SIGN_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SIGN of 2.3 (HRCDRHCDIR61 of Enterprise Developer 2.3) has only ASCII and EBCDIC, as the books of the products before it have";

const COMP_VALUE_CAME_WITH_2_3_UPDATE_2: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 2: the page of COMP of 2.3 and 2.3 Update 1 (HRCDRHCDIR1Z of Enterprise Developer 2.3 and 2.3 Update 1) has only COMP and NOCOMP, with no parameter, as those of the products before it have";

const RMCOBOL_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of RECMODE of 2.3 (HRCDRHCDIR5H of Enterprise Developer 2.3) does not have RMCOBOL, nor do the books of the products before it";

const CHECKDIV_CAME_WITH_4_0: &str = "which came with Visual COBOL and Enterprise Developer 4.0: the page of CHECKDIV of 2.3 to 3.0 (HRCDRHCDIR1U of Enterprise Developer 2.3, 2.3 Update 1, 2.3 Update 2 and 3.0) has only ANSI, COBOL370, ENTCOBOL, MVS, OS390, OSVS and VSC2, and the books of the products before it have no ACOS or ISO2002 either";

/// "SSRANGE - this directive now has an additional option (3)" (What was new in 3.0). HRCDRHCDIR6Q of Visual COBOL 3.0 and 4.0
/// has 1, 2 and 3; that of Enterprise Developer 3.0 and 4.0 for Eclipse has the older text, with 1 alone.
const SSRANGE_3_FROM_3_0: &str = "which came with Visual COBOL and Enterprise Developer 3.0 (\"What was new in 3.0\" in the Cumulative Changes of 12.0 calls it an additional option): the page of SSRANGE of 2.1 to 2.3 Update 2 (HRCDRHCDIR6Q) has only 1";

/// [MF] Why a value of which no page tells whether the product has it is refused: SSRANGE"2" before 3.0, the point UDI073, and COMP-6"3"
/// before 2.2 Update 2, the point UDI074 (docs/evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6). `None` where the page
/// has it, and where the policy accepts it, whose notice then goes to the sink of the thread (`unspecified::note`). Only for what is
/// given, as [`value_missing_at_level`].
fn value_untold_at_level(s: &Setting, rules: &Rules) -> Option<String> {
    let before = |level: u32, first: &str| level_of_micro_focus(rules).is_some_and(|l| l < level) || product_before(rules, first);
    let [value] = s.whole.as_slice() else { return None };
    let (decision, place) = match (s.name.replace('-', "").as_str(), value.as_str()) {
        ("SSRANGE", "2") if before(19, "VC-3.0") => (crate::unspecified::registry().decide("UDI073", &rules.unspecified), SSRANGE_2_UNTOLD),
        ("COMP6", "3") if before(18, "VC-2.2-U2") => (crate::unspecified::registry().decide("UDI074", &rules.unspecified), COMP_6_3_UNTOLD),
        _ => return None,
    };
    decision.noted().err().map(|refusal| refusal.with(place))
}

const SSRANGE_2_UNTOLD: &str = "as the list of values of SSRANGE up to 2.3 Update 2 has only 1 (HRCDRHCDIR6Q; rhcdir6q of Net Express 5.1 and Server Express 5.1), while the list of changes of 3.0 calls only 3 additional, so that no page tells whether 2 is there before 3.0";

const COMP_6_3_UNTOLD: &str = "as the page of COMP-6 up to 4.0 has only 1 and 2 (HRCDRHCDIR21), and the list of the directive ACU of Enterprise Developer 2.2 Update 2 is the first to name 3 (GUID-338E190E), so that no page tells whether it is there before";

const DIALECT_ACU_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of DIALECT of 2.3 (HRCDRHCDIR2P of Enterprise Developer 2.3) does not have ACU, nor do the books of the products before it";

const ASSIGN_PRINTER_QUOTES_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of ASSIGN-PRINTER of 2.1 to 2.3 (HRCDRHCDIR1E of Enterprise Developer 2.1 to 2.3) and those of the products before it (cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1) write the empty value as ASSIGN-PRINTER()";

const NOPRINT_EXT_CAME_WITH_2_3_UPDATE_1: &str = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of PRINT-EXT of 2.3 (HRCDRHCDIR58 of Enterprise Developer 2.3) has no NO form, as those of the products before it have none";

/// Why a directive of Micro Focus is refused at a level below the last, 24, which the rules have (see
/// [`Rules::with_syntax`]): its books do not have it, or none of the level is here. The options here are
/// those of the pages of Visual COBOL 11.0, of level 24, which tell themselves what they do not support.
fn missing_at_level(name: &str, rules: &Rules) -> Option<&'static str> {
    let name = name.replace('-', "");
    let find = |n: &str| MF_LEVELS.iter().find(|(each, _)| *each == n).map(|(_, bits)| *bits);
    let bits = find(&name).or_else(|| name.strip_prefix("NO").and_then(find))?;
    let has = |bit: u8| bits & (1 << bit) != 0;
    let at = |level: u32| {
        let later = MF_LEVELS_16_TO_19.iter().find(|(each, _)| *each == name || name.strip_prefix("NO") == Some(*each));
        later.is_some_and(|(_, bits)| bits & (1 << (level - 16)) != 0)
    };
    let level = level_of_micro_focus(rules)?;
    let came = |n: &str| MF_CAME_WITH.iter().find(|(each, ..)| *each == n);
    if let Some((_, from, first, why)) = came(&name).or_else(|| name.strip_prefix("NO").and_then(came)) {
        return (level < *from || product_before(rules, first)).then_some(*why);
    }
    let gone = |n: &str| MF_GONE_WITH.iter().find(|(each, ..)| *each == n);
    if let Some((_, at, first, why)) = gone(&name).or_else(|| name.strip_prefix("NO").and_then(gone)) {
        if level == *at && !product_before(rules, first) {
            return Some(*why);
        }
    }
    match level {
        0..=12 if !has(0) => Some(
            "which is no directive up to level 12: the books of the directives of Object COBOL 4.1 and Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2 (cyadir) do not have it",
        ),
        // Taken to be there if the levels before and after have it.
        13..=15 if !(has(0) && at(16)) => Some(
            "as no list of the directives of levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1) is here, and such a directive is taken to be there only if those of level 12 (cyadir of Server Express 4.0 SP2) and of level 16 (HRCDRHCDIR0W of Enterprise Developer 2.1 and 2.2) both have it; searched: the books of Net Express 3.0 to 6.0 and Server Express 4.0 to 6.0 here, and the Wayback Machine",
        ),
        16 if !at(16) => Some("which is no directive of level 16: the lists of the directives (HRCDRHCDIR0W) of Enterprise Developer 2.1 and 2.2 do not have it, nor are its pages there"),
        17 if !at(17) => Some("which is no directive of level 17: the list of the directives (HRCDRHCDIR0W) of Enterprise Developer 2.2 Update 1 does not have it, nor is its page there"),
        18 if !at(18) => Some("which is no directive of level 18: the lists of the directives (HRCDRHCDIR0W) of Enterprise Developer 2.2 Update 2 and 2.3 do not have it, nor are its pages there"),
        19 if !at(19) => Some("which is no directive of level 19: the lists of the directives (HRCDRHCDIR0W) of Visual COBOL and Enterprise Developer 3.0 and 4.0 do not have it, nor are its pages there"),
        20 if !has(1) => Some("which is no directive of level 20: the contents of Visual COBOL and Enterprise Developer 5.0 do not have it"),
        21 if !has(2) => Some("which is no directive of level 21: the contents of Visual COBOL and Enterprise Developer 6.0 and 7.0 do not have it"),
        22 if !has(3) => Some("which is no directive of level 22: the contents of Visual COBOL and Enterprise Developer 8.0 and 9.0 do not have it"),
        23 if !has(4) => Some("which is no directive of level 23: the contents of Visual COBOL and Enterprise Developer 10.0 do not have it"),
        _ => None,
    }
}

/// Whether only the books up to level 12 have a directive (see MF_LEVELS); `name` is without hyphens.
fn only_up_to_level_12(name: &str) -> bool {
    let find = |n: &str| MF_LEVELS.iter().find(|(each, _)| *each == n).map(|(_, bits)| *bits);
    find(name).or_else(|| name.strip_prefix("NO").and_then(find)) == Some(0b000001)
}

/// [MF] Net Express 3.0 or 3.1, of whose directives no book was found.
fn is_net_express_3(rules: &Rules) -> bool {
    rules.syntax.as_deref().is_some_and(|s| s.eq_ignore_ascii_case("MF:NE-3.0") || s.eq_ignore_ascii_case("MF:NE-3.1"))
}

/// The level of Micro Focus whose syntax the rules have, as `MF:LEVEL-12` (see [`Rules::with_syntax`]);
/// `None` without one, which is the last.
fn level_of_micro_focus(rules: &Rules) -> Option<u32> {
    rules.level_of_micro_focus()
}

impl Family {
    fn of(rules: &Rules) -> Option<Family> {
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
    fn set(&mut self, flag: Flag, on: bool) {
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

enum Effect {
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
    HostNumCompare(bool),
    /// SPZERO or NOSPZERO.
    SpacesZero(bool),
    /// BINLIT: whether b"" literals are booleans.
    BinaryLiterals(bool),
    PerformDepth(Option<usize>),
    StickyPerform(bool),
    AreaCheck(bool),
    KeepLinks(bool),
    IgnoreCancel(bool),
    MapNames(bool),
    ByteModeMove(bool),
    LengthFromCatalog(bool),
    RecordWords(bool),
    NativeFloats(bool),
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

use Effect::Refused;

/// Whether the rule was set last by the directive, with or without a value.
fn set_by(given: &Rules, key: &str, directive: &str) -> bool {
    given.known.get(key).is_some_and(|k| {
        let name = k.file.split(['"', '\'', '(']).next().unwrap_or_default();
        name.trim().eq_ignore_ascii_case(directive)
    })
}

/// What is in the manual.
fn rules(all: &[(&'static str, &'static str)]) -> Effect {
    Effect::Rules(all.to_vec(), Evidence::Manual)
}

/// [MF] The RETURN-CODE which P64 gives: PIC S9(18) COMP in 8 bytes (RTNCODE-SIZE"8", HRCDRHCDIR5S), or not known.
/// - Levels 16 to 19: P64 sets RTNCODE-SIZE"8" (HRCDRHCDIR92 of Enterprise Developer 2.1 to 4.0 and Visual COBOL
///   3.0 and 4.0; HRCDRHCDIR5S of 2.1 to 2.3, 3.0 and 4.0), on any platform.
/// - From level 20 on, and without a level: the same by HRCDRHCDIR92 (Visual COBOL 11.0), but "on UNIX alone" by
///   HRCDRHCDIR5S of Visual COBOL and Enterprise Developer 5.0 to 11.0. So on UNIX alone; on Windows the two pages
///   disagree, and without the platform it is not known which holds.
/// - Up to level 15: see [`RETURN_CODE_8_BEFORE_16`].
/// Where it is not known, runs are refused by run.return-code, with [`p64_unknown_why`]; layouts are still made.
fn p64_return_code(given: &Rules) -> &'static str {
    match (level_of_micro_focus(given), given.platform) {
        (Some(0..=15), _) => "\"unknown\"",
        (Some(16..=19), _) | (_, Some(Platform::Unix)) => "\"s9(18)-comp-5\"",
        _ => "\"unknown\"",
    }
}

/// [MF] Why RETURN-CODE is not known after P64 (see [`p64_return_code`]).
fn p64_unknown_why(given: &Rules) -> String {
    let pages = "P64 sets RTNCODE-SIZE\"8\", a RETURN-CODE of 8 bytes, by its page (HRCDRHCDIR92), but on UNIX alone by the \
                 page of RTNCODE-SIZE (HRCDRHCDIR5S of Visual COBOL and Enterprise Developer 5.0 to 11.0)";
    match (level_of_micro_focus(given), given.platform) {
        (Some(0..=15), _) => format!("P64 sets RTNCODE-SIZE\"8\", {RETURN_CODE_8_BEFORE_16}"),
        (_, Some(Platform::Windows)) => format!("{pages}, so the two pages disagree on Windows: give RTNCODE-SIZE after P64"),
        _ => format!("{pages}, and the rules do not tell the platform: {}", Platform::HOW_TO_SET),
    }
}

/// [MF] RTNCODE-SIZE"8" up to level 15, of whose books those here give another RETURN-CODE or none.
const RETURN_CODE_8_BEFORE_16: &str = "which the books of the directives up to level 15 give as PIC S9(16) COMP (cyadir of Server Express 2.0, \
     2.2 SP1 and 4.0 SP2), not the PIC S9(18) COMP of later levels (HRCDRHCDIR5S), or do not have (cyadir of Object COBOL 4.1 \
     and Server Express 1.0); no book of levels 13 to 15 is here";

fn rule(key: &'static str, value: &'static str) -> Effect {
    rules(&[(key, value)])
}

/// A byte as a value of a rule, such as `run.data-without-value`.
fn byte_text(byte: u8) -> &'static str {
    static ALL: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| (0..=255).map(|b: u16| b.to_string()).collect());
    &ALL[usize::from(byte)]
}

/// `TRUNC(BIN)`, `TRUNC"ANSI"`
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Setting {
    pub(crate) name: String,
    /// In upper case, without quotes.
    pub(crate) arguments: Vec<String>,
    /// As it is written.
    pub(crate) text: String,
    /// Each parameter whole, in upper case, without the quotes or parentheses around it: Micro
    /// Focus takes parentheses as it takes quotes (HRCDRHCDIR0X of Visual COBOL 11.0).
    pub(crate) whole: Vec<String>,
    /// There is a space in a parameter in parentheses, which Micro Focus does not allow (HHBUCHCOMP08).
    pub(crate) spaced: bool,
    /// After `/`, which only Micro Focus has (HRCDRHCDIR0X).
    pub(crate) slashed: bool,
    /// A parameter is in apostrophes, as `OOCTRL'-W'`, which Micro Focus does not take (see [`APOSTROPHES`]).
    pub(crate) apostrophe: bool,
}

impl Setting {
    fn argument(&self) -> Option<&str> {
        match self.arguments.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// It counts when the source is read.
    fn is_definition(&self) -> bool {
        matches!(self.name.as_str(), "DEFINE" | "DEF")
    }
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

    pub fn new(rules: Arc<Rules>) -> Settings {
        // For Micro Focus NSYMBOL"DBCS" is the default (HRCDRHCDIR8A in Visual COBOL 8.0).
        let n_is_dbcs = (Family::of(&rules) == Some(Family::MicroFocus)).then_some(true);
        // QUALIFY(COMPAT) is the default of IBM ("QUALIFY" in the Programming Guide of 6.4).
        // VLR(STANDARD) is its default.
        let checks_varying = (Family::of(&rules) == Some(Family::Ibm)).then_some(false);
        // SWITCH-TYPE"1" is the default of Micro Focus (HRCDRHCDIR6V), and FASTINIT from 3.0 on (GUID-4ADDAE29).
        let is_micro_focus = Family::of(&rules) == Some(Family::MicroFocus);
        let fast_init = is_micro_focus && !nofastinit_by_default(&rules);
        let sees_record_locks = is_micro_focus && sees_record_locks(&rules);
        let retries_unless_rm = is_micro_focus && retries_unless_rm(&rules);
        let keeps_links = is_micro_focus.then_some(false);
        // NOPRESERVECASE up to 2.3 (HRCDRHCDIRC9), SOURCE-ENCODING"OEM" up to 2.3 Update 1 (GUID-8D8BB85B).
        let preserves_case = !(is_micro_focus && nopreservecase_by_default(&rules));
        let source_encoding = if is_micro_focus && oem_source_by_default(&rules) { Encoding::Oem } else { Encoding::Ansi };
        // IDENTIFIERLEN"128" is the default of Micro Focus (GUID-E0DE015B).
        let identifier_length = (Family::of(&rules) == Some(Family::MicroFocus)).then_some(128);
        // DBSPACE is the default where MF"integer" is above 7 (HRCDRHCDIR2J), and MF without a level is
        // the latest.
        let dbcs_space = rules.mf_level().is_none_or(|l| l > 7);
        Settings {
            rules,
            return_code_unknown: None,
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
            clears_after_write: false,
            acu: false,
            displays_on_crt: false,
            host_num_move: false,
            host_num_compare: false,
            spaces_zero: false,
            binary_literals_are_boolean: None,
            perform_depth: None,
            sticky_perform: false,
            area_check: false,
            keeps_links,
            keeps_all_links: false,
            identifier_length,
            ignores_cancel: false,
            maps_names: false,
            byte_mode_move: false,
            length_from_catalog: false,
            record_words: false,
            native_floats: false,
            traces: false,
            ignores_exec: false,
            flags: Flags::default(),
            source_encoding,
            runtime_encoding: None,
            source_unknown: false,
            tab_stop: None,
            report_line: 256,
            rm: None,
            sign_before_rm: None,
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
            shares_files: false,
            write_locks: false,
            writes_through: false,
            detects_locks: true,
            retries_locks: false,
            retries_unless_rm,
            sees_record_locks,
            index_format: None,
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
        }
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

    /// READY TRACE and RESET TRACE do nothing: Micro Focus with NOTRACE.
    pub fn ignores_trace(&self) -> bool {
        Family::of(&self.rules) == Some(Family::MicroFocus) && !self.traces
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
    /// though its page does not let it be in `$SET` ([`INTLEVEL_NOT_IN_SET`], [`ARITHMETIC_NOT_IN_SET`]).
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
    fn apply_passing(&mut self, line: &Line, place: Place, own: Option<&[bool]>, passed: &mut Vec<String>) -> Vec<String> {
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
            let is_intlevel_in_set = is_micro_focus && place != Place::Outside && matches!(s.name.as_str(), "INTLEVEL" | "NOINTLEVEL") && intlevel_counts(&self.rules);
            if is_intlevel_in_set && !s.apostrophe && !is_long_intlevel(s.argument()) {
                passed.push(format!("the directive {} in the source is taken here, but {INTLEVEL_NOT_IN_SET}", s.text));
            }
            if is_micro_focus && s.apostrophe {
                out.push(refused(&format!("the option {}", s.text), APOSTROPHES));
            } else if is_micro_focus && matches!(s.name.as_str(), "CONSTANT" | "DEFINE") && matches!(line, Line::Set(_)) {
                // CONSTANT and DEFINE of Micro Focus, each with a name and a value: they count when the
                // source is read, and are no options. See `definition_of_micro_focus`.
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
            } else if is_micro_focus && place != Place::Outside && s.name.eq_ignore_ascii_case("ARITHMETIC") && arithmetic_not_in_set(&self.rules) {
                // Only the one given in $SET, not one which a DIALECT there sets.
                let mut then = self.clone();
                match then.take(s, by(s, &self.rules), family, Place::Outside) {
                    // Such as a value which the page does not have.
                    Err(why) => out.push(why),
                    Ok(()) if then.does_same(self) => passed.push(format!("the directive {} in the source is taken here, but {ARITHMETIC_NOT_IN_SET}", s.text)),
                    Ok(()) => out.push(refused(&format!("the option {}", s.text), &format!("in the source, as {ARITHMETIC_NOT_IN_SET}, and it changes how arithmetic expressions are evaluated: give it outside the source, as with --directives"))),
                }
            } else if is_intlevel_in_set && is_long_intlevel(s.argument()) {
                // Only the one given in $SET, not one which P64 or a DIALECT there sets.
                out.push(refused(&format!("the option {}", s.text), &format!("in the source, as {INTLEVEL_NOT_IN_SET}, and it changes how many digits numbers can have: give it outside the source, as with --directives")));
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
    fn apply_cobsql(&mut self, text: &str, start: usize, end: usize, place: Place, passed: &mut Vec<String>) -> Vec<String> {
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
    fn flags_known(&self, s: &Setting) -> Result<(), String> {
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

    fn take(&mut self, s: &Setting, effect: Effect, family: Family, place: Place) -> Result<(), String> {
        let before = self.clone();
        let is_dialect = matches!(effect, Effect::Dialect(..));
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
                for each in settings(MS_SETS).expect("these are directives") {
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
            Effect::HostNumCompare(checks) => self.host_num_compare = checks,
            Effect::SpacesZero(on) => self.spaces_zero = on,
            Effect::BinaryLiterals(are_boolean) => self.binary_literals_are_boolean = Some(are_boolean),
            Effect::PerformDepth(depth) => self.perform_depth = depth,
            Effect::StickyPerform(is_sticky) => self.sticky_perform = is_sticky,
            Effect::AreaCheck(checks) => self.area_check = checks,
            Effect::KeepLinks(keeps) => (self.keeps_links, self.keeps_all_links) = (Some(keeps), false),
            Effect::KeepAllLinks => (self.keeps_links, self.keeps_all_links) = (Some(true), true),
            Effect::IsoSwitches(iso) => (self.own_switches, self.iso_switches) = (!iso, iso),
            Effect::KeyCheck(checks) => self.checks_keys = checks,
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
            Effect::CompOverflow(undefined) => self.comp_overflow_undefined = undefined,
            Effect::IgnoreCancel(ignores) => self.ignores_cancel = ignores,
            Effect::MapNames(maps) => self.maps_names = maps,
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
            Effect::PreserveCase(keeps) => self.preserves_case = keeps,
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
            Effect::NativeFloats(native) => self.native_floats = native,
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
                let directives = match effect {
                    Effect::Dialect(_, directives) => directives,
                    Effect::Rm(None) => NORM,
                    Effect::Rm(Some(false)) => RM_SETS,
                    Effect::Rm(Some(true)) => RM_ANSI_SETS,
                    _ => ACU_SETS,
                };
                let list = settings(directives).expect("the lists of DIALECT, NORM, RM and ACU are directives");
                // MF in the list is the level of the release, NOMF none: a level given before is gone.
                if matches!(effect, Effect::Dialect(..)) && list.iter().any(|each| matches!(each.name.as_str(), "MF" | "NOMF")) {
                    self.given_mf_level = None;
                }
                for each in list {
                    let effect = match by_set(family)(&each, &self.rules) {
                        // Only a subset of what IBMCOMP given directly does (GUID-FFB75D4D, byc1742952256386).
                        _ if each.text == "IBMCOMP" && matches!(effect, Effect::Dialect("RM", _)) => rules(&RM_WORD_STORAGE),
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
            Effect::Unsettled(why) => return Err(refused(&format!("the option {}", s.text), &why)),
            Effect::Unknown => return Err(format!("there is no option {}", crate::password::in_directive(&s.text))),
        }
        // NOCASE and FOLD-CALL-NAME"LOWER" together, in any order.
        match (self.folds_to_lower, self.rules.run.program_names) {
            (true, Some(ProgramNames::AnyCase)) => self.change(&[("run.program-names", "\"lower-case\"")], Evidence::Manual, &s.text),
            (false, Some(ProgramNames::LowerCase)) => self.change(&[("run.program-names", "\"any-case\"")], Evidence::Manual, &s.text),
            _ => {}
        }
        if self.folds_call_names && self.rules.run.program_names == Some(ProgramNames::SameCase) {
            *self = before;
            let why = "as FOLD-CALL-NAME is not known with CASE";
            return Err(refused(&format!("the option {}", s.text), &unsettled_why(crate::unspecified::registry().decide("UDI005", &self.rules.unspecified), why)));
        }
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
        // DBSPACE and NODBSPACE: "$SET: 任意" in 2.1 to 2.3, "初期" from 2.3 Update 1 (HRCDRHCDIR2J of each).
        let is_dbspace = family == Family::MicroFocus && matches!(s.name.replace('-', "").to_uppercase().as_str(), "DBSPACE" | "NODBSPACE");
        let is_dbspace_anywhere = is_dbspace && dbspace_is_anywhere(&before.rules);
        let is_for_all = match family {
            Family::Ibm => s.is_definition(),
            Family::MicroFocus => !ANYWHERE.contains(&s.name.replace('-', "").as_str()) && !is_dbspace_anywhere,
            _ => false,
        };
        let is_late = place == Place::InProgram || is_for_all && !matches!(place, Place::Outside | Place::BeforeAll);
        // DIALECT is refused there even where it changes no setting, as it sets the format, which
        // the reader would take ("$SET: Initial": only in a $SET before the first line of COBOL
        // code, HRCDRHCDIR2P; that meaning of Initial is in cyadir of Object COBOL 4.1).
        if is_late && is_dialect {
            *self = before;
            return Err(refused(&format!("the option {}", s.text), "which is not before the first line of COBOL code (HRCDRHCDIR2P)"));
        }
        // TRUNCINC is "Initial" too (BRiMJM_KwBhc0QKOTiep9A of Visual COBOL 12.0; HRCDRHCDIRCC): "only allowed on
        // a $SET statement before the first line of COBOL code" (lEF4ca4sYyeWktZC6C4gow). It changes no setting
        // here, as the reader of ++INCLUDE takes it, so the test of `does_same` below would let it pass.
        if is_late && family == Family::MicroFocus && matches!(s.name.replace('-', "").to_uppercase().as_str(), "TRUNCINC" | "NOTRUNCINC") {
            *self = before;
            return Err(refused(
                &format!("the option {}", s.text),
                "which is not before the first line of COBOL code (BRiMJM_KwBhc0QKOTiep9A; Initial: lEF4ca4sYyeWktZC6C4gow)",
            ));
        }
        // DBCHECK and NODBCHECK: "$SET: 最初の行", Initial (HRCDRHCDIR2H). DBCHECK, the default, changes no setting, so
        // `does_same` below would let a late one pass.
        if is_late && family == Family::MicroFocus && matches!(s.name.replace('-', "").to_uppercase().as_str(), "DBCHECK" | "NODBCHECK") {
            *self = before;
            return Err(refused(
                &format!("the option {}", s.text),
                "which is not before the first line of COBOL code (HRCDRHCDIR2H; Initial: lEF4ca4sYyeWktZC6C4gow)",
            ));
        }
        // All other Initial directives (`INITIAL`), also where they change no setting, which `does_same` below would
        // let pass: "$SET: 最初の行" is only before the first line of COBOL code (HRCDRHCDIR0X).
        if is_late && family == Family::MicroFocus && !is_dbspace_anywhere {
            let name = s.name.replace('-', "").to_uppercase();
            let bare = name.strip_prefix("NO").filter(|b| INITIAL.iter().any(|(n, _)| n == b)).unwrap_or(name.as_str());
            if let Some((_, page)) = INITIAL.iter().find(|(n, _)| *n == bare) {
                // The page of DBSPACE has "初期" from 2.3 Update 1 to 4.0 (levels 18 and 19), "最初の行" from 5.0.
                let is_early_dbspace = is_dbspace && level_of_micro_focus(&before.rules).is_some_and(|l| (18..=19).contains(&l));
                *self = before;
                let word = if INITIAL_EARLY.contains(page) || is_early_dbspace { "初期" } else { "最初の行" };
                return Err(refused(
                    &format!("the option {}", s.text),
                    &format!("which is not before the first line of COBOL code (HRCDRHCDIR{page}: \"$SET: {word}\", Initial, HRCDRHCDIR0X)"),
                ));
            }
        }
        // LITVAL-SIZE: "$SET: 任意" (HRCDRHCDIR47), but here the settings of a program are those before it.
        let is_literal_size = family == Family::MicroFocus && s.name.replace('-', "").eq_ignore_ascii_case("LITVALSIZE");
        if is_late && is_literal_size && !self.does_same(&before) {
            *self = before;
            return Err(refused(
                &format!("the option {}", s.text),
                "which is not before a program: its page lets it be in any $SET, but the settings of a program are those before it here (HRCDRHCDIR47)",
            ));
        }
        // SPZERO and NOSPZERO: "$SET: Any", Phase Both, each statement after them has its setting (HRCDRHCDIR64), see
        // `Program::spaces_zero` of cobaltite-semantics.
        // DBSPACE and NODBSPACE where their page has "$SET: 任意" (HRCDRHCDIR2J of 2.1 to 2.3; cyadir of Object COBOL
        // 4.1, Server Express 2.2 SP1 and 4.0 SP2): between programs they are for the programs after them, in a program
        // for what is compiled after their $SET (HHBUCHCOMP08 of Enterprise Developer 2.3), each statement and data
        // description, see `Program::dbcs_space_turned` of cobaltite-semantics.
        // BINLIT: each literal B"..." after it has its setting (GUID-9B910ADC), see `Program::boolean_literals` of
        // cobaltite-semantics.
        let is_for_statements_after = is_dbspace_anywhere
            || family == Family::MicroFocus && matches!(s.name.replace('-', "").to_uppercase().as_str(), "SPZERO" | "NOSPZERO" | "BINLIT");
        if is_late && !is_for_clauses_after(family, s) && !is_for_statements_after && (s.is_definition() || !self.does_same(&before)) {
            *self = before;
            let what = if is_for_all { "the first program" } else { "a program" };
            return Err(refused(&format!("the option {}", s.text), &format!("which is not before {what}")));
        }
        Ok(())
    }

    /// [MF] MF, MFLEVEL or LANGLEVEL without a level. "Specifying MF without a parameter ... sets MF"10"" unless EARLY-RELEASE is
    /// set, which is not supported (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1, the levels 10 and 11).
    /// Elsewhere no page tells it, the point UDI070, asked where something would change: a level, DBCS or DBSPACE was given.
    fn take_mf_alone(&mut self) -> Result<(), String> {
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

    /// [MF] DBCS and DBSPACE, also those which other directives set "immediately": SAA, VSC2"2" and
    /// "3" and MF"7" set DBCS"2", COBOL370 and MF above 7 DBCS"3" (HRCDRHCDIR2I); DBCS"2", SAA,
    /// VSC2"2" and "3", COBOL370 and MF above 7 set DBSPACE (HRCDRHCDIR2I, HRCDRHCDIR2J); XOPEN"4",
    /// which XOPEN without a level is, DBCS"3" (HRCDRHCDIR7E). The directives refused are not here.
    fn take_dbcs(&mut self, s: &Setting) -> Result<(), String> {
        let name = s.name.replace('-', "").to_uppercase();
        let level = s.whole.first().and_then(|a| a.parse::<u8>().ok());
        let dbcs = match (name.as_str(), s.whole.len(), level) {
            ("DBCS", 1, Some(2)) => Some(2),
            ("DBCS", 1, Some(n @ (1 | 3))) => Some(n),
            ("NODBCS", 0, _) => Some(0),
            ("DBCSSOSI", _, _) => {
                self.dbcs_sosi = true;
                None
            }
            ("NODBCSSOSI", _, _) => {
                self.dbcs_sosi = false;
                None
            }
            ("DBCHECK" | "NODBCHECK", 0, _) => {
                self.dbcs_check = name == "DBCHECK";
                None
            }
            // SAA at any level, as the page names no level of it, while it does of VSC2.
            ("SAA", _, _) | ("VSC2", 1, Some(2 | 3)) => Some(2),
            ("MF" | "MFLEVEL" | "LANGLEVEL", 1, Some(7)) => Some(2),
            ("MF" | "MFLEVEL" | "LANGLEVEL", 1, Some(n)) if n > 7 => Some(3),
            ("COBOL370", 0, _) => Some(3),
            ("XOPEN", 0, _) | ("XOPEN", 1, Some(4)) => Some(3),
            _ => None,
        };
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
        let arguments: Vec<&str> = s.whole.iter().map(String::as_str).collect();
        let dbcs_space = dbspace_by(&name, &arguments, self.dbcs_space_given);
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
        let nodbcs_everywhere = NODBCS_ON_EVERY_PLATFORM.iter().any(|v| v.eq_ignore_ascii_case(version));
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

    fn change(&mut self, changes: &[(&'static str, &'static str)], evidence: Evidence, text: &str) {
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

    /// Whether programs do the same with both.
    /// DIALECT"MF" sets the defaults again (HRCDRHCDIR2P), among them DBCS"3" and DBSPACE (HRCDRHCDIRB7),
    /// which are those of the default dialect, so DBCS"3" is the same as no level given. On UNIX, where the
    /// page of DBCS disagrees (the point UDI007, see `dbcs_level`), DIALECT"MF" in the program still gives DBCS"3", as its
    /// page says.
    fn does_same(&self, other: &Settings) -> bool {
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
            ..s.clone()
        };
        plain(self) == plain(other)
    }
}

/// Why `CONSTANT name value` or `DEFINE name value` in `$SET` of Micro Focus is refused, if it is.
/// CONSTANT: the value is a number, 0 or more, in parentheses, or characters in quotes
/// (HRCDRHCDIR24 of Visual COBOL 11.0, and cyadir of Object COBOL 4.1). DEFINE: an integer, TRUE or
/// FALSE in parentheses, or characters in quotes (GUID-57C303C9). The page of CONSTANT of 11.0 also
/// lets the name and the value be in the parentheses together, which no example shows.
fn definition_of_micro_focus(directive: &Setting, named: Option<&Setting>) -> Option<String> {
    let what = || format!("{} {}", directive.text, named.map_or("", |n| n.text.as_str()));
    let why = |why: &str| Some(refused(&what().trim_end().to_string(), why));
    if !directive.arguments.is_empty() {
        return why("with the name in the parentheses, which no page shows");
    }
    let Some(named) = named else { return why("without a name") };
    if named.apostrophe {
        return why(APOSTROPHES);
    }
    let [value] = named.whole.as_slice() else {
        return why("as the value has to be in parentheses or quotes");
    };
    let is_number = named.text.trim_start_matches(|c: char| c.is_alphanumeric() || matches!(c, '-' | '_')).trim_start().starts_with('(');
    let is_integer = |v: &str| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit());
    match (directive.name.as_str(), is_number) {
        (_, false) => None,
        ("CONSTANT", true) if is_integer(value) => None,
        ("CONSTANT", true) => why("as the number has to be 0 or a positive integer"),
        (_, true) if matches!(value.as_str(), "TRUE" | "FALSE") || is_integer(value.trim_start_matches(['+', '-'])) => None,
        _ => why("as the value in parentheses has to be an integer, TRUE or FALSE"),
    }
}

/// Measured with cobc 3.2: ASSIGN counts for the names in the ASSIGN clauses after it, also in the
/// same program and between those of one SELECT. The settings of the program are not changed by
/// one in it, but those of the programs after it are: see `Program::assigned` in cobaltite-semantics.
/// [MF] ASSIGN-PRINTER and PRINT-EXT too: "$SET: Any" with Phase Syntax check (HRCDRHCDIR1E, HRCDRHCDIR58), and a directive
/// in a later $SET counts for what is compiled after that $SET (HHBUCHCOMP08 of Enterprise Developer 2.3).
/// [MF] WRITETHROUGH too: "$SET: Any", and "use $SET statements in your source so that the directive is in effect only for the part of the
/// source containing the file's SELECT statement" (HRCDRHCDIR7D; deo1742953124871 of 12.0).
fn is_for_clauses_after(family: Family, s: &Setting) -> bool {
    let name = s.name.replace('-', "").to_uppercase();
    match family {
        Family::GnuCobol => name == "ASSIGN",
        Family::MicroFocus => matches!(
            name.as_str(),
            "ASSIGNPRINTER" | "NOASSIGNPRINTER" | "PRINTEXT" | "NOPRINTEXT" | "WRITETHROUGH" | "WRITETHRU" | "NOWRITETHROUGH" | "NOWRITETHRU"
        ),
        _ => false,
    }
}

/// Measured with cobc 3.2: see [`Settings::apply_to_file`].
/// [MF] HOSTARITHMETIC too: "$SET: 可能" and a $SET anywhere counts for the whole program (HRCDRHCDIR8C), here the
/// whole source file, where the last one counts.
fn is_for_file(family: Family, s: &Setting) -> bool {
    let name = s.name.replace('-', "").to_uppercase();
    family == Family::GnuCobol && name == "COMP1" || family == Family::MicroFocus && matches!(name.as_str(), "HOSTARITHMETIC" | "NOHOSTARITHMETIC")
}

/// [MF] Why a directive with a parameter in apostrophes, as `OOCTRL'-W'`, is refused: in `$SET`, in `cobol.dir`, in a
/// file of directives and in `-C` of `cob` alike. A parameter is in quotation marks or in parentheses, and on the
/// command line of `cob` also after `=`, which `cob` makes parentheses (`directives_of_cob`); no page takes apostrophes
/// for it, and APOST and QUOTE change only literals, not directives. The apostrophes which the pages of `cob` show are
/// those around the whole text of an option (BKCYCYCOBCUSCO of Visual COBOL 8.0); whether `cob` takes away those
/// within it, no page tells (docs/evidence/micro-focus.md#mf-directive-quotes).
const APOSTROPHES: &str = "as a parameter of a directive is in quotation marks or parentheses, and no page takes apostrophes for it \
    (HRCDRHCDIR0X of Visual COBOL 11.0; HHBUCHCOMP08 of Visual COBOL 8.0 and Enterprise Developer 2.3; 6.5.1 of cycomp, Server Express 4.0 SP2)";

/// [MF] The pages by which the compiler goes on without a directive of `cobol.dir` which it rejects.
const PASSES_OVER: &str = "HHBUCHCOMP09 of Enterprise Developer 2.1 to 2.3; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2";

/// [MF] Whether the compiler of the level of the rules goes on without a directive of `cobol.dir` which it rejects.
/// So say Enterprise Developer 2.1, 2.2, 2.2 Update 1 and 2, and 2.3, the products of levels 16 to 18 before 2.3
/// Update 1 (HHBUCHCOMP09), and Server Express 4.0 SP2 (10.2.6.2.1 of cycobc); from Visual COBOL and Enterprise Developer 3.0
/// on such a directive ends compilation (HHBUCHCOMP09 of 3.0 to 11.0). Of the other products of level 12, and of the
/// levels up to 11 and 13 to 15, no page here tells, so there it stays refused, as at the later levels. From 2.3
/// Update 1 on the page says what those of 3.0 on say (HHBUCHCOMP09 of ED23U1 and VC23U2: compilation stops), so it
/// stays refused at 2.3 Update 1 and 2, and at level 18 alone, which stands for 2.3 Update 2.
pub fn passes_over_rejected_in_cobol_dir(rules: &Rules) -> bool {
    let Some(version) = rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")) else { return false };
    match crate::micro_focus_level(version) {
        Some(16..=18) => !(version == "LEVEL-18" || crate::micro_focus_product_before("VC-2.3", version)),
        Some(12) => version.eq_ignore_ascii_case("SX-4.0-SP2"),
        _ => false,
    }
}

fn refused(what: &str, why: &str) -> String {
    let what = crate::password::in_directive(what);
    format!("not supported: {what}{}{why}", if why.is_empty() { "" } else { ", " })
}

/// A directive or option whose behaviour no manual settles: `why`, the text of the place, with what the registry of
/// behaviour no manual settles adds (unspecified/directives.toml, ledger T0361). Those points have no value a program
/// could take (`points_without_values_are_refused_at_every_level` in tests/unspecified.rs), so every level of the policy refuses them.
fn unsettled_why(decision: crate::unspecified::Decision, why: &str) -> String {
    match decision {
        crate::unspecified::Decision::Refuse(r) => r.with(why),
        crate::unspecified::Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
    }
}

/// Why a call convention of Micro Focus which is no number of 16 bits is refused.
const CALL_CONVENTION_NUMBER: &str = "as a call convention is a number of 16 bits, from 0 to 65535 (HRLHLHPDF205, HHMXCHMIXL19)";
/// Bits 4, 5, 7 and 11 to 15.
const CALL_CONVENTION_RESERVED: &str = "as it has a reserved bit of the call convention, 4, 5, 7 or 11 to 15, which is always 0 (HHMXCHMIXL19)";
/// Bits 0 to 3, 6, 8 and 9.
const CALL_CONVENTION_NOT_DONE: &str = "as of the call conventions only 0 and 1024 are supported here: the bits 0 to 3, 6, 8 and 9 tell how machine code passes and removes parameters, how names are linked, and that RETURN-CODE is not updated (HRCDRHCDIR2M, HHMXCHMIXL19)";
/// prenvi of Object COBOL 4.1 and Server Express 2.0; HHMXCHMIXL19 of Enterprise Developer 2.1.
const CALL_CONVENTION_1024_CAME_WITH_2_1: &str = "as bit 10 of the call convention, 1024, came with Visual COBOL and Enterprise Developer 2.1 (HHMXCHMIXL19): Object COBOL 4.1 and Server Express 2.0 have it as reserved, to be 0 (prenvi), and so it is taken to be up to Net Express 5.1 and Server Express 5.1, whose page was not found";

/// [MF] The call convention of DEFAULTCALLS or CALL-CONVENTION, a number of 16 bits (HHMXCHMIXL19 of Enterprise Developer
/// 2.1 to 11.0, rmz1742952253454 of 12.0): whether its bit 10 is on, 1024, "The first parameter is always the RETURNING
/// item for the CALL", or why it is refused. 0 is the standard COBOL convention; the other bits are refused, alone and
/// with 1024.
pub fn call_convention_of_micro_focus(number: &str, rules: &Rules) -> Result<bool, &'static str> {
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    let Some(number) = number.parse::<u16>().ok().filter(|_| digits) else { return Err(CALL_CONVENTION_NUMBER) };
    match number {
        0 => Ok(false),
        n if n & 0b1111_1000_1011_0000 != 0 => Err(CALL_CONVENTION_RESERVED),
        n if n & !1024 != 0 => Err(CALL_CONVENTION_NOT_DONE),
        _ if level_of_micro_focus(rules).is_some_and(|l| l < 16) => Err(CALL_CONVENTION_1024_CAME_WITH_2_1),
        _ => Ok(true),
    }
}

/// [`unsettled_why`] as the effect of a directive.
fn unsettled(decision: crate::unspecified::Decision, why: &str) -> Effect {
    Effect::Unsettled(unsettled_why(decision, why))
}

/// PREPROCESS of Micro Focus with the directives for the preprocessor: only "window1", the
/// window syntax of ACUCOBOL-GT, whose statements the grammar has (WordDirectives in
/// cobaltite-grammars). In `$SET` it is only allowed on the first line (HRCDRHCDIR56). Of its own
/// directives COLOR adds `WITH COLOR`, and NOERRQ only stops the compiler from asking whether to
/// go on after an error (BKUIUIWNSYS002, 003F003). AUTOCLOSE makes `EXIT PROGRAM` end the window
/// subsystem, which the next window statement starts again, showing the background screen and its contents
/// again (BKUIUIWNSYS004), which is not done here.
/// "PREXML" is the XML syntax of Micro Focus (BKDIDIXMLOS002, HRLHLHXMLS16), whose programs are
/// refused when they run; its examples give it WARN and O(foo.pp) (BKDIDIXMLEIDBC, BKDIDIXMLES007),
/// which no page explains.
fn preprocessor(s: &Setting, given: &[&Setting], place: Place, policy: &crate::unspecified::Policy) -> Vec<String> {
    let what = format!("the option {}", s.text);
    // PREPROCESS(BASIS), the BASIS mechanism (VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0), which the preprocessing of
    // the parser does (cobaltite-parser preprocessing/basis.rs, T0484) when it comes from outside the source: in a
    // `$SET` it cannot be, as the BASIS statement is the first line of the file (HRLHLHCOMP0D). No page names options
    // of its own.
    if s.argument().is_some_and(|a| a.eq_ignore_ascii_case("BASIS")) {
        if place != Place::Outside {
            return vec![refused(&what, "in a $SET, as the BASIS statement, which the mechanism needs, is the first line of the edit control file (HRLHLHCOMP0D; vTyNVv4vLDFqVfCDM8LkGA of Visual COBOL 12.0): PREPROCESS(BASIS) comes from outside the source")];
        }
        return given.iter().map(|p| refused(&format!("the option {} of BASIS", p.text), "as no page names options of the BASIS preprocessor (VXx5lDb2L5_aJr7hhpO9UQ)")).collect();
    }
    // CP, named after COBSQL, expands the copybooks for it, which COBSQL itself does not (cpe1742952510998 of Visual
    // COBOL 12.0); Pro*COBOL would then see what they have, which is not done here.
    if s.argument().is_some_and(|a| a.eq_ignore_ascii_case("CP")) {
        return vec![refused(&what, "as CP expands the copybooks before COBSQL and Pro*COBOL see them (cpe1742952510998), which is not done here: Pro*COBOL here never opens the copybooks of COPY")];
    }
    if !matches!(s.argument(), Some("WINDOW1" | "PREXML")) {
        return vec![refused(&what, "as only the preprocessors \"window1\" and PREXML are known")];
    }
    if !matches!(place, Place::Outside | Place::BeforeAll) {
        return vec![refused(&what, "which is only allowed before the program (HRCDRHCDIR56)")];
    }
    if s.argument() == Some("PREXML") {
        let why = "as its examples have it (BKDIDIXMLEIDBC, BKDIDIXMLES007), but no page tells what it does";
        return given.iter().map(|p| refused(&format!("the option {} of PREXML", p.text), &unsettled_why(crate::unspecified::registry().decide("UDI066", policy), why))).collect();
    }
    given
        .iter()
        .filter(|p| !(p.arguments.is_empty() && matches!(p.name.as_str(), "COLOR" | "NOERRQ" | "ERRQ")))
        .map(|p| match p.name.as_str() {
            "AUTOCLOSE" => refused(&format!("the option {} of \"window1\"", p.text), "as Cobaltite does not yet end the window subsystem at EXIT PROGRAM, which it asks for, so that the next window statement starts it again and shows the background screen and its contents again (BKUIUIWNSYS004)"),
            _ => refused(&format!("the option {} of \"window1\"", p.text), "as its pages name only COLOR, NOERRQ and AUTOCLOSE"),
        })
        .collect()
}

/// The options of a line, or what does not look like one.
pub(crate) fn settings(text: &str) -> Result<Vec<Setting>, String> {
    let chars: Vec<char> = text.chars().collect();
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
    let mut out: Vec<Setting> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        let c = chars[i];
        let is_end = || chars[i..].iter().all(|c| *c == '.' || c.is_whitespace());
        if c.is_whitespace() || c == ',' || is_end() {
            i += 1;
        } else if c == '=' && out.last().is_some_and(|s| !s.arguments.is_empty()) {
            // ADDSYN "reserved" = "word"
            i += 1;
        } else if is_name(c) || c == '/' && chars.get(i + 1).is_some_and(|&c| is_name(c)) {
            let slashed = c == '/';
            i += 1;
            while i < chars.len() && is_name(chars[i]) {
                i += 1;
            }
            let text: String = chars[start + usize::from(slashed)..i].iter().collect();
            out.push(Setting { name: text.to_uppercase(), arguments: Vec::new(), text, whole: Vec::new(), spaced: false, slashed, apostrophe: false });
        } else if let (Some(to), Some(end)) = (out.last_mut(), closing(&chars, i)) {
            let inside: String = chars[i + 1..end].iter().collect();
            i = end + 1;
            match c {
                '(' => {
                    to.arguments.extend(parts(&inside));
                    to.whole.extend(Some(inside.trim().to_uppercase()).filter(|w| !w.is_empty()));
                    to.spaced |= inside.trim().contains(char::is_whitespace);
                }
                _ => {
                    to.arguments.push(inside.trim().to_uppercase());
                    to.whole.push(inside.trim().to_uppercase());
                    to.apostrophe |= c == '\'';
                }
            }
            to.text.extend(&chars[start..i]);
        } else {
            return Err(chars[i..].iter().collect::<String>().trim_end().to_string());
        }
    }
    Ok(out)
}

/// Where what starts with the quote or parenthesis at `start` ends.
fn closing(chars: &[char], start: usize) -> Option<usize> {
    let quote = |from: usize| (from + 1..chars.len()).find(|&i| chars[i] == chars[from]);
    match chars[start] {
        '"' | '\'' => return quote(start),
        '(' => {}
        _ => return None,
    }
    let (mut depth, mut i) = (0, start);
    while i < chars.len() {
        match chars[i] {
            '(' => depth += 1,
            ')' if depth == 1 => return Some(i),
            ')' => depth -= 1,
            '"' | '\'' => i = quote(i)?,
            _ => {}
        }
        i += 1;
    }
    None
}

/// `A,B(C,D) 'x'`: what is between the commas, in upper case and without quotes.
fn parts(inside: &str) -> Vec<String> {
    let chars: Vec<char> = inside.chars().collect();
    let (mut out, mut part, mut i) = (Vec::new(), String::new(), 0);
    while i < chars.len() {
        let end = closing(&chars, i);
        match end {
            Some(end) if chars[i] == '(' => part.extend(&chars[i..=end]),
            Some(end) => part.extend(&chars[i + 1..end]),
            None if chars[i] == ',' || chars[i].is_whitespace() => out.push(std::mem::take(&mut part)),
            None => part.push(chars[i]),
        }
        i = end.unwrap_or(i) + 1;
    }
    out.push(part);
    out.retain(|p| !p.is_empty());
    out.iter().map(|p| p.to_uppercase()).collect()
}

/// The one parameter of a directive as it is written, not in upper case as `Setting::whole` has it, without the quotes or the
/// parentheses around it, or both.
fn written_parameter(s: &Setting) -> Option<String> {
    let within = |v: &str, open: char, close: char| v.trim().strip_prefix(open).and_then(|v| v.strip_suffix(close)).map(|v| v.trim().to_string());
    let value = s.text.get(s.name.len()..)?;
    within(value, '"', '"').or_else(|| within(value, '(', ')').map(|v| within(&v, '"', '"').unwrap_or(v)))
}

/// Whether the value of a directive is only blanks between quotes, which `Setting::whole` has as the empty value.
fn has_blank_value(s: &Setting) -> bool {
    let value = s.text.get(s.name.len()..).unwrap_or_default().trim();
    value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).is_some_and(|v| !v.is_empty() && v.trim().is_empty())
}

type Reader = fn(&Setting, &Rules) -> Effect;

fn by_process(family: Family) -> Reader {
    match family {
        Family::Ibm => ibm,
        // cobc 3.2 ignores the line, with a warning ("ignoring unknown directive", measured), DEFINE in it
        // too, as the reader does here (`ignoring_process_defines` of cobaltite-cobol).
        Family::GnuCobol => |_, _| Effect::None,
        Family::MicroFocus => |_: &Setting, given: &Rules| {
            unsettled(crate::unspecified::registry().decide("UDI059", &given.unspecified), "as it is not known what CBL and PROCESS do for Micro Focus")
        },
        Family::Standard => |_, _| Refused("as COBOL 85 has no CBL and PROCESS"),
    }
}

fn by_set(family: Family) -> Reader {
    match family {
        Family::GnuCobol => gnucobol,
        Family::MicroFocus => micro_focus,
        Family::Ibm | Family::Standard => |s, _| source_format(s).unwrap_or(Refused("as the compiler has no SET directive")),
    }
}

/// SOURCEFORMAT, which counts when the source is read; `None` for the other directives. Of its
/// formats, FIXED, FREE, VARIABLE and TERMINAL (HRCDRHCDIR63), TERMINAL is not read here, so it is
/// refused rather than the source being read in another format.
fn source_format(s: &Setting) -> Option<Effect> {
    if s.name.replace('-', "") != "SOURCEFORMAT" {
        return None;
    }
    let is_read = s.argument().is_some_and(|f| ["FIXED", "FREE", "VARIABLE"].iter().any(|k| f.eq_ignore_ascii_case(k)));
    Some(if is_read { Effect::None } else { Refused("as only the formats FIXED, FREE and VARIABLE are read here (HRCDRHCDIR63)") })
}

/// [MF] Whether the options of a `$SET` line, or of one from outside the source, give
/// SOURCEFORMAT"TERMINAL" (HRCDRHCDIR63), whose lines end "when a carriage-return or new-line is
/// found" (GUID-69AC447D): how its lines end is settled, so no USR001 (T0411). The format itself is
/// refused where its directive is taken ([`source_format`]).
pub fn names_terminal_format(text: &str) -> bool {
    settings(text).is_ok_and(|all| all.iter().any(|s| s.name.replace('-', "") == "SOURCEFORMAT" && s.argument().is_some_and(|f| f.eq_ignore_ascii_case("TERMINAL"))))
}

/// Whether the rules are of a dialect of Micro Focus.
pub fn is_micro_focus(rules: &Rules) -> bool {
    Family::of(rules) == Some(Family::MicroFocus)
}

/// Whether the rules are of a dialect of GnuCOBOL.
pub fn is_gnucobol(rules: &Rules) -> bool {
    Family::of(rules) == Some(Family::GnuCobol)
}

/// Why another directive is refused.
fn other(family: Family, name: &str) -> Option<&'static str> {
    match (family, name) {
        // What it checks is an error here in any case. The others had no effect with
        // cobc 3.2.
        (Family::GnuCobol, "TURN" | "PROPAGATE" | "CALL-CONVENTION" | "LEAP-SECOND" | "REF-MOD-ZERO-LENGTH") => None,
        (_, "TURN" | "PROPAGATE" | "CALL-CONVENTION" | "LEAP-SECOND" | "REF-MOD-ZERO-LENGTH" | "@OPTIONS") => Some(""),
        (_, "BASIS" | "INSERT" | "DELETE") => Some("which changes the lines of the source"),
        (_, "?") => Some("which is one of HP NonStop"),
        _ => None,
    }
}

/// The options of Enterprise COBOL which do not change what a program does here, without
/// their forms with NO: see "Compiler options" in the Programming Guide of version 6.4. They
/// are for the listing, the messages, the code which is made or how it is linked. CODEPAGE
/// is how the source is written, which is converted when it is read. What NUMPROC and INVDATA
/// do with invalid numbers is an error in any case.
const IBM_WITHOUT_EFFECT: &[&str] = &[
    "AFP", "ARCH", "AWO", "BLOCK0", "BUF", "BUFSIZE", "C", "CC", "CODEPAGE", "COMPILE", "CONDCOMP", "COPYLOC", "COPYRIGHT", "CP", "CPLC", "CPYR",
    "D", "DATA", "DBCS", "DECK", "DIAGTRUNC", "DLL", "DTR", "DU", "DUMP", "EXP", "EXPORTALL", "F", "FASTSRT", "FLAG", "FLAGSTD",
    "FSRT", "HGPR", "IC", "INITCHECK", "INL", "INLINE", "INVD", "INVDATA", "LANG", "LANGUAGE", "LC", "LINECOUNT", "LIST", "LSAC", "LSACHECK",
    "MAP", "MAXPCF", "NAME", "NC", "NUM", "NUMBER", "NUMCHECK", "NUMPROC", "OBJ", "OBJECT", "OFF", "OFFSET", "OPT", "OPTIMIZE",
    "PARMCHECK", "PC", "RENT", "RMODE", "RULES", "S", "SEQ", "SEQUENCE", "SERV", "SERVICE", "SMARTBIN", "SO", "SOURCE", "SPACE", "SQLC",
    "SQLCCSID", "STGOPT", "SUPP", "SUPPRESS", "TERM", "TERMINAL", "TEST", "THREAD", "TUNE", "VBREF", "VS", "VSAMOPENFS", "X", "XREF", "ZC", "ZD",
    "ZONECHECK", "ZONEDATA",
];

fn ibm(s: &Setting, given: &Rules) -> Effect {
    match (s.name.as_str(), s.argument()) {
        ("QUOTE" | "Q", None) => rule("run.quote", "\"quotation-mark\""),
        ("APOST", None) => rule("run.quote", "\"apostrophe\""),
        ("ARITH" | "AR", Some("COMPAT" | "C")) => rules(&[("run.arithmetic", "\"limited\""), ("run.max-digits", "18")]),
        ("ARITH" | "AR", Some("EXTEND" | "E")) => rules(&[("run.arithmetic", "\"limited-31\""), ("run.max-digits", "31")]),
        ("TRUNC", Some("STD")) => rule("run.binary", "\"picture\""),
        ("TRUNC", Some("BIN")) => rule("run.binary", "\"bytes\""),
        // The compiler takes what is faster, and the result is only certain if the
        // numbers have the digits of their pictures.
        ("TRUNC", Some("OPT")) => Effect::Rules(vec![("run.binary", "\"picture\"")], Evidence::Open),
        ("INTDATE", Some("ANSI")) => rule("run.integer-dates", "\"ansi\""),
        ("INTDATE", Some("LILIAN")) => rule("run.integer-dates", "\"lilian\""),
        ("DISPSIGN" | "DS", Some("COMPAT" | "C")) => rule("run.display-numbers", "\"as-stored\""),
        ("DISPSIGN" | "DS", Some("SEP" | "S")) => rule("run.display-numbers", "\"sign-in-front\""),
        // See ProgramNames.
        ("PGMNAME" | "PGMN", Some("COMPAT" | "CO")) => rule("run.program-names", "\"ibm-compat\""),
        ("PGMNAME" | "PGMN", Some("LONGUPPER" | "LU" | "UPPER" | "U")) => rule("run.program-names", "\"ibm-long-upper\""),
        ("PGMNAME" | "PGMN", Some("LONGMIXED" | "LM" | "MIXED" | "M")) => rule("run.program-names", "\"ibm-long-mixed\""),
        ("LP", Some("32")) => rules(&[
            ("storage.address", "4"),
            ("storage.index", "4"),
            ("storage.sync.address", "4"),
            ("storage.sync.index", "4"),
            ("storage.sync.procedure-pointer", "4"),
            ("storage.usage.FUNCTION-POINTER", "4"),
            ("storage.sync.usage.FUNCTION-POINTER", "4"),
            ("run.length-digits", "9"),
        ]),
        ("LP", Some("64")) => rules(&[
            ("storage.address", "8"),
            ("storage.index", "8"),
            ("storage.sync.address", "8"),
            ("storage.sync.index", "8"),
            ("storage.sync.procedure-pointer", "8"),
            ("storage.usage.FUNCTION-POINTER", "8"),
            ("storage.sync.usage.FUNCTION-POINTER", "8"),
            ("run.length-digits", "18"),
        ]),
        ("NSYMBOL" | "NS", Some("NATIONAL" | "NAT")) => Effect::DbcsForN(false),
        ("NSYMBOL" | "NS", Some("DBCS")) => Effect::DbcsForN(true),
        ("QUALIFY" | "QUA", Some("COMPAT" | "C")) => Effect::CompleteQualifiers(false),
        ("QUALIFY" | "QUA", Some("EXTEND" | "E")) => Effect::CompleteQualifiers(true),
        ("DYNAM" | "DYN", None) => Effect::Dynamic(true),
        ("NODYNAM" | "NODYN", None) => Effect::Dynamic(false),
        ("INITIAL", None) => Effect::Initial(true),
        ("NOINITIAL", None) => Effect::Initial(false),
        ("NOCURRENCY" | "NOCURR", None) => Effect::Currency(None),
        ("CURRENCY" | "CURR", _) => ibm_currency(s),
        ("DEFINE" | "DEF", _) if !s.arguments.is_empty() => Effect::None,
        ("VLR", Some("COMPAT" | "C")) => Effect::CheckVarying(true),
        ("VLR", Some("STANDARD" | "S")) => Effect::CheckVarying(false),
        // NOZLEN is the default, and the last one counts. ABD and MSG tell what happens when a
        // check fails, and that is an error here in any case.
        ("SSRANGE" | "SSR", _) => Effect::EmptyParts(s.arguments.iter().rev().find_map(|a| zero_lengths(a)).unwrap_or(false)),
        ("NOSSRANGE" | "NOSSR", None) => Effect::EmptyParts(false),
        ("NUMCHECK" | "NC", _) if numcheck_ends(&s.arguments).1 => unsettled(crate::unspecified::registry().decide("UDI009", &given.unspecified), NUMCHECK_BINARY),
        ("NUMCHECK" | "NC", _) if numcheck_ends(&s.arguments).0 => Refused(NUMCHECK_ZONED),
        ("ADV", None) => Effect::ControlByte(false),
        ("NOADV", None) => Effect::ControlByte(true),
        ("ZWB", None) => Effect::RemoveSigns(true),
        ("NOZWB", None) => Effect::RemoveSigns(false),
        // The integrated translator takes its options in CICS('...'), the separate one in CBL XOPTS(...), which
        // the integrated one does not accept (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 79-80, 95).
        ("CICS" | "XOPTS", _) => cics_translator(s.arguments.iter().flat_map(|a| parts(a))),
        ("SQL", _) => only(s, &["ATTACH", "FLAG", "LINECOUNT", "MARGINS", "ONEPASS", "SOURCE", "TWOPASS", "VERSION", "XREF"]),
        ("SQLIMS", _) => only(s, &[]),
        ("EXIT" | "EX" | "ADATA", _) => Refused("which cannot be in the source"),
        // "You cannot specify the MDECK option in a PROCESS (or CBL) statement" (Programming Guide of 6.4,
        // SC27-8714-03, p. 386); NOMDECK, the default, is taken as NOADATA and NOEXIT are.
        ("MDECK" | "MD", _) => Refused("which cannot be in a PROCESS or CBL statement (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 386)"),
        // NOJAVAIOP is the default (Programming Guide of 6.4, SC27-8714-03, p. 379), whose abbreviation is NOJIOP.
        ("NOJAVAIOP" | "NOJIOP", None) => Effect::None,
        // SRCFORMAT of COBOL for Linux on x86 "cannot be specified in a PROCESS (or CBL) statement", only to
        // cob2, in COBOPT or in a configuration file (SC28-3118-01, p. 284); EXTEND is the extended source
        // format, whose lines end at column 252 (SC28-3117-01, p. 45), which Cobaltite does not read.
        ("SRCFORMAT" | "SF", Some("EXTEND" | "E")) => Refused(
            "which cannot be in a PROCESS or CBL statement, only given to cob2, in COBOPT or in a configuration file \
             (COBOL for Linux on x86 1.2, SC28-3118-01, p. 284); its extended source format, whose lines end at column \
             252 (SC28-3117-01, p. 45), is not supported",
        ),
        ("SRCFORMAT" | "SF", _) => Refused(
            "which cannot be in a PROCESS or CBL statement, only given to cob2, in COBOPT or in a configuration file \
             (COBOL for Linux on x86 1.2, SC28-3118-01, p. 284)",
        ),
        ("OUTDD" | "OUT", Some("SYSOUT")) | ("WORD" | "WD", Some("CICS")) | ("XMLPARSE" | "XP", Some("XMLSS" | "X")) => Effect::None,
        ("NOADATA" | "NOCICS" | "NODEF" | "NODEFINE" | "NOEX" | "NOEXIT" | "NOMD" | "NOMDECK" | "NOSQL" | "NOSQLIMS" | "NOWD" | "NOWORD", None) => Effect::None,
        (name, _) if without_no(name, IBM_WITHOUT_EFFECT) => Effect::None,
        (
            "AR" | "ARITH" | "DEF" | "DEFINE" | "DISPSIGN" | "DS" | "INTDATE" | "JAVAIOP" | "JIOP" | "LP" | "NS" | "NSYMBOL" | "OPTFILE" | "OUT"
            | "OUTDD" | "PGMN" | "PGMNAME" | "QUA" | "QUALIFY" | "TRUNC" | "VLR" | "WD" | "WORD" | "XMLPARSE" | "XP",
            _,
        ) => Refused(""),
        _ => Effect::Unknown,
    }
}

/// Whether NUMCHECK can end the program for a zoned or packed number which is not valid, and
/// for a binary item whose number has more digits than its picture ("NUMCHECK" in the
/// Programming Guide of 6.4): with ABD, the last of ABD and MSG, if the type is given, or no
/// type of data, as then all are checked. With one other type alone it is not checked. With
/// more than one and neither the type nor its NO the manual does not tell, so it can. Neither
/// is done here (see NUMCHECK_ZONED), and MSG, which only adds a message, does nothing.
fn numcheck_ends(arguments: &[String]) -> (bool, bool) {
    let name = |a: &String| a.split('(').next().unwrap_or_default().to_string();
    let ends = arguments.iter().rev().find_map(|a| match a.as_str() {
        "ABD" => Some(true),
        "MSG" => Some(false),
        _ => None,
    });
    let types: Vec<String> = arguments.iter().map(name).filter(|n| ["ZON", "NOZON", "PAC", "NOPAC", "BIN", "NOBIN"].contains(&n.as_str())).collect();
    let checks = |kind: &str| match types.iter().rev().find(|n| *n == kind || n.strip_prefix("NO") == Some(kind)) {
        Some(n) => n == kind,
        None => types.len() != 1,
    };
    let ends = ends == Some(true);
    (ends && (checks("ZON") || checks("PAC")), ends && checks("BIN"))
}

/// Why NUMCHECK with ABD for binary items is refused: it checks binary items "that are used as sending data items"
/// with code "similar to ON SIZE ERROR", not COMP-5 ones ("NUMCHECK" in the Programming Guide of 6.4, SC27-8714-03,
/// pp. 388-392), but no page tells whether a subscript, an operand of DISPLAY or of a comparison is such an item,
/// and checks which the compiler finds at compile time are removed, "regardless of whether NUMCHECK(MSG) or
/// NUMCHECK(ABD) is in effect" (Migration Guide of 6.4, GC27-8715-03, pp. xl, 172), which ones the manuals do
/// not tell. The search is in docs/evidence/README.md.
const NUMCHECK_BINARY: &str = "as the manual does not tell which uses of binary items it checks: \"sending data items\", but not \
                               whether a subscript or an operand of DISPLAY or of a comparison is one, nor which checks the compiler \
                               removes as it finds them at compile time, with MSG or ABD (Enterprise COBOL 6.4 Programming Guide, \
                               SC27-8714-03, pp. 388-392; Migration Guide, GC27-8715-03, pp. xl, 172; see docs/evidence/README.md)";

/// Why NUMCHECK with ABD for zoned or packed numbers is refused. Such a number which is not valid ends the
/// program here too (`run.invalid-zoned = "error"` of IBM), but where its value is read, which is not where
/// NUMCHECK checks it: before each statement, for each sending item, alphanumeric ones moved to numbers with
/// ALPHNUM, and with LAX some values count as valid ("NUMCHECK" in the Programming Guide of 6.4, SC27-8714-03,
/// pp. 388-390). Nor do the manuals tell which checks the compiler removes as it finds them at compile time (see
/// NUMCHECK_BINARY).
const NUMCHECK_ZONED: &str = "as a zoned or packed number which is not valid ends the program here where its value is read, \
                              not where NUMCHECK checks it: before each statement for each sending item, with ALPHNUM and \
                              LAX as the Enterprise COBOL 6.4 Programming Guide tells (SC27-8714-03, pp. 388-390), and the \
                              manuals do not tell which checks the compiler removes as it finds them at compile time, with MSG \
                              or ABD (Migration Guide, GC27-8715-03, pp. xl, 172; see docs/evidence/README.md)";

/// [IBM] CURRENCY(literal) ("CURRENCY" in the Programming Guide of 6.4, SC27-8714-03, p. 358): "a valid COBOL
/// alphanumeric literal (optionally a hexadecimal literal) that represents a single character", delimited "with
/// either quotation marks or apostrophes", and not a figurative constant, a null-terminated, DBCS or national
/// literal. It is read from the option as written, as `arguments` are in upper case and the case of the sign
/// counts. The bytes of a hexadecimal literal are a character in the encoding of the source, as for the
/// CURRENCY SIGN clause (`currency_literal` in cobaltite-semantics). The character must not be a digit, one of
/// the letters A, B, C, D, E, G, N, P, R, S, U, V, X, Z or their lower case, the space or one of
/// * + - / , . ; ( ) " =.
fn ibm_currency(s: &Setting) -> Effect {
    const FORM: &str = "as its literal must be one alphanumeric or hexadecimal literal in quotation marks or apostrophes, \
                        not a figurative constant, a null-terminated, DBCS or national literal, which represents a single \
                        character (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
    const HEX: &str = "as the bytes of its hexadecimal literal are not one character in the encoding of the source \
                       (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
    const SIGN: &str = "as the literal must not be a digit, A, B, C, D, E, G, N, P, R, S, U, V, X, Z, the space or one of \
                        * + - / , . ; ( ) \" = (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
    let inside = s.text.split_once('(').and_then(|(_, rest)| rest.strip_suffix(')')).map(str::trim);
    let Some(inside) = inside.filter(|_| s.whole.len() == 1) else { return Refused(FORM) };
    // `'it''s'`: what is between the quotes, with a doubled quote for one.
    let quoted = |text: &str| -> Option<String> {
        let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let inner = text[1..].strip_suffix(quote)?;
        let doubled = format!("{quote}{quote}");
        let pieces: Vec<&str> = inner.split(doubled.as_str()).collect();
        (!pieces.iter().any(|p| p.contains(quote))).then(|| pieces.join(&quote.to_string()))
    };
    let hex = inside.strip_prefix(['X', 'x']).filter(|rest| rest.starts_with(['"', '\'']));
    let value = match hex {
        Some(hex) => {
            let Some(digits) = quoted(hex) else { return Refused(FORM) };
            // Only hexadecimal digits, in pairs: `from_str_radix` would also take a sign, as in X'+4'.
            if digits.len() % 2 != 0 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
                return Refused(FORM);
            }
            let bytes: Vec<u8> = (0..digits.len() / 2).map(|i| u8::from_str_radix(&digits[2 * i..2 * i + 2], 16).expect("hexadecimal digits")).collect();
            let text = cobaltite_core::util::decode_bytes(&bytes);
            if text.contains('\u{FFFD}') {
                return Refused(HEX);
            }
            text
        }
        // Without quotes (a figurative constant too), or with Z, G, N or NX before them.
        None => match quoted(inside) {
            Some(value) => value,
            None => return Refused(FORM),
        },
    };
    let mut chars = value.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if is_ibm_currency_refused(c) => Refused(SIGN),
        (Some(c), None) => Effect::Currency(Some(c)),
        _ if hex.is_some() => Refused(HEX),
        _ => Refused(FORM),
    }
}

/// [IBM] Whether the character cannot be the literal of CURRENCY ("CURRENCY" in the Programming Guide of 6.4,
/// SC27-8714-03, p. 358).
fn is_ibm_currency_refused(c: char) -> bool {
    c.is_ascii_digit() || "ABCDEGNPRSUVXZ".contains(c.to_ascii_uppercase()) || " *+-/,.;()\"=".contains(c)
}

/// [MF] Whether CURRENCY-SIGN cannot name the character, as it is a symbol of PICTURE (HRCDRHCDIR2B), by the
/// rule of the CURRENCY SIGN clause (UzGKIpm87v9hkZzljl_NVA of Visual COBOL 11.0).
fn is_picture_symbol(c: char) -> bool {
    c.is_ascii_digit() || "ABCDEGLNPRSVXZ".contains(c.to_ascii_uppercase()) || "+-,.*/;()\"=".contains(c)
}

/// Whether a suboption of SSRANGE lets reference modification have the length 0.
fn zero_lengths(suboption: &str) -> Option<bool> {
    match suboption {
        "ZLEN" => Some(true),
        "NOZLEN" => Some(false),
        _ => None,
    }
}

/// The options of the translator of CICS TS which do not change what a program does here, from "Translator options"
/// in the Application Programming Guide of CICS TS 5.3 (SC34-7401-00, pp. 86-94), with their abbreviations: the
/// listing, the messages, the line numbers, EDF, the release of COBOL which the code is made for, the CBL card and
/// the quotes of the code which the translator makes. SP and FEPI only let it take the system commands and those of
/// FEPI (pp. 88, 94), which are refused here in any case; DLI lets it take EXEC DLI (p. 87), which is executed here
/// with or without it. OPT and NOOPT are not on these pages, but on p. 15 of the CICS/MVS 2.1.2 Application
/// Programmer's Reference (SC33-0512-1, 1991): OPT makes the translator put SERVICE RELOAD statements for the EIB and
/// DFHCOMMAREA, for the optimization of the compiler, which changes nothing here.
const CICS_WITHOUT_EFFECT: &[&str] = &[
    "APOST", "CBL", "CBLCARD", "CICS", "CO2", "CO3", "COBOL2", "COBOL3", "DEBUG", "DLI", "EDF", "F", "FEPI", "FLAG", "LC", "LINECOUNT",
    "NATLANG", "NUM", "OP", "OPT", "OPTIONS", "Q", "QUOTE", "S", "SEQ", "SOURCE", "SP", "SPACE", "SPIE", "VBREF", "XREF",
];

/// The NO forms of these which the pages give.
const CICS_NO_FORMS: &[&str] = &[
    "NOCBLCARD", "NOCPSM", "NODEBUG", "NOEDF", "NOFEPI", "NONUM", "NOOPT", "NOOPTIONS", "NOP", "NOSEQ", "NOSOURCE", "NOSPIE", "NOVBREF", "NOXREF",
];

/// The options of the translator of CICS TS, in CICS('...') or XOPTS(...). LINKAGE and NOLINKAGE change where the
/// EIB and DFHCOMMAREA are, see [`Settings::cics_linkage`]; LENGTH, the default (p. 89), and NOLENGTH (p. 91) whether
/// the translator makes a length for a command which leaves out LENGTH, see [`Settings::cics_default_length`]; of more
/// than one the last counts (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 96). Those which change what
/// a program does otherwise are refused with their pages, and so are those for other languages.
fn cics_translator(words: impl Iterator<Item = String>) -> Effect {
    let (mut linkage, mut length) = (None, None);
    for word in words {
        let name = word.split('(').next().unwrap_or_default().to_string();
        match name.as_str() {
            "LINKAGE" | "LIN" => linkage = Some(true),
            "NOLINKAGE" => linkage = Some(false),
            "LENGTH" => length = Some(true),
            "NOLENGTH" => length = Some(false),
            "SYSEIB" => return Refused("as with SYSEIB the commands do not update the EIB of the program and act as with NOHANDLE, which is not done here (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 94)"),
            "EXCI" => return Refused("as the commands of the External CICS Interface, for batch programs, are not executed here (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 88)"),
            "CPSM" => return Refused("as EXEC CPSM is not executed here (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 87)"),
            _ if CICS_WITHOUT_EFFECT.contains(&name.as_str()) || CICS_NO_FORMS.contains(&name.as_str()) => {}
            _ => return Refused("as it is no option of the translator for COBOL which is taken here (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 86-94)"),
        }
    }
    Effect::CicsTranslator { linkage, length }
}

/// The options of CICSECM of Enterprise Developer 11.0 (HRCORHCPRE01), each `option=setting`: LINKAGE (or LINK)
/// =YES|NO (or Y|N) as LINKAGE and NOLINKAGE of CICS TS (HRCORHCPRE04); EXECDLI lets the preprocessor take EXEC DLI
/// (GUID-32A6B455), which is executed here with or without it; EXCI=NO is the default. HIDE and SEVERITY change only
/// the messages of the preprocessor (HRCORHCPRE03, HRCORHCPRE06): what it rejects is refused here in any case.
/// FUNCTION=ABEND|NOOP and OPTION=ABEND|NOOP|IGNORE tell what becomes of commands and options which it does not
/// support (HRCORHCPRE02, HRCORHCPRE05), see [`Settings::cics_ecm_function`] and `cics` in cobaltite-ir. EXCI=YES is
/// for programs which call CICS from outside (HRCORHCPRE07): refused.
fn cics_ecm(s: &Setting) -> Effect {
    let mut ecm = CicsEcm::default();
    for each in s.arguments.iter().flat_map(|a| a.split(',')).map(str::trim).filter(|o| !o.is_empty()) {
        let (option, setting) = each.split_once('=').map_or((each, ""), |(o, v)| (o.trim(), v.trim()));
        let is_message = |n: &str| n.len() >= 4 && n[..4].chars().all(|c| c.is_ascii_digit()) && ("1000".."2000").contains(&&n[..4]);
        match (option, setting) {
            ("LINKAGE" | "LINK", "YES" | "Y") => ecm.linkage = Some(true),
            ("LINKAGE" | "LINK", "NO" | "N") => ecm.linkage = Some(false),
            ("EXECDLI", "") | ("EXCI", "NO") => {}
            ("HIDE", n) if n.len() == 4 && is_message(n) => {}
            ("SEVERITY", n) if n.len() == 5 && is_message(n) && matches!(&n[4..], "I" | "W" | "E" | "S") => {}
            ("EXCI", "YES") => return Refused("with EXCI=YES, as the commands of the External CICS Interface, for programs which call CICS from outside, are not executed here (HRCORHCPRE07)"),
            ("FUNCTION", "ABEND") => ecm.function = Some(CicsUnsupported::Abend),
            ("FUNCTION", "NOOP") => ecm.function = Some(CicsUnsupported::Noop),
            // What OPTION governs are the options which the preprocessor does not support (HRCORHCPRE05, COBEC1213E). Those
            // which are executed here are on its pages, and those which are not are refused, also those which the pages
            // do not list at all, as no page tells whether they are not valid (COBEC1210E) or not supported: see `cics` in
            // cobaltite-ir. So it changes nothing here.
            ("OPTION", "ABEND" | "NOOP" | "IGNORE") => {}
            _ => return Refused("as its pages have no such option or setting (HRCORHCPRE01 to HRCORHCPRE07)"),
        }
    }
    Effect::CicsEcm(Some(ecm))
}

fn without_no(name: &str, all: &[&str]) -> bool {
    all.contains(&name) || name.strip_prefix("NO").is_some_and(|n| all.contains(&n))
}

/// What the options of the SQL directive of Micro Focus (OpenESQL) change in what a program gets, from
/// their pages in Visual COBOL 11.0 (HRDBRHSQLO03 and those after it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OpenEsqlOptions {
    /// CHECKSINGLETON (`Some(true)`) or NOCHECKSINGLETON: what a SELECT INTO with more than one row
    /// gives (HRDBRHSQLO0B). `None`: neither, the default.
    pub check_singleton: Option<bool>,
    /// ANSI92ENTRY (HRDBRHSQLO05).
    pub ansi92_entry: bool,
    /// CLOSE_ON_COMMIT=YES, the default: COMMIT closes the cursors which are not WITH HOLD (GUID-A6D23CA1).
    pub close_on_commit: bool,
    /// CLOSE_ON_ROLLBACK=YES, the default: ROLLBACK closes all cursors (GUID-773F494B).
    pub close_on_rollback: bool,
    /// CHECKDUPCURSOR: OPEN of an open cursor gives -19516 and 24000; NOCHECKDUPCURSOR, the default,
    /// closes it and opens it again (HRDBRHSQLO0A).
    pub check_dup_cursor: bool,
    /// ALLOWNULLCHAR: a PIC X host variable is sent whole; NOALLOWNULLCHAR, the default, cuts it at
    /// its first NUL (HRDBRHSQLO04).
    pub allow_null_char: bool,
    /// CURSORCASE: the names of cursors are told apart by case; NOCURSORCASE, the default, does not
    /// (HRDBRHSQLO0F).
    pub cursor_case: bool,
    /// PICXBINDING (GUID-B62C5427, ski1742952487030 of Visual COBOL 12.0): the spaces at the end of what a PIC X
    /// host variable sends to a database through ODBC, and its length; the answers do not tell them apart, but
    /// ALLOWNULLCHAR goes only with DEFAULT.
    #[serde(default)]
    pub picx_binding: PicxBinding,
    /// BEHAVIOR=ANSI: a cursor which is neither FOR UPDATE nor FOR READ ONLY is updatable; with OPTIMIZED and
    /// MAINFRAME, the default, it is read only (HRDBRHSQLO08, GUID-F656FCDD, GUID-0B03FC41).
    pub ansi_behavior: bool,
    /// BEHAVIOR=UNOPTIMIZED: CLOSE_ON_COMMIT and CLOSE_ON_ROLLBACK are ignored and the cursors stay open after
    /// COMMIT and ROLLBACK (GUID-A6D23CA1, GUID-773F494B); a cursor which is not declared read only is updatable
    /// and scrolls (HRDBRHSQLO08, GUID-643BE97C).
    pub unoptimized: bool,
    /// AUTOCOMMIT, also set by ESQLVERSION=2.0: each statement is committed after it (HRDBRHSQLO06,
    /// HRDBRHSQLO0K).
    pub autocommit: bool,
    /// TRANSACTION=AUTO: the same for the statements of an OpenESQL connection (GUID-89019343).
    pub transaction_auto: bool,
    /// ESQLVERSION=2.0 was given, which set AUTOCOMMIT and CURSORCASE (HRDBRHSQLO0K).
    pub esql_version_2: bool,
    /// BEHAVIOR and TARGETDB are given, after which the primitive directives may come (RHDBRHSQLO09F008).
    pub behavior_given: bool,
    pub target_given: bool,
    /// TARGETDB is DB2 or ORACLE (MSSQLSERVER is refused), which BEHAVIOR needs before it (COBES0201, GUID-34A47026).
    #[serde(default)]
    pub target_allows_behavior: bool,
    /// TARGETDB=ORACLE, with which UPD_CURSOR=DYNAMIC is an error (COBES0208, GUID-BE5DA735).
    #[serde(default)]
    pub target_oracle: bool,
    /// TARGETDB=POSTGRESQL, with which no page gives a statement prefix for DIALECT=NONE (ogr1742952786371,
    /// pul1742952785439 of Enterprise Developer 12.0).
    #[serde(default)]
    pub target_postgresql: bool,
    /// UPD_CURSOR=DYNAMIC, as long as BEHAVIOR has not set the primitive directives again.
    #[serde(default)]
    pub upd_cursor_dynamic: bool,
    /// DEF_CURSOR=UPD (`Some(true)`) or RO, instead of what BEHAVIOR has (BKDBDBESQL08F001).
    pub def_cursor_updates: Option<bool>,
    /// Whether the database cursor of RO_CURSOR and UPD_CURSOR scrolls, instead of what BEHAVIOR has:
    /// FORWARD for read only cursors, KEYSET or DYNAMIC for updatable ones (BKDBDBESQL08F004,
    /// BKDBDBESQL08F006).
    pub ro_cursor_scrolls: Option<bool>,
    pub upd_cursor_scrolls: Option<bool>,
    /// The type of database cursor which RO_CURSOR and UPD_CURSOR name, "standard ODBC types"
    /// (BKDBDBESQL08F004, BKDBDBESQL08F006), which a database through ODBC asks the driver for; `None`
    /// is what the tables of BEHAVIOR have (HRDBRHSQLO08).
    #[serde(default)]
    pub ro_cursor_type: Option<CursorType>,
    #[serde(default)]
    pub upd_cursor_type: Option<CursorType>,
    /// UPD_CONCURRENCY, "standard ODBC types" (BKDBDBESQL08F005); `None` is LOCK, the default in both tables
    /// of BEHAVIOR (HRDBRHSQLO08).
    #[serde(default)]
    pub upd_concurrency: Option<Concurrency>,
    /// DATE and DATEDELIM: how a date of the database is put into a PIC X host variable, and, with
    /// DETECTDATE, found in one which is sent (GUID-33CA5D04, GUID-E47A78EC).
    pub date: DateFormat,
    pub date_delimiter: Option<char>,
    /// TIME and TIMEDELIM, as DATE and DATEDELIM (GUID-CEFF4D8D, GUID-B051F24F).
    pub time: TimeFormat,
    pub time_delimiter: Option<char>,
    /// TSTAMPSEP: between the date and the time of a timestamp; a space by default (GUID-297498B4).
    pub timestamp_separator: char,
    /// DETECTDATE, CLIENT or PICX: a date, a time or a timestamp in a PIC X host variable which is sent is
    /// sent as ISO 8601 has it (HRDBRHSQLO0J).
    pub detect_date: bool,
    /// DETECTDATE=SERVER: as CLIENT, but only for the parameters which the database has for a date, a time or a timestamp, for which
    /// OpenESQL "Issues SQLDescribeParam calls to the DBMS" (xcz1742952523748 of Visual COBOL 12.0). With it `detect_date` is set.
    #[serde(default)]
    pub detect_by_server: bool,
    /// TESTSQLSTATE: WHENEVER goes by the class of SQLSTATE, not by SQLCODE (GUID-299C4668).
    pub test_sqlstate: bool,
    /// PICXBINARY: a PIC X host variable gets the bytes of a binary column as they are (GUID-4C913416).
    pub picx_binary: bool,
    /// GEN-HV-FROM-GROUP: a group of groups after INTO of FETCH or a singleton SELECT is its elementary items
    /// (GUID-244188B3).
    pub gen_hv_from_group: bool,
    /// INIT: the connection at the start of the program, with DB and PASS ([`SqlLogin`]) (ibk1742952485065 of Visual
    /// COBOL 12.0, HRDBRHSQLO0P). INIT=PROT and INIT=P make "exit handling code only", which rolls back when the program
    /// ends abnormally, as a run here does anyway.
    #[serde(default)]
    pub init: bool,
    /// GEN-SQLCA: the program has the SQLCA of EXEC SQL INCLUDE SQLCA without the statement (GUID-F3AFCCF2),
    /// if it declares none of SQLCA, SQLCODE and SQLSTATE itself.
    pub gen_sqlca: bool,
    /// What DESCRIBE puts as the SQLTYPE of a date, a time and a timestamp: `Some(true)` the types of
    /// characters, by DESCRIBEDTCHAR or BEHAVIOR=OPTIMIZED or MAINFRAME given, `Some(false)` the records, by
    /// DESCRIBEDTREC or another BEHAVIOR given (GUID-158F8CE2, GUID-D9FDAD96, HRDBRHESQL0C); `None` when neither
    /// is given, where the pages disagree (USQ075).
    #[serde(default)]
    pub describe_dt_char: Option<bool>,
    /// DESCRIBEDTCHAR or DESCRIBEDTREC was given, which BEHAVIOR then does not change.
    #[serde(default)]
    pub describe_dt_given: bool,
    /// DESCRIBEVARCHAR49: DESCRIBE puts the SQLTYPE of a VARCHAR host variable with level 49 items for a
    /// VARCHAR column; DESCRIBEVARCHARPICX, the default, that of PIC X (GUID-AE7E4012, GUID-56744C9F).
    #[serde(default)]
    pub describe_varchar49: bool,
}

/// A type of database cursor of OpenESQL, of RO_CURSOR and UPD_CURSOR (BKDBDBESQL08F004, BKDBDBESQL08F006) and of
/// DECLARE CURSOR (vrs1742952484075 of Visual COBOL 12.0): SCROLL is "a scroll option, other than FORWARD, that is
/// supported by the driver"; FF and IC_FH of SQL Server only go forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CursorType {
    Scroll,
    Forward,
    Dynamic,
    Keyset,
    Static,
    FastForward,
    Firehose,
}

/// The type of a value of RO_CURSOR or UPD_CURSOR, which the caller has matched.
fn cursor_type(value: &str) -> CursorType {
    match value {
        "SCROLL" => CursorType::Scroll,
        "DYNAMIC" => CursorType::Dynamic,
        "KEYSET" => CursorType::Keyset,
        "STATIC" => CursorType::Static,
        "FF" => CursorType::FastForward,
        "IC_FH" => CursorType::Firehose,
        _ => CursorType::Forward,
    }
}

impl CursorType {
    /// Whether the database cursor scrolls.
    pub fn scrolls(self) -> bool {
        matches!(self, CursorType::Scroll | CursorType::Dynamic | CursorType::Keyset | CursorType::Static)
    }
}

/// A concurrency of OpenESQL, of UPD_CONCURRENCY (BKDBDBESQL08F005) and of DECLARE CURSOR (vrs1742952484075 of
/// Visual COBOL 12.0): OPTIMISTIC "selects an optimistic concurrency mode (OPTCC or OPTCCVAL) that is supported by
/// the driver"; LOCKCC is LOCK.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Concurrency {
    Lock,
    Optimistic,
    OptCc,
    OptCcVal,
}

/// PICXBINDING of OpenESQL: how a PIC X(n) host variable goes to the DBMS (ski1742952487030 of Visual COBOL
/// 12.0, GUID-B62C5427 of 11.0).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PicxBinding {
    /// DEFAULT: without the spaces at the end, one space for one of only spaces, as fixed-length data for
    /// all DBMSs but SQL Server, which depends on the locale.
    #[default]
    Default,
    /// PAD or FIXED: with the spaces at the end, as fixed-length data.
    Pad,
    /// TRIM or VARIABLE: without the spaces at the end, one space for one of only spaces, as variable-length
    /// data.
    Trim,
    /// TRIMALL: without the spaces at the end, an empty string for one of only spaces, as variable-length data.
    TrimAll,
}

/// DATE of OpenESQL: ODBC, ISO and JIS are yyyy-mm-dd, USA mm/dd/yyyy, EUR dd.mm.yyyy (GUID-33CA5D04).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DateFormat {
    #[default]
    Iso,
    Usa,
    Eur,
}

/// TIME of OpenESQL: ODBC and JIS are hh:mm:ss, ISO and EUR hh.mm.ss, USA hh:mm AM or PM (GUID-CEFF4D8D).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TimeFormat {
    #[default]
    Odbc,
    Dots,
    Usa,
}

impl OpenEsqlOptions {
    /// Whether a cursor scrolls which is not declared SCROLL, KEYSET, DYNAMIC, STATIC or FORWARD: `updates`
    /// is whether it is FOR UPDATE, FOR READ ONLY or neither.
    pub fn cursor_scrolls(&self, updates: Option<bool>) -> bool {
        // UNOPTIMIZED: all but what is declared read only scrolls (GUID-643BE97C); whether a cursor FOR READ
        // ONLY does, no page tells, so it does not here, and a FETCH which scrolls it is refused.
        if self.unoptimized {
            return updates != Some(false);
        }
        if self.cursor_updates(updates) {
            self.upd_cursor_scrolls.unwrap_or(true)
        } else {
            self.ro_cursor_scrolls.unwrap_or(false)
        }
    }

    /// Whether a cursor is updatable: FOR UPDATE (`Some(true)`), FOR READ ONLY, or neither, which DEF_CURSOR
    /// decides, and without it BEHAVIOR: updatable with ANSI, read only with OPTIMIZED and MAINFRAME
    /// (HRDBRHSQLO08, BKDBDBESQL08F001). Not for UNOPTIMIZED.
    pub fn cursor_updates(&self, updates: Option<bool>) -> bool {
        updates.unwrap_or(self.def_cursor_updates.unwrap_or(self.ansi_behavior))
    }

    /// Whether each statement is committed after it, as long as the program does not change it with SET
    /// AUTOCOMMIT or start a transaction with BEGIN TRANSACTION (HRDBRHSQLO06, GUID-89019343).
    pub fn commits_each(&self) -> bool {
        self.autocommit || self.transaction_auto
    }
}

impl Default for OpenEsqlOptions {
    fn default() -> Self {
        OpenEsqlOptions { check_singleton: None, ansi92_entry: false, close_on_commit: true, close_on_rollback: true, check_dup_cursor: false, allow_null_char: false, cursor_case: false, picx_binding: PicxBinding::Default, ansi_behavior: false, unoptimized: false, autocommit: false, transaction_auto: false, esql_version_2: false, behavior_given: false, target_given: false, target_allows_behavior: false, target_oracle: false, target_postgresql: false, upd_cursor_dynamic: false, def_cursor_updates: None, ro_cursor_scrolls: None, upd_cursor_scrolls: None, ro_cursor_type: None, upd_cursor_type: None, upd_concurrency: None, date: DateFormat::Iso, date_delimiter: None, time: TimeFormat::Odbc, time_delimiter: None, timestamp_separator: ' ', detect_date: false, detect_by_server: false, test_sqlstate: false, picx_binary: false, gen_hv_from_group: false, gen_sqlca: false, init: false, describe_dt_char: None, describe_dt_given: false, describe_varchar49: false }
    }
}

/// An option of the SQL directive of Micro Focus which changes what a program gets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SqlOption {
    /// ERRORMAP, which `Settings::error_map` has.
    ErrorMap(String),
    CheckSingleton(Option<bool>),
    Ansi92Entry(bool),
    CloseOnCommit(bool),
    CloseOnRollback(bool),
    CheckDupCursor(bool),
    AllowNullChar(bool),
    CursorCase(bool),
    PicxBinding(PicxBinding),
    /// BEHAVIOR, ANSI or not; it sets the primitive directives to its own.
    Behavior(bool),
    /// BEHAVIOR=UNOPTIMIZED, which has no primitive directives of its own (HRDBRHSQLO08).
    Unoptimized,
    Autocommit(bool),
    TransactionAuto(bool),
    /// ESQLVERSION, 2.0 or another.
    EsqlVersion2(bool),
    /// TARGETDB with its value, or NOTARGETDB (`None`).
    TargetDb(Option<&'static str>),
    /// A primitive directive of BEHAVIOR, which comes after it and TARGETDB.
    Primitive(Primitive),
    Date(DateFormat),
    DateDelimiter(char),
    Time(TimeFormat),
    TimeDelimiter(char),
    TimestampSeparator(char),
    DetectDate(bool),
    DetectDateByServer,
    TestSqlstate(bool),
    PicxBinary(bool),
    GenHvFromGroup(bool),
    /// INIT, or (`false`) INIT=PROT, INIT=P or NOINIT, which make no connection.
    Init(bool),
    /// DB, which `Settings::sql_login` has; `None` for NODB.
    Db(Option<String>),
    /// PASS, the same; `None` for NOPASS.
    Pass(Option<String>),
    GenSqlca(bool),
    /// DESCRIBEDTCHAR (`true`) or DESCRIBEDTREC: the SQLTYPE which DESCRIBE puts for a date, a time or a
    /// timestamp (GUID-158F8CE2, GUID-D9FDAD96).
    DescribeDtChar(bool),
    /// DESCRIBEVARCHAR49 (`true`) or DESCRIBEVARCHARPICX (GUID-AE7E4012, GUID-56744C9F).
    DescribeVarchar49(bool),
    /// One which changes nothing here.
    None,
}

/// What a primitive directive of BEHAVIOR changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive {
    DefCursorUpdates(bool),
    RoCursor(CursorType),
    UpdCursor(CursorType),
    UpdConcurrency(Concurrency),
    /// Prefetching and isolation, which the answers do not tell apart.
    Other,
}

impl OpenEsqlOptions {
    fn take(&mut self, option: SqlOption) -> Result<(), &'static str> {
        match option {
            // "DB2、ORACLE、または MSSQLSERVER の TARGETDB 指令が先にないと BEHAVIOR 指令は無効です" (COBES0201).
            SqlOption::Behavior(_) | SqlOption::Unoptimized if !self.target_allows_behavior => {
                return Err("as BEHAVIOR needs TARGETDB of DB2, ORACLE or MSSQLSERVER before it (COBES0201, GUID-34A47026)");
            }
            SqlOption::Behavior(ansi) => {
                self.ansi_behavior = ansi;
                // BEHAVIOR=OPTIMIZED (and MAINFRAME, which is the same) sets DESCRIBEDTCHAR (GUID-158F8CE2); the
                // others leave DESCRIBEDTREC, the default (GUID-D9FDAD96).
                // An explicit DESCRIBEDTCHAR or DESCRIBEDTREC wins, before or after: DESCRIBEDTREC "overrides"
                // BEHAVIOR=OPTIMIZED (GUID-D9FDAD96), and only OPTIMIZED sets DESCRIBEDTCHAR.
                if !self.describe_dt_given {
                    self.describe_dt_char = Some(!ansi);
                }
                self.unoptimized = false;
                self.behavior_given = true;
                (self.def_cursor_updates, self.ro_cursor_scrolls, self.upd_cursor_scrolls) = (None, None, None);
                (self.ro_cursor_type, self.upd_cursor_type, self.upd_concurrency) = (None, None, None);
                self.upd_cursor_dynamic = false;
            }
            SqlOption::Unoptimized => {
                (self.ansi_behavior, self.unoptimized, self.behavior_given) = (false, true, true);
                if !self.describe_dt_given {
                    self.describe_dt_char = Some(false);
                }
                (self.def_cursor_updates, self.ro_cursor_scrolls, self.upd_cursor_scrolls) = (None, None, None);
                (self.ro_cursor_type, self.upd_cursor_type, self.upd_concurrency) = (None, None, None);
                self.upd_cursor_dynamic = false;
            }
            SqlOption::Autocommit(commits) => self.autocommit = commits,
            SqlOption::TransactionAuto(commits) => self.transaction_auto = commits,
            // HRDBRHSQLO0K tells what each value sets: 2.0 AUTOCOMMIT and CURSORCASE, 1.0 nothing, 3.0 only the
            // defaults of SET CONCURRENCY and SET SCROLLOPTION, 3.1 longer messages. That another value after 2.0
            // takes back what 2.0 set, or keeps it, the page does not tell.
            SqlOption::EsqlVersion2(true) => (self.autocommit, self.cursor_case, self.esql_version_2) = (true, true, true),
            SqlOption::EsqlVersion2(false) if self.esql_version_2 => {
                return Err(ESQLVERSION_TAKEN_BACK);
            }
            SqlOption::EsqlVersion2(false) => {}
            // The tables of HRDBRHSQLO08 have the primitive directives of OPTIMIZED, ANSI, MAINFRAME, CICS and JCL,
            // but not of UNOPTIMIZED, so what one of them changes then is not known.
            SqlOption::Primitive(_) if self.unoptimized => {
                return Err("as the tables of the primitive directives of BEHAVIOR (HRDBRHSQLO08) have no column for BEHAVIOR=UNOPTIMIZED");
            }
            // "TARGETDB 指令を ORACLE に指定した場合、UPD_CURSOR 指令は DYNAMIC に指定できません" (COBES0208).
            SqlOption::TargetDb(Some("ORACLE")) if self.upd_cursor_dynamic => {
                return Err("as UPD_CURSOR=DYNAMIC cannot be given with TARGETDB=ORACLE (COBES0208, GUID-BE5DA735)");
            }
            SqlOption::TargetDb(target) => {
                self.target_given = target.is_some();
                self.target_allows_behavior = matches!(target, Some("DB2" | "ORACLE"));
                self.target_oracle = target == Some("ORACLE");
                self.target_postgresql = target == Some("POSTGRESQL");
            }
            SqlOption::Primitive(Primitive::UpdCursor(CursorType::Dynamic)) if self.target_oracle && self.behavior_given => {
                return Err("as UPD_CURSOR=DYNAMIC cannot be given with TARGETDB=ORACLE (COBES0208, GUID-BE5DA735)");
            }
            SqlOption::Date(format) => self.date = format,
            SqlOption::DateDelimiter(c) => self.date_delimiter = Some(c),
            SqlOption::Time(format) => self.time = format,
            SqlOption::TimeDelimiter(c) => self.time_delimiter = Some(c),
            SqlOption::TimestampSeparator(c) => self.timestamp_separator = c,
            SqlOption::DetectDate(detects) => (self.detect_date, self.detect_by_server) = (detects, false),
            SqlOption::DetectDateByServer => (self.detect_date, self.detect_by_server) = (true, true),
            SqlOption::TestSqlstate(tests) => self.test_sqlstate = tests,
            SqlOption::PicxBinary(is) => self.picx_binary = is,
            SqlOption::GenHvFromGroup(is) => self.gen_hv_from_group = is,
            SqlOption::Init(init) => self.init = init,
            SqlOption::GenSqlca(is) => self.gen_sqlca = is,
            SqlOption::DescribeDtChar(is) => (self.describe_dt_char, self.describe_dt_given) = (Some(is), true),
            SqlOption::DescribeVarchar49(is) => self.describe_varchar49 = is,
            SqlOption::Primitive(_) if !(self.behavior_given && self.target_given) => {
                return Err("as a primitive directive of BEHAVIOR only works after BEHAVIOR and TARGETDB (RHDBRHSQLO09F008, BKDBDBESQL08F002)");
            }
            SqlOption::Primitive(p) => match p {
                Primitive::DefCursorUpdates(updates) => self.def_cursor_updates = Some(updates),
                Primitive::RoCursor(t) => (self.ro_cursor_scrolls, self.ro_cursor_type) = (Some(t.scrolls()), Some(t)),
                Primitive::UpdCursor(t) => (self.upd_cursor_scrolls, self.upd_cursor_dynamic, self.upd_cursor_type) = (Some(t.scrolls()), t == CursorType::Dynamic, Some(t)),
                Primitive::UpdConcurrency(c) => self.upd_concurrency = Some(c),
                Primitive::Other => {}
            },
            SqlOption::CheckSingleton(checks) => self.check_singleton = checks,
            SqlOption::Ansi92Entry(is) => self.ansi92_entry = is,
            SqlOption::CloseOnCommit(closes) => self.close_on_commit = closes,
            SqlOption::CloseOnRollback(closes) => self.close_on_rollback = closes,
            SqlOption::CheckDupCursor(checks) => self.check_dup_cursor = checks,
            SqlOption::AllowNullChar(allows) => self.allow_null_char = allows,
            SqlOption::CursorCase(cased) => self.cursor_case = cased,
            SqlOption::PicxBinding(b) => self.picx_binding = b,
            SqlOption::None | SqlOption::ErrorMap(_) | SqlOption::Db(_) | SqlOption::Pass(_) => {}
        }
        Ok(())
    }
}

/// [MF] Why another value of ESQLVERSION after ESQLVERSION=2.0 is refused: the point UDI010 of the registry.
const ESQLVERSION_TAKEN_BACK: &str =
    "as ESQLVERSION=2.0 before it set AUTOCOMMIT and CURSORCASE, and its page (HRDBRHSQLO0K) does not tell whether another value takes them back";

/// The SQL directive of Micro Focus, whose options are those of OpenESQL (HRDBRHSQLO03 of Visual COBOL
/// 11.0). Those which only trace, tune what is fetched or cached, pool connections or check at compile
/// time change nothing here; THREAD neither, as there is one thread. The others are refused.
fn open_esql(s: &Setting, given: &Rules) -> Effect {
    let mut options = Vec::new();
    let mut delimiters = std::collections::HashMap::new();
    for word in s.arguments.iter().flat_map(|a| parts(a)).filter(|w| !w.is_empty()) {
        let upper = word.to_ascii_uppercase();
        let (name, value) = match upper.split_once('=') {
            Some((name, value)) => (name.trim().to_string(), Some(value.trim().to_string())),
            None => (upper.clone(), None),
        };
        // OPTION=X is X, which it is only kept for (GUID-B3314EA8).
        let (name, value) = match value {
            Some(v) if name == "OPTION" && v == "OPTIMIZESPCURSORS" => {
                return Refused("with OPTION=OPTIMIZESPCURSORS, as its page (GUID-B3314EA8) only names it, and no other page has it")
            }
            Some(v)
                if name == "OPTION"
                    && ["IGNORESCHEMAERRORS", "NOIGNORESCHEMAERRORS", "SPDISPLAY", "NOSPDISPLAY", "DESCRIBEVARCHARPICX", "DESCRIBEVARCHAR49", "DESCRIBEDTREC", "DESCRIBEDTCHAR"]
                    .contains(&v.as_str()) =>
            {
                (v, None)
            }
            value => (name, value),
        };
        // Which `NAME=` of the directive as it is written this is.
        let mut nth = || {
            let seen = delimiters.entry(name.clone()).or_insert(0usize);
            *seen += 1;
            *seen
        };
        // One character, which may be a space, in its case as it is written.
        let mut delimiter = || match written_delimiter(&s.text, &name, nth()) {
            Some(c) => Ok(c),
            None => Err("with a delimiter which is not one character (GUID-E47A78EC, GUID-B051F24F, GUID-297498B4)"),
        };
        let option = match (name.as_str(), value.as_deref()) {
            ("DBMAN", Some("ODBC")) => SqlOption::None,
            ("DBMAN", Some("JDBC")) => return Refused("with DBMAN=JDBC, which is for JVM COBOL (HRDBRHSQLO0H)"),
            ("CHECKSINGLETON", None) => SqlOption::CheckSingleton(Some(true)),
            ("NOCHECKSINGLETON", None) => SqlOption::CheckSingleton(Some(false)),
            ("ANSI92ENTRY", None) => SqlOption::Ansi92Entry(true),
            ("NOANSI92ENTRY", None) => SqlOption::Ansi92Entry(false),
            ("CLOSE_ON_COMMIT", Some("YES")) => SqlOption::CloseOnCommit(true),
            ("CLOSE_ON_COMMIT", Some("NO")) => SqlOption::CloseOnCommit(false),
            ("CLOSE_ON_ROLLBACK", Some("YES")) => SqlOption::CloseOnRollback(true),
            ("CLOSE_ON_ROLLBACK", Some("NO")) => SqlOption::CloseOnRollback(false),
            ("CHECKDUPCURSOR", None) => SqlOption::CheckDupCursor(true),
            ("NOCHECKDUPCURSOR", None) => SqlOption::CheckDupCursor(false),
            ("ALLOWNULLCHAR", None) => SqlOption::AllowNullChar(true),
            ("NOALLOWNULLCHAR", None) => SqlOption::AllowNullChar(false),
            ("CURSORCASE", None) => SqlOption::CursorCase(true),
            ("NOCURSORCASE", None) => SqlOption::CursorCase(false),
            // What a PIC X host variable sends differs only in the spaces at its end, and in an empty
            // text or one space for one of only spaces, which the answers do not tell apart; that Oracle
            // keeps an empty text as NULL is what the database does (GUID-B62C5427).
            ("PICXBINDING", Some("DEFAULT")) => SqlOption::PicxBinding(PicxBinding::Default),
            ("PICXBINDING", Some("PAD" | "FIXED")) => SqlOption::PicxBinding(PicxBinding::Pad),
            ("PICXBINDING", Some("TRIM" | "VARIABLE")) => SqlOption::PicxBinding(PicxBinding::Trim),
            ("PICXBINDING", Some("TRIMALL")) => SqlOption::PicxBinding(PicxBinding::TrimAll),
            // TARGETDB only keeps or removes a FOR READ ONLY which OpenESQL itself adds, and is not in the
            // text which the answers are for (HRDBRHSQLO12).
            ("TARGETDB", Some("MSSQLSERVER")) => {
                return Refused("with TARGETDB=MSSQLSERVER, as then AUTOFETCH is on with BEHAVIOR=OPTIMIZED, the default, and its page (HRDBRHSQLO07) tells that an error of OPEN is put off to the next FETCH once only on UNIX and once without that")
            }
            ("TARGETDB", Some("PGSQL" | "PGSQLAWS")) => {
                return Refused("with TARGETDB=PGSQL or PGSQLAWS, which Visual COBOL 12.0 adds (qqt1742952490982), as the rules of OpenESQL here follow Visual COBOL 11.0 (HRDBRHSQLO12), which does not have them")
            }
            ("TARGETDB", Some(target @ ("ORACLE" | "INFORMIX" | "SYBASE" | "DB2" | "ORACLE7" | "POSTGRESQL"))) => {
                SqlOption::TargetDb(["ORACLE", "INFORMIX", "SYBASE", "DB2", "ORACLE7", "POSTGRESQL"].into_iter().find(|t| *t == target))
            }
            ("NOTARGETDB", None) => SqlOption::TargetDb(None),
            // MAINFRAME is OPTIMIZED (HRDBRHSQLO08). UNOPTIMIZED brings back what earlier products did: a cursor
            // which is not declared read only scrolls and is updatable (HRDBRHSQLO08, GUID-643BE97C), and the
            // cursors stay open after COMMIT and ROLLBACK, whatever CLOSE_ON_COMMIT and CLOSE_ON_ROLLBACK say
            // (GUID-A6D23CA1, GUID-773F494B, GUID-F83D3B45).
            ("BEHAVIOR", Some("OPTIMIZED" | "MAINFRAME")) => SqlOption::Behavior(false),
            ("BEHAVIOR", Some("ANSI")) => SqlOption::Behavior(true),
            ("BEHAVIOR", Some("UNOPTIMIZED")) => SqlOption::Unoptimized,
            ("DEF_CURSOR", Some("RO")) => SqlOption::Primitive(Primitive::DefCursorUpdates(false)),
            ("DEF_CURSOR", Some("UPD")) => SqlOption::Primitive(Primitive::DefCursorUpdates(true)),
            // FF and IC_FH of SQL Server and FORWARD only go forward (BKDBDBESQL08F004, BKDBDBESQL08F006).
            ("RO_CURSOR", Some(t @ ("SCROLL" | "FORWARD" | "DYNAMIC" | "KEYSET" | "STATIC" | "FF" | "IC_FH"))) => SqlOption::Primitive(Primitive::RoCursor(cursor_type(t))),
            ("UPD_CURSOR", Some(t @ ("SCROLL" | "FORWARD" | "DYNAMIC" | "KEYSET" | "STATIC"))) => SqlOption::Primitive(Primitive::UpdCursor(cursor_type(t))),
            // How many rows are fetched at once and the isolation: the answers have the rows (BKDBDBESQL08F002,
            // BKDBDBESQL08F003, GUID-C30B590B; ISOLATION is in the tables of HRDBRHSQLO08, with the values of
            // IC_FH_ISOLATION). The concurrency goes to a database through ODBC (BKDBDBESQL08F005).
            ("PF_RO_CURSOR" | "PF_UPD_CURSOR", Some(_)) => SqlOption::Primitive(Primitive::Other),
            ("UPD_CONCURRENCY", Some("LOCK")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::Lock)),
            ("UPD_CONCURRENCY", Some("OPTIMISTIC")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::Optimistic)),
            ("UPD_CONCURRENCY", Some("OPTCC")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::OptCc)),
            ("UPD_CONCURRENCY", Some("OPTCCVAL")) => SqlOption::Primitive(Primitive::UpdConcurrency(Concurrency::OptCcVal)),
            ("IC_FH_ISOLATION" | "ISOLATION", Some("UR" | "CR" | "RR" | "SZ")) => SqlOption::Primitive(Primitive::Other),
            // The name of the file of the map, without .emap, as it is written (GUID-E6B632EE).
            ("ERRORMAP", Some(_)) => {
                match written_value(&s.text, &name, nth()) {
                    Some(map) => SqlOption::ErrorMap(map),
                    None => return Refused("with ERRORMAP without the name of a map (GUID-E6B632EE)"),
                }
            }
            ("DATE", Some("ODBC" | "ISO" | "JIS")) => SqlOption::Date(DateFormat::Iso),
            ("DATE", Some("USA")) => SqlOption::Date(DateFormat::Usa),
            ("DATE", Some("EUR")) => SqlOption::Date(DateFormat::Eur),
            ("TIME", Some("ODBC" | "JIS")) => SqlOption::Time(TimeFormat::Odbc),
            ("TIME", Some("ISO" | "EUR")) => SqlOption::Time(TimeFormat::Dots),
            ("TIME", Some("USA")) => SqlOption::Time(TimeFormat::Usa),
            ("DATEDELIM", Some(_)) => match delimiter() { Ok(c) => SqlOption::DateDelimiter(c), Err(why) => return Refused(why) },
            ("TIMEDELIM", Some(_)) => match delimiter() { Ok(c) => SqlOption::TimeDelimiter(c), Err(why) => return Refused(why) },
            ("TSTAMPSEP", Some(_)) => match delimiter() { Ok(c) => SqlOption::TimestampSeparator(c), Err(why) => return Refused(why) },
            ("DETECTDATE", None | Some("CLIENT" | "PICX")) => SqlOption::DetectDate(true),
            ("NODETECTDATE", None) => SqlOption::DetectDate(false),
            // Only for SQLTYPE host variables, whose dates no longer depend on it since Visual COBOL 2.3.
            ("DETECTDATE", Some("SQLTYPE")) => SqlOption::DetectDate(false),
            // It asks the database which host variables are for columns of dates and times (xcz1742952523748, HRDBRHSQLO0J).
            ("DETECTDATE", Some("SERVER")) => SqlOption::DetectDateByServer,
            // It only works with TARGETDB=MSSQLSERVER, which is refused (HRDBRHSQLO07).
            ("AUTOFETCH" | "NOAUTOFETCH", None) => SqlOption::None,
            // The decimal point of the text which a number becomes for ODBC: the answers compare numbers by
            // their values (HRDBRHSQLO0I).
            ("DECDEL", Some("PERIOD" | "COMMA" | "LOCAL")) | ("NODECDEL", None) => SqlOption::None,
            // It only keeps the precompiler from taking an SQLDA as a host variable; the items of an SQLDA are
            // read as they are declared, COMP-5 or COMP (GUID-80529280).
            ("USER-SQLDA", Some("NONE" | "ANSI" | "MAINFRAME")) => SqlOption::None,
            ("NONIST", None) | ("NOODBCV3", None) => SqlOption::None,
            // They only decide whether the precompiler reports COBES0125 and COBES0112, which it may give
            // wrongly for an indicator table with a host variable which is not a table (GUID-3970CF2B,
            // GUID-5C18BD3D, HRDBRHSQLE0L).
            ("ARRAYCHECK" | "NOARRAYCHECK", None) => SqlOption::None,
            ("NIST", None) => {
                return Refused("with NIST, as its page (HRDBRHSQLO0R) tells only that OpenESQL then keeps to the NIST interpretation of ANSI 92 entry level, as does Server Express 4.0 SP2, and a search (2026-12-17) found no more in the pages of Visual COBOL 2.3 to 5.0")
            }
            ("ODBCV3", None) => {
                return Refused("with ODBCV3, as its page (HRDBRHSQLO0U) tells that SQLCODE and SQLSTATE may then differ, but not which: OpenESQL itself gives 02000, 21000 and 24000, and the page of ANSI92ENTRY (HRDBRHSQLO05) has ODBCV3 change one 24000 to 07005")
            }
            // NOAUTOCOMMIT is the default; with AUTOCOMMIT each statement is committed after it, until SET
            // AUTOCOMMIT OFF or BEGIN TRANSACTION (HRDBRHSQLO06). Whether that commit closes the cursors which are
            // open, no page tells: the run time then needs an answer for each FETCH of them.
            ("NOAUTOCOMMIT", None) => SqlOption::Autocommit(false),
            ("AUTOCOMMIT", None) => SqlOption::Autocommit(true),
            ("STMTCACHE" | "PREFETCH" | "CONNECTIONPOOL" | "ODBCTRACE" | "TRACELEVEL", Some(_)) => SqlOption::None,
            // The data source and the login of INIT, and of CHECK at compile time, as they are written (njx1742952484881,
            // kwt1742952485167 of Visual COBOL 12.0).
            ("DB", Some(_)) => SqlOption::Db(written_value(&s.text, &name, nth())),
            ("PASS", Some(_)) => SqlOption::Pass(written_value(&s.text, &name, nth())),
            ("NODB", None) => SqlOption::Db(None),
            ("NOPASS", None) => SqlOption::Pass(None),
            ("THREAD", Some("SHARE" | "ISOLATE")) => SqlOption::None,
            ("CTRACE" | "NOCTRACE" | "HSFTRACE" | "NOHSFTRACE" | "SMFTRACE" | "NOSMFTRACE" | "FIPSFLAG" | "NOFIPSFLAG" | "CHECK" | "NOCHECK", None) => {
                SqlOption::None
            }
            // SQL Server only: the statements become stored procedures at compile time, which do the same
            // (GUID-1C2B755B, GUID-ABD2838D).
            ("ACCESS" | "BIND", Some(_)) => SqlOption::None,
            // Which SELECT statements the precompiler takes, or passes on to the server as they are; the answers
            // are for the text as it is written (GUID-800C6712).
            ("ALLOWSERVERSELECT" | "NOALLOWSERVERSELECT", None) => SqlOption::None,
            ("CONCAT", Some("33")) | ("NOT", Some("172")) => SqlOption::None,
            ("CONCAT" | "NOT", Some(_)) => {
                return unsettled(crate::unspecified::registry().decide("UDI011", &given.unspecified), "with CONCAT or NOT other than the default, as their pages (HRDBRHSQLO0C, HRDBRHSQLO0S) do not tell what the character then becomes in the statement, and that of CONCAT gives 33, which is !, for |")
            }
            // What DESCRIBE puts as SQLTYPE for columns of dates, times and VARCHAR: `type` of `columns` in an
            // answer is the SQLTYPE itself (GUID-158F8CE2, GUID-D9FDAD96, GUID-AE7E4012, GUID-56744C9F).
            ("DESCRIBEDTCHAR", None) => SqlOption::DescribeDtChar(true),
            ("DESCRIBEDTREC", None) => SqlOption::DescribeDtChar(false),
            ("DESCRIBEVARCHAR49", None) => SqlOption::DescribeVarchar49(true),
            ("DESCRIBEVARCHARPICX", None) => SqlOption::DescribeVarchar49(false),
            // 1.0 and 3.0, the default, have the same defaults of SET CONCURRENCY and SET SCROLLOPTION, which only
            // 2.0 changes (HRDBRHESQL0V, HRDBRHESQL0Y); 3.1 only gives longer messages, which the answers have.
            // 2.0 also sets AUTOCOMMIT and CURSORCASE (HRDBRHSQLO0K). Its KEYSET of SET SCROLLOPTION only works
            // with BEHAVIOR=UNOPTIMIZED (HRDBRHESQL0Y), where DYNAMIC, the default otherwise, scrolls as well, and
            // its OPTCC of SET CONCURRENCY only tells how rows are locked, which the answers do not tell apart.
            ("ESQLVERSION", Some("1.0" | "3.0" | "3.1")) => SqlOption::EsqlVersion2(false),
            ("ESQLVERSION", Some("2.0")) => SqlOption::EsqlVersion2(true),
            // How the code which the precompiler makes calls, where it puts its items, and whether it makes them
            // (GUID-0891C8D3, GUID-8D21CEC7, HRDBRHSQLO0O, HRDBRHSQLO16, HRDBRHSQLO0X, GUID-5F42D98C).
            ("GEN-CC2" | "NOGEN-CC2" | "GEN-CLASS-VAR" | "NOGEN-CLASS-VAR" | "JIT" | "NOJIT" | "PRE" | "NOPRE" | "OPTPER" | "NOOPTPER", None) => SqlOption::None,
            ("IGNORE-NESTED", _) | ("NOIGNORE-NESTED" | "NOIGNORENESTED", None) => SqlOption::None,
            // A group of groups after INTO of FETCH or a singleton SELECT is its elementary items, and else the
            // error COBES0103 (GUID-244188B3).
            ("GEN-HV-FROM-GROUP", None) => SqlOption::GenHvFromGroup(true),
            ("NOGEN-HV-FROM-GROUP", None) => SqlOption::GenHvFromGroup(false),
            ("NOGEN-INIT-FLAG", None) => SqlOption::None,
            ("GEN-INIT-FLAG", None) => {
                return Refused("with GEN-INIT-FLAG, as its page (HRDBRHSQLO0N) tells neither the picture nor the values of SQL-INIT-FLAG, and no other page has it")
            }
            // The SQLCA of EXEC SQL INCLUDE SQLCA without the statement (GUID-F3AFCCF2). Where the program declares
            // SQLCA, SQLCODE or SQLSTATE itself, the lowering refuses it (see `cobaltite_semantics::open_esql`).
            ("GEN-SQLCA", None) => SqlOption::GenSqlca(true),
            ("NOGEN-SQLCA", None) => SqlOption::GenSqlca(false),
            // With CHECK, at compile time (GUID-5F8603A6).
            ("IGNORESCHEMAERRORS" | "NOIGNORESCHEMAERRORS", None) => SqlOption::None,
            // PROT only makes the code which protects the database when the program ends abnormally (HRDBRHSQLO0P):
            // what no COMMIT ended is then rolled back, with INIT=PROT or without it.
            ("NOINIT", None) | ("INIT", Some("PROT" | "P")) => SqlOption::Init(false),
            // The connection at the start; one which fails gives SQLCODE -1, "Autoconnect failure" (hqm1742952528237).
            ("INIT", None) => SqlOption::Init(true),
            // The Comments of the OpenESQL page name INIT=S and INIT=X, but they are values of the INIT of the Db2
            // preprocessor, shared and exclusive mode (pev1742952501134); the OpenESQL syntax has neither.
            ("INIT", Some("S" | "X")) => {
                return Refused("with INIT=S or INIT=X, which are values of the INIT of the Db2 preprocessor (pev1742952501134), not of OpenESQL, whose INIT takes only PROT or P (HRDBRHSQLO0P)")
            }
            ("INIT", Some(_)) => return Refused("with a value of INIT other than PROT or P (HRDBRHSQLO0P)"),
            ("JNDI" | "JNDIENC", Some(_)) => return Refused("with JNDI or JNDIENC, which are only for DBMAN=JDBC (GUID-32A34C25), which is refused"),
            // How SQL Server sends result sets, and ODBC array binding (HRDBRHSQLO17, HRDBRHSQLO0V, HRDBRHSQLO10).
            ("MARS" | "NOMARS" | "PARAMARRAY" | "NOPARAMARRAY" | "RESULTARRAY" | "NORESULTARRAY", None) => SqlOption::None,
            ("ODBCVER", Some("20")) => SqlOption::None,
            ("ODBCVER", Some("30" | "38")) => {
                return Refused("with ODBCVER=30 or 38, as its page (GUID-0D50DB78) tells that SQLCODE and SQLSTATE may then differ, but not which, as for ODBCV3, which is ODBCVER=38")
            }
            // Memory and locks (GUID-9800783A).
            ("OPTIMIZECURSORS", Some("YES")) => SqlOption::None,
            ("OPTIMIZECURSORS", Some("NO")) => {
                return Refused("with OPTIMIZECURSORS=NO, as its page (GUID-9800783A) tells only that it does what Visual COBOL did before 3.0")
            }
            ("PICXBINARY", None) => SqlOption::PicxBinary(true),
            ("NOPICXBINARY", None) => SqlOption::PicxBinary(false),
            // The names of host variables in the messages of the database, which the answers have (GUID-A06C691A).
            ("QUALFIX" | "NOQUALFIX", None) => SqlOption::None,
            // The SQL statements do not change RETURN-CODE (GUID-9EF40673).
            ("SAVE-RETURN-CODE", None) => SqlOption::None,
            ("NOSAVE-RETURN-CODE", None) => {
                return unsettled(crate::unspecified::registry().decide("UDI013", &given.unspecified), "with NOSAVE-RETURN-CODE, as its page (GUID-9EF40673) does not tell what RETURN-CODE then gets")
            }
            ("NOSPDISPLAY", None) => SqlOption::None,
            ("SPDISPLAY", None) => {
                return Refused("with SPDISPLAY, as it writes the information messages of SQL Server to the console (GUID-542FD1FD), which the answers do not have")
            }
            ("TESTSQLSTATE", None) => SqlOption::TestSqlstate(true),
            ("NOTESTSQLSTATE", None) => SqlOption::TestSqlstate(false),
            // LOCAL, the default, and AUTO, which commits each statement of an OpenESQL connection as AUTOCOMMIT
            // does, until SET AUTOCOMMIT OFF or BEGIN TRANSACTION (GUID-89019343).
            ("TRANSACTION", Some("LOCAL")) => SqlOption::TransactionAuto(false),
            ("TRANSACTION", Some("AUTO")) => SqlOption::TransactionAuto(true),
            ("TRANSACTION", Some("GLOBAL" | "MIXED")) => {
                return Refused("with TRANSACTION=GLOBAL or MIXED, as a distributed transaction manager, such as a Java application server, then manages the transactions (GUID-89019343)")
            }
            // The cursor library of ODBC does what the driver cannot; the answers have the rows and what UPDATE
            // and DELETE do (HRDBRHSQLO15).
            ("USECURLIB", Some("YES" | "NO" | "IFNEEDED")) | ("NOUSECURLIB", None) => SqlOption::None,
            // Whether PostgreSQL and MySQL take an updatable SELECT without the column which positioned UPDATE
            // and DELETE need: what the database does (GUID-DC52546D).
            ("WHERECURRENT" | "NOWHERECURRENT", None) => SqlOption::None,
            ("XAID", Some(_)) => {
                return Refused("with XAID, which uses the connection of an XAR of an Enterprise Server region for each statement (GUID-61CB4D2C), which there is not here")
            }
            _ => return Refused("with an option which OpenESQL does not have (HRDBRHSQLO03)"),
        };
        options.push(option);
    }
    Effect::OpenEsql(Some(options))
}

/// What is after the `n`th `NAME=` in a directive as it is written, up to a space, a comma or a parenthesis,
/// or in quotes.
fn written_value(text: &str, name: &str, n: usize) -> Option<String> {
    let upper = text.to_ascii_uppercase();
    let key = format!("{name}=");
    // Not DB= of TARGETDB=.
    let is_whole = |at: usize| !upper[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
    let at = upper.match_indices(&key).filter(|(at, _)| is_whole(*at)).nth(n - 1)?.0 + key.len();
    let rest = &text[at..];
    let value: String = match rest.chars().next()? {
        q @ ('\'' | '"') => rest[1..].split(q).next()?.to_string(),
        _ => rest.chars().take_while(|c| !c.is_whitespace() && !matches!(c, ',' | ')' | '\'' | '"')).collect(),
    };
    (!value.is_empty()).then_some(value)
}

/// The character after the `n`th `NAME=` in a directive as it is written, alone or in quotes.
fn written_delimiter(text: &str, name: &str, n: usize) -> Option<char> {
    let upper = text.to_ascii_uppercase();
    let key = format!("{name}=");
    let at = upper.match_indices(&key).nth(n - 1)?.0 + key.len();
    let mut chars = text[at..].chars();
    let first = chars.next()?;
    let c = match first {
        '\'' | '"' => {
            let c = chars.next()?;
            (chars.next()? == first).then_some(c)?
        }
        c => c,
    };
    chars.next().is_none_or(|a| a.is_whitespace() || a == ')' || a == ',' || a == '"' || a == '\'').then_some(c)
}

/// Suboptions of which none may be unknown: `'DEBUG,FLAG(I)'`
fn only(s: &Setting, known: &[&str]) -> Effect {
    let mut words = s.arguments.iter().flat_map(|a| parts(a));
    let is_known = |w: String| without_no(w.split('(').next().unwrap_or_default(), known);
    if words.all(is_known) { Effect::None } else { Refused("") }
}

/// Found out with cobc 3.2, see docs/dialects/compatibility/README.md: it takes any name, and those which it
/// does not know have no effect, such as TRUNC. Hyphens in a name do not matter.
fn gnucobol(s: &Setting, rules: &Rules) -> Effect {
    let measured = |all: &[(&'static str, &'static str)]| Effect::Rules(all.to_vec(), Evidence::Measured);
    match (s.name.replace('-', "").as_str(), s.argument()) {
        ("ASSIGN", Some("DYNAMIC")) => measured(&GNUCOBOL_ASSIGN_DYNAMIC),
        ("ASSIGN", Some("EXTERNAL")) => measured(&GNUCOBOL_ASSIGN_EXTERNAL),
        ("ASSIGN", _) => Refused(""),
        ("ODOSLIDE", _) => measured(&[("storage.after-variable-table", "\"moves-as-gnucobol\"")]),
        // Then there cannot be anything after such a table.
        ("NOODOSLIDE", _) if rules.storage.after_variable_table.is_none() => Effect::None,
        ("NOODOSLIDE", _) => measured(&[("storage.after-variable-table", "\"stays\"")]),
        ("COMP1", Some("FLOAT")) => measured(&[("storage.comp-1", "\"float\"")]),
        ("COMP1", Some("BINARY")) => measured(&[("storage.comp-1", "\"binary-short\"")]),
        ("COMP1", _) => Refused("which cobc 3.2 does not take"),
        // The parser does these, see Dialect::set_words in cobaltite-grammars.
        ("ADDRSV" | "ADDSYN" | "MAKESYN" | "OVERRIDE", _) => Effect::None,
        ("REMOVE", _) => Refused(GNUCOBOL_REMOVE),
        // Measured with cobc 3.2 (-C): CALLFH alone and CALLFH"EXTFH", in upper case, give the same code as
        // no CALLFH, so its own file handling; any other name, "extfh" too, is a program which each file
        // statement calls with an opcode and an FCD3 (cob_extfh_open and the like). The manual has only
        // "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module".
        ("CALLFH", _) if s.arguments.is_empty() => Effect::None,
        ("CALLFH", Some("EXTFH")) if s.text.contains("EXTFH") => Effect::None,
        ("CALLFH", _) => Refused(GNUCOBOL_CALLFH),
        _ => Effect::None,
    }
}

/// Why REMOVE is refused for GnuCOBOL: cobc 3.2 aborts for any `$SET REMOVE`, with status 127 and no message on
/// Windows (MSYS2) and with a floating point exception on Linux,
/// also with -std=mf or ibm and a word which is not reserved, so there is no program to compare with, and
/// the GnuCOBOL 3.2 manual does not describe it (only -fno-reserved=word).
const GNUCOBOL_REMOVE: &str = "with which cobc 3.2 does not compile anything: it aborts (status 127 on Windows, a floating point exception on Linux), \
                               also for a word which is not reserved, and the GnuCOBOL 3.2 manual does not describe it \
                               (it has -fno-reserved=word); see docs/evidence/README.md";
/// Why CALLFH with the name of a handler is refused for GnuCOBOL (see `gnucobol`).
const GNUCOBOL_CALLFH: &str = "with a handler other than EXTFH, as files are handled here, not by a program which each file \
                               statement calls with an FCD3 (measured with cobc 3.2; the GnuCOBOL 3.2 manual tells only \
                               \"-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module\")";

const ASSIGN_DYNAMIC: [(&str, &str); 2] = [("names.assign-to-items", "true"), ("run.files.assigned-name", "\"item-or-name\"")];
const ASSIGN_EXTERNAL: [(&str, &str); 2] = [("names.assign-to-items", "false"), ("run.files.assigned-name", "\"after-last-hyphen\"")];
/// Measured with cobc 3.2: with ASSIGN"EXTERNAL" the name in an ASSIGN clause is not made an item,
/// and with ASSIGN"DYNAMIC" it is if it is not declared.
const GNUCOBOL_ASSIGN_DYNAMIC: [(&str, &str); 3] = [ASSIGN_DYNAMIC[0], ASSIGN_DYNAMIC[1], ("names.assign-defines-items", "true")];
const GNUCOBOL_ASSIGN_EXTERNAL: [(&str, &str); 3] = [ASSIGN_EXTERNAL[0], ASSIGN_EXTERNAL[1], ("names.assign-defines-items", "false")];

/// Those of Micro Focus which can be anywhere in a source. The others only count before the first
/// program: "$SET" in the description of each.
const ANYWHERE: &[&str] = &["KEYCHECK", "NOKEYCHECK", "IDXFORMAT", "SWITCHTYPE", "APOST", "QUOTE", "CASE", "NOCASE", "ASSIGN", "INTDATE", "REMAINDER", "FLAG", "NOFLAG", "FLAGAS", "NOFLAGAS", "ZEROLENGTHFALSE", "NOZEROLENGTHFALSE", "FPROUNDING", "NOFPROUNDING", "MFCOMMENT", "NOMFCOMMENT", "ACUCOMMENT", "NOACUCOMMENT", "SAA", "NOSAA", "LOCALSOURCEFORMAT", "NOLOCALSOURCEFORMAT", "EOF1A", "NOEOF1A", "NULLESCAPE", "NONULLESCAPE", "ALPHALITCONT", "BINLIT", "LITVALSIZE", "PRESERVECASE", "NOPRESERVECASE", "SPZERO", "NOSPZERO", "PROTOTYPE"];

/// [MF] The pages in `INITIAL` with "$SET: 初期" in place of "最初の行": AUTOLOCK, BELL, CALL-RECOVERY, CHECKDIV, DATAMAP,
/// DIALECT, IBMCOMP, RECMODE, REENTRANT and DB2.
const INITIAL_EARLY: &[&str] = &["1F", "1G", "1M", "1U", "2F", "2P", "3M", "5H", "5I", "7Z"];

/// [MF] Directives whose page has "$SET: 最初の行" or "初期", Initial: only in a $SET before the first line of COBOL code
/// (HRCDRHCDIR0X, the key to the directives of Visual COBOL 11.0; lEF4ca4sYyeWktZC6C4gow of Visual COBOL 12.0), with the
/// end of the ID of that page, after HRCDRHCDIR. The names are without hyphens, as `Setting::name` is compared.
#[rustfmt::skip]
const INITIAL: &[(&str, &str)] = &[
    ("ACCEPTREFRESH", "10"), ("ACTUALPARAMS", "11"), ("ADDRSV", "12"), ("ADDSYN", "13"), ("ALIGN", "14"), ("ALPHASTART", "15"), ("ALTER", "16"),
    ("AMODE", "9E"), ("ANIM", "17"), ("ANS85", "18"), ("ARITHMETIC", "1A"), ("AUTOLOCK", "1F"), ("BELL", "1G"), ("BOUND", "1H"),
    ("BOUNDOPT", "1I"), ("BS2000", "1K"), ("BYTEMODEMOVE", "8G"), ("CALLFH", "1N"), ("CALLRECOVERY", "1M"), ("CALLSORT", "1P"), ("CHARSET", "1T"),
    ("CHECK", "8E"), ("CHECKDIV", "1U"), ("CHECKNUM", "1V"), ("CMPR2", "8K"), ("COBFSTATCONV", "1W"), ("COBOL370", "8L"), ("COMP", "1Z"),
    ("COMP5", "20"), ("COMP6", "21"), ("CONVERTRET", "25"), ("CONVSPACE", "26"), ("COPYEXT", "27"), ("CSI", "2A"), ("CURRENCYSIGN", "2B"),
    ("DATA", "9F"), ("DATAMAP", "2F"), ("DB2", "7Z"), ("DBCHECK", "2H"), ("DBCS", "2I"), ("DBSPACE", "2J"), ("DEFAULTBYTE", "2L"),
    ("DETECTLOCK", "2N"), ("DG", "2O"), ("DIALECT", "2P"), ("DOSVS", "8N"), ("DPCINSUBSCRIPT", "CG"), ("DYNAM", "8O"), ("ENTCOBOL", "9D"),
    ("FASTCALL", "30"), ("FASTLINK", "31"), ("FASTSORT", "32"), ("FCDREG", "34"), ("FILESHARE", "36"), ("FIXOPT", "38"), ("FLAGSTD", "3E"),
    ("FOLDCALLNAME", "3F"), ("HOSTCONTZERO", "CT"), ("HOSTFD", "8S"), ("IBMCOMP", "3M"), ("IBMMS", "3L"), ("ILPINVOKE", "BR"), ("ILREF", "BT"),
    ("ILTARGET", "C7"), ("ILUSING", "CJ"), ("INDD", "3O"), ("INITCALL", "3Q"), ("ISO2002", "3V"), ("JAPANESE", "8V"), ("LANGLEVEL", "4E"), ("MF", "4E"), ("MFLEVEL", "4E"),
    ("LINECOUNT", "41"), ("LINKALIAS", "0Z"), ("LINKCHECK", "42"), ("LISTPATH", "44"), ("LITLINK", "46"), ("LOCALCOUNT", "49"), ("LOCKTYPE", "4A"),
    ("MAKESYN", "4C"), ("MAPNAME", "8X"), ("MFSYNC", "83"), ("MS", "4H"), ("MVS", "8Y"), ("NATIVE", "4I"), ("NATIVEFLOATINGPOINT", "BD"),
    ("NCHAR", "4J"), ("NLS", "4L"), ("ODOOSVS", "8Z"), ("ODOSLIDE", "4N"), ("OLDINDEX", "4P"), ("OPTIONALFILE", "4W"), ("OS390", "91"),
    ("OSVS", "4Y"), ("OUTDD", "4Z"), ("OVERRIDE", "50"), ("PARAMCOUNTCHECK", "51"), ("PC1", "52"), ("PERFORMOPT", "54"), ("PERFORMTYPE", "53"),
    ("PPLITLINK", "CU"), ("PROGIDCOMMENT", "94"), ("PROTECTLINKAGE", "5A"), ("RDFPATH", "5G"), ("RECMODE", "5H"), ("RECURSECHECK", "9I"), ("REENTRANT", "5I"),
    ("REMOVE", "5L"), ("REPORTLINE", "5M"), ("REPOSITORY", "5N"), ("RESEQ", "5O"), ("RM", "5R"), ("RTNCODESIZE", "5S"), ("RWHARDPAGE", "5T"),
    ("SCHEDULER", "5U"), ("SEG", "5V"), ("SEQUENTIAL", "5X"), ("SERIAL", "5Y"), ("SHAREOUTDD", "82"), ("SIGN", "61"), ("SIGNFIXUP", "98"),
    ("SOURCETABSTOP", "CE"), ("SQL", "65"), ("SSRANGE", "6Q"), ("STICKYLINKAGE", "6S"), ("STICKYPERFORM", "6T"), ("SYMBSTART", "6W"), ("TERMPAGE", "6Y"),
    ("TRACE", "71"), ("TRUNC", "73"), ("TRUNCCALLNAME", "99"), ("TRUNCCOPY", "9A"), ("TRUNCINC", "CC"), ("VSC2", "76"), ("WRITELOCK", "7C"),
    ("XOPEN", "7E"), ("XREF", "7F"),
];

/// What DIALECT sets, as after `$SET`, from the page of each dialect, in its order (HRCDRHCDIR2P).
/// The page of MF has APOST and QUOTE, and each is told to be the default (HRCDRHCDIR19, 5E);
/// QUOTE, the later one, counts, as with the rule run.quote in rules/MF-run.toml.
const MF_DIALECTS: &[(&str, &str)] = &[
    // HRCDRHCDIRB0
    ("ANS85", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
        CHARSET"ASCII" CHECKDIV"ANSI" COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS NODBCSSOSI
        NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOFASTINIT NOFDCLEAR NOFLAG
        NOFLAGAS NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"U" IOCONV NOISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
        NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" TRUNCCALLNAME"8" NOTRUNCCOPY WARNING"3"
        NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // HRCDRHCDIRB2
    ("BS2000-OFFLOAD", r#"ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000 CALLFH CALLSORT"EXTSM"
        CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR CURRENTDATE"MMDDYY" NODBCHECK
        NODBCS NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" DPCINSUBSCRIPT NODG DYNAM ECHO NOENTCOBOL NOFASTINIT
        NOFDCLEAR FLAG"BS2000" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"0" IOCONV ISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS ODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
        NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM RTNCODETYPE"COMP5"
        RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SWITCHTYPE"2"
        SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // HRCDRHCDIRB6
    ("ISO2002", r#"ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
        CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS
        NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOFASTINIT NOFDCLEAR
        FLAG"ISO2002" NOFLAGAS NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"U" IOCONV ISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
        NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" NOTRUNCCOPY WARNING"3" NOXOPEN
        ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // HRCDRHCDIRB7, which has NOCOBSTATCONV for NOCOBFSTATCONV (HRCDRHCDIR1W)
    ("MF", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND
        NOBYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOBOL370 NOCOBFSTATCONV
        NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR COPYLIST CURRENTDATE"MMDDYY" DATE DBCHECK DBCS"3" NODBCSSOSI DBSPACE
        DEEDIT"2" DEFAULTBYTE"32" NODG NODOSVS DYNAM ECHO NOENTCOBOL FASTINIT NOFDCLEAR NOFLAG NOFLAGAS NOFLAGSTD
        NOFLAGMIG NOFOLDCALLNAME NOFOLDCOPYNAME FORM"60" NOFPROUNDING NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS
        NOIBMCOMP NOINDD INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" NOMAPNAME MF MFCOMMENT NOMS NOODOOSVS NOODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO OPTIONALFILE NOOS390 NOOSVS NOOUTDD NOPANVALET NOPC1
        PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1"
        REPORTLINE"256" RESEQ NORM RTNCODESIZE"4" NOSAA NOSEQCHK SEQUENTIAL"RECORD" SETTINGS SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" NOTRACE TRUNC"ANSI" NOTRUNCCOPY NOVSC2 WARNING"1"
        NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // GUID-04C1CFF2-F851-4315-8425-CD03165272E6
    ("ACU", r#"ACU ACUCOMMENT ACUSYNC ACUUNDERSCORE ALIGN"8 OPT" COMP1"BINARY" COMP2"DECIMAL" COMP5"1" COMP6"3" DISPLAY"CRT"
        NOFASTINIT IDENTIFIERLEN"62" LOCALSOURCEFORMAT NOMFCOMMENT MFSYNC"8" NORESEQ SIGN"ACU" TRUNC"ACU""#),
    // The dialects which set CHARSET"EBCDIC" (HRCDRHCDIRB1, B3, B5, B8 to BC of Visual COBOL 11.0, and
    // GUID-890698BF for DOSVS). Their pages have COBSTATCONV for COBFSTATCONV, as that of MF, and those of MVS
    // and OS390 DBCSOSSI for DBCSSOSI (HRCDRHCDIR1W, 2A). The pages of COBOL370 and VSC2 tell which level each
    // one sets.
    // HRCDRHCDIRBA
    ("OSVS", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"OSVS" NOCOBOL370 NOCOMS85
        COBFSTATCONV COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" NODBCHECK NODBCS
        NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"OSVS" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"OSVS" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOOSVS
        ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 OSVS OUTDD"SYSOUT 121 R" NOPANVALET
        NOPC1 PERFORMTYPE"OSVS" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS" REMAINDER"2"
        REPORTLINE"132" RESEQ NORM RTNCODESIZE"2" NOSAA SEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"LINE"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" TRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" NOVSC2 WARNING"3" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // GUID-890698BF-7D91-41D2-AFF6-356B10298198
    ("DOSVS", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"OSVS" NOCOBOL370 NOCOMS85
        COBFSTATCONV COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" NODBCHECK NODBCS
        NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG DOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"DOSVS" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"OSVS" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOOSVS
        ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET
        NOPC1 PERFORMTYPE"OSVS" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS" REMAINDER"2"
        REPORTLINE"132" RESEQ NORM RTNCODESIZE"2" NOSAA SEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"LINE"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" TRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" NOVSC2 WARNING"3" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBB
    ("VSC21", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        NOCOMS85 COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2"
        DBCSSOSI"14""15" DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOSLIDE
        NOODOOSVS NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R"
        NOPANVALET NOPC1 PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS"
        REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" VSC2"1" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBB
    ("VSC22", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        NOCOMS85 COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2"
        DBCSSOSI"14""15" DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOSLIDE
        NOODOOSVS NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R"
        NOPANVALET NOPC1 PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS"
        REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" VSC2"2" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBC
    ("VSC23", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE"
        NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS NOODOOSVS ODOSLIDE NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1
        PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"VSC23" REMAINDER"2" RESEQ NORM
        RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO
        STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCOPY"8" VSC2"3" WARNING"3"
        NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBC
    ("VSC24", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE"
        NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS NOODOOSVS ODOSLIDE NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1
        PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"VSC23" REMAINDER"2" RESEQ NORM
        RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO
        STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCOPY"8" VSC2"4" WARNING"3"
        NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB3
    ("COBOL370", r#"ADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" COBOL370"2" COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15" DBSPACE
        DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"COBOL370" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" HOSTCONTZERO
        HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80"
        MAPNAME NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE
        NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"COBOL370" NOPROGIDCOMMENT NOPROTECTLINKAGE
        QUAL QUALPROC QUOTE RDW RECMODE"COBOL370" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSEG NOSEQCHK
        SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1"
        SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE
        NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB3
    ("COBOL371", r#"ADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" COBOL370"1" COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15" DBSPACE
        DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"COBOL370" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" HOSTCONTZERO
        HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80"
        MAPNAME NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE
        NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"COBOL370" NOPROGIDCOMMENT NOPROTECTLINKAGE
        QUAL QUALPROC QUOTE RDW RECMODE"COBOL370" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSEG NOSEQCHK
        SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1"
        SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE
        NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB3
    ("COBOL372", r#"ADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" COBOL370"2" COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15" DBSPACE
        DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"COBOL370" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" HOSTCONTZERO
        HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80"
        MAPNAME NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE
        NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"COBOL370" NOPROGIDCOMMENT NOPROTECTLINKAGE
        QUAL QUALPROC QUOTE RDW RECMODE"COBOL370" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSEG NOSEQCHK
        SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1"
        SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE
        NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB5
    ("ENTCOBOL", r#"ADV ALIGN"4 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"ENTCOBOL" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"ENTCOBOL" COBFSTATCONV NOCOBOL370
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINDATA"XML" DPCINSUBSCRIPT NODYNAM ECHO ENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"ENTCOBOL" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"ENTCOBOL" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS
        IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS
        NSYMBOL"NATIONAL" ODOSLIDE NOODOOSVS NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS
        OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"ENTCOBOL" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC
        RDW RECMODE"ENTCOBOL" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD"
        SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80"
        NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" NOVSC2 WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB8
    ("MVS", r#"ADV ALIGN"4 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE"
        NOFASTINIT FDCLEAR FLAG"MVS" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME MVS NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1
        PERFORMTYPE"MVS" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"COBOL370" REMAINDER"2" RESEQ
        NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" NOSTICKYPERFORM
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8"
        TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF NOZEROSEQ ZEROLENGTHFALSE ZWB"#),
    // HRCDRHCDIRB9
    ("OS390", r#"ADV ALIGN"4 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"OS390" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"OS390" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"OS390" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"OS390" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NODYNAM NOMF NOMFCOMMENT NOMS NOMVS NOODOOSVS NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOSVS ODOSLIDE OUTDD"SYSOUT 121 R" OS390 NOPANVALET NOPC1
        PERFORMTYPE"OS390" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OS390" REMAINDER"2" RESEQ NORM
        RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO
        STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8"
        NOVSC2 WARNING"3" NOXOPEN NOXREF NOZEROSEQ ZEROLENGTHFALSE ZWB"#),
    // HRCDRHCDIRB1
    ("BS2000", r#"ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000 CALLFH CALLSORT"EXTSM"
        CANCELLBR CHARSET"EBCDIC" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR CURRENTDATE"MMDDYY" NODBCHECK
        NODBCS NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOFASTINIT
        NOFDCLEAR FLAG"BS2000" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS INFORETURN"0" IOCONV ISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT
        NOMS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF"
        NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM
        RTNCODETYPE"COMP5" RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM
        SWITCHTYPE"3" SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // Visual COBOL and Enterprise Developer have no page of them; DIALECT"SAA1" and "SAA2" set these in cyadir of
    // Server Express 1.0, 2.0 and 2.2 SP1, the same in all three.
    ("SAA1", r#"NOANS85 AREACHECK NOCOBOLDIR COMS85 COPYLBR NODATE DBCS"2" DEFAULTBYTE"0" FLAG"SAA" FLAGCD"W"
        FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" IBMCOMP NOMF NOMFCOMMENT NESTCALL ODOOSVS ODOSLIDE NOOPTIONALFILE
        RTNCODESIZE"2" SAA"1" NOSEG WARNING"3" ZEROLENGTHFALSE"#),
    ("SAA2", r#"AREACHECK NOCOBOLDIR COMS85 COPYLBR NODATE DBCS"2" DEFAULTBYTE"0" FLAG"SAA" FLAGCD"W"
        FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" IBMCOMP NOMF NOMFCOMMENT NESTCALL ODOOSVS ODOSLIDE NOOPTIONALFILE
        RTNCODESIZE"2" SAA"2" NOSEG WARNING"3" ZEROLENGTHFALSE"#),
    // GUID-FFB75D4D of Enterprise Developer and Visual COBOL 3.0 to 11.0, byc1742952256386 of 12.0: 27 directives. That of
    // 2.3 Update 1 and 2 is in MF_DIALECT_CHANGES; before 2.3 Update 1 there is no DIALECT"RM" (RM_CAME_WITH_2_3_UPDATE_1).
    // Its comments name what it does beyond this list: an internal flag for any item in GIVING or RETURNING of CALL (done
    // by the convention 1024 of the list, T0595: sjz1742952238557 ties it to that; with another convention an item which is
    // no number stays refused), LOCK MODE IS AUTOMATIC for every file, only a subset of the flags of IBMCOMP (done by `Settings::take`: RM_WORD_STORAGE,
    // T0596), and RM"ANSI" without the directives which RM"ANSI" sets when given directly (HRCDRHCDIR5R; done by
    // `Settings::take`, which takes it as only itself here). LOCK MODE is not done: DIALECT"RM" is refused by directives of this list which are refused (FILETYPE"21", whose
    // file formats no manual describes, among them), and `micro_focus_dialect_rm_by_version` fails when the list stops
    // refusing it, so that it is done or refused before DIALECT"RM" is taken (T0596 to T0599).
    ("RM", r#"ALIGN"4 FIXED" ASSIGNPRINTER"" COMP"UNPACKED" COMP1"BINARY" COMP2"DECIMAL" COMP5"1" COMP6"3" COPYSEARCH"RM"
        COPYEXT",cbl,CBL" DEFAULTCALLS"1024" DISPLAY"CRT" NOFASTINIT FILETYPE"21" FILESHARE IBMCOMP IDXFORMAT"21" NOOLDINDEX
        NOOPTIONALFILE PARAMCOUNTCHECK PERFORMTYPE"RM" RECMODE"RMCOBOL" RETRYLOCK RM"ANSI" SEQUENTIAL"RECORD" SIGN"TRAILING"
        SIGN"EBCDIC" NOTRUNC"#),
];

/// [MF] The books whose pages of the dialects (HRCDRHCDIRB0 to BC, GUID-890698BF for DOSVS) differ from those of 11.0
/// in [`MF_DIALECTS`], by the Japanese Enterprise Developer editions on amc.rocketsoftware.co.jp (T0401): 2.1 and 2.2
/// (level 16), 2.2 Update 1 (17), 2.2 Update 2 and 2.3, 2.3 Update 1 and 2.3 Update 2 (18), 3.0 and 4.0 (19), and 5.0
/// (20). Those of 6.0 to 10.0 are those of 11.0, item for item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DialectBook {
    Ed21To22,
    Ed22U1,
    Ed22U2To23,
    Ed23U1To23U2,
    Ed30,
    Ed40,
    Ed50,
}

/// [MF] The books of what DIALECT"MF" and DIALECT"ANS85" set before level 16 (T0420; docs/evidence/micro-focus.md). Two
/// kinds of book give the lists: the User's Guide (`cyadir`), in one table, and from Server Express 4.0 on the online help,
/// a page for each dialect (`rhcdirb7`, `rhcdirb0`, as HRCDRHCDIRB7 and B0 later).
/// - `Se20`: cyadir of Server Express 2.0 (level 11).
/// - `Se22`: cyadir of Server Express 2.0.11 SP1 and 2.2 SP1 (level 11), the same lists. The cyadir of 4.0 SP2, 5.0 and
///   5.1 (Japanese, amc.rocketsoftware.co.jp) repeats them, but is not followed: its MF page there still ends at level 11,
///   with the default MF"10", while the online help of the same products has level 12 and the default MF"12" (rhcdir4e).
/// - `Se40To50`: the online help of Server Express 4.0, 4.0 SP2 and 5.0 (amc `SE40`, `SE40SP2`, `SE50`) and of Net
///   Express 5.0 (supportline `nx50`, Wayback Machine, 2006), the same lists: those of `Se51` with NOAMODE, and without
///   COMP5-BYTE-ORDER"NATIVE" (MF) and DPC-IN-SUBSCRIPT (ANS85).
/// - `Se51`: the online help of Server Express 5.1 (amc `SE51`), Server Express 5.1 WrapPack 2 and Net Express 5.1
///   WrapPack 1 (docs.rocketsoftware.com) and REUZE Developer 6.0d (2009), the same lists, word for word those of
///   Enterprise Developer 2.1 (HRCDRHCDIRB0, B7; [`DialectBook::Ed21To22`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OldDialectBook {
    Se20,
    Se22,
    Se40To50,
    Se51,
}

/// [MF] DIALECT"MF" and DIALECT"ANS85" of the books before level 16 ([`OldDialectBook`]), as after `$SET`, in the order of
/// their pages, the names without hyphens; NOCOBSTATCONV of the online help is NOCOBFSTATCONV (HRCDRHCDIR1W). The lists of
/// cyadir keep what is no directive: NOAPOST (the page of APOST there has no NO form) and NODBCSOSSI.
const MF_OLD_DIALECTS: &[(OldDialectBook, &str, &str)] = {
    use OldDialectBook::*;
    &[
        // cyadir of Server Express 2.0, DIALECT
        (Se20, "MF", r#"ANS85 NOAMODE NOAPOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND NOBYTEMODEMOVE CHARSET"ASCII"
            CHECKDIV"ANSI" NOCOBFSTATCONV NOCOBOL370 NOCOMP NOCOMS85 NOCOPYLBR DBCHECK DBCS"3" NODBCSSOSI DBSPACE
            DEFAULTBYTE"32" NODG NODOSVS DYNAM NOFDCLEAR NOFLAG NOFLAGAS NOFLAGCD NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME
            NOFPROUNDING NOHOSTNUMCOMPARE NOIBMCOMP NOINDD NOMAPNAME MF"11" MFCOMMENT NOMS NATIVE"ASCII" NONESTCALL
            NOODOOSVS NOODOSLIDE OPTIONALFILE NOOSVS NOOUTDD PERFORMTYPE"MF" QUOTE NORDW RECMODE"F" REPORTLINE"256" RESEQ
            NORM RTNCODESIZE"4" NOSAA SEG SIGN"ASCII" NOSTICKYLINKAGE NOSTICKYPERFORM TERMPAGE NOTRACE TRUNC"ANSI"
            NOTRUNCCOPY NOVSC2 WARNING"1" NOXOPEN NOZEROLENGTHFALSE NOZWB"#),
        (Se20, "ANS85", r#"ALIGN"8" ALPHASTART"1" ALTER NOAMODE ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
            CHARSET"ASCII" CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS
            NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS FLAGCD"w"
            NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE
            NOIBMMS INFORETURN"U" INTLEVEL"2" IOCONV NOISO2000 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NESTCALL
            NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1
            PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ
            NORM NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI"
            NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        // cyadir of Server Express 2.0.11 SP1 and 2.2 SP1, DIALECT
        (Se22, "MF", r#"ANS85 NOAPOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND NOBYTEMODEMOVE CHARSET"ASCII" CHECKDIV"ANSI"
            NOCOBFSTATCONV NOCOBOL370 NOCOMP NOCOMS85 NOCOPYLBR DBCHECK DBCS"3" NODBCSSOSI DBSPACE DEFAULTBYTE"32" NODG
            NODOSVS DYNAM NOFDCLEAR NOFLAG NOFLAGAS NOFLAGCD NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME NOFPROUNDING
            NOHOSTNUMCOMPARE NOIBMCOMP NOINDD NOMAPNAME MF"11" MFCOMMENT NOMS NATIVE"ASCII" NONESTCALL NOODOOSVS
            NOODOSLIDE OPTIONALFILE NOOSVS NOOUTDD PERFORMTYPE"MF" QUOTE NORDW RECMODE"F" REPORTLINE"256" RESEQ NORM
            RTNCODESIZE"4" NOSAA SEG SIGN"ASCII" NOSTICKYLINKAGE NOSTICKYPERFORM TERMPAGE NOTRACE TRUNC"ANSI" NOTRUNCCOPY
            NOVSC2 WARNING"1" NOXOPEN NOZEROLENGTHFALSE NOZWB"#),
        (Se22, "ANS85", r#"ALIGN"8" ALPHASTART"1" ALTER ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII"
            CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS NODBCSOSSI NODBSPACE
            DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS FLAGCD"w" NOFLAGMIG
            FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS
            INFORETURN"U" INTLEVEL"2" IOCONV NOISO2000 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE NOOLDCOPY
            NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
            NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED"
            NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" NOTRUNCCOPY WARNING"3" NOXOPEN
            ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        // rhcdirb7 and rhcdirb0 of Server Express 4.0 SP2 (the same in 4.0, 5.0, and Net Express 5.0)
        (Se40To50, "MF", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER NOAMODE ANS85 APOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND
            NOBYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOBOL370 NOCOBFSTATCONV
            NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR COPYLIST CURRENTDATE"MMDDYY" DATE DBCHECK DBCS"3" NODBCSSOSI DBSPACE
            DEEDIT"2" DEFAULTBYTE"32" NODG NODOSVS DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS NOFLAGCD
            NOFLAGMIG NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME FORM"60" NOFPROUNDING NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS
            NOIBMCOMP NOINDD INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" NOMAPNAME MF MFCOMMENT NOMS NOODOOSVS NOODOSLIDE
            NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB OPTIONALFILE NOOS390 NOOSVS NOOUTDD
            NOPANVALET NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F"
            REMAINDER"1" REPORTLINE"256" RESEQ NORM RTNCODESIZE"4" NOSAA NOSEQCHK SEQUENTIAL"RECORD" SETTINGS
            SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" NOTRACE TRUNC"ANSI" NOTRUNCCOPY
            NOVSC2 WARNING"1" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        (Se40To50, "ANS85", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER NOAMODE ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
            CHARSET"ASCII" CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS NODBCSSOSI
            NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS FLAGCD"W"
            NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE
            NOIBMMS INFORETURN"U" INTLEVEL"2" IOCONV NOISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE
            NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF"
            NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK
            SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" NOTRUNCCOPY WARNING"3"
            NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        // rhcdirb7 and rhcdirb0 of Server Express 5.1 (the same in 5.1 WrapPack 2, Net Express 5.1 WrapPack 1 and REUZE
        // Developer 6.0d)
        (Se51, "MF", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER ANS85 APOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND NOBYTEMODEMOVE
            CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOBOL370 NOCOBFSTATCONV
            COMP5BYTEORDER"NATIVE" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR COPYLIST CURRENTDATE"MMDDYY" DATE DBCHECK DBCS"3"
            NODBCSSOSI DBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG NODOSVS DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG
            NOFLAGAS NOFLAGCD NOFLAGMIG NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME FORM"60" NOFPROUNDING NOHOSTNUMCOMPARE
            NOHOSTNUMMOVE NOIBMMS NOIBMCOMP NOINDD INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" NOMAPNAME MF MFCOMMENT NOMS
            NOODOOSVS NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB OPTIONALFILE NOOS390
            NOOSVS NOOUTDD NOPANVALET NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW
            RECMODE"F" REMAINDER"1" REPORTLINE"256" RESEQ NORM RTNCODESIZE"4" NOSAA NOSEQCHK SEQUENTIAL"RECORD" SETTINGS
            SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" NOTRACE TRUNC"ANSI" NOTRUNCCOPY
            NOVSC2 WARNING"1" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        (Se51, "ANS85", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
            CHARSET"ASCII" CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS NODBCSSOSI
            NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG
            NOFLAGAS FLAGCD"W" NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
            NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"2" IOCONV NOISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS
            NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1
            PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ
            NORM NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI"
            NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ]
};

/// [MF] What the other dialects set in cyadir of Server Express 2.0.11 SP1 and 2.2 SP1 (level 11), as after `$SET`, in the order of
/// its table, the names without hyphens. That of Server Express 2.0 has NOAMODE and NESTCALL too, in some of them. The settings refuse these
/// dialects before level 16 (see [`old_dialect_list`]); [`micro_focus_dialect_at`] gives them to the grammars. Slips of the table:
/// - NOFLAGAS"S" is kept as it is written, a NO form;
/// - NOANSI85 of VSC21 and VSC22 is NOANS85;
/// - DOSVS has OSVS after DOSVS, which would end it, as the pages from level 12 on have NOOSVS (rhcdirb4): it is left out.
///
/// SAA1 and SAA2, which only this table has, are in [`MF_DIALECTS`].
const CYADIR_DIALECTS: &[(&str, &str)] = &[
    ("BS2000", r#"ALIGN"8" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000 CALLFH
        CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR
        CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"0" NODG DYNAM ECHO
        NOEXTINDEX NOFDCLEAR FLAG"BS2000" FLAGAS"S" FLAGCD"w" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"4" IOCONV ISO2000
        NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE
        NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL
        QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SWITCHTYPE"3" SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN
        ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ("BS2000-OFFLOAD", r#"ALIGN"8" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000OFFLOAD
        CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR
        CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"0" NODG DYNAM ECHO
        NOEXTINDEX NOFDCLEAR FLAG"BS2000" FLAGAS"S" FLAGCD"w" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"4" IOCONV ISO2000
        NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE
        NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL
        QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SWITCHTYPE"2" SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN
        ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ("ISO2000", r#"ALIGN"8" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
        CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS
        NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOEXTINDEX NOFDCLEAR FLAG"ISO2000"
        NOFLAGAS FLAGCD"w" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"4" IOCONV ISO2000 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT
        NOMS NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1
        PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1"
        NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1"
        TRUNC"ANSI" NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ("VSC24", r#"APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"VSC2" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" NOTRUNC TRUNCCOPY"8" VSC2"4" WARNING"3" ZEROLENGTHFALSE ZWB"#),
    ("VSC23", r#"APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"VSC2" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" NOTRUNC TRUNCCOPY"8" VSC2"3" WARNING"3" ZEROLENGTHFALSE ZWB"#),
    ("VSC22", r#"NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMP COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"OSVS" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM NOTERMPAGE NOTRUNC TRUNCCOPY"8" VSC2"2" WARNING"3"
        ZEROLENGTHFALSE ZWB"#),
    ("VSC21", r#"NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMP COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"OSVS" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM NOTERMPAGE NOTRUNC TRUNCCOPY"8" VSC2"1" WARNING"3"
        ZEROLENGTHFALSE ZWB"#),
    ("OSVS", r#"NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"OSVS" COBFSTATCONV NOCOBOLDIR COPYEXT"CPY,CBL" COPYLBR NODBCHECK NODBCS NODBSPACE
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"OSVS" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"OSVS" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOOSVS ODOSLIDE NOOPTIONALFILE OSVS OUTDD"SYSOUT 132 L A" PERFORMTYPE"OSVS" NOQUOTE RDW RECMODE"OSVS"
        REPORTLINE"132" RTNCODESIZE"2" SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM TRACE NOTRUNC TRUNCCOPY"8"
        WARNING"3" ZWB"#),
    ("DOSVS", r#"NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"OSVS" COBFSTATCONV NOCOBOLDIR COPYEXT"CPY,CBL" COPYLBR NODBCHECK NODBCS NODBSPACE
        DEFAULTBYTE"0" DOSVS NODYNAM FDCLEAR FLAG"DOSVS" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FPROUNDING"OSVS" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF
        NOMFCOMMENT NATIVE"EBCDIC" ODOOSVS ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"OSVS"
        NOQUOTE RDW RECMODE"OSVS" REPORTLINE"132" RTNCODESIZE"2" SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM
        TRACE NOTRUNC TRUNCCOPY"8" WARNING"3" ZWB"#),
    ("COBOL370", r#"APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"COBOL370" COBFSTATCONV COBOL370"2" NOCOBOLDIR COMS85 COPYEXT"CPY,CBL" COPYLBR DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"COBOL370" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FPROUNDING"COB370" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF
        NOMFCOMMENT NATIVE"EBCDIC" ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"COB370" NOQUOTE
        RTNCODESIZE"2" NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" NOTRUNC TRUNCCOPY"8" WARNING"3" ZEROLENGTHFALSE ZWB"#),
];

/// [MF] Why DIALECT is refused up to level 10: the book of the directives of Object COBOL 4.1 (cyadir, level 10) has no
/// DIALECT, and of the levels before it no book of the directives is here; it is in those of Server Express from 1.0 on.
const DIALECT_CAME_WITH_LEVEL_11: &str = "which is no directive of level 10: the book of the directives of Object COBOL 4.1 (cyadir) has no DIALECT, which the books of Server Express have from 1.0 on, and of the levels before 10 no book of the directives is here";

/// [MF] Why MF"11" is refused with Net Express 3.0 and 3.1.
const MF_11_WITHOUT_BOOK_NE_3: &str = "as it needs EARLY-RELEASE in the books of the other products of level 11 (cyadir of Server Express 1.0 to 2.2 SP1), and no book of the directives of Net Express 3.0 or 3.1 was found which would tell whether it does here";

/// [MF] Why DIALECT"MF" and DIALECT"ANS85" are refused with Net Express 3.0 and 3.1 (level 11).
const DIALECT_WITHOUT_BOOK_NE_3: &str = "as no book of the directives of Net Express 3.0 or 3.1 was found: none in reference/micro-focus, none among the 20 books of Net Express 3.0 J and the 16 of 4.0 J listed by support/manuals.asp of amc, and none by the searches with a browser of T0435 (Yahoo! JAPAN in English, Japanese and Chinese, the Wayback Machine, archive.org, docs.rocketsoftware.com); and the books of level 11 (cyadir of Server Express 2.0 and 2.2 SP1) differ in what it sets";

/// [MF] The book of what DIALECT"MF" and DIALECT"ANS85" set before level 16 ([`OldDialectBook`]): `Ok(None)` from level
/// 16 on, `Err` with why they are refused where no page gives their lists. A level alone stands for its latest product
/// (`MF:LEVEL-11` for Server Express 2.2, `MF:LEVEL-12` for Net Express and Server Express 5.1). Levels 13 to 15 take `Se51`: no book
/// of a product of theirs names its level, but the lists of level 12 (5.1) and of level 16 (HRCDRHCDIRB0, B7 of 2.1) are
/// the same, and so are those of REUZE Developer 6.0d (2009), whose table of reserved words goes up to MF14. Net Express
/// 4.0 and Server Express 4.0 SP1, of which no list is here, take those of Server Express 4.0 and 5.0 and Net Express 5.0,
/// which are the same.
fn old_dialect_book(rules: &Rules) -> Result<Option<OldDialectBook>, &'static str> {
    use OldDialectBook::*;
    let Some(level) = level_of_micro_focus(rules) else { return Ok(None) };
    let version = rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")).unwrap_or_default().to_ascii_uppercase();
    Ok(Some(match (level, version.as_str()) {
        (16.., _) => return Ok(None),
        (13..=15, _) => Se51,
        (12, "NE-4.0" | "SX-4.0-SP1" | "SX-4.0-SP2" | "NE-5.0" | "SX-5.0") => Se40To50,
        (12, _) => Se51,
        (11, "SX-2.0") => Se20,
        (11, "NE-3.0" | "NE-3.1") => return Err(DIALECT_WITHOUT_BOOK_NE_3),
        (11, _) => Se22,
        _ => return Err(DIALECT_CAME_WITH_LEVEL_11),
    }))
}

/// [MF] What DIALECT"MF" or DIALECT"ANS85" (by its name in [`MF_DIALECTS`]) sets before level 16; `None` from level 16 on
/// and for the other dialects.
fn old_dialect_list(dialect: &str, rules: &Rules) -> Option<Result<&'static str, &'static str>> {
    if !matches!(dialect, "MF" | "ANS85") {
        return None;
    }
    match old_dialect_book(rules) {
        Ok(None) => None,
        Ok(Some(book)) => MF_OLD_DIALECTS.iter().find(|(b, d, _)| *b == book && *d == dialect).map(|(.., list)| Ok(*list)),
        Err(why) => Some(Err(why)),
    }
}

/// [MF] The book of the dialects for the product of the rules; `None` where those of 11.0 count: from level 21 on, for `MF`
/// alone, and before level 16, where DIALECT"MF" and "ANS85" follow [`MF_OLD_DIALECTS`] and the other dialects are refused for what they set. A level alone
/// stands for its latest product: `MF:LEVEL-16` for 2.2, `MF:LEVEL-18` for 2.3 Update 2, `MF:LEVEL-19` for 4.0.
fn dialect_book(rules: &Rules) -> Option<DialectBook> {
    use DialectBook::*;
    Some(match level_of_micro_focus(rules)? {
        16 => Ed21To22,
        17 => Ed22U1,
        18 if product_before(rules, "VC-2.3-U1") => Ed22U2To23,
        18 => Ed23U1To23U2,
        19 if product_before(rules, "VC-4.0") => Ed30,
        19 => Ed40,
        20 => Ed50,
        _ => return None,
    })
}

/// [MF] How the page of a dialect in an earlier book differs from that of 11.0 in [`MF_DIALECTS`]: the books, the dialects,
/// and the change, each item with `-` if only 11.0 has it and `+` if only the earlier page has it, the names without
/// hyphens. An added item takes the place of a removed one with the same name, else it comes at the end: the items which
/// come at the end (NOEXTINDEX, NOOLDSTRSUB, NOFLAGCD, FLAGCD"W", INTLEVEL, COMS85, COMP5-BYTE-ORDER, INDD, OUTDD, ...) set
/// nothing that another item of the list sets. Removing an item which the list of 11.0 here leaves out (FCDCAT) changes
/// nothing. The pages keep their slips: NONSYMBOL"NATIONAL" (ENTCOBOL, 2.2 Update 2 and 2.3) and COPYCOMMENT"7" (VSC23 and
/// VSC24, 2.2 Update 2 to 2.3 Update 2), which are no directives and refuse their dialects, as the others of those
/// dialects do in any case. DOSVS has no page in 2.1 and 2.2 (see [`DOSVS_WITHOUT_PAGE`]).
const MF_DIALECT_CHANGES: &[(&[DialectBook], &[&str], &str)] = {
    use DialectBook::*;
    const UP_TO_22U1: &[DialectBook] = &[Ed21To22, Ed22U1];
    const FROM_22U2_TO_23U2: &[DialectBook] = &[Ed22U2To23, Ed23U1To23U2];
    const ALL_2X: &[DialectBook] = &[Ed21To22, Ed22U1, Ed22U2To23, Ed23U1To23U2];
    // Of 2.1 to 2.2 Update 1 the mainframe dialects have INDD, OUTDD and STICKY-LINKAGE without a value, and lack what
    // 2.2 Update 2 added (COPYLISTCOMMENT, ERRLIST, HOSTCONTZERO, SEG, SYSPUNCH, TRUNCCALLNAME).
    const OLD_MAINFRAME: &str = r#"-COPYLISTCOMMENT"7" -ERRLIST"VERBOSE" -NOFASTINIT -FCDCAT -HOSTCONTZERO -HOSTFD -HOSTNUMCOMPARE
        -HOSTNUMMOVE -INDD"SYSIN 80 R" -OUTDD"SYSOUT 121 R" -STICKYLINKAGE"1" -SYSPUNCH"80" +NOEXTINDEX +FLAGCD"W"
        +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2" +INDD +OUTDD"#;
    &[
        // HRCDRHCDIRB7: no FASTINIT and no OPT before 3.0 (FASTINIT came with 3.0, GUID-4ADDAE29; OPT with 3.0, HRCDRHCDIR14).
        (UP_TO_22U1, &["MF"], r#"-ALIGN"8 OPT" -FASTINIT +ALIGN"8" +COMP5BYTEORDER"NATIVE" +NOEXTINDEX +NOFLAGCD +NOOLDSTRSUB"#),
        (FROM_22U2_TO_23U2, &["MF"], r#"-ALIGN"8 OPT" -FASTINIT +ALIGN"8" +NOEXTINDEX +NOFLAGCD +NOOLDSTRSUB"#),
        (&[Ed30, Ed40, Ed50], &["MF"], "+NOEXTINDEX +NOFLAGCD +NOOLDSTRSUB"),
        // HRCDRHCDIRB0: COMS85 up to 4.0, TRUNCCALLNAME"8" from 3.0.
        (ALL_2X, &["ANS85"], r#"-ALIGN"8 OPT" -NOFASTINIT -TRUNCCALLNAME"8" +ALIGN"8" +COMS85 +NOEXTINDEX +FLAGCD"W" +INTLEVEL"2" +NOOLDSTRSUB"#),
        (&[Ed30], &["ANS85"], r#"+COMS85 +NOEXTINDEX +INTLEVEL"2" +NOOLDSTRSUB"#),
        (&[Ed40], &["ANS85"], "+COMS85 +NOEXTINDEX +NOOLDSTRSUB"),
        (&[Ed50], &["ANS85"], "+NOEXTINDEX +NOOLDSTRSUB"),
        // HRCDRHCDIRB6
        (UP_TO_22U1, &["ISO2002"], r#"-ALIGN"8 OPT" -NOFASTINIT +ALIGN"8" +NOEXTINDEX +FLAGCD"W" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (FROM_22U2_TO_23U2, &["ISO2002"], r#"-ALIGN"8 OPT" -NOFASTINIT +ALIGN"8" +NOEXTINDEX +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed30], &["ISO2002"], r#"+NOEXTINDEX +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed40, Ed50], &["ISO2002"], "+NOEXTINDEX +NOOLDSTRSUB"),
        // HRCDRHCDIRB1, B2
        (ALL_2X, &["BS2000"], r#"-ALIGN"8 OPT" -NOFASTINIT -FCDCAT -INFORETURN"0" -RTNCODETYPE"COMP5" +ALIGN"8" +COMP5BYTEORDER"NATIVE"
            +NOEXTINDEX +FLAGCD"W" +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (ALL_2X, &["BS2000-OFFLOAD"], r#"-ALIGN"8 OPT" -BS2000 -NOFASTINIT -FCDCAT -INFORETURN"0" -RTNCODETYPE"COMP5" +ALIGN"8"
            +BS2000OFFLOAD +COMP5BYTEORDER"NATIVE" +NOEXTINDEX +FLAGCD"W" +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed30], &["BS2000"], r#"-INFORETURN"0" -RTNCODETYPE"COMP5" +NOEXTINDEX +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed30], &["BS2000-OFFLOAD"], r#"-BS2000 -INFORETURN"0" -RTNCODETYPE"COMP5" +BS2000OFFLOAD +NOEXTINDEX +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed40, Ed50], &["BS2000"], r#"-INFORETURN"0" +NOEXTINDEX +INFORETURN"U" +NOOLDSTRSUB"#),
        (&[Ed40, Ed50], &["BS2000-OFFLOAD"], r#"-BS2000 -INFORETURN"0" +BS2000OFFLOAD +NOEXTINDEX +INFORETURN"U" +NOOLDSTRSUB"#),
        // HRCDRHCDIRB3: RECMODE"COB370" and PERFORM-TYPE"COB370", their names before 2.3 Update 1 and 5.0 (HRCDRHCDIR5H, 53).
        (UP_TO_22U1, &["COBOL370", "COBOL371", "COBOL372"], OLD_MAINFRAME),
        (UP_TO_22U1, &["COBOL370", "COBOL371", "COBOL372"], r#"-ALIGN"8 OPT" -PERFORMTYPE"COBOL370" -RECMODE"COBOL370" -NOSEG -TRUNCCALLNAME"8"
            +ALIGN"8" +COMS85 +PERFORMTYPE"COB370" +RECMODE"COB370" +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["COBOL370", "COBOL371", "COBOL372"], r#"-ALIGN"8 OPT" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE
            -PERFORMTYPE"COBOL370" -RECMODE"COBOL370" +ALIGN"8" +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2" +PERFORMTYPE"COB370"
            +RECMODE"COB370""#),
        // HRCDRHCDIRB5: TRUNCCALLNAME"8" and HOSTFD from 2.3 Update 1.
        (UP_TO_22U1, &["ENTCOBOL"], OLD_MAINFRAME),
        (UP_TO_22U1, &["ENTCOBOL"], r#"-ALIGN"4 OPT" -DPCINDATA"XML" -NSYMBOL"NATIONAL" -NOSEG -TRUNCCALLNAME"8" +ALIGN"4"
            +COMP5BYTEORDER"NATIVE" +COMS85 +STICKYLINKAGE"2""#),
        (&[Ed22U2To23], &["ENTCOBOL"], r#"-ALIGN"4 OPT" -DPCINDATA"XML" -NOFASTINIT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE -NSYMBOL"NATIONAL"
            -TRUNCCALLNAME"8" +ALIGN"4" +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2" +NONSYMBOL"NATIONAL""#),
        (&[Ed23U1To23U2], &["ENTCOBOL"], r#"-ALIGN"4 OPT" -DPCINDATA"XML" -NOFASTINIT -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"4" +COMS85
            +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed30, Ed40], &["ENTCOBOL"], r#"-DPCINDATA"XML" -HOSTNUMCOMPARE -HOSTNUMMOVE +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed50], &["ENTCOBOL"], r#"-DPCINDATA"XML" -HOSTNUMCOMPARE -HOSTNUMMOVE +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        // HRCDRHCDIRB8, B9
        (UP_TO_22U1, &["MVS"], OLD_MAINFRAME),
        (UP_TO_22U1, &["MVS"], r#"-ALIGN"4 OPT" -RECMODE"COBOL370" -NOSEG -TRUNCCALLNAME"8" +ALIGN"4" +COMS85 +RECMODE"COB370" +STICKYLINKAGE"2""#),
        (FROM_22U2_TO_23U2, &["MVS"], r#"-ALIGN"4 OPT" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE -RECMODE"COBOL370" +ALIGN"4"
            +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2" +RECMODE"COB370""#),
        (UP_TO_22U1, &["OS390"], OLD_MAINFRAME),
        (UP_TO_22U1, &["OS390"], r#"-ALIGN"4 OPT" -NOSEG -TRUNCCALLNAME"8" +ALIGN"4" +COMP5BYTEORDER"NATIVE" +COMS85 +STICKYLINKAGE"2""#),
        (FROM_22U2_TO_23U2, &["OS390"], r#"-ALIGN"4 OPT" -ERRLIST"VERBOSE" -NOFASTINIT -FCDCAT -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"4" +COMS85
            +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed30, Ed40], &["COBOL370", "COBOL371", "COBOL372", "MVS", "OS390", "VSC23", "VSC24"], r#"-HOSTNUMCOMPARE -HOSTNUMMOVE +COMS85 +NOEXTINDEX
            +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed50], &["COBOL370", "COBOL371", "COBOL372", "MVS", "OS390", "VSC23", "VSC24"], r#"-HOSTNUMCOMPARE -HOSTNUMMOVE +NOEXTINDEX
            +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        // HRCDRHCDIRBA, BB, BC
        (UP_TO_22U1, &["OSVS"], OLD_MAINFRAME),
        (UP_TO_22U1, &["OSVS"], r#"-ALIGN"8 OPT" -SEG -TRUNCCALLNAME"8" +ALIGN"8" +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["OSVS"], r#"-ALIGN"8 OPT" -ERRLIST"VERBOSE" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"8"
            +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (UP_TO_22U1, &["VSC21", "VSC22"], OLD_MAINFRAME),
        (UP_TO_22U1, &["VSC21", "VSC22"], r#"-ALIGN"8 OPT" -NOSEG -TRUNCCALLNAME"8" +ALIGN"8" +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["VSC21", "VSC22"], r#"-ALIGN"8 OPT" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE -OUTDD"SYSOUT 121 R"
            +ALIGN"8" +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (UP_TO_22U1, &["VSC23", "VSC24"], OLD_MAINFRAME),
        (UP_TO_22U1, &["VSC23", "VSC24"], r#"-ALIGN"8 OPT" -NOSEG +ALIGN"8" +COMS85 +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["VSC23", "VSC24"], r#"-ALIGN"8 OPT" -COPYLISTCOMMENT"7" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE
            +ALIGN"8" +COMS85 +COPYCOMMENT"7" +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed30, Ed40, Ed50], &["OSVS", "VSC21", "VSC22", "DOSVS"], r#"-HOSTNUMCOMPARE -HOSTNUMMOVE +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        // GUID-890698BF: HOSTFD from 2.3 Update 1.
        (&[Ed22U1, Ed22U2To23], &["DOSVS"], r#"-ALIGN"8 OPT" -NOFASTINIT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"8" +NOEXTINDEX
            +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed23U1To23U2], &["DOSVS"], r#"-ALIGN"8 OPT" -NOFASTINIT -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"8" +NOEXTINDEX +HOSTNUMCOMPARE"2"
            +HOSTNUMMOVE"2""#),
        // GUID-FFB75D4D of 2.3 Update 1 and 2: 26 directives, ALIGN"4" for ALIGN"4 FIXED" and no NOFASTINIT (FASTINIT came
        // with 3.0, GUID-4ADDAE29). 3.0 to 5.0 have the list of 11.0 (4.0 on adds only "for native COBOL programs only").
        (&[Ed23U1To23U2], &["RM"], r#"-ALIGN"4 FIXED" -NOFASTINIT +ALIGN"4""#),
    ]
};

/// [MF] Why DIALECT"DOSVS" is refused in 2.1 and 2.2: the DIALECT page of their books (HRCDRHCDIR2P of Enterprise Developer
/// 2.1 and 2.2) links its list as HRCDRHCDIRB4, which answers 404 on amc.rocketsoftware.co.jp, and the page of DOSVS of
/// the later books (GUID-890698BF) is not there either (fetched 2026-12-25); 2.2 Update 1 has it.
const DOSVS_WITHOUT_PAGE: &str = "as the page of what it sets is not in the books of Enterprise Developer 2.1 and 2.2: their page of DIALECT (HRCDRHCDIR2P) links HRCDRHCDIRB4, which is not there, nor is GUID-890698BF, the page of DOSVS from 2.2 Update 1 on";

/// [MF] The name in [`MF_DIALECTS`] of COB370, COB371 or COB372, the names of the dialects of COBOL/370 on their page in 2.1 to
/// 2.3 Update 2 (HRCDRHCDIRB3); `None` for another dialect.
fn cob370_of_2x(dialect: &str) -> Option<&'static str> {
    ["COBOL370", "COBOL371", "COBOL372"].into_iter().find(|d| d.replacen("COBOL", "COB", 1).eq_ignore_ascii_case(dialect))
}

/// [MF] Why DIALECT"COB370", "COB371" or "COB372" is refused outside 2.1 to 2.3 Update 2, whose page of these dialects
/// names them so (HRCDRHCDIRB3).
const COB370_NAME_OF_2X: &str = "which is the name of the dialect on its page in Enterprise Developer 2.1 to 2.3 Update 2 only (HRCDRHCDIRB3): from 3.0 on that page names it COBOL370, COBOL371 or COBOL372 (HRCDRHCDIRB3 of 3.0 to 11.0), and before 2.1 the list of DIALECT has COBOL370 (cyadir of Server Express 4.0 SP2)";

/// The name of a directive of a list without the hyphens, with its parameters as they are.
fn without_hyphens(item: &str) -> String {
    match item.find(['"', '(']) {
        Some(at) => item[..at].replace('-', "") + &item[at..],
        None => item.replace('-', ""),
    }
}

/// [MF] The changes of [`MF_DIALECT_CHANGES`] for a dialect, by its name in [`MF_DIALECTS`], in a book, in their order:
/// whether each item is added (`+`) or removed (`-`), and the item. The items are separated by blanks outside quotation
/// marks.
fn dialect_changes(book: DialectBook, dialect: &str) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    for (_, _, change) in MF_DIALECT_CHANGES.iter().filter(|(books, dialects, _)| books.contains(&book) && dialects.contains(&dialect)) {
        let (mut item, mut quoted) = (String::new(), false);
        for c in change.chars().chain([' ']) {
            match c {
                '"' => {
                    quoted = !quoted;
                    item.push(c);
                }
                c if c.is_whitespace() && !quoted => {
                    if let Some(rest) = item.strip_prefix(['-', '+']) {
                        out.push((item.starts_with('+'), rest.to_string()));
                    }
                    item.clear();
                }
                c => item.push(c),
            }
        }
    }
    out
}

/// [MF] What DIALECT sets for this dialect in the book of the product of the rules: the list of 11.0 ([`MF_DIALECTS`])
/// with the changes of [`MF_DIALECT_CHANGES`]. `None` for a dialect not known.
fn micro_focus_dialect_of(dialect: &str, rules: &Rules) -> Option<&'static str> {
    let all = micro_focus_dialect(dialect)?;
    let Some(book) = dialect_book(rules) else { return Some(all) };
    let name = micro_focus_dialect_name(dialect);
    static MADE: std::sync::OnceLock<std::sync::Mutex<Vec<(DialectBook, &'static str, &'static str)>>> = std::sync::OnceLock::new();
    let mut made = MADE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some((.., list)) = made.iter().find(|(b, d, _)| *b == book && *d == name) {
        return Some(list);
    }
    let mut items: Vec<String> = settings(all).expect("the lists of DIALECT are directives").into_iter().map(|s| without_hyphens(&s.text)).collect();
    let (removed, added): (Vec<_>, Vec<_>) = dialect_changes(book, name).into_iter().partition(|(is_added, _)| !is_added);
    let name_of = |item: &str| item.split(['"', '(']).next().unwrap_or_default().to_string();
    let mut gaps = Vec::new();
    for (_, gone) in removed {
        if let Some(at) = items.iter().position(|i| *i == gone) {
            items[at].clear();
            gaps.push((name_of(&gone), at));
        }
    }
    for (_, new) in added {
        match gaps.iter().position(|(n, _)| *n == name_of(&new)) {
            Some(g) => items[gaps.remove(g).1] = new,
            None => items.push(new),
        }
    }
    items.retain(|i| !i.is_empty());
    let list: &'static str = Box::leak(items.join(" ").into_boxed_str());
    made.push((book, name, list));
    Some(list)
}

/// [MF] DIALECT"RM" before Enterprise Developer and Visual COBOL 2.3 Update 1, whose page of the dialect is the first
/// (GUID-FFB75D4D of 2.3 Update 1): the list of DIALECT has no RM in 2.1 to 2.3 (HRCDRHCDIR2P), nor in Server Express and
/// Net Express (cyadir of Server Express 2.0 and 2.2 SP1, rhcdir2p of Server Express 4.0 to 5.1 and REUZE Developer 6.0d;
/// docs/evidence/micro-focus.md, T0592).
const RM_CAME_WITH_2_3_UPDATE_1: &str = "which came with Enterprise Developer and Visual COBOL 2.3 Update 1 (GUID-FFB75D4D): the list of DIALECT of Enterprise Developer 2.1 to 2.3 has no RM (HRCDRHCDIR2P), nor have those of Server Express and Net Express";

/// [MF] What IBMCOMP is in the list of DIALECT"RM": "only the subset of flags that cause word-storage mode for binary items
/// in the same manner as RM/COBOL are set" (GUID-FFB75D4D, byc1742952256386). The page names no flags; sjz1742952238557
/// (GUID-DE0AF376) tells the result, and with DIALECT"RM" all data types behave as in RM/COBOL (ldo1742952238637), version
/// 12 (HRLHLHDRMF01):
/// - Words of 2, 4, 8 and 16 bytes for 1 to 4, 5 to 9, 10 to 18 and 19 to 30 digits (RM/COBOL Language Reference 12, p. 143;
///   User's Guide 12, p. 315).
/// - The length of BINARY (n) is not raised to the word, which IBMCOMP by itself does and "which is different from RM/COBOL
///   behavior" (sjz1742952238557).
/// - SYNCHRONIZED "follows ... RM/COBOL specifications" (the same page): even bytes (Language Reference 12, pp. 139-140).
pub const RM_WORD_STORAGE: [(&str, &str); 6] = [
    ("storage.binary.signed", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.binary.unsigned", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.comp-5.signed", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.comp-5.unsigned", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.binary.given-bytes", "true"),
    ("storage.sync.boundaries", "\"even\""),
];

/// What ACU sets (GUID-338E190E, Visual COBOL 8.0): its other effects are those of `Settings::acu`.
const ACU_SETS: &str = r#"ACUSYNC ACUCOMMENT ACUUNDERSCORE LOCALSOURCEFORMAT MFSYNC"8" ALIGN"8 OPT" COMP5"1" COMP6"3" DISPLAY"CRT"
    IDENTIFIERLEN"62" NOMFCOMMENT NORESEQ SIGN"ACU" TRUNC"ACU""#;

/// What NORM sets (HRCDRHCDIR5R).
const NORM: &str = r#"COMP-6"2" SEQUENTIAL"RECORD" TRUNC"ANSI" NOOLDINDEX OPTIONAL-FILE NORETRYLOCK ALIGN"8 OPT""#;

/// What RM and RM"ANSI" set, with the sign which they take for signed numeric items (HRCDRHCDIR5R).
const RM_SETS: &str = r#"COMP-6"1" DISPLAY"CRT" SEQUENTIAL"LINE" NOTRUNC OLDINDEX NOOPTIONAL-FILE RETRYLOCK ALIGN"2 FIXED" SIGN"TRAILING-SEPARATE""#;
const RM_ANSI_SETS: &str = r#"COMP-6"1" SEQUENTIAL"RECORD" NOTRUNC OLDINDEX NOOPTIONAL-FILE RETRYLOCK ALIGN"2 FIXED" SIGN"TRAILING""#;

/// NOANS85 and ANS85"SYNTAX" give the file statuses of ANSI'74 (HRCDRHCDIR18; fhmisc of Server Express
/// 2.0), but for the conditions which have others in ANSI'85 the manuals give these only for a missing
/// file, 9/013 (fhmisc), and 00 for 04, 05 and 07 (emfsta of Server Express 2.0); HRLHLHASTA02 and the
/// column of emfsta leave out 14 and 35 to 49. The same in fhscod, emfsta and fhfsta of Server Express
/// 4.0 SP2. What else NOANS85 changes is not described either: ALPHABETIC, the order of PERFORM and moves to groups of
/// variable length (HRCDRHCDIR18). See docs/dialects/compatibility/README.md for what was searched.
const ANS74: &str = "as the manuals give the file statuses of ANSI'74 for few of the conditions which have others in ANSI'85";

/// ISO2002 with any level (HRCDRHCDIR3V of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2
/// has no more). See docs/dialects/compatibility/README.md for what was searched.
const ISO2002: &str = "as its page names behaviours which it does not describe, as that of RETURNING of PROCEDURE DIVISION and CALL, \
    and the values which it adds to the file statuses";

/// What MS, MS"1", MS"2", IBM-MS and PC1 set (HRCDRHCDIR4H of Visual COBOL 8.0, 3L, 52). Strict mode takes their words, see
/// `WordDirectives` of cobaltite-grammars.
const MS_SETS: &str = r#"DEFAULTBYTE"0" ACCEPTREFRESH"#;

/// The name which MAPNAME makes of a program name (HRCDRHCDIR8X; cyadir of Server Express 2.0): its
/// first 8 characters, a digit at the start made a letter, 0 J and 1 to 9 A to I, and each hyphen 0.
pub fn mapped_name(name: &str) -> String {
    name.chars()
        .take(8)
        .enumerate()
        .map(|(i, c)| match c {
            '0' if i == 0 => 'J',
            '1'..='9' if i == 0 => char::from(b'A' + (c as u8 - b'1')),
            '-' => '0',
            c => c,
        })
        .collect()
}

/// [MF] Whether a directive, by its name without hyphens in upper case and its arguments, turns DBSPACE
/// on or off, also "immediately" as another directive's dependency: DBSPACE and NODBSPACE; DBCS"2",
/// SAA at any level (its page names none), VSC2"2" and "3", COBOL370 and MF above 7 set it
/// (HRCDRHCDIR2I, HRCDRHCDIR2J), and so does DBSPACE"MIXED". Up to MF"7" NODBSPACE is only the default (HRCDRHCDIR2J),
/// which counts if no directive before has turned it on or off (`is_given`). `None` if it does not change it.
pub fn dbspace_by(name: &str, arguments: &[&str], is_given: bool) -> Option<bool> {
    let level = arguments.first().and_then(|a| a.trim().parse::<u8>().ok());
    match (name, arguments.len(), level) {
        ("DBSPACE", 1, _) if is_mixed(arguments[0]) => Some(true),
        ("DBSPACE", 0, _) | ("DBCS", 1, Some(2)) | ("NCHAR" | "JAPANESE", 0, _) | ("NCHAR" | "JAPANESE", 1, Some(2)) | ("SAA", _, _) | ("VSC2", 1, Some(2 | 3)) | ("COBOL370", 0, _) => Some(true),
        ("MF" | "MFLEVEL" | "LANGLEVEL", 1, Some(n)) if n > 7 => Some(true),
        ("MF" | "MFLEVEL" | "LANGLEVEL", 1, Some(1..=7)) if !is_given => Some(false),
        ("NODBSPACE", 0, _) => Some(false),
        _ => None,
    }
}

/// [MF] The level which MF, MFLEVEL or LANGLEVEL without one is in a version of Micro Focus, as after `MF:`, and whether a page
/// tells it: 10 with the products of the levels 10 and 11 (cyadir), but for Net Express 3.0 and 3.1, whose book was not found.
/// Else that of the release, the point UDI070.
pub fn mf_alone(version: Option<&str>) -> (u8, bool) {
    let own = version.and_then(crate::micro_focus_level).and_then(|l| u8::try_from(l).ok()).unwrap_or(24);
    let has_book = !version.is_some_and(|v| v.eq_ignore_ascii_case("NE-3.0") || v.eq_ignore_ascii_case("NE-3.1"));
    match own {
        10 | 11 if has_book => (10, true),
        _ => (own, false),
    }
}

/// [MF] What MF, MFLEVEL or LANGLEVEL without a level does to DBSPACE, as [`dbspace_by`]: what its level does ([`mf_alone`]);
/// where no page tells the level, only if that changes DBSPACE, which `is_on` tells.
pub fn dbspace_by_mf_alone(version: Option<&str>, is_on: bool, is_given: bool) -> Option<bool> {
    let (level, is_told) = mf_alone(version);
    dbspace_by("MF", &[&level.to_string()], is_given).filter(|&on| is_told || on != is_on)
}

/// [MF] Whether the value of DBSPACE is MIXED (HRCDRHCDIR2J), with or without its quotes.
fn is_mixed(value: &str) -> bool {
    value.trim().trim_matches(['"', '\'']).eq_ignore_ascii_case("MIXED")
}

/// The directives which DIALECT sets for this dialect of Micro Focus, as after `$SET`, if they are
/// known, by the pages of Visual COBOL 11.0; see [`MF_DIALECTS`]. Those of the product of the rules are in
/// `micro_focus_dialect_of`, and those which the grammars read in [`micro_focus_dialect_at`].
fn micro_focus_dialect(dialect: &str) -> Option<&'static str> {
    // DIALECT"MF" is called DIALECT"ROCKET" since Visual COBOL 11.0, and both work ("What was new
    // in 11.0", page 28 of the Cumulative Changes of 12.0). So are the other values below.
    let dialect = if dialect.eq_ignore_ascii_case("ROCKET") { "MF" } else { dialect };
    MF_DIALECTS.iter().find(|(d, _)| d.eq_ignore_ascii_case(dialect)).map(|(_, directives)| *directives)
}

/// The directives which DIALECT sets for this dialect in the version of Micro Focus, a level or a product as after `MF:`,
/// `None` for the latest; for what the grammars do with them (reserved words, FLAG, the format, COPY). Whether the
/// dialect can be used there is told by the settings. Before level 16:
/// - MF and ANS85 by the book of the product ([`MF_OLD_DIALECTS`]); that of Server Express 2.2 where there is none;
/// - the others by cyadir at level 11 ([`CYADIR_DIALECTS`]), and from level 12 on by the pages of Enterprise Developer 2.1,
///   whose directives for the grammars are those of REUZE Developer 6.0d (rhcdirb0 to bc), word for word.
pub fn micro_focus_dialect_at(dialect: &str, version: Option<&str>) -> Option<&'static str> {
    let of = |syntax: &str| Rules::of(crate::Dialect::MicroFocus).with_syntax(syntax);
    let rules = version.map_or_else(|| Rules::of(crate::Dialect::MicroFocus), |v| of(&format!("MF:{v}")));
    let dialect = match cob370_of_2x(dialect) {
        Some(name) if dialect_book(&rules).is_some_and(|b| b <= DialectBook::Ed23U1To23U2) => name,
        _ => dialect,
    };
    let dialect = match dialect.to_ascii_uppercase().as_str() {
        "ROCKET" => "MF".to_string(),
        "BS2000OFFLOAD" => "BS2000-OFFLOAD".to_string(),
        name => name.to_string(),
    };
    let book = match old_dialect_book(&rules) {
        Ok(None) => return micro_focus_dialect_of(&dialect, &rules),
        Ok(Some(book)) => book,
        Err(_) => OldDialectBook::Se22,
    };
    if let Some((.., list)) = MF_OLD_DIALECTS.iter().find(|(b, d, _)| *b == book && *d == dialect) {
        return Some(list);
    }
    let of_cyadir = CYADIR_DIALECTS.iter().find(|(d, _)| *d == dialect).filter(|_| matches!(book, OldDialectBook::Se20 | OldDialectBook::Se22));
    match of_cyadir {
        Some((_, list)) => Some(list),
        None => micro_focus_dialect_of(&dialect, &of("MF:LEVEL-16")),
    }
}

/// The name in [`MF_DIALECTS`] of a dialect which [`micro_focus_dialect`] knows.
fn micro_focus_dialect_name(dialect: &str) -> &'static str {
    let dialect = if dialect.eq_ignore_ascii_case("ROCKET") { "MF" } else { dialect };
    MF_DIALECTS.iter().find(|(d, _)| d.eq_ignore_ascii_case(dialect)).map_or("", |(d, _)| *d)
}

/// Whether a dialect gives PROCEDURE-POINTER and PROGRAM-POINTER 8 bytes besides what its directives set.
/// "With a mainframe dialect or the P64 directive, 8 bytes" (HRLHLHCLANU945 of Visual COBOL and Enterprise
/// Developer 8.0 to 11.0), where 3.0 to 7.0 have "with the COBOL370 directive" (so HRLHLHCLANU945 of
/// Enterprise Developer 2.1 and lhclan of Server Express 4.0 SP2). The page names no dialect; it is taken
/// to be those of IBM from COBOL/370 on, as "the only distinction between COBOL/370 and IBM VS COBOL II is
/// that for the procedure-pointer format, the default length is eight bytes rather than four bytes"
/// (HRLHLHNOTN of 2.1 to 11.0; lrfrnt of Object COBOL 4.1, Net Express 3.0 to 4.0, Server Express 2.0 to
/// 4.0): OSVS, DOSVS and VSC21 to VSC24 keep 4. COBOL370 to COBOL372 set COBOL370 themselves; ENTCOBOL,
/// MVS and OS390 set NOCOBOL370, so they have 8 only from 8.0 on (level 22). BS2000, of a mainframe of
/// Siemens, is not decided, as it is refused for other directives.
fn eight_byte_procedure_pointers(dialect: &str, level: Option<u8>) -> bool {
    matches!(dialect, "ENTCOBOL" | "MVS" | "OS390") && level.map_or(true, |l| l >= 22)
}

const ODOOSVS: &str = "as no manual tells which changes of the object of OCCURS DEPENDING ON count, such as one by a group, by REDEFINES or by another program, nor what the lengths are before the first";

/// What is for the listing, the messages, the object code, finding copybooks, or for errors which
/// programs end with here in any case. From the alphabetical list of the directives of Visual COBOL
/// 8.0 (HRCDRHCDIR0W). Here and below without the hyphens, as the lists there do not agree on them.
const MF_WITHOUT_EFFECT: &[&str] = &[
    "ALIGN", "ANIM", "BELL", "BOUND", "BOUNDOPT", "BRIEF", "CHANGEMESSAGE", "CHECK", "CHECKNUM", "COBIDY", "COLLECTION", "CONFIRM",
    "COPYLBR", "COPYLIST", "COPYLISTCOMMENT", "DATAMAP", "DATE", "ECHO", "ECHOALL", "ERRFORMAT", "ERRLIST", "ERRQ",
    "FLAGEUC", "FLAGMIG", "FLAGQ", "FLAGSINEDIT", "FOLDCOPYNAME", "FORM", "GNT", "HIDEMESSAGE", "IDYSRCPATH", "IMPLICITSCOPE",
    "INFORETURN", "INT", "LINECOUNT", "LINKCHECK", "LIST", "LISTPATH", "LISTWIDTH", "LITLINK", "LW", "MAXERROR", "MOVELENCHECK", "OBJ", "OPT",
    "PPLITLINK", "PREPLIST", "PRINT", "PROFILE", "QUERY", "RAWLIST", "RDFPATH", "RECURSECHECK", "REENTRANT", "REF", "REFNO", "REPOSITORY",
    "RESEQ", "SCHEDULER", "SEQCHK", "SERIAL", "SETTING", "SETTINGS", "SHOWDIR", "STDERR", "SUPFF", "TESTCOVER", "TIME", "VERBOSE", "WARNING",
    "WARNINGS", "XREF", "ZEROSEQ",
];

/// The directives which their pages give for .NET COBOL or JVM COBOL only, from the alphabetical list of Visual COBOL
/// 11.0 (HRCDRHCDIR0W): for the IL directives HRCDRHCDIRBE to BZ, C3, C6 to C8 and CJ to CP, and GUID-220FB407,
/// 26225580, 29164C36, 31B345A6, 4BB17DE3, 4DE5A52E, 56D85C2E, 65BB2624, 696B8068, 6D647352, 6ED993DD, 757D6158, 802F47CE,
/// 9EC23537, C3288F92, D6F1AAF8, E7281B1E, EB14ED6E and F244F86F; for the JVM ones GUID-1DEEB8CC, 49876D96, A042F670 and
/// 8161C854; GUID-3D585817 for MANAGED-FNC-PARAM-BY.
const MF_MANAGED: &[&str] = &[
    "DOTNET", "ILARRAYPROPERTY", "ILASSEMBLY", "ILCLR", "ILCOMPANY", "ILCONDITIONPARAM", "ILCOPYRIGHT", "ILCULTURE", "ILCUTPREFIX",
    "ILDELAYSIGN", "ILDESCRIPTION", "ILDOC", "ILDYNCALL", "ILEXPONENTIATION", "ILEXPOSEALPHA", "ILEXPOSEGROUP", "ILFILEVERSION",
    "ILGEN", "ILICON", "ILINCREMENTALBUILD", "ILKEYFILE", "ILKEYNAME", "ILMAIN", "ILMANIFEST", "ILNAMESPACE", "ILNATIVE",
    "ILNATIVERESOURCE", "ILNORMALIZENAMES", "ILOPTIMIZEDATA", "ILOUTPUT", "ILPARAMS", "ILPINVOKE", "ILPRODUCT",
    "ILPRODUCTVERSION", "ILREF", "ILRESOURCE", "ILSHOWPERFORMOVERLAP", "ILSMARTLINKAGE", "ILSMARTNEST", "ILSMARTRESTRICT",
    "ILSMARTSERIAL", "ILSMARTTRIM", "ILSOURCE", "ILSTACKSIZE", "ILSTATIC", "ILSTRINGLOAD", "ILTARGET", "ILTITLE", "ILTRADEMARK", "ILUSING",
    "ILVERIFY", "ILVERSION", "JVMCLASSPATH", "JVMDECIMAL", "JVMGEN", "JVMTARGET", "MANAGEDFNCPARAMBY",
];

/// What DIALECT"MF" sets (HRCDRHCDIRB7) and is in no other list here. To set it again changes
/// nothing.
const MF_DEFAULTS: &[(&str, &str)] = &[
    ("NOADV", ""), ("ALPHASTART", "1"), ("ALTER", ""), ("ANS85", ""), ("NOAREACHECK", ""), ("NOBYTEMODEMOVE", ""), ("CALLSORT", "EXTSM"),
    ("CANCELLBR", ""), ("NOCOBOL370", ""), ("NOCOBFSTATCONV", ""), ("CURRENTDATE", "MMDDYY"),
    ("DBCHECK", ""), ("DBCS", "3"), ("NODBCSSOSI", ""), ("DBSPACE", ""), ("DEEDIT", "2"), ("NODG", ""), ("NODOSVS", ""),
    ("DYNAM", ""), ("NOENTCOBOL", ""),
    ("NOHOSTNUMCOMPARE", ""), ("NOHOSTNUMMOVE", ""), ("NOIBMMS", ""), ("NOINDD", ""), ("NOLIBRARIAN", ""), ("NOMAPNAME", ""),
    ("NOMS", ""), ("NOODOOSVS", ""), ("NOOLDCOPY", ""), ("NOOLDNEXTSENTENCE", ""), ("NOOLDREADINTO", ""),
    ("NOOS390", ""), ("NOOSVS", ""), ("NOOUTDD", ""), ("NOPANVALET", ""), ("NOPC1", ""), ("PERFORMTYPE", "MF"), ("PERFORMTYPE", "ROCKET"),
    ("NOPROGIDCOMMENT", ""), ("NOPROTECTLINKAGE", ""), ("QUAL", ""), ("QUALPROC", ""), ("NORDW", ""), ("REPORTLINE", "256"),
    ("NOSTICKYLINKAGE", ""),
    ("NOSTICKYPERFORM", ""), ("SYMBSTART", "1"), ("NOTRACE", ""), ("NOTRUNCCOPY", ""), ("NOVSC2", ""), ("NOXOPEN", ""),
    ("NOZWB", ""),
];

/// The defaults of other directives, from "Default" on the page of each in the manual of Visual
/// COBOL 11.0, where it does not depend on another setting. As every other value of these is
/// refused, to set one changes nothing. A directive which comes to do something must leave this
/// list.
const MF_PAGE_DEFAULTS: &[(&str, &str)] = &[
    ("NOACCEPTREFRESH", ""), ("NOACTUALPARAMS", ""), ("NOAMODE", ""), ("NOASSIGNPRINTER", ""), ("NOAUTOLOCK", ""), ("NOBS2000", ""), ("BWZSTAR", ""),
    ("NOCALLRECOVERY", ""), ("CANCEL", ""), ("NOCMPR2", ""), ("COBOLDIR", ""), ("NODB2", ""), ("NOEXECSQLFLAG", ""), ("NOHOSTRW", ""), ("NOXMLGEN", ""), ("NOCOMP", ""), ("COMP6", "2"),
    ("NOCONVERTRET", ""), ("CONVSPACE", ""), ("CSI", ""), ("DATACOMPRESS", "0"), ("NODATACONTEXT", ""), ("DETECTLOCK", ""),
    ("NODIRECTIVESINCOMMENTS", ""), ("NOFASTCALL", ""), ("NOFASTLINK", ""), ("FASTSORT", ""), ("FCD3", ""), ("NOFCDREG", ""),
    ("FILETYPE", "0"), ("NOFIXOPT", ""), ("NOHOSTARITHMETIC", ""), ("NOHOSTCONTZERO", ""), ("NOHOSTFD", ""), ("IDXFORMAT", "0"), ("NOINITCALL", ""),
    ("IOCONV", ""), ("NOISO2002", ""), ("NOIXNLSKEY", ""), ("NOIXNUMKEY", ""), ("NOJAPANESE", ""), ("KEYCHECK", ""), ("KEYCOMPRESS", "0"),
    ("LANGLEVEL", "24"), ("LINKALIAS", "ALL"), ("NOLNKALIGN", ""), ("LOCALCOUNT", "0"), ("LOCKTYPE", "0"), ("NOMFSYNC", ""), ("NOSYNC", ""),
    ("NOMVS", ""), ("NONATIVEFLOATINGPOINT", ""), ("NONCHAR", ""), ("NONLS", ""), ("NOOLDBLANKLINE", ""), ("NOOLDSTRMIX", ""),
    ("PARAMCOUNTCHECK", ""), ("PERFORMOPT", ""), ("NOPRINTEXT", ""), ("NOPROGIDINTNAME", ""),
    ("REWRITELS", ""), ("NORWHARDPAGE", ""), ("SEG", ""), ("NOSHAREOUTDD", ""), ("NOSIGNFIXUP", ""), ("SWITCHTYPE", "1"), ("SYSPUNCH", "132"),
    ("TERMPAGE", ""), ("TRUNCINC", "10"), ("UNICODE", "NATIVE"), ("NOWB", ""), ("NOWB2", ""), ("NOWB3", ""),
];

/// From the pages on each directive in the manual of Visual COBOL 8.0. Their names are in
/// rules/MF-run.toml.
/// A directive of [`Flags`], or its NO form, and whether it is on.
fn flag_of(name: &str) -> Option<(Flag, bool)> {
    let (bare, on) = match name.strip_prefix("NO") {
        Some(bare) => (bare, false),
        None => (name, true),
    };
    let flag = match bare {
        "ALTER" => Flag::Alter,
        "BWZSTAR" => Flag::BwzStar,
        "IOCONV" => Flag::IoConv,
        "QUAL" => Flag::Qual,
        "QUALPROC" => Flag::QualProc,
        "REWRITELS" => Flag::RewriteLs,
        "TERMPAGE" => Flag::TermPage,
        "RWHARDPAGE" => Flag::RwHardPage,
        _ => return None,
    };
    Some((flag, on))
}

fn micro_focus(s: &Setting, given: &Rules) -> Effect {
    // A parameter in parentheses is the same as one in quotes, unless a page says otherwise
    // (HRCDRHCDIR0X of Visual COBOL 11.0), but cannot have spaces (HHBUCHCOMP08). The pages of OpenESQL
    // give SQL with options parted by spaces in parentheses (GUID-0CF47CF6, RHDBRHSQLO09F008).
    if s.spaced && !s.name.eq_ignore_ascii_case("SQL") {
        return Refused("as a parameter in parentheses cannot have spaces (HHBUCHCOMP08 of Visual COBOL 11.0)");
    }
    let s = &Setting { arguments: s.whole.clone(), ..s.clone() };
    let name = s.name.replace('-', "");
    let is_default = |(n, value): &(&str, &str)| {
        *n == name && if value.is_empty() { s.arguments.is_empty() } else { s.argument() == Some(value) }
    };
    let is_plain = s.arguments.is_empty();
    // [MF] DIALECT"MF" and "ANS85" before level 16 (MF_OLD_DIALECTS, T0420), looked up once.
    let old_dialect = match (name.as_str(), s.argument()) {
        ("DIALECT", Some(dialect)) => old_dialect_list(micro_focus_dialect_name(dialect), given).map(|old| match old {
            Ok(directives) => Effect::Dialect(micro_focus_dialect_name(dialect), directives),
            Err(why) => Refused(why),
        }),
        _ => None,
    };
    match (name.as_str(), s.argument()) {
        // Directives on by default, and their NO forms, which change what a program does: see `Flags`.
        (flag, None) if flag_of(flag).is_some() => {
            let (flag, on) = flag_of(flag).expect("it is one");
            Effect::OnOff(flag, on)
        }
        // The NO forms of directives which this does not do (the pages of Visual COBOL 11.0).
        // HRCDRHCDIRCF tells what NOCANCEL does (CANCEL and CHAIN do not cancel the program), but also that the
        // directive is "reserved for Micro Focus internal use" and is in source code which Micro Focus provides.
        ("NOCANCEL", None) => Refused("as its page says that it is reserved for the internal use of Micro Focus, in source code which Micro Focus provides (HRCDRHCDIRCF)"),
        ("NOCSI" | "NOFASTSORT" | "NOFCD3", None) => Refused("as its page says that it is reserved for the use of the COBOL system, and is not to be changed (HRCDRHCDIR2A, 32, 8P)"),
        // HRCDRHCDIR1U, Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0: "With NOCHECKDIV set, the behavior is undefined"
        // where a statement without ON SIZE ERROR divides by zero (the directive "has no effect" on those with it).
        // So such a division is refused when it happens, as with CHECKDIV"ANSI".
        ("NOCHECKDIV", None) => rule("run.division-by-zero", "\"undefined\""),
        // HRCDRHCDIR51: PARAMCOUNTCHECK (the default) is needed where a program is called with fewer parameters than its
        // USING has, or is a main program with a LINKAGE SECTION; with NOPARAMCOUNTCHECK both are refused when they
        // happen (cobaltite-interp), and by Java and native code, which do not check them, when they are translated.
        ("NOPARAMCOUNTCHECK", None) => Effect::ParameterCountCheck(false),
        ("PARAMCOUNTCHECK", None) => Effect::ParameterCountCheck(true),
        // HRCDRHCDIR2M: the call convention of each CALL and PROCEDURE DIVISION header which names none. Without a value it
        // is the one which the header names; NODEFAULTCALLS is DEFAULTCALLS"0".
        ("DEFAULTCALLS", _) if is_plain => Effect::DefaultCalls(None),
        ("NODEFAULTCALLS", None) => Effect::DefaultCalls(Some(false)),
        ("DEFAULTCALLS", Some(number)) => match call_convention_of_micro_focus(number, given) {
            Ok(first) => Effect::DefaultCalls(Some(first)),
            Err(why) => Refused(why),
        },
        // HRCDRHCDIRC9: without PRESERVECASE the names are upper case, as COBOL normally makes them, also the data
        // names in what XML GENERATE writes (and ED 2.1 HRLHLHPDFC0G: mixed case is kept "only if you specify
        // PRESERVECASE"). cobaltite-ir upper-cases them; JSON GENERATE, which the page does not name, and PROPERTY
        // (cobaltite-semantics) are refused with it.
        ("NOPRESERVECASE", None) => Effect::PreserveCase(false),
        // HRCDRHCDIR3Z: with NOKEYCHECK the file handler does not check the keys at OPEN, and I/O which names a key
        // that does not match gets 3/9. Keys that do not match are found here only when the records are read at OPEN
        // (cobaltite-runtime keyed.rs), and what other I/O does with such a file the page does not tell: so such an
        // OPEN is refused when it happens (`Keyed::checks_keys` in cobaltite-ir). Where the keys match, nothing changes.
        ("NOKEYCHECK", None) => Effect::KeyCheck(false),
        ("KEYCHECK", None) => Effect::KeyCheck(true),
        // HRCDRHCDIR1Z: with COMP without a value the code for binary COMP items is not that of ANSI "in the case of
        // numeric overflow", which the page does not describe: a store of a number which does not fit such an item
        // is refused when it happens (`Program::comp_overflow_undefined` in cobaltite-ir). With COMP"DISPLAY",
        // "PACKED" or "UNPACKED" COMP items are not binary, and nothing is refused ("COMP は無効").
        ("COMP", None) => Effect::CompOverflow(true),
        ("NOCOMP", None) => Effect::CompOverflow(false),
        // HRCDRHCDIR1Y: cobol.dir is read, or not, where the directives are gathered (`directives.rs`); not in $SET.
        ("COBOLDIR" | "NOCOBOLDIR", None) => Effect::OnlyOutside("in the source, as its page does not let it be in $SET (HRCDRHCDIR1Y)"),
        // HRCDRHCDIR1Q: only with COPYLBR, as .lbr libraries are not read here.
        ("NOCANCELLBR", None) => Effect::None,
        // HRCDRHCDIR2N: whether a READ which locks nothing gets 9/068 for a record which another file has locked.
        ("DETECTLOCK", None) => Effect::DetectsLocks(true),
        ("NODETECTLOCK", None) => Effect::DetectsLocks(false),
        // HRCDRHCDIR26: CONVSPACE, the default, turns the double-byte spaces of the source into single-byte ones
        // with NODBSPACE, and NOCONVSPACE keeps them; the source is read so (`Characters` of cobaltite-cobol).
        ("NOCONVSPACE", None) => Effect::None,
        ("QUOTE", _) if is_plain => rule("run.quote", "\"quotation-mark\""),
        ("APOST", _) if is_plain => rule("run.quote", "\"apostrophe\""),
        ("ARITHMETIC", Some("MF" | "ROCKET" | "ISO2002" | "ANSI")) => rules(&[("run.arithmetic", "\"40-digits\""), ("run.max-digits", "38")]),
        // The intermediate results of the mainframe (HRCDRHCDIR1A of Visual COBOL 8.0, HRLHLPDF603S005): those
        // of VS COBOL II and COBOL/370 are those of ARITH(COMPAT) of Enterprise COBOL ("ARITH" in table 24
        // of its Migration Guide of 6.4: "the same results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1
        // for intermediate results"), those of Enterprise COBOL and COBOL for OS/390 have 31 digits with
        // ARITH"EXTEND", the default (GUID-6BDF1E81; Micro Focus refuses ARITH). What Micro Focus does
        // not cut as the mainframe is refused in cobaltite-ir, see `has_host_arithmetic`.
        ("ARITHMETIC", Some("VSC2")) => rules(&[("run.arithmetic", "\"limited\""), ("run.max-digits", "18")]),
        ("ARITHMETIC", Some("ENTCOBOL" | "OS390")) => rules(&[("run.arithmetic", "\"limited-31\""), ("run.max-digits", "31")]),
        // "The rules differ slightly for each version of COBOL" and "are documented in appendices of the IBM VS
        // COBOL for OS/VS manual" (HRLHLPDF603S005): Appendix D "Intermediate Results" of GC26-3857-3 (1983),
        // pp. 419-421 with Figure 105, which `os_vs` in cobaltite-ir follows. cyadir of Object COBOL 4.1 and Server
        // Express 1.0 to 2.2 SP1 only says "truncate according to the rules of OS/VS COBOL".
        ("ARITHMETIC", Some("OSVS")) => rules(&[("run.arithmetic", "\"os-vs\""), ("run.max-digits", "18")]),
        // The default (HRCDRHCDIR56); PREPROCESS itself is taken in Settings::apply.
        ("NOPREPROCESS" | "NOP", _) if is_plain => Effect::None,
        // All segment numbers count as 0 (HRCDRHCDIR5V), so that no segment is independent.
        ("NOSEG", _) if is_plain => rule("run.independent-segments", "\"as-left\""),
        ("SEG", _) if is_plain => rule("run.independent-segments", "\"initial\""),
        ("TRACE", _) if is_plain => Effect::Trace(true),
        ("NOTRACE", _) if is_plain => Effect::Trace(false),
        ("IGNOREEXEC", _) if is_plain => Effect::IgnoreExec(true),
        // GUID-8D8BB85B: UTF16 stands for UTF-16, native and portable, and makes the data UTF-8.
        ("SOURCEENCODING", Some("ANSI")) => Effect::SourceEncoding(Encoding::Ansi),
        ("SOURCEENCODING", Some("OEM")) => Effect::SourceEncoding(Encoding::Oem),
        ("SOURCEENCODING", Some("UTF8" | "UTF16")) => Effect::SourceEncoding(Encoding::Utf),
        // GUID-12D27CD2: no UTF-16, as it is for alphanumeric data.
        ("RUNTIMEENCODING", Some("ANSI")) => Effect::RuntimeEncoding(Encoding::Ansi),
        ("RUNTIMEENCODING", Some("OEM")) => Effect::RuntimeEncoding(Encoding::Oem),
        ("RUNTIMEENCODING", Some("UTF8")) => Effect::RuntimeEncoding(Encoding::Utf),
        // A number from 1 to 255 (HRCDRHCDIRCE).
        ("SOURCETABSTOP", Some(n)) if n.parse::<u32>().is_ok_and(|n| (1..=255).contains(&n)) => Effect::TabStop(n.parse().ok()),
        ("NOSOURCETABSTOP", _) if is_plain => Effect::TabStop(None),
        ("NOIGNOREEXEC", _) if is_plain => Effect::IgnoreExec(false),
        ("REPORTLINE", Some(length)) if length.parse::<usize>().is_ok_and(|n| n > 0) => Effect::ReportLine(length.parse().unwrap_or(256)),
        // The reserved words of these compilers, which the grammar has (WordDirectives in cobaltite-grammars);
        // their pages name nothing else but DBSPACE and DBCS"3", the defaults (HRCDRHCDIR4Y OSVS, HRCDRHCDIR8N
        // DOSVS, HRCDRHCDIR8Y MVS, HRCDRHCDIR91 OS390, HRCDRHCDIR9D ENTCOBOL, HRCDRHCDIR8L COBOL370 of Visual COBOL 11.0).
        // Besides the reserved words, OSVS makes numeric edited items zero with INIT-BY-TYPE (GUID-FC6FFD2F).
        ("OSVS", _) if is_plain => Effect::Osvs(true),
        ("NOOSVS", _) if is_plain => Effect::Osvs(false),
        ("OSVS" | "DOSVS" | "MVS" | "OS390" | "ENTCOBOL", _) if is_plain => Effect::None,
        // Besides the words, COBOL370 "controls whether 4 or 8 bytes are allocated for USAGE PROCEDURE-POINTER"
        // (HRLHLHPDF40Q of Visual COBOL and Enterprise Developer 3.0 to 11.0): "If the COBOL370 directive is
        // specified, then eight bytes of storage are allocated" (lhclan of Server Express 4.0 SP2 and Net Express
        // 5.0, HRLHLHCLANU945 of Enterprise Developer 2.1), and so for PROGRAM-POINTER, which is one.
        ("COBOL370", None | Some("1" | "2")) => {
            rules(&[("storage.procedure-pointer", "8"), ("storage.usage.PROGRAM-POINTER", "8")])
        }
        // NOCOBOL370 gives back 4 bytes, or the 8 of P64.
        ("NOCOBOL370", _) if is_plain && set_by(given, "storage.procedure-pointer", "COBOL370") => {
            let bytes = if given.storage.address == Some(8) { "8" } else { "4" };
            rules(&[("storage.procedure-pointer", bytes), ("storage.usage.PROGRAM-POINTER", bytes)])
        }
        // The reserved words of VS COBOL II and, with "1" and "2", the syntax which its releases 1.0 and 2.0
        // lack (HRCDRHCDIR76), all in the grammar. "3" sets ANS85 at the end, which is on, as NOANS85 is refused.
        ("VSC2", None | Some("1" | "2" | "3" | "4")) => Effect::None,
        // DBCS and DBCSSOSI are taken by `Settings::take_dbcs` (HRCDRHCDIR2I, HRCDRHCDIR8M).
        ("DBCS", Some("1" | "2" | "3")) | ("DBCSSOSI" | "NODBCSSOSI", _) => Effect::None,
        // HRCDRHCDIR1K is silent on which features change, but "Siemens BS2000 COBOL Syntax Support" (lhdsni01 of
        // Server Express 4.0 SP2 and of Net Express 5.0) lists the syntax which behaves differently with it, and
        // leaves the full description to the manual of Siemens.
        ("BS2000", _) if is_plain => Refused("as the syntax which behaves differently with it (lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0, which leaves the rest to the manual of Siemens BS2000 COBOL) is not supported here (HRCDRHCDIR1K)"),
        // SWITCH-TYPE"3" is for the switches TSW-n and USW-n of BS2000 COBOL, with an add-on of BS2000
        // for the run-time system (HRCDRHCDIR6V).
        // SWITCH-TYPE"2", the switches of ISO 2002, which all programs of the run unit share: but "if A ends
        // before B is called, what A changed is lost", and the page does not tell what is left. So a program which
        // reads a switch which a program that has ended since set, and was called after it ended, is refused when it
        // does (cobaltite-interp); what the others read is defined. SWITCH-TYPE"1" is the default.
        ("SWITCHTYPE", Some("1")) => Effect::IsoSwitches(false),
        ("SWITCHTYPE", Some("2")) => Effect::IsoSwitches(true),
        ("SWITCHTYPE", Some("3")) => Refused("as it needs the add-on of BS2000 for the run-time system (HRCDRHCDIR6V)"),
        // GUID-A34A0AD2 of Visual COBOL 11.0 (and Enterprise Developer 11.0), which no copy here had until
        // it was fetched on 2026-12-17: RETURN-CODE is COMP, the default, or COMP-5, in native COBOL only.
        ("RTNCODETYPE", Some("COMP")) => Effect::ReturnCodeComp5(false),
        ("RTNCODETYPE", Some("COMP5")) => Effect::ReturnCodeComp5(true),
        // GUID-CBAA6E54 of Visual COBOL 11.0, fetched the same day: whether DECIMAL-POINT IS COMMA counts
        // for XML GENERATE, for JSON GENERATE, or for both. "XML" is the default.
        ("DPCINDATA", Some("XML")) => Effect::CommaInData(true, false),
        ("DPCINDATA", Some("JSON")) => Effect::CommaInData(false, true),
        ("DPCINDATA", Some("ALL")) => Effect::CommaInData(true, true),
        ("NODPCINDATA", _) if is_plain => Effect::CommaInData(false, false),
        // HRCDRHCDIR73: with TRUNC"ANSI" the result of a size error without ON SIZE ERROR is not predicted; plain TRUNC
        // cuts to the picture in decimal (e_tGrNvvqQi1SuyfwFUsHw: PIC 99 COMP, 13 + 150 gives 63).
        ("TRUNC", Some("ANSI")) => rules(&[("run.binary", "\"picture\""), ("run.size-error-binary", "\"undefined\"")]),
        ("TRUNC", _) if is_plain => rules(&[("run.binary", "\"picture\""), ("run.size-error-binary", "\"cut\"")]),
        ("NOTRUNC", _) if is_plain => rule("run.binary", "\"bytes\""),
        ("COMP5", Some("1")) => rule("run.comp-5", "\"by-bytes\""),
        ("COMP5", Some("2")) => rule("run.comp-5", "\"wraps\""),
        ("CASE", _) if is_plain => rule("run.program-names", "\"same-case\""),
        ("NOCASE", _) if is_plain => rule("run.program-names", "\"any-case\""),
        // CHECKDIV"ILZERO" is not on the pages of CHECKDIV of 8.0 and 11.0. The page of 12.0
        // (Z6vC1BSsRIsd7rmAXRBZ4A) and its release notes (page 23 of the Cumulative Changes) tell it
        // "when compiling for JVM COBOL code" only: what it does in native COBOL is not told.
        ("CHECKDIV", Some("ILZERO")) => Refused("which the page of CHECKDIV of Visual COBOL 12.0 tells for JVM COBOL only (Z6vC1BSsRIsd7rmAXRBZ4A)"),
        // TRUNC"ACU" is only in what DIALECT"ACU" and ACU set (GUID-338E190E of 8.0, GUID-04C1CFF2 of
        // 11.0) and in the notes of 12.0, which make a MOVE to COMP-5 cut in decimal (page 23). For the
        // rest it is taken to be the truncation of ACUCOBOL-GT without options, "full ANSI COBOL rules"
        // (Truncation Options, BKUSUSCOMPUS2.2.10.1 of extend 9.2.5), as TRUNC"ANSI". Both are open: the
        // MOVE was not cut before 12.0, which has the level of 11.0, and no page of Micro Focus tells the rest.
        ("TRUNC", Some("ACU")) => Effect::Rules(vec![("run.binary", "\"picture\""), ("run.comp-5-moves", "\"picture\""), ("run.size-error-binary", "\"undefined\"")], Evidence::Open),
        // HRCDRHCDIR96: "1" is the algorithm of ANSI 85, with the quotient of the item (HRLHLHPDF80E);
        // "2" one with a sign and digits enough.
        ("REMAINDER", Some("1")) => rule("run.remainder", "\"stored-quotient\""),
        ("REMAINDER", Some("2")) => rule("run.remainder", "\"whole-quotient\""),
        // With these "the program continues with an undefined result if it tries to divide by zero"
        // (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0), so such a division without ON SIZE ERROR is refused when
        // it happens, by the interpreter, the native code and Java alike.
        ("CHECKDIV", Some("ANSI" | "ISO2002")) => rule("run.division-by-zero", "\"undefined\""),
        ("CHECKDIV", _) if is_plain => rule("run.division-by-zero", "\"undefined\""),
        ("CHECKDIV", Some("COBOL370" | "ENTCOBOL" | "MVS" | "OS390" | "OSVS" | "VSC2")) => rule("run.division-by-zero", "\"error\""),
        // "Both the quotient and the remainder get the value of the dividend" (HRCDRHCDIR1U).
        ("CHECKDIV", Some("ACOS")) => rule("run.division-by-zero", "\"dividend\""),
        ("DEFAULTBYTE", Some("0" | "00")) => rule("run.data-without-value", "\"low-values\""),
        // HRCDRHCDIR2L: a byte from 0 to 254, as it is ("DEFAULTBYTE"64"" for a space of EBCDIC).
        ("DEFAULTBYTE", Some(byte)) => match byte.parse::<u8>() {
            Ok(byte @ 0..=254) => rule("run.data-without-value", byte_text(byte)),
            Ok(255) if given.mf_level().is_some_and(|level| level < 20) => Refused("as 255 cannot be used (HRCDRHCDIR2L of 5.0 to 11.0; the page of 2.1 to 4.0 and those before it give no range of values)"),
            _ => Refused("as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)"),
        },
        // CHARSET"ASCII" sets DEFAULTBYTE"32" and SIGN"ASCII" (HRCDRHCDIR1T), and NATIVE"ASCII".
        // CHARSET"EBCDIC" makes literals and data EBCDIC (prnals 8.11 of Server Express 2.0).
        ("CHARSET", Some("ASCII")) => rules(&[("storage.charset", "\"ascii\""), ("storage.embedded-sign", "\"ascii\""), ("run.data-without-value", "32")]),
        // It sets SIGN"EBCDIC" and NATIVE"EBCDIC" at the end, so that nothing after it changes them
        // (HRCDRHCDIR1T, and "Dependencies" in cyadir of Server Express 2.0): with EBCDIC data the
        // signs are those of EBCDIC and the order that of the bytes in any case, see cobaltite-ir.
        ("CHARSET", Some("EBCDIC")) => rules(&[("storage.charset", "\"ebcdic\""), ("run.data-without-value", "\"low-values\"")]),
        ("NATIVE", Some("ASCII")) => Effect::NativeEbcdic(false),
        ("NATIVE", Some("EBCDIC")) => Effect::NativeEbcdic(true),
        // HRCDRHCDIR61 and the table of DISPLAY items (HRLHLHCLANU933). The characters of acu,
        // mbp and realia are those of the table of the Reference Manual of ACUCOBOL-GT 8.1.3 (5-69,
        // 5-70), whose options -Dca, -Dcb and -Dcr the page names in the same words; ncr and vax
        // change COMP-3 as the page says.
        ("SIGN", Some("ASCII" | "MF" | "ROCKET")) => rule("storage.embedded-sign", "\"ascii\""),
        ("SIGN", Some("EBCDIC" | "IBM")) => rule("storage.embedded-sign", "\"ebcdic\""),
        ("SIGN", Some("ACU")) => rule("storage.embedded-sign", "\"acu\""),
        ("SIGN", Some("MBP")) => rule("storage.embedded-sign", "\"mbp\""),
        ("SIGN", Some("REALIA")) => rule("storage.embedded-sign", "\"realia\""),
        ("SIGN", Some("NCR")) => rule("storage.embedded-sign", "\"ncr\""),
        ("SIGN", Some("VAX")) => rule("storage.embedded-sign", "\"vax\""),
        ("SIGN", Some("INCLUDED" | "TRAILING")) => rule("storage.default-sign", "\"trailing\""),
        ("SIGN", Some("LEADING")) => rule("storage.default-sign", "\"leading\""),
        ("SIGN", Some("SEPARATE" | "TRAILING-SEPARATE" | "TRAILINGSEPARATE")) => rule("storage.default-sign", "\"trailing-separate\""),
        ("SIGN", Some("LEADING-SEPARATE" | "LEADINGSEPARATE")) => rule("storage.default-sign", "\"leading-separate\""),
        ("RECMODE", Some("F")) => rule("run.files.record-contains", "\"fixed\""),
        // Fixed only if all records are described with the same length; RECORD CONTAINS does not make it so (HRCDRHCDIR5H).
        ("RECMODE", Some("OSVS" | "VSC21" | "VSC22")) => rule("run.files.record-contains", "\"by-records\""),
        ("RECMODE", Some("COBOL370" | "COB370" | "ENTCOBOL" | "MVS" | "OS390" | "VSC23" | "VSC24")) => rule("run.files.record-contains", "\"all-records\""),
        ("RECMODE", Some("V")) => rule("run.files.record-contains", "\"variable\""),
        // RECORD CONTAINS with a range makes a file variable, even if all its records have the same length.
        ("RECMODE", Some("RMCOBOL")) => rule("run.files.record-contains", "\"by-records-or-range\""),
        // GUID-45C29E5B: BINARY is "as s9(4) COMP", the behaviour of ACUCOBOL-GT and RM/COBOL.
        ("COMP1", Some("FLOAT")) => rule("storage.comp-1", "\"float\""),
        ("COMP1", Some("BINARY")) => rule("storage.comp-1", "\"s9(4)-comp\""),
        // GUID-01D331BD: DECIMAL is the behaviour of ACUCOBOL-GT, a digit in each byte.
        ("COMP2", Some("FLOAT")) => rule("storage.comp-2", "\"float\""),
        ("COMP2", Some("DECIMAL")) => rule("storage.comp-2", "\"decimal\""),
        // HRCDRHCDIR21: it counts only for COMP-6 items, which are refused for Micro Focus.
        ("COMP6", Some("1" | "2" | "3")) => Effect::None,
        // HRCDRHCDIRCD of Enterprise Developer 2.1 to 2.2 Update 2: NATIVE, the order of the bytes of the machine, is its
        // default ("省略値: COMP5-BYTE-ORDER"NATIVE""), so it changes nothing; DIALECT"MF" of 2.1 to 2.2 Update 1 sets it
        // (HRCDRHCDIRB7). PORTABLE, big-endian whatever the machine, is not done. From 2.3 on the books do not have it (MF_GONE_WITH, MF_LEVELS).
        // The online help of Server Express 5.1 and REUZE Developer 6.0d has the same page (rhcdircd), whose DIALECT"MF" sets it
        // too (rhcdirb7, MF_OLD_DIALECTS): so at levels 12 to 15 it is taken where DIALECT"MF" sets it, while given by itself it is
        // refused as missing at the level before this (MF_LEVELS has the books up to 4.0 SP2, T0420).
        ("COMP5BYTEORDER", Some("NATIVE")) if matches!(level_of_micro_focus(given), Some(12..=18)) => Effect::None,
        ("COMP5BYTEORDER", Some("PORTABLE")) if matches!(level_of_micro_focus(given), Some(16..=18)) => Refused(COMP5_PORTABLE),
        ("COMP5BYTEORDER", _) if level_of_micro_focus(given).is_none_or(|level| level >= 24) => {
            Refused("which none of the 430 pages of the directives of Visual COBOL 11.0 has (HRCDRHCDIR01), nor its contents")
        }
        // HRCDRHCDIR83: MFSYNC, SYNC since 11.0, aligns COMP, COMP-X and COMP-5 items with SYNC
        // of 2, 4 and 8 bytes by their size, up to the boundary it has, 4 without one; the page
        // does not tell the other sizes, nor how it goes with NOIBMCOMP, under which the clause is
        // documentary only (HRLHLHPDF40N). So these items are uncertain with it. NOMFSYNC gives
        // COMP-X back its boundary of 1; COMP and COMP-5 get theirs back with IBMCOMP or NOIBMCOMP.
        // How it goes with the even boundaries of DIALECT"RM" is not told either, so all items with SYNC are then
        // uncertain, until IBMCOMP or NOIBMCOMP.
        ("MFSYNC" | "SYNC", None | Some("2" | "4" | "8")) => {
            let mut all = vec![("storage.sync.comp-x", "\"unknown\""), ("storage.sync.binary", "\"unknown\"")];
            if given.storage.sync.boundaries == Some(crate::Boundaries::Even) {
                all.push(("storage.sync.boundaries", "\"unknown\""));
            }
            rules(&all)
        }
        ("NOMFSYNC" | "NOSYNC", _) if is_plain => rule("storage.sync.comp-x", "1"),
        // "changes SYNC to match ACU programs": a group is aligned on the most restrictive item with
        // SYNC in it, and padded to a multiple of it; a group with a DOUBLE SYNC item is always on 8
        // bytes (GUID-363C40C7 of Visual COBOL 11.0, the only page of it). So the items themselves go
        // on their own boundaries as in ACUCOBOL-GT, which it does not tell for each usage, nor how
        // that meets IBMCOMP, MFSYNC or REDEFINES: items with SYNC which it can align are uncertain.
        ("ACUSYNC", _) if is_plain => rule("storage.sync.groups", "\"unknown\""),
        ("INTDATE", Some("ANSI")) => rule("run.integer-dates", "\"ansi\""),
        ("INTDATE", Some("LILIAN")) => rule("run.integer-dates", "\"lilian\""),
        ("ASSIGN", Some("DYNAMIC")) => rules(&ASSIGN_DYNAMIC),
        ("ASSIGN", Some("EXTERNAL")) => rules(&ASSIGN_EXTERNAL),
        ("OPTIONALFILE", _) if is_plain => rule("run.files.missing-for-update", "\"created\""),
        ("NOOPTIONALFILE", _) if is_plain => rule("run.files.missing-for-update", "\"error-for-i-o\""),
        ("ODOSLIDE", _) if is_plain => rule("storage.after-variable-table", "\"moves\""),
        ("NOODOSLIDE", _) if is_plain => rule("storage.after-variable-table", "\"stays\""),
        // HRCDRHCDIR8Z of Visual COBOL 11.0 and cyadir of Object COBOL 4.1 and Server Express 2.0: the
        // lengths and places are found when the object is changed, not when they are used. None of
        // these, nor lrpdf4 of Net Express 3.0 to 4.0, nor the Migration Guide of Enterprise COBOL 6.4
        // on OS/VS COBOL (page 76), tells which changes count, or what they are before the first.
        ("ODOOSVS", _) if is_plain => unsettled(crate::unspecified::registry().decide("UDI014", &given.unspecified), ODOOSVS),
        // Word-storage mode (HRCDRHCDIR3M; table 5 of lhclan of Server Express 4.0 SP2, HRLHLHCLANU935): COMP and
        // COMP-5 take 2, 4, 8 or 16 bytes, and SYNCHRONIZED puts such an item on the boundary of its size, from the
        // start of the record: "S9(5) ... would be aligned to the next nearest 4-byte boundary" (lhclan,
        // HRLHLHCLANU936, and the example of HRLHLHCLANU938). COMP-X is not changed by it (HRLHLHCLANU943). Before
        // a POINTER, PROCEDURE-POINTER or POINTER-32 with SYNC "padding bytes can be generated" (HRLHLHCLANU944,
        // 945, GUID-1DBCBAE5), and no page tells how many, nor for INDEX, COMP-1 and COMP-2. The bytes which BINARY (n)
        // gives are raised to the next word (HRLHLHPDF40Q). DIALECT"RM" sets other rules for it: RM_WORD_STORAGE.
        ("IBMCOMP", _) if is_plain => rules(&[&binary_sizes(true, has_long_binaries(given))[..], &[
            ("storage.binary.given-bytes", "\"next-word\""),
            ("storage.sync.boundaries", "\"by-usage\""),
            ("storage.sync.binary", "\"size\""),
            ("storage.sync.address", "\"unknown\""),
            ("storage.sync.index", "\"unknown\""),
            ("storage.sync.procedure-pointer", "\"unknown\""),
            ("storage.sync.float", "\"unknown\""),
            ("storage.sync.double", "\"unknown\""),
            ("storage.sync.usage.PROGRAM-POINTER", "\"unknown\""),
            ("storage.sync.usage.POINTER-32", "\"unknown\""),
            ("storage.sync.usage.OBJECT-REFERENCE", "\"unknown\""),
            ("storage.sync.usage.THREAD-POINTER", "\"unknown\""),
        ]].concat()),
        // Byte-storage mode, where SYNCHRONIZED is documentary only (rules/MF.toml).
        ("NOIBMCOMP", _) if is_plain => rules(&[&binary_sizes(false, has_long_binaries(given))[..], &[
            ("storage.binary.given-bytes", "true"),
            ("storage.sync.boundaries", "\"by-usage\""),
            ("storage.sync.binary", "1"),
            ("storage.sync.address", "1"),
            ("storage.sync.index", "1"),
            ("storage.sync.procedure-pointer", "1"),
            ("storage.sync.float", "1"),
            ("storage.sync.double", "1"),
            ("storage.sync.usage.PROGRAM-POINTER", "1"),
            ("storage.sync.usage.POINTER-32", "1"),
            ("storage.sync.usage.OBJECT-REFERENCE", "1"),
            ("storage.sync.usage.THREAD-POINTER", "1"),
        ]].concat()),
        ("NSYMBOL", Some("DBCS")) => Effect::DbcsForN(true),
        ("NSYMBOL", Some("NATIONAL")) => Effect::DbcsForN(false),
        // HRCDRHCDIR2B: the code (decimal) of a character in ANSI (Windows) or ASCII (UNIX), which "cannot be a valid
        // PICTURE clause symbol". Which those are: the rule of the CURRENCY SIGN clause in SPECIAL-NAMES
        // (UzGKIpm87v9hkZzljl_NVA of Visual COBOL 11.0): not the digits, A B C D E G L N P R S V X Z (some
        // dialects allow C, L and R, which are refused here as the directive names no dialect) in either case,
        // nor + - , . * / ; ( ) " =. Codes from 128 on are characters of the ANSI code page of Windows, which
        // is not known here; below 33 and 127 are the space and control characters. The same page has "no
        // lower-case alphabetic characters" for some dialects and takes a lower-case symbol as upper case, so a
        // lower-case letter which is no symbol (f, y, ...) is refused too: which of the two counts is not told.
        ("CURRENCYSIGN", Some(code)) => match code.parse::<u8>() {
            Ok(code @ 33..=126) if is_picture_symbol(char::from(code)) => {
                Refused("as it is a symbol of PICTURE, which its page does not allow (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)")
            }
            Ok(97..=122) => unsettled(crate::unspecified::registry().decide("UDI015", &given.unspecified), "as it is a lower-case letter, of which its page does not tell whether it is allowed (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)"),
            Ok(code @ 33..=126) => Effect::Currency(Some(char::from(code))),
            Ok(128..) => Refused("as a code from 128 on is a character of the ANSI code page, which is not known here (HRCDRHCDIR2B)"),
            Ok(_) => Refused("as it is the space or a control character, not a character of a picture (HRCDRHCDIR2B)"),
            Err(_) => Refused(""),
        },
        // HRCDRHCDIR6Q: "3" is SSRANGE"2", but a reference modification can have the length 0 at run time (a
        // literal length of 0 is an error anyway, see `REFERENCE_ZERO` in cobaltite-semantics), as SSRANGE(ZLEN)
        // of IBM. The checks of SSRANGE are made in any case.
        ("SSRANGE", Some("3")) => Effect::EmptyParts(true),
        ("SSRANGE", None | Some("1" | "2")) | ("NOSSRANGE", None) => Effect::EmptyParts(false),
        ("CALLFH", _) if is_plain => Effect::None,
        // HRCDRHCDIR1N: without a name the handler is EXTFH, the default; ACUFH "is not supported".
        ("CALLFH", Some("EXTFH")) => Effect::None,
        ("CALLFH", Some("ACUFH")) => Refused("as its page says that it is not supported (HRCDRHCDIR1N)"),
        ("CALLFH", Some(_)) => Refused("as files are handled here, not by a file handler which the program calls (HRCDRHCDIR1N)"),
        ("AMODE", Some("24" | "31" | "64")) => Refused("as pointers are not kept in the formats of the mainframe here (HRCDRHCDIR9E)"),
        // HRCDRHCDIR1Z: COMP"DISPLAY" makes COMP the display representation of the number, which DISPLAY is;
        // COMP"BINARY", the default, gives it back. COMP"PACKED": two digits a byte and a sign nibble if the item
        // is signed, which is COMP-3; an unsigned item has no sign nibble, the form of COMP-6, which is refused
        // for Micro Focus, so cobaltite-semantics refuses unsigned COMP items then. COMP"UNPACKED": one digit a byte,
        // 00h to 09h, and a trailing sign byte, 0Dh minus and 0Ch plus, if the item is signed, as RM/COBOL 12 has COMP
        // (zms1742952256573 with ldo1742952238637 and BKCGCGRMDF; RM/COBOL User's Guide 12, pp. 461-462): reading a
        // byte which is none of those is refused where it happens (UDI016, `Signs::Unpacked` of cobaltite-runtime).
        // Before 2.3 Update 2 COMP has no parameter (`value_missing_at_level`), so there the one in the list of
        // DIALECT"RM" of 2.3 Update 1 is refused too: its bytes are not settled (the evidence above).
        ("COMP", Some("DISPLAY")) => rule("storage.comp", "\"display\""),
        ("COMP", Some("PACKED")) => rule("storage.comp", "\"packed\""),
        ("COMP", Some("UNPACKED")) => match value_missing_at_level(s, given) {
            Some(why) => Refused(why),
            None => rule("storage.comp", "\"unpacked\""),
        },
        ("COMP", Some("BINARY")) if matches!(given.storage.comp, Some(crate::Comp::Display | crate::Comp::Packed | crate::Comp::Unpacked)) => {
            rule("storage.comp", "\"binary\"")
        }
        ("COMP", Some("BINARY")) => Effect::None,
        ("SQL", _) => open_esql(s, given),
        ("NOSQL", _) if is_plain => Effect::OpenEsql(None),
        // The pages INITPTR and FASTINIT: both are on by default, and DIALECT"MF" sets FASTINIT.
        ("INITPTR", _) if is_plain => Effect::InitializePointers(true),
        ("NOINITPTR", _) if is_plain => Effect::InitializePointers(false),
        ("FASTINIT", _) if is_plain => Effect::FastInit(true),
        ("NOFASTINIT", _) if is_plain => Effect::FastInit(false),
        ("DISPLAY", Some("CRT")) => Effect::DisplayOnCrt(true),
        ("DISPLAY", Some("CONSOLE")) => Effect::DisplayOnCrt(false),
        ("IDENTIFIERLEN", Some(n @ ("30" | "31" | "62" | "128"))) => Effect::IdentifierLength(n.parse().expect("a number")),
        ("FDCLEAR", _) if is_plain => Effect::ClearAfterWrite(true),
        ("FDCLEAR", Some("1")) => Effect::ClearAfterWrite(true),
        ("FDCLEAR", Some("2")) => unsettled(crate::unspecified::registry().decide("UDI017", &given.unspecified), "as the manual does not tell whether the first OPEN is that of the file or of the run (HRCDRHCDIR35)"),
        ("FDCLEAR", Some("3")) => unsettled(crate::unspecified::registry().decide("UDI018", &given.unspecified), "as the manual does not tell which files are print files (HRCDRHCDIR35; no page of Server Express 4.0 SP2, Net Express 5.0, Enterprise Developer 2.1 or Visual COBOL 11.0 defines them)"),
        ("NOFDCLEAR", _) if is_plain => Effect::ClearAfterWrite(false),
        // Up to level 12 it adds what the standard of 1985 added to the communication module, which
        // the grammars mark (atcomm of Server Express 4.0 SP2, cyadir).
        ("COMS85", _) if is_plain && given.mf_has_communication() => Effect::None,
        ("COMS85", _) if is_plain => Refused("as the compiler does not support the communication module from level 13 on (COBCH1895)"),
        ("NOCOMS85", _) if is_plain => Effect::None,
        ("MS" | "IBMMS" | "PC1", _) => Effect::Ms(true),
        // NORM sets what RM changes back (HRCDRHCDIR5R).
        ("NORM", _) if is_plain => Effect::Rm(None),
        ("ACU", _) if is_plain => Effect::Acu(true),
        ("NOACU", _) if is_plain => Effect::Acu(false),
        // What RM does besides the directives it sets is in cobaltite-ir, see `Settings::rm`.
        ("RM", _) if is_plain => Effect::Rm(Some(false)),
        ("RM", Some("ANSI")) => Effect::Rm(Some(true)),
        ("RM", Some("BEEP")) => unsettled(crate::unspecified::registry().decide("UDI019", &given.unspecified), "as its page does not tell whether it sets RM\"ANSI\" as well"),
        // HRCDRHCDIR4P: an index is a binary subscript of 16 bits, up to 65535, see `index` in cobaltite-ir.
        ("OLDINDEX", _) if is_plain => rule("storage.index", "2"),
        ("NOOLDINDEX", _) if is_plain => rule("storage.index", "4"),
        // HRCDRHCDIR5P: whether READ waits until another file has given up the lock.
        ("RETRYLOCK", _) if is_plain => Effect::RetriesLocks(true),
        ("NORETRYLOCK", _) if is_plain => Effect::RetriesLocks(false),
        // HRCDRHCDIR1F, HRCDRHCDIR36: whether another file of the run unit can have the same path open.
        ("AUTOLOCK", _) if is_plain => Effect::SharesFiles(true),
        ("NOAUTOLOCK", _) if is_plain => Effect::SharesFiles(false),
        ("FILESHARE", _) if is_plain => Effect::FileShare(true),
        ("NOFILESHARE", _) if is_plain => Effect::FileShare(false),
        // HRCDRHCDIR7C: whether WRITE and REWRITE lock their record too.
        ("WRITELOCK", _) if is_plain => Effect::WriteLocks(true),
        ("NOWRITELOCK", _) if is_plain => Effect::WriteLocks(false),
        // HRCDRHCDIR7D: each change is on the disk at once. It needs CALLFH, whose default is EXTFH (HRCDRHCDIR1N) and which has no NO.
        ("WRITETHROUGH" | "WRITETHRU", _) if is_plain => Effect::WritesThrough(true),
        ("NOWRITETHROUGH" | "NOWRITETHRU", _) if is_plain => Effect::WritesThrough(false),
        ("SEQUENTIAL", Some("LINE")) => Effect::SequentialLines(true),
        ("SEQUENTIAL", Some("RECORD")) => Effect::SequentialLines(false),
        ("SEQUENTIAL", Some("ADVANCING")) => Effect::SequentialAdvancing,
        // The books of the directives of Object COBOL 4.1, Server Express 1.0 to 4.0 SP2 and Visual COBOL 11.0 have
        // only "ANSI-conforming RECORD SEQUENTIAL", and no book of file handling here tells more.
        ("SEQUENTIAL", Some("ANSI")) => Refused("as its page (HRCDRHCDIR5X) tells no more of such files than their name"),
        ("NOANS85", _) if is_plain => Refused(ANS74),
        ("ANS85", Some("SYNTAX")) => Refused(ANS74),
        ("ISO2002", _) => Refused(ISO2002),
        // It sets DBSPACE and DBCS"2" (HRCDRHCDIR97), which count only for DBCS items, refused for
        // Micro Focus in any case, and SAA"2" sets ANS85 at the end, which is on as NOANS85 is
        // refused. The grammars reserve its words, see `WordDirectives` in cobaltite-grammars.
        ("SAA", None | Some("1" | "2")) => Effect::None,
        ("NOSAA", _) if is_plain => Effect::None,
        ("NOMS", _) if is_plain => Effect::Ms(false),
        ("ACCEPTREFRESH", _) if is_plain => Effect::AcceptRefresh(true),
        ("NOACCEPTREFRESH", _) if is_plain => Effect::AcceptRefresh(false),
        ("FLAG", Some(dialect)) if dialect.eq_ignore_ascii_case("ROCKET") => Effect::Flag(Some("MF".into())),
        ("FLAG", Some(dialect)) => Effect::Flag(Some(dialect.to_ascii_uppercase())),
        ("NOFLAG", _) if is_plain => Effect::Flag(None),
        ("FLAGAS", Some(severity)) => Effect::FlagAs(severity.chars().next().map(|c| c.to_ascii_uppercase())),
        ("NOFLAGAS", _) if is_plain => Effect::FlagAs(None),
        // One of M, I and H, a level of each optional module at most, and O (HRCDRHCDIR3E).
        ("FLAGSTD", Some(levels)) => {
            let parts: Vec<String> = levels.split_whitespace().map(str::to_ascii_uppercase).collect();
            let subsets: Vec<char> = parts.iter().filter(|p| matches!(p.as_str(), "M" | "I" | "H")).filter_map(|p| p.chars().next()).collect();
            let known = parts.iter().all(|p| matches!(p.as_str(), "M" | "I" | "H" | "C1" | "C2" | "D1" | "D2" | "S1" | "S2" | "R" | "O"));
            let once = ["C", "D", "S", "R", "O"].iter().all(|m| parts.iter().filter(|p| p.starts_with(m)).count() <= 1);
            match subsets.as_slice() {
                [subset] if known && once => Effect::FlagStd(Some(*subset)),
                _ => Refused("as its string is not one subset, M, I or H, with at most one level of each optional module and O"),
            }
        }
        ("NOFLAGSTD", _) if is_plain => Effect::FlagStd(None),
        // FLAGCD and the others which are in the books of the directives up to level 12 only (cyadir of Object
        // COBOL 4.1 and Server Express 1.0 to 4.0 SP2), and not in the contents of Visual COBOL and Enterprise
        // Developer 5.0 to 11.0 (see MF_LEVELS), at the last level; levels 13 to 23 which do not have them are
        // refused by missing_at_level, and COMS85 above by COBCH1895.
        (name, _) if level_of_micro_focus(given).is_none_or(|level| level >= 24) && only_up_to_level_12(name) => {
            Refused("which none of the 430 pages of the directives of Visual COBOL 11.0 has (HRCDRHCDIR01), nor its contents")
        }
        // The rest of those up to level 12, by their entries in cyadir: of Server Express 4.0 SP2 where it has
        // one (anchors as uers, 0027), else of 2.2 SP1, 2.0 or 1.0, else of Object COBOL 4.1 (0012 and on).
        // Levels 13 to 23 come here only if they have the directive (missing_at_level: EDITOR, ENSUITE, HOSTSIGNS,
        // KEEPINT and TRUNCALLNAME up to 18, FAULTFIND, FLAGCD and GNTANLZ up to 16), and then as up to 12; the last
        // level does not (the arm before).
        // No effect: what they change is the listing, files for building and debugging, the code generated for
        // 16-bit machines (OC 0012, 0013, 0033, 0054, 0055, 0080, 0114, 0117, 0173, 0195, 0196, 0214, 0227, 0238,
        // 0239, 0248, 0277, 0283, and SIGNCOMPARE, 0247, as intermediate code compares as with it), where things
        // are looked for (SE 0168 TARGET, OC 0172), or what is allowed (NESTCALL and NESTLOCALSTORAGE, SE 0105 and
        // 0106, which are allowed here anyway; MF-OO, OC 0171, which sets MF, and whose reserved words are in the
        // grammar of the dialect; LINKCOUNT, OC 0154, the most items of the Linkage Section and EXTERNAL ones, which
        // here have no such limit).
        (
            "64KPARA" | "NO64KPARA" | "64KSECT" | "NO64KSECT" | "ASMLIST" | "NOASMLIST" | "ASSUME" | "NOASSUME" | "BROWSE" | "NOBROWSE"
            | "CHECKSTACK" | "NOCHECKSTACK" | "CHIP" | "NOCHIP" | "DATALIT" | "NODATALIT" | "DEFFILE" | "NODEFFILE" | "DEFFILETYPE"
            | "DLL" | "NODLL" | "FAULTFIND" | "NOFAULTFIND" | "FIXING" | "FLAGCHIP" | "NOFLAGCHIP" | "GNTANLZ" | "NOGNTANLZ"
            | "GNTLEVEL" | "INCLUDEFILLER" | "NOINCLUDEFILLER" | "KEEPINT" | "NOKEEPINT" | "LINKCOUNT" | "NOLINKCOUNT" | "LINKLIB"
            | "NOLINKLIB" | "MASM" | "NOMASM" | "MFOO" | "NOMFOO" | "MFSCCS" | "NOMFSCCS" | "MODEL" | "NESTCALL" | "NONESTCALL"
            | "NESTLOCALSTORAGE" | "NONESTLOCALSTORAGE" | "OPTSIZE" | "OPTSPEED" | "PARAS" | "NOPARAS" | "PROTMODE" | "NOPROTMODE"
            | "PUBLICENTRY" | "NOPUBLICENTRY" | "REALOVL" | "NOREALOVL" | "REGPARM" | "NOREGPARM" | "SEGCROSS" | "NOSEGCROSS"
            | "SEGSIZE" | "SHOWSHUFFLE" | "NOSHOWSHUFFLE" | "SIGNCOMPARE" | "NOSIGNCOMPARE" | "SMALLDD" | "NOSMALLDD" | "SOURCEEXT"
            | "TABLESEGCROSS" | "NOTABLESEGCROSS" | "TARGET" | "TRICKLECHECK" | "NOTRICKLECHECK",
            _,
        ) => Effect::None,
        // Their properties do not let them be in $SET: OC 0023, 0098, 0128, 0164, 0234, 0273, 0295; SE 0034, 0035, uedi.
        // Only that: they are for tools, Analyzer ("For Analyze"), the Structure Animator, the editor and
        // the optimizing of CBL_ logic routines (cyadir of Object COBOL 4.1), and change nothing which a program does,
        // so they are taken from the command line and files of directives, as COBOLDIR.
        (
            "ANALYZE" | "NOANALYZE" | "EANIM" | "NOEANIM" | "EDITOR" | "NOEDITOR" | "GANIM" | "NOGANIM" | "LOGICOPT" | "NOLOGICOPT"
            | "RNIM" | "NORNIM" | "STRUCT" | "NOSTRUCT" | "XNIM" | "NOXNIM",
            _,
        ) => Effect::OnlyOutside("in the source, as its page does not let it be in $SET (cyadir of Object COBOL 4.1)"),
        // These change how the BLL cells of CICS are handled (cyadir of Object COBOL 4.1 and Server Express 2.0),
        // which is behaviour, not tooling.
        ("CICSCPY" | "NOCICSCPY" | "CICSOPT" | "NOCICSOPT" | "CICSOPTIMIZE" | "NOCICSOPTIMIZE", _) => {
            unsettled(crate::unspecified::registry().decide("UDI020", &given.unspecified), "as it changes how the BLL cells of CICS are handled, which its page does not tell enough of (cyadir of Object COBOL 4.1 and Server Express 2.0)")
        }
        ("EXTINDEX", _) if is_plain => Effect::ExternalIndexes(true),
        ("NOEXTINDEX", _) if is_plain => Effect::ExternalIndexes(false),
        ("TRUNCALLNAME", Some(length)) => match length.parse::<usize>() {
            Ok(length @ 1..) => Effect::CallNamesCut(Some(length)),
            _ => Refused("as its value is a length of at least 1 (cyadir of Object COBOL 4.1)"),
        },
        ("NOTRUNCALLNAME", _) if is_plain => Effect::CallNamesCut(None),
        // Their defaults, which the books give.
        (
            "NOBADSIGNS" | "NOHOSTSIGNS" | "NOCALLADIS" | "NOCALLMAP" | "NOCALLMCS" | "NOCONVERTPTR" | "NORDEFPTR" | "NOOLDFILEIO"
            | "NOEXPANDDATA" | "NOOBJLITE" | "NOISO2000" | "NOOLDSTRSUB" | "NOSYSIN" | "NOEARLYRELEASE",
            _,
        ) if is_plain => Effect::None,
        ("BADSIGNS" | "HOSTSIGNS", _) => unsettled(crate::unspecified::registry().decide("UDI021", &given.unspecified), "as its page does not tell what a sign which is not valid gives (OC 0035, SE uhos)"),
        ("CALLADIS" | "CALLMAP" | "CALLMCS", _) => {
            unsettled(crate::unspecified::registry().decide("UDI022", &given.unspecified), "as its page does not tell how the program which it names is called (SE 0027, 0029; SE 2.0 0028)")
        }
        ("CONVERTPTR" | "RDEFPTR", _) => {
            Refused("as its page ties the value of an item which redefines a POINTER to the bytes of the address in the machine (OC 0070, 0221)")
        }
        ("ENSUITE" | "NOENSUITE" | "OLDFILEIO", _) => Refused("as its page tells only that it is for internal use (SE 0062, 0110)"),
        ("EXPANDDATA", _) => Refused("as with it IS INITIAL and CANCEL do not give the data its first values again (OC 0106)"),
        ("OBJLITE", _) => unsettled(crate::unspecified::registry().decide("UDI023", &given.unspecified), "as its page does not tell when CANCEL does not give the data its first values again (OC 0181)"),
        ("ISO2000", _) => unsettled(crate::unspecified::registry().decide("UDI024", &given.unspecified), "as its page does not tell which behaviours it changes (SE 2.2 SP1, udi2)"),
        ("OLDSTRSUB", _) => {
            unsettled(crate::unspecified::registry().decide("UDI025", &given.unspecified), "as its page does not tell after which of the moves of the statement each subscript is evaluated (OC 0191)")
        }
        ("SYSIN", _) => unsettled(crate::unspecified::registry().decide("UDI026", &given.unspecified), "as the manuals do not tell when the files SYSIN and SYSOUT are opened and closed, nor what happens at the end of the file (OC 0276)"),
        ("EARLYRELEASE", _) => unsettled(crate::unspecified::registry().decide("UDI027", &given.unspecified), "as its page does not tell which syntax it adds (SE uers)"),
        ("FLAGCD", None) => Effect::FlagCd(Some(None)),
        ("FLAGCD", Some(severity @ ("S" | "E" | "W" | "I" | "s" | "e" | "w" | "i"))) => {
            Effect::FlagCd(Some(severity.chars().next().map(|c| c.to_ascii_uppercase())))
        }
        ("NOFLAGCD", _) if is_plain => Effect::FlagCd(None),
        ("ZEROLENGTHFALSE", _) if is_plain => Effect::ZeroLengthFalse(true),
        ("NOZEROLENGTHFALSE", _) if is_plain => Effect::ZeroLengthFalse(false),
        // HRCDRHCDIR5S: RETURN-CODE is PIC S9(4) COMP, S9(9) COMP, or S9(18) COMP in 8 bytes (Enterprise Developer 2.1 to
        // 11.0, Visual COBOL 3.0 to 11.0); up to level 15 see RETURN_CODE_8_BEFORE_16.
        ("RTNCODESIZE", Some("2")) => rule("run.return-code", "\"s9(4)-binary\""),
        ("RTNCODESIZE", Some("4")) => rule("run.return-code", "\"s9(9)-comp-5\""),
        ("RTNCODESIZE", Some("8")) if level_of_micro_focus(given).is_some_and(|l| l <= 15) => Refused(RETURN_CODE_8_BEFORE_16),
        ("RTNCODESIZE", Some("8")) => rule("run.return-code", "\"s9(18)-comp-5\""),
        // HRCDRHCDIR8R: with these all receivers are rounded where a sending item is in floating point, and also where a
        // receiver is, but with OSVS ("compute numeric-field floating-field = 7.7 + 1" gives 9 with VSC2, 8 with OSVS).
        // A COMP-1 or COMP-2 item with ARITHMETIC"MF" is point UAR001, see `can_compute_with` in cobaltite-ir.
        ("FPROUNDING", Some("COBOL370" | "ENTCOBOL" | "MVS" | "OS390" | "VSC2")) => Effect::RoundsAfterFloating { sending: true, receiving: true },
        ("FPROUNDING", Some("OSVS")) => Effect::RoundsAfterFloating { sending: true, receiving: false },
        ("FPROUNDING", Some("ISO2002")) => Effect::RoundsAfterFloating { sending: false, receiving: false },
        ("NOFPROUNDING", _) if is_plain => Effect::RoundsAfterFloating { sending: false, receiving: false },
        // HRCDRHCDIR9A: the names of copybooks are cut to so many characters, which the parser does,
        // see `copy_names` in cobaltite-grammars.
        ("TRUNCCOPY", Some(length)) => match length.parse::<u8>() {
            Ok(8..) => Effect::None,
            _ => Refused("as its value is a number of characters from 8 to 255 (HRCDRHCDIR9A)"),
        },
        ("TRUNCCALLNAME", Some(length)) => match length.parse::<usize>() {
            Ok(length @ 1..) => Effect::CallNamesCut(Some(length)),
            _ => Refused("as its value is a length of at least 1 (HRCDRHCDIR99)"),
        },
        ("NOTRUNCCALLNAME", _) if is_plain => Effect::CallNamesCut(None),
        // HRCDRHCDIR27: the extensions tried in turn for a copybook named without one, up to 25 of up to
        // 10 characters, which the parser does, see `copy_extensions` in cobaltite-grammars.
        ("COPYEXT", Some(list)) if list.split(',').count() <= 25 && list.split(',').all(|e| e.trim().len() <= 10) => Effect::None,
        ("COPYEXT", Some(_)) => Refused("as it lists up to 25 extensions of up to 10 characters (HRCDRHCDIR27)"),
        // HRCDRHCDIRCQ: the folders which the compiler looks in for copybooks in place of those of COBCPY, parted by
        // semicolons, which the parser does (`Dialect::copy_later` in cobaltite-grammars); "$SET: なし". An
        // environment variable cannot be its parameter, the page says, though it writes its default as
        // COPYPATH($COBCPY): what the compiler does with another, the page does not tell. Nor what an empty folder
        // in the list is. COPYPATH($COBCPY) itself, the default each edition writes, is the folders of COBCPY. Before
        // 2.3 Update 2 the directive is for .NET and "無効" for native code (HRCDRHCDIRCQ of 2.1 to 2.3 Update 1), so
        // neither is refused there.
        ("COPYPATH", Some(list)) if list == "$COBCPY" || copy_path_without_effect(given) => {
            Effect::OnlyOutside("in the source, as its page does not let it be in $SET (HRCDRHCDIRCQ: \"$SET: なし\")")
        }
        ("COPYPATH", Some(list)) if list.contains('$') => {
            Refused("with an environment variable other than its default COPYPATH($COBCPY), as its page says that one cannot be its parameter, and does not tell what the compiler does with one (HRCDRHCDIRCQ)")
        }
        // On UNIX colons part the folders too, from 10.0 on (`directives::copy_path_parts`).
        ("COPYPATH", Some(list)) => match crate::directives::copy_path_parts(list, given.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")), given.platform) {
            (_, Some(why)) => Refused(why),
            (parts, None) if parts.iter().any(|f| f.trim().trim_matches(['"', '\'']).is_empty()) => Refused("with an empty folder in its list, as its page does not tell what one is (HRCDRHCDIRCQ)"),
            _ => Effect::OnlyOutside("in the source, as its page does not let it be in $SET (HRCDRHCDIRCQ: \"$SET: なし\")"),
        },
        ("NOCOPYPATH", None) => Effect::OnlyOutside("in the source, as its page does not let it be in $SET (HRCDRHCDIRCQ: \"$SET: なし\")"),
        ("DPCINSUBSCRIPT", _) if is_plain => Effect::CommaInSubscripts(true),
        ("NODPCINSUBSCRIPT", _) if is_plain => Effect::CommaInSubscripts(false),
        // The grammars take its words away, see WordDirectives in cobaltite-grammars.
        ("MF" | "MFLEVEL" | "LANGLEVEL", _) if is_plain => Effect::MfAlone,
        // HRCDRHCDIR4E: the words, which the grammars choose, the length of data names, and DBCS and DBSPACE (`take_dbcs`).
        // The page of each release names the levels up to its own.
        // "It is not possible to set MF"11" unless EARLY-RELEASE has already been set", which is refused (UDI027).
        ("MF" | "MFLEVEL" | "LANGLEVEL", Some("11")) if is_net_express_3(given) => Refused(MF_11_WITHOUT_BOOK_NE_3),
        ("MF" | "MFLEVEL" | "LANGLEVEL", Some("11")) if matches!(given.mf_level(), Some(10 | 11)) => {
            Refused("as it cannot be set unless EARLY-RELEASE has been, which is not supported, and the default is \"10\" (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1)")
        }
        ("MF" | "MFLEVEL" | "LANGLEVEL", Some(n)) => match n.parse::<u8>() {
            Ok(level) if n.bytes().all(|b| b.is_ascii_digit()) && (1..=given.mf_level().unwrap_or(24)).contains(&level) => Effect::MfLevel(level),
            _ => Refused("as its value is a level from 1 to that of the release, 24 at most (HRCDRHCDIR4E)"),
        },
        ("NOMF" | "NOMFLEVEL" | "NOLANGLEVEL", _) if is_plain => Effect::NoMf(true),
        ("FOLDCALLNAME", Some("UPPER")) => Effect::FoldCallNames(true),
        ("FOLDCALLNAME", Some("LOWER")) => Effect::FoldCallNamesToLower,
        ("NOFOLDCALLNAME", _) if is_plain => Effect::FoldCallNames(false),
        // The syntax has "case" after both names, never the name alone, from Object COBOL 4.1 (cyadir) to 11.0.
        ("FOLDCALLNAME", _) => Refused("as it needs a value, FOLDCALLNAME\"UPPER\" or FOLDCALLNAME\"LOWER\" (HRCDRHCDIR3F)"),
        // The names of copybooks, which the parser folds, see `fold_copy_name` in cobaltite-grammars.
        ("FOLDCOPYNAME", Some("UPPER" | "LOWER")) => Effect::None,
        ("FOLDCOPYNAME", _) => Refused("as it needs a value, FOLDCOPYNAME\"UPPER\" or FOLDCOPYNAME\"LOWER\" (HRCDRHCDIR3G)"),
        ("HOSTNUMMOVE", _) if is_plain => Effect::HostNumMove(true),
        ("NOHOSTNUMMOVE", _) if is_plain => Effect::HostNumMove(false),
        ("HOSTNUMCOMPARE", _) if is_plain => Effect::HostNumCompare(true),
        ("NOHOSTNUMCOMPARE", _) if is_plain => Effect::HostNumCompare(false),
        ("PERFORMTYPE", Some("MF")) => Effect::PerformDepth(None),
        ("PERFORMTYPE", Some("OSVS" | "VSC2" | "COBOL370" | "COB370" | "ENTCOBOL" | "OS390")) => Effect::PerformDepth(Some(2)),
        ("PERFORMTYPE", Some("RM")) => Effect::PerformDepth(Some(1)),
        // Only the page of DIALECT"MVS" names it (HRCDRHCDIRB8 of Visual COBOL 11.0); that of
        // PERFORM-TYPE in 11.0 and those of Server Express 1.0, 2.0 and 2.2 SP1 and Object COBOL 4.1 do not.
        ("PERFORMTYPE", Some("MVS")) => unsettled(crate::unspecified::registry().decide("UDI061", &given.unspecified), "as no page tells what it does (HRCDRHCDIRB8, HRCDRHCDIR53)"),
        ("STICKYPERFORM", _) if is_plain => Effect::StickyPerform(true),
        ("NOSTICKYPERFORM", _) if is_plain => Effect::StickyPerform(false),
        ("AREACHECK", _) if is_plain => Effect::AreaCheck(true),
        ("NOAREACHECK", _) if is_plain => Effect::AreaCheck(false),
        ("STICKYLINKAGE", Some("1")) => Effect::KeepLinks(true),
        // HRCDRHCDIR6S: with "2" a call keeps the links of all records of the LINKAGE SECTION, also of the parameters
        // which it does not pass, unless the program is in its initial state (at its first call, after a CANCEL).
        ("STICKYLINKAGE", Some("2")) => Effect::KeepAllLinks,
        ("NOSTICKYLINKAGE", _) if is_plain => Effect::KeepLinks(false),
        // ADV "has no effect unless FILETYPE"11" is set" (HRCDRHCDIR7J of Visual COBOL 8.0 and
        // 11.0, cyadir of Object COBOL 4.1 and Server Express 1.0 and 2.0), and FILETYPE"11" is
        // refused: to be looked at again when it is supported.
        ("ADV" | "NOADV", _) if is_plain => Effect::None,
        ("DYNAM", _) if is_plain => Effect::IgnoreCancel(false),
        ("NODYNAM", _) if is_plain => Effect::IgnoreCancel(true),
        ("MAPNAME", _) if is_plain => Effect::MapNames(true),
        ("NOMAPNAME", _) if is_plain => Effect::MapNames(false),
        ("BYTEMODEMOVE", _) if is_plain => Effect::ByteModeMove(true),
        // GUID-4C982429: "GOBACK" makes EXIT PROGRAM act as GOBACK, which in a called program is as
        // EXIT PROGRAM (HRLHLHPDF908), so that only the main program differs, where it ends the run.
        ("EXITPROGRAM", Some("ANSI")) => Effect::ExitProgramGoesBack(false),
        ("EXITPROGRAM", Some("GOBACK")) => Effect::ExitProgramGoesBack(true),
        // GUID-E8684D0C: "1" stops the run at a file status greater than 2 even with FILE STATUS, "2" at an invalid key
        // too, unless a declarative or INVALID KEY handles it. Without a number the page does not tell which.
        ("RMFILEERRORS", Some("1")) => Effect::RmFileErrors(1),
        ("RMFILEERRORS", Some("2")) => Effect::RmFileErrors(2),
        ("RMFILEERRORS", None) if is_plain => unsettled(crate::unspecified::registry().decide("UDI028", &given.unspecified), "as its page does not tell what it does without a number"),
        ("NORMFILEERRORS", _) if is_plain => Effect::RmFileErrors(0),
        ("DISPLAYAT", Some(colours)) => match colours.split_whitespace().map(|c| c.parse::<u8>().ok().filter(|c| *c <= 15)).collect::<Vec<_>>()[..] {
            [Some(fore), Some(back)] => Effect::DisplayAt(Some((fore, back))),
            _ => Refused("as its value has to be two colours from 0 to 15"),
        },
        ("NODISPLAYAT", _) if is_plain => Effect::DisplayAt(None),
        ("SIGNDISCARD", _) if is_plain => Effect::SignDiscard(true),
        ("NOSIGNDISCARD", _) if is_plain => Effect::SignDiscard(false),
        ("COMMANDLINELINKAGE", _) if is_plain => Effect::CommandLineLinkage(true),
        ("NOCOMMANDLINELINKAGE", _) if is_plain => Effect::CommandLineLinkage(false),
        ("DECLARE", Some("1")) => Effect::DeclareInLocalStorage(true),
        ("DECLARE", Some("2")) => Effect::DeclareInLocalStorage(false),
        ("DECLARE", _) => Refused("as its value has to be 1 or 2"),
        ("INITBYTYPE", _) if is_plain => Effect::InitByType(true),
        ("NOINITBYTYPE", _) if is_plain => Effect::InitByType(false),
        ("RESTRICTGOTO", _) if is_plain => Effect::RestrictGoTo(true),
        ("NORESTRICTGOTO", _) if is_plain => Effect::RestrictGoTo(false),
        // GUID-941DC9BB, HRCDRHCDIR0H: whether calling convention 8 is suppressed in CALL statements of .gnt files
        // on 32-bit Intel x86, which are not made here. GUID-333747C2: how the FCDs of SYSIN, SYSOUT and SYSPUNCH
        // are aligned in memory, which no program here sees.
        ("GNTLITLINKSTD" | "NOGNTLITLINKSTD" | "FCDALIGN" | "NOFCDALIGN", _) if is_plain => Effect::None,
        // GUID-AFB39961: "1", the default, is the fixed EBCDIC order of NATIVE"EBCDIC"; "2" that of the CODESET
        // table which the environment variable MFCODESET sets, which differs between UNIX and Windows.
        ("EBCCOLSEQ", Some("1")) => Effect::None,
        ("EBCCOLSEQ", Some("2")) => Refused("as the order is that of the code set table which MFCODESET sets, which differs between UNIX and Windows"),
        // GUID-F509BF2B: which mainframe sort module is emulated, DFSORT by default. The page names them only.
        ("SORTTYPE", Some("DFSORT")) => Effect::None,
        ("SORTTYPE", Some("SYNCSORT")) => unsettled(crate::unspecified::registry().decide("UDI029", &given.unspecified), "as its page does not tell what differs from DFSORT"),
        // Their pages tell that they are supported only for JVM COBOL (GUID-DEF6AB39, GUID-874F9C72, GUID-1A961A27),
        // which is not made here; the defaults change nothing.
        ("METHODDEFAULT", Some(m)) if m.eq_ignore_ascii_case("REFERENCE") => Effect::None,
        ("NOCHECKREFMOD" | "NOMAINFRAMEFLOATINGPOINT", _) if is_plain => Effect::None,
        // CHECKREFMOD by the page of each product, which 2.3 does not restrict (see `checkrefmod_refused`).
        ("CHECKREFMOD", _) if is_plain => checkrefmod_refused(given),
        ("METHODDEFAULT" | "CHECKREFMOD" | "MAINFRAMEFLOATINGPOINT", _) => Refused("which its page tells is supported only for JVM COBOL"),
        // GUID-9803B53C: with FCDCAT a file is accessed with what the catalog of Enterprise Server has on it.
        ("NOFCDCAT", _) if is_plain => Effect::None,
        ("FCDCAT", _) if is_plain => Refused("as it uses the catalog of Enterprise Server, which is not here"),
        // HRCDRHCDIR92: reserved for the COBOL system, set for the 64-bit environment; NOP64 sets RTNCODE-SIZE"4",
        // P64 RTNCODE-SIZE"8" and FCD3. With P64 programs "manipulate 64-bit pointers" (the same page), so POINTER
        // has 8 bytes, and PROCEDURE-POINTER as well ("with a mainframe dialect or the P64 directive, 8 bytes",
        // HRLHLHCLANU945 of Visual COBOL and Enterprise Developer 8.0 to 11.0), and PROGRAM-POINTER, which is one
        // (HRLHLHPDF40Q), and THREAD-POINTER, which holds a thread handle (rules/MF.toml).
        // An object reference keeps 4 (rules/MF.toml), INDEX too, as only AMODE"64" gives it 8
        // (HRLHLHPDF40Q). RETURN-CODE becomes S9(18) COMP by the level and the platform, see `p64_return_code`.
        // NOP64 gives addresses 4 bytes back, and a PROCEDURE-POINTER which P64 made 8 bytes long too; one which
        // COBOL370 made so keeps them, as P64 then leaves it alone.
        ("NOP64", _) if is_plain && set_by(given, "storage.procedure-pointer", "P64") => rules(&[
            ("run.return-code", "\"s9(9)-comp-5\""),
            ("storage.address", "4"),
            ("storage.usage.THREAD-POINTER", "4"),
            ("storage.procedure-pointer", "4"),
            ("storage.usage.PROGRAM-POINTER", "4"),
        ]),
        ("NOP64", _) if is_plain => rules(&[("run.return-code", "\"s9(9)-comp-5\""), ("storage.address", "4"), ("storage.usage.THREAD-POINTER", "4")]),
        ("P64", _) if is_plain => {
            let mut all = vec![("run.return-code", p64_return_code(given)), ("storage.address", "8"), ("storage.usage.THREAD-POINTER", "8")];
            if given.storage.procedure_pointer != Some(8) {
                all.extend([("storage.procedure-pointer", "8"), ("storage.usage.PROGRAM-POINTER", "8")]);
            }
            // It sets INTLEVEL"5" at once (cyadir of Server Express 2.0 to 5.1, HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2
            // Update 1); no page tells that NOP64 takes it back.
            if intlevel_counts(given) {
                all.extend(intlevel(given, true));
            }
            rules(&all)
        }
        // HRCDRHCDIR7K: a level, REQUIRED or OPTIONAL, and a severity, of each at most one; what is left out has its default.
        ("PROTOTYPE", Some(value)) => prototype_check(value, given),
        // GUID-D7ABC936: how PIC U items are displayed; such items are not supported, so that neither changes anything.
        ("DISPLAYPICU", Some(f)) if f.eq_ignore_ascii_case("ANSI") || f.eq_ignore_ascii_case("UTF8") => Effect::None,
        ("NOBYTEMODEMOVE", _) if is_plain => Effect::ByteModeMove(false),
        ("HOSTCONTZERO", _) if is_plain => Effect::LengthFromCatalog(true),
        ("NOHOSTCONTZERO", _) if is_plain => Effect::LengthFromCatalog(false),
        ("RDW", _) if is_plain => Effect::RecordWords(true),
        ("NORDW", _) if is_plain => Effect::RecordWords(false),
        // ZWB "affects the range of comparisons that HOST-NUMCOMPARE applies to": with it only
        // those of unsigned items (cyadir of Server Express 2.0; Visual COBOL 11.0 tells only that it
        // is not for users, HRCDRHCDIR9B). HOST-NUMCOMPARE stops the program at any comparison
        // which it can apply to, so that this changes nothing here.
        ("ZWB" | "NOZWB", _) if is_plain => Effect::None,
        // Only the length of the records of SYSPUNCH (HRCDRHCDIR7I), which DISPLAY UPON SYSPUNCH
        // writes, refused for Micro Focus.
        ("SYSPUNCH", Some(length)) if length.parse::<usize>().is_ok_and(|n| n > 0) => Effect::None,
        // The module which the environment variable COBFSTATCONV names converts the file statuses
        // (HRCDRHCDIR1W; cyadir of Server Express 2.0 and Object COBOL 4.1, whose §4.6.1 of fhstat says it
        // is called only when the variable is set), or since then the program which CONVERTSTATUS of the
        // file handler names, hoststat for the statuses of IBM, which no manual lists (BKFHFHFSTAS007 and
        // HRFLRHEXFH0V of Enterprise Developer 11.0, fhfsta of REUZE Developer 6.0d; searched on the web
        // on 2026-12-17, see docs/dialects/compatibility/README.md).
        ("COBFSTATCONV", _) if is_plain => Refused("as the module which the environment variable COBFSTATCONV names is not called"),
        // The record area of a file is there only while the file is open, and using it else "may"
        // give COBRT203 or COBRT114 (HRCDRHCDIR8S), whose pages (HRERRHRERR4D, 2B) name it only as one of
        // their possible causes (searched on the web on 2026-12-17, see docs/dialects/compatibility/README.md).
        ("HOSTFD", _) if is_plain => Refused("as the record area of a file is there only while the file is open, which is not followed here"),
        // ACCEPT and DISPLAY become READ and WRITE of a file (HRCDRHCDIR3O, HRCDRHCDIR4Z, and
        // cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1, which add the code of the characters; Object
        // COBOL 4.1 also that the files are line sequential and longer records are cut, for SYSIN). No version tells
        // when the file is opened and closed, nor what a shorter record or an
        // ACCEPT at the end of the file does.
        ("INDD" | "OUTDD", _) => unsettled(crate::unspecified::registry().decide("UDI030", &given.unspecified), "as the manuals do not tell when the file is opened and closed, nor what happens to what does not fit the records or at the end of the file"),
        // Up to level 10 there is no DIALECT (cyadir of Object COBOL 4.1). Before level 16 MF and ANS85 set what the books
        // of their products give (MF_OLD_DIALECTS, T0420); all other dialects are refused there for what they set.
        ("DIALECT", Some(_)) if level_of_micro_focus(given).is_some_and(|l| l <= 10) => Refused(DIALECT_CAME_WITH_LEVEL_11),
        ("DIALECT", Some(_)) if old_dialect.is_some() => old_dialect.expect("the guard checked it"),
        // DIALECT"RM" came with 2.3 Update 1 (GUID-FFB75D4D); not in Server Express and Net Express (levels 11 to 15).
        ("DIALECT", Some(dialect)) if dialect.eq_ignore_ascii_case("RM") && (level_of_micro_focus(given).is_some_and(|l| l < 18) || product_before(given, "VC-2.3-U1")) => {
            Refused(RM_CAME_WITH_2_3_UPDATE_1)
        }
        // DOSVS has no page in 2.1 and 2.2 (level 16).
        ("DIALECT", Some(dialect)) if dialect.eq_ignore_ascii_case("DOSVS") && dialect_book(given) == Some(DialectBook::Ed21To22) => Refused(DOSVS_WITHOUT_PAGE),
        // The pages of 2.1 to 2.3 Update 2 name the dialects of COBOL/370 both ways: COBOL370 in the list of the DIALECT page of 2.1
        // to 2.3 (HRCDRHCDIR2P), DIALECT"COB370", "COB371" and "COB372" on their own page (HRCDRHCDIRB3 of 2.1 to 2.3 Update 2, whose
        // English title is "COB370, COB371 and COB372 DIALECT settings"; the DIALECT page of 2.3 Update 1 and 2 lists that title).
        // Both names are taken there for the same list; from 3.0 on that page has COBOL370 to COBOL372 (HRCDRHCDIRB3 of 3.0 to
        // 11.0), and before 2.1 the list of DIALECT has COBOL370 (cyadir of Server Express 4.0 SP2). Which name the compiler of
        // 2.1 to 2.3 Update 2 takes is not settled, but no program depends on it: each of these lists sets COBFSTATCONV, which
        // is refused here, so the dialect is refused by either name. Should COBFSTATCONV ever be done, this is to become a point
        // of the registry of unspecified behaviour (docs/evidence/micro-focus.md, T0401).
        ("DIALECT", Some(dialect)) if dialect_book(given).is_some_and(|b| b <= DialectBook::Ed23U1To23U2) && cob370_of_2x(dialect).is_some() => {
            let name = cob370_of_2x(dialect).unwrap_or_default();
            Effect::Dialect(name, micro_focus_dialect_of(name, given).unwrap_or_default())
        }
        ("DIALECT", Some(dialect)) => match micro_focus_dialect_of(dialect, given) {
            Some(directives) => Effect::Dialect(micro_focus_dialect_name(dialect), directives),
            None => Refused(""),
        },
        // The grammars do it, see `Dialect::comments_by_sequence_numbers_after` in
        // cobaltite-grammars.
        ("MFCOMMENT" | "NOMFCOMMENT" | "ALTCOMMENT" | "NOALTCOMMENT", _) if is_plain => Effect::None,
        // The grammars do it, see `ReservedWords` in cobaltite-grammars (GUID-EBF6F038).
        ("OOCTRL", _) if !is_plain => object_controls(&s.arguments.concat(), &given.unspecified),
        ("ACUUNDERSCORE" | "NOACUUNDERSCORE", _) if is_plain => Effect::None,
        // The grammars do it, see `Dialect::pipe_comments_after` in cobaltite-grammars (GUID-200F1867).
        ("ACUCOMMENT" | "NOACUCOMMENT", _) if is_plain => Effect::None,
        // The source is read so, see `Dialect::local_formats_after` in cobaltite-grammars (GUID-7E443122).
        ("LOCALSOURCEFORMAT" | "NOLOCALSOURCEFORMAT", _) if is_plain => Effect::None,
        // The source is read so, see `Dialect::characters_after` in cobaltite-grammars (GUID-F58A04C3, GUID-4B78F3D5).
        ("EOF1A" | "NOEOF1A" | "NULLESCAPE" | "NONULLESCAPE", _) if is_plain => Effect::None,
        // The grammars change the words, see `Dialect::set_words` in cobaltite-grammars.
        ("ADDRSV" | "ADDSYN" | "MAKESYN" | "OVERRIDE" | "REMOVE", _) => Effect::None,
        // DBCS, DBSPACE and DBCHECK are taken by `Settings::take_dbcs`. DBCS without a level is not told
        // (HRCDRHCDIR2I).
        ("DBCS", None) if is_plain => unsettled(crate::unspecified::registry().decide("UDI062", &given.unspecified), "as its page does not tell which level DBCS without a number is (HRCDRHCDIR2I)"),
        ("NODBCS" | "NODBCHECK" | "NODBSPACE" | "DBSPACE", _) if is_plain => Effect::None,
        // DBSPACE"MIXED" too, whose comparisons with SPACE lowering makes `Condition::MixedTexts` of cobaltite-ir (HRCDRHCDIR2J).
        // Not before 2.3 Update 1 (HRCDRHCDIR2J of ED23 and ED23U1).
        ("DBSPACE", Some("MIXED")) if level_of_micro_focus(given).is_some_and(|l| l < 18) || product_before(given, "VC-2.3-U1") => Refused(MIXED_CAME_WITH_2_3_UPDATE_1),
        ("DBSPACE", Some("MIXED")) => Effect::None,
        // XML GENERATE and XML PARSE are those of XMLSS, the default (GUID-958A71F1); COMPAT is refused. PRESERVECASE,
        // the default, keeps the case of the names, and NOPRESERVECASE upper-cases those of XML GENERATE (HRCDRHCDIRC9).
        ("XMLPARSE", Some("XMLSS")) => Effect::None,
        ("PRESERVECASE", _) if is_plain => Effect::PreserveCase(true),
        // Where copybooks are looked for first, the folder of the source or the current one
        // (GUID-FBE3DF53 of Visual COBOL 11.0), is done by the dialect of the grammars, as COPYEXT
        // is. No name of a source is given without its extension (HRCDRHCDIR4X).
        ("COPYSEARCH", Some("MF" | "RM" | "RM-EXPANDED")) | ("OSEXT", Some(_)) => Effect::None,
        // How -INC and ++INCLUDE find their files (GUID-EDF17D22) and whether ++INCLUDE counts in comment lines
        // (GUID-5E14B067) are done by `CopyInclude::library_include` of cobaltite-parser, which does not include
        // the file with INC-FORMAT"MAINFRAME", as its page does not tell which file a name is; the semantics then
        // refuse the program, as for any -INC or ++INCLUDE not applied.
        ("INCFORMAT", Some("PC" | "MAINFRAME")) => Effect::None,
        ("PANVALETINCLUDESINCOMMENTS" | "NOPANVALETINCLUDESINCOMMENTS", _) if is_plain => Effect::None,
        // Only warnings, COBCH1663 and COBCH1664 (GUID-09B6A8E7).
        ("SHOWPERFORMOVERLAP" | "NOSHOWPERFORMOVERLAP", _) if is_plain => Effect::None,
        // The source is read so, see `Dialect::line_end_literals_after` in cobaltite-grammars
        // (GUID-134D0D5E); the semantics refuse what its page does not tell.
        ("ALPHALITCONT", Some("MARGIN" | "CR")) => Effect::None,
        // How b"" literals are taken, as numbers or as booleans, "$SET: Any" (GUID-9B910ADC): see
        // `Program::boolean_literals` of cobaltite-semantics. As numbers they are refused.
        ("BINLIT", Some("NUMERIC")) => Effect::BinaryLiterals(false),
        ("BINLIT", Some("BOOLEAN")) => Effect::BinaryLiterals(true),
        // XOPEN reserves the words of X/Open, which the grammars do (`WordDirectives` in cobaltite-grammars),
        // sets RTNCODE-SIZE"4" at once, and at level 4 DBCS"3" (see `Settings::take_dbcs`); without a level it
        // is XOPEN"4" (HRCDRHCDIR7E).
        ("XOPEN", None | Some("3" | "4")) => rule("run.return-code", "\"s9(9)-comp-5\""),
        ("XOPEN", _) => Refused("as its level is 3 or 4 (HRCDRHCDIR7E)"),
        // The grammars take its words, see `WordDirectives` in cobaltite-grammars.
        ("DG", _) if is_plain => Refused("as what it changes for Data General Interactive COBOL 1.3, such as the switches A to Z and the locks of files (HRLHLHDDGI01), is not done here"),
        ("DG", _) => Refused("as it has no parameter (HRCDRHCDIR2O)"),
        // National items are refused for Micro Focus in any case, see `needs_national` in cobaltite-ir, so
        // their byte order changes nothing (HRCDRHCDIR8B).
        ("UNICODE", Some("PORTABLE")) => Effect::None,
        // Spaces in numeric items of USAGE DISPLAY are zeros where a statement compiled with it uses their value; each
        // statement has its own (HRCDRHCDIR64: "$SET: Any", Phase Both), see `Program::spaces_zero` of cobaltite-semantics.
        ("SPZERO", _) if is_plain => Effect::SpacesZero(true),
        ("NOSPZERO", _) if is_plain => Effect::SpacesZero(false),
        // The grammar takes a comment entry after the program name with it, and AS and the attributes without
        // it (HRCDRHCDIR94, HRLHLHPDFX02), see `WordDirectives` in cobaltite-grammars.
        ("PROGIDCOMMENT", _) if is_plain => Effect::None,
        // The empty value: `()` in the diagrams of Object COBOL 4.1 to 2.3 and in the comments of every version, `""` in the
        // diagrams from 2.3 Update 1 on (`value_missing_at_level`), where parentheses can stand for quotes as in any
        // directive (HRCDRHCDIR0X). None of the two and no name is refused.
        // A blank between the quotes is neither the empty value nor a name.
        ("ASSIGNPRINTER", Some("")) if has_blank_value(s) => Refused("as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)"),
        ("ASSIGNPRINTER", Some("")) => Effect::NamesPrinterFiles(true),
        ("ASSIGNPRINTER", None) if is_plain && s.text.ends_with(')') => Effect::NamesPrinterFiles(true),
        ("ASSIGNPRINTER", None) => Refused("as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)"),
        // Quotes with nothing between them within parentheses are on no page, and name no file.
        // "The filename can be fully specified, including a path-name, base-name, and extension" (sej1742953123279).
        ("ASSIGNPRINTER", Some(_)) => written_parameter(s).filter(|name| !name.is_empty()).map_or(Refused("as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)"), Effect::PrinterFile),
        ("NOASSIGNPRINTER", _) if is_plain => Effect::NamesPrinterFiles(false),
        // Also `PRINT-EXT("")`, quotes with nothing between them within parentheses.
        ("PRINTEXT", Some(_)) => written_parameter(s).filter(|e| !e.is_empty()).map_or(Refused("as its value is an extension (HRCDRHCDIR58)"), |e| Effect::PrintExtension(Some(e))),
        ("NOPRINTEXT", _) if is_plain => Effect::PrintExtension(None),
        ("FILETYPE", Some(t)) if t != "0" => Refused("as files are not written in other formats than the default here (HRCDRHCDIR37)"),
        ("DB2", _) => Refused("as EXEC SQL is not turned into calls of DB2 LUW here (HRCDRHCDIR7Z)"),
        ("PCOMP", _) => Refused("as no program of the user is called to precompile the source here (HRCDRHCDIRC1)"),
        ("XMLGEN", _) => Refused("as no XML model file is written for the XML Extensions here (GUID-50F7918A)"),
        ("HOSTRW", _) if is_plain => Refused("as files of the report writer are not written with ASA characters here, nor is FILETYPE\"11\" (GUID-AD0BD38F)"),
        ("EXECSQLFLAG", _) => Refused("as EXEC statements are not checked as the DB2 preprocessor or coprocessor has them here (GUID-48D65E8D)"),
        ("ACUOPT", _) => Refused("as the options of the compiler of ACUCOBOL-GT are not read here (GUID-3597A3CB)"),
        // OLDNEXTSENTENCE (HRCDRHCDIR4Q), ALPHASTART (HRCDRHCDIR15) and OLDBLANKLINE (HRCDRHCDIR4O), see cobaltite-ir.
        ("OLDNEXTSENTENCE", _) if is_plain => Effect::NextSentenceContinues(true),
        ("NOOLDNEXTSENTENCE", _) if is_plain => Effect::NextSentenceContinues(false),
        // "integer: the number to be used", from which the positions in an ALPHABET clause are counted (HRCDRHCDIR15;
        // cyadir of Object COBOL 4.1 and Server Express 4.0 SP2): "1" for ANSI, "0" in its example, and any other as the
        // page defines it. The summary in HRLHLHPDF205, "can begin with 0 or with 1", names those two and refuses none.
        ("ALPHASTART", Some(n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => match n.parse::<u8>() {
            Ok(start) => Effect::AlphabetStart(start),
            Err(_) => Refused(ALPHASTART_ABOVE_255),
        },
        ("ALPHASTART", _) => Refused("as its value is a number (HRCDRHCDIR15)"),
        // HRCDRHCDIR6W: "1" for ANSI, "0" for older products, which numbers from 0 (`bee is 67` is C); see cobaltite-ir.
        // "integer: the number to use", from which the positions of SYMBOLIC CHARACTERS are counted (HRCDRHCDIR6W;
        // cyadir of Object COBOL 4.1): "1" for ANSI, "0" for older products, and any other as the page defines it.
        ("SYMBSTART", Some(n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => match n.parse::<u8>() {
            Ok(start) => Effect::SymbolStart(start),
            Err(_) => Refused(SYMBSTART_ABOVE_255),
        },
        ("OLDBLANKLINE", _) if is_plain => Effect::OldBlankLine(true),
        ("NOOLDBLANKLINE", _) if is_plain => Effect::OldBlankLine(false),
        // HRCDRHCDIRBD: "$SET: Initial", which the test of `does_same` in `Settings::take` keeps before the first
        // program; here, before the defaults, so that NONATIVE-FLOATING-POINT sets it back. Its default is
        // NONATIVE-FLOATING-POINT in all English pages (Server Express 5.1 WrapPack 2, Net Express 5.1 WrapPack 1, Visual
        // COBOL 8.0) and in the Japanese ones of Visual COBOL and Enterprise Developer; the Japanese cyadir of Server
        // Express 4.0 SP2, 5.0 and 5.1 says NATIVE-FLOATING-POINT, which the English original of 5.1 does not
        // (docs/evidence/README.md).
        ("NATIVEFLOATINGPOINT", _) if is_plain => Effect::NativeFloats(true),
        ("NONATIVEFLOATINGPOINT", _) if is_plain => Effect::NativeFloats(false),
        // HRCDRHCDIR8C (Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2, the same): without ON SIZE ERROR
        // a result too large for a DISPLAY, COMP-3 or COMP-6 target loses its high-order decimal digits, when no
        // source is in floating point, there is no ** or function and nothing has more than 31 digits; with ON SIZE
        // ERROR the target is unchanged. Otherwise the value is undefined (yaGIFm~isanvDJYFRzN45g), and the program
        // ends with an error then (`Unchecked` of cobaltite-runtime). "A $SET anywhere counts for the whole program": so
        // it is taken by `Settings::apply_to_file`, for the whole source (`is_for_file`).
        // Here, before the defaults, so that NOHOSTARITHMETIC sets it back.
        ("HOSTARITHMETIC", _) if is_plain => rule("run.size-error-decimal", "\"host-arithmetic\""),
        ("NOHOSTARITHMETIC", _) if is_plain => rule("run.size-error-decimal", "\"undefined\""),
        // HRCDRHCDIR3N (Visual COBOL 2.3 Update 2 to 11.0): an "integer", 0 to 21, and 22 to 255 reserved. It tells
        // only the format of indexed files, so it is taken, and an OPEN of an indexed file with a format other than "0"
        // or "8" (which "0" is the same as) is refused where it is (`Keyed::index_format` in cobaltite-ir). Before the
        // defaults, as a given "0" wins over the file handler configuration file. "2" cannot be with ANS85, which is
        // always in effect here (NOANS85 is refused), and the page does not tell what then happens.
        ("IDXFORMAT", Some("2")) => Refused(IDXFORMAT_2),
        ("IDXFORMAT", Some(n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && n.parse::<u8>().is_ok() => {
            Effect::IndexFormat(n.parse().expect("a number up to 255"))
        }
        ("IDXFORMAT", _) => Refused("as its value is an integer from 0 to 255 (HRCDRHCDIR3N)"),
        // The rest of the alphabetical list of Visual COBOL 11.0 (HRCDRHCDIR0W); their defaults are taken.
        _ if MF_DEFAULTS.iter().chain(MF_PAGE_DEFAULTS).any(is_default) => Effect::None,
        // For .NET or JVM COBOL only; native programs are as without them.
        (managed, _) if MF_MANAGED.contains(&managed) => Refused("as it is for programs compiled to .NET or JVM code, which this is not"),
        (no, _) if is_plain && no.strip_prefix("NO").is_some_and(|m| MF_MANAGED.contains(&m)) => Effect::None,
        // The object code, the intermediate code and the compiler itself (HRCDRHCDIR31, 38, 3T, 49, 9H; GUID-33E808B1,
        // which writes a class for Java to call the program).
        ("FASTLINK" | "NOFASTLINK" | "FIXOPT" | "NOFIXOPT" | "PROGIDINTNAME" | "NOPROGIDINTNAME" | "JAVACALLABLE" | "NOJAVACALLABLE", _) if is_plain => Effect::None,
        // Else INTLEVEL is for the intermediate code only.
        ("INTLEVEL", Some(n)) if intlevel_counts(given) && n.parse::<u32>().is_ok() => rules(&intlevel(given, is_long_intlevel(Some(n)))),
        ("INTLEVEL" | "LOCALCOUNT", _) | ("NOINTLEVEL", None) => Effect::None,
        // TRUNCINC cuts the names of ++INCLUDE in `CopyInclude::library_include` (HRCDRHCDIRCC). The others only
        // count for what is refused in any case: several threads on SYSOUT or OUTDD (HRCDRHCDIR82), the dialects of
        // the mainframe (GUID-D16C5A95), NLS (GUID-6508FD4C), PIC N with PIC X in STRING, UNSTRING and
        // INSPECT (HRCDRHCDIR4S; these statements are refused for DBCS items), and AMODE (HRCDRHCDIR9F).
        ("TRUNCINC", Some(length)) if !length.parse::<u16>().is_ok_and(|n| (8..=255).contains(&n)) => Refused("as its value is a number of characters from 8 to 255 (HRCDRHCDIRCC)"),
        ("TRUNCINC" | "DISPSIGN" | "NLSCURRENCYLENGTH" | "DATA", Some(_)) | ("NOTRUNCINC", None) => Effect::None,
        ("SHAREOUTDD" | "NOSHAREOUTDD" | "OLDSTRMIX" | "NOOLDSTRMIX", None) => Effect::None,
        // The internal ones which cannot be in the source (HRCDRHCDIR78 to 7A, 48). The files of directives of USE,
        // DIRECTIVES and DIR (HRCDRHCDIR74, 2R) are read in their place by `Directives::expand`, in the folder of
        // the project and in COBDIR (docs/using/input/README.md); they come here only where no folder is known.
        ("WB" | "WB2" | "WB3" | "LNKALIGN", _) => Refused("as its page does not let it be set in the source"),
        ("USE" | "DIRECTIVES" | "DIR", _) => Refused("as no folder is known here in which to look for its file of directives (HRCDRHCDIR74, 2R)"),
        // Files.
        ("CALLSORT", _) => Refused("as SORT and MERGE are done here, not by a program of the user (HRCDRHCDIR1P)"),
        ("DATACOMPRESS" | "KEYCOMPRESS", Some(_)) => Refused("as files are not compressed here (HRCDRHCDIR2E, 40)"),
        ("NODATACOMPRESS" | "NOKEYCOMPRESS", None) => Effect::None,
        ("IXNLSKEY" | "IXNUMKEY", _) => Refused("as the keys of indexed files are in the order of their characters here (HRCDRHCDIR3W, 3X)"),
        ("LOCKTYPE", _) => Refused("as locks are only those of the run here, not of other programs or in a file (HRCDRHCDIR4A)"),
        ("FCDREG", _) if is_plain => Refused("as the FCD and the key definition block of a file are not kept here (HRCDRHCDIR34)"),
        // The source.
        ("ACTUALPARAMS", _) => Refused("as parameterized classes are not supported here (HRCDRHCDIR11)"),
        // The source is read so, see `Dialect::directives_in_comments_after` in cobaltite-grammars (HRCDRHCDIR2S).
        ("DIRECTIVESINCOMMENTS" | "NODIRECTIVESINCOMMENTS", _) if is_plain => Effect::None,
        // NCHAR"2", and NCHAR and JAPANESE without a value, are taken by `Settings::take_dbcs` (HRCDRHCDIR4J,
        // HRCDRHCDIR8V); what needs the table of the double-byte characters which match those of one byte is
        // refused where a statement needs it (HRLHLHEDBC0Y), see cobaltite-ir. NCHAR"1" is for compatibility
        // with earlier Nihongo products, of which its page only tells how spaces are expanded.
        ("JAPANESE" | "NCHAR", None | Some("2")) => Effect::None,
        ("JAPANESE" | "NCHAR", Some("1")) => Refused("as NCHAR\"1\" is for compatibility with earlier Nihongo products, whose rules no page here describes beyond the expansion of spaces (HRCDRHCDIR4J)"),
        ("JAPANESE" | "NCHAR", _) => Refused("as its value is 1 or 2 (HRCDRHCDIR4J)"),
        // -INC and ++INCLUDE include their files, or are ignored with level 1 (HRCDRHCDIR8W, 93): see
        // `CopyInclude::library_include` of cobaltite-parser.
        ("LIBRARIAN" | "PANVALET", None | Some("1" | "2")) => Effect::None,
        ("OLDCOPY", _) if is_plain => unsettled(crate::unspecified::registry().decide("UDI031", &given.unspecified), "as its page does not tell which rules of the standard of 1968 COPY then follows (HRCDRHCDIR90)"),
        // What a program does, which the pages do not tell enough of.
        ("SYMBSTART", _) => Refused("as its value is a number (HRCDRHCDIR6W)"),
        // The preprocessor of CICS, for native COBOL; NOCICSECM is its default, and EXEC CICS is executed here
        // with either (HRCDRHCDIR9K of Enterprise Developer 11.0).
        ("CICSECM", _) => cics_ecm(s),
        ("NOCICSECM", None) => Effect::CicsEcm(None),
        ("CALLRECOVERY", _) => Refused("as recovering after an ABEND under a handler of CICS is not done here (HRCDRHCDIR1M)"),
        ("DATACONTEXT", _) if is_plain => Refused("as a program called again at a deeper link level of CICS does not get data of its own here (HRCDRHCDIR2D)"),
        ("CMPR2", _) if is_plain => unsettled(crate::unspecified::registry().decide("UDI032", &given.unspecified), "as its page does not tell what VS COBOL II release 2 does otherwise (HRCDRHCDIR8K)"),
        ("CURRENTDATE", _) => Refused("as the special register CURRENT-DATE of OS/VS COBOL is not supported here (HRCDRHCDIR2C)"),
        ("DEEDIT", _) => unsettled(crate::unspecified::registry().decide("UDI033", &given.unspecified), "as its page does not tell how the number is read when the picture of the sending item is not followed (HRCDRHCDIR2K)"),
        ("DEFAULTCALLS", _) => Refused(CALL_CONVENTION_NUMBER),
        ("FASTCALL", _) if is_plain => unsettled(crate::unspecified::registry().decide("UDI034", &given.unspecified), "as its page does not tell what EXIT PROGRAM does in the program which runs first (HRCDRHCDIR30)"),
        ("INITCALL", _) => unsettled(crate::unspecified::registry().decide("UDI035", &given.unspecified), "as its page does not tell whether the module is called at each entry or at the first (HRCDRHCDIR3Q)"),
        // GUID-757FB533: INITIAL"1", the default, fills the WORKING-STORAGE of an IS INITIAL program with DEFAULTBYTE
        // and then gives the items with VALUE their values, at each entry, which is done here (`is_initial` of
        // cobaltite-ir); with INIT-BY-TYPE it is an error, see `Settings::take`.
        ("INITIAL", Some("1")) => Effect::InitialOne,
        ("INITIAL", Some("2")) => unsettled(crate::unspecified::registry().decide("UDI036", &given.unspecified), "as with INITIAL\"2\" the items without VALUE are undefined (GUID-757FB533)"),
        ("LINKALIAS", _) => unsettled(crate::unspecified::registry().decide("UDI037", &given.unspecified), "as its page does not tell what happens when what it lets the compiler assume is wrong (HRCDRHCDIR0Z)"),
        // HRCDRHCDIR47: "a number up to 4", the bytes of a numeric literal passed BY VALUE without SIZE; "4" is the
        // default. HRLHLHPDF804 has the literal fill the system area, which with 8 bytes of addresses (P64) is
        // not the 4 of the default, and neither page tells which counts then.
        ("LITVALSIZE", Some("1" | "2" | "3" | "4")) if given.storage.address == Some(8) => {
            unsettled(crate::unspecified::registry().decide("UDI038", &given.unspecified), "with addresses of 8 bytes, as its page does not tell whether it or the system area of 8 bytes counts then (HRCDRHCDIR47, HRLHLHPDF804)")
        }
        // A given "4" is kept as such: P64 after it is then refused at the literal by cobaltite-ir, as P64 before it here.
        ("LITVALSIZE", Some(n @ ("1" | "2" | "3" | "4"))) => Effect::LiteralSize(Some(n.parse().expect("a digit"))),
        ("LITVALSIZE", Some(_)) => Refused("as its value is a number of bytes up to 4 (HRCDRHCDIR47)"),
        ("NLS", _) if is_plain => Refused("as programs do not take the locale here (HRCDRHCDIR4L)"),
        ("NUMPROC", _) => unsettled(crate::unspecified::registry().decide("UDI067", &given.unspecified), "as its page only tells that it is partly as AS/400 or ACOS COBOL (GUID-BF6AE898)"),
        ("NONUMPROC", None) => Effect::None,
        ("OLDREADINTO", _) if is_plain => unsettled(crate::unspecified::registry().decide("UDI039", &given.unspecified), "as the record area after a READ which fails is not told (HRCDRHCDIR4R)"),
        // The books of Visual Studio, for Windows, do not have the note.
        ("PROTECTLINKAGE", _) if is_plain && given.platform == Some(Platform::Unix) && given.mf_level().is_none_or(|level| level >= 20) => Refused("as it is not supported on UNIX (the note of HRCDRHCDIR5A from 5.0 on)"),
        ("PROTECTLINKAGE", _) if is_plain => unsettled(crate::unspecified::registry().decide("UDI040", &given.unspecified), "as the positions of a parameter which the caller does not pass are undefined (HRCDRHCDIR5A)"),
        ("SIGNFIXUP", _) if is_plain => unsettled(crate::unspecified::registry().decide("UDI068", &given.unspecified), "as its page only tells that it is partly as NUMPROC(NOPFD) of the mainframe (HRCDRHCDIR98)"),
        _ if source_format(s).is_some() => source_format(s).unwrap_or(Effect::None),
        _ if MF_DEFAULTS.iter().chain(MF_PAGE_DEFAULTS).any(is_default) || without_no(&name, MF_WITHOUT_EFFECT) => Effect::None,
        _ => Refused(""),
    }
}

/// [MF] Why IDXFORMAT"2" is refused (HRCDRHCDIR3N).
pub const IDXFORMAT_2: &str = "as with IDXFORMAT\"2\" ANS85, which is always in effect here, cannot be, and its page does not \
                               tell what the program then does (HRCDRHCDIR3N)";

/// [MF] Why OOCTRL(-F) is refused, the point UDI063: see [`object_controls`].
const OOCTRL_MINUS_F: &str = "as -F leaves the names of the methods which a program invokes in their case, for Java, and no page tells how a method of COBOL is found then";

/// [MF] Why OOCTRL(+G) is refused, the point UDI064: see [`object_controls`].
const OOCTRL_PLUS_G: &str = "as +G makes class data global to instances, which no page tells more of: not how names are found, nor which copy an object of a subclass reaches";

/// [MF] ALPHASTART above 255: the page takes any integer (HRCDRHCDIR15), but here the number of the first character
/// is kept in a byte, a limit of Cobaltite.
const ALPHASTART_ABOVE_255: &str = "as a number above 255 is not supported here: the page takes any integer (HRCDRHCDIR15), but Cobaltite does not yet count characters from it";

/// [MF] SYMBSTART above 255: the page takes any integer (HRCDRHCDIR6W), but here the number of the first position is
/// kept in a byte, a limit of Cobaltite.
const SYMBSTART_ABOVE_255: &str = "as a number above 255 is not supported here: the page takes any integer (HRCDRHCDIR6W), but Cobaltite does not yet count positions from it";

/// [MF] OOCTRL, "the language options for compiling native OO COBOL classes and interfaces"
/// (HRCDRHCDIR4U of Visual COBOL 8.0 and 11.0). Of the options, A (the OLE class library for
/// ActiveX controls), L (comments in the inheritance files .cls and .ins) and Q (IN and OF in the
/// verb signatures of method interface definitions, which are refused in any case) do not change
/// what a program does here. F and G are executed with their defaults, which all pages give
/// alike: +F, by which the names of methods are folded to lower case and so have no case; -G, as
/// class data global to instances is "not recommended" and kept "for compatibility with earlier
/// releases". What F and G do is told by no more than that, on the pages of OOCTRL in Object COBOL 4.1
/// (lrooxt, which has no F), Server Express 2.0 and 4.0 SP2 (cyadir, optrbl), Net Express 5.0
/// (lhooxt01) and Visual COBOL 11.0 (HRCDRHCDIR4U, HRLHLHOOXT01): -F is "for Java", whose
/// method names "are case-sensitive", and an INVOKE of a method of COBOL "must contain the
/// method-name contained in the METHOD-ID paragraph" (lrooxt of Object COBOL 4.1), of whose case
/// none tells; the class data which +G makes global is that which the class methods of the
/// format of the class body of OOCTRL(-N) reach (17.4 there). So -F and +G are refused.
/// P is kept, see `Settings::parameter_types`: the types are for COM, which a
/// program here does not reach, but +P limits the parameters to 31. W is kept, see
/// `Settings::object_working_storage`: its default is +W on the page of the directive of Visual
/// COBOL, but -W in the reference of native OO COBOL of the same version (HRLHLHOOXT01), in
/// those of Object COBOL 4.1, Net Express 3.0 to 4.0 and Server Express 2.0 (lrooxt) and in the
/// directives of Server Express 1.0 to 2.2 (cyadir).
fn object_controls(options: &str, policy: &crate::unspecified::Policy) -> Effect {
    let chars: Vec<char> = options.chars().collect();
    if chars.is_empty() || chars.len() % 2 != 0 {
        return Refused("as its options are each + or - and a letter");
    }
    let (mut working_storage, mut parameter_types, mut class_object) = (None, None, None);
    for pair in chars.chunks(2) {
        let on = match pair[0] {
            '+' => true,
            '-' => false,
            _ => return Refused("as its options are each + or - and a letter"),
        };
        match (pair[1].to_ascii_uppercase(), on) {
            ('A' | 'L' | 'Q', _) | ('F', true) | ('G', false) => {}
            ('P', p) => parameter_types = Some(p),
            ('W', w) => working_storage = Some(w),
            ('N', n) => class_object = Some(n),
            ('F', false) => return unsettled(crate::unspecified::registry().decide("UDI063", policy), OOCTRL_MINUS_F),
            ('G', true) => return unsettled(crate::unspecified::registry().decide("UDI064", policy), OOCTRL_PLUS_G),
            _ => return Refused("as the page has no such option"),
        }
    }
    match (working_storage, parameter_types, class_object) {
        (None, None, None) => Effect::None,
        (w, p, n) => Effect::ObjectControls(w, p, n),
    }
}

#[cfg(test)]
mod dump;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AfterTable, Comp1, DefaultSign, Dialect, MissingForUpdate, Precision, ProgramNames, Shown};

    fn refusals(dialect: Dialect, line: Line, place: Place) -> Vec<String> {
        Settings::new(Rules::of(dialect)).apply(&line, place)
    }

    /// `why`, the text of a refused directive which is the point `code` of the registry, with what the registry adds at the
    /// default level (ledger T0361).
    fn point(code: &str, why: &str) -> String {
        unsettled_why(crate::unspecified::registry().decide(code, &crate::unspecified::Policy::default()), why)
    }

    fn with(dialect: Dialect, line: Line) -> Settings {
        let mut s = Settings::new(Rules::of(dialect));
        assert_eq!(s.apply(&line, Place::BeforeAll), [""; 0], "{line:?}");
        s
    }

    fn cbl(text: &str) -> Settings {
        with(Dialect::Ibm, Line::Process(text.into()))
    }

    fn set(dialect: Dialect, text: &str) -> Settings {
        with(dialect, Line::Set(text.into()))
    }

    /// INIT of OpenESQL connects at the start with DB and PASS, which are kept in the case they are written in (ibk1742952485065,
    /// njx1742952484881, kwt1742952485167 of Visual COBOL 12.0); the last of each counts, DB= is not that of TARGETDB=, and
    /// INIT=PROT makes no connection, "exit handling code only".
    #[test]
    fn init_db_and_pass_of_open_esql_ibk1742952485065_njx1742952484881_kwt1742952485167() {
        let given = |text: &str| {
            let s = set(Dialect::MicroFocus, text);
            (s.open_esql.unwrap().init, s.sql_login.source, s.sql_login.login)
        };
        let some = |v: &str| Some(v.to_string());
        assert_eq!(given("SQL(TARGETDB=DB2 DB=MyDsn PASS=Me.Secret INIT)"), (true, some("MyDsn"), some("Me.Secret")));
        assert_eq!(given("SQL(DB=A DB=b INIT NODB PASS=X NOPASS)"), (true, None, None));
        assert_eq!(given("SQL(DB=A DB=b INIT NOINIT)"), (false, some("b"), None));
        for value in ["PROT", "P"] {
            assert_eq!(given(&format!("SQL(INIT={value} DB=D)")), (false, some("D"), None));
        }
        let refused = refusals(Dialect::MicroFocus, Line::Set("SQL(INIT=Z)".into()), Place::BeforeAll);
        assert!(refused[0].contains("with a value of INIT other than PROT or P (HRDBRHSQLO0P)"), "{refused:?}");
        // What is refused is shown without the password.
        let refused = refusals(Dialect::MicroFocus, Line::Set("SQL(INIT DB=D PASS=Me.Secret NIST)".into()), Place::BeforeAll);
        assert!(refused[0].contains("PASS=*** NIST)") && !refused[0].contains("Secret"), "{refused:?}");
    }

    #[test]
    fn reads_options() {
        let all = settings("TRUNC(BIN),ARITH (EXTEND) SQL('VERSION(AUTO), X') NOLIST A\"b c\"'d' .").unwrap();
        let all: Vec<(&str, Vec<&str>)> = all.iter().map(|s| (s.name.as_str(), s.arguments.iter().map(String::as_str).collect())).collect();
        let wanted: [(&str, Vec<&str>); 5] =
            [("TRUNC", vec!["BIN"]), ("ARITH", vec!["EXTEND"]), ("SQL", vec!["VERSION(AUTO), X"]), ("NOLIST", vec![]), ("A", vec!["B C", "D"])];
        assert_eq!(all, wanted);
        assert_eq!(settings("LIST TRUNC(BIN").unwrap_err(), "(BIN");
        assert_eq!(settings("LIST = 5").unwrap_err(), "= 5");
    }

    #[test]
    fn ibm_options() {
        let s = cbl("LIST,MAP NOOPT TRUNC(BIN) ARITH(EXTEND) APOST DS(S) INTDATE(LILIAN)");
        let run = s.rules.run;
        assert_eq!((run.cuts_binaries, run.precision, run.max_digits), (Some(false), Some(Precision::Limited31), Some(31)));
        assert_eq!((run.quote_is_apostrophe, run.shown, run.has_lilian_dates), (Some(true), Some(Shown::SignInFront), Some(true)));
        assert_eq!(s.rules.known["run.binary"].file, "TRUNC(BIN)");
        // The last one wins.
        assert_eq!(cbl("TRUNC(BIN) TRUNC(STD)").rules.run.cuts_binaries, Some(true));
        assert_eq!(cbl("LP(64)").rules.storage.address, Some(8));
        assert!(cbl("INITIAL").is_initial && !cbl("INITIAL NOINITIAL").is_initial);
        assert_eq!(cbl("CURR(\"F\")").currency, Some('F'));
        assert_eq!(cbl("NSYMBOL(DBCS)").n_is_dbcs, Some(true));
        assert_eq!(Settings::new(Rules::of(Dialect::Ibm)).n_is_dbcs, None);
        // As Micro Focus has it without the directive.
        assert_eq!(Settings::new(Rules::of(Dialect::MicroFocus)).n_is_dbcs, Some(true));
        assert_eq!(set(Dialect::MicroFocus, "NSYMBOL\"NATIONAL\"").n_is_dbcs, Some(false));
        assert_eq!(cbl("QUA(E)").rules, Rules::of(Dialect::Ibm));
        let plain = Settings::new(Rules::of(Dialect::Ibm));
        assert!(!plain.completes_qualifiers && cbl("QUA(E)").completes_qualifiers && !cbl("QUALIFY(EXTEND) QUALIFY(COMPAT)").completes_qualifiers);
        assert!(plain.calls_statically() && !cbl("DYNAM").calls_statically() && cbl("DYN NODYN").calls_statically());
        assert!(!Settings::new(Rules::of(Dialect::GnuCobol)).calls_statically());
        let names = |option: &str| cbl(option).rules.run.program_names;
        assert_eq!(Rules::of(Dialect::Ibm).run.program_names, Some(ProgramNames::IbmCompat));
        assert_eq!([names("PGMN(LU)"), names("PGMNAME(MIXED)")], [Some(ProgramNames::IbmLongUpper), Some(ProgramNames::IbmLongMixed)]);
        cbl("CICS SQL CICS('COBOL3,SP') SQL('VERSION(AUTO) NOXREF') NUMCHECK(ZON) SSRANGE NOSSR XREF(FULL) BLOCK0 NOWORD DEFINE(A=1)");
        let plain = cbl("LIST");
        assert!(plain.removes_signs && !plain.has_control_byte && plain.checks_varying == Some(false));
        let changed = cbl("NOZWB NOADV VLR(C)");
        assert!(!changed.removes_signs && changed.has_control_byte && changed.checks_varying == Some(true));
        let back = cbl("NOZWB ZWB NOADV ADV VLR(COMPAT) VLR(S)");
        assert!(back.removes_signs && !back.has_control_byte && back.checks_varying == Some(false));
        // "SSRANGE" in the Programming Guide of 6.4: NOZLEN is the default.
        assert!(cbl("SSRANGE(ZLEN,MSG)").allows_empty_parts && cbl("SSR(NOZLEN,ZLEN)").allows_empty_parts);
        assert!(!cbl("SSRANGE").allows_empty_parts && !cbl("SSR(ZLEN) SSR(NOZLEN)").allows_empty_parts && !cbl("SSR(ZLEN) NOSSR").allows_empty_parts);
        // "NUMCHECK" there: a type of data is checked when it is given, or no type, or with more
        // than one given when nothing is told of it; one alone is the only one.
        cbl("NUMCHECK NC(BIN) NC(ZON) NC(ABD,NOBIN) NC(BIN,ABD,MSG) NC(ZON,PAC,NOBIN,ABD,MSG) NONUMCHECK");
        for wrong in ["NUMCHECK(ABD)", "NC(BIN(NOTRUNCBIN),ABD)", "NUMCHECK(ZON,PAC,ABD)", "NC(MSG,ABD)"] {
            let all = refusals(Dialect::Ibm, Line::Process(wrong.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {wrong}, {}", point("UDI009", NUMCHECK_BINARY))]);
            assert!(all[0].contains("SC27-8714-03, pp. 388-392") && all[0].contains("GC27-8715-03, pp. xl, 172"), "{all:?}");
        }
        for wrong in ["NUMCHECK(ZON,ABD)", "NC(PAC,ABD)", "NC(ZON(LAX),PAC,NOBIN,ABD)", "NC(NOZON,BIN,ABD,NOBIN)"] {
            let all = refusals(Dialect::Ibm, Line::Process(wrong.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {wrong}, {NUMCHECK_ZONED}")]);
            assert!(all[0].contains("ends the program here where its value is read") && all[0].contains("SC27-8714-03, pp. 388-390"), "{all:?}");
        }
        for wrong in ["EXIT(INEXIT(A))", "TRUNC", "TRUNC(X)", "WORD(ABCD)", "SQL('DEC(31)')"] {
            let all = refusals(Dialect::Ibm, Line::Process(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        assert_eq!(refusals(Dialect::Ibm, Line::Process("LIST,FOO(1)".into()), Place::BeforeAll), ["there is no option FOO(1)"]);
        // SRCFORMAT "cannot be specified in a PROCESS (or CBL) statement" (COBOL for Linux on x86 1.2,
        // SC28-3118-01, p. 284), and its EXTEND, the extended source format of 252 columns (SC28-3117-01,
        // p. 45), is not read: refused, not taken as the fixed format.
        for (option, extended) in [("SRCFORMAT(EXTEND)", true), ("SF(E)", true), ("SRCFORMAT(COMPAT)", false), ("SF(C)", false)] {
            let all = refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}, which cannot be in a PROCESS or CBL statement")), "{all:?}");
            assert!(all[0].contains("SC28-3118-01, p. 284") && all[0].contains("SC28-3117-01, p. 45") == extended, "{all:?}");
        }
        let set = refusals(Dialect::Ibm, Line::Set("TRUNC".into()), Place::BeforeAll);
        assert_eq!(set, ["not supported: the option TRUNC, as the compiler has no SET directive"]);
        assert_eq!(refusals(Dialect::Ibm, Line::Other("PROPAGATE".into()), Place::InProgram), ["not supported: the directive PROPAGATE"]);
    }

    /// Enterprise COBOL 6.4 Programming Guide, SC27-8714-03: MDECK "cannot" be in a PROCESS or CBL statement
    /// (p. 386); NOJAVAIOP is the default of JAVAIOP (p. 379); the literal of CURRENCY is one character which
    /// is not a digit, one of A, B, C, D, E, G, N, P, R, S, U, V, X, Z, the space or * + - / , . ; ( ) " = (p. 358).
    #[test]
    fn ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386() {
        for option in ["MDECK", "MD", "MDECK(NOCOMPILE)", "MD(C)"] {
            let all = refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {option}, which cannot be in a PROCESS or CBL statement (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 386)")]);
        }
        assert_eq!(cbl("NOMDECK NOMD").rules, Rules::of(Dialect::Ibm));
        assert_eq!(cbl("NOJAVAIOP NOJIOP").rules, Rules::of(Dialect::Ibm));
        for option in ["JAVAIOP(JAVA64)", "JIOP(OUTPATH('/u/x'))"] {
            let all = refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}")), "{all:?}");
        }
        for sign in ["#", "F", "L", "W", "@"] {
            assert_eq!(cbl(&format!("CURRENCY('{sign}')")).currency, sign.chars().next(), "{sign}");
        }
        for sign in ["A", "a", "B", "C", "D", "E", "G", "N", "P", "R", "S", "U", "V", "X", "Z", "0", "9", " ", "*", "+", "-", "/", ",", ".", ";", "(", ")", "\"", "="] {
            let option = if sign == "\"" { "CURRENCY('\"')".to_string() } else { format!("CURRENCY('{sign}')") };
            let all = refusals(Dialect::Ibm, Line::Process(option.clone()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}, as the literal must not be")), "{sign}: {all:?}");
            assert!(all[0].ends_with("(Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)"), "{all:?}");
        }
    }

    /// Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358: CURRENCY(literal), where the literal is "a valid
    /// COBOL alphanumeric literal (optionally a hexadecimal literal) that represents a single character", delimited
    /// "with either quotation marks or apostrophes", and not "a figurative constant", "a null-terminated literal", "a
    /// DBCS literal" or "a national literal". The case of the literal is kept; the bytes of a hexadecimal literal are
    /// a character in the encoding of the source (UTF-8 here), as for the CURRENCY SIGN clause.
    #[test]
    fn ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358() {
        let refused = |option: &str| refusals(Dialect::Ibm, Line::Process(option.into()), Place::BeforeAll);
        // The case counts.
        assert_eq!(cbl("CURRENCY('f')").currency, Some('f'));
        assert_eq!(cbl("CURR(\"l\")").currency, Some('l'));
        assert_eq!(cbl("CURRENCY('F')").currency, Some('F'));
        assert_eq!(cbl("curr('w')").currency, Some('w'));
        // Spaces inside the parentheses, and an apostrophe written twice.
        assert_eq!(cbl("CURRENCY( '#' )").currency, Some('#'));
        assert_eq!(cbl("CURRENCY('''')").currency, Some('\''));
        // Hexadecimal literals.
        assert_eq!(cbl("CURRENCY(X'24')").currency, Some('$'));
        assert_eq!(cbl("CURRENCY(x\"40\")").currency, Some('@'));
        assert_eq!(cbl("CURRENCY(X'C2A3')").currency, Some('£'));
        assert_eq!(cbl("CURRENCY(X'66')").currency, Some('f'));
        assert_eq!(cbl("NOCURRENCY CURRENCY('f') NOCURR").currency, None);
        let form = "as its literal must be one alphanumeric or hexadecimal literal in quotation marks or apostrophes, not a \
                    figurative constant, a null-terminated, DBCS or national literal, which represents a single character \
                    (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
        for option in ["CURRENCY(F)", "CURR(L)", "CURRENCY(QUOTE)", "CURRENCY(SPACE)", "CURRENCY(Z'F')", "CURRENCY(G'F')", "CURRENCY(N'F')", "CURRENCY(NX'0046')", "CURRENCY('FF')", "CURRENCY('')", "CURRENCY", "CURRENCY('F')('L')", "CURRENCY(X'4')", "CURRENCY(X'GG')", "CURRENCY(X'+4')", "CURRENCY(X'-1')"] {
            assert_eq!(refused(option), [format!("not supported: the option {option}, {form}")], "{option}");
        }
        let hex = "as the bytes of its hexadecimal literal are not one character in the encoding of the source \
                   (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
        for option in ["CURRENCY(X'FF')", "CURRENCY(X'4142')", "CURRENCY(X'')"] {
            assert_eq!(refused(option), [format!("not supported: the option {option}, {hex}")], "{option}");
        }
        // A hexadecimal literal for a character of the list is refused as that character is.
        for option in ["CURRENCY(X'31')", "CURRENCY(X'45')", "CURRENCY(X'65')", "CURRENCY(X'20')", "CURRENCY(X'2A')", "CURRENCY(x'3d')"] {
            let all = refused(option);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {option}, as the literal must not be")), "{all:?}");
        }
    }

    #[test]
    fn micro_focus_run_time_directives() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        assert!(!set("NOTRUNC").exit_program_goes_back);
        assert!(set("EXITPROGRAM\"GOBACK\"").exit_program_goes_back);
        assert!(!set("EXIT-PROGRAM\"GOBACK\" EXITPROGRAM\"ANSI\"").exit_program_goes_back);
        // Nothing changes. Some are Initial, and only before the first line of COBOL code (HRCDRHCDIR0X), see
        // `micro_focus_late_initial_directives_t0217`.
        let none = "GNTLITLINKSTD NOGNTLITLINKSTD FCDALIGN NOFCDALIGN EBC-COL-SEQ\"1\" SORTTYPE\"DFSORT\" METHODDEFAULT\"reference\" \
                    NOCHECKREFMOD NOMAINFRAME-FLOATING-POINT NOFCDCAT PROTOTYPE\"RELAXED OPTIONAL WARNING\" DISPLAY-PICU\"UTF8\" \
                    AUTOLOCK WRITE-LOCK FILESHARE WRITETHRU NOWRITETHROUGH NOFILESHARE NOWRITELOCK";
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set(none.into()), Place::BeforeAll), [""; 0]);
        // HRCDRHCDIR7D: in any $SET, for the files after it.
        let through = |text: &str| set(text).writes_through;
        assert_eq!((through("WRITETHRU"), through("WRITETHROUGH"), through("NOWRITETHRU")), (true, true, false));
        assert_eq!((through("WRITETHRU NOWRITETHROUGH"), through("FILESHARE")), (false, false));
        for place in [Place::BetweenPrograms, Place::InProgram] {
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set("WRITETHROUGH NOWRITETHRU".into()), place), [""; 0]);
        }
        assert_eq!(set("NOP64").rules.run, set("RTNCODE-SIZE\"4\"").rules.run);
        // P64 (HRCDRHCDIR92): addresses of 8 bytes, and RTNCODE-SIZE"8", which HRCDRHCDIR5S has on UNIX alone:
        // without the platform, and on Windows, RETURN-CODE is not known.
        let p64 = set("P64");
        assert_eq!((p64.rules.storage.address, p64.rules.storage.procedure_pointer, p64.rules.run.return_code), (Some(8), Some(8), None));
        assert_eq!(set("P64 NOP64").rules.storage.address, Some(4));
        // The settings at a level of Micro Focus (`None`: the last) on a platform.
        let settings_at = |syntax: Option<&str>, platform: Option<Platform>, text: &str| {
            let of = Rules::of(Dialect::MicroFocus);
            let chosen: Arc<Rules> = syntax.map_or(of.clone(), |syntax| of.with_syntax(syntax));
            let mut rules = Rules::clone(&chosen);
            rules.platform = platform;
            let mut s = Settings::new(Arc::new(rules));
            let refused = s.apply(&Line::Set(text.into()), Place::BeforeAll);
            (s, refused)
        };
        let at = |syntax: Option<&str>, platform: Option<Platform>, text: &str| {
            let (s, refused) = settings_at(syntax, platform, text);
            assert_eq!(refused, [""; 0], "{text}");
            s.rules.run.return_code
        };
        let on = |platform: Option<Platform>, text: &str| at(None, platform, text);
        // Why RETURN-CODE is not known: P64, the two pages, and how to tell the platform.
        let why = |syntax: Option<&str>, platform: Option<Platform>| settings_at(syntax, platform, "P64").0.return_code_unknown.unwrap_or_default();
        assert!(why(None, None).contains("HRCDRHCDIR92") && why(None, None).contains("HRCDRHCDIR5S"), "{}", why(None, None));
        assert!(why(None, None).contains(Platform::HOW_TO_SET), "{}", why(None, None));
        assert!(why(None, Some(Platform::Windows)).contains("disagree on Windows"), "{}", why(None, Some(Platform::Windows)));
        assert_eq!(why(None, Some(Platform::Unix)), "");
        assert_eq!(settings_at(None, None, "P64 RTNCODE-SIZE\"4\"").0.return_code_unknown, None);
        // Levels 16 to 19 (Enterprise Developer 2.1 to 4.0, Visual COBOL 3.0 and 4.0): P64 sets RTNCODE-SIZE"8" on any
        // platform (HRCDRHCDIR92, HRCDRHCDIR5S of those versions). Up to level 15 the books here give S9(16) COMP or
        // nothing (cyadir of Server Express 2.0, 2.2 SP1 and 4.0 SP2; Object COBOL 4.1, Server Express 1.0).
        for version in ["MF:LEVEL-16", "MF:LEVEL-18", "MF:LEVEL-19"] {
            for platform in [None, Some(Platform::Windows), Some(Platform::Unix)] {
                assert_eq!(at(Some(version), platform, "P64"), Some(crate::ReturnCode::Integer18), "{version} {platform:?}");
                assert_eq!(at(Some(version), platform, "RTNCODE-SIZE\"8\""), Some(crate::ReturnCode::Integer18), "{version}");
            }
        }
        for version in ["MF:LEVEL-12", "MF:LEVEL-15"] {
            assert_eq!(at(Some(version), Some(Platform::Unix), "P64"), None, "{version}");
            assert!(why(Some(version), Some(Platform::Unix)).contains("S9(16) COMP"), "{version}");
            let (_, refused) = settings_at(Some(version), Some(Platform::Unix), "RTNCODE-SIZE\"8\"");
            assert!(refused.len() == 1 && refused[0].contains("cyadir of Server Express 2.0"), "{version}: {refused:?}");
        }
        assert_eq!(at(Some("MF:LEVEL-20"), Some(Platform::Windows), "P64"), None);
        assert_eq!(at(Some("MF:LEVEL-20"), Some(Platform::Unix), "P64"), Some(crate::ReturnCode::Integer18));
        let (eight, four, two) = (Some(crate::ReturnCode::Integer18), Some(crate::ReturnCode::Integer9), Some(crate::ReturnCode::Binary4));
        assert_eq!(on(Some(Platform::Unix), "P64"), eight);
        assert_eq!(on(Some(Platform::Windows), "P64"), None);
        assert_eq!(on(None, "P64"), None);
        // "At once": a later RTNCODE-SIZE or NOP64 wins, and P64 wins over an earlier one.
        assert_eq!(on(Some(Platform::Unix), "RTNCODE-SIZE\"2\" P64"), eight);
        assert_eq!(on(Some(Platform::Unix), "P64 RTNCODE-SIZE\"2\""), two);
        assert_eq!(on(Some(Platform::Unix), "P64 NOP64"), four);
        assert_eq!(on(Some(Platform::Windows), "P64 RTNCODE-SIZE\"4\""), four);
        // RTNCODE-SIZE"8" itself is S9(18) COMP on either platform (HRCDRHCDIR5S); XOPEN sets "4" again (HRCDRHCDIR7E).
        for platform in [None, Some(Platform::Windows), Some(Platform::Unix)] {
            assert_eq!(on(platform, "RTNCODE-SIZE\"8\""), eight);
            assert_eq!(on(platform, "RTNCODE-SIZE\"8\" XOPEN"), four);
        }
        // THREAD-POINTER holds a thread handle, which the library routines take as a cblt-pointer (mtcblr of
        // Server Express 2.2; BKMTMTWRITS014 of Visual COBOL 8.0 passes one BY VALUE): as long as an address.
        let tp = |text: &str| set(text).rules.storage.usage("THREAD-POINTER").cloned();
        assert_eq!(tp(""), Some(crate::UsageSize::Bytes(4)));
        assert_eq!(tp("P64"), Some(crate::UsageSize::Bytes(8)));
        assert_eq!(tp("P64 NOP64"), Some(crate::UsageSize::Bytes(4)));
        assert_eq!(tp("COBOL370 P64"), Some(crate::UsageSize::Bytes(8)));
        // PROCEDURE-POINTER: 8 bytes with COBOL370 (HRLHLHPDF40Q; lhclan of Server Express 4.0 SP2) or P64
        // (HRLHLHCLANU945 of 8.0 to 11.0), and "with a mainframe dialect" (the same), which it does not name.
        let pp = |text: &str| set(text).rules.storage.procedure_pointer;
        assert_eq!(pp(""), Some(4));
        assert_eq!(pp("COBOL370"), Some(8));
        assert_eq!(pp("COBOL370 NOCOBOL370"), Some(4));
        assert_eq!(pp("P64 NOP64"), Some(4));
        assert_eq!(pp("COBOL370 P64 NOP64"), Some(8));
        assert_eq!(pp("P64 COBOL370 NOCOBOL370"), Some(8));
        assert_eq!(pp("COBOL370\"2\""), Some(8));
        // "With a mainframe dialect", which HRLHLHCLANU945 of 8.0 to 11.0 does not name, it has 8 bytes,
        // and before only with COBOL370 (lhclan of Server Express 4.0 SP2, HRLHLHCLANU945 of Enterprise
        // Developer 2.1 to 7.0). Taken as the dialects of IBM from COBOL/370 on, as VS COBOL II differs from
        // COBOL/370 only in the 4 bytes of its PROCEDURE-POINTER (HRLHLHNOTN of 2.1 to 11.0): ENTCOBOL, MVS
        // and OS390, which set NOCOBOL370, from 8.0 (level 22) on; COBOL370 to COBOL372 by their COBOL370.
        for dialect in ["ENTCOBOL", "MVS", "OS390"] {
            assert!(eight_byte_procedure_pointers(dialect, None) && eight_byte_procedure_pointers(dialect, Some(22)), "{dialect}");
            assert!(!eight_byte_procedure_pointers(dialect, Some(21)), "{dialect}");
        }
        for dialect in ["OSVS", "DOSVS", "VSC21", "VSC22", "VSC23", "VSC24", "COBOL370", "MF", "ANS85", "ACU"] {
            assert!(!eight_byte_procedure_pointers(dialect, None), "{dialect}");
        }
        // The pages of storage (HRLHLHCLANU903 to HRLHLHCLANU950) of 2.2 Update 1, 2.2 Update 2 and 2.3 are those of
        // 2.1, with "COBOL370 directive" in HRLHLHCLANU945, and their USAGE and SYNCHRONIZED (HRLHLHPDF40L to
        // HRLHLHPDF40Q) those of 2.2 (compared on 2026-12-18); those of 12.0 are those of 11.0, with "a mainframe
        // dialect or P64 directive" in HRLHLHCLANU945 (reference/micro-focus/visual-cobol-12.0-en).
        let level_of = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax).level_of_micro_focus().and_then(|l| u8::try_from(l).ok());
        for version in ["MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3"] {
            assert!(!eight_byte_procedure_pointers("ENTCOBOL", level_of(version)), "{version}");
        }
        assert!(eight_byte_procedure_pointers("ENTCOBOL", level_of("MF:VC-12.0")));
        assert_eq!(level_of("MF:VC-12.0"), level_of("MF:VC-11.0"));
        assert_eq!(micro_focus_dialect_name("rocket"), "MF");
        assert_eq!(micro_focus_dialect_name("entcobol"), "ENTCOBOL");
        // The dialects of the mainframe compilers are all refused for other directives which they set
        // (COBFSTATCONV, HOSTFD, INDD and OUTDD; see docs/dialects/compatibility/README.md); BS2000 too, whose size is not decided.
        for dialect in ["OSVS", "DOSVS", "VSC21", "VSC22", "VSC23", "VSC24", "COBOL370", "COBOL371", "COBOL372", "MVS", "OS390", "ENTCOBOL", "BS2000"] {
            let all = refusals(Dialect::MicroFocus, Line::Set(format!("DIALECT\"{dialect}\"")), Place::BeforeAll);
            assert!(!all.is_empty(), "{dialect}");
        }
        assert_eq!(pp("DIALECT\"MF\""), Some(4));
        for wrong in ["EBC-COL-SEQ\"2\"", "SORTTYPE\"SYNCSORT\"", "METHODDEFAULT\"value\"", "CHECKREFMOD", "MAINFRAME-FLOATING-POINT", "FCDCAT", "PROTOTYPE\"LAX\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
    }

    /// PROTOTYPE (HRCDRHCDIR7K): a level, REQUIRED or OPTIONAL, and a severity; the default is "RELAXED OPTIONAL ERROR", and
    /// "$SET: 任意". The pages of 2.1 to 5.0 have the level alone; the others came with 6.0 (level 21).
    #[test]
    fn micro_focus_prototype_hrcdrhcdir7k() {
        use PrototypeLevel::*;
        use PrototypeSeverity::*;
        let check = |text: &str| set(Dialect::MicroFocus, text).prototype;
        let of = |level, is_required, severity| PrototypeCheck { level, is_required, severity };
        assert_eq!(Settings::new(Rules::of(Dialect::MicroFocus)).prototype, of(Relaxed, false, Error));
        for (value, expected) in [
            ("RELAXED OPTIONAL ERROR", of(Relaxed, false, Error)),
            ("NORMAL", of(Normal, false, Error)),
            ("STRICT", of(Strict, false, Error)),
            ("REQUIRED", of(Relaxed, true, Error)),
            ("required severe", of(Relaxed, true, Severe)),
            ("INFO STRICT REQUIRED", of(Strict, true, Info)),
            ("NORMAL WARNING", of(Normal, false, Warning)),
        ] {
            assert_eq!(check(&format!("PROTOTYPE\"{value}\"")), expected, "{value}");
        }
        assert_eq!(check("PROTOTYPE(REQUIRED)"), of(Relaxed, true, Error));
        let spaced = refusals(Dialect::MicroFocus, Line::Set("PROTOTYPE(REQUIRED SEVERE)".into()), Place::BeforeAll);
        assert_eq!(spaced, ["not supported: the option PROTOTYPE(REQUIRED SEVERE), as a parameter in parentheses cannot have spaces (HHBUCHCOMP08 of Visual COBOL 11.0)"]);
        // Each directive tells all of it.
        assert_eq!(check("PROTOTYPE\"STRICT\" PROTOTYPE\"REQUIRED\""), of(Relaxed, true, Error));
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(mf("PROTOTYPE\"STRICT\"", Place::BetweenPrograms), [""; 0]);
        for value in ["LAX", "RELAXED STRICT", "NORMAL NORMAL", "OPTIONAL REQUIRED", "ERROR SEVERE"] {
            let expected = format!("not supported: the option PROTOTYPE\"{value}\", which takes one of RELAXED, NORMAL and STRICT, one of OPTIONAL and REQUIRED, and one of INFO, WARNING, ERROR and SEVERE (HRCDRHCDIR7K)");
            assert_eq!(mf(&format!("PROTOTYPE\"{value}\""), Place::BeforeAll), [expected]);
        }
        assert_eq!(mf("PROTOTYPE\"\"", Place::BeforeAll), ["not supported: the option PROTOTYPE\"\", without a value, which its page does not have (HRCDRHCDIR7K)"]);
        let at = |syntax: &str, value: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax)).apply(&Line::Set(format!("PROTOTYPE\"{value}\"")), Place::BeforeAll);
        for syntax in ["MF:VC-2.1", "MF:VC-5.0"] {
            assert_eq!(at(syntax, "STRICT"), [""; 0], "{syntax}");
            for value in ["REQUIRED", "RELAXED OPTIONAL", "RELAXED ERROR"] {
                let refused = at(syntax, value);
                assert!(refused.len() == 1 && refused[0].contains("came with Visual COBOL and Enterprise Developer 6.0 (level 21)"), "{syntax} {value}: {refused:?}");
            }
        }
        assert_eq!(at("MF:VC-6.0", "STRICT REQUIRED SEVERE"), [""; 0]);
    }

    /// TRUNCINC is "$SET: Initial" (BRiMJM_KwBhc0QKOTiep9A of Visual COBOL 12.0; "$SET: 最初の行" in
    /// HRCDRHCDIRCC of 11.0): "only allowed on a $SET statement before the first line of COBOL code"
    /// (lEF4ca4sYyeWktZC6C4gow). Later it is refused, though it changes no setting of the options.
    #[test]
    fn truncinc_only_before_the_first_line_bri_mjm() {
        let late = "not before the first line of COBOL code (BRiMJM_KwBhc0QKOTiep9A; Initial: lEF4ca4sYyeWktZC6C4gow)";
        for text in ["TRUNCINC\"12\"", "NOTRUNCINC", "TRUNCINC\"255\""] {
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll), [""; 0], "{text}");
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::Outside), [""; 0], "{text}");
            for place in [Place::BetweenPrograms, Place::InProgram] {
                let refused = refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
                assert!(refused.len() == 1 && refused[0].contains(late), "{text} {place:?}: {refused:?}");
            }
        }
        // The value is still checked first.
        let refused = refusals(Dialect::MicroFocus, Line::Set("TRUNCINC\"7\"".into()), Place::InProgram);
        assert!(refused.len() == 1 && refused[0].contains("8 to 255"), "{refused:?}");
    }

    #[test]
    fn micro_focus_options() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        // MFSYNC aligns COMP-X items with SYNC by their size, which is not supported.
        let plain = Rules::of(Dialect::MicroFocus).storage.sync.comp_x.clone();
        assert!(plain.is_some());
        for text in ["MFSYNC", "MFSYNC\"8\"", "SYNC\"2\""] {
            let s = set(text);
            assert!(s.rules.storage.sync.comp_x.is_none() && !s.rules.known.contains_key("storage.sync.comp-x"), "{text}");
        }
        assert_eq!(set("MFSYNC\"4\" NOMFSYNC").rules.storage.sync.comp_x, plain);
        // So are COMP and COMP-5 (HRCDRHCDIR83), which NOIBMCOMP gives back.
        assert!(set("MFSYNC").rules.storage.sync.binary.is_none());
        assert_eq!(set("MFSYNC NOIBMCOMP").rules.storage.sync.binary, Rules::of(Dialect::MicroFocus).storage.sync.binary);
        // ACUSYNC pads groups as ACUCOBOL-GT does, which GUID-363C40C7 does not tell in full.
        assert!(set("ACUSYNC").rules.storage.sync.groups_unchanged.is_none());
        assert_eq!(Rules::of(Dialect::MicroFocus).storage.sync.groups_unchanged, Some(true));
        // ACU sets others (GUID-338E190E), and so does DIALECT"ACU". What NOACU sets
        // back after it is not told.
        for text in ["ACU", "DIALECT\"ACU\""] {
            let s = set(text);
            assert!(s.acu && s.displays_on_crt, "{text}");
            assert_eq!(s.rules.storage.embedded_sign, set("SIGN\"ACU\"").rules.storage.embedded_sign, "{text}");
        }
        assert!(!set("NOACU").acu);
        let refused = refusals(Dialect::MicroFocus, Line::Set("ACU NOACU".into()), Place::BeforeAll);
        assert_eq!(refused, [format!("not supported: the option NOACU, {}", point("UDI004", "after ACU, as its page does not tell which directives it sets back"))]);
        // PREPROCESS"window1" with its own directives up to ENDP (HRCDRHCDIR56, BKUIUIWNSYS002).
        let window1 = |text: &str, place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(window1("PREPROCESS\"window1\" COLOR NOERRQ ENDP NOSEG", Place::BeforeAll), [""; 0]);
        assert_eq!(window1("P(WINDOW1) ENDP NOPREPROCESS", Place::BeforeAll), [""; 0]);
        // AUTOCLOSE: told by its page (BKUIUIWNSYS004), not done yet; a limit of Cobaltite, not a point (UDI060 retired).
        assert_eq!(window1("PREPROCESS\"window1\" AUTOCLOSE ENDP", Place::BeforeAll), ["not supported: the option AUTOCLOSE of \"window1\", as Cobaltite does not yet end the window subsystem at EXIT PROGRAM, which it asks for, so that the next window statement starts it again and shows the background screen and its contents again (BKUIUIWNSYS004)"]);
        assert_eq!(window1("PREPROCESS\"window1\" FOO", Place::BeforeAll).len(), 1);
        // PREPROCESS(cobsql) is read by crate::cobsql (qfm1742952511753), see tests/cobsql.rs.
        assert_eq!(window1("PREPROCESS\"cobsql\" ENDP", Place::BeforeAll), [""; 0]);
        assert_eq!(window1("PREPROCESS\"cobsql\" ENDP", Place::InProgram).len(), 1);
        assert_eq!(window1("PREPROCESS\"window1\"", Place::InProgram).len(), 1);
        // PREPROCESS(PREXML), the XML syntax (BKDIDIXMLOS002); WARN and O of its examples (BKDIDIXMLEIDBC,
        // BKDIDIXMLES007) are not told: the point UDI066, each option on its own (ledger T0496).
        assert_eq!(window1("PREPROCESS(PREXML) ENDP", Place::BeforeAll), [""; 0]);
        let prexml = window1("PREPROCESS(PREXML) WARN ENDP", Place::BeforeAll);
        let why = point("UDI066", "as its examples have it (BKDIDIXMLEIDBC, BKDIDIXMLES007), but no page tells what it does");
        assert_eq!(prexml, [format!("not supported: the option WARN of PREXML, {why}")]);
        assert_eq!(window1("PREPROCESS(PREXML) O(foo.pp) WARN ENDP", Place::BeforeAll).len(), 2);
        // PREPROCESS(BASIS), the BASIS mechanism (HRLHLHCOMP0C; VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0), which the
        // preprocessing of the parser does (T0484): from outside the source, without options of its own; in a $SET it
        // cannot be, as BASIS is the first line (HRLHLHCOMP0D).
        assert_eq!(window1("P(BASIS) ENDP", Place::Outside), [""; 0]);
        assert_eq!(window1("PREPROCESS(BASIS)", Place::Outside), [""; 0]);
        let basis = window1("P(BASIS) FOO ENDP", Place::Outside);
        assert!(basis.len() == 1 && basis[0].contains("the option FOO of BASIS"), "{basis:?}");
        for place in [Place::BeforeAll, Place::InProgram] {
            let basis = window1("P(BASIS) ENDP", place);
            assert!(basis.len() == 1 && basis[0].contains("in a $SET") && basis[0].contains("HRLHLHCOMP0D"), "{basis:?}");
        }
        // LIBRARIAN and PANVALET, at both levels (HRCDRHCDIR8W, 93): CopyInclude of the parser includes or
        // ignores -INC and ++INCLUDE; so do TRUNCINC (HRCDRHCDIRCC) and INC-FORMAT (GUID-EDF17D22) count there.
        for text in ["LIBRARIAN", "LIBRARIAN\"1\"", "PANVALET\"2\"", "TRUNCINC\"12\"", "INC-FORMAT\"MAINFRAME\""] {
            assert_eq!(window1(text, Place::BeforeAll), [""; 0], "{text}");
        }
        // TRUNCINC takes 8 to 255 characters (HRCDRHCDIRCC); another value is refused, not ignored.
        for text in ["TRUNCINC\"7\"", "TRUNCINC\"256\"", "TRUNCINC\"X\""] {
            let refused = window1(text, Place::BeforeAll);
            assert!(refused.len() == 1 && refused[0].contains("8 to 255"), "{text}: {refused:?}");
        }
        let s = set("NOTRUNC COMP-5\"1\" CASE defaultbyte(0) RECMODE\"OS390\" ODOSLIDE ibmcomp");
        let run = s.rules.run;
        assert_eq!((run.cuts_binaries, run.wraps_binaries, run.program_names), (Some(false), Some(false), Some(ProgramNames::SameCase)));
        assert_eq!(s.rules.storage.after_variable_table, Some(AfterTable::Moves));
        assert_eq!(s.rules.storage.signed_binary.as_ref().unwrap().get(1), Some(2));
        assert_eq!(set("CURRENCY-SIGN\"70\"").currency, Some('F'));
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert!(plain.initializes_pointers() && plain.fast_init && !Settings::new(Rules::of(Dialect::Ibm)).fast_init);
        let off = set("NOINITPTR NOFASTINIT");
        assert!(!off.initializes_pointers() && !off.fast_init);
        let on = set("NOINITPTR NOFASTINIT INITPTR FASTINIT");
        assert!(on.initializes_pointers() && on.fast_init);
        // What is after CONSTANT is its name and value, not options.
        assert_eq!(set("CONSTANT MS(1) CONSTANT FOO \"X\" NOTRUNC").rules.run.cuts_binaries, Some(false));
        // Nothing changes; most are Initial, only before the first line of COBOL code (HRCDRHCDIR0X), as DIALECT"MF" is
        // (HRCDRHCDIR2P), see `micro_focus_dialects` and `micro_focus_late_initial_directives_t0217`.
        let defaults = Line::Set("NOIBMCOMP TRUNC\"ANSI\" COMP-5\"2\" NOMS CHARSET\"ASCII\" WARNING\"3\" NOLIST INITPTR".into());
        assert_eq!(refusals(Dialect::MicroFocus, defaults, Place::BeforeAll), [""; 0]);
        let defaults = Line::Set("TERMPAGE LITVAL-SIZE\"4\" COMP\"BINARY\" NOCOMP NATIVE\"ASCII\" NOOLDBLANKLINE".into());
        assert_eq!(refusals(Dialect::MicroFocus, defaults, Place::BeforeAll), [""; 0]);
        for wrong in ["NOCSI", "LITVAL-SIZE\"5\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        // OOCTRL: its defaults and the options which change nothing here (HRCDRHCDIR4U); W changes
        // the program, so it is before the first one.
        let defaults = Line::Set("OOCTRL(+A+F-G+L-P+Q+W) OOCTRL(-A-L-Q) ooctrl(+f)".into());
        assert_eq!(refusals(Dialect::MicroFocus, defaults, Place::BeforeAll), [""; 0]);
        assert_eq!(set("NOTRUNC").object_working_storage, None);
        assert_eq!(set("OOCTRL(+W)").object_working_storage, Some(true));
        assert_eq!(set("OOCTRL(+W) OOCTRL(+A-W)").object_working_storage, Some(false));
        // P: the types of parameters for COM, and 31 parameters at most (optrbl of Server Express
        // 4.0 SP2, HRCDRHCDIR4U).
        assert!(!set("NOTRUNC").parameter_types);
        assert!(set("OOCTRL(+P)").parameter_types);
        assert!(!set("OOCTRL(+P) OOCTRL(-P)").parameter_types);
        assert_eq!(set("OOCTRL(+P) OOCTRL(-W)").object_working_storage, Some(false));
        assert_eq!(set("OOCTRL(+W) OOCTRL(+P)").object_working_storage, Some(true));
        // OOCTRL N: 17.4 "Class-body", formats 1 (+N) and 2 (-N), of lrooxt in Object COBOL 4.1.
        assert_eq!(set("OOCTRL(-N)").class_object_paragraph, Some(false));
        assert_eq!(set("OOCTRL(+N)").class_object_paragraph, Some(true));
        assert_eq!(set("OOCTRL(+N-N)").class_object_paragraph, Some(false));
        assert_eq!(set("OOCTRL(+W)").class_object_paragraph, None);
        for (wrong, why) in [
            // The points UDI063 and UDI064 (ledger T0496), with what the registry adds.
            ("OOCTRL(-F)", &point("UDI063", OOCTRL_MINUS_F)[..]),
            ("OOCTRL(+G)", &point("UDI064", OOCTRL_PLUS_G)[..]),
            ("OOCTRL(+P-F)", &point("UDI063", OOCTRL_MINUS_F)[..]),
            ("OOCTRL(+X)", "as the page has no such option"),
            ("OOCTRL(F)", "as its options are each + or - and a letter"),
        ] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert_eq!(all, [format!("not supported: the option {wrong}, {why}")]);
        }
        for wrong in ["DIALECT\"RM\"", "COMS85", "FDCLEAR\"2\"", "COMP\"1\"", "FOO", "SSRANGE\"4\"", "TRUNC\"X\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        // Up to level 12 COMS85 adds to the communication module (atcomm of Server Express 4.0 SP2).
        // Later levels refuse it by COBCH1895, though the lists of the directives of 2.1 to 4.0 have it.
        for (syntax, why) in [("MF:LEVEL-12", None), ("MF:LEVEL-1", None), ("MF:LEVEL-13", Some("from level 13 on (COBCH1895)")), ("MF:LEVEL-19", Some("COBCH1895")), ("MF", Some("from level 13 on (COBCH1895)"))] {
            let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
            rules.syntax = Some(syntax.into());
            let all = Settings::new(rules.into()).apply(&Line::Set("COMS85 NOCOMS85".into()), Place::BeforeAll);
            match why {
                None => assert!(all.is_empty(), "{syntax}: {all:?}"),
                Some(why) => assert!(!all.is_empty() && all.iter().all(|r| r.contains(why)), "{syntax}: {all:?}"),
            }
        }
        // MS, IBM-MS and PC1 set DEFAULTBYTE"0" and ACCEPTREFRESH, which NOMS leaves.
        for text in ["MS", "MS\"2\"", "MS\"1\"", "PC1", "IBM-MS"] {
            let s = set(text);
            assert!(s.ms && s.accept_refresh, "{text}");
            assert_eq!(s.rules.run.first_value, set("DEFAULTBYTE\"0\"").rules.run.first_value, "{text}");
        }
        assert!(!set("MS NOMS").ms && set("MS NOMS").accept_refresh);
        assert!(!set("ACCEPTREFRESH NOACCEPTREFRESH").accept_refresh);
        let storage = |text: &str| set(text).rules.storage.clone();
        let plain = storage("SIGN\"ASCII\"");
        assert_eq!((plain.embedded_sign, plain.default_sign), (Some(crate::EmbeddedSign::Ascii), Some(DefaultSign { leading: false, separate: false })));
        let ibm = storage("SIGN\"EBCDIC\" SIGN\"LEADING-SEPARATE\"");
        assert_eq!((ibm.embedded_sign, ibm.default_sign), (Some(crate::EmbeddedSign::Ebcdic), Some(DefaultSign { leading: true, separate: true })));
        assert_eq!(storage("SIGN\"IBM\" SIGN\"separate\"").default_sign, Some(DefaultSign { leading: false, separate: true }));
        // CHARSET"ASCII" sets SIGN"ASCII" again.
        assert_eq!(storage("SIGN\"EBCDIC\" CHARSET\"ASCII\"").embedded_sign, Some(crate::EmbeddedSign::Ascii));
        for (value, signs) in [("acu", crate::EmbeddedSign::Acu), ("mbp", crate::EmbeddedSign::Mbp), ("realia", crate::EmbeddedSign::Realia), ("ncr", crate::EmbeddedSign::Ncr), ("vax", crate::EmbeddedSign::Vax)] {
            assert_eq!(storage(&format!("SIGN\"{value}\"")).embedded_sign, Some(signs), "{value}");
        }
        // CHARSET"EBCDIC" is taken; NATIVE"EBCDIC" too, which the IR refuses without it, and CHARSET"ASCII"
        // sets NATIVE"ASCII" at once (HRCDRHCDIR4I).
        assert_eq!((storage("CHARSET\"EBCDIC\"").ebcdic, storage("CHARSET\"ASCII\"").ebcdic), (Some(true), Some(false)));
        assert!(set("NATIVE\"EBCDIC\"").native_ebcdic && !set("NATIVE\"EBCDIC\" CHARSET\"ASCII\"").native_ebcdic);
        // Group 2 of the directives of the dialects of the mainframe.
        let host = set("NODYNAM MAPNAME BYTE-MODE-MOVE HOSTCONTZERO RDW ZWB SYSPUNCH\"80\"");
        assert!(host.ignores_cancel && host.maps_names && host.byte_mode_move && host.length_from_catalog && host.record_words);
        assert_eq!(host.moves_overlapping(), Some(true));
        let back = set("NODYNAM MAPNAME BYTE-MODE-MOVE HOSTCONTZERO RDW DYNAM NOMAPNAME NOBYTEMODEMOVE NOHOSTCONTZERO NORDW NOZWB");
        assert!(!back.ignores_cancel && !back.maps_names && !back.byte_mode_move && !back.length_from_catalog && !back.record_words);
        assert_eq!((back.moves_overlapping(), Settings::new(Rules::of(Dialect::Ibm)).moves_overlapping()), (Some(false), None));
        // HOSTFD stays refused: COBRT114 and COBRT203 (HRERRHRERR2B, 4D) name a record area which is not
        // there only as one of their causes.
        for wrong in ["COBFSTATCONV", "HOSTFD", "INDD\"SYSIN 80 R\"", "INDD", "OUTDD\"SYSOUT 121 R\"", "SYSPUNCH\"0\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        // Group 3.
        let host = set("ARITHMETIC\"VSC2\" TRACE REPORTLINE\"132\" NOSEG RECMODE\"OSVS\" OSVS DOSVS MVS OS390 ENTCOBOL COBOL370\"1\" VSC2\"2\" DBCS\"2\" DBCSSOSI\"14\" \"15\"");
        assert!(host.has_host_arithmetic() && !host.ignores_trace() && host.longest_report_line() == Some(132));
        assert_eq!((host.rules.run.precision, host.rules.run.renews_segments, host.rules.run.record_lengths), (Some(crate::Precision::Limited), Some(false), Some(crate::RecordLengths::ByRecords)));
        assert_eq!(set("ARITHMETIC\"OS390\"").rules.run.precision, Some(crate::Precision::Limited31));
        // Appendix D of GC26-3857-3 (pp. 419-421), to which HRLHLPDF603S005 points.
        let osvs = set("ARITHMETIC\"OSVS\"");
        assert!(osvs.has_host_arithmetic() && osvs.rules.run.precision == Some(crate::Precision::OsVs) && osvs.rules.run.max_digits == Some(18));
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert!(!plain.has_host_arithmetic() && plain.ignores_trace() && plain.longest_report_line() == Some(256));
        assert!(!Settings::new(Rules::of(Dialect::Ibm)).ignores_trace() && Settings::new(Rules::of(Dialect::Ibm)).longest_report_line().is_none());
        assert!(set("RTNCODE-TYPE\"COMP5\"").return_code_comp5 && !set("RTNCODETYPE\"COMP5\" RTNCODETYPE\"COMP\"").return_code_comp5);
        assert_eq!((plain.comma_in_xml, plain.comma_in_json), (true, false));
        assert_eq!((set("DPCINDATA\"JSON\"").comma_in_xml, set("DPCINDATA\"JSON\"").comma_in_json), (false, true));
        assert_eq!((set("DPC-IN-DATA\"ALL\"").comma_in_xml, set("NODPCINDATA").comma_in_xml), (true, false));
        for wrong in ["BS2000", "SWITCHTYPE\"3\"", "RTNCODETYPE\"COMP6\"", "DPCINDATA\"XYZ\"", "REPORTLINE\"0\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
        assert_eq!(mapped_name("1ST-PROGRAM"), "AST0PROG");
        assert_eq!((mapped_name("0AB"), mapped_name("9-Z"), mapped_name("PROG")), ("JAB".into(), "I0Z".into(), "PROG".into()));
    }

    /// How Micro Focus writes directives (HRCDRHCDIR0X, HHBUCHCOMP08, HRCDRHCDIR24 and GUID-57C303C9 of
    /// Visual COBOL 11.0): parentheses as quotes, without spaces in them, a slash before a name, no
    /// period at the end, and CONSTANT and DEFINE with a name and a value.
    #[test]
    fn micro_focus_forms() {
        let set = |text: &str| with(Dialect::MicroFocus, Line::Set(text.into()));
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        assert_eq!(set("CHARSET(EBCDIC)").rules.storage.ebcdic, set("CHARSET\"EBCDIC\"").rules.storage.ebcdic);
        assert!(set("CHARSET(EBCDIC)").rules.storage.ebcdic == Some(true));
        assert!(set("DPC-IN-DATA(ALL)").comma_in_json && set("/DPC-IN-DATA\"ALL\" /NOTRUNC").comma_in_json);
        let all = settings("/NOTRUNC COPYEXT(CPY,CBL) X\"a b\"").unwrap();
        assert_eq!((all[0].name.as_str(), all[0].slashed, all[1].whole.as_slice(), all[1].arguments.len()), ("NOTRUNC", true, &["CPY,CBL".to_string()][..], 2));
        assert_eq!((all[2].whole.as_slice(), all[2].spaced), (&["A B".to_string()][..], false));
        assert!(refused("CHARSET( EBCDIC X )")[0].contains("cannot have spaces"), "{:?}", refused("CHARSET( EBCDIC X )"));
        assert!(refused("NOTRUNC.")[0].contains("ends with a period"));
        assert_eq!(refusals(Dialect::Ibm, Line::Process("NOTRUNC /ARITH(EXTEND)".into()), Place::BeforeAll), ["not understood as options: /ARITH(EXTEND)"]);
        assert!(refused("CONSTANT SIGN 5 NOTRUNC")[0].ends_with("as the value has to be in parentheses or quotes"));
        for good in ["CONSTANT A (5)", "CONSTANT A \"x y\"", "CONSTANT A(0)", "DEFINE X (TRUE)", "DEFINE X (false)", "DEFINE X (-3)", "DEFINE X \"a\""] {
            assert_eq!(refused(good), [""; 0], "{good}");
        }
        for (wrong, why) in [
            ("CONSTANT A 5", "the value has to be in parentheses or quotes"),
            ("CONSTANT A (1.5)", "0 or a positive integer"),
            ("CONSTANT A (-1)", "0 or a positive integer"),
            ("CONSTANT(A \"B\")", "the name in the parentheses"),
            ("DEFINE X (1.5)", "an integer, TRUE or FALSE"),
            ("DEFINE", "without a name"),
        ] {
            let all = refused(wrong);
            assert!(all.len() == 1 && all[0].contains(why), "{wrong}: {all:?}");
        }
        assert_eq!(set("DEFAULTBYTE\"64\"").rules.run.first_value, Some(crate::FirstValue::Byte(64)));
        // FOLD-CALL-NAME"LOWER" with NOCASE, in any order; not with CASE.
        for text in ["FOLDCALLNAME\"LOWER\"", "CASE NOCASE FOLDCALLNAME\"LOWER\"", "NOCASE FOLD-CALL-NAME\"LOWER\""] {
            assert_eq!(set(text).rules.run.program_names, Some(ProgramNames::LowerCase), "{text}");
        }
        for text in ["FOLDCALLNAME\"LOWER\" NOFOLDCALLNAME", "FOLDCALLNAME\"LOWER\" FOLDCALLNAME\"UPPER\""] {
            assert_eq!(set(text).rules.run.program_names, Some(ProgramNames::AnyCase), "{text}");
        }
        assert_eq!(refused("FOLDCALLNAME\"LOWER\" CASE"), [format!("not supported: the option CASE, {}", point("UDI005", "as FOLD-CALL-NAME is not known with CASE"))]);
        assert_eq!(set("DEFAULTBYTE\"32\"").rules.run.first_value, Some(crate::FirstValue::Byte(32)));
        // What follows still counts.
        assert!(refused("CONSTANT A 5 NOTRUNC").len() == 1 && set("CONSTANT A (5) NOTRUNC").rules.run.cuts_binaries == Some(false));
        for (wrong, why) in [("SEQUENTIAL\"ANSI\"", "HRCDRHCDIR5X"), ("DEFAULTBYTE\"255\"", "from 0 to 254"), ("DECLARE\"3\"", "1 or 2")] {
            assert!(refused(wrong)[0].contains(why), "{wrong}: {:?}", refused(wrong));
        }
    }

    /// MF"n", MFLEVEL"n" and LANGLEVEL"n" (HRCDRHCDIR4E): the levels from 1 to that of the release. Up to 10 data names are cut
    /// to 30 characters; 7 sets DBCS"2", those above it DBCS"3" and DBSPACE. Up to 7 NODBSPACE is the default (HRCDRHCDIR2J).
    #[test]
    fn micro_focus_levels_hrcdrhcdir4e_hrcdrhcdir2j() {
        let applied = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (settings, out)
        };
        for name in ["MF", "MFLEVEL", "LANGLEVEL"] {
            for level in 1..=24 {
                let (s, out) = applied("MF", &format!("NOMF {name}\"{level}\""));
                assert_eq!(out, Vec::<String>::new(), "{name} {level}");
                let dbcs = match level {
                    1..=6 => None,
                    7 => Some(2),
                    _ => Some(3),
                };
                assert_eq!((s.no_mf, s.cuts_data_names(), s.dbcs, s.dbcs_space), (false, level <= 10, dbcs, level > 7), "{name} {level}");
            }
            // From 15 on nothing else changes: the words are those of the grammars. From 11 on INITIALIZE leaves pointers (HRLHLHPDF90B).
            assert!(applied("MF", &format!("{name}\"15\"")).0.does_same(&Settings::new(Rules::of(Dialect::MicroFocus).with_syntax("MF"))), "{name}");
            let refused = |syntax: &str, value: &str| {
                let expected = format!("not supported: the option {name}\"{value}\", as its value is a level from 1 to that of the release, 24 at most (HRCDRHCDIR4E)");
                let (s, out) = applied(syntax, &format!("{name}\"{value}\""));
                assert_eq!(out, [expected], "{syntax} {name} {value}");
                assert!(s.does_same(&Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax))), "{syntax} {name} {value}");
            };
            for value in ["0", "25", "256", "+7", "X"] {
                refused("MF", value);
            }
        }
        // At the levels 10 and 11 the last is 10, as 11 needs EARLY-RELEASE (cyadir), but in the list of DIALECT"MF".
        for syntax in ["MF:OC-4.1", "MF:LEVEL-11", "MF:SX-2.0", "MF:SX-2.2"] {
            let expected = "not supported: the option MF\"11\", as it cannot be set unless EARLY-RELEASE has been, which is not supported, and the default is \"10\" (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1)";
            assert_eq!(applied(syntax, "MF\"11\"").1, [expected], "{syntax}");
        }
        for syntax in ["MF:NE-3.0", "MF:NE-3.1"] {
            let expected = "not supported: the option MF\"11\", as it needs EARLY-RELEASE in the books of the other products of level 11 (cyadir of Server Express 1.0 to 2.2 SP1), and no book of the directives of Net Express 3.0 or 3.1 was found which would tell whether it does here";
            assert_eq!(applied(syntax, "MF\"11\"").1, [expected], "{syntax}");
        }
        // The products of level 11 cut no names: their page of MF does not say so (cyadir), and a word may have 31 characters
        // (lrclan). Those of level 12 do (rhcdir4e); those up to level 10 have words of 30 characters at most (lrclan of OC4.1).
        for (syntax, only_30, cuts) in [
            ("MF:LEVEL-9", true, false), ("MF:COBOL-3.2", true, false), ("MF:OC-4.1", true, false), ("MF:SX-2.0", false, false), ("MF:NE-3.1", false, false),
            ("MF:SX-2.2", false, false), ("MF:SX-5.0", false, true), ("MF:VC-2.1", false, true), ("MF", false, true),
        ] {
            let level = if syntax == "MF:LEVEL-9" { 9 } else { 10 };
            let settings = applied(syntax, &format!("MF\"{level}\"")).0;
            assert_eq!((settings.allows_only_30_characters(), settings.cuts_data_names()), (only_30, cuts), "{syntax}");
        }
        // Only the products of the levels 1 and 2 have ALPHABETIC without lower case (compatibility-guide-90); with the directive
        // in a later one ANS85 tells it (HRCDRHCDIR18, cyadir).
        for (syntax, line, upper) in [("MF:LEVEL-1", "", true), ("MF:LEVEL-2", "", true), ("MF:LEVEL-3", "", false), ("MF", "MF\"1\"", false), ("MF:OC-4.1", "MF\"2\"", false)] {
            assert_eq!(applied(syntax, line).0.alphabetic_is_upper_case(), upper, "{syntax} {line}");
        }
        // DIALECT with MF, MF"11" or NOMF in its list takes the place of a level before it (HRCDRHCDIRB7, HRCDRHCDIRB0, cyadir).
        for (syntax, dialect) in [("MF", "MF"), ("MF", "ANS85"), ("MF:SX-2.0", "MF"), ("MF:SX-2.2", "MF"), ("MF:SX-5.0", "MF"), ("MF:VC-2.1", "MF")] {
            let (s, out) = applied(syntax, &format!("MF\"9\" DIALECT\"{dialect}\""));
            assert_eq!((out, s.given_mf_level), (Vec::<String>::new(), None), "{syntax} {dialect}");
        }
        // By the release: its own level is the last.
        for (syntax, own) in [("MF:OC-4.1", 10), ("MF:SX-2.2", 10), ("MF:SX-4.0-SP2", 12), ("MF:VC-2.3", 18), ("MF:VC-4.0", 19), ("MF:VC-10.0", 23), ("MF:VC-12.0", 24)] {
            assert_eq!(applied(syntax, &format!("MF\"{own}\"")).1, Vec::<String>::new(), "{syntax}");
            assert_eq!(applied(syntax, &format!("MF\"{}\"", own + 1)).1.len(), 1, "{syntax}");
        }
        // The last one counts.
        let of = |line: &str| {
            let s = applied("MF", line).0;
            (s.cuts_data_names(), s.dbcs_space)
        };
        assert_eq!(of("MF\"9\" MF\"12\""), (false, true));
        // NODBSPACE is only the default up to 7: a directive which tells DBSPACE counts, before or after.
        for line in ["DBSPACE MF\"6\"", "MF\"6\" DBSPACE", "MF\"8\" MF\"6\"", "DBCS\"2\" MF\"7\""] {
            assert_eq!(of(line), (true, true), "{line}");
        }
        assert_eq!(of("NODBSPACE LANGLEVEL\"8\""), (true, true));
    }

    /// MF without a level: "sets MF"10"" with the products of the levels 10 and 11 (cyadir of Object COBOL 4.1 and Server Express
    /// 1.0 to 2.2 SP1). With the others, whose page HRCDRHCDIR4E does not tell it, the point UDI070 where it could change something.
    #[test]
    fn micro_focus_without_a_level_cyadir_hrcdrhcdir4e() {
        let applied = |syntax: &str, level: &str, line: &str| {
            let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
            rules.unspecified.take(level).unwrap();
            let mut settings = Settings::new(Arc::new(rules));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (out, (settings.given_mf_level, settings.dbcs, settings.dbcs_space, settings.no_mf))
        };
        for name in ["MF", "MFLEVEL", "LANGLEVEL"] {
            // LANGLEVEL is a directive from 2.1 on only.
            let is_there = |syntax: &str| name != "LANGLEVEL" || Rules::of(Dialect::MicroFocus).with_syntax(syntax).mf_level().is_none_or(|l| l >= 16);
            assert_eq!(applied("MF:OC-4.1", "refuse", name).0.is_empty(), name != "LANGLEVEL", "{name}");
            for syntax in ["MF:OC-4.1", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-10", "MF:LEVEL-11"].into_iter().filter(|s| is_there(s)) {
                for before in ["", "MF\"7\" ", "NODBCS NODBSPACE ", "NOMF "] {
                    assert_eq!(applied(syntax, "refuse", &format!("{before}{name}")), (vec![], (Some(10), Some(3), true, false)), "{syntax} {before}{name}");
                }
            }
            // Nothing which it could change was given.
            for before in ["", "NOMF ", "DBCS\"3\" ", "MF\"24\" "] {
                let (out, (.., no_mf)) = applied("MF", "refuse", &format!("{before}{name}"));
                assert_eq!((out, no_mf), (vec![], false), "{before}{name}");
            }
            for (syntax, own) in [("MF", 24), ("MF:NE-3.0", 11), ("MF:NE-3.1", 11), ("MF:SX-4.0-SP2", 12), ("MF:LEVEL-14", 14), ("MF:VC-2.3", 18), ("MF:VC-11.0", 24)].into_iter().filter(|(s, _)| is_there(s)) {
                for before in ["MF\"9\"", "DBCS\"2\"", "NODBCS", "NODBSPACE"] {
                    let line = format!("{before} {name}");
                    let start = format!("not supported: the option {name}, after a level, DBCS or DBSPACE which it could change, as no page tells what it sets without a level (HRCDRHCDIR4E) (UDI070 unspecified.directives.mf-without-level, unknown: ");
                    for level in ["refuse", "measured"] {
                        let (out, _) = applied(syntax, level, &line);
                        assert!(matches!(out.as_slice(), [one] if one.starts_with(&start)), "{syntax} {level} {line}: {out:?}");
                    }
                    crate::unspecified::take_reached();
                    assert_eq!(applied(syntax, "UDI070=unguaranteed", &line), (vec![], (Some(own), Some(3), true, false)), "{syntax} {line}");
                    let noticed: Vec<String> = crate::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
                    assert_eq!(noticed, ["UDI070"], "{syntax} {line}");
                }
            }
        }
    }

    /// The reading of the source and the settings agree on what MF without a level does to DBSPACE (cyadir, HRCDRHCDIR2J).
    #[test]
    fn micro_focus_without_a_level_dbspace_cyadir_hrcdrhcdir2j() {
        for (version, level) in [("OC-4.1", (10, true)), ("SX-2.2", (10, true)), ("LEVEL-11", (10, true)), ("NE-3.1", (11, false)), ("SX-5.0", (12, false)), ("LEVEL-7", (7, false))] {
            assert_eq!(mf_alone(Some(version)), level, "{version}");
        }
        assert_eq!(mf_alone(None), (24, false));
        for syntax in ["MF", "MF:SX-2.2", "MF:LEVEL-7", "MF:VC-2.1"] {
            let version = syntax.strip_prefix("MF:");
            for before in ["", "NODBSPACE", "DBSPACE", "MF\"7\"", "MF\"6\" DBSPACE"] {
                let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
                rules.unspecified.take("UDI070=unguaranteed").unwrap();
                let mut settings = Settings::new(Arc::new(rules));
                assert_eq!(settings.apply(&Line::Set(before.into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {before}");
                let (is_on, is_given) = (settings.dbcs_space, settings.dbcs_space_given);
                let read = dbspace_by_mf_alone(version, is_on, is_given).map_or((is_on, is_given), |on| (on, true));
                assert_eq!(settings.apply(&Line::Set("MF".into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {before}");
                assert_eq!((settings.dbcs_space, settings.dbcs_space_given), read, "{syntax} {before}");
            }
        }
    }

    /// INITIALIZE where the books do not tell whether it sets pointers and object references: UDI071 at level 14, where lhpdf90b of
    /// REUZE Developer 6.0d and HRLHLHPDF90B of Studio Enterprise Edition 6.0 do not agree; UDI072 for object references up to
    /// level 11 (lrpdf9).
    #[test]
    fn micro_focus_initialize_asks_udi071_udi072_lhpdf90b_lrpdf9() {
        for (syntax, pointers, objects, code) in [
            ("MF:LEVEL-14", true, false, Some("UDI071")), ("MF:LEVEL-14", false, true, Some("UDI071")), ("MF:LEVEL-13", true, false, Some("UDI071")), ("MF:LEVEL-14", false, false, None),
            ("MF:SX-2.2", false, true, Some("UDI072")), ("MF:OC-4.1", true, true, Some("UDI072")), ("MF:NE-3.0", false, true, Some("UDI072")), ("MF:SX-2.2", true, false, None),
            ("MF:SX-5.0", true, true, None), ("MF:LEVEL-15", true, true, None), ("MF", true, true, None),
        ] {
            let asked = |level: &str| {
                let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
                rules.unspecified.take(level).unwrap();
                Settings::new(Arc::new(rules)).initialize_asks("A", pointers, objects)
            };
            for level in ["refuse", "measured"] {
                match (asked(level), code) {
                    (Ok(()), None) => {}
                    (Err(why), Some(code)) if why.starts_with("not supported: INITIALIZE of A, ") && why.contains(&format!("({code} ")) => {}
                    (other, _) => panic!("{syntax} {level}: {other:?}"),
                }
            }
            crate::unspecified::take_reached();
            assert_eq!(asked("unguaranteed"), Ok(()), "{syntax}");
            let noticed: Vec<String> = crate::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
            assert_eq!(noticed, code.map(String::from).into_iter().collect::<Vec<_>>(), "{syntax}");
        }
    }

    /// Whether INITIALIZE sets pointers: from MF15 on unless NOINITPTR is given, below it only with INITPTR (HRLHLHPDF90B,
    /// GUID-71314EC2); always with those of level 12 (lhpdf90b), and at 14 once UDI071 is accepted; never up to level 11 (lrpdf9).
    #[test]
    fn micro_focus_pointers_by_level_hrlhlhpdf90b_guid_71314ec2() {
        for (syntax, line, sets) in [
            ("MF", "", true), ("MF", "MF\"15\"", true), ("MF", "MF\"14\"", false), ("MF", "NOMF", false), ("MF", "DIALECT\"ANS85\"", false),
            ("MF", "MF\"14\" DIALECT\"MF\"", true), ("MF", "MF\"14\" INITPTR", true), ("MF", "INITPTR MF\"14\"", true), ("MF", "NOINITPTR MF\"15\"", false),
            ("MF:LEVEL-15", "", true), ("MF:LEVEL-15", "MF\"14\"", false), ("MF:VC-2.1", "MF\"14\"", false), ("MF:VC-2.3", "", true),
            ("MF:LEVEL-14", "", true), ("MF:SX-4.0-SP2", "MF\"9\"", true), ("MF:NE-5.1", "NOMF", true),
            ("MF:SX-2.2", "", false), ("MF:NE-3.0", "", false), ("MF:OC-4.1", "", false),
        ] {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), Vec::<String>::new(), "{syntax} {line}");
            assert_eq!(settings.initializes_pointers(), sets, "{syntax} {line}");
        }
    }

    /// The names of 11.0 ("What was new in 11.0", page 28 of the Cumulative Changes of 12.0) do what
    /// the old names do. SIGN"MF" is SIGN"ASCII" (HRCDRHCDIR61 of Visual COBOL 11.0).
    #[test]
    fn micro_focus_names_of_11() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let renamed = "ARITHMETIC\"ROCKET\" PERFORM-TYPE\"ROCKET\" SIGN\"ROCKET\" SIGN\"MF\" NOSYNC LANGLEVEL NOALTCOMMENT ALTCOMMENT";
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set(renamed.into()), Place::BeforeAll), [""; 0]);
        assert_eq!(set("ARITHMETIC\"ROCKET\"").rules.run, set("ARITHMETIC\"MF\"").rules.run);
        assert_eq!(set("FLAG\"ROCKET\"").flag, set("FLAG\"MF\"").flag);
        assert_eq!(set("NOLANGLEVEL").no_mf, set("NOMF").no_mf);
        assert!(set("NOLANGLEVEL LANGLEVEL").does_same(&plain));
        // As with "MF": FP-ROUNDING and COPYSEARCH have no such value (HRCDRHCDIR8R, GUID-FBE3DF53).
        assert_eq!(set("SYNC\"8\"").rules.storage, set("MFSYNC\"8\"").rules.storage);
        for wrong in ["FP-ROUNDING\"ROCKET\"", "COPYSEARCH\"ROCKET\"", "CHECKDIV\"ILZERO\""] {
            let all = refusals(Dialect::MicroFocus, Line::Set(wrong.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {wrong}")), "{all:?}");
        }
    }

    /// FLAG with FLAGAS"S" or "E" is known for the dialects with icons on the boxes of the Language
    /// Reference (HRLHLHNOTN), for ANS74, and for OSVS, DOSVS and VSC2; not for SAA, MVS and the others.
    #[test]
    fn micro_focus_flags_as_errors() {
        for known in ["OSVS", "DOSVS", "VSC2", "ANS74", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF", "ROCKET"] {
            let line = format!("FLAG\"{known}\" FLAGAS\"S\"");
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(line.as_str().into()), Place::BeforeAll), [""; 0], "{line}");
        }
        for unknown in ["SAA", "MVS", "XOPEN", "BS2000"] {
            let line = format!("FLAG\"{unknown}\" FLAGAS\"E\"");
            let all = refusals(Dialect::MicroFocus, Line::Set(line.as_str().into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].ends_with(&point("UDI003", &format!("as what {unknown} lacks is not known"))), "{all:?}");
        }
        // FLAGSTD flags what is not of the levels and modules of the standard of 1985 which it
        // names (HRCDRHCDIR3E), by the marks of the grammars; a string the page does not allow is
        // refused.
        for line in [r#"FLAGSTD"H X""#, r#"FLAGSTD"H M""#, r#"FLAGSTD"R""#, r#"FLAGSTD"H D1 D2""#] {
            let all = refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].contains("as its string is not one subset"), "{line}: {all:?}");
        }
        for line in [r#"FLAGSTD"H""#, r#"FLAGSTD"H C2 D2 S2 R O" FLAGAS"S""#, r#"FLAGSTD"I C1 D1 S1" FLAGAS"S""#, r#"FLAGSTD"M C2 D2 S2 R" FLAGAS"S""#, r#"FLAGAS"E" FLAGSTD"M""#, r#"FLAGSTD"M" FLAGAS"W""#, r#"FLAGSTD"M" NOFLAGSTD FLAGAS"S""#, r#"DIALECT"ANS85""#] {
            let all = refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
            assert!(!all.iter().any(|r| r.contains("FLAGSTD")), "{line}: {all:?}");
        }
        // "FLAG and FLAGSTD provide similar functionality and thus only one can be used" (HRCDRHCDIR3E): refused where both hold
        // after the whole line, in any order, and their flags are errors.
        let both = |line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(settings.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            settings.flags_by_both()
        };
        for (line, flag, severity) in [
            (r#"DIALECT"ANS85" FLAG"ANS85" FLAGAS"S""#, "ANS85", 'S'),
            (r#"FLAGAS"E" FLAGSTD"H" FLAG"OSVS""#, "OSVS", 'E'),
            (r#"FLAG"OSVS" FLAGAS"S" FLAGSTD"H" FLAGSTD"M""#, "OSVS", 'S'),
            (r#"FLAGSTD"H" NOFLAGSTD FLAG"OSVS" FLAGAS"S" FLAGSTD"M""#, "OSVS", 'S'),
        ] {
            let why = format!("not supported: FLAG\"{flag}\" with FLAGSTD and FLAGAS\"{severity}\", as only one of FLAG and FLAGSTD can be used (HRCDRHCDIR3E): give NOFLAG or NOFLAGSTD");
            assert_eq!(both(line), Some(why), "{line}");
        }
        // The one is ended by NO, also after the pair, by DIALECT"MF" (HRCDRHCDIRB7), and FLAGSTD by the list of a dialect which sets FLAG (HRCDRHCDIRBA).
        for line in [r#"FLAG"OSVS" FLAGSTD"H""#, r#"FLAG"OSVS" FLAGSTD"H" FLAGAS"W""#, r#"FLAG"OSVS" NOFLAG FLAGSTD"H" FLAGAS"S""#, r#"DIALECT"ANS85" NOFLAGSTD FLAG"ANS85" FLAGAS"S""#, r#"DIALECT"ANS85" DIALECT"MF" FLAG"ANS85" FLAGAS"S""#, r#"DIALECT"ANS85" FLAG"ANS85" FLAGAS"S" NOFLAGSTD"#, r#"FLAG"OSVS" FLAGAS"S" FLAGSTD"H" NOFLAG"#, r#"FLAG"OSVS" FLAGAS"S" FLAGSTD"H" NOFLAGAS"#] {
            assert_eq!(both(line), None, "{line}");
        }
        // By the list of a dialect which is itself refused here.
        let mut settings = Settings::new(Rules::of(Dialect::MicroFocus));
        settings.apply(&Line::Set(r#"FLAGAS"S" FLAGSTD"H" DIALECT"OSVS""#.into()), Place::BeforeAll);
        assert_eq!(settings.flags_by_both(), None);
    }

    /// The directives which the books of a level do not have (see MF_LEVELS) are refused when they are
    /// given, but not when DIALECT sets them.
    #[test]
    fn micro_focus_levels() {
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        // DPC-IN-DATA is in the contents from Visual COBOL 6.0 (level 21) on.
        assert!(at("MF:LEVEL-20", "DPC-IN-DATA\"ALL\"")[0].ends_with("the contents of Visual COBOL and Enterprise Developer 5.0 do not have it"));
        assert_eq!(at("MF:LEVEL-21", "DPC-IN-DATA\"ALL\""), [""; 0]);
        assert_eq!(at("MF", "NODPC-IN-DATA"), [""; 0]);
        // INITPTR is in the contents of 5.0 and in the list of the directives of Enterprise Developer 2.1
        // (HRCDRHCDIR0W), but in no book up to level 12, and so not taken to be there for 13 to 15.
        assert!(at("MF:LEVEL-12", "NOINITPTR")[0].contains("no directive up to level 12"));
        assert!(at("MF:LEVEL-15", "INITPTR")[0].contains("levels 13 to 15"));
        for level in ["MF:LEVEL-16", "MF:LEVEL-19", "MF:LEVEL-20"] {
            assert_eq!(at(level, "NOINITPTR"), [""; 0], "{level}");
        }
        // By the lists of the directives (HRCDRHCDIR0W) and the pages of the directives of each product of levels
        // 16 to 19 on amc.rocketsoftware.co.jp (2026-12-17), each first at the level after the one refused:
        // ILPARAMS from 2.2 Update 1 (17), EOF-1A from 2.3 (18), DISPSIGN and ILSMARTTRIM from 4.0 (19), as the
        // lists of changes have them too (Cumulative Changes 12.0, pp. 85, 78 and 63); TRUNCALLNAME of the books up
        // to level 12 is in the lists of 2.1 to 2.3, not in those of 3.0 and 4.0.
        for (line, refused, from) in [
            ("ILPARAMS\"X\"", "MF:LEVEL-16", "MF:LEVEL-17"),
            ("EOF-1A", "MF:LEVEL-17", "MF:LEVEL-18"),
            ("DISPSIGN\"ALL\"", "MF:LEVEL-18", "MF:LEVEL-19"),
            ("ILSMARTTRIM", "MF:LEVEL-18", "MF:LEVEL-19"),
        ] {
            assert!(at(refused, line)[0].contains(&format!("no directive of level {}", &refused["MF:LEVEL-".len()..])), "{line}: {:?}", at(refused, line));
            assert_eq!(at(from, line), at("MF", line), "{line}");
        }
        // ACU is in no book up to level 12, and so not taken to be there for 13 to 15, though 2.1 has it.
        assert!(at("MF:LEVEL-15", "ACU")[0].contains("levels 13 to 15"));
        assert_eq!(at("MF:LEVEL-16", "ACU"), at("MF", "ACU"));
        assert_eq!(at("MF:LEVEL-18", "TRUNCALLNAME\"6\""), [""; 0]);
        assert!(at("MF:LEVEL-19", "TRUNCALLNAME\"6\"")[0].contains("of level 19: the lists of the directives (HRCDRHCDIR0W) of Visual COBOL"));
        // NATIONAL, which allows numbers and edited items with USAGE NATIONAL, came with 2.3 Update 2, of level 18
        // (Cumulative Changes 12.0, p. 72), with COMMAND-LINE-LINKAGE and EBC-COL-SEQ: known there, although the list
        // of 2.3 does not have them, and from there answered as at the last level (where national items are refused,
        // whatever it says). The products of level 18 before 2.3 Update 2 do not have them (HRCDRHCDIR0W of ED22U2,
        // ED23 and ED23U1; that of VC23U2 has them); level 18 alone stands for 2.3 Update 2.
        for line in ["NATIONAL\"2\"", "COMMAND-LINE-LINKAGE", "EBC-COL-SEQ"] {
            for level in ["MF:LEVEL-12", "MF:LEVEL-17", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1"] {
                assert!(at(level, line)[0].contains("2.3 Update 2"), "{line} {level}");
            }
            for level in ["MF:LEVEL-18", "MF:VC-2.3-U2", "MF:LEVEL-19", "MF:LEVEL-20"] {
                assert_eq!(at(level, line), at("MF", line), "{line} {level}");
            }
        }
        // NOTRUNC is in all of them; MF is an older name of LANGLEVEL, which HRCDRHCDIR4E still allows.
        for level in ["MF:LEVEL-10", "MF:LEVEL-15", "MF:LEVEL-22"] {
            assert_eq!(at(level, "NOTRUNC"), [""; 0], "{level}");
        }
        assert!(!MF_LEVELS.iter().any(|(name, _)| matches!(*name, "MF" | "MFLEVEL" | "TRUNC")));
        // Up to level 10 there is no DIALECT (cyadir of Object COBOL 4.1); before level 16 MF and ANS85 set the lists of the
        // books of their products (T0420, see micro_focus_dialects_before_16_rhcdirb7_rhcdirb0).
        for level in ["MF:LEVEL-10", "MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-5"] {
            for line in ["DIALECT\"MF\"", "DIALECT\"ANS85\"", "DIALECT\"OSVS\""] {
                assert_eq!(at(level, line), [format!("not supported: the option {line}, {DIALECT_CAME_WITH_LEVEL_11}")], "{line} {level}");
            }
        }
        for level in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
            assert_eq!(at(level, "DIALECT\"MF\""), [""; 0], "{level}");
        }
    }

    /// The directives which only the books up to level 12 have (cyadir of Object COBOL 4.1, OC, and Server Express
    /// 1.0 to 4.0 SP2, SE), each by its entry there; from level 13 on, see micro_focus_levels.
    #[test]
    fn micro_focus_directives_up_to_level_12() {
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        let none = "64KPARA NO64KSECT ASMLIST NOASSUME BROWSE CHECKSTACK CHIP\"16\" NODATALIT DEFFILE\"x.def\" DEFFILETYPE\"NT\" NODLL \
                    FAULTFIND FIXING\"20\" FLAGCHIP GNTANLZ\"TICK\" GNTLEVEL\"1\" INCLUDEFILLER NOKEEPINT LINKCOUNT\"100\" NOLINKLIB \
                    MASM MFOO NOMFSCCS MODEL\"LARGE\" NESTCALL NONESTLOCALSTORAGE OPTSPEED OPTSIZE PARAS NOPROTMODE NOPUBLICENTRY \
                    REALOVL REGPARM\"IN\" SEGCROSS SEGSIZE\"4096\" SHOWSHUFFLE SIGNCOMPARE SMALLDD SOURCEEXT\"cob\" TABLESEGCROSS \
                    TARGET\"486\" TRICKLECHECK EXTINDEX NOEXTINDEX TRUNCALLNAME\"8\" NOTRUNCALLNAME NOBADSIGNS NOHOSTSIGNS NOCALLADIS \
                    NOCALLMAP NOCALLMCS NOCONVERTPTR NORDEFPTR NOOLDFILEIO NOEXPANDDATA NOOBJLITE NOISO2000 NOOLDSTRSUB NOSYSIN \
                    NOEARLYRELEASE";
        assert_eq!(at("MF:LEVEL-12", none), [""; 0]);
        let set_at = |level: &str, line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(level));
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            s
        };
        assert!(set_at("MF:LEVEL-12", "EXTINDEX").external_indexes && !set_at("MF:LEVEL-12", "EXTINDEX NOEXTINDEX").external_indexes);
        assert_eq!(set_at("MF:LEVEL-12", "TRUNCALLNAME\"6\"").call_names_cut, Some(6));
        for (line, why) in [
            ("ANALYZE", "does not let it be in $SET (cyadir of Object COBOL 4.1)"),
            ("NOCICS-CPY", "BLL cells of CICS"),
            ("CICSOPTIMIZE", "BLL cells of CICS"),
            ("EANIM\"2\"", "does not let it be in $SET"),
            ("EDITOR\"MF\"", "does not let it be in $SET"),
            ("GANIM", "does not let it be in $SET"),
            ("LOGICOPT", "does not let it be in $SET"),
            ("RNIM", "does not let it be in $SET"),
            ("NOSTRUCT", "does not let it be in $SET"),
            ("XNIM", "does not let it be in $SET"),
            ("BADSIGNS", "what a sign which is not valid gives"),
            ("HOSTSIGNS", "what a sign which is not valid gives"),
            ("CALLADIS\"H\"", "how the program which it names is called"),
            ("CALLMAP\"H\"", "how the program which it names is called"),
            ("CALLMCS", "how the program which it names is called"),
            ("CONVERTPTR", "redefines a POINTER"),
            ("RDEFPTR", "redefines a POINTER"),
            ("ENSUITE\"1\"", "for internal use"),
            ("OLDFILEIO", "for internal use"),
            ("EXPANDDATA", "IS INITIAL and CANCEL"),
            ("OBJLITE", "when CANCEL"),
            ("ISO2000", "which behaviours it changes"),
            ("OLDSTRSUB", "each subscript is evaluated"),
            ("SYSIN", "SYSIN and SYSOUT"),
            ("EARLY-RELEASE", "which syntax it adds"),
            ("TRUNCALLNAME\"0\"", ""),
        ] {
            let all = at("MF:LEVEL-12", line);
            assert!(all.len() == 1 && all[0].contains(why), "{line}: {all:?}");
        }
        // At the last level each of them is refused as the pages of Visual COBOL 11.0 do not have it, but COMS85.
        let old = "64KPARA 64KSECT ANALYZE ASMLIST ASSUME BADSIGNS BROWSE CALLADIS CALLMAP CALLMCS CHECKSTACK CHIP CICSCPY \
                   CICSOPT CICSOPTIMIZE CONVERTPTR DATALIT DEFFILE DEFFILETYPE DLL EANIM EARLYRELEASE EDITOR ENSUITE EXPANDDATA \
                   EXTINDEX FAULTFIND FIXING FLAGCD FLAGCHIP GANIM GNTANLZ GNTLEVEL HOSTSIGNS INCLUDEFILLER ISO2000 KEEPINT \
                   LINKCOUNT LINKLIB LOGICOPT MASM MFOO MFSCCS MODEL NESTCALL NESTLOCALSTORAGE OBJLITE OLDFILEIO OLDSTRSUB \
                   OPTSIZE OPTSPEED PARAS PROTMODE PUBLICENTRY RDEFPTR REALOVL REGPARM RNIM SEGCROSS SEGSIZE SHOWSHUFFLE \
                   SIGNCOMPARE SMALLDD SOURCEEXT STRUCT SYSIN TABLESEGCROSS TARGET TRICKLECHECK TRUNCALLNAME XNIM";
        let old: Vec<&str> = old.split(' ').filter(|n| !n.is_empty()).collect();
        assert_eq!(old.len() + 1, MF_LEVELS.iter().filter(|(_, bits)| *bits == 0b000001).count());
        for name in old {
            for line in [name.to_string(), format!("NO{name}")] {
                let all = at("MF", &line);
                assert!(all.len() == 1 && all[0].contains("none of the 430 pages"), "{line}: {all:?}");
            }
        }
    }

    /// Each of the 18 `$SET` lines of the class-library sources of Personal COBOL for Windows 1.1 (1996), as they are
    /// there: MFOO (MF-OO, 0171 of the cyadir of Object COBOL 4.1), LINKCOUNT (0154; 0127 of Server Express 1.0; "not
    /// in this product" in mgdirs of Server Express 4.0 SP2), NOSMALLDD (0248, 16-bit only) and LOCALCOUNT
    /// (HRCDRHCDIR49). With the level of Object COBOL 4.1 they are taken without effect; at the last level MFOO,
    /// LINKCOUNT and SMALLDD are refused, as the pages of Visual COBOL 11.0 do not have them.
    #[test]
    fn personal_cobol_class_library_directives() {
        let lines = [
            "mfoo", "linkcount(150) mfoo", "localcount(200) linkcount(150) mfoo", "linkcount(200) mfoo localcount(200)",
            "mfoo localcount(100)", "localcount(150) linkcount(150) mfoo", "linkcount(150) mfoo localcount(150)",
            "nosmalldd mfoo linkcount(250)", "nosmalldd mfoo", "mfoo localcount(150)", "mfoo linkcount(255)",
            "mfoo linkcount(110)", "mfoo linkcount(100)", "localcount(250) linkcount(150) mfoo",
            "localcount(150) mfoo linkcount(200)", "localcount(150) linkcount(200) mfoo",
            "linkcount(150) mfoo localCount(200)", "linkcount(150) localcount(100) mfoo",
        ];
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        for line in lines {
            assert_eq!(at("MF:OC-4.1", line), [""; 0], "{line}");
            let all = at("MF", line);
            let refused = line.split(' ').filter(|w| !w.to_ascii_uppercase().starts_with("LOCALCOUNT")).count();
            assert!(all.len() == refused && all.iter().all(|m| m.contains("none of the 430 pages")), "{line}: {all:?}");
        }
        assert_eq!(at("MF", "localcount(200)"), [""; 0]);
    }

    /// Directives for finding sources and copybooks, for warnings, and for precompilers and files
    /// which are not done here.
    #[test]
    fn micro_focus_sources_and_precompilers() {
        let none = "COPYSEARCH\"RM-EXPANDED\" OSEXT\"cob\" INC-FORMAT\"MAINFRAME\" NOPANVALET-INCLUDES-IN-COMMENTS SHOWPERFORMOVERLAP \
                    NODB2 NOEXECSQL-FLAG NOHOSTRW NOXMLGEN";
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set(none.into()), Place::BeforeAll), [""; 0]);
        for (line, why) in [
            ("DB2(DB=SAMPLE)", "DB2 LUW"),
            ("PCOMP\"prep\"", "precompile"),
            ("XMLGEN(WS)", "XML model"),
            ("HOSTRW", "ASA"),
            ("EXECSQL-FLAG\"PREPROCESSOR\"", "preprocessor or coprocessor"),
            ("ACUOPT(-Di)", "ACUCOBOL-GT"),
            ("INC-FORMAT\"OTHER\"", ""),
        ] {
            let all = refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].contains(why), "{line}: {all:?}");
        }
        // IGNOREEXEC, which the parser does, only before a program (see `Dialect::drop_ignored_exec`).
        assert!(with(Dialect::MicroFocus, Line::Set("IGNOREEXEC".into())).ignores_exec);
        assert!(refusals(Dialect::MicroFocus, Line::Set("IGNOREEXEC".into()), Place::InProgram)[0].contains("which is not before the first program"));
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("NOIGNOREEXEC".into()), Place::InProgram), [""; 0]);
        // ALPHA-LIT-CONT, which the parser and the semantics do, and BINLIT, anywhere.
        for line in ["ALPHA-LIT-CONT\"CR\"", "ALPHA-LIT-CONT\"margin\"", "BINLIT\"BOOLEAN\"", "BINLIT(NUMERIC)"] {
            assert_eq!(refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::InProgram), [""; 0], "{line}");
        }
        for (line, are_boolean) in [("BINLIT\"BOOLEAN\"", Some(true)), ("BINLIT(NUMERIC)", Some(false)), ("NOSPZERO", None)] {
            assert_eq!(with(Dialect::MicroFocus, Line::Set(line.into())).binary_literals_are_boolean, are_boolean, "{line}");
        }
        assert!(!refusals(Dialect::MicroFocus, Line::Set("ALPHA-LIT-CONT\"LF\"".into()), Place::BeforeAll).is_empty());
        // RUNTIME-ENCODING has no UTF16 (GUID-12D27CD2), and is before the program; SOURCE-ENCODING is
        // only from outside the source (GUID-8D8BB85B).
        assert!(!refusals(Dialect::MicroFocus, Line::Set("RUNTIME-ENCODING\"UTF16\"".into()), Place::BeforeAll).is_empty());
        assert!(refusals(Dialect::MicroFocus, Line::Set("RUNTIME-ENCODING\"UTF8\"".into()), Place::InProgram)[0].contains("which is not before the first program"));
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("SOURCE-ENCODING\"UTF16\"".into()), Place::Outside), [""; 0]);
        assert!(refusals(Dialect::MicroFocus, Line::Set("SOURCE-ENCODING\"UTF8\"".into()), Place::BeforeAll)[0].contains("can only be given outside it"));
        // SOURCETABSTOP from 1 to 255, on the first line (HRCDRHCDIRCE).
        assert_eq!(with(Dialect::MicroFocus, Line::Set("NO-SOURCETABSTOP".into())).tab_stop, Some(None));
        assert_eq!(with(Dialect::MicroFocus, Line::Set("SOURCETABSTOP\"255\"".into())).tab_stop, Some(Some(255)));
        for line in ["SOURCETABSTOP\"0\"", "SOURCETABSTOP\"256\""] {
            assert!(!refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll).is_empty(), "{line}");
        }
        assert!(refusals(Dialect::MicroFocus, Line::Set("SOURCETABSTOP\"4\"".into()), Place::InProgram)[0].contains("which is not before the first line of COBOL code (HRCDRHCDIRCE"));
    }

    /// FLAGCD up to level 12 (cyadir of Object COBOL 4.1 and Server Express 1.0 to 4.0 SP2): with FLAG,
    /// as errors it is refused, as no page lists the directives in conflict; as flags it changes nothing.
    #[test]
    fn micro_focus_flags_of_conflicts() {
        let at = |level: &str, line: &str| {
            let rules = Rules::of(Dialect::MicroFocus).with_syntax(level);
            Settings::new(rules).apply(&Line::Set(line.into()), Place::BeforeAll)
        };
        for line in [r#"FLAG"VSC2" FLAGCD"S""#, r#"FLAGCD"e" FLAG"OSVS""#, r#"FLAGAS"S" FLAGCD FLAG"VSC2""#, r#"FLAG"VSC2" FLAGCD FLAGAS"E""#] {
            let all = at("MF:LEVEL-12", line);
            assert!(all.len() == 1 && all[0].ends_with("does not list which settings conflict with a dialect"), "{line}: {all:?}");
        }
        for line in [r#"FLAG"VSC2" FLAGCD"W""#, r#"FLAG"VSC2" FLAGCD"I""#, r#"FLAG"VSC2" FLAGCD"#, r#"FLAGCD"S""#, r#"FLAGCD"S" NOFLAGCD FLAG"VSC2""#, r#"FLAG"VSC2" FLAGCD FLAGAS"W""#] {
            assert_eq!(at("MF:LEVEL-10", line), [""; 0], "{line}");
        }
        assert_eq!(at("MF:LEVEL-12", r#"FLAGCD"X""#), ["not supported: the option FLAGCD\"X\""]);
        // The list of the directives of Enterprise Developer 2.1 and 2.2 (HRCDRHCDIR0W) has it, and those of 2.2
        // Update 1 to 4.0 do not; 13 to 15 are taken to have it, as 12 and 16 have it.
        for level in ["MF:LEVEL-13", "MF:LEVEL-16"] {
            assert_eq!(at(level, "FLAGCD"), [""; 0], "{level}");
        }
        for level in ["MF:LEVEL-17", "MF:LEVEL-19"] {
            assert!(at(level, "FLAGCD")[0].contains(&format!("no directive of level {}", &level["MF:LEVEL-".len()..])), "{level}");
        }
        assert!(at("MF:LEVEL-22", "NOFLAGCD")[0].contains("no directive of level 22"));
        for level in ["MF", "MF:LEVEL-24"] {
            assert!(at(level, "NOFLAGCD")[0].contains("430 pages"), "{level}");
        }
        assert_eq!(Rules::of(Dialect::MicroFocus).with_syntax("MF:LEVEL-12").syntax.as_deref(), Some("MF:LEVEL-12"));
        assert_eq!(Rules::of(Dialect::MicroFocus).with_syntax("IBM:6.2").syntax.as_deref(), Some("MF"));
        assert_eq!(Rules::of(Dialect::MicroFocus).with_syntax("MF").syntax.as_deref(), Some("MF"));
        // Products are their levels (HRCDRHCDIR4E of 2.2 Update 2 and 11.0; the highest level of
        // their tables of reserved words), for the directives as for the communication module.
        let level = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax).level_of_micro_focus();
        assert_eq!(level("MF:NE-4.0"), Some(12));
        assert_eq!(level("MF:SX-2.2"), Some(11));
        assert_eq!(level("MF:VC-2.2-U1"), Some(17));
        // 2.3 Update 1 and 2 add no level (HRCDRHCDIR4E of ED23U1 and VC23U2 end at 18, as that of ED23). Among the
        // products of one level, the parents in releases/MF.toml tell which came before; a level alone is none.
        for version in ["MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:vc-2.3-u1"] {
            assert_eq!(level(version), Some(18), "{version}");
        }
        assert!(crate::micro_focus_product_before("VC-2.3", "VC-2.3-U1") && crate::micro_focus_product_before("VC-2.2-U2", "VC-2.3-U2"));
        assert!(!crate::micro_focus_product_before("VC-2.3-U1", "VC-2.3-U1") && !crate::micro_focus_product_before("VC-2.3-U2", "VC-2.3-U1"));
        assert!(!crate::micro_focus_product_before("LEVEL-18", "VC-2.3-U2") && !crate::micro_focus_product_before("VC-2.2-U1", "VC-2.3-U1"));
        assert_eq!(level("MF:VC-9.0"), Some(22));
        assert_eq!(level("MF:VC-11.0"), Some(24));
        // 12.0 adds no level: its default is LANGLEVEL"24" ("24: Visual COBOL and Enterprise Developer 11.0 or
        // later", the page of LANGLEVEL of 12.0, ~E4ZeWhLTSvyOkPcN7EanA).
        assert_eq!(level("MF:VC-12.0"), Some(24));
        assert!(Rules::of(Dialect::MicroFocus).with_syntax("MF:NE-5.1").mf_has_communication());
        assert!(!Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-2.1").mf_has_communication());
        assert_eq!(at("MF:NE-4.0", "FLAGCD"), at("MF:LEVEL-12", "FLAGCD"));
    }

    /// DBSPACE"MIXED" sets DBSPACE and its rules for SPACE; DBSPACE and NODBSPACE, the other forms of the directive,
    /// turn them off. A directive which sets DBSPACE after it is refused, as no page tells whether the rules stay, and
    /// so is CHARSET"EBCDIC" with it, in either order, which the page calls undefined (HRCDRHCDIR2J).
    #[test]
    fn micro_focus_dbspace_mixed_hrcdrhcdir2j() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let of = |text: &str| { let s = set(text); (s.dbcs_space, s.dbcs_space_mixed) };
        assert_eq!(of(""), (true, false));
        assert_eq!(of("NODBSPACE DBSPACE\"MIXED\""), (true, true));
        assert_eq!(of("DBSPACE(MIXED)"), (true, true));
        assert_eq!(of("DBSPACE\"MIXED\" DBSPACE"), (true, false));
        assert_eq!(of("DBSPACE\"MIXED\" NODBSPACE"), (false, false));
        assert_eq!(of("NCHAR\"2\" DBSPACE\"MIXED\""), (true, true));
        assert_eq!(dbspace_by("DBSPACE", &["\"MIXED\""], false), Some(true));
        assert_eq!(dbspace_by("DBSPACE", &["mixed"], false), Some(true));
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        for (text, last) in [("DBSPACE\"MIXED\" NCHAR\"2\"", "NCHAR\"2\""), ("DBSPACE\"MIXED\" JAPANESE", "JAPANESE"), ("DBSPACE\"MIXED\" SAA", "SAA")] {
            let all = refused(text);
            let why = point("UDI065", "after DBSPACE\"MIXED\", as it sets DBSPACE, and no page tells whether the rules of MIXED for SPACE stay (HRCDRHCDIR2J)");
            assert_eq!(all, [format!("not supported: the option {last}, {why}")], "{text}");
        }
        for (text, last) in [("DBSPACE\"MIXED\" CHARSET\"EBCDIC\"", "CHARSET\"EBCDIC\""), ("CHARSET\"EBCDIC\" DBSPACE\"MIXED\"", "DBSPACE\"MIXED\"")] {
            let all = refused(text);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {last}, as with DBSPACE\"MIXED\" and CHARSET\"EBCDIC\"")), "{text}: {all:?}");
        }
        assert!(refused("DBSPACE\"MIXED\" CHARSET\"ASCII\"").is_empty());
    }

    /// The values and forms which the pages of Enterprise Developer 2.3 do not have and a later product brought
    /// (T0400, tools/mf-manuals/ja-23-directive-changes.tsv): NO-SOURCETABSTOP (HRCDRHCDIRCE), the SIGN values besides
    /// ASCII and EBCDIC (HRCDRHCDIR61), RECMODE"RMCOBOL" (HRCDRHCDIR5H), DIALECT"ACU" (HRCDRHCDIR2P) and NOPRINT-EXT
    /// (HRCDRHCDIR58) from 2.3 Update 1, COMP"opt" (HRCDRHCDIR1Z) from 2.3 Update 2, CHECKDIV"ACOS" and "ISO2002"
    /// (HRCDRHCDIR1U) from 4.0. Refused at the products before and the lower levels, from outside the source too; at the
    /// first product, at the level alone (its latest product) and at the last level as before. What DIALECT"ACU" sets
    /// (SIGN"ACU") is not checked.
    #[test]
    fn micro_focus_values_by_product_hrcdrhcdirce_61_1z_5h_1u_2p_58() {
        let refused = |syntax: &str, line: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            settings.apply(&Line::Set(line.into()), place)
        };
        let u1 = ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF"];
        let before_u1 = ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:VC-2.2-U1", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-16"];
        for (line, page) in [
            ("NO-SOURCETABSTOP", "HRCDRHCDIRCE"),
            ("SIGN\"MF\"", "HRCDRHCDIR61"),
            ("SIGN\"IBM\"", "HRCDRHCDIR61"),
            ("SIGN\"ACU\"", "HRCDRHCDIR61"),
            ("SIGN\"MBP\"", "HRCDRHCDIR61"),
            ("SIGN\"NCR\"", "HRCDRHCDIR61"),
            ("SIGN\"REALIA\"", "HRCDRHCDIR61"),
            ("SIGN\"VAX\"", "HRCDRHCDIR61"),
            ("SIGN\"INCLUDED\"", "HRCDRHCDIR61"),
            ("SIGN\"TRAILING\"", "HRCDRHCDIR61"),
            ("SIGN\"SEPARATE\"", "HRCDRHCDIR61"),
            ("SIGN\"TRAILING-SEPARATE\"", "HRCDRHCDIR61"),
            ("SIGN\"LEADING\"", "HRCDRHCDIR61"),
            ("SIGN\"LEADING-SEPARATE\"", "HRCDRHCDIR61"),
            ("RECMODE\"RMCOBOL\"", "HRCDRHCDIR5H"),
            ("DIALECT\"ACU\"", "HRCDRHCDIR2P"),
            ("NOPRINT-EXT", "HRCDRHCDIR58"),
        ] {
            for syntax in before_u1 {
                for place in [Place::Outside, Place::BeforeAll] {
                    let all = refused(syntax, line, place);
                    let why = format!("not supported: the option {line}, which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of ");
                    assert!(all.len() == 1 && all[0].starts_with(&why) && all[0].contains(&format!("({page} of Enterprise Developer 2.3)")), "{line} {syntax}: {all:?}");
                }
            }
            for syntax in u1 {
                assert_eq!(refused(syntax, line, Place::BeforeAll), refused("MF", line, Place::BeforeAll), "{line} {syntax}");
            }
        }
        // The levels up to 12 have SIGN too, with ASCII and EBCDIC only (cyadir of Object COBOL 4.1 and Server Express 4.0 SP2).
        for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:OC-4.1"] {
            assert!(refused(syntax, "SIGN\"LEADING\"", Place::BeforeAll)[0].contains("came with Visual COBOL and Enterprise Developer 2.3 Update 1"), "{syntax}");
        }
        for syntax in before_u1.iter().chain(&u1) {
            assert_eq!(refused(syntax, "SIGN\"ASCII\" SIGN\"EBCDIC\" SOURCETABSTOP\"4\" PRINT-EXT\"PRN\" RECMODE\"F\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        // COMP"opt" from 2.3 Update 2; COMP and NOCOMP are on the page of 2.3.
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-12"] {
            for line in ["COMP\"BINARY\"", "COMP\"DISPLAY\"", "COMP\"PACKED\"", "COMP\"UNPACKED\""] {
                let all = refused(syntax, line, Place::BeforeAll);
                assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}, which came with Visual COBOL and Enterprise Developer 2.3 Update 2: the page of COMP of 2.3 and 2.3 Update 1 (HRCDRHCDIR1Z")), "{line} {syntax}: {all:?}");
            }
            assert_eq!(refused(syntax, "COMP NOCOMP", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-4.0", "MF"] {
            assert_eq!(refused(syntax, "COMP\"PACKED\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
            assert_eq!(refused(syntax, "COMP\"UNPACKED\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        // CHECKDIV"ACOS" and "ISO2002" from 4.0; 3.0 is of the same level 19, which alone stands for 4.0.
        for syntax in ["MF:VC-3.0", "MF:VC-2.3-U2", "MF:VC-2.3", "MF:LEVEL-18", "MF:LEVEL-16", "MF:LEVEL-12"] {
            for line in ["CHECKDIV\"ACOS\"", "CHECKDIV\"ISO2002\""] {
                let all = refused(syntax, line, Place::BeforeAll);
                assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}, which came with Visual COBOL and Enterprise Developer 4.0: the page of CHECKDIV of 2.3 to 3.0 (HRCDRHCDIR1U")), "{line} {syntax}: {all:?}");
            }
            assert_eq!(refused(syntax, "CHECKDIV\"OSVS\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        for syntax in ["MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF"] {
            assert_eq!(refused(syntax, "CHECKDIV\"ACOS\" CHECKDIV\"ISO2002\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
        // The parameter ROCKET, the name of MF from 11.0 ("What was new in 11.0", p. 28 of the Cumulative Changes of
        // 12.0), is refused before 11.0, also at 2.3 where SIGN has only ASCII and EBCDIC (HRCDRHCDIR61).
        let rocket = "which came with Visual COBOL and Enterprise Developer 11.0, which renamed the parameter MF to ROCKET (\"What was new in 11.0\", p. 28 of the Cumulative Changes";
        for line in ["SIGN\"ROCKET\"", "DIALECT\"ROCKET\"", "ARITHMETIC\"ROCKET\"", "PERFORM-TYPE\"ROCKET\"", "FLAG\"ROCKET\""] {
            for syntax in ["MF:VC-10.0", "MF:LEVEL-23", "MF:VC-5.0", "MF:VC-4.0", "MF:VC-2.3-U1", "MF:VC-2.3", "MF:LEVEL-16"] {
                for place in [Place::Outside, Place::BeforeAll] {
                    let all = refused(syntax, line, place);
                    assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}, {rocket}")), "{line} {syntax}: {all:?}");
                }
            }
            for syntax in ["MF:VC-11.0", "MF:VC-12.0", "MF:LEVEL-24", "MF"] {
                assert_eq!(refused(syntax, line, Place::BeforeAll), Vec::<String>::new(), "{line} {syntax}");
            }
        }
        for syntax in ["MF:VC-10.0", "MF:VC-2.3-U1"] {
            assert_eq!(refused(syntax, "SIGN\"MF\" DIALECT\"MF\" ARITHMETIC\"MF\" PERFORM-TYPE\"MF\" FLAG\"MF\"", Place::BeforeAll), Vec::<String>::new(), "{syntax}");
        }
    }

    /// What DIALECT sets by the pages of each product (HRCDRHCDIRB0 to BC and GUID-890698BF of the Japanese Enterprise
    /// Developer 2.1 to 5.0; those of 6.0 to 10.0 are those of 11.0), T0401: the lists, and what differs through the
    /// settings: FASTINIT, which DIALECT"MF" sets only from 3.0 on (HRCDRHCDIRB7), COMS85, which DIALECT"ANS85" sets up to
    /// 4.0 (HRCDRHCDIRB0) and which is refused from level 13 on, COMP5-BYTE-ORDER"NATIVE" (HRCDRHCDIRCD), which DIALECT"MF"
    /// sets in 2.1 to 2.2 Update 1, DOSVS without a page in 2.1 and 2.2, and the names of COBOL/370 (HRCDRHCDIRB3, 5H, 53).
    #[test]
    fn micro_focus_dialect_sets_by_product_hrcdrhcdirb0_bc() {
        let rules = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let applied = |syntax: &str, line: &str, place: Place| {
            let mut settings = Settings::new(rules(syntax));
            let out = settings.apply(&Line::Set(line.into()), place);
            (settings, out)
        };
        let refused = |syntax: &str, line: &str| applied(syntax, line, Place::BeforeAll).1;
        let taken = |syntax: &str, line: &str| {
            let (settings, out) = applied(syntax, line, Place::BeforeAll);
            assert_eq!(out, Vec::<String>::new(), "{line} {syntax}");
            settings
        };
        let books = [
            ("MF:VC-2.1", DialectBook::Ed21To22),
            ("MF:LEVEL-16", DialectBook::Ed21To22),
            ("MF:VC-2.2-U1", DialectBook::Ed22U1),
            ("MF:VC-2.2-U2", DialectBook::Ed22U2To23),
            ("MF:VC-2.3", DialectBook::Ed22U2To23),
            ("MF:VC-2.3-U1", DialectBook::Ed23U1To23U2),
            ("MF:LEVEL-18", DialectBook::Ed23U1To23U2),
            ("MF:VC-3.0", DialectBook::Ed30),
            ("MF:VC-4.0", DialectBook::Ed40),
            ("MF:LEVEL-19", DialectBook::Ed40),
            ("MF:VC-5.0", DialectBook::Ed50),
        ];
        for (syntax, book) in books {
            assert_eq!(dialect_book(&rules(syntax)), Some(book), "{syntax}");
        }
        for syntax in ["MF:VC-6.0", "MF:VC-10.0", "MF:LEVEL-24", "MF", "MF:LEVEL-12", "MF:LEVEL-15"] {
            assert_eq!(dialect_book(&rules(syntax)), None, "{syntax}");
        }
        // Each change names known dialects, and each item it removes is in the list of 11.0 but FCDCAT, which that list
        // leaves out; no list loses an item without the page saying so.
        for (books, dialects, _) in MF_DIALECT_CHANGES {
            for dialect in *dialects {
                let all: Vec<String> = settings(micro_focus_dialect(dialect).unwrap()).unwrap().iter().map(|s| without_hyphens(&s.text)).collect();
                for book in *books {
                    for (is_added, item) in dialect_changes(*book, dialect) {
                        assert!(is_added || item == "FCDCAT" || all.contains(&item), "{dialect} {book:?}: -{item}");
                        assert!(settings(&item).is_ok_and(|s| s.len() == 1), "{dialect} {book:?}: {item}");
                    }
                }
            }
        }
        let list = |dialect: &str, syntax: &str| micro_focus_dialect_of(dialect, &rules(syntax)).unwrap().split_whitespace().map(String::from).collect::<Vec<_>>();
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            let mf = list("MF", syntax);
            assert!(mf.contains(&"ALIGN\"8\"".into()) && !mf.iter().any(|i| i.contains("FASTINIT")) && mf.contains(&"NOEXTINDEX".into()), "{syntax}: {mf:?}");
            // The position of the item which takes another's place stays.
            assert_eq!(mf.iter().position(|i| i == "ALIGN\"8\""), Some(1), "{syntax}");
            assert!(list("ANS85", syntax).contains(&"COMS85".into()) && !list("ANS85", syntax).iter().any(|i| i.starts_with("TRUNCCALLNAME")), "{syntax}");
            assert!(list("COBOL370", syntax).contains(&"RECMODE\"COB370\"".into()) && list("COBOL370", syntax).contains(&"HOSTNUMMOVE\"2\"".into()), "{syntax}");
        }
        assert!(list("MF", "MF:VC-2.1").contains(&"COMP5BYTEORDER\"NATIVE\"".into()) && !list("MF", "MF:VC-2.2-U2").iter().any(|i| i.starts_with("COMP5BYTEORDER")));
        assert!(list("ENTCOBOL", "MF:VC-2.3").contains(&"NONSYMBOL\"NATIONAL\"".into()) && list("ENTCOBOL", "MF:VC-2.3-U1").contains(&"TRUNCCALLNAME\"8\"".into()));
        assert!(list("ANS85", "MF:VC-3.0").contains(&"TRUNCCALLNAME\"8\"".into()) && list("ANS85", "MF:VC-4.0").contains(&"COMS85".into()) && !list("ANS85", "MF:VC-5.0").contains(&"COMS85".into()));
        assert!(list("MF", "MF:VC-3.0").contains(&"FASTINIT".into()) && list("MF", "MF:VC-5.0").contains(&"NOFLAGCD".into()) && !list("MF", "MF").contains(&"NOFLAGCD".into()));
        assert_eq!(micro_focus_dialect_of("MF", &rules("MF:LEVEL-12")), micro_focus_dialect("MF"));

        // FASTINIT: DIALECT"MF" leaves it as it is in 2.1 to 2.3 Update 2, and sets it from 3.0 on.
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18"] {
            assert!(!taken(syntax, "NOFASTINIT DIALECT\"MF\"").fast_init && taken(syntax, "FASTINIT DIALECT\"MF\"").fast_init, "{syntax}");
            // DIALECT"MF" sets the defaults again; COMP5-BYTE-ORDER"NATIVE" of 2.1 to 2.2 Update 1 is the default.
            assert!(taken(syntax, "DIALECT\"MF\"").does_same(&Settings::new(rules(syntax))), "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF"] {
            assert!(taken(syntax, "NOFASTINIT DIALECT\"MF\"").fast_init, "{syntax}");
        }
        // ANS85 sets COMS85 up to 4.0, which the compilers of these levels do not support (COBCH1895).
        let coms85 = "not supported: the option DIALECT\"ANS85\", as it sets COMS85: not supported: the option COMS85, as the compiler does not support the communication module from level 13 on (COBCH1895)";
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19"] {
            assert_eq!(refused(syntax, "DIALECT\"ANS85\""), [coms85], "{syntax}");
        }
        for syntax in ["MF:VC-5.0", "MF:LEVEL-20", "MF"] {
            assert_eq!(taken(syntax, "DIALECT\"ANS85\"").call_names_cut, Some(8), "{syntax}");
        }
        // DOSVS has no page in 2.1 and 2.2; from 2.2 Update 1 on it is refused as it sets NOANS85, as at 11.0.
        let dosvs = format!("not supported: the option DIALECT\"DOSVS\", {DOSVS_WITHOUT_PAGE}");
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:LEVEL-16"] {
            assert_eq!(refused(syntax, "DIALECT\"DOSVS\""), [dosvs.clone()], "{syntax}");
            assert_eq!(applied(syntax, "DIALECT\"DOSVS\"", Place::Outside).1, [dosvs.clone()], "{syntax}");
        }
        for syntax in ["MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-3.0"] {
            assert_eq!(refused(syntax, "DIALECT\"DOSVS\""), refused("MF", "DIALECT\"DOSVS\""), "{syntax}");
        }
        // COB370 to COB372, the names on their page in 2.1 to 2.3 Update 2, and COBOL370 to COBOL372, those of the list of
        // DIALECT there, give the same list, which is refused by either name as it sets COBFSTATCONV.
        let cobfstatconv = |line: &str| format!("not supported: the option {line}, as it sets COBFSTATCONV: not supported: the option COBFSTATCONV, as the module which the environment variable COBFSTATCONV names is not called");
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18"] {
            for (old, new) in [("COB370", "COBOL370"), ("COB371", "COBOL371"), ("COB372", "COBOL372")] {
                for line in [format!("DIALECT\"{old}\""), format!("DIALECT\"{new}\"")] {
                    assert_eq!(refused(syntax, &line), [cobfstatconv(&line)], "{syntax}");
                }
                assert_eq!(cob370_of_2x(&old.to_lowercase()), Some(new));
            }
        }
        for syntax in ["MF:VC-3.0", "MF:LEVEL-19", "MF:VC-5.0", "MF", "MF:LEVEL-12"] {
            for old in ["COB370", "COB371", "COB372"] {
                for place in [Place::BeforeAll, Place::Outside] {
                    let line = format!("DIALECT\"{old}\"");
                    assert_eq!(applied(syntax, &line, place).1, [format!("not supported: the option {line}, {COB370_NAME_OF_2X}")], "{syntax} {place:?}");
                }
            }
            assert_eq!(refused(syntax, "DIALECT\"COBOL370\""), [cobfstatconv("DIALECT\"COBOL370\"")], "{syntax}");
        }
        // RECMODE: COB370 up to 2.3, COBOL370 from 2.3 Update 1 (HRCDRHCDIR5H); COB370 from level 12 on (rhcdir5h of Server
        // Express 4.0 SP2 and 5.1, REUZE Developer 6.0d; levels 13 to 15 as 12 and 16), up to level 11 neither (F, V and OSVS in
        // cyadir of Object COBOL 4.1, Server Express 2.0 and 2.2 SP1; T0420).
        let records = |s: &Settings| s.rules.run.record_lengths.clone();
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-13", "MF:LEVEL-15"] {
            assert_eq!(records(&taken(syntax, "RECMODE\"COB370\"")), records(&taken("MF", "RECMODE\"COBOL370\"")), "{syntax}");
            for place in [Place::BeforeAll, Place::Outside] {
                let all = applied(syntax, "RECMODE\"COBOL370\"", place).1;
                assert_eq!(all, [format!("not supported: the option RECMODE\"COBOL370\", {RECMODE_COBOL370_CAME_WITH_2_3_UPDATE_1}")], "{syntax}");
            }
        }
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF", "MF:LEVEL-11", "MF:SX-2.2", "MF:LEVEL-10"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "RECMODE\"COB370\"", place).1, [format!("not supported: the option RECMODE\"COB370\", {RECMODE_COB370_UP_TO_2_3}")], "{syntax}");
            }
        }
        assert_eq!(refused("MF:LEVEL-12", "RECMODE\"COBOL370\""), [format!("not supported: the option RECMODE\"COBOL370\", {RECMODE_COBOL370_CAME_WITH_2_3_UPDATE_1}")]);
        // PERFORM-TYPE: COB370 up to 4.0, COBOL370 and OS390 from 5.0 (HRCDRHCDIR53).
        for line in ["PERFORM-TYPE\"COBOL370\"", "PERFORM-TYPE\"OS390\""] {
            assert_eq!(refused("MF:LEVEL-12", line), [format!("not supported: the option {line}, {PERFORM_TYPE_CAME_WITH_5_0}")]);
        }
        for syntax in ["MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-13", "MF:LEVEL-15"] {
            assert_eq!(taken(syntax, "PERFORM-TYPE\"COB370\"").perform_depth, taken("MF", "PERFORM-TYPE\"COBOL370\"").perform_depth, "{syntax}");
            for line in ["PERFORM-TYPE\"COBOL370\"", "PERFORM-TYPE\"OS390\""] {
                assert_eq!(refused(syntax, line), [format!("not supported: the option {line}, {PERFORM_TYPE_CAME_WITH_5_0}")], "{syntax}");
            }
        }
        for syntax in ["MF:VC-5.0", "MF:LEVEL-20", "MF", "MF:LEVEL-11", "MF:SX-2.0", "MF:OC-4.1"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "PERFORM-TYPE\"COB370\"", place).1, [format!("not supported: the option PERFORM-TYPE\"COB370\", {PERFORM_TYPE_COB370_UP_TO_4_0}")], "{syntax}");
            }
        }
        for syntax in ["MF:VC-5.0", "MF"] {
            taken(syntax, "PERFORM-TYPE\"COBOL370\" PERFORM-TYPE\"OS390\"");
        }
        // COMP5-BYTE-ORDER is a directive of 2.1 to 2.2 Update 2 (HRCDRHCDIRCD), NATIVE its default; gone from 2.3 on.
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:LEVEL-16", "MF:LEVEL-17"] {
            assert!(taken(syntax, "COMP5-BYTE-ORDER\"NATIVE\"").does_same(&Settings::new(rules(syntax))), "{syntax}");
            assert_eq!(refused(syntax, "COMP5-BYTE-ORDER\"PORTABLE\""), [format!("not supported: the option COMP5-BYTE-ORDER\"PORTABLE\", {COMP5_PORTABLE}")], "{syntax}");
        }
        for syntax in ["MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            for line in ["COMP5-BYTE-ORDER\"NATIVE\"", "COMP5-BYTE-ORDER\"PORTABLE\""] {
                assert_eq!(refused(syntax, line), [format!("not supported: the option {line}, {COMP5_BYTE_ORDER_GONE_WITH_2_3}")], "{syntax}");
            }
        }
        for syntax in ["MF:LEVEL-19", "MF", "MF:LEVEL-12"] {
            let all = refused(syntax, "COMP5-BYTE-ORDER\"NATIVE\"");
            assert!(all.len() == 1 && all[0].starts_with("not supported: the option COMP5-BYTE-ORDER\"NATIVE\", "), "{syntax}: {all:?}");
        }
    }

    /// What DIALECT"MF" and DIALECT"ANS85" set before level 16 (T0420; docs/evidence/micro-focus.md): rhcdirb7 and rhcdirb0
    /// of the online help of Server Express 4.0 to 5.1 (amc.rocketsoftware.co.jp), Server Express 5.1 WrapPack 2 and Net
    /// Express 5.1 WrapPack 1 (docs.rocketsoftware.com), Net Express 5.0 (Wayback Machine) and REUZE Developer 6.0d, the same
    /// as HRCDRHCDIRB7 and HRCDRHCDIRB0 of 2.1; DIALECT in cyadir of Server Express 2.0 and 2.2 SP1; no DIALECT in cyadir of
    /// Object COBOL 4.1. Also RECMODE (rhcdir5h) and PERFORM-TYPE (rhcdir53), whose values of mainframe dialects came with
    /// level 12.
    #[test]
    fn micro_focus_dialects_before_16_rhcdirb7_rhcdirb0() {
        use OldDialectBook::*;
        let rules = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let applied = |syntax: &str, line: &str| {
            let mut settings = Settings::new(rules(syntax));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (settings, out)
        };
        let sorted = |list: &str| {
            let mut all: Vec<String> = settings(list).unwrap().iter().map(|s| without_hyphens(&s.text)).collect();
            all.sort();
            all
        };
        let old = |book: OldDialectBook, dialect: &str| MF_OLD_DIALECTS.iter().find(|(b, d, _)| *b == book && *d == dialect).map(|(.., list)| *list).unwrap();
        let differ = |a: &str, b: &str| {
            let (a, b) = (sorted(a), sorted(b));
            (a.iter().filter(|i| !b.contains(i)).cloned().collect::<Vec<_>>(), b.iter().filter(|i| !a.contains(i)).cloned().collect::<Vec<_>>())
        };

        // The book of each product and level; a level alone stands for its latest product.
        let books = [
            ("MF:SX-2.0", Se20),
            ("MF:SX-2.2", Se22),
            ("MF:LEVEL-11", Se22),
            ("MF:NE-4.0", Se40To50),
            ("MF:SX-4.0-SP1", Se40To50),
            ("MF:SX-4.0-SP2", Se40To50),
            ("MF:NE-5.0", Se40To50),
            ("MF:SX-5.0", Se40To50),
            ("MF:NE-5.1", Se51),
            ("MF:LEVEL-12", Se51),
            ("MF:LEVEL-13", Se51),
            ("MF:LEVEL-14", Se51),
            ("MF:LEVEL-15", Se51),
        ];
        for (syntax, book) in books {
            assert_eq!(old_dialect_book(&rules(syntax)), Ok(Some(book)), "{syntax}");
        }
        for syntax in ["MF:LEVEL-16", "MF:VC-2.1", "MF:LEVEL-18", "MF:VC-5.0", "MF"] {
            assert_eq!(old_dialect_book(&rules(syntax)), Ok(None), "{syntax}");
        }
        for syntax in ["MF:NE-3.0", "MF:NE-3.1"] {
            assert_eq!(old_dialect_book(&rules(syntax)), Err(DIALECT_WITHOUT_BOOK_NE_3), "{syntax}");
        }
        for syntax in ["MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-10", "MF:LEVEL-1"] {
            assert_eq!(old_dialect_book(&rules(syntax)), Err(DIALECT_CAME_WITH_LEVEL_11), "{syntax}");
        }

        // The lists against each other: 5.1 is 2.1 word for word (HRCDRHCDIRB7, B0); 4.0 to 5.0 have NOAMODE and lack
        // COMP5-BYTE-ORDER"NATIVE" and DPC-IN-SUBSCRIPT; Server Express 2.0 has NOAMODE, and NESTCALL in ANS85, besides 2.2 SP1.
        for dialect in ["MF", "ANS85"] {
            assert_eq!(sorted(old(Se51, dialect)), sorted(micro_focus_dialect_of(dialect, &rules("MF:VC-2.1")).unwrap()), "{dialect}");
        }
        assert_eq!(differ(old(Se40To50, "MF"), old(Se51, "MF")), (vec!["NOAMODE".to_string()], vec!["COMP5BYTEORDER\"NATIVE\"".to_string()]));
        assert_eq!(differ(old(Se40To50, "ANS85"), old(Se51, "ANS85")), (vec!["NOAMODE".to_string()], vec!["DPCINSUBSCRIPT".to_string()]));
        assert_eq!(differ(old(Se20, "MF"), old(Se22, "MF")), (vec!["NOAMODE".to_string()], vec![]));
        assert_eq!(differ(old(Se20, "ANS85"), old(Se22, "ANS85")), (vec!["NESTCALL".to_string(), "NOAMODE".to_string()], vec![]));
        assert_eq!((settings(old(Se22, "MF")).unwrap().len(), settings(old(Se22, "ANS85")).unwrap().len()), (66, 77));
        assert_eq!((settings(old(Se51, "MF")).unwrap().len(), settings(old(Se51, "ANS85")).unwrap().len()), (104, 80));

        // Levels 12 to 15: DIALECT"MF" sets the defaults again, as at level 16; it has no FASTINIT.
        for syntax in ["MF:LEVEL-12", "MF:NE-5.1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-4.0", "MF:LEVEL-13", "MF:LEVEL-15"] {
            let (settings, out) = applied(syntax, "DIALECT\"MF\"");
            assert_eq!(out, Vec::<String>::new(), "{syntax}");
            assert!(settings.does_same(&Settings::new(rules(syntax))), "{syntax}");
            assert!(!settings.fast_init, "{syntax}");
        }
        // DIALECT"ANS85": taken at level 12, which has the communication module with COMS85 (atcomm of Server Express 4.0 SP2);
        // refused from level 13 on, as it sets COMS85 (COBCH1895).
        for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:SX-5.0"] {
            let (settings, out) = applied(syntax, "DIALECT\"ANS85\"");
            assert_eq!(out, Vec::<String>::new(), "{syntax}");
            assert_eq!(settings.mf_dialect, "ANS85", "{syntax}");
        }
        let coms85 = "not supported: the option DIALECT\"ANS85\", as it sets COMS85: not supported: the option COMS85, as the compiler does not support the communication module from level 13 on (COBCH1895)";
        for syntax in ["MF:LEVEL-13", "MF:LEVEL-15"] {
            assert_eq!(applied(syntax, "DIALECT\"ANS85\"").1, [coms85], "{syntax}");
        }
        // Level 11 (cyadir of Server Express 2.0 and 2.2 SP1): with DIALECT"MF" programs do the same as without it. NOAPOST in
        // its list is QUOTE, which is there too, so an APOST before it is undone and one after it counts. By itself NOAPOST is
        // no directive: the page of APOST has no NO form. MF"11" in the list is not the default, MF"10", but changes nothing
        // here (see `apply_in_source`). DIALECT"ANS85" is refused for CURRENT-DATE"MMDDYYYY".
        for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:SX-2.0"] {
            for line in ["DIALECT\"MF\"", "APOST DIALECT\"MF\""] {
                let (settings, out) = applied(syntax, line);
                assert_eq!(out, Vec::<String>::new(), "{syntax}: {line}");
                assert!(settings.does_same(&Settings::new(rules(syntax))), "{syntax}: {line}");
                assert!(!settings.fast_init, "{syntax}: {line}");
            }
            let (settings, out) = applied(syntax, "DIALECT\"MF\" APOST");
            assert_eq!(out, Vec::<String>::new(), "{syntax}");
            assert!(settings.does_same(&applied(syntax, "APOST").0) && !settings.does_same(&Settings::new(rules(syntax))), "{syntax}");
            assert_eq!(applied(syntax, "NOAPOST").1, ["not supported: the option NOAPOST"], "{syntax}");
            assert_eq!(
                applied(syntax, "DIALECT\"ANS85\"").1,
                ["not supported: the option DIALECT\"ANS85\", as it sets CURRENTDATE\"MMDDYYYY\": not supported: the option CURRENTDATE\"MMDDYYYY\", as the special register CURRENT-DATE of OS/VS COBOL is not supported here (HRCDRHCDIR2C)"],
                "{syntax}"
            );
        }
        for syntax in ["MF:NE-3.0", "MF:NE-3.1"] {
            for line in ["DIALECT\"MF\"", "DIALECT\"ANS85\""] {
                assert_eq!(applied(syntax, line).1, [format!("not supported: the option {line}, {DIALECT_WITHOUT_BOOK_NE_3}")], "{syntax}");
            }
        }
        // Up to level 10 no DIALECT at all, from outside the source too.
        for syntax in ["MF:LEVEL-10", "MF:OC-4.1"] {
            let mut settings = Settings::new(rules(syntax));
            let out = settings.apply(&Line::Set("DIALECT\"ANS85\"".into()), Place::Outside);
            assert_eq!(out, [format!("not supported: the option DIALECT\"ANS85\", {DIALECT_CAME_WITH_LEVEL_11}")], "{syntax}");
        }
        // The other dialects stay refused there for what they set.
        for syntax in ["MF:LEVEL-11", "MF:LEVEL-12", "MF:LEVEL-15"] {
            assert!(applied(syntax, "DIALECT\"OSVS\"").1[0].starts_with("not supported: the option DIALECT\"OSVS\", as it sets "), "{syntax}");
        }

        // RECMODE and PERFORM-TYPE: the values of the mainframe dialects came with level 12 (rhcdir5h, rhcdir53 of Server
        // Express 4.0); up to level 11 the pages have F, V and OSVS, and MF, OSVS and RM. RECMODE"VSC23" is described there too,
        // under Comments of the RECMODE page of cyadir (Object COBOL 4.1, Server Express 2.0, 2.0.11 SP1, 2.2 SP1): taken.
        for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:LEVEL-10", "MF:OC-4.1"] {
            for value in ["ENTCOBOL", "MVS", "OS390", "VSC21", "VSC24"] {
                let line = format!("RECMODE\"{value}\"");
                assert_eq!(applied(syntax, &line).1, [format!("not supported: the option {line}, {RECMODE_CAME_WITH_LEVEL_12}")], "{syntax}");
            }
            for value in ["ENTCOBOL", "VSC2"] {
                let line = format!("PERFORM-TYPE\"{value}\"");
                assert_eq!(applied(syntax, &line).1, [format!("not supported: the option {line}, {PERFORM_TYPE_CAME_WITH_LEVEL_12}")], "{syntax}");
            }
            for line in ["RECMODE\"OSVS\"", "RECMODE\"VSC23\"", "PERFORM-TYPE\"OSVS\"", "PERFORM-TYPE\"RM\""] {
                assert_eq!(applied(syntax, line).1, Vec::<String>::new(), "{syntax} {line}");
            }
        }
        for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
            for line in ["RECMODE\"ENTCOBOL\"", "RECMODE\"VSC24\"", "PERFORM-TYPE\"ENTCOBOL\"", "PERFORM-TYPE\"VSC2\""] {
                assert_eq!(applied(syntax, line).1, Vec::<String>::new(), "{syntax} {line}");
            }
        }
    }

    /// The values which came with a later product are refused also in cobol.dir, where the compiler of 2.3 and before
    /// goes on without a directive it rejects (see `passes_over_rejected_in_cobol_dir`): such a directive is passed
    /// over, but a value is not, as no page tells what that compiler does with it. HRCDRHCDIRCE,
    /// HRCDRHCDIR61 of Enterprise Developer 2.3.
    #[test]
    fn micro_focus_values_by_product_in_cobol_dir_hrcdrhcdirce_61() {
        let at = |syntax: &str, text: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let own = vec![true; text.split_whitespace().count()];
            settings.apply_cobol_dir(text, &own)
        };
        for (text, why) in [
            ("NO-SOURCETABSTOP", "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SOURCETABSTOP of 2.3 (HRCDRHCDIRCE"),
            ("SIGN\"LEADING\"", "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SIGN of 2.3 (HRCDRHCDIR61"),
            ("SIGN\"ROCKET\"", "which came with Visual COBOL and Enterprise Developer 11.0"),
        ] {
            let (refused, passed) = at("MF:VC-2.3", text);
            assert!(refused.len() == 1 && refused[0].starts_with(&format!("not supported: the option {text}, {why}")), "{text}: {refused:?}");
            assert!(passed.is_empty(), "{text}: {passed:?}");
        }
        // A directive which 2.3 does not have is passed over there, as before.
        let (refused, passed) = at("MF:VC-2.3", "EBC-COL-SEQ");
        assert!(refused.is_empty() && passed.len() == 1 && passed[0].contains("is passed over"), "{refused:?} {passed:?}");
    }

    /// Where DBSPACE and NODBSPACE may be, by the page of each product (HRCDRHCDIR2J): "$SET: 任意" in 2.1, 2.2,
    /// 2.2 Update 1, 2.2 Update 2 and 2.3, so taken between programs and in a program, where they count for what is
    /// compiled after them (HHBUCHCOMP08; by statement in `dbspace_later_set_hhbuchcomp08` of micro_focus_dbcs.rs in
    /// cobaltite-interp); "初期" in 2.3 Update 1, 2.3 Update 2, 3.0 and
    /// 4.0 and "最初の行" from 5.0, Initial (HRCDRHCDIR0X), so refused after the first line of COBOL code. Level 18
    /// alone stands for 2.3 Update 2. The levels up to 15 are as 2.1 to 2.3: "$SET: Any" in cyadir of Object COBOL 4.1
    /// and Server Express 2.2 SP1, "$SET 任意の行" in that of Server Express 4.0 SP2. T0398, T0403.
    #[test]
    fn micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j() {
        let at = |syntax: &str, line: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(line.into()), place);
            (refused, settings.dbcs_space)
        };
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:OC-4.1", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:LEVEL-10", "MF:LEVEL-12", "MF:LEVEL-14"] {
            // Between programs it is taken for the programs after it.
            assert_eq!(at(syntax, "NODBSPACE", Place::BetweenPrograms), (vec![], false), "{syntax}");
            assert_eq!(at(syntax, "NODBSPACE DBSPACE", Place::BetweenPrograms), (vec![], true), "{syntax}");
            // In a program too, for what is compiled after it (HHBUCHCOMP08).
            assert_eq!(at(syntax, "DBSPACE", Place::InProgram), (vec![], true), "{syntax}");
            assert_eq!(at(syntax, "NODBSPACE", Place::InProgram), (vec![], false), "{syntax}");
            assert_eq!(at(syntax, "NODBSPACE DBSPACE", Place::InProgram), (vec![], true), "{syntax}");
        }
        let initial = |text: &str, word: &str| {
            format!("not supported: the option {text}, which is not before the first line of COBOL code (HRCDRHCDIR2J: \"$SET: {word}\", Initial, HRCDRHCDIR0X)")
        };
        for (syntax, word) in [
            ("MF:VC-2.3-U1", "初期"),
            ("MF:VC-2.3-U2", "初期"),
            ("MF:LEVEL-18", "初期"),
            ("MF:VC-3.0", "初期"),
            ("MF:VC-4.0", "初期"),
            ("MF:VC-5.0", "最初の行"),
            ("MF", "最初の行"),
        ] {
            for place in [Place::BetweenPrograms, Place::InProgram] {
                for text in ["DBSPACE", "NODBSPACE"] {
                    assert_eq!(at(syntax, text, place).0, [initial(text, word)], "{syntax} {text} {place:?}");
                }
            }
            assert_eq!(at(syntax, "NODBSPACE", Place::BeforeAll), (vec![], false), "{syntax}");
        }
    }

    /// CHECKREFMOD stays refused, with the reason of the page of each product (GUID-874F9C72): that of Enterprise
    /// Developer 2.3 has no restriction but does not tell what a failed check does (so also the levels 16 and 17, and
    /// 2.2 to 2.2 Update 2); those of 2.3 Update 1 and Update 2 (and Visual COBOL 2.3 Update 2) and HRCDRHCDIR0D of 3.0,
    /// 4.0 and 5.0 support it only for managed COBOL, level 18 alone being 2.3 Update 2; HRCDRHCDIR0D of 6.0 to 10.0
    /// and the page of 11.0 only for JVM COBOL. NOCHECKREFMOD, the default, is taken there. HRCDRHCDIR0W of 2.1 does not
    /// list it, so before 2.2 both are refused as not there. T0398. Where the page of 2.3 leaves it open, it is the point
    /// UDI008 of the registry, refused at the default and at every other level of the policy (T0399).
    #[test]
    fn micro_focus_checkrefmod_reason_by_product_guid_874f9c72() {
        let at = |syntax: &str, text: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            settings.apply(&Line::Set(text.into()), Place::BeforeAll)
        };
        let untold = "as the page of CHECKREFMOD of 2.3 (GUID-874F9C72 of Enterprise Developer 2.3) turns on the check of the bounds of reference modification but does not tell what a failed check does";
        let managed = "which its page tells is supported only for managed COBOL (GUID-874F9C72 of Enterprise Developer 2.3 Update 1 and 2.3 Update 2; HRCDRHCDIR0D of 3.0, 4.0 and 5.0), which is not made here";
        let jvm = "which its page tells is supported only for JVM COBOL (HRCDRHCDIR0D of 6.0 to 10.0, GUID-874F9C72 of 11.0)";
        // Where the page of 2.3 leaves it open it is the point UDI008, which no level of the policy accepts.
        let untold_at = |syntax: &str, levels: &[&str]| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            for level in levels {
                rules.unspecified.take(level).unwrap();
            }
            Settings::new(Arc::new(rules)).apply(&Line::Set("CHECKREFMOD".into()), Place::BeforeAll)
        };
        for syntax in ["MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17"] {
            for (levels, then) in [
                (&[][..], "the manuals (searched: GUID-874F9C72 of Enterprise Developer 2.3"),
                (&["UDI008=unguaranteed"], "unguaranteed was asked, but no choice is recorded"),
                (&["unguaranteed"], "unguaranteed was asked, but no choice is recorded"),
                (&["unspecified.directives.checkrefmod-failure-2x=measured"], "measured was asked, but no source may be measured for MF"),
            ] {
                let all = untold_at(syntax, levels);
                let start = format!("not supported: the option CHECKREFMOD, {untold} (UDI008 unspecified.directives.checkrefmod-failure-2x, unknown: ");
                assert!(all.len() == 1 && all[0].starts_with(&start) && all[0].contains(then) && all[0].ends_with("; no level accepts it)"), "{syntax} {levels:?}: {all:?}");
            }
            assert_eq!(at(syntax, "NOCHECKREFMOD"), [""; 0], "{syntax}");
        }
        for (syntaxes, why) in [
            (&["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:LEVEL-20"][..], managed),
            (&["MF:VC-6.0", "MF:LEVEL-21", "MF:VC-10.0", "MF:VC-11.0", "MF"][..], jvm),
        ] {
            for syntax in syntaxes {
                assert_eq!(at(syntax, "CHECKREFMOD"), [format!("not supported: the option CHECKREFMOD, {why}")], "{syntax}");
                assert_eq!(at(syntax, "NOCHECKREFMOD"), [""; 0], "{syntax}");
            }
        }
        // HRCDRHCDIR0W of Enterprise Developer 2.1 does not list it; that of 2.2 does.
        let came = "which came with Visual COBOL and Enterprise Developer 2.2: the list of the directives of Enterprise Developer 2.1 (HRCDRHCDIR0W) does not have it, nor do the books of the levels before 16";
        for syntax in ["MF:VC-2.1", "MF:LEVEL-12", "MF:LEVEL-15"] {
            for text in ["CHECKREFMOD", "NOCHECKREFMOD"] {
                assert_eq!(at(syntax, text), [format!("not supported: the option {text}, {came}")], "{syntax} {text}");
            }
        }
    }

    /// The defaults by product (T0399), of the Japanese Enterprise Developer pages: NOPRESERVECASE in 2.1 to 2.3,
    /// PRESERVECASE with DIALECT"ENTCOBOL" there and from 2.3 Update 1 on (HRCDRHCDIRC9); NOFASTINIT in 2.1 to 2.3
    /// Update 2, FASTINIT from 3.0 (GUID-4ADDAE29), and none before level 16; SOURCE-ENCODING"OEM" in 2.1 to 2.3
    /// Update 1, "ANSI" from 2.3 Update 2 (GUID-8D8BB85B). Levels 16 and 17 are 2.2 and 2.2 Update 1, level 18 alone
    /// 2.3 Update 2. Through programs in cobaltite-interp/tests/micro_focus_defaults.rs.
    #[test]
    fn micro_focus_defaults_by_product_hrcdrhcdirc9_guid_4addae29_guid_8d8bb85b() {
        let of = |syntax: &str| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
        let defaults = |syntax: &str| {
            let s = of(syntax);
            (s.preserves_case, s.fast_init, s.source_encoding)
        };
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17"] {
            assert_eq!(defaults(syntax), (false, false, Encoding::Oem), "{syntax}");
        }
        assert_eq!(defaults("MF:VC-2.3-U1"), (true, false, Encoding::Oem));
        for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18"] {
            assert_eq!(defaults(syntax), (true, false, Encoding::Ansi), "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
            assert_eq!(defaults(syntax), (true, true, Encoding::Ansi), "{syntax}");
        }
        // Before level 16 there is no FASTINIT, PRESERVECASE nor SOURCE-ENCODING (MF_LEVELS): INITIALIZE as the Language
        // Reference has it, and the others as they were.
        for syntax in ["MF:LEVEL-12", "MF:LEVEL-15", "MF:SX-4.0-SP2", "MF:OC-4.1"] {
            assert_eq!(defaults(syntax), (true, false, Encoding::Ansi), "{syntax}");
        }
        // The other dialects are not touched.
        assert!(Settings::new(Rules::of(Dialect::Ibm)).preserves_case);
        // PRESERVECASE given is taken. DIALECT"ENTCOBOL", with which the default would be PRESERVECASE, is refused for
        // COBFSTATCONV, which it sets, so that case does not arise.
        for syntax in ["MF:VC-2.3", "MF:VC-2.1", "MF:LEVEL-16"] {
            let mut settings = of(syntax);
            assert_eq!(settings.apply(&Line::Set("PRESERVECASE".into()), Place::BeforeAll), [""; 0], "{syntax}");
            assert!(settings.preserves_case, "{syntax}");
            let mut settings = of(syntax);
            let all = settings.apply(&Line::Set("DIALECT\"ENTCOBOL\"".into()), Place::BeforeAll);
            assert!(all.len() == 1 && all[0].contains("as it sets COBFSTATCONV") && !settings.preserves_case, "{syntax}: {all:?}");
        }
        // From outside, SOURCE-ENCODING"OEM" is no change there, and ANSI is one.
        let outside = |syntax: &str, text: &str| {
            let mut settings = of(syntax);
            assert_eq!(settings.apply(&Line::Set(text.into()), Place::Outside), [""; 0]);
            settings.source_encoding
        };
        assert_eq!(outside("MF:VC-2.3", "SOURCE-ENCODING\"ANSI\""), Encoding::Ansi);
        assert_eq!(outside("MF:VC-2.3-U2", "SOURCE-ENCODING\"OEM\""), Encoding::Oem);
    }

    /// ARITHMETIC: "$SET: No" in cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1, rhcdir1a of REUZE Developer 6.0d
    /// (level 14) and HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 (level 15), "$SET: 不可" on its page of
    /// Enterprise Developer 2.2 and 2.2 Update 1 (HRCDRHCDIR1A of ED22 and ED22U1; levels 16 and 17 alone), so a value which
    /// changes something is refused in any $SET there, and one which changes nothing is taken with a warning; "初期" in 2.1 and
    /// from 2.2 Update 2 on, so taken before the first program. From outside the source it is taken; a DIALECT which sets it
    /// is not refused for it. Level 13, of which no page is here, is as 12 and 14.
    #[test]
    fn micro_focus_arithmetic_not_in_set_cyadir_hrcdrhcdir1a() {
        let after = |syntax: &str, outside: &str, text: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(settings.apply(&Line::Set(outside.into()), Place::Outside), [""; 0], "{syntax} {outside}");
            let before = settings.rules.run.precision;
            let given = settings.apply_in_source(&Line::Set(text.into()), place);
            (given, before == settings.rules.run.precision)
        };
        let page = "its page does not let it be in $SET (HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 and of Enterprise Developer 2.2 and 2.2 Update 1, rhcdir1a of REUZE Developer 6.0d, cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1)";
        let why = |text: &str| format!("not supported: the option {text}, in the source, as {page}, and it changes how arithmetic expressions are evaluated: give it outside the source, as with --directives");
        let warning = format!("the directive ARITHMETIC\"MF\" in the source is taken here, but {page}");
        let (osvs, mf) = ("ARITHMETIC\"OSVS\"", "ARITHMETIC\"MF\"");
        for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11", "MF:NE-4.0", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-5.1", "MF:LEVEL-12", "MF:LEVEL-13", "MF:LEVEL-14", "MF:LEVEL-15", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-16", "MF:LEVEL-17"] {
            for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(after(syntax, "", osvs, place), ((vec![why(osvs)], vec![]), true), "{syntax} {place:?}");
                assert_eq!(after(syntax, "", "ARITHMETIC(VSC2)", place), ((vec![why("ARITHMETIC(VSC2)")], vec![]), true), "{syntax} {place:?}");
                // The default changes nothing, unless another value was given outside.
                assert_eq!(after(syntax, "", mf, place), ((vec![], vec![warning.clone()]), true), "{syntax} {place:?}");
                assert_eq!(after(syntax, osvs, mf, place), ((vec![why(mf)], vec![]), true), "{syntax} {place:?}");
            }
            // A value which is on no page is refused as such.
            assert_eq!(after(syntax, "", "ARITHMETIC\"X\"", Place::BeforeAll), ((vec!["not supported: the option ARITHMETIC\"X\"".to_string()], vec![]), true), "{syntax}");
            assert_eq!(after(syntax, "", osvs, Place::Outside), ((vec![], vec![]), false), "{syntax}");
        }
        for syntax in ["MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-16", "MF:LEVEL-17"] {
            assert_eq!(after(syntax, "", "DIALECT\"MF\"", Place::BeforeAll), ((vec![], vec![]), true), "{syntax}");
        }
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF"] {
            assert_eq!(after(syntax, "", osvs, Place::BeforeAll), ((vec![], vec![]), false), "{syntax}");
            assert_eq!(after(syntax, "", mf, Place::BeforeAll), ((vec![], vec![]), true), "{syntax}");
        }
    }

    /// INTLEVEL"4" is "support of numbers with many digits, enables PIC beyond 9(18)", and "2" the default (HRCDRHCDIR3T of
    /// Enterprise Developer 2.1 to 2.2 Update 1), as is "5", which P64 sets ("INTLEVEL"4" or above", cyadir of Server Express
    /// 4.0 SP2 to 5.1): 38 digits or sixteen x's in place of 18 or eight (HRLHLHCLANU943), with the
    /// sizes of HRLHLHCLANU935, also with IBMCOMP before or after it. From 2.2 Update 2 on every value is ignored, and there are 38.
    #[test]
    fn micro_focus_intlevel_hrcdrhcdir3t_hrlhlhclanu943() {
        let run = |syntax: &str, text: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(text.into()), place);
            (refused, settings.rules.storage.clone())
        };
        // S9(19) and 9(19) COMP, S9(1) COMP-5, 9(38) COMP-X, X(16) COMP-X and COMP-5.
        let sizes = |s: &crate::Storage| {
            let of = |sizes: &Option<crate::Sizes>, n: u64| sizes.as_ref().unwrap().get(n);
            [
                of(&s.signed_binary, 19), of(&s.unsigned_binary, 19), of(&s.signed_native, 1),
                of(&s.comp_x_digits, 38), of(&s.comp_x_characters, 16), of(&s.native_characters, 16),
            ]
        };
        let short = |one: u64| [None, None, Some(one), None, None, None];
        let long = [Some(9), Some(8), Some(1), Some(16), Some(16), Some(16)];
        let long_words = [Some(16), Some(8), Some(2), Some(16), Some(16), Some(16)];
        for syntax in ["MF:SX-2.2", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-5.1", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1"] {
            for (text, expected) in [
                ("", short(1)),
                ("INTLEVEL\"4\"", long),
                ("INTLEVEL\"4\" INTLEVEL\"2\"", short(1)),
                ("INTLEVEL\"2\"", short(1)),
                ("INTLEVEL\"5\"", long),
                ("INTLEVEL\"5\" INTLEVEL\"2\"", short(1)),
                ("NOINTLEVEL", short(1)),
                ("IBMCOMP", short(2)),
                ("IBMCOMP INTLEVEL\"4\"", long_words),
                ("INTLEVEL\"4\" IBMCOMP", long_words),
                ("INTLEVEL\"4\" IBMCOMP NOIBMCOMP", long),
                ("IBMCOMP NOIBMCOMP", short(1)),
            ] {
                let (refused, storage) = run(syntax, text, Place::Outside);
                assert_eq!((refused, sizes(&storage)), (Vec::<String>::new(), expected), "{syntax} {text}");
            }
        }
        for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-11.0", "MF"] {
            for (text, expected) in [("", long), ("INTLEVEL\"2\"", long), ("INTLEVEL\"4\"", long), ("IBMCOMP", long_words), ("IBMCOMP NOIBMCOMP", long)] {
                let (refused, storage) = run(syntax, text, Place::BeforeAll);
                assert_eq!((refused, sizes(&storage)), (Vec::<String>::new(), expected), "{syntax} {text}");
            }
        }
        // P64 sets INTLEVEL"5" "at once", also in $SET, where it may be.
        for syntax in ["MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1"] {
            for place in [Place::Outside, Place::BeforeAll] {
                for (text, expected) in [("P64", long), ("IBMCOMP P64", long_words), ("COBOL370 P64", long), ("P64 INTLEVEL\"2\"", short(1))] {
                    let (refused, storage) = run(syntax, text, place);
                    assert_eq!((refused, sizes(&storage)), (Vec::<String>::new(), expected), "{syntax} {text} {place:?}");
                }
            }
        }
    }

    /// "$SET: No" of INTLEVEL (cyadir of Server Express 1.0 to 5.1, HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2 Update 1), at
    /// each level from 11 to 17: a value of 4 or above, which gives numbers of more digits, is refused; a lower one and
    /// NOINTLEVEL are taken with a warning, and outside the source without one. From 2.2 Update 2 on every value is ignored.
    #[test]
    fn micro_focus_intlevel_not_in_set_hrcdrhcdir3t() {
        let run = |syntax: &str, text: &str, place: Place| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let (refused, warnings) = settings.apply_in_source(&Line::Set(text.into()), place);
            (refused, warnings, settings.rules.storage.comp_x_digits.as_ref().unwrap().get(38))
        };
        let none = Vec::<String>::new;
        let page = "its page does not let it be in $SET (HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2 Update 1, cyadir of Server Express 1.0 to 5.1)";
        for syntax in ["MF:SX-2.2", "MF:NE-4.0", "MF:NE-5.1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-11", "MF:LEVEL-12", "MF:LEVEL-16", "MF:LEVEL-17"] {
            for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                for text in ["INTLEVEL\"4\"", "INTLEVEL\"5\"", "INTLEVEL(4)"] {
                    let why = format!("not supported: the option {text}, in the source, as {page}, and it changes how many digits numbers can have: give it outside the source, as with --directives");
                    assert_eq!(run(syntax, text, place), (vec![why], none(), None), "{syntax} {text} {place:?}");
                }
                for text in ["INTLEVEL\"2\"", "NOINTLEVEL"] {
                    let warning = format!("the directive {text} in the source is taken here, but {page}");
                    assert_eq!(run(syntax, text, place), (none(), vec![warning], None), "{syntax} {text} {place:?}");
                }
            }
            for text in ["INTLEVEL\"2\"", "NOINTLEVEL"] {
                assert_eq!(run(syntax, text, Place::Outside), (none(), none(), None), "{syntax} {text}");
            }
        }
        for text in ["INTLEVEL\"2\"", "INTLEVEL\"4\"", "NOINTLEVEL"] {
            assert_eq!(run("MF:VC-2.2-U2", text, Place::BeforeAll), (none(), none(), Some(16)), "{text}");
        }
    }

    /// DBSPACE"MIXED" came with 2.3 Update 1: the page of DBSPACE of Enterprise Developer 2.3 has only DBSPACE and
    /// NODBSPACE, that of 2.3 Update 1 has MIXED (HRCDRHCDIR2J of ED23 and ED23U1), and so has that of 2.3 Update 2
    /// (VC23U2). Refused before, also at the levels below 18; level 18 alone stands for 2.3 Update 2.
    #[test]
    fn micro_focus_dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j() {
        let at = |syntax: &str, line: &str| {
            let mut settings = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let refused = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (refused, settings.dbcs_space_mixed)
        };
        let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of DBSPACE of 2.3 (HRCDRHCDIR2J of Enterprise Developer 2.3)";
        for syntax in ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-16"] {
            for line in ["DBSPACE\"MIXED\"", "DBSPACE(MIXED)"] {
                let (refused, mixed) = at(syntax, line);
                assert!(refused.len() == 1 && refused[0].starts_with(&format!("not supported: the option {line}, {why}")), "{syntax} {line}: {refused:?}");
                assert!(!mixed, "{syntax} {line}");
            }
            // DBSPACE and NODBSPACE are on every page.
            assert_eq!(at(syntax, "NODBSPACE DBSPACE").0, [""; 0], "{syntax}");
        }
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
            assert_eq!(at(syntax, "DBSPACE\"MIXED\""), (vec![], true), "{syntax}");
        }
    }

    /// The level of DBCS and DBSPACE, given or set by other directives "immediately" (HRCDRHCDIR2I,
    /// HRCDRHCDIR2J, HRCDRHCDIR7E), and the default by the platform (HRCDRHCDIR2I, HRCDRHCDIR2P, HRCDRHCDIRB7).
    #[test]
    fn micro_focus_dbcs_levels() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let of = |text: &str| { let s = set(text); (s.dbcs, s.dbcs_space) };
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!((plain.dbcs, plain.dbcs_space), (None, true));
        assert_eq!(of("NODBCS"), (Some(0), true));
        // NCHAR"2", NCHAR and JAPANESE set NCHAR and DBSPACE (HRCDRHCDIR4J, HRCDRHCDIR8V, HRCDRHCDIR2J).
        for nchar in ["NCHAR\"2\"", "NCHAR", "JAPANESE", "JAPANESE\"2\""] {
            let s = set(&format!("NODBSPACE {nchar}"));
            assert!(s.nchar && s.dbcs_space, "{nchar}");
        }
        assert!(!set("NCHAR NONCHAR").nchar && !plain.nchar);
        // NODBSPACE after NCHAR"2" sets x"2020" again, by the order of the directives (HRCDRHCDIR2J).
        assert!(!set("NCHAR\"2\" NODBSPACE").dbcs_space);
        // "NCHAR and DBCS are mutually exclusive directives" (HRCDRHCDIR4J), in either order; NODBCS is not DBCS.
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let exclusive = |last: &str| vec![format!("not supported: the option {last}, as NCHAR and DBCS exclude each other (HRCDRHCDIR4J)")];
        for (text, last) in [("DBCS\"3\" NCHAR", "NCHAR"), ("NCHAR\"2\" DBCS\"3\"", "DBCS\"3\""), ("JAPANESE DBCS\"2\"", "DBCS\"2\""), ("DBCS\"1\" JAPANESE\"2\"", "JAPANESE\"2\"")] {
            assert_eq!(refused(text), exclusive(last), "{text}");
        }
        assert!(refused("DBCS\"3\" NODBCS NCHAR").is_empty() && refused("NCHAR NONCHAR DBCS\"3\"").is_empty());
        assert!(set("DBCS\"3\" NODBCS NCHAR").nchar);
        assert_eq!(of("DBCS\"1\""), (Some(1), true));
        assert_eq!(of("NODBSPACE DBCS\"2\""), (Some(2), true));
        assert_eq!(of("DBCS\"3\" NODBSPACE"), (Some(3), false));
        assert_eq!(of("NODBSPACE DBCS\"3\""), (Some(3), false));
        for two in ["SAA", "VSC2\"2\"", "VSC2\"3\""] {
            assert_eq!(of(&format!("NODBSPACE {two}")), (Some(2), true), "{two}");
        }
        assert_eq!(of("NODBSPACE COBOL370").0, Some(3));
        assert_eq!(of("NODBSPACE COBOL370").1, true);
        assert_eq!(of("XOPEN").0, Some(3));
        assert_eq!(of("XOPEN\"4\"").0, Some(3));
        assert!(set("DBCSSOSI").dbcs_sosi && !set("DBCSSOSI NODBCSSOSI").dbcs_sosi);
        // DBCHECK is the default (HRCDRHCDIR2H).
        assert!(plain.dbcs_check && !set("NODBCHECK").dbcs_check && set("NODBCHECK DBCHECK").dbcs_check);
        let on = |platform: Option<Platform>, text: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus));
            rules.platform = platform;
            let mut s = Settings::new(Arc::new(rules));
            if !text.is_empty() {
                assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0]);
            }
            s.dbcs_level()
        };
        assert_eq!(on(Some(Platform::Windows), ""), Ok(3));
        assert!(on(Some(Platform::Unix), "").unwrap_err().contains("HRCDRHCDIRB7"));
        assert!(on(None, "").unwrap_err().contains("do not tell the platform"));
        assert_eq!(on(Some(Platform::Unix), "NODBCS"), Ok(0));
        assert_eq!(on(None, "DBCS\"2\""), Ok(2));
        // The pages of DBCS of 2.1 to 4.0 give NODBCS with no platform (HRCDRHCDIR2I of ED21 to VC40, among them ED23,
        // ED23U1 and VC23U2), while DIALECT"MF" sets DBCS"3" (HRCDRHCDIR2P, HRCDRHCDIRB7 of the same books): not known
        // on any platform. DBCS"3" on Windows came with 5.0.
        let of_version = |syntax: &str, platform: Option<Platform>, text: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            rules.platform = platform;
            let mut s = Settings::new(Arc::new(rules));
            if !text.is_empty() {
                assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0]);
            }
            s.dbcs_level()
        };
        for syntax in ["MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-4.0"] {
            for platform in [Some(Platform::Windows), Some(Platform::Unix), None] {
                let why = of_version(syntax, platform, "").unwrap_err();
                assert!(why.contains(&format!("the page of DBCS of {} gives NODBCS as the default on every platform (HRCDRHCDIR2I)", &syntax[3..])) && why.contains("HRCDRHCDIRB7"), "{syntax} {platform:?}: {why}");
                // The point UDI007 of the registry, refused at the default level, with how to accept it.
                assert!(why.contains("(UDI007 unspecified.directives.dbcs-default-2x, unknown: ") && why.contains("--unspecified UDI007=<level> accepts it with unguaranteed"), "{syntax}: {why}");
            }
            assert_eq!(of_version(syntax, Some(Platform::Windows), "NODBCS"), Ok(0), "{syntax}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // The levels 16 to 19 alone stand for the latest of their products.
        for level in ["16", "18", "19"] {
            let why = of_version(&format!("MF:LEVEL-{level}"), Some(Platform::Windows), "").unwrap_err();
            assert!(why.contains(&format!("the page of DBCS of level {level} gives NODBCS")), "{level}: {why}");
        }
        // Before 2.1 the page has the platform of its product: rhcdir2i gives DBCS"3" for Net Express 5.1 WrapPack 1 (level
        // 12) and REUZE Developer 6.0d (level 14), both for Windows, and NODBCS for Server Express 4.0 to 5.1 WrapPack 2,
        // for UNIX, where DIALECT"MF" (rhcdirb7) contradicts it as later.
        // So there the point UDI007 is on UNIX only.
        for syntax in ["MF", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-14", "MF:LEVEL-15", "MF:VC-5.0", "MF:LEVEL-20", "MF:VC-11.0"] {
            assert_eq!(of_version(syntax, Some(Platform::Windows), ""), Ok(3), "{syntax}");
            let why = of_version(syntax, Some(Platform::Unix), "").unwrap_err();
            assert!(why.contains("on UNIX the page of DBCS gives NODBCS as the default (HRCDRHCDIR2I)") && why.contains("give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N"), "{syntax}: {why}");
            assert!(why.contains("(UDI007 unspecified.directives.dbcs-default-2x, unknown: ") && why.contains("--unspecified UDI007=<level> accepts it with unguaranteed"), "{syntax}: {why}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "NODBCS"), Ok(0), "{syntax}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // Level 11: the page of DBCS and DIALECT"ANS85", the default dialect, which has NOMF too, both give NODBCS (cyadir of
        // Server Express 1.0 to 2.2 SP1, DBCS and DIALECT).
        for syntax in ["MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11"] {
            assert_eq!(of_version(syntax, Some(Platform::Unix), ""), Ok(0), "{syntax}");
            assert_eq!(of_version(syntax, Some(Platform::Unix), "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // Levels 8 to 10: no DIALECT, and the default of MF, MF"9" (System Reference Volume 2, B2433-90046) and MF"10" (cyadir
        // of Object COBOL 4.1), sets DBCS"3" against the page of DBCS, "Environment: All": UDI007 on every platform. Level 11 on
        // Windows has the defaults of Object COBOL 4.0, and NODIALECT (mcdire of Net Express 3.0 and 3.1): UDI007 too.
        let every = [Some(Platform::Windows), Some(Platform::Unix), None];
        let old = ["MF:LEVEL-8", "MF:LEVEL-9", "MF:LEVEL-10", "MF:COBOL-3.2", "MF:OC-4.1"].into_iter().flat_map(|s| every.map(|p| (s, p)));
        for (syntax, platform) in old.chain(["MF:LEVEL-11", "MF:NE-3.0", "MF:NE-3.1"].map(|s| (s, Some(Platform::Windows)))) {
            let why = of_version(syntax, platform, "").unwrap_err();
            assert!(why.contains("gives NODBCS as the default on every platform, but the default of MF, above 7, sets DBCS\"3\" (") && why.contains("give DBCS or NODBCS in the program, DBCS\"3\" if"), "{syntax} {platform:?}: {why}");
            assert!(why.contains("(UDI007 unspecified.directives.dbcs-default-2x, unknown: ") && !why.contains("DIALECT\"MF\", the default dialect, sets DBCS\"3\" (HRCDRHCDIR2P"), "{syntax} {platform:?}: {why}");
            assert_eq!(why.contains("(mcdire), and the page of DBCS of level 10"), ["MF:LEVEL-11", "MF:NE-3.0", "MF:NE-3.1"].contains(&syntax), "{syntax}: {why}");
            assert_eq!(of_version(syntax, platform, "NODBCS"), Ok(0), "{syntax} {platform:?}");
            assert_eq!(of_version(syntax, platform, "DBCS\"3\""), Ok(3), "{syntax} {platform:?}");
        }
        // Level 11 without a platform: DBCS"3" is the default on neither, so the platform alone does not help.
        for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:NE-3.1"] {
            let why = of_version(syntax, None, "").unwrap_err();
            assert!(why.contains("at level 11 NODBCS is the default on UNIX") && why.contains("do not tell the platform: give DBCS\"3\" in the program") && !why.contains("DBCS\"3\" on Windows"), "{syntax}: {why}");
            assert_eq!(of_version(syntax, None, "DBCS\"3\""), Ok(3), "{syntax}");
        }
        // Up to level 7 DBCS"3" would be wrong, as MF"7" sets DBCS"2" by the same pages, and nothing below it sets DBCS.
        for (syntax, platform) in ["MF:LEVEL-1", "MF:LEVEL-5", "MF:LEVEL-7"].into_iter().flat_map(|s| every.map(|p| (s, p))) {
            let why = of_version(syntax, platform, "").unwrap_err();
            assert!(why.contains("MF\"7\" set DBCS\"2\"") && why.contains("give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N, PIC G and DBCS literals") && !why.contains("UDI007"), "{syntax} {platform:?}: {why}");
            assert_eq!(of_version(syntax, platform, "NODBCS"), Ok(0), "{syntax} {platform:?}");
            assert_eq!(of_version(syntax, platform, "DBCS\"3\""), Ok(3), "{syntax} {platform:?}");
        }
        // unguaranteed takes DBCS"3", what DIALECT"MF" sets, with the warning of UDI007; measured stays refused, as no
        // source may be measured for Micro Focus; a level given is not the point.
        let with_policy = |syntax: &str, levels: &[&str], text: &str| {
            let mut rules = Rules::clone(&Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            rules.platform = Some(Platform::Unix);
            for level in levels {
                rules.unspecified.take(level).unwrap();
            }
            let mut s = Settings::new(Arc::new(rules));
            if !text.is_empty() {
                assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0]);
            }
            s.dbcs_level_noticed()
        };
        for levels in [&["UDI007=unguaranteed"][..], &["unguaranteed"], &["UDI=unguaranteed"]] {
            for syntax in ["MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:VC-2.3", "MF:LEVEL-12", "MF:LEVEL-14", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
                let (level, notice) = with_policy(syntax, levels, "").unwrap();
                let notice = notice.unwrap();
                assert_eq!((level, notice.code.as_str(), notice.value.as_str()), (3, "UDI007", "3"), "{syntax} {levels:?}");
                assert!(notice.text.contains("3 is used, which no manual guarantees"), "{}", notice.text);
            }
            assert_eq!(with_policy("MF:SX-2.2", levels, ""), Ok((0, None)), "{levels:?}");
            assert!(with_policy("MF:LEVEL-7", levels, "").is_err(), "{levels:?}");
        }
        for syntax in ["MF:COBOL-3.2", "MF:VC-2.3-U2", "MF:LEVEL-12", "MF:VC-5.0"] {
            let why = with_policy(syntax, &["UDI007=measured"], "").unwrap_err();
            assert!(why.contains("measured was asked, but no source may be measured for MF"), "{syntax}: {why}");
        }
        assert_eq!(with_policy("MF:LEVEL-12", &["UDI007=unguaranteed"], "NODBCS"), Ok((0, None)));
        assert_eq!(with_policy("MF:LEVEL-12", &["UDI007=unguaranteed"], "DBCS\"3\""), Ok((3, None)));
        assert_eq!(with_policy("MF:VC-2.3", &["UDI007=unguaranteed"], "NODBCS"), Ok((0, None)));
        assert_eq!(with_policy("MF:VC-5.0", &["UDI007=unguaranteed"], "DBCS\"2\""), Ok((2, None)));
    }

    #[test]
    fn micro_focus_dialects() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let ans85 = set("DIALECT\"ANS85\"");
        assert!(ans85.zero_length_false && ans85.comma_in_subscripts && ans85.no_mf && ans85.folds_call_names && !ans85.fast_init);
        assert_eq!(ans85.call_names_cut, Some(8));
        assert_eq!(ans85.rules.run.missing_for_update, Some(MissingForUpdate::ErrorForInputOutput));
        // DIALECT"MF" sets the defaults again (HRCDRHCDIR2P), but its page has neither
        // NOTRUNCCALLNAME nor NODPCINSUBSCRIPT.
        let back = set("DIALECT\"ANS85\" DIALECT\"MF\"");
        assert_eq!((back.call_names_cut, back.comma_in_subscripts), (Some(8), true));
        assert!(Settings { call_names_cut: None, comma_in_subscripts: false, ..back }.does_same(&plain));
        assert!(set("DIALECT\"mf\"").does_same(&plain));
        // Its name since Visual COBOL 11.0.
        assert!(set("DIALECT\"ROCKET\"").does_same(&plain));
        assert!(set("DIALECT\"ANS85\" DIALECT\"ROCKET\"").does_same(&set("DIALECT\"ANS85\" DIALECT\"MF\"")));
        // What is set after it counts.
        assert_eq!(set("DIALECT\"ANS85\" TRUNCCALLNAME\"10\"").call_names_cut, Some(10));
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let iso = refused("DIALECT\"ISO2002\"");
        assert_eq!(iso, [format!("not supported: the option DIALECT\"ISO2002\", as it sets NOANS85: not supported: the option NOANS85, {ANS74}")]);
        assert_eq!(refused("ANS85\"SYNTAX\""), [format!("not supported: the option ANS85\"SYNTAX\", {ANS74}")]);
        // RM and RM"ANSI" set their directives and take a sign of their own (HRCDRHCDIR5R), which NORM
        // gives back; DISPLAY"CRT" stays, as NORM does not set it.
        let rm = set("RM");
        assert_eq!((rm.rm, rm.sequential_lines, rm.displays_on_crt, rm.rules.storage.index), (Some(false), true, true, Some(2)));
        assert_eq!(rm.rules.storage.default_sign, Some(DefaultSign { leading: false, separate: true }));
        let ansi = set("RM\"ANSI\"");
        assert_eq!((ansi.rm, ansi.sequential_lines, ansi.displays_on_crt, ansi.rules.storage.index), (Some(true), false, false, Some(2)));
        assert_eq!(ansi.rules.storage.default_sign, Some(DefaultSign { leading: false, separate: false }));
        assert_eq!(set("SIGN\"LEADING\" RM NORM").rules.storage.default_sign, Some(DefaultSign { leading: true, separate: false }));
        assert!(Settings { displays_on_crt: false, ..set("RM NORM") }.does_same(&plain));
        assert!(set("RM\"ANSI\" NORM").does_same(&plain));
        assert_eq!(refused("RM\"BEEP\"").len(), 1);
        // COPYEXT counts in the parser, up to 25 extensions of up to 10 characters (HRCDRHCDIR27).
        assert!(set("COPYEXT\"cbl,CPY,\"").does_same(&plain) && set("COPYEXT(CPY)").does_same(&plain));
        assert_eq!(refused("COPYEXT\"ABCDEFGHIJK\"").len(), 1);
        assert_eq!(refused(&format!("COPYEXT\"{}\"", ["A"; 26].join(","))).len(), 1);
        assert_eq!(refused(&format!("COPYEXT\"{}\"", ["A"; 25].join(","))).len(), 0);
        assert_eq!(refused("ISO2002\"1\"").len(), 1);
        // NORM sets TRUNC"ANSI" and OPTIONAL-FILE again (HRCDRHCDIR5R), but not in the list of
        // DIALECT"ANS85", which has NOOPTIONAL-FILE before it.
        let norm = set("NOTRUNC NOOPTIONAL-FILE NORM");
        assert_eq!(norm.rules.run.cuts_binaries, plain.rules.run.cuts_binaries);
        assert_eq!(norm.rules.run.missing_for_update, Some(MissingForUpdate::Created));
        assert!(set("NORM").does_same(&plain));
        // SAA sets DBCS"2" and DBSPACE "immediately" (HRCDRHCDIR2I, HRCDRHCDIR2J), and NOSAA does not set
        // them back.
        assert_eq!((set("SAA").dbcs, set("SAA\"1\" NOSAA").dbcs), (Some(2), Some(2)));
        assert!(Settings { dbcs: None, ..set("SAA") }.does_same(&plain));
        assert!(Settings { dbcs: None, ..set("SAA\"1\" NOSAA") }.does_same(&plain));
        assert_eq!(refused("DIALECT\"RM\""), [RM_BY_FILETYPE]);
        // The dialects which set CHARSET"EBCDIC" are refused by the first directive of theirs which is.
        assert_eq!(refused("DIALECT\"OSVS\""), [format!("not supported: the option DIALECT\"OSVS\", as it sets NOANS85: not supported: the option NOANS85, {ANS74}")]);
        assert_eq!(refused("DIALECT\"MVS\""), ["not supported: the option DIALECT\"MVS\", as it sets COBFSTATCONV: not supported: the option COBFSTATCONV, as the module which the environment variable COBFSTATCONV names is not called"]);
        // From the lists of Server Express 2.0: both set COMS85 and ODOOSVS, which are refused.
        assert_eq!(refused("DIALECT\"SAA1\""), [format!("not supported: the option DIALECT\"SAA1\", as it sets NOANS85: not supported: the option NOANS85, {ANS74}")]);
        let saa2 = refused("DIALECT\"SAA2\"");
        assert!(saa2.len() == 1 && saa2[0].starts_with("not supported: the option DIALECT\"SAA2\", as it sets "), "{saa2:?}");
        // A dialect which is refused changes nothing.
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        s.apply(&Line::Set("DIALECT\"BS2000-OFFLOAD\"".into()), Place::BeforeAll);
        assert_eq!(s, plain);
        let late = refusals(Dialect::MicroFocus, Line::Set("DIALECT\"ANS85\"".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option DIALECT\"ANS85\", which is not before the first line of COBOL code (HRCDRHCDIR2P)"]);
        // "$SET: Initial" (HRCDRHCDIR2P): only before the first line of COBOL code, so also where
        // it changes no setting, as it sets the format; DIALECT"MF" sets SOURCEFORMAT"FIXED".
        for place in [Place::BetweenPrograms, Place::InProgram] {
            let late = refusals(Dialect::MicroFocus, Line::Set("DIALECT\"MF\"".into()), place);
            assert_eq!(late, ["not supported: the option DIALECT\"MF\", which is not before the first line of COBOL code (HRCDRHCDIR2P)"], "{place:?}");
        }
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("DIALECT\"MF\"".into()), Place::BeforeAll), [""; 0]);
        // Each list is directives, and each dialect is known once.
        for (i, (dialect, directives)) in MF_DIALECTS.iter().enumerate() {
            assert!(settings(directives).is_ok_and(|all| !all.is_empty()), "{dialect}");
            assert!(MF_DIALECTS[..i].iter().all(|(d, _)| d != dialect), "{dialect}");
        }
        for (i, (dialect, directives)) in CYADIR_DIALECTS.iter().enumerate() {
            assert!(settings(directives).is_ok_and(|all| all.len() >= 40), "{dialect}");
            assert!(CYADIR_DIALECTS[..i].iter().all(|(d, _)| d != dialect), "{dialect}");
        }
    }

    /// Which list each dialect has by the version, for the grammars: the books are those of the settings from level 16 on
    /// (HRCDRHCDIRB0 to BC) and for MF and ANS85 before it (rhcdirb7, rhcdirb0, cyadir); the others have cyadir of Server
    /// Express 2.2 SP1 at level 11 and the pages of Enterprise Developer 2.1 (rhcdirb0 to bc of REUZE Developer 6.0d) from 12 on.
    #[test]
    fn micro_focus_dialects_for_the_grammars_hrcdrhcdir2p() {
        let has = |dialect: &str, version: Option<&str>, item: &str| {
            micro_focus_dialect_at(dialect, version).unwrap_or_else(|| panic!("{dialect} {version:?}")).split_whitespace().any(|i| i == item)
        };
        // COMS85 up to 4.0.
        for (version, coms85) in [(Some("LEVEL-11"), true), (Some("LEVEL-12"), true), (Some("LEVEL-14"), true), (Some("LEVEL-16"), true), (Some("LEVEL-19"), true), (Some("LEVEL-20"), false), (Some("LEVEL-24"), false), (None, false)] {
            for dialect in ["ANS85", "COBOL370", "VSC23"] {
                assert_eq!(has(dialect, version, "COMS85"), coms85, "{dialect} {version:?}");
            }
        }
        for dialect in ["ENTCOBOL", "MVS", "OS390"] {
            assert!(has(dialect, Some("LEVEL-12"), "COMS85") && !has(dialect, Some("LEVEL-20"), "COMS85"), "{dialect}");
        }
        // NOFLAGSTD and NOPROGID-COMMENT, but for the dialects of a mainframe of IBM in cyadir.
        for dialect in ["OSVS", "DOSVS", "VSC21", "VSC24", "COBOL370"] {
            for item in ["NOFLAGSTD", "NOPROGIDCOMMENT"] {
                assert!(!has(dialect, Some("SX-2.0"), item) && !has(dialect, Some("LEVEL-11"), item), "{dialect} {item}");
                assert!(has(dialect, Some("LEVEL-12"), item) && has(dialect, Some("LEVEL-16"), item) && has(dialect, None, item), "{dialect} {item}");
            }
        }
        for dialect in ["BS2000", "BS2000-OFFLOAD", "bs2000offload"] {
            assert!(has(dialect, Some("LEVEL-11"), "ISO2000") && has(dialect, Some("LEVEL-12"), "ISO2002"), "{dialect}");
        }
        // The names: COB370 on the page of 2.1 to 2.3 Update 2 (HRCDRHCDIRB3), ISO2000 of cyadir, ROCKET.
        assert_eq!(micro_focus_dialect_at("cob371", Some("LEVEL-18")), micro_focus_dialect_at("COBOL371", Some("LEVEL-18")));
        assert!(micro_focus_dialect_at("COB371", Some("LEVEL-19")).is_none() && micro_focus_dialect_at("COB371", Some("LEVEL-11")).is_none());
        assert!(has("ISO2000", Some("LEVEL-11"), "ISO2000") && micro_focus_dialect_at("ISO2000", Some("LEVEL-12")).is_none() && micro_focus_dialect_at("ISO2000", None).is_none());
        for version in [Some("LEVEL-11"), Some("LEVEL-12"), Some("LEVEL-20"), None] {
            assert_eq!(micro_focus_dialect_at("Rocket", version), micro_focus_dialect_at("MF", version), "{version:?}");
            assert!(micro_focus_dialect_at("OTHER", version).is_none());
        }
        assert_eq!(micro_focus_dialect_at("MF", None), micro_focus_dialect("MF"));
        assert_eq!(micro_focus_dialect_at("ANS85", Some("NE-3.0")), micro_focus_dialect_at("ANS85", Some("LEVEL-11")));
        assert_ne!(micro_focus_dialect_at("ANS85", Some("SX-2.0")), micro_focus_dialect_at("ANS85", Some("LEVEL-11")));
    }

    /// The directives in the source which change what a program does and stay refused, each with why; what was
    /// searched for each is in docs/dialects/compatibility/options.md ("Options in the source").
    #[test]
    fn micro_focus_directives_which_stay_refused() {
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let not = |text: &str, why: &str| vec![format!("not supported: the option {text}, {why}")];
        // FDCLEAR (HRCDRHCDIR35 of Visual COBOL 11.0; cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1
        // have no numbers).
        assert_eq!(refused("FDCLEAR\"2\""), not("FDCLEAR\"2\"", &point("UDI017", "as the manual does not tell whether the first OPEN is that of the file or of the run (HRCDRHCDIR35)")));
        assert_eq!(refused("FDCLEAR\"3\""), not("FDCLEAR\"3\"", &point("UDI018", "as the manual does not tell which files are print files (HRCDRHCDIR35; no page of Server Express 4.0 SP2, Net Express 5.0, Enterprise Developer 2.1 or Visual COBOL 11.0 defines them)")));
        // RM"BEEP" (HRCDRHCDIR5R of Visual COBOL 8.0 and 11.0): it stops the beep of ACCEPT under RM"ANSI".
        assert_eq!(refused("RM\"BEEP\""), not("RM\"BEEP\"", &point("UDI019", "as its page does not tell whether it sets RM\"ANSI\" as well")));
        // NOANS85 and ANS85"SYNTAX" (HRCDRHCDIR18; fhmisc of Server Express 2.0 and Object COBOL 4.1.20).
        assert_eq!(refused("NOANS85"), not("NOANS85", ANS74));
        assert_eq!(refused("ANS85\"SYNTAX\""), not("ANS85\"SYNTAX\"", ANS74));
        // ISO2002 (HRCDRHCDIR3V of Visual COBOL 8.0 and 11.0), with or without a level.
        assert_eq!(refused("ISO2002"), not("ISO2002", ISO2002));
        assert_eq!(refused("ISO2002\"1\""), not("ISO2002\"1\"", ISO2002));
        // ODOOSVS (HRCDRHCDIR8Z; cyadir of Object COBOL 4.1 and Server Express 2.0; lhpdf40f of Server Express 5.1).
        assert_eq!(refused("ODOOSVS"), not("ODOOSVS", &point("UDI014", ODOOSVS)));
    }

    /// The directives of the alphabetical list of Visual COBOL 11.0 (HRCDRHCDIR0W) which no other test here has: each
    /// is taken, as it changes nothing here or is done, or refused with why, by its page.
    #[test]
    fn micro_focus_rest_of_the_list() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let plain = set("");
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        // Done here: OLDNEXTSENTENCE (HRCDRHCDIR4Q), ALPHASTART (HRCDRHCDIR15), OLDBLANKLINE (HRCDRHCDIR4O); what they
        // do is in the tests of cobaltite-interp.
        assert!(set("OLDNEXTSENTENCE").next_sentence_continues && !set("OLDNEXTSENTENCE NOOLDNEXTSENTENCE").next_sentence_continues);
        assert_eq!((set("ALPHASTART\"0\"").alphabet_start, set("ALPHASTART\"0\" ALPHASTART\"1\"").alphabet_start), (0, 1));
        assert!(set("OLDBLANKLINE").old_blank_line && !set("OLDBLANKLINE NOOLDBLANKLINE").old_blank_line);
        // HRCDRHCDIR15: "integer: the number to be used", any integer; above 255 a limit of Cobaltite; not a number refused.
        assert_eq!(plain.alphabet_start, 1);
        assert_eq!((set("ALPHASTART\"2\"").alphabet_start, set("ALPHASTART\"255\"").alphabet_start), (2, 255));
        assert_eq!(refused("ALPHASTART\"256\""), [format!("not supported: the option ALPHASTART\"256\", {ALPHASTART_ABOVE_255}")]);
        for text in ["ALPHASTART\"A\"", "ALPHASTART\"-1\"", "ALPHASTART\"\"", "ALPHASTART"] {
            assert_eq!(refused(text), [format!("not supported: the option {text}, as its value is a number (HRCDRHCDIR15)")]);
        }
        // "$SET: 最初の行" (HRCDRHCDIR15): not in a program.
        let in_program = refusals(Dialect::MicroFocus, Line::Set("ALPHASTART\"2\"".into()), Place::InProgram);
        assert!(in_program[0].starts_with("not supported: the option ALPHASTART\"2\", which is not before"), "{in_program:?}");
        // Taken without effect: the defaults, what is for the object code or the compiler, and what only counts for
        // what is refused in any case, or for .NET and JVM code, as the NO forms.
        for none in [
            "CALLSORT\"EXTSM\"", "CURRENT-DATE\"MMDDYY\"", "DE-EDIT\"2\"", "SYMBSTART\"1\"", "DATACOMPRESS\"0\"", "NODATACOMPRESS",
            "KEYCOMPRESS\"0\"", "NOKEYCOMPRESS", "LINKALIAS\"ALL\"", "LITVAL-SIZE\"4\"", "LOCKTYPE\"0\"",
            "NONUMPROC", "FASTLINK", "FIXOPT", "PROGID-INT-NAME", "JAVA-CALLABLE", "INTLEVEL\"2\"", "NOINTLEVEL",
            "LOCALCOUNT\"5\"", "TRUNCINC\"12\"", "NOTRUNCINC", "NOPRINT-EXT", "DISPSIGN\"SEP\"", "NLS-CURRENCY-LENGTH\"3\"",
            "DATA\"24\"", "SHARE-OUTDD", "OLDSTRMIX", "NOILGEN", "NOILVERIFY", "NOJVMGEN", "NOMANAGED-FNC-PARAM-BY",
        ] {
            assert!(refused(none).is_empty() && set(none).does_same(&plain), "{none}: {:?}", refused(none));
        }
        let managed = "as it is for programs compiled to .NET or JVM code, which this is not";
        let nchar = "as NCHAR\"1\" is for compatibility with earlier Nihongo products, whose rules no page here describes beyond the expansion of spaces (HRCDRHCDIR4J)";
        for (wrong, why) in [
            ("ILGEN", managed),
            ("ILEXPONENTIATION\"FLOAT\"", managed),
            ("ILUSING\"java.util\"", managed),
            ("JVMGEN\"SUB\"", managed),
            ("MANAGED-FNC-PARAM-BY\"REFERENCE\"", managed),
            ("WB", "as its page does not let it be set in the source"),
            ("LNKALIGN", "as its page does not let it be set in the source"),
            // USE, DIRECTIVES and DIR read a file of directives (HRCDRHCDIR74, HRCDRHCDIR2R), and no folder is known here.
            ("USE\"my.dir\"", "as no folder is known here in which to look for its file of directives (HRCDRHCDIR74, 2R)"),
            ("DIRECTIVES\"my.dir\"", "as no folder is known here in which to look for its file of directives (HRCDRHCDIR74, 2R)"),
            ("DIR\"my.dir\"", "as no folder is known here in which to look for its file of directives (HRCDRHCDIR74, 2R)"),
            ("CALLSORT\"MYSORT\"", "as SORT and MERGE are done here, not by a program of the user (HRCDRHCDIR1P)"),
            ("DATACOMPRESS\"1\"", "as files are not compressed here (HRCDRHCDIR2E, 40)"),
            ("KEYCOMPRESS\"7\"", "as files are not compressed here (HRCDRHCDIR2E, 40)"),
            ("IDXFORMAT", "as its value is an integer from 0 to 255 (HRCDRHCDIR3N)"),
            ("IDXFORMAT\"256\"", "as its value is an integer from 0 to 255 (HRCDRHCDIR3N)"),
            ("IDXFORMAT\"+3\"", "as its value is an integer from 0 to 255 (HRCDRHCDIR3N)"),
            ("IDXFORMAT\"2\"", IDXFORMAT_2),
            ("IXNUMKEY", "as the keys of indexed files are in the order of their characters here (HRCDRHCDIR3W, 3X)"),
            ("IXNLSKEY", "as the keys of indexed files are in the order of their characters here (HRCDRHCDIR3W, 3X)"),
            ("LOCKTYPE\"2\"", "as locks are only those of the run here, not of other programs or in a file (HRCDRHCDIR4A)"),
            ("FCDREG", "as the FCD and the key definition block of a file are not kept here (HRCDRHCDIR34)"),
            ("ACTUAL-PARAMS\"P1\"", "as parameterized classes are not supported here (HRCDRHCDIR11)"),
            ("NCHAR\"1\"", nchar),
            ("JAPANESE\"1\"", nchar),
            ("NCHAR\"3\"", "as its value is 1 or 2 (HRCDRHCDIR4J)"),
            ("OLDCOPY", "as its page does not tell which rules of the standard of 1968 COPY then follows (HRCDRHCDIR90)"),
            ("SYMBSTART\"256\"", SYMBSTART_ABOVE_255),
            ("SYMBSTART\"A\"", "as its value is a number (HRCDRHCDIR6W)"),
            ("SYMBSTART\"\"", "as its value is a number (HRCDRHCDIR6W)"),
            ("SYMBSTART", "as its value is a number (HRCDRHCDIR6W)"),
            ("PERFORM-TYPE\"MVS\"", "as no page tells what it does (HRCDRHCDIRB8, HRCDRHCDIR53)"),
            ("DBCS", "as its page does not tell which level DBCS without a number is (HRCDRHCDIR2I)"),
            ("CALL-RECOVERY\"2\"", "as recovering after an ABEND under a handler of CICS is not done here (HRCDRHCDIR1M)"),
            ("DATA-CONTEXT", "as a program called again at a deeper link level of CICS does not get data of its own here (HRCDRHCDIR2D)"),
            ("CMPR2", "as its page does not tell what VS COBOL II release 2 does otherwise (HRCDRHCDIR8K)"),
            ("CURRENT-DATE\"DDMMYY\"", "as the special register CURRENT-DATE of OS/VS COBOL is not supported here (HRCDRHCDIR2C)"),
            ("DE-EDIT\"1\"", "as its page does not tell how the number is read when the picture of the sending item is not followed (HRCDRHCDIR2K)"),
            ("DEFAULTCALLS\"8\"", CALL_CONVENTION_NOT_DONE),
            ("FASTCALL", "as its page does not tell what EXIT PROGRAM does in the program which runs first (HRCDRHCDIR30)"),
            ("INITCALL\"MOD1\"", "as its page does not tell whether the module is called at each entry or at the first (HRCDRHCDIR3Q)"),
            ("INITIAL\"2\"", "as with INITIAL\"2\" the items without VALUE are undefined (GUID-757FB533)"),
            ("LINKALIAS\"NONE\"", "as its page does not tell what happens when what it lets the compiler assume is wrong (HRCDRHCDIR0Z)"),
            ("LITVAL-SIZE\"5\"", "as its value is a number of bytes up to 4 (HRCDRHCDIR47)"),
            ("NLS", "as programs do not take the locale here (HRCDRHCDIR4L)"),
            ("NUMPROC\"ACOS\"", "as its page only tells that it is partly as AS/400 or ACOS COBOL (GUID-BF6AE898)"),
            ("NUMPROC\"AS400\"", "as its page only tells that it is partly as AS/400 or ACOS COBOL (GUID-BF6AE898)"),
            ("OLDREADINTO", "as the record area after a READ which fails is not told (HRCDRHCDIR4R)"),
            ("PROTECT-LINKAGE", "as the positions of a parameter which the caller does not pass are undefined (HRCDRHCDIR5A)"),
            ("SIGN-FIXUP", "as its page only tells that it is partly as NUMPROC(NOPFD) of the mainframe (HRCDRHCDIR98)"),
        ] {
            // The points of the registry of behaviour no manual settles (ledger T0361), with what it adds.
            let codes = [("OLDCOPY", "UDI031"), ("CMPR2", "UDI032"), ("DE-EDIT\"1\"", "UDI033"), ("FASTCALL", "UDI034"), ("INITCALL\"MOD1\"", "UDI035"), ("INITIAL\"2\"", "UDI036"), ("LINKALIAS\"NONE\"", "UDI037"), ("OLDREADINTO", "UDI039"), ("PROTECT-LINKAGE", "UDI040")];
            // And those of ledger T0496.
            let codes = [&codes[..], &[("PERFORM-TYPE\"MVS\"", "UDI061"), ("DBCS", "UDI062"), ("NUMPROC\"ACOS\"", "UDI067"), ("NUMPROC\"AS400\"", "UDI067"), ("SIGN-FIXUP", "UDI068")]].concat();
            let why = codes.iter().find(|(w, _)| *w == wrong).map_or(why.to_string(), |(_, code)| point(code, why));
            assert_eq!(refused(wrong), [format!("not supported: the option {wrong}, {why}")], "{wrong}");
        }
    }

    /// Values by product: SSRANGE"3" came with 3.0 (Cumulative Changes of 12.0, HRCDRHCDIR6Q); whether SSRANGE"2" is there before
    /// 3.0 is the point UDI073, and COMP-6"3" before 2.2 Update 2 (the list of ACU, GUID-338E190E; HRCDRHCDIR21) the point UDI074. DEFAULTBYTE"255" cannot be
    /// used (HRCDRHCDIR2L from 5.0 on), and PROTECT-LINKAGE is not supported on UNIX (HRCDRHCDIR5A from 5.0 on).
    #[test]
    fn values_by_product_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hrcdrhcdir2l_hrcdrhcdir5a() {
        let applied = |syntax: &str, platform: Option<Platform>, line: &str| {
            let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
            rules.platform = platform;
            let mut settings = Settings::new(Arc::new(rules));
            let out = settings.apply(&Line::Set(line.into()), Place::BeforeAll);
            (settings, out)
        };
        let refused = |syntax: &str, line: &str, why: &str| {
            assert_eq!(applied(syntax, None, line).1, [format!("not supported: the option {line}, {why}")], "{syntax} {line}");
        };
        let taken = |syntax: &str, line: &str| {
            let (settings, out) = applied(syntax, None, line);
            assert_eq!(out, Vec::<String>::new(), "{syntax} {line}");
            settings
        };
        // A point: refused with its code at the levels refuse and measured, taken with a warning at unguaranteed.
        let untold = |syntax: &str, line: &str, why: &str, code: &str| {
            use crate::unspecified::{take_reached, Level, Policy};
            for level in Level::ALL {
                take_reached();
                let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
                rules.unspecified = Policy::all(level);
                let out = Settings::new(Arc::new(rules)).apply(&Line::Set(line.into()), Place::BeforeAll);
                let reached: Vec<String> = take_reached().into_iter().map(|(n, _)| n.code).collect();
                if level == Level::Unguaranteed {
                    assert_eq!((out, reached), (Vec::new(), vec![code.to_string()]), "{syntax} {line}");
                } else {
                    let start = format!("not supported: the option {line}, {why} ({code} unspecified.directives.");
                    assert!(matches!(out.as_slice(), [one] if one.starts_with(&start)) && reached.is_empty(), "{syntax} {line} {level:?}: {out:?}");
                }
            }
        };
        for syntax in ["MF:SX-2.0", "MF:LEVEL-12", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            refused(syntax, "SSRANGE\"3\"", SSRANGE_3_FROM_3_0);
            untold(syntax, "SSRANGE\"2\"", SSRANGE_2_UNTOLD, "UDI073");
            assert!(!taken(syntax, "SSRANGE").allows_empty_parts && !taken(syntax, "SSRANGE\"1\"").allows_empty_parts, "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:LEVEL-19", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
            assert!(taken(syntax, "SSRANGE\"3\"").allows_empty_parts && !taken(syntax, "SSRANGE\"2\"").allows_empty_parts, "{syntax}");
        }
        for syntax in ["MF:OC-4.1", "MF:LEVEL-12", "MF:VC-2.1", "MF:VC-2.2-U1", "MF:LEVEL-17"] {
            untold(syntax, "COMP-6\"3\"", COMP_6_3_UNTOLD, "UDI074");
            taken(syntax, "COMP-6\"1\" COMP-6\"2\"");
        }
        for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-18", "MF:VC-4.0", "MF:VC-5.0", "MF"] {
            taken(syntax, "COMP-6\"3\"");
        }
        for syntax in ["MF:LEVEL-12", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-4.0"] {
            refused(syntax, "DEFAULTBYTE\"255\"", "as 255 cannot be used (HRCDRHCDIR2L of 5.0 to 11.0; the page of 2.1 to 4.0 and those before it give no range of values)");
        }
        for syntax in ["MF:VC-5.0", "MF:VC-11.0", "MF"] {
            refused(syntax, "DEFAULTBYTE\"255\"", "as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)");
        }
        for syntax in ["MF:VC-2.1", "MF"] {
            refused(syntax, "DEFAULTBYTE\"256\"", "as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)");
            assert_eq!(taken(syntax, "DEFAULTBYTE\"254\"").rules.run.first_value, Some(crate::FirstValue::Byte(254)), "{syntax}");
        }
        let on_unix = ["not supported: the option PROTECT-LINKAGE, as it is not supported on UNIX (the note of HRCDRHCDIR5A from 5.0 on)"];
        for syntax in ["MF:VC-5.0", "MF:VC-11.0", "MF"] {
            assert_eq!(applied(syntax, Some(Platform::Unix), "PROTECT-LINKAGE").1, on_unix, "{syntax}");
        }
        for (syntax, platform) in [("MF:VC-2.3-U2", Some(Platform::Unix)), ("MF:VC-4.0", Some(Platform::Unix)), ("MF:VC-5.0", Some(Platform::Windows)), ("MF", Some(Platform::Windows)), ("MF", None)] {
            let out = applied(syntax, platform, "PROTECT-LINKAGE").1;
            assert!(matches!(out.as_slice(), [one] if one.contains("as the positions of a parameter which the caller does not pass are undefined (HRCDRHCDIR5A) (UDI040 ")), "{syntax} {platform:?}: {out:?}");
        }
        assert_eq!(applied("MF", Some(Platform::Unix), "NOPROTECT-LINKAGE").1, [""; 0]);
    }

    /// DIRECTIVES-IN-COMMENTS and its default NODIRECTIVES-IN-COMMENTS (HRCDRHCDIR2S of Visual COBOL 8.0 and 11.0) change
    /// no setting: the source is read so (`Dialect::directives_in_comments_after` in cobaltite-grammars, tested in
    /// cobaltite-parser). "$SET: 任意": also in a program, and from outside the source.
    #[test]
    fn directives_in_comments_hrcdrhcdir2s() {
        let plain = set(Dialect::MicroFocus, "");
        for text in ["DIRECTIVES-IN-COMMENTS", "NODIRECTIVES-IN-COMMENTS", "DIRECTIVESINCOMMENTS", "/DIRECTIVES-IN-COMMENTS"] {
            for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), place), [""; 0], "{text} {place:?}");
            }
            assert!(set(Dialect::MicroFocus, text).does_same(&plain), "{text}");
        }
    }

    /// HOSTARITHMETIC (HRCDRHCDIR8C of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2) sets
    /// run.size-error-decimal to "host-arithmetic" (see `host_arithmetic_hrcdrhcdir8c` in the tests of cobaltite-interp),
    /// and NOHOSTARITHMETIC, the default, back to "undefined" (yaGIFm~isanvDJYFRzN45g). Its "$SET: 可能" counts for the
    /// whole program: here for the whole source, the last one counting (`is_for_file`). Plain TRUNC sets run.size-error-binary to "cut",
    /// TRUNC"ANSI" back to "undefined" (HRCDRHCDIR73). NATIVE-FLOATING-POINT (HRCDRHCDIRBD; default
    /// NONATIVE-FLOATING-POINT, also in the English pages of Server Express 5.1 WrapPack 2 and Net Express 5.1 WrapPack
    /// 1) makes COMP-1 and COMP-2 IEEE whatever MAINFRAME_FLOATING_POINT says (HCOMCMFLTPS002, HCOMCMFLTPS007), and its
    /// "$SET: Initial" keeps it before the first program; NONATIVE-FLOATING-POINT sets it back.
    #[test]
    fn host_arithmetic_and_native_floating_point_hrcdrhcdir8c_hrcdrhcdirbd() {
        use crate::SizeErrors;
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert!(!plain.native_floats);
        assert_eq!(plain.rules.run.decimal_size_errors, Some(SizeErrors::Undefined));
        assert_eq!(plain.rules.run.binary_size_errors, Some(SizeErrors::Undefined));
        assert_eq!(plain.rules.run.bytes_size_errors, Some(SizeErrors::Undefined));
        let file = |text: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            s.apply_to_file(&Line::Set(text.into()));
            s
        };
        let outside = |text: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(s.apply(&Line::Set(text.into()), Place::Outside), [""; 0]);
            s
        };
        assert_eq!(file("HOSTARITHMETIC").rules.run.decimal_size_errors, Some(SizeErrors::HostArithmetic));
        assert_eq!(outside("HOSTARITHMETIC").rules.run.decimal_size_errors, Some(SizeErrors::HostArithmetic));
        assert!(file("HOSTARITHMETIC NOHOSTARITHMETIC").does_same(&plain));
        assert!(file("NOHOSTARITHMETIC").does_same(&plain));
        // Anywhere in the source: taken by apply_to_file for all of it, so that in its place it changes nothing.
        for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
            for text in ["HOSTARITHMETIC", "NOHOSTARITHMETIC"] {
                let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
                assert_eq!(s.apply(&Line::Set(text.into()), place), [""; 0], "{text} {place:?}");
                assert!(s.does_same(&plain), "{text} {place:?}");
            }
        }
        assert_eq!(set(Dialect::MicroFocus, "TRUNC").rules.run.binary_size_errors, Some(SizeErrors::Cut));
        assert_eq!(set(Dialect::MicroFocus, "TRUNC TRUNC\"ANSI\"").rules.run.binary_size_errors, Some(SizeErrors::Undefined));
        assert!(set(Dialect::MicroFocus, "TRUNC TRUNC\"ANSI\"").does_same(&plain));
        assert_eq!(set(Dialect::MicroFocus, "NOTRUNC").rules.run.bytes_size_errors, Some(SizeErrors::Undefined));
        assert!(set(Dialect::MicroFocus, "NATIVE-FLOATING-POINT").native_floats);
        assert!(set(Dialect::MicroFocus, "NATIVEFLOATINGPOINT").native_floats);
        assert!(!set(Dialect::MicroFocus, "NATIVE-FLOATING-POINT NONATIVE-FLOATING-POINT").native_floats);
        assert!(!set(Dialect::MicroFocus, "NONATIVE-FLOATING-POINT").native_floats);
        let late = refusals(Dialect::MicroFocus, Line::Set("NATIVE-FLOATING-POINT".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option NATIVE-FLOATING-POINT, which is not before the first line of COBOL code (HRCDRHCDIRBD: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)"]);
        assert_eq!(
            refusals(Dialect::MicroFocus, Line::Set("NATIVE-FLOATING-POINT\"1\"".into()), Place::BeforeAll),
            ["not supported: the option NATIVE-FLOATING-POINT\"1\""]
        );
    }

    /// A dialect is taken only when every directive of its page is (HRCDRHCDIR2P): these are all the
    /// directives which keep each refused, set one after the other as the page has them (HRCDRHCDIRB0 to BC,
    /// GUID-890698BF for DOSVS; cyadir of Server Express 2.0 for SAA1 and SAA2). Why each is refused is in
    /// docs/dialects/compatibility/README.md. ACU, ANS85 and MF have none.
    #[test]
    fn micro_focus_dialects_and_what_keeps_them_refused() {
        let mainframe = ["COBFSTATCONV", "HOSTFD", "INDD\"SYSIN 80 R\"", "OUTDD\"SYSOUT 121 R\""];
        let osvs = ["NOANS85", "COBFSTATCONV", "HOSTFD", "INDD\"SYSIN 80 R\"", "ODOOSVS", "OUTDD\"SYSOUT 121 R\""];
        let vsc2 = ["NOANS85", "COBFSTATCONV", "HOSTFD", "INDD\"SYSIN 80 R\"", "OUTDD\"SYSOUT 121 R\""];
        let mvs = ["COBFSTATCONV", "FLAGAS\"S\"", "NOFLAGSTD", "HOSTFD", "INDD\"SYSIN 80 R\"", "OUTDD\"SYSOUT 121 R\"", "PERFORMTYPE\"MVS\""];
        // SWITCHTYPE"2", which BS2000-OFFLOAD sets, is taken since T0216 (HRCDRHCDIR6V).
        let bs2000 = |switches: Option<&'static str>| [&["NOANS85", "BS2000", "FLAGAS\"S\"", "NOFLAGSTD", "ISO2002"][..], switches.as_slice()].concat();
        let saa = ["NOCOBOLDIR", "COMS85", "FLAGCD\"W\"", "NESTCALL", "ODOOSVS"];
        let wanted: &[(&str, Vec<&str>)] = &[
            ("ANS85", vec![]),
            ("BS2000-OFFLOAD", bs2000(None)),
            ("ISO2002", vec!["NOANS85", "ISO2002"]),
            ("MF", vec![]),
            ("ACU", vec![]),
            ("OSVS", osvs.to_vec()),
            ("DOSVS", osvs.to_vec()),
            ("VSC21", vsc2.to_vec()),
            ("VSC22", vsc2.to_vec()),
            ("VSC23", mainframe.to_vec()),
            ("VSC24", mainframe.to_vec()),
            ("COBOL370", mainframe.to_vec()),
            ("COBOL371", mainframe.to_vec()),
            ("COBOL372", mainframe.to_vec()),
            ("ENTCOBOL", mainframe.to_vec()),
            ("MVS", mvs.to_vec()),
            ("OS390", mainframe.to_vec()),
            ("BS2000", bs2000(Some("SWITCHTYPE\"3\""))),
            ("SAA1", [&["NOANS85"][..], &saa].concat()),
            ("SAA2", saa.to_vec()),
            ("RM", RM_REFUSED_ITEMS.to_vec()),
        ];
        assert_eq!(wanted.iter().map(|(d, _)| *d).collect::<Vec<_>>(), MF_DIALECTS.iter().map(|(d, _)| *d).collect::<Vec<_>>());
        for ((dialect, directives), (_, refused)) in MF_DIALECTS.iter().zip(wanted) {
            let (mut parts, mut part, mut quoted) = (Vec::new(), String::new(), false);
            for c in directives.chars() {
                quoted ^= c == '"';
                if c.is_whitespace() && !quoted {
                    parts.extend((!part.is_empty()).then(|| std::mem::take(&mut part)));
                } else {
                    part.push(c);
                }
            }
            parts.extend((!part.is_empty()).then_some(part));
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            let found: Vec<String> = parts.into_iter().filter(|p| !s.apply(&Line::Set(p.clone()), Place::BeforeAll).is_empty()).collect();
            assert_eq!(found, *refused, "{dialect}");
            let all = refusals(Dialect::MicroFocus, Line::Set(format!("DIALECT\"{dialect}\"")), Place::BeforeAll);
            assert_eq!(all.is_empty(), refused.is_empty(), "{dialect}: {all:?}");
        }
    }

    /// DEFAULTCALLS (HRCDRHCDIR2M) by the bits of the call convention (HHMXCHMIXL19, rmz1742952253454): each bit alone and
    /// with 1024, what is no number of 16 bits, and 1024 before level 16, where the bit is reserved (prenvi of Server
    /// Express 2.0).
    #[test]
    fn default_calls_hrcdrhcdir2m_hhmxchmixl19() {
        let applied = |syntax: &str, line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let errors = s.apply(&Line::Set(line.into()), Place::Outside);
            (errors, s.default_returning_first)
        };
        let fine = |first: Option<bool>| (Vec::<String>::new(), first);
        for syntax in ["MF", "MF:VC-2.1", "MF:VC-2.3-U1", "MF:LEVEL-16", "MF:LEVEL-19", "MF:VC-12.0"] {
            assert_eq!(applied(syntax, "DEFAULTCALLS\"1024\""), fine(Some(true)), "{syntax}");
            assert_eq!(applied(syntax, "DEFAULTCALLS(1024)"), fine(Some(true)), "{syntax}");
        }
        assert_eq!(applied("MF", "NOTRUNC"), fine(Some(false)));
        assert_eq!(applied("MF", "DEFAULTCALLS"), fine(None));
        assert_eq!(applied("MF", "DEFAULTCALLS\"1024\" DEFAULTCALLS\"0\""), fine(Some(false)));
        assert_eq!(applied("MF", "DEFAULTCALLS\"1024\" NODEFAULTCALLS"), fine(Some(false)));
        let refused = |syntax: &str, value: &str, why: &str| {
            let (errors, first) = applied(syntax, &format!("DEFAULTCALLS\"{value}\""));
            assert_eq!((errors, first), (vec![format!("not supported: the option DEFAULTCALLS\"{value}\", {why}")], Some(false)), "{syntax}");
        };
        for bit in (0..16).filter(|b| *b != 10) {
            let why = if [4, 5, 7, 11, 12, 13, 14, 15].contains(&bit) { CALL_CONVENTION_RESERVED } else { CALL_CONVENTION_NOT_DONE };
            refused("MF", &(1u32 << bit).to_string(), why);
            refused("MF", &((1u32 << bit) + 1024).to_string(), why);
        }
        refused("MF", "65535", CALL_CONVENTION_RESERVED);
        refused("MF", "65536", CALL_CONVENTION_NUMBER);
        refused("MF", "RM", CALL_CONVENTION_NUMBER);
        for syntax in ["MF:SX-2.0", "MF:OC-4.1", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
            refused(syntax, "1024", CALL_CONVENTION_1024_CAME_WITH_2_1);
            assert_eq!(applied(syntax, "DEFAULTCALLS\"0\""), fine(Some(false)), "{syntax}");
        }
    }

    /// The directives of the list of DIALECT"RM" which are refused each by itself (GUID-FFB75D4D of 3.0 to 11.0,
    /// byc1742952256386 of 12.0): FILETYPE"21" (HRCDRHCDIR37). COMP"UNPACKED" of the list is taken since T0603
    /// from 2.3 Update 2 on (zms1742952256573, ldo1742952238637), ASSIGN-PRINTER"" since T0604
    /// (HRCDRHCDIR1E), and DEFAULTCALLS"1024" since T0595 (HRCDRHCDIR2M): the rest of the list below has them.
    const RM_REFUSED_ITEMS: [&str; 1] = ["FILETYPE\"21\""];

    /// DIALECT"RM" refused by the first of [`RM_REFUSED_ITEMS`], with its page.
    const RM_BY_FILETYPE: &str = "not supported: the option DIALECT\"RM\", as it sets FILETYPE\"21\": not supported: the option FILETYPE\"21\", as files are not written in other formats than the default here (HRCDRHCDIR37)";

    /// DIALECT"RM" in 2.3 Update 1, refused by COMP"UNPACKED", which is before them in the list and came with 2.3 Update 2.
    const RM_BY_UNPACKED: &str = "not supported: the option DIALECT\"RM\", as it sets COMP\"UNPACKED\": not supported: the option COMP\"UNPACKED\", which came with Visual COBOL and Enterprise Developer 2.3 Update 2";

    /// DIALECT"RM" by version (T0594; docs/evidence/micro-focus.md#mf-dialect-rm-bs2000): none before Enterprise Developer
    /// and Visual COBOL 2.3 Update 1, nor in Server Express and Net Express (HRCDRHCDIR2P of 2.1 to 2.3; cyadir and rhcdir2p);
    /// 26 directives with ALIGN"4" and without NOFASTINIT in 2.3 Update 1 and 2 (GUID-FFB75D4D of ED 2.3 Update 1), 27 with
    /// ALIGN"4 FIXED" and NOFASTINIT from 3.0 on (GUID-FFB75D4D of 3.0 to 11.0, byc1742952256386 of 12.0). The dialect stays
    /// refused by the directives of its list which are refused; RM"ANSI" set by it does not set what RM"ANSI" given directly
    /// sets (HRCDRHCDIR5R, GUID-FFB75D4D).
    #[test]
    fn micro_focus_dialect_rm_by_version() {
        let rules = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let applied = |syntax: &str, line: &str, place: Place| Settings::new(rules(syntax)).apply(&Line::Set(line.into()), place);
        let before = format!("not supported: the option DIALECT\"RM\", {RM_CAME_WITH_2_3_UPDATE_1}");
        for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-11", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:NE-5.1", "MF:LEVEL-15"] {
            for place in [Place::BeforeAll, Place::Outside] {
                assert_eq!(applied(syntax, "DIALECT\"RM\"", place), [before.clone()], "{syntax} {place:?}");
            }
            assert_eq!(applied(syntax, "DIALECT\"rm\"", Place::BeforeAll), [before.replace("\"RM\"", "\"rm\"")], "{syntax}");
        }
        // Up to level 10 there is no DIALECT at all.
        for syntax in ["MF:LEVEL-10", "MF:OC-4.1"] {
            assert_eq!(applied(syntax, "DIALECT\"RM\"", Place::BeforeAll), [format!("not supported: the option DIALECT\"RM\", {DIALECT_CAME_WITH_LEVEL_11}")], "{syntax}");
        }
        let list = |syntax: &str| -> Vec<String> { settings(micro_focus_dialect_of("RM", &rules(syntax)).unwrap()).unwrap().into_iter().map(|s| s.text).collect() };
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
            let all = list(syntax);
            assert_eq!((all.len(), all[0].as_str()), (26, "ALIGN\"4\""), "{syntax}: {all:?}");
            assert!(!all.iter().any(|i| i.contains("FASTINIT")), "{syntax}: {all:?}");
            assert_eq!(all[1..], list("MF")[1..].iter().filter(|i| *i != "NOFASTINIT").cloned().collect::<Vec<_>>()[..], "{syntax}");
        }
        for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:LEVEL-20", "MF:VC-6.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
            let all = list(syntax);
            assert_eq!((all.len(), all[0].as_str(), all[11].as_str()), (27, "ALIGN\"4 FIXED\"", "NOFASTINIT"), "{syntax}: {all:?}");
            assert!(all.contains(&"RM\"ANSI\"".to_string()) && all.contains(&"DEFAULTCALLS\"1024\"".to_string()), "{syntax}");
        }
        // From 2.3 Update 1 on it is refused by the first directive of its list which is refused.
        for place in [Place::BeforeAll, Place::Outside] {
            for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
                assert_eq!(applied(syntax, "DIALECT\"RM\"", place), [RM_BY_FILETYPE], "{syntax} {place:?}");
            }
            let all = applied("MF:VC-2.3-U1", "DIALECT\"RM\"", place);
            assert!(all.len() == 1 && all[0].starts_with(RM_BY_UNPACKED), "{place:?}: {all:?}");
        }
        // A refused dialect changes nothing.
        let mut s = Settings::new(rules("MF"));
        s.apply(&Line::Set("DIALECT\"RM\"".into()), Place::BeforeAll);
        assert_eq!(s, Settings::new(rules("MF")));
        // The rest of the list is taken, and RM"ANSI" in it is only itself: not COMP-6"1", OLDINDEX, ALIGN"2 FIXED" and
        // the rest which RM"ANSI" given directly sets (HRCDRHCDIR5R). The index items keep their size (NOOLDINDEX), and
        // DISPLAY"CRT" of the list, which RM"ANSI" does not set, stays.
        let dialect_without = |syntax: &str, left_out: &[&str]| -> &'static str {
            let rest: Vec<String> = list(syntax).into_iter().filter(|i| !left_out.contains(&i.as_str())).collect();
            Box::leak(rest.join(" ").into_boxed_str())
        };
        // In 2.3 Update 1 COMP"UNPACKED" of the list is refused as well: COMP has no parameter there (HRCDRHCDIR1Z).
        let mut s = Settings::new(rules("MF:VC-2.3-U1"));
        let dialect = settings("DIALECT\"RM\"").unwrap().remove(0);
        let without = Effect::Dialect("RM", dialect_without("MF:VC-2.3-U1", &RM_REFUSED_ITEMS));
        let why = s.take(&dialect, without, Family::MicroFocus, Place::BeforeAll).unwrap_err();
        assert!(why.starts_with("not supported: the option DIALECT\"RM\", as it sets COMP\"UNPACKED\": not supported: the option COMP\"UNPACKED\", which came with Visual COBOL and Enterprise Developer 2.3 Update 2"), "{why}");
        for syntax in ["MF:VC-2.3-U2", "MF"] {
            let rest = dialect_without(syntax, &RM_REFUSED_ITEMS);
            let mut s = Settings::new(rules(syntax));
            let dialect = settings("DIALECT\"RM\"").unwrap().remove(0);
            assert_eq!(s.take(&dialect, Effect::Dialect("RM", rest), Family::MicroFocus, Place::BeforeAll), Ok(()), "{syntax}");
            let plain = Settings::new(rules(syntax));
            let mut ansi = Settings::new(rules(syntax));
            assert_eq!(ansi.apply(&Line::Set("RM\"ANSI\"".into()), Place::BeforeAll), [""; 0], "{syntax}");
            assert_eq!((s.rm, s.displays_on_crt, s.sequential_lines, s.mf_dialect), (Some(true), true, false, "RM"), "{syntax}");
            // DEFAULTCALLS"1024" of the list (HRCDRHCDIR2M, T0595).
            assert_eq!((s.default_returning_first, plain.default_returning_first), (Some(true), Some(false)), "{syntax}");
            // "DIALECT"RM" sets ASSIGN-PRINTER"" immediately" (HRCDRHCDIR1E; sej1742953123279).
            assert!(s.names_printer_files && !plain.names_printer_files && s.print_extension.is_none(), "{syntax}");
            assert_eq!(s.rules.storage.index, plain.rules.storage.index, "{syntax}");
            // COMP"UNPACKED" of the list (T0603), with COMP2"DECIMAL" of it, which COMP-2 items keep apart.
            assert_eq!((s.rules.storage.comp, s.rules.storage.comp_2), (Some(crate::Comp::Unpacked), Some(crate::Comp2::Decimal)), "{syntax}");
            assert_ne!(s.rules.storage.index, ansi.rules.storage.index, "{syntax}");
            // IBMCOMP of the list sets only words as those of RM/COBOL (GUID-FFB75D4D, byc1742952256386): BINARY (n) is not
            // raised and SYNCHRONIZED is that of RM/COBOL (sjz1742952238557). The rule file with which programs are tested
            // has the same.
            let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/cobaltite-cli/tests/compile/rules/dialect-rm-storage-mf.toml");
            let tested = Rules::load(&[file.to_string()], std::path::Path::new("")).unwrap().storage;
            let words = |s: &crate::Storage| {
                let binaries = [&s.signed_binary, &s.unsigned_binary, &s.signed_native, &s.unsigned_native].map(Clone::clone);
                (binaries, s.given_binary_bytes, s.sync.clone())
            };
            assert_eq!(words(&s.rules.storage), words(&tested), "{syntax}");
            assert_eq!((tested.given_binary_bytes, tested.sync.boundaries), (Some(crate::GivenBytes::Exact), Some(crate::Boundaries::Even)));
            assert_eq!([4, 5, 9, 10, 18, 19, 30, 31].map(|n| tested.signed_binary.as_ref().unwrap().get(n)), [Some(2), Some(4), Some(4), Some(8), Some(8), Some(16), Some(16), None]);
            // IBMCOMP and NOIBMCOMP given afterwards are those of any other program (HRCDRHCDIR3M, HRLHLHPDF40Q), and how
            // MFSYNC goes with the even bytes no page tells (HRCDRHCDIR83).
            for (after, expected) in [
                ("IBMCOMP", (Some(crate::GivenBytes::NextWord), Some(crate::Boundaries::ByUsage))),
                ("NOIBMCOMP", (Some(crate::GivenBytes::Exact), Some(crate::Boundaries::ByUsage))),
                ("MFSYNC", (Some(crate::GivenBytes::Exact), None)),
            ] {
                let mut s = s.clone();
                assert_eq!(s.apply(&Line::Set(after.into()), Place::BeforeAll), [""; 0], "{syntax} {after}");
                assert_eq!((s.rules.storage.given_binary_bytes, s.rules.storage.sync.boundaries), expected, "{syntax} {after}");
            }
        }
    }

    #[test]
    fn micro_focus_ans85_directives() {
        let set = |text: &str| set(Dialect::MicroFocus, text);
        let refused = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        assert!(set("ZEROLENGTHFALSE").zero_length_false && !set("ZERO-LENGTH-FALSE NOZEROLENGTHFALSE").zero_length_false);
        assert_eq!(set("TRUNCCALLNAME\"8\"").call_names_cut, Some(8));
        assert_eq!(set("TRUNCCALLNAME\"8\" NOTRUNCCALLNAME").call_names_cut, None);
        assert_eq!(refused("TRUNCCALLNAME\"0\""), ["not supported: the option TRUNCCALLNAME\"0\", as its value is a length of at least 1 (HRCDRHCDIR99)"]);
        assert!(set("DPC-IN-SUBSCRIPT").comma_in_subscripts && !set("DPCINSUBSCRIPT NODPCINSUBSCRIPT").comma_in_subscripts);
        assert!(set("NOMF").no_mf && !set("NOMF MF").no_mf);
        assert!(set("FOLD-CALL-NAME\"UPPER\"").folds_call_names);
        assert!(set("FOLDCALLNAME\"LOWER\"").folds_to_lower && !set("FOLDCALLNAME\"LOWER\" FOLDCALLNAME\"UPPER\"").folds_to_lower);
        // With CASE the names keep their case, and how FOLD-CALL-NAME changes that is not known.
        let both = format!("not supported: the option CASE, {}", point("UDI005", "as FOLD-CALL-NAME is not known with CASE"));
        assert_eq!(refused("FOLDCALLNAME\"UPPER\" CASE"), [both.clone()]);
        assert_eq!(refused("CASE FOLDCALLNAME\"UPPER\""), [both.replace("option CASE", "option FOLDCALLNAME\"UPPER\"")]);
        // These can be between programs (their pages: "$SET" is "任意").
        let anywhere = refusals(Dialect::MicroFocus, Line::Set("ZERO-LENGTH-FALSE NOMFCOMMENT MFCOMMENT".into()), Place::BetweenPrograms);
        assert_eq!(anywhere, [""; 0]);
        let late = refusals(Dialect::MicroFocus, Line::Set("TRUNCCALLNAME\"8\"".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option TRUNCCALLNAME\"8\", which is not before the first line of COBOL code (HRCDRHCDIR99: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)"]);
    }

    #[test]
    fn places() {
        let late = |text: &str, place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(late("NOTRUNC", Place::BetweenPrograms), ["not supported: the option NOTRUNC, which is not before the first line of COBOL code (HRCDRHCDIR73: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)"]);
        assert_eq!(late("APOST", Place::BetweenPrograms), [""; 0]);
        assert_eq!(late("APOST", Place::InProgram), ["not supported: the option APOST, which is not before a program"]);
        let late = refusals(Dialect::Ibm, Line::Process("DEFINE(A)".into()), Place::BetweenPrograms);
        assert_eq!(late, ["not supported: the option DEFINE(A), which is not before the first program"]);
        // For the ASSIGN clauses after it.
        let mut s = Settings::new(Rules::of(Dialect::GnuCobol));
        assert_eq!(s.apply(&Line::Set("ASSIGN\"EXTERNAL\"".into()), Place::InProgram), [""; 0]);
        assert_eq!((s.rules.assign_to_items, s.rules.assign_defines_items), (Some(false), Some(false)));
    }

    #[test]
    fn gnucobol_options() {
        let s = set(Dialect::GnuCobol, "ASSIGN\"EXTERNAL\" TRUNC FOO");
        assert_eq!((s.rules.assign_to_items, s.rules.run.assigns_to_items), (Some(false), Some(false)));
        assert_eq!(set(Dialect::GnuCobol, "ODO-SLIDE").rules.storage.after_variable_table, Some(AfterTable::MovesAsGnuCobol));
        assert_eq!(set(Dialect::GnuCobol, "NOODOSLIDE NOTRUNC IBMCOMP").rules, Rules::of(Dialect::GnuCobol));
        with(Dialect::GnuCobol, Line::Process("TRUNC(BIN)".into()));
        with(Dialect::GnuCobol, Line::Other("PROPAGATE".into()));
        let all = refusals(Dialect::GnuCobol, Line::Set("COMP1\"XYZ\" ASSIGN\"IBM\" REMOVE\"A\"".into()), Place::BeforeAll);
        assert_eq!(all.len(), 3);
        // COMP1 counts for the whole file, so apply leaves it to apply_to_file.
        let line = Line::Set("COMP1\"BINARY\" ODOSLIDE".into());
        let mut s = Settings::new(Rules::of(Dialect::GnuCobol));
        assert_eq!(s.apply(&line, Place::BeforeAll), [""; 0]);
        assert_eq!(s.rules.storage.comp_1, None);
        s.apply_to_file(&line);
        assert_eq!(s.rules.storage.comp_1, Some(Comp1::BinaryShort));
        assert_eq!(s.rules.storage.after_variable_table, Some(AfterTable::MovesAsGnuCobol));
        s.apply_to_file(&Line::Set("COMP1\"FLOAT\"".into()));
        assert_eq!(s.rules.storage.comp_1, Some(Comp1::Float));
        // The parser does what changes the reserved words.
        let words = refusals(Dialect::GnuCobol, Line::Set("ADDSYN \"DISPLAY\" = \"FOO\" ADDRSV \"HELLO\"".into()), Place::BeforeAll);
        assert_eq!(words, [""; 0]);
        // There is nothing to tell for the others.
        assert_eq!(refusals(Dialect::Fujitsu, Line::Set("FOO".into()), Place::InProgram), [""; 0]);
    }

    /// Measured with cobc 3.2: CALLFH alone and CALLFH"EXTFH" give the code of no CALLFH; another name, also
    /// "extfh", is a handler which each file statement calls ("-fcallfh=name" in the GnuCOBOL 3.2 manual tells
    /// no more). Any REMOVE aborts cobc.
    #[test]
    fn gnucobol_callfh_and_remove() {
        let set = |text: &str| refusals(Dialect::GnuCobol, Line::Set(text.into()), Place::BeforeAll);
        for same in ["CALLFH", "CALLFH\"EXTFH\"", "CALLFH(EXTFH)", "CALL-FH \"EXTFH\"", "NOCALLFH"] {
            assert_eq!(set(same), [""; 0], "{same}");
        }
        for handler in ["CALLFH\"MYFH\"", "CALLFH\"extfh\"", "CALLFH(ExtFH)"] {
            let all = set(handler);
            assert!(all.len() == 1 && all[0].ends_with(GNUCOBOL_CALLFH), "{handler}: {all:?}");
        }
        for remove in ["REMOVE\"TITLE\"", "REMOVE (ZZZQ)"] {
            let all = set(remove);
            assert!(all.len() == 1 && all[0].ends_with(GNUCOBOL_REMOVE), "{remove}: {all:?}");
        }
    }

    /// ODOOSVS is refused, and so are the dialects which set it; NOODOOSVS changes nothing.
    #[test]
    fn odo_of_os_vs() {
        let all = refusals(Dialect::MicroFocus, Line::Set("ODOOSVS".into()), Place::BeforeAll);
        assert_eq!(all, [format!("not supported: the option ODOOSVS, {}", point("UDI014", ODOOSVS))]);
        let all = refusals(Dialect::MicroFocus, Line::Set("ODOOSVS NOODOOSVS".into()), Place::BeforeAll);
        assert_eq!(all.len(), 1, "{all:?}");
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("NOODOOSVS".into()), Place::BeforeAll), [""; 0]);
    }

    /// The directives whose pages docs/dialects/compatibility/README.md cites: what each does here, or why it is refused.
    #[test]
    fn micro_focus_directive_pages() {
        let mf = |line: &str| refusals(Dialect::MicroFocus, Line::Set(line.into()), Place::BeforeAll);
        let set = |line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(s.apply(&Line::Set(line.into()), Place::BeforeAll), [""; 0], "{line}");
            s
        };
        let refused = |line: &str, why: &str| {
            let all = mf(line);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {line}")) && all[0].contains(why), "{line}: {all:?}");
        };
        // HRCDRHCDIR1E: ASSIGN-PRINTER with its empty value or the name of a file; its default changes nothing.
        refused("ASSIGN-PRINTER", "as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)");
        // The name keeps its case, and may have a path and an extension; the last of the forms counts.
        let file = |line: &str| {
            let s = set(line);
            (s.names_printer_files, s.printer_file)
        };
        for (line, name) in [
            ("ASSIGN-PRINTER\"Out.prt\"", "Out.prt"),
            ("ASSIGN-PRINTER(Out.prt)", "Out.prt"),
            ("assignprinter \"/var/spool/My File(1).prt\"", "/var/spool/My File(1).prt"),
            ("ASSIGN-PRINTER() ASSIGN-PRINTER\"b\"", "b"),
            ("ASSIGN-PRINTER\"a\" PRINT-EXT\"PRN\" ASSIGN-PRINTER\"b\"", "b"),
        ] {
            assert_eq!(file(line), (false, Some(name.to_string())), "{line}");
        }
        assert_eq!(file("ASSIGN-PRINTER\"a\" ASSIGN-PRINTER()"), (true, None));
        assert_eq!(file("ASSIGN-PRINTER\"a\" NOASSIGN-PRINTER"), (false, None));
        assert!(!set("NOASSIGN-PRINTER").names_printer_files && !set("ASSIGN-PRINTER() NOASSIGN-PRINTER").names_printer_files);
        assert!(set("ASSIGN-PRINTER()").names_printer_files && set("ASSIGN-PRINTER\"\"").names_printer_files && set("assignprinter ()").names_printer_files);
        // HRCDRHCDIR58: PRINT-EXT, whose value keeps its case; NOPRINT-EXT is the default.
        let extension = |line: &str| set(line).print_extension;
        assert_eq!((extension("PRINT-EXT\"Lst\"").as_deref(), extension("PRINT-EXT(PRN)").as_deref()), (Some("Lst"), Some("PRN")));
        assert_eq!((extension("PRINT-EXT\"Lst\" NOPRINT-EXT"), extension("NOPRINT-EXT")), (None, None));
        refused("ASSIGN-PRINTER(\"\")", "as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)");
        refused("ASSIGN-PRINTER(\" \")", "as a parameter in parentheses cannot have spaces (HHBUCHCOMP08");
        refused("ASSIGN-PRINTER\" \"", "as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)");
        for none in ["PRINT-EXT\"\"", "PRINT-EXT\" \"", "PRINT-EXT(\"\")"] {
            refused(none, "as its value is an extension (HRCDRHCDIR58)");
        }
        // Both pages: "$SET: Any", so also between programs and in one.
        for place in [Place::Outside, Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
            assert_eq!(s.apply(&Line::Set("ASSIGN-PRINTER() PRINT-EXT\"PRN\"".into()), place), [""; 0], "{place:?}");
            assert!(s.names_printer_files && s.print_extension.as_deref() == Some("PRN"), "{place:?}");
        }
        // The spelling by version: `()` in all, `""` from 2.3 Update 1 on (HRCDRHCDIR1E of 2.1 to 12.0; cyadir).
        let given = |syntax: &str, line: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            let all = s.apply(&Line::Set(line.into()), Place::BeforeAll);
            (all, s.names_printer_files)
        };
        for syntax in ["MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:NE-5.1", "MF:VC-2.1", "MF:VC-2.3"] {
            assert_eq!(given(syntax, "ASSIGN-PRINTER()"), (vec![], true), "{syntax}");
            let why = format!("not supported: the option ASSIGN-PRINTER\"\", {ASSIGN_PRINTER_QUOTES_CAME_WITH_2_3_UPDATE_1}");
            assert_eq!(given(syntax, "ASSIGN-PRINTER\"\""), (vec![why], false), "{syntax}");
        }
        for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
            for line in ["ASSIGN-PRINTER()", "ASSIGN-PRINTER\"\""] {
                assert_eq!(given(syntax, line), (vec![], true), "{syntax} {line}");
            }
        }
        // HRCDRHCDIR37: FILETYPE, of which only the default is taken; neither its "11", the mainframe
        // print files, nor ASSIGN-PRINTER (HRCDRHCDIR1E) tell which files FDCLEAR"3" clears.
        for other in ["FILETYPE\"11\"", "FILETYPE\"3\"", "FILETYPE\"21\""] {
            refused(other, "(HRCDRHCDIR37)");
        }
        assert_eq!(mf("FILETYPE\"0\""), [""; 0]);
        refused("FDCLEAR\"3\"", "which files are print files");
        // HRCDRHCDIR2O: DG has no parameter; what it changes (HRLHLHDDGI01) is not done here.
        refused("DG", "Data General Interactive COBOL 1.3");
        refused("DG\"1\"", "as it has no parameter (HRCDRHCDIR2O)");
        assert_eq!(mf("NODG"), [""; 0]);
        // HRCDRHCDIR64: SPZERO, not a default, and NOSPZERO; "$SET: Any", so also in a program and between programs,
        // where each statement after it has the setting (see `spzero_*` in micro_focus.rs of cobaltite-interp).
        assert!(set("SPZERO").spaces_zero && !set("SPZERO NOSPZERO").spaces_zero && !set("NOSPZERO").spaces_zero);
        assert!(!Settings::new(Rules::of(Dialect::MicroFocus)).spaces_zero);
        for place in [Place::InProgram, Place::BetweenPrograms] {
            for line in ["SPZERO", "NOSPZERO", "SPZERO NOSPZERO"] {
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(line.into()), place), [""; 0], "{line} {place:?}");
            }
        }
        // cgrmsc of Server Express 4.0 SP2: RM does not set SPZERO (DG/UX changes.html: that setting "has been
        // overridden"); every DIALECT sets NOSPZERO (HRCDRHCDIRB0 to BC, GUID-890698BF).
        assert!(!set("RM").spaces_zero && !set("RM\"ANSI\"").spaces_zero && set("SPZERO RM").spaces_zero);
        assert!(!set("SPZERO DIALECT\"MF\"").spaces_zero);
        // HRCDRHCDIR73: the page of TRUNC has neither ACU nor CHECKDIV"ILZERO", which only the notes and the page (Z6vC1BSsRIsd7rmAXRBZ4A) of
        // 12.0 tell; TRUNC"ACU" is what DIALECT"ACU" sets (GUID-04C1CFF2).
        let acu = set("TRUNC\"ACU\"");
        assert_eq!(acu.rules.run.cuts_comp_5_moves, Some(true));
        refused("CHECKDIV\"ILZERO\"", "for JVM COBOL only (Z6vC1BSsRIsd7rmAXRBZ4A)");
        refused("TRUNC\"XYZ\"", "");
        // HRCDRHCDIR7E: XOPEN, at its levels 3 and 4 and without one, sets RTNCODE-SIZE"4" at once.
        for line in ["XOPEN", "XOPEN\"3\"", "XOPEN\"4\"", "RTNCODE-SIZE\"2\" XOPEN"] {
            assert_eq!(set(line).rules.run.return_code, Some(crate::ReturnCode::Integer9), "{line}");
        }
        assert_eq!(set("XOPEN RTNCODE-SIZE\"2\"").rules.run.return_code, Some(crate::ReturnCode::Binary4));
        assert_eq!(set("NOXOPEN").rules.run.return_code, Settings::new(Rules::of(Dialect::MicroFocus)).rules.run.return_code);
        refused("XOPEN\"5\"", "as its level is 3 or 4 (HRCDRHCDIR7E)");
        // HRCDRHCDIR8B: the byte order of national items, which are refused for Micro Focus.
        assert_eq!(mf("UNICODE\"PORTABLE\" UNICODE\"NATIVE\""), [""; 0]);
        refused("UNICODE\"UTF8\"", "");
        // HRCDRHCDIR6V: SWITCH-TYPE"1", the default, gives each program its own switches; with "2" all share them (T0216).
        assert!(set("SWITCH-TYPE\"1\"").own_switches && !Settings::new(Rules::of(Dialect::Ibm)).own_switches);
        let iso = set("SWITCH-TYPE\"2\"");
        assert!(iso.iso_switches && !iso.own_switches);
        assert!(set("SWITCH-TYPE\"2\" SWITCH-TYPE\"1\"").own_switches && !set("SWITCH-TYPE\"2\" SWITCH-TYPE\"1\"").iso_switches);
        // The NO forms (HRCDRHCDIR16, 1L, 3U, 5B, 5C, 5Q, 6Y): on by default, off by their NO forms.
        let flags = set("NOALTER NOBWZSTAR NOIOCONV NOQUAL NOQUALPROC NOTERMPAGE").flags;
        assert!(!flags.alter && !flags.bwz_star && !flags.io_conv && !flags.qual && !flags.qual_proc && !flags.term_page && flags.rewrite_ls);
        assert_eq!(set("NOALTER ALTER").flags, Flags::default());
        let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(s.apply(&Line::Set("NOREWRITE-LS".into()), Place::Outside), [""; 0]);
        assert!(!s.flags.rewrite_ls);
        refused("NOREWRITE-LS", "as its page does not let it be in $SET (HRCDRHCDIR5Q)");
        refused("NOCOBOLDIR", "as its page does not let it be in $SET (HRCDRHCDIR1Y)");
        for (line, why) in [
            ("NOCANCEL", "reserved for the internal use of Micro Focus, in source code which Micro Focus provides (HRCDRHCDIRCF)"),
            ("NOCSI", "(HRCDRHCDIR2A, 32, 8P)"),
            ("NOFASTSORT", "(HRCDRHCDIR2A, 32, 8P)"),
            ("NOFCD3", "(HRCDRHCDIR2A, 32, 8P)"),
        ] {
            refused(line, why);
        }
        // HRCDRHCDIR1Q, 26: what these NO forms do is done here already; 2N is below.
        set("NOCANCELLBR NODETECT-LOCK NOCONVSPACE");
        // HRCDRHCDIR8Q: FLAGMIG gives warnings only.
        assert_eq!(mf("FLAGMIG NOFLAGMIG"), [""; 0]);
        // HRCDRHCDIR94: PROGID-COMMENT, a comment entry after the program name, which the grammar does.
        assert_eq!(mf("PROGID-COMMENT NOPROGID-COMMENT"), [""; 0]);
        refused("PROGID-COMMENT\"1\"", "");
    }

    /// The values which the audits of the directives of Micro Focus (T0198, T0199) found refused for no reason that
    /// holds, and the reasons which named no page (T0204).
    #[test]
    fn micro_focus_directives_of_the_audits_t0204() {
        let mf = |text: &str| refusals(Dialect::MicroFocus, Line::Set(text.into()), Place::BeforeAll);
        let not = |text: &str, why: &str| vec![format!("not supported: the option {text}, {why}")];
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        // GUID-757FB533: INITIAL"1" is the default; with INIT-BY-TYPE it is an error of the syntax checker, in either order.
        assert!(set(Dialect::MicroFocus, "INITIAL\"1\"").initial_given);
        let pair = "with INIT-BY-TYPE, as its page makes the two together an error (GUID-757FB533)";
        assert_eq!(mf("INIT-BY-TYPE INITIAL\"1\""), not("INITIAL\"1\"", pair));
        let pair = "with INITIAL, as the page of INITIAL makes the two together an error (GUID-757FB533)";
        assert_eq!(mf("INITIAL\"1\" INIT-BY-TYPE"), not("INIT-BY-TYPE", pair));
        assert_eq!(mf("INITIAL"), ["not supported: the option INITIAL"]);
        // HRCDRHCDIR6Q: SSRANGE"3" lets a reference modification have the length 0 at run time, as SSRANGE(ZLEN).
        assert!(set(Dialect::MicroFocus, "SSRANGE\"3\"").allows_empty_parts);
        for other in ["SSRANGE", "SSRANGE\"1\"", "SSRANGE\"2\"", "NOSSRANGE", "SSRANGE\"3\" SSRANGE\"2\"", "SSRANGE\"3\" NOSSRANGE"] {
            assert!(!set(Dialect::MicroFocus, other).allows_empty_parts, "{other}");
        }
        // HRCDRHCDIR1Z: COMP"DISPLAY", and COMP"BINARY", the default, which gives COMP back.
        assert_eq!(set(Dialect::MicroFocus, "COMP\"DISPLAY\"").rules.storage.comp, Some(crate::Comp::Display));
        assert_eq!(set(Dialect::MicroFocus, "COMP\"DISPLAY\" COMP\"BINARY\"").rules.storage.comp, Some(crate::Comp::Binary));
        assert!(set(Dialect::MicroFocus, "COMP\"BINARY\"").does_same(&plain));
        // COMP"PACKED" (T0205): signed COMP items are COMP-3, unsigned ones are refused by cobaltite-semantics.
        assert_eq!(set(Dialect::MicroFocus, "COMP\"PACKED\"").rules.storage.comp, Some(crate::Comp::Packed));
        assert_eq!(set(Dialect::MicroFocus, "COMP\"PACKED\" COMP\"BINARY\"").rules.storage.comp, Some(crate::Comp::Binary));
        // COMP"UNPACKED" (T0603): COMP items have the bytes of RM/COBOL 12, a digit a byte and a sign byte
        // (zms1742952256573, ldo1742952238637, BKCGCGRMDF; RM/COBOL User's Guide 12, Appendix C); COMP"BINARY" gives
        // the binary item back. The bytes themselves: `comp_unpacked_*` in micro_focus_defaults.rs of cobaltite-interp.
        assert_eq!(mf("COMP\"UNPACKED\""), [""; 0]);
        assert_eq!(set(Dialect::MicroFocus, "COMP\"UNPACKED\"").rules.storage.comp, Some(crate::Comp::Unpacked));
        assert_eq!(set(Dialect::MicroFocus, "COMP\"UNPACKED\" COMP\"BINARY\"").rules.storage.comp, Some(crate::Comp::Binary));
        assert!(!set(Dialect::MicroFocus, "COMP COMP\"UNPACKED\"").comp_overflow_is_undefined());
        // HRCDRHCDIR47: LITVAL-SIZE up to 4, the default; not with addresses of 8 bytes (HRLHLHPDF804).
        assert_eq!(set(Dialect::MicroFocus, "LITVAL-SIZE\"2\"").literal_value_size, Some(2));
        assert_eq!(set(Dialect::MicroFocus, "LITVAL-SIZE\"2\" LITVAL-SIZE\"4\"").literal_value_size, Some(4));
        assert_eq!(set(Dialect::MicroFocus, "TERMPAGE").literal_value_size, None);
        // "$SET: 任意", but the settings of a program are those before it here.
        assert_eq!(refusals(Dialect::MicroFocus, Line::Set("LITVAL-SIZE\"1\"".into()), Place::BetweenPrograms), [""; 0]);
        let p64 = "with addresses of 8 bytes, as its page does not tell whether it or the system area of 8 bytes counts then (HRCDRHCDIR47, HRLHLHPDF804)";
        assert_eq!(mf("P64 LITVAL-SIZE\"3\""), not("LITVAL-SIZE\"3\"", &point("UDI038", p64)));
        assert_eq!(mf("P64 LITVAL-SIZE\"4\""), not("LITVAL-SIZE\"4\"", &point("UDI038", p64)));
        // HRCDRHCDIR2B: no symbol of PICTURE (the CURRENCY SIGN clause, UzGKIpm87v9hkZzljl_NVA), no code of the ANSI
        // code page. "92" is the backslash, the yen sign of Shift-JIS, which a cobol.dir of a user sets.
        assert_eq!(set(Dialect::MicroFocus, "CURRENCY-SIGN\"92\"").currency, Some('\\'));
        for symbol in ["57", "48", "65", "66", "67", "68", "69", "71", "76", "78", "80", "82", "83", "86", "88", "90", "122", "120", "43", "45", "44", "46", "42", "47", "59", "40", "41", "34", "61"] {
            let text = format!("CURRENCY-SIGN\"{symbol}\"");
            assert_eq!(mf(&text), not(&text, "as it is a symbol of PICTURE, which its page does not allow (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)"), "{symbol}");
        }
        // The same page: "no lower-case alphabetic characters" for some dialects; a lower-case symbol is taken as upper case.
        for lower in ["102", "104", "105", "106", "107", "109", "111", "113", "116", "117", "119", "121"] {
            let text = format!("CURRENCY-SIGN\"{lower}\"");
            let why = "as it is a lower-case letter, of which its page does not tell whether it is allowed (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)";
            assert_eq!(mf(&text), not(&text, &point("UDI015", why)), "{lower}");
        }
        for other in ["36", "92", "35", "64", "38", "70", "126"] {
            assert_eq!(mf(&format!("CURRENCY-SIGN\"{other}\"")), [""; 0], "{other}");
        }
        assert_eq!(mf("CURRENCY-SIGN\"163\""), not("CURRENCY-SIGN\"163\"", "as a code from 128 on is a character of the ANSI code page, which is not known here (HRCDRHCDIR2B)"));
        assert_eq!(mf("CURRENCY-SIGN\"32\""), not("CURRENCY-SIGN\"32\"", "as it is the space or a control character, not a character of a picture (HRCDRHCDIR2B)"));
        assert_eq!(mf("CURRENCY-SIGN\"X\""), ["not supported: the option CURRENCY-SIGN\"X\""]);
        // HRCDRHCDIR2H: DBCHECK and NODBCHECK are "Initial" (lEF4ca4sYyeWktZC6C4gow): before the first line of COBOL code.
        let late = "which is not before the first line of COBOL code (HRCDRHCDIR2H; Initial: lEF4ca4sYyeWktZC6C4gow)";
        for text in ["DBCHECK", "NODBCHECK"] {
            assert_eq!(mf(text), [""; 0], "{text}");
            for place in [Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(refusals(Dialect::MicroFocus, Line::Set(text.into()), place), not(text, late), "{text} {place:?}");
            }
        }
        // The tools of cyadir of Object COBOL 4.1: from outside the source only, up to level 12.
        let at_12 = |line: &str, place: Place| Settings::new(Rules::of(Dialect::MicroFocus).with_syntax("MF:LEVEL-12")).apply(&Line::Set(line.into()), place);
        for tool in ["ANALYZE", "NOANALYZE", "EANIM", "GANIM", "RNIM", "XNIM", "STRUCT", "EDITOR\"MF\"", "LOGICOPT"] {
            assert_eq!(at_12(tool, Place::Outside), [""; 0], "{tool}");
            assert_eq!(at_12(tool, Place::BeforeAll), not(tool, "in the source, as its page does not let it be in $SET (cyadir of Object COBOL 4.1)"), "{tool}");
        }
        for cics in ["CICSCPY", "CICSOPT", "NOCICSOPTIMIZE"] {
            assert!(at_12(cics, Place::Outside)[0].contains("BLL cells of CICS"), "{cics}");
        }
        // Reasons with their pages.
        for (text, why) in [
            ("BS2000", "(lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0, which leaves the rest to the manual of Siemens BS2000 COBOL) is not supported here (HRCDRHCDIR1K)"),
            ("SWITCH-TYPE\"3\"", "as it needs the add-on of BS2000 for the run-time system (HRCDRHCDIR6V)"),
            ("CHECKDIV\"ILZERO\"", "which the page of CHECKDIV of Visual COBOL 12.0 tells for JVM COBOL only (Z6vC1BSsRIsd7rmAXRBZ4A)"),
            ("DEFAULTBYTE\"255\"", "as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)"),
            ("TRUNCCALLNAME\"0\"", "as its value is a length of at least 1 (HRCDRHCDIR99)"),
            ("TRUNCCOPY\"7\"", "as its value is a number of characters from 8 to 255 (HRCDRHCDIR9A)"),
            ("COPYEXT\"a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,u,v,w,x,y,z\"", "as it lists up to 25 extensions of up to 10 characters (HRCDRHCDIR27)"),
        ] {
            let all = mf(text);
            assert!(all.len() == 1 && all[0].starts_with(&format!("not supported: the option {text}, ")) && all[0].ends_with(why), "{text}: {all:?}");
        }
    }

    /// Directives which are accepted, and whose undefined cases are refused when they happen (T0205).
    #[test]
    fn micro_focus_run_time_refusals_t0205() {
        use crate::DivisionByZero;
        let division = |text: &str| set(Dialect::MicroFocus, text).rules.run.division_by_zero;
        // Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0 (HRCDRHCDIR1U of 11.0): CHECKDIV, "ANSI" (the default) and "ISO2002"
        // go on "with an undefined result", NOCHECKDIV "the behavior is undefined"; the mainframe values give error 048,
        // ACOS the dividend.
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        assert_eq!(plain.rules.run.division_by_zero, Some(DivisionByZero::Undefined));
        for text in ["CHECKDIV", "CHECKDIV\"ANSI\"", "CHECKDIV\"ISO2002\"", "NOCHECKDIV", "CHECKDIV\"OSVS\" NOCHECKDIV"] {
            assert_eq!(division(text), Some(DivisionByZero::Undefined), "{text}");
        }
        for text in ["CHECKDIV\"COBOL370\"", "CHECKDIV\"ENTCOBOL\"", "CHECKDIV\"MVS\"", "CHECKDIV\"OS390\"", "CHECKDIV\"OSVS\"", "CHECKDIV\"VSC2\""] {
            assert_eq!(division(text), Some(DivisionByZero::Error), "{text}");
        }
        assert_eq!(division("CHECKDIV\"ACOS\""), Some(DivisionByZero::Dividend));
        // HRCDRHCDIR6W: SYMBSTART"1" (the default), "0" or another integer, "the number to use" (cyadir of Object
        // COBOL 4.1 the same); "$SET: 最初の行".
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert_eq!(plain.symbol_start, 1);
        assert_eq!((set(Dialect::MicroFocus, "SYMBSTART\"0\"").symbol_start, set(Dialect::MicroFocus, "SYMBSTART\"0\" SYMBSTART\"1\"").symbol_start), (0, 1));
        assert!(mf("SYMBSTART\"0\"", Place::InProgram)[0].starts_with("not supported: the option SYMBSTART\"0\", which is not before"));
        assert_eq!((set(Dialect::MicroFocus, "SYMBSTART\"2\"").symbol_start, set(Dialect::MicroFocus, "SYMBSTART\"255\"").symbol_start), (2, 255));
        assert_eq!(mf("SYMBSTART\"256\"", Place::BeforeAll), [format!("not supported: the option SYMBSTART\"256\", {SYMBSTART_ABOVE_255}")]);
        // HRCDRHCDIR51: PARAMCOUNTCHECK is the default; with NOPARAMCOUNTCHECK cobaltite-interp refuses a call with fewer
        // arguments and a main program with a LINKAGE SECTION when they happen.
        assert!(plain.checks_parameter_count);
        assert!(!set(Dialect::MicroFocus, "NOPARAMCOUNTCHECK").checks_parameter_count);
        assert!(set(Dialect::MicroFocus, "NOPARAMCOUNTCHECK PARAMCOUNTCHECK").checks_parameter_count);
        // HRCDRHCDIRC9: PRESERVECASE (the default) or NOPRESERVECASE, "$SET: どこでも可": also between programs.
        assert!(plain.preserves_case && !set(Dialect::MicroFocus, "NOPRESERVECASE").preserves_case);
        assert!(set(Dialect::MicroFocus, "NOPRESERVECASE PRESERVECASE").preserves_case);
        assert_eq!(mf("NOPRESERVECASE", Place::BetweenPrograms), [""; 0]);
        // HRCDRHCDIR47: LITVAL-SIZE in a program, which its page allows ("$SET: 任意"), is refused with the page, as the
        // settings of a program are those before it here; between programs it is taken (T0204 review).
        let late = "which is not before a program: its page lets it be in any $SET, but the settings of a program are those before it here (HRCDRHCDIR47)";
        assert_eq!(mf("LITVAL-SIZE\"2\"", Place::InProgram), [format!("not supported: the option LITVAL-SIZE\"2\", {late}")]);
        assert_eq!(mf("LITVAL-SIZE\"2\"", Place::BetweenPrograms), [""; 0]);
    }

    /// The run-time directives of Micro Focus of T0216, each taken with what its page defines, and refused where it
    /// happens for what the page leaves open (cobaltite-interp, cobaltite-runtime).
    #[test]
    fn micro_focus_run_time_directives_t0216() {
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        // HRCDRHCDIR1Z: NOCOMP is the default; COMP without a value counts while COMP items are binary ("COMP は無効" with
        // COMP"DISPLAY", "PACKED", "UNPACKED"); "$SET: 最初の行".
        assert!(!plain.comp_overflow_undefined && !plain.comp_overflow_is_undefined());
        assert!(set(Dialect::MicroFocus, "COMP").comp_overflow_is_undefined());
        assert!(set(Dialect::MicroFocus, "COMP COMP\"BINARY\"").comp_overflow_is_undefined());
        assert!(!set(Dialect::MicroFocus, "COMP NOCOMP").comp_overflow_undefined);
        assert!(!set(Dialect::MicroFocus, "COMP COMP\"PACKED\"").comp_overflow_is_undefined());
        assert!(!set(Dialect::MicroFocus, "COMP\"DISPLAY\" COMP").comp_overflow_is_undefined());
        assert!(mf("COMP", Place::InProgram)[0].starts_with("not supported: the option COMP, which is not before"));
        // HRCDRHCDIR3Z: KEYCHECK is the default; "$SET: 任意", so also between programs.
        assert!(plain.checks_keys && !set(Dialect::MicroFocus, "NOKEYCHECK").checks_keys);
        assert!(set(Dialect::MicroFocus, "NOKEYCHECK KEYCHECK").checks_keys);
        // HRCDRHCDIR1F and HRCDRHCDIR36: AUTOLOCK, and FILESHARE, which is AUTOLOCK and WRITELOCK, share the files.
        assert!(!plain.shares_files && !set(Dialect::MicroFocus, "WRITELOCK").shares_files);
        assert!(set(Dialect::MicroFocus, "AUTOLOCK").shares_files && set(Dialect::MicroFocus, "FILESHARE").shares_files);
        assert!(!set(Dialect::MicroFocus, "AUTOLOCK NOAUTOLOCK").shares_files && !set(Dialect::MicroFocus, "FILESHARE NOFILESHARE").shares_files);
        // HRCDRHCDIR7C, HRCDRHCDIR36, HRCDRHCDIR2N and HRCDRHCDIR5P: the locks for records.
        let locks = |text: &str| {
            let s = set(Dialect::MicroFocus, text);
            (s.write_locks, s.detects_locks, s.retries_locks)
        };
        assert_eq!((plain.write_locks, plain.detects_locks, plain.retries_locks), (false, true, false));
        assert_eq!((locks("WRITELOCK"), locks("FILESHARE"), locks("AUTOLOCK")), ((true, true, false), (true, true, false), (false, true, false)));
        assert_eq!((locks("WRITELOCK NOWRITELOCK"), locks("WRITELOCK NOFILESHARE")), ((false, true, false), (false, true, false)));
        assert_eq!((locks("NODETECTLOCK"), locks("RETRYLOCK"), locks("RETRYLOCK NORETRYLOCK")), ((false, false, false), (false, true, true), (false, true, false)));
        assert_eq!((locks("RM\"ANSI\"").2, locks("RM\"ANSI\" NORM").2), (true, false));
        // For which files, by FILE STATUS and a USE which names the file: HRCDRHCDIR5P of 2.3 Update 1 and later, and the page before that.
        let repeats = |syntax: &str, text: &str| {
            let mut s = Settings::new(Rules::of(Dialect::MicroFocus).with_syntax(syntax));
            assert_eq!(s.apply(&Line::Set(text.into()), Place::BeforeAll), [""; 0], "{syntax} {text}");
            [(false, false), (false, true), (true, false), (true, true)].map(|(status, declared)| s.repeats_reads(status, declared))
        };
        for syntax in ["MF", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-12.0"] {
            assert_eq!((repeats(syntax, "RETRYLOCK"), repeats(syntax, "RM\"ANSI\"")), ([true; 4], [true, true, true, false]), "{syntax}");
        }
        for syntax in ["MF:SX-5.0", "MF:LEVEL-15", "MF:LEVEL-16", "MF:LEVEL-17", "MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3"] {
            assert_eq!((repeats(syntax, "RETRYLOCK"), repeats(syntax, "RM\"ANSI\"")), ([false, false, true, false], [false, false, true, false]), "{syntax}");
        }
        assert_eq!(repeats("MF", "NORETRYLOCK"), [false; 4]);
        assert_eq!(mf("NOKEYCHECK", Place::BetweenPrograms), [""; 0]);
        // HRCDRHCDIR3N (Visual COBOL 2.3 Update 2): IDXFORMAT is taken with any format, also in a program without
        // indexed files; the OPEN of an indexed file with one other than 0 and 8 is refused by cobaltite-ir. A given "0"
        // is kept, as it wins over the file handler configuration file (HRFLRHEXFH15); "$SET: 任意".
        assert_eq!(plain.index_format, None);
        for (text, format) in [("IDXFORMAT\"0\"", 0), ("IDXFORMAT\"3\"", 3), ("IDXFORMAT\"8\"", 8), ("IDXFORMAT\"21\"", 21), ("IDXFORMAT\"255\"", 255)] {
            assert_eq!(set(Dialect::MicroFocus, text).index_format, Some(format), "{text}");
            assert_eq!(mf(text, Place::BetweenPrograms), [""; 0], "{text}");
        }
        assert_eq!(set(Dialect::MicroFocus, "IDXFORMAT\"3\" IDXFORMAT\"0\"").index_format, Some(0));
        // In a program it is refused where it changes a setting, as the settings of a program are those before it here.
        assert_eq!(mf("IDXFORMAT\"3\"", Place::InProgram), ["not supported: the option IDXFORMAT\"3\", which is not before a program"]);
        // HRCDRHCDIR6V: SWITCH-TYPE"2", the switches of ISO 2002, shared by the run unit; "$SET: 任意".
        assert!(plain.own_switches && !plain.iso_switches);
        let iso = set(Dialect::MicroFocus, "SWITCH-TYPE\"2\"");
        assert!(iso.iso_switches && !iso.own_switches);
        assert_eq!(mf("SWITCH-TYPE\"2\"", Place::BetweenPrograms), [""; 0]);
        assert!(mf("SWITCH-TYPE\"3\"", Place::BeforeAll)[0].ends_with("(HRCDRHCDIR6V)"));
        // HRCDRHCDIR6S: STICKY-LINKAGE"2" keeps all links; "1" and NOSTICKY-LINKAGE give it up; "$SET: 最初の行".
        let sticky = set(Dialect::MicroFocus, "STICKY-LINKAGE\"2\"");
        assert_eq!((sticky.keeps_links, sticky.keeps_all_links), (Some(true), true));
        let one = set(Dialect::MicroFocus, "STICKY-LINKAGE\"2\" STICKY-LINKAGE\"1\"");
        assert_eq!((one.keeps_links, one.keeps_all_links), (Some(true), false));
        let none = set(Dialect::MicroFocus, "STICKY-LINKAGE\"2\" NOSTICKY-LINKAGE");
        assert_eq!((none.keeps_links, none.keeps_all_links), (Some(false), false));
        assert!(mf("STICKY-LINKAGE\"2\"", Place::InProgram)[0].starts_with("not supported: the option STICKY-LINKAGE\"2\", which is not before"));
    }

    /// The directives of T0216's successor, T0217. RWHARDPAGE (HRCDRHCDIR5T): a form feed after the last line of a page
    /// of a report, off by default. The Initial directives, whose pages have "$SET: 最初の行" or "初期" (HRCDRHCDIR0X:
    /// only in a $SET before the first line of COBOL code), are refused after it also where they change nothing: their
    /// default (TERMPAGE, HRCDRHCDIR6Y; TRUNC"ANSI", HRCDRHCDIR73), their NO form (NOALTER, HRCDRHCDIR16) and their
    /// hyphenated names (NO-SOURCETABSTOP, HRCDRHCDIRCE). Those with "$SET: 任意" stay allowed anywhere (KEYCHECK,
    /// HRCDRHCDIR3Z).
    #[test]
    fn micro_focus_late_initial_directives_t0217() {
        let plain = Settings::new(Rules::of(Dialect::MicroFocus));
        let mf = |text: &str, place: Place| refusals(Dialect::MicroFocus, Line::Set(text.into()), place);
        assert!(!plain.flags.rw_hard_page && set(Dialect::MicroFocus, "RWHARDPAGE").flags.rw_hard_page);
        assert!(!set(Dialect::MicroFocus, "RWHARDPAGE NORWHARDPAGE").flags.rw_hard_page);
        assert_eq!(mf("RWHARDPAGE NORWHARDPAGE", Place::BeforeAll), [""; 0]);
        for (text, page) in [
            ("TERMPAGE", "HRCDRHCDIR6Y"),
            ("TRUNC\"ANSI\"", "HRCDRHCDIR73"),
            ("ALTER", "HRCDRHCDIR16"),
            ("NOALTER", "HRCDRHCDIR16"),
            ("MF", "HRCDRHCDIR4E"),
            ("MF\"24\"", "HRCDRHCDIR4E"),
            ("MFLEVEL\"12\"", "HRCDRHCDIR4E"),
            ("LANGLEVEL\"12\"", "HRCDRHCDIR4E"),
            ("NOMF", "HRCDRHCDIR4E"),
            ("NORWHARDPAGE", "HRCDRHCDIR5T"),
            ("NO-SOURCETABSTOP", "HRCDRHCDIRCE"),
            ("CHARSET\"ASCII\"", "HRCDRHCDIR1T"),
            ("BELL", "HRCDRHCDIR1G"),
            ("NOREENTRANT", "HRCDRHCDIR5I"),
        ] {
            assert_eq!(mf(text, Place::BeforeAll), [""; 0], "{text}");
            // Each page in its own words: 10 have "初期" (INITIAL_EARLY), the others "最初の行".
            let word = if INITIAL_EARLY.contains(&&page[10..]) { "初期" } else { "最初の行" };
            let expected = format!(
                "not supported: the option {text}, which is not before the first line of COBOL code ({page}: \"$SET: {word}\", Initial, HRCDRHCDIR0X)"
            );
            for place in [Place::BetweenPrograms, Place::InProgram] {
                assert_eq!(mf(text, place), [expected.clone()], "{text} {place:?}");
            }
        }
        assert_eq!(mf("NOKEYCHECK KEYCHECK", Place::BetweenPrograms), [""; 0]);
        assert_eq!(mf("KEYCHECK", Place::InProgram), [""; 0]);
        // The table has each name once, without hyphens, and none which can be anywhere.
        for (i, (name, _)) in INITIAL.iter().enumerate() {
            assert!(!name.contains('-') && !ANYWHERE.contains(name), "{name}");
            assert!(INITIAL[..i].iter().all(|(n, _)| n != name), "{name}");
        }
        assert_eq!(INITIAL.len(), 137);
        assert!(INITIAL_EARLY.len() == 10 && INITIAL_EARLY.iter().all(|p| INITIAL.iter().any(|(_, q)| q == p)));
    }
}
