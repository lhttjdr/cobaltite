//! Executes small programs with a description of their input.

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

fn lowered(source: &str) -> Vec<cobaltite_ir::Program> {
    lowered_as(source, cobaltite_semantics::Dialect::default())
}

fn lowered_as(source: &str, dialect: cobaltite_semantics::Dialect) -> Vec<cobaltite_ir::Program> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    // DISPLAY shows numbers so that they can be read.
    let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let rules: std::sync::Arc<cobaltite_semantics::Rules> = rules.into();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..Default::default() });
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    cobaltite_ir::lower(&model, options).unwrap_or_else(|e| panic!("{e:?}\n{source}"))
}

/// What a program displays, and why it ended early.
fn outcome(source: &str, described: &mut Described) -> (String, Result<i32, String>) {
    outcome_of(&lowered(source), described)
}

fn outcome_of(programs: &[cobaltite_ir::Program], described: &mut Described) -> (String, Result<i32, String>) {
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b"typed\n"[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(described), terminal: None };
    let result = run_in(programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result)
}

fn described(toml: &str) -> Described {
    Described::new(Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).unwrap())
}

fn program(data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{procedure}\n")
}

#[track_caller]
fn check(toml: &str, data: &str, procedure: &str, expected: &str) {
    let mut d = described(toml);
    let (out, result) = outcome(&program(data, procedure), &mut d);
    assert_eq!((out.as_str(), result), (expected, Ok(0)), "{procedure}");
    assert_eq!(d.unused(), Vec::<String>::new());
}

#[track_caller]
fn fails(toml: &str, data: &str, procedure: &str, expected: &str) {
    let (_, result) = outcome(&program(data, procedure), &mut described(toml));
    assert_eq!(result.unwrap_err(), expected, "{procedure}");
}

#[track_caller]
fn wrong(toml: &str, expected: &str) {
    let error = Description::parse(toml, "in.toml", Path::new("")).unwrap_err();
    assert_eq!(error.to_string(), expected);
}

const W: &str = "WORKING-STORAGE SECTION.\n01 X PIC X(5).\n01 N PIC 9(8).\n01 G.\n 05 A PIC X(2) VALUE 'aa'.\n 05 T PIC S9(3)V99 COMP-3 OCCURS 2 VALUE 1.";

#[test]
fn accept() {
    check("accept = ['one', 'and two']", W, ". ACCEPT X. DISPLAY X. ACCEPT X. DISPLAY X.", "one  \nand t\n");
    // Nobody has to make it go on.
    check("accept = ['one']", W, ". STOP 'A'. ACCEPT X. DISPLAY X.", "A\none  \n");
    check("", W, ". STOP 'A'.", "A\n");
    check("accept = 'standard-input'", W, ". ACCEPT X. DISPLAY X.", "typed\n");
    fails("", W, ". ACCEPT X.", "there is no `accept` in the description of the input");
    fails("accept = ['a']", W, ". ACCEPT X. ACCEPT X.", "the description of the input has 1 values for ACCEPT, but this is another one");
    let national = "WORKING-STORAGE SECTION.\n01 U PIC N(3).";
    check("accept = ['ñb']", national, ". ACCEPT U FROM CONSOLE. DISPLAY U '|' UPON CONSOLE.", "ñb |\n");
    let mut d = described("accept = ['a', 'b']");
    outcome(&program(W, ". ACCEPT X."), &mut d).1.unwrap();
    assert_eq!(d.unused(), ["1 of the 2 values for ACCEPT"]);
}

#[test]
fn switches() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n\
                UPSI-0 IS S0 ON IS ON0 UPSI-2 ON IS ON2 UPSI-3 ON IS ON3.\nPROCEDURE DIVISION.\n";
    let show = "IF ON0 DISPLAY '0'. IF ON2 DISPLAY '2'. IF ON3 DISPLAY '3'.";
    assert_eq!(outcome(&format!("{text}{show}"), &mut described("switches = '101'")), ("0\n2\n".into(), Ok(0)));
    // What the program sets itself is known.
    let missing = "the program needs switch 2, but there are no `switches` in the description of the input".to_string();
    assert_eq!(outcome(&format!("{text}SET S0 TO ON. {show}"), &mut described("")), ("0\n".into(), Err(missing)));
    wrong("format = 1\nswitches = '12'", "in.toml, line 2: switches: each must be 0 or 1");
}

#[test]
fn date_and_time() {
    let now = "now = 2024-02-29T13:05:09.07+01:00";
    check(now, W, ". ACCEPT N FROM DATE YYYYMMDD. DISPLAY N. ACCEPT N FROM TIME. DISPLAY N. DISPLAY FUNCTION CURRENT-DATE.",
        "20240229\n13050907\n2024022913050907+0100\n");
    check(now, W, ". DISPLAY FUNCTION WHEN-COMPILED.", "2024022913050907+0100\n");
    let missing = "the program needs the date or time, but there is no `now` in the description of the input";
    fails("", W, ". ACCEPT N FROM DATE.", missing);
    fails("", W, ". DISPLAY FUNCTION WHEN-COMPILED.", missing);
}

/// T0684: with `rest = "spaces"` and `"initialized"` a pointer and an object reference are NULL, in each occurrence too: they
/// hold an address and the number of an object, not characters (HRLHLHPDF40Q, HRLHLHPDF620S008). The other items are as
/// before, and `values` still gives a pointer its bytes.
#[test]
fn rest_of_a_parameter_leaves_references_null_hrlhlhpdf40q_hrlhlhpdf620s008() {
    let data = "LINKAGE SECTION.\n01 G.\n 05 PT USAGE POINTER.\n 05 T PIC X(2).\n 05 OB OBJECT REFERENCE.\n 05 TAB OCCURS 2.\n  10 P2 USAGE POINTER.\n  10 O2 OBJECT REFERENCE.\n  10 X2 PIC X.";
    let show = " USING G. IF PT = NULL DISPLAY 'PT' END-IF. IF OB = NULL DISPLAY 'OB' END-IF.
        IF P2(1) = NULL AND P2(2) = NULL DISPLAY 'P2' END-IF. IF O2(1) = NULL AND O2(2) = NULL DISPLAY 'O2' END-IF. DISPLAY T X2(1) X2(2) '|'.";
    let programs = lowered_as(&program(data, show), cobaltite_semantics::Dialect::MicroFocus);
    for rest in ["spaces", "initialized"] {
        let run = |values: &str| outcome_of(&programs, &mut described(&format!("[[parameters]]\nname = 'G'\nrest = '{rest}'\n{values}")));
        assert_eq!(run(""), ("PT\nOB\nP2\nO2\n    |\n".into(), Ok(0)), "{rest}");
        assert_eq!(run("[parameters.values]\nPT = { hex = '00000001' }\n"), ("OB\nP2\nO2\n    |\n".into(), Ok(0)), "{rest}");
    }
}

/// A parameter which the description gives has an address, and one which it does not have is null.
#[test]
fn parameters_with_an_address() {
    let linkage = "LINKAGE SECTION.\n01 K PIC X(3).\n01 G. 05 H PIC X(2). 05 I PIC X(2).\n01 L PIC X.";
    let show = " USING K G L. IF ADDRESS OF K = NULL OR ADDRESS OF G = NULL DISPLAY 'none' ELSE DISPLAY K G END-IF. IF ADDRESS OF L = NULL DISPLAY 'null' END-IF.";
    let toml = "[[parameters]]\nname = 'K'\nvalue = 'k'\n[[parameters]]\nname = 'G'\nrest = 'spaces'\n[parameters.values]\nI = 'yz'\n";
    check(toml, linkage, show, "k    yz\nnull\n");
}

#[test]
fn parameters() {
    let parm = "LINKAGE SECTION.\n01 P.\n 05 L PIC S9(4) COMP.\n 05 C PIC X(100).";
    check("parm = 'A,42'", parm, " USING P. DISPLAY L '[' C(1:L) ']'.", "+0004[A,42]\n");
    // What comes after it is not known.
    fails("parm = 'A,42'", parm, " USING P. DISPLAY C.", "C goes up to byte 102, but the program was called with something of 6 bytes");
    fails("parm = 'A'", W, ". DISPLAY X.", "there is a `parm` in the description of the input, but T has 0 parameters, not one");

    let area = "LINKAGE SECTION.\n01 K PIC X(3).\n01 DFHCOMMAREA.\n 05 NAME PIC X(4).\n 05 R OCCURS 2.\n  10 NAME PIC X.\n  10 V PIC S9(3)V99 COMP-3.\n 05 E PIC Z9.";
    let show = " USING K DFHCOMMAREA. DISPLAY K '|' DFHCOMMAREA(1:4) '|' V(1) V(2) E '|'.";
    let text = |rest: &str, values: &str| {
        format!("[[parameters]]\nname = 'K'\nvalue = 'k'\n[[parameters]]\nname = 'dfhcommarea'\n{rest}\n[parameters.values]\n{values}")
    };
    check(&text("rest = 'initialized'", "'V(2)' = -12.50"), area, show, "k  |    |+000.00-012.50 0|\n");
    // Those in the table have R around them as well.
    check(&text("rest = 'initialized'", "'NAME OF R (1)' = 'x'\n'V (2)' = { hex = '00123F' }"), area, show, "k  |    |+000.00+001.23 0|\n");
    let fails = |rest: &str, values: &str, expected: &str| fails(&text(rest, values), area, show, expected);
    fails("", "'V(1)' = 1", "the description of the input does not tell what is in DFHCOMMAREA from byte 1 on: it needs more values, or `rest`");
    let of = |text: &str| format!("in the description of the input, {text}");
    fails("rest = 'spaces'", "'V(2)' = 1.234", &of("1.234 does not fit into V(2)"));
    fails("rest = 'spaces'", "'V(2)' = 1234", &of("1234 does not fit into V(2)"));
    fails("rest = 'spaces'", "'V(2)' = 'A'", &of("V(2) needs a number, not a text"));
    fails("rest = 'spaces'", "V = 1", &of("V needs 1 subscripts, not 0"));
    fails("rest = 'spaces'", "'V(3)' = 1", &of("a subscript of V(3) has to be from 1 to 2"));
    fails("rest = 'spaces'", "E = 1", &of("E needs a text, not a number"));
    fails("rest = 'spaces'", "E = '123'", &of("\"123\" is too long for E, which has 2 bytes"));
    fails("rest = 'spaces'", "K = 'x'", &of("K is not in the parameter DFHCOMMAREA"));
    fails("rest = 'spaces'", "Q = 'x'", &of("Q is not an item of T, or one which is not supported"));
    fails("rest = 'spaces'", "NAME = 'x'", &of("NAME can be several items: name a group with OF"));
}

#[test]
fn parameters_of_another_program() {
    let toml = "[[parameters]]\nname = 'Q'\nvalue = ''";
    fails(toml, "LINKAGE SECTION.\n01 P PIC X.", " USING P. DISPLAY P.", "the parameters in the description of the input are not those of T in their order: P");
    // It can be called with less than it has.
    fails("", "LINKAGE SECTION.\n01 P PIC X.", " USING P. DISPLAY P.", "P is used, but the program was called without it");
}

#[test]
fn calls() {
    let call = ". CALL 'SUB' USING X G. DISPLAY X A T(2) RETURN-CODE.";
    let toml = "[[calls]]\nprogram = 'SUB'\nreturn-code = 4\n[calls.sets]\nX = 'ok'\n'T(2)' = -1.5";
    let (out, result) = outcome(&program(W, call), &mut described(toml));
    assert_eq!((out.as_str(), result), ("ok   aa-001.50+0004\n", Ok(4)));
    // Each is for one call, in this order.
    let toml = "calls = [{ program = 'SUB', sets = { X = '1' } }, { program = 'SUB', sets = { X = '2' }, repeat = true }]";
    let again = ". PERFORM 3 TIMES CALL 'SUB' USING X DISPLAY X END-PERFORM.";
    check(toml, W, again, "1    \n2    \n2    \n");
    fails("calls = [{ program = 'SUB' }]", W, again, "the description of the input tells what \"SUB\" does 1 times, but this is another call");
    fails("", W, again, "there is no program \"SUB\", and nothing about it in the description of the input");
    // Also with ON EXCEPTION, as it is not known that it is missing.
    let handled = ". CALL 'SUB' ON EXCEPTION DISPLAY 'NONE' END-CALL.";
    fails("", W, handled, "there is no program \"SUB\", and nothing about it in the description of the input");
    check("calls = [{ program = 'SUB', missing = true }]", W, handled, "NONE\n");
    let sets = "calls = [{ program = 'SUB', sets = { X = '1' } }]";
    let not = "SUB cannot set X, as it is not called with that BY REFERENCE";
    fails(sets, W, ". CALL 'SUB' USING BY CONTENT X.", not);
    fails(sets, W, ". CALL 'SUB' USING N.", not);
    let mut d = described(sets);
    outcome(&program(W, ". DISPLAY X."), &mut d).1.unwrap();
    assert_eq!(d.unused(), ["the call of SUB in line 2"]);
}

#[test]
fn items_of_other_programs() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. M.\nDATA DIVISION. WORKING-STORAGE SECTION. 01 X PIC X(2) GLOBAL VALUE 'M'. 01 Y PIC X(2) VALUE 'M'.\n\
        PROCEDURE DIVISION. CALL 'I'. DISPLAY X Y. STOP RUN.\n\
        IDENTIFICATION DIVISION. PROGRAM-ID. I.\nDATA DIVISION. WORKING-STORAGE SECTION. 01 Y PIC X(2) VALUE 'I'.\n\
        PROCEDURE DIVISION. CALL 'SUB' USING X Y. DISPLAY X Y. GOBACK.\n\
        END PROGRAM I. END PROGRAM M.";
    let (out, result) = outcome(source, &mut described("calls = [{ program = 'SUB', sets = { X = 'sx', Y = 'sy' } }]"));
    assert_eq!((out.as_str(), result), ("sxsy\nsxM \n", Ok(0)));
}

#[test]
fn files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-described-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cust.dat"), "ONE  TWO  ").unwrap();
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. T. ENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
        SELECT F ASSIGN TO CUSTIN. DATA DIVISION. FILE SECTION. FD F. 01 R PIC X(5).\n\
        PROCEDURE DIVISION. OPEN INPUT F. READ F. READ F. DISPLAY R. CLOSE F.";
    let with = |toml: &str| {
        let description = Description::parse(&format!("format = 1\n{toml}"), "in.toml", &folder).unwrap();
        outcome(source, &mut Described::new(description))
    };
    assert_eq!(with("[files]\ncustin = 'cust.dat'"), ("TWO  \n".to_string(), Ok(0)));
    let (_, result) = with("[files]\nOTHER = 'cust.dat'");
    assert_eq!(result.unwrap_err(), "the description of the input does not tell where the file CUSTIN is");
    let (_, result) = with("other-files = 'environment'");
    assert!(result.unwrap_err().starts_with("opening F (CUSTIN) failed"));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn wrong_descriptions() {
    wrong("accept = []", "in.toml: a description of the input must say which format it has: format = 1");
    wrong("format = 2", "in.toml, line 1: this file has format 2, for which a newer version of Cobaltite is needed");
    wrong("format = '1'", "in.toml, line 1: format must be 1");
    wrong("format = 1\nacept = []", "in.toml, line 2: acept is not something which a description of the input has");
    wrong("format = 1\naccept = [1]", "in.toml, line 2: accept can only have texts in it");
    wrong("format = 1\naccept = 'x'", "in.toml, line 2: accept must be a list of texts, or \"standard-input\"");
    let example = "now must have a date, a time, and the difference to Greenwich: now = 2024-12-31T08:30:00+01:00";
    wrong("format = 1\n\nnow = 2024-12-31T08:30:00", &format!("in.toml, line 3: {example}"));
    wrong("format = 1\nparm = 'x'\nparameters = []\ncalls = [{}]", "in.toml, line 4: a call must have a program");
    wrong("format = 1\nparm = 'x'\nparameters = [{ name = 'A' }]", "in.toml, line 2: parm and parameters cannot both be there: parm is what the program is called with");
    wrong("format = 1\n[[calls]]\nprogram = 'A'\n[calls.sets]\n'A B' = 1", "in.toml, line 5: A B is not the name of an item, such as A, \"A OF B\" or \"A(1, 2)\"");
    wrong("format = 1\n[[calls]]\nprogram = 'A'\nsets = { A = true }", "in.toml, line 4: A must be a text, a number, or bytes as { hex = \"00FF\" }");
    wrong("format = 1\n[[calls]]\nprogram = 'A'\nmissing = true\nreturn-code = 1", "in.toml, line 2: A is missing, so it cannot set anything");
}

/// The digits of a number of a description (T0653): all of them go into the item, and what cannot be kept is refused, not
/// rounded: an integer beyond the 64 bits of TOML, and a number of more than 38 digits.
#[test]
fn numbers_keep_their_digits_t0653() {
    let parameter = |n: &str| format!("[[parameters]]\nname = 'P'\nvalue = {n}");
    let data = "LINKAGE SECTION. 01 P PIC S9(9)V9(9).";
    check(&parameter("123456789.123456789"), data, " USING P. DISPLAY P.", "+123456789.123456789\n");
    check(&parameter("-1.23456789123456789e8"), data, " USING P. DISPLAY P.", "-123456789.123456789\n");
    let integer = |n: &str| format!("in.toml, line 4: {n} is too large for an integer of TOML, which has 64 bits with its sign: write it in decimal with .0 at its end, which keeps all its digits");
    for n in ["9223372036854775808", "-9223372036854775809", "0x8000000000000000"] {
        wrong(&format!("format = 1\n{}", parameter(n)), &integer(n));
    }
    for n in ["0.12345678901234567890123456789012345678", "123456789012345678901234567890123456789.0", "1e-38", "1e400", "-1e400", "100e2147483647", "1e99999999999", "1e-99999999999"] {
        wrong(&format!("format = 1\n{}", parameter(n)), "in.toml, line 4: a number can have 38 digits, those after the point included, and this one needs more");
    }
    for n in ["inf", "nan"] {
        wrong(&format!("format = 1\n{}", parameter(n)), "in.toml, line 4: value must be a text, a number, or bytes as { hex = \"00FF\" }");
    }
}

/// COMP-5 of Micro Focus holds a number "to the largest binary number for which the allocated storage has space", whatever its
/// PICTURE is (HRLHLHCLANU943; gor1gbCfj_mv7KpGDb7mTQ): what a called program sets, and what it returns, too, 65535 in an item
/// without a sign (T0647).
#[test]
fn numbers_of_calls_in_comp_5_of_micro_focus_hrlhlhclanu943() {
    let source = program(
        "WORKING-STORAGE SECTION. 01 N PIC S9(4) COMP-5. 01 U PIC 9(4) COMP-5. 01 R PIC S9(4) COMP-5. 01 SHOWN PIC -(5)9.",
        ". CALL 'SUB' USING N U RETURNING R. MOVE N TO SHOWN. DISPLAY SHOWN. MOVE U TO SHOWN. DISPLAY SHOWN. MOVE R TO SHOWN. DISPLAY SHOWN.",
    );
    let programs = lowered_as(&source, cobaltite_semantics::Dialect::MicroFocus);
    let run = |sets: &str, returning: i32| outcome_of(&programs, &mut described(&format!("calls = [{{ program = 'SUB', returning = {returning}, sets = {{ {sets} }} }}]")));
    assert_eq!(run("N = 30000, U = 65535", -32768), (" 30000\n 65535\n-32768\n".to_string(), Ok(0)));
    let (out, result) = run("N = 32768, U = 1", 1);
    assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.contains("32768 does not fit into N")), "{out}{result:?}");
}

#[test]
fn calls_with_values_and_returning() {
    const R: &str = "WORKING-STORAGE SECTION. 01 N PIC S9(9) COMP VALUE 1. 01 R PIC S9(5)V99 COMP-3. 01 X PIC X(5).";
    let call = ". CALL 'SUB' USING BY VALUE N BY REFERENCE X RETURNING R. DISPLAY R X RETURN-CODE.";
    check("calls = [{ program = 'SUB', returning = -1.5, sets = { X = 'ok' } }]", R, call, "-00001.50ok   +0000\n");
    fails("calls = [{ program = 'SUB', returning = 1, sets = { N = 2 } }]", R, call, "SUB cannot set N, as it is not called with that BY REFERENCE");
    fails("calls = [{ program = 'SUB' }]", R, call, "the description of the input does not tell what SUB returns into R: it needs `returning`");
    fails("calls = [{ program = 'SUB', returning = 1, return-code = 4 }]", R, call, "the description of the input has a `return-code` for SUB, but with RETURNING the CALL does not set RETURN-CODE");
    fails("calls = [{ program = 'SUB', returning = 1 }]", R, ". CALL 'SUB'.", "the description of the input tells what SUB returns, but the CALL does not take that");
    // The first program can get its own parameters as if it were called by another one.
    let data = "LINKAGE SECTION.\n01 P PIC S9(9) COMP.";
    check("[[parameters]]\nname = 'P'\nvalue = 7", data, " USING BY VALUE P. DISPLAY P.", "+000000007\n");
    fails("parm = 'A'", data, " USING BY VALUE P. DISPLAY P.", "there is a `parm` in the description of the input, but T has P BY VALUE");
}
