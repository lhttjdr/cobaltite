//! The behaviours of DIALECT"RM" and of RM/COBOL which the semantic model decides: the device types, key names qualified
//! by their file, data-names which are not defined, empty groups and procedure-names which are also data-names.
//!
//! Pages: sjz1742952238557 (and GUID-DE0AF376), rdi1742952335634, sxw1742952255288, xha1742952401834, HRLHLHDRMF01U914,
//! HRLHLHDRMF01U917, HRLHLHDRMF01U920, HRLHLHDRMF01U922; RM/COBOL Language Reference Manual, second edition, pp. 69, 70,
//! 78, 79, 81, 83, 86, 88, 105, 107, 120, 380, 416, 424.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::directives::Directives;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

use crate::assigned::{AssignedTo, Device, RmDevice};
use crate::ids;
use crate::syntax::{first_below, text_of};
use crate::*;

fn parse(source: &str) -> Rc<Tree> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    results.tree.unwrap()
}

/// The semantic model after the first pass, before layout and names are worked out.
fn built(source: &str, dialect: Dialect) -> (Model, Options) {
    built_with(source, Options::of(dialect))
}

/// The same for Micro Focus with DIALECT"RM" or DIALECT"ACU" given outside the source.
fn built_with_dialect(source: &str, dialect: &str) -> (Model, Options) {
    let mut options = Options::of(Dialect::MicroFocus);
    options.directives = Arc::new(Directives { outside: vec![format!("DIALECT\"{dialect}\"")], ..Default::default() });
    let (model, options) = built_with(source, options);
    for p in &model.programs {
        assert_eq!(p.settings.mf_dialect, dialect);
        assert!(p.refused.is_empty(), "{:?}", p.refused);
    }
    (model, options)
}

fn built_with(source: &str, options: Options) -> (Model, Options) {
    let tree = parse(source);
    let mut model = Model::default();
    crate::build::programs(&tree, &mut model, &options.rules, &options.directives, None, None);
    (model, options)
}

fn lay_and_resolve(model: &mut Model, options: &Options) {
    for p in &mut model.programs {
        let rules = p.settings.rules.clone();
        crate::layout::compute(p, &rules);
    }
    crate::resolve::references(model, options);
}

fn item<'a>(p: &'a Program, name: &str) -> &'a DataItem {
    p.items.iter().find(|i| i.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("{name} is not defined"))
}

fn assigns(p: &Program) -> Vec<Rc<Tree>> {
    p.files.iter().map(|f| first_below(f.select.as_ref().expect("a SELECT"), "assignClause").expect("an ASSIGN clause")).collect()
}

/// [MF] sjz1742952238557: with DIALECT"RM" the device types SORT-WORK, CARD-PUNCH, CARD-READER, CASSETTE and DISC are
/// recognized, and a device type of PRINTER with one character more (PRINTER1, PRINTER?) is a printer; before a name of
/// a file the device word is ignored, as PRINTER is, and without a name the file has the name of its SELECT (RM/COBOL
/// Language Reference 12, p. 79). Without DIALECT"RM" they are no device types. RM/COBOL itself has the five types and
/// PRINTER and PRINTER-1 as documentary device names, no PRINTER with another character.
#[test]
fn dialect_rm_device_types_sjz1742952238557() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F1 ASSIGN TO \"F1\".
    SELECT F2 ASSIGN TO DISC \"DISKFILE\".
    SELECT F3 ASSIGN TO CARD-READER \"IN\".
    SELECT F4 ASSIGN TO CARD-PUNCH \"OUT\".
    SELECT F5 ASSIGN TO CASSETTE \"TAPE\".
    SELECT F6 ASSIGN TO SORT-WORK.
    SELECT F7 ASSIGN TO PRINTER1.
    SELECT F8 ASSIGN TO PRINTER1 \"P\".
    SELECT F9 ASSIGN TO DISC FILE-NAME.
    SELECT F10 ASSIGN TO PRINTER.
    SELECT F11 ASSIGN TO PRINTER?.
    SELECT F12 ASSIGN TO PRINTER? \"Q\".
    SELECT F13 ASSIGN TO \"PRINTER?\".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X.
PROCEDURE DIVISION.
    STOP RUN.
";
    let (model, _) = built_with_dialect(source, "RM");
    let p = &model.programs[0];
    let a = assigns(p);
    let device = |i: usize| p.device(&a[i]).map(|(d, _)| d);
    assert_eq!(device(0), None);
    assert!(matches!(p.assigned_to(&a[0]), AssignedTo::Named(_)));
    assert_eq!((device(1), device(2), device(3), device(4), device(5)), (
        Some(Device::Rm(RmDevice::Disc)),
        Some(Device::Rm(RmDevice::CardReader)),
        Some(Device::Rm(RmDevice::CardPunch)),
        Some(Device::Rm(RmDevice::Cassette)),
        Some(Device::Rm(RmDevice::SortWork)),
    ));
    for i in 1..=5 {
        if i == 5 {
            assert!(matches!(p.assigned_to(&a[i]), AssignedTo::Internal), "{i}");
        } else {
            assert!(matches!(p.assigned_to(&a[i]), AssignedTo::Named(_)), "{i}");
        }
    }
    assert_eq!(device(6), Some(Device::Printer));
    assert!(matches!(p.assigned_to(&a[6]), AssignedTo::Printer(_)));
    assert_eq!(device(7), Some(Device::Printer));
    assert!(matches!(p.assigned_to(&a[7]), AssignedTo::Named(_)));
    assert_eq!(device(8), Some(Device::Rm(RmDevice::Disc)));
    assert!(matches!(p.assigned_to(&a[8]), AssignedTo::Named(_)));
    assert_eq!(device(9), Some(Device::Printer));
    assert!(matches!(p.assigned_to(&a[9]), AssignedTo::Printer(_)));
    assert_eq!(device(10), Some(Device::Printer));
    assert!(matches!(p.assigned_to(&a[10]), AssignedTo::Printer(_)));
    assert_eq!(device(11), Some(Device::Printer));
    assert!(matches!(p.assigned_to(&a[11]), AssignedTo::Named(_)));
    assert_eq!(device(12), None);
    assert!(matches!(p.assigned_to(&a[12]), AssignedTo::Named(_)));

    // Without DIALECT"RM" they are no device types; DISC is a name of a file.
    let (mf, _) = built(source, Dialect::MicroFocus);
    let q = &mf.programs[0];
    let b = assigns(q);
    assert_eq!(q.device(&b[1]).map(|(d, _)| d), None);
    match q.assigned_to(&b[1]) {
        AssignedTo::Named(n) => assert_eq!(text_of(&n).to_uppercase(), "DISC"),
        _ => panic!("DISC is not the name"),
    }
    // RM/COBOL itself has the same device types (Language Reference 12, p. 79), but no PRINTER with another character:
    // PRINTER1 and PRINTER? are no devices, PRINTER1 is a data-name, and PRINTER or PRINTER-1 without a name is the name of
    // its SELECT (p. 79; User's Guide p. 70). "PRINTER?" is only a file access name there (User's Guide p. 342).
    let (lang, _) = built(source, Dialect::Rm);
    let q = &lang.programs[0];
    let c = assigns(q);
    assert_eq!(q.device(&c[1]).map(|(d, _)| d), Some(Device::Rm(RmDevice::Disc)));
    assert!(matches!(q.assigned_to(&c[1]), AssignedTo::Named(_)));
    assert!(matches!(q.assigned_to(&c[5]), AssignedTo::Internal));
    assert_eq!(q.device(&c[6]).map(|(d, _)| d), None, "PRINTER1 is no printer of RM/COBOL");
    assert!(matches!(q.assigned_to(&c[6]), AssignedTo::Named(_)), "PRINTER1 is a data-name");
    assert!(matches!(q.assigned_to(&c[7]), AssignedTo::Other(_)), "PRINTER1 \\\"P\\\" is no ASSIGN of RM/COBOL");
    assert_eq!(q.device(&c[8]).map(|(d, _)| d), Some(Device::Rm(RmDevice::Disc)));
    assert!(matches!(q.assigned_to(&c[8]), AssignedTo::Named(_)));
    assert_eq!(q.device(&c[9]).map(|(d, _)| d), Some(Device::Rm(RmDevice::Printer)));
    assert!(matches!(q.assigned_to(&c[9]), AssignedTo::Internal));
    assert_ne!(q.device(&c[10]).map(|(d, _)| d), Some(Device::Rm(RmDevice::Printer)), "PRINTER? is no device of RM/COBOL");
    assert!(matches!(q.assigned_to(&c[10]), AssignedTo::Other(_)), "PRINTER? is no ASSIGN of RM/COBOL");
    assert_ne!(q.device(&c[11]).map(|(d, _)| d), Some(Device::Rm(RmDevice::Printer)), "PRINTER? is no device of RM/COBOL");
    assert!(matches!(q.assigned_to(&c[11]), AssignedTo::Other(_)), "PRINTER? with a name is no ASSIGN of RM/COBOL");
    assert_eq!(q.device(&c[12]).map(|(d, _)| d), None);
    match q.assigned_to(&c[12]) {
        AssignedTo::Named(n) => assert_eq!(text_of(&n), "\"PRINTER?\""),
        _ => panic!("\"PRINTER?\" is not the name"),
    }
}

/// [MF] sjz1742952238557 and RM/COBOL Language Reference 12, p. 79: the device words of ASSIGN are no data-names which
/// the compiler assumes, and the name after them is the file's.
#[test]
fn dialect_rm_assign_device_words_are_no_data_names_sjz1742952238557() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F1 ASSIGN TO DISC \"DISKFILE\".
    SELECT F2 ASSIGN TO DISC FILE-NAME.
    SELECT F3 ASSIGN TO PRINTER1.
    SELECT F4 ASSIGN TO SORT-WORK.
    SELECT F5 ASSIGN TO PRINTER1 \"P\".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC X.
PROCEDURE DIVISION.
    STOP RUN.
";
    let (mut model, options) = built_with_dialect(source, "RM");
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    let named: Vec<&str> = p.items.iter().filter_map(|i| i.name.as_deref()).collect();
    assert_eq!(named, ["W", "FILE-NAME"], "{:?}", p.issues);
    assert_eq!(item(p, "FILE-NAME").layout.map(|l| l.size), Some(255));
    let a = assigns(p);
    assert!(matches!(p.assigned_to(&a[0]), AssignedTo::Named(_)));
    match p.assigned_to(&a[1]) {
        AssignedTo::Named(n) => assert_eq!(text_of(&n).to_uppercase(), "FILE-NAME"),
        _ => panic!("FILE-NAME is not the name"),
    }
    assert!(matches!(p.assigned_to(&a[2]), AssignedTo::Printer(_)));
    assert!(matches!(p.assigned_to(&a[3]), AssignedTo::Internal));
    match p.assigned_to(&a[4]) {
        AssignedTo::Named(n) => assert_eq!(text_of(&n), "\"P\""),
        _ => panic!("P is not the name"),
    }
}

/// Keys in RECORD KEY, ALTERNATE RECORD KEY, READ ... KEY and START ... KEY are implicitly qualified by the file-name when
/// it is not their last qualifier, with DIALECT"RM" or DIALECT"ACU" (rdi1742952335634, sxw1742952255288,
/// xha1742952401834) and in RM/COBOL (Language Reference 12, pp. 86, 380, 416).
#[test]
fn dialect_rm_keys_qualified_by_file_rdi1742952335634_sxw1742952255288_xha1742952401834() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F1 ASSIGN TO \"F1\" ORGANIZATION INDEXED RECORD KEY IS K.
    SELECT F2 ASSIGN TO \"F2\" ORGANIZATION INDEXED RECORD KEY IS K.
DATA DIVISION.
FILE SECTION.
FD F1.
01 R1.
    05 K PIC X(2).
    05 A PIC X.
FD F2.
01 R2.
    05 K PIC X(2).
    05 B PIC X.
PROCEDURE DIVISION.
    READ F1 KEY IS K INVALID KEY CONTINUE.
    START F1 KEY IS EQUAL TO K INVALID KEY CONTINUE.
    READ F2 KEY IS K INVALID KEY CONTINUE.
    START F2 KEY IS EQUAL TO K INVALID KEY CONTINUE.
    STOP RUN.
";
    let ambiguous = |m: &Model| m.programs[0].issues.iter().filter(|i| i.id == ids::NAMES_AMBIGUOUS).count();
    let (mut mf, options) = built(source, Dialect::MicroFocus);
    lay_and_resolve(&mut mf, &options);
    assert!(ambiguous(&mf) > 0, "K is ambiguous without DIALECT\"RM\": {:?}", mf.programs[0].issues);

    let (mut rm, options) = built_with_dialect(source, "RM");
    lay_and_resolve(&mut rm, &options);
    let p = &rm.programs[0];
    assert_eq!(ambiguous(&rm), 0, "{:?}", p.issues);
    assert!(!p.issues.iter().any(|i| i.id == ids::NAMES_UNDEFINED), "{:?}", p.issues);
    let mut targets: HashSet<ItemId> = HashSet::new();
    for r in p.references.iter().filter(|r| r.name == "K") {
        match &r.outcome {
            Outcome::Resolved(Target { definition: Definition::Item(i), .. }) => {
                targets.insert(*i);
            }
            _ => panic!("K is not resolved: {:?}", r.outcome),
        }
    }
    assert_eq!(targets.len(), 2, "{targets:?}");

    // RM/COBOL itself qualifies them too (Language Reference 12, pp. 86, 380, 416).
    let (mut lang, options) = built(source, Dialect::Rm);
    lay_and_resolve(&mut lang, &options);
    assert_eq!(ambiguous(&lang), 0, "{:?}", lang.programs[0].issues);
}

/// [MF] rdi1742952335634, sxw1742952255288, xha1742952401834 and RM/COBOL Language Reference 12, pp. 380, 416: only the
/// key operand of an indexed file gets the file-name as its qualifier; a RELATIVE KEY of START, a name in a subscript
/// of a key is not qualified by the file.
#[test]
fn key_qualification_indexed_only_and_no_subscripts_rdi1742952335634_sxw1742952255288_xha1742952401834() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT I ASSIGN TO \"I\" ORGANIZATION INDEXED RECORD KEY IS K.
    SELECT J ASSIGN TO \"J\" ORGANIZATION INDEXED RECORD KEY IS J-K(IDX).
    SELECT R ASSIGN TO \"R\" ORGANIZATION RELATIVE ACCESS MODE DYNAMIC RELATIVE KEY IS REL-KEY.
DATA DIVISION.
FILE SECTION.
FD I.
01 RI.
    05 K PIC X(2).
FD J.
01 RJ.
    05 J-K PIC X(2).
    05 J-A PIC X.
FD R.
01 RR.
    05 A PIC X.
WORKING-STORAGE SECTION.
01 REL-KEY PIC 9(9).
01 IDX PIC 9.
01 K PIC X(2).
PROCEDURE DIVISION.
    START R KEY IS EQUAL TO REL-KEY INVALID KEY CONTINUE.
    READ I KEY IS K(IDX) INVALID KEY CONTINUE.
    START I KEY IS EQUAL TO K(IDX) INVALID KEY CONTINUE.
    STOP RUN.
";
    let check = |mut model: Model, options: &Options| {
        lay_and_resolve(&mut model, options);
        let p = &model.programs[0];
        assert!(!p.issues.iter().any(|i| i.id == ids::NAMES_UNDEFINED || i.id == ids::NAMES_AMBIGUOUS), "{:?}", p.issues);
        for (name, section) in [("REL-KEY", Section::WorkingStorage), ("IDX", Section::WorkingStorage)] {
            let mut seen = 0;
            for r in p.references.iter().filter(|r| r.name == name) {
                if let Outcome::Resolved(Target { definition: Definition::Item(i), .. }) = &r.outcome {
                    assert_eq!(p.items[*i].name.as_deref(), Some(name), "{name}");
                    assert_eq!(p.items[*i].section, section, "{name}");
                    seen += 1;
                } else {
                    panic!("{name} is not resolved: {:?}", r.outcome);
                }
            }
            assert!(seen > 0, "{name} is not referenced");
        }
    };
    let (rm, options) = built_with_dialect(source, "RM");
    check(rm, &options);
    let (acu, options) = built_with_dialect(source, "ACU");
    check(acu, &options);
    let (lang, options) = built(source, Dialect::Rm);
    check(lang, &options);
}

/// [MF] sjz1742952238557 and the RM/COBOL Language Reference 12: a data-name in CRT STATUS, CURSOR, RELATIVE KEY, FILE
/// STATUS, PADDING CHARACTER, LINAGE, RECORD ... DEPENDING ON, OCCURS ... DEPENDING ON and VALUE OF LABEL or FILE-ID, which is not
/// qualified and not defined in the Data Division, is assumed in the Working-Storage Section, with DIALECT"RM" and with an
/// E-level message (the remark `NAM002`), and the same for RM/COBOL itself.
#[test]
fn dialect_rm_implicit_data_names_sjz1742952238557() {
    let crt = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. A.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
SPECIAL-NAMES.
    CRT STATUS IS CRT-ST CURSOR IS CUR-ST.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X.
PROCEDURE DIVISION.
    STOP RUN.
";
    let check = |source: &str, expected: &[(&str, u64)]| {
        let (mut model, options) = built_with_dialect(source, "RM");
        lay_and_resolve(&mut model, &options);
        let p = &model.programs[0];
        assert_eq!(p.issues.iter().filter(|i| i.id == remarks::IMPLICIT_DATA_NAME && i.certainty == Certainty::Remark).count(), expected.len(), "{:?}", p.issues);
        assert!(!p.issues.iter().any(|i| i.id == ids::NAMES_UNDEFINED), "{:?}", p.issues);
        for &(name, size) in expected {
            let it = item(p, name);
            assert_eq!(it.section, Section::WorkingStorage, "{name}");
            assert!(it.parent.is_none(), "{name}");
            assert_eq!(it.layout.map(|l| l.size), Some(size), "{name}");
        }
    };
    check(crt, &[("CRT-ST", 4), ("CUR-ST", 6)]);
    let files = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. B.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN TO \"F\" PADDING CHARACTER IS PAD-CHAR FILE STATUS IS FSTAT.
    SELECT R ASSIGN TO \"R\" ORGANIZATION RELATIVE ACCESS MODE DYNAMIC RELATIVE KEY IS REL-KEY.
DATA DIVISION.
FILE SECTION.
FD F
    LINAGE IS LIN-COUNT LINES WITH FOOTING AT FOOT-LINE
    RECORD IS VARYING IN SIZE DEPENDING ON REC-DEP
    VALUE OF LABEL IS LABEL-NAME.
01 F-REC PIC X(5).
FD R.
01 R-REC PIC X.
WORKING-STORAGE SECTION.
01 W PIC X.
PROCEDURE DIVISION.
    STOP RUN.
";
    check(files, &[
        ("PAD-CHAR", 1),
        ("FSTAT", 2),
        ("REL-KEY", 4),
        ("LIN-COUNT", 4),
        ("FOOT-LINE", 4),
        ("REC-DEP", 4),
        ("LABEL-NAME", 256),
    ]);
    // GUID-DE0AF376: that of FILE-ID too, which HRLHLHPDF40S wants declared without DIALECT"RM".
    check(&files.replace("VALUE OF LABEL IS LABEL-NAME", "VALUE OF FILE-ID IS FILE-NAME").replace("FILE STATUS IS FSTAT", ""), &[
        ("PAD-CHAR", 1),
        ("REL-KEY", 4),
        ("LIN-COUNT", 4),
        ("FOOT-LINE", 4),
        ("REC-DEP", 4),
        ("FILE-NAME", 256),
    ]);
    let occurs = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. C.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 TBL.
    05 EL PIC X OCCURS 1 TO 3 TIMES DEPENDING ON OCC-K.
PROCEDURE DIVISION.
    STOP RUN.
";
    check(occurs, &[("OCC-K", 4)]);
}

/// RM/COBOL itself assumes the same data-names without a message (Language Reference 12, pp. 69, 70, 78, 79, 81, 83, 88,
/// 105, 107, 120), and its `ASSIGN` data-name is one of them (p. 79).
#[test]
fn rm_language_implicit_data_names_lrm_p120() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 TBL.
    05 EL PIC X OCCURS 1 TO 3 TIMES DEPENDING ON OCC-K.
PROCEDURE DIVISION.
    STOP RUN.
";
    let (mut model, options) = built(source, Dialect::Rm);
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    assert_eq!(item(p, "OCC-K").layout.map(|l| l.size), Some(4));
    assert!(p.issues.iter().all(|i| i.id != remarks::IMPLICIT_DATA_NAME), "{:?}", p.issues);

    let assign = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN TO FILE-NAME.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 W PIC X.
PROCEDURE DIVISION.
    STOP RUN.
";
    let (mut model, options) = built(assign, Dialect::Rm);
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    assert_eq!(item(p, "FILE-NAME").layout.map(|l| l.size), Some(256));
}

/// [MF] sjz1742952238557: with DIALECT"RM" an empty group has length zero and gives the warning COBCH0217 or COBCH0256
/// (the remark `DAT011`); without it, and in RM/COBOL which has no page for it (Language Reference 12, p. 105 speaks
/// only of records), it is an error (no PICTURE).
#[test]
fn dialect_rm_empty_group_sjz1742952238557() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
01 R.
    05 H.
    05 A PIC X VALUE \"a\".
PROCEDURE DIVISION.
    STOP RUN.
";
    let (mut model, options) = built_with_dialect(source, "RM");
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    for name in ["G", "H"] {
        assert_eq!(item(p, name).layout.map(|l| l.size), Some(0), "{name}");
        assert!(
            p.issues.iter().any(|i| i.id == remarks::EMPTY_GROUP && i.certainty == Certainty::Remark && i.text.contains("sjz1742952238557")),
            "{name}: {:?}",
            p.issues
        );
    }
    let (mut mf, options) = built(source, Dialect::MicroFocus);
    lay_and_resolve(&mut mf, &options);
    let q = &mf.programs[0];
    assert!(q.issues.iter().any(|i| i.id == ids::LAYOUT_LENGTH && i.certainty == Certainty::Sure && i.text.contains("no PICTURE")), "{:?}", q.issues);
    assert!(!q.issues.iter().any(|i| i.id == remarks::EMPTY_GROUP));
    let (mut lang, options) = built(source, Dialect::Rm);
    lay_and_resolve(&mut lang, &options);
    let q = &lang.programs[0];
    assert!(q.issues.iter().any(|i| i.id == ids::LAYOUT_LENGTH && i.certainty == Certainty::Sure && i.text.contains("no PICTURE")), "{:?}", q.issues);
    assert!(!q.issues.iter().any(|i| i.id == remarks::EMPTY_GROUP), "{:?}", q.issues);
}

/// RM/COBOL Language Reference 12, pp. 141 and 145: the USAGE of a group is that of the elementary items in it, and an
/// item of USAGE INDEX or POINTER, or of COMP-1 as COMP1"BINARY" has it, needs no PICTURE, so with DIALECT"RM" it is no
/// empty group (sjz1742952238557). COMP and, by COMP2"DECIMAL", COMP-2 need one: an entry in such a group without it is
/// an empty group.
#[test]
fn dialect_rm_items_with_the_usage_of_their_group_are_no_empty_groups_sjz1742952238557_lrm_p141_p145() {
    for usage in ["INDEX", "POINTER", "COMP-1"] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n77 X USAGE {usage}.\n\
             01 G USAGE {usage}.\n    05 A.\n    05 B.\n    05 H.\n        10 C.\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        );
        let (mut model, options) = built_with_dialect(&source, "RM");
        lay_and_resolve(&mut model, &options);
        let p = &model.programs[0];
        let size = |name: &str| item(p, name).layout.map(|l| l.size);
        let one = size("X").unwrap_or_else(|| panic!("{usage}: {:?}", p.issues));
        assert!(one > 0, "{usage}");
        assert_eq!(["A", "B", "C", "H", "G"].map(size), [one, one, one, one, 3 * one].map(Some), "{usage}: {:?}", p.issues);
        assert!(!p.issues.iter().any(|i| i.id == remarks::EMPTY_GROUP), "{usage}: {:?}", p.issues);
    }
    for usage in ["COMP", "COMP-2"] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 G USAGE {usage}.\n    05 A.\n    05 B PIC 9(3).\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        );
        let (mut model, options) = built_with_dialect(&source, "RM");
        lay_and_resolve(&mut model, &options);
        let p = &model.programs[0];
        assert_eq!(["A", "B", "G"].map(|n| item(p, n).layout.map(|l| l.size)), [Some(0), Some(3), Some(3)], "{usage}: {:?}", p.issues);
        assert_eq!(p.issues.iter().filter(|i| i.id == remarks::EMPTY_GROUP).count(), 1, "{usage}: {:?}", p.issues);
    }
}

/// The number of bytes in the USAGE of a group: with RM/COBOL and DIALECT"RM" for the items without a USAGE clause which are in no nearer
/// group with one (RM/COBOL Language Reference 12, p. 141; HRLHLHDRMF01U909), otherwise with Micro Focus for each binary item without a
/// number (HRLHLHPDF40Q). An item with a number keeps it, and one with
/// `COMP-1` its two bytes. The rows UBY-001 to UBY-005 of `design/cases/usage-bytes.tsv`.
#[test]
fn bytes_of_a_group_lrm_p141_hrlhlhdrmf01u909_hrlhlhpdf40q() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 G BINARY (4).\n 05 A PIC 9(2).\n 05 B PIC 9(2) BINARY.\n 05 C PIC 9(2) BINARY (3).\n\
        \x20 05 H BINARY.\n  10 D PIC 9(2).\n  10 E PIC 9(2) COMP-4.\n 05 I.\n  10 K PIC 9(2).\n  10 L PIC 9(2) COMP-5.\n\
        \x20 05 M DISPLAY.\n  10 N PIC 9(2).\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    let sizes = |(mut model, options): (Model, Options)| {
        lay_and_resolve(&mut model, &options);
        let p = &model.programs[0];
        ["A", "B", "C", "D", "E", "K", "L", "N"].map(|n| item(p, n).layout.map(|l| l.size).unwrap_or_else(|| panic!("{n}: {:?}", p.issues)))
    };
    assert_eq!(sizes(built(source, Dialect::Rm)), [4, 2, 3, 2, 2, 4, 2, 2]);
    assert_eq!(sizes(built_with_dialect(source, "RM")), [4, 2, 3, 2, 2, 4, 2, 2]);
    assert_eq!(sizes(built(source, Dialect::MicroFocus)), [4, 4, 3, 4, 4, 4, 4, 2]);
    // The two bytes of COMP-1 of a group are not those of an item with a USAGE of its own.
    let comp_1 = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 G COMP-1.\n 05 A PIC 9(4).\n 05 B PIC 9(9) BINARY.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    let in_binary = comp_1.replace("G COMP-1", "G BINARY (4)").replace("PIC 9(9) BINARY", "PIC 9(4) COMP-1");
    for (source, expected) in [(comp_1, [6, 2, 4]), (in_binary.as_str(), [6, 4, 2])] {
        for (mut model, options) in [built(source, Dialect::Rm), built_with_dialect(source, "RM")] {
            lay_and_resolve(&mut model, &options);
            assert_eq!(["G", "A", "B"].map(|n| item(&model.programs[0], n).layout.map(|l| l.size)), expected.map(Some), "{source}");
        }
    }
}

/// The USAGE COMP-1 of a group is that of the items in it (RM/COBOL Language Reference 12, p. 141), of two bytes with
/// COMP1"BINARY" (`S9(4) COMP`, whatever the PICTURE) and with -std=acu and -std=rm of cobc 3.2 (measured: 4 for the
/// group, -5 and 12345 kept), and signed in RM/COBOL with or without S (p. 142).
#[test]
fn comp_1_of_a_group_is_that_of_its_items_lrm_p141_p142() {
    let source = |a: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 G COMP-1.\n    05 A{a}.\n    05 B{a}.\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        )
    };
    let sizes = |p: &Program| ["A", "B", "G"].map(|n| item(p, n).layout.map(|l| l.size));
    for picture in ["", " PIC 9(8)"] {
        let (mut model, options) = built_with_dialect(&source(picture), "RM");
        lay_and_resolve(&mut model, &options);
        let p = &model.programs[0];
        assert_eq!(sizes(p), [Some(2), Some(2), Some(4)], "{picture}: {:?}", p.issues);
        assert_eq!(item(p, "A").picture.as_ref().map(|c| (c.digits, c.signed)), Some((4, true)), "{picture}");
    }
    for with in ["GC+ACU", "GC+RM"] {
        let rules = cobaltite_rules::Rules::load(&["GC".to_string(), with.to_string()], std::path::Path::new("")).unwrap();
        let (mut model, options) = built_with(&source(""), Options { rules: Arc::new(rules), ..Options::of(Dialect::GnuCobol) });
        lay_and_resolve(&mut model, &options);
        assert_eq!(sizes(&model.programs[0]), [Some(2), Some(2), Some(4)], "{with}: {:?}", model.programs[0].issues);
        // cobc 3.2: "'A' cannot have PICTURE clause" with -std=acu and -std=rm; that of an item which is COMP-1 itself does not count.
        let rules = cobaltite_rules::Rules::load(&["GC".to_string(), with.to_string()], std::path::Path::new("")).unwrap();
        let options = Options { rules: Arc::new(rules), ..Options::of(Dialect::GnuCobol) };
        let (model, _) = built_with(&source(" PIC 9(8)"), options.clone());
        let errors: Vec<&str> = model.programs[0].issues.iter().filter(|i| i.id == ids::DATA_PICTURE && i.certainty == Certainty::Sure).map(|i| i.text.as_str()).collect();
        assert_eq!(errors, ["A", "B"].map(|n| format!("{n} cannot have a PICTURE clause, as its group is COMP-1 (cobc 3.2, measured)")), "{with}");
        let own = source(" PIC 9(8) COMP-1").replace("G COMP-1.", "G.");
        let (mut model, options) = built_with(&own, options);
        lay_and_resolve(&mut model, &options);
        assert_eq!(sizes(&model.programs[0]), [Some(2), Some(2), Some(4)], "{with}");
        assert!(model.programs[0].issues.is_empty(), "{with}: {:?}", model.programs[0].issues);
    }
    let (mut model, options) = built(&source(" PIC 9(4)"), Dialect::Rm);
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    assert_eq!(sizes(p), [Some(2), Some(2), Some(4)], "{:?}", p.issues);
    assert_eq!(item(p, "A").picture.as_ref().map(|c| c.signed), Some(true));
}

/// GnuCOBOL with COMP1"BINARY" and no other rules: an item with a PICTURE is an error if the nearest group with a USAGE is
/// COMP-1, also through a group without one, and none if that group has another USAGE (cobc 3.2, measured with -std=default,
/// acu and rm: "'C' cannot have PICTURE clause").
#[test]
fn picture_in_a_comp_1_group_of_gnucobol_cobc_3_2_measured() {
    let of = |items: &str| {
        let source = format!(
            "$SET COMP1\"BINARY\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 G COMP-1.\n{items}PROCEDURE DIVISION.\n    STOP RUN.\n"
        );
        let (mut model, options) = built(&source, Dialect::GnuCobol);
        lay_and_resolve(&mut model, &options);
        let p = &model.programs[0];
        let errors: Vec<String> = p.issues.iter().filter(|i| i.certainty == Certainty::Sure).map(|i| i.text.clone()).collect();
        (errors, item(p, "C").layout.map(|l| l.size))
    };
    let error = vec!["C cannot have a PICTURE clause, as its group is COMP-1 (cobc 3.2, measured)".to_string()];
    assert_eq!(of("    05 C PIC 9(8).\n").0, error);
    assert_eq!(of("    05 H.\n        10 C PIC 9(8).\n").0, error);
    // Packed decimal, eight digits and the sign nibble.
    assert_eq!(of("    05 H COMP-3.\n        10 C PIC 9(8).\n"), (vec![], Some(5)));
}

/// An item of level 77 is no group, so without a PICTURE it is an error with DIALECT"RM" too: only "groups" have length
/// zero (sjz1742952238557).
#[test]
fn dialect_rm_level_77_is_no_empty_group_sjz1742952238557() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
77 A.
PROCEDURE DIVISION.
    STOP RUN.
";
    let (mut model, options) = built_with_dialect(source, "RM");
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    assert_eq!(item(p, "A").layout, None);
    assert!(p.issues.iter().any(|i| i.id == ids::LAYOUT_LENGTH && i.certainty == Certainty::Sure && i.text.contains("no PICTURE")), "{:?}", p.issues);
    assert!(!p.issues.iter().any(|i| i.id == remarks::EMPTY_GROUP), "{:?}", p.issues);
}

/// [MF] HRLHLHDRMF01U920 and sjz1742952238557: with DIALECT"RM" a procedure-name may be the same as a data-name.
#[test]
fn procedure_name_same_as_data_name_hrlhlhdrmf01u920() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(3) VALUE \"abc\".
PROCEDURE DIVISION.
MAIN.
    PERFORM X
    DISPLAY X
    STOP RUN.
X.
    DISPLAY \"P\".
";
    let (mut model, options) = built_with_dialect(source, "RM");
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    assert!(p.procedures.iter().any(|pr| pr.name == "X"));
    assert!(item(p, "X").name.is_some());
    assert_eq!(p.issues.iter().filter(|i| i.certainty == Certainty::Sure).count(), 0, "{:?}", p.issues);
}

/// Message 1080 (emsynt of Server Express 4.0 SP2) for a hexadecimal literal with an odd number of digits, which
/// HRLHLHCLANU014F001 allows: the remark `DAT012` at each. None for an even number, for a wrong digit, which is refused,
/// and with DIALECT"ACU", whose page has no message (BKRFRFSTRCRF2.1.2.2).
#[test]
fn odd_hexadecimal_literals_hrlhlhclanu014f001() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X VALUE x\"0\".
01 B PIC X VALUE x\"00\".
01 C PIC XX.
PROCEDURE DIVISION.
    MOVE \"a\" & X'123' TO C
    MOVE X\"12G\" TO C
    STOP RUN.
";
    let texts = |model: &Model| -> Vec<String> {
        model.programs[0].issues.iter().filter(|i| i.id == remarks::ODD_HEXADECIMAL && i.certainty == Certainty::Remark).map(|i| i.text.clone()).collect()
    };
    let (model, _) = built(source, Dialect::MicroFocus);
    let found = texts(&model);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].contains("X\"00\" (message 1080, HRLHLHCLANU014F001)") && found[1].contains("X\"0123\""), "{found:?}");
    assert!(texts(&built_with_dialect(source, "ACU").0).is_empty());
    assert!(texts(&built(source, Dialect::Ibm).0).is_empty());
}

/// A literal without a character is one space, with a message (1010, emsynt of Server Express 4.0 SP2; COBCH1178, son1742953227627): the
/// remark `DAT013` at each `""` and `c""`. None for a space, nor for another dialect.
#[test]
fn literals_without_a_character_son1742953227627() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 A PIC X VALUE \"\".
01 B PIC X VALUE \" \".
PROCEDURE DIVISION.
    MOVE '' TO A
    MOVE c\"\" TO B
    DISPLAY A B
    STOP RUN.
";
    let texts = |model: &Model| -> Vec<String> {
        model.programs[0].issues.iter().filter(|i| i.id == remarks::EMPTY_LITERAL && i.certainty == Certainty::Remark).map(|i| i.text.clone()).collect()
    };
    let found = texts(&built(source, Dialect::MicroFocus).0);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].starts_with("\"\" has no character, so it is one space") && found[1].starts_with("''") && found[2].starts_with("c\"\""), "{found:?}");
    assert!(texts(&built(&source.replace("c\"\"", "\"\""), Dialect::Ibm).0).is_empty());
}

/// `check` of `o"52"` for Micro Focus gives the point UDT064 with the pages which have it for managed COBOL only
/// (Nskd_n6eAYpo1iRdMHiGag of Visual COBOL 12.0, GUID-B2EFD991 of Enterprise Developer 2.1), not the reason for `%377` of
/// HP COBOL.
#[test]
fn octal_literals_in_check_nskd_n6eaypo1irdmhigag() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 99.
PROCEDURE DIVISION.
    MOVE o\"52\" TO N
    STOP RUN.
";
    let model = analyze(&parse(source), Options::of(Dialect::MicroFocus));
    let found: Vec<&Issue> = model.programs[0].issues.iter().filter(|i| i.id == ids::LITERALS_OCTAL).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    let text = &found[0].text;
    assert!(text.starts_with("not supported: the octal literal o\"52\"") && text.contains("(UDT064 unspecified.data.octal-literal-mf"), "{text}");
    assert!(text.contains("Nskd_n6eAYpo1iRdMHiGag") && text.contains("GUID-B2EFD991") && !text.contains("HP COBOL"), "{text}");
    assert_eq!(found[0].certainty, Certainty::Unsure);
}
