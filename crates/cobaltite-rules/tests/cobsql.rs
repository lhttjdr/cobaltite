//! `PREPROCESS(cobsql)` of Micro Focus: how the directive is read and which of its options are taken, from the
//! pages of Visual COBOL and Enterprise Developer 11.0 and 12.0 in English (`reference/micro-focus/`): the
//! directive (qfm1742952511753), the list of COBSQL options (vso1742952352784) and the page of each, and
//! CSQL-I-003 (xqe1742952536056). That its programs are not run yet is in cobaltite-interp/tests/cobsql.rs.

use cobaltite_rules::cobsql::Cobsql;
use cobaltite_rules::options::{Line, Place, Settings};
use cobaltite_rules::{Dialect, Platform, Rules};

fn set(text: &str) -> (Vec<String>, Settings) {
    let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
    let out = s.apply(&Line::Set(text.into()), Place::BeforeAll);
    (out, s)
}

#[track_caller]
fn taken(text: &str) -> Cobsql {
    let (out, s) = set(text);
    assert_eq!(out, [""; 0], "{text}");
    s.cobsql.expect(text)
}

/// The same settings as without the directive, but for `cobsql`.
#[track_caller]
fn compiler_unchanged(s: &Settings) {
    assert_eq!(Settings { cobsql: None, ..s.clone() }, Settings::new(Rules::of(Dialect::MicroFocus)));
}

/// END-COBSQL, END-C and END end the options of COBSQL; what is between them and ENDP is for Pro*COBOL, what is
/// after ENDP for the compiler (PREPROCESS(cobsql), qfm1742952511753; END-COBSQL, END-C, END in vso1742952352784).
/// The example of the page: `p(cobsql) csqlt=ora makesyn end-c xref=yes mode=ansi endp list()`.
#[test]
fn cobsql_end_markers() {
    for end in ["END-COBSQL", "END-C", "END", "end-c", "End"] {
        let c = taken(&format!("P(cobsql) CSQLT=ORA MAKESYN {end} MODE=ANSI ENDP"));
        assert_eq!((c.makesyn, c.precompiler_options.clone()), (Some(true), vec!["MODE=ANSI".to_string()]), "{end}");
    }
    let c = taken("p(cobsql) csqlt=ora makesyn end-c xref=yes mode=ansi endp list()");
    assert_eq!(c.precompiler_options, ["xref=yes", "mode=ansi"]);
    // PREPROCESS and P, with the name in parentheses or quotes.
    for text in ["PREPROCESS(cobsql) ENDP", "P\"cobsql\" ENDP", "p'COBSQL' endp", "preprocess(COBSQL)"] {
        assert_eq!(taken(text), Cobsql::default(), "{text}");
    }
    // After ENDP the directives are the compiler's again.
    let (out, s) = set("P(cobsql) END-C ENDP TRACE");
    assert_eq!(out, [""; 0]);
    assert!(!s.ignores_trace(), "TRACE after ENDP is the compiler's");
    // Before END-C TRACE is the option of COBSQL, which only makes a trace file (ury1742952535534).
    let (out2, cobsql_trace) = set("P(cobsql) TRACE END-C ENDP");
    assert!(out2.is_empty() && cobsql_trace.ignores_trace());
    // Directives before it are the compiler's: `anim preprocess(cobsql) cstart cstop ...` of the page.
    let (out, before) = set("TRACE P(cobsql) END-C ENDP");
    assert_eq!((out, Settings { cobsql: None, ..before }), (vec![], Settings { cobsql: None, ..s }));
    // ENDP without END-C ends the options of COBSQL too: "COBSQL continues to process directives until it
    // reaches endp".
    let c = taken("P(cobsql) KEEPCOMP ENDP");
    assert!(c.keepcomp && c.precompiler_options.is_empty());
    // Only before the program, as PREPROCESS (HRCDRHCDIR56).
    let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
    let out = s.apply(&Line::Set("P(cobsql) ENDP".into()), Place::InProgram);
    assert!(out.len() == 1 && out[0].contains("only allowed before the program"), "{out:?}");
    // "The $SET statement cannot end with a period" (HHBUCHCOMP08).
    assert_eq!(set("P(cobsql) ENDP.").0.len(), 1);
    // `==` is only in the command lines of cob on UNIX (qfm1742952511753).
    let (out, _) = set("P(cobsql) CSQLT==ORA END-C ENDP");
    assert!(out.len() == 1 && out[0].contains("=="), "{out:?}");
}

/// Without ENDP COBSQL takes all directives that follow, and they do not reach the compiler: "if you omit it, your
/// COBOL directives are processed by COBSQL instead of the COBOL compiler" (qfm1742952511753).
#[test]
fn cobsql_without_endp() {
    // After END-C they are options of Pro*COBOL.
    let (out, s) = set("P(cobsql) CSQLT=ORA END-C MODE=ANSI NOSEG");
    assert!(out.len() == 1 && out[0].contains("NOSEG") && out[0].contains("Pro*COBOL"), "{out:?}");
    compiler_unchanged(&s);
    // Before it, options of COBSQL, which has no NOSEG.
    let (out, s) = set("P(cobsql) CSQLT=ORA NOSEG");
    assert!(out.len() == 1 && out[0].contains("the option NOSEG of COBSQL"), "{out:?}");
    compiler_unchanged(&s);
    let c = taken("P(cobsql) CSQLT=ORA END-C MODE=ANSI");
    assert_eq!(c.precompiler_options, ["MODE=ANSI"]);
}

/// The short names which vso1742952352784 gives: CSQLT, CST, CSP, DEB and DIS, each with NO where its page has
/// `[NO]{CSTART|CST}` (ozg1742952534466), `[NO]{DEBUGFILE|DEB}` (vcn1742952534646) and `[NO]{DISPLAY|DIS}`
/// (jpd1742952534727).
#[test]
fn cobsql_short_names() {
    for text in ["P(cobsql) CSQLT=ORACLE8 END-C ENDP", "P(cobsql) COBSQLTYPE=ORACLE8 END-C ENDP"] {
        assert_eq!(taken(text), Cobsql::default(), "{text}");
    }
    // CSP and CST, the short names of CSTOP and CSTART, are in cobsql_cstop and cobsql_cstart, as they depend on
    // the platform.
    for text in ["DEB", "NODEB", "DIS", "NODIS"] {
        assert_eq!(taken(&format!("P(cobsql) {text} END-C ENDP")), Cobsql::default(), "{text}");
    }
}

/// A COBSQLTYPE which is not SYBASE or INFORMIX-NEW makes COBSQL use Oracle: ORACLE and ORACLE8 both set
/// Oracle 8 (COBSQLTYPE, pbg1742952534367); one which is not set, wrong or obsolete defaults to Oracle, and
/// CSQL-I-003 is shown for a wrong one (xqe1742952536056). ORA and ORA8, which Oracle's guide writes (Pro*COBOL 26ai, F.1.4) and
/// the example of qfm1742952511753 has (csqlt=ora), are not in the list of pbg1742952534367: they get the remark too.
#[test]
fn cobsql_type_chooses_oracle() {
    for kind in ["ORACLE", "ORACLE8", "oracle8"] {
        assert_eq!(taken(&format!("P(cobsql) CSQLT={kind} END-C ENDP")).wrong_type, None, "{kind}");
    }
    assert_eq!(taken("P(cobsql) END-C ENDP").wrong_type, None);
    for (kind, told) in [("ORA", "ORA"), ("ora8", "ORA8"), ("DB2", "DB2"), ("ORACLE7", "ORACLE7"), ("INFORMIX", "INFORMIX"), ("", "")] {
        assert_eq!(taken(&format!("P(cobsql) CSQLT={kind} END-C ENDP")).wrong_type.as_deref(), Some(told), "{kind}");
    }
    assert_eq!(taken("P(cobsql) CSQLT END-C ENDP").wrong_type.as_deref(), Some(""));
}

/// CSQL-I-003 "is displayed if the last COBSQLTYPE directive has an incorrect value" (xqe1742952536056): only the
/// last one counts.
#[test]
fn cobsql_last_type_counts() {
    assert_eq!(taken("P(cobsql) CSQLT=WRONG CSQLT=ORACLE END-C ENDP").wrong_type, None);
    assert_eq!(taken("P(cobsql) CSQLT=ORA COBSQLTYPE=WRONG END-C ENDP").wrong_type.as_deref(), Some("WRONG"));
    assert_eq!(taken("P(cobsql) CSQLT=SYBASE CSQLT=ORACLE END-C ENDP").wrong_type, None);
    assert_eq!(set("P(cobsql) CSQLT=ORACLE CSQLT=SYBASE END-C ENDP").0.len(), 1);
}

/// SYBASE and INFORMIX-NEW are the other precompilers of COBSQLTYPE (pbg1742952534367), of which none is here.
#[test]
fn cobsql_sybase_informix_refused() {
    for kind in ["SYBASE", "INFORMIX-NEW", "sybase"] {
        let (out, _) = set(&format!("P(cobsql) CSQLT={kind} END-C ENDP"));
        assert!(out.len() == 1 && out[0].contains("only the precompiler of Oracle"), "{kind}: {out:?}");
    }
}

/// What is between END-C and ENDP goes "via COBSQL to the third-party precompiler" (qfm1742952511753): options of
/// Pro*COBOL, checked as `--precompiler-option` is (docs/using/input/procobol-options.md, options of Pro*COBOL), so that those which are
/// refused there are refused here.
#[test]
fn cobsql_options_reach_pro_cobol() {
    let c = taken("P(cobsql) END-C MODE=ANSI END_OF_FETCH=100 XREF=YES ENDP");
    assert_eq!(c.precompiler_options, ["MODE=ANSI", "END_OF_FETCH=100", "XREF=YES"]);
    // A line before adds to those of a line after.
    let mut s = Settings::new(Rules::of(Dialect::MicroFocus));
    assert_eq!(s.apply(&Line::Set("P(cobsql) END-C MODE=ANSI ENDP".into()), Place::Outside), [""; 0]);
    assert_eq!(s.apply(&Line::Set("P(cobsql) END-C END_OF_FETCH=100 ENDP".into()), Place::BeforeAll), [""; 0]);
    assert_eq!(s.cobsql.unwrap().precompiler_options, ["MODE=ANSI", "END_OF_FETCH=100"]);
    // As the second example of the page has it; NO is refused (docs/using/input/procobol-options.md, COMP5).
    assert_eq!(taken("P(cobsql) END-C comp5=yes ENDP").precompiler_options.len(), 1);
    for (text, why) in [
        ("P(cobsql) END-C COMP5=NO ENDP", "COMP5=NO"),
        ("P(cobsql) END-C MODE=WRONG ENDP", "MODE=WRONG"),
        ("P(cobsql) END-C FORMAT=TERMINAL ENDP", "FORMAT=TERMINAL"),
        ("P(cobsql) END-C NOSUCH=1 ENDP", "the option NOSUCH of Pro*COBOL, which is in none of the tables of options"),
        ("P(cobsql) END-C XREF ENDP", "NAME=VALUE"),
    ] {
        let (out, s) = set(text);
        assert!(out.len() == 1 && out[0].contains(why) && out[0].contains("PREPROCESS(cobsql)"), "{text}: {out:?}");
        assert!(s.cobsql.unwrap().precompiler_options.is_empty(), "{text}");
    }
}

/// The options which PREPROCESS(cobsql) passes (qfm1742952511753) are checked as Pro*COBOL takes them, though the
/// release of Pro*COBOL is not known there: PREFETCH of 10000 to 65535 is refused, as every release refuses it (from
/// 11.1 on the sections 5.5.9 and 5.6.3 of the Programmer's Guide 26 disagree, 9999 and 65535; before 11.1 the range
/// is 0 to 9999, 10.2, 5-13); only the last PREFETCH counts (26, 14.3.1); an option is refused by its release only
/// where the release is known; and an abbreviation is the option it stands for unless it is ambiguous (26, 14.3).
#[test]
fn cobsql_prefetch_range_and_abbreviations() {
    for (text, why) in [
        ("P(cobsql) END-C PREFETCH=10000 ENDP", "(11.1, 5-16; 26, 5.6.3), which disagree"),
        ("P(cobsql) END-C PREFETCH=65535 ENDP", "which disagree"),
        ("P(cobsql) END-C PREFETCH=65536 ENDP", "PREFETCH=65536 is not a number from 0 to 9999 (Programmer's Guide 10.2, 5-13)"),
        ("P(cobsql) END-C PREFETCH=10 PREFETCH=X ENDP", "PREFETCH=X is not a number"),
        ("P(cobsql) END-C PREF=10000 ENDP", "which disagree"),
        ("P(cobsql) END-C MAX=10 ENDP", "the option MAX of Pro*COBOL is an ambiguous abbreviation of MAX_ROW_INSERT, MAXLITERAL, MAXOPENCURSORS, which Pro*COBOL does not allow (Programmer's Guide 26, 14.3; 10.2, 14-3)"),
    ] {
        let (out, s) = set(text);
        assert!(out.len() == 1 && out[0].contains(why) && out[0].contains("PREPROCESS(cobsql)"), "{text}: {out:?}");
        assert!(s.cobsql.unwrap().precompiler_options.is_empty(), "{text}");
    }
    assert_eq!(taken("P(cobsql) END-C PREFETCH=X PREFETCH=10 ENDP").precompiler_options, ["PREFETCH=X", "PREFETCH=10"]);
    assert_eq!(taken("P(cobsql) END-C PREFETCH=9999 MEMFORPREFETCH=100 PLAN_RUN=NO ENDP").precompiler_options.len(), 3);
    assert_eq!(taken("P(cobsql) END-C SEL=NO MOD=ANSI ENDP").precompiler_options, ["SEL=NO", "MOD=ANSI"]);
    // TRUE, FALSE, 1 and 0 of an option of YES or NO (26, 14.3); other values are still refused.
    assert_eq!(taken("P(cobsql) END-C SELECT_ERROR=TRUE ORACA=0 ENDP").precompiler_options, ["SELECT_ERROR=TRUE", "ORACA=0"]);
    let (out, _) = set("P(cobsql) END-C SELECT_ERROR=2 ENDP");
    assert!(out.len() == 1 && out[0].contains("SELECT_ERROR=2 is neither YES nor NO"), "{out:?}");
    // An abbreviation names the option it stands for in both places.
    use cobaltite_rules::cobsql::named_twice;
    let why = named_twice(&["PREF=10".to_string()], &[&["PREFETCH=20".to_string()]]).unwrap();
    assert!(why.contains("the option PREFETCH of Pro*COBOL"), "{why}");
    assert_eq!(named_twice(&["DEF=X".to_string()], &[&["DEFINE=Y".to_string()]]), None);
}

/// Options which only change listings, messages, debug files, how the precompiler runs or how the program is
/// linked do nothing here: DEBUGFILE (vcn1742952534646), DISPLAY (jpd1742952534727),
/// HSFTRACE and SMFTRACE (tql1742952534905), KEEPCBL (lyg1742952535003), SQLBGP (oxs1742952535268), SQLDEBUG
/// (wqe1742952535351), STOPCHK (tjc1742952535447), TRACE (ury1742952535534), VERBOSE (onn1742952535631); and BELL,
/// BRIEF, CONFIRM, LIST and WARNING, which the compiler passes to COBSQL (ysj1742952534248). XAID is for XARs of an
/// Enterprise Server region (rsu1742952535713) and is refused. Forms which the pages do not have are refused.
/// CSTART, which only changes how the program is loaded, depends on the platform (cobsql_cstart).
#[test]
fn cobsql_options_which_do_nothing() {
    for option in [
        "DEBUGFILE", "NODEBUGFILE", "DISPLAY", "NODISPLAY", "HSFTRACE", "NOHSFTRACE", "SMFTRACE", "KEEPCBL", "SQLBGP",
        "NOSQLBGP", "SQLDEBUG", "STOPCHK", "NOSTOPCHK", "TRACE", "NOTRACE", "VERBOSE", "BELL", "NOBELL", "BRIEF", "NOBRIEF", "CONFIRM",
        "NOCONFIRM", "LIST", "LIST()", "NOLIST", "WARNING", "WARNING\"2\"", "NOWARNING",
    ] {
        assert_eq!(taken(&format!("P(cobsql) {option} END-C ENDP")), Cobsql::default(), "{option}");
    }
    // MAKESYN and KEEPCOMP are kept for what they do to COMP items (fcx1742952535182, vue1742952535100).
    let c = taken("P(cobsql) NOMAKESYN KEEPCOMP END-C ENDP");
    assert_eq!((c.makesyn, c.keepcomp), (Some(false), true));
    let c = taken("P(cobsql) KEEPCOMP NOKEEPCOMP END-C ENDP");
    assert_eq!((c.makesyn, c.keepcomp), (None, false));
    for option in ["XAID=*", "XAID=XAR1"] {
        let (out, _) = set(&format!("P(cobsql) {option} END-C ENDP"));
        assert!(out.len() == 1 && out[0].contains("Enterprise Server"), "{option}: {out:?}");
    }
    for option in ["NOKEEPCBL", "NOSQLDEBUG", "NOVERBOSE"] {
        let (out, _) = set(&format!("P(cobsql) {option} END-C ENDP"));
        assert!(out.len() == 1 && out[0].contains("no NO form"), "{option}: {out:?}");
    }
    // LIST and WARNING have no `=` form on ysj1742952534248.
    for option in ["MAKESYN=YES", "NOCOBSQLTYPE", "CSTART(1)", "FOO", "LIST=X", "WARNING=2", "NOLIST=X"] {
        assert_eq!(set(&format!("P(cobsql) {option} END-C ENDP")).0.len(), 1, "{option}");
    }
}

/// CSTOP "forces COBSQL to load the stop run module that performs a rollback if the application terminates
/// abnormally"; `[NO]{CSTOP|CSP}`, default NOCSTOP; Comments: "This directive is not available on UNIX"
/// (kzt1742952534548). On Windows it is taken, and it changes nothing: every way of running a program rolls back
/// what it did not commit when it ends abnormally, as Oracle does (Pro*COBOL Developer's Guide 26, 3.5, 3.9), which
/// `cstop_abnormal_end_rolls_back_kzt1742952534548` of cobaltite-cli tests/oracle.rs shows with the database for
/// `run`, compiled and Java. On UNIX it is refused in each form, as the page does not tell what COBSQL does with
/// it there, and so it is where the rules do not tell the platform. The page has no form with a value.
#[test]
fn cobsql_cstop() {
    only_on_windows(&["CSTOP", "CSP", "cstop", "NOCSTOP", "NOCSP", "nocsp"], "kzt1742952534548", &["CSTOP=YES", "CSTOP(1)", "NOCSP=NO"]);
}

/// CSTART "forces COBSQL to load the database support modules at execution time"; `[NO]{CSTART|CST}`, default
/// NOCSTART; Comments: "This directive is not available on UNIX" (ozg1742952534466). On Windows it is taken and does
/// nothing here, as it only changes how the program is linked and loaded (zir1742952510930); on UNIX it is refused in
/// each form, as the page does not tell what COBSQL does with it there, and so it is where the rules do not tell the
/// platform. The page has no form with a value.
#[test]
fn cobsql_cstart() {
    only_on_windows(&["CSTART", "CST", "cstart", "NOCSTART", "NOCST", "nocst"], "ozg1742952534466", &["CSTART=YES", "CSTART(1)", "NOCST=NO"]);
}

/// Options of COBSQL whose page says "This directive is not available on UNIX" (`page`): each of `options` is taken
/// with the platform Windows, refused on UNIX with the page, and refused without a platform with how to set it;
/// each of `with_values` is refused as no form of the page.
#[track_caller]
fn only_on_windows(options: &[&str], page: &str, with_values: &[&str]) {
    let on = |platform: Option<Platform>, text: &str| {
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = platform;
        let mut s = Settings::new(rules.into());
        (s.apply(&Line::Set(text.into()), Place::BeforeAll), s)
    };
    for option in options {
        let text = format!("P(cobsql) {option} END-C ENDP");
        let (out, s) = on(Some(Platform::Windows), &text);
        assert_eq!((out, s.cobsql), (vec![], Some(Cobsql::default())), "{option} on Windows");
        let (out, _) = on(Some(Platform::Unix), &text);
        let unix = format!("\"This directive is not available on UNIX\" ({page})");
        assert!(out.len() == 1 && out[0].contains(&unix) && out[0].contains(&format!("the option {option} of COBSQL")) && !out[0].contains("platform"), "{option} on UNIX: {out:?}");
        let (out, _) = on(None, &text);
        assert!(out.len() == 1 && out[0].contains(&unix) && out[0].ends_with(Platform::HOW_TO_SET), "{option} without a platform: {out:?}");
    }
    for option in with_values {
        let (out, _) = on(Some(Platform::Windows), &format!("P(cobsql) {option} END-C ENDP"));
        assert!(out.len() == 1 && out[0].contains("vso1742952352784"), "{option}: {out:?}");
    }
}

/// The pre-scan, which finds PREPROCESS(cobsql) before the source is parsed, as the precompiler is chosen then
/// (qfm1742952511753): the `$SET` lines at the start, with `$` in column 7 in fixed and variable format
/// (HHBUCHCOMP08 of Visual COBOL 11.0) and in column 1 in free format. Blank lines, comments and `$DISPLAY` are
/// passed over; columns 73 and on are not read in fixed format; `*>` ends a line. It ends at the first other
/// line, so a `$SET` in the program or in a copybook (after a COPY) is not taken, and at `$IF` and `>>`, whose
/// conditions are not worked out there.
#[test]
fn cobsql_pre_scan_of_the_start() {
    use cobaltite_rules::cobsql::{leading_sets, Layout};
    let first = format!("{:<72}{}", "000100$SET P(cobsql) END-C MODE=ANSI ENDP", "SEQ00001");
    let fixed = format!("{first}\n      * comment\n\n      $DISPLAY X\n      $SET NOSEG *> why\n       IDENTIFICATION DIVISION.\n      $SET LATER\n");
    assert_eq!(leading_sets(fixed.as_bytes(), Layout::Fixed, None).unwrap(), ["P(cobsql) END-C MODE=ANSI ENDP", "NOSEG"]);
    assert_eq!(leading_sets(fixed.as_bytes(), Layout::Variable, None).unwrap(), [format!("P(cobsql) END-C MODE=ANSI ENDP{}SEQ00001", " ".repeat(31)), "NOSEG".to_string()]);
    // Not in column 7, or in a literal *>.
    assert_eq!(leading_sets("       $SET P(cobsql)\n".as_bytes(), Layout::Fixed, None).unwrap(), [""; 0]);
    assert_eq!(leading_sets("      $SET CONSTANT A \"*>\"\n".as_bytes(), Layout::Fixed, None).unwrap(), ["CONSTANT A \"*>\""]);
    let free = "*> first\n* old comment\n$set p(cobsql) end-c\n$SET NOSEG\nIDENTIFICATION DIVISION.\n";
    assert_eq!(leading_sets(free.as_bytes(), Layout::Free, None).unwrap(), ["p(cobsql) end-c", "NOSEG"]);
    assert_eq!(leading_sets("  $SET P(cobsql)\n".as_bytes(), Layout::Free, None).unwrap(), [""; 0]);
    // SOURCEFORMAT changes how the next lines are read.
    assert_eq!(leading_sets("      $SET SOURCEFORMAT\"FREE\"\n$SET P(cobsql)\n".as_bytes(), Layout::Fixed, None).unwrap(), ["SOURCEFORMAT\"FREE\"", "P(cobsql)"]);
    // Where it ends.
    for stop in ["       COPY X.\n", "      $IF X DEFINED\n", "      >>SOURCE FREE\n", "       IDENTIFICATION DIVISION.\n"] {
        assert_eq!(leading_sets(format!("{stop}      $SET P(cobsql)\n").as_bytes(), Layout::Fixed, None).unwrap(), [""; 0], "{stop}");
    }
}

/// What the pre-scan chooses: the directives from outside the source first, then those at its start, as the
/// compiler takes them (GUID-BC811861 of Visual COBOL 8.0); the options for Pro*COBOL of each PREPROCESS(cobsql),
/// and only the last COBSQLTYPE counts (xqe1742952536056). Without the directive, nothing.
#[test]
fn cobsql_chosen_before_parsing() {
    use cobaltite_rules::cobsql::{chosen, of_source, Layout};
    assert_eq!(chosen(&["NOSEG".into()], &["NOSEG".into()]), Ok(None));
    let c = chosen(&["P(cobsql) END-C MODE=ANSI ENDP".into()], &[]).unwrap().unwrap();
    assert_eq!(c.precompiler_options, ["MODE=ANSI"]);
    let c = chosen(&["P(cobsql) END-C MODE=ANSI ENDP".into()], &["P(cobsql) CSQLT=SYBASE CSQLT=ORA8 END-C END_OF_FETCH=100 ENDP".into()]).unwrap().unwrap();
    assert_eq!((c.precompiler_options, c.wrong_type), (vec!["MODE=ANSI".to_string(), "END_OF_FETCH=100".to_string()], Some("ORA8".to_string())));
    let c = of_source(&[], b"      $SET P(cobsql) CSQLT=ORA8 CSQLT=ORACLE\n       IDENTIFICATION DIVISION.\n", Layout::Fixed).unwrap().unwrap();
    assert_eq!(c, Cobsql::default());
    // Options which Pro*COBOL does not take are not passed; why is told where the source is checked.
    assert_eq!(chosen(&[], &["P(cobsql) END-C END_OF_FETCH=99 ENDP".into()]).unwrap().unwrap().precompiler_options, [""; 0]);
}

/// Options for Pro*COBOL both in PREPROCESS(cobsql) and given elsewhere (the command line, a project) are refused,
/// as no page tells which counts (qfm1742952511753, vpw1742952351254; Pro*COBOL 26, 14.3.1); DEFINE, of which each one adds a symbol (Pro*COBOL 26ai,
/// 14-14), may be in both.
#[test]
fn cobsql_options_named_twice() {
    use cobaltite_rules::cobsql::named_twice;
    let cobsql = ["MODE=ANSI".to_string(), "DEFINE=X".to_string()];
    assert_eq!(named_twice(&cobsql, &[&["END_OF_FETCH=100".to_string(), "DEFINE=Y".to_string()]]), None);
    let why = named_twice(&cobsql, &[&[], &["mode=oracle".to_string()]]).unwrap();
    assert!(why.contains("the option MODE of Pro*COBOL") && why.contains("qfm1742952511753") && why.contains("vpw1742952351254") && why.contains("26, 14.3.1"), "{why}");
}

/// Columns are bytes in Micro Focus (Dialect::counts_bytes), so in fixed format a line with characters of more than
/// one byte ends at its 72nd byte; SOURCEFORMAT in a literal changes nothing; SOURCEFORMAT of the directives from
/// outside the source counts for its first line, as these come first (GUID-BC811861 of Visual COBOL 8.0).
#[test]
fn cobsql_pre_scan_bytes_and_formats() {
    use cobaltite_rules::cobsql::{leading_sets, of_source, Layout};
    // 6 + "$SET CONSTANT A " (16) + a literal of 24 characters of 2 bytes each in quotes (50) = 72 bytes, then ` X`.
    let line = format!("000100$SET CONSTANT A \"{}\" X\n", "é".repeat(24));
    assert_eq!(leading_sets(line.as_bytes(), Layout::Fixed, None).unwrap(), [format!("CONSTANT A \"{}\"", "é".repeat(24))]);
    let quoted = "      $SET CONSTANT A \"SOURCEFORMAT(FREE)\"\n$SET P(cobsql)\n";
    assert_eq!(leading_sets(quoted.as_bytes(), Layout::Fixed, None).unwrap(), ["CONSTANT A \"SOURCEFORMAT(FREE)\""]);
    let free = b"$SET P(cobsql) END-C MODE=ANSI ENDP\nIDENTIFICATION DIVISION.\n";
    assert_eq!(of_source(&[], free, Layout::Fixed), Ok(None));
    let c = of_source(&["SOURCEFORMAT\"FREE\"".into()], free, Layout::Fixed).unwrap().unwrap();
    assert_eq!(c.precompiler_options, ["MODE=ANSI"]);
}

/// NOPREPROCESS with PREPROCESS(cobsql) is refused: it cannot be in `$SET` ("$SET: No (with NOPREPROCESS)",
/// HRCDRHCDIR56 of Visual COBOL 11.0; cyadir of Server Express 2.0), and no page tells what, from outside the
/// source, it does with a PREPROCESS(cobsql), so it is refused before it as after it. Without the directive it is no
/// matter here.
#[test]
fn cobsql_with_nopreprocess() {
    use cobaltite_rules::cobsql::chosen;
    for (outside, sets) in [(vec!["P(cobsql) END-C ENDP NOPREPROCESS"], vec![]), (vec!["P(cobsql) END-C ENDP", "NOP"], vec![]), (vec![], vec!["P(cobsql) END-C ENDP", "NOPREPROCESS"]), (vec!["NOPREPROCESS", "P(cobsql) END-C ENDP"], vec![]), (vec!["NOP"], vec!["P(cobsql) END-C ENDP"])] {
        let outside: Vec<String> = outside.into_iter().map(String::from).collect();
        let sets: Vec<String> = sets.into_iter().map(String::from).collect();
        let why = chosen(&outside, &sets).unwrap_err();
        assert!(why.contains("NOPREPROCESS") && why.contains("HRCDRHCDIR56"), "{outside:?} {sets:?}: {why}");
    }
    assert_eq!(chosen(&["NOPREPROCESS".into()], &[]), Ok(None));
}

/// The lines of directives at the start of a source in Shift_JIS or EUC-JP are read in that encoding, their columns
/// being bytes ($SET statements in source code, HHBUCHCOMP08 of Visual COBOL 11.0): a literal keeps its characters,
/// also 表, whose second byte is X'5C' in Shift_JIS; bytes which are no character of the encoding are refused with
/// their line and column, never read as U+FFFD; so is a character which column 72 of fixed format cuts in two.
#[test]
fn cobsql_pre_scan_in_shift_jis_and_euc_jp_hhbuchcomp08() {
    use cobaltite_rules::cobsql::{leading_sets, of_source_in, Layout};
    for (encoding, bad) in [("Shift_JIS", [0x81u8, 0xFD]), ("EUC-JP", [0x8E, 0xFF])] {
        let enc = |t: &str| cobaltite_core::util::encode_with(t, Some(encoding)).unwrap();
        let text = enc("      $SET CONSTANT A \"日本表\"\n      $SET P(cobsql) CSQLT=ORACLE\n       IDENTIFICATION DIVISION.\n");
        assert_eq!(leading_sets(&text, Layout::Fixed, Some(encoding)).unwrap(), ["CONSTANT A \"日本表\"", "P(cobsql) CSQLT=ORACLE"], "{encoding}");
        assert!(of_source_in(&[], &text, Layout::Fixed, Some(encoding)).unwrap().is_some(), "{encoding}");
        let hex = format!("{:02X}{:02X}", bad[0], bad[1]);
        let text = [enc("      $SET P(cobsql)\n      $SET CONSTANT A \""), bad.to_vec(), enc("\"\n")].concat();
        assert_eq!(leading_sets(&text, Layout::Fixed, Some(encoding)), Err(format!("line 2, column 24: bytes X'{hex}' are no character of {encoding}")));
        let refused = of_source_in(&[], &text, Layout::Fixed, Some(encoding)).unwrap_err();
        assert!(refused.starts_with("not supported: the directives at the start of the source: line 2, column 24"), "{refused}");
        // 23 bytes up to the quote, then 25 characters of 2 bytes: the 25th is in columns 72 and 73.
        let text = enc(&format!("      $SET CONSTANT A \"{}\"\n", "日".repeat(25)));
        assert_eq!(leading_sets(&text, Layout::Fixed, Some(encoding)), Err("line 1: a character of the line of directives is in both columns 72 and 73".to_string()));
        // In free format there is no column 72.
        let text = enc(&format!("$SET CONSTANT A \"{}\"\n", "日".repeat(40)));
        assert_eq!(leading_sets(&text, Layout::Free, Some(encoding)).unwrap(), [format!("CONSTANT A \"{}\"", "日".repeat(40))]);
    }
}

/// In ISO-2022-JP the bytes of a kanji are bytes of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1
/// "ISO-2022-JP decoder"), so that column 72 of fixed format (columns are bytes, HHBUCHCOMP08 of Visual COBOL 11.0)
/// can cut a kanji or an escape sequence in two: refused with the same message as in Shift_JIS and EUC-JP, never as
/// bytes which are no character. 24 bytes up to the quote, ESC $ B in columns 25 to 27, then two bytes a kanji.
#[test]
fn cobsql_pre_scan_in_iso_2022_jp_columns_72_and_73_hhbuchcomp08() {
    use cobaltite_rules::cobsql::{leading_sets, leading_sets_of_text, Layout};
    let iso = Some("ISO-2022-JP");
    let cut = |what: &str| Err(format!("line 1: {what} of the line of directives is in both columns 72 and 73"));
    let line = |n: usize, blanks: usize| format!("      $SET CONSTANT AB{} \"{}\"\n", " ".repeat(blanks), "日".repeat(n));
    for (text, expected) in [
        // The 23rd kanji in columns 72 and 73.
        (line(25, 0), cut("a character")),
        // ESC ( B after the 22nd kanji in columns 72 to 74.
        (line(22, 0), cut("an escape sequence")),
        // One blank more: the 23rd kanji in columns 73 and 74, after the end of column 72, where the 22nd ends.
        (line(25, 1), Ok(vec![format!("CONSTANT AB  \"{}", "日".repeat(22))])),
    ] {
        let bytes = cobaltite_core::util::encode_with(&text, iso).unwrap();
        assert_eq!(leading_sets(&bytes, Layout::Fixed, iso), expected, "{text}");
        assert_eq!(leading_sets_of_text(&text, Layout::Fixed, iso), expected, "{text}");
    }
}

/// COBSQL does not expand copybooks itself: the preprocessor CP does, if it is named after COBSQL (Visual COBOL 12.0
/// for Visual Studio, cpe1742952510998). CP is not one of the preprocessors known here, so a program which names it
/// is refused, and the copybooks of COPY are never opened by Pro*COBOL (what that leaves to them: cobaltite-cli
/// tests/input.rs `cobsql_items_in_copybooks`).
#[test]
fn cobsql_copybooks_left_to_cp_cpe1742952510998() {
    let (out, s) = set("P(cobsql) END-C ENDP P(cp)");
    assert!(out.len() == 1 && out[0].to_ascii_uppercase().contains("P(CP)") && out[0].contains("CP expands the copybooks") && out[0].contains("cpe1742952510998"), "{out:?}");
    assert!(s.cobsql.is_some_and(|c| c.precompiler_options.is_empty()));
}

/// COBSQL does not take programs compiled to .NET or JVM code (CSQL-F-048, npw1742952538665). Cobaltite does not
/// compile to them: the directives which choose them are refused, with COBSQL as without it.
#[test]
fn cobsql_without_dotnet_and_jvm_npw1742952538665() {
    for directive in ["ILGEN", "JVMGEN"] {
        for line in [format!("P(cobsql) END-C ENDP {directive}"), directive.to_string()] {
            let (out, _) = set(&line);
            assert!(out.len() == 1 && out[0].contains(directive) && out[0].contains(".NET or JVM code"), "{line}: {out:?}");
        }
    }
}
