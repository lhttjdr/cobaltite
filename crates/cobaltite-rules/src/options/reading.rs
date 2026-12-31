//! Part of `options.rs`: reading a line of options and the Setting which it makes (docs/execution/semantic-rules.md).

#[allow(unused_imports)]
use super::*;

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
    /// The arguments are in parentheses, as `LIST()`, which is told from a plain form (HRCDRHCDIR0X).
    pub(crate) parenthesized: bool,
}

impl Setting {
    pub(crate) fn argument(&self) -> Option<&str> {
        match self.arguments.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// It counts when the source is read.
    pub(crate) fn is_definition(&self) -> bool {
        matches!(self.name.as_str(), "DEFINE" | "DEF")
    }
}

/// Why `CONSTANT name value` or `DEFINE name value` in `$SET` of Micro Focus is refused, if it is.
/// CONSTANT: the value is a number, 0 or more, in parentheses, or characters in quotes
/// (HRCDRHCDIR24 of Visual COBOL 11.0, and cyadir of Object COBOL 4.1). DEFINE: an integer, TRUE or
/// FALSE in parentheses, or characters in quotes (GUID-57C303C9). The page of CONSTANT of 11.0 also
/// lets the name and the value be in parentheses together, see [`in_parentheses_together`].
pub(crate) fn definition_of_micro_focus(directive: &Setting, named: Option<&Setting>) -> Option<String> {
    let what = || format!("{} {}", directive.text, named.map_or("", |n| n.text.as_str()));
    let why = |why: &str| Some(refused(&what().trim_end().to_string(), why));
    if !directive.arguments.is_empty() {
        return why("with the name in the parentheses, which its page does not show");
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

/// The name and the value of `CONSTANT(NAME(1))` or `CONSTANT(NAME "value")`: "const-name および numeric-lit または alphanum-lit の
/// 組み合わせをかっこで囲むこともできます" (HRCDRHCDIR24).
pub(crate) fn in_parentheses_together(directive: &Setting) -> Option<Setting> {
    let inside = directive.text.get(directive.name.len()..)?.trim().strip_prefix('(')?.strip_suffix(')')?;
    let all = settings(inside).ok()?;
    let (named, rest) = all.split_first()?;
    // `(A 5)`: the value, which is refused, goes with the name.
    let is_one = rest.is_empty() || rest.len() == 1 && named.whole.is_empty() && rest[0].whole.is_empty();
    (directive.name == "CONSTANT" && is_one && !named.slashed).then(|| named.clone())
}

/// Measured with cobc 3.2: ASSIGN counts for the names in the ASSIGN clauses after it, also in the
/// same program and between those of one SELECT. The settings of the program are not changed by
/// one in it, but those of the programs after it are: see `Program::assigned` in cobaltite-semantics.
/// [MF] ASSIGN-PRINTER and PRINT-EXT too: "$SET: Any" with Phase Syntax check (HRCDRHCDIR1E, HRCDRHCDIR58), and a directive
/// in a later $SET counts for what is compiled after that $SET (HHBUCHCOMP08 of Enterprise Developer 2.3).
/// [MF] WRITETHROUGH too: "$SET: Any", and "use $SET statements in your source so that the directive is in effect only for the part of the
/// source containing the file's SELECT statement" (HRCDRHCDIR7D; deo1742953124871 of 12.0).
/// [MF] ASSIGN too: "$SET: 任意" (HRCDRHCDIR1D). FDCLEAR "is in effect when the SELECT clause is processed", with `$SET` before
/// and after single SELECT clauses (HRCDRHCDIR35). FILETYPE and IDXFORMAT, "$SET: 任意" (HRCDRHCDIR37, HRCDRHCDIR3N): of a file
/// for which the SELECT and the OPEN have different formats no page tells which counts (`check_index_format` of cobaltite-ir).
/// KEYCHECK too, "$SET: 任意" (HRCDRHCDIR3Z), in the same way.
pub(crate) fn is_for_clauses_after(family: Family, s: &Setting) -> bool {
    let name = s.name.replace('-', "").to_uppercase();
    match family {
        Family::GnuCobol => name == "ASSIGN",
        Family::MicroFocus => matches!(
            name.as_str(),
            "ASSIGNPRINTER" | "NOASSIGNPRINTER" | "PRINTEXT" | "NOPRINTEXT" | "WRITETHROUGH" | "WRITETHRU" | "NOWRITETHROUGH" | "NOWRITETHRU"
                | "ASSIGN" | "FDCLEAR" | "NOFDCLEAR" | "FILETYPE" | "IDXFORMAT" | "KEYCHECK" | "NOKEYCHECK"
        ),
        _ => false,
    }
}

/// Measured with cobc 3.2: see [`Settings::apply_to_file`].
/// [MF] HOSTARITHMETIC too: "$SET: 可能" and a $SET anywhere counts for the whole program (HRCDRHCDIR8C), here the
/// whole source file, where the last one counts.
pub(crate) fn is_for_file(family: Family, s: &Setting) -> bool {
    let name = s.name.replace('-', "").to_uppercase();
    family == Family::GnuCobol && name == "COMP1" || family == Family::MicroFocus && matches!(name.as_str(), "HOSTARITHMETIC" | "NOHOSTARITHMETIC")
}

/// [MF] Why a directive with a parameter in apostrophes, as `OOCTRL'-W'`, is refused: in `$SET`, in `cobol.dir`, in a
/// file of directives and in `-C` of `cob` alike. A parameter is in quotation marks or in parentheses, and on the
/// command line of `cob` also after `=`, which `cob` makes parentheses (`directives_of_cob`); no page takes apostrophes
/// for it, and APOST and QUOTE change only literals, not directives. The apostrophes which the pages of `cob` show are
/// those around the whole text of an option (BKCYCYCOBCUSCO of Visual COBOL 8.0); whether `cob` takes away those
/// within it, no page tells (docs/evidence/micro-focus.md#mf-directive-quotes).
pub(crate) const APOSTROPHES: &str = "as a parameter of a directive is in quotation marks or parentheses, and no page takes apostrophes for it \
    (HRCDRHCDIR0X of Visual COBOL 11.0; HHBUCHCOMP08 of Visual COBOL 8.0 and Enterprise Developer 2.3; 6.5.1 of cycomp, Server Express 4.0 SP2)";

/// [MF] The pages by which the compiler goes on without a directive of `cobol.dir` which it rejects.
pub(crate) const PASSES_OVER: &str = "HHBUCHCOMP09 of Enterprise Developer 2.1 to 2.3; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2";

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

pub(crate) fn refused(what: &str, why: &str) -> String {
    let what = crate::password::in_directive(what);
    format!("not supported: {what}{}{why}", if why.is_empty() { "" } else { ", " })
}

/// A directive or option whose behaviour no manual settles: `why`, the text of the place, with what the registry of
/// behaviour no manual settles adds (unspecified/directives.toml, ledger T0361). Those points have no value a program
/// could take (`points_without_values_are_refused_at_every_level` in tests/unspecified.rs), so every level of the policy refuses them.
pub(crate) fn unsettled_why(decision: crate::unspecified::Decision, why: &str) -> String {
    match decision {
        crate::unspecified::Decision::Refuse(r) => r.with(why),
        crate::unspecified::Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
    }
}

/// Why a call convention of Micro Focus which is no number of 16 bits is refused.
pub(crate) const CALL_CONVENTION_NUMBER: &str = "as a call convention is a number of 16 bits, from 0 to 65535 (HRLHLHPDF205, HHMXCHMIXL19)";

/// Bits 4, 5, 7 and 11 to 15.
pub(crate) const CALL_CONVENTION_RESERVED: &str = "as it has a reserved bit of the call convention, 4, 5, 7 or 11 to 15, which is always 0 (HHMXCHMIXL19)";

/// Bits 0 to 3, 6, 8 and 9.
pub(crate) const CALL_CONVENTION_NOT_DONE: &str = "as of the call conventions only 0 and 1024 are supported here: the bits 0 to 3, 6, 8 and 9 tell how machine code passes and removes parameters, how names are linked, and that RETURN-CODE is not updated (HRCDRHCDIR2M, HHMXCHMIXL19)";

/// prenvi of Object COBOL 4.1 and Server Express 2.0; HHMXCHMIXL19 of Enterprise Developer 2.1.
pub(crate) const CALL_CONVENTION_1024_CAME_WITH_2_1: &str = "as bit 10 of the call convention, 1024, came with Visual COBOL and Enterprise Developer 2.1 (HHMXCHMIXL19): Object COBOL 4.1 and Server Express 2.0 have it as reserved, to be 0 (prenvi), and so it is taken to be up to Net Express 5.1 and Server Express 5.1, whose page was not found";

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
pub(crate) fn unsettled(decision: crate::unspecified::Decision, why: &str) -> Effect {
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
pub(crate) fn preprocessor(s: &Setting, given: &[&Setting], place: Place, policy: &crate::unspecified::Policy) -> Vec<String> {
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
            out.push(Setting { name: text.to_uppercase(), arguments: Vec::new(), text, whole: Vec::new(), spaced: false, slashed, apostrophe: false, parenthesized: false });
        } else if let (Some(to), Some(end)) = (out.last_mut(), closing(&chars, i)) {
            let inside: String = chars[i + 1..end].iter().collect();
            i = end + 1;
            match c {
                '(' => {
                    to.arguments.extend(parts(&inside));
                    to.whole.extend(Some(inside.trim().to_uppercase()).filter(|w| !w.is_empty()));
                    to.spaced |= inside.trim().contains(char::is_whitespace);
                    to.parenthesized = true;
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
pub(crate) fn closing(chars: &[char], start: usize) -> Option<usize> {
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
pub(crate) fn parts(inside: &str) -> Vec<String> {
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
pub(crate) fn written_parameter(s: &Setting) -> Option<String> {
    let within = |v: &str, open: char, close: char| v.trim().strip_prefix(open).and_then(|v| v.strip_suffix(close)).map(|v| v.trim().to_string());
    let value = s.text.get(s.name.len()..)?;
    within(value, '"', '"').or_else(|| within(value, '(', ')').map(|v| within(&v, '"', '"').unwrap_or(v)))
}

/// Whether the value of a directive is only blanks between quotes, which `Setting::whole` has as the empty value.
pub(crate) fn has_blank_value(s: &Setting) -> bool {
    let value = s.text.get(s.name.len()..).unwrap_or_default().trim();
    value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).is_some_and(|v| !v.is_empty() && v.trim().is_empty())
}

pub(crate) type Reader = fn(&Setting, &Rules) -> Effect;

pub(crate) fn by_process(family: Family) -> Reader {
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

pub(crate) fn by_set(family: Family) -> Reader {
    match family {
        Family::GnuCobol => gnucobol,
        Family::MicroFocus => micro_focus,
        Family::Ibm | Family::Standard => |s, _| source_format(s).unwrap_or(Refused("as the compiler has no SET directive")),
    }
}

/// SOURCEFORMAT, which counts when the source is read; `None` for the other directives. Of its
/// formats, FIXED, FREE, VARIABLE and TERMINAL (HRCDRHCDIR63), TERMINAL is not read here, so it is
/// refused rather than the source being read in another format.
pub(crate) fn source_format(s: &Setting) -> Option<Effect> {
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

/// [MF] Whether the options of a `$SET` line, or of one from outside the source, give REPOSITORY with what it does (HRCDRHCDIR5N).
pub fn names_repository(text: &str) -> bool {
    settings(text).is_ok_and(|all| all.iter().any(|s| s.name.replace('-', "") == "REPOSITORY" && s.argument().is_some()))
}

/// Whether the rules are of a dialect of Micro Focus.
pub fn is_micro_focus(rules: &Rules) -> bool {
    Family::of(rules) == Some(Family::MicroFocus)
}

/// Whether the rules are of a dialect of GnuCOBOL.
pub fn is_gnucobol(rules: &Rules) -> bool {
    Family::of(rules) == Some(Family::GnuCobol)
}
