//! What DIALECT of Micro Focus sets by the pages of each product, driven through programs (T0401): the pages of the dialects
//! (HRCDRHCDIRB0 to BC, GUID-890698BF for DOSVS) of the Japanese Enterprise Developer 2.1 to 5.0 differ from those of 11.0,
//! and so do the names of the dialect of COBOL/370 in RECMODE (HRCDRHCDIR5H) and PERFORM-TYPE (HRCDRHCDIR53). See
//! `directive-sets/MF.toml` of cobaltite-rules.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

/// The programs of `source` (fixed format) under the syntax `syntax`, with `outside` as the directives from outside the
/// source.
fn lowered(source: &str, syntax: &str, outside: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
    let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
    let directives = std::sync::Arc::new(cobaltite_semantics::Directives::gather(&std::env::temp_dir(), None, None, &lines).unwrap());
    let options = Options { rules, directives, byte_order_mark: Some(false), ..Options::of(Dialect::MicroFocus) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn at(source: &str, syntax: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered(source, syntax, &[])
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

/// Refused before anything runs, with `expected` among the errors.
#[track_caller]
fn refused(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>, expected: &str) {
    let errors = programs.map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{expected}: {errors:?}");
}

/// With the levels of the policy on points no manual settles, as `UDI071=unguaranteed`.
fn accepting(source: &str, syntax: &str, levels: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    rules.unspecified.take(levels).unwrap();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// INITIALIZE of pointers at level 14, where lhpdf90b of REUZE Developer 6.0d and HRLHLHPDF90B of Studio Enterprise Edition 6.0 for
/// UNIX do not agree: UDI071, for the item, a group and a table with one, before anything runs. Not where it leaves them in any
/// case: no pointer, one in a REDEFINES, REPLACING of another category.
#[test]
fn initialize_pointers_at_level_14_udi071_lhpdf90b_hrlhlhpdf90b() {
    let data = "01 G.\n  05 GG OCCURS 2.\n    10 P USAGE POINTER.\n  05 X PIC X.\n01 Q USAGE POINTER.\n01 R PIC X.\n01 F.\n  05 FA PIC X(8).\n  05 FP REDEFINES FA USAGE POINTER.\n01 O OBJECT REFERENCE.";
    let program = |statement: &str| {
        let procedure = format!("    DISPLAY 'runs'\n    SET P(1) P(2) Q TO ADDRESS OF R\n    MOVE 'x' TO X\n    {statement}\n    IF P(2) = NULL DISPLAY 'NULL' X END-IF\n    IF Q = NULL DISPLAY 'NULL' END-IF");
        fixed("", data, &procedure)
    };
    for (statement, item, accepted) in [
        ("INITIALIZE G", "G", "runs\nNULL \n"), ("INITIALIZE X Q", "Q", "runs\nNULL\n"), ("INITIALIZE GG(2)", "GG", "runs\nNULLx\n"), ("INITIALIZE O", "O", "runs\n"),
        ("INITIALIZE G REPLACING DATA-POINTER BY Q", "G", "runs\n"),
    ] {
        for syntax in ["MF:LEVEL-14", "MF:LEVEL-13"] {
            for level in ["refuse", "measured"] {
                let expected = format!("not supported: INITIALIZE of {item}, which is or has a pointer or an object reference, as the books of level 14 do not agree on whether it sets it (lhpdf90b, HRLHLHPDF90B) (UDI071 unspecified.directives.initialize-pointers-level-14, unknown: ");
                refused(accepting(&program(statement), syntax, level), &expected);
            }
            assert_eq!(shown(accepting(&program(statement), syntax, "UDI071=unguaranteed")), accepted, "{syntax} {statement}");
        }
    }
    for statement in ["INITIALIZE X", "INITIALIZE F", "INITIALIZE G Q REPLACING ALPHANUMERIC BY 'y'"] {
        assert_eq!(shown(at(&program(statement), "MF:LEVEL-14")), "runs\n", "{statement}");
    }
}

/// The level and INITPTR tell whether INITIALIZE makes pointers NULL (HRLHLHPDF90B, GUID-71314EC2); the products of level 12
/// always do (lhpdf90b), those up to level 11 never (lrpdf9).
#[test]
fn initialize_pointers_by_the_level_hrlhlhpdf90b_guid_71314ec2() {
    let data = "01 G.\n  05 P USAGE POINTER.\n  05 X PIC X.\n01 Q USAGE POINTER.\n01 R PIC X.";
    let procedure = "    SET P Q TO ADDRESS OF R\n    MOVE 'x' TO X\n    INITIALIZE G Q\n    IF P = NULL AND Q = NULL DISPLAY 'NULL' X END-IF\n    IF P = ADDRESS OF R AND Q = P DISPLAY 'KEPT' X END-IF";
    for (syntax, line, expected) in [
        ("MF", "", "NULL \n"), ("MF", "LANGLEVEL\"15\"", "NULL \n"), ("MF", "LANGLEVEL\"14\"", "KEPT \n"), ("MF", "NOMF", "KEPT \n"),
        ("MF", "LANGLEVEL\"14\" INITPTR", "NULL \n"), ("MF", "LANGLEVEL\"15\" NOINITPTR", "KEPT \n"), ("MF:VC-2.1", "MF\"14\"", "KEPT \n"),
        ("MF:SX-5.0", "MF\"9\"", "NULL \n"), ("MF:SX-2.2", "", "KEPT \n"), ("MF:OC-4.1", "", "KEPT \n"),
    ] {
        assert_eq!(shown(at(&fixed(line, data, procedure), syntax)), expected, "{syntax} {line}");
    }
}

/// `--dialect MF:LEVEL-1` and `MF:LEVEL-2`: ALPHABETIC takes no lower-case letters, which MF"3" adds (compatibility-guide-90 of COBOL for UNIX
/// for HP MPE/iX). With LANGLEVEL"1" and "2" in later products it does, as ANS85, the default, has it at every level (HRCDRHCDIR18,
/// cyadir).
#[test]
fn alphabetic_by_the_level_compatibility_guide_90() {
    let procedure = "    IF A ALPHABETIC DISPLAY 'A' ELSE DISPLAY '-' END-IF\n    IF B ALPHABETIC DISPLAY 'B' ELSE DISPLAY '-' END-IF";
    for (syntax, line, expected) in [
        ("MF", "", "A\nB\n"), ("MF", "LANGLEVEL\"2\"", "A\nB\n"), ("MF", "LANGLEVEL\"1\"", "A\nB\n"), ("MF:OC-4.1", "MF\"2\"", "A\nB\n"),
        ("MF:LEVEL-1", "", "-\nB\n"), ("MF:LEVEL-2", "", "-\nB\n"), ("MF:LEVEL-3", "", "A\nB\n"),
    ] {
        assert_eq!(shown(at(&fixed(line, "01 A PIC X(3) VALUE 'aB '.\n01 B PIC X(3) VALUE 'AB '.", procedure), syntax)), expected, "{syntax} {line}");
    }
}

/// Which names of 31 characters run: with a level up to 10 none, as it cuts them (HRCDRHCDIR4E), but with the products of
/// level 11, whose page does not say so (cyadir) and whose words may have 31 characters (lrclan). With those up to level 10 none
/// at all, whatever the name is of: a word has "not more than 30 characters" (lrclan of Object COBOL 4.1). DIALECT"MF" takes the
/// place of a level before it, and MF alone is MF"10" at level 11; elsewhere what it does after a level is the point UDI070.
#[test]
fn names_of_31_characters_by_the_level_hrcdrhcdir4e_cyadir_lrclan() {
    let name = "A".repeat(31);
    let source = fixed("", &format!("01 {name} PIC X."), "    DISPLAY 'OK'");
    for (syntax, line) in [
        ("MF:SX-2.0", ""), ("MF:SX-2.0", "MF\"10\""), ("MF:SX-2.2", "MF\"9\" MF"), ("MF:NE-3.1", "MF\"10\""),
        ("MF", "MF\"9\" DIALECT\"MF\""), ("MF:SX-2.0", "MF\"9\" DIALECT\"MF\""), ("MF:SX-2.2", "MF\"9\" DIALECT\"MF\""),
    ] {
        assert_eq!(shown(lowered(&source, syntax, &[line])), "OK\n", "{syntax} {line}");
    }
    for syntax in ["MF", "MF:SX-5.0", "MF:VC-2.1"] {
        refused(lowered(&source, syntax, &["MF\"10\""]), "which has more than 30 characters, of which only so many count");
        refused(lowered(&source, syntax, &["MF\"9\" MF"]), "UDI070 unspecified.directives.mf-without-level");
    }
    let paragraph = fixed("", "01 A PIC X.", &format!("    DISPLAY 'runs'.\n{name}.\n    DISPLAY 'OK'"));
    let expected = format!("not supported: the name {name}, which has more than 30 characters, the most a word has in the books of the products up to level 10 (lrclan of Object COBOL 4.1)");
    for syntax in ["MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-9"] {
        for line in ["", "MF\"9\"", "NOMF"] {
            refused(lowered(&source, syntax, &[line]), &expected);
            refused(lowered(&paragraph, syntax, &[line]), &expected);
        }
        let short = fixed("", &format!("01 {} PIC X.", "A".repeat(30)), "    DISPLAY 'OK'");
        assert_eq!(shown(at(&short, syntax)), "OK\n", "{syntax}");
    }
}

/// HRCDRHCDIRB7: DIALECT"MF" sets FASTINIT from 3.0 on, not in 2.1 to 2.3 Update 2, whose page has neither FASTINIT nor
/// NOFASTINIT, so that a FASTINIT or NOFASTINIT before it stays. With FASTINIT INITIALIZE gives the other elements of a table
/// the FILLER of the first (HRLHLHPDF90B, GUID-4ADDAE29). In 2.1 to 2.2 Update 1 it also sets COMP5-BYTE-ORDER"NATIVE", the
/// default (HRCDRHCDIRCD), which changes nothing.
#[test]
fn dialect_mf_sets_fastinit_from_3_0_hrcdrhcdirb7() {
    let data = "01 T.\n  05 TE OCCURS 3.\n    10 FILLER PIC X.\n    10 TX PIC X.\n01 TV REDEFINES T PIC X(6).\n01 C PIC S9(4) COMP-5 VALUE -2.";
    let procedure = "    MOVE 'abcdef' TO TV\n    INITIALIZE T\n    DISPLAY '[' TV '] ' C";
    let (fast, standard) = ("[a a a ] -00002\n", "[a c e ] -00002\n");
    for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18"] {
        assert_eq!(shown(at(&fixed("NOFASTINIT DIALECT\"MF\"", data, procedure), syntax)), standard, "{syntax}");
        assert_eq!(shown(at(&fixed("DIALECT\"MF\"", data, procedure), syntax)), standard, "{syntax}");
        assert_eq!(shown(at(&fixed("FASTINIT DIALECT\"MF\"", data, procedure), syntax)), fast, "{syntax}");
        assert_eq!(shown(lowered(&fixed("", data, procedure), syntax, &["FASTINIT", "DIALECT\"MF\""])), fast, "{syntax}");
    }
    for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
        assert_eq!(shown(at(&fixed("NOFASTINIT DIALECT\"MF\"", data, procedure), syntax)), fast, "{syntax}");
    }
}

/// HRCDRHCDIRB0: DIALECT"ANS85" sets COMS85 in 2.1 to 4.0, which allows the syntax of the communication module (HRCDRHCDIR22).
/// The compilers from level 13 on do not support the module (COBCH1895), so a program with a CD is refused before it runs, and
/// one without runs. From 5.0 on the dialect does not set it, and there is no such directive.
#[test]
fn dialect_ans85_sets_coms85_up_to_4_0_hrcdrhcdirb0() {
    let source = fixed("DIALECT\"ANS85\"", "01 N PIC 9 VALUE 7.", "    DISPLAY N");
    let with_cd = |options: &str| fixed(options, "01 N PIC 9 VALUE 7.\nCOMMUNICATION SECTION.\nCD C FOR INPUT.\n01 C-REC PIC X(87).", "    DISPLAY N");
    let none = "this compiler does not have the communication module of COBOL 85, by the rule run.communication";
    for syntax in ["MF:LEVEL-13", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19"] {
        for directive in ["DIALECT\"ANS85\"", "COMS85"] {
            assert_eq!(shown(at(&fixed(directive, "01 N PIC 9 VALUE 7.", "    DISPLAY N"), syntax)), "7\n", "{syntax} {directive}");
            assert_eq!(shown(lowered(&fixed("", "01 N PIC 9 VALUE 7.", "    DISPLAY N"), syntax, &[directive])), "7\n", "{syntax} {directive}");
            refused(at(&with_cd(directive), syntax), none);
            refused(lowered(&with_cd(""), syntax, &[directive]), none);
        }
    }
    for syntax in ["MF:VC-5.0", "MF:VC-6.0", "MF"] {
        assert_eq!(shown(at(&source, syntax)), "7\n", "{syntax}");
        refused(at(&with_cd("DIALECT\"ANS85\""), syntax), none);
        refused(at(&fixed("COMS85", "01 N PIC 9 VALUE 7.", "    DISPLAY N"), syntax), "not supported: the option COMS85, ");
    }
}

/// GUID-890698BF: the page of DOSVS is not in the books of 2.1 and 2.2 (their DIALECT page links HRCDRHCDIRB4, which is not
/// there), so DIALECT"DOSVS" is refused there for that; from 2.2 Update 1 on it is refused as it sets NOANS85.
#[test]
fn dialect_dosvs_without_page_in_2_1_and_2_2_guid_890698bf() {
    let source = fixed("DIALECT\"DOSVS\"", "01 N PIC 9 VALUE 7.", "    DISPLAY N");
    for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:LEVEL-16"] {
        refused(at(&source, syntax), "not supported: the option DIALECT\"DOSVS\", as the page of what it sets is not in the books of Enterprise Developer 2.1 and 2.2");
    }
    for syntax in ["MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-3.0", "MF"] {
        refused(at(&source, syntax), "not supported: the option DIALECT\"DOSVS\", as it sets NOANS85");
    }
}

/// HRCDRHCDIRB3: in 2.1 to 2.3 Update 2 the page of the dialects of COBOL/370 names them COB370, COB371 and COB372, the list
/// of the DIALECT page of 2.1 to 2.3 (HRCDRHCDIR2P) COBOL370; both names give the list. From 3.0 on the page names them
/// COBOL370 to COBOL372, and COB370 is refused for its name.
#[test]
fn dialect_cob370_names_hrcdrhcdirb3() {
    let program = |dialect: &str| fixed(&format!("DIALECT\"{dialect}\""), "01 N PIC 9 VALUE 7.", "    DISPLAY N UPON CONSOLE");
    for syntax in ["MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
        for dialect in ["COB370", "COB371", "COB372", "COBOL370", "COBOL371", "COBOL372"] {
            assert_eq!(shown(at(&program(dialect), syntax)), "7\n", "{syntax} {dialect}");
        }
    }
    for syntax in ["MF:VC-3.0", "MF:VC-5.0", "MF"] {
        refused(at(&program("COB370"), syntax), "not supported: the option DIALECT\"COB370\", which is the name of the dialect on its page in Enterprise Developer 2.1 to 2.3 Update 2 only (HRCDRHCDIRB3)");
        assert_eq!(shown(at(&program("COBOL370"), syntax)), "7\n", "{syntax}");
    }
}

const TAKEN: [&str; 7] = ["VSC23", "VSC24", "COBOL370", "COBOL371", "COBOL372", "ENTCOBOL", "OS390"];
const LEVELS: [&str; 5] = ["refuse", "measured", "unguaranteed", "UDI=measured", "UDI=unguaranteed"];

/// The dialects of the mainframe from VS COBOL II release 3 on run at each product which has their page (HRCDRHCDIRB3, B5, B9,
/// BC), as $SET and from outside: with DISPLAY upon the console, and with one without UPON after NOOUTDD.
#[test]
fn mainframe_dialects_run_hrcdrhcdirb3_b5_b9_bc() {
    let data = "01 T PIC X(3) VALUE 'abc'.\n01 N PIC 9(3) COMP-3 VALUE 41.";
    let run_it = "    ADD 1 TO N\n    IF T < '123' AND N = 42 MOVE 'EBC' TO T END-IF\n    DISPLAY T N";
    for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
        for dialect in TAKEN {
            // Letters are less than digits in EBCDIC, which each sets (CHARSET"EBCDIC", HRCDRHCDIR1Q).
            let set = format!("DIALECT\"{dialect}\"");
            let console = format!("{run_it} UPON CONSOLE");
            assert_eq!(shown(at(&fixed(&set, data, &console), syntax)), "EBC042\n", "{syntax} {dialect}");
            assert_eq!(shown(lowered(&fixed("", data, &console), syntax, &[&set])), "EBC042\n", "{syntax} {dialect}");
            assert_eq!(shown(at(&fixed(&format!("{set} NOOUTDD"), data, run_it), syntax)), "EBC042\n", "{syntax} {dialect}");
            assert_eq!(shown(lowered(&fixed("", data, run_it), syntax, &[&set, "NOOUTDD"])), "EBC042\n", "{syntax} {dialect}");
            assert_eq!(shown(lowered(&fixed("NOOUTDD", data, run_it), syntax, &[&set])), "EBC042\n", "{syntax} {dialect}");
            assert_eq!(shown(at(&fixed(&format!("{set} DIALECT\"MF\""), data, run_it), syntax)), "abc042\n", "{syntax} {dialect}");
            // Up to 2.2 Update 1 it writes lines, see `display_with_outdd_hrcdrhcdir4z`.
            if !["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1"].contains(&syntax) {
                refused(at(&fixed(&format!("NOOUTDD {set}"), data, run_it), syntax), "not supported: DISPLAY without UPON with OUTDD");
            }
        }
    }
    // Before 2.1 they are refused.
    for syntax in ["MF:LEVEL-11", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
        for dialect in TAKEN {
            refused(at(&fixed(&format!("DIALECT\"{dialect}\""), data, "    DISPLAY T UPON CONSOLE"), syntax), "as only the lists of 2.1 and later (HRCDRHCDIR2P) are carried out here");
        }
    }
}

/// "Limited to 31 digits with ENTCOBOL, to 38 with MF" (ARITH, GUID-6BDF1E81): a longer item is refused.
#[test]
fn digits_with_entcobol_guid_6bdf1e81() {
    let program = |set: &str, digits: u8| fixed(set, &format!("01 N PIC 9({digits}) COMP-3 VALUE 7."), "    ADD 1 TO N\n    IF N = 8 DISPLAY 'EIGHT' UPON CONSOLE END-IF");
    assert_eq!(shown(at(&program("DIALECT\"ENTCOBOL\"", 31), "MF")), "EIGHT\n");
    assert!(at(&program("DIALECT\"ENTCOBOL\"", 32), "MF").is_err());
    assert_eq!(shown(at(&program("", 38), "MF")), "EIGHT\n");
}

/// HRCDRHCDIR4Z: with OUTDD a DISPLAY without UPON or upon SYSOUT writes to a file. Whose records are of R, it is refused before anything
/// runs, also where the statement is not reached and in a nested program, unless the point UDI030 is `unguaranteed`; one upon another
/// device does what it does without OUTDD. The runs are in apps/cobaltite-cli/tests/mf_outdd.rs.
#[test]
fn display_with_outdd_hrcdrhcdir4z() {
    use cobaltite_ir::Operation;
    use cobaltite_runtime::files::Organization;
    let named = |set: &str| fixed(set, "01 N PIC 9 VALUE 7.", "    DISPLAY N UPON OUT").replace("       DATA DIVISION.", "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           SYSOUT IS OUT.\n       DATA DIVISION.");
    let nested = |set: &str| format!("{}\n", fixed(set, "01 N PIC 9 VALUE 7.", "    DISPLAY N UPON CONSOLE")) + "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. U.\n       PROCEDURE DIVISION.\n           DISPLAY 'X'.\n       END PROGRAM U.\n       END PROGRAM T.\n";
    let after = "\"SYSOUT 121 R\", with which it writes to a file (HRCDRHCDIR4Z) whose records of R no manual lays out; with OUTDD\"SYSOUT 132 L\" after DIALECT\"ENTCOBOL\" \
                 it writes lines, and with NOOUTDD after DIALECT\"ENTCOBOL\" it uses the terminal";
    let files = |programs: &[cobaltite_ir::Program]| -> Vec<(String, usize, usize, Organization)> {
        let written = programs.iter().flat_map(|p| p.blocks.iter().flat_map(move |b| b.operations.iter().map(move |(o, _)| (p, o))));
        written.filter_map(|(p, o)| if let Operation::Display { file: Some((f, width)), .. } = o { Some((p, &p.files[*f], *width)) } else { None }).map(|(_, f, width)| (f.name.clone(), f.record.size, width, f.organization)).collect()
    };
    let not_reached = "    DISPLAY 'NOT HERE' UPON CONSOLE\n    STOP RUN\n    DISPLAY 'X'";
    for level in LEVELS {
        let set = "DIALECT\"ENTCOBOL\"";
        for (source, what) in [
            (fixed(set, "01 N PIC 9.", "    DISPLAY 'X'"), "DISPLAY without UPON"),
            (fixed(set, "01 N PIC 9.", "    DISPLAY 'X' WITH NO ADVANCING"), "DISPLAY without UPON"),
            (fixed(set, "01 N PIC 9.", "    DISPLAY 'X' UPON SYSOUT"), "DISPLAY UPON SYSOUT"),
            (fixed(set, "01 N PIC 9.", not_reached), "DISPLAY without UPON"),
            (named(set), "DISPLAY UPON SYSOUT"),
            (nested(set), "DISPLAY without UPON"),
        ] {
            if level.ends_with("unguaranteed") {
                let programs = accepting(&source, "MF", level).unwrap();
                assert!(programs.iter().any(|p| p.unspecified_notices.iter().any(|n| n.code == "UDI030")), "{level}");
                assert!(files(&programs).iter().all(|f| *f == ("SYSOUT".to_string(), 121, 120, Organization::Fixed)), "{level}");
                continue;
            }
            let errors = accepting(&source, "MF", level).map(|_| ()).unwrap_err();
            assert!(errors[0].starts_with(&format!("not supported: {what} with OUTDD{after} (UDI030 ")), "{level}: {errors:?}");
        }
        // Without a dialect.
        if !level.ends_with("unguaranteed") {
            let errors = accepting(&fixed("OUTDD\"A 9 R\"", "01 N PIC 9.", "    DISPLAY 'X'"), "MF", level).map(|_| ()).unwrap_err();
            assert!(errors[0].contains("with OUTDD\"A 132 L\" it writes lines, and with NOOUTDD it uses the terminal (UDI030 "), "{errors:?}");
        }
    }
    // Lines, which are the default, are written at each level: by itself and in the dialects up to 2.2 Update 1.
    let lines = |source: &str, syntax: &str| files(&at(source, syntax).unwrap());
    for (set, syntax) in [("OUTDD", "MF"), ("DIALECT\"ENTCOBOL\"", "MF:VC-2.1"), ("DIALECT\"OS390\"", "MF:VC-2.2-U1")] {
        assert_eq!(lines(&fixed(set, "01 N PIC 9.", "    DISPLAY 'X'"), syntax), [("SYSOUT".to_string(), 132, 132, Organization::Lines)], "{set} {syntax}");
    }
    assert_eq!(lines(&fixed("OUTDD\"F 80 L\"", "01 N PIC 9.", "    DISPLAY 'X' UPON SYSOUT"), "MF"), [("F".to_string(), 80, 80, Organization::Lines)]);
    // Up to level 12 the directive has the character set of the file (cyadir).
    for (set, why) in [("OUTDD\"F 80 L E\"", "with which it writes a line sequential file in EBCDIC (OUTDD, cyadir)"), ("OUTDD\"F 80 L A\"", "")] {
        let programs = at(&fixed(&format!("CHARSET\"EBCDIC\" {set}"), "01 N PIC 9.", "    DISPLAY 'X'"), "MF:LEVEL-12");
        if why.is_empty() { assert_eq!(files(&programs.unwrap()).len(), 1) } else { refused(programs, why) }
    }
    for set in ["DIALECT\"ENTCOBOL\"", "OUTDD\"F 80 L\""] {
        for device in ["CONSOLE", "SYSLIST", "SYSLST", "SYSERR"] {
            assert_eq!(at(&fixed(set, "01 N PIC 9.", &format!("    DISPLAY 'X' UPON {device}")), "MF").map(|_| ()), Ok(()), "{set} {device}");
        }
        for source in [named(&format!("{set} NOOUTDD")), nested(&format!("{set} NOOUTDD"))] {
            assert_eq!(shown(at(&source, "MF")), "7\n", "{set}");
        }
    }
}

/// HRCDRHCDIR4Z names EXHIBIT and TRACE besides DISPLAY: EXHIBIT writes to that file (its lines: apps/cobaltite-cli/tests/mf_outdd.rs), whose
/// records of R are the point UDI030, uses the terminal with NOOUTDD, and
/// READY TRACE does nothing with NOTRACE, the default (HRCDRHCDIR71), and is refused with TRACE.
#[test]
fn exhibit_and_trace_with_outdd_hrcdrhcdir4z_hrcdrhcdir71() {
    for set in ["DIALECT\"ENTCOBOL\"", "OUTDD", "DIALECT\"ENTCOBOL\" NOOUTDD"] {
        let program = |more: &str, statement: &str| fixed(&format!("{set}{more}"), "01 N PIC 9 VALUE 7.", &format!("    DISPLAY 'A' UPON CONSOLE\n    {statement}\n    DISPLAY 'B' UPON CONSOLE"));
        for level in LEVELS {
            for (more, statement) in [("", "EXHIBIT NAMED N"), ("", "EXHIBIT N"), ("", "EXHIBIT CHANGED N"), (" TRACE", "READY TRACE")] {
                if set.contains("NOOUTDD") && statement.starts_with("EXHIBIT") {
                    let expected = if statement.contains("NAMED") { "A\nN = 7\nB\n" } else { "A\n7\nB\n" };
                    assert_eq!(shown(accepting(&program(more, statement), "MF", level)), expected, "{set} {statement}");
                    continue;
                }
                if statement.starts_with("EXHIBIT") && (set == "OUTDD" || level.ends_with("unguaranteed")) {
                    assert!(accepting(&program(more, statement), "MF", level).is_ok(), "{set} {statement} {level}");
                    continue;
                }
                let errors = accepting(&program(more, statement), "MF", level).map(|_| ()).unwrap_err();
                let expected = if statement.starts_with("EXHIBIT") { "not supported: EXHIBIT with OUTDD" } else { "not supported" };
                assert!(errors.iter().any(|e| e.starts_with(expected) && (more == " TRACE" || e.contains("(UDI030 "))), "{set}{more} {statement}: {errors:?}");
            }
        }
        for statement in ["READY TRACE", "RESET TRACE"] {
            assert_eq!(shown(at(&program("", statement), "MF")), "A\nB\n", "{set} {statement}");
        }
    }
}

/// HRCDRHCDIR3O: with INDD an ACCEPT without FROM or from SYSIN reads a file, as a statement of the IR; one from the console or of the
/// date does what it does without INDD. The runs are in apps/cobaltite-cli/tests/mf_indd.rs.
#[test]
fn accept_with_indd_hrcdrhcdir3o() {
    use cobaltite_ir::{Input, Operation};
    use cobaltite_runtime::files::Organization;
    let named = |set: &str| fixed(set, "01 N PIC 9.", "    ACCEPT N FROM INN").replace("       DATA DIVISION.", "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           SYSIN IS INN.\n       DATA DIVISION.");
    let file = |source: &str, syntax: &str| {
        let programs = at(source, syntax).unwrap();
        let reads = programs[0].blocks.iter().flat_map(|b| &b.operations).find_map(|(o, _)| if let Operation::Accept { from: Input::File(f), .. } = o { Some(*f) } else { None });
        reads.map(|f| (programs[0].files[f].name.clone(), programs[0].files[f].record.size, programs[0].files[f].organization))
    };
    for (syntax, wanted) in [("MF", Organization::Fixed), ("MF:VC-2.2-U2", Organization::Fixed), ("MF:VC-2.1", Organization::Lines)] {
        for source in [fixed("DIALECT\"OS390\"", "01 N PIC 9.", "    ACCEPT N"), fixed("DIALECT\"OS390\"", "01 N PIC 9.", "    ACCEPT N FROM SYSIN"), named("DIALECT\"OS390\"")] {
            assert_eq!(file(&source, syntax), Some(("SYSIN".to_string(), 80, wanted)), "{syntax}");
        }
    }
    for set in ["DIALECT\"OS390\"", "INDD"] {
        for from in ["CONSOLE", "SYSIPT", "DATE", "TIME", "DAY-OF-WEEK"] {
            assert_eq!(file(&fixed(set, "01 N PIC 9(8).", &format!("    ACCEPT N FROM {from}")), "MF"), None, "{set} {from}");
        }
        assert_eq!(file(&named(&format!("{set} NOINDD")), "MF"), None, "{set}");
        assert_eq!(file(&fixed(&format!("{set} NOINDD"), "01 N PIC 9.", "    ACCEPT N"), "MF"), None, "{set}");
    }
    // What the statement refuses without INDD, it refuses with it.
    for (item, why) in [
        ("PIC S9(4) COMP", "has to have USAGE DISPLAY"),
        ("PIC S9(4) COMP-3", "has to have USAGE DISPLAY"),
        ("COMP-2", "which is in floating point"),
        ("PIC G(4) DISPLAY-1", "has DBCS characters"),
        // No characters go into an address, a reference or bits.
        ("POINTER", "N is a pointer, and cannot be used here"),
        ("PROCEDURE-POINTER", "N is a pointer, and cannot be used here"),
        ("OBJECT REFERENCE", "N is an object reference, which only SET, INVOKE and conditions can have"),
        ("PIC 1(4) BIT", "not supported: N here, as it has USAGE BIT (HRLHLHPDF40Q)"),
    ] {
        refused(at(&fixed("INDD DBCS\"3\"", &format!("01 N {item}."), "    ACCEPT N"), "MF"), why);
    }
}

/// The fourth part of INDD up to level 12, A or E (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1): "E only has effect when
/// CHARSET"EBCDIC" is specified". Then lines of text in EBCDIC and records in ASCII are refused, as files are neither here.
#[test]
fn character_set_of_the_file_of_indd_cyadir_hrcdrhcdir3o() {
    let read = |set: &str| at(&fixed(set, "01 N PIC X.", "    ACCEPT N"), "MF:SX-2.2").map(|_| ());
    for value in ["\"F 80 L A\"", "\"F 80 L E\"", "\"F 80 R A\"", "\"F 80 R E\"", "\"F 80 R\""] {
        assert_eq!(read(&format!("INDD{value}")), Ok(()), "{value}");
    }
    for (value, why) in [
        ("\"F 80 L\"", None),
        ("\"F 80 L A\"", None),
        ("\"F 80 R E\"", None),
        ("\"F 80 R\"", Some("reads a record sequential file in ASCII")),
        ("\"F 80 R A\"", Some("reads a record sequential file in ASCII")),
        ("\"F 80 L E\"", Some("reads a line sequential file in EBCDIC")),
    ] {
        let ended = read(&format!("CHARSET\"EBCDIC\" INDD{value}"));
        match why {
            None => assert_eq!(ended, Ok(()), "{value}"),
            Some(why) => assert!(ended.as_ref().is_err_and(|e| e[0].contains(why) && e[0].contains("cyadir")), "{value}: {ended:?}"),
        }
    }
}

/// HRCDRHCDIR6S: up to 2.2 Update 1 the lists of VSC23, VSC24 and COBOL370 to 372 (HRCDRHCDIRB3, BC) have STICKY-LINKAGE
/// without a value, which its page does not have: a program with parameters is refused at every level of the policy (UDI075),
/// also in a nested program, unless a value is given after it. ENTCOBOL and OS390 (HRCDRHCDIRB5, B9) have "2".
#[test]
fn sticky_linkage_without_a_value_hrcdrhcdir6s() {
    let with_parameters = |set: &str| {
        format!("      $SET {set}\n")
            + "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC 9 VALUE 6.\n       PROCEDURE DIVISION.\n           CALL 'U' USING N\n           DISPLAY N UPON CONSOLE\n           STOP RUN.\n       END PROGRAM T.\n"
            + "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. U.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 P PIC 9.\n       PROCEDURE DIVISION USING P.\n           ADD 1 TO P\n           GOBACK.\n       END PROGRAM U.\n"
    };
    for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-3.0", "MF"] {
        for dialect in TAKEN {
            let set = format!("DIALECT\"{dialect}\"");
            let untold = syntax.starts_with("MF:VC-2.") && syntax != "MF:VC-2.2-U2" && !matches!(dialect, "ENTCOBOL" | "OS390");
            if untold {
                for level in LEVELS {
                    let errors = accepting(&with_parameters(&set), syntax, level).map(|_| ()).unwrap_err();
                    let place = format!("not supported: a program with parameters with STICKY-LINKAGE without a value, which DIALECT\"{dialect}\" of this release sets");
                    assert!(errors[0].starts_with(&place) && errors[0].contains("(UDI075 ") && errors[0].ends_with("; no level accepts it)"), "{errors:?}");
                }
            } else {
                assert_eq!(shown(at(&with_parameters(&set), syntax)), "7\n", "{syntax} {dialect}");
            }
            for value in ["STICKY-LINKAGE\"1\"", "STICKY-LINKAGE\"2\"", "NOSTICKY-LINKAGE"] {
                assert_eq!(shown(at(&with_parameters(&format!("{set} {value}")), syntax)), "7\n", "{syntax} {dialect} {value}");
            }
        }
    }
}

const SIGNED: &str = "01 Z PIC S9(3) VALUE -12.\n01 F PIC S9(3) SIGN LEADING VALUE -12.\n01 L PIC S9(3) SIGN LEADING SEPARATE VALUE -7.\n\
01 B PIC S9(4) COMP VALUE -1234.\n01 K PIC S9(3) COMP-3 VALUE -45.\n01 Q PIC S9(3) COMP-3 VALUE 45.\n01 U PIC 9(3) VALUE 8.\n01 V PIC S9(2)V9 VALUE 1.5.";

/// DISPSIGN (GUID-D16C5A95) with the dialects of the IBM mainframe: with COMPAT, the default, the sign is shown unformatted as on
/// the mainframe, as a letter for the last digit; with SEP always in front. Before 4.0, which has no DISPSIGN, and without such
/// a dialect the sign is separate (HRLHLHPDF80D), but at 3.0 a dialect of the mainframe has one of USAGE DISPLAY as it is stored (release
/// notes of Visual COBOL 3.0, 2879364). COMP-3 with a sign and such a dialect before 4.0 is the point UDT078 (KB 2315).
#[test]
fn signs_with_dispsign_guid_d16c5a95() {
    let program = |set: &str, items: &str| fixed(set, SIGNED, &items.split(' ').map(|i| format!("    DISPLAY {i} UPON CONSOLE")).collect::<Vec<_>>().join("\n"));
    let all = "Z F L B K Q U V";
    // The dialects set NOTRUNC, with which COMP has a digit more than its picture.
    let compat = "01K\n}12\n-007\n0123M\n04N\n045\n008\n01E\n";
    let sep = "-012\n-012\n-007\n-01234\n-045\n+045\n008\n+015\n";
    for syntax in ["MF:VC-4.0", "MF:VC-5.0", "MF:VC-12.0", "MF"] {
        for dialect in TAKEN {
            for (more, wanted) in [("", compat), (" DISPSIGN\"COMPAT\"", compat), (" DISPSIGN\"SEP\"", sep), (" DISPSIGN\"SEP\" DISPSIGN\"COMPAT\"", compat)] {
                assert_eq!(shown(at(&program(&format!("DIALECT\"{dialect}\"{more}"), all), syntax)), wanted, "{syntax} {dialect}{more}");
            }
            assert_eq!(shown(at(&program(&format!("DISPSIGN\"SEP\" DIALECT\"{dialect}\""), all), syntax)), sep, "{syntax} {dialect}");
        }
    }
    for (syntax, set) in [("MF", "DISPSIGN\"SEP\""), ("MF", "DIALECT\"ENTCOBOL\" DIALECT\"MF\"")] {
        assert_eq!(shown(at(&program(set, all), syntax)), "012-\n-012\n-007\n-1234\n-045\n+045\n008\n015+\n", "{syntax} {set}");
    }
    for (syntax, wanted) in [("MF:VC-2.2", "012-\n-012\n-007\n-01234\n008\n015+\n"), ("MF:VC-3.0", "01K\n}12\n-007\n-01234\n008\n01E\n")] {
        let set = "DIALECT\"ENTCOBOL\"";
        assert_eq!(shown(at(&program(set, "Z F L B U V"), syntax)), wanted, "{syntax}");
        for item in ["K", "Q"] {
            refused(at(&program(set, item), syntax), &format!("not supported: DISPLAY of {item}, COMP-3 with a sign, with a directive or dialect of the IBM mainframe"));
        }
    }
}

/// What the page of DISPSIGN (GUID-D16C5A95) leaves open is refused at every level of the policy: COMPAT of a sign included in a
/// digit as with SIGN"ASCII" (UDI076), which is another byte than on the mainframe, also where the number is converted to USAGE
/// DISPLAY first (HRLHLHPDF80D), and SEP of SIGN TRAILING SEPARATE (UDI077).
#[test]
fn dispsign_of_ascii_and_trailing_signs_guid_d16c5a95() {
    let program = |set: &str, sign: &str| fixed(&format!("DIALECT\"ENTCOBOL\" {set}"), &format!("01 Z PIC S9(3){sign} VALUE -12."), "    DISPLAY Z UPON CONSOLE");
    for level in LEVELS {
        for (set, sign, place, code) in [
            ("CHARSET\"ASCII\"", "", "not supported: DISPLAY of Z with DISPSIGN\"COMPAT\" and SIGN\"ASCII\"", "(UDI076 "),
            ("CHARSET\"ASCII\"", " SIGN LEADING", "not supported: DISPLAY of Z with DISPSIGN\"COMPAT\" and SIGN\"ASCII\"", "(UDI076 "),
            ("CHARSET\"ASCII\"", " COMP", "not supported: DISPLAY of Z with DISPSIGN\"COMPAT\" and SIGN\"ASCII\"", "(UDI076 "),
            ("CHARSET\"ASCII\"", " COMP-3", "not supported: DISPLAY of Z with DISPSIGN\"COMPAT\" and SIGN\"ASCII\"", "(UDI076 "),
            ("CHARSET\"ASCII\"", " COMP-5", "not supported: DISPLAY of Z with DISPSIGN\"COMPAT\" and SIGN\"ASCII\"", "(UDI076 "),
            ("DISPSIGN\"SEP\"", " SIGN TRAILING SEPARATE", "not supported: DISPLAY of Z, which has SIGN TRAILING SEPARATE, with DISPSIGN\"SEP\"", "(UDI077 "),
        ] {
            let errors = accepting(&program(set, sign), "MF", level).map(|_| ()).unwrap_err();
            assert!(errors[0].starts_with(place) && errors[0].contains(code) && errors[0].ends_with("; no level accepts it)"), "{level} {set}: {errors:?}");
        }
    }
    for (set, sign, wanted) in [
        ("CHARSET\"ASCII\" SIGN\"EBCDIC\"", "", "01K\n"),
        ("CHARSET\"ASCII\" DISPSIGN\"SEP\"", "", "-012\n"),
        ("CHARSET\"ASCII\"", " SIGN TRAILING SEPARATE", "012-\n"),
        ("", " SIGN TRAILING SEPARATE", "012-\n"),
        ("CHARSET\"ASCII\" SIGN\"EBCDIC\"", " COMP-3", "01K\n"),
        ("CHARSET\"ASCII\" DISPSIGN\"SEP\"", " COMP-3", "-012\n"),
    ] {
        assert_eq!(shown(at(&program(set, sign), "MF")), wanted, "{set}{sign}");
    }
    // Without a sign there is nothing to tell.
    let unsigned = fixed("DIALECT\"ENTCOBOL\" CHARSET\"ASCII\"", "01 B PIC 9(4) COMP VALUE 12.\n01 K PIC 9(3) COMP-3 VALUE 12.", "    DISPLAY B ' ' K UPON CONSOLE");
    assert_eq!(shown(at(&unsigned, "MF")), "00012 012\n");
}

/// HRCDRHCDIR5H: RECMODE"COB370" of 2.1 to 2.3, COBOL370 from 2.3 Update 1: a file is of fixed length if all its records
/// are of the same length or the FD has RECORD CONTAINS. COB370 and the other values of the mainframe came with level 12
/// (rhcdir5h of Server Express 4.0 SP2 and 5.1, REUZE Developer 6.0d; levels 13 to 15 as 12 and 16); up to level 11 the
/// page has F, V and OSVS, and describes VSC23 under Comments with the same rule (cyadir of Object COBOL 4.1, Server
/// Express 2.0, 2.0.11 SP1 and 2.2 SP1; T0420), so RECMODE"VSC23" works there.
#[test]
fn recmode_cob370_up_to_2_3_hrcdrhcdir5h() {
    let program = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        format!("      $SET {set}\n")
            + &lines(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.dat\".\n\
                 DATA DIVISION.\nFILE SECTION.\nFD F RECORD CONTAINS 20 CHARACTERS.\n01 R1 PIC X(10).\n01 R2 PIC X(20).\nPROCEDURE DIVISION.\n    STOP RUN.",
            )
    };
    let fixed_length = |programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>| programs.unwrap()[0].files[0].organization == cobaltite_runtime::files::Organization::Fixed;
    for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
        assert!(fixed_length(at(&program("RECMODE\"COB370\""), syntax)), "{syntax}");
        assert!(!fixed_length(at(&program("RECMODE\"OSVS\""), syntax)), "{syntax}");
        refused(at(&program("RECMODE\"COBOL370\""), syntax), "not supported: the option RECMODE\"COBOL370\", which came with Visual COBOL and Enterprise Developer 2.3 Update 1");
    }
    for syntax in ["MF:VC-2.3-U1", "MF:LEVEL-18", "MF"] {
        assert!(fixed_length(at(&program("RECMODE\"COBOL370\""), syntax)), "{syntax}");
        refused(at(&program("RECMODE\"COB370\""), syntax), "not supported: the option RECMODE\"COB370\", which is the name on the page of RECMODE of Enterprise Developer 2.1 to 2.3 only (HRCDRHCDIR5H)");
    }
    for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:OC-4.1"] {
        assert!(!fixed_length(at(&program("RECMODE\"OSVS\""), syntax)), "{syntax}");
        // cyadir, RECMODE, Comments: VSC23 is fixed length if the FD has RECORD CONTAINS x CHARACTERS.
        assert!(fixed_length(at(&program("RECMODE\"VSC23\""), syntax)), "{syntax}");
        refused(at(&program("RECMODE\"COB370\""), syntax), "while those up to level 11 have F, V and OSVS, and VSC23 under Comments");
        refused(at(&program("RECMODE\"ENTCOBOL\""), syntax), "not supported: the option RECMODE\"ENTCOBOL\", which came with level 12: the pages of RECMODE up to level 11 have F, V and OSVS, and VSC23 under Comments");
    }
}

/// HRCDRHCDIR53: PERFORM-TYPE"COB370" of 2.1 to 4.0, COBOL370 from 3.0, OS390 from level 12: the end of a procedure comes back from any
/// PERFORM which ends there, as with OSVS. COB370, ENTCOBOL and VSC2 came with level 12 (rhcdir53 of Server Express 4.0 SP2
/// and 5.1, REUZE Developer 6.0d); up to level 11 the page has MF, OSVS and RM (cyadir of Object COBOL 4.1, Server Express
/// 2.0 and 2.2 SP1; T0420).
#[test]
fn perform_type_cob370_up_to_4_0_hrcdrhcdir53() {
    let out = "    PERFORM A THRU A-EXIT\n    DISPLAY \"BACK\"\n    STOP RUN.\nA.\n    PERFORM B THRU B-EXIT.\n    DISPLAY \"AFTER B\".\n\
               A-EXIT.\n    DISPLAY \"A-EXIT\".\nB.\n    ADD 1 TO N\n    IF N = 1 GO TO A-EXIT.\n    DISPLAY \"B \" N.\nB-EXIT.\n    DISPLAY \"B-EXIT\".\nZ.";
    let program = |set: &str| fixed(set, "01 N PIC 9 VALUE 0.", out);
    for syntax in ["MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-15"] {
        assert_eq!(shown(at(&program("PERFORM-TYPE\"COB370\""), syntax)), "A-EXIT\nBACK\n", "{syntax}");
        // OS390 is what DIALECT"OS390" sets from level 12 on (rhcdirb9 of REUZE Developer 6.0d, HRCDRHCDIRB9).
        assert_eq!(shown(at(&program("PERFORM-TYPE\"OS390\""), syntax)), "A-EXIT\nBACK\n", "{syntax}");
        // COBOL370 is on the English page of 3.0.
        let did = at(&program("PERFORM-TYPE\"COBOL370\""), syntax);
        if ["MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19"].contains(&syntax) {
            assert_eq!(shown(did), "A-EXIT\nBACK\n", "{syntax}");
        } else {
            refused(did, "not supported: the option PERFORM-TYPE\"COBOL370\", which came with Visual COBOL and Enterprise Developer 3.0");
        }
    }
    // Up to level 11 the page of PERFORM-TYPE describes only MF, OSVS and RM (cyadir; its DIALECT tables set VSC2 and COB370,
    // which no page describes); OSVS works there.
    for syntax in ["MF:LEVEL-11", "MF:SX-2.2", "MF:OC-4.1"] {
        assert_eq!(shown(at(&program("PERFORM-TYPE\"OSVS\""), syntax)), "A-EXIT\nBACK\n", "{syntax}");
        refused(at(&program("PERFORM-TYPE\"COB370\""), syntax), "while the pages up to level 11 describe only MF, OSVS and RM");
        for value in ["ENTCOBOL", "VSC2"] {
            refused(at(&program(&format!("PERFORM-TYPE\"{value}\"")), syntax), &format!("not supported: the option PERFORM-TYPE\"{value}\", which came with level 12: the pages of PERFORM-TYPE up to level 11 describe only MF, OSVS and RM"));
        }
        refused(at(&program("PERFORM-TYPE\"OS390\""), syntax), "not supported: the option PERFORM-TYPE\"OS390\", which came with level 12, whose DIALECT\"OS390\" sets it (rhcdirb9");
    }
    for syntax in ["MF:VC-5.0", "MF"] {
        assert_eq!(shown(at(&program("PERFORM-TYPE\"COBOL370\""), syntax)), "A-EXIT\nBACK\n", "{syntax}");
        refused(at(&program("PERFORM-TYPE\"COB370\""), syntax), "not supported: the option PERFORM-TYPE\"COB370\", which is the name on the page of PERFORM-TYPE of Visual COBOL and Enterprise Developer 2.1 to 4.0 only (HRCDRHCDIR53)");
    }
}

/// HRCDRHCDIR53: with PERFORM-TYPE"OSVS" and those like it "the end of a section is regarded as a separate point from the end
/// of its last paragraph" from Server Express 4.0 SP2 on (rhcdir53 of it, Net Express and Server Express 5.1 and REUZE
/// Developer 6.0d; HRCDRHCDIR53 of the Remote Development Option and of Visual COBOL 3.0 and 5.0 to 11.0), and "as the same point"
/// before (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1, rhcdir53 of Server Express 4.0). The Japanese pages of
/// 2.1 to 4.0 are the translation of Server Express 5.1, whose English original has separate ones. With "RM" they are
/// separate in all of them.
#[test]
fn perform_type_ends_of_sections_hrcdrhcdir53() {
    let n = "01 N PIC 9 VALUE 0.";
    // A PERFORM of the paragraph which is left by a GO TO, and then one of its section: at the end of the paragraph the first
    // comes back if the places are separate, the last if they are one.
    let left = "M SECTION.\nM0.\n    PERFORM S2\n    DISPLAY \"BACK FROM S2\"\n    STOP RUN.\nM1.\n    PERFORM S\n    DISPLAY \"BACK FROM S\"\n    STOP RUN.\n\
                S SECTION.\nS1.\n    DISPLAY \"S1\".\nS2.\n    ADD 1 TO N\n    DISPLAY \"S2 \" N\n    IF N = 1 GO TO M1.\nZ SECTION.\nZ1.";
    // The section, its last paragraph twice, one of them within the other: two which end with the paragraph, three with the section.
    let nested = "M SECTION.\n    PERFORM S\n    STOP RUN.\nS SECTION.\nS1.\n    PERFORM SA THRU S2.\nSA.\n    ADD 1 TO N\n    IF N = 1 PERFORM S2.\n\
                  S2.\n    DISPLAY \"S2 \" N.\nZ SECTION.\nZ1.";
    // Within each other, which is the same either way.
    let within = "M SECTION.\n    PERFORM S\n    DISPLAY \"BACK\"\n    STOP RUN.\nS SECTION.\nS1.\n    PERFORM S2.\nS2.\n    DISPLAY \"S2\".\nZ SECTION.\nZ1.";
    let separate = ["MF:SX-4.0-SP2", "MF:LEVEL-12", "MF:NE-5.0", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-11.0", "MF"];
    let one = ["MF:OC-4.1", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11", "MF:NE-4.0", "MF:SX-4.0-SP1"];
    let run = |set: &str, procedure: &str, syntax: &str| shown(at(&fixed(set, n, procedure), syntax));
    let three = "S2 1\nS2 1\nS2 2\n";
    for syntax in separate {
        assert_eq!(run("PERFORM-TYPE\"OSVS\"", left, syntax), "S2 1\nS1\nS2 2\nBACK FROM S2\n", "{syntax}");
        assert_eq!(run("PERFORM-TYPE\"OSVS\"", nested, syntax), three, "{syntax}");
    }
    for syntax in one {
        assert_eq!(run("PERFORM-TYPE\"OSVS\"", left, syntax), "S2 1\nS1\nS2 2\nBACK FROM S\n", "{syntax}");
        let deeper = "not supported: more PERFORMs which end at the same place than the 2 which PERFORM-TYPE lets come back";
        assert_eq!(run("PERFORM-TYPE\"OSVS\"", nested, syntax), deeper, "{syntax}");
    }
    for syntax in separate.into_iter().chain(one) {
        assert_eq!(run("PERFORM-TYPE\"OSVS\"", within, syntax), "S2\nS2\nBACK\n", "{syntax}");
        assert_eq!(run("PERFORM-TYPE\"RM\"", within, syntax), "S2\nS2\nBACK\n", "{syntax}");
        assert_eq!(run("PERFORM-TYPE\"RM\"", left, syntax), "S2 1\nS1\nS2 2\nBACK FROM S2\n", "{syntax}");
        // The default comes back from the innermost one only.
        assert_eq!(run("PERFORM-TYPE\"MF\"", left, syntax), "S2 1\nS1\nS2 2\nBACK FROM S\n", "{syntax}");
        assert_eq!(run("PERFORM-TYPE\"MF\"", nested, syntax), three, "{syntax}");
    }
    for (value, syntax) in [("COBOL370", "MF:VC-3.0"), ("COBOL370", "MF:VC-5.0"), ("OS390", "MF:VC-2.1"), ("OS390", "MF:VC-5.0"), ("ENTCOBOL", "MF:VC-4.0"), ("VSC2", "MF:VC-4.0"), ("COB370", "MF:VC-4.0")] {
        assert_eq!(run(&format!("PERFORM-TYPE\"{value}\""), left, syntax), "S2 1\nS1\nS2 2\nBACK FROM S2\n", "{value} {syntax}");
    }
}

/// HRCDRHCDIRCD: COMP5-BYTE-ORDER is a directive of 2.1 to 2.2 Update 2, with NATIVE, the order of the bytes of the machine,
/// as its default, so NATIVE changes nothing; PORTABLE, big-endian whatever the machine, is not done. The page is gone from
/// 2.3 on (tools/mf-manuals/ja-editions-directives.tsv), so level 18, which 2.2 Update 2 shares with 2.3 to 2.3 Update 2 and
/// which alone stands for 2.3 Update 2, refuses it; the books of the other levels do not have it.
#[test]
fn comp5_byte_order_of_2_1_to_2_2_update_2_hrcdrhcdircd() {
    let data = "01 C PIC S9(4) COMP-5 VALUE -2.\n01 X REDEFINES C PIC X(2).";
    let procedure = "    DISPLAY C";
    for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:LEVEL-16", "MF:LEVEL-17"] {
        assert_eq!(shown(at(&fixed("COMP5-BYTE-ORDER\"NATIVE\"", data, procedure), syntax)), shown(at(&fixed("", data, procedure), syntax)), "{syntax}");
        refused(
            at(&fixed("COMP5-BYTE-ORDER\"PORTABLE\"", data, procedure), syntax),
            "not supported: the option COMP5-BYTE-ORDER\"PORTABLE\", which makes COMP-5 items big-endian, as on the mainframe, whatever the machine (HRCDRHCDIRCD",
        );
    }
    for syntax in ["MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
        for value in ["NATIVE", "PORTABLE"] {
            refused(
                at(&fixed(&format!("COMP5-BYTE-ORDER\"{value}\""), data, procedure), syntax),
                &format!("not supported: the option COMP5-BYTE-ORDER\"{value}\", which went with Visual COBOL and Enterprise Developer 2.3: its page (HRCDRHCDIRCD)"),
            );
            refused(lowered(&fixed("", data, procedure), syntax, &[&format!("COMP5-BYTE-ORDER\"{value}\"")]), "which went with Visual COBOL and Enterprise Developer 2.3");
        }
    }
    refused(at(&fixed("COMP5-BYTE-ORDER\"NATIVE\"", data, procedure), "MF:LEVEL-19"), "not supported: the option COMP5-BYTE-ORDER\"NATIVE\", which is no directive of level 19");
    refused(at(&fixed("COMP5-BYTE-ORDER\"NATIVE\"", data, procedure), "MF"), "not supported: the option COMP5-BYTE-ORDER\"NATIVE\", which none of the 430 pages of the directives of Visual COBOL 11.0 has");
}

/// Before level 16 DIALECT"MF" and DIALECT"ANS85" set the lists of the books of their products (T0420): rhcdirb7 and rhcdirb0
/// of the online help of Server Express 4.0 SP2 and 5.1 (level 12), which for 5.1 are those of 2.1 (HRCDRHCDIRB7, B0), as for
/// levels 13 to 15 (REUZE Developer 6.0d). DIALECT"MF" has no FASTINIT there, so INITIALIZE leaves the FILLER items as they
/// are; DIALECT"ANS85" sets COMS85, for the communication module, which level 12 has (atcomm of Server Express 4.0 SP2) and
/// later levels do not (COBCH1895): a program without it runs at each of them. At level 11 (cyadir of Server Express 2.0 and 2.2 SP1) DIALECT"MF" is taken, and up to level 10
/// there is no DIALECT (cyadir of Object COBOL 4.1).
#[test]
fn dialect_mf_and_ans85_before_level_16_rhcdirb7_rhcdirb0() {
    let data = "01 T.\n  05 TE OCCURS 3.\n    10 FILLER PIC X.\n    10 TX PIC X.\n01 TV REDEFINES T PIC X(6).";
    let procedure = "    MOVE 'abcdef' TO TV\n    INITIALIZE T\n    DISPLAY '[' TV ']'";
    let standard = "[a c e ]\n";
    for syntax in ["MF:LEVEL-11", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-12", "MF:NE-5.1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:LEVEL-13", "MF:LEVEL-15"] {
        assert_eq!(shown(at(&fixed("DIALECT\"MF\"", data, procedure), syntax)), standard, "{syntax}");
        assert_eq!(shown(lowered(&fixed("", data, procedure), syntax, &["DIALECT\"MF\""])), standard, "{syntax}");
        assert_eq!(shown(at(&fixed("", data, procedure), syntax)), standard, "{syntax}");
    }
    for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:LEVEL-13", "MF:LEVEL-15"] {
        assert_eq!(shown(at(&fixed("DIALECT\"ANS85\"", data, procedure), syntax)), standard, "{syntax}");
        assert_eq!(shown(lowered(&fixed("", data, procedure), syntax, &["DIALECT\"ANS85\""])), standard, "{syntax}");
    }
    let none = "which is no directive of level 10: the book of the directives of Object COBOL 4.1 (cyadir) has no DIALECT";
    for syntax in ["MF:LEVEL-10", "MF:OC-4.1"] {
        for dialect in ["MF", "ANS85"] {
            refused(at(&fixed(&format!("DIALECT\"{dialect}\""), data, procedure), syntax), none);
            refused(lowered(&fixed("", data, procedure), syntax, &[&format!("DIALECT\"{dialect}\"")]), none);
        }
        assert_eq!(shown(at(&fixed("", data, procedure), syntax)), standard, "{syntax}");
    }
}

/// The figurative constant QUOTE with DIALECT"MF" of level 11 (cyadir of Server Express 2.0 and 2.2 SP1, DIALECT and APOST):
/// its list has NOAPOST and QUOTE, so QUOTE is the quotation mark, also after APOST; an APOST after it counts. NOAPOST
/// by itself is refused: the page of APOST has no NO form.
#[test]
fn quote_with_dialect_mf_of_level_11_cyadir() {
    for syntax in ["MF:LEVEL-11", "MF:SX-2.0", "MF:SX-2.2"] {
        for (options, quote) in [("", "\"\n"), ("DIALECT\"MF\"", "\"\n"), ("APOST DIALECT\"MF\"", "\"\n"), ("APOST", "'\n"), ("DIALECT\"MF\" APOST", "'\n")] {
            assert_eq!(shown(at(&fixed(options, "01 A PIC X.", "    DISPLAY QUOTE"), syntax)), quote, "{syntax}: {options}");
        }
        refused(at(&fixed("NOAPOST", "01 A PIC X.", "    DISPLAY QUOTE"), syntax), "not supported: the option NOAPOST");
    }
}

/// Before level 14 the books have no USAGE BIT (HRLHLHPDF40Q): a program with a bit data item in a record which it has storage
/// for is refused before anything runs, also if no statement names it. What it does from level 14 on: micro_focus_bits.rs.
#[test]
fn bit_items_before_level_14_are_refused_before_the_run_hrlhlhpdf40q() {
    for syntax in ["MF:LEVEL-12", "MF:LEVEL-13"] {
        for (data, what) in [
            ("01 A PIC 1(4) USAGE BIT.", "not supported: A has USAGE BIT (HRLHLHPDF40Q), which no book before level 14 has (REUZE Developer 6.0d)"),
            ("01 G.\n  05 X PIC X.\n  05 A PIC 1(4) BIT.", "not supported: G, as A has USAGE BIT (HRLHLHPDF40Q), which no book before level 14 has (REUZE Developer 6.0d)"),
        ] {
            refused(at(&fixed("", data, "    DISPLAY 'runs'"), syntax), what);
        }
    }
}

/// GUID-FFB75D4D: DIALECT"RM" came with Enterprise Developer and Visual COBOL 2.3 Update 1; the list of DIALECT of 2.1 to 2.3
/// has no RM (HRCDRHCDIR2P), nor have those of Server Express and Net Express, so the program is refused there before it
/// runs. From 2.3 Update 1 on (GUID-FFB75D4D of 2.3 Update 1 to 11.0, byc1742952256386 of 12.0) the dialect sets its list.
/// In 2.3 Update 1 the program is refused by COMP"UNPACKED" of the list (HRCDRHCDIR1Z), later as the dialect changes more than
/// its list, which is not all done (sjz1742952238557); in $SET and from outside the source alike.
#[test]
fn dialect_rm_by_version_guid_ffb75d4d_sjz1742952238557() {
    let (data, procedure) = ("01 N PIC 9 VALUE 7.", "    DISPLAY N");
    let source = fixed("DIALECT\"RM\"", data, procedure);
    let before = "not supported: the option DIALECT\"RM\", which came with Enterprise Developer and Visual COBOL 2.3 Update 1 (GUID-FFB75D4D): the list of DIALECT of Enterprise Developer 2.1 to 2.3 has no RM (HRCDRHCDIR2P), nor have those of Server Express and Net Express";
    for syntax in ["MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:SX-2.2", "MF:SX-4.0-SP2", "MF:NE-5.1", "MF:LEVEL-15"] {
        refused(at(&source, syntax), before);
        refused(lowered(&fixed("", data, procedure), syntax, &["DIALECT\"RM\""]), before);
    }
    let unpacked = "not supported: the option DIALECT\"RM\", as it sets COMP\"UNPACKED\": not supported: the option COMP\"UNPACKED\", which came with Visual COBOL and Enterprise Developer 2.3 Update 2";
    let beyond = "not supported: running a program with DIALECT\"RM\", as what it changes besides setting the directives of its list is not all done here, such as the comparison of a literal of digits with an unsigned number of USAGE DISPLAY, and ACCEPT and DISPLAY (sjz1742952238557)";
    for (syntax, why) in [("MF:VC-2.3-U1", unpacked), ("MF:VC-2.3-U2", beyond), ("MF:LEVEL-18", beyond), ("MF:VC-3.0", beyond), ("MF:VC-5.0", beyond), ("MF:VC-11.0", beyond), ("MF:VC-12.0", beyond), ("MF", beyond)] {
        refused(at(&source, syntax), why);
        refused(lowered(&fixed("", data, procedure), syntax, &["DIALECT\"RM\""]), why);
    }
    // A later dialect takes its place (HRCDRHCDIRB7), and without it the program runs.
    assert_eq!(shown(at(&fixed("DIALECT\"RM\" DIALECT\"MF\"", data, "    DISPLAY N UPON CONSOLE"), "MF")), "7\n");
    assert_eq!(shown(at(&fixed("", data, procedure), "MF")), "7\n");
}

/// The programs of `source` (fixed format) with the storage which DIALECT"RM" sets for IBMCOMP of its list, under `levels` of
/// the policy. A program with the dialect itself does not run (`dialect_rm_by_version_guid_ffb75d4d_sjz1742952238557`), so
/// this is by the rule file which a test of options.rs compares with it.
fn rm_storage(source: &str, levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/cobaltite-cli/tests/compile/rules/dialect-rm-storage-mf.toml");
    by_rules(Rules::load(&[file.to_string()], std::path::Path::new("")).unwrap(), source, levels)
}

fn by_rules(mut rules: Rules, source: &str, levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// DIALECT"RM": binary items of 2, 4 and 8 bytes, BINARY (n) of n bytes and SYNCHRONIZED on even bytes, as in RM/COBOL
/// (GUID-FFB75D4D, sjz1742952238557; Language Reference 12, pp. 139-140, 143). The program is also compiled, with the same
/// output (tests/compile of cobaltite-cli).
#[test]
fn dialect_rm_storage_sjz1742952238557() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/cobaltite-cli/tests/compile/dialect-rm-storage-mf");
    let source = std::fs::read_to_string(format!("{folder}.cbl")).unwrap();
    let out = shown(rm_storage(&source, &[]));
    assert_eq!(out, "000000035 000000018\nB\nC\nD\nE\nF\nI\nK\nB2\nF2\nE2\nK2\n-0001 65794 99 +00000070000 0307\nD2\nT\n");
    // NOTRUNC, which the dialect sets, keeps what the bytes hold: 12345 in two bytes.
    let source = fixed("NOTRUNC", "01 N PIC 9(4) BINARY.\n01 X REDEFINES N PIC X(2).", "    MOVE 12345 TO N\n    IF X = X'3039' DISPLAY 'ALL' END-IF");
    assert_eq!(shown(rm_storage(&source, &[])), "ALL\n");
    // Fewer bytes than the picture needs: size errors are by the bytes (Language Reference 12, p. 143), but what MOVE
    // stores is not told there either, so it stays the point UDT046.
    refused(rm_storage(&fixed("", "01 N PIC S9(3) BINARY(1).", "    MOVE 1 TO N"), &[]), "(UDT046 ");
    // An item after a table with OCCURS DEPENDING ON which slides is not placed again on an even byte: refused.
    let data = "01 N PIC 9 VALUE 1.\n01 G.\n   05 T PIC X OCCURS 1 TO 4 DEPENDING ON N.\n   05 I INDEX.\n   05 Z PIC X(2).";
    refused(rm_storage(&fixed("ODOSLIDE", data, "    DISPLAY Z"), &[]), "there are both SYNCHRONIZED and something after an OCCURS DEPENDING ON in the record");
}

/// The point UDT050: where the FILLER byte of SYNCHRONIZED goes is not told for the first item of a group after an odd number
/// of bytes, for an item after a group which ends on an odd one, for occurrences of an odd length, and for a redefinition at an odd address (RM/COBOL Language Reference 12,
/// pp. 134, 139-140; sjz1742952238557). Refused before anything runs at every level, as no value is recorded.
#[test]
fn dialect_rm_sync_filler_is_the_point_udt050_sjz1742952238557() {
    for (data, place) in [
        ("01 R.\n   05 A PIC X.\n   05 G.\n      10 B PIC 9(4) BINARY SYNC.", "not supported: the group G, which starts with an item with SYNCHRONIZED after an odd number of bytes ("),
        ("01 R.\n   05 G.\n      10 A PIC X.\n   05 B PIC 9(4) BINARY SYNC.", "not supported: B, which has SYNCHRONIZED after a group which does not end on an even byte ("),
        ("01 R.\n   05 T OCCURS 3.\n      10 A PIC X(2).\n      10 B PIC 9(4) BINARY SYNC.\n      10 C PIC X.", "not supported: the table T, whose occurrences have an odd length and an item with SYNCHRONIZED in them ("),
        ("01 R.\n   05 A PIC X.\n   05 B PIC X(2).\n   05 C REDEFINES B PIC 9(4) BINARY SYNC.", "not supported: C, which has SYNCHRONIZED at its start and redefines an item at an odd address ("),
    ] {
        // Also where the item is not used.
        for levels in [&[][..], &["unguaranteed"], &["UDT050=measured"]] {
            let errors = rm_storage(&fixed("", data, "    DISPLAY 'BEFORE'"), levels).map(|_| ()).unwrap_err();
            let Some(error) = errors.iter().find(|e| e.starts_with(place)) else { panic!("{place}: {errors:?}") };
            assert!(error.contains("(UDT050 unspecified.data.sync-filler-in-group-rm, unknown: ") && error.ends_with("no level accepts it)"), "{levels:?}: {error}");
            let asked = levels.first().map(|l| format!("; {} was asked, but no ", l.rsplit('=').next().unwrap()));
            assert!(asked.is_none_or(|a| error.contains(&a)), "{levels:?}: {error}");
        }
    }
}

/// What SYNCHRONIZED of RM/COBOL does not allow or Cobaltite does not do: on a group (Language Reference 12, p. 139), and
/// occurrences of an item of an odd length, each with a FILLER byte of its own (pp. 139-140). Refused before anything runs.
#[test]
fn dialect_rm_sync_refused_sjz1742952238557() {
    for (data, expected) in [
        ("01 R SYNC.\n   05 A PIC X.\n   05 B PIC 9(4) BINARY.", "R is a group and has SYNCHRONIZED, which \"may appear only with an elementary item or with the USAGE IS INDEX clause\" (RM/COBOL Language Reference 12, p. 139)"),
        // The program is not wrong with these two: `check` calls them uncertain (`model.rs`).
        ("01 R.\n   05 A PIC X(3) SYNC OCCURS 2.", "not supported: A with both OCCURS and SYNCHRONIZED and an odd length, as Cobaltite cannot place the FILLER byte which each occurrence gets (RM/COBOL Language Reference 12, pp. 139-140)"),
        ("01 R PIC X(3) SYNC RIGHT.\n01 S REDEFINES R PIC X(4).", "not supported: S, which redefines a record of an odd length with SYNCHRONIZED RIGHT, as Cobaltite cannot begin it at the FILLER byte before that (RM/COBOL Language Reference 12, p. 139)"),
    ] {
        let errors = rm_storage(&fixed("", data, "    DISPLAY 'BEFORE'"), &[]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == expected), "{expected}: {errors:?}");
    }
    // A redefinition has the FILLER byte before an item with RIGHT (p. 139).
    let data = "01 R.\n   05 A PIC X(3) SYNC RIGHT VALUE 'aaa'.\n   05 B REDEFINES A PIC X(4).";
    assert_eq!(shown(rm_storage(&fixed("", data, "    MOVE 'bcde' TO B\n    DISPLAY A LENGTH OF R"), &[])), "cde000000004\n");
    // A group with USAGE INDEX can have it.
    assert_eq!(shown(rm_storage(&fixed("", "01 R INDEX SYNC.\n   05 A.\n   05 B.", "    DISPLAY LENGTH OF R"), &[])), "000000008\n");
}

/// With ODOSLIDE a record has no boolean data item after a variable-length table, and no data item after such a table which holds
/// boolean data items (GUID-653C3E8B of 2.1 to 11.0; HRCDRHCDIR4N from 5.0 on has the first too), and from 5.0 on no such table
/// after a boolean data item (HRCDRHCDIR4N; up to 4.0 the page has no note): refused before anything runs.
#[test]
fn boolean_items_and_variable_tables_with_odoslide_guid_653c3e8b_hrcdrhcdir4n() {
    let data = |items: &str| format!("01 N PIC 9 VALUE 2.\n01 R.\n{items}");
    let run = |set: &str, items: &str, syntax: &str| at(&fixed(set, &data(items), "    DISPLAY 'RUNS'"), syntax);
    let table = "   05 T OCCURS 1 TO 3 DEPENDING ON N PIC X.";
    let table_of_booleans = "   05 T OCCURS 1 TO 3 DEPENDING ON N.\n      10 X PIC X.\n      10 B PIC 1.";
    // A boolean data item after the table, directly, in a group, of USAGE BIT, or within a table of tables.
    let after = "not supported: B, a boolean data item after the variable-length table T in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)";
    // Data after a table with boolean data items.
    let holds = "not supported: C, which is after the variable-length table T in the same record, as that holds the boolean data item B, which ODOSLIDE does not allow (GUID-653C3E8B)";
    for syntax in ["MF:VC-2.1", "MF:VC-4.0", "MF:VC-5.0", "MF"] {
        for items in [
            format!("{table}\n   05 B PIC 1(4)."),
            format!("{table}\n   05 G.\n      10 C PIC X.\n      10 B PIC 1."),
            format!("{table}\n   05 B PIC 1(8) USAGE BIT."),
            format!("   05 O OCCURS 2.\n{}\n      10 B PIC 1.", table.replace("05", "10")),
        ] {
            refused(run("ODOSLIDE", &items, syntax), after);
        }
        for items in [format!("{table_of_booleans}\n   05 C PIC X."), format!("{table_of_booleans}\n   05 G.\n      10 C PIC X.")] {
            refused(run("ODOSLIDE", &items, syntax), holds);
        }
        // Only with ODOSLIDE, in the same record, and after the table.
        for (set, items) in [
            ("NOODOSLIDE", format!("{table}\n   05 B PIC 1(4).")),
            ("", format!("{table_of_booleans}\n   05 C PIC X.")),
            ("ODOSLIDE", format!("{table}\n   05 C PIC X.\n01 S.\n   05 B PIC 1.\n   05 D PIC X.")),
            ("ODOSLIDE", table_of_booleans.to_string()),
        ] {
            assert_eq!(shown(run(set, &items, syntax)), "RUNS\n", "{syntax} {set} {items}");
        }
    }
    // A table after a boolean data item.
    let before = "not supported: T, a variable-length table after the boolean data item B in the same record, which ODOSLIDE does not allow (HRCDRHCDIR4N from 5.0 on)";
    for items in [format!("   05 B PIC 1(4).\n{table}"), format!("   05 A PIC X.\n   05 B REDEFINES A PIC 1.\n{table}")] {
        for syntax in ["MF:VC-5.0", "MF:VC-11.0", "MF"] {
            refused(run("ODOSLIDE", &items, syntax), before);
            assert_eq!(shown(run("NOODOSLIDE", &items, syntax)), "RUNS\n", "{syntax} {items}");
        }
        for syntax in ["MF:VC-2.1", "MF:VC-4.0"] {
            assert_eq!(shown(run("ODOSLIDE", &items, syntax)), "RUNS\n", "{syntax} {items}");
        }
    }
}

/// The point UDT051: SYNCHRONIZED of a BINARY (n) item of 16 bytes with IBMCOMP. The boundaries of the word-storage mode are of
/// 2, 4 and 8 bytes (HRLHLHCLANU935). Refused before anything runs at every level; without SYNCHRONIZED or IBMCOMP it runs.
#[test]
fn ibmcomp_sync_of_16_bytes_is_the_point_udt051_hrlhlhclanu935() {
    let data = |sync: &str| format!("01 R.\n   05 A PIC X.\n   05 N PIC 9(4) BINARY(9){sync}.");
    for levels in [&[][..], &["unguaranteed"], &["UDT051=measured"]] {
        let source = fixed("IBMCOMP", &data(" SYNC"), "    DISPLAY 'BEFORE'");
        let errors = by_rules((*Rules::of(Dialect::MicroFocus)).clone(), &source, levels).map(|_| ()).unwrap_err();
        let place = "not supported: N, a binary item of 16 bytes with SYNCHRONIZED and IBMCOMP (UDT051 unspecified.data.sync-boundary-of-16-bytes-mf, unknown: ";
        let Some(error) = errors.iter().find(|e| e.starts_with(place)) else { panic!("{levels:?}: {errors:?}") };
        assert!(error.ends_with("no level accepts it)"), "{levels:?}: {error}");
        let asked = levels.first().map(|l| format!("; {} was asked, but no ", l.rsplit('=').next().unwrap()));
        assert!(asked.is_none_or(|a| error.contains(&a)), "{levels:?}: {error}");
    }
    // COMP and COMP-5 of 19 digits or more have such words too, and X(9) to X(16) of COMP-5 as many bytes.
    for (picture, bytes) in [("S9(19) COMP", 16), ("9(38) COMP-5", 16), ("X(12) COMP-5", 12)] {
        let data = format!("01 R.\n   05 A PIC X.\n   05 N PIC {picture} SYNC.");
        for levels in [&[][..], &["unguaranteed"], &["UDT051=measured"]] {
            let source = fixed("IBMCOMP", &data, "    DISPLAY 'BEFORE'");
            let errors = by_rules((*Rules::of(Dialect::MicroFocus)).clone(), &source, levels).map(|_| ()).unwrap_err();
            let place = format!("not supported: N, a binary item of {bytes} bytes with SYNCHRONIZED and IBMCOMP (UDT051 ");
            assert!(errors.iter().any(|e| e.starts_with(&place) && e.ends_with("no level accepts it)")), "{picture} {levels:?}: {errors:?}");
        }
        assert!(at(&fixed("NOIBMCOMP", &data, "    DISPLAY LENGTH OF R"), "MF").is_ok(), "{picture}");
    }
    assert_eq!(shown(at(&fixed("IBMCOMP", &data(""), "    DISPLAY LENGTH OF R"), "MF")), "000000017\n");
    assert_eq!(shown(at(&fixed("NOIBMCOMP", &data(" SYNC"), "    DISPLAY LENGTH OF R"), "MF")), "000000010\n");
}

/// BINARY (n) with IBMCOMP takes the next word (HRLHLHPDF40Q), which can hold what n bytes cannot; without it n bytes.
#[test]
fn ibmcomp_raises_given_bytes_hrlhlhpdf40q() {
    let data = "01 G.\n   05 N PIC 9(4) BINARY(1).\n   05 M PIC 9(5) COMP-5(3).\n01 X REDEFINES G PIC X(6).";
    let procedure = "    MOVE 258 TO N\n    MOVE 70000 TO M\n    DISPLAY LENGTH OF G\n    IF X(1:2) = X'0102' DISPLAY 'N' END-IF\n    ADD 1 TO M\n    IF M = 70001 DISPLAY 'M' END-IF";
    assert_eq!(shown(at(&fixed("IBMCOMP", data, procedure), "MF")), "000000006\nN\nM\n");
    refused(at(&fixed("", data, procedure), "MF"), "(UDT046 ");
}

/// HOST-NUMMOVE and HOST-NUMCOMPARE with "1" and "2" do what the form without a value does (cyadir of Object COBOL 4.1 and
/// Server Express 1.0 to 2.2 SP1; HRCDRHCDIR8U and HRCDRHCDIR8T of the later ones): valid numbers are moved and compared as
/// without them, and an item whose characters are no valid number stops the program there.
#[test]
fn host_numbers_with_a_value_hrcdrhcdir8t_8u_cyadir() {
    let data = |x: &str| format!("01 X PIC X(3) VALUE \"{x}\".\n01 N REDEFINES X PIC 9(3).\n01 T PIC X(3).");
    let moves = "    DISPLAY \"BEFORE\"\n    MOVE N TO T\n    DISPLAY T";
    let compares = "    DISPLAY \"BEFORE\"\n    IF N > 5 DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF";
    for syntax in ["MF:SX-2.2", "MF:VC-2.3-U2", "MF:VC-5.0", "MF"] {
        let run = |set: &str, x: &str, procedure: &str| shown(at(&fixed(set, &data(x), procedure), syntax));
        for set in ["HOST-NUMMOVE", "HOST-NUMMOVE\"1\"", "HOST-NUMMOVE\"2\"", "HOSTNUMMOVE(2)"] {
            assert_eq!(run(set, "123", moves), "BEFORE\n123\n", "{syntax} {set}");
            assert_eq!(run(set, "A1B", moves), "BEFORE\nnot supported: moving N with HOST-NUMMOVE, as its characters are not a valid number", "{syntax} {set}");
        }
        for set in ["HOST-NUMCOMPARE", "HOST-NUMCOMPARE\"1\"", "HOST-NUMCOMPARE\"2\"", "HOSTNUMCOMPARE(2)"] {
            assert_eq!(run(set, "012", compares), "BEFORE\nY\n", "{syntax} {set}");
            assert_eq!(run(set, "A1B", compares), "BEFORE\nnot supported: comparing N with HOST-NUMCOMPARE, as its characters are not a valid number", "{syntax} {set}");
        }
    }
}
