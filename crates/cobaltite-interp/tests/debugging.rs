//! Programs WITH DEBUGGING MODE. For GnuCOBOL all of it is what cobc 3.2 makes of
//! them, where this does not say otherwise, and for IBM what is in its manual.

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::Dialect;

/// `executing`: whether debugging lines are text in these programs.
fn lowered_if(source: &str, dialect: Dialect, executing: bool) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, executing, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
    // DISPLAY shows numbers so that they can be read.
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let rules: std::sync::Arc<_> = rules.into();
    let options = cobaltite_semantics::Options { rules: rules.clone(), ..cobaltite_semantics::Options::of(Dialect::GnuCobol) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_if(source, dialect, true)
}

/// What it displays, and then what is wrong, if anything.
fn outcome_with(source: &str, dialect: Dialect, debugging: bool, described: Option<&mut Described>) -> String {
    let mut out = Vec::new();
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging, mcs: None, described, terminal: None };
    let programs = lowered(source, dialect).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let result = run_in(&programs, world);
    let mut text = String::from_utf8(out).unwrap();
    match result {
        Err(Failure::Program { text: wrong, .. }) => text += &wrong,
        Err(other) => panic!("{other}"),
        Ok(_) => {}
    }
    text
}

fn outcome(source: &str, dialect: Dialect, debugging: bool) -> String {
    outcome_with(source, dialect, debugging, None)
}

const MODE: &str = "X WITH DEBUGGING MODE";

/// Its first line of data is line 8, and `sections` starts 3 lines after the data.
fn program(computer: &str, data: &str, sections: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. {computer}.\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nDECLARATIVES.\n{sections}\nEND DECLARATIVES.\n{procedure}\n"
    )
}

#[track_caller]
fn refused(source: &str, dialect: Dialect, expected: &str) {
    let errors = lowered(source, dialect).map(|_| ()).expect_err(source);
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}\n{source}");
}

#[test]
fn debugging_lines() {
    let source = |computer: &str, lines: &str| {
        format!(
            "ID DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. {computer}.\n\
             PROCEDURE DIVISION.\n{lines}\nDISPLAY 1.\n"
        )
    };
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        // The switch is not for them.
        for debugging in [false, true] {
            for lines in ["D DISPLAY 2.", ">>D DISPLAY 2.", "D DISPLAY\nD 2."] {
                assert_eq!(outcome(&source("X", lines), dialect, debugging), "1\n", "{lines}");
                assert_eq!(outcome(&source(MODE, lines), dialect, debugging), "2\n1\n", "{lines}");
            }
        }
        let refused = lowered_if(&source(MODE, "D DISPLAY 2."), dialect, false).err();
        assert_eq!(refused, Some(vec!["not supported: debugging lines in a program WITH DEBUGGING MODE".to_string()]));
    }
    // For cobc the clause is also for the programs after it.
    let two = format!("{}CALL 'U'.\nEND PROGRAM T.\nID DIVISION.\nPROGRAM-ID. U.\nPROCEDURE DIVISION.\nD DISPLAY 3.\n", source(MODE, ""));
    assert_eq!(outcome(&two, Dialect::GnuCobol, false), "1\n3\n");
    // The manual of IBM has it for one program.
    refused(&two, Dialect::Ibm, "debugging lines in a program which follows one WITH DEBUGGING MODE");
}

const PROCEDURES: &str = "DS SECTION. USE FOR DEBUGGING ON ALL PROCEDURES.
DP. DISPLAY DEBUG-LINE '|' DEBUG-NAME (1:4) '|' DEBUG-CONTENTS (1:13) '|'.
    PERFORM DQ.
    GO TO DR.
DQ. ADD 1 TO N.
DR. CONTINUE.";

const STATEMENTS: &str = "MAIN SECTION.
M1. PERFORM P1.
    PERFORM P1 THRU P2 2 TIMES.
    ALTER A1 TO A2.
    GO TO A1.
P1. CONTINUE.
P2. DISPLAY 'P2'.
A1. GO TO P2.
A2. GO TO A4 A3 DEPENDING ON W.
A3. IF N = 0 DISPLAY 'OFF'.
A4. CONTINUE.
S2 SECTION.
L1. STOP RUN.";

const DATA: &str = "01 N PIC 99 VALUE 0.\n01 W PIC 9 VALUE 3.";

#[test]
fn procedures() {
    let text = program(MODE, DATA, PROCEDURES, STATEMENTS);
    let gnucobol = "      |MAIN|START PROGRAM|
      |M1  |START PROGRAM|
    20|P1  |PERFORM LOOP |
    21|P1  |PERFORM LOOP |
    24|P2  |FALL THROUGH |
P2
    25|P1  |FALL THROUGH |
    24|P2  |FALL THROUGH |
P2
    22|A1  |A2           |
    23|A1  |             |
    23|A2  |             |
    27|A3  |FALL THROUGH |
    28|A4  |FALL THROUGH |
    29|S2  |FALL THROUGH |
    29|L1  |FALL THROUGH |
";
    // Here each time that PERFORM performs something counts, the header of a section
    // is something to go through, and a GO TO is one even if it was altered.
    let ibm = "000019|MAIN|START PROGRAM|
000019|M1  |FALL THROUGH |
000020|P1  |PERFORM LOOP |
000021|P1  |PERFORM LOOP |
000024|P2  |FALL THROUGH |
P2
000021|P1  |PERFORM LOOP |
000024|P2  |FALL THROUGH |
P2
000022|A1  |A2           |
000023|A1  |             |
000026|A2  |             |
000027|A3  |FALL THROUGH |
000028|A4  |FALL THROUGH |
000029|S2  |FALL THROUGH |
000030|L1  |FALL THROUGH |
";
    for (dialect, expected) in [(Dialect::GnuCobol, gnucobol), (Dialect::Ibm, ibm)] {
        assert_eq!(outcome(&text, dialect, true), expected);
        assert_eq!(outcome(&text, dialect, false), "P2\nP2\nOFF\n");
        // Without the clause the sections are comments.
        let without = program("X", DATA, PROCEDURES, STATEMENTS);
        assert_eq!(outcome(&without, dialect, true), "P2\nP2\nOFF\n");
    }
}

#[test]
fn altered_go_to() {
    let section = "DS SECTION. USE FOR DEBUGGING ON ALL PROCEDURES.\nDP. DISPLAY DEBUG-LINE ' ' DEBUG-NAME (1:2) DEBUG-CONTENTS (1:4) '|'.";
    let text = program(MODE, "01 N PIC 9 VALUE 0.", section, "G1. GO TO G2.\nG2.\n GO TO.\nG3. ADD 1 TO N.\n IF N = 2 STOP RUN.\n ALTER G1 TO G3.\n GO TO\n G1.");
    // cobc only takes note of a GO TO while it was not altered.
    assert_eq!(outcome(&text, Dialect::GnuCobol, true), "       G1STAR|\n    14 G2    |\n    16 G3FALL|\n    19 G1G3  |\n    20 G1    |\n    20 G3    |\n");
    assert_eq!(outcome(&text, Dialect::Ibm, true), "000014 G1STAR|\n000014 G2    |\n000016 G3FALL|\n000019 G1G3  |\n000020 G1    |\n000014 G3    |\n");
}

#[test]
fn single_procedures_and_names() {
    // A name which is there twice has its section for IBM.
    let section = "DS SECTION. USE FOR DEBUGGING ON P-x OF S2 S1.\nDP. DISPLAY DEBUG-NAME (1:12) DEBUG-CONTENTS (1:12) '|'.";
    let text = program(MODE, "01 N PIC 9.", section, "S1 SECTION.\nP-x. CONTINUE.\nS2 SECTION.\nP-x. STOP RUN.");
    assert_eq!(outcome(&text, Dialect::GnuCobol, true), "S1          START PROGRA|\nP-x         FALL THROUGH|\n");
    assert_eq!(outcome(&text, Dialect::Ibm, true), "S1          START PROGRA|\nP-X OF S2   FALL THROUGH|\n");
}

const ITEMS: &str = "01 G.
 02 Ab PIC 99 VALUE 2.
  88 Two VALUE 2.
01 B PIC 99 VALUE 5.
01 TB. 02 E PIC 9 OCCURS 3 VALUE 7.
01 N PIC 9 VALUE 1.";

#[test]
fn items() {
    let sections = "DA SECTION. USE FOR DEBUGGING ON ALL REFERENCES OF AB.
D1. DISPLAY 'A' DEBUG-LINE ' ' DEBUG-NAME (1:7) DEBUG-CONTENTS (1:2) '|'.
DB SECTION. USE FOR DEBUGGING ON B E.
D2. DISPLAY 'B' DEBUG-LINE ' ' DEBUG-NAME (1:2) DEBUG-SUB-1 DEBUG-CONTENTS (1:2) '|'.";
    let statements = "MAIN SECTION.
M1.
  MOVE ab OF g TO B.
  MOVE B TO N.
  DISPLAY 'X' AB.
  MOVE E (3) TO E (N).
  ADD 1 TO AB ON SIZE ERROR CONTINUE NOT SIZE ERROR DISPLAY 'Y'.
  IF AB = 3 DISPLAY 'Z'.
  PERFORM UNTIL TWO SUBTRACT 1 FROM AB END-PERFORM.
  PERFORM VARYING B FROM 1 BY 1 UNTIL B > 1 DISPLAY 'L' END-PERFORM.
  GO TO M2 DEPENDING ON AB.
M2. STOP RUN.";
    let text = program(MODE, ITEMS, sections, statements);
    let expected = "A    23 Ab OF G02|
B    23 B      02|
X02
A    25 Ab     02|
B    26 E +00027 |
A    27 Ab     03|
Y
Z
A    28 Ab     03|
A    29 Ab     03|
A    29 Ab     02|
A    29 Ab     02|
B    30 B      01|
B    30 B      01|
L
B    30 B      02|
B    30 B      02|
A    31 Ab     02|
";
    assert_eq!(outcome(&text, Dialect::GnuCobol, true), expected);
    assert_eq!(outcome(&text, Dialect::GnuCobol, false), "X02\nY\nZ\nL\n");
    refused(&text, Dialect::Ibm, "for IBM, USE FOR DEBUGGING is only possible for procedures");
    // The standard has it for items, too.
    assert_eq!(outcome(&text, Dialect::Iso1985, false), "X02\nY\nZ\nL\n");
}

/// INITIALIZE holds the K which it changes (ANSI X3.23-1985, IV-18 and VI-93), and the item which is told is still the first one of those named which
/// it sets: E (K) before E (J). As everywhere, its subscript is that of after the statement. See WHN-206 of design/cases/evaluate-when.tsv.
#[test]
fn the_first_item_which_initialize_sets_x3_23_1985_iv_18() {
    let data = "01 TB VALUE '13542'. 02 E PIC 9 OCCURS 5.\n01 K PIC 9 VALUE 3.\n01 J PIC 9 VALUE 4.";
    let section = "DA SECTION. USE FOR DEBUGGING ON E.\nDP. DISPLAY 'D' DEBUG-NAME (1:2) DEBUG-SUB-1 DEBUG-CONTENTS (1:1) '|'.";
    let text = program(MODE, data, section, "M1. INITIALIZE K E (K) E (J) REPLACING NUMERIC BY 2.\n DISPLAY K TB. STOP RUN.");
    assert_eq!(outcome(&text, Dialect::Iso1985, true), "DE +00023|\n213222\n");
    assert_eq!(outcome(&text, Dialect::GnuCobol, true), "DE +00022|\n212522\n");
}

/// What the section does itself does not change what the phrases go by. With cobc it
/// does: there the first one displays E.
#[test]
fn phrases_after_debugging() {
    let section = "DA SECTION. USE FOR DEBUGGING ON ALL B.\nD1. DISPLAY 'D'. DIVIDE 5 BY 1 GIVING M ON SIZE ERROR CONTINUE.\n ADD 99 TO S ON SIZE ERROR CONTINUE.";
    let statements = "M1. ADD 1 TO B ON SIZE ERROR DISPLAY 'E' NOT SIZE ERROR DISPLAY 'N'.\n MULTIPLY 90 BY B ON SIZE ERROR DISPLAY 'E' NOT SIZE ERROR DISPLAY 'N'.";
    let text = program(MODE, "01 B PIC 99 VALUE 5.\n01 M PIC 9.\n01 S PIC 9.", section, statements);
    assert_eq!(outcome(&text, Dialect::GnuCobol, true), "D\nN\nD\nE\n");
}

#[test]
fn files() {
    let name = std::env::temp_dir().join(format!("cobaltite-debugging-{}", std::process::id()));
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X WITH DEBUGGING MODE.\n\
         INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT Fi ASSIGN '{}' STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD Fi.\n01 R PIC X(40).\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\nDECLARATIVES.\n\
         DF SECTION. USE FOR DEBUGGING ON FI R.\nD1. DISPLAY DEBUG-LINE ' ' DEBUG-NAME (1:3) DEBUG-CONTENTS (1:4) '|' S.\n\
         UF SECTION. USE AFTER ERROR PROCEDURE ON FI.\nU1. DISPLAY 'U' S.\nEND DECLARATIVES.\nMAIN SECTION.\nM1.\n\
         OPEN OUTPUT FI.\nMOVE ALL 'Q' TO R.\nWRITE R FROM 'abc'.\nCLOSE FI.\nOPEN INPUT FI.\n\
         READ FI AT END CONTINUE NOT AT END DISPLAY 'GOT'.\nREAD FI AT END DISPLAY 'END'.\nREAD FI.\nCLOSE FI. STOP RUN.\n",
        name.display()
    );
    let expected = "    24 Fi     |00\n    25 R  QQQQ|00\n    26 R  abc |00\n    27 Fi     |00\n    28 Fi     |00\n    29 Fi abc |00\nGOT\nEND\nU46\n    32 Fi     |00\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, true), expected);
    let _ = std::fs::remove_file(name);
}

#[test]
fn sorting_and_other_declaratives() {
    let name = std::env::temp_dir().join(format!("cobaltite-debugging-none-{}", std::process::id()));
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X WITH DEBUGGING MODE.\n\
         INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN '{}'.\nSELECT W ASSIGN 'W'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nSD W.\n01 K PIC X.\n\
         PROCEDURE DIVISION.\nDECLARATIVES.\n\
         DF SECTION. USE FOR DEBUGGING ON ALL PROCEDURES.\nD1. DISPLAY DEBUG-LINE ' ' DEBUG-NAME (1:3) DEBUG-CONTENTS (1:13) '|'.\n\
         UF SECTION. USE AFTER ERROR PROCEDURE ON F.\nU1. CONTINUE.\nEND DECLARATIVES.\nMAIN SECTION.\n\
         OPEN INPUT F.\nSORT W ASCENDING KEY K\nINPUT PROCEDURE SI\nOUTPUT PROCEDURE SO.\nSTOP RUN.\n\
         SI SECTION. MOVE 'A' TO K.\nRELEASE K.\nSO SECTION. CONTINUE.\n",
        name.display()
    );
    let gnucobol = "       MAISTART PROGRAM|\n    24 UF USE PROCEDURE|\n    24 U1 USE PROCEDURE|\n    25 SI SORT INPUT   |\n    30 SO SORT OUTPUT  |\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, true), gnucobol);
    let ibm = "000023 MAISTART PROGRAM|\n000024 UF USE PROCEDURE|\n000020 U1 FALL THROUGH |\n000025 SI SORT INPUT   |\n000025 SO SORT OUTPUT  |\n";
    assert_eq!(outcome(&text, Dialect::Ibm, true), ibm);
}

#[test]
fn the_switch_in_a_description() {
    let text = program(MODE, DATA, "DS SECTION. USE FOR DEBUGGING ON M1.\nD1. DISPLAY 'D'.", "M1. DISPLAY 'M'.");
    let described = |toml: &str| Described::new(Description::parse(&format!("format = 1\n{toml}"), "in.toml", std::path::Path::new("")).unwrap());
    let outcome = |toml: &str| outcome_with(&text, Dialect::Ibm, false, Some(&mut described(toml)));
    assert_eq!(outcome("debugging = true"), "D\nM\n");
    assert_eq!(outcome("debugging = false"), "M\n");
    assert_eq!(outcome(""), "the program has USE FOR DEBUGGING, but there is no `debugging` in the description of the input");
}

#[test]
fn what_is_refused() {
    let both = [Dialect::GnuCobol, Dialect::Ibm];
    let data = "01 A PIC 9 VALUE 1.\n01 C PIC 9.\n01 S PIC X.\n01 T. 02 E PIC 9 OCCURS 3.\n01 G1. 02 X PIC 9.\n01 G2. 02 X PIC 9.";
    let section = |on: &str| format!("DS SECTION. USE FOR DEBUGGING ON {on}.\nD1. CONTINUE.");
    for d in both {
        refused(&program(MODE, data, &section("M1 M1"), "M1. STOP RUN."), d, "there are several USE FOR DEBUGGING for M1");
        refused(&program(MODE, data, &section("M1 ALL PROCEDURES"), "M1. STOP RUN."), d, "ALL PROCEDURES, and for single ones as well");
        refused(&program(MODE, data, &section("M1"), "M1. PERFORM D1."), d, "as it is in a section with USE FOR DEBUGGING");
        refused(&program("X", data, &section("M1"), "M1. PERFORM D1."), d, "as it is in a section with USE FOR DEBUGGING");
        refused(&program(MODE, data, &section("D1"), "M1. STOP RUN."), d, "D1 is in a section for debugging itself");
    }
    // DEBUG-CONTENTS has the size of the longest item, which one with OCCURS UNBOUNDED does not have (HRLHLHPDF40F).
    let linkage = "01 C PIC 9 VALUE 1.\nLINKAGE SECTION.\n01 L. 02 E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON C.";
    refused(&program(MODE, linkage, &section("L"), "M1. STOP RUN."), Dialect::GnuCobol, "not supported: USE FOR DEBUGGING ON L, which has OCCURS UNBOUNDED");
    // Only cobc lets others use it.
    let outside = program(MODE, data, &section("M1"), "M1. MOVE DEBUG-NAME TO C.");
    refused(&outside, Dialect::Ibm, "DEBUG-NAME");
    assert!(lowered(&outside, Dialect::GnuCobol).is_ok());
    // What cobc leaves out, or tells wrongly.
    for (on, statement) in [
        ("ALL A", "PERFORM A TIMES CONTINUE END-PERFORM"),
        ("ALL A", "PERFORM VARYING C FROM A BY 1 UNTIL C > 2 CONTINUE END-PERFORM"),
        ("ALL A", "DISPLAY A (1:1)"),
        ("A", "INSPECT G1 TALLYING A FOR ALL 'A'"),
        ("A", "ACCEPT A"),
        ("S", "STRING 'A' DELIMITED BY SIZE INTO S"),
        ("G2", "ADD CORRESPONDING G1 TO G2"),
    ] {
        refused(&program(MODE, data, &section(on), &format!("M1. {statement}.")), Dialect::GnuCobol, "as there is USE FOR DEBUGGING for it");
    }
}

/// DEBUG-CONTENTS of a group with OCCURS DEPENDING ON has the bytes by the number: it is sent there (HRLHLHPDF40F).
#[test]
fn contents_of_a_group_with_occurs_depending_on_hrlhlhpdf40f() {
    let data = "01 G.\n 02 N PIC 9.\n 02 E PIC X OCCURS 1 TO 5 DEPENDING ON N.";
    let section = "DA SECTION. USE FOR DEBUGGING ON ALL REFERENCES OF G.\nD1. DISPLAY '[' DEBUG-CONTENTS (1:6) ']'.";
    let text = program(MODE, data, section, "MAIN SECTION.\nM1. MOVE '5ABCDE' TO G. MOVE 2 TO N. DISPLAY 'X' G. STOP RUN.");
    assert_eq!(outcome(&text, Dialect::MicroFocus, true), "[5ABCDE]\nX2AB\n[2AB   ]\n");
}
