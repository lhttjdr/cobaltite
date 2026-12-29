//! What the class library of Micro Focus Personal COBOL for Windows 1.1 (1996) needs of the rules of
//! Micro Focus, each rule from its page, in programs of its own. The sources of the class library are
//! the vendor's and stay outside the repository (`reference/micro-focus/personal-cobol-1.1`).

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_source(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"))
}

fn lowered_source(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Rules::of(Dialect::MicroFocus), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &str) {
    assert_eq!(shown(lowered(data, procedure)), expected, "{procedure}");
}

/// What the programs show, or how they fail.
#[track_caller]
fn shown(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap_or_else(|e| panic!("{e:?}")), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    let errors = lowered(data, procedure).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// A program which is refused has another one in it, which calls a routine for files (HRCLRHCALL1S): the refusal is told, and
/// looking for the program which that CALL can find comes to its end, though the program around it is not there.
#[test]
fn refused_program_around_a_call_of_a_file_routine_hrclrhcall1s() {
    let source = |shown: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T PIC X(3) VALUE \"abc\".\nPROCEDURE DIVISION.\n\
             DISPLAY {shown}\nSTOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. B.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S PIC 9(4) COMP-5.\n\
             PROCEDURE DIVISION.\nCALL \"CBL_DELETE_FILE\" USING \"nofile\" RETURNING S\nEXIT PROGRAM.\nEND PROGRAM B.\nEND PROGRAM A.\n"
        )
    };
    assert!(lowered_source(&source("T(3:1)")).is_ok());
    let errors = lowered_source(&source("T(5:1)")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("(5:1) is not within")), "{errors:?}");
}

/// HRLHLHPDF40R of Visual COBOL 11.0 (lrpdf4 of Object COBOL 4.1): NEXT and START OF count from the
/// start of the DATA DIVISION outside the LINKAGE SECTION and EXTERNAL records, and no page tells
/// where a record is placed there. A record is laid out all the same, so two such offsets in one
/// record differ by a number: widget.cbl of Personal COBOL 1.1 has `78 p2widget-length value next -
/// p2widget-start-marker` in its Object-Storage Section, and gadget.cbl `78 gadget-start value
/// p2widget-length + 1`. The offsets themselves, and differences between records, stay unknown.
#[test]
fn constants_with_offsets_in_one_record_hrlhlhpdf40r() {
    let data = "01 W VALUE LOW-VALUES.\n78 W-START VALUE NEXT.\n 05 A PIC S9(9) COMP-5.\n 05 B PIC 9(4) COMP-5.\n\
                78 W-LENGTH VALUE NEXT - W-START.\n78 B-AT VALUE START OF B - START OF W.\n78 G-START VALUE W-LENGTH + 1.\n\
                01 V PIC X(8).\n78 OTHER VALUE NEXT - W-START.\n78 PLACE VALUE W-START + 2.";
    check(data, "DISPLAY W-LENGTH ' ' B-AT ' ' G-START.", "6 4 7\n");
    for name in ["W-START", "OTHER", "PLACE"] {
        refused(data, &format!("DISPLAY {name}."), &format!("not supported: {name}"));
    }
}

/// HRLHLHPDF40Q of Visual COBOL 11.0 (8.1.1.23 of lrpdf4 of Object COBOL 4.1): the typedef which
/// USAGE names is previously defined in the same source file. Typedef-names are data-names, unique
/// within a program "but excluding any contained program" (2.2.4 of lrclan of Object COBOL 4.1), so a
/// contained program may have its own of the same name, which it means, as guibase.cbl of Personal
/// COBOL 1.1 copies `c2.cpy` into the class and into methods; without one, that of the program
/// around it. Two of one name in one program are still ambiguous.
#[test]
fn types_of_a_contained_program_lrclan() {
    let source = |inner: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 INT IS TYPEDEF PIC S9(4) COMP-5.\n01 HDC IS TYPEDEF INT.\n\
             PROCEDURE DIVISION.\nCALL 'N'\nSTOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{inner}\n\
             PROCEDURE DIVISION.\nDISPLAY LENGTH OF X ' ' LENGTH OF Y.\nEND PROGRAM N.\nEND PROGRAM M.\n"
        )
    };
    let own = "01 INT IS TYPEDEF PIC S9(9) COMP-5.\n01 HDC IS TYPEDEF INT.\n01 X USAGE HDC.\n01 Y USAGE INT.";
    assert_eq!(shown(lowered_source(&source(own))), "000000004 000000004\n");
    assert_eq!(shown(lowered_source(&source("01 X USAGE HDC.\n01 Y USAGE INT."))), "000000002 000000002\n");
    let twice = "01 INT IS TYPEDEF PIC S9(9) COMP-5.\n01 INT IS TYPEDEF PIC S9(9) COMP-5.\n01 X USAGE INT.\n01 Y PIC X.";
    let errors = lowered_source(&source(twice)).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("there are several types INT before this")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("length of X is not known")), "{errors:?}");
}

/// Where the class library of Personal COBOL 1.1 is: COBALTITE_PCW, `reference/` of this checkout,
/// or that of the main one, as a worktree of git has none. Its text is the vendor's, so it is not in
/// the repository (reference/README.md); without it the tests which run it say so and pass.
fn library() -> Option<std::path::PathBuf> {
    const FOLDER: &str = "reference/micro-focus/personal-cobol-1.1";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut candidates: Vec<std::path::PathBuf> = std::env::var_os("COBALTITE_PCW").map(Into::into).into_iter().collect();
    candidates.push(root.join(FOLDER));
    let git = std::process::Command::new("git").args(["rev-parse", "--path-format=absolute", "--git-common-dir"]).current_dir(&root).output();
    if let Some(o) = git.ok().filter(|o| o.status.success()) {
        if let Some(main) = std::path::Path::new(String::from_utf8_lossy(&o.stdout).trim()).parent() {
            candidates.push(main.join(FOLDER));
        }
    }
    let found = candidates.into_iter().find(|c| c.join("base.cbl").is_file());
    if found.is_none() {
        eprintln!("Skipped: the class library of Personal COBOL 1.1 is not there (reference/README.md); COBALTITE_PCW can tell where it is");
    }
    found
}

/// The sources as `cobaltite run --dialect MF:OC-4.1 --rules MF --preprocess -I copybooks` takes
/// them, in fixed format, OC4.1 being the level of this code: each lowered after those before it,
/// for WITH DATA. Gives back the programs, or what is refused, as `file:line:column: text`.
fn lowered_files(files: &[std::path::PathBuf], copybooks: &std::path::Path) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let rules = Rules::of(Dialect::MicroFocus);
    let syntax = cobaltite_parser::Dialect::from_name("MF:OC-4.1").unwrap().with_rules(&rules).unwrap();
    let rules = rules.with_syntax(&syntax.full_name());
    let config = ParserConfig { format: SourceFormat::FIXED, preprocessing: true, copybook_paths: vec![copybooks.to_path_buf()], dialect: Some(syntax), executing: true, ..Default::default() };
    let parser = CobolParser::new(config).unwrap();
    let (mut all, mut trees, mut wrong) = (Vec::new(), Vec::new(), Vec::new());
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let results = parser.parse_file(file).unwrap();
        let Some(tree) = results.tree.filter(|_| results.valid) else {
            wrong.push(format!("{name}: could not parse: {:?}", results.errors));
            continue;
        };
        if let Err(e) = cobaltite_semantics::inherited::inherit_data(&trees, &tree) {
            wrong.push(format!("{name}: {e}"));
            continue;
        }
        trees.push(tree.clone());
        let model = cobaltite_semantics::analyze(&tree, Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
        match cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }) {
            Ok(programs) => all.push(programs),
            Err(errors) => wrong.extend(errors.into_iter().map(|e| {
                let at = e.position.file.as_deref().map_or(name.clone(), |f| std::path::Path::new(f).strip_prefix(copybooks.parent().unwrap()).map_or(f.to_string(), |r| r.display().to_string()));
                format!("{at}:{}:{}: {}", e.position.line, e.position.column, e.text)
            })),
        }
    }
    if wrong.is_empty() { Ok(cobaltite_ir::join(all)) } else { Err(wrong) }
}

/// What a driver of `tests/pcw` displays, run with these classes of the class library and of
/// `tests/pcw` after it.
fn driven(library: &std::path::Path, driver: &str, classes: &[&str]) -> String {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pcw");
    let mut files = vec![here.join(driver)];
    for c in classes {
        files.push(if here.join(c).is_file() { here.join(c) } else { library.join(c) });
    }
    shown(lowered_files(&files, &library.join("copybooks")))
}

/// Classes of the class library of Personal COBOL for Windows 1.1 (1996), executed as they are,
/// each with a driver in `tests/pcw` which names the pages of the classes they use; Base and the
/// classes which are not in the run are those the interpreter has, which do what their pages tell. The
/// class library reference of Server Express 4.0 SP2 has no pages of these classes, so what they
/// display follows from their source and those pages.
#[test]
fn class_library_classes_run_pcw() {
    let Some(library) = library() else { return };
    assert_eq!(driven(&library, "delegate-driver.cbl", &["delegate.cbl"]), "delegate\nnone\nremoved\n");
    assert_eq!(driven(&library, "recurset-driver.cbl", &["recurset.cbl"]), "1\n0\n0\n");
    assert_eq!(driven(&library, "text-driver.cbl", &["text.cbl"]), "0010\n0020\nhello \n0003\ncopied\n0001\n0000\n");
    assert_eq!(driven(&library, "event-driver.cbl", &["event.cbl"]), "0000\nno object\n0512\nsame\n");
    // Dependent of dependnt.cbl, not the one the interpreter has: "changed" goes to the dependents
    // by "asOrderedCollection" of an IdentitySet, which is refused with two, as no page tells
    // their order.
    assert_eq!(driven(&library, "dependnt-driver.cbl", &["dependnt.cbl", "model.cbl", "watcher.cbl"]), "told\nitself\nend\n");
}

/// The 76 sources of the class library, each after the classes it inherits from.
const LIBRARY: [&str; 76] = [
    "base.cbl", "dependnt.cbl", "alarm.cbl", "collectn.cbl", "sequence.cbl", "arrayed.cbl", "array.cbl", "intrnsic.cbl",
    "associtn.cbl", "guibase.cbl", "widget.cbl", "frame.cbl", "awindow.cbl", "bag.cbl", "behavior.cbl", "static.cbl",
    "bitmap.cbl", "gadget.cbl", "button.cbl", "callback.cbl", "chararry.cbl", "selnbttn.cbl", "checkbox.cbl", "clipbrd.cbl",
    "comp5.cbl", "compasoc.cbl", "compx.cbl", "cursor.cbl", "delegate.cbl", "window.cbl", "desktop.cbl", "valueset.cbl",
    "dictinry.cbl", "dilogbox.cbl", "dynarray.cbl", "listbox.cbl", "mlistbox.cbl", "elistbox.cbl", "event.cbl", "exptnmgr.cbl",
    "font.cbl", "group.cbl", "horiscrl.cbl", "icon.cbl", "idictnry.cbl", "iset.cbl", "keyboard.cbl", "label.cbl",
    "menuitem.cbl", "menu.cbl", "txtentry.cbl", "mle.cbl", "modal.cbl", "modeless.cbl", "mouse.cbl", "msgbox.cbl",
    "nachkbox.cbl", "radiobut.cbl", "naradbut.cbl", "nil.cbl", "ordrdcll.cbl", "p2emgr.cbl", "persist.cbl", "picx.cbl",
    "picx32.cbl", "popupmnu.cbl", "pushbutt.cbl", "recurset.cbl", "selnbox.cbl", "slistbox.cbl", "srtdclln.cbl", "subpane.cbl",
    "systemd.cbl", "text.cbl", "vertscrl.cbl", "vwindow.cbl",
];

/// All 76 sources of the class library, lowered together: what is still refused, with its place,
/// is in `tests/pcw/library-refusals.txt` (COBALTITE_PCW_UPDATE=1 writes it), by cause in
/// T0452 (the tally is in docs/dialects/compatibility/oo-micro-focus.md). All of them parse.
#[test]
fn class_library_refusals_pcw() {
    let Some(library) = library() else { return };
    let files: Vec<std::path::PathBuf> = LIBRARY.iter().map(|f| library.join(f)).collect();
    let got = lowered_files(&files, &library.join("copybooks")).err().unwrap_or_default();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pcw/library-refusals.txt");
    if std::env::var_os("COBALTITE_PCW_UPDATE").is_some() {
        std::fs::write(&path, got.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap().replace('\r', "");
    let expected: Vec<&str> = expected.lines().collect();
    assert!(!got.iter().any(|l| l.contains("could not parse")), "{got:#?}");
    assert_eq!(got, expected);
}
