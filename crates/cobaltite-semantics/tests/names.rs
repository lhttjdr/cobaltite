//! Names which nobody declares with an entry of its own. What GnuCOBOL does with them is
//! what cobc 3.2 says, see the example compare_cobc.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

/// What is reported for a whole source. Remarks are left out.
fn issues_of(source: &str, dialect: Dialect) -> Vec<String> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let m = analyze(&results.tree.unwrap(), Options::of(dialect));
    let wrong = m.programs.iter().flat_map(|p| &p.issues).filter(|i| i.certainty != Certainty::Remark);
    wrong.map(|i| i.text.clone()).collect()
}

/// With divisions and sections from the outside: only the headers which are needed.
fn source(environment: &str, data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\n{environment}\n\
         DATA DIVISION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
    )
}

#[track_caller]
fn check(dialect: Dialect, environment: &str, data: &str, procedure: &str, expected: &[&str]) {
    assert_eq!(issues_of(&source(environment, data, procedure), dialect), expected, "{environment}\n{data}\n{procedure}");
}

const FILE: &str = "INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO ";
const RECORD: &str = "FILE SECTION.\nFD F.\n01 R. 05 K1 PIC X. 05 K2 PIC X.\nWORKING-STORAGE SECTION.\n01 X PIC X(9).\n";

#[test]
fn names_of_gnucobol_itself() {
    use Dialect::{GnuCobol, Ibm};
    let own = |statement: &str, missing: &str| {
        let f = format!("{FILE}'f'.");
        check(GnuCobol, &f, RECORD, statement, &[]);
        check(Ibm, &f, RECORD, statement, &[missing]);
    };
    own("DISPLAY COB-CRT-STATUS.", "COB-CRT-STATUS is not defined");
    own("DISPLAY NUMBER-OF-CALL-PARAMETERS.", "NUMBER-OF-CALL-PARAMETERS is not defined");
    own("SET ADDRESS OF X TO ADDRESS OF FH--FCD OF F.", "FH--FCD OF F is not defined");
    own("DISPLAY X UPON STDERR.", "STDERR is not defined");
    own("ACCEPT X FROM STDIN.", "STDIN is not defined");
    own("CALL STATIC 'S'.", "STATIC is not defined");
    // Only there, and only of a file.
    check(GnuCobol, "", "", "DISPLAY STDERR.", &["STDERR is not defined"]);
    check(GnuCobol, "", "", "DISPLAY FH--FCD.", &["FH--FCD is not defined"]);
    check(GnuCobol, "", "WORKING-STORAGE SECTION.\n01 X PIC X.", "DISPLAY FH--FCD OF X.", &["FH--FCD OF X is not defined"]);
    check(GnuCobol, "", "WORKING-STORAGE SECTION.\n01 X PIC X.", "DISPLAY X UPON NOWHERE.", &["NOWHERE is not defined"]);
}

#[test]
fn names_after_assign() {
    let gc = |assign: &str, statement: &str, expected: &[&str]| {
        check(Dialect::GnuCobol, &format!("{FILE}{assign}."), RECORD, statement, expected)
    };
    gc("NAME", "MOVE 'f' TO NAME.", &[]);
    gc("DISK NAME", "MOVE 'f' TO NAME.", &[]);
    gc("EXTERNAL NAME", "CONTINUE.", &[]);
    gc("EXTERNAL NAME", "MOVE 'f' TO NAME.", &["NAME is not defined"]);
    gc("DYNAMIC NAME", "MOVE 'f' TO NAME.", &["NAME is not defined"]);
    check(Dialect::Ibm, &format!("{FILE}NAME."), RECORD, "MOVE 'f' TO NAME.", &["NAME is not defined"]);
    // They are not global.
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\nDISPLAY NAME.\nEND PROGRAM N.\nEND PROGRAM T.\n";
    let outer = source(&format!("{FILE}NAME."), RECORD, "MOVE 'f' TO NAME.");
    assert_eq!(issues_of(&format!("{outer}{inner}"), Dialect::GnuCobol), ["NAME is not defined"]);
}

#[test]
fn keys_of_several_items() {
    let f = format!("{FILE}'f' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY IS BOTH = K1 OF R K2.");
    let gc = |statement: &str, expected: &[&str]| check(Dialect::GnuCobol, &f, RECORD, statement, expected);
    gc("START F KEY = BOTH.", &[]);
    gc("READ F KEY IS BOTH.", &[]);
    gc("READ F KEY IS OTHER.", &["OTHER is not defined"]);
    let wrong = f.replace("K1 OF R", "K1 OF X");
    check(Dialect::GnuCobol, &wrong, RECORD, "CONTINUE.", &["K1 OF X is not defined"]);
}

#[test]
fn counters_of_varying() {
    let data = "WORKING-STORAGE SECTION.\n01 T. 05 A PIC 99 OCCURS 5 VARYING I FROM 1 BY 1. 05 B PIC 99 OCCURS 5 VARYING I FROM 2.";
    check(Dialect::GnuCobol, "", data, "CONTINUE.", &[]);
}

#[test]
fn constants_of_directives() {
    let data = "WORKING-STORAGE SECTION.\n01 A PIC X(LEN).\n01 B PIC 9(2).";
    for directive in ["$SET CONSTANT LEN 5", "$SET CONSTANT LEN (5)", ">>DEFINE CONSTANT LEN 5"] {
        let before = format!("{directive}\n{}", source("", data, "MOVE LEN TO B."));
        let within = source("", &format!("{directive}\n{data}"), "MOVE LEN TO B.");
        for s in [before, within] {
            assert_eq!(issues_of(&s, Dialect::GnuCobol), Vec::<String>::new(), "{s}");
        }
    }
    let twice = format!("$SET CONSTANT LEN 5\n$SET CONSTANT LEN 6\n{}", source("", data, "MOVE LEN TO B."));
    assert_eq!(issues_of(&twice, Dialect::GnuCobol), Vec::<String>::new());
}

#[test]
fn constants_in_pictures() {
    let data = "WORKING-STORAGE SECTION.\n01 LEN CONSTANT AS 7.\n01 A PIC X(LEN)9(2)X(LEN).";
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() })
        .unwrap()
        .parse_string(&source("", data, "CONTINUE."));
    let m = analyze(&results.tree.unwrap(), Options::of(Dialect::GnuCobol));
    assert_eq!(m.programs[0].items[0].layout.unwrap().size, 16);
}

#[test]
fn renames_of_a_whole_record() {
    let data = "WORKING-STORAGE SECTION.\n01 R. 05 A PIC X. 05 B PIC X.\n66 Q RENAMES R.";
    let uncertain = "R is a whole record, which not all compilers can rename";
    check(Dialect::GnuCobol, "", data, "DISPLAY Q.", &[]);
    check(Dialect::MicroFocus, "", data, "DISPLAY Q.", &[uncertain]);
    let ibm = issues_of(&source("", data, "DISPLAY Q."), Dialect::Ibm);
    assert!(!ibm.is_empty() && !ibm.contains(&uncertain.to_string()), "{ibm:?}");
}

#[test]
fn programs_in_the_repository() {
    let repository = "CONFIGURATION SECTION.\nREPOSITORY.\nPROGRAM OTHER.";
    check(Dialect::GnuCobol, repository, "", "CALL OTHER.", &[]);
    check(Dialect::GnuCobol, "", "", "CALL OTHER.", &["OTHER is not defined"]);
}

#[test]
fn settings_of_the_containing_program() {
    let outer = source("CONFIGURATION SECTION.\nSPECIAL-NAMES.\nCURRENCY SIGN IS 'U'.", "", "CALL 'N'.");
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC UUU9.\n\
                 PROCEDURE DIVISION.\nDISPLAY A.\nEND PROGRAM N.\nEND PROGRAM T.\n";
    assert_eq!(issues_of(&format!("{outer}{inner}"), Dialect::GnuCobol), Vec::<String>::new());
}

/// They are no keywords where a name is wanted.
#[test]
fn names_which_are_words_of_other_dialects() {
    for name in ["FORMAT", "COLUMNS", "SCREEN", "DEFAULT", "PUBLIC", "PRIVATE", "PROTECTED", "FLOAT", "DOUBLE", "STATIC"] {
        let data = format!("WORKING-STORAGE SECTION.\n01 G. 05 {name} PIC 9(4).\n05 R REDEFINES {name} PIC X(4).");
        let procedure = format!(
            "MOVE 1 TO {name}. ADD 1 TO {name}. COMPUTE {name} = {name} + 1. IF {name} = 2 DISPLAY {name} {name} OF G.\n\
             ACCEPT {name}. PERFORM UNTIL {name} > 5 SUBTRACT 1 FROM {name} OF G END-PERFORM."
        );
        check(Dialect::Ibm, "", &data, &procedure, &[]);
    }
    for name in ["FORMAT", "COLUMNS", "SCREEN", "DEFAULT"] {
        let data = format!("WORKING-STORAGE SECTION.\n01 {name}.\n05 A PIC X(4).\n01 R REDEFINES {name}.\n05 B PIC 9(4).");
        check(Dialect::Ibm, "", &data, &format!("MOVE A OF {name} TO B."), &[]);
    }
}
