//! Tests for copybook lookup and Replacing (with a custom in-band extractor).

use std::collections::VecDeque;
use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_cobol::sources::{locate_sql_include_file, locate_sql_include_in_order, ReplacementData, Replacing, ReplacingPhrase};
use cobaltite_cobol::{locate_in_order, CobolProject, CopybookPaths, Copybooks, Extensions, FirstFolder, Later, NameCase, ParserKind, StandardCobolProject};
use cobaltite_core::sources::{ListSource, Source};
use cobaltite_core::{Data, Position, Token};

/// The order of the extensions for a name without one. Micro Focus tries those of COPYEXT in
/// turn, and only these (HRCDRHCDIR27 of Visual COBOL 11.0): by default "cbl,CPY" on Windows and
/// ",cbl,cpy" on UNIX, names compared without case on Windows and in their case on UNIX ("both
/// upper and lower case extensions ... (UNIX only)"), which have to give the same file if the
/// platform is not known. A name with an extension is that of its file. Pro*COBOL tries its
/// default extension first, "usually COB" (2.3.3.1 "Filename Extensions" of its guide, 12.2 and
/// 23), in each folder in the order of 2.3.3.2 "Search Paths".
#[test]
fn extensions_in_order() {
    let root = std::env::temp_dir().join(format!("cobaltite-cobol-order-{}", std::process::id()));
    let (src, lib) = (root.join("src"), root.join("lib"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&lib).unwrap();
    let prog = src.join("PROG.cbl");
    for (folder, name) in [(&src, "PROG.cbl"), (&lib, "BOTH.cpy"), (&lib, "BOTH.cbl"), (&lib, "BARE"), (&lib, "BARE.cpy"), (&lib, "ALONE"), (&lib, "OTHER.cob"), (&lib, "INC.cbl"), (&lib, "INC.cob"), (&src, "INC.cpy")] {
        std::fs::write(folder.join(name), "").unwrap();
    }
    let paths = [lib.clone()];
    let list = |l: &[&str]| l.iter().map(|e| e.to_string()).collect::<Vec<_>>();
    let (windows, unix) = (Extensions::Only(list(&["CBL", "CPY"]), NameCase::Ignored), Extensions::Only(list(&["", "cbl", "cpy"]), NameCase::Exact));
    let locate = |name: &str, e: &Extensions| locate_in_order(name, None, Some(&prog), FirstFolder::OfSource, None, &paths, e, &Later::default());
    assert_eq!(locate("BOTH", &windows), Ok(Some(lib.join("BOTH.cbl"))));
    assert_eq!(locate("BARE", &windows), Ok(Some(lib.join("BARE.cpy"))));
    assert_eq!(locate("BARE", &unix), Ok(Some(lib.join("BARE"))));
    assert_eq!(locate("ALONE", &windows), Ok(None));
    assert_eq!(locate("OTHER", &unix), Ok(None));
    assert_eq!(locate("OTHER.cob", &windows), Ok(Some(lib.join("OTHER.cob"))));
    assert_eq!(locate("BARE", &Extensions::Only(list(&["CPY", ""]), NameCase::Ignored)), Ok(Some(lib.join("BARE.cpy"))));
    // The platform is not known: only where it matters.
    let either = Extensions::EitherOf { windows: list(&["CBL", "CPY"]), unix: list(&["", "cbl", "cpy"]) };
    assert_eq!(locate("BOTH", &either), Ok(Some(lib.join("BOTH.cbl"))));
    let why = locate("BARE", &either).unwrap_err();
    assert!(why.contains("the platform is not known") && why.contains("BARE.cpy on Windows"), "{why}");
    assert!(locate("ALONE", &either).unwrap_err().contains("none on Windows"));
    // As before, which takes the extension of copybooks.
    assert_eq!(locate("BOTH", &Extensions::Any), Ok(Some(lib.join("BOTH.cpy"))));

    // EXEC SQL INCLUDE: the folder of the program first, then the copybook folders; Pro*COBOL
    // its default extension first in all of them, then any.
    let include = |name: &str, e: &Extensions| locate_sql_include_in_order(name, Some(&prog), FirstFolder::OfSource, None, Some(&paths), e, &Later::default());
    let pro_cobol = Extensions::First(list(&["cob"]));
    assert_eq!(include("INC", &Extensions::Any), Ok(Some(src.join("INC.cpy"))));
    assert_eq!(include("INC", &pro_cobol), Ok(Some(lib.join("INC.cob"))));
    assert_eq!(include("BOTH", &pro_cobol), include("BOTH", &Extensions::Any));
    // INC.cpy in the first folder, INC.cbl, the first extension, in the second: which comes
    // first the manuals do not tell.
    let why = include("INC", &windows).unwrap_err();
    assert!(why.contains("INC.cpy and ") && why.contains("INC.cbl are both candidates"), "{why}");
    assert!(locate("INC", &windows).unwrap_err().contains("HHBUCHCOMP0D"));
    assert_eq!(locate("INC", &Extensions::Only(list(&["CPY"]), NameCase::Ignored)), Ok(Some(src.join("INC.cpy"))));
    assert!(include("BARE", &either).is_err());

    let _ = std::fs::remove_dir_all(&root);
}

/// The folder before the copybook paths. IBM under z/OS UNIX takes the current one, then -I and
/// SYSLIB ("Copy member search order" of Enterprise COBOL 6.1 and 6.2), so does EXEC SQL
/// INCLUDE of Pro*COBOL ("searches first in the current directory", the INCLUDE option of its
/// guide, 8.0.5 to 26) and COPYSEARCH"RM-EXPANDED" of Micro Focus; COPYSEARCH"RM" takes only
/// the current one, and the page does not tell whether the copybook paths come after it
/// (GUID-FBE3DF53).
#[test]
fn first_folder() {
    let root = std::env::temp_dir().join(format!("cobaltite-cobol-first-{}", std::process::id()));
    let (src, work, lib) = (root.join("src"), root.join("work"), root.join("lib"));
    for (folder, names) in [(&src, &["PROG.cbl", "X.cpy"][..]), (&work, &["X.cpy", "W.cpy"]), (&lib, &["X.cpy", "L.cpy"])] {
        std::fs::create_dir_all(folder).unwrap();
        for name in names {
            std::fs::write(folder.join(name), "").unwrap();
        }
    }
    let prog = src.join("PROG.cbl");
    let paths = [lib.clone()];
    let cpy = Extensions::Only(vec!["CPY".to_string()], NameCase::Ignored);
    let locate = |name: &str, first: FirstFolder, e: &Extensions| locate_in_order(name, None, Some(&prog), first, Some(&work), &paths, e, &Later::default());
    for e in [&Extensions::Any, &cpy] {
        assert_eq!(locate("X", FirstFolder::OfSource, e), Ok(Some(src.join("X.cpy"))));
        assert_eq!(locate("X", FirstFolder::Working, e), Ok(Some(work.join("X.cpy"))));
        assert_eq!(locate("L", FirstFolder::Working, e), Ok(Some(lib.join("L.cpy"))));
        assert_eq!(locate("X", FirstFolder::OnlyWorking, e), Ok(Some(work.join("X.cpy"))));
        assert_eq!(locate("W", FirstFolder::OnlyWorking, e), Ok(Some(work.join("W.cpy"))));
        let why = locate("L", FirstFolder::OnlyWorking, e).unwrap_err();
        assert!(why.contains("COPYSEARCH\"RM\"") && why.contains("GUID-FBE3DF53"), "{why}");
        assert_eq!(locate("NONE", FirstFolder::OnlyWorking, e), Ok(None));
    }
    let include = |name: &str, first: FirstFolder| {
        locate_sql_include_in_order(name, Some(&prog), first, Some(&work), Some(&paths), &Extensions::First(vec!["cob".to_string()]), &Later::default())
    };
    assert_eq!(include("X", FirstFolder::Working), Ok(Some(work.join("X.cpy"))));
    assert_eq!(include("X", FirstFolder::OfSource), Ok(Some(src.join("X.cpy"))));
    assert!(include("L", FirstFolder::OnlyWorking).unwrap_err().contains("GUID-FBE3DF53"));
    // The current folder of this process, unless the project sets another.
    let mut project = StandardCobolProject::new();
    assert_eq!(project.working_folder(), std::env::current_dir().ok());
    project.set_working_folder(Some(work.clone()));
    assert_eq!(project.working_folder(), Some(work.clone()));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn copybook_lookup() {
    let root = std::env::temp_dir().join(format!("cobaltite-cobol-test-{}", std::process::id()));
    let src = root.join("src");
    let lib = root.join("lib");
    let sub = lib.join("SUB");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(src.join("PROG.cbl"), "").unwrap();
    std::fs::write(src.join("LOCAL.cpy"), "").unwrap();
    std::fs::write(lib.join("Shared.CPY"), "").unwrap();
    std::fs::write(lib.join("SQLCA"), "").unwrap();
    std::fs::write(lib.join("NOTCOPY.txt"), "").unwrap();
    std::fs::write(sub.join("INLIB.cpy"), "").unwrap();
    std::fs::write(lib.join("DCTRN.cbl"), "01 A PIC X.").unwrap();
    std::fs::write(lib.join("OTHER.cbl"), "Program-Id. OTHER.").unwrap();
    let last = root.join("last");
    std::fs::create_dir_all(&last).unwrap();
    std::fs::write(last.join("DCTRN.cpy"), "").unwrap();

    let prog = src.join("PROG.cbl");
    let mut project = StandardCobolProject::new();
    project.add_copybook_path(lib.clone()).unwrap();
    project.add_copybook_path(last).unwrap();
    assert!(project.add_copybook_path(root.join("missing")).is_err());

    assert_eq!(project.locate_copybook("LOCAL", None, Some(&prog)), Some(src.join("LOCAL.cpy")));
    assert_eq!(project.locate_copybook("\"shared\"", None, Some(&prog)), Some(lib.join("Shared.CPY")));
    assert_eq!(project.locate_copybook("INLIB", Some("'SUB'"), Some(&prog)), Some(sub.join("INLIB.cpy")));
    assert_eq!(project.locate_copybook("NOTCOPY", None, Some(&prog)), None);
    // The earlier folder wins, whatever the extension. Programs do not count.
    assert_eq!(project.locate_copybook("DCTRN", None, Some(&prog)), Some(lib.join("DCTRN.cbl")));
    assert_eq!(project.locate_copybook("OTHER", None, Some(&prog)), None);
    // An extension tells which file is meant, and one which is not there is missing.
    for name in ["BOOK.cpy", "BOOK.fd", "BOOK.ws.cpy"] {
        std::fs::write(lib.join(name), "").unwrap();
    }
    assert_eq!(project.locate_copybook("BOOK.FD", None, Some(&prog)), Some(lib.join("BOOK.fd")));
    assert_eq!(project.locate_copybook("BOOK", None, Some(&prog)), Some(lib.join("BOOK.cpy")));
    assert_eq!(project.locate_copybook("BOOK.WS", None, Some(&prog)), Some(lib.join("BOOK.ws.cpy")));
    assert_eq!(project.locate_copybook("BOOK.SEL", None, Some(&prog)), None);
    // The source file itself is excluded.
    assert_eq!(project.locate_copybook("PROG.cbl", None, Some(&prog)), None);
    assert_eq!(project.parser_for(Some(&src.join("LOCAL.cpy"))), ParserKind::Copybook);
    assert_eq!(project.parser_for(Some(&prog)), ParserKind::CompilationGroup);

    let mut copybooks = Copybooks::new();
    copybooks.add_path(lib.clone());
    assert_eq!(copybooks.locate("Shared", None, None), Some(lib.join("Shared.CPY")));

    assert_eq!(locate_sql_include_file("SQLCA", Some(&prog), project.copybook_paths()), Some(lib.join("SQLCA")));
    assert_eq!(locate_sql_include_file("SQLCA", Some(&prog), None), None);
    // As Pro*COBOL looks for it: in the current directory, taken to be that of the program,
    // then in the folders of INCLUDE in their order; the built-in copybooks are last.
    let last = root.join("last");
    std::fs::write(last.join("SQLCA.cob"), "").unwrap();
    let paths = [last.clone(), lib.clone()];
    assert_eq!(locate_sql_include_file("SQLCA", Some(&prog), Some(&paths)), Some(last.join("SQLCA.cob")));
    std::fs::write(src.join("SQLCA.cob"), "").unwrap();
    assert_eq!(locate_sql_include_file("SQLCA", Some(&prog), Some(&paths)), Some(src.join("SQLCA.cob")));

    let _ = std::fs::remove_dir_all(&root);
}

fn tok(text: &str, pos: i32) -> Data {
    let p = Position::new(None, pos, 1, pos);
    Data::Token(Token::new(text, p.clone(), p, &[]))
}

/// Replaces a single word by another.
struct Word(&'static str, &'static str);

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} BY {}", self.0, self.1)
    }
}

impl ReplacingPhrase for Word {
    fn applied_to(&self, source: &mut dyn Source, replacement: &mut VecDeque<Data>) -> bool {
        let d = source.next().unwrap();
        if d.as_token().map(|t| t.text() == self.0).unwrap_or(false) {
            replacement.push_back(tok(self.1, 0));
            true
        } else {
            source.unshift(d);
            false
        }
    }
}

#[test]
fn replacing_applies_in_band_instructions() {
    let phrases: Rc<Vec<Rc<dyn ReplacingPhrase>>> = Rc::new(vec![Rc::new(Word("A", "X"))]);
    let on = Data::from(ReplacementData::new(true, false, phrases.clone()));
    assert!(on.as_custom::<ReplacementData>().is_some_and(|r| r.activates()));
    let input = vec![
        tok("A", 1),
        on,
        tok("A", 2),
        tok(",", 3),
        tok("B", 4),
        tok("A", 5),
        Data::from(ReplacementData::new(false, false, phrases)),
        tok("A", 6),
    ];
    let mut r = Replacing::new(Box::new(ListSource::new(input)));
    let mut out = Vec::new();
    while let Some(d) = r.next() {
        out.push(d.as_token().unwrap().text().to_string());
    }
    assert_eq!(out, vec!["A", "X", ",", "B", "X", "A"]);
}

/// What reading a source takes is recorded for the caches of the index: the folder of a program named
/// without one is the current folder, `.` (HHBUCHCOMP0D, T0417), and the folders of COBCPY are listed,
/// also one which is not there, where a copybook can come (see `cobaltite_core::inputs`).
#[test]
fn folders_looked_in_are_recorded() {
    let later = Later { folders: vec![PathBuf::from("no-such-cobcpy-folder")], ..Later::default() };
    let (found, read) = cobaltite_core::inputs::recorded(|| {
        locate_in_order("NO-SUCH-COPYBOOK", None, Some(Path::new("MAIN.cbl")), FirstFolder::OfSource, None, &[], &Extensions::Any, &later)
    });
    assert_eq!(found, Ok(None));
    assert!(read.folders.contains(Path::new(".")), "{:?}", read.folders);
    assert!(read.folders.iter().any(|f| f.ends_with("no-such-cobcpy-folder")), "{:?}", read.folders);
}
