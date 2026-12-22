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
    /// HOLD: with MODE=ANSI14 and no CLOSE_ON_COMMIT which counts, 3-11 and 3-12 say that they
    /// close them, Table 14-1 that CLOSE_ON_COMMIT is NO.
    pub close_on_commit: bool,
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

/// The symbols which DEFINE= gives for conditional precompilation, in upper case (14-14).
pub fn define_symbols(levels: &[&[String]]) -> Vec<String> {
    let mut out = Vec::new();
    for level in levels {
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

/// The options which only tell how the precompiler works: for the listing, for messages, or
/// for how fast a program runs.
pub const ONLY_HOW: [&str; 8] = ["ERRORS", "HOLD_CURSOR", "LTYPE", "MAXLITERAL", "MAXOPENCURSORS", "RELEASE_CURSOR", "SQLCHECK", "XREF"];

/// PREFETCH (G 5-13, 14-26): how many rows an OPEN fetches ahead, which only saves round trips to
/// the server; it is off for LONG and LOB columns and does nothing for array fetches. No page of
/// the guides 8.1.5 to 26 says that it changes when an error of a row is reported, so it does
/// nothing here. `Err` is why `value` is not taken: every guide allows 0 to 9999, from 11.1 on the
/// section on scrollable cursors also up to 65535 (Programmer's Guide 11.1, 5-16), its page of
/// PREFETCH still only up to 9999 (11.1, 14-30).
pub fn prefetch(value: &str) -> Result<(), String> {
    match value.parse::<u32>() {
        Ok(0..=9999) if value.bytes().all(|b| b.is_ascii_digit()) => Ok(()),
        Ok(10000..=65535) if value.bytes().all(|b| b.is_ascii_digit()) => Err(format!(
            "PREFETCH={value} is beyond the 9999 of the page of PREFETCH (Programmer's Guide 11.1, 14-30) and within the 65535 of its section on scrollable cursors (11.1, 5-16), which disagree"
        )),
        _ => Err(format!("PREFETCH={value} is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13, 14-26)")),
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
}

fn ascii_only() -> bool {
    true
}

impl Default for InputLines {
    fn default() -> InputLines {
        InputLines { variable: false, ireclen: 80, ascii_only: true }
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
///   NLS_LANG by COMP_CHARSET, and GUID-776F3ADD leaves the format of lines to the compiler; evidence.md,
///   procobol-multibyte-columns): text after IRECLEN in bytes, and in a block in FIXED a character
///   across one of the ends of areas which change what Pro*COBOL reads (`straddle`). Cobaltite reads
///   the columns of a source in Shift_JIS or EUC as bytes too, as Micro Focus, IBM and GnuCOBOL count
///   them (evidence.md, euc-halfwidth-kana-columns), so a katakana of half width in EUC takes two columns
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
        out.push(("tab", "not supported: a tab in a line of EXEC SQL of Pro*COBOL, as no guide tells in which column the text after it is (Coding Areas, GUID-776F3ADD; IRECLEN, GUID-251BA944); only one after column 7 of a comment line, whose text is all comment, is taken (Comments, GUID-EA15DD4C)".to_string(), true));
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
                    out.push(("bytes", format!("not supported: U+{:04X} in a line of Pro*COBOL, {what}: how many bytes they are, and so the column of the text after them, is not known, and Pro*COBOL counts columns in bytes (the user's decision of 2026-12-22; evidence.md, procobol-multibyte-columns)", c as u32), true));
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
        out.push(("IRECLEN", format!("not supported: text in column {last} of a line of Pro*COBOL, beyond column 250, where the format VARIABLE of Cobaltite ends (compatibility.md), though IRECLEN={ireclen} goes on; no page of Oracle gives that limit"), true));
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
/// Only columns 8 to 72 open or close a comment, as Pro*COBOL ignores the others of the line. A word goes
/// on over a hyphen, so `--` in a word does not start a comment (and the line is refused, not taken).
fn straddle(text: &[char], columns: &[(usize, usize)], in_comment: bool) -> (Option<(usize, usize)>, bool) {
    let mut literal: Option<char> = None;
    let (mut comment, mut block_comment, mut ended) = (false, in_comment, false);
    let mut word = String::new();
    let mut skip = false;
    let mut first = None;
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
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
            word.push(c);
            if !next.is_some_and(is_word) {
                ended = word.eq_ignore_ascii_case("END-EXEC");
                word.clear();
            }
            continue;
        }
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
        _ => return None,
    })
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
    pub fn for_release(self, levels: &[&[String]], release: u16) -> Result<OracleOptions, String> {
        for (name, value) in levels.iter().flat_map(|l| l.iter()).filter_map(|o| o.split_once('=')) {
            if name.trim().eq_ignore_ascii_case("MEMFORPREFETCH") {
                memforprefetch(value.trim(), release)?;
            }
        }
        input_lines(levels, Some(release))?;
        Ok(OracleOptions { release, ..self })
    }

    /// The options at each level, `NAME=VALUE`, the lowest level first: those of the
    /// configuration, then those of the command line. Of the others only those of
    /// [`ONLY_HOW`] can be there, and they do nothing.
    pub fn of(levels: &[&[String]]) -> Result<OracleOptions, String> {
        // The last one of each name, with its level.
        let mut given: Vec<(String, String, usize)> = Vec::new();
        const EXTRA: [&str; 8] = ["ASSUME_SQLCODE", "DBMS", "PICX", "SELECT_ERROR", "DEFINE", "COMMON_PARSER", "NESTED", "ORACA"];
        for (level, options) in levels.iter().enumerate() {
            for option in options.iter() {
                let Some((name, value)) = option.split_once('=') else {
                    return Err(format!("the option {option:?} of Pro*COBOL needs NAME=VALUE"));
                };
                let (name, value) = (name.trim().to_uppercase(), value.trim().to_uppercase());
                if name == "PREFETCH" {
                    prefetch(&value)?;
                    continue;
                }
                // The release is not known yet: see [`OracleOptions::for_release`].
                if name == "MEMFORPREFETCH" {
                    memforprefetch(&value, u16::MAX)?;
                    continue;
                }
                if ONLY_HOW.contains(&name.as_str()) {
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
                if name != "MODE" && name != "THREADS" && !MICRO.contains(&name.as_str()) && !EXTRA.contains(&name.as_str()) {
                    return Err(format!("not supported: the option {name}={value} of Pro*COBOL"));
                }
                given.retain(|(n, _, _)| *n != name);
                given.push((name, value, level));
            }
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
        let out = OracleOptions {
            mode,
            close_on_commit: yes_no("CLOSE_ON_COMMIT")? || (mode == Mode::Ansi14 && !counts("CLOSE_ON_COMMIT")),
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
            release: 2600,
        };
        if out.unsafe_null && mode != Mode::Oracle {
            return Err("UNSAFE_NULL=YES is allowed only with MODE=ORACLE (14-30)".into());
        }
        if out.type_code_ansi && !out.dynamic_ansi {
            return Err("TYPE_CODE=ANSI is allowed only with DYNAMIC=ANSI (10-9)".into());
        }
        input_lines(levels, None)?;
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
    /// pcbcfg.cfg (10.2, A96113-04, 2-2), and the guides only point there (26, GUID-AFBB4EE2).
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
        assert_eq!(lines(&[], None), Ok(InputLines { variable: false, ireclen: 80, ascii_only: true }));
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
        assert_eq!(lines(&["IRECLEN=300", "ORECLEN=300", "FORMAT=VARIABLE"], Some(2600)), Ok(InputLines { variable: true, ireclen: 300, ascii_only: true }));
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

    /// How the columns are counted (the user's decision of 2026-12-22; evidence.md,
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
        // source too (MF HRCDRHCDIRCH, HRLHLHINTR01U999; evidence.md, euc-halfwidth-kana-columns): the
        // text after it moves into columns 73 to 80, which are ignored, and only one across the end of
        // an area is refused.
        let kana = |pad: usize| format!("{:<pad$}'{}'", "           EXEC SQL SELECT A FROM T WHERE B =", "ｱ".repeat(6));
        assert!(check(ansi, Some("EUC-JP"), &kana(63), true, false).is_empty());
        assert!(check(ansi, sjis, &kana(63), true, false).is_empty());
        only(check(ansi, Some("EUC-JP"), &kana(64), true, false), "multibyte", "in columns 72 to 73 counted in bytes of EUC-JP, across the end of an area");
        assert!(check(ansi, sjis, &kana(64), true, false).is_empty());
        only(check(ansi, Some("EUC-JP"), &format!("{:<70}{}", "           DISPLAY 'A'.", "ｱ".repeat(6)), false, false), "IRECLEN", "text in column 82 of a line of Pro*COBOL, beyond IRECLEN=80");
        // Bytes which were no character: their number, and so the column of the text after them, is not
        // known, and Pro*COBOL counts bytes (the user's decision of 2026-12-22; evidence.md,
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
        for read in ["               INTO :A    -- COMMENT", "               INTO :A    *> COMMENT", "               /* COMMENT", "               INTO :A /* X */ B -- C", "               WHERE B = 'A''B' -- C"] {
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
}
