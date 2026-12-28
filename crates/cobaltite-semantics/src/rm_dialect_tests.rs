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
    let tree = parse(source);
    let options = Options::of(dialect);
    let mut model = Model::default();
    crate::build::programs(&tree, &mut model, &options.rules, &options.directives, None, None);
    (model, options)
}

fn as_dialect(model: &mut Model, dialect: &'static str) {
    for p in &mut model.programs {
        let s = Arc::make_mut(&mut p.settings);
        s.mf_dialect = dialect;
        if dialect == "RM" {
            s.rm = Some(true);
        }
    }
}

fn as_dialect_rm(model: &mut Model) {
    as_dialect(model, "RM");
}

fn add_implicit(model: &mut Model) {
    for i in 0..model.programs.len() {
        let (before, rest) = model.programs.split_at_mut(i);
        crate::build::add_rm_implicit_items(&mut rest[0], before);
    }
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
    let (mut model, _) = built(source, Dialect::MicroFocus);
    as_dialect_rm(&mut model);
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
    let (mut model, options) = built(source, Dialect::MicroFocus);
    as_dialect_rm(&mut model);
    for i in 0..model.programs.len() {
        model.programs[i].items.clear();
        model.programs[i].names.clear();
        let (before, rest) = model.programs.split_at_mut(i);
        rest[0].names_of_files(before);
    }
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    let named: Vec<&str> = p.items.iter().filter_map(|i| i.name.as_deref()).collect();
    assert_eq!(named, ["FILE-NAME"], "{:?}", p.issues);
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

    let (mut rm, options) = built(source, Dialect::MicroFocus);
    as_dialect_rm(&mut rm);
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
    let (mut rm, options) = built(source, Dialect::MicroFocus);
    as_dialect(&mut rm, "RM");
    check(rm, &options);
    let (mut acu, options) = built(source, Dialect::MicroFocus);
    as_dialect(&mut acu, "ACU");
    check(acu, &options);
    let (lang, options) = built(source, Dialect::Rm);
    check(lang, &options);
}

/// [MF] sjz1742952238557 and the RM/COBOL Language Reference 12: a data-name in CRT STATUS, CURSOR, RELATIVE KEY, FILE
/// STATUS, PADDING CHARACTER, LINAGE, RECORD ... DEPENDING ON, OCCURS ... DEPENDING ON and VALUE OF LABEL, which is not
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
        let (mut model, options) = built(source, Dialect::MicroFocus);
        as_dialect_rm(&mut model);
        add_implicit(&mut model);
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
    let (mut model, options) = built(source, Dialect::MicroFocus);
    as_dialect_rm(&mut model);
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
    let (mut model, options) = built(source, Dialect::MicroFocus);
    as_dialect_rm(&mut model);
    lay_and_resolve(&mut model, &options);
    let p = &model.programs[0];
    assert!(p.procedures.iter().any(|pr| pr.name == "X"));
    assert!(item(p, "X").name.is_some());
    assert_eq!(p.issues.iter().filter(|i| i.certainty == Certainty::Sure).count(), 0, "{:?}", p.issues);
}
