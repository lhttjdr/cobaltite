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

use crate::oracle;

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
pub(crate) fn take(cobsql: &mut Cobsql, own: &[&str], precompiler: &[&str]) -> Vec<String> {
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
            // [NO]{CSTOP|CSP}, default NOCSTOP (kzt1742952534548).
            ("CSTOP" | "CSP", true, false) => {}
            ("CSTOP" | "CSP", false, false) => out.push(refused(
                &what,
                "the rollback when the program ends abnormally (kzt1742952534548), as it is not yet shown that each way of running it (Rust with ODPI-C, Java with JDBC, the description) rolls back then; Oracle rolls back the transaction of a failed program (Pro*COBOL 26ai, 3.5), but that is not the same test",
            )),
            // Only how COBSQL and the precompiler are run, what they show and keep, and how the program is linked:
            // CSTART (ozg1742952534466), DEBUGFILE (vcn1742952534646), DISPLAY (jpd1742952534727), HSFTRACE and
            // its alias SMFTRACE (tql1742952534905), SQLBGP (oxs1742952535268), STOPCHK (tjc1742952535447),
            // TRACE (ury1742952535534), all [NO]; KEEPCBL (lyg1742952535003), SQLDEBUG (wqe1742952535351) and
            // VERBOSE (onn1742952535631) without NO.
            ("CSTART" | "CST" | "DEBUGFILE" | "DEB" | "DISPLAY" | "DIS" | "HSFTRACE" | "SMFTRACE" | "SQLBGP" | "STOPCHK" | "TRACE", _, false) => {}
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
        let checked = oracle::OracleOptions::of(&[&options]).and_then(|_| oracle::input_lines(&[&options], None).map(|_| ()));
        match checked {
            Ok(()) => cobsql.precompiler_options.extend(options),
            Err(why) => out.push(format!("{why} (passed by PREPROCESS(cobsql), qfm1742952511753)")),
        }
    }
    out
}
