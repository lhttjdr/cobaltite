//! Calls between programs.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::calls::{link, summarize, Unit};
use cobaltite_semantics::*;

fn units(source: &str) -> Vec<Unit<()>> {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    summarize(&analyze(&results.tree.unwrap(), Options::default())).iter().map(|u| u.at(&|_| ())).collect()
}

fn program(name: &str, linkage: &str, using: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 A PIC 9(4).\n01 B PIC 9(4).\n01 V PIC 9(4) VALUE 1.\n01 W PIC X(8) VALUE 'SUB'.\n\
         01 G.\n 05 G1 PIC X(2).\n 05 G2 PIC X(2).\n\
         LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{using}.\n{procedure}\n"
    )
}

/// What is reported of a program, when SUB is the given one.
fn findings(caller: &str, linkage: &str, using: &str, sub: &str) -> Vec<String> {
    let files = [units(&program("MAIN", "01 L PIC X.", "", caller)), units(&program("SUB", linkage, using, sub))];
    link(&files)[0].iter().map(|f| format!("{}{}", if f.certainty == Certainty::Sure { "!" } else { "" }, f.text)).collect()
}

const P: &str = "01 P PIC 9(4).\n01 Q PIC 9(4).";
const UNUSED: &str = "A is given a value, but it is never used";

#[track_caller]
fn check(caller: &str, sub: &str, expected: &[&str]) {
    assert_eq!(findings(caller, P, " USING P", sub), expected, "{caller} / {sub}");
}

#[test]
fn what_is_done_with_arguments() {
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "DISPLAY P.", &[]);
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "MOVE 2 TO P.", &[UNUSED]);
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "GOBACK.", &[UNUSED]);
    check("CALL 'SUB' USING A. DISPLAY A.", "MOVE 2 TO P.", &[]);
    check("CALL 'SUB' USING A. DISPLAY A.", "DISPLAY P.", &["A is used by SUB, but never given a value"]);
    check("CALL 'SUB' USING A. DISPLAY A.", "GOBACK.", &["A is used, but never given a value"]);
    check("CALL 'SUB' USING A. MOVE 1 TO A. STOP RUN.", "DISPLAY P.", &["A is used by SUB, but it is not given a value before that"]);
    check("DISPLAY A. CALL 'SUB' USING A. STOP RUN.", "MOVE 1 TO P.", &["A is used before it is given a value"]);
    // It may have got one, as far as can be told.
    check("CALL 'SUB' USING A. DISPLAY A.", "IF V = 1 MOVE 2 TO P. DISPLAY P.", &[]);
    check("CALL 'SUB' USING A. DISPLAY A.", "SET ADDRESS OF Q TO ADDRESS OF P.", &[]);
    check("CALL 'OTHER' USING A. DISPLAY A.", "DISPLAY P.", &[]);
    // A copy.
    check("MOVE 1 TO A. CALL 'SUB' USING BY CONTENT A.", "GOBACK.", &[]);
}

#[test]
fn the_name_in_an_item() {
    let never = "A is used by SUB, but never given a value";
    check("CALL W USING A.", "DISPLAY P.", &[never]);
    check("MOVE 'SUB' TO W. CALL W USING A.", "DISPLAY P.", &[never]);
    // It can be another one.
    check("MOVE 'OTHER' TO W. CALL W USING A. DISPLAY A.", "DISPLAY P.", &[]);
    check("ACCEPT W. CALL W USING A. DISPLAY A.", "DISPLAY P.", &[]);
}

#[test]
fn passed_on() {
    let of = |last: &str| {
        let files = [
            units(&program("MAIN", "01 L PIC X.", "", "CALL 'MID' USING A.")),
            units(&program("MID", P, " USING P", "CALL 'SUB' USING B P.")),
            units(&program("SUB", P, " USING Q P", last)),
        ];
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(of("DISPLAY P."), ["A is used by MID, but never given a value"]);
    assert_eq!(of("MOVE 1 TO P."), Vec::<String>::new());
    // How much is used.
    let files = [
        units(&program("MAIN", "01 L PIC X.", "", "CALL 'MID' USING V.")),
        units(&program("MID", "01 P. 05 P1 PIC X(3). 05 P2 PIC X(5).", " USING P", "CALL 'SUB' USING P2.")),
        units(&program("SUB", "01 P PIC X(5).", " USING P", "IF V = 1 CALL 'MID' USING P ELSE DISPLAY P.")),
    ];
    assert_eq!(link(&files)[0][0].text, "MID uses 8 bytes of P, but V has only 4 bytes");
    // Itself.
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "IF V = 1 CALL 'SUB' USING P.", &[UNUSED]);
}

#[test]
fn arguments_which_do_not_fit() {
    let fit = |caller: &str, linkage: &str, using: &str, sub: &str, expected: &[&str]| {
        assert_eq!(findings(caller, linkage, using, sub), expected, "{caller}");
    };
    fit("CALL 'SUB' USING V.", P, " USING P Q", "DISPLAY P.", &[]);
    fit("CALL 'SUB' USING V.", P, " USING P Q", "DISPLAY P Q.", &["!SUB uses its parameter Q, which is not given"]);
    fit("CALL 'SUB' USING V OMITTED.", P, " USING P Q", "DISPLAY P Q.", &["!SUB uses its parameter Q, which is OMITTED"]);
    fit("CALL 'SUB' USING V.", P, " USING P Q", "IF ADDRESS OF Q NOT = NULL DISPLAY Q.", &[]);
    fit("CALL 'SUB' USING V V.", P, " USING P", "DISPLAY P.", &["SUB has only 1 parameter, but gets 2 arguments"]);
    let long = "01 P PIC X(9).";
    fit("CALL 'SUB' USING V.", long, " USING P", "DISPLAY P.", &["!SUB uses 9 bytes of P, but V has only 4 bytes"]);
    // It may know how much there is.
    let longer = "V has 4 bytes, but P of SUB has 9 bytes";
    fit("CALL 'SUB' USING V.", long, " USING P", "DISPLAY P(1:4).", &[longer]);
    fit("CALL 'SUB' USING V.", long, " USING P", "MOVE P TO W.", &[longer]);
    fit("CALL 'SUB' USING V.", long, " USING P", "INSPECT P REPLACING ALL 'A' BY 'B'.", &[longer]);
    fit("CALL 'SUB' USING V.", long, " USING P", "MOVE 'X' TO P.", &["!SUB uses 9 bytes of P, but V has only 4 bytes"]);
    fit("CALL 'SUB' USING V.", "01 P. 05 P1 PIC X(5). 05 P2 PIC X(9).", " USING P", "DISPLAY P1.", &[
        "!SUB uses 5 bytes of P, but V has only 4 bytes",
    ]);
    // The program which calls it knows how long that is.
    fit("CALL 'SUB' USING L.", long, " USING P", "DISPLAY P.", &["SUB uses 9 bytes of P, but L has only 1 byte"]);
    fit("CALL 'SUB' USING 'ABC'.", long, " USING P", "DISPLAY P.", &["!SUB uses 9 bytes of P, but 'ABC' has only 3 bytes"]);
    fit("CALL 'SUB' USING 'IT''S   '.", "01 P PIC X(8).", " USING P", "DISPLAY P.", &["!SUB uses 8 bytes of P, but 'IT''S   ' has only 7 bytes"]);
    fit("CALL 'SUB' USING BY CONTENT G1.", "01 P PIC X(4).", " USING P", "DISPLAY P.", &["!SUB uses 4 bytes of P, but G1 has only 2 bytes"]);
    fit("MOVE 'X' TO G. CALL 'SUB' USING G1.", "01 P PIC X(4).", " USING P", "DISPLAY P.", &[
        "SUB uses 4 bytes of P, but G1 has only 2 bytes, so also what comes after it",
    ]);
    fit("CALL 'SUB' USING V.", "01 P PIC 9(5) COMP.", " USING P", "DISPLAY P.", &["!V is DISPLAY, but P of SUB is binary"]);
    fit("CALL 'SUB' USING V.", "01 P PIC 99V99.", " USING P", "DISPLAY P.", &["!V has 0 decimals, but P of SUB has 2"]);
    fit("CALL 'SUB' USING V.", P, " USING BY VALUE P", "DISPLAY P.", &["!V is passed by reference, but SUB expects P by value"]);
}

#[test]
fn entries_and_nested_programs() {
    let never = "A is used by SUB, but never given a value";
    // An ENTRY has its own parameters.
    let files = [
        units(&program("MAIN", "01 L PIC X.", "", "CALL 'SUB' USING A.")),
        units(&program("X", P, " USING P", "DISPLAY P. GOBACK. ENTRY 'SUB' USING Q. DISPLAY Q. GOBACK.")),
    ];
    let text: Vec<String> = link(&files)[0].iter().map(|f| f.text.clone()).collect();
    assert_eq!(text, [never]);
    // The program in it comes before others with the same name.
    let nested = |inner: &str| {
        let source = format!(
            "{}{}END PROGRAM SUB.\nEND PROGRAM MAIN.\n",
            program("MAIN", "01 L PIC X.", "", "CALL 'SUB' USING A."),
            program("SUB", P, " USING P", inner)
        );
        let files = [units(&source), units(&program("SUB", P, " USING P", "GOBACK."))];
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(nested("DISPLAY P."), [never]);
    // Which of two ?
    let sub = || units(&program("SUB", P, " USING P", "DISPLAY P."));
    let files = [units(&program("MAIN", "01 L PIC X.", "", "CALL 'SUB' USING A.")), sub(), sub()];
    assert!(link(&files)[0].is_empty());
}
