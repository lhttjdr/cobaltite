//! `PREPROCESS(cobsql)` of Micro Focus, with which the compiler runs the precompiler of Oracle
//! (Pro\*COBOL) itself. The pages are those of Visual COBOL and Enterprise Developer 11.0 and 12.0
//! in English, which agree:
//!
//! - PREPROCESS(cobsql), qfm1742952511753: `{preprocess | p}(cobsql) [[[{cobsqltype|csqlt}=
//!   preCompiler] [COBSQLopts] {end-cobsql|end-c|end}] [PreCompilerOpts endp]]`. What is before END-C
//!   goes to COBSQL, what is between END-C and ENDP through COBSQL to the precompiler, what is after
//!   ENDP to the compiler; "COBSQL continues to process directives until it reaches endp".
//! - COBSQL Compiler Directive Options, vso1742952352784, and the page of each: COBSQLTYPE
//!   (pbg1742952534367), CSTART (ozg1742952534466), CSTOP (kzt1742952534548), DEBUGFILE
//!   (vcn1742952534646), DISPLAY (jpd1742952534727), HSFTRACE (tql1742952534905), KEEPCBL
//!   (lyg1742952535003), KEEPCOMP (vue1742952535100), MAKESYN (fcx1742952535182), SQLBGP
//!   (oxs1742952535268), SQLDEBUG (wqe1742952535351), STOPCHK (tjc1742952535447), TRACE
//!   (ury1742952535534), VERBOSE (onn1742952535631), XAID (rsu1742952535713).
//! - COBOL Directives, ysj1742952534248: BELL, BRIEF, CONFIRM, LIST and WARNING, which the compiler
//!   also passes to COBSQL.
//! - CSQL-I-003, xqe1742952536056: a COBSQLTYPE which is not set, wrong or obsolete makes COBSQL use
//!   Oracle; the message is shown when the last one is wrong.
//!
//! Here the directive is read and its options are checked; that the precompiler of Oracle is then
//! chosen before the source is parsed is done where the source is read.

use std::borrow::Cow;

use crate::{oracle, Platform};

/// What `PREPROCESS(cobsql)` told.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cobsql {
    /// The last COBSQLTYPE, if its value is not one which COBSQL knows: CSQL-I-003, "COBSQLTYPE is
    /// incorrect defaulting to Oracle" (xqe1742952536056). Oracle is used then, as without one.
    pub wrong_type: Option<String>,
    /// MAKESYN `Some(true)`, NOMAKESYN `Some(false)`, neither `None`, which is the default and converts all
    /// COMP and COMP-4 items of Working-Storage to COMP-5 (fcx1742952535182).
    pub makesyn: Option<bool>,
    /// KEEPCOMP, which overrides MAKESYN and NOMAKESYN (vue1742952535100, fcx1742952535182).
    pub keepcomp: bool,
    /// The options between END-C and ENDP, which COBSQL passes to Pro\*COBOL (qfm1742952511753), as
    /// on the command line of Pro\*COBOL: `MODE=ANSI`.
    pub precompiler_options: Vec<String>,
}

/// The directive in a line of directives: where `PREPROCESS(cobsql)` or `P"cobsql"` starts and ends.
pub(crate) fn find(text: &str) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'"' || c == b'\'' {
            // Not in a literal.
            i = text[i + 1..].find(c as char).map_or(bytes.len(), |end| i + 1 + end + 1);
            continue;
        }
        let at_start = i == 0 || bytes[i - 1].is_ascii_whitespace() || bytes[i - 1] == b',';
        if at_start {
            for name in ["PREPROCESS", "P"] {
                let Some(word) = text.get(i..i + name.len()).filter(|w| w.eq_ignore_ascii_case(name)) else { continue };
                let after = i + word.len();
                for (open, close) in [("(", ")"), ("\"", "\""), ("'", "'")] {
                    let argument = format!("{open}cobsql{close}");
                    if text.get(after..after + argument.len()).is_some_and(|a| a.eq_ignore_ascii_case(&argument)) {
                        let end = after + argument.len();
                        if text[end..].chars().next().is_none_or(|c| c.is_whitespace() || c == ',') {
                            return Some((i, end));
                        }
                    }
                }
            }
        }
        i += 1;
    }
    None
}

/// The words after `PREPROCESS(cobsql)`: those of COBSQL, those for the precompiler, and the text after
/// ENDP, which is for the compiler. Without ENDP there is no such text (qfm1742952511753).
pub(crate) fn split(rest: &str) -> (Vec<&str>, Vec<&str>, Option<&str>) {
    let (mut own, mut precompiler) = (Vec::new(), Vec::new());
    let mut is_own = true;
    let mut words = rest.split_whitespace();
    while let Some(word) = words.next() {
        if word.eq_ignore_ascii_case("ENDP") {
            // Where the word ends in `rest`.
            let end = word.as_ptr() as usize - rest.as_ptr() as usize + word.len();
            return (own, precompiler, Some(&rest[end..]));
        }
        if is_own && ["END-COBSQL", "END-C", "END"].iter().any(|e| word.eq_ignore_ascii_case(e)) {
            is_own = false;
        } else if is_own {
            own.push(word);
        } else {
            precompiler.push(word);
        }
    }
    (own, precompiler, None)
}

fn refused(what: &str, why: &str) -> String {
    format!("not supported: {what}, {why}")
}

/// Takes the options of COBSQL and those for the precompiler into `cobsql`. Gives why some are refused.
pub(crate) fn take(cobsql: &mut Cobsql, own: &[&str], precompiler: &[&str], platform: Option<Platform>) -> Vec<String> {
    let mut out = Vec::new();
    // Only the last COBSQLTYPE counts (xqe1742952536056).
    let mut last_type = None;
    for &word in own {
        let what = format!("the option {word} of COBSQL");
        if word.contains("==") {
            // `csqlt==ora` is of the command line of `cob` on UNIX (qfm1742952511753).
            out.push(refused(&what, "as the pages show == only in command lines of cob on UNIX, not in $SET or cobol.dir (qfm1742952511753)"));
            continue;
        }
        let (name, value) = match word.split_once('=') {
            Some((name, value)) => (name.to_ascii_uppercase(), Some(value)),
            None => (word.to_ascii_uppercase(), None),
        };
        // BELL, BRIEF, CONFIRM, LIST and WARNING are also directives of the compiler, with parameters.
        let bare = name.split(['(', '"', '\'']).next().unwrap_or_default().to_string();
        let has_parameter = bare.len() < name.len();
        let (no, base) = match bare.strip_prefix("NO") {
            Some(base) => (true, base),
            None => (false, bare.as_str()),
        };
        match (base, no, value.is_some() || has_parameter) {
            ("COBSQLTYPE" | "CSQLT", false, _) => last_type = Some(value.unwrap_or_default().to_ascii_uppercase()),
            // [NO]MAKESYN, [NO]KEEPCOMP: what they do to COMP items is taken where the program is checked.
            ("MAKESYN", _, false) => cobsql.makesyn = Some(!no),
            ("KEEPCOMP", _, false) => cobsql.keepcomp = !no,
            // [NO]{CSTOP|CSP}, default NOCSTOP (kzt1742952534548): the stop run module "that performs a rollback if the
            // application terminates abnormally". On Windows nothing to do here: every way of running a program already
            // ends with what it did not commit rolled back, as Oracle does for a program which "terminates unusually"
            // (Pro*COBOL Developer's Guide 26, 3.5, 3.6, 3.9). `run` and compiled programs (ODPI-C) and Java (JDBC)
            // never commit at the end, and the description keeps nothing after the run. Tests `cobsql_cstop` and
            // `cstop_abnormal_end_rolls_back_kzt1742952534548` (cobaltite-cli tests/oracle.rs).
            // [NO]{CSTART|CST}, default NOCSTART (ozg1742952534466): "Forces COBSQL to load the database support modules
            // at execution time", which only changes how the program is linked and loaded (zir1742952510930); on Windows
            // nothing to do here.
            // The Comments of both pages say "This directive is not available on UNIX", so each is refused there, in
            // each form, as the pages do not tell what COBSQL does with it; and where the rules do not tell the
            // platform. Tests `cobsql_cstop`, `cobsql_cstart`.
            ("CSTOP" | "CSP" | "CSTART" | "CST", _, false) => {
                let page = if matches!(base, "CSTOP" | "CSP") { "kzt1742952534548" } else { "ozg1742952534466" };
                let why = format!("as the Comments of its page say \"This directive is not available on UNIX\" ({page})");
                match platform {
                    Some(Platform::Windows) => {}
                    Some(Platform::Unix) => out.push(refused(&what, &why)),
                    None => out.push(refused(&what, &format!("{why}, and the rules do not tell the platform: {}", Platform::HOW_TO_SET))),
                }
            }
            // Only how COBSQL and the precompiler are run, what they show and keep, and how the program is linked:
            // DEBUGFILE (vcn1742952534646), DISPLAY (jpd1742952534727), HSFTRACE and its alias SMFTRACE
            // (tql1742952534905), SQLBGP (oxs1742952535268), STOPCHK (tjc1742952535447), TRACE (ury1742952535534), all
            // [NO]; KEEPCBL (lyg1742952535003), SQLDEBUG (wqe1742952535351) and VERBOSE (onn1742952535631) without NO.
            ("DEBUGFILE" | "DEB" | "DISPLAY" | "DIS" | "HSFTRACE" | "SMFTRACE" | "SQLBGP" | "STOPCHK" | "TRACE", _, false) => {}
            ("KEEPCBL" | "SQLDEBUG" | "VERBOSE", false, false) => {}
            ("KEEPCBL" | "SQLDEBUG" | "VERBOSE", true, false) => out.push(refused(&what, "as the syntax on its page has no NO form (lyg1742952535003, wqe1742952535351, onn1742952535631)")),
            // The directives of the compiler which it also passes to COBSQL (ysj1742952534248).
            // LIST and WARNING with a parameter as the compiler has them; ysj1742952534248 shows no `=` form.
            ("BELL" | "BRIEF" | "CONFIRM", _, false) | ("LIST" | "WARNING" | "WARNINGS", _, _) if value.is_none() => {}
            ("XAID", false, true) => out.push(refused(&what, "as it is for XARs of an Enterprise Server region (rsu1742952535713), which is not here")),
            _ => out.push(refused(
                &what,
                "as it is not an option of COBSQL in this form (vso1742952352784); COBSQL takes the directives before ENDP (qfm1742952511753)",
            )),
        }
    }
    // A COBSQLTYPE which is not SYBASE or INFORMIX-NEW makes COBSQL use Oracle (pbg1742952534367, xqe1742952536056).
    // The page lists only ORACLE, ORACLE8, SYBASE and INFORMIX-NEW (pbg1742952534367), so ORA and ORA8, which Oracle's guide
    // writes (Pro*COBOL 26ai, F.1.4) and the example of PREPROCESS(cobsql) has (csqlt=ora, qfm1742952511753), get the
    // remark of CSQL-I-003 and choose Oracle as any other wrong value.
    match last_type.as_deref() {
        Some(kind @ ("SYBASE" | "INFORMIX-NEW")) => out.push(refused(
            &format!("PREPROCESS(cobsql) with COBSQLTYPE={kind}"),
            "as only the precompiler of Oracle, Pro*COBOL, is here (pbg1742952534367)",
        )),
        None | Some("ORACLE" | "ORACLE8") => cobsql.wrong_type = None,
        Some(wrong) => cobsql.wrong_type = Some(wrong.to_string()),
    }
    if !precompiler.is_empty() {
        let options: Vec<String> = precompiler.iter().map(|o| o.to_string()).collect();
        // The release of Pro*COBOL is not known here: PREFETCH of 10000 to 65535 is refused as all releases
        // refuse it, and an option by its release where the release is known (OracleOptions::for_release).
        // The file of CONFIG= is read with the options of the other levels (crate::oracle_config).
        let is_config = |o: &str| o.split_once('=').is_some_and(|(name, _)| oracle::option_name(name) == Ok("CONFIG"));
        let own: Vec<String> = options.iter().filter(|o| !is_config(o)).cloned().collect();
        let checked = oracle::OracleOptions::of(&[&own]).and_then(|o| o.for_release(&[&own], u16::MAX).map(|_| ()));
        match checked {
            Ok(()) => cobsql.precompiler_options.extend(options),
            Err(why) => out.push(format!("{why} (passed by PREPROCESS(cobsql), qfm1742952511753)")),
        }
    }
    out
}

/// How the lines of a source are laid out, for [`leading_sets`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// The indicator in column 7, the text up to column 72.
    Fixed,
    /// The indicator in column 7, the text up to the end of the line.
    Variable,
    /// No columns.
    Free,
}

/// The column of the `$` of a line of directives of Micro Focus: "the $ character must be in column 7" ($SET
/// statements in source code, HHBUCHCOMP08 of Visual COBOL 11.0) in fixed and variable format, whose areas are those
/// of fixed format (Variable Format, OBGYGeKWSP4ZyaeXvNcpBQ of Visual COBOL 12.0); column 1, the indicator area, in
/// free format, where `$` marks a "special line (for example, directive, conditional compilation)" (Free Format,
/// qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0). Conditional compilation says the same of `$IF`, `$ELSE`, `$END` and
/// `$DISPLAY`: "a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source"
/// (HRLHLHCOMP0J of Enterprise Developer 2.1, dWJcfTu5q8~Ds0KaT3rEyw of Visual COBOL 11.0). The look before
/// parsing, the semantics and the reader all take it from here: the reader refuses a directive of Micro Focus with
/// its `$` elsewhere (`ProgramArea::with_dollar_column`, docs/evidence/micro-focus.md, mf-dollar-column).
pub fn dollar_column(layout: Layout) -> usize {
    match layout {
        Layout::Fixed | Layout::Variable => 7,
        Layout::Free => 1,
    }
}

/// The text after `$SET` of each line of directives at the start of a source, before its first line of
/// another kind: what the compiler takes before the program, so that PREPROCESS(cobsql), which makes the
/// precompiler of Oracle run (qfm1742952511753), is known before the source is parsed. The `$` is in column 7
/// in fixed and variable format (HHBUCHCOMP08 of Visual COBOL 11.0); in free format it is taken here only in
/// column 1. Columns are bytes of the source, as Micro Focus counts them (`Dialect::counts_bytes`), so column 72
/// ends where its 72nd byte does.
///
/// Blank lines, comment lines and `$DISPLAY` are passed over, and a `$SET` with SOURCEFORMAT changes the
/// layout of the lines after it. It ends at the first other line: a COPY, so that copybooks are not looked
/// into, and also `$IF` and `>>`, whose conditions are not worked out here. So what is found here is always
/// also found where the directives of the parsed source are checked; what is not found here and found there is
/// refused there.
///
/// The source is in `encoding`, as `--encoding` names it (None: UTF-8). The lines of directives are read
/// as its characters; bytes which are no character of it, and a character (or an escape sequence of ISO-2022-JP)
/// which column 72 of fixed format cuts in two, are refused with the line, never read as U+FFFD, which would stand
/// for another name.
pub fn leading_sets(text: &[u8], layout: Layout, encoding: Option<&str>) -> Result<Vec<String>, String> {
    let text = text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(text);
    sets_of_lines(text.split(|&b| b == b'\n').map(|line| Line { bytes: Cow::Borrowed(line), unknown: None }), layout, encoding)
}

/// [`leading_sets`] for the text of a source as an editor has it, not yet saved: each line is taken as the bytes
/// which it has in `encoding`, those which the file has when it is saved in it, so that columns are bytes as
/// they are in the file. A character which more than one code of the encoding stands for, all of the same length
/// (≒ or Ⅰ in Shift_JIS), is taken as the code which its encoder gives, which decodes to it again. Where the
/// bytes of a character are not known (U+FFFD, which an editor shows for bytes which are no character; one which
/// the encoding does not have; one whose codes differ in length), only the bytes before it are known: it is
/// refused only where it changes what is found, in columns 1 to 6 of fixed and variable format (as column 7 is
/// then not known) and in the text of a line of directives up to its end (column 72 in fixed format). In a
/// comment line, after column 72 or in the line which ends the look it does not count.
pub fn leading_sets_of_text(text: &str, layout: Layout, encoding: Option<&str>) -> Result<Vec<String>, String> {
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let stateful = is_stateful(encoding);
    let line = |line: &str| {
        let mut bytes = Vec::with_capacity(line.len());
        let mut unknown = None;
        let mut end = line.len();
        for (at, c) in line.char_indices() {
            match known_bytes(c, encoding) {
                Ok(b) => bytes.extend(b),
                Err(why) => {
                    (unknown, end) = (Some((c, why)), at);
                    break;
                }
            }
        }
        if stateful {
            // The code of each character depends on those before it: the known start is encoded as a whole, as
            // the file has it. ISO-2022-JP has no character of two codes, so that it is encoded when each of its
            // characters is.
            match cobaltite_core::util::encode_with(&line[..end], encoding) {
                Ok(whole) => bytes = whole,
                Err(c) => return Line { bytes: Cow::Owned(Vec::new()), unknown: Some((c, format!("is not encoded in {}: an internal error", shown(encoding)))) },
            }
            // The encoder goes back to ASCII at the end, which the file does not do before the character after it.
            if unknown.is_some() && bytes.ends_with(ESCAPE_TO_ASCII) {
                bytes.truncate(bytes.len() - ESCAPE_TO_ASCII.len());
            }
        }
        Line { bytes: Cow::Owned(bytes), unknown }
    };
    sets_of_lines(text.split('\n').map(line), layout, encoding)
}

/// ESC ( B of ISO-2022-JP, which goes back to ASCII.
const ESCAPE_TO_ASCII: &[u8] = b"\x1B(B";

/// Whether `encoding` is ISO-2022-JP (its labels in the WHATWG Encoding Standard), the one encoding read here
/// whose codes depend on those before them, by escape sequences.
fn is_stateful(encoding: Option<&str>) -> bool {
    encoding.is_some_and(|e| matches!(e.trim().to_ascii_lowercase().replace('_', "-").as_str(), "iso-2022-jp" | "csiso2022jp"))
}

/// The name of `encoding` in messages: UTF-8 where none is given.
fn shown(encoding: Option<&str>) -> &str {
    encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8")
}

/// The bytes of a character in `encoding`, or why they are not known.
fn known_bytes(c: char, encoding: Option<&str>) -> Result<Vec<u8>, String> {
    use cobaltite_core::util::{encoded_length, encoder_bytes};
    let shown = shown(encoding);
    if c == '\u{FFFD}' {
        return Err(format!("stands for bytes which are no character of {shown}"));
    }
    match (encoder_bytes(c, encoding), encoded_length(c, encoding)) {
        (Some(b), Some(n)) if b.len() == n => Ok(b),
        // As one of JIS X 0208 (two bytes) and of JIS X 0212 (three) in EUC-JP.
        (Some(_), _) => Err(format!("has codes of different lengths in {shown}")),
        // One which the encoding does not have, and one which its decoder reads and its encoder does not write, as
        // those only in JIS X 0212 of EUC-JP.
        _ => Err(format!("is not written by the encoder of {shown}, as the encoding does not have it or only reads it")),
    }
}

/// A line of a source: its bytes, and for the text of an editor the first character whose bytes are not known,
/// with why; `bytes` then ends before it.
struct Line<'a> {
    bytes: Cow<'a, [u8]>,
    unknown: Option<(char, String)>,
}

/// [`leading_sets`] for the bytes of each line, which are worked out only for a line that is looked at.
fn sets_of_lines<'a>(lines: impl Iterator<Item = Line<'a>>, layout: Layout, encoding: Option<&str>) -> Result<Vec<String>, String> {
    let mut layout = layout;
    let mut out = Vec::new();
    for (number, Line { bytes, unknown }) in lines.enumerate() {
        let line: &[u8] = &bytes;
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let area: &[u8] = match layout {
            Layout::Free => line,
            Layout::Fixed => line.get(dollar_column(layout) - 1..line.len().min(72)).unwrap_or_default(),
            Layout::Variable => line.get(dollar_column(layout) - 1..).unwrap_or_default(),
        };
        let blank = area.trim_ascii().is_empty();
        let comment = match layout {
            Layout::Free => line.starts_with(b"*") || line.starts_with(b"/") || area.trim_ascii_start().starts_with(b"*>"),
            Layout::Fixed | Layout::Variable => area.starts_with(b"*") || area.starts_with(b"/") || area.trim_ascii_start().starts_with(b"*>"),
        };
        // A character whose bytes are not known, which `line` ends before: whether it changes what is found.
        let start = dollar_column(layout) - 1;
        let unknown = unknown.filter(|_| !(layout == Layout::Fixed && line.len() >= 72));
        if let Some((c, why)) = &unknown {
            let told = |place: &str| format!("line {}: the character U+{:04X} of the text in the editor {why}, {place}", number + 1, u32::from(*c));
            if line.len() < start {
                return Err(told(&format!("in columns 1 to {start}, so that it is not known where column {} is", start + 1)));
            }
            // The first character of the text which is no blank is not `$`, `*` or `/`, so that the look ends: the first
            // byte of any code of another character is no such byte either.
            if blank && !matches!(c, '$' | '*' | '/') && !c.is_ascii_whitespace() {
                break;
            }
            // Those are ASCII and have their one byte in every encoding which is known; one which is not known is
            // refused before (cobaltite_project::Project::settings_with). No text reaches this: an internal error.
            if blank {
                return Err(told("an internal error: a character of ASCII whose bytes are not known"));
            }
            if !comment && area.first() == Some(&b'$') {
                return Err(told("in a line of directives, so that its text is not known"));
            }
        }
        if blank || comment {
            continue;
        }
        if area.first() != Some(&b'$') {
            break;
        }
        // Bytes of ASCII are characters of one byte, except in ISO-2022-JP, where two of them after ESC $ B are a kanji
        // and three are an escape sequence, which is no character.
        if layout == Layout::Fixed && line.len() > 72 && (!line[..73].is_ascii() || is_stateful(encoding)) {
            let units = cobaltite_core::util::characters_with(line, encoding);
            if let Some((range, c)) = units.iter().find(|(range, _)| range.start < 72 && range.end > 72) {
                let what = if c.is_none() && range.len() > 1 { "an escape sequence" } else { "a character" };
                return Err(format!("line {}: {what} of the line of directives is in both columns 72 and 73", number + 1));
            }
        }
        let (area, bad) = cobaltite_core::util::decode_checked_with(area, encoding);
        if let Some(b) = bad.first() {
            let column = b.offset + if layout == Layout::Free { 1 } else { dollar_column(layout) };
            let encoding = encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8");
            return Err(format!("line {}, column {column}: bytes X'{}' are no character of {encoding}", number + 1, b.hex()));
        }
        let directive = &area[1..];
        let word = |name: &str| directive.get(..name.len()).is_some_and(|w| w.eq_ignore_ascii_case(name)) && directive[name.len()..].chars().next().is_none_or(char::is_whitespace);
        if word("DISPLAY") {
            continue;
        }
        if !word("SET") {
            break;
        }
        let rest = without_comment(&directive[3..]).trim().to_string();
        if let Some(changed) = source_format(&rest) {
            layout = changed;
        }
        out.push(rest);
    }
    Ok(out)
}

/// The text before a comment `*>` which is not in a literal.
fn without_comment(text: &str) -> &str {
    let mut quote = None;
    for (i, c) in text.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if text[i..].starts_with("*>") => return &text[..i],
            None => {}
        }
    }
    text
}

/// The words of a line of directives which are not in a literal, each with what follows it: `SOURCEFORMAT`
/// with `"FREE"` in `SOURCEFORMAT"FREE"`, but not that in `CONSTANT A "SOURCEFORMAT(FREE)"`.
fn words(text: &str) -> Vec<(String, &str)> {
    let mut out = Vec::new();
    let mut quote = None;
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c.is_ascii_alphanumeric() || c == '-' => {
                start.get_or_insert(i);
            }
            None => {
                if let Some(s) = start.take() {
                    // Only those which start where a directive can: at the start, after a space, a comma or `/`.
                    let before = text[..s].chars().next_back();
                    if before.is_none_or(|b| b.is_whitespace() || b == ',' || b == '/') {
                        out.push((text[s..i].to_ascii_uppercase(), &text[i..]));
                    }
                }
                if c == '"' || c == '\'' {
                    quote = Some(c);
                }
            }
        }
    }
    out
}

/// The layout which SOURCEFORMAT in a line of directives gives: `SOURCEFORMAT"FREE"`, `SOURCEFORMAT(FIXED)`.
fn source_format(text: &str) -> Option<Layout> {
    let mut found = None;
    for (word, after) in words(text) {
        if word != "SOURCEFORMAT" {
            continue;
        }
        let value = after.trim_start_matches(['(', '"', '\'']).to_ascii_uppercase();
        found = [("FREE", Layout::Free), ("FIXED", Layout::Fixed), ("VARIABLE", Layout::Variable)].into_iter().find(|(n, _)| value.starts_with(n)).map(|(_, l)| l).or(found);
    }
    found
}

/// Whether a line of directives has NOPREPROCESS, or its short form NOP (HRCDRHCDIR56 of Visual COBOL 11.0).
fn has_nopreprocess(text: &str) -> bool {
    words(text).iter().any(|(w, _)| w == "NOPREPROCESS" || w == "NOP")
}

/// PREPROCESS(cobsql) as the directives from outside the source (`outside`, each a line as after `$SET`) and
/// then those at its start (`sets`, see [`leading_sets`]) give it: the compiler takes them in this order
/// (GUID-BC811861 of Visual COBOL 8.0). `None` without it. Why some options are refused is told where the
/// directives of the source are checked, not here.
///
/// NOPREPROCESS together with it is refused, before or after it: it cannot be in `$SET` ("$SET: No (with
/// NOPREPROCESS)", HRCDRHCDIR56 of Visual COBOL 11.0; the same in cyadir of Server Express 2.0), and no page tells
/// what it does with a PREPROCESS(cobsql), and its options for Pro\*COBOL, from outside the source.
pub fn chosen(outside: &[String], sets: &[String]) -> Result<Option<Cobsql>, String> {
    use crate::options::{Line, Place, Settings};
    let mut settings = Settings::new(crate::Rules::of(crate::Dialect::MicroFocus));
    let nopreprocess = || {
        "not supported: NOPREPROCESS with PREPROCESS(cobsql), before or after it, as it cannot be in $SET and no page tells what it does with PREPROCESS(cobsql) from outside the source (HRCDRHCDIR56 of Visual COBOL 11.0)".to_string()
    };
    for text in outside {
        let _ = settings.apply(&Line::Set(text.clone()), Place::Outside);
    }
    for text in sets {
        let _ = settings.apply(&Line::Set(text.clone()), Place::BeforeAll);
    }
    if settings.cobsql.is_some() && outside.iter().chain(sets).any(|s| has_nopreprocess(s)) {
        return Err(nopreprocess());
    }
    Ok(settings.cobsql)
}

/// [`chosen`] for the text of a source, of which `layout` is the format that is given, read in the encoding
/// of the sources (`cobaltite_core::util::source_encoding`, which `--encoding` sets); see [`of_source_in`].
pub fn of_source(outside: &[String], text: &[u8], layout: Layout) -> Result<Option<Cobsql>, String> {
    of_source_in(outside, text, layout, cobaltite_core::util::source_encoding().as_deref())
}

/// [`chosen`] for the text of a source in `encoding`, of which `layout` is the format that is given. SOURCEFORMAT
/// of the directives from outside the source comes first, as these are taken first (GUID-BC811861 of Visual COBOL
/// 8.0). Bytes of a line of directives which are no character of the encoding are refused ([`leading_sets`]).
pub fn of_source_in(outside: &[String], text: &[u8], layout: Layout, encoding: Option<&str>) -> Result<Option<Cobsql>, String> {
    let layout = outside.iter().filter_map(|o| source_format(o)).last().unwrap_or(layout);
    let sets = leading_sets(text, layout, encoding).map_err(|why| format!("not supported: the directives at the start of the source: {why}"))?;
    chosen(outside, &sets)
}

/// [`of_source_in`] for the text of a source as an editor has it, not yet saved ([`leading_sets_of_text`]).
pub fn of_text_in(outside: &[String], text: &str, layout: Layout, encoding: Option<&str>) -> Result<Option<Cobsql>, String> {
    let layout = outside.iter().filter_map(|o| source_format(o)).last().unwrap_or(layout);
    let sets = leading_sets_of_text(text, layout, encoding).map_err(|why| format!("not supported: the directives at the start of the source: {why}"))?;
    chosen(outside, &sets)
}

/// Why options for Pro\*COBOL which PREPROCESS(cobsql) passes (`cobsql`) and those given for it elsewhere, on
/// the command line or in a project (`others`), cannot be taken together: when both name an option, which of
/// them counts is not told: qfm1742952511753 says only that COBSQL passes them, vpw1742952351254 only
/// recommends one place, and Pro*COBOL 26, 14.3.1 orders the levels, not one option twice in one level
/// (search: docs/evidence/sql.md, procobol-cwh-prefetch-cobsql-twice). DEFINE may be in both, as
/// each one adds a symbol (Pro*COBOL 26ai, 14-14). An abbreviation is the option it stands for (26, 14.3).
pub fn named_twice(cobsql: &[String], others: &[&[String]]) -> Option<String> {
    let name = |o: &String| {
        let name = o.split('=').next().unwrap_or_default();
        oracle::option_name(name).map_or_else(|_| name.trim().to_ascii_uppercase(), str::to_string)
    };
    let twice: Vec<String> = cobsql
        .iter()
        .map(name)
        .filter(|n| n != "DEFINE")
        .filter(|n| others.iter().flat_map(|l| l.iter()).any(|o| name(o) == *n))
        .collect();
    (!twice.is_empty()).then(|| {
        format!(
            "not supported: the option {} of Pro*COBOL both in PREPROCESS(cobsql) and in the options for Pro*COBOL given elsewhere, as no page tells which of them counts: PREPROCESS(cobsql) only says that COBSQL passes them (qfm1742952511753), \"Setting the COBSQL Preprocessor and Compiler Directive Options\" only recommends one place (vpw1742952351254), and Pro*COBOL orders its levels, not one option given twice in one (Developer's Guide 26, 14.3.1)",
            twice.join(", ")
        )
    })
}
