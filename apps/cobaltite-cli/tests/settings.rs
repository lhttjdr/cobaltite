//! Programs of Micro Focus with settings which act on each other, through all the commands: `tests/settings` is a project in
//! Shift_JIS with a file of directives, copybooks, an indexed file, a called module, Pro*COBOL and a test suite.
//!
//! What each expected value rests on; all were worked out by hand from these pages (Visual COBOL 11.0 unless named):
//!
//! - The directives come from `project.dir` by USE (GUID-BC811861 of Visual COBOL 8.0, HHBUCHCOMP09, HHBUCHCOMP0A of Visual COBOL 8.0
//!   and 2.3 Update 2), in the encoding of the sources.
//! - TRUNC cuts COMP to the digits of its PICTURE (HRCDRHCDIR73): 2500 * 5 = 12500 is 2500 in S9(4), 9000 * 5 = 45000 is 5000.
//!   COMP-5 keeps what its bytes hold, 10500 and 17000 in S9(4), and with ON SIZE ERROR its digits decide (HRLHLHCLANU943).
//! - RTNCODE-SIZE"2" makes RETURN-CODE an S9(4) COMP (HRCDRHCDIR5S), so TRUNC cuts it too: 12500 is 2500, 10019 is 19.
//! - IBMCOMP gives S9(5) COMP 4 bytes and aligns SYNC to them (HRCDRHCDIR3M, HRLHLHCLANU935, HRLHLHCLANU936): X and
//!   S9(5) COMP SYNC are 8 bytes, and the record of `ITEM.cpy` 4 + 12 + 4 + 4 + 5 + 4 = 33.
//! - ROUNDED adds 1 where the first digit left out is 5 or more (HRLHLHPDF60S): 57 * 0.08 = 4.56 is 5.
//! - DEFAULTBYTE"0" is X"00" for items without VALUE (HRCDRHCDIR2L), and FDCLEAR"1" fills the record area with it after a
//!   WRITE (HRCDRHCDIR35), so `LOAD.cbl` moves spaces to its line before STRING, which fills nothing (HRLHLHPDFC07).
//! - The keys of an indexed file are in the order of their bytes (HRCDRHCDIR4I): bolt X"62", U+30BD X"835C", U+8868 X"955C",
//!   half-width U+FF71 X"B1". A key which is there already is INVALID KEY (HRLHLHPDFC0E, HRLHLHPDF61E); START and READ
//!   NEXT: HRLHLHPDFC05, HRLHLHPDFB02. Lines are written without their trailing spaces (HRLHLHCPRO01U010).
//! - ASSIGN"EXTERNAL" takes the word of ASSIGN as the name of the file (HRCDRHCDIR1D).
//! - Paragraphs have Japanese names (HRLHLHDBCS01S007); COPY REPLACING changes parts of words (HRLHLHCOMP02).
//! - Pro*COBOL (Programmer's Guide 10.2): END_OF_FETCH=1403 wins over the 100 of MODE=ANSI (14-14), PICX=VARCHAR2 sends
//!   names without trailing blanks (14-25), so LENGTH counts 4, 6, 3 and 4 characters.
//! - PIC N with DBCS"3", DBSPACE and NSYMBOL"DBCS" (HRCDRHCDIR2I, HRCDRHCDIR2J, HRCDRHCDIR8A): padded with X"8140"
//!   (HRLHLHDBCS0X, HRLHLHDBCS16, HRLHLHDBCS0ZU902), INSPECT by character (HRLHLHDBCS15), LENGTH in characters
//!   (HRLHLHDBCS01S010).
//! - SPZERO takes spaces in a numeric item as zeros (HRCDRHCDIR64); without it they are the run-time error 163 (HRRTRHRTSW0E).
//!
//! Compiled programs need clang, as `tests/native` tells; without it they are left out. Java needs `javac` and `java`.

#[cfg(feature = "oracle")]
mod jdbc;
mod native;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/settings");
const PROGRAMS: [&str; 7] = ["CALC.cbl", "CHECKS.cbl", "KANJI.cbl", "LOAD.cbl", "NUMCHK.cbl", "POST.cbl", "SETUP.cbl"];
/// The name of a paragraph of `LOAD.cbl`, "registration", in Shift_JIS.
const REGISTRATION: &[u8] = b"\x93\x6F\x98\x5E\x8F\x88\x97\x9D";

/// A copy of the project, removed when the test went well.
struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let place = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("settings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&place);
        copy(Path::new(PROJECT), &place.join("project"));
        Place(place)
    }

    fn project(&self) -> PathBuf {
        self.0.join("project")
    }

    fn file(&self, name: &str) -> PathBuf {
        self.project().join(name)
    }

    /// A folder outside the project.
    fn folder(&self, name: &str) -> PathBuf {
        let folder = self.0.join(name);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A folder for the files of a run, with the input of LOAD, and the description for POST, whose [files] are beside it.
    fn data(&self, name: &str) -> PathBuf {
        let folder = self.folder(name);
        for file in ["ITEMIN", "mock.toml"] {
            fs::copy(self.file(file), folder.join(file)).unwrap();
        }
        folder
    }

    /// `cobaltite <command> --project <the project>`.
    fn cobaltite(&self, command: &str) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).arg("--project").arg(self.project()).current_dir(self.project());
        c.env_remove("COBALTITE_ENCODING").env_remove("COBALTITE_INPUT");
        c
    }

    fn expected(&self, name: &str) -> Vec<u8> {
        fs::read(self.file("expected").join(name)).unwrap()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        match from.is_dir() {
            true => copy(&from, &to),
            false => {
                fs::copy(&from, &to).unwrap();
            }
        }
    }
}

fn shown(o: &Output) -> String {
    format!("exit {:?}\n--- out\n{}--- errors\n{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// What it writes to standard output, if it ends well.
#[track_caller]
fn well(what: &str, o: Output) -> Vec<u8> {
    assert!(o.status.success(), "{what}: {}", shown(&o));
    o.stdout
}

/// It ends in error, displays nothing, and tells `expected`.
#[track_caller]
fn refused(what: &str, o: &Output, expected: &str) {
    assert!(!o.status.success() && o.stdout.is_empty(), "{what}: {}", shown(o));
    assert!(String::from_utf8_lossy(&o.stderr).contains(expected), "{what}: {expected}: {}", shown(o));
}

/// Compares bytes, which are Shift_JIS.
#[track_caller]
fn same(what: &str, got: &[u8], expected: &[u8]) {
    assert!(got == expected, "{what}:\n{}\nexpected:\n{}", String::from_utf8_lossy(got), String::from_utf8_lossy(expected));
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Run,
    Compiled,
    Java,
}

fn ways() -> Vec<Way> {
    match native::options() {
        Ok(_) => vec![Way::Run, Way::Compiled, Way::Java],
        Err(why) => {
            eprintln!("Skipped: compiled programs: {why}.");
            vec![Way::Run, Way::Java]
        }
    }
}

/// Programs of the project, the first being the main one, made ready to run in one of the ways.
struct Ready<'a> {
    place: &'a Place,
    way: Way,
    sources: Vec<PathBuf>,
    /// The executable, or the folder of the classes.
    made: PathBuf,
    main: String,
}

impl<'a> Ready<'a> {
    fn new(place: &'a Place, names: &[&str], way: Way) -> Ready<'a> {
        let sources: Vec<PathBuf> = names.iter().map(|n| place.file(n)).collect();
        let folder = place.folder(&format!("{}-{way:?}", names[0]));
        let mut ready = Ready { place, way, sources, made: folder.join("program"), main: String::new() };
        match way {
            Way::Run => {}
            Way::Compiled => {
                let o = place.cobaltite("compile").args(native::options().unwrap()).args(&ready.sources).arg("-o").arg(&ready.made).output().unwrap();
                well(names[0], o);
            }
            Way::Java => {
                well(names[0], place.cobaltite("java").args(&ready.sources).arg("-o").arg(&folder).output().unwrap());
                let classes: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
                let main = classes.iter().find(|p| fs::read_to_string(p).unwrap().contains("public static void main(")).expect("a class with main");
                ready.main = main.file_stem().unwrap().to_string_lossy().into_owned();
                let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&folder).args(&classes).output();
                well(names[0], made.expect("javac has to be on the PATH"));
                ready.made = folder;
            }
        }
        ready
    }

    /// Runs it in the folder `data`, with the description `input` if there is one, and with `jars` for Java.
    fn run(&self, data: &Path, input: Option<&Path>, jars: &[PathBuf]) -> Output {
        let mut c = match self.way {
            Way::Run => {
                let mut c = self.place.cobaltite("run");
                if let Some(input) = input {
                    c.arg("--input").arg(input);
                }
                c.args(&self.sources);
                c
            }
            Way::Compiled => Command::new(&self.made),
            Way::Java => {
                let mut c = Command::new("java");
                let path = std::env::join_paths(std::iter::once(&self.made).chain(jars)).unwrap();
                c.arg("-XX:-UsePerfData").arg("-cp").arg(path).arg(&self.main);
                c
            }
        };
        c.current_dir(data).env_remove("COBALTITE_INPUT");
        if let (Some(input), true) = (input, self.way != Way::Run) {
            c.env("COBALTITE_INPUT", input);
        }
        c.output().unwrap()
    }
}

/// `check` finds no error in any of the programs.
#[test]
fn check_finds_no_errors_guid_bc811861() {
    let place = Place::new("check");
    for name in PROGRAMS {
        let o = place.cobaltite("check").arg("--json").arg(place.file(name)).output().unwrap();
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{name}: {e}: {}", shown(&o)));
        assert_eq!(document["summary"]["errors"], 0, "{name}: {document}");
        assert_eq!(o.status.code(), Some(0), "{name}: {document}");
    }
}

/// The options of the file which CONFIG= names count as those written in `cobaltite.toml` (Programmer's Guide 26, 14.8.8): POST does the
/// same with either. Without END_OF_FETCH=1403 in the file, MODE=ANSI makes the SQLCODE at the end of a cursor 100 (26, Table 14-1; 10.2,
/// 14-14), and only the line of POST which shows it differs.
#[test]
fn the_configuration_file_of_pro_cobol_gives_the_same_options_14_8_8() {
    let place = Place::new("config");
    let project = fs::read_to_string(place.file("cobaltite.toml")).unwrap();
    let (before, rest) = project.split_once("precompiler-options = [").unwrap();
    let (list, after) = rest.split_once(']').unwrap();
    let given: Vec<&str> = list.split(',').map(|o| o.trim().trim_matches('"')).filter(|o| !o.is_empty()).collect();
    let file = fs::read_to_string(place.file("procob.cfg")).unwrap();
    assert_eq!(given, file.lines().collect::<Vec<_>>());
    let data = place.data("data");
    well("LOAD", Ready::new(&place, &["LOAD.cbl", "CALC.cbl"], Way::Run).run(&data, None, &[]));
    let post = |config: &str| {
        fs::write(place.file("cobaltite.toml"), format!("{before}precompiler-options = [\"CONFIG={config}\"]{after}")).unwrap();
        let folder = place.folder(config);
        copy(&data, &folder);
        Ready::new(&place, &["POST.cbl"], Way::Run).run(&folder, Some(&folder.join("mock.toml")), &[])
    };
    same("POST", &well("POST", post("procob.cfg")), &place.expected("POST.out"));
    fs::write(place.file("ansi.cfg"), file.replace("END_OF_FETCH=1403\n", "")).unwrap();
    // POST.out in Shift_JIS, with another last line.
    let mut expected = place.expected("POST.out");
    let end = expected.windows(8).rposition(|w| w == b"END   14").unwrap();
    expected.splice(end..end + 10, *b"END    100");
    same("POST", &well("POST", post("ansi.cfg")), &expected);
}

/// `analyze` of the whole project: the calls of CALC, the file which LOAD and POST share by the word of ASSIGN (HRCDRHCDIR1D),
/// the table, the copybook, the names in Japanese, and the record as IBMCOMP lays it out (HRLHLHCLANU935).
#[test]
fn graph_of_the_project_hrlhlhclanu935_hrlhlhdbcs01s007() {
    let place = Place::new("graph");
    let out = place.folder("graph");
    well("analyze", place.cobaltite("analyze").args(["--compress", "none", "-o"]).arg(&out).output().unwrap());
    let lines: Vec<serde_json::Value> = fs::read_to_string(out.join("graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let vertex = |id: &str| lines.iter().find(|v| v["type"] == "node" && v["id"] == id).unwrap_or_else(|| panic!("no {id}"));
    for name in PROGRAMS {
        vertex(&format!("program:{}", name.strip_suffix(".cbl").unwrap()));
    }
    // The programs whose vertices have an edge `label` to `end`.
    let from = |label: &str, end: &str| -> Vec<&str> {
        let edges = lines.iter().filter(|e| e["type"] == "relationship" && e["label"] == label && e["end"]["id"] == end);
        let mut from: Vec<&str> = edges.map(|e| e["start"]["id"].as_str().unwrap().split_once(':').unwrap().1.split('/').next().unwrap()).collect();
        from.sort();
        from.dedup();
        from
    };
    assert_eq!(from("CALLS", "program:CALC"), ["CHECKS", "LOAD"]);
    assert_eq!(from("ASSIGNED_TO", "file:ITEMMST"), ["LOAD", "POST"]);
    assert_eq!(from("WRITES", "table:CBL_SETTINGS_ITEM"), ["POST"]);
    assert_eq!(from("READS", "table:CBL_SETTINGS_ITEM"), ["POST"]);
    assert_eq!(from("COPIES", "copybook:copy/ITEM.cpy"), ["CALC", "CHECKS", "LOAD", "POST"]);
    vertex("paragraph:LOAD//\u{767B}\u{9332}\u{51E6}\u{7406}");
    assert_eq!(vertex("data:LOAD/M-ITEM")["properties"]["length"], 33);
    assert_eq!(vertex("data:LOAD/M-ITEM.M-PRICE")["properties"]["offset"], 20);
}

/// The test suite of the Micro Focus Unit Testing Framework (GUID-E6B7EBE0, GUID-338FFB06, GUID-E3D17BF8), interpreted,
/// compiled and in Java. Its test cases check the rounding (HRLHLHPDF60S), the cuts (HRCDRHCDIR73, HRCDRHCDIR5S,
/// HRLHLHCLANU943), the bytes of 70000 = X"11170" in COMP and COMP-5 and of an item without VALUE (HRCDRHCDIR2L).
#[test]
fn test_suite_guid_e6b7ebe0() {
    let expected = "MFUT_TaxIsRounded: passed\nMFUT_CompIsCut: passed\nMFUT_BytesOfBinary: passed\nMFUT_NoValueIsLow: passed\n\
                    4 run, 4 passed, 0 failed, 0 errored\n";
    let place = Place::new("test");
    for way in ways() {
        let mut c = place.cobaltite("test");
        c.arg("-report:noprintfile");
        match way {
            Way::Run => {}
            Way::Compiled => {
                c.arg("--compiled").args(native::options().unwrap());
            }
            Way::Java => {
                c.arg("--java");
            }
        }
        let out = well(&format!("{way:?}"), c.args(["CHECKS.cbl", "CALC.cbl"]).output().unwrap());
        same(&format!("{way:?}"), &out, expected.as_bytes());
    }
}

/// LOAD and CALC, then POST with the answers of `mock.toml` for the database: the same in the three ways, by the pages at the
/// top. HRCDRHCDIR73, HRCDRHCDIR35, HRCDRHCDIR4I, HRLHLHPDFC0E; Pro*COBOL 14-14 and 14-25.
#[test]
fn batch_programs_hrcdrhcdir73_hrcdrhcdir35_hrcdrhcdir4i_14_14_14_25() {
    let place = Place::new("batch");
    for way in ways() {
        let data = place.data(&format!("data-{way:?}"));
        let out = well("LOAD", Ready::new(&place, &["LOAD.cbl", "CALC.cbl"], way).run(&data, None, &[]));
        same(&format!("{way:?}: LOAD"), &out, &place.expected("LOAD.out"));
        same(&format!("{way:?}: ITEMLST"), &fs::read(data.join("ITEMLST")).unwrap(), &place.expected("ITEMLST"));
        let o = Ready::new(&place, &["POST.cbl"], way).run(&data, Some(&data.join("mock.toml")), &[]);
        // Answers which no statement took are told there.
        let told: Vec<String> = String::from_utf8_lossy(&o.stderr).lines().filter(|l| !l.contains("only assumed")).map(String::from).collect();
        assert!(told.is_empty(), "{way:?}: {told:?}");
        same(&format!("{way:?}: POST"), &well("POST", o), &place.expected("POST.out"));
    }
}

/// PIC N in `run` and compiled; Java has no such items and refuses the program by name.
#[test]
fn kanji_items_hrcdrhcdir2j_hrlhlhdbcs15() {
    let place = Place::new("kanji");
    let data = place.folder("data");
    for way in ways().into_iter().filter(|w| *w != Way::Java) {
        let out = well("KANJI", Ready::new(&place, &["KANJI.cbl"], way).run(&data, None, &[]));
        same(&format!("{way:?}"), &out, &place.expected("KANJI.out"));
    }
    let o = place.cobaltite("java").arg(place.file("KANJI.cbl")).arg("-o").arg(place.folder("java")).output().unwrap();
    refused("java", &o, "not supported in Java: PLACE-N, which has DBCS characters");
}

/// SPZERO of an override: "  12 " in 9(5) is 00120, and 120 in S9(2) COMP is 20 with TRUNC. Only `run` does it; compile
/// and java refuse the program. Without SPZERO the first ADD is the error 163 in all three.
#[test]
fn spaces_in_numeric_items_hrcdrhcdir64_hrrtrhrtsw0e() {
    let place = Place::new("spzero");
    let data = place.folder("data");
    let source = ["NUMCHK.cbl"];
    let out = well("NUMCHK", Ready::new(&place, &source, Way::Run).run(&data, None, &[]));
    same("SPZERO", &out, &place.expected("NUMCHK.out"));
    let o = place.cobaltite("java").arg(place.file(source[0])).arg("-o").arg(place.folder("java")).output().unwrap();
    refused("java", &o, "not supported in Java: SPZERO of Micro Focus");
    if let Ok(options) = native::options() {
        let program = data.join("program");
        let o = place.cobaltite("compile").args(options).arg(place.file(source[0])).arg("-o").arg(&program).output().unwrap();
        refused("compile", &o, "not supported when compiling: SPZERO of Micro Focus");
        assert!(!program.exists());
    }
    let project = fs::read_to_string(place.file("cobaltite.toml")).unwrap();
    let without = project.replace("['USE\"project\"', 'SPZERO']", "['USE\"project\"']");
    assert_ne!(without, project);
    fs::write(place.file("cobaltite.toml"), without).unwrap();
    for way in ways() {
        refused(&format!("{way:?}"), &Ready::new(&place, &source, way).run(&data, None, &[]), "error 163, COBRT163");
    }
}

/// `format` lays the programs out, in Shift_JIS still, a second time changes nothing, and they do the same as before.
#[test]
fn formatted_programs_do_the_same() {
    let place = Place::new("format");
    for name in PROGRAMS {
        well(name, place.cobaltite("format").arg(place.file(name)).output().unwrap());
        well(name, place.cobaltite("format").arg("--check").arg(place.file(name)).output().unwrap());
    }
    let load = fs::read(place.file("LOAD.cbl")).unwrap();
    assert!(load.windows(REGISTRATION.len()).any(|w| w == REGISTRATION), "{}", String::from_utf8_lossy(&load));
    let data = place.data("data");
    let out = well("LOAD", Ready::new(&place, &["LOAD.cbl", "CALC.cbl"], Way::Run).run(&data, None, &[]));
    same("LOAD", &out, &place.expected("LOAD.out"));
    same("ITEMLST", &fs::read(data.join("ITEMLST")).unwrap(), &place.expected("ITEMLST"));
    let out = well("POST", Ready::new(&place, &["POST.cbl"], Way::Run).run(&data, Some(&data.join("mock.toml")), &[]));
    same("POST", &out, &place.expected("POST.out"));
}

/// POST with a database, which has to give what `mock.toml` answers (Pro*COBOL 14-14, 14-25), with NLS_LANG in JA16SJIS.
/// SETUP makes the table again before each way.
#[cfg(feature = "oracle")]
#[test]
#[ignore = "needs an Oracle database: set COBALTITE_ORACLE, see tools/oracle-test.sh"]
fn batch_programs_with_a_database_14_14_14_25() {
    let Ok(at) = std::env::var("COBALTITE_ORACLE") else { return eprintln!("Skipped: COBALTITE_ORACLE is not set.") };
    let place = Place::new("oracle");
    let data = place.data("data");
    let database = data.join("database.toml");
    fs::write(&database, format!("format = 1\nenvironment = {{ NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }}\n\n[files]\nITEMMST = \"ITEMMST\"\n\n[database]\nkind = \"oracle:23\"\nconnect = \"{at}\"\n")).unwrap();
    well("LOAD", Ready::new(&place, &["LOAD.cbl", "CALC.cbl"], Way::Run).run(&data, None, &[]));
    let setup = Ready::new(&place, &["SETUP.cbl"], Way::Run);
    let jars = [jdbc::ojdbc(), jdbc::orai18n()];
    for way in ways() {
        same("SETUP", &well("SETUP", setup.run(&data, Some(&database), &[])), b"");
        let out = well("POST", Ready::new(&place, &["POST.cbl"], way).run(&data, Some(&database), &jars));
        same(&format!("{way:?}: POST"), &out, &place.expected("POST.out"));
    }
}
