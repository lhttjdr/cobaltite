//! [MF] Call prototypes, `PROGRAM-ID. X IS EXTERNAL.` (HRLHLHPDFX02, HRLHLHPDF101): what is never run, how a CALL is checked
//! against the prototype of its name (HRLHLHDPF602 format 2, HRLHLHPDF804, HRLHLHPDF902, HRLHLHCPRO01U905), what it takes
//! from it, the directive PROTOTYPE (HRCDRHCDIR7K) and the points UCA030 to UCA037; and program prototypes (IS PROTOTYPE) with CALL ... AS
//! (HRLHLHPDF804, HRLHLHPDF206, HRLHLHPDF620S001 to S008). The examples are those of HRLHLHEXAM02 and of HHCLCHCALL12 to
//! HHCLCHCALL15. All of it is from the manuals, not compared with a compiler. Compiled programs are in tests/compile of
//! cobaltite-cli, Java in tests/micro_focus.rs of cobaltite-java.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Platform, Rules};

type Lowered = Result<Vec<cobaltite_ir::Program>, Vec<String>>;

/// The programs of `sources`, each a source of its own, with `levels` of the policy.
fn lowered(sources: &[&str], levels: &[&str]) -> Lowered {
    lowered_on(sources, levels, None)
}

fn lowered_on(sources: &[&str], levels: &[&str], platform: Option<Platform>) -> Lowered {
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = platform;
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    lowered_by(rules, sources)
}

fn lowered_by(rules: Rules, sources: &[&str]) -> Lowered {
    let config = ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let parser = CobolParser::new(config).unwrap();
    let rules = std::sync::Arc::new(rules);
    let mut all = Vec::new();
    for source in sources {
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
        all.push(cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())?);
    }
    Ok(cobaltite_ir::join(all))
}

/// What the programs show, and then why the run ended early, if it did.
#[track_caller]
fn shown(programs: Lowered) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// Refused with `place` and the point `code` at the default level and with `measured`, which no source may answer for MF;
/// after `before` was displayed, which is nothing for what is found before the run.
#[track_caller]
fn refused_at(sources: &[&str], before: &str, place: &str, code: &str) {
    for level in [None, Some("measured"), Some(&*format!("{code}=measured"))] {
        let given: Vec<&str> = level.into_iter().collect();
        let text = match lowered(sources, &given) {
            Ok(programs) => shown(Ok(programs)),
            Err(errors) => errors.join("\n"),
        };
        assert!(text.starts_with(&format!("{before}{place}")), "{level:?}: {text}");
        assert!(text.contains(&format!("({code} unspecified.calls.")), "{level:?}: {text}");
        assert_eq!(text.contains("measured was asked"), level.is_some(), "{level:?}: {text}");
    }
}

/// What the programs show with the point `code` accepted, whose warning is given.
#[track_caller]
fn accepted(sources: &[&str], code: &str) -> String {
    cobaltite_rules::unspecified::take_reached();
    let programs = lowered(sources, &[&format!("{code}=unguaranteed")]).unwrap();
    let mut noticed: Vec<String> = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
    noticed.extend(programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.clone()));
    let out = shown(Ok(programs));
    // What is decided at a CALL, while the program runs.
    noticed.extend(cobaltite_interp::reached().reached.into_iter().map(|r| r.notice.code));
    assert!(!noticed.is_empty() && noticed.iter().all(|c| c == code), "{noticed:?}");
    out
}

/// Not supported, whatever the policy says.
#[track_caller]
fn unsupported(sources: &[&str], text: &str) {
    for level in [&[][..], &["unguaranteed"]] {
        let errors = lowered(sources, level).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: ") && e.contains(text)), "{level:?}: {errors:?}");
    }
}

/// The prototypes of HRLHLHEXAM02, with entries of their own for BY SIZE, a range of REPEATED and RETURNING. The paragraph
/// of the procedure division would show that it was run.
const PROTOTYPES: &str = "PROGRAM-ID. CALLSUB IS EXTERNAL.
DATA DIVISION.
LINKAGE SECTION.
01 X1 PIC 9(4) COMP-5.
01 X2 PIC XX.
01 X3 PIC 9(8).
01 X7 PIC X.
PROCEDURE DIVISION USING BY VALUE X1 BY REFERENCE X2 BY REFERENCE X3.
    DISPLAY 'NEVER'.
    STOP RUN.
    ENTRY 'CALLSUB2' USING X2 DELIMITED ANY X1.
    ENTRY 'PRINTF' USING X7 DELIMITED ANY REPEATED.
    ENTRY 'SIZED' USING X7 DELIMITED BY SIZE.
    ENTRY 'TWICE' USING X3 X2 REPEATED 1 TO 2.
END PROGRAM CALLSUB.
";

/// The programs which the prototypes describe.
const PROGRAMS: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. CALLSUB.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9(5).
LINKAGE SECTION.
01 X1 PIC 9(4) COMP-5.
01 X2 PIC XX.
01 X3 PIC 9(8).
PROCEDURE DIVISION USING BY VALUE X1 BY REFERENCE X2 BY REFERENCE X3.
    MOVE X1 TO N
    DISPLAY N ' ' X2 ' ' X3
    MOVE 0 TO X1
    MOVE 'zz' TO X2
    GOBACK.
END PROGRAM CALLSUB.
IDENTIFICATION DIVISION.
PROGRAM-ID. CALLSUB2.
DATA DIVISION.
LINKAGE SECTION.
01 T PIC X(3).
01 A PIC X.
01 X1 PIC 9(4) COMP-5.
PROCEDURE DIVISION USING T A X1.
    IF ADDRESS OF A = NULL AND ADDRESS OF X1 = NULL DISPLAY 'none' END-IF
    IF T(3:1) = X'00' DISPLAY T(1:2) '.' END-IF
    GOBACK.
END PROGRAM CALLSUB2.
IDENTIFICATION DIVISION.
PROGRAM-ID. PRINTF.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 I PIC 99.
LINKAGE SECTION.
01 T.
  05 C PIC X OCCURS 30.
PROCEDURE DIVISION USING T.
    PERFORM VARYING I FROM 1 BY 1 UNTIL C(I) = X'00' CONTINUE END-PERFORM
    DISPLAY 'end at ' I
    MOVE '*' TO C(1)
    GOBACK.
END PROGRAM PRINTF.
IDENTIFICATION DIVISION.
PROGRAM-ID. TWICE.
DATA DIVISION.
LINKAGE SECTION.
01 X3 PIC 9(8).
01 X2 PIC XX.
PROCEDURE DIVISION USING X3 X2.
    DISPLAY X3 ' ' X2
    GOBACK.
END PROGRAM TWICE.
";

const DATA: &str = "WORKING-STORAGE SECTION.
01 C1 PIC 9(4) COMP-5 VALUE 17.
01 C2.
  05 C2A PIC XX VALUE 'ab'.
  05 C2B PIC X(20) VALUE SPACES.
01 C3 PIC 9(8) VALUE 12345678.
01 C3X PIC X(8) VALUE '12345678'.
01 C4 PIC 9(9) COMP-5 VALUE 70000.
01 C5 PIC X VALUE '5'.
01 C6 PIC X(20) VALUE 'Hello'.
01 BLANKS PIC X(4) VALUE SPACES.
01 K PIC 99 VALUE 5.
01 NAM PIC X(8) VALUE 'CALLSUB'.
01 R PIC S9(9) COMP-5 VALUE 1.
01 RS PIC S9(4) COMP-5 VALUE 1.
01 RX PIC X(4) VALUE SPACES.
01 VREC.
  05 VN PIC 9 VALUE 3.
  05 VF PIC X VALUE 'f'.
  05 VE PIC X OCCURS 0 TO 9 DEPENDING ON VN.
01 VSHORT.
  05 VS PIC X OCCURS 1 TO 9 DEPENDING ON K.
78 SUBNAME VALUE 'CALLSUB'.
78 ONE VALUE 1.
78 TWO VALUE 2.";

/// The program MAIN, which shows `start` and then has `statements`.
fn caller(statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION 1024 IS RMCALL\n    CALL-CONVENTION 0 IS STD.\n\
         DATA DIVISION.\n{DATA}\nPROCEDURE DIVISION.\n    DISPLAY 'start'\n{statements}\n    STOP RUN.\nEND PROGRAM MAIN.\n"
    )
}

/// The prototypes, MAIN and the programs, in one source.
fn whole(statements: &str) -> String {
    format!("{PROTOTYPES}{}{PROGRAMS}", caller(statements))
}

/// HRLHLHPDF601: "In a call prototype the Procedure Division is never executed". The run starts with the first program which is
/// no prototype, and a CALL which gives everything itself runs as without (HRLHLHPDF101).
#[test]
fn a_prototype_is_never_run_hrlhlhpdf601_hrlhlhpdf101() {
    let call = "    CALL 'CALLSUB' USING BY VALUE C1 BY REFERENCE C2 BY REFERENCE C3\n    DISPLAY C2A";
    assert_eq!(shown(lowered(&[&whole(call)], &[])), "start\n00017 ab 12345678\nzz\n");
    // A program with others in it after the prototypes: each finds the one around it.
    let nested = format!(
        "{PROTOTYPES}IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G PIC 99 GLOBAL VALUE 7.\nPROCEDURE DIVISION.\n    CALL 'INNER'\n    STOP RUN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    DISPLAY G\n    GOBACK.\nEND PROGRAM INNER.\nEND PROGRAM MAIN.\n"
    );
    assert_eq!(shown(lowered(&[&nested], &[])), "07\n");
    // Only prototypes: there is nothing to run.
    let errors = lowered(&[PROTOTYPES], &[]).map(|_| ()).unwrap_err();
    assert_eq!(errors, ["there is no program, only prototypes, which are never executed (HRLHLHPDF601)"]);
    // A program prototype (IS PROTOTYPE, HRLHLHPDFX02), which nothing uses here.
    let program = format!("PROGRAM-ID. PX IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\nEND PROGRAM PX.\n{}", caller(""));
    assert_eq!(shown(lowered(&[&program], &[])), "start\n");
}

/// What is wrong in a prototype is told although it is not lowered: a program is not run with a prototype which was not understood.
#[test]
fn errors_in_a_prototype_are_told_hrlhlhpdf101() {
    let prototype = "PROGRAM-ID. SUB IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING NOWHERE.\nEND PROGRAM SUB.\n";
    let errors = lowered(&[&format!("{prototype}{}", caller(""))], &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("NOWHERE")), "{errors:?}");
}

/// HRLHLHDPF602: an argument without a phrase takes that of the prototype, also after one with a phrase ("This rule overrides
/// the rules that apply when no matching call prototype is found"); HRLHLHEXAM02, example 4: a literal has the size of the
/// parameter, `99` being "by value 99 size 2".
#[test]
fn phrases_and_sizes_of_the_prototype_hrlhlhdpf602_hrlhlhexam02() {
    let call = |using: &str| shown(lowered(&[&whole(&format!("    CALL 'CALLSUB' USING {using}\n    MOVE C1 TO K\n    DISPLAY K"))], &[]));
    for using in ["C1 C2 C3", "BY VALUE C1 C2 C3", "C1 BY REFERENCE C2 C3", "C1 BY REFERENCE C2A C3"] {
        assert_eq!(call(using), "start\n00017 ab 12345678\n17\n", "{using}");
    }
    assert_eq!(call("99 C2 C3"), "start\n00099 ab 12345678\n17\n");
    assert_eq!(call("BY VALUE 99 SIZE 2 C2 C3"), "start\n00099 ab 12345678\n17\n");
    // X1 has no sign: a literal can fill its 2 bytes (HRLHLHPDF804), and no more.
    assert_eq!(call("40000 C2 C3"), "start\n40000 ab 12345678\n17\n");
    assert_eq!(call("65535 C2 C3"), "start\n65535 ab 12345678\n17\n");
    let errors = lowered(&[&whole("    CALL 'CALLSUB' USING 65536 C2 C3")], &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("65536 does not fit in the 2 bytes in which it is passed BY VALUE")), "{errors:?}");
    assert_eq!(call("ZERO C2 C3"), "start\n00000 ab 12345678\n17\n");
    assert_eq!(call("LENGTH OF C6 C2 C3"), "start\n00020 ab 12345678\n17\n");
    // BY CONTENT for a parameter BY REFERENCE: a copy, for this argument and not for the next one.
    let content = "    CALL 'CALLSUB' USING C1 BY CONTENT C2 C3\n    DISPLAY C2A";
    assert_eq!(shown(lowered(&[&whole(content)], &[])), "start\n00017 ab 12345678\nab\n");
    // A constant of level 78 is a literal.
    assert_eq!(shown(lowered(&[&whole("    CALL SUBNAME USING C1 C2 C3")], &[])), "start\n00017 ab 12345678\n");
}

/// HRLHLHPDF804: only a CALL of a literal is checked and takes something. A CALL of a name in an item passes C1 BY
/// REFERENCE, which CALLSUB then has not.
#[test]
fn a_call_by_an_item_takes_nothing_hrlhlhpdf804() {
    let text = shown(lowered(&[&whole("    CALL NAM USING C1 C2 C3")], &[]));
    assert!(text.starts_with("start\nC1 is passed BY REFERENCE"), "{text}");
}

/// PROTOTYPE"RELAXED", the default (HRCDRHCDIR7K, HHCLCHCALL14): a binary item BY VALUE can have another size than the
/// parameter, and is cut if it is too large; HRLHLHEXAM02 has its example 5 as an error, by a stricter check.
#[test]
fn relaxed_binary_items_by_value_hrcdrhcdir7k_hhclchcall14() {
    assert_eq!(shown(lowered(&[&whole("    CALL 'CALLSUB' USING C4 C2 C3")], &[])), "start\n04464 ab 12345678\n");
    let program = |parameter: &str, item: &str| {
        let sub = |external: &str, body: &str| format!("PROGRAM-ID. MYROUTINE{external}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC -(9)9.\nLINKAGE SECTION.\n01 L {parameter}.\nPROCEDURE DIVISION USING BY VALUE L.\n{body}END PROGRAM MYROUTINE.\n");
        format!(
            "{}IDENTIFICATION DIVISION.\nPROGRAM-ID. MYMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 V {item}.\nPROCEDURE DIVISION.\n    CALL 'MYROUTINE' USING BY VALUE V\n    STOP RUN.\nEND PROGRAM MYMAIN.\n{}",
            sub(" IS EXTERNAL", ""),
            sub("", "    MOVE L TO N\n    DISPLAY N\n    GOBACK.\n")
        )
    };
    for (parameter, item, value) in [
        ("PIC X(2) COMP-5", "PIC X(4) COMP-5 VALUE 123", "123"),
        ("PIC X(4) COMP-X", "PIC X(2) COMP-5 VALUE 40000", "40000"),
        ("PIC S9(9) COMP-5", "PIC S9(4) COMP VALUE -5", "-5"),
        ("PIC S9(4) COMP", "PIC S9(9) COMP-5 VALUE -70000", "-4464"),
        ("PIC S9(9) COMP", "PIC S9(9) COMP-5 VALUE 77", "77"),
    ] {
        assert_eq!(shown(lowered(&[&program(parameter, item)], &[])), format!("{value:>10}\n"), "{parameter}, {item}");
    }
    // Without the rule for the order of COMP the parameter alone needs it, as the item is COMP-5.
    let mut no_order = (*Rules::of(Dialect::MicroFocus)).clone();
    no_order.run.has_big_endian_binaries = None;
    let errors = lowered_by(no_order, &[&program("PIC S9(4) COMP", "PIC S9(9) COMP-5 VALUE 1")]).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("there is no rule for run.binary-byte-order")), "{errors:?}");
    // Another sign or scale is no difference of size.
    for item in ["PIC 9(9) COMP-5 VALUE 1", "PIC S9(7)V99 COMP-5 VALUE 1", "PIC S9(9) COMP-3 VALUE 1", "PIC S9(4) VALUE 1"] {
        refused_at(&[&program("PIC S9(4) COMP-5", item)], "", "the CALL of MYROUTINE does not fit its call prototype: V is not described as the parameter L", "UCA030");
    }
}

/// HRLHLHDPF602 on DELIMITED: a copy, with x"00" after its last character which is not a space; BY SIZE after the whole of it.
/// HRLHLHEXAM02, examples 7 to 9; for example 9, whose page has x"00" at the end of the item, the general rule is followed. ANY takes
/// any class, and REPEATED any number of arguments, also none (HRLHLHPDF902).
#[test]
fn delimited_any_and_repeated_hrlhlhdpf602_hrlhlhpdf902_hrlhlhexam02() {
    let call = |call: &str| shown(lowered(&[&whole(&format!("    CALL {call}\n    DISPLAY C6(1:5)"))], &[]));
    for (using, end) in [("C6", 6), ("C6 C1 C2 C3", 6), ("'Hello' C1", 6), ("'Hi  '", 3), ("X'414243'", 4), ("C2", 3), ("C6(2:3)", 4), ("BY CONTENT C6", 6), ("C2A", 3)] {
        assert_eq!(call(&format!("'PRINTF' USING {using}")), format!("start\nend at {end:02}\nHello\n"), "{using}");
    }
    assert_eq!(call("'CALLSUB2' USING C2 C5 C1"), "start\nab.\nHello\n");
    // BY SIZE: SIZED is PRINTF under another name.
    let sized = |using: &str| {
        let source = whole(&format!("    CALL 'SIZED' USING {using}")).replace("PROGRAM-ID. PRINTF.", "PROGRAM-ID. SIZED.").replace("END PROGRAM PRINTF.", "END PROGRAM SIZED.");
        shown(lowered(&[&source], &[]))
    };
    assert_eq!(sized("C6"), "start\nend at 21\n");
    assert_eq!(sized("'Hi  '"), "start\nend at 05\n");
    assert_eq!(sized("BLANKS"), "start\nend at 05\n");
}

/// HRLHLHDPF602 asks that an alphanumeric argument is "at least as long as the parameter": where its length is only known when the
/// CALL is executed, the least it can have counts, 1 for a part (HRLHLHCLANU045F005) and the fewest occurrences of OCCURS
/// DEPENDING ON. x"00" of DELIMITED comes after what is there then.
#[test]
fn arguments_of_variable_length_hrlhlhdpf602_hrlhlhexam02_hrlhlhclanu045f005() {
    let fill = "    MOVE 'x' TO VE(1) VE(2) VE(3)\n";
    let call = |call: &str| shown(lowered(&[&whole(&format!("{fill}    CALL {call}"))], &[]));
    for (using, end) in [("C6(1:K)", 6), ("C6(K:)", 2), ("C6(1:K - 2)", 4), ("C6(K:1)", 2), ("VREC", 6), ("VREC(1:K)", 6)] {
        assert_eq!(call(&format!("'PRINTF' USING {using}")), format!("start\nend at {end:02}\n"), "{using}");
    }
    // Its fixed part is as long as X2. BY REFERENCE it is the item itself.
    assert_eq!(call("'CALLSUB' USING C1 VREC C3\n    DISPLAY VF"), "start\n00017 3f 12345678\nz\n");
    let sized = |using: &str| {
        let source = whole(&format!("{fill}    CALL 'SIZED' USING {using}")).replace("PROGRAM-ID. PRINTF.", "PROGRAM-ID. SIZED.").replace("END PROGRAM PRINTF.", "END PROGRAM SIZED.");
        shown(lowered(&[&source], &[]))
    };
    assert_eq!(sized("C6(1:K + 2)"), "start\nend at 08\n");
    assert_eq!(sized("VREC"), "start\nend at 06\n");
    // One which can be too short.
    for short in ["C2(1:K)", "C2(K:)", "VSHORT", "VREC(2:)"] {
        unsupported(&[&whole(&format!("    CALL 'CALLSUB' USING C1 {short} C3"))], "it is not known before the run whether it is at least as long as the parameter X2 (HRLHLHDPF602)");
    }
    // With the same description it is as long as the parameter, whatever the number of the occurrences.
    let sub = |external: &str, body: &str| {
        format!("PROGRAM-ID. VAR{external}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L.\n  05 LN PIC 9.\n  05 LF PIC X.\n  05 LE PIC X OCCURS 0 TO 9 DEPENDING ON LN.\nPROCEDURE DIVISION USING L.\n{body}END PROGRAM VAR.\n")
    };
    let source = |using: &str| format!("{}{}{}", sub(" IS EXTERNAL", ""), caller(&format!("{fill}    CALL 'VAR' USING {using}")), sub("", "    DISPLAY L\n    GOBACK.\n"));
    assert_eq!(shown(lowered(&[&source("VREC")], &[])), "start\n3fxxx\n");
    unsupported(&[&source("VSHORT")], "it is not known before the run whether it is at least as long as the parameter L (HRLHLHDPF602)");
}

/// HRLHLHPDF60L, general rule 1c: a formal parameter which is omitted is passed on as omitted, also where the prototype has
/// DELIMITED, so no copy is made and x"00" is not put anywhere (HRLHLHDPF602). While it is there, the copy is made.
#[test]
fn an_omitted_parameter_is_passed_on_to_delimited_hrlhlhpdf60l_hrlhlhdpf602() {
    let source = |delimited: &str| {
        format!(
            "PROGRAM-ID. TEXTS IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L {delimited}.\nEND PROGRAM TEXTS.\n{}\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. RELAY.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X(4).\nPROCEDURE DIVISION USING P.\n    CALL 'TEXTS' USING P\n    GOBACK.\nEND PROGRAM RELAY.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. TEXTS.\nDATA DIVISION.\nLINKAGE SECTION.\n01 T PIC X(5).\nPROCEDURE DIVISION USING T.\n\
             IF T IS OMITTED DISPLAY 'omitted'\n    ELSE IF T(5:1) = X'00' DISPLAY T(1:4) ELSE IF T(3:1) = X'00' DISPLAY T(1:2) END-IF END-IF END-IF\n    GOBACK.\nEND PROGRAM TEXTS.\n",
            caller("    MOVE 'ab' TO RX\n    CALL 'RELAY' USING OMITTED\n    CALL 'RELAY' USING RX\n    CALL 'RELAY' USING OMITTED\n    CALL 'RELAY'")
        )
    };
    assert_eq!(shown(lowered(&[&source("DELIMITED")], &[])), "start\nomitted\nab\nomitted\nomitted\n");
    assert_eq!(shown(lowered(&[&source("DELIMITED BY SIZE")], &[])), "start\nomitted\nab  \nomitted\nomitted\n");
    // UCA036 is asked only for one which is there.
    let spaces = source("DELIMITED").replace("MOVE 'ab' TO RX", "MOVE SPACES TO RX");
    refused_at(&[&spaces], "start\nomitted\n", "P is passed to a DELIMITED parameter of a call prototype", "UCA036");
}

/// HRLHLHPDF804: OMITTED is "subject to the type checking of call prototypes as a BY REFERENCE parameter".
#[test]
fn omitted_is_by_reference_hrlhlhpdf804() {
    assert_eq!(shown(lowered(&[&whole("    CALL 'CALLSUB2' USING 'ab' OMITTED OMITTED")], &[])), "start\nnone\nab.\n");
    refused_at(&[&whole("    CALL 'CALLSUB' USING OMITTED C2 C3")], "", "the CALL of CALLSUB does not fit its call prototype: OMITTED is a parameter BY REFERENCE (HRLHLHPDF804), but the parameter X1", "UCA030");
}

/// UCA030: "If there is an explicit mismatch, an error is given" (HRLHLHCPRO01U905), COBCH1056 to COBCH1061 and COBCH1964,
/// before anything is run. The examples 1, 2, 3, 6 and 10 of HRLHLHEXAM02, and the other rules of HRLHLHDPF602.
#[test]
fn a_call_which_does_not_fit_is_uca030_hrlhlhcpro01u905_hrlhlhexam02() {
    for (call, why) in [
        ("'CALLSUB' USING C1 C2", "it has 2 arguments, but its prototype has 3 (COBCH1061, HRLHLHDPF602)"),
        ("'CALLSUB'", "it has 0 arguments, but its prototype has 3 (COBCH1061,"),
        ("RMCALL 'CALLSUB' USING C1 C2 C3", "its call convention is RMCALL, but that of its prototype is 0 (COBCH1056,"),
        ("'CALLSUB' USING BY REFERENCE C1 C2 C3", "C1 is passed BY REFERENCE, but the parameter X1 of its prototype is BY VALUE (COBCH1057,"),
        ("'CALLSUB' USING BY CONTENT C1 C2 C3", "C1 is passed BY CONTENT, but the parameter X1 of its prototype is BY VALUE (COBCH1057,"),
        ("'CALLSUB' USING BY VALUE C1 BY VALUE C2A C3", "C2A is passed BY VALUE, but the parameter X2 of its prototype is BY REFERENCE (COBCH1057,"),
        ("'CALLSUB' USING C1 C5 C3", "C5 has 1 bytes, fewer than the 2 of the parameter X2 of its prototype (COBCH1964,"),
        ("'CALLSUB' USING C1 C2(1:1) C3", "C2(1:1) has 1 bytes, fewer than the 2 of the parameter X2 of its prototype (COBCH1964,"),
        ("'CALLSUB' USING C1 'x' C3", "'x' has 1 bytes, fewer than the 2 of the parameter X2 of its prototype (COBCH1964,"),
        ("'CALLSUB' USING C1 C1 C3", "C1 is not described as the parameter X2 of its prototype: it is not of class alphanumeric (COBCH1059,"),
        ("'CALLSUB' USING C1 C2 C3X", "C3X is not described as the parameter X3 of its prototype: a numeric parameter needs the same data definition (COBCH1059,"),
        ("'CALLSUB2' USING C2 C5 C1 C1", "it has 4 arguments, but its prototype has 3 (COBCH1058,"),
        ("'TWICE' USING C3", "it has 1 arguments, but its prototype has at least 2 (COBCH1061,"),
        ("'TWICE' USING C3 C2 C2 C2", "it has 4 arguments, but its prototype has at most 3 (COBCH1058,"),
        ("'CALLSUB' USING C1 C2 C3 RETURNING R", "it has RETURNING R, but its prototype has no RETURNING (HRLHLHDPF602)"),
    ] {
        let place = format!("the CALL of {} does not fit its call prototype: {why}", call.trim_start_matches("RMCALL ").split('\'').nth(1).unwrap());
        refused_at(&[&whole(&format!("    CALL {call}"))], "", &place, "UCA030");
    }
    assert_eq!(shown(lowered(&[&whole("    CALL 'TWICE' USING C3 C2")], &[])), "start\n12345678 ab\n");
    // With `unguaranteed` the CALL is executed as it is written, and takes nothing from the prototype.
    assert_eq!(accepted(&[&whole("    CALL 'CALLSUB' USING BY VALUE C1 BY REFERENCE C2 C3X")], "UCA030"), "start\n00017 ab 12345678\n");
    assert!(accepted(&[&whole("    CALL 'CALLSUB' USING C1 C2 C3X")], "UCA030").starts_with("start\nC1 is passed BY REFERENCE"));
    // DELIMITED is for alphanumeric parameters only, COBCH1060.
    let prototype = "PROGRAM-ID. DEL IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC 9(8).\nPROCEDURE DIVISION USING L DELIMITED.\nEND PROGRAM DEL.\n";
    refused_at(&[&format!("{prototype}{}", caller("    CALL 'DEL' USING C3"))], "", "the CALL of DEL does not fit its call prototype: the parameter L of its prototype is DELIMITED, but not alphanumeric (COBCH1060,", "UCA030");
}

/// SIGN of a group is for the signed numeric items in it (HRLHLHPDF40M): an unsigned one there has the same data definition as a parameter
/// without the clause (HRLHLHDPF602), and a signed one has not.
#[test]
fn sign_of_a_group_is_for_its_signed_items_hrlhlhpdf40m_hrlhlhdpf602() {
    let source = |picture: &str| {
        let linkage = format!("DATA DIVISION.\nLINKAGE SECTION.\n01 L PIC {picture}.\nPROCEDURE DIVISION USING L.\n");
        let group = format!("WORKING-STORAGE SECTION.\n01 G SIGN LEADING SEPARATE.\n  05 X PIC {picture} VALUE 5.\n  05 S PIC S9 VALUE 1.\n");
        let main = caller("    CALL 'NUM' USING X").replacen("WORKING-STORAGE SECTION.\n", &group, 1);
        format!("PROGRAM-ID. NUM IS EXTERNAL.\n{linkage}END PROGRAM NUM.\n{main}IDENTIFICATION DIVISION.\nPROGRAM-ID. NUM.\n{linkage}    DISPLAY L\n    GOBACK.\nEND PROGRAM NUM.\n")
    };
    assert_eq!(shown(lowered(&[&source("9(4)")], &[])), "start\n0005\n");
    let place = "the CALL of NUM does not fit its call prototype: X is not described as the parameter L of its prototype: a numeric parameter needs the same data definition (COBCH1059,";
    refused_at(&[&source("S9(4)")], "", place, "UCA030");
}

/// HHCLCHCALL12, the example of `*1059-E`: PIC X(4) for a pointer; HHCLCHCALL13: with ANY nothing is checked.
#[test]
fn pointers_and_any_hhclchcall12_hhclchcall13() {
    let prototype = |using: &str| format!("PROGRAM-ID. MYROUTINE IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 MYHANDLE USAGE POINTER.\nPROCEDURE DIVISION USING {using}.\nEND PROGRAM MYROUTINE.\n");
    let main = |data: &str, argument: &str| format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MYMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n  05 MYHANDLE {data}.\n  05 OTHERVALUE PIC X(4) VALUE '6x3b'.\nPROCEDURE DIVISION.\n    CALL 'MYROUTINE' USING {argument}\n    DISPLAY 'Othervalue is ' OTHERVALUE\n    STOP RUN.\nEND PROGRAM MYMAIN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. MYROUTINE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L USAGE POINTER.\nPROCEDURE DIVISION USING L.\n    SET L TO NULL\n    EXIT PROGRAM.\nEND PROGRAM MYROUTINE.\n"
    );
    let text = main("PIC X(4)", "MYHANDLE");
    refused_at(&[&format!("{}{text}", prototype("MYHANDLE"))], "", "the CALL of MYROUTINE does not fit its call prototype: MYHANDLE is not described as the parameter MYHANDLE of its prototype: a pointer or an index data item needs the same data definition (COBCH1059,", "UCA030");
    assert_eq!(shown(lowered(&[&format!("{}{}", prototype("MYHANDLE"), main("USAGE POINTER", "MYHANDLE"))], &[])), "Othervalue is 6x3b\n");
    assert!(lowered(&[&format!("{}{text}", prototype("ANY"))], &[]).is_ok());
}

/// HHCLCHCALL15: items described by the TYPEDEFs of a prototype fit its parameters, elementary ones and groups, also where the
/// parameter is the typedef-name itself (HRLHLHPDF40P).
#[test]
fn typedefs_of_the_prototype_hhclchcall15_hrlhlhpdf40p() {
    for (types, member) in [
        ("01 CALLEE-VALUE-T PIC X(2) COMP-5 IS TYPEDEF.", "CALLER-VALUE"),
        ("01 CALLEE-VALUE-T IS TYPEDEF.\n  05 ITEM-1 PIC X(2) COMP-5.\n  05 ITEM-2 PIC X(4).", "ITEM-1 OF CALLER-VALUE"),
    ] {
        for parameter in ["CALLEE-VALUE", "CALLEE-VALUE-T"] {
            let source = format!(
                "PROGRAM-ID. MYROUTINE IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n{types}\n01 CALLEE-VALUE USAGE CALLEE-VALUE-T.\nPROCEDURE DIVISION USING {parameter}.\nEND PROGRAM MYROUTINE.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. MYMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n  05 CALLER-VALUE USAGE CALLEE-VALUE-T.\nPROCEDURE DIVISION.\n    MOVE 123 TO {member}\n    CALL 'MYROUTINE' USING CALLER-VALUE\n    STOP RUN.\nEND PROGRAM MYMAIN.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. MYROUTINE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 999.\nLINKAGE SECTION.\n01 L USAGE CALLEE-VALUE-T.\nPROCEDURE DIVISION USING L.\n    MOVE {} TO N\n    DISPLAY N\n    GOBACK.\nEND PROGRAM MYROUTINE.\n",
                member.replace("CALLER-VALUE", "L")
            );
            assert_eq!(shown(lowered(&[&source], &[])), "123\n", "{types} {parameter}");
        }
    }
}

/// A length and a start which are constants of level 78 are known before the run (HRLHLHDPF602; a constant stands for its literal).
#[test]
fn parts_by_constants_of_level_78_hrlhlhdpf602() {
    let call = |part: &str| shown(lowered(&[&whole(&format!("    CALL 'CALLSUB' USING C1 {part} C3"))], &[]));
    for (part, text) in [("C6(1:TWO)", "He"), ("C6(4:TWO)", "lo"), ("C6(TWO:TWO)", "el"), ("C6(TWO:)", "el")] {
        assert_eq!(call(part), format!("start\n00017 {text} 12345678\n"), "{part}");
    }
    refused_at(&[&whole("    CALL 'CALLSUB' USING C1 C6(1:ONE) C3")], "", "the CALL of CALLSUB does not fit its call prototype: C6(1:ONE) has 1 bytes, fewer than the 2 of the parameter X2", "UCA030");
    // What is computed is not known, also with a constant in it.
    unsupported(&[&whole("    CALL 'CALLSUB' USING C1 C6(1:TWO + K) C3")], "it is not known before the run whether it is at least as long as the parameter X2 (HRLHLHDPF602)");
}

/// PROTOTYPE"RELAXED", the default (HRCDRHCDIR7K): a binary item after RETURNING can have another size or usage than in the
/// prototype, and what comes back is cut if it is too large. The program gets the value of the item, as both are the same
/// storage (HRLHLHDPF602), and the item has the value before the statements of NOT ON EXCEPTION.
#[test]
fn relaxed_binary_item_after_returning_hrcdrhcdir7k_hrlhlhdpf602() {
    let source = |parameter: &str, item: &str, body: &str, after: &str| {
        let sub = |external: &str, body: &str| format!("PROGRAM-ID. GIVES{external}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {parameter}.\nPROCEDURE DIVISION RETURNING L.\n{body}END PROGRAM GIVES.\n");
        let main = caller(&format!("    CALL 'GIVES' RETURNING Q\n{after}")).replace("WORKING-STORAGE SECTION.\n", &format!("WORKING-STORAGE SECTION.\n01 Q {item} VALUE 1.\n"));
        format!("{}{main}{}", sub(" IS EXTERNAL", ""), sub("", &format!("{body}\n    GOBACK.\n")))
    };
    for (parameter, item, given, value) in [
        ("PIC S9(9) COMP-5", "PIC S9(4) COMP-5", "42", "42"),
        ("PIC S9(9) COMP-5", "PIC S9(4) COMP-5", "70000", "4464"),
        ("PIC S9(9) COMP-5", "PIC S9(4) COMP-5", "-70000", "-4464"),
        ("PIC S9(4) COMP-5", "PIC S9(9) COMP-5", "-5", "-5"),
        ("PIC S9(9) COMP-5", "PIC S9(9) COMP", "77", "77"),
        ("PIC X(4) COMP-X", "PIC X(2) COMP-5", "40000", "40000"),
    ] {
        let body = format!("    IF L = 1 DISPLAY 'one' END-IF\n    MOVE {given} TO L");
        for after in [
            format!("    IF Q = {value} DISPLAY 'back' END-IF"),
            format!("      ON EXCEPTION DISPLAY 'no'\n      NOT ON EXCEPTION IF Q = {value} DISPLAY 'back' END-IF\n    END-CALL"),
        ] {
            assert_eq!(shown(lowered(&[&source(parameter, item, &body, &after)], &[])), "start\none\nback\n", "{parameter}, {item}, {given}");
        }
    }
    // A program which gives nothing leaves the item as it was.
    assert_eq!(shown(lowered(&[&source("PIC S9(9) COMP-5", "PIC S9(4) COMP-5", "    CONTINUE", "    IF Q = 1 DISPLAY 'as before' END-IF")], &[])), "start\nas before\n");
    // The program changes the subscript, to another occurrence and to one out of the table, and the count of OCCURS DEPENDING ON
    // before the item: what comes back is where the item was at the CALL, whose storage it is (HRLHLHDPF602).
    for changed in [3, 9, 0] {
        let sub = |external: &str, body: &str| format!("PROGRAM-ID. GIVENEXT{external}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 LI PIC 9(4) COMP-5.\n01 LC PIC 9.\n01 L PIC S9(9) COMP-5.\nPROCEDURE DIVISION USING LI LC RETURNING L.\n{body}END PROGRAM GIVENEXT.\n");
        for (table, item) in [("01 G.\n  05 T PIC S9(4) COMP-5 OCCURS 4.\n", "T(I)"), ("01 G.\n  05 T PIC S9(4) COMP-5 OCCURS 4.\n", "T(I + 1)"), ("01 G.\n  05 V PIC X OCCURS 1 TO 5 DEPENDING ON CT.\n  05 T PIC S9(4) COMP-5 OCCURS 4.\n", "T(I)")] {
            let main = caller(&format!("    MOVE 5 TO T(1) T(2) T(3) T(4)\n    CALL 'GIVENEXT' USING I CT RETURNING {item}\n    MOVE 2 TO CT\n    MOVE T(1) TO S1\n    MOVE T(2) TO S2\n    MOVE T(3) TO S3\n    DISPLAY S1 S2 S3"))
                .replace("WORKING-STORAGE SECTION.\n", &format!("WORKING-STORAGE SECTION.\n01 I PIC 9(4) COMP-5 VALUE 1.\n01 CT PIC 9 VALUE 2.\n01 S1 PIC 99.\n01 S2 PIC 99.\n01 S3 PIC 99.\n{table}"));
            let source = format!("$SET ODOSLIDE\n{}{main}{}", sub(" IS EXTERNAL", ""), sub("", &format!("    MOVE {changed} TO LI\n    MOVE 4 TO LC\n    ADD 2 TO L\n    GOBACK.\n")));
            assert_eq!(shown(lowered(&[&source], &[])), if item == "T(I)" { "start\n070505\n" } else { "start\n050705\n" }, "{item}, {changed}");
        }
    }
    // A pointer tells where the item is, which the program can change.
    let based = source("PIC S9(9) COMP-5", "PIC S9(4) COMP-5", "    CONTINUE", "    CONTINUE")
        .replace("RETURNING Q\n", "RETURNING BASED-Q\n")
        .replace("PROCEDURE DIVISION.\n", "LINKAGE SECTION.\n01 BASED-Q PIC S9(4) COMP-5.\nPROCEDURE DIVISION.\n    SET ADDRESS OF BASED-Q TO ADDRESS OF Q\n");
    unsupported(&[&based], "as a pointer tells where BASED-Q is, which the program can change");
    // More bytes than an address has, 4 with NOP64 (HRCDRHCDIR92), which is the most of that page.
    for (parameter, item) in [("PIC X(8) COMP-5", "PIC X(4) COMP-5"), ("PIC X(4) COMP-5", "PIC X(8) COMP-5")] {
        unsupported(&[&format!("$SET NOP64\n{}", source(parameter, item, "    CONTINUE", "    CONTINUE"))], "as one of the two has more than 4 bytes, the most which that page allows");
    }
    // With the call convention 1024 the item is the first parameter (HHMXCHMIXL19).
    let convention = |external: &str| {
        format!("PROGRAM-ID. SUB{external}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION 1024 IS RMC.\nDATA DIVISION.\nLINKAGE SECTION.\n01 LR PIC S9(9) COMP-5.\nPROCEDURE DIVISION RMC RETURNING LR.\nEND PROGRAM SUB.\n")
    };
    let main = caller("    CALL RMCALL 'SUB' RETURNING RS");
    unsupported(&[&format!("{}{main}{}", convention(" IS EXTERNAL"), convention(""))], "with the call convention 1024, by which it is the first parameter (HHMXCHMIXL19)");
}

/// HRLHLHDPF602: RETURNING on both sides or on neither, with the same data definition, but for the size of a binary item.
#[test]
fn returning_of_a_prototype_hrlhlhdpf602_hrcdrhcdir7k() {
    let sub = |external: &str, body: &str| format!("PROGRAM-ID. GIVES{external}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC S9(9) COMP-5.\nPROCEDURE DIVISION RETURNING L.\n{body}END PROGRAM GIVES.\n");
    let source = |call: &str| format!("{}{}{}", sub(" IS EXTERNAL", ""), caller(&format!("    CALL 'GIVES'{call}\n    MOVE R TO K\n    DISPLAY K")), sub("", "    MOVE 42 TO L\n    GOBACK.\n"));
    for call in [" RETURNING R", " GIVING R"] {
        assert_eq!(shown(lowered(&[&source(call)], &[])), "start\n42\n", "{call}");
    }
    let place = "the CALL of GIVES does not fit its call prototype: ";
    refused_at(&[&source("")], "", &format!("{place}it has no RETURNING, but its prototype has L after RETURNING (HRLHLHDPF602)"), "UCA030");
    refused_at(&[&source(" RETURNING RX")], "", &format!("{place}the item of RETURNING RX is not described as L after RETURNING of its prototype"), "UCA030");
}

/// HRLHLHDPF602: "The data definition of the data item specified in the CALL must be the same as that of the data item specified in
/// the prototype": a group has the same one if its items have, whatever their names are, also by a TYPEDEF (HRLHLHPDF40P). What
/// is not a number fits in the system area of 4 bytes here (HRLHLHPDF804).
#[test]
fn groups_after_returning_hrlhlhdpf602_hrlhlhpdf40p() {
    let types = "01 PAIR IS TYPEDEF.\n  05 P1 PIC 9(4) COMP-5.\n  05 P2 PIC XX.\n";
    let group = "01 L.\n  05 L1 PIC 9(4) COMP-5.\n  05 L2 PIC XX.\n";
    let source = |parameter: &str, item: &str| {
        let sub = |external: &str, parameter: &str, body: &str| {
            format!("PROGRAM-ID. GIVES{external}.\nDATA DIVISION.\nLINKAGE SECTION.\n{parameter}PROCEDURE DIVISION RETURNING L.\n{body}END PROGRAM GIVES.\n")
        };
        let main = caller("    CALL 'GIVES' RETURNING Q\n    DISPLAY Q(3:2)").replace("WORKING-STORAGE SECTION.\n", &format!("WORKING-STORAGE SECTION.\n{item}"));
        format!("{}{main}{}", sub(" IS EXTERNAL", parameter, ""), sub("", group, "    MOVE 7 TO L1\n    MOVE 'ok' TO L2\n    GOBACK.\n"))
    };
    let typed = format!("{types}01 L USAGE PAIR.\n");
    for (parameter, item) in [
        (group, "01 Q.\n  05 Q1 PIC 9(4) COMP-5.\n  05 Q2 PIC X(2).\n"),
        (group, "01 Q.\n  03 FILLER PIC 9(4) COMP-5.\n  03 FILLER PIC XX.\n"),
        (typed.as_str(), "01 Q USAGE PAIR.\n"),
        (typed.as_str(), "01 Q.\n  05 Q1 PIC 9(4) COMP-5.\n  05 Q2 PIC XX.\n"),
    ] {
        assert_eq!(shown(lowered(&[&source(parameter, item)], &[])), "start\nok\n", "{parameter}{item}");
    }
    // Another usage, picture, number of items, table, order or size, or no group.
    for item in [
        "01 Q.\n  05 Q1 PIC 9(4) COMP-X.\n  05 Q2 PIC XX.\n",
        "01 Q.\n  05 Q1 PIC S9(4) COMP-5.\n  05 Q2 PIC XX.\n",
        "01 Q.\n  05 Q1 PIC 9(4) COMP-5.\n  05 Q2 PIC X.\n  05 Q3 PIC X.\n",
        "01 Q.\n  05 Q1 PIC 9(4) COMP-5.\n  05 Q2 PIC X OCCURS 2.\n",
        "01 Q.\n  05 Q2 PIC XX.\n  05 Q1 PIC 9(4) COMP-5.\n",
        "01 Q.\n  05 Q1 PIC 9(4) COMP-5.\n  05 Q2 PIC X.\n",
        "01 Q PIC X(4).\n",
    ] {
        let source = source(group, item).replace("DISPLAY Q(3:2)", "CONTINUE");
        refused_at(&[&source], "", "the CALL of GIVES does not fit its call prototype: the item of RETURNING Q is not described as L after RETURNING of its prototype", "UCA030");
    }
}

/// HRLHLHDPF602: without a call convention the CALL has that of the prototype, here 1024 by the mnemonic name in the SPECIAL-NAMES
/// paragraph of the prototype (HRLHLHPDF205), by which the item of RETURNING is the first parameter (HHMXCHMIXL19).
#[test]
fn call_convention_of_the_prototype_hrlhlhdpf602_hrlhlhpdf205() {
    let sub = |external: &str, body: &str| {
        format!("PROGRAM-ID. SUB{external}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION 1024 IS RMC.\nDATA DIVISION.\nLINKAGE SECTION.\n01 LR PIC 9(5).\n01 LA PIC 9(3).\nPROCEDURE DIVISION RMC USING LA RETURNING LR.\n{body}END PROGRAM SUB.\n")
    };
    let source = |call: &str| {
        let main = caller(&format!("    CALL {call}'SUB' USING A3 RETURNING R5\n    DISPLAY R5 ' ' A3")).replace("WORKING-STORAGE SECTION.\n", "WORKING-STORAGE SECTION.\n01 R5 PIC 9(5) VALUE 11.\n01 A3 PIC 9(3) VALUE 7.\n");
        format!("{}{main}{}", sub(" IS EXTERNAL", ""), sub("", "    DISPLAY LR ' ' LA\n    MOVE 22 TO LR\n    ADD 1 TO LA\n    GOBACK.\n"))
    };
    for call in ["", "RMCALL "] {
        assert_eq!(shown(lowered(&[&source(call)], &[])), "start\n00011 007\n00022 008\n", "{call}");
    }
    refused_at(&[&source("STD ")], "", "the CALL of SUB does not fit its call prototype: its call convention is STD, but that of its prototype is 1024 (RMC) (COBCH1056,", "UCA030");
    // One which is not supported, and a name which is none.
    unsupported(&[&source("").replacen("1024 IS RMC.", "8 IS RMC.", 1)], "CALL-CONVENTION 8 IS RMC of the call prototype of SUB, as of the call conventions only 0 and 1024 are supported here");
    unsupported(&[&source("").replacen("1024 IS RMC.", "1024 IS OTHER.", 1)], "RMC of the call prototype of SUB, which is not a mnemonic name of CALL-CONVENTION in its SPECIAL-NAMES paragraph (HRLHLHPDF205)");
}

/// UCA031: a program and its call prototype in one source which describe it otherwise; no page tells what counts. With
/// `unguaranteed` the CALL follows the prototype. ENTRY points count too (HRLHLHPDF902).
#[test]
fn a_program_other_than_its_prototype_is_uca031_hrlhlhdpf602() {
    let source = |from: &str, to: &str| format!("{PROTOTYPES}{}{}", caller("    CALL 'CALLSUB' USING C1 C2 C3"), PROGRAMS.replacen(from, to, 1));
    let place = "CALLSUB is a program of this source and has a call prototype in it, which describes it otherwise: ";
    let header = "PROCEDURE DIVISION USING BY VALUE X1 BY REFERENCE X2 BY REFERENCE X3.";
    for (from, to, how) in [
        ("01 X3 PIC 9(8).", "01 X3 PIC X(8).", "its parameter X3 is not described as X3 of the prototype"),
        ("01 X2 PIC XX.", "01 X2 PIC X.", "its parameter X2 is not described as X2 of the prototype"),
        (header, "PROCEDURE DIVISION USING BY VALUE X1 BY REFERENCE X2.\n    SET ADDRESS OF X3 TO ADDRESS OF X2", "it has 2 parameters, and its prototype 3"),
        (header, "PROCEDURE DIVISION USING BY REFERENCE X1 X2 X3.", "its parameter X1 is BY REFERENCE, and X1 of the prototype BY VALUE"),
        (header, "PROCEDURE DIVISION USING BY VALUE X1 BY REFERENCE X2 X3 RETURNING N.", "only the program has RETURNING"),
    ] {
        let source = source(from, to).replace("RETURNING N.", "RETURNING L9.").replacen("01 X3 PIC 9(8).\nPROCEDURE", "01 X3 PIC 9(8).\n01 L9 PIC S9(9) COMP-5.\nPROCEDURE", 1);
        refused_at(&[&source], "", &format!("{place}{how} (HRLHLHDPF602)"), "UCA031");
    }
    assert_eq!(accepted(&[&source("01 X3 PIC 9(8).", "01 X3 PIC X(8).")], "UCA031"), "start\n00017 ab 12345678\n");
    let entry = whole("").replace("    GOBACK.\nEND PROGRAM TWICE.", "    GOBACK.\n    ENTRY 'SIZED' USING X3.\n    GOBACK.\nEND PROGRAM TWICE.");
    refused_at(&[&entry], "", "SIZED is a program of this source and has a call prototype in it, which describes it otherwise: its parameter X3 is not described as X7", "UCA031");
}

/// UCA032: several call prototypes of the name (HRLHLHPDF101 allows more than one prototype) which do not describe the same: no page
/// tells which one counts. Those which do, as of a copybook which is copied twice, count as one.
#[test]
fn several_prototypes_of_a_name_are_uca032_hrlhlhpdf101() {
    // Of the programs only CALLSUB, so that the second prototype is compared with it alone (UCA031).
    let program = PROGRAMS.split_inclusive("END PROGRAM CALLSUB.\n").next().unwrap();
    let source = |second: &str, statements: &str| format!("{PROTOTYPES}{second}{}{program}", caller(statements));
    let call = "    CALL 'CALLSUB' USING C1 C2 C3";
    // The names of the parameters do not count.
    let renamed = PROTOTYPES.replace("X2", "Y2").replace("X3", "Y3");
    for second in [PROTOTYPES, renamed.as_str()] {
        assert_eq!(shown(lowered(&[&source(second, call)], &[])), "start\n00017 ab 12345678\n");
    }
    // An entry of the name PRINTF, which has no program here, in a second prototype.
    let other = |entry: &str| format!("PROGRAM-ID. MORE IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Z PIC X.\n01 Z2 PIC XX.\nPROCEDURE DIVISION.\n    ENTRY 'PRINTF' {entry}.\nEND PROGRAM MORE.\n");
    let printf = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. PRINTF.{}", PROGRAMS.split("PROGRAM-ID. PRINTF.").nth(1).unwrap().split_inclusive("END PROGRAM PRINTF.\n").next().unwrap());
    let entries = |entry: &str| [format!("{PROTOTYPES}{}{}", other(entry), caller("    CALL 'PRINTF' USING C6")), printf.clone()];
    let same = entries("USING Z DELIMITED ANY REPEATED");
    assert_eq!(shown(lowered(&[&same[0], &same[1]], &[])), "start\nend at 06\n");
    for entry in ["USING Z ANY REPEATED", "USING Z DELIMITED BY SIZE ANY REPEATED", "USING Z2 DELIMITED ANY REPEATED", "USING Z DELIMITED", "USING Z DELIMITED ANY REPEATED 0 TO 2", "USING Z DELIMITED ANY REPEATED RETURNING Z"] {
        let different = entries(entry);
        refused_at(&[&different[0], &different[1]], "", "CALL of PRINTF, which 2 call prototypes in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way", "UCA032");
        // The first counts.
        assert_eq!(accepted(&[&different[0], &different[1]], "UCA032"), "start\nend at 06\n", "{entry}");
    }
    // Nothing depends on it without a CALL.
    assert_eq!(shown(lowered(&[&format!("{PROTOTYPES}{}{}", other("USING Z"), caller(""))], &[])), "start\n");
}

/// UCA033: prototypes "must precede all other types of source units" (HRLHLHPDF101); no page tells what becomes of one which does not.
#[test]
fn a_prototype_after_a_program_is_uca033_hrlhlhpdf101() {
    let source = format!("{}{PROTOTYPES}{PROGRAMS}", caller("    CALL 'CALLSUB' USING C1 C2 C3"));
    refused_at(&[&source], "", "the prototype CALLSUB comes after MAIN, while \"call-prototypes and function-prototypes and program-prototypes must precede all other types of source units\" (HRLHLHPDF101)", "UCA033");
    assert_eq!(accepted(&[&source], "UCA033"), "start\n00017 ab 12345678\n");
}

/// UCA034: the rules of HRLHLHDPF602 name numeric, alphanumeric, pointer and index items, and no other class of
/// HRLHLHCLANU034. An item described as the parameter fits it all the same.
#[test]
fn classes_without_a_rule_are_uca034_hrlhlhclanu034() {
    let source = |argument: &str| {
        let sub = |external: &str, body: &str| format!("PROGRAM-ID. NAT{external}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC A(4).\nPROCEDURE DIVISION USING L.\n{body}END PROGRAM NAT.\n");
        let main = caller(&format!("    CALL 'NAT' USING {argument}")).replace("WORKING-STORAGE SECTION.\n", "WORKING-STORAGE SECTION.\n01 LETTERS PIC A(4) VALUE 'abcd'.\n01 WORDS PIC X(4) VALUE 'efgh'.\n");
        format!("{}{main}{}", sub(" IS EXTERNAL", ""), sub("", "    DISPLAY L\n    GOBACK.\n"))
    };
    assert_eq!(shown(lowered(&[&source("LETTERS")], &[])), "start\nabcd\n");
    refused_at(&[&source("WORDS")], "", "WORDS is an argument of CALL of NAT for the parameter L of its prototype, which is neither numeric, alphanumeric, a pointer nor an index data item", "UCA034");
    assert_eq!(accepted(&[&source("WORDS")], "UCA034"), "start\nefgh\n");
}

/// The class of an object reference is no condition of an argument, nor of a program with the name of the prototype: the rules of
/// HRLHLHDPF602 do not name it. After RETURNING it is, so prototypes which differ in it are not the same (UCA032).
#[test]
fn classes_of_object_references_as_arguments_hrlhlhdpf602() {
    let names = "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Dog IS CLASS \"dog\".\n";
    let unit = |id: &str, linkage: &str, header: &str, body: &str| {
        let name = id.split(' ').next().unwrap();
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\n{names}DATA DIVISION.\n{linkage}\nPROCEDURE DIVISION{header}.\n{body}END PROGRAM {name}.\n")
    };
    let source = |of_prototype: &str, of_program: &str| {
        let prototype = unit("OBJ IS EXTERNAL", &format!("LINKAGE SECTION.\n01 L OBJECT REFERENCE{of_prototype}."), " USING L", "");
        let main = unit("MAIN", "WORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE Dog.", "", "    SET D TO NULL\n    CALL 'OBJ' USING D\n    STOP RUN.\n");
        let program = unit("OBJ", &format!("LINKAGE SECTION.\n01 L OBJECT REFERENCE{of_program}."), " USING L", "    IF L = NULL DISPLAY 'null' END-IF\n    GOBACK.\n");
        format!("{prototype}{main}{program}")
    };
    for (of_prototype, of_program) in [("", ""), (" Dog", " Dog"), (" Animal", " Animal"), (" Dog", " Animal"), ("", " Dog")] {
        assert_eq!(shown(lowered(&[&source(of_prototype, of_program)], &[])), "null\n", "{of_prototype} {of_program}");
    }
    let giving = |class: &str| unit("OBJ IS EXTERNAL", &format!("LINKAGE SECTION.\n01 L OBJECT REFERENCE {class}."), " RETURNING L", "");
    let main = unit("MAIN", "WORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE Dog.", "", "    CALL 'OBJ' RETURNING D\n    STOP RUN.\n");
    assert!(lowered(&[&format!("{}{}{main}", giving("Dog"), giving("Dog"))], &[]).is_ok());
    let several = "CALL of OBJ, which 2 call prototypes in this source describe, by PROGRAM-ID or ENTRY, and not all of them in the same way (HRLHLHDPF602, HRLHLHPDF902)";
    refused_at(&[&format!("{}{}{main}", giving("Dog"), giving("Animal"))], "", several, "UCA032");
    // Accepted, the first of them counts: with that of Animal first, the CALL does not fit.
    let main = main.replacen("    STOP RUN.", "    IF D = NULL DISPLAY 'null' END-IF\n    STOP RUN.", 1);
    let program = unit("OBJ", "LINKAGE SECTION.\n01 L OBJECT REFERENCE Dog.", " RETURNING L", "    SET L TO NULL\n    GOBACK.\n");
    assert_eq!(accepted(&[&format!("{}{}{main}", giving("Dog"), giving("Animal")), &program], "UCA032"), "null\n");
    let errors = lowered(&[&format!("{}{}{main}", giving("Animal"), giving("Dog")), &program], &["UCA032=unguaranteed"]).map(|_| ()).unwrap_err();
    let text = "the CALL of OBJ does not fit its call prototype: the item of RETURNING D is not described as L after RETURNING of its prototype (HRLHLHDPF602)";
    assert!(errors.iter().any(|e| e.starts_with(text) && e.contains("(UCA030 ")), "{errors:?}");
}

/// The class of an object reference inside a group after RETURNING counts too: "the same data definition" (HRLHLHDPF602), UCA030.
/// Accepted, the CALL is executed as it is written.
#[test]
fn classes_of_object_references_in_a_group_after_returning_hrlhlhdpf602() {
    let names = "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Dog IS CLASS \"dog\".\n";
    let unit = |id: &str, data: &str, header: &str, body: &str| {
        let name = id.split(' ').next().unwrap();
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\n{names}DATA DIVISION.\n{data}\nPROCEDURE DIVISION{header}.\n{body}END PROGRAM {name}.\n")
    };
    let group = |section: &str, name: &str, class: &str| format!("{section} SECTION.\n01 {name}.\n  05 {name}-O OBJECT REFERENCE{class}.");
    let program = unit("OBJ", &group("LINKAGE", "L", " Dog"), " RETURNING L", "    SET L-O TO NULL\n    GOBACK.\n");
    let main = unit("MAIN", &group("WORKING-STORAGE", "D", " Dog"), "", "    CALL 'OBJ' RETURNING D\n    IF D-O = NULL DISPLAY 'null' END-IF\n    STOP RUN.\n");
    let source = |class: &str| format!("{}{main}", unit("OBJ IS EXTERNAL", &group("LINKAGE", "L", class), " RETURNING L", ""));
    assert_eq!(shown(lowered(&[&source(" Dog"), &program], &[])), "null\n");
    for class in [" Animal", ""] {
        let place = "the CALL of OBJ does not fit its call prototype: the item of RETURNING D is not described as L after RETURNING of its prototype (HRLHLHDPF602)";
        refused_at(&[&source(class), &program], "", place, "UCA030");
        assert_eq!(accepted(&[&source(class), &program], "UCA030"), "null\n", "{class}");
    }
}

/// UCA035: HRLHLHEXAM02 tells of a literal for a binary integer BY VALUE only. With `unguaranteed` it is passed as without
/// a prototype: BY REFERENCE an integer of 32 bits (HRLHLHPDF804).
#[test]
fn a_literal_for_another_numeric_parameter_is_uca035_hrlhlhexam02_hrlhlhpdf804() {
    let place = |literal: &str| format!("the numeric literal {literal} is an argument of CALL of ");
    refused_at(&[&whole("    CALL 'CALLSUB' USING C1 C2 5")], "", &format!("{}CALLSUB for the numeric parameter X3", place("5")), "UCA035");
    refused_at(&[&whole("    CALL 'CALLSUB' USING BY VALUE 5 SIZE 4 C2 C3")], "", &format!("{}CALLSUB for the numeric parameter X1", place("5")), "UCA035");
    let sub = |external: &str, body: &str| format!("PROGRAM-ID. LIT{external}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 999.\nLINKAGE SECTION.\n01 L PIC X(4) COMP-X.\nPROCEDURE DIVISION USING L.\n{body}END PROGRAM LIT.\n");
    let source = format!("{}{}{}", sub(" IS EXTERNAL", ""), caller("    CALL 'LIT' USING 5"), sub("", "    MOVE L TO N\n    DISPLAY N\n    GOBACK.\n"));
    refused_at(&[&source], "", &format!("{}LIT for the numeric parameter L", place("5")), "UCA035");
    assert_eq!(accepted(&[&source], "UCA035"), "start\n005\n");
}

/// UCA036: x"00" comes after the last character which is not a space (HRLHLHDPF602), and there is none. Of an item it is found when the
/// CALL is executed, of a literal before the run.
#[test]
fn delimited_of_spaces_is_uca036_hrlhlhdpf602() {
    let place = |what: &str| format!("{what} is passed to a DELIMITED parameter of a call prototype, whose x\"00\" comes after the last character which is not a space, and has only spaces (HRLHLHDPF602)");
    let item = whole("    CALL 'PRINTF' USING BLANKS");
    let literal = whole("    CALL 'PRINTF' USING '  '");
    refused_at(&[&item], "start\n", &place("BLANKS"), "UCA036");
    refused_at(&[&literal], "", &place("'  '"), "UCA036");
    for source in [&item, &literal] {
        assert_eq!(accepted(&[source], "UCA036"), "start\nend at 01\n");
    }
}

/// UCA037: a CALL with a literal is checked against a program prototype (IS PROTOTYPE) of its name, also by AS (article 27962 of
/// community.rocketsoftware.com, HRLHLHPDFX02), but that it takes from the prototype what it does not say, a page tells only of a call prototype
/// (HRLHLHDPF602, format 2, which also has DELIMITED, ANY and REPEATED). All forms in each way are in `prototype_cases.txt` of cobaltite-cli.
#[test]
fn what_a_call_would_take_from_a_program_prototype_is_uca037_hrlhlhdpf602_hrlhlhpdfx02() {
    let program = |linkage: &str, using: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. PX.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {linkage}.\nPROCEDURE DIVISION USING {using}.\n    DISPLAY L\n    GOBACK.\nEND PROGRAM PX.\n");
    for heading in ["PX IS PROTOTYPE", "PY AS 'PX' IS PROTOTYPE"] {
        let end = heading.split(' ').next().unwrap();
        let source = |linkage: &str, using: &str, call: &str| {
            format!("PROGRAM-ID. {heading}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {linkage}.\nPROCEDURE DIVISION USING {using}.\nEND PROGRAM {end}.\n{}", caller(&format!("    CALL 'PX' USING {call}")))
        };
        let text = program("PIC XX", "L");
        assert_eq!(shown(lowered(&[&source("PIC XX", "L", "C2"), &text], &[])), "start\nab\n");
        refused_at(&[&source("PIC XX", "L", "C2 C2"), &text], "", "the CALL of PX does not fit its program prototype: it has 2 arguments, but its prototype has 1 (COBCH1058, HRLHLHDPF602)", "UCA030");
        let number = program("PIC 9(4) COMP-5", "BY VALUE L");
        let taken = source("PIC 9(4) COMP-5", "BY VALUE L", "C1");
        refused_at(&[&taken, &number], "", "CALL of PX, which takes BY VALUE for C1 from its program prototype (IS PROTOTYPE): that a CALL does so, a page tells only of a call prototype (HRLHLHDPF602); say it in the CALL, or describe PX by PROGRAM-ID. PX IS EXTERNAL", "UCA037");
        assert_eq!(accepted(&[&taken, &number], "UCA037"), "start\n00017\n");
        assert_eq!(shown(lowered(&[&source("PIC 9(4) COMP-5", "BY VALUE L", "BY VALUE C1"), &number], &[])), "start\n00017\n");
        let any = source("PIC XX", "ANY", "C2");
        refused_at(&[&any, &text], "", "CALL of PX, whose program prototype (IS PROTOTYPE) has ANY: only the header of a call prototype can have it (HRLHLHDPF602); name the parameter there as PX describes it, if the CALL fits that, or describe PX by PROGRAM-ID. PX IS EXTERNAL, which lets the argument be of any class", "UCA037");
        assert_eq!(accepted(&[&any, &text], "UCA037"), "start\nab\n");
    }
}

/// A call convention of a program prototype which is not supported: the CALL which names none would take it (HRLHLHDPF602), so it is UCA037, and
/// where that is accepted, refused as beside a call prototype. One which names its own takes none.
#[test]
fn an_unknown_convention_of_a_program_prototype_hrlhlhdpf602_hrlhlhpdf205() {
    let source = |number: &str, call: &str| {
        format!(
            "PROGRAM-ID. PX IS PROTOTYPE.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION {number}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC XX.\nPROCEDURE DIVISION RMC USING L.\nEND PROGRAM PX.\n{}",
            caller(&format!("    CALL {call}'PX' USING C2"))
        )
    };
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PX.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC XX.\nPROCEDURE DIVISION USING L.\n    DISPLAY L\n    GOBACK.\nEND PROGRAM PX.\n";
    let taken = source("8 IS RMC", "");
    refused_at(&[&taken, program], "", "CALL of PX, which takes the call convention 8 (RMC) from its program prototype (IS PROTOTYPE): that a CALL does so, a page tells only of a call prototype (HRLHLHDPF602); it is not supported: take its mnemonic name out of the Procedure Division header of the prototype, if PX has the standard convention", "UCA037");
    // The remedy; naming it in the CALL and IS EXTERNAL are none, as the convention is not supported there either.
    assert_eq!(shown(lowered(&[&taken.replacen("DIVISION RMC USING", "DIVISION USING", 1), program], &[])), "start\nab\n");
    unsupported(&[&taken.replacen("IS PROTOTYPE", "IS EXTERNAL", 1), program], "CALL-CONVENTION 8 IS RMC of the call prototype of PX");
    let errors = lowered(&[&taken, program], &["UCA037=unguaranteed"]).map(|_| ()).unwrap_err();
    let why = "CALL-CONVENTION 8 IS RMC of the program prototype of PX, as of the call conventions only 0 and 1024 are supported here";
    assert!(errors.iter().any(|e| e.starts_with("not supported: ") && e.contains(why)), "{errors:?}");
    // A name which the SPECIAL-NAMES paragraph does not have is an error of the prototype itself.
    let errors = lowered(&[&source("8 IS OTHER", ""), program], &["unguaranteed"]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e == "RMC is not defined"), "{errors:?}");
    refused_at(&[&source("8 IS RMC", "STD "), program], "", "the CALL of PX does not fit its program prototype: its call convention is STD, but that of its prototype is 8 (RMC) (COBCH1056, HRLHLHDPF602)", "UCA030");
}

/// COPY among the arguments where the copybook was not read, beside a program prototype: the prototype refuses nothing, as nothing is compared
/// (HRLHLHDPF602), and the program is refused for the copybook as without it.
#[test]
fn a_copybook_which_is_not_there_beside_a_program_prototype_hrlhlhdpf602() {
    let prototype = "PROGRAM-ID. PX IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC XX.\nPROCEDURE DIVISION USING L.\nEND PROGRAM PX.\n";
    let main = caller("    CALL 'PX' USING COPY ARGS.");
    let [with, without] = [format!("{prototype}{main}"), main].map(|source| lowered(&[&source], &[]).map(|_| ()).unwrap_err());
    assert_eq!(with, without);
    assert!(with.iter().any(|e| e.contains("something is missing here: COPY ARGS")), "{with:?}");
}

/// PROTOTYPE"SEVERE" (HRCDRHCDIR7K): what does not fit a program prototype is refused at each level too. UCA037 follows its own.
#[test]
fn severe_beside_a_program_prototype_hrcdrhcdir7k() {
    let source = |using: &str, call: &str| {
        format!("$SET PROTOTYPE\"SEVERE\"\nPROGRAM-ID. PX IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC 9(4) COMP-5.\nPROCEDURE DIVISION USING {using}.\nEND PROGRAM PX.\n{}", caller(&format!("    CALL 'PX' USING {call}")))
    };
    refused_always(&source("L", "C1 C1"), &["the CALL of PX does not fit its program prototype: it has 2 arguments, but its prototype has 1 (COBCH1058, HRLHLHDPF602): with PROTOTYPE\"SEVERE\" that is an error of severity S"]);
    refused_at(&[&source("BY VALUE L", "C1")], "", "CALL of PX, which takes BY VALUE for C1 from its program prototype", "UCA037");
    assert!(lowered(&[&source("BY VALUE L", "C1")], &["UCA037=unguaranteed"]).is_ok());
}

/// What the check cannot tell before the run is refused, at every level: a part of a length which is computed, and an intrinsic function
/// (HRLHLHDPF602, whose rules ask for the length and the class).
#[test]
fn what_cannot_be_compared_is_not_supported_hrlhlhdpf602() {
    unsupported(&[&whole("    CALL 'CALLSUB' USING C1 C2(1:K) C3")], "it is not known before the run whether it is at least as long as the parameter X2 (HRLHLHDPF602)");
    // A name of the prototype which is not defined, as a parameter and after RETURNING: told of the CALL too.
    for (header, call, text) in [
        ("USING NOWHERE", "USING C2", "as the description of the parameter NOWHERE of the prototype is not known"),
        ("RETURNING NOWHERE", "RETURNING R", "RETURNING R of a CALL of DEL, which has a call prototype, as the description of the item is not known here"),
    ] {
        let prototype = format!("PROGRAM-ID. DEL IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION {header}.\nEND PROGRAM DEL.\n");
        unsupported(&[&format!("{prototype}{}", caller(&format!("    CALL 'DEL' {call}")))], text);
    }
    unsupported(&[&whole("    CALL 'CALLSUB' USING C1 SPACES C3")], "what it is described as is not known here, to compare it with the parameter X2");
    let prototype = "PROGRAM-ID. DEL IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION USING BY VALUE L DELIMITED.\nEND PROGRAM DEL.\n";
    unsupported(&[&format!("{prototype}{}", caller("    CALL 'DEL' USING BLANKS"))], "the parameter L is DELIMITED and BY VALUE");
}

/// What a prototype or a CALL has which is not followed yet: OPTIONAL in the header and CONSTANT in ENTRY (HRLHLHDPF602, HRLHLHPDF902),
/// and COPY among the arguments where the copybook was not read, so that their number is not known.
#[test]
fn what_is_not_followed_yet_is_not_supported_hrlhlhdpf602_hrlhlhpdf902() {
    let prototype = |header: &str, entry: &str| format!("PROGRAM-ID. DEL IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION{header}.\n{entry}END PROGRAM DEL.\n");
    let optional = format!("{}{}", prototype(" USING OPTIONAL L", ""), caller("    CALL 'DEL' USING C5"));
    unsupported(&[&optional], "CALL of DEL, as its call prototype has OPTIONAL L, which is not followed yet");
    let constant = format!("{}{}", prototype("", "    ENTRY 'DEL2' USING L CONSTANT.\n"), caller("    CALL 'DEL2' USING C5"));
    unsupported(&[&constant], "CALL of DEL2, as its call prototype has CONSTANT, which is not followed yet");
    unsupported(&[&whole("    CALL 'CALLSUB' USING COPY ARGS.")], "COPY among the arguments of a CALL of CALLSUB, which has a call prototype, as the copybook was not read");
}

/// CHARSET"EBCDIC" (HRCDRHCDIR1T): the copy for DELIMITED (HRLHLHDPF602) is not made with its characters yet. The rest of the
/// prototype is followed.
#[test]
fn delimited_with_ebcdic_is_not_supported_hrcdrhcdir1t_hrlhlhdpf602() {
    let source = |statements: &str| format!("$SET CHARSET\"EBCDIC\"\n{}", whole(statements));
    for argument in ["C6", "'Hello'"] {
        unsupported(&[&source(&format!("    CALL 'PRINTF' USING {argument}"))], "an argument for a DELIMITED parameter of a call prototype with CHARSET\"EBCDIC\"");
    }
    assert_eq!(shown(lowered(&[&source("    CALL 'CALLSUB' USING C1 C2 C3")], &[])), "start\n00017 ab 12345678\n");
}

/// HRLHLHPDF804: what is passed BY VALUE has no more bytes than the system area, 4 here: neither the item nor the parameter
/// it is cut or extended to (HRCDRHCDIR7K). With 8, a parameter of more digits than ARITHMETIC"VSC2" has (HRCDRHCDIR1A).
#[test]
fn binary_items_larger_than_an_address_hrlhlhpdf804_hrcdrhcdir7k_hrcdrhcdir1a() {
    let source = |set: &str, parameter: &str, item: &str| {
        format!("{set}PROGRAM-ID. DEL IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {parameter}.\nPROCEDURE DIVISION USING BY VALUE L.\nEND PROGRAM DEL.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 V {item}.\nPROCEDURE DIVISION.\n    CALL 'DEL' USING V\n    STOP RUN.\nEND PROGRAM MAIN.\n")
    };
    #[track_caller]
    fn refused(source: &str, text: &str) {
        for level in [&[][..], &["unguaranteed"]] {
            // P64 needs the platform (HRCDRHCDIR5S).
            let errors = lowered_on(&[source], level, Some(Platform::Unix)).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(text)), "{level:?}: {errors:?}");
        }
    }
    for (parameter, item) in [("PIC X(2) COMP-5", "PIC X(8) COMP-5"), ("PIC X(8) COMP-5", "PIC X(2) COMP-5")] {
        refused(&source("$SET NOP64\n", parameter, item), "V cannot be passed BY VALUE, as it or the parameter of the call prototype has more than 4 bytes (HRLHLHPDF804)");
    }
    refused(&source("$SET P64 ARITHMETIC\"VSC2\"\n", "PIC 9(19) COMP-5", "PIC 9(4) COMP-5"), "not supported: the parameter of the call prototype has more than 18 digits");
}

/// Refused with each of `texts`, whatever the policy says, and not as a point of the registry.
#[track_caller]
fn refused_always(source: &str, texts: &[&str]) {
    for level in [&[][..], &["unguaranteed"]] {
        let errors = lowered(&[source], level).map(|_| ()).unwrap_err();
        for text in texts {
            assert!(errors.iter().any(|e| e.contains(text) && !e.contains("unspecified.")), "{level:?} {text}: {errors:?}");
        }
    }
}

/// PROTOTYPE"NORMAL" (HRCDRHCDIR7K): binary items BY VALUE and after RETURNING need the description of the prototype, and the CALL
/// takes the phrases, the sizes and DELIMITED from it as with RELAXED.
#[test]
fn prototype_normal_hrcdrhcdir7k() {
    let source = |statements: &str| format!("$SET PROTOTYPE\"NORMAL\"\n{}", whole(statements));
    assert_eq!(shown(lowered(&[&source("    CALL 'CALLSUB' USING C1 C2 C3\n    CALL 'CALLSUB' USING 99 C2 C3\n    CALL 'PRINTF' USING C6")], &[])), "start\n00017 ab 12345678\n00099 zz 12345678\nend at 06\n");
    refused_at(&[&source("    CALL 'CALLSUB' USING C4 C2 C3")], "", "the CALL of CALLSUB does not fit its call prototype: C4 is not described as the parameter X1 of its prototype: a numeric parameter needs the same data definition (COBCH1059, HRLHLHDPF602)", "UCA030");
    let prototype = "PROGRAM-ID. GIVE IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC S9(4) COMP-5.\nPROCEDURE DIVISION RETURNING L.\nEND PROGRAM GIVE.\n";
    let give = "IDENTIFICATION DIVISION.\nPROGRAM-ID. GIVE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC S9(4) COMP-5.\nPROCEDURE DIVISION RETURNING L.\n    MOVE 42 TO L\n    GOBACK.\nEND PROGRAM GIVE.\n";
    let returning = |item: &str| format!("$SET PROTOTYPE\"NORMAL\"\n{prototype}{}{give}", caller(&format!("    CALL 'GIVE' RETURNING {item}\n    MOVE {item} TO K\n    DISPLAY K")));
    assert_eq!(shown(lowered(&[&returning("RS")], &[])), "start\n42\n");
    refused_at(&[&returning("R")], "", "the CALL of GIVE does not fit its call prototype: the item of RETURNING R is not described as L after RETURNING of its prototype", "UCA030");
}

/// PROTOTYPE"STRICT" (HRCDRHCDIR7K): the CALL takes nothing from the prototype and is processed by the normal rules: a phrase counts for
/// what comes after it, a literal has its own size, and the CALL has to name the call convention.
#[test]
fn prototype_strict_hrcdrhcdir7k_hrlhlhpdf804() {
    let source = |statements: &str| format!("$SET PROTOTYPE\"STRICT\"\n{}", whole(statements));
    for using in ["BY VALUE C1 BY REFERENCE C2 C3", "BY VALUE 17 SIZE 2 BY REFERENCE C2 C3"] {
        assert_eq!(shown(lowered(&[&source(&format!("    CALL STD 'CALLSUB' USING {using}"))], &[])), "start\n00017 ab 12345678\n", "{using}");
    }
    let unnamed = source("    CALL 'CALLSUB' USING BY VALUE C1 BY REFERENCE C2 C3");
    refused_at(&[&unnamed], "", "the CALL of CALLSUB does not fit its call prototype: it names no call convention, which PROTOTYPE\"STRICT\" does not take from the prototype, whose convention is 0 (HRCDRHCDIR7K) (COBCH1056, HRLHLHDPF602)", "UCA030");
    assert_eq!(accepted(&[&unnamed], "UCA030"), "start\n00017 ab 12345678\n");
    for (using, text) in [
        ("C1 C2 C3", "C1 is passed BY REFERENCE, but the parameter X1 of its prototype is BY VALUE (COBCH1057, HRLHLHDPF602)"),
        ("BY VALUE C1 C2 BY REFERENCE C3", "C2 is passed BY VALUE, but the parameter X2 of its prototype is BY REFERENCE (COBCH1057, HRLHLHDPF602)"),
        ("BY VALUE C4 BY REFERENCE C2 C3", "C4 is not described as the parameter X1 of its prototype: a numeric parameter needs the same data definition (COBCH1059, HRLHLHDPF602)"),
    ] {
        refused_at(&[&source(&format!("    CALL STD 'CALLSUB' USING {using}"))], "", &format!("the CALL of CALLSUB does not fit its call prototype: {text}"), "UCA030");
    }
    // Without SIZE it has that of the system area, 4 bytes (HRLHLHPDF804).
    refused_at(&[&source("    CALL STD 'CALLSUB' USING BY VALUE 99 BY REFERENCE C2 C3")], "", "the numeric literal 99 is an argument of CALL of CALLSUB for the numeric parameter X1", "UCA035");
    // LITVAL-SIZE gives it another one (HRCDRHCDIR47).
    let two = source("    CALL STD 'CALLSUB' USING BY VALUE 99 BY REFERENCE C2 C3").replacen("$SET ", "$SET LITVAL-SIZE\"2\" ", 1);
    assert_eq!(shown(lowered(&[&two], &[])), "start\n00099 ab 12345678\n");
    unsupported(&[&source("    CALL STD 'PRINTF' USING C6")], "the parameter X7 is DELIMITED, and the page of PROTOTYPE\"STRICT\", with which the attributes of a parameter are not taken from the prototype, does not tell whether the copy is made (HRCDRHCDIR7K)");
}

/// PROTOTYPE"REQUIRED" (HRCDRHCDIR7K): "COBCH1956 Prototype not declared" for a CALL of a literal without a prototype. With INFO and
/// WARNING it is no error; with SEVERE no program is made, and what does not fit is refused at every level too.
#[test]
fn prototype_required_and_severity_hrcdrhcdir7k() {
    let other = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OTHER.\nPROCEDURE DIVISION.\n    DISPLAY 'other'\n    GOBACK.\nEND PROGRAM OTHER.\n";
    let source = |value: &str, statements: &str| format!("$SET PROTOTYPE\"{value}\"\n{}{other}", whole(statements));
    let place = "CALL of OTHER, which has no call prototype in this source, while PROTOTYPE\"REQUIRED\" asks for one (COBCH1956 Prototype not declared, HRCDRHCDIR7K)";
    for value in ["REQUIRED", "REQUIRED ERROR", "STRICT REQUIRED"] {
        let call = source(value, "    CALL 'OTHER'");
        refused_at(&[&call], "", place, "UCA030");
        assert_eq!(accepted(&[&call], "UCA030"), "start\nother\n", "{value}");
    }
    for value in ["REQUIRED INFO", "REQUIRED WARNING", "OPTIONAL SEVERE", "OPTIONAL"] {
        assert_eq!(shown(lowered(&[&source(value, "    CALL 'OTHER'")], &[])), "start\nother\n", "{value}");
    }
    // One with a prototype, and one of a name in an item, which is not checked (HRLHLHPDF804).
    let both = source("REQUIRED SEVERE", "    CALL 'CALLSUB' USING C1 C2 C3\n    MOVE 'OTHER' TO NAM\n    CALL NAM");
    assert_eq!(shown(lowered(&[&both], &[])), "start\n00017 ab 12345678\nother\n");
    let severe = ": with PROTOTYPE\"SEVERE\" that is an error of severity S, with which no program is made (HRCDRHCDIR7K)";
    refused_always(&source("REQUIRED SEVERE", "    CALL 'OTHER'"), &[&format!("{place}{severe}")]);
    let few = "    CALL 'CALLSUB' USING C1 C2";
    let mismatch = "the CALL of CALLSUB does not fit its call prototype: it has 2 arguments, but its prototype has 3 (COBCH1061, HRLHLHDPF602)";
    refused_always(&source("SEVERE", few), &[&format!("{mismatch}{severe}")]);
    // No page tells what the code passes, whatever the severity.
    for value in ["INFO", "WARNING", "ERROR"] {
        refused_at(&[&source(value, few)], "", mismatch, "UCA030");
    }
    // Whether these are errors at all no page tells, so SEVERE does not decide them: they follow their own points.
    let unit = |id: &str, item: &str, body: &str| format!("PROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 999.\nLINKAGE SECTION.\n01 L {item}.\nPROCEDURE DIVISION USING L.\n{body}END PROGRAM {}.\n", id.split(' ').next().unwrap());
    for (item, argument, show, code, expected) in [
        ("PIC A(2)", "C2(1:2)", "    DISPLAY L\n    GOBACK.\n", "UCA034", "start\nab\n"),
        ("PIC X(4) COMP-X", "5", "    MOVE L TO N\n    DISPLAY N\n    GOBACK.\n", "UCA035", "start\n005\n"),
    ] {
        let point = format!("$SET PROTOTYPE\"SEVERE\"\n{}{}{}", unit("PNT IS EXTERNAL", item, ""), caller(&format!("    CALL 'PNT' USING {argument}")), unit("PNT", item, show));
        refused_at(&[&point], "", if code == "UCA034" { "C2(1:2) is an argument of CALL of PNT" } else { "the numeric literal 5 is an argument of CALL of PNT" }, code);
        assert_eq!(accepted(&[&point], code), expected);
    }
}

/// `definition` first, then MAIN with `specifier` in its Repository paragraph and `data` more, and then `programs`.
fn by_header(definition: &str, specifier: &str, data: &str, statements: &str, programs: &str) -> String {
    let main = caller(statements)
        .replacen("CALL-CONVENTION 0 IS STD.\n", &format!("CALL-CONVENTION 0 IS STD.\nREPOSITORY.\n    {specifier}.\n"), 1)
        .replacen("WORKING-STORAGE SECTION.\n", &format!("WORKING-STORAGE SECTION.\n{data}"), 1);
    format!("{definition}{main}{programs}")
}

/// A program prototype with the program-id-paragraph `heading`, and a program PX, which have the same header.
fn prototype_and_program(heading: &str, linkage: &str, header: &str, own: &str, body: &str) -> (String, String) {
    let name = heading.split(' ').next().unwrap();
    let prototype = format!("PROGRAM-ID. {heading}.\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{header}.\nEND PROGRAM {name}.\n");
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. PX.\nDATA DIVISION.\n{own}LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{header}.\n{body}\n    GOBACK.\nEND PROGRAM PX.\n");
    (prototype, program)
}

const N_AND_T: &str = "01 N PIC 9(4) COMP-5.\n01 T PIC XX.";
const USING_N_T: &str = " USING BY VALUE N BY REFERENCE T";
const SHOW_N_T: &str = "    MOVE N TO K9\n    DISPLAY K9 ' ' T\n    MOVE 'zz' TO T";
const K9: &str = "WORKING-STORAGE SECTION.\n01 K9 PIC 9(5).\n";
const T2: &str = "01 T2 PIC XX VALUE 'ab'.\n01 G1.\n  05 G1A PIC X.\n01 NAMEPX PIC X(8) VALUE 'PX'.\n";

/// Format 2 of CALL (HRLHLHPDF804): the name before AS, or without it the program prototype itself (HRLHLHPDFX02), is called by the
/// header which the prototype has. A phrase counts for all the arguments after it; without one an argument is BY VALUE as the
/// parameter is, else BY REFERENCE, a literal BY CONTENT.
#[test]
fn call_as_a_program_prototype_hrlhlhpdf804_hrlhlhpdf206_hrlhlhpdfx02() {
    let shown_by = |heading: &str, specifier: &str, call: &str| {
        let (prototype, program) = prototype_and_program(heading, N_AND_T, USING_N_T, K9, SHOW_N_T);
        shown(lowered(&[&by_header(&prototype, specifier, T2, &format!("    CALL {call}\n    DISPLAY T2"), &program)], &[]))
    };
    for call in ["'PX' AS PX", "NAMEPX AS PX", "PX"] {
        assert_eq!(shown_by("PX IS PROTOTYPE", "PROGRAM PX", &format!("{call} USING C1 T2")), "start\n00017 ab\nzz\n", "{call}");
    }
    for (using, expected) in [
        ("BY VALUE C1 BY REFERENCE T2", "00017 ab\nzz\n"),
        ("9 T2", "00009 ab\nzz\n"),
        ("BY VALUE LENGTH OF C6 BY REFERENCE T2", "00020 ab\nzz\n"),
        ("C1 BY CONTENT T2", "00017 ab\nab\n"),
        ("C1 'cd'", "00017 cd\nab\n"),
        // A group which is long enough, and a part of just the length (HRLHLHPDF620S002, HRLHLHPDF620S004).
        ("C1 C2", "00017 ab\nab\n"),
        ("C1 C6(1:2)", "00017 He\nab\n"),
    ] {
        assert_eq!(shown_by("PX IS PROTOTYPE", "PROGRAM PX", &format!("PX USING {using}")), format!("start\n{expected}"), "{using}");
    }
    // The name for the system is the literal after AS of the prototype.
    for specifier in ["PROGRAM PY", "PROGRAM PY AS 'PX'"] {
        assert_eq!(shown_by("PY AS 'PX' IS PROTOTYPE", specifier, "PY USING C1 T2"), "start\n00017 ab\nzz\n", "{specifier}");
    }
    // A program which comes before in the source does instead of a prototype (HRLHLHPDF206), and the program itself, whose specifier is ignored.
    let start = "IDENTIFICATION DIVISION.\nPROGRAM-ID. STARTER.\nPROCEDURE DIVISION.\n    CALL 'MAIN'\n    STOP RUN.\nEND PROGRAM STARTER.\n";
    let (_, program) = prototype_and_program("PX", N_AND_T, USING_N_T, K9, SHOW_N_T);
    let source = by_header(&format!("{start}{program}"), "PROGRAM PX", T2, "    CALL PX USING 9 T2", "");
    assert_eq!(shown(lowered(&[&source], &[])), "start\n00009 ab\n");
    assert!(lowered(&[&by_header("", "PROGRAM MAIN", "", "    IF K = 99 CALL MAIN END-IF", "")], &[]).is_ok());
}

/// The numbers of arguments and parameters can differ (HRLHLHPDF620S001, HRLHLHPDF804): more arguments are ignored, and more
/// parameters "must not be referenced": the run ends where one is.
#[test]
fn another_number_of_arguments_of_call_as_hrlhlhpdf620s001_hrlhlhpdf804() {
    let linkage = "01 A PIC XX.\n01 B PIC XX.";
    let (prototype, program) = prototype_and_program("PX IS PROTOTYPE", linkage, " USING A B", "", "    DISPLAY 'A ' A\n    IF A = 'zz' DISPLAY 'B ' B END-IF");
    let run = |statements: &str| shown(lowered(&[&by_header(&prototype, "PROGRAM PX", T2, statements, &program)], &[]));
    assert_eq!(run("    CALL PX USING T2\n    DISPLAY 'back'"), "start\nA ab\nback\n");
    assert_eq!(run("    CALL PX\n    DISPLAY 'back'"), "start\nA is used, but the program was called without it");
    assert_eq!(run("    CALL PX USING 'zz'\n    DISPLAY 'back'"), "start\nA zz\nB is used, but the program was called without it");
    // Whatever the arguments are for which there is no parameter.
    for more in ["C6", "K C1 C3", "'more' 9", "BY VALUE C4", "OMITTED"] {
        assert_eq!(run(&format!("    CALL PX USING 'zz' T2 {more}\n    DISPLAY 'back'")), "start\nA zz\nB ab\nback\n", "{more}");
    }
    // Those which have a parameter are still compared with it.
    refused_always(&by_header(&prototype, "PROGRAM PX", T2, "    CALL PX USING C5", &program), &["C5 cannot be passed for the parameter A in a CALL of PX by its header"]);
}

/// What does not conform to the header (HRLHLHPDF620S002 to S008, HRLHLHPDF804) is an error, at every level, and what is not compared
/// or not made is not supported.
#[test]
fn arguments_of_call_as_which_do_not_conform_hrlhlhpdf620s002_hrlhlhpdf804() {
    let source = |linkage: &str, header: &str, using: &str| {
        let (prototype, _) = prototype_and_program("PX IS PROTOTYPE", linkage, header, "", "");
        by_header(&prototype, "PROGRAM PX", T2, &format!("    CALL PX {using}"), "")
    };
    for (using, text) in [
        ("USING C1 OMITTED", "OMITTED cannot be passed for the parameter T in a CALL of PX by its header: OMITTED needs a parameter with OPTIONAL (HRLHLHPDF804)"),
        ("USING BY CONTENT C1 T2", "C1 cannot be passed for the parameter N in a CALL of PX by its header: the parameter is BY VALUE, and the argument is not (HRLHLHPDF804)"),
        ("USING BY VALUE C1 T2", "T2 cannot be passed for the parameter T in a CALL of PX by its header: the argument is BY VALUE, and the parameter is not (HRLHLHPDF804)"),
        ("USING T2 T2", "T2 cannot be passed for the parameter N in a CALL of PX by its header: an item BY VALUE has to be of class numeric, object or pointer (HRLHLHPDF804)"),
        ("USING 'x' T2", "a literal BY VALUE has to be numeric (HRLHLHPDF804)"),
        ("USING C1 BLANKS", "BLANKS cannot be passed for the parameter T in a CALL of PX by its header: BY REFERENCE the two need the same PICTURE, USAGE, SIGN, JUSTIFIED and BLANK clauses"),
        ("USING C1 G1", "G1 cannot be passed for the parameter T in a CALL of PX by its header: it has 1 bytes, fewer than the 2 of the parameter (HRLHLHPDF620S002)"),
        ("USING C1 ADDRESS OF C5", "this format of CALL does not have ADDRESS OF (HRLHLHPDF804)"),
        ("USING BY VALUE 9 SIZE 2 BY REFERENCE T2", "SIZE 2 in a CALL of PX by its header, as this format of CALL does not have it (HRLHLHPDF804)"),
        ("USING C1 T2 RETURNING R", "the CALL of PX has RETURNING R, but the header of its program prototype has no RETURNING (HRLHLHPDF620S006)"),
    ] {
        refused_always(&source(N_AND_T, USING_N_T, using), &[text]);
    }
    for (using, text) in [
        ("USING C4 T2", "C4 for the parameter N in a CALL of PX by its header, as it is not described as the parameter: BY VALUE the rules of COMPUTE and SET count (HRLHLHPDF620S005)"),
        ("USING 1.5 T2", "a number BY VALUE is passed only as an integer for a binary integer"),
        ("USING C1 C6(1:K)", "it is not known before the run whether it is as long as the parameter (HRLHLHPDF620S004)"),
        ("USING C1 VSHORT", "it is not known before the run whether it is at least as long as the parameter (HRLHLHPDF620S002)"),
        ("USING C1 SPACES", "SPACES for the parameter T in a CALL of PX by its header, as what it is described as is not known here"),
        ("USING COPY ARGS.", "COPY among the arguments of a CALL of PX by its header, as the copybook was not read"),
    ] {
        unsupported(&[&source(N_AND_T, USING_N_T, using)], text);
    }
    refused_always(&source("01 T PIC 99.", " USING T", "USING C2"), &["where one of the two is a group, the other has to be a group or an elementary alphanumeric item (HRLHLHPDF620S002)"]);
    for (linkage, header, using, text) in [
        ("01 T PIC XX.", " USING OPTIONAL T", "USING T2", "CALL of PX, as the header of its program prototype has OPTIONAL T, which is not followed yet"),
        ("01 T PIC XX.", " USING T REPEATED", "USING T2", "CALL of PX, as the header of its program prototype has REPEATED"),
        ("01 T PIC XX.", " USING T DELIMITED", "USING T2", "the parameter is DELIMITED"),
        ("01 T PIC X ANY LENGTH.", " USING T", "USING T2", "the parameter has ANY LENGTH"),
        ("01 T.\n  05 TN PIC 9.\n  05 TE PIC X OCCURS 1 TO 3 DEPENDING ON TN.", " USING T", "USING C2", "the parameter has OCCURS DEPENDING ON"),
        ("01 T PIC XX.", " USING NOWHERE", "USING T2", "the description of the parameter is not known"),
        ("01 T PIC XX.", " RETURNING NOWHERE", "RETURNING RX", "RETURNING RX of a CALL of PX by its header, as the description of the item is not known here"),
        ("01 T PIC XX JUSTIFIED.", " USING T", "USING BY CONTENT C2", "the parameter is JUSTIFIED and shorter than the group"),
    ] {
        unsupported(&[&source(linkage, header, using)], text);
    }
}

/// Which prototype or program a program-prototype-name stands for (HRLHLHPDF206): the external repository is not read.
#[test]
fn names_of_call_as_hrlhlhpdf206_hrlhlhpdfx02() {
    let (prototype, program) = prototype_and_program("PX IS PROTOTYPE", N_AND_T, USING_N_T, K9, SHOW_N_T);
    let call = "    CALL 'PX' AS PX USING C1 T2";
    let without = by_header(&prototype, "PROGRAM PZ", T2, call, &program);
    refused_always(&without, &["PX is used as the name of a program prototype, but no program-specifier of the Repository paragraph has it (HRLHLHPDF804, HRLHLHPDF206)"]);
    // The program after MAIN does not count.
    unsupported(&[&by_header("", "PROGRAM PX", T2, call, &program)], "CALL of PX, which no program prototype and no program before this one in the source describes: the external repository, which tells it then (HRLHLHPDF206), is not read");
    unsupported(&[&by_header(&prototype, "PROGRAM PX AS 'OTHER'", T2, call, &program)], "CALL of PX, whose program-specifier has AS OTHER, while the program prototype in the source is PX for the system");
    assert_eq!(shown(lowered(&[&by_header(&format!("{prototype}{prototype}"), "PROGRAM PX", T2, call, &program)], &[])), "start\n00017 ab\n");
    let second = prototype.replace("PIC XX", "PIC X(3)");
    unsupported(&[&by_header(&format!("{prototype}{second}"), "PROGRAM PX", T2, call, "")], "CALL of PX, which more than one program prototype in this source describes, and not all of them in the same way (HRLHLHPDF206)");
}

/// UCA031 counts for a program prototype as for a call prototype: no page tells what becomes of a program which it describes otherwise.
#[test]
fn a_program_other_than_its_program_prototype_is_uca031_hrlhlhdpf602() {
    for (heading, specifier, name) in [("PX IS PROTOTYPE", "PROGRAM PX", "PX"), ("PY AS 'PX' IS PROTOTYPE", "PROGRAM PY", "PY")] {
        let (prototype, program) = prototype_and_program(heading, N_AND_T, USING_N_T, K9, SHOW_N_T);
        let program = program.replace("01 T PIC XX.", "01 T PIC 99.").replace("MOVE 'zz'", "MOVE 1");
        let source = by_header(&prototype, specifier, T2, &format!("    CALL {name} USING C1 T2"), &program);
        refused_at(&[&source], "", "PX is a program of this source and has a program prototype in it, which describes it otherwise: its parameter T is not described as T of the prototype (HRLHLHDPF602)", "UCA031");
        let source = by_header(&prototype, specifier, T2, &format!("    CALL {name} USING C1 '12'"), &program);
        assert_eq!(accepted(&[&source], "UCA031"), "start\n00017 12\n", "{name}");
    }
}

/// BY CONTENT an argument which is not described as the parameter is given to it as by COMPUTE if the parameter is numeric, else as by
/// MOVE (HRLHLHPDF620S005, HRLHLHDPF602).
#[test]
fn arguments_by_content_are_converted_hrlhlhpdf620s005_hrlhlhdpf602() {
    let linkage = "01 P PIC S9(3)V9 COMP-3.\n01 X PIC X(4).\n01 E PIC ZZ9.";
    let own = "WORKING-STORAGE SECTION.\n01 PE PIC -999.9.\n";
    let (prototype, program) = prototype_and_program("PX IS PROTOTYPE", linkage, " USING P X E", own, "    MOVE P TO PE\n    DISPLAY PE '|' X '|' E '|'\n    MOVE 0 TO P\n    MOVE SPACES TO X");
    let source = |using: &str| by_header(&prototype, "PROGRAM PX", T2, &format!("    CALL PX USING {using}\n    DISPLAY K C6"), &program);
    for (using, expected) in [
        ("BY CONTENT K 'ab' 7", " 005.0|ab  |  7|"),
        ("BY CONTENT 12.34 C6 C1", " 012.3|Hell| 17|"),
        ("BY CONTENT -1.5 'abcd' K", "-001.5|abcd|  5|"),
        ("BY CONTENT ZERO C2 LENGTH OF C6", " 000.0|ab  | 20|"),
    ] {
        assert_eq!(shown(lowered(&[&source(using)], &[])), format!("start\n{expected}\n05{:<20}\n", "Hello"), "{using}");
    }
    refused_always(&source("BY CONTENT C5 C6 K"), &["C5 cannot be passed for the parameter P in a CALL of PX by its header: a numeric parameter gets it as by COMPUTE, which needs a number (HRLHLHPDF620S005)"]);
    // What MOVE cannot do is refused before the run, as it is of a MOVE statement.
    let one = |linkage: &str, argument: &str| {
        let (prototype, program) = prototype_and_program("PX IS PROTOTYPE", linkage, " USING P", "", "    DISPLAY P '|'");
        let data = format!("{T2}78 SEVEN VALUE 7.\n01 LETTERS PIC A(5) VALUE 'abcde'.\n01 DEC PIC 9V9 VALUE 1.5.\n");
        by_header(&prototype, "PROGRAM PX", &data, &format!("    CALL PX USING BY CONTENT {argument}"), &program)
    };
    for (linkage, argument, why) in [
        ("01 P PIC A(3).", "7", "7 is numeric, so it cannot be moved to P, which is alphabetic"),
        ("01 P PIC A(3).", "K", "K is numeric, so it cannot be moved to P, which is alphabetic"),
        ("01 P PIC A(3).", "SEVEN", "SEVEN is numeric, so it cannot be moved to P, which is alphabetic"),
        ("01 P PIC ZZ9.", "LETTERS", "LETTERS is alphabetic, so it cannot be moved to P, which is numeric-edited"),
    ] {
        let text = format!("{argument} cannot be passed for the parameter P in a CALL of PX by its header: the parameter gets it as by MOVE, and {why} (HRLHLHPDF620S005)");
        refused_always(&one(linkage, argument), &[&text]);
    }
    assert!(lowered(&[&one("01 P PIC X(3).", "DEC")], &[]).is_err());
    assert_eq!(shown(lowered(&[&one("01 P PIC A(3).", "LETTERS")], &[])), "start\nabc|\n");
    assert_eq!(shown(lowered(&[&one("01 P PIC ZZ9.", "C5")], &[])), "start\n  5|\n");
    let only = |environment: &str, linkage: &str, argument: &str| {
        let (prototype, _) = prototype_and_program("PX IS PROTOTYPE", linkage, " USING P", "", "");
        by_header(&prototype.replacen("DATA DIVISION.", &format!("{environment}DATA DIVISION."), 1), "PROGRAM PX", T2, &format!("    CALL PX USING BY CONTENT {argument}"), "")
    };
    let comma = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    DECIMAL-POINT IS COMMA.\n";
    for (environment, linkage, argument, text) in [
        ("", "01 P POINTER.", "C5", "BY CONTENT a pointer or an index data item gets it as by SET, which is not done yet (HRLHLHPDF620S005)"),
        ("", "01 P OBJECT REFERENCE.", "C5", "BY CONTENT an object reference gets it as by SET, which is not done yet (HRLHLHPDF620S005)"),
        ("", "01 P COMP-1.", "K", "K as an argument of CALL by the header of the program, whose parameter has USAGE"),
        (comma, "01 P PIC ZZ9,9.", "K", "the currency sign or DECIMAL-POINT IS COMMA is not that of this program"),
    ] {
        unsupported(&[&only(environment, linkage, argument)], text);
    }
}

/// CALL ... AS NESTED (HRLHLHPDF804): the header of a program directly contained in this one, or of a common one which it can call. An
/// argument is converted as with a program-specifier (lhpdf602 of Server Express 4.0 SP2, which names NESTED in the general rules).
#[test]
fn call_as_nested_hrlhlhpdf804_lhpdf602() {
    let source = |call: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 99 VALUE 7.\n01 B PIC X(3) VALUE 'abc'.\n01 NAM PIC X(5) VALUE 'INNER'.\nPROCEDURE DIVISION.\n    CALL {call}\n    DISPLAY B\n    STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nLINKAGE SECTION.\n01 N PIC 99.\n01 T PIC X(3).\nPROCEDURE DIVISION USING N T.\n    DISPLAY N ' ' T\n    CALL 'COM' AS NESTED USING T\n    GOBACK.\nEND PROGRAM INNER.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. COM IS COMMON.\nDATA DIVISION.\nLINKAGE SECTION.\n01 T PIC X(3).\nPROCEDURE DIVISION USING T.\n    MOVE 'xyz' TO T\n    GOBACK.\nEND PROGRAM COM.\nEND PROGRAM MAIN.\n"
        )
    };
    assert_eq!(shown(lowered(&[&source("'INNER' AS NESTED USING A B")], &[])), "07 abc\nxyz\n");
    assert_eq!(shown(lowered(&[&source("'INNER' AS NESTED USING 8 B")], &[])), "08 abc\nxyz\n");
    assert_eq!(shown(lowered(&[&source("'INNER' AS NESTED USING A")], &[])), "T is used, but the program was called without it");
    assert_eq!(shown(lowered(&[&source("'INNER' AS NESTED USING A B A")], &[])), "07 abc\nxyz\n");
    refused_always(&source("'NOONE' AS NESTED"), &["NOONE before AS NESTED is neither a program directly contained in MAIN nor a common program which it can call (HRLHLHPDF804)"]);
    refused_always(&source("'INNER' AS NESTED USING A B").replace("COM IS COMMON", "COM"), &["COM before AS NESTED is neither a program directly contained in INNER nor a common program which it can call (HRLHLHPDF804)"]);
    for call in ["NESTED USING A B", "NAM AS NESTED USING A B"] {
        refused_always(&source(call), &["CALL ... AS NESTED needs a literal before AS, the name of a contained or common program (HRLHLHPDF804)"]);
    }
    let class = "CLASS-ID. Counter INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Counter IS CLASS \"counter\"\n    Base IS CLASS \"base\".\nOBJECT.\nMETHOD-ID. \"count\".\nPROCEDURE DIVISION.\n    CALL 'INNER' AS NESTED\n    GOBACK.\nEND METHOD \"count\".\nEND OBJECT.\nEND CLASS Counter.\n";
    refused_always(class, &["CALL ... AS NESTED can only be in a program (HRLHLHPDF804)"]);
}

/// The item after RETURNING of CALL ... AS conforms to that of the header (HRLHLHPDF620S006, HRLHLHPDF620S007, HRLHLHPDF620S008).
#[test]
fn returning_of_call_as_hrlhlhpdf620s006_hrlhlhpdf620s007_hrlhlhpdf620s008() {
    let source = |linkage: &str, body: &str, call: &str| {
        let (prototype, program) = prototype_and_program("PX IS PROTOTYPE", linkage, " RETURNING R1", "", body);
        by_header(&prototype, "PROGRAM PX", T2, call, &program)
    };
    let number = "01 R1 PIC S9(4) COMP-5.";
    assert_eq!(shown(lowered(&[&source(number, "    MOVE 42 TO R1", "    CALL PX RETURNING RS\n    MOVE RS TO K\n    DISPLAY K")], &[])), "start\n42\n");
    // A group and an alphanumeric item of the same size.
    let group = "01 R1.\n  05 RA PIC XX.\n  05 RB PIC XX.";
    assert_eq!(shown(lowered(&[&source(group, "    MOVE 'wxyz' TO R1", "    CALL PX RETURNING RX\n    DISPLAY RX")], &[])), "start\nwxyz\n");
    // Object references as by SET (HRLHLHPDFC03): one of the class of the header, of a superclass, or a universal one.
    let class = |name: &str, parent: &str| {
        let (own, of) = (name.to_lowercase(), parent.to_lowercase());
        format!("CLASS-ID. {name} INHERITS FROM {parent}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {name} IS CLASS \"{own}\"\n    {parent} IS CLASS \"{of}\".\nCLASS-OBJECT.\nEND CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS {name}.\n")
    };
    let classes = [class("Animal", "Base"), class("Dog", "Animal"), class("Cat", "Animal")];
    let names = "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Dog IS CLASS \"dog\"\n    Cat IS CLASS \"cat\".\nDATA DIVISION.";
    let objects = |of_header: &str, of_item: &str, made: &str| {
        let linkage = format!("01 R1 OBJECT REFERENCE{of_header}.");
        let (prototype, program) = prototype_and_program("PX IS PROTOTYPE", &linkage, " RETURNING R1", "", &format!("    INVOKE {made} \"new\" RETURNING R1"));
        let main = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    PROGRAM PX.\n{}\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE{of_item}.\n\
             PROCEDURE DIVISION.\n    CALL PX RETURNING O\n    IF O NOT = NULL DISPLAY 'object' END-IF\n    STOP RUN.\nEND PROGRAM MAIN.\n",
            names.split_once('\n').unwrap().1
        );
        let [prototype, program] = [prototype, program].map(|p| p.replacen("DATA DIVISION.", names, 1));
        [format!("{prototype}{main}"), program]
    };
    for item in [" Dog", " Animal", ""] {
        let [main, program] = objects(" Dog", item, "Dog");
        // The classes in sources of their own, and in the same one.
        assert_eq!(shown(lowered(&[&main, &program, &classes[0], &classes[1], &classes[2]], &[])), "object\n", "{item}");
        assert_eq!(shown(lowered(&[&format!("{main}{program}{}", classes.concat())], &[])), "object\n", "{item}");
    }
    let place = "RETURNING O of the CALL of PX does not conform to R1 after RETURNING in the header of its program prototype (HRLHLHPDF620S007, HRLHLHPDF620S008)";
    for (header, item) in [(" Dog", " Cat"), (" Animal", " Dog"), ("", " Dog")] {
        let [main, program] = objects(header, item, "Dog");
        refused_always(&format!("{main}{program}{}", classes.concat()), &[place]);
    }
    // Where the source does not have the classes, the object is checked when it comes back, as with SET.
    let [main, program] = objects(" Animal", " Dog", "Cat");
    assert_eq!(shown(lowered(&[&main, &program, &classes[0], &classes[1], &classes[2]], &[])).to_uppercase(), "O CANNOT REFER TO AN OBJECT OF CAT, WHICH IS NOT DOG AND DOES NOT INHERIT FROM IT");
    for (linkage, call, text) in [
        (number, "RETURNING R", "RETURNING R of the CALL of PX does not conform to R1 after RETURNING in the header of its program prototype (HRLHLHPDF620S007, HRLHLHPDF620S008)"),
        (group, "RETURNING T2", "RETURNING T2 of the CALL of PX does not conform to R1 after RETURNING in the header of its program prototype"),
        (number, "", "the CALL of PX has no RETURNING, but the header of its program prototype has R1 there (HRLHLHPDF620S006)"),
    ] {
        refused_always(&source(linkage, "", &format!("    CALL PX {call}")), &[text]);
    }
}

/// The examples of docs/using/calls.md, which are the same in the three languages, with their messages and remedies: RETURNING of another
/// class (HRLHLHDPF602), several prototypes (HRLHLHPDF101), a program which differs from its prototype (HRLHLHDPF602), a CALL beside a program prototype,
/// RETURNING of text with 1024 (sjz1742952238557), and CALL ... AS NESTED which does not conform (HRLHLHPDF620S004, HRLHLHPDF620S005).
#[test]
fn examples_of_the_guide_on_calls_hrlhlhdpf602_hrlhlhpdf101_sjz1742952238557_hrlhlhpdf620s004() {
    let blocks = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(str::to_string).collect() };
    let page = include_str!("../../../docs/using/calls.md");
    let all = blocks(page);
    assert_eq!(all, blocks(include_str!("../../../docs/zh/using/calls.md")));
    assert_eq!(all, blocks(include_str!("../../../docs/ja/using/calls.md")));
    // The sources in fixed format, without the columns before the text.
    // LOOKS is in free format, and has its test in `the_guide` of crates/cobaltite-java/tests/looks.rs; so is the one on the letters after
    // AS, DAT-750 of cobaltite-cli.
    let of_page = all.iter().filter_map(|b| b.strip_prefix("cobol\n")).filter(|b| !b.contains("program-id. LOOKS.") && !b.starts_with("IDENTIFICATION"));
    let sources: Vec<String> = of_page.map(|b| b.lines().map(|l| format!("{}\n", l.get(7..).unwrap_or_default())).collect()).collect();
    // The last one is in `address_beside_parameters.rs` of cobaltite-cli.
    // The examples after these are on a program of another dialect ([`RETURN-CODE`](#return-code-of-a-program-of-another-dialect)).
    let [another_class, second, differs, beside, first, nested, with_as, twice, _] = &sources[..9] else { panic!("{} sources", sources.len()) };
    // A program with a name after AS (HRLHLHPDFX02).
    assert_eq!(shown(lowered(&[with_as], &[])), "CALLED\n");
    // A parameter with two arguments: the message comes before anything runs; accepted, the last argument counts; the remedy.
    let of_twice = page.lines().find(|l| l.starts_with("not supported: NAME-IN is more than once")).unwrap().split(" (UCA").next().unwrap();
    refused_at(&[twice], "", of_twice, "UCA066");
    assert_eq!(accepted(&[twice], "UCA066"), "Berta\n");
    let remedy = twice.replacen("USING NAME-IN NAME-IN", "USING NAME-IN NAME-2", 1).replacen("01 NAME-IN PIC X(5).\n", "01 NAME-IN PIC X(5).\n01 NAME-2 PIC X(5).\n", 1);
    assert_eq!(shown(lowered(&[&remedy], &[])), "Anna \n");
    assert_eq!(shown(lowered(&[&twice.replacen("USING FIRST-NAME SECOND-NAME", "USING FIRST-NAME FIRST-NAME", 1)], &[])), "Anna \n");
    // For IBM the last argument counts (Enterprise COBOL 6.4 Language Reference, p. 261).
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(twice);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::Ibm));
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false });
    assert_eq!(shown(programs.map_err(|e| e.into_iter().map(|e| e.text).collect())), "Berta\n");
    // One argument for an item and one which redefines it: the second one has none.
    let redefined = twice.replacen("USING NAME-IN NAME-IN", "USING NAME-IN NAME-2", 1).replacen("01 NAME-IN PIC X(5).\n", "01 NAME-IN PIC X(5).\n01 NAME-2 REDEFINES NAME-IN PIC X(5).\n", 1);
    let redefined = redefined.replacen("USING FIRST-NAME SECOND-NAME", "USING FIRST-NAME", 1);
    assert_eq!(shown(lowered(&[&redefined], &[])), "Anna \n");
    assert_eq!(shown(lowered(&[&redefined.replacen("DISPLAY NAME-IN", "DISPLAY NAME-2", 1)], &[])), "NAME-2 is used, but the program was called without it");
    assert_eq!(shown(lowered(&[&redefined.replacen("USING NAME-IN NAME-2", "USING NAME-IN", 1).replacen("DISPLAY NAME-IN", "DISPLAY NAME-2", 1)], &[])), "Anna \n");
    // Also where control never reaches the CALL.
    refused_at(&[&twice.replacen("    CALL \"GREET\"", "    STOP RUN\n    CALL \"GREET\"", 1)], "", of_twice, "UCA066");
    // The messages, up to the text of the registry. That of a rule file without a rule is tested in `data_cases.rs` of cobaltite-cli.
    let messages: Vec<&str> = all.iter().filter_map(|b| b.strip_prefix('\n')).filter(|b| !b.starts_with("cobaltite ") && !b.starts_with("there is no rule for")).flat_map(str::lines).map(|l| l.split(" (UCA").next().unwrap()).collect();
    let [of_class, of_several, of_program, of_beside, of_text, of_nested, of_level_12, of_level_21, ..] = messages[..] else { panic!("{messages:?}") };

    let getpet = |class: &str| {
        let own = second.replacen(" IS EXTERNAL", "", 1).replace("Dog", class).replace("dog", &class.to_lowercase());
        own.replacen("END PROGRAM", "    SET L TO NULL\n    GOBACK.\nEND PROGRAM", 1)
    };
    let (animal, dog) = (getpet("Animal"), getpet("Dog"));
    refused_at(&[another_class, &animal], "", of_class, "UCA030");
    assert_eq!(accepted(&[another_class, &animal], "UCA030"), "done\n");
    let remedy = another_class.replacen("01 D OBJECT REFERENCE Dog.", "01 D OBJECT REFERENCE Animal.", 1);
    assert_ne!(&remedy, another_class);
    assert_eq!(shown(lowered(&[&remedy, &animal], &[])), "done\n");

    refused_at(&[&format!("{second}{another_class}"), &dog], "", of_several, "UCA032");
    assert_eq!(accepted(&[&format!("{second}{another_class}"), &dog], "UCA032"), "done\n");

    refused_at(&[differs], "", of_program, "UCA031");
    assert_eq!(accepted(&[differs], "UCA031"), "0007\n");
    let remedy = differs.replacen("01 N PIC X(4).", "01 N PIC 9(4).", 1);
    assert_ne!(&remedy, differs);
    assert_eq!(shown(lowered(&[&remedy], &[])), "0007\n");

    // A CALL beside a program prototype (article 27962 of community.rocketsoftware.com), with its remedy, and accepted.
    refused_at(&[beside], "", of_beside, "UCA030");
    assert_eq!(accepted(&[beside], "UCA030"), "abcdefghij\n+0000000007\n");
    let fits = "CALL \"P1\" USING X10 RETURNING RESULTS";
    let remedy = beside.replacen("CALL \"P1\" USING X10 RESULTS RETURNING RESULTS", fits, 1);
    assert!(remedy.contains(fits) && page.contains(&format!("`{fits}`")) && page.contains("shows `abcdefghij` and `+0000000007`"));
    assert_eq!(shown(lowered(&[&remedy], &[])), "abcdefghij\n+0000000007\n");

    // The same message for IS EXTERNAL, with the other kind of prototype.
    let external = differs.replacen("IS PROTOTYPE", "IS EXTERNAL", 1).replacen("REPOSITORY.\n    PROGRAM SHOWNUM.\n", "", 1).replacen("CALL SHOWNUM", "CALL 'SHOWNUM'", 1);
    assert!(page.contains("has a call prototype in it"));
    refused_at(&[&external], "", &of_program.replacen("a program prototype", "a call prototype", 1), "UCA031");

    let (prototype, own) = first.split_once("END PROGRAM GETNAME.\n").unwrap();
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION 1024 IS RMC.\n\
                DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(5).\nPROCEDURE DIVISION.\n    CALL RMC 'GETNAME' RETURNING R\n    DISPLAY R\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    assert_eq!(shown(lowered(&[main, first], &[])), "Hanna\n");
    refused_always(own, &[of_text]);
    let by_directive = format!("$SET DEFAULTCALLS\"1024\"\n{}END PROGRAM GETNAME.\n{own}", prototype.replacen("DIVISION RMC", "DIVISION", 1));
    assert_eq!(shown(lowered(&[main, &by_directive], &[])), "Hanna\n");

    // Those of the version come with a level below 12 and one below 21.
    for (version, source, message) in [("MF:LEVEL-10", nested.clone(), of_level_12), ("MF:VC-2.3-U2", format!("$SET PROTOTYPE\"REQUIRED\"\n{main}"), of_level_21)] {
        let told = |rules: std::sync::Arc<Rules>| {
            let config = ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
            let results = CobolParser::new(config).unwrap().parse_string(&source);
            let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
            cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| ()).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
        };
        let errors = told(Rules::of(Dialect::MicroFocus).with_syntax(version)).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(message)), "{version}: {errors:?}");
        // Not without a version.
        let errors = told(Rules::of(Dialect::MicroFocus).clone()).err().unwrap_or_default();
        assert!(errors.iter().all(|e| !e.contains(message)), "{version}: {errors:?}");
    }

    refused_always(nested, &[of_nested]);
    assert_eq!(shown(lowered(&[&nested.replacen("USING SHORT-NAME", "USING BY CONTENT SHORT-NAME", 1)], &[])), "abc  .\n");
    assert_eq!(shown(lowered(&[&nested.replacen("PIC X(3)", "PIC X(5)", 1)], &[])), "abc  .\n");
}

/// The names of a CALL, a prototype and a program-specifier in a literal with a prefix (HRLHLHCLANU014F001) are the same as without it:
/// `Z"PX"` is PX, before AS NESTED (HRLHLHPDF804), after AS of the Repository paragraph (HRLHLHPDF206) and of PROGRAM-ID
/// (HRLHLHPDFX02), and in a constant.
#[test]
fn names_in_literals_with_a_prefix_hrlhlhpdf804_hrlhlhpdfx02() {
    let (prototype, program) = prototype_and_program("PY AS x'5058' IS PROTOTYPE", N_AND_T, USING_N_T, K9, SHOW_N_T);
    let source = by_header(&prototype, "PROGRAM PY AS z'PX'", T2, "    CALL PY USING C1 T2\n    DISPLAY T2", &program);
    assert_eq!(shown(lowered(&[&source], &[])), "start\n00017 ab\nzz\n");
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 99 VALUE 7.\nPROCEDURE DIVISION.\n    CALL z'INNER' AS NESTED USING A\n    STOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. c'INNER'.\nDATA DIVISION.\nLINKAGE SECTION.\n01 N PIC 99.\nPROCEDURE DIVISION USING N.\n    DISPLAY N\n    GOBACK.\nEND PROGRAM c'INNER'.\nEND PROGRAM MAIN.\n";
    assert_eq!(shown(lowered(&[nested], &[])), "07\n");
    // The prototype tells that C1 is BY VALUE, also for a constant of level 78 and an entry of the prototype with such a name.
    let entry = "PROGRAM-ID. ANY1 IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 N PIC 9(4) COMP-5.\nPROCEDURE DIVISION.\n    ENTRY z'PZ' USING BY VALUE N.\nEND PROGRAM ANY1.\n";
    let callee = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PZ.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K9 PIC 9(5).\nLINKAGE SECTION.\n01 N PIC 9(4) COMP-5.\nPROCEDURE DIVISION USING BY VALUE N.\n    MOVE N TO K9\n    DISPLAY K9\n    GOBACK.\nEND PROGRAM PZ.\n";
    let main = caller("    CALL c'PZ' USING C1\n    CALL KPZ USING C1").replacen("WORKING-STORAGE SECTION.\n", "WORKING-STORAGE SECTION.\n78 KPZ VALUE z'PZ'.\n", 1);
    assert_eq!(shown(lowered(&[&format!("{entry}{main}{callee}")], &[])), "start\n00017\n00017\n");
}
