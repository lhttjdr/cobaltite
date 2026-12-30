//! Programs of Micro Focus COBOL 3.2 (3.2J in Japan) from Solaris on SPARC, which is big-endian,
//! by the rule file of the recipe in docs/execution/semantic-rules.md ("Micro Focus COBOL 3.2J on Solaris").
//!
//! The COBOL for UNIX User Guide (HP MPE/iX 5.0 reprint of COBOL 3.2, user-guide-23.htm,
//! "Data Types"): "COMP-X data is stored with the most significant byte first", "COMP-5 is
//! defined as native format. That is, the number is stored in the same way that the processor
//! stores numbers", and "POINTER items are currently stored as 32-bit quantities in native byte
//! format". Visual COBOL says the same of COMP-5 (HRLHLHCLANU943) and pointers (HRLHLHCLANU944).
//! On SPARC the native order is the highest byte first, so `run.byte-order = "big-endian"`;
//! `BINARY`, `COMP` and `COMP-X` are big-endian whatever the rule says.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};
use std::sync::Arc;

/// The rule file of the recipe, as it is in docs/execution/semantic-rules.md.
const SOLARIS: &str = "format = 1\nname = \"mf-solaris\"\nextends = [\"MF\"]\nplatform = \"unix\"\n\n[storage]\naddress = 4\n\n[run]\nbyte-order = \"big-endian\"\n";

/// The rules of the recipe, read from a file as `--rules` and `rules = [...]` of cobaltite.toml read it.
fn solaris() -> Arc<Rules> {
    let file = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-solaris-{}-{:?}.toml", std::process::id(), std::thread::current().id()));
    std::fs::write(&file, SOLARIS).unwrap();
    let rules = Rules::load(&[file.display().to_string()], std::path::Path::new("")).unwrap();
    let _ = std::fs::remove_file(&file);
    Arc::new(rules)
}

fn lowered(source: &str, rules: Arc<Rules>) -> Vec<cobaltite_ir::Program> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false })
        .unwrap_or_else(|e| panic!("{:?}\n{source}", e.into_iter().map(|e| e.text).collect::<Vec<_>>()))
}

/// What the program shows, or how it fails.
fn shown(source: &str, rules: Arc<Rules>) -> String {
    let mut out = Vec::new();
    match run(&lowered(source, rules), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

fn program(data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

/// The recipe gives UNIX and big-endian, keeps addresses of 4 bytes ("32-bit quantities",
/// user-guide-23.htm), and the byte order is then no longer a rule which is only assumed.
#[test]
fn solaris_rule_file_user_guide_23() {
    let rules = solaris();
    assert_eq!(rules.platform, Some(Platform::Unix));
    assert_eq!(rules.run.is_little_endian, Some(false));
    assert_eq!(rules.storage.address, Some(4));
    assert!(!rules.assumed().any(|k| k == "run.byte-order"), "{:?}", rules.assumed().collect::<Vec<_>>());
    // Without it, the machine is taken for one with x86 or x86-64 (MF-run.toml), which is only assumed.
    let windows = Rules::of(Dialect::MicroFocus);
    assert_eq!(windows.run.is_little_endian, Some(true));
    assert!(windows.assumed().any(|k| k == "run.byte-order"));
}

/// COMP-5 in the order of the processor (user-guide-23.htm, HRLHLHCLANU943): the highest byte
/// first on SPARC, of 1, 2, 4 and 8 bytes, signed in two's complement; the default rules of
/// Micro Focus have the lowest first.
#[test]
fn solaris_comp5_big_endian_user_guide_23_hrlhlhclanu943() {
    let data = "01 N2 PIC 9(4) COMP-5 VALUE H\"8AE9\".\n01 R2 REDEFINES N2 PIC X(2).\n\
                01 S2 PIC S9(4) COMP-5 VALUE -32768.\n01 Q2 REDEFINES S2 PIC X(2).\n\
                01 N4 PIC S9(9) COMP-5 VALUE 258.\n01 R4 REDEFINES N4 PIC X(4).\n\
                01 N8 PIC S9(18) COMP-5 VALUE -2.\n01 R8 REDEFINES N8 PIC X(8).\n\
                01 E PIC 9(5).";
    let procedure = "IF R2 = X\"8AE9\" DISPLAY \"2 BIG\" END-IF IF R2 = X\"E98A\" DISPLAY \"2 LITTLE\" END-IF\n\
                     IF Q2 = X\"8000\" DISPLAY \"S BIG\" END-IF IF Q2 = X\"0080\" DISPLAY \"S LITTLE\" END-IF\n\
                     IF R4 = X\"00000102\" DISPLAY \"4 BIG\" END-IF IF R4 = X\"02010000\" DISPLAY \"4 LITTLE\" END-IF\n\
                     IF R8 = X\"FFFFFFFFFFFFFFFE\" DISPLAY \"8 BIG\" END-IF IF R8 = X\"FEFFFFFFFFFFFFFF\" DISPLAY \"8 LITTLE\" END-IF\n\
                     MOVE X\"0103\" TO R2 MOVE N2 TO E DISPLAY E\n\
                     ADD 255 TO N2 IF R2 = X\"0202\" DISPLAY \"ADDED BIG\" END-IF\n\
                     GOBACK.";
    let source = program(data, procedure);
    assert_eq!(shown(&source, solaris()), "2 BIG\nS BIG\n4 BIG\n8 BIG\n00259\nADDED BIG\n");
    assert_eq!(shown(&source, Rules::of(Dialect::MicroFocus)), "2 LITTLE\nS LITTLE\n4 LITTLE\n8 LITTLE\n00769\n");
}

/// With the highest byte first COMP-5 has the bytes of COMP-X, but DISPLAY shows it as COMP-5,
/// as with the default rules (HRLHLHCLANU943, rule run.display-comp-5). COMP-X without a sign is
/// shown in the same way; with a sign, which the page does not allow, it is refused, and COMP-5 is not.
#[test]
fn solaris_display_comp5_not_taken_for_comp_x_hrlhlhclanu943() {
    let source = program("01 N PIC 9(6) COMP-5 VALUE 9.\n01 S PIC S9(4) COMP-5 VALUE -5.", "SUBTRACT 10 FROM N DISPLAY N DISPLAY S GOBACK.");
    let default = shown(&source, Rules::of(Dialect::MicroFocus));
    assert!(!default.contains("not supported"), "{default}");
    assert_eq!(shown(&source, solaris()), default);
    assert_eq!(shown(&program("01 X PIC 9(6) COMP-X VALUE 9.\n01 N PIC 9(6) COMP-5 VALUE 9.", "DISPLAY X DISPLAY N GOBACK."), solaris()), "0000009\n0000009\n");
    let comp_x = program("01 X PIC S9(6) COMP-X VALUE 9.", "DISPLAY X GOBACK.");
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let model = cobaltite_semantics::analyze(&parser.parse_string(&comp_x).tree.unwrap(), Options { rules: solaris(), ..Options::of(Dialect::MicroFocus) });
    let errors = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.text.contains("DISPLAY of X, COMP-X with a sign, which the page does not allow")), "{:?}", errors.iter().map(|e| &e.text).collect::<Vec<_>>());
}

/// COMP, BINARY and COMP-X keep the highest byte first under both rules ("COMP-X data is stored
/// with the most significant byte first", user-guide-23.htm; "In COBOL, the highest order byte is
/// always first", changes.1 of COBOL 3.2 for Sun).
#[test]
fn solaris_comp_and_comp_x_stay_big_endian_user_guide_23() {
    let data = "01 C PIC 9(4) COMP VALUE 258.\n01 RC REDEFINES C PIC X(2).\n\
                01 B PIC 9(4) BINARY VALUE 258.\n01 RB REDEFINES B PIC X(2).\n\
                01 X PIC 9(4) COMP-X VALUE 258.\n01 RX REDEFINES X PIC X(2).";
    let procedure = "IF RC = X\"0102\" AND RB = X\"0102\" AND RX = X\"0102\" DISPLAY \"BIG\" END-IF GOBACK.";
    let source = program(data, procedure);
    assert_eq!(shown(&source, solaris()), "BIG\n");
    assert_eq!(shown(&source, Rules::of(Dialect::MicroFocus)), "BIG\n");
}

/// POINTER is "stored as 32-bit quantities in native byte format" (user-guide-23.htm,
/// HRLHLHCLANU944): 4 bytes, and SET ... UP BY 1 (HRLHLHPDFC03, within the item) adds 1 to the
/// address. Read through a COMP-X redefinition, which is always big-endian (user-guide-23.htm),
/// the bytes are then one more on SPARC, whatever the address is, carries included; under the
/// default rules the lowest byte is first and they are not.
#[test]
fn solaris_pointer_big_endian_user_guide_23_hrlhlhclanu944() {
    let data = "01 A PIC X(8).\n01 P USAGE POINTER.\n01 X REDEFINES P PIC 9(9) COMP-X.\n01 M PIC 9(10).\n01 L PIC 9.";
    let procedure = "MOVE LENGTH OF P TO L DISPLAY L\n\
                     SET P TO ADDRESS OF A MOVE X TO M SET P UP BY 1\n\
                     IF X = M + 1 DISPLAY \"BIG\" ELSE DISPLAY \"LITTLE\" END-IF\n\
                     GOBACK.";
    let source = program(data, procedure);
    assert_eq!(shown(&source, solaris()), "4\nBIG\n");
    // Without a platform the length of an address is not known (HRCDRHCDIR92).
    assert_eq!(shown(&format!("$SET NOP64\n{source}"), Rules::of(Dialect::MicroFocus)), "4\nLITTLE\n");
}

/// The bytes of a record in a file are those of its items: a file written on Solaris has COMP-5
/// with the highest byte first, and the recipe reads and writes it so; COMP and COMP-X are the same
/// under both rules (user-guide-23.htm).
#[test]
fn solaris_comp5_in_file_records_user_guide_23() {
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-solaris-{}-records", std::process::id()));
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '{}' FILE STATUS FS.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 REC.\n 05 A PIC 9(4) COMP-5.\n 05 B PIC 9(4) COMP.\n 05 C PIC 9(4) COMP-X.\n 05 D PIC S9(9) COMP-5.\n\
         WORKING-STORAGE SECTION.\n01 FS PIC XX.\n01 E PIC -9(5).\n\
         PROCEDURE DIVISION.\n\
         OPEN OUTPUT F MOVE 258 TO A B C MOVE -2 TO D WRITE REC CLOSE F\n\
         OPEN INPUT F READ F DISPLAY FS MOVE A TO E DISPLAY E MOVE D TO E DISPLAY E CLOSE F GOBACK.\n",
        path.display()
    );
    assert_eq!(shown(&source, solaris()), "00\n 00258\n-00002\n");
    assert_eq!(std::fs::read(&path).unwrap(), [1, 2, 1, 2, 1, 2, 0xFF, 0xFF, 0xFF, 0xFE]);
    assert_eq!(shown(&source, Rules::of(Dialect::MicroFocus)), "00\n 00258\n-00002\n");
    assert_eq!(std::fs::read(&path).unwrap(), [2, 1, 1, 2, 1, 2, 0xFE, 0xFF, 0xFF, 0xFF]);
    let _ = std::fs::remove_file(&path);
}
