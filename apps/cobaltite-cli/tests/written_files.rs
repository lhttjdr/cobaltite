//! What the commands other than `analyze` write over (design/written-files.md, cases in design/cases/written-files.tsv):
//! files which cobaltite made, never one which it read or one of the user which `-o` does not name itself.
//! Every test works in a temporary folder of its own.

mod native;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 R PIC X.\n       PROCEDURE DIVISION.\n           DISPLAY 'A'.\n           GOBACK.\n";
const NOT_OURS: &[&str] = &["not from cobaltite, or was changed since", "Nothing was written"];
const COUNTS: &str = "{\"format\": \"cobaltite-coverage\", \"version\": 1, \"programs\": []}";

struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("cobaltite-written-files-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&root).unwrap();
        let f = Folder(root);
        f.write("hello.cbl", PROGRAM);
        f.write("REC.cpy", "       01 R PIC X.\n");
        f
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn write(&self, name: &str, text: &str) {
        fs::create_dir_all(self.at(name).parent().unwrap()).unwrap();
        fs::write(self.at(name), text).unwrap();
    }

    fn read(&self, name: &str) -> String {
        String::from_utf8_lossy(&fs::read(self.at(name)).unwrap_or_else(|e| panic!("{name}: {e}"))).into_owned()
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).env_remove("ORACLE_HOME").env_remove("COBALTITE_COVERAGE").current_dir(&self.0).output().unwrap()
    }

    fn accepted(&self, args: &[&str]) {
        let run = self.run(args);
        assert_eq!(run.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&run.stderr));
    }

    /// Every file with its bytes.
    fn all(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(folder: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            for e in fs::read_dir(folder).unwrap().flatten() {
                // The index of a project is kept there by `export`.
                if e.file_name() == ".cobaltite" {
                    continue;
                }
                match e.path().is_dir() {
                    true => walk(&e.path(), out),
                    false => out.push((e.path(), fs::read(e.path()).unwrap())),
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.0, &mut out);
        out.sort();
        out
    }

    fn refused(&self, args: &[&str], code: i32, says: &[&str]) {
        let before = self.all();
        let run = self.run(args);
        let told = String::from_utf8_lossy(&run.stderr).into_owned();
        assert_eq!(run.status.code(), Some(code), "{args:?}: {told}");
        says.iter().for_each(|s| assert!(told.contains(s), "{args:?}: {told}"));
        assert!(self.all() == before, "{args:?}: a file was changed");
    }

    /// `args` writes `file` in a folder: it is written again over its own output and over an empty file, but not over
    /// a file of the user, and then no other file of the command is written either.
    fn over_its_own_only(&self, args: &[&str], code: i32, file: &str) {
        self.accepted(args);
        let made = self.read(file);
        self.accepted(args);
        assert_eq!(self.read(file), made, "{args:?}");
        self.write(file, "");
        self.accepted(args);
        assert_eq!(self.read(file), made, "{args:?}");
        self.write(file, "mine");
        self.refused(args, code, &[&[file.rsplit('/').next().unwrap()][..], NOT_OURS].concat());
        fs::remove_file(self.at(file)).unwrap();
        self.accepted(args);
        assert_eq!(self.read(file), made, "{args:?}");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn java_leaves_classes_of_the_user() {
    let f = Folder::new();
    let java = ["java", "--dialect", "MF", "hello.cbl", "-o", "out"];
    f.over_its_own_only(&java, 2, "out/Hello.java");
    // The runtime beside it is a file like the others.
    f.over_its_own_only(&java, 2, "out/Cobol.java");
    // One which people went on with; with other line ends, as Git writes them, it is the same.
    let made = f.read("out/Hello.java");
    assert!(made.contains("\n// Made by cobaltite. SHA-256 of the lines above:\n// "), "{made}");
    f.write("out/Hello.java", &made.replacen("class Hello", "class  Hello", 1));
    f.refused(&java, 2, NOT_OURS);
    f.write("out/Hello.java", &made.replace('\n', "\r\n"));
    f.accepted(&java);
    assert_eq!(f.read("out/Hello.java"), made);
    // The same class without the lines at its end, as it was written without them.
    f.write("out/Hello.java", made.split("// Made by cobaltite.").next().unwrap());
    f.accepted(&java);
    // A changed source gives other lines, which take the place of those not changed.
    f.write("hello.cbl", &PROGRAM.replace("'A'", "'B'"));
    f.accepted(&java);
    assert_ne!(f.read("out/Hello.java"), made);
}

#[test]
fn probe_leaves_programs_which_were_changed() {
    let f = Folder::new();
    let probe = ["probe", "-o", "out"];
    f.over_its_own_only(&probe, 2, "out/PROBE01.cbl");
    let made = f.read("out/PROBE01.cbl");
    f.write("out/PROBE01.cbl", &format!("      $SET NOTRUNC\n{made}"));
    f.refused(&probe, 2, NOT_OURS);
    // Its comments are no trouble to a compiler, and no line is longer than the 72 columns of the fixed format.
    assert!(made.lines().rev().take(2).all(|l| l.starts_with("      * ") && l.len() <= 72), "{made}");
    f.write("PROBE01.cbl", &made);
    f.accepted(&["run", "--dialect", "GC", "PROBE01.cbl"]);
    // The measurements are read.
    f.write("measured.txt", "SIZE");
    f.refused(&["probe", "measured.txt", "-o", "measured.txt"], 2, &["which is read"]);
}

#[test]
fn export_leaves_other_tables() {
    let f = Folder::new();
    f.write("p/cobaltite.toml", "");
    f.write("p/hello.cbl", PROGRAM);
    for file in ["calls.csv", "call-graph.csv", "external.csv", "missing-copybooks.csv", "copybooks.csv"] {
        f.over_its_own_only(&["export", "--project", "p", "-o", "out"], 2, &format!("out/{file}"));
    }
}

#[test]
fn parse_leaves_other_xml_and_writes_no_file_twice() {
    let f = Folder::new();
    f.over_its_own_only(&["parse", "hello.cbl", "-o", "out.xml"], 2, "out.xml");
    fs::create_dir(f.at("out")).unwrap();
    f.over_its_own_only(&["parse", "hello.cbl", "-o", "out"], 2, "out/hello.xml");
    // `-o build.txt` writes build.xml, which it does not name.
    f.write("build.xml", "<project/>");
    f.refused(&["parse", "hello.cbl", "-o", "build.txt"], 2, NOT_OURS);
    // Two sources of one name.
    f.write("a/one.cbl", PROGRAM);
    f.write("b/one.cbl", PROGRAM);
    f.refused(&["parse", "a/one.cbl", "b/one.cbl", "-o", "out"], 2, &["one.xml", "two of the files to write have this name", "Nothing was written"]);
}

#[test]
fn compile_leaves_what_is_no_program() {
    let f = Folder::new();
    f.over_its_own_only(&["compile", "--emit-llvm", "--dialect", "MF", "hello.cbl", "-o", "hello"], 2, "hello.ll");
    // Another source, which the command does not read.
    f.write("other.cbl", PROGRAM);
    f.refused(&["compile", "--dialect", "MF", "hello.cbl", "-o", "other.cbl"], 2, NOT_OURS);
    f.refused(&["compile", "--dialect", "MF", "hello.cbl", "-o", "REC.cpy"], 2, NOT_OURS);
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}"),
    };
    let args: Vec<&str> = ["compile", "--dialect", "MF", "hello.cbl", "-o", "hello"].into_iter().chain(options.iter().map(String::as_str)).collect();
    f.accepted(&args);
    f.accepted(&args);
    f.write("hello", "");
    f.accepted(&args);
}

#[test]
fn sql_does_not_write_over_a_copybook() {
    let f = Folder::new();
    f.write("input.toml", "format = 1\n");
    f.write("copies.cbl", &PROGRAM.replace("01 R PIC X.", "COPY REC."));
    let sql = |to: &'static str| ["sql", "--dialect", "MF", "--preprocess", "-I", ".", "--input", "input.toml", "copies.cbl", "-o", to];
    f.refused(&sql("REC.cpy"), 2, &["which is read"]);
    // The file is named by the user, so its old contents may go.
    f.write("found.json", "mine");
    f.accepted(&sql("found.json"));
    assert_ne!(f.read("found.json"), "mine");
}

#[test]
fn coverage_leaves_other_files() {
    let f = Folder::new();
    f.write("one.json", COUNTS);
    let merge = ["coverage", "merge", "one.json", "-o", "all.json"];
    f.over_its_own_only(&merge, 2, "all.json");
    f.accepted(&["coverage", "merge", "all.json", "one.json", "-o", "all.json"]);
    f.write("all.json", "{\"name\": \"app\"}");
    f.refused(&merge, 2, NOT_OURS);
    // Before the running program is asked for its counts: there is none at this address.
    f.refused(&["coverage", "dump", "--reset", "--address", "127.0.0.1:1", "-o", "all.json"], 3, NOT_OURS);
    // The counts from a report of JaCoCo, which knows nothing of the program here.
    f.write("jacoco.xml", "<report name=\"x\"></report>\n");
    fs::create_dir(f.at("classes")).unwrap();
    let jacoco = ["coverage", "jacoco", "jacoco.xml", "classes", "-o", "all.json", "--dialect", "MF", "hello.cbl"];
    f.refused(&jacoco, 1, &["all.json: not a file of cobaltite coverage"]);
    f.write("all.json", COUNTS);
    f.accepted(&jacoco);
    // HTML, by the folder given and by the one of its own.
    f.over_its_own_only(&["coverage", "report", "one.json", "--format", "html", "-o", "html"], 3, "html/index.html");
    f.write("coverage-html/index.html", "<html>mine</html>");
    f.refused(&["coverage", "report", "one.json", "--format", "html"], 3, NOT_OURS);
}

/// `run` and a compiled program tell the same of a file which is not from coverage, and leave it; the program runs.
#[test]
fn counts_are_not_written_over_another_file() {
    let f = Folder::new();
    let told = "not a file of cobaltite coverage, so it was left as it is and the counts were not written";
    let checked = |run: Output, text: &str| {
        let errors = String::from_utf8_lossy(&run.stderr).into_owned();
        assert_eq!((run.status.code(), run.stdout.trim_ascii()), (Some(0), &b"A"[..]), "{errors}");
        assert!(errors.contains(told), "{errors}");
        assert_eq!(f.read("counts.json"), text);
    };
    let texts = ["{\"name\": \"app\"}", "mine"];
    for text in texts {
        f.write("counts.json", text);
        checked(f.run(&["run", "--dialect", "MF", "--coverage=counts.json", "hello.cbl"]), text);
        for append in ["true", "false"] {
            let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF", "hello.cbl"]).env("COBALTITE_COVERAGE", format!("destfile=counts.json,append={append}")).current_dir(&f.0).output().unwrap();
            checked(run, text);
        }
    }
    f.write("counts.json", "");
    f.accepted(&["run", "--dialect", "MF", "--coverage=counts.json", "hello.cbl"]);
    assert!(f.read("counts.json").contains("cobaltite-coverage"));

    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}"),
    };
    let args: Vec<&str> = ["compile", "--dialect", "MF", "--coverage", "hello.cbl", "-o", "hello"].into_iter().chain(options.iter().map(String::as_str)).collect();
    f.accepted(&args);
    let program = |append: &str| Command::new(f.at("hello")).env("COBALTITE_COVERAGE", format!("destfile=counts.json,append={append}")).current_dir(&f.0).output().unwrap();
    for text in texts {
        f.write("counts.json", text);
        checked(program("true"), text);
        checked(program("false"), text);
    }
    f.write("counts.json", "");
    assert_eq!(program("true").status.code(), Some(0));
    assert!(f.read("counts.json").contains("cobaltite-coverage"));
}

/// The reports of `cobaltite test`, checked before a test case is executed.
#[test]
fn test_leaves_other_reports() {
    let f = Folder::new();
    f.write("suite.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SUITE.\n       PROCEDURE DIVISION.\n           GOBACK.\n       ENTRY 'MFUT_ONE'.\n           DISPLAY 'executed'.\n           GOBACK RETURNING 0.\n");
    let test = ["test", "--dialect", "MF", "suite.cbl", "-report:junit", "-junit-packname:pack", "-outdir:out"];
    for file in ["out/suite-report.txt", "out/TEST-pack-MFUT_ONE.xml"] {
        f.accepted(&test);
        f.accepted(&test);
        f.write(file, "mine");
        f.refused(&test, 38, NOT_OURS);
        assert!(!String::from_utf8_lossy(&f.run(&test).stdout).contains("executed"));
        fs::remove_file(f.at(file)).unwrap();
    }
    // The counts, which `run` leaves out with a message at its end, but which are looked at before the first test case here.
    f.write("counts.json", "mine");
    let counted = ["test", "--dialect", "MF", "suite.cbl", "-outdir:out", "--coverage=counts.json"];
    f.refused(&counted, 38, NOT_OURS);
    assert!(!String::from_utf8_lossy(&f.run(&counted).stdout).contains("executed"));
    f.write("counts.json", "");
    f.accepted(&counted);
    f.accepted(&counted);
}

/// The formatter writes the source itself, whole or not at all; its permissions stay.
#[cfg(unix)]
#[test]
fn format_keeps_links_and_permissions() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let f = Folder::new();
    f.write("ugly.cbl", &PROGRAM.replace("DISPLAY 'A'", "display    'A'"));
    fs::set_permissions(f.at("ugly.cbl"), fs::Permissions::from_mode(0o640)).unwrap();
    symlink(f.at("ugly.cbl"), f.at("link.cbl")).unwrap();
    let before = f.read("ugly.cbl");
    f.accepted(&["format", "--dialect", "MF", "link.cbl"]);
    assert_ne!(f.read("ugly.cbl"), before);
    assert!(fs::symlink_metadata(f.at("link.cbl")).unwrap().is_symlink());
    assert_eq!(fs::metadata(f.at("ugly.cbl")).unwrap().permissions().mode() & 0o777, 0o640);
    assert!(fs::read_dir(&f.0).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".new")));
}

/// The messages which the guide shows are those of the commands, in each language.
#[test]
fn the_guide_shows_the_messages() {
    let f = Folder::new();
    f.write("out/Hello.java", "mine");
    f.write("counts.json", "mine");
    let refused = String::from_utf8_lossy(&f.run(&["java", "--dialect", "MF", "hello.cbl", "-o", "out"]).stderr).replace('\\', "/");
    let left = String::from_utf8_lossy(&f.run(&["run", "--dialect", "MF", "--coverage=counts.json", "hello.cbl"]).stderr).into_owned();
    for language in ["", "zh/", "ja/"] {
        let guide = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/written-files.md"))).unwrap();
        for (told, start) in [(&refused, "out/Hello.java: "), (&left, "counts.json: ")] {
            let shown = guide.lines().find(|l| l.starts_with(start)).unwrap();
            assert!(told.lines().any(|l| l == shown), "{shown}\n{told}");
        }
    }
    // The command which it gives.
    f.accepted(&["java", "--dialect", "MF", "-o", "out2", "hello.cbl"]);
}
