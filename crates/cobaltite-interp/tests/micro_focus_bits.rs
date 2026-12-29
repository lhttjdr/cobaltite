//! Bit data items of Micro Focus, USAGE BIT (HRLHLHPDF40Q) and bit groups (HRLHLHPDF40V), from level 14 on, driven through
//! programs: VALUE, MOVE, relation conditions, condition-names, INITIALIZE and DISPLAY by "Manipulating Bits" (HHPTCHPTIP05 of
//! Visual COBOL 6.0 and 8.0, uyr1742952957772 of 11.0) and the pages of the statements, and boolean expressions. Where the bits are is tested in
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

/// SET TO FALSE gives a bit item the boolean literal of the FALSE phrase (HRLHLHPDFC03, HRLHLHPDF40R).
#[test]
fn set_to_false_hrlhlhpdfc03() {
    let data = "01 G.\n  05 REST PIC 1(7) BIT VALUE B\"1111111\".\n  05 ONE PIC 1 BIT VALUE B\"1\".\n    88 F-ON VALUE B\"1\" FALSE B\"0\".\n    88 F-LONG VALUE B\"1\" FALSE B\"00\".";
    assert_eq!(shown(data, "    SET F-ON TO FALSE\n    DISPLAY REST ONE\n    IF F-ON DISPLAY 'ON' END-IF\n    SET F-ON TO TRUE\n    DISPLAY REST ONE"), "11111110\n11111111\n");
    refused(data, "    SET F-LONG TO FALSE", "the VALUE is longer than the item");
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
        "ADD 1 TO FOUR",
        "COMPUTE N = FOUR + 1",
        "CALL 'SUB' USING FOUR",
        "STRING FOUR DELIMITED BY SIZE INTO X6",
        "INSPECT FOUR TALLYING N FOR ALL '1'",
        "IF FOUR IS NUMERIC CONTINUE END-IF",
        "IF FOUR IS ZERO CONTINUE END-IF",
        "ACCEPT FOUR",
        "DISPLAY FUNCTION LENGTH(FOUR)",
        "DISPLAY LENGTH OF FOUR",
    ] {
        refused(DATA, &format!("    {procedure}"), here);
    }
    // What BOOLEAN-OF-INTEGER gives is such an item (HRLHLHPDF910).
    let given = "not supported: FUNCTION BOOLEAN-OF-INTEGER(5 8) here, as it gives a boolean item of USAGE BIT (HRLHLHPDF910), and Cobaltite executes bit data items only in VALUE, MOVE,";
    for procedure in ["STRING FUNCTION BOOLEAN-OF-INTEGER(5 8)\n      DELIMITED BY SIZE INTO X6", "DISPLAY FUNCTION LENGTH(FUNCTION BOOLEAN-OF-INTEGER(5 8))"] {
        refused(DATA, &format!("    {procedure}"), given);
    }
    refused(DATA, "    DISPLAY B\"1010\"", "not supported");
    refused("01 H GROUP-USAGE BIT.\n  05 H1 PIC 1(4).\n01 N PIC 9.", "    ADD H TO N", "not supported: H here, as it is a bit group (HRLHLHPDF40V)");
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
    // Without bit items too: whether a receiver starts within what is sent is told by E(2), not by the new I. One which starts before it is
    // the point URR061 (HRLHLHDPF60RU031), and nothing was moved.
    let before = "    MOVE E(I) TO I TE(2:4)\n    DISPLAY I ' ' TE";
    let refused_there = show(before);
    assert!(refused_there.contains("MOVE with E and TE, which share storage") && refused_there.contains("(URR061 ") && !refused_there.contains("1 1010"), "{refused_there}");
    let accepted = |procedure: &str| output(lowered(&fixed("", data, &format!("    MOVE '111101010011' TO TE\n{procedure}")), "MF", &["URR061=unguaranteed"]));
    assert_eq!(accepted(before), "1 101011010011\n");
    let stopped = show("    MOVE E(I) TO I TE(6:4)\n    DISPLAY 'AFTER'");
    assert!(stopped.contains("starts within it, without BYTE-MODE-MOVE") && !stopped.contains("AFTER"), "{stopped}");
    // By another name of the same bytes, which is another data description entry: URR061 too.
    for (from, shown) in [("S", "1100 1100\n"), ("S(2:2)", "10   1000\n")] {
        let moves = format!("    MOVE {from} TO SR FOUR\n    DISPLAY SR ' ' FOUR");
        assert!(show(&moves).contains("MOVE with S and SR, which share storage"), "{from}");
        assert_eq!(accepted(&moves), shown, "{from}");
    }
    // A bit item with a subscript.
    let bits = "    MOVE B\"01000001\" TO BE(1) BE(3)\n    MOVE B\"01000010\" TO BE(2)\n";
    assert_eq!(show(&format!("{bits}    MOVE BE(I) TO W X8\n    DISPLAY W ' ' X8")), "01000010 01000010\n");
    assert_eq!(show(&format!("{bits}    MOVE BE(I) TO H\n    DISPLAY H")), "B\n");
    refused(data, "    MOVE W TO H X8", "not supported: one MOVE of W, a bit data item, to groups and to other items, as only to the others it is converted (HRLHLHPDFA02)");
    // Two parameters at one address.
    let lines = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S PIC X(4) VALUE '0110'.\nPROCEDURE DIVISION.\n    CALL 'IN1' USING S S\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. IN1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 FOUR PIC 1(4) BIT.\nLINKAGE SECTION.\n01 P PIC X(4).\n01 Q PIC X(2).\nPROCEDURE DIVISION USING P Q.\n    MOVE P(2:3) TO Q FOUR\n    DISPLAY P ' ' FOUR.\nEND PROGRAM IN1.\nEND PROGRAM T.";
    let source: String = lines.lines().map(|l| format!("       {l}\n")).collect();
    assert!(output(lowered(&source, "MF", &[])).contains("MOVE with P and Q, which share storage"));
    assert_eq!(output(lowered(&source, "MF", &["URR061=unguaranteed"])), "1110 1100\n");
}

/// BINLIT (GUID-9B910ADC): b"" literals are numbers, which are refused as text (UDI083) and as booleans, unless BINLIT"BOOLEAN" is given or an item of PICTURE 1 has
/// set it "at that point"; a later BINLIT"NUMERIC" counts again.
#[test]
fn binlit_guid_9b910adc() {
    let number = "as a number, which it is without BINLIT\"BOOLEAN\" or an item of PICTURE 1 before it, and after BINLIT\"NUMERIC\" (GUID-9B910ADC)";
    let text = "(UDI083 unspecified.directives.binlit-numeric-size";
    let (plain, bits, show) = ("01 X PIC X(3).", "01 X PIC X(3).\n01 A1 PIC 1(3) BIT.", "    MOVE B\"101\" TO X\n    DISPLAY X");
    let run = |options: &str, data: &str| output(lowered(&fixed(options, data, show), "MF", &[]));
    refused(plain, show, text);
    refused_with("BINLIT\"NUMERIC\"", plain, show, text);
    assert_eq!(run("BINLIT\"BOOLEAN\"", plain), "101\n");
    for options in ["", "BINLIT\"NUMERIC\"", "BINLIT\"BOOLEAN\""] {
        assert_eq!(run(options, bits), "101\n", "{options}");
    }
    // Inside a program which has no PICTURE 1: from the directive on.
    let turned = |procedure: &str| fixed("", plain, procedure).replace("       @", "      $");
    assert_eq!(output(lowered(&turned(&format!("@SET BINLIT\"BOOLEAN\"\n{show}")), "MF", &[])), "101\n");
    let errors = lowered(&turned(&format!("{show}\n@SET BINLIT\"BOOLEAN\"\n{show}")), "MF", &[]).map(|_| ()).unwrap_err();
    assert!(errors.len() == 1 && errors[0].contains(text), "{errors:?}");
    // The item sets it, so its clauses can be in any order (HRLHLHPDF402), also after BINLIT"NUMERIC".
    let value_first = "01 A1 VALUE B\"101\" PIC 1(3) BIT.";
    for options in ["", "BINLIT\"NUMERIC\""] {
        assert_eq!(output(lowered(&fixed(options, value_first, "    DISPLAY A1"), "MF", &[])), "101\n", "{options}");
    }
    let source = fixed("", &format!("01 X PIC X.\n@SET BINLIT\"NUMERIC\"\n{value_first}"), "    DISPLAY A1").replace("       @", "      $");
    assert_eq!(output(lowered(&source, "MF", &[])), "101\n");
    // Before the item, and after a later directive, also for its VALUE and its condition-names.
    refused("01 X PIC X(3) VALUE B\"101\".\n01 A1 PIC 1(3) BIT.", "    DISPLAY X", text);
    let again = |data: &str, procedure: &str| fixed("", data, procedure).replace("       @", "      $");
    let data = "01 X PIC X(3).\n01 A1 PIC 1(3) BIT.\n@SET BINLIT\"NUMERIC\"\n  88 A-ON VALUE B\"101\".";
    for (procedure, why) in [(show, text), ("    IF A-ON CONTINUE END-IF", number), ("    IF A1 = B\"101\" CONTINUE END-IF", number), ("    MOVE ZERO TO A1\n    MOVE B\"101\" TO A1", number)] {
        let errors = lowered(&again(data, procedure), "MF", &[]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{procedure}: {errors:?}");
    }
    let data = format!("{data}\n01 A2 PIC 1 BIT.");
    assert_eq!(output(lowered(&again(&data, show), "MF", &[])), "101\n");
    // The next program of the source: no page tells that what the item has set still counts.
    let next = fixed("", bits, show) + "       END PROGRAM T.\n" + &fixed("", plain, show).replace("PROGRAM-ID. T.", "PROGRAM-ID. U.");
    let errors = lowered(&next, "MF", &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(text)), "{errors:?}");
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

/// Two items of 4 positions, 1100 and 1010, one of 8 and two of 1, 1 and 0.
const EXPRESSIONS: &str = "01 A PIC 1(4) BIT VALUE B\"1100\".\n01 B PIC 1(4) BIT VALUE B\"1010\".\n01 R PIC 1(4) BIT.\n01 W PIC 1(8) BIT VALUE B\"00000101\".\n01 ONE PIC 1 BIT VALUE B\"1\".\n01 NIL PIC 1 BIT VALUE B\"0\".\n01 X4 PIC X(4) VALUE '1100'.\n01 N PIC 9(4) VALUE 5.\n01 C PIC 9(4) COMP-5 VALUE 5.\n01 S PIC X(20).";

/// COMPUTE of a boolean expression (HRLHLHPDF809, format 2), with the order of the operators (HRLHLPDF603U007). It is computed
/// once and moved to each receiver by the rules of MOVE (HRLHLHPDFA02).
#[test]
fn compute_hrlhlhpdf809_hrlhlpdf603u007() {
    for (expression, expected) in [
        ("A B-AND B", "1000"),
        ("A B-OR B", "1110"),
        ("A B-XOR B", "0110"),
        ("A B-EXOR B", "0110"),
        ("B-NOT A", "0011"),
        ("B\"1010\"", "1010"),
        ("(A)", "1100"),
        ("ZERO", "0000"),
        ("A B-AND ALL B\"01\"", "0100"),
        ("ALL B\"01\" B-OR A", "1101"),
        ("A B-OR ZERO", "1100"),
        ("A B-AND B-NOT ZERO", "1100"),
        ("A B-AND B-NOT ALL B\"01\"", "1000"),
        ("A B-OR B B-AND B\"0110\"", "1110"),
        ("(A B-OR B) B-AND B\"0110\"", "0110"),
        ("A B-OR B B-XOR B\"1110\"", "1100"),
        ("A B-XOR B B-AND B\"0110\"", "1110"),
        ("B-NOT A B-AND B", "0010"),
        ("B-NOT (A B-AND B)", "0111"),
        ("A B-AND FUNCTION BOOLEAN-OF-INTEGER(5 4)", "0100"),
        ("FUNCTION BOOLEAN-OF-INTEGER(N N)", "0010"),
    ] {
        assert_eq!(shown(EXPRESSIONS, &format!("    COMPUTE R = {expression}\n    DISPLAY R")), format!("{expected}\n"), "{expression}");
    }
    // Computed once, though A is changed by the first MOVE; the longer receiver has zeros on the right, the shorter one is cut.
    assert_eq!(shown(EXPRESSIONS, "    COMPUTE A W ONE B = A B-XOR B\n    DISPLAY A ' ' W ' ' ONE ' ' B"), "0110 01100000 0 0110\n");
    assert_eq!(shown(EXPRESSIONS, "    COMPUTE W = A\n    DISPLAY W"), "11000000\n");
}

#[test]
fn compute_refused_hrlhlhpdf809() {
    for (statement, why) in [
        ("COMPUTE R = ALL B\"10\"", "cannot be solely an ALL literal (HRLHLHPDF809)"),
        ("COMPUTE N = A B-AND B", "N is no boolean data item, which a COMPUTE of a boolean expression has to have there (HRLHLHPDF809)"),
        ("COMPUTE R X4 = A B-AND B", "X4 is no boolean data item, which a COMPUTE of a boolean expression has to have there (HRLHLHPDF809)"),
        ("COMPUTE R = N + 1", "N + 1 is no boolean expression, which COMPUTE has to have for R, a bit data item (HRLHLHPDF809)"),
        ("COMPUTE R = X4", "X4 is no boolean expression, which COMPUTE has to have for R, a bit data item (HRLHLHPDF809)"),
        ("COMPUTE R = C B-AND 1", "C B-AND 1 is no boolean expression, which COMPUTE has to have for R, a bit data item (HRLHLHPDF809)"),
        ("COMPUTE R ROUNDED = A B-AND B", "ROUNDED and SIZE ERROR are of the arithmetic COMPUTE"),
        ("COMPUTE R = A B-AND B ON SIZE ERROR CONTINUE END-COMPUTE", "ROUNDED and SIZE ERROR are of the arithmetic COMPUTE"),
        ("COMPUTE R = A B-AND C", "C cannot be with a boolean operand: the operands of B-AND, B-OR, B-XOR and B-NOT are COMP-5 and COMP-X items and numeric literals (HRLHLPDF603S002), or all boolean"),
        ("COMPUTE R = 1 B-OR A", "1 cannot be with a boolean operand"),
        ("COMPUTE R = ALL B\"10\" B-AND ZERO", "as ALL and ZERO have the length of the operand which they are with, and none here has one which is known before the program runs (HRLHLHPDF809)"),
        ("COMPUTE R = ZERO B-OR FUNCTION BOOLEAN-OF-INTEGER(5 N)", "as ALL and ZERO have the length of the operand which they are with"),
        ("COMPUTE R = B-NOT B-NOT A", "a unary operator cannot follow another one (HRLHLPDF603S003)"),
        ("ADD A TO N", "not supported: A here, as it has USAGE BIT (HRLHLHPDF40Q)"),
    ] {
        refused(EXPRESSIONS, &format!("    {statement}"), why);
    }
}

/// The point UDT070: no page tells what an operator does with operands of different lengths, or of one which is known only when
/// the program runs.
#[test]
fn expressions_of_other_lengths_are_the_point_udt070_hrlhlhpdf809() {
    for (expression, lengths, expected) in [
        ("W B-OR A", "8 and 4", "11000101\n"),
        ("A B-XOR W", "4 and 8", "11000101\n"),
        ("W B-AND FUNCTION BOOLEAN-OF-INTEGER(5 N)", "8 and a varying number of", "00000000\n"),
        ("FUNCTION BOOLEAN-OF-INTEGER(5 N) B-OR W", "a varying number of and 8", "00101101\n"),
    ] {
        let source = fixed("", EXPRESSIONS, &format!("    DISPLAY 'BEFORE'\n    COMPUTE W = {expression}\n    DISPLAY W"));
        for level in ["refuse", "measured"] {
            let errors = lowered(&source, "MF", &[&format!("UDT070={level}")]).map(|_| ()).unwrap_err();
            let place = format!("not supported: {expression}, a boolean expression with operands of {lengths} positions (UDT070 ");
            assert!(errors.iter().any(|e| e.starts_with(&place)), "{expression} {level}: {errors:?}");
        }
        let programs = lowered(&source, "MF", &["UDT070=unguaranteed"]);
        assert_eq!(programs.as_ref().unwrap()[0].unspecified_notices.iter().map(|n| n.code.to_string()).collect::<Vec<_>>(), ["UDT070"]);
        assert_eq!(output(programs), format!("BEFORE\n{expected}"), "{expression}");
    }
}

/// "If BIT-ITEM": an item of one position is a condition (HHPTCHPTIP05), and so is an expression of one (HRLHLHPDF903).
#[test]
fn boolean_conditions_hhptchptip05_hrlhlhpdf903() {
    for (condition, expected) in [
        ("ONE", true),
        ("NIL", false),
        ("NOT NIL", true),
        ("(ONE)", true),
        ("ONE AND NOT NIL", true),
        ("ONE B-AND NIL", false),
        ("ONE B-OR NIL", true),
        ("(ONE B-XOR ONE) B-OR NIL", false),
        ("B-NOT NIL", true),
        ("NOT B-NOT NIL OR N = 4", false),
        ("NIL OR ONE B-EXOR NIL AND N = 5", true),
        ("FUNCTION BOOLEAN-OF-INTEGER(N 1)", true),
    ] {
        let procedure = format!("    IF {condition}\n      DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF");
        assert_eq!(shown(EXPRESSIONS, &procedure), if expected { "YES\n" } else { "NO\n" }, "{condition}");
    }
    assert_eq!(shown(EXPRESSIONS, "    PERFORM UNTIL NIL\n      DISPLAY 'IN'\n      MOVE ONE TO NIL\n    END-PERFORM"), "IN\n");
    let one = "is no condition: of boolean data items and expressions only one of one position is (HHPTCHPTIP05, HRLHLHPDF903)";
    refused(EXPRESSIONS, "    IF A CONTINUE END-IF", &format!("A {one}"));
    refused(EXPRESSIONS, "    IF A B-AND B CONTINUE END-IF", &format!("A B-AND B {one}"));
    refused(EXPRESSIONS, "    IF FUNCTION BOOLEAN-OF-INTEGER(5 N) CONTINUE END-IF", one);
    refused(EXPRESSIONS, "    IF C B-AND 1 CONTINUE END-IF", "C B-AND 1 is not a condition, as its operands are not boolean (HRLHLHPDF903)");
}

/// EVALUATE (HRLHLHPDF903): a boolean value of one position with TRUE or FALSE is a condition; others are compared.
#[test]
fn evaluate_hrlhlhpdf903() {
    for (subject, object, expected) in [
        ("TRUE", "ONE", true),
        ("TRUE", "NIL", false),
        ("TRUE", "NOT NIL", true),
        ("TRUE", "(ONE)", true),
        ("TRUE", "ONE B-AND NIL", false),
        ("TRUE", "NOT ONE B-AND NIL", true),
        ("TRUE", "ONE B-AND ONE AND N = 5", true),
        ("TRUE", "A B-AND B = B\"1000\"", true),
        ("FALSE", "NIL", true),
        ("FALSE", "ONE B-OR NIL", false),
        ("ONE", "TRUE", true),
        ("ONE", "FALSE", false),
        ("NIL", "FALSE", true),
        ("ONE B-AND NIL", "FALSE", true),
        ("ONE", "B\"1\"", true),
        ("A", "B\"1100\"", true),
        ("A", "B", false),
        ("A", "NOT B", true),
        ("(A)", "(A)", true),
        ("A", "ZERO", false),
        ("NIL", "ZERO", true),
        ("A", "= B\"1100\"", true),
        ("A", "NOT = B\"1100\"", false),
        ("A", "A B-OR B\"0100\"", true),
        ("A", "NOT A B-AND B", true),
        ("A B-AND B", "B\"1000\"", true),
        ("A B-AND B ALSO N", "B\"1000\" ALSO 5", true),
    ] {
        let procedure = format!("    EVALUATE {subject}\n      WHEN {object} DISPLAY 'YES'\n      WHEN OTHER DISPLAY 'NO' END-EVALUATE");
        assert_eq!(shown(EXPRESSIONS, &procedure), if expected { "YES\n" } else { "NO\n" }, "{subject}: {object}");
    }
    for (subject, object, why) in [
        ("A", "B\"0001\" THRU B\"0011\"", "can only be tested for equal or not equal (HHPTCHPTIP05)"),
        ("A", "POSITIVE", "can only be tested for equal or not equal (HHPTCHPTIP05)"),
        ("A", "X4", "as the operands must have the same usage (HRLHLHPDF60A)"),
        ("TRUE", "A", "A is no condition: of boolean data items and expressions only one of one position is"),
        ("A", "TRUE", "a condition cannot be compared with a value"),
    ] {
        refused(EXPRESSIONS, &format!("    EVALUATE {subject}\n      WHEN {object} CONTINUE END-EVALUATE"), why);
    }
}

/// Relation conditions with expressions (HRLHLHPDF60A), and the point UDT055 for other lengths.
#[test]
fn comparisons_of_expressions_hrlhlhpdf60a() {
    for (condition, expected) in [
        ("A B-AND B = B\"1000\"", true),
        ("B\"1000\" = A B-AND B", true),
        ("(A) = B", false),
        ("A = (A B-OR B) B-AND A", true),
        ("A B-AND B NOT = ZERO", true),
        ("A B-AND ALL B\"01\" = ALL B\"01\"", false),
        ("B = FUNCTION BOOLEAN-OF-INTEGER(10 4)", true),
    ] {
        let procedure = format!("    IF {condition}\n      DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF");
        assert_eq!(shown(EXPRESSIONS, &procedure), if expected { "YES\n" } else { "NO\n" }, "{condition}");
    }
    refused(EXPRESSIONS, "    IF A B-AND B > ZERO CONTINUE END-IF", "can only be tested for equal or not equal (HHPTCHPTIP05)");
    refused(EXPRESSIONS, "    IF A B-AND B = X4 CONTINUE END-IF", "as the operands must have the same usage (HRLHLHPDF60A)");
    for (condition, lengths, expected) in [
        ("A B-AND B = B\"1\"", "4 and 1", "YES\n"),
        ("A B-AND B = B\"10001\"", "4 and 5", "NO\n"),
        ("FUNCTION BOOLEAN-OF-INTEGER(5 N) = B\"00101\"", "a varying number of and 5", "YES\n"),
        ("A = FUNCTION BOOLEAN-OF-INTEGER(24 N)", "4 and a varying number of", "YES\n"),
    ] {
        let source = fixed("", EXPRESSIONS, &format!("    IF {condition}\n      DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF"));
        let errors = lowered(&source, "MF", &[]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("of another length, of {lengths} positions (UDT055 "))), "{condition}: {errors:?}");
        assert_eq!(output(lowered(&source, "MF", &["UDT055=unguaranteed"])), expected, "{condition}");
    }
}

/// INTEGER-OF-BOOLEAN of a boolean data item (HRLHLHPDF911), also of an expression.
#[test]
fn integer_of_boolean_hrlhlhpdf911() {
    for (argument, expected) in [("W", "0005"), ("A", "0012"), ("A B-AND B", "0008"), ("B-NOT A", "0003"), ("ONE", "0001")] {
        assert_eq!(shown(EXPRESSIONS, &format!("    COMPUTE N = FUNCTION INTEGER-OF-BOOLEAN({argument})\n    DISPLAY N")), format!("{expected}\n"), "{argument}");
    }
    assert_eq!(shown(EXPRESSIONS, "    COMPUTE N = FUNCTION INTEGER-OF-BOOLEAN(W) * 2 + 1\n    DISPLAY N"), "0011\n");
    for argument in ["X4", "N", "5", "ZERO", "ALL B\"10\"", "C B-AND 1"] {
        refused(EXPRESSIONS, &format!("    COMPUTE N = FUNCTION INTEGER-OF-BOOLEAN({argument})"), &format!("{argument} is no boolean data item, which argument-1 of INTEGER-OF-BOOLEAN has to be (HRLHLHPDF911)"));
    }
    refused(EXPRESSIONS, "    COMPUTE N = FUNCTION INTEGER-OF-BOOLEAN(A B)", "INTEGER-OF-BOOLEAN needs 1 arguments");
}

/// BOOLEAN-OF-INTEGER (HRLHLHPDF910): "a positive integer", "a positive nonzero integer", and where argument-2 is a literal.
#[test]
fn boolean_of_integer_refused_hrlhlhpdf910() {
    let of = |arguments: &str| format!("    MOVE FUNCTION BOOLEAN-OF-INTEGER({arguments}) TO W");
    for (arguments, why) in [
        ("-1 8", "argument-1 of BOOLEAN-OF-INTEGER has to be a positive integer (HRLHLHPDF910)"),
        ("1.5 8", "BOOLEAN-OF-INTEGER needs integers"),
        ("'5' 8", "not a number"),
        ("5 0", "argument-2 of BOOLEAN-OF-INTEGER has to be a positive nonzero integer (HRLHLHPDF910)"),
        ("5 -1", "argument-2 of BOOLEAN-OF-INTEGER has to be a positive nonzero integer (HRLHLHPDF910)"),
        ("5 1.5", "BOOLEAN-OF-INTEGER needs integers"),
        ("5 65", "argument-2 of BOOLEAN-OF-INTEGER is 65, and a boolean item has 64 positions at most (HRLHLHPDF40G)"),
        ("5", "BOOLEAN-OF-INTEGER needs 2 arguments"),
    ] {
        refused(EXPRESSIONS, &of(arguments), why);
    }
    let literal = "argument-2 of BOOLEAN-OF-INTEGER has to be a numeric literal in an expression with B-NOT, and in the argument of INTEGER-OF-BOOLEAN (HRLHLHPDF910)";
    refused(EXPRESSIONS, "    COMPUTE W = B-NOT FUNCTION BOOLEAN-OF-INTEGER(5 N)", literal);
    refused(EXPRESSIONS, "    COMPUTE N = FUNCTION INTEGER-OF-BOOLEAN(\n      FUNCTION BOOLEAN-OF-INTEGER(5 N))", literal);
    refused(EXPRESSIONS, "    COMPUTE N = FUNCTION INTEGER-OF-BOOLEAN(W B-AND\n      FUNCTION BOOLEAN-OF-INTEGER(5 N))", literal);
    // A B-NOT in the argument of another function is not in the same expression: 250, in 5 positions.
    let inner = "    COMPUTE W = FUNCTION BOOLEAN-OF-INTEGER(\n      FUNCTION INTEGER-OF-BOOLEAN(B-NOT W) N)\n    DISPLAY W";
    assert_eq!(shown(EXPRESSIONS, inner), "11010000\n");
    let constant = format!("78 EIGHT VALUE 8.\n{EXPRESSIONS}");
    assert_eq!(shown(&constant, "    COMPUTE W = B-NOT FUNCTION BOOLEAN-OF-INTEGER(5 EIGHT)\n    DISPLAY W"), "11111010\n");
    refused(EXPRESSIONS, "    MOVE FUNCTION BOOLEAN-OF-INTEGER(5 8)(1:2) TO S", "BOOLEAN-OF-INTEGER gives a bit data item, which cannot have reference modification (GUID-653C3E8B)");
    // A boolean value: to alphanumeric items, not to numeric ones or groups (HRLHLHPDFA02).
    assert_eq!(shown(EXPRESSIONS, "    MOVE FUNCTION BOOLEAN-OF-INTEGER(5 8) TO S\n    DISPLAY S"), "00000101            \n");
    refused(EXPRESSIONS, "    MOVE FUNCTION BOOLEAN-OF-INTEGER(5 8) TO N", "a boolean item cannot be moved to N");
    refused(&format!("{EXPRESSIONS}\n01 G.\n  05 G1 PIC X(8)."), "    MOVE FUNCTION BOOLEAN-OF-INTEGER(5 8) TO G", "not supported: a boolean value with an alphanumeric group: a MOVE of it to a group (UDT056 ");
}

/// The point UDT071: "a positive integer" without "nonzero" (HRLHLHPDF910). As an item it is told when it is 0
/// (STF-380 of `strings_cases.txt`).
#[test]
fn boolean_of_zero_is_the_point_udt071_hrlhlhpdf910() {
    let source = fixed("", EXPRESSIONS, "    MOVE FUNCTION BOOLEAN-OF-INTEGER(0 8) TO W\n    DISPLAY W");
    for level in ["refuse", "measured"] {
        let errors = lowered(&source, "MF", &[&format!("UDT071={level}")]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: BOOLEAN-OF-INTEGER of 0 (UDT071 ")), "{level}: {errors:?}");
    }
    assert_eq!(output(lowered(&source, "MF", &["UDT071=unguaranteed"])), "00000000\n");
}
