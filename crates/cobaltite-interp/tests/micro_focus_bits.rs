//! Bit data items of Micro Focus, USAGE BIT (HRLHLHPDF40Q) and bit groups (HRLHLHPDF40V), from level 14 on, driven through
//! programs: VALUE, MOVE, relation conditions, condition-names, INITIALIZE and DISPLAY by "Manipulating Bits" (HHPTCHPTIP05 of
//! Visual COBOL 6.0 and 8.0, uyr1742952957772 of 11.0) and the pages of the statements. Where the bits are is tested in
//! `model.rs` of cobaltite-semantics.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

type Lowered = Result<Vec<cobaltite_ir::Program>, Vec<String>>;

/// The programs of `source` (fixed format) at the level `syntax`, under `levels` of the policy.
fn lowered(source: &str, syntax: &str, levels: &[&str]) -> Lowered {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// A program in fixed format, with `$SET options` before it if there are any.
fn fixed(options: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
}

/// What the programs show, or how they fail.
#[track_caller]
fn output(programs: Lowered) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

#[track_caller]
fn shown(data: &str, procedure: &str) -> String {
    output(lowered(&fixed("", data, procedure), "MF", &[]))
}

/// Refused before anything runs, with `expected` among the errors.
#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    refused_with("", data, procedure, expected);
}

#[track_caller]
fn refused_with(options: &str, data: &str, procedure: &str, expected: &str) {
    let procedure = format!("    DISPLAY 'BEFORE'\n{procedure}");
    let errors = lowered(&fixed(options, data, &procedure), "MF", &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{procedure}\n{expected}: {errors:?}");
}

/// A point without a value is refused before anything runs at every level of the policy.
#[track_caller]
fn refused_at_every_level(code: &str, options: &str, data: &str, procedure: &str, place: &str) {
    for level in ["refuse", "measured", "unguaranteed"] {
        let procedure = format!("    DISPLAY 'BEFORE'\n{procedure}");
        let errors = lowered(&fixed(options, data, &procedure), "MF", &[&format!("{code}={level}")]).map(|_| ()).unwrap_err();
        let Some(error) = errors.iter().find(|e| e.starts_with(place)) else { panic!("{level}: {place}: {errors:?}") };
        assert!(error.contains(&format!(" ({code} unspecified.data.")) && error.ends_with("no level accepts it)"), "{level}: {error}");
        assert_eq!(error.contains(&format!("{level} was asked, but no ")), level != "refuse", "{level}: {error}");
    }
}

/// Three bit items in one byte, which is also X.
const DATA: &str = "01 G.\n  05 FOUR PIC 1(4) BIT.\n  05 THREE PIC 1(3) BIT.\n  05 ONE PIC 1 BIT.\n01 X REDEFINES G PIC X.\n01 X4 PIC X(4) VALUE '1100'.\n01 X6 PIC X(6).\n01 N PIC 9(2) VALUE 7.\n01 AL PIC A(4).";

/// VALUE: a boolean literal, ALL with one, or ZERO (HRLHLHPDF40G, HRLHLHPDF40R), from the first position on, the high-order bit,
/// with zeros on the right (HHPTCHPTIP05). DISPLAY shows a character for each position (HRLHLHPDF80D).
#[test]
fn value_and_display_hrlhlhpdf40r_hrlhlhpdf80d() {
    let data = "01 G.\n  05 A1 PIC 1(4) BIT VALUE B\"1010\".\n  05 B1 PIC 1(3) BIT VALUE B\"1\".\n  05 C1 PIC 1 BIT VALUE ALL B\"1\".\n  05 D1 PIC 1(8) BIT VALUE ZERO.\n01 X REDEFINES G PIC X(2).\n01 H GROUP-USAGE BIT.\n  05 H1 PIC 1(2) VALUE B\"10\".\n  05 H2 PIC 1(3) VALUE B\"011\".\n01 T.\n  05 E OCCURS 2.\n    10 F PIC 1(4) BIT VALUE B\"0110\".";
    let procedure = "    DISPLAY A1 ' ' B1 ' ' C1 ' ' D1\n    IF X = X'A900' DISPLAY 'BITS' END-IF\n    DISPLAY H ' ' H2\n    DISPLAY F(1) F(2)";
    for syntax in ["MF", "MF:LEVEL-14", "MF:VC-2.3-U2", "MF:VC-11.0"] {
        assert_eq!(output(lowered(&fixed("", data, procedure), syntax, &[])), "1010 100 1 00000000\nBITS\n10011 011\n01100110\n", "{syntax}");
    }
    refused("01 A1 PIC 1(4) BIT VALUE B\"10101\".", "    DISPLAY A1", "the VALUE is longer than the item");
    refused("01 A1 PIC 1(4) BIT VALUE '1010'.", "    DISPLAY A1", "cannot be the VALUE of a bit data item, which is a boolean literal");
    refused("01 A1 PIC 1(4) BIT VALUE SPACE.", "    DISPLAY A1", "cannot be the VALUE of a bit data item, which is a boolean literal");
    refused("01 A1 PIC 1(4) BIT VALUE B\"12\".", "    DISPLAY A1", "is no boolean literal, which has only the characters 0 and 1 (HRLHLHPDF40G)");
}

/// MOVE to bit items: "padding on the right with 0's" (HHPTCHPTIP05); the other bits of the byte stay. From boolean and
/// alphanumeric items and literals, and figurative constants of boolean characters (HRLHLHPDFA02).
#[test]
fn move_to_bits_hhptchptip05_hrlhlhpdfa02() {
    let moved = |what: &str| shown(DATA, &format!("    MOVE X'FF' TO X\n    MOVE {what}\n    DISPLAY FOUR ' ' THREE ' ' ONE"));
    assert_eq!(moved("B\"0110\" TO FOUR"), "0110 111 1\n");
    assert_eq!(moved("B\"01\" TO FOUR"), "0100 111 1\n");
    assert_eq!(moved("B\"00101\" TO THREE"), "1111 001 1\n");
    assert_eq!(moved("ZERO TO THREE"), "1111 000 1\n");
    assert_eq!(moved("ALL B\"01\" TO FOUR"), "0101 111 1\n");
    assert_eq!(moved("ALL '01' TO FOUR"), "0101 111 1\n");
    assert_eq!(moved("'0011' TO FOUR"), "0011 111 1\n");
    assert_eq!(moved("X4 TO FOUR THREE ONE"), "1100 110 1\n");
    assert_eq!(moved("X4(2:3) TO THREE"), "1111 100 1\n");
    assert_eq!(moved("B\"0110\" TO FOUR MOVE FOUR TO THREE ONE"), "0110 011 0\n");
    // A table, by a subscript.
    let table = "01 T.\n  05 E OCCURS 3.\n    10 F PIC 1(4) BIT.\n01 I PIC 9 VALUE 2.";
    assert_eq!(shown(table, "    MOVE ZERO TO F(1) F(2) F(3)\n    MOVE B\"11\" TO F(I)\n    DISPLAY F(1) F(2) F(3)"), "000011000000\n");
}

/// MOVE of bit items to alphanumeric items, with conversion, also justified ones, and to alphanumeric-edited ones (HRLHLHPDFA02).
#[test]
fn move_from_bits_hrlhlhpdfa02() {
    let data = format!("{DATA}\n01 J PIC X(6) JUSTIFIED.\n01 ED PIC XXBXX.");
    let procedure = "    MOVE B\"1100\" TO FOUR\n    MOVE FOUR TO X6 J ED THREE\n    DISPLAY '[' X6 '] [' J '] [' ED '] ' THREE\n    MOVE B\"101\" TO X6\n    DISPLAY '[' X6 ']'\n    MOVE ZERO TO FOUR N X6\n    DISPLAY FOUR ' ' N ' ' X6";
    assert_eq!(shown(&data, procedure), "[1100  ] [  1100] [11 00] 110\n[101   ]\n0000 00 000000\n");
}

/// "An error is reported" if the content of an alphanumeric item has other characters than 0 and 1 (HRLHLHPDFA02).
#[test]
fn move_of_other_characters_stops_the_program_hrlhlhpdfa02() {
    let out = shown(DATA, "    MOVE '1 01' TO X4\n    DISPLAY 'BEFORE'\n    MOVE X4 TO FOUR\n    DISPLAY 'AFTER'");
    assert!(out.starts_with("BEFORE\n") && out.contains("only the characters 0 and 1 can be moved to a bit data item (HRLHLHPDFA02)") && !out.contains("AFTER"), "{out}");
}

/// The categories which the table of MOVE does not let go together (HRLHLHPDFA02), and reference modification, which bit data
/// items do not have (GUID-653C3E8B).
#[test]
fn moves_refused_hrlhlhpdfa02_guid_653c3e8b() {
    let to_bits = "this cannot be moved to FOUR, a bit data item: only a boolean or alphanumeric item";
    refused(DATA, "    MOVE N TO FOUR", to_bits);
    refused(DATA, "    MOVE 5 TO FOUR", to_bits);
    refused(DATA, "    MOVE SPACE TO FOUR", to_bits);
    refused(DATA, "    MOVE ALL '2' TO FOUR", to_bits);
    refused(DATA, "    MOVE AL TO FOUR", to_bits);
    refused(DATA, "    MOVE '10A' TO FOUR", "only the characters 0 and 1 can be moved to FOUR, a bit data item (HRLHLHPDFA02)");
    refused(&format!("{DATA}\n01 P USAGE POINTER."), "    MOVE P TO FOUR", "not supported: moving P to a bit data item");
    refused(DATA, "    MOVE FUNCTION UPPER-CASE(X4) TO FOUR", "not supported: moving what a function gives to FOUR, a bit data item");
    refused(DATA, "    MOVE FOUR TO N", "a boolean item cannot be moved to N");
    refused(DATA, "    MOVE FOUR TO AL", "a boolean item cannot be moved to AL");
    refused(DATA, "    MOVE B\"1\" TO N", "a boolean item cannot be moved to N");
    refused(DATA, "    MOVE FOUR(1:2) TO X6", "FOUR is a bit data item, which cannot have reference modification (GUID-653C3E8B)");
    refused(DATA, "    MOVE X4 TO FOUR(1:2)", "FOUR is a bit data item, which cannot have reference modification (GUID-653C3E8B)");
}

/// MOVE CORRESPONDING is a MOVE for each pair (HRLHLHPDFA02), also of items in a bit group.
#[test]
fn move_corresponding_hrlhlhpdfa02() {
    let data = "01 G1.\n  05 P PIC 1(4) BIT.\n  05 Q PIC X(3).\n01 G2.\n  05 P PIC X(5).\n  05 Q PIC 1(3) BIT.";
    let procedure = "    MOVE B\"1001\" TO P OF G1\n    MOVE '011' TO Q OF G1\n    MOVE CORRESPONDING G1 TO G2\n    DISPLAY '[' P OF G2 '] ' Q OF G2";
    assert_eq!(shown(data, procedure), "[1001 ] 011\n");
    refused("01 G1.\n  05 P PIC 1(4) BIT.\n01 G2.\n  05 P PIC 9(4).", "    MOVE CORRESPONDING G1 TO G2", "a boolean item cannot be moved to P");
}

/// A group is moved without conversion (HRLHLHPDFA02): the bytes of a bit item which has whole ones. Others, and boolean
/// literals, are the point UDT056, also in a comparison (HRLHLHPDF60A).
#[test]
fn bits_with_groups_are_the_point_udt056_hrlhlhpdfa02_hrlhlhpdf60a() {
    let data = format!("{DATA}\n01 W PIC 1(8) BIT.\n01 H.\n  05 H1 PIC X.");
    let procedure = "    MOVE 'A' TO H1\n    MOVE H TO W\n    DISPLAY W\n    MOVE B\"01000010\" TO W\n    MOVE W TO H\n    DISPLAY H";
    assert_eq!(shown(&data, procedure), "01000001\nB\n");
    for (procedure, place) in [
        ("MOVE H TO FOUR", "not supported: FOUR with an alphanumeric group: a MOVE of a group to it"),
        ("MOVE FOUR TO H", "not supported: FOUR with an alphanumeric group: a MOVE of it to a group"),
        ("MOVE B\"1\" TO H", "not supported: a boolean literal with an alphanumeric group: a MOVE of it to a group"),
        ("IF W = H CONTINUE END-IF", "not supported: W with an alphanumeric group: comparing it with H"),
        ("IF H = B\"1\" CONTINUE END-IF", "not supported: a boolean literal with an alphanumeric group: comparing it with H"),
        ("INITIALIZE G REPLACING BOOLEAN BY H", "not supported: FOUR with an alphanumeric group: a MOVE of a group to it"),
    ] {
        refused_at_every_level("UDT056", "", &data, &format!("    {procedure}"), place);
    }
}

/// Relation conditions: "testing for equal or not equal" (HHPTCHPTIP05), of operands of the same usage (HRLHLHPDF60A).
#[test]
fn comparisons_hhptchptip05_hrlhlhpdf60a() {
    let data = format!("{DATA}\n01 OTHER PIC 1(4) BIT.");
    let holds = |condition: &str| {
        let procedure = format!("    MOVE B\"1010\" TO FOUR OTHER\n    MOVE B\"111\" TO THREE\n    IF {condition}\n      DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF");
        shown(&data, &procedure) == "YES\n"
    };
    for (condition, expected) in [
        ("FOUR = B\"1010\"", true),
        ("FOUR = B\"1011\"", false),
        ("B\"1010\" = FOUR", true),
        ("FOUR NOT = B\"1011\"", true),
        ("FOUR EQUAL TO OTHER", true),
        ("FOUR = ZERO", false),
        ("THREE = ALL B\"1\"", true),
        ("FOUR = B\"0001\" OR B\"1010\"", true),
        ("NOT FOUR = OTHER", false),
    ] {
        assert_eq!(holds(condition), expected, "{condition}");
    }
    let equal = "can only be tested for equal or not equal (HHPTCHPTIP05)";
    for condition in ["FOUR > B\"0001\"", "FOUR NOT < OTHER", "FOUR >= ZERO"] {
        refused(&data, &format!("    IF {condition} CONTINUE END-IF"), equal);
    }
    let usage = "as the operands must have the same usage (HRLHLHPDF60A)";
    for condition in ["FOUR = X4", "FOUR = '1010'", "X4 = B\"1010\"", "FOUR = 5", "FOUR = SPACE", "B\"1\" = B\"1\""] {
        refused(&data, &format!("    IF {condition} CONTINUE END-IF"), usage);
    }
}

/// The point UDT055: operands of different lengths, as HRLHLHPDF60C extends the shorter one with spaces.
#[test]
fn comparison_of_other_lengths_is_the_point_udt055_hrlhlhpdf60c() {
    let data = format!("{DATA}\n01 L PIC 1(4) BIT VALUE B\"1010\".\n  88 L-ON VALUE B\"101\".");
    for condition in ["L = B\"101\"", "THREE = L", "L-ON"] {
        let source = fixed("", &data, &format!("    MOVE B\"101\" TO THREE\n    IF {condition}\n      DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF"));
        for level in ["refuse", "measured"] {
            let errors = lowered(&source, "MF", &[&format!("UDT055={level}")]).map(|_| ()).unwrap_err();
            let place = "not supported: comparing a bit data item with one or with a boolean literal of another length, of ";
            assert!(errors.iter().any(|e| e.starts_with(place) && e.contains("(UDT055 unspecified.data.bit-comparison-lengths-mf, unknown: ")), "{condition} {level}: {errors:?}");
        }
        let programs = lowered(&source, "MF", &["UDT055=unguaranteed"]);
        let notices: Vec<String> = programs.as_ref().unwrap()[0].unspecified_notices.iter().map(|n| n.code.to_string()).collect();
        assert_eq!(notices, ["UDT055"], "{condition}");
        assert_eq!(output(programs), "YES\n", "{condition}");
    }
    let source = fixed("", &data, "    IF L = B\"10101\"\n      DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF");
    assert_eq!(output(lowered(&source, "MF", &["UDT055=unguaranteed"])), "NO\n");
}

/// Condition-names of a bit item (HRLHLHPDF60I), with the values which its VALUE clause can have (HRLHLHPDF40R), and SET to TRUE.
#[test]
fn condition_names_hrlhlhpdf60i() {
    let data = "01 G.\n  05 FOUR PIC 1(4) BIT.\n    88 F-ON VALUE B\"1010\" B\"1111\".\n    88 F-OFF VALUE ZERO.\n    88 F-LONG VALUE B\"10101\".\n    88 F-RANGE VALUE B\"0001\" THRU B\"0011\".\n  05 REST PIC 1(4) BIT.\n01 T.\n  05 E OCCURS 2.\n    10 F PIC 1(2) BIT.\n      88 F-SET VALUE B\"11\".";
    let show = "    IF F-ON DISPLAY 'ON' END-IF\n    IF F-OFF DISPLAY 'OFF' END-IF\n";
    let procedure = format!("    MOVE B\"1001\" TO REST\n    SET F-OFF TO TRUE\n{show}    SET F-ON TO TRUE\n{show}    MOVE B\"1111\" TO FOUR\n{show}    DISPLAY FOUR REST\n    MOVE ZERO TO F(1) F(2)\n    SET F-SET(2) TO TRUE\n    IF F-SET(2) AND NOT F-SET(1) DISPLAY F(1) F(2) END-IF");
    assert_eq!(shown(data, &procedure), "OFF\nON\nON\n11111001\n0011\n");
    refused(data, "    SET F-LONG TO TRUE", "the VALUE is longer than the item");
    refused(data, "    IF F-RANGE CONTINUE END-IF", "can only be tested for equal or not equal (HHPTCHPTIP05)");
    refused("01 A1 PIC 1(4) BIT.\n  88 A-ON VALUE '1010'.", "    IF A-ON CONTINUE END-IF", "cannot be the VALUE of a bit data item, which is a boolean literal");
}

/// INITIALIZE gives boolean items ZEROES, and with REPLACING BOOLEAN what is after BY; FILLER items stay (HRLHLHPDF90B).
#[test]
fn initialize_hrlhlhpdf90b() {
    let data = "01 G.\n  05 A1 PIC X(2).\n  05 FOUR PIC 1(4) BIT.\n  05 FILLER PIC 1(3) BIT.\n  05 ONE PIC 1 BIT.\n  05 N PIC 9(2).\n01 X REDEFINES G PIC X(5).\n01 X1 PIC X VALUE '1'.\n01 H GROUP-USAGE BIT.\n  05 H1 PIC 1(2).\n  05 FILLER PIC 1(2).\n  05 H2 PIC 1(4).\n01 T.\n  05 E OCCURS 3.\n    10 F PIC 1(4) BIT.\n    10 F2 PIC X.";
    let after = |statement: &str, hex: &str| {
        let procedure = format!("    MOVE HIGH-VALUES TO X\n    {statement}\n    IF X = X'{hex}' DISPLAY 'YES' ELSE\n      DISPLAY FOUR ONE END-IF");
        assert_eq!(shown(data, &procedure), "YES\n", "{statement}");
    };
    after("INITIALIZE G", "20200E3030");
    after("INITIALIZE FOUR", "FFFF0FFFFF");
    after("INITIALIZE G REPLACING BOOLEAN DATA BY B\"1\"", "FFFF8FFFFF");
    after("INITIALIZE G REPLACING BOOLEAN DATA BY ZERO", "FFFF0EFFFF");
    after("INITIALIZE G REPLACING BOOLEAN DATA BY X1", "FFFF8FFFFF");
    after("INITIALIZE ONE REPLACING BOOLEAN DATA BY B\"0\"", "FFFFFEFFFF");
    after("INITIALIZE G REPLACING ALPHANUMERIC DATA BY 'Z'", "5A20FFFFFF");
    after("INITIALIZE G REPLACING NUMERIC DATA BY 0", "FFFFFF3030");
    let groups = "    MOVE ALL B\"1\" TO H F(1) F(2) F(3)\n    INITIALIZE H T\n    DISPLAY H F(1) F(2) F(3) '[' F2(3) ']'";
    assert_eq!(shown(data, groups), "00110000000000000000[ ]\n");
    refused(data, "    INITIALIZE G REPLACING BOOLEAN DATA BY 'XY'", "only the characters 0 and 1 can be moved to an item of the category BOOLEAN");
    refused(data, "    INITIALIZE G REPLACING BOOLEAN DATA BY N", "this cannot be moved to an item of the category BOOLEAN");
    // With DEPENDING ON all occurrences are set from 7.0 on; before, only as many as there are, which is not done for bits.
    let table = "01 N PIC 9 VALUE 2.\n01 T.\n  05 X PIC X.\n  05 E OCCURS 1 TO 3 DEPENDING ON N.\n    10 F PIC 1(4) BIT.";
    let all = fixed("NOFASTINIT", table, "    MOVE 3 TO N\n    MOVE HIGH-VALUES TO T\n    MOVE 2 TO N\n    INITIALIZE T\n    MOVE 3 TO N\n    IF T = X'200F0F0F' DISPLAY 'YES' END-IF");
    assert_eq!(output(lowered(&all, "MF", &[])), "YES\n");
    let errors = lowered(&all, "MF:VC-6.0", &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: INITIALIZE of T, which has bit data items and is of variable length")), "{errors:?}");
    // More than one statement can have.
    let table = "01 T.\n  05 E OCCURS 100001.\n    10 F PIC 1(4) BIT.";
    refused(table, "    INITIALIZE T", "not supported: INITIALIZE of more than 100000 bit data items");
    // FASTINIT, the default, copies the FILLER of the first element of a table.
    let table = "01 T.\n  05 E OCCURS 3.\n    10 F PIC 1(4) BIT.\n    10 FILLER PIC 1(4) BIT.";
    refused(table, "    INITIALIZE T", "not supported: INITIALIZE with FASTINIT of a table with a bit data item without a name (HRLHLHPDF90B)");
    let kept = "    MOVE HIGH-VALUES TO T\n    INITIALIZE T\n    IF T = X'0F0F0F' DISPLAY 'YES' END-IF";
    assert_eq!(output(lowered(&fixed("NOFASTINIT", table, kept), "MF", &[])), "YES\n");
}

/// The point UDT057: INIT-BY-TYPE does not name bit data items (GUID-FC6FFD2F). With a VALUE they have that.
#[test]
fn init_by_type_is_the_point_udt057_guid_fc6ffd2f() {
    refused_at_every_level("UDT057", "INIT-BY-TYPE", "01 A1 PIC 1(4) BIT.", "    DISPLAY 'RUNS'", "not supported: A1, a bit data item without a VALUE with INIT-BY-TYPE");
    let source = fixed("INIT-BY-TYPE", "01 A1 PIC 1(4) BIT VALUE B\"11\".", "    DISPLAY A1");
    assert_eq!(output(lowered(&source, "MF", &[])), "1100\n");
}

/// A bit item of a program around this one, which is GLOBAL.
#[test]
fn bits_of_the_program_around_hrlhlhpdf40q() {
    let lines = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G GLOBAL.\n  05 FOUR PIC 1(4) BIT VALUE B\"0110\".\n    88 F-ON VALUE B\"1110\".\nPROCEDURE DIVISION.\n    CALL 'IN1'\n    DISPLAY FOUR\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. IN1.\nPROCEDURE DIVISION.\n    IF FOUR = B\"0110\" SET F-ON TO TRUE END-IF\n    IF F-ON DISPLAY 'ON' END-IF.\nEND PROGRAM IN1.\nEND PROGRAM T.";
    let source: String = lines.lines().map(|l| format!("       {l}\n")).collect();
    assert_eq!(output(lowered(&source, "MF", &[])), "ON\n1110\n");
}

/// What is not executed yet is refused before the program runs, wherever the item is used.
#[test]
fn other_uses_are_refused_before_the_run_hrlhlhpdf40q_hrlhlhpdf40v() {
    let here = "not supported: FOUR here, as it has USAGE BIT (HRLHLHPDF40Q), and Cobaltite executes bit data items only in VALUE, MOVE,";
    for procedure in [
        "COMPUTE N = FOUR",
        "ADD 1 TO FOUR",
        "CALL 'SUB' USING FOUR",
        "STRING FOUR DELIMITED BY SIZE INTO X6",
        "INSPECT FOUR TALLYING N FOR ALL '1'",
        "EVALUATE FOUR WHEN ZERO CONTINUE END-EVALUATE",
        "IF FOUR IS NUMERIC CONTINUE END-IF",
        "IF FOUR IS ZERO CONTINUE END-IF",
        "ACCEPT FOUR",
        "DISPLAY FUNCTION LENGTH(FOUR)",
        "DISPLAY LENGTH OF FOUR",
    ] {
        refused(DATA, &format!("    {procedure}"), here);
    }
    refused(DATA, "    IF ONE DISPLAY 'ON' END-IF", "not supported: the bit data item ONE as a boolean condition (HHPTCHPTIP05), which Cobaltite does not execute yet");
    refused(DATA, "    COMPUTE FOUR = B\"1010\"", "not supported");
    refused(DATA, "    DISPLAY B\"1010\"", "not supported");
    refused("01 H GROUP-USAGE BIT.\n  05 H1 PIC 1(4).\n01 N PIC 9.", "    COMPUTE N = H", "not supported: H here, as it is a bit group (HRLHLHPDF40V)");
    let renames = "01 R.\n  05 A1 PIC X.\n  05 FOUR PIC 1(4) BIT.\n66 Z RENAMES A1 THRU FOUR.";
    refused(renames, "    DISPLAY Z", "not supported: Z here, as it starts or ends with the bit data item FOUR, whose bytes can have bits of other items (HHPFCHPERF1K)");
    refused_with("CHARSET\"EBCDIC\"", "01 FOUR PIC 1(4) BIT.", "    CONTINUE", "not supported: FOUR has USAGE BIT (HRLHLHPDF40Q), and boolean data items cannot be used with CHARSET\"EBCDIC\" (GUID-653C3E8B)");
    // A boolean item of USAGE DISPLAY (HRLHLHPDF40G).
    refused("01 A1 PIC 1(4).", "    DISPLAY A1", "not supported: A1 has the picture 1(4)");
}

/// Items whose place or length is not known, or not the same all the time (HHPFCHPERF1K, HRLHLHPDF40V), and one MOVE to a group
/// and other items of the record from which it comes (HRLHLHPDFA02).
#[test]
fn places_which_are_not_known_are_refused_hhpfchperf1k_hrlhlhpdf40v() {
    let data = "01 R.\n  05 A1 PIC 1(4) BIT.\n  05 C1 PIC 1(4) BIT.\n  05 D1 REDEFINES C1 PIC X.";
    refused(data, "    DISPLAY A1", "the length of R is not known: where D1 is cannot be shown: it redefines C1, which does not start at a byte");
    let data = "01 H GROUP-USAGE BIT.\n  05 A1 PIC 1(40).\n  05 B1 PIC 1(40).";
    let errors = lowered(&fixed("", data, "    DISPLAY A1"), "MF", &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with("the length of H is not known: ") && e.matches("is not known").count() == 1 && e.ends_with("(HRLHLHPDF40V)")), "{errors:?}");
    let data = "01 N PIC 9 VALUE 2.\n01 X6 PIC X(6).\n01 H GROUP-USAGE BIT.\n  05 B1 PIC 1(8) OCCURS 1 TO 3 DEPENDING ON N.";
    refused(data, "    MOVE H TO X6", "not supported: H, a bit data item whose place depends on an OCCURS DEPENDING ON");
}

/// What is sent is taken once, before the first receiver gets it, and its subscripts too (HRLHLHPDFA02): a receiver can be the
/// subscript, the item itself by REDEFINES, or a parameter at the same address.
#[test]
fn what_is_sent_is_taken_once_hrlhlhpdfa02() {
    let data = "01 T.\n  05 E PIC X(4) OCCURS 3.\n01 TE REDEFINES T PIC X(12).\n01 I PIC 9 VALUE 2.\n01 FOUR PIC 1(4) BIT.\n01 W PIC 1(8) BIT.\n01 WX REDEFINES W PIC X.\n01 X8 PIC X(8).\n01 H.\n  05 H1 PIC X.\n01 S PIC X(4) VALUE '1100'.\n01 SR REDEFINES S PIC X(4).\n01 BT.\n  05 BE PIC 1(8) BIT OCCURS 3.";
    let show = |procedure: &str| shown(data, &format!("    MOVE '111101010011' TO TE\n{procedure}"));
    // E(2) is 0101, which makes I 1.
    assert_eq!(show("    MOVE E(I) TO I FOUR\n    DISPLAY I ' ' FOUR"), "1 0101\n");
    assert_eq!(show("    MOVE E(I) TO FOUR I S\n    DISPLAY I ' ' FOUR ' ' S"), "1 0101 0101\n");
    // Without bit items too: whether a receiver starts within what is sent is told by E(2), not by the new I.
    assert_eq!(show("    MOVE E(I) TO I TE(2:4)\n    DISPLAY I ' ' TE"), "1 101011010011\n");
    let stopped = show("    MOVE E(I) TO I TE(6:4)\n    DISPLAY 'AFTER'");
    assert!(stopped.contains("starts within it, without BYTE-MODE-MOVE") && !stopped.contains("AFTER"), "{stopped}");
    // By another name of the same bytes.
    assert_eq!(show("    MOVE S TO SR FOUR\n    DISPLAY SR ' ' FOUR"), "1100 1100\n");
    assert_eq!(show("    MOVE S(2:2) TO SR FOUR\n    DISPLAY SR ' ' FOUR"), "10   1000\n");
    // A bit item with a subscript.
    let bits = "    MOVE B\"01000001\" TO BE(1) BE(3)\n    MOVE B\"01000010\" TO BE(2)\n";
    assert_eq!(show(&format!("{bits}    MOVE BE(I) TO W X8\n    DISPLAY W ' ' X8")), "01000010 01000010\n");
    assert_eq!(show(&format!("{bits}    MOVE BE(I) TO H\n    DISPLAY H")), "B\n");
    refused(data, "    MOVE W TO H X8", "not supported: one MOVE of W, a bit data item, to groups and to other items, as only to the others it is converted (HRLHLHPDFA02)");
    // Two parameters at one address.
    let lines = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S PIC X(4) VALUE '0110'.\nPROCEDURE DIVISION.\n    CALL 'IN1' USING S S\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. IN1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 FOUR PIC 1(4) BIT.\nLINKAGE SECTION.\n01 P PIC X(4).\n01 Q PIC X(2).\nPROCEDURE DIVISION USING P Q.\n    MOVE P(2:3) TO Q FOUR\n    DISPLAY P ' ' FOUR.\nEND PROGRAM IN1.\nEND PROGRAM T.";
    let source: String = lines.lines().map(|l| format!("       {l}\n")).collect();
    assert_eq!(output(lowered(&source, "MF", &[])), "1110 1100\n");
}

/// BINLIT (GUID-9B910ADC): b"" literals are numbers, which are refused, unless BINLIT"BOOLEAN" is given or an item of PICTURE 1 has
/// set it "at that point"; a later BINLIT"NUMERIC" counts again.
#[test]
fn binlit_guid_9b910adc() {
    let number = "not supported: B\"101\" as a number, which it is without BINLIT\"BOOLEAN\" or an item of PICTURE 1 before it, and after BINLIT\"NUMERIC\" (GUID-9B910ADC)";
    let (plain, bits, show) = ("01 X PIC X(3).", "01 X PIC X(3).\n01 A1 PIC 1(3) BIT.", "    MOVE B\"101\" TO X\n    DISPLAY X");
    let run = |options: &str, data: &str| output(lowered(&fixed(options, data, show), "MF", &[]));
    refused(plain, show, number);
    refused_with("BINLIT\"NUMERIC\"", plain, show, number);
    assert_eq!(run("BINLIT\"BOOLEAN\"", plain), "101\n");
    for options in ["", "BINLIT\"NUMERIC\"", "BINLIT\"BOOLEAN\""] {
        assert_eq!(run(options, bits), "101\n", "{options}");
    }
    // The item sets it, so its clauses can be in any order (HRLHLHPDF402), also after BINLIT"NUMERIC".
    let value_first = "01 A1 VALUE B\"101\" PIC 1(3) BIT.";
    for options in ["", "BINLIT\"NUMERIC\""] {
        assert_eq!(output(lowered(&fixed(options, value_first, "    DISPLAY A1"), "MF", &[])), "101\n", "{options}");
    }
    let source = fixed("", &format!("01 X PIC X.\n@SET BINLIT\"NUMERIC\"\n{value_first}"), "    DISPLAY A1").replace("       @", "      $");
    assert_eq!(output(lowered(&source, "MF", &[])), "101\n");
    // Before the item, and after a later directive, also for its VALUE and its condition-names.
    refused("01 X PIC X(3) VALUE B\"101\".\n01 A1 PIC 1(3) BIT.", "    DISPLAY X", number);
    let again = |data: &str, procedure: &str| fixed("", data, procedure).replace("       @", "      $");
    let data = "01 X PIC X(3).\n01 A1 PIC 1(3) BIT.\n@SET BINLIT\"NUMERIC\"\n  88 A-ON VALUE B\"101\".";
    for procedure in [show, "    IF A-ON CONTINUE END-IF", "    IF A1 = B\"101\" CONTINUE END-IF", "    MOVE ZERO TO A1\n    MOVE B\"101\" TO A1"] {
        let errors = lowered(&again(data, procedure), "MF", &[]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(number)), "{procedure}: {errors:?}");
    }
    let data = format!("{data}\n01 A2 PIC 1 BIT.");
    assert_eq!(output(lowered(&again(&data, show), "MF", &[])), "101\n");
    // The next program of the source: no page tells that what the item has set still counts.
    let next = fixed("", bits, show) + "       END PROGRAM T.\n" + &fixed("", plain, show).replace("PROGRAM-ID. T.", "PROGRAM-ID. U.");
    let errors = lowered(&next, "MF", &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(number)), "{errors:?}");
}

/// "The JUSTIFIED clause cannot be specified for boolean data items" (GUID-653C3E8B).
#[test]
fn justified_bits_are_refused_guid_653c3e8b() {
    let why = "has USAGE BIT, and JUSTIFIED cannot be specified for a boolean data item (GUID-653C3E8B)";
    refused("01 A1 PIC 1(4) BIT JUSTIFIED.", "    CONTINUE", &format!("A1 {why}"));
    refused("01 G.\n  05 A1 PIC 1(4) BIT.\n  05 B1 PIC 1(4) BIT JUSTIFIED.", "    CONTINUE", &format!("B1 {why}"));
}

/// A table whose occurrences do not start at a byte: its record has no place (UDT052), and with `unguaranteed` the table itself
/// has none for a statement (HHPFCHPERF1K).
#[test]
fn tables_within_bytes_hhpfchperf1k() {
    let data = "01 T.\n  05 E PIC 1(4) BIT OCCURS 4.\n  05 X PIC X VALUE 'x'.";
    refused(data, "    DISPLAY X", "(UDT052 unspecified.data.bit-table-occurrences-mf, unknown: ");
    let at = |procedure: &str| lowered(&fixed("", data, procedure), "MF", &["UDT052=unguaranteed"]);
    assert_eq!(output(at("    DISPLAY X")), "x\n");
    let errors = at("    DISPLAY E(1)").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: E, a bit data item, or bit group, in a table whose occurrences do not start at a byte")), "{errors:?}");
}
