//! [MF] The call convention 1024, "The first parameter is always the RETURNING item for the CALL" (HHMXCHMIXL19 of Visual
//! COBOL 11.0, rmz1742952253454 of 12.0), by DEFAULTCALLS (HRCDRHCDIR2M) and by a mnemonic name of CALL-CONVENTION
//! (HRLHLHPDF205) in a CALL (HRLHLHPDF804) and a PROCEDURE DIVISION header (HRLHLHDPF602) (ledger T0595). All of it is from
//! the manuals, not compared with a compiler. What compiled programs do is in tests/compile of cobaltite-cli.

use cobaltite_interp::{run, run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

type Lowered = Result<Vec<cobaltite_ir::Program>, Vec<String>>;

/// The programs of `sources`, each a source of its own, with the syntax `syntax` and `levels` of the policy.
fn lowered_at(sources: &[&str], syntax: &str, levels: &[&str]) -> Lowered {
    let config = ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let parser = CobolParser::new(config).unwrap();
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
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

fn lowered(sources: &[&str], levels: &[&str]) -> Lowered {
    lowered_at(sources, "MF", levels)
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

/// A program, with the paragraph SPECIAL-NAMES if `names` is not empty.
fn program(name: &str, names: &str, data: &str, header: &str, procedure: &str) -> String {
    let environment = if names.is_empty() { String::new() } else { format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    {names}.\n") };
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\n{environment}DATA DIVISION.\n{data}\nPROCEDURE DIVISION{header}.\n{procedure}\nEND PROGRAM {name}.\n")
}

const DATA: &str = "WORKING-STORAGE SECTION.\n01 R PIC 9(5) VALUE 11.\n01 A PIC 9(3) VALUE 7.\n01 N PIC 9(3).\n01 NAM PIC X(8) VALUE 'SUB'.\n01 P PROCEDURE-POINTER.";
const LINKAGE: &str = "LINKAGE SECTION.\n01 LR PIC 9(5).\n01 LA PIC 9(3).";
/// Shows both of its parameters and changes them.
const BOTH: &str = "    DISPLAY LR ' ' LA\n    MOVE 22 TO LR\n    ADD 1 TO LA\n    MOVE 9 TO RETURN-CODE\n    GOBACK.";
const AFTER: &str = "\n    MOVE RETURN-CODE TO N\n    DISPLAY R ' ' A ' ' N\n    STOP RUN.";
const RETURNS: &str = " USING LA RETURNING LR";

/// Refused with `place` and the point `code` at the default level and at each level which asks for another value, after
/// `before` was displayed.
#[track_caller]
fn refused_at(sources: &[&str], before: &str, place: &str, code: &str, levels: &[&str]) {
    for level in std::iter::once(None).chain(levels.iter().map(Some)) {
        let given: Vec<&str> = level.into_iter().copied().collect();
        let text = match lowered(sources, &given) {
            Ok(programs) => shown(Ok(programs)),
            Err(errors) => errors.join("\n"),
        };
        assert!(text.starts_with(&format!("{before}{place}")), "{level:?}: {text}");
        assert!(text.contains(&format!("({code} unspecified.calls.")), "{level:?}: {text}");
        match level {
            None => assert!(!text.contains("was asked"), "{text}"),
            Some(l) => assert!(text.contains(&format!("{} was asked", l.rsplit('=').next().unwrap())), "{level:?}: {text}"),
        }
    }
}

/// HHMXCHMIXL19, HRCDRHCDIR2M: with DEFAULTCALLS"1024" the item of RETURNING of the CALL is
/// the first parameter of the program which is called: it finds its value, and what it puts there is there at once. RETURN-CODE
/// is not changed by a CALL with RETURNING (HRLHLHPDF804), and without RETURNING on both sides it is, as always.
#[test]
fn returning_is_the_first_parameter_hhmxchmixl19_hrcdrhcdir2m_rmz1742952253454() {
    let sub = program("SUB", "", LINKAGE, RETURNS, BOTH);
    for clauses in ["USING A RETURNING R", "USING A GIVING R", "RETURNING R USING A"] {
        let main = program("MAIN", "", DATA, "", &format!("    MOVE 3 TO RETURN-CODE\n    CALL 'SUB' {clauses}{AFTER}"));
        assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}{sub}")], &[])), "00011 007\n00022 008 003\n", "{clauses}");
    }
    let plain = program("SUB", "", LINKAGE, " USING LA", "    ADD 1 TO LA\n    MOVE 9 TO RETURN-CODE\n    GOBACK.");
    let main = program("MAIN", "", DATA, "", &format!("    MOVE 3 TO RETURN-CODE\n    CALL 'SUB' USING A{AFTER}"));
    assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}{plain}")], &[])), "00011 008 009\n");
    // A packed item, and no USING. The program can use what comes after the item in its record, as with an argument of USING.
    let data = "WORKING-STORAGE SECTION.\n01 G.\n  05 G1 PIC 9(3) VALUE 12.\n  05 G2 PIC 9(3) VALUE 345.\n01 K PIC S9(5) COMP-3 VALUE 1.";
    let main = program("MAIN", "", data, "", "    CALL 'SUBG' RETURNING G1\n    DISPLAY G\n    CALL 'SUBK' RETURNING K\n    IF K = 77 DISPLAY 'K' END-IF\n    STOP RUN.");
    let long = program("SUBG", "", "LINKAGE SECTION.\n01 LG PIC 9(6).", " RETURNING LG", "    DISPLAY LG\n    MOVE 678901 TO LG\n    GOBACK.");
    let packed = program("SUBK", "", "LINKAGE SECTION.\n01 LK PIC S9(5) COMP-3.", " RETURNING LK", "    MOVE 77 TO LK\n    GOBACK.");
    assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}{long}{packed}")], &[])), "012345\n678901\nK\n");
}

/// HRLHLHPDF205, HRLHLHPDF804, HRLHLHDPF602: a mnemonic name of CALL-CONVENTION in the CALL and in the header, which counts
/// for the programs in the program too, before DEFAULTCALLS; DEFAULTCALLS without a value is the convention of the header
/// (HRCDRHCDIR2M). With a named 0 the CALL is the standard one under DEFAULTCALLS"1024".
#[test]
fn mnemonic_names_of_call_convention_hrlhlhpdf205_hrlhlhdpf602() {
    let names = "CALL-CONVENTION 1024 IS RMCALL\n    CALL-CONVENTION 0 STD";
    let named = |set: &str, call: &str, header: &str| {
        let main = program("MAIN", names, DATA, "", &format!("    MOVE 3 TO RETURN-CODE\n    CALL {call}'SUB' USING A RETURNING R{AFTER}"));
        shown(lowered(&[&format!("{set}{main}{}", program("SUB", names, LINKAGE, &format!("{header}{RETURNS}"), BOTH))], &[]))
    };
    let expected = "00011 007\n00022 008 003\n";
    assert_eq!(named("", "RMCALL ", " RMCALL"), expected);
    assert_eq!(named("$SET DEFAULTCALLS\"1024\"\n", "", " RMCALL"), expected);
    assert_eq!(named("$SET DEFAULTCALLS\"1024\"\n", "rmcall ", ""), expected);
    // The program in the other one takes the names of that; it can have RETURNING, whose item is a parameter.
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nLINKAGE SECTION.\n01 LR PIC 9(5).\nPROCEDURE DIVISION RMCALL RETURNING LR.\n    MOVE 33 TO LR\n    GOBACK.\nEND PROGRAM INNER.";
    let outer = program("MAIN", names, DATA, "", &format!("    CALL RMCALL 'INNER' RETURNING R\n    DISPLAY R\n    STOP RUN.\n{inner}"));
    assert_eq!(shown(lowered(&[&outer], &[])), "00033\n");
    // DEFAULTCALLS alone: the CALL in MID has the convention of the header of MID.
    let main = program("MAIN", names, DATA, "", &format!("    CALL RMCALL 'MID' USING A RETURNING R\n    MOVE 3 TO RETURN-CODE{AFTER}"));
    let mid = program("MID", names, LINKAGE, &format!(" RMCALL{RETURNS}"), "    CALL 'SUB' USING LA RETURNING LR\n    GOBACK.");
    let sub = program("SUB", names, LINKAGE, &format!(" RMCALL{RETURNS}"), BOTH);
    assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\n{main}{mid}{sub}")], &[])), expected);
    // The standard convention under DEFAULTCALLS"1024": a number comes back through the system area, or by the header.
    let data = "WORKING-STORAGE SECTION.\n01 R PIC S9(9) COMP-5 VALUE 1.\n01 N PIC 9(3).";
    let main = program("MAIN", names, data, "", "    CALL STD 'SUB' RETURNING R\n    MOVE R TO N\n    DISPLAY N\n    STOP RUN.");
    let sub = program("SUB", names, "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " STD RETURNING L", "    MOVE 42 TO L\n    GOBACK.");
    assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}{sub}")], &[])), "042\n");
}

/// The same for a CALL of a name in an item, of a procedure pointer and of an entry point (HRLHLHPDF902, whose ENTRY here
/// has neither USING nor RETURNING).
#[test]
fn calls_by_name_pointer_and_entry_with_1024_hrlhlhpdf804_hrlhlhpdf902() {
    let sub = program("SUB", "", LINKAGE, RETURNS, BOTH);
    for call in ["CALL NAM", "SET P TO ENTRY 'SUB'\n    CALL P"] {
        let main = program("MAIN", "", DATA, "", &format!("    MOVE 3 TO RETURN-CODE\n    {call} USING A RETURNING R{AFTER}"));
        assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}{sub}")], &[])), "00011 007\n00022 008 003\n", "{call}");
    }
    let main = |second: &str| program("MAIN", "", DATA, "", &format!("    CALL 'SUB' RETURNING R\n    DISPLAY R\n    MOVE 'SECOND' TO NAM\n    CALL {second}\n    STOP RUN."));
    let sub = program("SUB", "", "LINKAGE SECTION.\n01 LR PIC 9(5).", " RETURNING LR", "    MOVE 44 TO LR\n    GOBACK.\n    ENTRY 'SECOND'\n    DISPLAY 'entry'\n    GOBACK.");
    for second in ["'SECOND'", "NAM"] {
        assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{}{sub}", main(second))], &[])), "00044\nentry\n", "{second}");
    }
    let place = "not supported: SUB is called with the call convention 1024, by which the first parameter is always the item of RETURNING (HHMXCHMIXL19): the CALL has R after RETURNING, but the PROCEDURE DIVISION which it calls has no RETURNING";
    refused_at(&[&format!("$SET DEFAULTCALLS\"1024\"\n{}{sub}", main("'SECOND' RETURNING R"))], "", place, "UCA018", &["measured"]);
    refused_at(&[&format!("$SET DEFAULTCALLS\"1024\"\n{}{sub}", main("NAM RETURNING R"))], "00044\n", place, "UCA018", &["UCA018=measured"]);
}

/// UCA018: RETURNING in only one of the CALL and the header, with 1024 (HHMXCHMIXL19, HRLHLHPDF804). A CALL by a literal is
/// refused before anything is shown, one of a name in an item where it is executed. `unguaranteed` does as RM/COBOL, with a
/// warning: the item of the CALL keeps its value, and that of the header is omitted; RETURN-CODE is
/// changed where the CALL has no RETURNING.
#[test]
fn returning_in_one_program_only_uca018_hhmxchmixl19() {
    let without = program("SUB", "", LINKAGE, " USING LA", "    DISPLAY 'SUB ' LA\n    MOVE 9 TO RETURN-CODE\n    GOBACK.");
    let with = program("SUB", "", LINKAGE, RETURNS, "    IF LR IS OMITTED DISPLAY 'none ' LA END-IF\n    MOVE 9 TO RETURN-CODE\n    GOBACK.");
    let called = "not supported: SUB is called with the call convention 1024, by which the first parameter is always the item of RETURNING (HHMXCHMIXL19): ";
    let cases = [
        ("RETURNING R", &without, "the CALL has R after RETURNING, but the PROCEDURE DIVISION which it calls has no RETURNING", "SUB 007\n00011 007 003\n"),
        ("", &with, "its PROCEDURE DIVISION has RETURNING, but the CALL has none", "none 007\n00011 007 009\n"),
    ];
    for (returning, sub, what, accepted) in cases {
        for (name, before) in [("'SUB'", ""), ("NAM", "start\n")] {
            let main = program("MAIN", "", DATA, "", &format!("    DISPLAY 'start'\n    MOVE 3 TO RETURN-CODE\n    CALL {name} USING A {returning}{AFTER}"));
            let source = format!("$SET DEFAULTCALLS\"1024\"\n{main}{sub}");
            refused_at(&[&source], before, &format!("{called}{what}"), "UCA018", &["measured"]);
            assert_eq!(shown(lowered(&[&source], &["UCA018=unguaranteed"])), format!("start\n{accepted}"), "{name} {returning}");
            let reached: Vec<(String, u64)> = cobaltite_interp::reached().reached.into_iter().map(|r| (r.notice.code, r.count)).collect();
            assert_eq!(reached, [("UCA018".to_string(), 1)], "{name} {returning}");
        }
    }
}

/// An object which comes back into a reference for a class (OBJECT REFERENCE, HRLHLHPDF620S008) with the call convention 1024 is
/// checked where the first argument is (HHMXCHMIXL19), also if the program changed the subscript of the item: to another
/// occurrence, or out of the table. With UCA018 accepted the program does not get the item: its own object is checked, where
/// the item was at the CALL.
#[test]
fn returned_object_is_checked_in_the_first_argument_hhmxchmixl19_hrlhlhpdf620s008() {
    let class = |name: &str, parent: &str| {
        let (own, of) = (name.to_lowercase(), parent.to_lowercase());
        format!("CLASS-ID. {name} INHERITS FROM {parent}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {name} IS CLASS \"{own}\"\n    {parent} IS CLASS \"{of}\".\nCLASS-OBJECT.\nEND CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS {name}.\n")
    };
    let (animal, dog) = (class("Animal", "Base"), class("Dog", "Animal"));
    let convention = "CALL-CONVENTION 1024 IS RMCALL";
    let names = format!("{convention}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Dog IS CLASS \"dog\"");
    let data = "WORKING-STORAGE SECTION.\n01 X OBJECT REFERENCE.\n01 G.\n  05 TAB OCCURS 3.\n    10 T OBJECT REFERENCE Dog.\n01 I PIC 9(4) VALUE 2.\n01 NAM PIC X(4) VALUE 'SUB'.";
    let linkage = "LINKAGE SECTION.\n01 N PIC 9(4).\n01 O OBJECT REFERENCE.\n01 L OBJECT REFERENCE.";
    let run = |class: &str, name: &str, header: &str, body: &str, levels: &[&str]| {
        let statements = format!("    INVOKE {class} \"new\" RETURNING X\n    CALL RMCALL {name} USING I X RETURNING T(I)\n    DISPLAY I\n    IF T(1) = NULL AND T(2) = X DISPLAY 'second' END-IF\n    IF T(2) = NULL DISPLAY 'kept' END-IF\n    STOP RUN.");
        let main = program("MAIN", &names, data, "", &statements);
        let sub = program("SUB", convention, linkage, header, body);
        shown(lowered(&[&main, &sub, &animal, &dog], levels))
    };
    for name in ["'SUB'", "NAM"] {
        for next in [1, 0, 4] {
            let body = format!("    SET L TO O\n    MOVE {next} TO N\n    GOBACK.");
            assert_eq!(run("Dog", name, " RMCALL USING N O RETURNING L", &body, &[]), format!("000{next}\nsecond\n"), "{name} {next}");
            let wrong = run("Animal", name, " RMCALL USING N O RETURNING L", &body, &[]).to_uppercase();
            assert_eq!(wrong, "T CANNOT REFER TO AN OBJECT OF ANIMAL, WHICH IS NOT DOG AND DOES NOT INHERIT FROM IT", "{name} {next}");
            let without = format!("    MOVE {next} TO N\n    GOBACK.");
            assert_eq!(run("Animal", name, " RMCALL USING N O", &without, &["UCA018=unguaranteed"]), format!("000{next}\nkept\n"), "{name} {next}");
        }
    }
}

/// UCA019: a CALL with another convention than that of the program which it calls, by which "the COBOL system may become
/// corrupt" (HRLHLHPDF804, HRLHLHDPF602): refused at every level, also where neither has RETURNING.
#[test]
fn other_convention_in_the_called_program_uca019_hrlhlhpdf804_hrlhlhdpf602() {
    let names = "CALL-CONVENTION 1024 IS RMCALL";
    let text = |called: u32, by: u32| format!("not supported: SUB has the call convention {called}, but is called with {by}, by which the COBOL system may become corrupt (HRLHLHPDF804, HRLHLHDPF602)");
    for returning in ["", " RETURNING R"] {
        for (name, before) in [("'SUB'", ""), ("NAM", "start\n")] {
            for (call, header, expected) in [("RMCALL ", "", text(0, 1024)), ("", " RMCALL", text(1024, 0))] {
                let main = program("MAIN", names, DATA, "", &format!("    DISPLAY 'start'\n    CALL {call}{name} USING A{returning}\n    STOP RUN."));
                let uses = if returning.is_empty() { " USING LA" } else { RETURNS };
                let sub = program("SUB", names, LINKAGE, &format!("{header}{uses}"), "    GOBACK.");
                refused_at(&[&main, &sub], before, &expected, "UCA019", &["unguaranteed", "UCA019=measured"]);
            }
        }
    }
}

/// UCA020: RETURNING ADDRESS OF takes an address from the system area (HRLHLHPDF804), which 1024 does not use.
#[test]
fn returning_address_of_with_1024_uca020_hrlhlhpdf804() {
    let data = "WORKING-STORAGE SECTION.\n01 W PIC X.\nLINKAGE SECTION.\n01 L PIC X.";
    let main = program("MAIN", "", data, "", "    DISPLAY 'start'\n    CALL 'SUB' GIVING ADDRESS OF L\n    STOP RUN.");
    let sub = program("SUB", "", data, "", "    GOBACK GIVING ADDRESS OF W.");
    let place = "not supported: GIVING ADDRESS OF L with the call convention 1024, by which its item is the first parameter (HHMXCHMIXL19), as an address comes back in the system area (HRLHLHPDF804)";
    refused_at(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}{sub}")], "", place, "UCA020", &["measured", "UCA020=unguaranteed"]);
}

/// UCA021: the routines of the run-time system, whose convention no page tells but for those which 12.0 names
/// (iik1742952253329): refused before the run where the CALL has a literal, else where it is executed; with a named 0 they are called.
/// Only for a routine of the library the message names that way (MLT-068): SQLADR and the others need more than the convention.
#[test]
fn routines_of_the_run_time_system_with_1024_uca021_iik1742952253329() {
    for routine in ["SQLADR", "SQLGLM", "CBLTDLI", "AIBTDLI", "MQCONN", "CBLDCRPC", "MFU_ASSERT_FAIL", "CBL_TOUPPER", "CBL_XOR"] {
        let way_out = if routine.starts_with("CBL_") {
            format!("; with CALL-CONVENTION 0 IS STD in SPECIAL-NAMES, CALL STD \"{routine}\" calls it by the standard call convention")
        } else {
            String::new()
        };
        let place = format!("not supported: CALL \"{routine}\", a routine of the run-time system, with the call convention 1024 (HHMXCHMIXL19){way_out} (UCA021 ");
        let main = program("MAIN", "", DATA, "", &format!("    DISPLAY 'start'\n    CALL '{routine}' USING R A\n    STOP RUN."));
        refused_at(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}")], "", &place, "UCA021", &["unguaranteed"]);
        let data = DATA.replace("X(8) VALUE 'SUB'", &format!("X(16) VALUE '{routine}'"));
        let main = program("MAIN", "", &data, "", "    DISPLAY 'start'\n    CALL NAM USING R A\n    STOP RUN.");
        refused_at(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}")], "start\n", &place, "UCA021", &["UCA021=measured"]);
    }
    let data = "WORKING-STORAGE SECTION.\n01 F PIC 99 COMP-X VALUE 1.\n01 G.\n  05 G1 PIC X(4).";
    let main = program("MAIN", "", data, "", "    DISPLAY 'start'\n    CALL X\"AF\" USING F G\n    STOP RUN.");
    refused_at(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}")], "", "not supported: CALL X\"AF\", a routine of the run-time system, with the call convention 1024 (HHMXCHMIXL19) (UCA021 ", "UCA021", &["unguaranteed"]);
    let named = program("MAIN", "CALL-CONVENTION 0 IS STD", data, "", "    CALL STD X\"AF\" USING F G\n    STOP RUN.");
    assert!(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{named}")], &[]).is_ok());
    // A name which is none of them is no program, as with the standard convention.
    let main = program("MAIN", "", DATA, "", "    CALL 'NOSUCH' USING R ON EXCEPTION DISPLAY 'no' END-CALL\n    STOP RUN.");
    assert_eq!(shown(lowered(&[&format!("$SET DEFAULTCALLS\"1024\"\n{main}")], &[])), "no\n");
}

/// UCA040: CALL X"AF" has USING only (HRCLRHCALL6W), and "It is an error to specify the GIVING phrase for a called program that
/// does not return a value" (HRLHLHPDF804): with an item after RETURNING it is refused before the run. `unguaranteed` accepts
/// it, and OMITTED names no item. The families of routines with a run are in dli.rs and sql/cases.rs, and
/// in tests/unit_test.rs, opentp1.rs, mq_mode.rs and compile.rs of cobaltite-cli.
#[test]
fn returning_of_x_af_uca040_hrclrhcall6w_hrlhlhpdf804() {
    let data = "WORKING-STORAGE SECTION.\n01 F PIC 99 COMP-X VALUE 1.\n01 G.\n  05 G1 PIC X(4).\n01 R PIC 9(4) VALUE 7.";
    let main = |phrase: &str| program("MAIN", "", data, "", &format!("    DISPLAY 'start'\n    CALL X\"AF\" USING F G {phrase}\n    STOP RUN."));
    let place = "not supported: R after RETURNING of CALL X\"AF\", a routine of the run-time system, which gives no value back (HRCLRHCALL6W)";
    for phrase in ["RETURNING R", "GIVING R"] {
        refused_at(&[&main(phrase)], "", place, "UCA040", &["measured", "UCA040=measured"]);
        assert!(lowered(&[&main(phrase)], &["UCA040=unguaranteed"]).is_ok(), "{phrase}");
    }
    for phrase in ["", "RETURNING OMITTED"] {
        assert!(lowered(&[&main(phrase)], &[]).is_ok(), "{phrase}");
    }
}

/// UCA021: INVOKE with RETURNING, a method with RETURNING in its header (HRLHLHPDF90D), and a program for CICS with
/// RETURNING, which the run-time system calls. Without RETURNING they are as with the standard convention.
#[test]
fn methods_and_cics_with_1024_uca021_hrlhlhpdf90d() {
    let set = "$SET DEFAULTCALLS\"1024\"\n";
    let client = "PROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"greeter\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    DISPLAY 'start'\n    INVOKE Greeter \"new\" RETURNING G\n    STOP RUN.\n";
    refused_at(&[&format!("{set}{client}")], "", "not supported: INVOKE with RETURNING with the call convention 1024 (HHMXCHMIXL19) (UCA021 ", "UCA021", &["unguaranteed"]);
    let class = "CLASS-ID. Greeter INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"greeter\"\n    Base IS CLASS \"base\".\nCLASS-OBJECT.\nEND CLASS-OBJECT.\nOBJECT.\nMETHOD-ID. \"m\".\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION RETURNING L.\n    MOVE 'x' TO L\n    EXIT METHOD.\nEND METHOD \"m\".\nEND OBJECT.\nEND CLASS Greeter.\n";
    assert!(lowered(&[class], &[]).is_ok(), "{:?}", lowered(&[class], &[]).map(|_| ()));
    refused_at(&[&format!("{set}{class}")], "", "not supported: RETURNING in the header of a method with the call convention 1024 (HHMXCHMIXL19) (UCA021 ", "UCA021", &["unguaranteed"]);
    let cics = |header: &str| program("MAIN", "", "LINKAGE SECTION.\n01 LR PIC 9(5).", header, "    EXEC CICS RETURN END-EXEC.");
    refused_at(&[&format!("{set}{}", cics(" RETURNING LR"))], "", "not supported: RETURNING in the header of a program for CICS with the call convention 1024 (HHMXCHMIXL19) (UCA021 ", "UCA021", &["UCA021=unguaranteed"]);
    assert!(lowered(&[&format!("{set}{}", cics(""))], &[]).is_ok());
}

/// UCA021: "invoke" of an entryCallback calls a program (clentr08), without a CALL which names a convention: one with
/// RETURNING and 1024 is refused where it is called.
#[test]
fn entry_callback_of_a_program_with_1024_uca021_clentr08() {
    let client = "PROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    entryCallback IS CLASS \"entrycll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E OBJECT REFERENCE.\n01 G OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    INVOKE entryCallback \"new\" USING \"show\" RETURNING E\n    DISPLAY 'start'\n    INVOKE E \"invoke\" USING G\n    STOP RUN.\n";
    let show = |header: &str| program("show", "", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", header, "    DISPLAY 'show'\n    GOBACK.");
    assert_eq!(shown(lowered(&[client, &show(" USING L")], &[])), "start\nshow\n");
    let with = format!("$SET DEFAULTCALLS\"1024\"\n{}", show(" RETURNING L"));
    let place = "not supported: \"invoke\" of an entryCallback calls SHOW, which has RETURNING in its header and the call convention 1024 (HHMXCHMIXL19)";
    refused_at(&[client, &with], "start\n", place, "UCA021", &["unguaranteed"]);
}

/// A program which is only described, such as one in C, gets the item of RETURNING of any type with 1024, and RETURN-CODE is
/// not changed (HRLHLHPDF804, sjz1742952238557); with the standard convention too, up to the size of the system area (UCA022).
#[test]
fn described_programs_give_items_of_any_type_with_1024_sjz1742952238557() {
    let data = DATA.replace("01 R PIC 9(5) VALUE 11", "01 R PIC X(5) VALUE 'first'");
    // Without a platform the size of the system area is told by the directive (HRCDRHCDIR92).
    let main = format!("$SET NOP64\n{}", program("MAIN", "", &data, "", &format!("    MOVE 3 TO RETURN-CODE\n    CALL 'CPART' USING A RETURNING R{AFTER}")));
    let described = |source: &str, value: &str| {
        let toml = format!("format = 1\n[[calls]]\nprogram = \"CPART\"\nreturning = \"{value}\"\n");
        let programs = lowered(&[source], &[]).unwrap();
        let mut d = Described::recording(cobaltite_interp::description::Description::parse(&toml, "in.toml", std::path::Path::new("")).unwrap());
        let mut out = Vec::new();
        let now = || panic!("the time of the computer is not asked for");
        let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
        match run_in(&programs, world) {
            Err(Failure::Program { text, .. } | Failure::Input(text)) => out.extend(text.bytes()),
            other => other.map(|_| ()).unwrap(),
        }
        String::from_utf8(out).unwrap()
    };
    assert_eq!(described(&format!("$SET DEFAULTCALLS\"1024\"\n{main}"), "other"), "other 007 003\n");
    refused_at(&[&main], "", BEYOND, "UCA022", &["unguaranteed", "UCA022=measured"]);
    assert_eq!(described(&main.replace("01 R PIC X(5) VALUE 'first'", "01 R PIC X(4) VALUE 'old'"), "text"), "text 007 003\n");
    // An object reference (HRLHLHPDF620S008) cannot get a text, which would be the number of an object.
    let object = main.replace("01 R PIC X(5) VALUE 'first'", "01 R OBJECT REFERENCE");
    let object = object.replace("DISPLAY R ' ' A", "DISPLAY A");
    assert_eq!(described(&object, "text"), "in the description of the input, R is an object reference, and cannot get a value");
}

/// The refusal of `R PIC X(5)` with the standard convention and addresses of 4 bytes, the point UCA022.
const BEYOND: &str = "not supported: R after RETURNING, which is not a number and has 5 bytes, more than the 4 of the system area in which it comes back (HRLHLHPDF804, HRLHLHDPF602)";

/// With the standard convention an item which is not a number after RETURNING or GIVING of the CALL gets the one of the
/// header of the same description (HRLHLHPDF620S008; a group and alphanumeric characters of the same size,
/// HRLHLHPDF620S007), as the bytes it has: HRLHLHPDF804 has no rule for its class, against the page on moving from RM/COBOL
/// (sjz1742952238557). RETURN-CODE stays (HRLHLHPDF804).
#[test]
fn nonnumeric_items_with_the_standard_convention_hrlhlhpdf804_hrlhlhpdf620s007_hrlhlhpdf620s008() {
    let data = |item: &str| format!("WORKING-STORAGE SECTION.\n01 R {item}.\n01 NAM PIC X(8) VALUE 'SUB'.\n01 N PIC 9(3).");
    let main = |item: &str, call: &str| program("MAIN", "", &data(item), "", &format!("    MOVE 3 TO RETURN-CODE\n    CALL {call} R\n    MOVE RETURN-CODE TO N\n    DISPLAY '[' R '] ' N\n    STOP RUN."));
    let sub = |item: &str, set: &str| program("SUB", "", &format!("LINKAGE SECTION.\n01 LR {item}."), " RETURNING LR", &format!("    MOVE 9 TO RETURN-CODE\n    {set}\n    GOBACK."));
    let group = ".\n  05 G1 PIC X.\n  05 G2 PIC X(3)";
    for call in ["'SUB' RETURNING", "'SUB' GIVING INTO", "NAM RETURNING"] {
        for (to, from, set, expected) in [
            ("PIC X(4)", "PIC X(4)", "MOVE 'ab' TO LR", "[ab  ] 003\n"),
            ("PIC X(2)", "PIC X(2)", "MOVE 'xy' TO LR", "[xy] 003\n"),
            (group, "PIC X(4)", "MOVE 'abcd' TO LR", "[abcd] 003\n"),
            ("PIC X(4)", group, "MOVE 'abcd' TO LR", "[abcd] 003\n"),
            // An edited item is not edited again.
            ("PIC X/XX", "PIC X/XX", "MOVE 'abc' TO LR", "[a/bc] 003\n"),
            ("PIC -9.9", "PIC -9.9", "MOVE -1.5 TO LR", "[-1.5] 003\n"),
        ] {
            assert_eq!(shown(lowered(&[&main(to, call), &sub(from, set)], &[])), expected, "{call} {to} {from}");
        }
        for (to, from) in [("PIC X(3)", "PIC X(4)"), ("PIC X(4) JUST", "PIC X(4)"), ("PIC X(4)", "PIC 9(4)"), ("PIC X(4)", "PIC X/XX")] {
            let text = shown(lowered(&[&main(to, call), &sub(from, "CONTINUE")], &[]));
            assert_eq!(text, "SUB gives back LR, which is not described as R", "{call} {to} {from}");
        }
    }
    // Without RETURNING in the header the item has to have the size of the system area.
    let none = program("SUB", "", "WORKING-STORAGE SECTION.\n01 K PIC X(4) VALUE 'wxyz'.", "", "    GOBACK GIVING K.");
    assert_eq!(shown(lowered(&[&main("PIC X(4)", "NAM GIVING"), &none], &[])), "[wxyz] 003\n");
    assert_eq!(shown(lowered(&[&main(group, "'SUB' GIVING"), &none], &[])), "[wxyz] 003\n");
    assert_eq!(shown(lowered(&[&main("PIC X(3)", "'SUB' GIVING"), &none], &[])), "SUB gives back 4 bytes, but R after RETURNING has 3");
    let varying = ".\n  05 G1 PIC 9.\n  05 G2 PIC X OCCURS 1 TO 3 DEPENDING ON N";
    // "For an operand that is described as a variable-occurrence data item, the maximum length is used" (HRLHLHPDF620S007),
    // whatever N has, here nothing before the CALL.
    for call in ["'SUB' GIVING", "NAM GIVING"] {
        assert_eq!(shown(lowered(&[&main(varying, call), &none], &[])), "[wxyz] 003\n", "{call}");
        assert_eq!(shown(lowered(&[&main(varying, call), &sub("PIC X(4)", "MOVE 'abcd' TO LR")], &[])), "[abcd] 003\n", "{call}");
    }
    // Also where the OCCURS DEPENDING ON moves what comes after it in the item.
    let moved = ".\n  05 G2 PIC X OCCURS 1 TO 3 DEPENDING ON N.\n  05 G3 PIC X";
    assert_eq!(shown(lowered(&[&format!("$SET ODOSLIDE\n{}", main(moved, "'SUB' GIVING")), &none], &[])), "[wxyz] 003\n");
}

/// "In COBOL, the storage for the returning item is allocated in the activating source unit" (HRLHLHDPF602), and references
/// to an item of the Linkage Section are to the location used in the activating element (HRLHLHPDF307): a program which does
/// not set its item of RETURNING finds the value of the one of the CALL, and leaves it as it is, for each class of item.
#[test]
fn the_item_of_returning_is_that_of_the_call_hrlhlhdpf602_hrlhlhpdf307() {
    for (item, value) in [
        ("PIC X(4)", "'old'"),
        ("PIC X(2) JUST", "'ab'"),
        (".\n  05 FILLER PIC X(3)", "'abc'"),
        ("PIC 9(5)", "11"),
        ("PIC S9(3)V99", "-1.25"),
        ("PIC S9(5) COMP-3", "-77"),
        ("PIC S9(4) COMP", "-12"),
        ("PIC S9(9) COMP-5", "123456"),
        ("COMP-2", "0.5"),
        ("PIC X/XX", "'a/bc'"),
    ] {
        for call in ["'SUB' RETURNING", "NAM GIVING"] {
            let data = format!("WORKING-STORAGE SECTION.\n01 R {item}.\n01 NAM PIC X(8) VALUE 'SUB'.");
            let from = if item.contains('/') { "'abc'" } else { value };
            let main = program("MAIN", "", &data, "", &format!("    MOVE {from} TO R\n    CALL {call} R\n    IF R = {value} DISPLAY 'kept' ELSE DISPLAY 'changed' END-IF\n    STOP RUN."));
            let sub = program("SUB", "", &format!("LINKAGE SECTION.\n01 LR {item}."), " RETURNING LR", &format!("    IF LR = {value} DISPLAY 'seen' ELSE DISPLAY 'other' END-IF\n    GOBACK."));
            // How COMP-2 takes part in a comparison is the point UAR001; the value here is exact in it.
            assert_eq!(shown(lowered(&[&main, &sub], &["UAR001=unguaranteed"])), "seen\nkept\n", "{item} {call}");
        }
    }
    // Bytes which are no number stay as they are too.
    let data = "WORKING-STORAGE SECTION.\n01 X PIC X(3) VALUE 'a b'.\n01 R REDEFINES X PIC 9(3).";
    let main = program("MAIN", "", data, "", "    CALL 'SUB' RETURNING R\n    DISPLAY '[' X ']'\n    STOP RUN.");
    let sub = program("SUB", "", "LINKAGE SECTION.\n01 LR PIC 9(3).", " RETURNING LR", "    GOBACK.");
    assert_eq!(shown(lowered(&[&main, &sub], &[])), "[a b]\n");
}

/// HRLHLHDPF602, HRLHLHPDF307: a program which reads the item before it sets it, called twice; with an argument of USING left
/// out; where the item is one of USING of the CALL too; and in a table, whose occurrence is found before the program runs.
#[test]
fn the_item_of_returning_is_read_and_shared_hrlhlhdpf602_hrlhlhpdf307() {
    let sub = program("SUB", "", LINKAGE, RETURNS, "    IF LA IS OMITTED DISPLAY 'none' END-IF\n    ADD 1 TO LR\n    DISPLAY LR\n    GOBACK.");
    let main = program("MAIN", "", DATA, "", "    CALL 'SUB' USING A RETURNING R\n    CALL NAM RETURNING R\n    DISPLAY R\n    STOP RUN.");
    assert_eq!(shown(lowered(&[&main, &sub], &[])), "00012\nnone\n00013\n00013\n");
    let text = program("SUB", "", "LINKAGE SECTION.\n01 LR.\n  05 L1 PIC X.\n  05 L2 PIC X(3).", " RETURNING LR", "    DISPLAY LR\n    MOVE L1 TO L2\n    GOBACK.");
    let main = program("MAIN", "", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'wxyz'.", "", "    CALL 'SUB' RETURNING R\n    CALL 'SUB' RETURNING R\n    DISPLAY R\n    STOP RUN.");
    assert_eq!(shown(lowered(&[&main, &text], &[])), "wxyz\nww  \nww  \n");

    let twice = program("SUB", "", "LINKAGE SECTION.\n01 LR PIC 9(5).\n01 LA PIC 9(5).", RETURNS, "    MOVE 5 TO LR\n    DISPLAY LA\n    ADD 1 TO LA\n    DISPLAY LR\n    GOBACK.");
    let main = program("MAIN", "", DATA, "", "    CALL 'SUB' USING R RETURNING R\n    DISPLAY R\n    STOP RUN.");
    assert_eq!(shown(lowered(&[&main, &twice], &[])), "00005\n00006\n00006\n");

    let data = "WORKING-STORAGE SECTION.\n01 G.\n  05 T PIC 9(3) OCCURS 3.\n01 I PIC 9(3) VALUE 2.";
    let main = program("MAIN", "", data, "", "    MOVE '001002003' TO G\n    CALL 'SUB' USING I RETURNING T (I)\n    DISPLAY G ' ' I\n    STOP RUN.");
    let sub = program("SUB", "", "LINKAGE SECTION.\n01 LR PIC 9(3).\n01 LA PIC 9(3).", RETURNS, "    MOVE 3 TO LA\n    ADD 40 TO LR\n    GOBACK.");
    assert_eq!(shown(lowered(&[&main, &sub], &[])), "001042003 003\n");
}

/// HRLHLHDPF602, HRLHLHPDFX02: in a recursive program, one with a LOCAL-STORAGE SECTION, the item of each call is the one
/// after RETURNING of its CALL.
#[test]
fn the_item_of_returning_in_recursive_programs_hrlhlhdpf602_hrlhlhpdfx02() {
    let main = program("MAIN", "", "WORKING-STORAGE SECTION.\n01 R PIC 9(3) VALUE 50.\n01 A PIC 9(3) VALUE 2.", "", "    CALL 'DOWN' USING A RETURNING R\n    DISPLAY 'R ' R\n    STOP RUN.");
    let down = program(
        "DOWN",
        "",
        "LOCAL-STORAGE SECTION.\n01 K PIC 9(3).\nLINKAGE SECTION.\n01 LN PIC 9(3).\n01 LR PIC 9(3).",
        " USING LN RETURNING LR",
        "    DISPLAY LN ' ' LR\n    IF LN = 0 GOBACK END-IF\n    SUBTRACT 1 FROM LN\n    MOVE LN TO K\n    CALL 'DOWN' USING LN RETURNING K\n    ADD K TO LR\n    DISPLAY LR\n    GOBACK.",
    );
    assert_eq!(shown(lowered(&[&main, &down], &[])), "002 050\n001 001\n000 000\n001\n051\nR 051\n");
}

/// The same for the item of INVOKE and that of a method, whose edited item is not edited again (HRLHLHDPF602, HRLHLHPDF907):
/// one which the method sets, one which it does not, and one in the data of the object, which the method also names itself.
#[test]
fn invoke_returns_edited_items_and_shares_them_hrlhlhdpf602_hrlhlhpdf907() {
    let client = "PROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Shop IS CLASS \"shop\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                  01 O OBJECT REFERENCE.\n01 E PIC X/XX.\n01 N PIC 9(3) VALUE 5.\nPROCEDURE DIVISION.\n    INVOKE Shop \"new\" RETURNING O\n    MOVE 'old' TO E\n\
                  \x20   INVOKE O \"keep\" RETURNING E\n    DISPLAY E\n    INVOKE O \"edit\" RETURNING E\n    DISPLAY E\n    INVOKE O \"count\" RETURNING N\n    INVOKE O \"count\" RETURNING N\n\
                  \x20   DISPLAY N\n    INVOKE O \"hold\"\n    STOP RUN.\n";
    let method = |name: &str, item: &str, procedure: &str| format!("METHOD-ID. \"{name}\".\nLINKAGE SECTION.\n01 L {item}.\nPROCEDURE DIVISION RETURNING L.\n{procedure}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let class = format!(
        "CLASS-ID. Shop INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Shop IS CLASS \"shop\"\n    Base IS CLASS \"base\".\nOBJECT.\nOBJECT-STORAGE SECTION.\n\
         01 Held PIC X(4) VALUE 'held'.\n{}{}{}{}METHOD-ID. \"hold\".\nPROCEDURE DIVISION.\n    INVOKE SELF \"fill\" RETURNING Held\n    DISPLAY Held\n    EXIT METHOD.\nEND METHOD \"hold\".\nEND OBJECT.\nEND CLASS Shop.\n",
        method("keep", "PIC X/XX", "    CONTINUE"),
        method("edit", "PIC X/XX", "    DISPLAY L\n    MOVE 'abc' TO L"),
        method("count", "PIC 9(3)", "    ADD 1 TO L"),
        method("fill", "PIC X(4)", "    DISPLAY L\n    MOVE 'full' TO L\n    DISPLAY Held"),
    );
    assert_eq!(shown(lowered(&[client, &class], &[])), "o/ld\no/ld\na/bc\n007\nheld\nfull\nfull\n");
}

/// Items with USAGE NATIONAL are refused before the run for Micro Focus, after RETURNING in the CALL and in the header as
/// anywhere (docs/dialects/compatibility/national-dbcs.md). NCHAR items, which are done, are in tests/compile of
/// cobaltite-cli (returning-nchar-mf).
#[test]
fn national_items_after_returning_are_refused() {
    let main = program("MAIN", "", "WORKING-STORAGE SECTION.\n01 R PIC N(2) USAGE NATIONAL.", "", "    DISPLAY 'start'\n    CALL 'SUB' RETURNING R\n    STOP RUN.");
    let sub = program("SUB", "", "LINKAGE SECTION.\n01 LR PIC N(2) USAGE NATIONAL.", " RETURNING LR", "    GOBACK.");
    for source in [&main, &sub] {
        let errors = lowered(&[source], &["unguaranteed"]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("USAGE NATIONAL or DISPLAY-1, as they are only for IBM")), "{errors:?}");
    }
}

/// UCA022: a longer item than the system area, by which "the system" may become "catastrophically corrupt"
/// (HRLHLHDPF602, HRLHLHPDF804), whatever is called, also by the name in an item. Not with 1024, which has no use of it.
#[test]
fn nonnumeric_items_beyond_the_system_area_uca022_hrlhlhdpf602() {
    let data = DATA.replace("01 R PIC 9(5) VALUE 11", "01 R PIC X(5) VALUE 'first'");
    // Without a platform the size of the system area is told by the directive (HRCDRHCDIR92).
    let four = |source: String| format!("$SET NOP64\n{source}");
    let sub = four(program("SUB", "", "LINKAGE SECTION.\n01 LR PIC X(5).", " RETURNING LR", "    MOVE 'later' TO LR\n    GOBACK."));
    for call in ["'SUB' RETURNING", "'SUB' GIVING", "NAM RETURNING", "'NOSUCH' RETURNING"] {
        let main = four(program("MAIN", "", &data, "", &format!("    DISPLAY 'start'\n    CALL {call} R\n    STOP RUN.")));
        refused_at(&[&main, &sub], "", BEYOND, "UCA022", &["unguaranteed", "UCA022=measured"]);
    }
    // The length of a part is known only at the CALL (HRLHLHCLANU045F005): it is refused there, before the program is entered.
    let data = "WORKING-STORAGE SECTION.\n01 R PIC X(8) VALUE 'first'.\n01 L PIC 9 VALUE 5.\n01 NAM PIC X(8) VALUE 'GIVES'.";
    let gives = four(program("GIVES", "", "WORKING-STORAGE SECTION.\n01 K PIC X(4) VALUE 'four'.", "", "    DISPLAY 'called'\n    GOBACK GIVING K."));
    for name in ["'GIVES'", "NAM"] {
        let main = four(program("MAIN", "", data, "", &format!("    DISPLAY 'start'\n    CALL {name} GIVING R(2:L)\n    STOP RUN.")));
        refused_at(&[&main, &gives], "start\n", BEYOND, "UCA022", &["unguaranteed", "UCA022=measured"]);
    }
    // Without the program ON EXCEPTION is executed, and nothing is refused.
    let main = program("MAIN", "", data, "", "    CALL 'NOSUCH' GIVING R(2:L) ON EXCEPTION DISPLAY 'none' END-CALL\n    STOP RUN.");
    assert_eq!(shown(lowered(&[&main], &[])), "none\n");
}

/// HRLHLHPDF620S008: an object reference of the header comes back in one of the CALL. With 1024 it is the first parameter
/// (HHMXCHMIXL19); the program which "invoke" calls has no RETURNING.
#[test]
fn object_references_with_the_standard_convention_hrlhlhpdf620s008() {
    let classes = "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    entryCallback IS CLASS \"entrycll\".\n";
    let main = "PROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E OBJECT REFERENCE.\n01 G OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    CALL 'MAKER' RETURNING E\n    DISPLAY 'made'\n    INVOKE E \"invoke\" USING G\n    STOP RUN.\n";
    let maker = format!("PROGRAM-ID. MAKER.\n{classes}DATA DIVISION.\nLINKAGE SECTION.\n01 LE OBJECT REFERENCE.\nPROCEDURE DIVISION RETURNING LE.\n    INVOKE entryCallback \"new\" USING \"show\" RETURNING LE\n    GOBACK.\n");
    let show = program("show", "", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "    DISPLAY 'show'\n    GOBACK.");
    assert_eq!(shown(lowered(&[main, &maker, &show], &[])), "made\nshow\n");
    let set = "$SET DEFAULTCALLS\"1024\"\n";
    let named = maker.replace("ENVIRONMENT DIVISION.\n", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION 1024 IS RM CALL-CONVENTION 0 IS STD.\n");
    let named = named.replace("PROCEDURE DIVISION RETURNING", "PROCEDURE DIVISION RM RETURNING");
    // INVOKE with RETURNING is refused with 1024 (UCA021), so only the header of MAKER names it.
    assert_eq!(shown(lowered(&[&format!("{set}{main}"), &named, &show], &[])), "made\nshow\n");
}

/// CALL-CONVENTION with a number which is not done is refused where a CALL or a header names it (HHMXCHMIXL19), and not
/// where nothing does; a name which is none, and 1024 before Enterprise Developer 2.1, whose bit 10 is reserved (prenvi of
/// Server Express 2.0), too.
#[test]
fn other_call_conventions_are_refused_hhmxchmixl19_hrlhlhpdf205() {
    let refused = |source: &str, syntax: &str, expected: &str| {
        let errors = lowered_at(&[source], syntax, &[]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with(expected)), "{expected}: {errors:?}");
    };
    let main = |number: &str, call: &str| program("MAIN", &format!("CALL-CONVENTION {number} IS CONV"), DATA, "", &format!("    CALL {call}'SUB' USING A\n    STOP RUN."));
    let header = |number: &str| program("MAIN", &format!("CALL-CONVENTION {number} IS CONV"), LINKAGE, " CONV USING LA", "    GOBACK.");
    let not_done = "as of the call conventions only 0 and 1024 are supported here";
    for (number, why) in [("8", not_done), ("1026", not_done), ("74", not_done), ("16", "as it has a reserved bit"), ("3072", "as it has a reserved bit"), ("65536", "as a call convention is a number of 16 bits")] {
        let expected = format!("not supported: CALL-CONVENTION {number} IS CONV, {why}");
        refused(&main(number, "CONV "), "MF", &expected);
        refused(&header(number), "MF", &expected);
        assert!(lowered(&[&main(number, "")], &[]).is_ok(), "{number}");
    }
    refused(&main("1024", "CONV "), "MF:SX-2.0", "not supported: CALL-CONVENTION 1024 IS CONV, as bit 10 of the call convention, 1024, came with Visual COBOL and Enterprise Developer 2.1");
    let other = program("MAIN", "CALL-CONVENTION 1024 IS CONV\n    CONSOLE IS SCREEN1", DATA, "", "    CALL SCREEN1 'SUB' USING A\n    STOP RUN.");
    refused(&other, "MF", "SCREEN1 is not a mnemonic name of CALL-CONVENTION in the SPECIAL-NAMES paragraph (HRLHLHPDF205, HRLHLHPDF804)");
}

/// sjz1742952238557 (GUID-DE0AF376): "Procedure Division headers that specify a nonnumeric returning or giving data item are
/// not permitted unless there is a prototype that specifies the RM call-convention (1024)", without DIALECT"RM". Without one, or with one
/// of the convention 0, it is refused before the run with 1024, by DEFAULTCALLS or by name; the item of the CALL can be of any type.
/// With DIALECT"RM" the header is not refused; the program is, as it has that dialect.
#[test]
fn nonnumeric_returning_in_a_header_with_1024_is_refused_without_dialect_rm_sjz1742952238557() {
    let names = "CALL-CONVENTION 1024 IS RMCALL";
    let with = |data: &str, name: &str| program("SUB", names, &format!("LINKAGE SECTION.\n{data}"), &format!("{name} RETURNING L"), "    GOBACK.");
    let sub = |data: &str| with(data, "");
    let refused = "L after RETURNING in the PROCEDURE DIVISION header, which is not a number: without DIALECT\"RM\" that is not permitted unless there is a prototype that specifies the call convention 1024 (sjz1742952238557), and this source has none of SUB";
    // UCA031 tells of the other convention of the program, and accepted it leaves the header.
    let standard = with("01 L PIC X(5).", " STD").replacen("PROGRAM-ID. SUB.", "PROGRAM-ID. SUB IS EXTERNAL.", 1).replacen(names, "CALL-CONVENTION 0 IS STD", 1);
    let errors = lowered(&[&format!("{standard}{}", with("01 L PIC X(5).", " RMCALL"))], &["UCA031=unguaranteed"]).map(|_| ()).unwrap_err();
    assert_eq!(errors, [refused]);
    // A prototype of another program does not count.
    let other = with("01 L PIC X(5).", " RMCALL").replacen("PROGRAM-ID. SUB.", "PROGRAM-ID. OTHER IS EXTERNAL.", 1).replacen("END PROGRAM SUB.", "END PROGRAM OTHER.", 1);
    let errors = lowered(&[&format!("{other}{}", with("01 L PIC X(5).", " RMCALL"))], &[]).map(|_| ()).unwrap_err();
    assert_eq!(errors, [refused]);
    for (set, name) in [("", " RMCALL"), ("$SET DEFAULTCALLS\"1024\"\n", "")] {
        for data in ["01 L PIC X(5).", "01 L PIC X(5) JUSTIFIED.", "01 L PIC ZZ9.", "01 L.\n  05 L1 PIC 9(5)."] {
            for level in [&[][..], &["unguaranteed"]] {
                let errors = lowered(&[&format!("{set}{}", with(data, name))], level).map(|_| ()).unwrap_err();
                assert_eq!(errors, [refused], "{set}{data}");
            }
        }
        for data in ["01 L PIC 9(5).", "01 L PIC S9(5)V99 COMP-3.", "01 L COMP-2.", "01 L POINTER.", "01 L OBJECT REFERENCE."] {
            assert!(lowered(&[&format!("{set}{}", with(data, name))], &[]).is_ok(), "{set}{data}");
        }
    }
    let config = ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let source = format!("$SET DEFAULTCALLS\"1024\"\n{}", sub("01 L PIC X(5)."));
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    let mut model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
    for p in &mut model.programs {
        std::sync::Arc::make_mut(&mut p.settings).mf_dialect = "RM";
    }
    let errors = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| ()).unwrap_err();
    assert!(errors.len() == 1 && errors[0].text.starts_with("not supported: running a program with DIALECT\"RM\", "), "{errors:?}");
}

/// sjz1742952238557: with a prototype in the source which specifies the convention 1024, one with EXTERNAL or one with PROTOTYPE, by a
/// mnemonic name or by DEFAULTCALLS, the item of RETURNING in the header is of any type: it is the first parameter (HHMXCHMIXL19). A
/// CALL which names no convention has that of the prototype (HRLHLHDPF602), also by AS (HRLHLHPDF804).
#[test]
fn nonnumeric_returning_in_a_header_with_a_prototype_of_1024_sjz1742952238557_hrlhlhdpf602() {
    let names = "CALL-CONVENTION 1024 IS RMCALL";
    let in_repository = format!("{names}.\nREPOSITORY.\n    PROGRAM SUB");
    for (kind, set, name) in [("EXTERNAL", "", " RMCALL"), ("PROTOTYPE", "", " RMCALL"), ("EXTERNAL", "$SET DEFAULTCALLS\"1024\"\n", ""), ("PROTOTYPE", "$SET DEFAULTCALLS\"1024\"\n", "")] {
        for (data, first, second, expected) in [
            (" PIC X(5).", "'abcde'", "'xyz'", "abcde|\nxyz  |\n"),
            (" PIC X(5) JUSTIFIED.", "'abcde'", "'xyz'", "abcde|\n  xyz|\n"),
            (" PIC ZZ9.", "12", "7", " 12|\n  7|\n"),
            (".\n  05 FILLER PIC 9(5).", "'00012'", "'00034'", "00012|\n00034|\n"),
        ] {
            let sub = |body: &str| program("SUB", names, &format!("LINKAGE SECTION.\n01 L{data}"), &format!("{name} RETURNING L"), body);
            let prototype = sub("    GOBACK.").replacen("PROGRAM-ID. SUB.", &format!("PROGRAM-ID. SUB IS {kind}."), 1);
            let called = sub(&format!("    DISPLAY L '|'\n    MOVE {second} TO L\n    GOBACK."));
            let calls: &[&str] = if kind == "EXTERNAL" { &["'SUB'", "RMCALL 'SUB'"] } else { &["RMCALL 'SUB'", "'SUB' AS SUB", "SUB"] };
            for call in calls {
                let main = program("MAIN", &in_repository, &format!("WORKING-STORAGE SECTION.\n01 R{data}"), "", &format!("    MOVE {first} TO R\n    CALL {call} RETURNING R\n    DISPLAY R '|'\n    STOP RUN."));
                assert_eq!(shown(lowered(&[&format!("{set}{prototype}{main}{called}")], &[])), expected, "{kind} {set}{call} {data}");
            }
        }
    }
}

/// A prototype with an object reference after RETURNING, with the convention 1024 (HHMXCHMIXL19) and with the standard one: the item of
/// the CALL needs the same class (HRLHLHDPF602), and the object which comes back is checked against it (HRLHLHPDF620S008).
#[test]
fn object_reference_after_returning_of_a_prototype_hrlhlhdpf602_hhmxchmixl19_hrlhlhpdf620s008() {
    let class = |name: &str, parent: &str| {
        let (own, of) = (name.to_lowercase(), parent.to_lowercase());
        format!("CLASS-ID. {name} INHERITS FROM {parent}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {name} IS CLASS \"{own}\"\n    {parent} IS CLASS \"{of}\".\nCLASS-OBJECT.\nEND CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS {name}.\n")
    };
    let (animal, dog) = (class("Animal", "Base"), class("Dog", "Animal"));
    let convention = "CALL-CONVENTION 1024 IS RMCALL";
    let names = format!("{convention}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Dog IS CLASS \"dog\"");
    for name in ["", " RMCALL"] {
        let sources = |of_prototype: &str, class: &str| {
            let linkage = format!("LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 L OBJECT REFERENCE{of_prototype}.");
            let prototype = program("SUB", &names, &linkage, &format!("{name} USING O RETURNING L"), "    GOBACK.").replacen("PROGRAM-ID. SUB.", "PROGRAM-ID. SUB IS EXTERNAL.", 1);
            let data = "WORKING-STORAGE SECTION.\n01 X OBJECT REFERENCE.\n01 D OBJECT REFERENCE Dog.";
            let main = program("MAIN", &names, data, "", &format!("    INVOKE {class} \"new\" RETURNING X\n    CALL 'SUB' USING X RETURNING D\n    IF D = X DISPLAY 'same' END-IF\n    STOP RUN."));
            let sub = program("SUB", convention, "LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 L OBJECT REFERENCE.", &format!("{name} USING O RETURNING L"), "    SET L TO O\n    GOBACK.");
            [format!("{prototype}{main}"), sub]
        };
        let run = |[main, sub]: [String; 2], levels: &[&str]| lowered(&[&main, &sub, &animal, &dog], levels);
        assert_eq!(shown(run(sources(" Dog", "Dog"), &[])), "same\n", "{name}");
        assert_eq!(shown(run(sources(" Dog", "Animal"), &[])).to_uppercase(), "D CANNOT REFER TO AN OBJECT OF ANIMAL, WHICH IS NOT DOG AND DOES NOT INHERIT FROM IT", "{name}");
        // Another class, and a universal reference.
        for other in [" Animal", ""] {
            let errors = run(sources(other, "Dog"), &[]).map(|_| ()).unwrap_err();
            let text = "the CALL of SUB does not fit its call prototype: the item of RETURNING D is not described as L after RETURNING of its prototype (HRLHLHDPF602)";
            assert!(errors.iter().any(|e| e.starts_with(text) && e.contains("(UCA030 ")), "{name}{other}: {errors:?}");
            // Accepted, the CALL takes nothing from the prototype, so not its convention 1024 either.
            if name.is_empty() {
                assert_eq!(shown(run(sources(other, "Dog"), &["UCA030=unguaranteed"])), "same\n", "{other}");
                // The object which comes back is still checked (HRLHLHPDF620S008).
                let wrong = shown(run(sources(other, "Animal"), &["UCA030=unguaranteed"])).to_uppercase();
                assert_eq!(wrong, "D CANNOT REFER TO AN OBJECT OF ANIMAL, WHICH IS NOT DOG AND DOES NOT INHERIT FROM IT", "{other}");
            }
        }
    }
}

/// CALL ... AS came with Net Express 4.0 and Server Express 4.0, level 12 (HRLHLHPDF804): the books before do not have it.
#[test]
fn call_as_before_level_12_hrlhlhpdf804() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    CALL 'INNER' AS NESTED\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    DISPLAY 'inner'\n    GOBACK.\nEND PROGRAM INNER.\nEND PROGRAM MAIN.\n";
    for level in [&[][..], &["unguaranteed"]] {
        let errors = lowered_at(&[source], "MF:LEVEL-10", level).map(|_| ()).unwrap_err();
        let text = "not supported: CALL with AS or of a program prototype, which came with Net Express 4.0 and Server Express 4.0 (level 12): the books before do not have this format of CALL (HRLHLHPDF804)";
        assert!(errors.iter().any(|e| e == text), "{errors:?}");
    }
    assert_eq!(shown(lowered_at(&[source], "MF:LEVEL-12", &[])), "inner\n");
}

/// With the standard convention, by default or by name, the item of RETURNING in the header can be of any class: the rules of
/// the header limit the class of BY VALUE items only (HRLHLHDPF602), those of returning items have groups and alphanumeric
/// items (HRLHLHPDF620, HRLHLHPDF620S007), and a program of a sample returns a table (GUID-96D1FF11). sjz1742952238557 is only on RM/COBOL.
#[test]
fn nonnumeric_returning_in_a_header_with_the_standard_convention_hrlhlhdpf602_hrlhlhpdf620s007_guid_96d1ff11() {
    let main = program("MAIN", "", DATA, "", "    DISPLAY 'ran'\n    STOP RUN.");
    for (set, name) in [("", ""), ("", " STD"), ("$SET DEFAULTCALLS\"1024\"\n", " STD")] {
        for data in ["01 L PIC X(5).", "01 L PIC ZZ9.", "01 L.\n  03 L1 PIC 9(9) COMP-5 OCCURS 10.", "01 L PIC 9(5).", "01 L POINTER."] {
            let sub = program("SUB", "CALL-CONVENTION 0 IS STD", &format!("LINKAGE SECTION.\n{data}"), &format!("{name} RETURNING L"), "    GOBACK.");
            assert_eq!(shown(lowered(&[&format!("{set}{main}{sub}")], &[])), "ran\n", "{set}{name} {data}");
        }
    }
}

/// What stays as with every header with RETURNING: a main program cannot have it, nor GOBACK GIVING (HRLHLHPDF907), nor the
/// same item after USING (HRLHLHDPF602). With NOPARAMCOUNTCHECK (HRCDRHCDIR51) the item of RETURNING is not one of USING.
#[test]
fn headers_with_returning_and_1024_hrlhlhdpf602_hrcdrhcdir51() {
    let set = "$SET DEFAULTCALLS\"1024\"\n";
    let sub = |header: &str, procedure: &str| format!("{set}{}", program("SUB", "", LINKAGE, header, procedure));
    assert_eq!(shown(lowered(&[&sub(RETURNS, BOTH)], &[])), "SUB gives back LR with RETURNING, so it has to be called by another program");
    let errors = lowered(&[&sub(RETURNS, "    GOBACK GIVING 1.")], &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e == "a program with RETURNING in its header cannot give back anything else"), "{errors:?}");
    let errors = lowered(&[&sub(" USING LR RETURNING LR", BOTH)], &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e == "LR cannot be a parameter and after RETURNING"), "{errors:?}");
    let main = program("MAIN", "", DATA, "", "    CALL 'SUB' RETURNING R\n    STOP RUN.");
    let short = format!("$SET DEFAULTCALLS\"1024\" NOPARAMCOUNTCHECK\n{main}{}", program("SUB", "", LINKAGE, RETURNS, BOTH));
    assert_eq!(
        shown(lowered(&[&short], &[])),
        "not supported: SUB is called with 0 of the 1 parameters of its USING, which it needs all of with NOPARAMCOUNTCHECK (HRCDRHCDIR51)"
    );
}

/// UCA041: the item after GIVING as the status of the run "must be of the type and usage that is expected by the operating system", typically
/// S9(9) COMP-5 (HRLHLHPDFC06), and no page tells what the system gets of another one. It is refused before the run,
/// for STOP RUN and for GOBACK of the program which runs first (HRLHLHPDF908), and a program which was called gives it back (HRLHLHPDF907).
/// `unguaranteed` accepts it; a pointer, which no MOVE sends to a number, is refused at every level.
#[test]
fn status_of_the_run_not_comp_5_uca041_hrlhlhpdfc06_hrlhlhpdf908() {
    let data = "WORKING-STORAGE SECTION.\n01 B PIC S9(9) COMP VALUE 5.\n01 X PIC X(8) VALUE '00050006'.\n01 G.\n  05 G1 PIC X(4) VALUE LOW-VALUES.\n01 P USAGE POINTER.";
    let main = |statement: &str| program("MAIN", "", data, "", &format!("    DISPLAY 'A'\n    {statement}."));
    let levels = &["measured", "UCA041=measured"];
    for (item, name) in [("B", "B"), ("X(5:4)", "X(5:4)"), ("G", "G")] {
        let place = format!("not supported: {name} after GIVING as the status of the run, as it is not COMP-5");
        for statement in ["STOP RUN GIVING", "GOBACK GIVING", "GOBACK RETURNING"] {
            refused_at(&[&main(&format!("{statement} {item}"))], "", &place, "UCA041", levels);
            assert_eq!(shown(lowered(&[&main(&format!("{statement} {item}"))], &["UCA041=unguaranteed"])), "A\n", "{statement} {item}");
        }
        // EXITPROGRAM"GOBACK" (GUID-4C982429); with "ANSI" the program goes on, and no point is asked (HRLHLHPDF907).
        refused_at(&[&format!("$SET EXITPROGRAM\"GOBACK\"\n{}", main(&format!("EXIT PROGRAM GIVING {item}")))], "", &place, "UCA041", levels);
        assert_eq!(shown(lowered(&[&main(&format!("EXIT PROGRAM GIVING {item}\n    DISPLAY 'B'"))], &[])), "A\nB\n");
    }
    for level in [&[][..], &["unguaranteed"]] {
        assert!(shown(lowered(&[&main("GOBACK GIVING P")], level)).starts_with("not supported: P after GIVING as the status of the run, as it is not COMP-5 and cannot be moved to a number"));
        assert!(lowered(&[&main("STOP RUN GIVING P")], level).is_err_and(|e| e.join("").contains("cannot be moved to a number")));
    }
    // COMP-5, but no integer: decimals, or P in the PICTURE.
    for picture in ["S9(7)V99", "S9(8)P"] {
        let main = |statement: &str| program("MAIN", "", &format!("WORKING-STORAGE SECTION.\n01 D PIC {picture} COMP-5 VALUE 50."), "", &format!("    DISPLAY 'A'\n    {statement} GIVING D."));
        let place = "not supported: D after GIVING as the status of the run, as it is not an integer";
        refused_at(&[&main("GOBACK")], "", place, "UCA041", levels);
        refused_at(&[&main("STOP RUN")], "", place, "UCA041", levels);
    }
    let caller = program("CALLER", "", "WORKING-STORAGE SECTION.\n01 R PIC S9(9) COMP.\n01 N PIC 9(3).", "", "    CALL 'MAIN' GIVING R\n    MOVE R TO N\n    DISPLAY N\n    STOP RUN.");
    // In a program which is only called no point is asked: it runs at the default, and is not warned of where the point is accepted.
    let called = format!("{caller}{}", main("GOBACK GIVING B"));
    assert_eq!(shown(lowered(&[&called], &[])), "A\n005\n");
    let warned = |source: &str| -> (Vec<String>, Vec<String>) {
        let programs = lowered(&[source], &["UCA041=unguaranteed"]).unwrap();
        let codes = |all: &[cobaltite_rules::unspecified::Notice]| all.iter().map(|n| n.code.to_string()).filter(|c| c == "UCA041").collect();
        (programs.iter().flat_map(|p| codes(&p.unspecified_notices)).collect(), codes(&programs[0].as_first.notices))
    };
    assert_eq!(warned(&called), (vec![], vec![]));
    assert_eq!(warned(&main("GOBACK GIVING B")), (vec![], vec!["UCA041".to_string()]));
    assert_eq!(warned(&main("STOP RUN GIVING B")), (vec!["UCA041".to_string()], vec![]));
    // A pointer too is what the caller gets.
    let caller = program("CALLER", "", "WORKING-STORAGE SECTION.\n01 R USAGE POINTER.", "", "    CALL 'MAIN' GIVING R\n    IF R = NULL DISPLAY 'NULL' END-IF\n    STOP RUN.");
    assert_eq!(shown(lowered(&[&format!("{caller}{}", main("SET P TO NULL GOBACK GIVING P"))], &[])), "A\nNULL\n");
}

/// The size of the status by release. From Visual COBOL 3.0 on it is that of RTNCODE-SIZE (HRLHLHPDFC06). The page of 2.3 Update 2, of Server
/// Express 5.0 and of Net Express 5.0 does not name the directive: "typically" S9(9) COMP-5, whatever RTNCODE-SIZE says, or an item with the length of the
/// system area, 8 bytes with P64. Nothing runs before a refusal.
#[test]
fn status_of_the_run_size_by_release_hrlhlhpdfc06() {
    let main = |set: &str, picture: &str, statement: &str| format!("$SET {set}\n{}", program("MAIN", "", &format!("WORKING-STORAGE SECTION.\n01 F PIC {picture} COMP-5 VALUE 6."), "", &format!("    DISPLAY 'A'\n    {statement}.")));
    let made = |syntax: &str, source: &str| match lowered_at(&[source], syntax, &[]) {
        Ok(programs) => shown(Ok(programs)),
        Err(errors) => errors.join("\n"),
    };
    let two = "RTNCODE-SIZE\"2\"";
    for syntax in ["MF:VC-2.3", "MF:VC-2.3-U2", "MF:SX-5.0", "MF:NE-5.0"] {
        for statement in ["GOBACK GIVING F", "STOP RUN GIVING F", "GOBACK GIVING 70000", "STOP RUN GIVING 70000"] {
            assert_eq!(made(syntax, &main(two, "S9(9)", statement)), "A\n", "{syntax} {statement}");
        }
        for statement in ["GOBACK GIVING F", "STOP RUN GIVING F"] {
            let text = made(syntax, &main(two, "S9(4)", statement));
            let why = if statement.starts_with("STOP") { "F after GIVING has to have the 4 bytes of the status of the run (HRLHLHPDFC06)" } else { "F after GIVING has to have the 4 bytes of the system area" };
            assert_eq!(text, why, "{syntax} {statement}");
        }
    }
    // Before 2.1 what P64 makes of RETURN-CODE is not known, so nothing runs with it.
    for syntax in ["MF:VC-2.3", "MF:VC-2.3-U2"] {
        for (picture, statement) in [("S9(9)", "GOBACK GIVING F"), ("S9(9)", "STOP RUN GIVING F"), ("S9(18)", "GOBACK GIVING F"), ("S9(18)", "STOP RUN GIVING F")] {
            assert_eq!(made(syntax, &main("P64", picture, statement)), "A\n", "{syntax} {picture} {statement}");
        }
        assert_eq!(made(syntax, &main("P64", "S9(4)", "STOP RUN GIVING F")), "F after GIVING has to have the 4 or 8 bytes of the status of the run (HRLHLHPDFC06)");
    }
    for syntax in ["MF:VC-3.0", "MF:LEVEL-19", "MF"] {
        for statement in ["GOBACK GIVING", "STOP RUN GIVING"] {
            assert_eq!(made(syntax, &main(two, "S9(4)", &format!("{statement} F"))), "A\n", "{syntax} {statement}");
            let size = "the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)";
            assert_eq!(made(syntax, &main(two, "S9(9)", &format!("{statement} F"))), format!("F after GIVING has to have {size}"), "{syntax} {statement}");
            assert_eq!(made(syntax, &main(two, "S9(4)", &format!("{statement} 70000"))), format!("70000 does not fit in {size}"), "{syntax} {statement}");
        }
        // Neither for a caller nor as the status: the message has both sizes.
        let both = "F after GIVING has to have the 4 bytes of the system area, or the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06) if the run starts with this program";
        assert_eq!(made(syntax, &main(two, "S9(18)", "GOBACK GIVING F")), both, "{syntax}");
    }
}

/// An item which has the size of the status but not that for a caller, and is not COMP-5: the message has the code UCA041 and tells that only the status
/// can be accepted (HRLHLHPDFC06, HRLHLHPDF907). Accepted, the first program runs, and a program which was called ends at the statement.
#[test]
fn status_of_the_run_not_comp_5_of_another_size_uca041_hrlhlhpdfc06_hrlhlhpdf907() {
    for (set, picture, bytes) in [("RTNCODE-SIZE\"2\"", "S9(4) COMP", 4), ("P64 RTNCODE-SIZE\"4\"", "S9(9) COMP", 8)] {
        let main = program("MAIN", "", &format!("WORKING-STORAGE SECTION.\n01 B PIC {picture} VALUE 5."), "", "    DISPLAY 'A'\n    GOBACK GIVING B.");
        let first = format!("$SET {set}\n{main}");
        let place = format!("not supported: B after GIVING as the status of the run, as it is not COMP-5, and a program which called this one can only get {bytes} bytes");
        refused_at(&[&first], "", &place, "UCA041", &["measured", "UCA041=measured"]);
        assert_eq!(shown(lowered(&[&first], &["UCA041=unguaranteed"])), "A\n", "{set}");
        let caller = program("CALLER", "", "", "", "    CALL 'MAIN'\n    DISPLAY 'NO'\n    STOP RUN.");
        let text = shown(lowered(&[&format!("$SET {set}\n{caller}{main}")], &["UCA041=unguaranteed"]));
        assert_eq!(text, format!("A\nB after GIVING has to have the {bytes} bytes of the system area"), "{set}");
    }
}

/// The examples of docs/using/status.md, which are the same in the three languages, with their messages and remedies: an item which is not
/// COMP-5 (HRLHLHPDFC06), the same number through RETURN-CODE, and an item of another size than RTNCODE-SIZE gives (HRCDRHCDIR5S).
#[test]
fn examples_of_the_guide_on_the_status_hrlhlhpdfc06_hrcdrhcdir5s() {
    let blocks = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(str::to_string).collect() };
    let all = blocks(include_str!("../../../docs/using/status.md"));
    assert_eq!(all, blocks(include_str!("../../../docs/zh/using/status.md")));
    assert_eq!(all, blocks(include_str!("../../../docs/ja/using/status.md")));
    // The sources in fixed format, without the columns before the text.
    let sources: Vec<String> = all.iter().filter_map(|b| b.strip_prefix("cobol\n")).map(|b| b.lines().map(|l| format!("{}\n", l.trim_start())).collect()).collect();
    // The last one is a test suite, which `cobaltite test` runs (apps/cobaltite-cli/tests/unit_test.rs).
    let [usage, through_return_code, size, _] = &sources[..] else { panic!("{} sources", sources.len()) };
    let messages: Vec<&str> = all.iter().filter_map(|b| b.strip_prefix('\n')).filter(|b| !b.starts_with("cobaltite ") && !b.starts_with("MFUT_")).flat_map(str::lines).map(|l| l.split(" (UCA").next().unwrap()).collect();
    let [of_usage, of_size] = messages[..] else { panic!("{messages:?}") };

    refused_at(&[usage], "", of_usage, "UCA041", &["measured", "UCA041=measured"]);
    refused_at(&[&usage.replace("GOBACK GIVING", "STOP RUN GIVING")], "", of_usage, "UCA041", &["measured"]);
    assert_eq!(shown(lowered(&[usage], &["UCA041=unguaranteed"])), "done\n");
    let remedy = usage.replace("PIC S9(9) COMP VALUE", "PIC S9(9) COMP-5 VALUE");
    assert_ne!(&remedy, usage);
    assert_eq!(shown(lowered(&[&remedy], &[])), "done\n");
    assert_eq!(shown(lowered(&[through_return_code], &[])), "done\n");

    assert_eq!(shown(lowered(&[size], &[])), of_size);
    assert_eq!(shown(lowered_at(&[size], "MF:VC-2.3", &[])), "done\n");
    for remedy in [size.replace("S9(9)", "S9(4)"), size.replace("RTNCODE-SIZE\"2\"", "RTNCODE-SIZE\"4\"")] {
        assert_eq!(shown(lowered(&[&remedy], &[])), "done\n", "{remedy}");
    }
}
