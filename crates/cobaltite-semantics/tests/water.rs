//! The ENVIRONMENT DIVISION and the file and sort description entries end with a recovery
//! (`-->` in Cobol.kg) which skips what the grammar does not know. That is an error now, in every
//! dialect: none of the programs of the COBOL 85 test suite has such text, and the placeholders of
//! its raw sources (`XXXXX053`) are the only ones in the golden programs.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

/// The errors about skipped text, for a program with this ENVIRONMENT DIVISION and FILE SECTION.
fn skipped(environment: &str, files: &str) -> Vec<String> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\n{environment}\nDATA DIVISION.\nFILE SECTION.\n{files}\n\
         WORKING-STORAGE SECTION.\n01 N PIC 9.\nPROCEDURE DIVISION.\n    STOP RUN.\n"
    );
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = analyze(&results.tree.unwrap(), Options::default());
    let issues = model.programs.iter().flat_map(|p| &p.issues);
    issues.filter(|i| i.text.contains("the grammar skips it")).inspect(|i| assert_eq!(i.certainty, Certainty::Sure)).map(|i| i.text.clone()).collect()
}

const SELECT: &str = "INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F1 ASSIGN TO 'F1'.\n    SELECT S1 ASSIGN TO 'S1'.";
const FILES: &str = "FD F1.\n01 R1 PIC X.\nSD S1.\n01 R2 PIC X.";

#[test]
fn known_clauses() {
    let environment = format!("CONFIGURATION SECTION.\nSPECIAL-NAMES.\n    DECIMAL-POINT IS COMMA.\n{SELECT}\nI-O-CONTROL.\n    SAME RECORD AREA FOR F1 S1.");
    assert_eq!(skipped(&environment, "FD F1 BLOCK CONTAINS 2 RECORDS LABEL RECORDS ARE STANDARD.\n01 R1 PIC X.\nSD S1.\n01 R2 PIC X."), Vec::<String>::new());
}

#[test]
fn clauses_which_are_not_known() {
    let special = |names: &str| skipped(&format!("CONFIGURATION SECTION.\nSPECIAL-NAMES.\n    {names}\n{SELECT}"), FILES);
    assert_eq!(special("DECIMAL-POINT IS COMMA\n    WIBBLE WOBBLE."), ["WIBBLE WOBBLE. is not known in SPECIAL-NAMES: the grammar skips it"]);
    let control = skipped(&format!("{SELECT}\nI-O-CONTROL.\n    WIBBLE F1."), FILES);
    assert_eq!(control, ["WIBBLE F1. is not known in I-O-CONTROL: the grammar skips it"]);
    let fd = skipped(SELECT, "FD F1 WIBBLE 3.\n01 R1 PIC X.\nSD S1.\n01 R2 PIC X.");
    assert_eq!(fd, ["WIBBLE 3 is not known in an FD entry: the grammar skips it"]);
    let sd = skipped(SELECT, "FD F1.\n01 R1 PIC X.\nSD S1 WIBBLE 3.\n01 R2 PIC X.");
    assert_eq!(sd, ["WIBBLE 3 is not known in an SD entry: the grammar skips it"]);
}
