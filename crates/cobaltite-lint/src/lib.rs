//! The linter (docs/using/lint.md): what is legal COBOL but doubtful, each under a rule with a stable ID,
//! a default severity and its basis. The settings change the severities; comments in the source turn
//! rules off for a line, the next line, a paragraph or a file ([`Suppressions`]). What `check` finds
//! wrong, and what Cobaltite cannot decide, is no lint: it has no rule and cannot be turned off.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::rc::Rc;

use cobaltite_core::data::{Position, Tag};
use cobaltite_core::trees::Tree;
use cobaltite_semantics::{remarks, Model};

mod rules;
mod suppress;

pub use rules::{ALTER, BAD_ALLOW, COPY_REPLACING_CLASH, DUPLICATE_PROCEDURE, FALL_THROUGH, GO_TO, GO_TO_OUT_OF_RANGE, HOST_LENGTH, IDENTIFICATION_AREA, IMPLICIT_END, MAGIC_NUMBER, MISSING_END_PROGRAM, NESTING, NO_WHERE, PARAGRAPH, RESP2_WITHOUT_RESP, RESP_UNCHECKED, SELECT_STAR, STATUS_UNCHECKED, UNCHECKED, UNREFERENCED, UNUSED_ALLOW, REPEATED_WHEN, EVALUATE_NO_OTHER, EXIT_PROGRAM_MAIN, MAIN_NO_STOP_RUN, HANDLE_AFTER_COMMAND};
pub use suppress::Suppressions;

/// How much a finding of a rule matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Off,
    Info,
    Warning,
    Error,
}

impl Severity {
    pub fn parse(text: &str) -> Option<Severity> {
        match text {
            "off" => Some(Severity::Off),
            "info" => Some(Severity::Info),
            "warning" => Some(Severity::Warning),
            "error" => Some(Severity::Error),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Severity::Off => "off",
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }

    /// Whether a finding of it makes the command fail: error and warning, not info.
    pub fn fails(self) -> bool {
        self >= Severity::Warning
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A value of an option of a rule.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Text(String),
    Ints(Vec<i64>),
    Texts(Vec<String>),
}

impl Value {
    /// What it is, for a message which says what an option takes.
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Int(_) => "a number",
            Value::Bool(_) => "true or false",
            Value::Text(_) => "a text",
            Value::Ints(_) => "a list of numbers",
            Value::Texts(_) => "a list of texts",
        }
    }

    fn same_kind(&self, other: &Value) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

/// A column of a table in the database: its type, and its lengths in characters and in bytes (ALL_TAB_COLUMNS:
/// CHAR_LENGTH and DATA_LENGTH of a VARCHAR2 or CHAR column).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbColumn {
    pub name: String,
    pub data_type: String,
    pub char_length: u64,
    pub data_length: u64,
}

/// What the rules which need the database ask it (docs/using/lint.md, lint.sql.host-length): the columns of a
/// table, in the order of the table: of the schema `owner`, or without it of that of the user of the connection.
/// A rule gets one only when a database is there.
pub trait Schema {
    fn columns(&mut self, owner: Option<&str>, table: &str) -> Result<Vec<DbColumn>, String>;
}

/// An option of a rule: its name, what it is for, its default, and for a number the least it can be.
#[derive(Debug)]
pub struct RuleOption {
    pub name: &'static str,
    pub what: &'static str,
    pub default: Value,
    pub min: Option<i64>,
}

/// A rule of the linter.
#[derive(Debug)]
pub struct Rule {
    /// The name, `lint.<group>.<name>`: never changed nor used again.
    pub id: &'static str,
    /// The short code: the three letters of its group and three digits, as `SQL001` (docs/using/lint.md,
    /// Rules). Never changed nor used again; that of a retired rule stays with it.
    pub code: &'static str,
    /// Where the rule comes from: one of [`SOURCES`].
    pub source: &'static str,
    pub default: Severity,
    /// What it finds.
    pub what: &'static str,
    /// Why: a manual page, the standard, or "style".
    pub basis: &'static str,
    /// The options it takes, none if it takes none.
    pub options: &'static [RuleOption],
}

const CHECK: &str = "the analysis of check";

/// The groups of the rules: the prefix of their codes, and the group of their names.
pub const GROUPS: &[(&str, &str)] = &[
    ("FLW", "flow"),
    ("DAT", "data"),
    ("SQL", "sql"),
    ("SCP", "scope"),
    ("STY", "style"),
    ("SIZ", "size"),
    ("CPY", "copy"),
    ("CIC", "cics"),
    ("FIL", "file"),
    ("NAM", "names"),
    ("CAL", "call"),
    ("PRT", "portability"),
    ("MET", "meta"),
];

/// Where a rule comes from: a standard (`ISO`), the manuals of a compiler or a product (`MF`, `IBM`,
/// `CICS`, `Oracle`), the analysis of `check` (`check`), a matter of style (`style`), or the linter
/// itself (`lint`: its suppression comments).
pub const SOURCES: &[&str] = &["ISO", "MF", "IBM", "CICS", "Oracle", "check", "style", "lint"];

/// All rules, in the order of docs/using/lint.md.
pub const RULES: &[Rule] = &[
    Rule { id: remarks::NEVER_EXECUTED, code: "FLW001", source: "check", default: Severity::Warning, what: "a paragraph, section or statement which no path reaches", basis: CHECK, options: &[] },
    Rule { id: remarks::NEVER_USED, code: "DAT001", source: "check", default: Severity::Warning, what: "a value given to an item and never used after", basis: CHECK, options: &[] },
    Rule { id: remarks::USED_BEFORE_SET, code: "DAT002", source: "check", default: Severity::Warning, what: "an item used before any statement gives it a value", basis: CHECK, options: &[] },
    Rule { id: remarks::NEVER_SET, code: "DAT003", source: "check", default: Severity::Warning, what: "an item used, which nothing gives a value", basis: CHECK, options: &[] },
    Rule { id: remarks::IMPOSSIBLE_VALUE, code: "DAT004", source: "check", default: Severity::Warning, what: "a value of a condition name which its item cannot have", basis: CHECK, options: &[] },
    Rule { id: remarks::NEVER_EQUAL, code: "DAT005", source: "check", default: Severity::Warning, what: "a comparison for equality with a literal which the item can never hold", basis: CHECK, options: &[] },
    Rule { id: remarks::TRUNCATED, code: "DAT006", source: "check", default: Severity::Warning, what: "a value which loses its sign, decimals, leading digits or characters where it goes", basis: CHECK, options: &[] },
    Rule { id: remarks::NOT_A_NUMBER, code: "DAT007", source: "check", default: Severity::Warning, what: "a value which is not a number, for a numeric item", basis: CHECK, options: &[] },
    Rule { id: remarks::SUBSCRIPTS, code: "DAT008", source: "check", default: Severity::Warning, what: "an item of a table with fewer subscripts than it needs", basis: CHECK, options: &[] },
    Rule { id: remarks::UNDEFINED_AFTER_CONSTANT, code: "DAT009", source: "check", default: Severity::Warning, what: "a name not defined, after a condition on constants, which cobc only warns about", basis: CHECK, options: &[] },
    Rule { id: remarks::UNKNOWN_PROGRAM, code: "CAL001", source: "check", default: Severity::Info, what: "a CALL whose programs are not all known", basis: CHECK, options: &[] },
    Rule { id: remarks::ARGUMENTS, code: "CAL002", source: "check", default: Severity::Warning, what: "arguments which may not fit the parameters of the program called", basis: CHECK, options: &[] },
    Rule { id: remarks::LIBRARY_ROUTINE, code: "CAL003", source: "check", default: Severity::Warning, what: "a CALL or SET ... TO ENTRY of a routine of the library of the compiler which Cobaltite does not have: the run ends there, a CALL also with ON EXCEPTION", basis: "the pages of crates/cobaltite-rules/libraries.tsv; design/library-routines.md", options: &[] },
    Rule { id: remarks::NOT_ALL_COMPILERS, code: "PRT001", source: "check", default: Severity::Warning, what: "what not all compilers can do: move, compare, calculate with or pass some kinds of data", basis: CHECK, options: &[] },
    Rule { id: remarks::COMMAREA, code: "CIC001", source: "check", default: Severity::Warning, what: "a COMMAREA, a container or the data of START which may not fit", basis: CHECK, options: &[] },
    Rule { id: remarks::ORACLE_IFDEF, code: "SQL001", source: "check", default: Severity::Info, what: "symbols of EXEC ORACLE IFDEF and IFNDEF which nothing defines", basis: CHECK, options: &[] },
    Rule { id: remarks::VALUES_FIRST_ELEMENT, code: "SQL002", source: "Oracle", default: Severity::Warning, what: "host tables and scalars together in VALUES, of which only the first element is used", basis: "Pro*COBOL Programmer's Guide 10.2, 7-10", options: &[] },
    Rule { id: remarks::FOR_LITERAL, code: "SQL009", source: "Oracle", default: Severity::Warning, what: "a literal in FOR of a statement with host tables, which the guide calls illegal in one place and has in the syntax in another", basis: "Pro*COBOL Programmer's Guide 10.2, 7-13, E-40", options: &[] },
    Rule { id: ALTER, code: "FLW002", source: "ISO", default: Severity::Warning, what: "ALTER", basis: "obsolete in ANSI X3.23-1985 (Appendix C), not in ISO/IEC 1989:2002; GnuCOBOL 3.2 config/cobol85.conf and cobol2002.conf, alter-statement", options: &[] },
    Rule { id: GO_TO, code: "FLW003", source: "style", default: Severity::Off, what: "GO TO", basis: "style", options: &[] },
    Rule { id: FALL_THROUGH, code: "FLW004", source: "style", default: Severity::Info, what: "a paragraph which a PERFORM runs and which also falls through into the next one or to the end of the program", basis: "style; check's flow analysis finds it", options: &[] },
    Rule { id: UNREFERENCED, code: "DAT010", source: "style", default: Severity::Info, what: "a data item which no statement and no other item refers to", basis: "style", options: &[] },
    Rule { id: IMPLICIT_END, code: "SCP001", source: "style", default: Severity::Info, what: "IF, EVALUATE, READ and the other statements with a scope terminator, ended without it", basis: "style; the explicit scope terminators are those of ISO 1989:1985", options: &[] },
    Rule { id: remarks::COBSQL_TYPE, code: "SQL007", source: "MF", default: Severity::Info, what: "a wrong value of the last COBSQLTYPE of PREPROCESS(cobsql), for which COBSQL uses Oracle (CSQL-I-003)", basis: "Visual COBOL 12.0, CSQL-I-003 (xqe1742952536056); COBSQLTYPE (pbg1742952534367)", options: &[] },
    Rule { id: remarks::COBOL_DIR_REJECTED, code: "PRT002", source: "MF", default: Severity::Warning, what: "a directive of cobol.dir which the compiler of the chosen level does not have, and goes on without", basis: "HHBUCHCOMP09 of Enterprise Developer 2.1 to 2.3; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2", options: &[] },
    Rule { id: remarks::NOT_IN_SET, code: "PRT003", source: "MF", default: Severity::Warning, what: "a directive in $SET whose page does not let it be there where it is used: INTLEVEL below 4 and NOINTLEVEL up to 2.2 Update 1, every INTLEVEL from 2.2 Update 2 to 2.3 Update 2, an ARITHMETIC which changes nothing, up to 2.2 Update 1, and any other directive which its page does not let be in $SET, such as INT, REFNO, NOWB, NODOTNET, NOILGEN, NOJVMGEN, NOILINCREMENTALBUILD, NOJVMCLASSPATH before 11.0, LIST\"filename\", LIST(), PRINT\"filename\" and PRINT()", basis: "HRCDRHCDIR0X (不可, なし), HRCDRHCDIRCR, HRCDRHCDIRBL, GUID-A042F670, GUID-1DEEB8CC, HRCDRHCDIR43, HRCDRHCDIR57, GUID-26225580, GUID-6508FD4C; HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.3 Update 2, HRCDRHCDIR1A of 2.2, 2.2 Update 1 and Studio Enterprise Edition 6.0 SP1; rhcdir1a of REUZE Developer 6.0d; cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1", options: &[] },
    Rule { id: remarks::ASSIGNED_WORD, code: "PRT004", source: "MF", default: Severity::Warning, what: "a word which only ASSIGN has, taken as the name of the file in 2.3 Update 1, 2.3 Update 2 and 6.0, though it is a data item in other versions", basis: "HRCDRHCDIR1D of 2.3 Update 1, 2.3 Update 2 and 6.0 against that of 2.3, 3.0 to 5.0 and 7.0 to 11.0; HRLHLHPDF209", options: &[] },
    Rule { id: remarks::EMPTY_GROUP, code: "DAT011", source: "MF", default: Severity::Warning, what: "a group without subordinate items, which has length zero, with DIALECT\"RM\"", basis: "COBCH0217 and COBCH0256 with DIALECT\"RM\" (sjz1742952238557)", options: &[] },
    Rule { id: remarks::ODD_HEXADECIMAL, code: "DAT012", source: "MF", default: Severity::Warning, what: "a hexadecimal literal X\"...\" with an odd number of digits, before which one zero is taken", basis: "message 1080 (emsynt of Server Express 4.0 SP2); HRLHLHCLANU014F001", options: &[] },
    Rule { id: remarks::EMPTY_LITERAL, code: "DAT013", source: "MF", default: Severity::Warning, what: "an alphanumeric literal without a character, \"\" or c\"\", which is one space", basis: "message 1010 (emsynt of Server Express 4.0 SP2; COBCH1010, qbf1742953214218) and COBCH1178 (son1742953227627)", options: &[] },
    Rule { id: remarks::CLOSE_NO_REWIND, code: "FIL002", source: "MF", default: Severity::Warning, what: "CLOSE WITH NO REWIND of a line sequential file, which the compiler takes only with DIALECT\"RM\"", basis: "HRLHLHPDF807 of Enterprise Developer 11.0 (record sequential files only); sjz1742952238557 (not for line sequential files without DIALECT\"RM\")", options: &[] },
    Rule { id: remarks::PLAIN_WRITE, code: "FIL003", source: "MF", default: Severity::Warning, what: "WRITE without ADVANCING in a record sequential file which other WRITEs write with it: the record area alone, without a new line", basis: "HRLHLHPDFC0E of Enterprise Developer 2.1; system-reference-2-54 of COBOL for UNIX 5.0", options: &[] },
    Rule { id: remarks::PART_BEYOND_ITEM, code: "DAT014", source: "MF", default: Severity::Warning, what: "a part with a literal start and length which goes beyond its item of the LINKAGE SECTION, and so takes what stands behind it", basis: "COBCH1111 of Rocket Messages 12.0 (jvq1742953222662); HRLHLHCLANU045F005; not with SSRANGE\"2\" and \"3\", HRCDRHCDIR6Q", options: &[] },
    Rule { id: remarks::IMPLICIT_DATA_NAME, code: "NAM002", source: "MF", default: Severity::Warning, what: "a data-name which is not defined in the Data Division, for which DIALECT\"RM\" assumes an item in the Working-Storage Section", basis: "sjz1742952238557; RM/COBOL Language Reference Manual, second edition, pp. 69, 70, 78, 79, 81, 83, 88, 105, 107, 120", options: &[] },
    Rule { id: SELECT_STAR, code: "SQL004", source: "style", default: Severity::Warning, what: "SELECT * into host variables, by INTO or by a cursor", basis: "style: the host variables no longer match when the columns change", options: &[] },
    Rule { id: NO_WHERE, code: "SQL003", source: "style", default: Severity::Warning, what: "UPDATE or DELETE of embedded SQL without WHERE", basis: "style: it changes every row", options: &[] },
    Rule { id: MAGIC_NUMBER, code: "STY001", source: "style", default: Severity::Off, what: "a numeric literal in the procedure division other than 0 and 1", basis: "style", options: &[RuleOption { name: "allowed", what: "numbers which are not magic, with 0 and 1", default: Value::Ints(Vec::new()), min: None }] },
    Rule { id: NESTING, code: "SIZ001", source: "style", default: Severity::Warning, what: "a statement nested deeper than max-depth", basis: "style", options: &[RuleOption { name: "max-depth", what: "the most statements one in another", default: Value::Int(5), min: Some(1) }] },
    Rule { id: PARAGRAPH, code: "SIZ002", source: "style", default: Severity::Warning, what: "a paragraph longer than max-lines lines", basis: "style", options: &[RuleOption { name: "max-lines", what: "the most lines of a paragraph", default: Value::Int(100), min: Some(1) }] },
    Rule { id: UNCHECKED, code: "SQL005", source: "style", default: Severity::Warning, what: "embedded SQL with no WHENEVER SQLERROR in effect and no test of SQLCODE or SQLSTATE after it", basis: "style: the error is not handled; WHENEVER in the Pro*COBOL Programmer's Guide 10.2, 8-15", options: &[] },
    Rule { id: HOST_LENGTH, code: "SQL006", source: "Oracle", default: Severity::Warning, what: "a host variable shorter than the column which it gets", basis: "Pro*COBOL Programmer's Guide 10.2, 4-19 (text cut to its host variable); needs the database", options: &[] },
    Rule { id: GO_TO_OUT_OF_RANGE, code: "FLW005", source: "MF", default: Severity::Warning, what: "a GO TO from inside the range of an active PERFORM to outside it", basis: "style; which PERFORM returns differs by compiler and setting: HRCDRHCDIR6T (PERFORM-TYPE), docs/dialects/compatibility/README.md", options: &[] },
    Rule { id: COPY_REPLACING_CLASH, code: "CPY001", source: "style", default: Severity::Warning, what: "a name which COPY ... REPLACING makes the same as another name of the program", basis: "style: two names are the same", options: &[] },
    Rule { id: UNUSED_ALLOW, code: "MET001", source: "lint", default: Severity::Warning, what: "a suppression comment which turns off nothing", basis: "docs/using/lint.md", options: &[] },
    Rule { id: BAD_ALLOW, code: "MET002", source: "lint", default: Severity::Error, what: "a suppression comment which names no rule, or is not one of the forms", basis: "docs/using/lint.md", options: &[] },
    Rule { id: RESP_UNCHECKED, code: "CIC002", source: "CICS", default: Severity::Warning, what: "an EXEC CICS command with no RESP, RESP2 or NOHANDLE, in a program with no HANDLE CONDITION or IGNORE CONDITION", basis: "CICS TS 5.3 Application Programming Reference (SC34-7402-00), pp. 547-549, 882; CICS/MVS Version 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991), Chapter 1.5, pp. 42-44: without RESP, NOHANDLE or HANDLE CONDITION the standard action of most conditions ends the task; style: the condition is not handled", options: &[] },
    Rule { id: RESP2_WITHOUT_RESP, code: "CIC003", source: "CICS", default: Severity::Warning, what: "an EXEC CICS command with RESP2 and no RESP", basis: "CICS Transaction Server for z/OS, RESP and RESP2 options: RESP2 can be given only with RESP; style: the command is wrong", options: &[] },
    Rule { id: STATUS_UNCHECKED, code: "FIL001", source: "ISO", default: Severity::Warning, what: "an input-output statement of a file with FILE STATUS, which no reachable statement tests the status after before the next input-output statement on the file", basis: "ISO/IEC FCD 1989:2001 (COBOL 2002), 9.1.13 and 12.3.4.7: the I-O status of CLOSE, DELETE, OPEN, READ, REWRITE, START, UNLOCK and WRITE is in the FILE STATUS item; style: the status is not tested", options: &[] },
    Rule { id: MISSING_END_PROGRAM, code: "SCP002", source: "MF", default: Severity::Warning, what: "a program which contains or is contained in another source unit, or precedes another, without END PROGRAM", basis: "Micro Focus Language Reference (HRLHLHPDF102 of Enterprise Developer 10.0), End markers, syntax rules: a source unit which contains other source units, is contained in them, or precedes them, must have an end marker; style: the compiler needs it", options: &[] },
    Rule { id: DUPLICATE_PROCEDURE, code: "NAM001", source: "ISO", default: Severity::Warning, what: "a paragraph which has the name of another paragraph of its section, or a section which has the name of another section of the program", basis: "ISO/IEC FCD 1989:2001 (COBOL 2002), 8.4.1.1.2 rule 5: if explicitly referenced, a paragraph-name shall not be duplicated within a section; style: two procedures have the same name", options: &[] },
    Rule { id: REPEATED_WHEN, code: "FLW006", source: "style", default: Severity::Warning, what: "a WHEN of EVALUATE which repeats the values of an earlier WHEN of the same statement", basis: "style: the WHENs are tested in order and the first one which matches is taken", options: &[] },
    Rule { id: EVALUATE_NO_OTHER, code: "STY002", source: "style", default: Severity::Info, what: "an EVALUATE with no WHEN OTHER", basis: "style: when no WHEN matches, no statement of the EVALUATE runs and control goes on after END-EVALUATE", options: &[] },
    Rule { id: EXIT_PROGRAM_MAIN, code: "SCP003", source: "ISO", default: Severity::Warning, what: "EXIT PROGRAM in a main program (one with STOP RUN)", basis: "ISO/IEC FCD 1989:2001 (COBOL 2002), EXIT PROGRAM: in a program which was not called, no action is taken; style: it looks like the end of the program, but is not", options: &[] },
    Rule { id: MAIN_NO_STOP_RUN, code: "SCP004", source: "style", default: Severity::Info, what: "a main program with no STOP RUN and no GOBACK", basis: "style: the program ends by reaching the end of its procedure division; make the end explicit", options: &[] },
    Rule { id: HANDLE_AFTER_COMMAND, code: "CIC004", source: "CICS", default: Severity::Warning, what: "an EXEC CICS command without RESP, RESP2 or NOHANDLE which can run before any HANDLE CONDITION or IGNORE CONDITION is in effect", basis: "CICS Transaction Server for z/OS, HANDLE CONDITION: it applies to the commands which follow it; CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991), 1.5, pp. 42-44: without RESP, NOHANDLE or HANDLE CONDITION the standard action of most conditions ends the task; style: the condition is not handled", options: &[] },
    Rule { id: IDENTIFICATION_AREA, code: "SQL008", source: "Oracle", default: Severity::Info, what: "text in the identification area (columns 73 to 80) of a line of EXEC SQL or EXEC ORACLE in fixed format (FORMAT=ANSI), which Pro*COBOL ignores", basis: "Pro*COBOL Programmer's Guide 8.0.5, 3-2: columns 73 through 80 are ignored", options: &[] },
];

impl Rule {
    /// The group of its name: `sql` of `lint.sql.no-where`.
    pub fn group(&self) -> &'static str {
        self.id.split('.').nth(1).unwrap_or_default()
    }
}

/// The rule of a name (`lint.sql.no-where`) or a code (`SQL003`, in any case).
pub fn rule(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id || r.code.eq_ignore_ascii_case(id))
}

/// The rules which a word selects, as `select` of ruff does: one by its name or its code, or all
/// those whose code starts with it, a group (`SQL`) or a group and digits (`SQL0`), in any case.
pub fn select(word: &str) -> Result<Vec<&'static Rule>, String> {
    if let Some(r) = rule(word) {
        return Ok(vec![r]);
    }
    let prefix = word.to_ascii_uppercase();
    let is_prefix = (3..6).contains(&prefix.len())
        && prefix.chars().take(3).all(|c| c.is_ascii_uppercase())
        && prefix.chars().skip(3).all(|c| c.is_ascii_digit());
    let mut found: Vec<&'static Rule> = if is_prefix { RULES.iter().filter(|r| r.code.starts_with(&prefix)).collect() } else { Vec::new() };
    found.sort_by_key(|r| r.code);
    if found.is_empty() {
        return Err(format!("{word} is not a rule of the linter, nor the start of codes of rules: `cobaltite lint --list-rules` lists them"));
    }
    Ok(found)
}

fn parse_severity(severity: &str) -> Result<Severity, String> {
    Severity::parse(severity).ok_or_else(|| format!("{severity} is not a severity: it can be error, warning, info or off"))
}

/// The severity of each rule: the default, or what the settings say.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    severities: HashMap<&'static str, Severity>,
    options: HashMap<&'static str, BTreeMap<String, Value>>,
}

impl Settings {
    /// `ID=severity`, as `--rule` gives it, or the ID and the severity of `[lint] rules`: the ID is a
    /// name, a code, or the start of codes ([`select`]).
    pub fn set(&mut self, id: &str, severity: &str) -> Result<(), String> {
        let rules = select(id)?;
        let severity = parse_severity(severity)?;
        for r in rules {
            self.severities.insert(r.id, severity);
        }
        Ok(())
    }

    /// The severity of all rules of a source, as `[lint] sources` gives it: `style = "off"`.
    pub fn set_source(&mut self, source: &str, severity: &str) -> Result<(), String> {
        let known = SOURCES
            .iter()
            .find(|s| s.eq_ignore_ascii_case(source))
            .ok_or_else(|| format!("{source} is not a source of rules: it can be {}", SOURCES.join(", ")))?;
        let severity = parse_severity(severity)?;
        for r in RULES.iter().filter(|r| r.source == *known) {
            self.severities.insert(r.id, severity);
        }
        Ok(())
    }

    pub fn severity(&self, id: &str) -> Severity {
        match rule(id) {
            Some(r) => self.severities.get(r.id).copied().unwrap_or(r.default),
            // Every remark has a rule (`every_remark_has_a_rule`).
            None => panic!("{id} is not a rule of the linter"),
        }
    }

    /// Sets an option of `id`: its name must be one the rule has, and its value of the kind of the default.
    pub fn set_option(&mut self, id: &str, key: &str, value: Value) -> Result<(), String> {
        let rule = rule(id).ok_or_else(|| format!("{id} is not a rule of the linter: `cobaltite lint --list-rules` lists them"))?;
        let option = rule.options.iter().find(|o| o.name == key).ok_or_else(|| match rule.options.is_empty() {
            true => format!("{id} has no options"),
            false => format!("{key} is not an option of {id}: it has {}", rule.options.iter().map(|o| o.name).collect::<Vec<_>>().join(", ")),
        })?;
        if !option.default.same_kind(&value) {
            return Err(format!("{key} of {id} takes {}, not {}", option.default.kind(), value.kind()));
        }
        if let (Some(min), Value::Int(n)) = (option.min, &value) {
            if *n < min {
                return Err(format!("{key} of {id} must be at least {min}, not {n}"));
            }
        }
        self.options.entry(rule.id).or_default().insert(key.to_string(), value);
        Ok(())
    }

    /// The value of an option, or its default.
    pub fn option(&self, id: &str, key: &str) -> Value {
        if let Some(v) = self.options.get(id).and_then(|m| m.get(key)) {
            return v.clone();
        }
        rule(id).and_then(|r| r.options.iter().find(|o| o.name == key)).map(|o| o.default.clone()).unwrap_or(Value::Int(0))
    }

    /// A number, or its default.
    pub fn int(&self, id: &str, key: &str) -> i64 {
        match self.option(id, key) {
            Value::Int(n) => n,
            _ => 0,
        }
    }

    /// A list of numbers, or its default.
    pub fn ints(&self, id: &str, key: &str) -> Vec<i64> {
        match self.option(id, key) {
            Value::Ints(v) => v,
            _ => Vec::new(),
        }
    }
}

/// A COPY statement which the text of a finding came through: where it is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Copy {
    pub resource: Option<String>,
    pub line: i32,
    pub column: i32,
}

/// Where a finding is: the file, or copybook, the line and column, where it ends and the COPY
/// statements it came through (docs/using/lint.md, JSON output, and docs/using/json.md, Positions).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// The resource of the position: the copybook, or the file itself.
    pub resource: Option<String>,
    pub line: i32,
    pub column: i32,
    /// The last character, included: line and column, when it is in the same resource.
    pub end: Option<(i32, i32)>,
    /// The COPY statements which the text came through, the outermost first.
    pub copy: Vec<Copy>,
}

impl Place {
    pub fn of(p: &Position) -> Place {
        Place { resource: p.resource().map(|r| r.to_string()), line: p.linenumber, column: p.position_in_line, end: None, copy: Vec::new() }
    }

    /// Where a token is: from its first to its last character, with the COPY statements before it.
    pub fn of_token(t: &cobaltite_core::data::TokenRef) -> Place {
        let (start, end) = (t.start(), t.end());
        let last = (end.resource() == start.resource()).then(|| (end.linenumber, end.position_in_line));
        let mut copy = Vec::new();
        let mut at = t.replaced();
        while let Some(r) = at {
            copy.push(Copy { resource: r.start.resource().map(|r| r.to_string()), line: r.start.linenumber, column: r.start.position_in_line });
            at = r.context.as_ref();
        }
        copy.reverse();
        Place { resource: start.resource().map(|r| r.to_string()), line: start.linenumber, column: start.position_in_line, end: last, copy }
    }

    /// Where a node is: from its first token to the last, as `check --json` gives it.
    pub fn of_node(node: &Tree) -> Option<Place> {
        let first = node.start_token()?;
        let mut place = Place::of_token(&first);
        if let Some(last) = node.end_token() {
            if last.start().resource() == first.start().resource() {
                place.end = Some((last.end().linenumber, last.end().position_in_line));
            }
        }
        Some(place)
    }
}

/// What a rule found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub text: String,
    pub place: Option<Place>,
}

/// The remarks of the programs of a file, as findings of their rules, with the severities of the
/// settings, less those which are off or which a comment turns off.
pub fn remarks(model: &Model, settings: &Settings, suppressions: &mut Suppressions) -> Vec<Finding> {
    let issues = model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.certainty.is_remark());
    let found = issues.map(|i| (i.id, i.text.clone(), Place::of_node(&i.node)));
    found.filter_map(|(rule, text, place)| finding(rule, text, place, settings, suppressions)).collect()
}

/// What the rules which look at the syntax tree find in it (docs/using/lint.md, First rules), with the
/// severities of the settings, less those which are off or which a comment turns off.
pub fn syntax(tree: &Rc<Tree>, settings: &Settings, suppressions: &mut Suppressions) -> Vec<Finding> {
    let found = rules::find(tree, settings).into_iter();
    found.filter_map(|(rule, node, text)| finding(rule, text, Place::of_node(&node), settings, suppressions)).collect()
}

/// What the rules which look at the model find in it (docs/using/lint.md), with the severities of the
/// settings, less those which are off or which a comment turns off. Without a database.
pub fn model_rules(model: &Model, settings: &Settings, suppressions: &mut Suppressions) -> Vec<Finding> {
    model_rules_with_schema(model, settings, suppressions, None).unwrap_or_default()
}

/// As [`model_rules`], with the database for the rules which need one. A mistake of the database
/// is returned, not made a finding.
pub fn model_rules_with_schema(model: &Model, settings: &Settings, suppressions: &mut Suppressions, schema: Option<&mut dyn Schema>) -> Result<Vec<Finding>, String> {
    let found = match schema {
        Some(s) => rules::model_rules(model, settings, Some(s))?,
        None => rules::model_rules(model, settings, None)?,
    };
    Ok(found.into_iter().filter_map(|(rule, node, text)| finding(rule, text, Place::of_node(&node), settings, suppressions)).collect())
}

/// A finding of `rule` at `place`, unless it is off there.
pub fn finding(rule: &'static str, text: String, place: Option<Place>, settings: &Settings, suppressions: &mut Suppressions) -> Option<Finding> {
    let severity = settings.severity(rule);
    if severity == Severity::Off || place.as_ref().is_some_and(|p| suppressions.allows(rule, p)) {
        return None;
    }
    Some(Finding { rule, severity, text, place })
}

/// A line of the source: the text of its comments, where they begin, and whether it has more.
#[derive(Debug, Default)]
struct Line {
    comment: String,
    comment_at: Option<cobaltite_core::data::TokenRef>,
    code: bool,
}

/// The lines of a tree, by their resource and number. A comment can be several tokens, and the `*`
/// which begins a comment, as `*>` or in the indicator area, is not always one of them: it is no code
/// when a comment comes right after it.
fn lines(tree: &Tree) -> BTreeMap<(Option<String>, i32), Line> {
    let mut lines: BTreeMap<(Option<String>, i32), Line> = BTreeMap::new();
    let tokens = tree.tokens();
    for (i, t) in tokens.iter().enumerate() {
        let line = lines.entry((t.start().resource().map(|r| r.to_string()), t.start().linenumber)).or_default();
        if t.has_tag(Tag::COMMENT) {
            line.comment_at.get_or_insert_with(|| t.clone());
            line.comment.push_str(t.text());
        } else if !t.text().trim().is_empty() {
            let opens = t.text() == "*" && tokens.get(i + 1).is_some_and(|n| n.has_tag(Tag::COMMENT) && n.start().linenumber == t.start().linenumber);
            line.code |= !opens;
        }
    }
    lines
}
