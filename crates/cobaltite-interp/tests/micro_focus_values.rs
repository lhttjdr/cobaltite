//! Values and forms of the directives of Micro Focus which the pages of Enterprise Developer 2.3 do not have and a later
//! product brought, driven through programs: refused under the products before it (nothing runs), run under the first
//! product which has it. The pages are those of the Japanese Enterprise Developer editions
//! (tools/mf-manuals/ja-23-directive-changes.tsv): NO-SOURCETABSTOP (HRCDRHCDIRCE), SIGN (HRCDRHCDIR61), RECMODE"RMCOBOL"
//! (HRCDRHCDIR5H), DIALECT"ACU" (HRCDRHCDIR2P) and NOPRINT-EXT (HRCDRHCDIR58) from 2.3 Update 1, COMP"opt"
//! (HRCDRHCDIR1Z) from 2.3 Update 2, CHECKDIV"ACOS" and "ISO2002" (HRCDRHCDIR1U) from 4.0. T0400.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

/// The programs of `source` (fixed format) under the syntax `syntax`, with `outside` as the directives from outside the
/// source.
fn lowered(source: &str, syntax: &str, outside: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let config = ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let parser = CobolParser::new(config).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
    let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
    let directives = std::sync::Arc::new(cobaltite_semantics::Directives::gather(&std::env::temp_dir(), None, None, &lines).unwrap());
    let options = Options { rules, directives, byte_order_mark: Some(false), ..Options::of(Dialect::MicroFocus) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What the programs show, or how they fail.
#[track_caller]
fn shown(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// A program in fixed format, with `$SET options` before it if there are any.
fn fixed(options: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
}

/// The program is refused, before anything runs, with the option `option` and the reason `why`.
#[track_caller]
fn refused(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>, option: &str, why: &str) {
    let errors = programs.map(|_| ()).unwrap_err();
    let expected = format!("not supported: the option {option}, {why}");
    assert!(errors.iter().any(|e| e.contains(&expected)), "{expected}: {errors:?}");
}

/// The products of level 18 before 2.3 Update 1 and the levels before 18.
const BEFORE_2_3_UPDATE_1: [&str; 5] = ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-12"];

/// HRCDRHCDIRCE: the page of SOURCETABSTOP of 2.3 has only SOURCETABSTOP"number"; that of 2.3 Update 1 adds
/// NO-SOURCETABSTOP, with which a tab in a literal stays x"09". Refused also from outside the source (as in cobol.dir).
#[test]
fn no_sourcetabstop_from_2_3_update_1_hrcdrhcdirce() {
    let program = fixed("NO-SOURCETABSTOP", "", "    DISPLAY \"A\tB\"");
    let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SOURCETABSTOP of 2.3 (HRCDRHCDIRCE of Enterprise Developer 2.3) has only SOURCETABSTOP\"number\"";
    // The levels up to 12 have no SOURCETABSTOP at all (cyadir), and are refused for that.
    for syntax in ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:VC-2.1", "MF:LEVEL-17", "MF:LEVEL-16"] {
        refused(lowered(&program, syntax, &[]), "NO-SOURCETABSTOP", why);
        refused(lowered(&fixed("", "", "    DISPLAY \"A\""), syntax, &["NO-SOURCETABSTOP"]), "NO-SOURCETABSTOP", why);
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF"] {
        assert_eq!(shown(lowered(&program, syntax, &[])), "A\tB\n", "{syntax}");
    }
}

/// HRCDRHCDIR61: the page of SIGN of 2.3 has only ASCII and EBCDIC; that of 2.3 Update 1 adds the conventions MF, IBM,
/// ACU, MBP, NCR, REALIA and VAX and the places of the sign, as LEADING.
#[test]
fn sign_values_from_2_3_update_1_hrcdrhcdir61() {
    let data = "01 G.\n    05 A PIC S99 VALUE -12.\n    05 B PIC S99 SIGN LEADING VALUE -12.";
    let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of SIGN of 2.3 (HRCDRHCDIR61 of Enterprise Developer 2.3) has only ASCII and EBCDIC";
    for option in ["SIGN\"LEADING\"", "SIGN\"MF\"", "SIGN\"VAX\""] {
        for syntax in BEFORE_2_3_UPDATE_1 {
            refused(lowered(&fixed(option, data, "    DISPLAY G"), syntax, &[]), option, why);
        }
    }
    for syntax in BEFORE_2_3_UPDATE_1 {
        assert_eq!(shown(lowered(&fixed("SIGN\"ASCII\"", data, "    DISPLAY G"), syntax, &[])), "1rq2\n", "{syntax}");
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF"] {
        assert_eq!(shown(lowered(&fixed("SIGN\"LEADING\"", data, "    DISPLAY G"), syntax, &[])), "q2q2\n", "{syntax}");
    }
}

/// HRCDRHCDIR1Z: the page of COMP of 2.3 and 2.3 Update 1 has only COMP and NOCOMP; that of 2.3 Update 2 adds COMP"opt"
/// (BINARY, DISPLAY, PACKED, UNPACKED; UNPACKED since T0603, see `comp_unpacked_*` in micro_focus_defaults.rs).
#[test]
fn comp_value_from_2_3_update_2_hrcdrhcdir1z() {
    let data = "01 C PIC 9(3) COMP VALUE 12.\n01 D PIC 9(3).";
    let procedure = "    ADD 1 TO C\n    MOVE C TO D\n    DISPLAY D";
    let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 2: the page of COMP of 2.3 and 2.3 Update 1 (HRCDRHCDIR1Z of Enterprise Developer 2.3 and 2.3 Update 1) has only COMP and NOCOMP";
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3", "MF:LEVEL-17", "MF:LEVEL-12"] {
        for option in ["COMP\"PACKED\"", "COMP\"DISPLAY\"", "COMP\"BINARY\"", "COMP\"UNPACKED\""] {
            refused(lowered(&fixed(option, data, procedure), syntax, &[]), option, why);
        }
    }
    let display = shown(lowered(&fixed("COMP\"DISPLAY\"", data, procedure), "MF", &[]));
    assert_eq!(display, "013\n");
    for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18"] {
        assert_eq!(shown(lowered(&fixed("COMP\"DISPLAY\"", data, procedure), syntax, &[])), display, "{syntax}");
    }
}

/// HRCDRHCDIR5H: the page of RECMODE of 2.3 does not have RMCOBOL; that of 2.3 Update 1 has it.
#[test]
fn recmode_rmcobol_from_2_3_update_1_hrcdrhcdir5h() {
    let program = fixed("RECMODE\"RMCOBOL\"", "", "    DISPLAY \"A\"");
    let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of RECMODE of 2.3 (HRCDRHCDIR5H of Enterprise Developer 2.3) does not have RMCOBOL";
    for syntax in BEFORE_2_3_UPDATE_1 {
        refused(lowered(&program, syntax, &[]), "RECMODE\"RMCOBOL\"", why);
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF"] {
        assert_eq!(shown(lowered(&program, syntax, &[])), "A\n", "{syntax}");
    }
}

/// HRCDRHCDIR2P: the page of DIALECT of 2.3 does not have ACU; that of 2.3 Update 1 has it. What DIALECT"ACU" sets,
/// SIGN"ACU" among others, is not checked by the product.
#[test]
fn dialect_acu_from_2_3_update_1_hrcdrhcdir2p() {
    let program = fixed("DIALECT\"ACU\" DISPLAY\"CONSOLE\"", "", "    DISPLAY \"A\"");
    let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of DIALECT of 2.3 (HRCDRHCDIR2P of Enterprise Developer 2.3) does not have ACU";
    for syntax in BEFORE_2_3_UPDATE_1 {
        refused(lowered(&program, syntax, &[]), "DIALECT\"ACU\"", why);
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF"] {
        assert_eq!(shown(lowered(&program, syntax, &[])), "A\n", "{syntax}");
    }
}

/// HRCDRHCDIR58: the page of PRINT-EXT of 2.3 has no NO form (with no PRINT-EXT no extension is added); that of 2.3
/// Update 1 adds NOPRINT-EXT, the default. PRINT-EXT"ext" stays.
#[test]
fn noprint_ext_from_2_3_update_1_hrcdrhcdir58() {
    let program = fixed("NOPRINT-EXT", "", "    DISPLAY \"A\"");
    let why = "which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of PRINT-EXT of 2.3 (HRCDRHCDIR58 of Enterprise Developer 2.3) has no NO form";
    for syntax in BEFORE_2_3_UPDATE_1 {
        refused(lowered(&program, syntax, &[]), "NOPRINT-EXT", why);
        assert_eq!(shown(lowered(&fixed("PRINT-EXT\"PRN\"", "", "    DISPLAY \"A\""), syntax, &[])), "A\n", "{syntax}");
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF"] {
        assert_eq!(shown(lowered(&program, syntax, &[])), "A\n", "{syntax}");
    }
}

/// HRCDRHCDIR1U: the page of CHECKDIV of 2.3, its updates and 3.0 has only ANSI, COBOL370, ENTCOBOL, MVS, OS390, OSVS and
/// VSC2; that of 4.0 adds ACOS and ISO2002. With ACOS DIVIDE by zero gives the dividend. Level 19 alone stands for 4.0.
#[test]
fn checkdiv_acos_iso2002_from_4_0_hrcdrhcdir1u() {
    let data = "01 A PIC 9(3) VALUE 125.\n01 Z PIC 9 VALUE 0.\n01 Q PIC 9(3).\n01 R PIC 9(3).";
    let procedure = "    DIVIDE A BY Z GIVING Q REMAINDER R\n    DISPLAY Q \" \" R";
    let why = "which came with Visual COBOL and Enterprise Developer 4.0: the page of CHECKDIV of 2.3 to 3.0 (HRCDRHCDIR1U of Enterprise Developer 2.3, 2.3 Update 1, 2.3 Update 2 and 3.0)";
    for option in ["CHECKDIV\"ACOS\"", "CHECKDIV\"ISO2002\""] {
        for syntax in ["MF:VC-3.0", "MF:VC-2.3-U2", "MF:VC-2.3", "MF:LEVEL-18", "MF:LEVEL-12"] {
            refused(lowered(&fixed(option, data, procedure), syntax, &[]), option, why);
        }
    }
    for syntax in ["MF:VC-4.0", "MF:LEVEL-19", "MF"] {
        assert_eq!(shown(lowered(&fixed("CHECKDIV\"ACOS\"", data, procedure), syntax, &[])), "125 125\n", "{syntax}");
        assert!(lowered(&fixed("CHECKDIV\"ISO2002\"", data, "    DISPLAY A"), syntax, &[]).is_ok(), "{syntax}");
    }
}

/// The parameter ROCKET, the name of MF from 11.0 ("What was new in 11.0", p. 28 of the Cumulative Changes from Server
/// Express to Visual COBOL for Eclipse (UNIX) 12.0): refused before 11.0 (2.3 has only ASCII and EBCDIC for SIGN,
/// HRCDRHCDIR61), taken from 11.0 as MF.
#[test]
fn rocket_from_11_0_cumulative_changes_12_0_p28() {
    let data = "01 G.\n    05 A PIC S99 VALUE -12.\n    05 B PIC S99 SIGN LEADING VALUE -12.";
    let why = "which came with Visual COBOL and Enterprise Developer 11.0, which renamed the parameter MF to ROCKET (\"What was new in 11.0\", p. 28 of the Cumulative Changes";
    for option in ["SIGN\"ROCKET\"", "DIALECT\"ROCKET\"", "ARITHMETIC\"ROCKET\""] {
        for syntax in ["MF:VC-10.0", "MF:VC-4.0", "MF:VC-2.3"] {
            refused(lowered(&fixed(option, data, "    DISPLAY G"), syntax, &[]), option, why);
        }
        for syntax in ["MF:VC-11.0", "MF"] {
            assert_eq!(shown(lowered(&fixed(option, data, "    DISPLAY G"), syntax, &[])), "1rq2\n", "{option} {syntax}");
        }
    }
}
