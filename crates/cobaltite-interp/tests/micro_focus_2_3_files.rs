//! The filename mapping of Enterprise Developer and Visual COBOL 2.1 to 2.3 Update 2 (levels 16 to 18), by programs
//! run with `MF:VC-2.3-U2` and the others: every element (ファイル名マッピング, BKFHFHNAMEU002 of Visual COBOL 2.3 Update 2),
//! several paths apart by `;` (複数パス, BKFHFHNAMES009) with SEARCHONCREATE (HRFLRHEXFH29), COBDATA reserved on Windows
//! before 2.3 (HRENRHENVV01 of 2.1 to 2.2 Update 2), COBCONFIG_ on Windows (HRRTRHRTCF01 of Visual COBOL 2.3 Update 2,
//! HODD00COMP). The programs set the variables themselves (DISPLAY UPON ENVIRONMENT-NAME and ENVIRONMENT-VALUE), which
//! the mapping reads as those of the environment.

mod unix_names;

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(source: &str, syntax: &str, platform: Option<Platform>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = platform;
    rules.syntax = Some(syntax.to_string());
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// The source of a program which sets `variables`, then opens the file assigned to `to` (as written after ASSIGN TO,
/// OPTIONAL if `optional`) in `mode`: INPUT reads and shows a record, the others write "new". `head` comes first.
fn program(head: &str, to: &str, optional: bool, variables: &[(&str, &str)], mode: &str) -> String {
    let set: String = variables
        .iter()
        .map(|(n, v)| format!("    DISPLAY \"{n}\" UPON ENVIRONMENT-NAME\n    DISPLAY \"{v}\" UPON ENVIRONMENT-VALUE\n"))
        .collect();
    let action = if mode == "INPUT" { "READ F DISPLAY R" } else { "WRITE R FROM \"new\"" };
    let optional = if optional { "OPTIONAL " } else { "" };
    format!(
        "{head}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         \x20   SELECT {optional}F ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
         FD F.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{set}    OPEN {mode} F\n\
         \x20   DISPLAY S\n    IF S(1:1) = \"0\" {action} CLOSE F END-IF\n    STOP RUN.\n"
    )
}

/// What the program shows, and the error which stops it.
fn ran(source: &str, syntax: &str, platform: Option<Platform>) -> String {
    let mut out = Vec::new();
    match run(&lowered(source, syntax, platform).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

fn opened_by(to: &str, variables: &[(&str, &str)], mode: &str, syntax: &str, platform: Option<Platform>) -> String {
    ran(&program("", to, false, variables, mode), syntax, platform)
}

fn opened(to: &str, variables: &[(&str, &str)], mode: &str) -> String {
    opened_by(to, variables, mode, "MF:VC-2.3-U2", Some(Platform::Unix))
}

/// A folder of its own, with the folders a and b, and b/f.txt, which holds "abc".
fn folder(name: &str) -> std::path::PathBuf {
    let dir = unix_names::folder(&format!("cobaltite-mf23-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("a")).unwrap();
    std::fs::create_dir_all(dir.join("b")).unwrap();
    std::fs::write(dir.join("b").join("f.txt"), "abc\n").unwrap();
    dir
}

fn refused(shown: String, part: &str) {
    assert!(shown.contains("not supported: the file ") && shown.contains(part), "{part:?}: {shown}");
}

/// Several paths in dd_DIR, `<a>;<b>;` as on the page, with the file only in `<b>` (複数パス, BKFHFHNAMES009 of Visual
/// COBOL 2.3 Update 2): OPEN INPUT and EXTEND take the first path where the file is, OPEN OUTPUT the first path
/// (SEARCHONCREATE OFF, its default, HRFLRHEXFH29); a file which is in none is made in the first by OPTIONAL EXTEND, and
/// INPUT gives 35. The same for 2.1 and level 18 alone, and on UNIX, where `;` is the separator too.
#[test]
fn path_lists_of_2_3_bkfhfhnames009() {
    let dir = folder("lists");
    let d = dir.display().to_string();
    let list = format!("{d}/a;{d}/b;");
    let dd = [("dd_DIR", list.as_str())];
    assert_eq!(opened("\"DIR/f.txt\"", &dd, "INPUT"), "00\nabc\n");
    for syntax in ["MF:VC-2.1", "MF:LEVEL-18"] {
        assert_eq!(opened_by("\"DIR/f.txt\"", &dd, "INPUT", syntax, Some(Platform::Unix)), "00\nabc\n", "{syntax}");
    }
    assert_eq!(opened("\"DIR/f.txt\"", &dd, "EXTEND"), "00\n");
    assert_eq!(std::fs::read_to_string(dir.join("b").join("f.txt")).unwrap(), "abc\nnew\n");
    assert!(!dir.join("a").join("f.txt").exists());
    assert_eq!(opened("\"DIR/f.txt\"", &dd, "OUTPUT"), "00\n");
    assert_eq!(std::fs::read_to_string(dir.join("a").join("f.txt")).unwrap(), "new\n");
    assert_eq!(std::fs::read_to_string(dir.join("b").join("f.txt")).unwrap(), "abc\nnew\n");
    // In none of the paths.
    assert_eq!(opened("\"DIR/g.txt\"", &dd, "INPUT"), "35\n");
    assert_eq!(ran(&program("", "\"DIR/g.txt\"", true, &dd, "EXTEND"), "MF:VC-2.3-U2", Some(Platform::Unix)), "05\n");
    assert_eq!(std::fs::read_to_string(dir.join("a").join("g.txt")).unwrap(), "new\n");
    assert!(!dir.join("b").join("g.txt").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// OPEN OUTPUT of a path list before Server Express 4.0 SP2 and Net Express 5.0 looks for the file: "For files opened
/// I/O, OUTPUT or EXTEND, if the file is not found on any part of the path, it will be created in the first directory in
/// the search sequence" (3.3.1 of fhname of Net Express 3.0, 3.1, 4.0, Server Express 1.0 and 2.0; Server Express 2.2 in
/// Japanese). Level 12 (Net Express 4.0 or 5.0) and Server Express 4.0 SP1 may be either, refused where the two differ,
/// before the file is made.
#[test]
fn output_of_lists_before_4_0_sp2_fhname() {
    for syntax in ["MF:SX-2.2", "MF:NE-3.1", "MF:LEVEL-11"] {
        let dir = folder("older");
        let d = dir.display().to_string();
        let list = format!("{d}/a;{d}/b;");
        let dd = [("dd_DIR", list.as_str())];
        assert_eq!(opened_by("\"DIR/f.txt\"", &dd, "OUTPUT", syntax, Some(Platform::Unix)), "00\n", "{syntax}");
        assert_eq!(std::fs::read_to_string(dir.join("b").join("f.txt")).unwrap(), "new\n", "{syntax}");
        assert!(!dir.join("a").join("f.txt").exists(), "{syntax}");
        assert_eq!(opened_by("\"DIR/g.txt\"", &dd, "OUTPUT", syntax, Some(Platform::Unix)), "00\n", "{syntax}");
        assert_eq!(std::fs::read_to_string(dir.join("a").join("g.txt")).unwrap(), "new\n", "{syntax}");
        let _ = std::fs::remove_dir_all(&dir);
    }
    for syntax in ["MF:LEVEL-12", "MF:SX-4.0-SP1"] {
        let dir = folder("either");
        let d = dir.display().to_string();
        let list = format!("{d}/a;{d}/b;");
        let dd = [("dd_DIR", list.as_str())];
        let shown = opened_by("\"DIR/f.txt\"", &dd, "OUTPUT", syntax, Some(Platform::Unix));
        refused(shown.clone(), "is opened OUTPUT and is in");
        assert!(shown.contains("3.3.1 of fhname") && !shown.starts_with("00"), "{syntax}: {shown}");
        assert!(!dir.join("a").join("f.txt").exists(), "{syntax}");
        assert_eq!(std::fs::read_to_string(dir.join("b").join("f.txt")).unwrap(), "abc\n", "{syntax}");
        // In no path: the first, as both say.
        assert_eq!(opened_by("\"DIR/g.txt\"", &dd, "OUTPUT", syntax, Some(Platform::Unix)), "00\n", "{syntax}");
        assert!(dir.join("a").join("g.txt").exists(), "{syntax}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What a path list refuses, each at the OPEN which reaches it, before any file is made (BKFHFHNAMES009, BKFHFHNAMES010,
/// HRENRHENVV01): lists in two elements; an empty entry before the last; a list with an empty last entry where the file
/// is in no path but at the name without the list (the empty entry may be the current directory); a library; COBDATA
/// with a path which has no separator, or with DIALECT"ACU".
#[test]
fn path_lists_refused_bkfhfhnames009() {
    let dir = folder("refused");
    let d = dir.display().to_string();
    let two = [("dd_DIR", format!("{d}/a;{d}/b")), ("dd_SUB", "x;y".to_string())];
    let two: Vec<(&str, &str)> = two.iter().map(|(n, v)| (*n, v.as_str())).collect();
    refused(opened("\"DIR/SUB/n.txt\"", &two, "OUTPUT"), "both have several paths");
    let middle = format!("{d}/a;;{d}/b");
    refused(opened("\"DIR/n.txt\"", &[("dd_DIR", &middle)], "OUTPUT"), "with an empty one before the last");
    // The name without the list is <d>/f.txt: dd_DIR maps the element DIR of <d>/DIR/f.txt.
    std::fs::write(dir.join("f.txt"), "abc\n").unwrap();
    refused(opened(&format!("\"{d}/DIR/f.txt\""), &[("dd_DIR", "a;c;")], "INPUT"), "the list ends with an empty entry");
    // Without the empty entry the file is looked for in the paths alone.
    assert_eq!(opened(&format!("\"{d}/DIR/f.txt\""), &[("dd_DIR", "a;c")], "INPUT"), "35\n");
    let library = format!("{d}/a;{d}/lib.lbr");
    refused(opened("\"DIR/n.txt\"", &[("dd_DIR", &library)], "OUTPUT"), "BKFHFHNAMES010");
    refused(opened("\"NF\"", &[("dd_NF", "na;nb"), ("COBDATA", &d)], "OUTPUT"), "of which na has no separator");
    // ACU sets DISPLAY"CRT", which needs a screen.
    let acu = "$SET DIALECT\"ACU\" DISPLAY\"CONSOLE\"\n";
    let list = format!("{d}/a;{d}/b");
    let source = program(acu, "\"DIR/n.txt\"", false, &[("dd_DIR", &list), ("COBDATA", &d)], "OUTPUT");
    refused(ran(&source, "MF:VC-2.3-U2", Some(Platform::Unix)), "DIALECT\"ACU\"");
    for made in [dir.join("a").join("n.txt"), dir.join("b").join("n.txt"), dir.join("na"), "na".into()] {
        assert!(!made.exists(), "{}", made.display());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Of levels 16 to 18 (BKFHFHNAMEU002 of Visual COBOL 2.3 Update 2): `:` is a character of a path on UNIX, not the
/// separator of a list of COBOL 3.2 (system-reference-1-51); dd_ wins over DD_, and DD_ alone maps (HRENRHENVV01 of
/// 2.3 Update 2; mgfile of Server Express 4.0 SP2); an unmapped last element with `$` stays (HHFLCHNAME06); ASSIGN TO
/// EXTERNAL is mapped by what follows its last hyphen (BKFHFHNAMES006).
#[test]
fn elements_of_2_3_bkfhfhnameu002() {
    let dir = folder("elements");
    let d = dir.display().to_string();
    // On Windows a stream of the file c.
    let colon = format!("{d}/c:x");
    std::fs::write(&colon, "col\n").unwrap();
    std::fs::write(dir.join("$X"), "dol\n").unwrap();
    assert_eq!(opened_by("\"C\"", &[("dd_C", &colon)], "INPUT", "MF:LEVEL-18", Some(Platform::Unix)), "00\ncol\n");
    let (lower, upper) = (format!("{d}/b/f.txt"), format!("{d}/c:x"));
    // Windows has them as one variable.
    if !cfg!(windows) {
        assert_eq!(opened("\"E\"", &[("dd_E", &lower), ("DD_E", &upper)], "INPUT"), "00\nabc\n");
    }
    assert_eq!(opened("\"E2\"", &[("DD_E2", &upper)], "INPUT"), "00\ncol\n");
    assert_eq!(opened(&format!("\"{d}/$X\""), &[], "INPUT"), "00\ndol\n");
    assert_eq!(opened("EXTERNAL A-B-C-DEFG", &[("dd_DEFG", &lower)], "INPUT"), "00\nabc\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// COBDATA on Windows: "システムで使用するために予約されています" in Enterprise Developer 2.1 to 2.2 Update 2
/// (HRENRHENVV01 of ED22U2), so refused there and at level 18 alone, which may be 2.2 Update 2, before any file is made;
/// from 2.3 it locates data files (HRENRHENVV01 of VC23U2), on UNIX in all (BKCYCYAENV).
#[test]
fn cobdata_on_windows_hrenrhenvv01() {
    let dir = folder("cobdata");
    let d = dir.display().to_string();
    let cobdata = [("COBDATA", d.as_str())];
    let windows = Some(Platform::Windows);
    for syntax in ["MF:VC-2.1", "MF:VC-2.2-U2", "MF:LEVEL-16", "MF:LEVEL-18"] {
        let shown = opened_by("\"out.txt\"", &cobdata, "OUTPUT", syntax, windows);
        refused(shown, "HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2");
    }
    refused(opened_by("\"out.txt\"", &cobdata, "OUTPUT", "MF:VC-2.2-U2", None), Platform::HOW_TO_SET);
    let made = std::path::PathBuf::from(format!("{d}\\out.txt"));
    assert!(!made.exists());
    assert_eq!(opened_by("\"out.txt\"", &cobdata, "OUTPUT", "MF:VC-2.3-U2", windows), "00\n");
    // A line of Windows ends with x"0D0A" (BKFHFHORGSS005).
    assert_eq!(std::fs::read_to_string(&made).unwrap(), "new\r\n");
    let _ = std::fs::remove_file(&made);
    assert_eq!(opened_by("\"f.txt\"", &[("COBDATA", &format!("{d}/b"))], "INPUT", "MF:VC-2.2-U2", Some(Platform::Unix)), "00\nabc\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A run of its own ([`run_of_2_x`]), as the configuration files are read once: between `[[` and `]]` what it shows, or
/// the error which stops it.
fn run_alone(dir: &std::path::Path, syntax: &str, windows: bool, source: &str, env: &[(&str, &str)]) -> String {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "run_of_2_x", "--ignored", "--nocapture", "--test-threads=1"])
        .current_dir(dir)
        .env("COBALTITE_SYNTAX", syntax)
        .env("COBALTITE_PROGRAM", source)
        .env("COBALTITE_PLATFORM", if windows { "windows" } else { "unix" })
        .env_remove("COBCONFIG")
        .env_remove("COBCONFIG_")
        .env_remove("COBDIR")
        .env_remove("EXTFH")
        .env_remove("COBDATA");
    command.envs(env.iter().copied());
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let shown = text.split_once("[[").and_then(|(_, rest)| rest.split_once("]]")).map(|(s, _)| s.to_string());
    shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr)))
}

/// SEARCHONCREATE=ON under [XFH-DEFAULT] of the file handler configuration file: OPEN OUTPUT looks for the file in the
/// paths of the list and overwrites it there (HRFLRHEXFH29; BKFHFHNAMES009). It can be only under [XFH-DEFAULT]: under
/// another tag the run is refused before its first statement, and makes no file.
#[test]
fn search_on_create_hrflrhexfh29() {
    let dir = folder("search");
    let d = dir.display().to_string();
    let list = format!("{d}/a;{d}/b;");
    let source = program("", "\"DIR/f.txt\"", false, &[("dd_DIR", &list)], "OUTPUT");
    let on = dir.join("on.cfg");
    std::fs::write(&on, "[XFH-DEFAULT]\nSEARCHONCREATE=ON\n").unwrap();
    assert_eq!(run_alone(&dir, "MF:VC-2.3-U2", false, &source, &[("EXTFH", on.to_str().unwrap())]), "00");
    assert_eq!(std::fs::read_to_string(dir.join("b").join("f.txt")).unwrap(), "new\n");
    assert!(!dir.join("a").join("f.txt").exists());
    // Searched, so a file in no path of a list with an empty last entry, but at the name without the list, is refused
    // as by OPEN INPUT (BKFHFHNAMES009), and nothing is made.
    std::fs::write(dir.join("u.txt"), "abc\n").unwrap();
    let unlisted = program("", &format!("\"{d}/DIR/u.txt\""), false, &[("dd_DIR", "a;c;")], "OUTPUT");
    let shown = run_alone(&dir, "MF:VC-2.3-U2", false, &unlisted, &[("EXTFH", on.to_str().unwrap())]);
    assert!(shown.starts_with("not supported: the file ") && shown.contains("the list ends with an empty entry"), "{shown}");
    assert!(!dir.join("a").join("u.txt").exists() && !std::path::Path::new("a").join("u.txt").exists());
    let tagged = dir.join("tagged.cfg");
    std::fs::write(&tagged, "[f.txt]\nSEARCHONCREATE=ON\n").unwrap();
    let shown = run_alone(&dir, "MF:VC-2.3-U2", false, &source, &[("EXTFH", tagged.to_str().unwrap())]);
    assert!(shown.contains("SEARCHONCREATE can be set only under [XFH-DEFAULT], not for single files (HRFLRHEXFH29)"), "{shown}");
    assert!(!dir.join("a").join("f.txt").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run-time configuration file of 2.1 to 5.0 on Windows is named by COBCONFIG_ (HRRTRHRTCF01 of Visual COBOL 2.3
/// Update 2): one which COBCONFIG_ names is read, so a wrong line in it stops the run; COBCONFIG there is refused before
/// the first statement (HODD00COMP). 6.0 reads COBCONFIG (HRRTRHRTCF01 of ED60), and so does UNIX.
#[test]
fn cobconfig_of_2_x_on_windows_hrrtrhrtcf01() {
    let dir = folder("cobconfig");
    let wrong = dir.join("wrong.cfg");
    std::fs::write(&wrong, "set device_name_detection=MAYBE\n").unwrap();
    let wrong = wrong.to_str().unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY \"ran\"\n    STOP RUN.\n";
    let read = run_alone(&dir, "MF:VC-2.3", true, source, &[("COBCONFIG_", wrong)]);
    assert!(read != "ran" && read.contains("wrong.cfg"), "{read}");
    let refused = run_alone(&dir, "MF:VC-2.3", true, source, &[("COBCONFIG", wrong)]);
    assert!(refused.starts_with("not supported: COBCONFIG is set") && refused.contains("HODD00COMP"), "{refused}");
    assert_eq!(run_alone(&dir, "MF:VC-2.3", true, source, &[("COBCONFIG_", "none.cfg")]), "ran");
    let later = run_alone(&dir, "MF:VC-6.0", true, source, &[("COBCONFIG", wrong)]);
    assert!(later != "ran" && later.contains("wrong.cfg"), "{later}");
    assert_eq!(run_alone(&dir, "MF:VC-6.0", true, source, &[("COBCONFIG_", wrong)]), "ran");
    let unix = run_alone(&dir, "MF:VC-2.3", false, source, &[("COBCONFIG", wrong)]);
    assert!(unix != "ran" && unix.contains("wrong.cfg"), "{unix}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run of [`run_alone`], with the program of COBALTITE_PROGRAM and the syntax of COBALTITE_SYNTAX.
#[test]
#[ignore]
fn run_of_2_x() {
    let source = std::env::var("COBALTITE_PROGRAM").unwrap();
    let syntax = std::env::var("COBALTITE_SYNTAX").unwrap();
    let platform = if std::env::var("COBALTITE_PLATFORM").is_ok_and(|p| p == "windows") { Platform::Windows } else { Platform::Unix };
    let mut out = Vec::new();
    let shown = match run(&lowered(&source, &syntax, Some(platform)).unwrap(), &mut out, &mut Vec::new()) {
        Ok(_) => String::from_utf8(out).unwrap().trim_end().replace('\n', " "),
        Err(Failure::Program { text, .. }) => text,
        Err(e) => e.to_string(),
    };
    println!("[[{shown}]]");
}
