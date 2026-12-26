//! The options of the precompiler of Pro*COBOL which change what a program does, as the
//! Pro*COBOL Programmer's Guide 10.2 has them in chapter 14 (cited by page).
//!
//! MODE is a macro option: it sets the micro options of Table 14-1, unless they are given at the
//! same level or a higher one. The command line is above a configuration file (14-3).

use serde::{Deserialize, Serialize};

/// MODE (14-22). ISO, ISO14 and ISO13 are the same as ANSI, ANSI14 and ANSI13.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Oracle,
    Ansi,
    Ansi14,
    Ansi13,
}

/// DBMS (14-13): the rules of Oracle at precompile time. V7 and V8 make a truncation no error (7-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dbms {
    Native,
    V7,
    V8,
}

/// PICX (14-25): the datatype of PIC X: CHARF, which keeps trailing blanks, or VARCHAR2, which
/// strips them (4-23).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Picx {
    Charf,
    Varchar2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OracleOptions {
    pub mode: Mode,
    /// CLOSE_ON_COMMIT (14-11), or that COMMIT and ROLLBACK may close all cursors without WITH
    /// HOLD (`close_on_commit_open`).
    pub close_on_commit: bool,
    /// With MODE=ANSI14 (or ISO14) and no CLOSE_ON_COMMIT which counts the pages disagree: COMMIT and
    /// ROLLBACK close all explicit cursors (Developer's Guide 26, 3.6 LNPCB-GUID-F6D78EC6, 3.7
    /// LNPCB-GUID-C323E4D2; 10.2, 3-11, 3-12), and CLOSE_ON_COMMIT is NO (Table 14-1,
    /// LNPCB-GUID-B8F5D2F9; 14.8.6, LNPCB-GUID-839B1E64): the point USQ080, which the next statement of
    /// such a cursor meets. `close_on_commit` is true then, for the cursors which may be closed.
    #[serde(default)]
    pub close_on_commit_open: bool,
    /// DECLARE_SECTION (14-13): only items in a declare section are host variables.
    pub declare_section: bool,
    /// END_OF_FETCH (14-14): 100 or 1403.
    pub end_of_fetch: i32,
    /// DYNAMIC=ANSI (14-14, 10-9): the descriptors of ANSI dynamic SQL.
    pub dynamic_ansi: bool,
    /// TYPE_CODE=ANSI (14-29, 10-9)
    pub type_code_ansi: bool,
    /// UNSAFE_NULL (14-30)
    pub unsafe_null: bool,
    /// VARCHAR=YES (14-31): a group of two items at level 49 is a VARCHAR.
    pub varchar: bool,
    /// ASSUME_SQLCODE (14-9, Table 8-6 on 8-29): SQLCODE is a status variable wherever it is
    /// declared, and SQLSTATE inside a Declare Section is one too.
    pub assume_sqlcode: bool,
    /// DBMS (14-13).
    pub dbms: Dbms,
    /// PICX (14-25).
    pub picx: Picx,
    /// SELECT_ERROR (14-27): YES if more rows than the host variables can hold is an error.
    pub select_error: bool,
    /// COMMON_PARSER (Programmer's Guide 11.2, 14-13; from 11.1 on): the unified parser, which
    /// does not support a host variable without its colon (14-33).
    pub common_parser: bool,
    /// NESTED (14-23): the SQLCA, ORACA and SQLDA which EXEC SQL INCLUDE gives are GLOBAL (2-17).
    pub nested: bool,
    /// THREADS=YES (14-29, 12-5): a program can have ENABLE THREADS, and each executable
    /// statement must be after a CONTEXT USE of a runtime context of its own.
    pub threads: bool,
    /// ORACA=YES (14-24, 8-17 to 8-21): the ORACA is filled after the statements. Inline it holds
    /// for the statements after it in the source (14-6).
    pub oraca: bool,
    /// CWH_SQL99 (Programmer's Guide 11.2, What's New xxvii, Table 14-2, E-18; 26, Table 14-2, E.14), from 11.2
    /// on: YES, the default, closes cursors WITH HOLD at ROLLBACK, NO keeps them open as before 11.2,
    /// where it is NO (see [`OracleOptions::for_release`]). COMMIT is not changed by it.
    #[serde(default = "yes")]
    pub cwh_sql99: bool,
    /// The release of Pro*COBOL (`--sql oracle:V`, `pro-cobol`), as major * 100 + minor: 1202 for
    /// 12.2, 2600 for 26, see [`release_of`]. The texts of the messages of Oracle are by the Error
    /// Messages manual of the release.
    pub release: u16,
}

impl Default for OracleOptions {
    fn default() -> OracleOptions {
        OracleOptions {
            mode: Mode::Oracle,
            close_on_commit: false,
            close_on_commit_open: false,
            declare_section: false,
            end_of_fetch: 1403,
            dynamic_ansi: false,
            type_code_ansi: false,
            unsafe_null: false,
            varchar: false,
            assume_sqlcode: false,
            dbms: Dbms::Native,
            picx: Picx::Charf,
            select_error: true,
            common_parser: false,
            nested: true,
            threads: false,
            oraca: false,
            cwh_sql99: true,
            release: 2600,
        }
    }
}

/// A version of Pro*COBOL, such as 8.0.5, 12.2 or 26, as [`OracleOptions::release`] has it; `None` if
/// it is not one.
pub fn release_of(version: &str) -> Option<u16> {
    let mut parts = version.split('.');
    let major: u16 = parts.next()?.parse().ok()?;
    let minor: u16 = parts.next().map_or(Some(0), |m| m.parse().ok())?;
    (major < 100 && minor < 100).then_some(major * 100 + minor)
}

/// The symbols which DEFINE= gives for conditional precompilation, in upper case (14-14), also by an
/// abbreviation of DEFINE ([`full_names`]).
pub fn define_symbols(levels: &[&[String]]) -> Vec<String> {
    let mut out = Vec::new();
    for level in full_names(levels) {
        for option in level.iter() {
            if let Some((name, value)) = option.split_once('=') {
                if name.trim().eq_ignore_ascii_case("DEFINE") {
                    out.push(value.trim().to_uppercase());
                }
            }
        }
    }
    out
}

/// Where INCLUDE= cites its pages: "Specifies a directory path for EXEC SQL INCLUDE files"
/// (Programmer's Guide 19c, 14.7.24, GUID-FEDE115B; 26, 14.8.24) and "Search Paths" (19c, 2.3.3.2,
/// GUID-29FE45D4).
pub const INCLUDE_PAGES: &str = "Programmer's Guide 19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4";

/// The folders which INCLUDE= gives for EXEC SQL INCLUDE, by level as `levels` has them (the lowest
/// first), each level in its order, also by an abbreviation of INCLUDE ([`full_names`]). The value as
/// given, as a path may be in either case; an empty one (`include=`) adds none. Every occurrence
/// counts, unlike other options: "You can specify more than one path on the command line ... INCLUDE=path1
/// INCLUDE=path2 ... Pro*COBOL searches first in the current directory, then in the directory named by
/// path1, then in the directory named by path2, and finally in the directory for standard INCLUDE files"
/// (GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4). Only for EXEC SQL INCLUDE: COPY is the compiler's.
pub fn include_folders(levels: &[&[String]]) -> Vec<Vec<String>> {
    full_names(levels)
        .iter()
        .map(|level| {
            level
                .iter()
                .filter_map(|o| o.split_once('='))
                .filter(|(name, _)| name.trim().eq_ignore_ascii_case("INCLUDE"))
                .map(|(_, value)| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .collect()
        })
        .collect()
}

/// Why the value of INCLUDE= cannot be taken: a list in parentheses, `INCLUDE=(path1,path2)`, is the
/// syntax of Pro*C/C++ (Pro*C/C++ Precompiler Programmer's Guide 9.2, "INCLUDE"), and the pages of
/// Pro*COBOL show only `INCLUDE=path`, given once for each folder ([`INCLUDE_PAGES`]).
fn include_value(value: &str) -> Result<(), String> {
    match value.starts_with('(') && value.ends_with(')') {
        true => Err(format!(
            "not supported: the option INCLUDE={value} of Pro*COBOL, as a list in parentheses is the syntax of Pro*C/C++ (its Programmer's Guide 9.2, INCLUDE) and Pro*COBOL shows only INCLUDE=path, once for each folder ({INCLUDE_PAGES}): give INCLUDE= once for each folder"
        )),
        false => Ok(()),
    }
}

/// The options which only tell how the precompiler works: for the listing, for messages, or
/// for how fast a program runs.
pub const ONLY_HOW: [&str; 8] = ["ERRORS", "HOLD_CURSOR", "LTYPE", "MAXLITERAL", "MAXOPENCURSORS", "RELEASE_CURSOR", "SQLCHECK", "XREF"];

/// Why the value of an option of [`ONLY_HOW`] is none which its page allows, `name` its full name and
/// `value` in upper case, YES or NO already for TRUE, FALSE, 1 and 0 ([`boolean_value`]); `release` as
/// [`OracleOptions::release`], `u16::MAX` if not known yet. The syntax of each page of the Programmer's
/// Guide 19c (and the same in 26, 14.8):
/// - ERRORS, HOLD_CURSOR, RELEASE_CURSOR and XREF `{YES | NO}` (14.7.16 GUID-0D58D808, 14.7.20
///   GUID-5E21903D, 14.7.51 GUID-79149A44, 14.7.60 GUID-0BB0AB4D);
/// - LTYPE `{LONG | SHORT | NONE}` (14.7.29 GUID-BF17B118);
/// - MAXLITERAL and MAXOPENCURSORS `integer` (14.7.31 GUID-EF5CB1FC, 14.7.32 GUID-19FB4C1D): a whole
///   number without a sign; no page gives a range ("The maximum value of MAXLITERAL is
///   compiler-dependent"), so none is checked;
/// - SQLCHECK `{SEMANTICS | FULL | SYNTAX | LIMITED}` (14.7.54 GUID-314BF652), and NONE only in 1.8 and
///   8.0.5 (7-35 of the Programmer's Guide 8.0.5; 14-28 of 10.2 has no NONE).
pub fn only_how(name: &str, value: &str, release: u16) -> Result<(), String> {
    let one_of = |values: &[&str], page: &str| match values.contains(&value) {
        true => Ok(()),
        false => Err(format!("{name}={value} is not one of {} (Programmer's Guide 19c, {page})", values.join(", "))),
    };
    match name {
        "ERRORS" => one_of(&["YES", "NO"], "14.7.16, GUID-0D58D808"),
        "HOLD_CURSOR" => one_of(&["YES", "NO"], "14.7.20, GUID-5E21903D"),
        "RELEASE_CURSOR" => one_of(&["YES", "NO"], "14.7.51, GUID-79149A44"),
        "XREF" => one_of(&["YES", "NO"], "14.7.60, GUID-0BB0AB4D"),
        "LTYPE" => one_of(&["LONG", "SHORT", "NONE"], "14.7.29, GUID-BF17B118"),
        "MAXLITERAL" | "MAXOPENCURSORS" => match !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) && value.parse::<u32>().is_ok() {
            true => Ok(()),
            false => {
                let page = if name == "MAXLITERAL" { "14.7.31, GUID-EF5CB1FC" } else { "14.7.32, GUID-19FB4C1D" };
                Err(format!("{name}={value} is not a whole number ({name}=integer, Programmer's Guide 19c, {page})"))
            }
        },
        "SQLCHECK" if value == "NONE" && release > 800 && release != u16::MAX => Err(format!(
            "SQLCHECK=NONE is not of Pro*COBOL {}.{}, whose SQLCHECK is SEMANTICS, FULL, SYNTAX or LIMITED from 8.1.5 on (Programmer's Guide 19c, 14.7.54, GUID-314BF652; 10.2, 14-28); 1.8 and 8.0.5 had it (7-35 of the Programmer's Guide 8.0.5)",
            release / 100,
            release % 100
        )),
        "SQLCHECK" => one_of(&["SEMANTICS", "FULL", "SYNTAX", "LIMITED", "NONE"], "14.7.54, GUID-314BF652; NONE: 8.0.5, 7-35"),
        _ => Ok(()),
    }
}

/// PREFETCH (G 5-13, 14-26): how many rows an OPEN fetches ahead, which only saves round trips to
/// the server; it is off for LONG and LOB columns and does nothing for array fetches. No page of
/// the guides 8.1.5 to 26 says that it changes when an error of a row is reported, so it does
/// nothing here. `Err` is why `value` is not taken, `release` as [`OracleOptions::release`]
/// (`u16::MAX` if not known yet). The page of the option gives no range in any guide (8.1.5, 14-36;
/// 10.2, 14-26; 11.1, 14-29; 26, 14.8.50):
/// - before 8.1 it is not there: it came with 8.1.3 (Programmer's Guide 9.2, xli; 8.1.5, A-2), and
///   8.0.5 does not have it ([`option_release`]);
/// - 8.1.5 to 10.2 have one section on it in chapter 5, "from 0 (no pre-fetching) to 9999" (8.1.5,
///   5-20; 10.2, 5-13);
/// - from 11.1 on that section is still there (11.1, 5-13; 26, 5.5.9), and a second one under
///   Scrollable Cursors says "from 0 (no pre-fetching) to 65535" (11.1, 5-16; 26, 5.6.3), so 10000
///   to 65535 are refused as the two disagree.
pub fn prefetch(value: &str, release: u16) -> Result<(), String> {
    match value.parse::<u32>() {
        Ok(0..=9999) if value.bytes().all(|b| b.is_ascii_digit()) => Ok(()),
        Ok(10000..=65535) if value.bytes().all(|b| b.is_ascii_digit()) && release >= 1101 => Err(format!(
            "PREFETCH={value} is beyond the 9999 of the section \"The PREFETCH Precompiler Option\" (Programmer's Guide 11.1, 5-13; 26, 5.5.9) and within the 65535 of the section on PREFETCH under Scrollable Cursors (11.1, 5-16; 26, 5.6.3), which disagree; the page of the option gives no range (26, 14.8.50)"
        )),
        _ => Err(format!("PREFETCH={value} is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13)")),
    }
}

/// MEMFORPREFETCH (Programmer's Guide 12.2, 14-35, 14-36), from 12.1 on: the memory for the rows
/// which an OPEN fetches ahead. As PREFETCH it only speeds up single row fetches, inline before the
/// OPEN as well, and has no default; so it does nothing here. `Err` is why `value` is not taken:
/// the tables of options of the guides from 12.1 to 26 allow 0 to 4294967294 (in the text of the
/// PDF of 12.1 to 23 the last digit is on the next line), and a release before 12.1 does not have it.
pub fn memforprefetch(value: &str, release: u16) -> Result<(), String> {
    if release < 1201 {
        return Err(format!("MEMFORPREFETCH is only in Pro*COBOL from 12.1 on (Programmer's Guide 12.1, \"Support for Prefetch By Memory\"), and this is {}.{}", release / 100, release % 100));
    }
    match value.parse::<u32>() {
        Ok(0..=4_294_967_294) if value.bytes().all(|b| b.is_ascii_digit()) => Ok(()),
        _ => Err(format!("MEMFORPREFETCH={value} is not a number from 0 to 4294967294 (Programmer's Guide 12.2, 14-35, 14-36)")),
    }
}

/// How Pro*COBOL reads the lines of its input: FORMAT (26, 14.8.19, GUID-B054DAC4; 10.2, 14-16) and
/// IRECLEN (26, 14.8.25, GUID-251BA944; 10.2, 14-19). Neither can be entered inline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputLines {
    /// FORMAT=VARIABLE, from 11.1 on (11.1, 14-17; "Flexible B Area Length", GUID-B871F7A4); else
    /// FORMAT=ANSI, the default, whose area B ends at column 72 (Coding Areas, GUID-776F3ADD; 10.2,
    /// 2-8). Without FORMAT it is ANSI (the user's decision of 2026-12-22, by the default).
    pub variable: bool,
    /// IRECLEN, "the record length of the input file", 80 by default.
    pub ireclen: u32,
    /// From 11.1 on, and without a release: "Pro*COBOL does not support source code written with
    /// Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII
    /// code" (11.1, B28428-03, 4-30; 26, GUID-E8EED541).
    #[serde(default = "ascii_only")]
    pub ascii_only: bool,
    /// The level which the policy gives the point [`TAB_IN_SQL_LINE`], a tab in a line of a block
    /// (docs/unspecified-behaviour.md, "Points of EXEC SQL"): `refuse` by default.
    #[serde(default)]
    pub tabs: crate::unspecified::Level,
    /// Whether the dialect gives the tab stops of the compiler, as SOURCETABSTOP of Micro Focus does
    /// (HRCDRHCDIRCE), by which the source is then read: what `unguaranteed` of [`TAB_IN_SQL_LINE`] takes.
    #[serde(default)]
    pub compiler_tab_stops: bool,
}

/// The point of the registry for a tab in a line of a block of EXEC SQL: no guide tells in which column
/// the text after it is. They leave the format of input lines to the COBOL compiler: "These guidelines for
/// source code format can be overridden by your compiler's rules" (Coding Areas, 26, GUID-776F3ADD; 19c,
/// 2.2.4, 2-9/2-10) and "The format of input lines is system-dependent. Check your system-specific Oracle
/// manuals, or your COBOL compiler" (FORMAT, 26, 14.8.19, GUID-B054DAC4; 19c, 14-20). Its `unguaranteed`
/// value `compiler-tab-stops` reads the line as the compiler does, by SOURCETABSTOP of Micro Focus
/// (HRCDRHCDIRCE), for the dialect MF only.
pub const TAB_IN_SQL_LINE: &str = "USQ052";

fn ascii_only() -> bool {
    true
}

fn yes() -> bool {
    true
}

impl Default for InputLines {
    fn default() -> InputLines {
        InputLines { variable: false, ireclen: 80, ascii_only: true, tabs: crate::unspecified::Level::Refuse, compiler_tab_stops: false }
    }
}

/// A length of IRECLEN or ORECLEN: "The maximum value allowed is system-dependent", so any positive
/// whole number (GUID-251BA944, GUID-0CB1B401).
fn record_length(name: &str, value: &str, page: &str) -> Result<u32, String> {
    match value.parse::<u32>() {
        Ok(n) if n > 0 && value.bytes().all(|b| b.is_ascii_digit()) => Ok(n),
        _ => Err(format!("{name}={value} is not a positive whole number ({page})")),
    }
}

/// COMP5 (any value): only the Getting Started for Windows describes it, as COMP-5 in pcbcfg.cfg,
/// and neither what YES converts ("potential host variables") nor what NO does is told.
pub const COMP5_REFUSED: &str = "not supported: the option COMP5 of Pro*COBOL, as only the Getting Started for Windows describes it (10.2, A96113-04, 2-2; 26, GUID-AFBB4EE2 points there): YES converts COMP items which are \"potential host variables\", which no manual defines, to COMP-5, and what NO does is not told";

/// [`InputLines`] of the options at each level, the last one of each name counting. `release` as
/// [`OracleOptions::release`], `None` if not known yet. Refuses FORMAT=TERMINAL, which the releases
/// describe in two ways (1.8 and 8.0.5: columns 1 to 6 "are omitted", 8.0.5, 3-2; from 8.1.5 on:
/// "can begin in column 1 ... or column 1 can be the indicator area", 8.1.5, 2-12, GUID-776F3ADD)
/// and which Cobaltite does not read; FORMAT=VARIABLE before 11.1; COMP5; and IRECLEN above
/// ORECLEN: "The value you specify for IRECLEN should not exceed the value of ORECLEN"
/// (GUID-251BA944; 10.2, 14-19), ORECLEN 80 by default (GUID-0CB1B401; 10.2, 14-24).
pub fn input_lines(levels: &[&[String]], release: Option<u16>) -> Result<InputLines, String> {
    let mut lines = InputLines::default();
    let mut oreclen = 80;
    let levels = full_names(levels);
    for (name, value) in levels.iter().flat_map(|l| l.iter()).filter_map(|o| o.split_once('=')) {
        let (name, value) = (name.trim().to_uppercase(), value.trim().to_uppercase());
        match name.as_str() {
            "COMP5" => return Err(COMP5_REFUSED.into()),
            "FORMAT" => {
                lines.variable = match value.as_str() {
                    "ANSI" => false,
                    "VARIABLE" => true,
                    "TERMINAL" => return Err("not supported: FORMAT=TERMINAL of Pro*COBOL, as the releases describe it in two ways (columns 1 to 6 \"are omitted\", Programmer's Guide 8.0.5, 3-2; \"can begin in column 1 ... or column 1 can be the indicator area\" from 8.1.5 on, 8.1.5, 2-12; 26, GUID-776F3ADD) and Cobaltite does not read the format TERMINAL".into()),
                    v => return Err(format!("FORMAT={v} is not one of ANSI, TERMINAL and VARIABLE (26, GUID-B054DAC4)")),
                }
            }
            "IRECLEN" => lines.ireclen = record_length("IRECLEN", &value, "26, GUID-251BA944; 10.2, 14-19")?,
            "ORECLEN" => oreclen = record_length("ORECLEN", &value, "26, GUID-0CB1B401; 10.2, 14-24")?,
            _ => {}
        }
    }
    if let Some(release) = release.filter(|r| lines.variable && *r < 1101) {
        return Err(format!("FORMAT=VARIABLE is only in Pro*COBOL from 11.1 on (Programmer's Guide 11.1, 14-17; 10.2, 14-16 has only ANSI and TERMINAL), and this is {}.{}", release / 100, release % 100));
    }
    lines.ascii_only = release.is_none_or(|r| r >= 1101);
    if lines.ireclen > oreclen {
        return Err(format!("not supported: IRECLEN={} above ORECLEN={oreclen}, as \"The value you specify for IRECLEN should not exceed the value of ORECLEN\" (26, GUID-251BA944; 10.2, 14-19), whose default is 80 (26, GUID-0CB1B401)", lines.ireclen));
    }
    Ok(lines)
}

/// A line which Pro*COBOL reads, as Cobaltite reads it.
pub struct InputLine<'a> {
    /// The name of the format in which Cobaltite reads it: FIXED, VARIABLE, FREE or TANDEM.
    pub format: &'a str,
    /// Its characters, without the end of the line.
    pub text: &'a [char],
    /// Whether it is in a block from `EXEC SQL` (or ORACLE, TOOLS, IAF) to `END-EXEC`.
    pub in_block: bool,
    /// Where its first tab was, if it had one: the index in `text` of the first character which the tab
    /// became (or of the tab itself, where it was kept).
    pub tab: Option<usize>,
    /// Whether it starts in a comment `/* ... */` of SQL which a line before in the block left open, as
    /// [`input_line_check`] tells of that line.
    pub in_comment: bool,
    /// The encoding in which the source is read (`--encoding`); `None` is UTF-8.
    pub encoding: Option<&'a str>,
    /// Whether it is a line of a copybook of COPY where a block of EXEC SQL (or ORACLE, TOOLS, IAF)
    /// starts, which Pro*COBOL does not read: see [`EXEC_IN_COPYBOOK`].
    pub in_copybook: bool,
}

/// A block of EXEC SQL, ORACLE, TOOLS or IAF in a copybook of COBOL COPY, also of a member of EXEC SQL
/// INCLUDE: Pro*COBOL never reads it, so it is neither precompiled nor expanded, and would reach the
/// COBOL compiler as it is. All guides say so, in three wordings:
/// - 9.0 to 26: "Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY
///   command should not contain definitions of Host variables or contain embedded SQL statements.
///   Instead, use the INCLUDE precompiler statement" (26, 2.2.8 Copy Statements, GUID-0499C071; 9.0
///   and 9.2, 2-14; 10.2 and 11.1, 2-10; 12.2 to 23, 2-11).
/// - 8.1.5 and 8.1.6: "Copy statements are not supported by Pro*COBOL. Instead, use the INCLUDE
///   precompiler statement" (8.1.6, 2-14).
/// - 8.0.5: "If a file contains embedded SQL, you must INCLUDE it because only INCLUDEd files are
///   precompiled" (8.0.5, INCLUDE Statements, 2-12).
pub const EXEC_IN_COPYBOOK: &str = "not supported: EXEC SQL in a copybook of COPY, which Pro*COBOL does not read: \"Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain ... embedded SQL statements. Instead, use the INCLUDE precompiler statement\" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10; \"only INCLUDEd files are precompiled\", 8.0.5, 2-12); include the member with EXEC SQL INCLUDE";

/// A problem of an [`InputLine`]: its kind, which is told once, its text, and whether the program is
/// refused for it (no check gives a problem which is not refused yet).
pub type InputLineProblem = (&'static str, String, bool);

/// What [`InputLines`] refuses of a line which Pro*COBOL reads. Text in columns 73 to 80 of a block
/// in FIXED is not among them: Pro*COBOL ignores it, "columns 73 through 80 are ignored" (Programmer's
/// Guide 8.0.5, 3-2), where the later guides only say that EXEC SQL "must be placed in area B (columns
/// 12 through 72)" (10.2, 2-8; 26, GUID-776F3ADD), and so does Cobaltite, as FIXED does.
/// - The format: with FORMAT=ANSI only FIXED, whose program text ends at column 72 as area B of ANSI
///   does (Coding Areas, GUID-776F3ADD; 10.2, 2-8); with FORMAT=VARIABLE only VARIABLE.
/// - Text after column IRECLEN (GUID-251BA944), and after column 250, where Cobaltite's VARIABLE ends.
/// - A tab in a block of EXEC SQL, as no page tells its column, but one after column 7 of a comment line
///   (`comment_line`), whose text means nothing in any column.
/// - Columns count bytes of the encoding of the source (the user's decision of 2026-12-22, on indirect
///   evidence: the fixed bugs 265143 and 606918 cut lines by bytes, Pro*C reads its source as bytes of
///   NLS_LANG by COMP_CHARSET, and GUID-776F3ADD leaves the format of lines to the compiler; docs/evidence/sql.md,
///   procobol-multibyte-columns): text after IRECLEN in bytes, and in a block in FIXED a character
///   across one of the ends of areas which change what Pro*COBOL reads (`straddle`). Cobaltite reads
///   the columns of a source in Shift_JIS or EUC as bytes too, as Micro Focus, IBM and GnuCOBOL count
///   them (docs/evidence/micro-focus.md, euc-halfwidth-kana-columns), so a katakana of half width in EUC takes two columns
///   and is no longer refused for that.
/// - In UTF-8: from 11.1 on any character which is not ASCII (GUID-E8EED541); before, its bytes as in
///   any other encoding, which is how Cobaltite reads a source of Pro*COBOL as well
///   (`Dialect::counts_bytes`), so no line is read in other columns than Pro*COBOL's.
pub fn input_line_problems(lines: InputLines, line: &InputLine) -> Vec<InputLineProblem> {
    input_line_check(lines, line).0
}

/// The same as [`input_line_problems`], and whether the line leaves a comment `/* ... */` of SQL open
/// in a block in FIXED, which the next line gets as [`InputLine::in_comment`]: "SQL statements can
/// contain C-style comments (/* ... */)" (Comments, 26, GUID-EA15DD4C; 19c, 2.2.6, 2-10), and nothing
/// limits them to one line. A comment line leaves it as it was; a line without text too.
pub fn input_line_check(lines: InputLines, line: &InputLine) -> (Vec<InputLineProblem>, bool) {
    // Pro*COBOL does not read a copybook of COPY, so only that is told of its lines.
    if line.in_copybook {
        return (vec![("copybook", EXEC_IN_COPYBOOK.to_string(), true)], false);
    }
    let mut out = Vec::new();
    // A line without text is the same in all formats.
    let Some(end) = line.text.iter().rposition(|c| !c.is_whitespace()) else { return (out, line.in_comment) };
    let wanted = if lines.variable { "VARIABLE" } else { "FIXED" };
    let format = line.format;
    if format != wanted {
        out.push(("format", match lines.variable {
            true => format!("not supported: a line of Pro*COBOL in the format {format} with FORMAT=VARIABLE, which is the format VARIABLE (26, GUID-B054DAC4, GUID-B871F7A4); read the source with --format VARIABLE, or format = \"variable\" in [source]"),
            false => format!("not supported: a line of Pro*COBOL in the format {format} with FORMAT=ANSI, which is the default (26, GUID-B054DAC4; 10.2, 14-16): its area B ends at column 72 (26, Coding Areas, GUID-776F3ADD; 10.2, 2-8), as in the format FIXED; read the source with --format FIXED, or give FORMAT=VARIABLE (from 11.1 on) with --format VARIABLE"),
        }, true));
        return (out, false);
    }
    // A comment line, by `*` in column 7 (Comments, 26, GUID-EA15DD4C; 19c, 2.2.6, 2-10): all its
    // text after column 7 is comment, so no column after 7 changes what Pro*COBOL reads of it.
    let comment = comment_line(line);
    let tab_in_comment = matches!((line.tab, comment), (Some(tab), Some(indicator)) if tab > indicator);
    if line.tab.is_some() && line.in_block && !tab_in_comment {
        if let Some(text) = tab_refused(lines) {
            out.push(("tab", text, true));
        }
    }
    let utf8 = cobaltite_core::util::is_utf8(line.encoding);
    if utf8 && lines.ascii_only && !line.text.iter().all(char::is_ascii) {
        out.push(("unicode", "not supported: a character which is not ASCII in a source of Pro*COBOL read as UTF-8, also in a comment: \"Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code\" (Programmer's Guide 11.1, B28428-03, 4-30; 26, GUID-E8EED541); read a source in Shift_JIS or EUC with --encoding".to_string(), true));
        return (out, false);
    }
    // The columns of each character in bytes of the encoding of the source: Pro*COBOL counts bytes (the
    // user's decision of 2026-12-22, on indirect evidence: bugs 265143 and 606918, Pro*C COMP_CHARSET,
    // GUID-776F3ADD), and so does Cobaltite in a source of Pro*COBOL, in UTF-8 too (`Dialect::counts_bytes`).
    let encoding = line.encoding.unwrap_or("UTF-8");
    let mut columns = Vec::with_capacity(line.text.len());
    let mut byte = 0;
    for &c in line.text {
        let bytes = match c.is_ascii() {
            true => 1,
            // U+FFFD stands for bytes which were no character of the encoding, also of UTF-8.
            false => match cobaltite_core::util::encoded_length(c, line.encoding) {
                Some(bytes) => bytes,
                None => {
                    let what = match utf8 {
                        true => "bytes which are no character of UTF-8".to_string(),
                        false => format!("bytes which are no character of {encoding}, a character which {encoding} does not have, or one which sequences of bytes of different lengths stand for"),
                    };
                    out.push(("bytes", format!("not supported: U+{:04X} in a line of Pro*COBOL, {what}: how many bytes they are, and so the column of the text after them, is not known, and Pro*COBOL counts columns in bytes (the user's decision of 2026-12-22; docs/evidence/sql.md, procobol-multibyte-columns)", c as u32), true));
                    return (out, false);
                }
            },
        };
        columns.push((byte + 1, byte + bytes));
        byte += bytes;
    }
    let (_, last) = columns[end];
    let ireclen = lines.ireclen as usize;
    if last > ireclen {
        out.push(("IRECLEN", format!("not supported: text in column {last} of a line of Pro*COBOL, beyond IRECLEN={ireclen}, \"the record length of the input file\" (26, GUID-251BA944; 10.2, 14-19), as no page tells what Pro*COBOL does with it"), true));
    } else if lines.variable && last > 250 {
        out.push(("IRECLEN", format!("not supported: text in column {last} of a line of Pro*COBOL, beyond column 250, where the format VARIABLE of Cobaltite ends (docs/dialects/compatibility/README.md), though IRECLEN={ireclen} goes on; no page of Oracle gives that limit"), true));
    }
    // In a block in FIXED, but for a comment line: each character on one side of the ends of areas which
    // change what Pro*COBOL reads (see `straddle`).
    if !(line.in_block && format == "FIXED") {
        return (out, false);
    }
    if comment.is_some() {
        return (out, line.in_comment);
    }
    let span = |from: usize, to: usize| if from == to { format!("column {from}") } else { format!("columns {from} to {to}") };
    let (across, open) = straddle(line.text, &columns, line.in_comment);
    if let Some((from, to)) = across {
        let bytes = span(from, to);
        out.push(("multibyte", format!("not supported: a character of more than one byte in a line of EXEC SQL of Pro*COBOL in {bytes} counted in bytes of {encoding}, across the end of an area (Coding Areas, GUID-776F3ADD; 10.2, 2-8), as no guide tells in which area Pro*COBOL takes it"), true));
    }
    (out, open)
}

/// What is told of a tab in a line of a block outside the text of a comment line: the point
/// [`TAB_IN_SQL_LINE`] at the level of `lines.tabs`. Refused, with the text of the place and that of the
/// registry; or taken with `unguaranteed`, where the dialect gives the tab stops of the compiler, by which
/// the line was read already (SOURCETABSTOP of Micro Focus, HRCDRHCDIRCE), with the notice of the point
/// in the sink of the thread (`unspecified::note`), which the command line tells as a warning. Without such
/// a dialect `unguaranteed` has no tab stops to take, and the line is refused, with the code.
fn tab_refused(lines: InputLines) -> Option<String> {
    use crate::unspecified::{refusal_text, registry, Decision, Policy, Why};
    const PLACE: &str = "not supported: a tab in a line of EXEC SQL of Pro*COBOL, as no guide tells in which column the text after it is (Coding Areas, GUID-776F3ADD; IRECLEN, GUID-251BA944): they leave the format of input lines to the COBOL compiler (FORMAT, GUID-B054DAC4); only one after column 7 of a comment line, whose text is all comment, is taken (Comments, GUID-EA15DD4C)";
    // TAB_IN_SQL_LINE, written out, as the test of the registry finds the codes asked for by `decide("`.
    match registry().decide("USQ052", &Policy::all(lines.tabs)) {
        Decision::Refuse(r) => Some(r.with(PLACE)),
        Decision::Accept { notice, .. } if lines.compiler_tab_stops => {
            crate::unspecified::note(&notice);
            None
        }
        Decision::Accept { notice, .. } => {
            // The point is in the registry, as `decide` accepted it.
            let point = registry().point(&notice.code).expect("internal error: USQ052 accepted and not in the registry");
            // No level takes it in this dialect: the registry's text with that, and why after the place.
            let text = refusal_text(point, notice.level, Why::Refused, &[]);
            Some(format!("{PLACE}; {} takes the tab stops of the compiler, which only the dialect MF gives, by SOURCETABSTOP (HRCDRHCDIRCE); give --dialect MF, or remove the tab ({text})", notice.level))
        }
    }
}

/// The index in its text of the indicator of a comment line, `*` alone in column 7 counted in bytes
/// of the encoding: "COBOL comment lines start with an asterisk (*) in the indicator area" (Comments, 26,
/// GUID-EA15DD4C; 19c, 2.2.6, 2-10). `None` for other lines, and where the bytes of a character before it
/// are not known (which [`input_line_problems`] refuses).
fn comment_line(line: &InputLine) -> Option<usize> {
    let mut byte = 0;
    for (i, &c) in line.text.iter().enumerate() {
        let bytes = match c.is_ascii() {
            true => 1,
            false => cobaltite_core::util::encoded_length(c, line.encoding)?,
        };
        if byte + 1 == 7 {
            return (bytes == 1 && c == '*').then_some(i);
        }
        byte += bytes;
        if byte >= 7 {
            return None;
        }
    }
    None
}

/// The first character of a line of a block in FIXED which stands across an end of an area where the area
/// changes what Pro*COBOL reads, as its columns `from` and `to` in bytes (an ideographic space too, which
/// may stand across one), and whether the line leaves a comment `/* ... */` open. The line starts in one
/// when `in_comment`, left open by the lines before in the block.
/// - 6/7 and 7/8, the ends of the indicator area, anywhere.
/// - 72/73, the end of area B ("columns 73 through 80 are ignored", 8.0.5, 3-2; GUID-776F3ADD), but not in
///   an SQL comment: one of `/*` still open, or one of `--`, `*>` or `/*` which the line opens before it
///   outside a literal (Comments, 26, GUID-EA15DD4C; 19c, 2.2.6, 2-10). The comment means nothing whichever
///   bytes Pro*COBOL keeps of it. A literal goes on to a later line only by a continuation line with its
///   quotation mark (Continuation Lines, 26, GUID-11119814; 19c, 2.2.7, 2-10), which the scan from column 8
///   opens as well. After END-EXEC the text is COBOL, where comments are not those of SQL ("END-EXEC.
///   -- illegal Comment", GUID-EA15DD4C), so no comment is taken there.
/// - Not 11/12, the end of area A: the only rule of area A in a block is where the keyword EXEC begins,
///   "PCB-00403 EXEC statement cannot begin in Area A" (Error Messages 9.2, A96525-01, p. 43-19; 11.2,
///   E17766-03, p. 108-15), and a character of more than one byte is never its E, so it reads the same
///   in either area.
///
/// Only columns 8 to 72 open or close a comment, as Pro*COBOL ignores the others of the line. `--` right
/// after a word opens one, as in `:N--(note)`. Where the word goes on after it, it is a part of the name of a
/// host variable, `:A--B`; in another word nothing after it opens a comment, and the line is refused, not
/// taken, as the word may be the name of a paragraph.
fn straddle(text: &[char], columns: &[(usize, usize)], in_comment: bool) -> (Option<(usize, usize)>, bool) {
    let mut literal: Option<char> = None;
    let (mut comment, mut block_comment, mut ended) = (false, in_comment, false);
    let mut word = String::new();
    let mut skip = false;
    let mut first = None;
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    // In the name of a host variable, and right after its colon.
    let (mut host, mut colon) = (false, false);
    for (i, (&c, &(from, to))) in text.iter().zip(columns).enumerate() {
        let next = text.get(i + 1).copied();
        if first.is_none() && !c.is_ascii_whitespace() {
            let indicator = (from <= 6 && to >= 7) || (from <= 7 && to >= 8);
            let end_of_b = from <= 72 && to >= 73;
            if indicator || (end_of_b && !(comment || block_comment)) {
                first = Some((from, to));
            }
        }
        if skip {
            skip = false;
            continue;
        }
        if from < 8 || to > 72 || comment || ended {
            continue;
        }
        if let Some(d) = literal {
            if c == d {
                literal = None;
            }
            continue;
        }
        if block_comment {
            if c == '*' && next == Some('/') {
                block_comment = false;
                skip = true;
            }
            continue;
        }
        if is_word(c) && (c != '-' || !word.is_empty()) {
            if c == '-' && next == Some('-') {
                let mut rest = text.iter().zip(columns).skip(i).filter(|(_, (from, _))| *from <= 72).map(|(c, _)| *c);
                let goes_on = rest.find(|c| *c != '-').is_some_and(is_word);
                if !goes_on {
                    comment = true;
                    continue;
                }
                if !host {
                    ended = true;
                    continue;
                }
            }
            colon = false;
            word.push(c);
            if !next.is_some_and(is_word) {
                ended = word.eq_ignore_ascii_case("END-EXEC");
                word.clear();
            }
            continue;
        }
        host = c == ':' || (host && (c == '.' || (colon && c.is_ascii_whitespace())));
        colon = c == ':' || (colon && c.is_ascii_whitespace());
        match (c, next) {
            ('\'' | '"', _) => literal = Some(c),
            ('-', Some('-')) | ('*', Some('>')) => comment = true,
            ('/', Some('*')) => {
                block_comment = true;
                skip = true;
            }
            _ => {}
        }
    }
    (first, block_comment)
}

/// The micro options which [`OracleOptions`] has.
const MICRO: [&str; 7] = ["CLOSE_ON_COMMIT", "DECLARE_SECTION", "END_OF_FETCH", "DYNAMIC", "TYPE_CODE", "UNSAFE_NULL", "VARCHAR"];

/// The guide and page of an option of [`OracleOptions`], which say that it cannot be in the
/// program, with EXEC ORACLE OPTION. `None` for other options.
pub fn not_inline(name: &str) -> Option<&'static str> {
    Some(match name.to_uppercase().as_str() {
        "CLOSE_ON_COMMIT" => "10.2, 14-11",
        "DECLARE_SECTION" => "10.2, 14-13",
        "END_OF_FETCH" | "DYNAMIC" => "10.2, 14-14",
        "MODE" => "10.2, 14-22",
        "TYPE_CODE" => "10.2, 14-29",
        "ASSUME_SQLCODE" => "10.2, 14-9",
        "DBMS" => "10.2, 14-13",
        "NESTED" => "10.2, 14-23",
        "PICX" => "10.2, 14-25",
        "UNSAFE_NULL" => "10.2, 14-30",
        "VARCHAR" => "10.2, 14-31",
        "THREADS" => "10.2, 14-29",
        "COMMON_PARSER" => "11.1, 14-13",
        "FORMAT" => "10.2, 14-16; 26, GUID-B054DAC4",
        "IRECLEN" => "10.2, 14-19; 26, GUID-251BA944",
        "ORECLEN" => "10.2, 14-24; 26, GUID-0CB1B401",
        // "Cannot be entered inline" (CHARSET_PICX, CHARSET_PICN, DATE_FORMAT: "but not inline", "Can
        // only be entered on the command line or in a configuration file") on the pages of 26, 14.8.
        "ASACC" => "26, 14.8.1; 10.2, 14-9",
        "AUTO_CONNECT" => "26, 14.8.3; 10.2, 14-10",
        "CHARSET_PICX" => "26, 14.8.4; 10.2, 14-10",
        "CHARSET_PICN" => "26, 14.8.5; 10.2, 14-11",
        "DATE_FORMAT" => "26, 14.8.9; 10.2, 14-12",
        "HOST" => "26, 14.8.21; 11.1, 14-18",
        "INAME" => "26, 14.8.23; 11.1, 14-19",
        "LNAME" => "26, 14.8.27; 10.2, 14-19",
        "LRECLEN" => "26, 14.8.28",
        "NLS_LOCAL" => "26, 14.8.35; 10.2, 14-23",
        "ONAME" => "26, 14.8.36; 11.1, 14-25",
        "PAGELEN" => "26, 14.8.41; 11.1, 14-28",
        "USERID" => "26, 14.8.58; 10.2, 14-30",
        // A "command-line option" (11.2, E-18), without the asterisk of Table 14-2 (26).
        "CWH_SQL99" => "11.2, E-18, Table 14-2; 26, Table 14-2",
        _ => return None,
    })
}

/// The names of the options in the tables of options of the Programmer's Guides 8.0.5 to 26 (Table 14-2
/// of each), with FILE_ID, IMPLICIT_SVPT, MAX_ROW_INSERT, OUTLINE, OUTLNPREFIX, RUNOUTLINE and
/// STMT_CACHE, which only have their pages (26, 14.8), and COMP5 (see [`COMP5_REFUSED`]).
pub const OPTIONS: [&str; 63] = [
    "ASACC", "ASSUME_SQLCODE", "AUTO_CONNECT", "CHARSET_PICN", "CHARSET_PICX", "CLOSE_ON_COMMIT", "COMMON_PARSER", "COMP5", "CONFIG",
    "CWH_SQL99", "DATE_FORMAT", "DB2_ARRAY", "DBMS", "DECLARE_SECTION", "DEFINE", "DYNAMIC", "END_OF_FETCH", "ERRORS", "FILE_ID",
    "FIPS", "FORMAT", "HOLD_CURSOR", "HOST", "IMPLICIT_SVPT", "INAME", "INCLUDE", "IRECLEN", "LITDELIM", "LNAME", "LRECLEN", "LTYPE",
    "MAX_ROW_INSERT", "MAXLITERAL", "MAXOPENCURSORS", "MEMFORPREFETCH", "MODE", "NESTED", "NLS_LOCAL", "ONAME", "ORACA", "ORECLEN",
    "OUTLINE", "OUTLNPREFIX", "PAGELEN", "PICN_ENDIAN", "PICX", "PLAN_BASELINE", "PLAN_ENABLED", "PLAN_FIXED", "PLAN_PREFIX",
    "PLAN_RUN", "PREFETCH", "RELEASE_CURSOR", "RUNOUTLINE", "SELECT_ERROR", "SQLCHECK", "STMT_CACHE", "THREADS", "TYPE_CODE",
    "UNSAFE_NULL", "USERID", "VARCHAR", "XREF",
];

/// The name of [`OPTIONS`] which `name` stands for, by itself or as an abbreviation: "You can
/// abbreviate the names of options unless the abbreviation is ambiguous. For example, you cannot use
/// the abbreviation MAX because it might stand for MAXLITERAL or MAXOPENCURSORS" (Programmer's Guide
/// 26, 14.3; 10.2, 14-3). An abbreviation is resolved among the names of all the guides 8.0.5 to 26,
/// so one which only the options of an older release make unique (PIC for PICX before PICN_ENDIAN came
/// with 11.1) is refused as ambiguous; an option of a later release than the one given is refused where
/// the release is known ([`option_release`]). COMP-5 is COMP5, as the Getting Started for Windows writes it (9.0 to 10.2;
/// `comp5` in 8.1.6, see [`COMP5_REFUSED`]). `Err` is why `name` is no option, see [`unknown_option`].
pub fn option_name(name: &str) -> Result<&'static str, String> {
    let upper = match name.trim().to_uppercase() {
        name if name == "COMP-5" => "COMP5".to_string(),
        name => name,
    };
    if let Some(exact) = OPTIONS.iter().copied().find(|o| *o == upper) {
        return Ok(exact);
    }
    match OPTIONS.iter().copied().filter(|o| !upper.is_empty() && o.starts_with(upper.as_str())).collect::<Vec<_>>().as_slice() {
        [one] => Ok(*one),
        _ => Err(unknown_option(name)),
    }
}

/// The options whose values are only YES and NO (`{YES | NO}` on their pages and in Table 14-2 of the
/// Programmer's Guide 26, 14.7, 14.8). OUTLINE and PLAN_BASELINE are not of them, as they also take a
/// name (26, 14.8.39, 14.8.44); nor COMP5, which is refused whatever its value ([`COMP5_REFUSED`]).
pub const BOOLEAN: [&str; 25] = [
    "ASACC", "ASSUME_SQLCODE", "AUTO_CONNECT", "CLOSE_ON_COMMIT", "COMMON_PARSER", "CWH_SQL99", "DB2_ARRAY", "DECLARE_SECTION",
    "ERRORS", "FIPS", "HOLD_CURSOR", "IMPLICIT_SVPT", "NESTED", "NLS_LOCAL", "ORACA", "PLAN_ENABLED", "PLAN_FIXED", "PLAN_RUN",
    "RELEASE_CURSOR", "RUNOUTLINE", "SELECT_ERROR", "THREADS", "UNSAFE_NULL", "VARCHAR", "XREF",
];

/// The value of the option `name` (a full name, see [`option_name`]) as YES or NO where it is one of
/// [`BOOLEAN`] and `value` is TRUE, FALSE, 1 or 0: "Some options take Boolean values, which you can
/// represent with the strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0,
/// respectively. For example, the option ... SELECT_ERROR=YES is equivalent to ... SELECT_ERROR=TRUE or
/// ... SELECT_ERROR=1" (Programmer's Guide 26, 14.3; 10.2, 14-2; 8.0.5, the same; Precompilers 1.8,
/// chapter 6, "Precompiler Options"; so all the guides from 1.8 to 26). Any other value as given.
pub fn boolean_value(name: &str, value: &str) -> String {
    match (BOOLEAN.contains(&name), value.trim().to_uppercase().as_str()) {
        (true, "TRUE" | "1") => "YES".to_string(),
        (true, "FALSE" | "0") => "NO".to_string(),
        _ => value.to_string(),
    }
}

/// The options at each level with the full name of each one whose name is an abbreviation (see
/// [`option_name`]) and YES or NO for TRUE, FALSE, 1 and 0 of an option of [`BOOLEAN`] (see
/// [`boolean_value`]), `NAME=VALUE` as given otherwise: those whose name is no option are refused
/// where they are taken ([`OracleOptions::of`]).
pub fn full_names(levels: &[&[String]]) -> Vec<Vec<String>> {
    let full = |option: &String| match option.split_once('=').map(|(name, value)| (option_name(name), value)) {
        Some((Ok(name), value)) => format!("{name}={}", boolean_value(name, value)),
        _ => option.clone(),
    };
    levels.iter().map(|level| level.iter().map(full).collect()).collect()
}

/// The name and value of an option of `EXEC ORACLE OPTION`, both in upper case: the full name of an
/// abbreviation ([`option_name`]), a name which is no option as written, and YES or NO for TRUE,
/// FALSE, 1 and 0 of an option of [`BOOLEAN`] ([`boolean_value`]).
pub fn inline_option(name: &str, value: &str) -> (String, String) {
    match option_name(name) {
        Ok(full) => (full.to_string(), boolean_value(full, value)),
        Err(_) => (name.to_string(), value.to_string()),
    }
}

/// Why `name` is no option of [`OPTIONS`] (see [`option_name`]): in none of the tables of options, or an
/// ambiguous abbreviation, which Pro*COBOL does not allow (26, 14.3; 10.2, 14-3). Only for names which
/// `option_name` does not resolve: it panics for an option or a unique abbreviation.
pub fn unknown_option(name: &str) -> String {
    let name = name.trim().to_uppercase();
    let longer: Vec<&str> = OPTIONS.iter().copied().filter(|o| !name.is_empty() && o.starts_with(name.as_str())).collect();
    match longer.as_slice() {
        [] => format!("not supported: the option {name} of Pro*COBOL, which is in none of the tables of options of the Programmer's Guides 8.0.5 to 26 (26, 14.7, Table 14-2; 10.2, Table 14-2); options of a platform are in manuals of the platform (26, 14.7, the note before Table 14-2), which do not describe it"),
        [one] => unreachable!("{name} is {one} or an abbreviation of it, which option_name resolves: unknown_option is only for names which it does not resolve"),
        many => format!("the option {name} of Pro*COBOL is an ambiguous abbreviation of {}, which Pro*COBOL does not allow (Programmer's Guide 26, 14.3; 10.2, 14-3)", many.join(", ")),
    }
}

/// The release from which an option of [`OPTIONS`] is in Pro*COBOL, and the page of that release,
/// if not in all the guides 8.0.5 to 26 (their tables of options; COMMON_PARSER and MEMFORPREFETCH have
/// their own checks).
pub fn option_release(name: &str) -> Option<(u16, &'static str)> {
    Some(match name {
        "PREFETCH" => (801, "Programmer's Guide 9.2, xli, \"Release 8.1.3 New Features\"; 8.1.5, A-2"),
        "CHARSET_PICX" => (1002, "Programmer's Guide 10.2, 14-10"),
        "CHARSET_PICN" => (1002, "Programmer's Guide 10.2, 14-11"),
        "DB2_ARRAY" => (1101, "Programmer's Guide 11.1, 14-13"),
        "FILE_ID" => (1101, "Programmer's Guide 11.1, 14-18"),
        "IMPLICIT_SVPT" => (1101, "Programmer's Guide 11.1, 14-19"),
        "MAX_ROW_INSERT" => (1101, "Programmer's Guide 11.1, 14-22"),
        "OUTLINE" => (1101, "Programmer's Guide 11.1, 14-26"),
        "OUTLNPREFIX" => (1101, "Programmer's Guide 11.1, 14-27"),
        "PICN_ENDIAN" => (1101, "Programmer's Guide 11.1, 14-28"),
        "RUNOUTLINE" => (1101, "Programmer's Guide 11.1, 14-30"),
        "STMT_CACHE" => (1101, "Programmer's Guide 11.1, 14-34"),
        "CWH_SQL99" => (1102, "Programmer's Guide 11.2, What's New xxvii, Table 14-2"),
        "PLAN_BASELINE" | "PLAN_PREFIX" | "PLAN_RUN" | "PLAN_FIXED" | "PLAN_ENABLED" => (1201, "Programmer's Guide 12.1, 14-31, 14-32"),
        _ => return None,
    })
}

/// `name=value` as a message shows it: without the password of USERID.
pub fn shown(name: &str, value: &str) -> String {
    match name.eq_ignore_ascii_case("USERID") {
        true => "USERID=...".to_string(),
        false => format!("{name}={value}"),
    }
}

/// The options which change nothing that a program does with the value given, or which Cobaltite
/// refuses, each with its reason and page (Programmer's Guide 26, 14.8; the release of each, see
/// [`option_release`]). `name` and `value` in upper case. `None` for an option which is not one of
/// them. `Ok` does nothing:
/// - for the listing, the output files and the generated code: ASACC, LNAME, ONAME, LRECLEN up to
///   132, PAGELEN, LITDELIM ("Regardless of which delimiters are used in the Pro*COBOL source file",
///   26, 14.8.26), FILE_ID (SQLCTX of the generated file);
/// - for checks at precompile time: FIPS ("warning (not error) messages", 14.8.18), USERID (with
///   SQLCHECK=SEMANTICS, 14.8.58), OUTLINE, OUTLNPREFIX and the PLAN_ options, which write files of
///   SQL ([`outline_options`] checks how they go together);
/// - for speed: STMT_CACHE (14.8.55); IMPLICIT_SVPT, which only acts on buffered inserts, which
///   MAX_ROW_INSERT other than 0 asks for and which are refused;
/// - the defaults of AUTO_CONNECT, CHARSET_PICX, CHARSET_PICN, DATE_FORMAT, DB2_ARRAY, HOST,
///   MAX_ROW_INSERT, NLS_LOCAL and PICN_ENDIAN, which are what Cobaltite does.
///
/// `Err` is the reason: with "not supported:" where the value is one of the manual, without it where
/// the manual does not allow the value.
pub fn other_option(name: &str, value: &str) -> Option<Result<(), String>> {
    let yes_no = |page: &str| match value {
        "YES" | "NO" => Ok(()),
        v => Err(format!("{name}={v} is neither YES nor NO ({page})")),
    };
    let named = |page: &str| match value.is_empty() {
        true => Err(format!("{name} needs a name ({page})")),
        false => Ok(()),
    };
    let up_to = |max: u32, page: &str| match value.parse::<u32>() {
        Ok(n) if n <= max && value.bytes().all(|b| b.is_ascii_digit()) => Ok(n),
        _ => Err(format!("{name}={value} is not a number from 0 to {max} ({page})")),
    };
    let not_done = |default: &str, what: &str, page: &str| match value == default {
        true => Ok(()),
        false => Err(format!("not supported: the option {name}={value} of Pro*COBOL, as {what} ({page}); only the default {name}={default} is taken")),
    };
    Some(match name {
        "ASACC" => yes_no("26, 14.8.1"),
        "FIPS" => yes_no("26, 14.8.18"),
        "IMPLICIT_SVPT" => yes_no("26, 14.8.22"),
        "PLAN_FIXED" => yes_no("26, 14.8.47"),
        "PLAN_ENABLED" => yes_no("26, 14.8.48"),
        "LNAME" => named("26, 14.8.27"),
        "ONAME" => named("26, 14.8.36"),
        "USERID" => match value.is_empty() {
            true => Err("USERID needs username/password (26, 14.8.58)".to_string()),
            false => Ok(()),
        },
        "OUTLINE" => named("26, 14.8.39"),
        "OUTLNPREFIX" => named("26, 14.8.40"),
        "PLAN_BASELINE" => named("26, 14.8.44"),
        "PLAN_PREFIX" => named("26, 14.8.45"),
        "RUNOUTLINE" => yes_no("26, 14.8.52"),
        "PLAN_RUN" => yes_no("26, 14.8.46"),
        "FILE_ID" => up_to(65535, "26, 14.8.17").map(|_| ()),
        "STMT_CACHE" => up_to(65535, "26, 14.8.55").map(|_| ()),
        "LITDELIM" => match value {
            "APOST" | "QUOTE" => Ok(()),
            v => Err(format!("LITDELIM={v} is neither APOST nor QUOTE (26, 14.8.26)")),
        },
        "PAGELEN" => match value.parse::<u32>() {
            Ok(n) if n > 0 && value.bytes().all(|b| b.is_ascii_digit()) => Ok(()),
            _ => Err(format!("PAGELEN={value} is not a positive whole number (26, 14.8.41)")),
        },
        // "If you specify a value below the range, 80 is used instead. If you specify a value above the
        // range, an error occurs."
        "LRECLEN" => match value.parse::<u32>() {
            Ok(n) if n > 132 && value.bytes().all(|b| b.is_ascii_digit()) => Err(format!("LRECLEN={n} is above 132: \"If you specify a value above the range, an error occurs\" (26, 14.8.28)")),
            Ok(_) if value.bytes().all(|b| b.is_ascii_digit()) => Ok(()),
            _ => Err(format!("LRECLEN={value} is not a whole number (26, 14.8.28)")),
        },
        "MAX_ROW_INSERT" => match up_to(1000, "26, 14.8.30") {
            Ok(0) => Ok(()),
            Ok(_) => Err(format!("not supported: the option MAX_ROW_INSERT={value} of Pro*COBOL, as it buffers that many rows before it executes an INSERT (26, 14.8.30; 11.1, 14-22), which moves where an error of a row is told, and Cobaltite does not buffer them; only MAX_ROW_INSERT=0, the default, is taken")),
            Err(e) => Err(e),
        },
        "AUTO_CONNECT" => match value {
            "YES" => not_done("NO", "the program then logs on as OS_AUTHENT_PREFIX (OPS$) and the user's name of the system at its first executable SQL statement, which Cobaltite does not do", "26, 14.8.3; 10.2, 14-10"),
            _ => yes_no("26, 14.8.3"),
        },
        "CHARSET_PICX" => match value {
            "NCHAR_CHARSET" => not_done("DB_CHARSET", "the buffers of PIC X are then converted by the national character set of the server, which Cobaltite does not do", "26, 14.8.4; 10.2, 14-10"),
            "DB_CHARSET" => Ok(()),
            v => Err(format!("CHARSET_PICX={v} is neither NCHAR_CHARSET nor DB_CHARSET (26, 14.8.4)")),
        },
        "CHARSET_PICN" => match value {
            "DB_CHARSET" => not_done("NCHAR_CHARSET", "the buffers of PIC N are then converted by the database character set of the server, which Cobaltite does not do", "26, 14.8.5; 10.2, 14-11"),
            "NCHAR_CHARSET" => Ok(()),
            v => Err(format!("CHARSET_PICN={v} is neither NCHAR_CHARSET nor DB_CHARSET (26, 14.8.5)")),
        },
        // ISO, USA, EUR, JIS (Table 14-3) or a format model in apostrophes.
        "DATE_FORMAT" => not_done("LOCAL", "dates are then returned in the format of Table 14-3 or of the model given, which Cobaltite does not do", "26, 14.8.9, Table 14-3; 10.2, 14-12"),
        "DB2_ARRAY" => match value {
            "YES" => not_done("NO", "it turns on the array syntax of DB2 in INSERT and SELECT, which Cobaltite does not read", "26, 14.8.10; 11.1, 14-13"),
            _ => yes_no("26, 14.8.10"),
        },
        "HOST" => match value {
            "COBOL" => Ok(()),
            "COB74" => not_done("COBOL", "it is the COBOL of 1974, and no page tells what it changes", "26, 14.8.21; 11.1, 14-18"),
            _ => not_done("COBOL", "it is neither COBOL nor COB74, and \"Other values might be available on your platform\" points to manuals of a platform, which do not describe it", "26, 14.8.21"),
        },
        "NLS_LOCAL" => match value {
            "YES" => not_done("NO", "the runtime library then pads and strips the blanks of multibyte host variables itself, which Cobaltite does not do", "26, 14.8.35; 10.2, 14-23"),
            _ => yes_no("26, 14.8.35"),
        },
        "PICN_ENDIAN" => match value {
            "BIG" => Ok(()),
            "OS" => not_done("BIG", "PIC N is then bound as UCS2 in the byte order of the machine, and here PIC N is AL16UTF16", "26, 14.8.42; 11.1, 14-28"),
            v => Err(format!("PICN_ENDIAN={v} is neither BIG nor OS (26, 14.8.42)")),
        },
        "INAME" => Err("not supported: the option INAME of Pro*COBOL, the input file (26, 14.8.23; 11.1, 14-19): the source which Pro*COBOL reads is the one given to Cobaltite, so give that file to the command instead".to_string()),
        // Those of the command line are read before (`crate::oracle_config::with_files`); this is another place.
        "CONFIG" => Err(format!("not supported: the option CONFIG={value} of Pro*COBOL here, as it \"Can be entered only on the command line\" and \"You cannot nest configuration files\" (26, 14.8.8; 10.2, 14-4): give it as --precompiler-option, or in precompiler-options of a cobaltite.toml")),
        _ => return None,
    })
}

/// How OUTLINE, OUTLNPREFIX, RUNOUTLINE and the PLAN_ options go together and with SQLCHECK, `get`
/// giving the value of an option which counts, in upper case.
/// - OUTLINE other than NO, OUTLNPREFIX other than NONE (its default is written "no" too) and
///   RUNOUTLINE=YES need SQLCHECK=SEMANTICS or FULL, else "error will be generated" (26, 14.8.39,
///   14.8.40, 14.8.52); OUTLNPREFIX and RUNOUTLINE need OUTLINE too.
/// - RUNOUTLINE=YES then executes the CREATE OUTLINE statements "at the end of a successful
///   precompilation" (14.8.52), and PLAN_RUN=YES "Executes the generated SQL file" (14.8.46) of a plan
///   baseline, which PLAN_BASELINE other than NO asks for with SQLCHECK=FULL (else the options "are
///   ignored and a warning is thrown", 14.8.44): Cobaltite does not change the database so.
pub fn outline_options(get: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    let full = matches!(get("SQLCHECK").as_deref(), Some("SEMANTICS" | "FULL"));
    let outline = get("OUTLINE").filter(|v| v != "NO");
    if let (Some(v), false) = (&outline, full) {
        return Err(format!("OUTLINE={v} needs SQLCHECK=SEMANTICS or FULL: \"If sqlcheck=syntax/limited/none, then error will be generated\" (Programmer's Guide 26, 14.8.39)"));
    }
    if let Some(v) = get("OUTLNPREFIX").filter(|v| v != "NONE" && v != "NO") {
        if !full || outline.is_none() {
            return Err(format!("OUTLNPREFIX={v} needs SQLCHECK=SEMANTICS or FULL and OUTLINE: \"If sqlcheck=syntax/limited/none, and/or outline=false, then error will be generated\" (Programmer's Guide 26, 14.8.40)"));
        }
    }
    if get("RUNOUTLINE").as_deref() == Some("YES") {
        if !full || outline.is_none() {
            return Err("RUNOUTLINE=YES needs SQLCHECK=SEMANTICS or FULL and OUTLINE: \"The outline option should be set to true or category_name when runoutline is used\", else \"error will be generated\" (Programmer's Guide 26, 14.8.52)".into());
        }
        return Err("not supported: the option RUNOUTLINE=YES of Pro*COBOL, as the precompiler then executes the CREATE OUTLINE statements which it generates in the database (Programmer's Guide 26, 14.8.52; 11.1, 14-30), which Cobaltite does not do".into());
    }
    let baseline = get("PLAN_BASELINE").is_some_and(|v| v != "NO");
    if get("PLAN_RUN").as_deref() == Some("YES") && baseline && full {
        return Err("not supported: the option PLAN_RUN=YES of Pro*COBOL with PLAN_BASELINE and SQLCHECK=FULL, as the precompiler then executes the SQL file of the plan baseline in the database (Programmer's Guide 26, 14.8.46, 14.8.44; 12.1, 14-31), which Cobaltite does not do".into());
    }
    Ok(())
}

/// The value which MODE gives a micro option, if it gives it one (Table 14-1).
fn implied(mode: Mode, micro: &str) -> Option<&'static str> {
    Some(match (mode, micro) {
        (Mode::Ansi, "CLOSE_ON_COMMIT") => "YES",
        (Mode::Ansi14 | Mode::Ansi13, "CLOSE_ON_COMMIT") => "NO",
        (Mode::Oracle, "CLOSE_ON_COMMIT") => "NO",
        (Mode::Oracle, "DECLARE_SECTION") => "NO",
        (_, "DECLARE_SECTION") => "YES",
        (Mode::Oracle, "END_OF_FETCH") => "1403",
        (_, "END_OF_FETCH") => "100",
        (Mode::Ansi, "DYNAMIC" | "TYPE_CODE") => "ANSI",
        (Mode::Oracle, "DYNAMIC" | "TYPE_CODE") => "ORACLE",
        _ => return None,
    })
}

fn mode_of(value: &str) -> Option<Mode> {
    Some(match value {
        "ORACLE" => Mode::Oracle,
        "ANSI" | "ISO" => Mode::Ansi,
        "ANSI14" | "ISO14" => Mode::Ansi14,
        "ANSI13" | "ISO13" => Mode::Ansi13,
        _ => return None,
    })
}

impl OracleOptions {
    /// These options of [`OracleOptions::of`] for this release, which refuses those it does not have.
    /// `u16::MAX` where the release is not known yet (PREPROCESS(cobsql), see `cobsql::take`): then no
    /// option is refused by its release, and PREFETCH 10000 to 65535 with the text of 11.1 on, as every
    /// release refuses them (see [`prefetch`]).
    pub fn for_release(self, levels: &[&[String]], release: u16) -> Result<OracleOptions, String> {
        let levels = full_names(levels);
        // An option which the release does not have is refused wherever it is; of PREFETCH and
        // MEMFORPREFETCH only the value of the last one counts (26, 14.3.1), so only it is checked.
        let (mut last_prefetch, mut last_memforprefetch, mut last_sqlcheck) = (None, None, None);
        for (name, value) in levels.iter().flat_map(|l| l.iter()).filter_map(|o| o.split_once('=')) {
            let name = name.trim().to_uppercase();
            if name == "SQLCHECK" {
                last_sqlcheck = Some(value.trim().to_uppercase());
            }
            if name == "MEMFORPREFETCH" {
                if release < 1201 {
                    memforprefetch(value.trim(), release)?;
                }
                last_memforprefetch = Some(value.trim());
            }
            if name == "PREFETCH" {
                last_prefetch = Some(value.trim());
            }
            if let Some((from, page)) = option_release(&name).filter(|(from, _)| release < *from) {
                return Err(format!("{name} is only in Pro*COBOL from {}.{} on ({page}), and this is {}.{}", from / 100, from % 100, release / 100, release % 100));
            }
        }
        if let Some(value) = last_prefetch {
            prefetch(value, release)?;
        }
        if let Some(value) = last_memforprefetch {
            memforprefetch(value, release)?;
        }
        if let Some(value) = last_sqlcheck {
            only_how("SQLCHECK", &value, release)?;
        }
        let levels: Vec<&[String]> = levels.iter().map(Vec::as_slice).collect();
        input_lines(&levels, Some(release))?;
        // Before 11.2 held cursors stay open at ROLLBACK, as CWH_SQL99=NO keeps them ("backward
        // compatible behavior", 11.2, What's New xxvii).
        Ok(OracleOptions { release, cwh_sql99: self.cwh_sql99 && release >= 1102, ..self })
    }

    /// The options at each level, `NAME=VALUE`, the lowest level first: those of the
    /// configuration, then those of the command line. Of the others, those of [`ONLY_HOW`] do
    /// nothing, [`other_option`] tells for each of its own whether it does nothing or why it is
    /// refused, and [`unknown_option`] why any other name is. A name may be an abbreviation
    /// ([`option_name`]).
    pub fn of(levels: &[&[String]]) -> Result<OracleOptions, String> {
        let full = full_names(levels);
        let levels: Vec<&[String]> = full.iter().map(Vec::as_slice).collect();
        // The last one of each name, with its level.
        let mut given: Vec<(String, String, usize)> = Vec::new();
        // Of PREFETCH and MEMFORPREFETCH only the last one counts (26, 14.3.1).
        let (mut last_prefetch, mut last_memforprefetch) = (None, None);
        const EXTRA: [&str; 9] = ["ASSUME_SQLCODE", "DBMS", "PICX", "SELECT_ERROR", "DEFINE", "COMMON_PARSER", "NESTED", "ORACA", "CWH_SQL99"];
        for (level, options) in levels.iter().enumerate() {
            for option in options.iter() {
                let Some((name, value)) = option.split_once('=') else {
                    return Err(format!("the option {option:?} of Pro*COBOL needs NAME=VALUE"));
                };
                let (name, value) = (name.trim().to_uppercase(), value.trim().to_uppercase());
                if name == "PREFETCH" {
                    last_prefetch = Some(value);
                    continue;
                }
                if name == "MEMFORPREFETCH" {
                    last_memforprefetch = Some(value);
                    continue;
                }
                // They do nothing, but SQLCHECK and the outline options go together, see
                // [`outline_options`].
                let other = other_option(&name, &value);
                if ONLY_HOW.contains(&name.as_str()) || other.is_some() {
                    given.retain(|(n, _, _)| *n != name);
                    given.push((name, value, level));
                    continue;
                }
                // How the lines are read, see [`input_lines`].
                if matches!(name.as_str(), "FORMAT" | "IRECLEN" | "ORECLEN" | "COMP5") {
                    continue;
                }
                // DEFINE is for the conditional precompilation, see [`define_symbols`].
                if name == "DEFINE" {
                    if value.is_empty() || value.split_whitespace().count() != 1 {
                        return Err(format!("DEFINE={value} needs one symbol (14-14)"));
                    }
                    continue;
                }
                // INCLUDE gives folders for EXEC SQL INCLUDE, each occurrence one, see [`include_folders`].
                if name == "INCLUDE" {
                    include_value(&value)?;
                    continue;
                }
                if name != "MODE" && name != "THREADS" && !MICRO.contains(&name.as_str()) && !EXTRA.contains(&name.as_str()) {
                    return Err(unknown_option(&name));
                }
                given.retain(|(n, _, _)| *n != name);
                given.push((name, value, level));
            }
        }
        // The release is not known yet: PREFETCH of 10000 to 65535, which the release tells the text
        // of, and MEMFORPREFETCH by release, see [`OracleOptions::for_release`].
        if let Some(value) = last_prefetch {
            if let Err(why) = prefetch(&value, u16::MAX) {
                if !(matches!(value.parse::<u32>(), Ok(10000..=65535)) && value.bytes().all(|b| b.is_ascii_digit())) {
                    return Err(why);
                }
            }
        }
        if let Some(value) = last_memforprefetch {
            memforprefetch(&value, u16::MAX)?;
        }
        // Only the occurrence which counts, the last one (26, 14.3.1), is checked.
        for (name, value, _) in &given {
            if let Some(decision) = other_option(name, value) {
                decision?;
            }
            only_how(name, value, u16::MAX)?;
        }
        let get = |name: &str| given.iter().find(|(n, _, _)| n == name);
        let (mode, mode_level) = match get("MODE") {
            Some((_, value, level)) => (mode_of(value).ok_or_else(|| format!("MODE={value} is not one of ORACLE, ANSI, ANSI14, ANSI13, ISO, ISO14, ISO13 (14-22)"))?, Some(*level)),
            None => (Mode::Oracle, None),
        };
        // A micro option counts unless MODE is at a higher level (14-3).
        let value = |micro: &str| -> String {
            let by_mode = implied(mode, micro).filter(|_| mode_level.is_some());
            match (get(micro), by_mode) {
                (Some((_, v, level)), Some(m)) => if Some(*level) >= mode_level { v.clone() } else { m.to_string() },
                (Some((_, v, _)), None) => v.clone(),
                (None, Some(m)) => m.to_string(),
                (None, None) => implied(Mode::Oracle, micro).unwrap_or("NO").to_string(),
            }
        };
        let counts = |micro: &str| get(micro).is_some_and(|(_, _, level)| mode_level.is_none_or(|m| *level >= m));
        let yes_no = |micro: &str| match value(micro).as_str() {
            "YES" => Ok(true),
            "NO" => Ok(false),
            v => Err(format!("{micro}={v} is neither YES nor NO")),
        };
        let one_of = |micro: &str| match value(micro).as_str() {
            "ANSI" => Ok(true),
            "ORACLE" => Ok(false),
            v => Err(format!("{micro}={v} is neither ORACLE nor ANSI")),
        };
        let end_of_fetch = match value("END_OF_FETCH").as_str() {
            "100" => 100,
            "1403" => 1403,
            v => return Err(format!("END_OF_FETCH={v} is neither 100 nor 1403 (14-14)")),
        };
        let plain = |name: &str| get(name).map(|(_, v, _)| v.clone());
        let plain_yes_no = |name: &str, default: bool| -> Result<bool, String> {
            match plain(name).as_deref() {
                None => Ok(default),
                Some("YES") => Ok(true),
                Some("NO") => Ok(false),
                Some(v) => Err(format!("{name}={v} is neither YES nor NO")),
            }
        };
        let dbms = match plain("DBMS").as_deref() {
            None | Some("NATIVE") => Dbms::Native,
            Some("V7") => Dbms::V7,
            Some("V8") => Dbms::V8,
            Some(v) => return Err(format!("DBMS={v} is not one of NATIVE, V7 and V8 (14-13)")),
        };
        let picx = match plain("PICX").as_deref() {
            None | Some("CHARF") => Picx::Charf,
            Some("VARCHAR2") => Picx::Varchar2,
            Some(v) => return Err(format!("PICX={v} is neither CHARF nor VARCHAR2 (14-25)")),
        };
        let close_on_commit_open = mode == Mode::Ansi14 && !counts("CLOSE_ON_COMMIT");
        let out = OracleOptions {
            mode,
            close_on_commit: yes_no("CLOSE_ON_COMMIT")? || close_on_commit_open,
            close_on_commit_open,
            declare_section: yes_no("DECLARE_SECTION")?,
            end_of_fetch,
            dynamic_ansi: one_of("DYNAMIC")?,
            type_code_ansi: one_of("TYPE_CODE")?,
            unsafe_null: yes_no("UNSAFE_NULL")?,
            varchar: yes_no("VARCHAR")?,
            assume_sqlcode: plain_yes_no("ASSUME_SQLCODE", false)?,
            dbms,
            picx,
            select_error: plain_yes_no("SELECT_ERROR", true)?,
            common_parser: plain_yes_no("COMMON_PARSER", false)?,
            nested: plain_yes_no("NESTED", true)?,
            threads: yes_no("THREADS")?,
            oraca: plain_yes_no("ORACA", false)?,
            cwh_sql99: plain_yes_no("CWH_SQL99", true)?,
            release: 2600,
        };
        if out.unsafe_null && mode != Mode::Oracle {
            return Err("UNSAFE_NULL=YES is allowed only with MODE=ORACLE (14-30)".into());
        }
        if out.type_code_ansi && !out.dynamic_ansi {
            return Err("TYPE_CODE=ANSI is allowed only with DYNAMIC=ANSI (10-9)".into());
        }
        outline_options(plain)?;
        input_lines(&levels, None)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(config: &[&str], line: &[&str]) -> Result<OracleOptions, String> {
        let config: Vec<String> = config.iter().map(|s| s.to_string()).collect();
        let line: Vec<String> = line.iter().map(|s| s.to_string()).collect();
        OracleOptions::of(&[&config, &line])
    }

    #[test]
    fn mode_and_micro_options() {
        assert_eq!(of(&[], &[]), Ok(OracleOptions::default()));
        let ansi = of(&["mode=ansi"], &[]).unwrap();
        assert_eq!((ansi.close_on_commit, ansi.declare_section, ansi.end_of_fetch, ansi.dynamic_ansi, ansi.type_code_ansi), (true, true, 100, true, true));
        // The examples of 14-3.
        assert_eq!(of(&["MODE=ANSI", "END_OF_FETCH=1403"], &[]).unwrap().end_of_fetch, 1403);
        assert_eq!(of(&["END_OF_FETCH=1403"], &["MODE=ANSI"]).unwrap().end_of_fetch, 100);
        assert_eq!(of(&["MODE=ANSI"], &["END_OF_FETCH=1403"]).unwrap().end_of_fetch, 1403);
        let ansi14 = of(&["MODE=ISO14"], &[]).unwrap();
        assert_eq!((ansi14.mode, ansi14.close_on_commit, ansi14.end_of_fetch, ansi14.dynamic_ansi), (Mode::Ansi14, true, 100, false));
        assert!(!of(&["MODE=ANSI14", "CLOSE_ON_COMMIT=NO"], &[]).unwrap().close_on_commit);
        // Whether COMMIT closes all cursors is open only with MODE=ANSI14 or ISO14 without a CLOSE_ON_COMMIT which counts
        // (LNPCB-GUID-F6D78EC6 against Table 14-1, LNPCB-GUID-B8F5D2F9): one of a lower level does not (14-3).
        let open = |config: &[&str], line: &[&str]| of(config, line).unwrap().close_on_commit_open;
        assert!(open(&["MODE=ANSI14"], &[]) && open(&["MODE=ISO14"], &[]) && open(&["CLOSE_ON_COMMIT=YES"], &["MODE=ANSI14"]));
        for given in ["CLOSE_ON_COMMIT=YES", "CLOSE_ON_COMMIT=NO"] {
            assert!(!open(&["MODE=ANSI14", given], &[]) && !open(&["MODE=ANSI14"], &[given]), "{given}");
        }
        assert!(!open(&[], &[]) && !open(&["MODE=ANSI"], &[]) && !open(&["MODE=ANSI13"], &[]) && !open(&["CLOSE_ON_COMMIT=YES"], &[]));
        assert!(!of(&["MODE=ANSI"], &["CLOSE_ON_COMMIT=NO"]).unwrap().close_on_commit);
        assert_eq!(of(&["DYNAMIC=ANSI"], &["MODE=ANSI13"]).unwrap().dynamic_ansi, true);
        // THREADS is not a micro option of MODE (14-29).
        assert!(of(&["THREADS=YES"], &[]).unwrap().threads);
        assert!(!of(&["MODE=ANSI"], &[]).unwrap().threads);
        assert!(of(&["THREADS=MAYBE"], &[]).is_err());
    }

    #[test]
    fn wrong_options() {
        assert_eq!(of(&["MODE=ANSI", "UNSAFE_NULL=YES"], &[]), Err("UNSAFE_NULL=YES is allowed only with MODE=ORACLE (14-30)".into()));
        assert_eq!(of(&["TYPE_CODE=ANSI"], &[]), Err("TYPE_CODE=ANSI is allowed only with DYNAMIC=ANSI (10-9)".into()));
        assert_eq!(of(&["VARCHAR=MAYBE"], &[]), Err("VARCHAR=MAYBE is neither YES nor NO".into()));
        assert_eq!(of(&["END_OF_FETCH=0"], &[]), Err("END_OF_FETCH=0 is neither 100 nor 1403 (14-14)".into()));
        assert!(of(&["MAXOPENCURSORS=20", "ORACA=NO"], &[]).is_ok());
        assert!(of(&["ORACA=NO"], &["ORACA=YES"]).unwrap().oraca);
        assert_eq!(of(&["ORACA=MAYBE"], &[]), Err("ORACA=MAYBE is neither YES nor NO".into()));
        assert!(!of(&[], &[]).unwrap().varchar);
        assert!(!of(&["MODE=ANSI"], &[]).unwrap().varchar);
        assert!(of(&["VARCHAR=YES"], &[]).unwrap().varchar);
        assert!(of(&["VARCHAR=YES"], &["MODE=ANSI"]).unwrap().varchar);
        assert!(of(&["MODE=ANSI"], &["VARCHAR=YES"]).unwrap().varchar);
    }

    #[test]
    fn other_options() {
        let d = of(&[], &[]).unwrap();
        assert_eq!((d.assume_sqlcode, d.dbms, d.picx, d.select_error, d.common_parser), (false, Dbms::Native, Picx::Charf, true, false));
        let o = of(&["DBMS=V7", "PICX=VARCHAR2"], &["SELECT_ERROR=NO", "ASSUME_SQLCODE=YES", "COMMON_PARSER=YES", "DEFINE=SITE2"]).unwrap();
        assert_eq!((o.assume_sqlcode, o.dbms, o.picx, o.select_error, o.common_parser), (true, Dbms::V7, Picx::Varchar2, false, true));
        assert_eq!(of(&["DBMS=V8"], &["DBMS=NATIVE"]).unwrap().dbms, Dbms::Native);
        assert!(d.nested && !of(&["NESTED=NO"], &[]).unwrap().nested);
        assert_eq!(of(&["DBMS=V6"], &[]), Err("DBMS=V6 is not one of NATIVE, V7 and V8 (14-13)".into()));
        assert_eq!(of(&["PICX=CHAR"], &[]), Err("PICX=CHAR is neither CHARF nor VARCHAR2 (14-25)".into()));
        assert_eq!(of(&["DEFINE="], &[]), Err("DEFINE= needs one symbol (14-14)".into()));
        let config = vec!["define=a".to_string()];
        let line = vec!["DEFINE=b".to_string(), "MODE=ANSI".to_string()];
        assert_eq!(define_symbols(&[&config, &line]), ["A", "B"]);
    }

    fn lines(options: &[&str], release: Option<u16>) -> Result<InputLines, String> {
        let options: Vec<String> = options.iter().map(|s| s.to_string()).collect();
        input_lines(&[&options], release)
    }

    /// COMP5=YES and COMP5=NO are refused: only the Getting Started for Windows describes COMP-5 of
    /// pcbcfg.cfg (10.2, A96113-04, 2-2), and the guides only point there (26, GUID-AFBB4EE2, GUID-1DC74BAF); from 26
    /// on it is not available on SPARC Solaris 64 bit (GUID-AFBB4EE2, GUID-2A80FF01).
    #[test]
    fn comp5_is_refused() {
        for value in ["YES", "NO", "yes"] {
            let refused = of(&[], &[&format!("COMP5={value}")]).unwrap_err();
            assert!(refused.contains("A96113-04, 2-2") && refused.contains("GUID-AFBB4EE2"), "{refused}");
        }
    }

    /// FORMAT (26, 14.8.19, GUID-B054DAC4; 10.2, 14-16): ANSI, the default, and VARIABLE from 11.1
    /// (11.1, 14-17); TERMINAL is refused, as the releases describe it in two ways (8.0.5, 3-2; 8.1.5,
    /// 2-12; 26, GUID-776F3ADD).
    #[test]
    fn format_values() {
        assert_eq!(lines(&[], None), Ok(InputLines::default()));
        assert_eq!(lines(&["FORMAT=ANSI"], Some(802)), Ok(InputLines { ascii_only: false, ..InputLines::default() }));
        assert!(lines(&["format=variable"], Some(1101)).unwrap().variable);
        assert!(lines(&["FORMAT=VARIABLE", "FORMAT=ANSI"], Some(2600)).is_ok_and(|l| !l.variable));
        let old = lines(&["FORMAT=VARIABLE"], Some(1002)).unwrap_err();
        assert!(old.contains("only in Pro*COBOL from 11.1 on (Programmer's Guide 11.1, 14-17") && old.contains("this is 10.2"), "{old}");
        let terminal = lines(&["FORMAT=TERMINAL"], None).unwrap_err();
        assert!(terminal.starts_with("not supported: FORMAT=TERMINAL") && terminal.contains("8.0.5, 3-2") && terminal.contains("GUID-776F3ADD"), "{terminal}");
        assert!(lines(&["FORMAT=FREE"], None).unwrap_err().contains("is not one of ANSI, TERMINAL and VARIABLE"));
        // Through the options of OracleOptions, and by the release.
        assert!(of(&["FORMAT=ANSI"], &["FORMAT=VARIABLE"]).is_ok());
        assert!(of(&["FORMAT=TERMINAL"], &[]).unwrap_err().contains("FORMAT=TERMINAL"));
        let options = vec!["FORMAT=VARIABLE".to_string()];
        assert!(OracleOptions::default().for_release(&[&options], 1002).is_err());
        assert!(OracleOptions::default().for_release(&[&options], 1101).is_ok());
    }

    /// IRECLEN (26, 14.8.25, GUID-251BA944; 10.2, 14-19): 80 by default, any positive number, not
    /// above ORECLEN (26, GUID-0CB1B401; 10.2, 14-24), whose default is 80. So the example IRECLEN=300 of
    /// "Flexible B Area Length" (GUID-B871F7A4) needs ORECLEN=300 too.
    #[test]
    fn ireclen_values() {
        assert_eq!(lines(&["IRECLEN=72"], None).unwrap().ireclen, 72);
        assert_eq!(lines(&["IRECLEN=300", "ORECLEN=300", "FORMAT=VARIABLE"], Some(2600)), Ok(InputLines { variable: true, ireclen: 300, ..InputLines::default() }));
        let above = lines(&["FORMAT=VARIABLE", "IRECLEN=300"], Some(2600)).unwrap_err();
        assert!(above.contains("IRECLEN=300 above ORECLEN=80") && above.contains("GUID-251BA944") && above.contains("GUID-0CB1B401"), "{above}");
        assert!(lines(&["ORECLEN=60"], None).unwrap_err().contains("IRECLEN=80 above ORECLEN=60"));
        for wrong in ["IRECLEN=0", "IRECLEN=-1", "IRECLEN=X", "ORECLEN=+90"] {
            assert!(lines(&[wrong], None).unwrap_err().contains("is not a positive whole number"), "{wrong}");
        }
        assert!(of(&["IRECLEN=100", "ORECLEN=132"], &[]).is_ok());
        assert!(of(&["IRECLEN=100"], &[]).is_err());
    }

    /// The lines which Pro*COBOL reads: with FORMAT=ANSI only in the format FIXED, whose area B ends
    /// at column 72 as ANSI's does (26, Coding Areas, GUID-776F3ADD; 10.2, 2-8); with FORMAT=VARIABLE
    /// only in the format VARIABLE (GUID-B871F7A4); and no text past IRECLEN (GUID-251BA944), nor past
    /// column 250, where the format VARIABLE of Cobaltite ends.
    #[test]
    fn input_line_problems_by_format_and_ireclen() {
        let check = |lines: InputLines, format: &str, text: &str| {
            let text: Vec<char> = text.chars().collect();
            input_line_problems(lines, &InputLine { format, text: &text, in_block: false, tab: None, encoding: None, in_comment: false, in_copybook: false })
        };
        let only = |found: Vec<InputLineProblem>| -> (&'static str, String) {
            assert_eq!(found.len(), 1, "{found:?}");
            let (kind, text, refused) = found.into_iter().next().unwrap();
            assert!(refused, "{text}");
            (kind, text)
        };
        let col = |n: usize| format!("{}X", " ".repeat(n - 1));
        let ansi = InputLines::default();
        assert!(check(ansi, "FIXED", &col(80)).is_empty());
        assert!(check(ansi, "FIXED", "      ").is_empty());
        assert!(check(ansi, "FREE", "   ").is_empty());
        for format in ["FREE", "VARIABLE", "TANDEM"] {
            let (kind, text) = only(check(ansi, format, &col(10)));
            assert!(kind == "format" && text.contains(&format!("in the format {format} with FORMAT=ANSI")) && text.contains("GUID-776F3ADD"), "{text}");
        }
        let (kind, text) = only(check(ansi, "FIXED", &col(81)));
        assert!(kind == "IRECLEN" && text.contains("column 81") && text.contains("IRECLEN=80"), "{text}");
        // IRECLEN below 72 cuts area B too.
        let short = InputLines { ireclen: 60, ..InputLines::default() };
        assert!(check(short, "FIXED", &col(60)).is_empty());
        assert!(only(check(short, "FIXED", &col(61))).1.contains("text in column 61 of a line of Pro*COBOL, beyond IRECLEN=60"));
        let variable = InputLines { variable: true, ..InputLines::default() };
        assert!(check(variable, "VARIABLE", &col(80)).is_empty());
        assert!(only(check(variable, "VARIABLE", &col(81))).1.contains("beyond IRECLEN=80"));
        assert!(only(check(variable, "FIXED", &col(8))).1.contains("in the format FIXED with FORMAT=VARIABLE"));
        let long = InputLines { variable: true, ireclen: 300, ..InputLines::default() };
        assert!(check(long, "VARIABLE", &col(250)).is_empty());
        assert!(only(check(long, "VARIABLE", &col(251))).1.contains("beyond column 250, where the format VARIABLE of Cobaltite ends"));
    }

    /// A block of EXEC SQL which starts in a copybook of COPY: "Copy statements are not parsed by
    /// Pro*COBOL" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10), "only INCLUDEd files are
    /// precompiled" (8.0.5, 2-12). Only that is told of the line, whatever its columns.
    #[test]
    fn exec_sql_in_a_copybook_of_copy() {
        let text: Vec<char> = format!("{:<80}TOO LONG", "           EXEC SQL INCLUDE M END-EXEC.").chars().collect();
        let found = input_line_problems(InputLines::default(), &InputLine { format: "FREE", text: &text, in_block: true, tab: Some(0), encoding: None, in_comment: false, in_copybook: true });
        assert_eq!(found, [("copybook", EXEC_IN_COPYBOOK.to_string(), true)]);
        assert!(EXEC_IN_COPYBOOK.contains("GUID-0499C071") && EXEC_IN_COPYBOOK.contains("8.0.5, 2-12"));
    }

    /// How the columns are counted (the user's decision of 2026-12-22; docs/evidence/sql.md,
    /// procobol-multibyte-columns): a tab in a block of EXEC SQL is refused, as no page tells its
    /// column (GUID-776F3ADD, GUID-251BA944); columns 73 to 80 of a block are ignored, "columns 73
    /// through 80 are ignored" (Programmer's Guide 8.0.5, 3-2); a source in Shift_JIS or EUC counts
    /// bytes of its encoding, the unit of bugs 265143 and 606918 and of Pro*C COMP_CHARSET, for
    /// IRECLEN (GUID-251BA944) and the areas (GUID-776F3ADD); a source in UTF-8 has only ASCII from
    /// 11.1 on, comments included (11.1, B28428-03, 4-30; 26, GUID-E8EED541), and before counts its bytes as
    /// any other encoding, as Cobaltite reads a source of Pro*COBOL (`Dialect::counts_bytes`).
    #[test]
    fn input_line_problems_by_counting() {
        let check = |lines: InputLines, encoding: Option<&str>, text: &str, in_block: bool, tab: bool| {
            let tab = tab.then_some(0);
            let text: Vec<char> = text.chars().collect();
            input_line_problems(lines, &InputLine { format: "FIXED", text: &text, in_block, tab, encoding, in_comment: false, in_copybook: false })
        };
        let kinds = |found: Vec<InputLineProblem>| found.into_iter().map(|(k, _, refused)| (k, refused)).collect::<Vec<_>>();
        let only = |found: Vec<InputLineProblem>, kind: &str, part: &str| {
            assert!(found.len() == 1 && found[0].0 == kind && found[0].2 && found[0].1.contains(part), "{kind} {part}: {found:?}");
        };
        let ansi = InputLines::default();
        let old = InputLines { ascii_only: false, ..ansi };
        let sql = "           EXEC SQL DELETE FROM T WHERE ID = 1";
        assert!(check(ansi, None, sql, true, false).is_empty());
        assert_eq!(kinds(check(ansi, None, sql, true, true)), [("tab", true)]);
        assert_eq!(kinds(check(ansi, Some("Shift_JIS"), sql, true, true)), [("tab", true)]);
        assert!(check(ansi, None, sql, false, true).is_empty());
        // Columns 73 to 80: `OR X=2` there is left out silently; a sequence number too.
        let or = format!("{sql:<72}OR X=2");
        assert!(check(ansi, None, &or, true, false).is_empty());
        assert!(check(ansi, None, &or, false, false).is_empty());

        // UTF-8 from 11.1 on: only ASCII, in a comment too (GUID-E8EED541).
        let literal = |before: usize| format!("{:<before$}'テスト'", "           EXEC SQL SELECT A FROM T WHERE B =");
        only(check(ansi, None, &literal(60), true, false), "unicode", "GUID-E8EED541");
        only(check(ansi, Some("UTF-8"), "      * テスト", false, false), "unicode", "B28428-03, 4-30");
        assert!(lines(&[], Some(1101)).unwrap().ascii_only && lines(&[], None).unwrap().ascii_only);
        assert!(!lines(&[], Some(1002)).unwrap().ascii_only);
        // UTF-8 before 11.1: its bytes, as in Shift_JIS, for an area of a block and for IRECLEN.
        // `ééé` from column 8 is in bytes 8 to 13, each é in one area: taken, where the widths of Koopa
        // (columns 8 to 10) were once compared with the bytes and refused it. From column 9 the second é
        // is in bytes 11 and 12, across the end of area A, which changes nothing there: only the keyword
        // EXEC must begin in area B (PCB-00403, Error Messages 9.2, A96525-01, p. 43-19; 11.2, E17766-03,
        // p. 108-15).
        assert!(check(old, None, "       ééé EXEC SQL DELETE FROM T", true, false).is_empty());
        assert!(check(old, None, "        ééé EXEC SQL DELETE FROM T", true, false).is_empty());
        assert!(check(old, None, &literal(60), true, false).is_empty());
        only(check(old, None, &literal(64), true, false), "multibyte", "in columns 72 to 74 counted in bytes of UTF-8, across the end of an area");
        assert!(check(old, None, &literal(64), false, false).is_empty());
        assert!(check(old, None, &format!("{:<72}テス01", "           DISPLAY 'A'."), false, false).is_empty());
        only(check(old, None, &format!("{:<72}テスト01", "           DISPLAY 'A'."), false, false), "IRECLEN", "text in column 83 of a line of Pro*COBOL, beyond IRECLEN=80");

        // Shift_JIS: bytes as the columns of Cobaltite, so a sequence number in columns 73 to 80 after
        // Japanese text is where Pro*COBOL has it (GUID-776F3ADD, bug 265143).
        let sjis = Some("Shift_JIS");
        let numbered = format!("{}{}00000010", literal(60), " ".repeat(4));
        assert_eq!(numbered.chars().count(), 77);
        assert!(check(ansi, sjis, &numbered, true, false).is_empty());
        assert!(check(ansi, Some("EUC-JP"), &numbered, true, false).is_empty());
        only(check(ansi, sjis, &format!("{:<72}テストテ0", "           DISPLAY 'A'."), false, false), "IRECLEN", "text in column 81 of a line of Pro*COBOL, beyond IRECLEN=80");
        // EUC: a katakana of half width has two bytes and takes two columns, as Cobaltite reads the
        // source too (MF HRCDRHCDIRCH, HRLHLHINTR01U999; docs/evidence/micro-focus.md, euc-halfwidth-kana-columns): the
        // text after it moves into columns 73 to 80, which are ignored, and only one across the end of
        // an area is refused.
        let kana = |pad: usize| format!("{:<pad$}'{}'", "           EXEC SQL SELECT A FROM T WHERE B =", "ｱ".repeat(6));
        assert!(check(ansi, Some("EUC-JP"), &kana(63), true, false).is_empty());
        assert!(check(ansi, sjis, &kana(63), true, false).is_empty());
        only(check(ansi, Some("EUC-JP"), &kana(64), true, false), "multibyte", "in columns 72 to 73 counted in bytes of EUC-JP, across the end of an area");
        assert!(check(ansi, sjis, &kana(64), true, false).is_empty());
        only(check(ansi, Some("EUC-JP"), &format!("{:<70}{}", "           DISPLAY 'A'.", "ｱ".repeat(6)), false, false), "IRECLEN", "text in column 82 of a line of Pro*COBOL, beyond IRECLEN=80");
        // Bytes which were no character: their number, and so the column of the text after them, is not
        // known, and Pro*COBOL counts bytes (the user's decision of 2026-12-22; docs/evidence/sql.md,
        // procobol-multibyte-columns).
        only(check(ansi, sjis, "           DISPLAY '\u{FFFD}'.", false, false), "bytes", "U+FFFD");
        only(check(old, None, "           DISPLAY '\u{FFFD}'.", false, false), "bytes", "U+FFFD in a line of Pro*COBOL, bytes which are no character of UTF-8");
        // A character of full width across the end of an area, at 7 and 8 and at 72 and 73; at 11 and 12
        // it is taken (PCB-00403, A96525-01, p. 43-19).
        let across = format!("{:<71}テ", "           EXEC SQL SELECT A FROM T WHERE B =");
        only(check(ansi, sjis, &across, true, false), "multibyte", "in columns 72 to 73 counted in bytes of Shift_JIS, across the end of an area");
        assert!(check(ansi, sjis, &across, false, false).is_empty());
        only(check(ansi, sjis, "      テ   EXEC SQL", true, false), "multibyte", "in columns 7 to 8 counted in bytes");
        assert!(check(ansi, sjis, "          テ EXEC SQL", true, false).is_empty());
        assert!(check(ansi, sjis, "           テ EXEC SQL", true, false).is_empty());
        // An ideographic space across the end of an area moves the text after it as well.
        only(check(ansi, sjis, &format!("{:<71}\u{3000}X", "           EXEC SQL SELECT A FROM T WHERE B ="), true, false), "multibyte", "in columns 72 to 73 counted in bytes of Shift_JIS");
        only(check(ansi, sjis, "      \u{3000}   EXEC SQL", true, false), "multibyte", "in columns 7 to 8 counted in bytes");
        // Characters which an NEC and an IBM sequence of Shift_JIS stand for have two bytes either way.
        assert!(check(ansi, sjis, "      * \u{3231}\u{30C6}\u{30B9}\u{30C8}\u{2160}", false, false).is_empty());
        assert!(check(ansi, sjis, &format!("{:<60}'\u{3231}\u{2160}'", "           EXEC SQL SELECT A FROM T WHERE B ="), true, false).is_empty());
        // Spaces of ASCII after text which moved change nothing: UTF-8 before 11.1, padded to column 80.
        assert!(check(old, None, &format!("{:<74}", literal(60)), true, false).is_empty());
    }

    /// A tab in a line of a block is the point USQ052: no guide tells its column, and they leave the format of
    /// input lines to the compiler (Coding Areas, GUID-776F3ADD; FORMAT, GUID-B054DAC4). Refused at `refuse` and
    /// `measured` (no source for the precompiler); taken at `unguaranteed`, with the notice of the point, where the
    /// dialect gives the tab stops of the compiler (SOURCETABSTOP of Micro Focus, HRCDRHCDIRCE), else still refused.
    #[test]
    fn tab_in_a_line_of_a_block_is_point_usq052_guid_776f3add_guid_b054dac4() {
        use crate::unspecified::{take_reached, Level};
        let text: Vec<char> = "           EXEC SQL DELETE FROM T WHERE ID = 1".chars().collect();
        let check = |tabs: Level, compiler_tab_stops: bool| {
            let lines = InputLines { tabs, compiler_tab_stops, ..InputLines::default() };
            input_line_problems(lines, &InputLine { format: "FIXED", text: &text, in_block: true, tab: Some(20), encoding: None, in_comment: false, in_copybook: false })
        };
        take_reached();
        for (tabs, why) in [(Level::Refuse, "accepts it with unguaranteed)"), (Level::Measured, "measured was asked, but no source may be measured for SQL")] {
            for stops in [false, true] {
                let found = check(tabs, stops);
                assert!(found.len() == 1 && found[0].0 == "tab" && found[0].2, "{found:?}");
                assert!(found[0].1.contains("GUID-B054DAC4") && found[0].1.contains("(USQ052 unspecified.sql.tab-in-sql-line, unknown: ") && found[0].1.contains(why), "{found:?}");
            }
        }
        let found = check(Level::Unguaranteed, false);
        assert!(found.len() == 1 && found[0].1.contains("USQ052 unspecified.sql.tab-in-sql-line, unknown: ") && found[0].1.contains("only the dialect MF gives") && found[0].1.ends_with("; no level accepts it)"), "{found:?}");
        assert!(take_reached().is_empty());
        assert!(check(Level::Unguaranteed, true).is_empty());
        let reached = take_reached();
        assert!(reached.len() == 1 && reached[0].0.code == TAB_IN_SQL_LINE && reached[0].0.value == "compiler-tab-stops", "{reached:?}");
    }

    /// Comment lines of a block, by `*` in column 7 counted in bytes: "You can place COBOL comment
    /// lines within SQL statements. COBOL comment lines start with an asterisk (*) in the indicator area"
    /// (Comments, 26, GUID-EA15DD4C; 19c, 2.2.6, 2-10). All their text after column 7 is comment, so a
    /// character across 11/12 or 72/73 and a tab after column 7 change nothing; a tab before column 7
    /// still moves the indicator, and the line is refused as before (GUID-776F3ADD).
    #[test]
    fn pro_cobol_comment_lines_of_a_block_have_no_area_check() {
        let check = |text: &str, tab: Option<usize>| {
            let text: Vec<char> = text.chars().collect();
            input_line_problems(InputLines::default(), &InputLine { format: "FIXED", text: &text, in_block: true, tab, encoding: Some("Shift_JIS"), in_comment: false, in_copybook: false })
        };
        let kinds = |found: Vec<InputLineProblem>| found.into_iter().map(|(k, _, refused)| (k, refused)).collect::<Vec<_>>();
        // テ in columns 11 and 12, and in 72 and 73.
        assert!(check("      *   テスト", None).is_empty());
        // `/` in column 7 is not among them: GUID-EA15DD4C names only the asterisk, so the line is checked as
        // SQL text (11/12 is no end that changes anything; 72/73 is).
        assert!(check("      /   テスト", None).is_empty());
        assert_eq!(kinds(check(&format!("{:<71}テ", "      / COMMENT"), None)), [("multibyte", true)]);
        assert!(check(&format!("{:<71}テ", "      * COMMENT"), None).is_empty());
        assert_eq!(kinds(check(&format!("{:<71}テ", "             COMMENT"), None)), [("multibyte", true)]);
        // Column 7 in bytes: 顧客01 fills columns 1 to 6, so `*` is the indicator; 顧客0 leaves it in column 6. Both put テ in columns 72 and 73.
        assert!(check(&format!("{:<69}テ", "顧客01* COMMENT"), None).is_empty());
        assert_eq!(kinds(check(&format!("{:<69}テ", "顧客0* COMMENT"), None)), [("multibyte", true)]);
        // A character across 6/7 is refused in any line.
        assert_eq!(kinds(check("     顧* COMMENT", None)), [("multibyte", true)]);
        // A tab after column 7 of a comment line is taken; before it, or in SQL text, it is refused.
        assert!(check("      *  COMMENT", Some(8)).is_empty());
        assert!(check("      * COMMENT\tAFTER", Some(15)).is_empty());
        assert_eq!(kinds(check("      /  COMMENT", Some(8))), [("tab", true)]);
        assert_eq!(kinds(check("      *  COMMENT", Some(2))), [("tab", true)]);
        assert_eq!(kinds(check("           INTO :A FROM T", Some(18))), [("tab", true)]);
        // A comment line outside a block is not checked either way.
        let outside: Vec<char> = "      *  COMMENT".chars().collect();
        assert!(input_line_problems(InputLines::default(), &InputLine { format: "FIXED", text: &outside, in_block: false, tab: Some(2), encoding: None, in_comment: false, in_copybook: false }).is_empty());
    }

    /// A character across 72/73 in an SQL comment which the line opens, by `--`, `*>` or `/*` outside a
    /// literal (Comments, 26, GUID-EA15DD4C; 19c, 2.2.6, 2-10), reads the same whichever bytes Pro*COBOL
    /// keeps, as "columns 73 through 80 are ignored" (Programmer's Guide 8.0.5, 3-2). In a literal or a
    /// word it stays refused; a literal goes on only on a continuation line, from its quotation mark
    /// (Continuation Lines, 26, GUID-11119814; 19c, 2.2.7, 2-10). A line which starts in no comment (`in_comment`
    /// false) and opens none is refused, also after END-EXEC, where the text is COBOL; see the next test for comments over lines.
    #[test]
    fn pro_cobol_multibyte_across_72_in_an_sql_comment_is_read() {
        let check = |text: &str| {
            let text: Vec<char> = text.chars().collect();
            input_line_problems(InputLines::default(), &InputLine { format: "FIXED", text: &text, in_block: true, tab: None, encoding: Some("Shift_JIS"), in_comment: false, in_copybook: false })
        };
        let at_72 = |text: &str| format!("{text:<71}テ");
        for read in [
            "               INTO :A    -- COMMENT",
            "               INTO :A    *> COMMENT",
            "               /* COMMENT",
            "               INTO :A /* X */ B -- C",
            "               WHERE B = 'A''B' -- C",
            // Right after a word (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68: a word does not end with a hyphen).
            "               WHERE B = :A--(C)",
            "               WHERE B = :A--:C",
            "               WHERE B = :G.A-- C",
        ] {
            assert!(check(&at_72(read)).is_empty(), "{read}");
        }
        for refused in [
            "               WHERE B = 'A -- C",
            "               WHERE B = \"A -- C",
            "               /* A */ WHERE B = ",
            "      -        'A -- C",
            "               COMMENT ON THE LINE BEFORE",
            "               INTO :A - - C",
            "               INTO :A--C",
            "               INTO :G.A--C",
            "               GOTO A--C",
            "           END-EXEC. *> C",
            "           END-EXEC. -- C",
        ] {
            let found = check(&at_72(refused));
            assert!(found.len() == 1 && found[0].0 == "multibyte" && found[0].1.contains("in columns 72 to 73 counted in bytes of Shift_JIS"), "{refused}: {found:?}");
        }
    }

    /// A comment `/* ... */` of SQL goes on over lines of a block: "SQL statements can contain C-style comments
    /// (/* ... */)" (Comments, 26, GUID-EA15DD4C; 19c, 2.2.6, 2-10). [`input_line_check`] tells whether a line
    /// leaves one open, and the next line, started in it, reads a character across 72/73 in it ("columns 73
    /// through 80 are ignored", 8.0.5, 3-2). Columns 73 to 80 neither open nor close one; a comment line
    /// leaves it as it was; END-EXEC ends the SQL (GUID-EA15DD4C: "END-EXEC.    -- illegal Comment").
    #[test]
    fn pro_cobol_sql_comments_over_lines_of_a_block() {
        let check = |text: &str, in_comment: bool| {
            let text: Vec<char> = text.chars().collect();
            input_line_check(InputLines::default(), &InputLine { format: "FIXED", text: &text, in_block: true, tab: None, in_comment, encoding: Some("Shift_JIS"), in_copybook: false })
        };
        let at_72 = |text: &str| format!("{text:<71}テ");
        let sql = "           EXEC SQL SELECT A";
        assert_eq!(check(&format!("{sql} /* START"), false), (vec![], true));
        assert_eq!(check(&at_72("                  GOES ON"), true), (vec![], true));
        assert_eq!(check("      * A COMMENT LINE", true), (vec![], true));
        assert_eq!(check("", true), (vec![], true));
        assert_eq!(check("                  END */ FROM T", true), (vec![], false));
        assert_eq!(check("                  END */ /* AGAIN", true), (vec![], true));
        // Started outside one, the same line is refused.
        let (found, open) = check(&at_72("                  GOES ON"), false);
        assert!(found.len() == 1 && found[0].0 == "multibyte" && !open, "{found:?}");
        // Columns 73 to 80 are ignored, so `/*` there opens nothing, and `*/` there closes nothing.
        assert_eq!(check(&format!("{sql:<72}/* X"), false), (vec![], false));
        assert_eq!(check(&format!("{:<72}*/", "                  STILL"), true), (vec![], true));
        // In a literal, `/*` is no comment; END-EXEC ends what is open.
        assert_eq!(check(&format!("{sql} WHERE B = '/*'"), false), (vec![], false));
        assert_eq!(check("           END-EXEC. /* X", false), (vec![], false));
        // Outside a block, or in another format, nothing goes on.
        let text: Vec<char> = "           DISPLAY 'A'. /* X".chars().collect();
        assert!(!input_line_check(InputLines::default(), &InputLine { format: "FIXED", text: &text, in_block: false, tab: None, in_comment: false, encoding: None, in_copybook: false }).1);
    }

    fn released(options: &[&str], release: u16) -> Result<OracleOptions, String> {
        let options: Vec<String> = options.iter().map(|s| s.to_string()).collect();
        OracleOptions::of(&[&options]).and_then(|o| o.for_release(&[&options], release))
    }

    /// Options for the listing and the output files, which do nothing here (Pro*COBOL Developer's
    /// Guide 26, G44201-03): ASACC (14.8.1), LNAME (14.8.27), LRECLEN from 80 to 132, below 80 taken as
    /// 80, above "an error occurs" (14.8.28), ONAME (14.8.36), PAGELEN (14.8.41).
    #[test]
    fn listing_and_output_options_do_nothing() {
        let plain = of(&[], &[]).unwrap();
        for given in ["ASACC=YES", "ASACC=NO", "LNAME=prog.lis", "ONAME=prog.cob", "LRECLEN=132", "LRECLEN=80", "LRECLEN=40", "PAGELEN=66", "pagelen=1"] {
            assert_eq!(of(&[given], &[]), Ok(plain), "{given}");
        }
        assert_eq!(of(&["ASACC=MAYBE"], &[]), Err("ASACC=MAYBE is neither YES nor NO (26, 14.8.1)".into()));
        assert_eq!(of(&["LRECLEN=133"], &[]), Err("LRECLEN=133 is above 132: \"If you specify a value above the range, an error occurs\" (26, 14.8.28)".into()));
        assert!(of(&["LRECLEN=X"], &[]).unwrap_err().contains("is not a whole number (26, 14.8.28)"));
        assert!(of(&["PAGELEN=0"], &[]).unwrap_err().contains("PAGELEN=0 is not a positive whole number (26, 14.8.41)"));
        assert_eq!(of(&["LNAME="], &[]), Err("LNAME needs a name (26, 14.8.27)".into()));
        assert_eq!(of(&["ONAME="], &[]), Err("ONAME needs a name (26, 14.8.36)".into()));
    }

    /// Options which only check at precompile time or touch speed or the generated code: FILE_ID 0 to
    /// 65535 (26, 14.8.17), FIPS, whose flagger "issues warning (not error) messages" (14.8.18),
    /// LITDELIM, "Regardless of which delimiters are used in the Pro*COBOL source file" (14.8.26),
    /// STMT_CACHE 0 to 65535 (14.8.55), USERID (14.8.58), and IMPLICIT_SVPT, which only acts on a
    /// buffered insert (14.8.22).
    #[test]
    fn options_which_only_check_or_speed() {
        let plain = of(&[], &[]).unwrap();
        for given in ["FILE_ID=0", "FILE_ID=65535", "FIPS=YES", "FIPS=NO", "LITDELIM=APOST", "LITDELIM=QUOTE", "STMT_CACHE=0", "STMT_CACHE=65535", "USERID=scott/tiger@db", "IMPLICIT_SVPT=YES", "IMPLICIT_SVPT=NO"] {
            assert_eq!(of(&[], &[given]), Ok(plain), "{given}");
        }
        assert_eq!(of(&["FILE_ID=65536"], &[]), Err("FILE_ID=65536 is not a number from 0 to 65535 (26, 14.8.17)".into()));
        assert_eq!(of(&["STMT_CACHE=-1"], &[]), Err("STMT_CACHE=-1 is not a number from 0 to 65535 (26, 14.8.55)".into()));
        assert_eq!(of(&["LITDELIM=BOTH"], &[]), Err("LITDELIM=BOTH is neither APOST nor QUOTE (26, 14.8.26)".into()));
        assert_eq!(of(&["FIPS=2"], &[]), Err("FIPS=2 is neither YES nor NO (26, 14.8.18)".into()));
        // The password of USERID is not shown.
        assert_eq!(of(&["USERID="], &[]), Err("USERID needs username/password (26, 14.8.58)".into()));
        assert_eq!(shown("USERID", "SCOTT/TIGER"), "USERID=...");
        assert_eq!(shown("FIPS", "YES"), "FIPS=YES");
    }

    /// The default value is what Cobaltite does, any other is refused with its reason and page
    /// (26, 14.8.3, 14.8.4, 14.8.5, 14.8.9, Table 14-3, 14.8.10, 14.8.21, 14.8.30, 14.8.35, 14.8.42).
    #[test]
    fn default_values_accepted_others_refused() {
        let plain = of(&[], &[]).unwrap();
        for given in ["AUTO_CONNECT=NO", "CHARSET_PICX=DB_CHARSET", "CHARSET_PICN=NCHAR_CHARSET", "DATE_FORMAT=LOCAL", "DB2_ARRAY=NO", "HOST=COBOL", "MAX_ROW_INSERT=0", "NLS_LOCAL=NO", "PICN_ENDIAN=BIG"] {
            assert_eq!(of(&[given], &[]), Ok(plain), "{given}");
        }
        for (given, page) in [
            ("AUTO_CONNECT=YES", "26, 14.8.3; 10.2, 14-10"),
            ("CHARSET_PICX=NCHAR_CHARSET", "26, 14.8.4; 10.2, 14-10"),
            ("CHARSET_PICN=DB_CHARSET", "26, 14.8.5; 10.2, 14-11"),
            ("DATE_FORMAT=ISO", "26, 14.8.9, Table 14-3; 10.2, 14-12"),
            ("DATE_FORMAT=JIS", "26, 14.8.9, Table 14-3"),
            ("DATE_FORMAT='MONTH DD, YYYY'", "26, 14.8.9, Table 14-3"),
            ("DB2_ARRAY=YES", "26, 14.8.10; 11.1, 14-13"),
            ("HOST=COB74", "26, 14.8.21; 11.1, 14-18"),
            ("HOST=PLI", "26, 14.8.21"),
            ("MAX_ROW_INSERT=1000", "26, 14.8.30; 11.1, 14-22"),
            ("NLS_LOCAL=YES", "26, 14.8.35; 10.2, 14-23"),
            ("PICN_ENDIAN=OS", "26, 14.8.42; 11.1, 14-28"),
        ] {
            let why = of(&[], &[given]).unwrap_err();
            assert!(why.starts_with(&format!("not supported: the option {}", given.to_uppercase())) && why.contains(page), "{given}: {why}");
        }
        assert_eq!(of(&["MAX_ROW_INSERT=1001"], &[]), Err("MAX_ROW_INSERT=1001 is not a number from 0 to 1000 (26, 14.8.30)".into()));
        assert_eq!(of(&["AUTO_CONNECT=ON"], &[]), Err("AUTO_CONNECT=ON is neither YES nor NO (26, 14.8.3)".into()));
        assert!(of(&["CHARSET_PICX=UTF8"], &[]).unwrap_err().contains("is neither NCHAR_CHARSET nor DB_CHARSET (26, 14.8.4)"));
        // INAME and CONFIG, each with what to do instead (26, 14.8.23, 14.8.8).
        assert!(of(&["INAME=prog.pco"], &[]).unwrap_err().contains("(26, 14.8.23; 11.1, 14-19): the source which Pro*COBOL reads is the one given to Cobaltite"));
        assert!(of(&["CONFIG=my.cfg"], &[]).unwrap_err().contains("\"You cannot nest configuration files\" (26, 14.8.8; 10.2, 14-4)"));
    }

    /// INCLUDE= is taken at every level, empty too, each occurrence a folder for EXEC SQL INCLUDE
    /// in its order (Programmer's Guide 19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4); the
    /// list in parentheses of Pro*C/C++ is refused.
    #[test]
    fn include_option_guid_fede115b_29fe45d4() {
        let config = vec!["include=".to_string(), "INCLUDE=/u/Inc".to_string()];
        let line = vec!["INC=../copy".to_string(), "MODE=ANSI".to_string(), "INCLUDE=/v".to_string()];
        assert!(of(&["include="], &[]).is_ok());
        assert!(of(&["INCLUDE=/u/inc", "INCLUDE=/v"], &["INCLUDE=w"]).is_ok());
        assert_eq!(include_folders(&[&config, &line]), [vec!["/u/Inc".to_string()], vec!["../copy".to_string(), "/v".to_string()]]);
        let empty = vec!["include=".to_string()];
        assert_eq!(include_folders(&[&empty]), [Vec::<String>::new()]);
        assert!(of(&["INCLUDE=(/u,/v)"], &[]).unwrap_err().contains("a list in parentheses is the syntax of Pro*C/C++"));
        // Neither a value which counts once nor one which INAME or CONFIG refuse.
        assert_eq!(other_option("INCLUDE", "/U"), None);
    }

    /// OUTLINE, OUTLNPREFIX and RUNOUTLINE need SQLCHECK=SEMANTICS or FULL (26, 14.8.39, 14.8.40,
    /// 14.8.52); RUNOUTLINE=YES and PLAN_RUN=YES with a plan baseline execute statements in the
    /// database at precompile time (14.8.52, 14.8.46, 14.8.44), which is refused; the PLAN_ options
    /// without SQLCHECK=FULL "are ignored and a warning is thrown" (14.8.44).
    #[test]
    fn outline_and_plan_options() {
        let plain = of(&[], &[]).unwrap();
        for given in [&["OUTLINE=NO", "OUTLNPREFIX=NONE", "RUNOUTLINE=NO", "PLAN_RUN=NO"][..], &["SQLCHECK=SEMANTICS", "OUTLINE=YES"][..], &["SQLCHECK=FULL", "OUTLINE=CAT1", "OUTLNPREFIX=P1"][..],
            &["PLAN_BASELINE=MOD1", "PLAN_RUN=YES", "PLAN_PREFIX=P", "PLAN_FIXED=NO", "PLAN_ENABLED=NO"][..], &["SQLCHECK=FULL", "PLAN_BASELINE=MOD1", "PLAN_RUN=NO"][..], &["SQLCHECK=FULL", "PLAN_RUN=YES"][..]] {
            assert_eq!(of(given, &[]), Ok(plain), "{given:?}");
        }
        assert!(of(&["OUTLINE=YES"], &[]).unwrap_err().contains("OUTLINE=YES needs SQLCHECK=SEMANTICS or FULL: \"If sqlcheck=syntax/limited/none, then error will be generated\" (Programmer's Guide 26, 14.8.39)"));
        // The level of SQLCHECK which counts is the last one.
        assert!(of(&["SQLCHECK=SEMANTICS", "OUTLINE=YES"], &["SQLCHECK=SYNTAX"]).is_err());
        assert!(of(&["SQLCHECK=SEMANTICS", "OUTLNPREFIX=P"], &[]).unwrap_err().contains("(Programmer's Guide 26, 14.8.40)"));
        assert!(of(&["SQLCHECK=SEMANTICS", "RUNOUTLINE=YES"], &[]).unwrap_err().contains("RUNOUTLINE=YES needs SQLCHECK=SEMANTICS or FULL and OUTLINE"));
        assert!(of(&["SQLCHECK=SEMANTICS", "OUTLINE=YES", "RUNOUTLINE=YES"], &[]).unwrap_err().starts_with("not supported: the option RUNOUTLINE=YES of Pro*COBOL, as the precompiler then executes the CREATE OUTLINE statements"));
        assert!(of(&["SQLCHECK=FULL", "PLAN_BASELINE=YES", "PLAN_RUN=YES"], &[]).unwrap_err().contains("(Programmer's Guide 26, 14.8.46, 14.8.44; 12.1, 14-31)"));
        assert!(of(&["PLAN_FIXED=Y"], &[]).unwrap_err().contains("PLAN_FIXED=Y is neither YES nor NO (26, 14.8.47)"));
    }

    /// The options which a release does not have are refused for it: CHARSET_PICX and CHARSET_PICN
    /// from 10.2 (10.2, 14-10, 14-11), DB2_ARRAY, FILE_ID, IMPLICIT_SVPT, MAX_ROW_INSERT, OUTLINE,
    /// OUTLNPREFIX, PICN_ENDIAN, RUNOUTLINE, STMT_CACHE from 11.1 (11.1, 14-13 to 14-34), CWH_SQL99 from
    /// 11.2 (11.2, What's New xxvii), the PLAN_ options from 12.1 (12.1, 14-31, 14-32), PREFETCH from
    /// 8.1 (9.2, xli; 8.1.5, A-2).
    #[test]
    fn options_by_release() {
        for (given, from, before) in [
            ("CHARSET_PICX=DB_CHARSET", 1002, 1001),
            ("CHARSET_PICN=NCHAR_CHARSET", 1002, 1001),
            ("DB2_ARRAY=NO", 1101, 1002),
            ("FILE_ID=1", 1101, 1002),
            ("IMPLICIT_SVPT=NO", 1101, 1002),
            ("MAX_ROW_INSERT=0", 1101, 1002),
            ("OUTLINE=NO", 1101, 1002),
            ("OUTLNPREFIX=NONE", 1101, 1002),
            ("PICN_ENDIAN=BIG", 1101, 1002),
            ("RUNOUTLINE=NO", 1101, 1002),
            ("STMT_CACHE=10", 1101, 1002),
            ("CWH_SQL99=YES", 1102, 1101),
            ("PLAN_FIXED=YES", 1201, 1102),
            ("PREFETCH=1", 801, 800),
        ] {
            assert!(released(&[given], from).is_ok(), "{given}");
            assert!(released(&[given], 2600).is_ok(), "{given}");
            let why = released(&[given], before).unwrap_err();
            let name = given.split('=').next().unwrap();
            assert!(why.starts_with(&format!("{name} is only in Pro*COBOL from {}.{} on (Programmer's Guide", from / 100, from % 100)) && why.ends_with(&format!("this is {}.{}", before / 100, before % 100)), "{why}");
        }
        // Those of all guides have no release of their own.
        assert!(released(&["ASACC=YES", "FIPS=YES", "LITDELIM=APOST", "HOST=COBOL"], 800).is_ok());
        assert!(released(&["PLAN_FIXED=YES"], 1102).unwrap_err().contains("(Programmer's Guide 12.1, 14-31, 14-32)"));
    }

    /// PREFETCH by release: none before 8.1 (above); 0 to 9999 in 8.1.5 to 10.2, its one section in
    /// chapter 5 (10.2, 5-13); from 11.1 on that section and the one under Scrollable Cursors disagree,
    /// 9999 and 65535 (11.1, 5-13, 5-16; 26, 5.5.9, 5.6.3), and the page of the option gives no range
    /// (26, 14.8.50).
    #[test]
    fn prefetch_ranges_by_release() {
        for release in [801, 1002, 1101, 2600] {
            assert!(released(&["PREFETCH=9999"], release).is_ok(), "{release}");
            assert!(released(&["PREFETCH=65536"], release).unwrap_err().contains("PREFETCH=65536 is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13)"));
        }
        for value in ["10000", "65535"] {
            assert_eq!(prefetch(value, 1002), Err(format!("PREFETCH={value} is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13)")));
            for release in [1101, 2600] {
                let why = prefetch(value, release).unwrap_err();
                assert!(why.contains("(Programmer's Guide 11.1, 5-13; 26, 5.5.9)") && why.contains("(11.1, 5-16; 26, 5.6.3), which disagree") && why.contains("(26, 14.8.50)"), "{why}");
            }
        }
        assert_eq!(released(&["PREFETCH=10000"], 1002), Err("PREFETCH=10000 is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13)".into()));
        assert!(released(&["PREFETCH=10000"], 2600).unwrap_err().contains("which disagree"));
        assert!(released(&["PREFETCH=10000", "PREFETCH=10"], 2600).is_ok());
    }

    /// CWH_SQL99 (Programmer's Guide 11.2, What's New xxvii, Table 14-2, E-18; 26, Table 14-2, E.14):
    /// YES, the default from 11.2 on, closes held cursors at ROLLBACK; NO keeps them open, as all
    /// releases before 11.2 do; refused before 11.2 (above) and for any other value; not inline, as a
    /// "command-line option" (11.2, E-18) without the asterisk of Table 14-2.
    #[test]
    fn cwh_sql99_values() {
        assert!(OracleOptions::default().cwh_sql99);
        assert!(of(&[], &[]).unwrap().cwh_sql99);
        assert!(!of(&["CWH_SQL99=NO"], &[]).unwrap().cwh_sql99);
        assert!(of(&["CWH_SQL99=NO"], &["CWH_SQL99=YES"]).unwrap().cwh_sql99);
        assert!(released(&[], 1102).unwrap().cwh_sql99);
        assert!(!released(&[], 1101).unwrap().cwh_sql99);
        assert!(!released(&["CWH_SQL99=NO"], 2600).unwrap().cwh_sql99);
        assert_eq!(of(&["CWH_SQL99=MAYBE"], &[]), Err("CWH_SQL99=MAYBE is neither YES nor NO".into()));
        assert_eq!(not_inline("CWH_SQL99"), Some("11.2, E-18, Table 14-2; 26, Table 14-2"));
    }

    /// Every name which is no option is refused with the tables it was looked up in (26, 14.7, Table
    /// 14-2); an ambiguous abbreviation is refused, as Pro*COBOL refuses it: "you cannot use the
    /// abbreviation MAX because it might stand for MAXLITERAL or MAXOPENCURSORS" (26, 14.3; 10.2, 14-3).
    #[test]
    fn unknown_option_reason_names_its_page() {
        // Only the last of an option counts (26, 14.3.1), so only that one is checked.
        assert!(of(&["LRECLEN=200"], &["LRECLEN=100"]).is_ok());
        assert!(of(&["AUTO_CONNECT=YES", "AUTO_CONNECT=NO"], &[]).is_ok());
        assert!(of(&["AUTO_CONNECT=NO"], &["AUTO_CONNECT=YES"]).is_err());
        let why = of(&["NOSUCH=1"], &[]).unwrap_err();
        assert!(why.starts_with("not supported: the option NOSUCH of Pro*COBOL, which is in none of the tables of options of the Programmer's Guides 8.0.5 to 26 (26, 14.7, Table 14-2; 10.2, Table 14-2)"), "{why}");
        assert_eq!(of(&["MAX=10"], &[]), Err("the option MAX of Pro*COBOL is an ambiguous abbreviation of MAX_ROW_INSERT, MAXLITERAL, MAXOPENCURSORS, which Pro*COBOL does not allow (Programmer's Guide 26, 14.3; 10.2, 14-3)".into()));
        // Each name of the list is taken or refused by a rule of its own, never as unknown.
        for name in OPTIONS {
            for value in ["YES", "NO", "1", "X"] {
                let given = format!("{name}={value}");
                if let Err(why) = of(&[given.as_str()], &[]) {
                    assert!(!why.contains("in none of the tables") && !why.contains("abbreviation"), "{name}={value}: {why}");
                }
            }
        }
    }

    /// "You can abbreviate the names of options unless the abbreviation is ambiguous" (Programmer's
    /// Guide 26, 14.3; 10.2, 14-3): an abbreviation is the option it stands for, at every level and
    /// wherever the options are read (the lines, DEFINE, the release); an ambiguous one is refused, also
    /// one which only the options of an older release make unique (PIC: PICX, and PICN_ENDIAN from 11.1).
    #[test]
    fn option_abbreviations_by_14_3() {
        assert_eq!(option_name("SELECT_ERR"), Ok("SELECT_ERROR"));
        assert_eq!(option_name("sel"), Ok("SELECT_ERROR"));
        assert_eq!(option_name("MODE"), Ok("MODE"));
        assert_eq!(option_name("PLAN_R"), Ok("PLAN_RUN"));
        // As the Getting Started for Windows writes it (10.2, 2-2).
        assert_eq!(option_name("comp-5"), Ok("COMP5"));
        assert!(!of(&[], &["SELECT_ERR=NO"]).unwrap().select_error);
        assert!(of(&["SEL=YES"], &[]).unwrap().select_error);
        // MODE by its abbreviation on the command line is above MODE of the configuration (26, 14.3.1).
        assert_eq!(of(&["MODE=ANSI"], &["MOD=ORACLE"]).unwrap().mode, Mode::Oracle);
        assert_eq!(of(&["MO=ANSI"], &[]).unwrap().end_of_fetch, 100);
        // The values are checked as those of the full name.
        assert_eq!(of(&["AUTO=YES"], &[]), of(&["AUTO_CONNECT=YES"], &[]));
        assert!(of(&["AUTO=NO"], &[]).is_ok());
        // Ambiguous: the example of the page, and those which only an older release would make unique.
        assert_eq!(option_name("MAX"), Err("the option MAX of Pro*COBOL is an ambiguous abbreviation of MAX_ROW_INSERT, MAXLITERAL, MAXOPENCURSORS, which Pro*COBOL does not allow (Programmer's Guide 26, 14.3; 10.2, 14-3)".into()));
        for (name, of_names) in [("PIC", "PICN_ENDIAN, PICX"), ("FI", "FILE_ID, FIPS"), ("DB", "DB2_ARRAY, DBMS"), ("PLAN", "PLAN_BASELINE, PLAN_ENABLED, PLAN_FIXED, PLAN_PREFIX, PLAN_RUN")] {
            assert!(of(&[format!("{name}=1").as_str()], &[]).unwrap_err().contains(&format!("ambiguous abbreviation of {of_names}, which Pro*COBOL does not allow (Programmer's Guide 26, 14.3; 10.2, 14-3)")), "{name}");
        }
        // Wherever the options are read.
        let levels = |o: &[&str]| -> Vec<String> { o.iter().map(|s| s.to_string()).collect() };
        let given = levels(&["FORM=VARIABLE", "OREC=132", "IREC=100", "DEF=SITE2"]);
        assert!(input_lines(&[&given], Some(1101)).unwrap().variable);
        assert_eq!(input_lines(&[&given], None).unwrap().ireclen, 100);
        assert_eq!(define_symbols(&[&given]), ["SITE2"]);
        assert_eq!(full_names(&[&given]), [levels(&["FORMAT=VARIABLE", "ORECLEN=132", "IRECLEN=100", "DEFINE=SITE2"])]);
        assert_eq!(full_names(&[&levels(&["NOSUCH=1", "MAX=1", "XREF"])]), [levels(&["NOSUCH=1", "MAX=1", "XREF"])]);
        assert!(input_lines(&[&levels(&["FORM=VARIABLE"])], Some(1002)).unwrap_err().contains("FORMAT=VARIABLE is only in Pro*COBOL from 11.1 on"));
        assert_eq!(released(&["STMT=20"], 1002), Err("STMT_CACHE is only in Pro*COBOL from 11.1 on (Programmer's Guide 11.1, 14-34), and this is 10.2".into()));
        assert!(released(&["MEMFOR=100"], 1102).unwrap_err().contains("MEMFORPREFETCH is only in Pro*COBOL from 12.1 on"));
        assert!(released(&["PREF=10000"], 2600).unwrap_err().contains("which disagree"));
        assert!(released(&["CWH=NO"], 2600).is_ok_and(|o| !o.cwh_sql99));
    }

    /// Of PREFETCH and MEMFORPREFETCH, as of any option, only the last one counts (Programmer's Guide
    /// 26, 14.3.1), at one level or across them, so only its value is checked; an option which the
    /// release does not have is refused wherever it is (MEMFORPREFETCH from 12.1, 12.1 "Support for
    /// Prefetch By Memory"; PREFETCH from 8.1, 9.2, xli).
    #[test]
    fn prefetch_checked_at_the_last_one_by_14_3_1() {
        assert!(of(&["PREFETCH=X"], &["PREFETCH=10"]).is_ok());
        assert!(of(&["PREFETCH=X", "PREFETCH=10"], &[]).is_ok());
        assert!(of(&["PREFETCH=10"], &["PREFETCH=X"]).unwrap_err().contains("PREFETCH=X is not a number from 0 to 9999"));
        assert!(released(&["PREFETCH=10000", "PREFETCH=10"], 2600).is_ok());
        assert!(released(&["PREFETCH=X", "PREFETCH=10"], 1002).is_ok());
        assert!(released(&["PREFETCH=X", "PREFETCH=10"], 800).unwrap_err().contains("PREFETCH is only in Pro*COBOL from 8.1 on"));
        assert!(of(&["MEMFORPREFETCH=X"], &["MEMFORPREFETCH=100"]).is_ok());
        assert!(of(&["MEMFORPREFETCH=100"], &["MEMFORPREFETCH=X"]).unwrap_err().contains("MEMFORPREFETCH=X is not a number"));
        assert!(released(&["MEMFORPREFETCH=4294967295", "MEMFORPREFETCH=100"], 2600).is_ok());
        assert!(released(&["MEMFORPREFETCH=100", "MEMFORPREFETCH=4294967295"], 2600).unwrap_err().contains("not a number from 0 to 4294967294"));
        assert!(released(&["MEMFORPREFETCH=X", "MEMFORPREFETCH=100"], 1102).unwrap_err().contains("only in Pro*COBOL from 12.1 on"));
        // A release not known yet (u16::MAX): nothing is refused by its release, and 10000 to 65535 are
        // refused as every release refuses them (see `prefetch`).
        assert!(released(&["PLAN_RUN=NO", "MEMFORPREFETCH=1", "FORMAT=VARIABLE"], u16::MAX).is_ok());
        assert!(released(&["PREFETCH=10000"], u16::MAX).unwrap_err().contains("which disagree"));
    }

    /// "Some options take Boolean values, which you can represent with the strings YES or NO, TRUE or
    /// FALSE, or with the integer literals 1 or 0, respectively" (Programmer's Guide 26, 14.3; 10.2,
    /// 14-2; the same in every guide from 8.0.5 to 23 and in Precompilers 1.8, chapter 6): for every
    /// option of `{YES | NO}` TRUE and 1 are YES, FALSE and 0 are NO, at every level; other values are
    /// still refused, and options with other values (numbers, OUTLINE and PLAN_BASELINE, which also take
    /// a name) keep theirs.
    #[test]
    fn boolean_values_by_14_3() {
        assert!(BOOLEAN.iter().all(|b| OPTIONS.contains(b)));
        assert!(of(&["SELECT_ERROR=TRUE"], &[]).unwrap().select_error);
        assert!(!of(&["SELECT_ERROR=0"], &[]).unwrap().select_error);
        assert!(!of(&["select_error=false"], &[]).unwrap().select_error);
        assert!(of(&["SELECT_ERROR=NO"], &["SELECT_ERROR=1"]).unwrap().select_error);
        assert!(of(&["ORACA=1", "THREADS=TRUE"], &[]).is_ok_and(|o| o.oraca && o.threads));
        assert!(!released(&["CWH_SQL99=0"], 2600).unwrap().cwh_sql99);
        assert!(!of(&["MODE=ANSI", "CLOSE_ON_COMMIT=FALSE"], &[]).unwrap().close_on_commit);
        assert!(of(&["AUTO_CONNECT=1"], &[]).unwrap_err().starts_with("not supported: the option AUTO_CONNECT=YES of Pro*COBOL"));
        assert!(of(&["AUTO_CONNECT=0", "NLS_LOCAL=FALSE", "DB2_ARRAY=0", "FIPS=TRUE", "XREF=1", "ERRORS=0", "HOLD_CURSOR=TRUE", "RELEASE_CURSOR=FALSE"], &[]).is_ok());
        assert_eq!(of(&["SELECT_ERROR=2"], &[]), Err("SELECT_ERROR=2 is neither YES nor NO".into()));
        assert_eq!(of(&["SELECT_ERROR=Y"], &[]), Err("SELECT_ERROR=Y is neither YES nor NO".into()));
        // Each option of YES or NO takes them as YES and NO, abbreviated or not.
        for name in BOOLEAN {
            for (given, meant) in [("TRUE", "YES"), ("true", "YES"), ("1", "YES"), ("FALSE", "NO"), ("0", "NO")] {
                assert_eq!(of(&[format!("{name}={given}").as_str()], &[]), of(&[format!("{name}={meant}").as_str()], &[]), "{name}={given}");
            }
        }
        let levels = |o: &[&str]| -> Vec<String> { o.iter().map(|s| s.to_string()).collect() };
        let given = levels(&["MAXOPENCURSORS=1", "OUTLINE=1", "PLAN_BASELINE=TRUE", "PREFETCH=0", "SEL=true", "END_OF_FETCH=100", "NOSUCH=1"]);
        assert_eq!(full_names(&[&given]), [levels(&["MAXOPENCURSORS=1", "OUTLINE=1", "PLAN_BASELINE=TRUE", "PREFETCH=0", "SELECT_ERROR=YES", "END_OF_FETCH=100", "NOSUCH=1"])]);
        // Inline as well.
        assert_eq!(inline_option("SEL", "1"), ("SELECT_ERROR".to_string(), "YES".to_string()));
        assert_eq!(inline_option("ORACA", "FALSE"), ("ORACA".to_string(), "NO".to_string()));
        assert_eq!(inline_option("MAXOPENCURSORS", "1"), ("MAXOPENCURSORS".to_string(), "1".to_string()));
        assert_eq!(inline_option("NOSUCH", "1"), ("NOSUCH".to_string(), "1".to_string()));
    }

    /// The options which do nothing here take only the values of their pages (Programmer's Guide
    /// 19c): ERRORS, HOLD_CURSOR, RELEASE_CURSOR and XREF `{YES | NO}` (14.7.16 GUID-0D58D808, 14.7.20
    /// GUID-5E21903D, 14.7.51 GUID-79149A44, 14.7.60 GUID-0BB0AB4D), LTYPE `{LONG | SHORT | NONE}`
    /// (14.7.29 GUID-BF17B118), MAXLITERAL and MAXOPENCURSORS `integer` without a range (14.7.31
    /// GUID-EF5CB1FC, 14.7.32 GUID-19FB4C1D), SQLCHECK `{SEMANTICS | FULL | SYNTAX | LIMITED}` (14.7.54
    /// GUID-314BF652), with NONE only in 1.8 and 8.0.5 (7-35 of the guide 8.0.5). Only the occurrence
    /// which counts, the last one, is checked (26, 14.3.1).
    #[test]
    fn values_of_the_options_which_do_nothing() {
        assert!(of(&["ERRORS=NO", "HOLD_CURSOR=YES", "RELEASE_CURSOR=NO", "XREF=TRUE", "LTYPE=SHORT", "MAXLITERAL=132", "MAXOPENCURSORS=50", "SQLCHECK=FULL"], &[]).is_ok());
        assert!(of(&["LTYPE=NONE", "MAXLITERAL=0", "SQLCHECK=limited"], &[]).is_ok());
        assert_eq!(of(&["HOLD_CURSOR=MAYBE"], &[]), Err("HOLD_CURSOR=MAYBE is not one of YES, NO (Programmer's Guide 19c, 14.7.20, GUID-5E21903D)".into()));
        assert_eq!(of(&["RELEASE_CURSOR=2"], &[]), Err("RELEASE_CURSOR=2 is not one of YES, NO (Programmer's Guide 19c, 14.7.51, GUID-79149A44)".into()));
        assert_eq!(of(&["ERRORS=Y"], &[]), Err("ERRORS=Y is not one of YES, NO (Programmer's Guide 19c, 14.7.16, GUID-0D58D808)".into()));
        assert_eq!(of(&["XREF=LONG"], &[]), Err("XREF=LONG is not one of YES, NO (Programmer's Guide 19c, 14.7.60, GUID-0BB0AB4D)".into()));
        assert_eq!(of(&["LTYPE=FULL"], &[]), Err("LTYPE=FULL is not one of LONG, SHORT, NONE (Programmer's Guide 19c, 14.7.29, GUID-BF17B118)".into()));
        assert_eq!(of(&["MAXLITERAL=1K"], &[]), Err("MAXLITERAL=1K is not a whole number (MAXLITERAL=integer, Programmer's Guide 19c, 14.7.31, GUID-EF5CB1FC)".into()));
        assert_eq!(of(&["MAXOPENCURSORS=-5"], &[]), Err("MAXOPENCURSORS=-5 is not a whole number (MAXOPENCURSORS=integer, Programmer's Guide 19c, 14.7.32, GUID-19FB4C1D)".into()));
        assert_eq!(of(&["MAXOPENCURSORS="], &[]), Err("MAXOPENCURSORS= is not a whole number (MAXOPENCURSORS=integer, Programmer's Guide 19c, 14.7.32, GUID-19FB4C1D)".into()));
        assert!(of(&["SQLCHECK=MOST"], &[]).unwrap_err().starts_with("SQLCHECK=MOST is not one of SEMANTICS, FULL, SYNTAX, LIMITED, NONE (Programmer's Guide 19c, 14.7.54, GUID-314BF652"));
        // The last one counts: a wrong value before it is not checked.
        assert!(of(&["HOLD_CURSOR=MAYBE"], &["HOLD_CURSOR=YES"]).is_ok());
        // NONE by the release, which `of` does not know yet.
        assert!(released(&["SQLCHECK=NONE"], 800).is_ok());
        assert!(released(&["SQLCHECK=NONE"], 108).is_ok());
        assert!(released(&["SQLCHECK=NONE"], 1002).unwrap_err().starts_with("SQLCHECK=NONE is not of Pro*COBOL 10.2, whose SQLCHECK is SEMANTICS, FULL, SYNTAX or LIMITED from 8.1.5 on"));
        assert!(released(&["SQLCHECK=NONE"], 801).is_err());
        assert!(released(&["SQLCHECK=SEMANTICS"], 2600).is_ok());
        // Abbreviated, as any option (26, 14.3).
        assert_eq!(of(&["HOLD=2"], &[]), Err("HOLD_CURSOR=2 is not one of YES, NO (Programmer's Guide 19c, 14.7.20, GUID-5E21903D)".into()));
    }
}
