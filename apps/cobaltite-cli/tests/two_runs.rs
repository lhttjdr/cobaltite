//! Two runs at the same time which open one file of Micro Focus, each a process of its own: `cobaltite run`,
//! a compiled program and one translated to Java, each beside each. A relative or indexed file is in the memory of the run from OPEN to
//! CLOSE, so that without a lock the later CLOSE would undo what the other run wrote. A sequential one can be extended by several runs, and
//! its records can be replaced by them, with locks.
//!
//! The rule is the one between file connectors of any run unit (Sharing Mode, HRLHLHCPRO01U019 of Visual COBOL 2.3 Update 2): OPEN
//! with OUTPUT, I-O or EXTEND shares with no other by default, and INPUT with readers (BKFHFHSHAFS002), by the table of OPEN
//! (HRLHLHPDFA07); the status is 9/065 (BKFHFHSHAFS012). COBOL 3.2 and Object COBOL 4.1 have the same between users (main.1 and
//! changes.1 of the release notes of 3.2; 6.2.1 and 6.2.2 of fhmusr).
//!
//! The first run waits for a line of its standard input while it has the file open; the other one runs meanwhile. No run is waited for
//! longer than the limit of `limit`, so that one which waits for a lock, or for its input, fails its test.
//! The relative and indexed files of the other dialects are in `two_runs/dialects.rs`.
//! Compiled programs need clang, as `tests/native` tells; without it they are left out.
//!
//! To make a program takes far longer than to run it, and most are needed by several cases: each is made once for all tests, see `once`.
//! All programs of a case are made before its first run has the file open, see `Held`: the limit is for what runs only, on a slow machine too.

#[path = "two_runs/dialects.rs"]
mod dialects;
mod limit;
mod native;
mod parallel;
mod short_lines;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use limit::{output_of, Limit};

const MODES: [&str; 4] = ["INPUT", "OUTPUT", "I-O", "EXTEND"];
const LOCK: &str = "data.cobaltite-lock";
const INDEXED: &str = "INDEXED ACCESS DYNAMIC RECORD KEY K";
const RELATIVE: &str = "RELATIVE ACCESS DYNAMIC RELATIVE KEY N";
/// EXTEND is only possible with these.
const INDEXED_IN_ORDER: &str = "INDEXED ACCESS SEQUENTIAL RECORD KEY K";
const RELATIVE_IN_ORDER: &str = "RELATIVE ACCESS SEQUENTIAL RELATIVE KEY N";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Run,
    Compiled,
    Java,
}

/// Those which can be tested here.
fn ways() -> Vec<Way> {
    match native::options() {
        Ok(_) => vec![Way::Run, Way::Compiled, Way::Java],
        Err(why) => {
            eprintln!("Skipped: compiled programs: {why}.");
            vec![Way::Run, Way::Java]
        }
    }
}

/// What was made for the tests which run now.
struct Made {
    /// How many folders of tests there are. With the last one goes what was made.
    users: usize,
    all: BTreeMap<String, Arc<OnceLock<PathBuf>>>,
}

static MADE: Mutex<Made> = Mutex::new(Made { users: 0, all: BTreeMap::new() });

fn folder_of_made() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("two-runs-made-{}", std::process::id()))
}

/// What `make` makes in a folder of its own: once for each `key`, and who needs it at the same time waits for it.
fn once(key: String, make: impl FnOnce(&Path) -> PathBuf) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let one = MADE.lock().unwrap().all.entry(key).or_default().clone();
    one.get_or_init(|| {
        let folder = folder_of_made().join(NEXT.fetch_add(1, Ordering::Relaxed).to_string());
        fs::create_dir_all(&folder).unwrap();
        make(&folder)
    })
    .clone()
}

/// A folder of a test, removed when the test went well.
struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let place = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("two-runs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&place);
        fs::create_dir_all(&place).unwrap();
        MADE.lock().unwrap().users += 1;
        Place(place)
    }

    /// A folder for the data, with the file `data` if `there` tells what is in it.
    fn data(&self, name: &str, there: Option<&[u8]>) -> PathBuf {
        let folder = self.0.join(name);
        fs::create_dir_all(&folder).unwrap();
        if let Some(bytes) = there {
            fs::write(folder.join("data"), bytes).unwrap();
        }
        folder
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let is_well = !std::thread::panicking();
        if is_well {
            let _ = fs::remove_dir_all(&self.0);
        }
        if let Ok(mut made) = MADE.lock() {
            made.users -= 1;
            if made.users == 0 && is_well {
                made.all.clear();
                let _ = fs::remove_dir_all(folder_of_made());
            }
        }
    }
}

/// A program made ready to run in one of the ways.
struct Program {
    way: Way,
    dialect: String,
    /// The levels for points which no manual settles.
    levels: Vec<String>,
    /// The source, the executable, or the class path.
    file: PathBuf,
}

/// The storage rules, which have to be told for the versions whose pages were not read for them, and the platform, on which the names
/// of files of COBOL 3.2 depend: its System Reference here is that of UNIX (B2433-90044, ch 11, p. 51), so names of another platform
/// are refused, and it is UNIX on each machine. The others have the platform of the machine.
fn rules(dialect: &str) -> Vec<String> {
    if !dialect.starts_with("MF:") {
        return Vec::new();
    }
    let platform = if cfg!(windows) && dialect != "MF:COBOL-3.2" { "windows" } else { "unix" };
    let file = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("two-runs-platform-{platform}.toml"));
    if !file.exists() {
        // Tests at the same time write the same.
        let own = file.with_extension(format!("{:?}", std::thread::current().id()));
        fs::write(&own, format!("format = 1\nname = 'two-runs'\nextends = ['MF']\nplatform = '{platform}'\n")).unwrap();
        fs::rename(&own, &file).unwrap();
    }
    vec!["--rules".into(), file.to_str().unwrap().into()]
}

fn well(what: &str, o: &Output) {
    assert!(o.status.success(), "{what}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
}

/// Makes classes in the folder. The compiler of the machine code of Java is told not to take the time for the best code.
fn javac(name: &str, folder: &Path, class_path: &Path, sources: &[PathBuf]) {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-cp"]).arg(class_path).arg("-d").arg(folder).args(sources);
    well(name, &c.output().expect("javac has to be on the PATH"));
}

impl Program {
    fn new(name: &str, source: &str, dialect: &str, way: Way) -> Program {
        Program::by(name, source, dialect, way, &[])
    }

    /// The name is only for the message if it cannot be made: programs with the same source are one.
    fn by(name: &str, source: &str, dialect: &str, way: Way, levels: &[&str]) -> Program {
        assert_eq!(HELD.get(), 0, "{name} has to be made before a run has the file open");
        let levels: Vec<String> = levels.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]).collect();
        let file = once(format!("{way:?} {dialect} {levels:?} {source}"), |folder| {
            let cobol = folder.join("T.cbl");
            fs::write(&cobol, short_lines::parted(source)).unwrap();
            let cobaltite = |command: &str| {
                let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
                c.args([command, "--format", "FREE", "--dialect", dialect]).args(rules(dialect)).args(&levels);
                c
            };
            match way {
                Way::Run => cobol,
                Way::Compiled => {
                    let program = folder.join("program");
                    well(name, &cobaltite("compile").args(native::options().unwrap()).arg(&cobol).arg("-o").arg(&program).output().unwrap());
                    program
                }
                Way::Java => {
                    let own = folder.join("java");
                    well(name, &cobaltite("java").arg("-o").arg(&own).arg(&cobol).output().unwrap());
                    let mut sources: Vec<PathBuf> = fs::read_dir(&own).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
                    sources.sort();
                    // All but the programs is the runtime, made once for the programs which have the same texts of it.
                    let runtimes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/cobaltite-java/src");
                    let (runtime, program): (Vec<PathBuf>, Vec<PathBuf>) = sources.into_iter().partition(|p| runtimes.join(p.file_name().unwrap()).exists());
                    let mut texts = DefaultHasher::new();
                    runtime.iter().for_each(|p| (p.file_name(), fs::read(p).unwrap()).hash(&mut texts));
                    let runtime = once(format!("runtime {:x}", texts.finish()), |folder| {
                        javac("the runtime", folder, folder, &runtime);
                        folder.to_path_buf()
                    });
                    javac(name, &own, &runtime, &program);
                    std::env::join_paths([own, runtime]).unwrap().into()
                }
            }
        });
        Program { way, dialect: dialect.into(), levels, file }
    }

    fn command(&self, folder: &Path) -> Command {
        let mut c = match self.way {
            Way::Run => {
                let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
                c.args(["run", "--format", "FREE", "--dialect", &self.dialect]).args(rules(&self.dialect)).args(&self.levels).arg(&self.file);
                c
            }
            Way::Compiled => Command::new(&self.file),
            Way::Java => {
                let mut c = Command::new("java");
                // Most of the time of so short a run is its start.
                c.arg("-XX:-UsePerfData").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"]).arg(&self.file).arg("T");
                c
            }
        };
        c.current_dir(folder).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
        c
    }

    /// Runs it to its end: the exit code, and what it wrote.
    fn ran(&self, folder: &Path) -> (Option<i32>, String, String) {
        let o = output_of(self.command(folder).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
        let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
        (o.status.code(), text(&o.stdout), text(&o.stderr))
    }

    /// As `ran`, on a disk which is full when CLOSE writes the file `data` anew: the name of the new file, with the number of the process, leads to
    /// /dev/full. The shell becomes the program, which so has the same number.
    #[cfg(target_os = "linux")]
    fn ran_on_a_full_disk(&self, folder: &Path) -> (Option<i32>, String, String) {
        let plain = self.command(folder);
        let mut c = Command::new("sh");
        c.args(["-c", "ln -s /dev/full \"data.$$.new\" && exec \"$@\"", "sh"]).arg(plain.get_program()).args(plain.get_args());
        c.current_dir(folder).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").env("LC_ALL", "C");
        let o = output_of(c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        (o.status.code(), text(&o.stdout), text(&o.stderr))
    }

    /// As `ran`, for a program which has an ACCEPT behind each of its `opens` OPEN of the file and, if there is a further one, behind the CLOSE before that: from
    /// the OPEN to the CLOSE the file at `data` may only be read. OPEN would refuse one which may only be read before.
    #[cfg(unix)]
    fn ran_protected(&self, folder: &Path, data: &Path, opens: usize) -> (Option<i32>, String, String) {
        use std::os::unix::fs::PermissionsExt;
        let mode = |mode: u32| fs::set_permissions(data, fs::Permissions::from_mode(mode)).unwrap();
        let mut holding = self.holding_with(folder, Stdio::piped());
        let mut shown = "00\n".to_string();
        for _ in 1..opens {
            mode(0o444);
            holding.go_on();
            shown += &holding.waits_for("30");
            mode(0o644);
            holding.go_on();
            shown += &holding.waits_for("00");
        }
        mode(0o444);
        let (code, out, errors) = holding.refused();
        mode(0o644);
        (code, shown + &out, errors)
    }

    /// What it displays, if it ends well.
    fn shown(&self, folder: &Path) -> String {
        let (code, out, errors) = self.ran(folder);
        assert_eq!(code, Some(0), "{:?}: {out}{errors}", self.way);
        out
    }

    /// Starts it, with a line for its ACCEPT.
    fn started(&self, folder: &Path, line: &str) -> Child {
        let mut child = self.command(folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(format!("{line}\n").as_bytes()).unwrap();
        child
    }

    /// Starts it, and waits until it has opened the file and displayed the status, which has to be 00.
    fn holding(&self, folder: &Path) -> Holding {
        self.holding_with(folder, Stdio::inherit())
    }

    /// The same, and until it has displayed `has`, by which its records are locked.
    fn having(&self, folder: &Path) -> Holding {
        let mut holding = self.holding(folder);
        holding.waits_for("has");
        holding
    }

    /// The same as [`Program::holding`], with its standard error there.
    fn holding_with(&self, folder: &Path, errors: Stdio) -> Holding {
        let mut child = self.command(folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(errors).spawn().unwrap();
        let limit = Limit::of(&child);
        let held = Held::new(self.way);
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        out.read_line(&mut line).unwrap();
        limit.is_kept();
        assert_eq!(line.trim_end(), "00", "{:?}", self.way);
        Holding { child, out, limit, _held: held }
    }
}

thread_local! {
    /// How many runs this thread has started which have the file open.
    static HELD: Cell<usize> = const { Cell::new(0) };
}

/// For as long as a run has the file open, no program is made by the thread which waits for it, as the time of the run is limited.
struct Held {
    way: Way,
    since: Instant,
}

impl Held {
    fn new(way: Way) -> Held {
        HELD.set(HELD.get() + 1);
        Held { way, since: Instant::now() }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        HELD.set(HELD.get() - 1);
        eprintln!("Held for {} ms: {:?}", self.since.elapsed().as_millis(), self.way);
    }
}

/// A run which has the file open.
struct Holding {
    child: Child,
    out: BufReader<ChildStdout>,
    limit: Limit,
    _held: Held,
}

impl Holding {
    /// A line for its next ACCEPT.
    fn go_on(&mut self) {
        if let Err(e) = self.child.stdin.as_mut().unwrap().write_all(b"go\n") {
            self.limit.is_kept();
            panic!("the run which has the file open ended before its ACCEPT: {e}");
        }
    }

    /// Lets it go on to its end, and gives what it displays then.
    fn end(mut self) -> String {
        self.go_on();
        self.rest()
    }

    /// The same for one which has no ACCEPT before it any more.
    fn rest(mut self) -> String {
        drop(self.child.stdin.take());
        let mut rest = String::new();
        self.out.read_to_string(&mut rest).unwrap();
        self.limit.is_kept();
        assert!(self.child.wait().unwrap().success(), "{rest}");
        rest.replace("\r\n", "\n")
    }

    /// Lets it go on to its end, for one which [`Program::holding_with`] started with its standard error for this: the exit code, and what it wrote.
    fn refused(mut self) -> (Option<i32>, String, String) {
        self.go_on();
        self.ended()
    }

    /// The same for one which has no ACCEPT before it any more.
    fn ended(mut self) -> (Option<i32>, String, String) {
        drop(self.child.stdin.take());
        let (mut out, mut errors) = (String::new(), String::new());
        self.out.read_to_string(&mut out).unwrap();
        self.child.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
        self.limit.is_kept();
        (self.child.wait().unwrap().code(), out.replace("\r\n", "\n"), errors)
    }

    /// Until it has displayed this line, and gives the lines up to it.
    fn waits_for(&mut self, text: &str) -> String {
        let (mut line, mut lines) = (String::new(), String::new());
        while line.trim_end() != text {
            line.clear();
            let read = self.out.read_line(&mut line).unwrap();
            self.limit.is_kept();
            assert!(read > 0, "it ended before {text}");
            lines += line.trim_end();
            lines.push('\n');
        }
        lines
    }

    fn kill(mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

/// A program with the file F at `data`, with records of a key and a value. TELL displays the status, its second byte as a number
/// after "9/".
fn source(head: &str, organization: &str, procedure: &str) -> String {
    format!(
        "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
         SELECT F ASSIGN TO \"data\" ORGANIZATION {organization} FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n 02 K PIC X(3).\n \
         02 V PIC X(3).\nWORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n01 N PIC 9(3).\n01 W PIC X(2).\n\
         PROCEDURE DIVISION.\n    {procedure}\n    STOP RUN.\nTELL.\n    IF S1 = '9' AND S2 = X'41' DISPLAY '9/065' ELSE IF S1 = '9' AND S2 = X'07' DISPLAY '9/007' ELSE\n    \
         IF S1 = '9' AND S2 = X'44' DISPLAY '9/068' ELSE DISPLAY S END-IF END-IF END-IF.\n"
    )
}

/// OPEN, the status, `then` if it is open, and CLOSE.
fn opening(head: &str, organization: &str, mode: &str, then: &str) -> String {
    source(head, organization, &format!("OPEN {mode} F PERFORM TELL IF S1 = '0' {then} CLOSE F PERFORM TELL END-IF"))
}

/// RM without its DISPLAY"CRT", which needs a screen (HRCDRHCDIR5R).
const RM_ON_CONSOLE: &str = "$SET RM DISPLAY\"CONSOLE\"";

/// With F as an OPTIONAL file, which RM needs for EXTEND: it sets NOOPTIONAL-FILE (HRCDRHCDIR5R).
fn optional(source: &str) -> String {
    source.replace("SELECT F ", "SELECT OPTIONAL F ")
}

fn changing(record: u8, value: &str) -> String {
    format!("MOVE '00{record}' TO K MOVE {record} TO N READ F PERFORM TELL MOVE '{value}' TO V REWRITE R PERFORM TELL")
}

/// Another file G of the program, a relative one at `data` too.
fn with_g(source: &str) -> String {
    source
        .replace("DATA DIVISION.", "    SELECT G ASSIGN TO \"data\" ORGANIZATION RELATIVE ACCESS SEQUENTIAL FILE STATUS S.\nDATA DIVISION.")
        .replace("WORKING-STORAGE", "FD G.\n01 RG.\n 02 KG PIC X(3).\n 02 VG PIC X(3).\nWORKING-STORAGE")
}

/// The warning about the file without a lock has to be there `times` times.
fn warned(errors: &str, times: usize, what: &str) {
    let found = errors.lines().filter(|l| l.starts_with("warning: other runs are not kept from the file F (") && l.contains("data.cobaltite-lock: ")).count();
    assert_eq!(found, times, "{what}: {errors}");
}

/// The program `sub`, which [`source`] made, as SUB with this attribute in another one, which only calls it as the procedure tells.
#[cfg(unix)]
fn within(sub: &str, attribute: &str, procedure: &str) -> String {
    let sub = sub.replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. SUB{attribute}.")).replace("STOP RUN", "GOBACK");
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    {procedure} STOP RUN.\n{}\nEND PROGRAM SUB.\nEND PROGRAM T.\n", sub.trim())
}

/// How often it is told that CLOSE did not save the file: the program which does not look at the status loses its changes otherwise without a word.
fn unsaved(errors: &str) -> usize {
    errors.matches("warning: the file F (data) could not be saved, so the changes made to it since OPEN are lost: ").count()
}

/// A program which calls SUB and cancels it. SUB changes a record, before which it does `waits`, and leaves its file open.
#[cfg(unix)]
fn cancelling(waits: &str) -> String {
    within(&source("", INDEXED, &format!("OPEN I-O F PERFORM TELL {waits} {}", changing(1, "one"))), "", "CALL 'SUB' CANCEL 'SUB' DISPLAY 'AFTER'")
}

/// The exit status of a run-time error: 255 for Micro Focus and 32 on Windows (emrunt, 4.2.6 of Server Express 2.0), and 3 for the others.
fn of_an_error(dialect: &str) -> Option<i32> {
    Some(match dialect.starts_with("MF") {
        true if cfg!(windows) => 32,
        true => 255,
        false => 3,
    })
}

/// A file which the program left open could not be saved: the run ends with an error, and tells it, in each way.
#[cfg(unix)]
fn not_closed(ran: &(Option<i32>, String, String), dialect: &str, what: &str) {
    let (code, out, errors) = ran;
    assert_eq!((*code, out.as_str(), unsaved(errors)), (of_an_error(dialect), "00\n00\n00\n", 1), "{what}: {errors}");
    assert!(errors.lines().any(|l| l == "F could not be written"), "{what}: {errors}");
}

/// The bytes of the file with the records 001 and 002, both with the value `old`.
fn made(place: &Place, organization: &str, dialect: &str) -> Vec<u8> {
    let procedure = "OPEN OUTPUT F MOVE '001old' TO R MOVE 1 TO N WRITE R MOVE '002old' TO R MOVE 2 TO N WRITE R CLOSE F PERFORM TELL";
    let name = format!("make-{}-{}", &organization[..3], dialect.replace(':', "-"));
    let folder = place.data(&format!("{name}-data"), None);
    assert_eq!(Program::new(&name, &source("", organization, procedure), dialect, Way::Run).shown(&folder), "00\n");
    let bytes = fs::read(folder.join("data")).unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("002old"));
    bytes
}

/// An indexed file of [`source`] without the record of its keys, as older versions and other tools write it.
const OLD_FILE: &[u8] = b"001old002old";

/// The names of what is in the folder.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

/// No update is lost: the second run finds 9/065 while the first has the file, and both changes are there when it comes
/// again. Nothing but the data stays in the folder.
#[test]
fn updates_of_two_runs_are_both_kept_hrlhlhcpro01u019_bkfhfhshafs012() {
    let place = Place::new("updates");
    let ways = ways();
    let mut cases = Vec::new();
    for organization in [INDEXED, RELATIVE] {
        let there = made(&place, organization, "MF");
        let program = |name: &str, text: &str| -> Vec<Program> {
            let name = format!("{name}-{}", &organization[..3]);
            parallel::each(&ways, || (), |_, way| Program::new(&name, text, "MF", *way))
        };
        let first = program("first", &opening("", organization, "I-O", &format!("ACCEPT W {}", changing(1, "one"))));
        let second = program("second", &opening("", organization, "I-O", &changing(2, "two")));
        let list = "PERFORM 2 TIMES READ F NEXT AT END DISPLAY 'END' END-READ DISPLAY R END-PERFORM";
        let list = Program::new(&format!("list-{}", &organization[..3]), &opening("", organization, "INPUT", list), "MF", Way::Run);
        cases.push((organization, there, first, second, list));
    }
    let mut pairs = Vec::new();
    for (organization, there, first, second, list) in &cases {
        for first in first {
            pairs.extend(second.iter().map(|second| (*organization, there, first, second, list)));
        }
    }
    parallel::each(&pairs, || (), |_, (organization, there, first, second, list)| {
        let what = format!("{organization}: {:?} beside {:?}", second.way, first.way);
        let folder = place.data(&format!("data-{}-{:?}-{:?}", &organization[..3], first.way, second.way), Some(there));
        let held = first.holding(&folder);
        assert_eq!(second.shown(&folder), "9/065\n", "{what}");
        assert_eq!(&fs::read(folder.join("data")).unwrap(), *there, "{what}");
        assert_eq!(held.end(), "00\n00\n00\n", "{what}");
        assert_eq!(second.shown(&folder), "00\n00\n00\n00\n", "{what}");
        assert_eq!(list.shown(&folder), "00\n001one\n002two\n00\n", "{what}");
        assert_eq!(names(&folder), ["data"], "{what}");
    });
}

/// Each pair of modes, by the table: only two runs with INPUT have the file open together. The OPEN which fails does nothing
/// to the file, also OPEN OUTPUT. In Java and compiled as in `run`.
#[test]
fn modes_of_two_runs_bkfhfhshafs002_hrlhlhpdfa07() {
    let place = Place::new("modes");
    let there = made(&place, RELATIVE, "MF");
    let ways = ways();
    let mut wanted: Vec<(&str, &str, Way)> = Vec::new();
    for mode in MODES {
        wanted.push(("first", mode, Way::Run));
        wanted.extend(ways.iter().map(|way| ("second", mode, *way)));
    }
    let programs = parallel::each(&wanted, || (), |_, (name, mode, way)| {
        let then = if *name == "first" { "ACCEPT W" } else { "CONTINUE" };
        (*name, *mode, Program::new(&format!("{name}-{mode}"), &opening("", RELATIVE_IN_ORDER, mode, then), "MF", *way))
    });
    let firsts: Vec<_> = programs.iter().filter(|p| p.0 == "first").collect();
    parallel::each(&firsts, || (), |_, (_, held, first)| {
        let folder = place.data(&format!("data-{held}"), Some(&there));
        let holding = first.holding(&folder);
        let before = fs::read(folder.join("data")).unwrap();
        for (_, mode, second) in programs.iter().filter(|p| p.0 == "second") {
            let expected = if (*held, *mode) == ("INPUT", "INPUT") { "00\n00\n" } else { "9/065\n" };
            assert_eq!(second.shown(&folder), expected, "{:?}: {mode} after {held}", second.way);
            assert_eq!(fs::read(folder.join("data")).unwrap(), before, "{:?}: {mode} after {held}", second.way);
        }
        assert_eq!(holding.end(), "00\n", "{held}");
        assert_eq!(names(&folder), ["data"], "{held}");
    });
}

/// DELETE FILE of a file which another run has open: no page tells what it does (UFI069; HRLHLHPDF80C), so the run ends there at each level, and the file
/// stays. After the other run it is deleted.
#[test]
fn delete_file_which_another_run_has_open_ufi069_hrlhlhpdf80c() {
    let place = Place::new("delete-file");
    let there = made(&place, RELATIVE, "MF");
    let first = Program::new("holds", &opening("", RELATIVE_IN_ORDER, "INPUT", "ACCEPT W"), "MF", Way::Run);
    let deletes = parallel::each(&ways(), || (), |_, way| Program::new("deletes", &source("", RELATIVE, "DISPLAY 'BEFORE' DELETE FILE F PERFORM TELL"), "MF", *way));
    let accepts = Program::by("deletes-accepted", &source("", RELATIVE, "DELETE FILE F PERFORM TELL"), "MF", Way::Run, &["UFI069=unguaranteed"]);
    for second in &deletes {
        let folder = place.data(&format!("data-{:?}", second.way), Some(&there));
        let holding = first.holding(&folder);
        let refused = |program: &Program, out: &str| {
            let (code, shown, errors) = program.ran(&folder);
            assert!(code != Some(0) && shown == out, "{:?}: {code:?} {shown}{errors}", program.way);
            assert!(errors.contains("not supported: DELETE FILE of the file F (data), which another SELECT or another run has open (UFI069 "), "{:?}: {errors}", program.way);
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{:?}", program.way);
        };
        refused(second, "BEFORE\n");
        refused(&accepts, "");
        assert_eq!(holding.end(), "00\n", "{:?}", second.way);
        assert_eq!(second.shown(&folder), "BEFORE\n00\n", "{:?}", second.way);
        assert!(!folder.join("data").exists(), "{:?}", second.way);
    }
}

/// The versions which do not look at the files of their own run unit (UFI024) look at those of other runs: main.1 and
/// "Detection of multiple OPENs" in changes.1 of COBOL 3.2, 6.2.1 and 6.2.2 of fhmusr of Object COBOL 4.1.
#[test]
fn older_versions_look_at_other_runs_fhmusr_6_2_same_proc_excl_detection() {
    let place = Place::new("older");
    parallel::each(&["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:LEVEL-9", "MF:VC-2.3-U2"], || (), |_, dialect| {
        let name = dialect.replace([':', '.'], "-");
        let folder = place.data(&format!("data-{name}"), Some(&made(&place, RELATIVE, dialect)));
        let program = |what: &str, mode: &str, then: &str| Program::new(&format!("{what}-{mode}-{name}"), &opening("", RELATIVE, mode, then), dialect, Way::Run);
        let (reads, updates) = (program("second", "INPUT", "CONTINUE"), program("second", "I-O", "CONTINUE"));
        let (reading, updating) = (program("first", "INPUT", "ACCEPT W"), program("first", "I-O", "ACCEPT W"));
        let held = reading.holding(&folder);
        assert_eq!((reads.shown(&folder).as_str(), updates.shown(&folder).as_str()), ("00\n00\n", "9/065\n"), "{dialect}");
        held.end();
        let held = updating.holding(&folder);
        assert_eq!((reads.shown(&folder).as_str(), updates.shown(&folder).as_str()), ("9/065\n", "9/065\n"), "{dialect}");
        held.end();
    });
}

/// AUTOLOCK, FILESHARE and MS let both runs have the file open, with the locks for its records (HRCDRHCDIR1F, HRCDRHCDIR36,
/// HRLHLHDMSO01U913; HRLHLHPDFA07). Two for INPUT go together. A run without them, and OUTPUT and EXTEND, have the status 9/065.
#[test]
fn shared_between_runs_open_together_hrcdrhcdir1f_hrcdrhcdir36_hrlhlhdmso01u913() {
    let place = Place::new("shared");
    let there = made(&place, INDEXED, "MF");
    let ways = ways();
    const PLAIN: &str = "";
    const AUTOLOCK: &str = "$SET AUTOLOCK";
    const FILESHARE: &str = "$SET FILESHARE";
    const MS: &str = "$SET MS\"2\"";
    // What the first run has and how it opens the file, the same of the second, and what that one gets; none: it is refused.
    const BOTH: Option<&str> = Some("00\n00\n");
    let cases = [
        (AUTOLOCK, "I-O", AUTOLOCK, "I-O", BOTH),
        (AUTOLOCK, "INPUT", AUTOLOCK, "I-O", BOTH),
        (AUTOLOCK, "I-O", AUTOLOCK, "INPUT", BOTH),
        (FILESHARE, "I-O", FILESHARE, "I-O", BOTH),
        (MS, "I-O", MS, "I-O", BOTH),
        (AUTOLOCK, "INPUT", AUTOLOCK, "INPUT", BOTH),
        (AUTOLOCK, "I-O", AUTOLOCK, "OUTPUT", Some("9/065\n")),
        (AUTOLOCK, "I-O", AUTOLOCK, "EXTEND", Some("9/065\n")),
        (AUTOLOCK, "OUTPUT", AUTOLOCK, "I-O", Some("9/065\n")),
        (AUTOLOCK, "I-O", PLAIN, "I-O", Some("9/065\n")),
        (AUTOLOCK, "I-O", PLAIN, "INPUT", Some("9/065\n")),
        (PLAIN, "I-O", AUTOLOCK, "I-O", Some("9/065\n")),
        (PLAIN, "INPUT", AUTOLOCK, "I-O", Some("9/065\n")),
        (PLAIN, "INPUT", AUTOLOCK, "INPUT", Some("00\n00\n")),
        (MS, "I-O", MS, "LOCKING IS EXCLUSIVE I-O", Some("9/065\n")),
    ];
    let all: Vec<_> = cases.iter().enumerate().collect();
    parallel::each(&all, || (), |_, (i, (first_head, held, head, mode, expected))| {
        // The first run in one of the ways after the other, the second in each.
        let first = Program::new(&format!("first-{i}"), &opening(first_head, INDEXED_IN_ORDER, held, "ACCEPT W"), "MF", ways[i % ways.len()]);
        let seconds: Vec<Program> = ways.iter().map(|way| Program::new(&format!("second-{i}"), &opening(head, INDEXED_IN_ORDER, mode, "CONTINUE"), "MF", *way)).collect();
        let folder = place.data(&format!("data-{i}"), Some(&there));
        let holding = first.holding(&folder);
        let before = fs::read(folder.join("data")).unwrap();
        for second in &seconds {
            let what = format!("{:?}: {head} {mode} after {first_head} {held} in {:?}", second.way, first.way);
            assert_eq!(second.shown(&folder), expected.expect("a status"), "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), before, "{what}");
        }
        assert_eq!(holding.end(), "00\n");
        assert_eq!(names(&folder), ["data"], "{i}");
    });
}

/// LOCK MODE, SHARING and WITH LOCK between runs (HRLHLHPDF209, HRLHLHCPRO01U019; HRLHLHPDFA07): who has the file for itself keeps out
/// readers too and is kept out by them, also INPUT, in Java and compiled as in `run`. Where both could have it, they open together, with
/// locks for its records; SHARING without LOCK MODE is the point UFI033.
#[test]
fn lock_mode_and_sharing_between_runs_hrlhlhpdf209_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let place = Place::new("lock-mode");
    let there = made(&place, RELATIVE, "MF");
    let ways = ways();
    const EXCLUSIVE: &str = "LOCK MODE IS EXCLUSIVE";
    const AUTOMATIC: &str = "LOCK MODE IS AUTOMATIC";
    const LOCKED: Option<&str> = Some("9/065\n");
    // The clause of the first run and its OPEN, the same of the second, and what that one gets; none: it is refused.
    let cases = [
        (EXCLUSIVE, "INPUT F", "", "INPUT F", LOCKED),
        ("", "INPUT F", EXCLUSIVE, "INPUT F", LOCKED),
        (EXCLUSIVE, "INPUT F", AUTOMATIC, "I-O F", LOCKED),
        ("", "INPUT F WITH LOCK", "", "INPUT F", LOCKED),
        ("", "INPUT F", "", "INPUT SHARING WITH NO OTHER F", LOCKED),
        (AUTOMATIC, "INPUT F", AUTOMATIC, "INPUT F", Some("00\n00\n")),
        (EXCLUSIVE, "INPUT SHARING WITH READ ONLY F", "", "INPUT F", Some("00\n00\n")),
        (AUTOMATIC, "I-O F", AUTOMATIC, "OUTPUT F", LOCKED),
        (AUTOMATIC, "I-O F", EXCLUSIVE, "I-O F", LOCKED),
        (AUTOMATIC, "I-O F", AUTOMATIC, "I-O F", Some("00\n00\n")),
        (AUTOMATIC, "I-O F", "SHARING WITH ALL OTHER", "INPUT F", Some("00\n00\n")),
        // The lock tells one who shares with readers only that the other one writes.
        (AUTOMATIC, "I-O F", "", "I-O SHARING WITH READ ONLY F", LOCKED),
        ("", "INPUT F", "", "I-O SHARING WITH READ ONLY F", LOCKED),
        // SHARING without LOCK MODE, on I-O beside another run, whichever was first: UFI033.
        ("", "I-O SHARING WITH READ ONLY F", AUTOMATIC, "INPUT F", Some("UFI033")),
        ("", "INPUT SHARING WITH ALL OTHER F", "", "I-O SHARING WITH READ ONLY F", Some("UFI033")),
    ];
    let text = |clause: &str, open: &str, then: &str| source("", &format!("{RELATIVE_IN_ORDER} {clause}"), &format!("OPEN {open} PERFORM TELL IF S1 = '0' {then} CLOSE F PERFORM TELL END-IF"));
    let all: Vec<_> = cases.iter().enumerate().collect();
    parallel::each(&all, || (), |_, (i, (first_clause, held, clause, open, expected))| {
        let first = Program::new(&format!("first-{i}"), &text(first_clause, held, "ACCEPT W"), "MF", ways[i % ways.len()]);
        let seconds: Vec<Program> = ways.iter().map(|way| Program::new(&format!("second-{i}"), &text(clause, open, "CONTINUE"), "MF", *way)).collect();
        let folder = place.data(&format!("data-{i}"), Some(&there));
        let holding = first.holding(&folder);
        for second in &seconds {
            let what = format!("{:?}: {clause} {open} after {first_clause} {held} in {:?}", second.way, first.way);
            match expected {
                Some("UFI033") => {
                    let (code, out, errors) = second.ran(&folder);
                    assert_eq!((code, out.as_str()), (Some(3), ""), "{what}: {errors}");
                    assert!(errors.contains("which another run has open") && errors.contains("UFI033"), "{what}: {errors}");
                }
                Some(shown) => assert_eq!(second.shown(&folder), *shown, "{what}"),
                None => unreachable!("{what}"),
            }
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
        assert_eq!(holding.end(), "00\n");
        assert_eq!(names(&folder), ["data"], "{i}");
    });
}

/// LOCKING IS EXCLUSIVE and NO LOCKING of MS between runs, for INPUT: "any other run unit which attempts to access it receives a "File locked" error"
/// (HRLHLHPDF61F, HRLHLHDMSO01U913, HRLHLHDMSO01U914), by the file and not by its name; after CLOSE and after the end of the run it is free. The OPEN counts
/// before the SELECT, and a line sequential file is not kept from readers (HRLHLHPDF61FU904).
#[test]
fn locking_is_exclusive_of_ms_between_runs_hrlhlhpdf61f_hrlhlhdmso01u913_hrlhlhdmso01u914() {
    let place = Place::new("ms-exclusive");
    let ways = ways();
    const EXCLUSIVE: &str = "LOCKING IS EXCLUSIVE";
    const LOCK_MODE_ALONE: &str = "LOCK MODE IS EXCLUSIVE";
    const LINES: &str = "LINE SEQUENTIAL";
    const LOCKED: &str = "9/065\n";
    const BOTH: &str = "00\n00\n";
    // The organization, the clause of the first run and its OPEN, the same of the second, the name by which that one opens it, and what it gets.
    let cases = [
        (RELATIVE_IN_ORDER, EXCLUSIVE, "INPUT", EXCLUSIVE, "INPUT", "data", LOCKED),
        (INDEXED_IN_ORDER, EXCLUSIVE, "INPUT", "", "INPUT", "data", LOCKED),
        ("SEQUENTIAL", EXCLUSIVE, "INPUT", "", "INPUT", "data", LOCKED),
        (RELATIVE_IN_ORDER, "", "INPUT", EXCLUSIVE, "INPUT", "data", LOCKED),
        (INDEXED_IN_ORDER, "", "NO LOCKING INPUT", "", "INPUT", "data", LOCKED),
        ("SEQUENTIAL", "", "INPUT", "", "LOCKING IS EXCLUSIVE INPUT", "data", LOCKED),
        (RELATIVE_IN_ORDER, EXCLUSIVE, "INPUT", "", "INPUT", "hard", LOCKED),
        ("SEQUENTIAL", "", "INPUT", EXCLUSIVE, "INPUT", "hard", LOCKED),
        (RELATIVE_IN_ORDER, "", "INPUT", "", "NO LOCKING INPUT", "hard", LOCKED),
        (INDEXED_IN_ORDER, EXCLUSIVE, "INPUT", "", "I-O", "hard", LOCKED),
        (RELATIVE_IN_ORDER, LOCK_MODE_ALONE, "INPUT", "", "INPUT", "hard", LOCKED),
        (INDEXED_IN_ORDER, "", "INPUT", LOCK_MODE_ALONE, "INPUT", "hard", LOCKED),
        (RELATIVE_IN_ORDER, "SHARING WITH NO OTHER", "INPUT", "", "INPUT", "hard", LOCKED),
        (RELATIVE_IN_ORDER, "", "INPUT", "", "INPUT", "hard", BOTH),
        ("SEQUENTIAL", "", "INPUT", "", "INPUT WITH LOCK", "hard", LOCKED),
        (RELATIVE_IN_ORDER, EXCLUSIVE, "LOCKING IS MANUAL INPUT", EXCLUSIVE, "LOCKING IS AUTOMATIC INPUT", "data", BOTH),
        (RELATIVE_IN_ORDER, "", "INPUT", "", "INPUT", "data", BOTH),
        (LINES, EXCLUSIVE, "INPUT", EXCLUSIVE, "NO LOCKING INPUT", "data", BOTH),
    ];
    let there: Vec<Vec<u8>> = cases.iter().map(|c| if c.0 == LINES { b"001old\n002old\n".to_vec() } else { made(&place, c.0, "MF") }).collect();
    // LOCK MODE, SHARING and WITH LOCK, which do the same (HRLHLHPDF209, HRLHLHCPRO01U019), are tried without MS.
    let text = |organization: &str, clause: &str, mode: &str, then: &str| {
        let is_without = ["LOCK MODE", "SHARING", "WITH LOCK"].iter().any(|w| clause.contains(w) || mode.contains(w));
        let head = if is_without { "" } else { "$SET MS\"2\"" };
        opening(head, &format!("{organization} {clause}"), mode, then).replace("WITH LOCK F", "F WITH LOCK")
    };
    let all: Vec<_> = cases.iter().zip(&there).enumerate().collect();
    parallel::each(&all, || (), |_, (i, ((organization, clause, held, second_clause, mode, name, expected), there))| {
        let first = Program::new(&format!("first-{i}"), &text(organization, clause, held, "ACCEPT W"), "MF", ways[i % ways.len()]);
        let by_name = text(organization, second_clause, mode, "CONTINUE").replace("\"data\"", &format!("\"{name}\""));
        let seconds: Vec<Program> = ways.iter().map(|way| Program::new(&format!("second-{i}"), &by_name, "MF", *way)).collect();
        let folder = place.data(&format!("data-{i}"), Some(there));
        if *name != "data" {
            fs::hard_link(folder.join("data"), folder.join(name)).unwrap();
        }
        let holding = first.holding(&folder);
        for second in &seconds {
            let what = format!("{:?}: {organization} {second_clause} {mode} {name} after {clause} {held} in {:?}", second.way, first.way);
            assert_eq!(second.shown(&folder), *expected, "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), **there, "{what}");
        }
        assert_eq!(holding.end(), "00\n", "{i}");
        for second in &seconds {
            assert_eq!(second.shown(&folder), BOTH, "{i}: {:?} after the end of the first run", second.way);
        }
    });
    // The versions which do not look at the files of their own run unit look at those of other runs (fhmusr 6.2.1 and 6.2.2 of Object COBOL 4.1).
    for dialect in ["MF:OC-4.1", "MF:LEVEL-10"] {
        let name = dialect.replace([':', '.'], "-");
        let folder = place.data(&format!("data-{name}"), Some(&made(&place, RELATIVE_IN_ORDER, dialect)));
        let program = |what: &str, then: &str, way: Way| Program::new(&format!("{what}-{name}"), &text(RELATIVE_IN_ORDER, EXCLUSIVE, "INPUT", then), dialect, way);
        let programs = parallel::each(&ways, || (), |_, way| (*way, program("first", "ACCEPT W", *way), program("second", "CONTINUE", *way)));
        for (one, first, _) in &programs {
            let holding = first.holding(&folder);
            for (two, _, second) in &programs {
                assert_eq!(second.shown(&folder), LOCKED, "{dialect}: {two:?} beside {one:?}");
            }
            assert_eq!(holding.end(), "00\n", "{dialect}: {one:?}");
        }
    }
}

/// LOCKING IS EXCLUSIVE and NO LOCKING of MS with two SELECTs of one run, in each way: the file counts and not its name, a symbolic and a hard link
/// (HRLHLHPDF61F, HRLHLHCPRO01U019). /dev/null holds no records, so it is no such file.
#[cfg(unix)]
#[test]
fn exclusive_by_other_names_in_one_run_hrlhlhpdf61f_hrlhlhcpro01u019() {
    let place = Place::new("ms-exclusive-names");
    let there = made(&place, RELATIVE_IN_ORDER, "MF");
    const CLAUSE: &str = "LOCKING IS EXCLUSIVE";
    // The names of F and of G, the clause of both SELECTs, the OPEN of F, and what the OPEN of G gets.
    let cases = [
        ("data", "hard", CLAUSE, "INPUT", "9/065\n"),
        ("hard", "data", "", "NO LOCKING INPUT", "9/065\n"),
        ("data", "link", CLAUSE, "INPUT", "9/065\n"),
        ("link", "data", "", "NO LOCKING INPUT", "9/065\n"),
        ("data", "hard", "", "INPUT", "00\n"),
        ("/dev/null", "/dev/null", CLAUSE, "INPUT", "00\n"),
    ];
    let all: Vec<_> = cases.iter().enumerate().flat_map(|(i, c)| ways().into_iter().map(move |way| (i, c, way))).collect();
    parallel::each(&all, || (), |_, (i, (f, g, clause, mode, expected), way)| {
        let organization = if *f == "/dev/null" { "SEQUENTIAL" } else { RELATIVE_IN_ORDER };
        let text = with_g(&source("$SET MS\"2\"", &format!("{organization} {clause}"), &format!("OPEN {mode} F PERFORM TELL OPEN INPUT G PERFORM TELL")));
        let of_g = format!("SELECT G ASSIGN TO \"{g}\" ORGANIZATION {} {clause}", if *f == "/dev/null" { "SEQUENTIAL" } else { "RELATIVE ACCESS SEQUENTIAL" });
        let text = text.replace("SELECT F ASSIGN TO \"data\"", &format!("SELECT F ASSIGN TO \"{f}\"")).replace("SELECT G ASSIGN TO \"data\" ORGANIZATION RELATIVE ACCESS SEQUENTIAL", &of_g);
        let folder = place.data(&format!("data-{i}-{way:?}"), Some(&there));
        fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
        std::os::unix::fs::symlink(folder.join("data"), folder.join("link")).unwrap();
        let program = Program::new(&format!("names-{i}"), &text, "MF", *way);
        assert_eq!(program.shown(&folder), format!("00\n{expected}"), "{way:?}: {f} {g} {clause} {mode}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}: {f} {g}");
    });
}

/// UFI025 between runs (HRLHLHPDFA07): a relative file which is open EXTEND with SHARING WITH ALL OTHER, beside one which could share it. By default
/// it is refused, by the name of the point where the OPEN itself is such a one; `unguaranteed` gives 9/065 whichever run was first.
#[test]
fn extend_with_sharing_between_runs_ufi025_hrlhlhpdfa07() {
    let place = Place::new("ufi025");
    let there = made(&place, RELATIVE, "MF");
    let ways = ways();
    let text = |open: &str, then: &str| source("", &format!("{RELATIVE_IN_ORDER} LOCK MODE IS AUTOMATIC"), &format!("OPEN {open} PERFORM TELL IF S1 = '0' {then} CLOSE F PERFORM TELL END-IF"));
    const EXTEND: &str = "EXTEND SHARING WITH ALL OTHER F";
    let cases = [(0, "I-O F", EXTEND, None), (1, EXTEND, "I-O F", None), (2, "I-O F", EXTEND, Some("UFI025=unguaranteed")), (3, EXTEND, "I-O F", Some("UFI025=unguaranteed"))];
    parallel::each(&cases, || (), |_, (i, held, open, level)| {
        let levels: Vec<&str> = level.iter().copied().collect();
        let folder = place.data(&format!("data-{i}"), Some(&there));
        let first = Program::by(&format!("first-{i}"), &text(held, "ACCEPT W"), "MF", ways[i % ways.len()], &levels);
        let seconds: Vec<Program> = ways.iter().map(|way| Program::by(&format!("second-{i}"), &text(open, "CONTINUE"), "MF", *way, &levels)).collect();
        let holding = first.holding(&folder);
        for second in &seconds {
            let (code, out, errors) = second.ran(&folder);
            let what = format!("{:?}: {open} after {held} with {level:?}: {errors}", second.way);
            match level {
                None => {
                    assert_eq!((code, out.as_str()), (Some(3), ""), "{what}");
                    assert!(errors.contains("), which another run has open (UFI025 unspecified.files.output-with-sharing, unknown:"), "{what}");
                }
                Some(_) => {
                    assert_eq!((code, out.as_str()), (Some(0), "9/065\n"), "{what}");
                    assert_eq!(errors.contains("UFI025"), *open == EXTEND, "{what}");
                }
            }
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
        assert_eq!(holding.end(), "00\n");
        assert_eq!(names(&folder), ["data"], "{i}");
    });
}

/// RM is as LOCK MODE IS AUTOMATIC for each file without a syntax for locks (HRCDRHCDIR5R): two runs with I-O have a relative file together,
/// with locks for its records; one with LOCK MODE IS EXCLUSIVE beside them has 9/065.
#[test]
fn rm_between_runs_hrcdrhcdir5r() {
    let place = Place::new("rm");
    let there = made(&place, RELATIVE, "MF:LEVEL-19");
    let program = |name: &str, clause: &str, mode: &str, then: &str, way: Way| {
        Program::new(name, &opening("$SET RM\"ANSI\"", &format!("{RELATIVE} {clause}"), mode, then), "MF:LEVEL-19", way)
    };
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let (first, second) = (program("first", "", "I-O", "ACCEPT W", way), program("second", "", "I-O", "CONTINUE", way));
        let alone = program("alone", "LOCK MODE IS EXCLUSIVE", "INPUT", "CONTINUE", way);
        let holding = first.holding(&folder);
        assert_eq!(second.shown(&folder), "00\n00\n", "{way:?}");
        assert_eq!(alone.shown(&folder), "9/065\n", "{way:?}");
        assert_eq!(holding.end(), "00\n", "{way:?}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
}

/// RM is as LOCK MODE IS AUTOMATIC for a record sequential file too (HRCDRHCDIR5R): two runs extend one, such as a common log, together, as no record is locked
/// then (HRLHLHPDF611), and have one open I-O together, with locks for its records; a run without RM has 9/065 beside one with it (HRLHLHPDFA07).
#[test]
fn rm_between_runs_with_a_sequential_file_hrcdrhcdir5r_hrlhlhpdf611() {
    let place = Place::new("rm-sequential");
    let there = made(&place, "SEQUENTIAL", "MF:LEVEL-19");
    const RM: &str = "$SET RM\"ANSI\"";
    let ways = ways();
    let cases: Vec<_> = ways.iter().flat_map(|way| ["I-O", "EXTEND"].map(|mode| (*way, mode))).collect();
    parallel::each(&cases, || (), |_, (first, mode)| {
        let name = format!("{first:?}-{mode}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let program = |what: &str, head: &str, mode: &str, then: &str, way: Way| {
            Program::new(&format!("{what}-{name}"), &optional(&opening(head, "SEQUENTIAL", mode, then)), "MF:LEVEL-19", way)
        };
        let seconds: Vec<_> = ways.iter().map(|way| (way, program("second", RM, mode, "CONTINUE", *way), program("without", "", mode, "CONTINUE", *way))).collect();
        let holding = program("first", RM, mode, "ACCEPT W", *first).holding(&folder);
        for (way, second, without) in &seconds {
            let what = format!("{way:?}: {mode} after {first:?}");
            assert_eq!(second.shown(&folder), "00\n00\n", "{what}");
            assert_eq!(without.shown(&folder), "9/065\n", "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
        assert_eq!(holding.end(), "00\n", "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// A record sequential file which one run has for itself (LOCK MODE IS EXCLUSIVE, HRLHLHPDF209; WITH LOCK and SHARING WITH NO OTHER, HRLHLHPDFA07): another run
/// has 9/065, with or without the clause, also for INPUT, and nothing happens to the file.
#[test]
fn sequential_file_for_one_run_hrlhlhpdf209_hrlhlhpdfa07() {
    let place = Place::new("sequential");
    let there = made(&place, "SEQUENTIAL", "MF");
    let ways = ways();
    const EXCLUSIVE: &str = "LOCK MODE IS EXCLUSIVE";
    let text = |clause: &str, open: &str, then: &str| source("", &format!("SEQUENTIAL {clause}"), &format!("OPEN {open} PERFORM TELL IF S1 = '0' {then} CLOSE F PERFORM TELL END-IF"));
    let cases = [(0, EXCLUSIVE, "INPUT F"), (1, EXCLUSIVE, "I-O F"), (2, EXCLUSIVE, "EXTEND F"), (3, "", "I-O F WITH LOCK"), (4, "", "INPUT SHARING WITH NO OTHER F")];
    parallel::each(&cases, || (), |_, (i, first_clause, held)| {
        let folder = place.data(&format!("data-{i}"), Some(&there));
        let program = |what: &str, clause: &str, open: &str, then: &str, way: Way| Program::new(&format!("{what}-{i}"), &text(clause, open, then), "MF", way);
        let first = program("first", first_clause, held, "ACCEPT W", ways[i % ways.len()]);
        let alone = program("alone", EXCLUSIVE, "I-O F", "CONTINUE", ways[i % ways.len()]);
        let opens = [(EXCLUSIVE, "INPUT F"), (EXCLUSIVE, "I-O F"), ("", "INPUT F"), ("", "OUTPUT F")];
        let seconds: Vec<_> = ways.iter().flat_map(|way| opens.map(|(clause, open)| (clause, open, program("second", clause, open, "CONTINUE", *way)))).collect();
        let holding = first.holding(&folder);
        for (clause, open, second) in &seconds {
            let what = format!("{:?}: {clause} {open} after {first_clause} {held}", second.way);
            assert_eq!(second.shown(&folder), "9/065\n", "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
        assert_eq!(holding.end(), "00\n");
        assert_eq!(alone.shown(&folder), "00\n00\n");
        assert_eq!(names(&folder), ["data"], "{i}");
    });
}

/// The same when the other run was first: LOCK MODE IS EXCLUSIVE, WITH LOCK and SHARING WITH NO OTHER find a run which has the sequential file
/// open without a clause (9/065, HRLHLHPDF209, HRLHLHPDFA07). Runs without a clause have the file together only if all of them read; the default is 9/065 for
/// the others (HRLHLHPDFA07, BKFHFHSHAFS002).
#[test]
fn sequential_file_of_a_run_which_was_first_hrlhlhpdf209_hrlhlhpdfa07() {
    let place = Place::new("sequential-first");
    let there = made(&place, "SEQUENTIAL", "MF");
    let ways = ways();
    const EXCLUSIVE: &str = "LOCK MODE IS EXCLUSIVE";
    let text = |clause: &str, open: &str, then: &str| source("", &format!("SEQUENTIAL {clause}"), &format!("OPEN {open} PERFORM TELL IF S1 = '0' {then} CLOSE F PERFORM TELL END-IF"));
    let cases: Vec<_> = ways.iter().flat_map(|way| ["INPUT F", "I-O F", "EXTEND F"].map(|open| (*way, open))).collect();
    parallel::each(&cases, || (), |_, (first, held)| {
        let name = format!("{first:?}-{}", &held[..3]);
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let beside_a_reader = if *held == "INPUT F" { "00\n00\n" } else { "9/065\n" };
        let opens = [
            (EXCLUSIVE, "INPUT F", "9/065\n"),
            (EXCLUSIVE, "I-O F", "9/065\n"),
            ("", "EXTEND F WITH LOCK", "9/065\n"),
            ("", "INPUT SHARING WITH NO OTHER F", "9/065\n"),
            ("", "INPUT F", beside_a_reader),
            ("", "I-O F", "9/065\n"),
            ("", "EXTEND F", "9/065\n"),
            ("", "OUTPUT F", "9/065\n"),
        ];
        let second = |clause: &str, open: &str, way: Way| Program::new(&format!("second-{name}"), &text(clause, open, "CONTINUE"), "MF", way);
        let seconds: Vec<_> = ways.iter().flat_map(|way| opens.map(|(clause, open, shown)| (clause, open, shown, second(clause, open, *way)))).collect();
        let holding = Program::new(&format!("first-{name}"), &text("", held, "ACCEPT W"), "MF", *first).holding(&folder);
        for (clause, open, shown, second) in &seconds {
            let what = format!("{:?}: {clause} {open} after {first:?} {held}", second.way);
            assert_eq!(second.shown(&folder), *shown, "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
        assert_eq!(holding.end(), "00\n", "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// A record sequential file with LOCK MODE IS MANUAL or AUTOMATIC, or AUTOLOCK (HRCDRHCDIR1F), in one of two runs, whichever was first. EXTEND goes together with
/// EXTEND and with INPUT of another one with the clause, as no record is locked then (HRLHLHPDF611, HRLHLHPDFB03), and I-O with each of them, with locks for
/// records (HRLHLHPDF209, HRLHLHCPRO01U019). Beside one without a clause it is 9/065, by the table (HRLHLHPDFA07), and so is one which writes and has SHARING WITH READ
/// ONLY beside one which extends or which writes with AUTOLOCK. Nothing happens to the file, and two
/// for INPUT go together.
#[test]
fn sequential_lock_mode_between_runs_hrlhlhpdf209_hrlhlhpdfa07_hrlhlhpdf611() {
    let place = Place::new("sequential-manual");
    let there = made(&place, "SEQUENTIAL", "MF");
    let ways = ways();
    const MANUAL: &str = "LOCK MODE IS MANUAL";
    const AUTOMATIC: &str = "LOCK MODE IS AUTOMATIC";
    // A directive in the place of a clause.
    const AUTOLOCK: &str = "$SET AUTOLOCK";
    const READ_ONLY: &str = "SHARING WITH READ ONLY";
    const BOTH: &str = "00\n00\n";
    let cases = [
        (AUTOLOCK, "EXTEND", READ_ONLY, "EXTEND", "9/065\n"),
        (AUTOMATIC, "EXTEND", READ_ONLY, "I-O", "9/065\n"),
        (READ_ONLY, "EXTEND", AUTOLOCK, "EXTEND", "9/065\n"),
        (MANUAL, "I-O", MANUAL, "I-O", BOTH),
        (AUTOMATIC, "EXTEND", MANUAL, "EXTEND", BOTH),
        (AUTOLOCK, "I-O", AUTOLOCK, "EXTEND", BOTH),
        (AUTOLOCK, "EXTEND", AUTOLOCK, "I-O", BOTH),
        (MANUAL, "INPUT", AUTOLOCK, "EXTEND", BOTH),
        ("", "INPUT", AUTOLOCK, "EXTEND", "9/065\n"),
        ("", "EXTEND", "", "EXTEND", "9/065\n"),
        (MANUAL, "INPUT", AUTOMATIC, "I-O", BOTH),
        (AUTOMATIC, "I-O", MANUAL, "INPUT", BOTH),
        (MANUAL, "I-O", AUTOLOCK, "I-O", BOTH),
        (AUTOLOCK, "EXTEND", AUTOMATIC, "EXTEND", BOTH),
        (MANUAL, "I-O", "", "I-O", "9/065\n"),
        ("", "I-O", MANUAL, "I-O", "9/065\n"),
        (AUTOMATIC, "EXTEND", "", "INPUT", "9/065\n"),
        ("", "INPUT", AUTOMATIC, "EXTEND", "9/065\n"),
        (MANUAL, "INPUT", "", "I-O", "9/065\n"),
        (AUTOMATIC, "INPUT", "", "EXTEND", "9/065\n"),
        (MANUAL, "INPUT", "", "OUTPUT", "9/065\n"),
        ("", "I-O", MANUAL, "INPUT", "9/065\n"),
        ("", "EXTEND", AUTOMATIC, "INPUT", "9/065\n"),
        (READ_ONLY, "INPUT", "", "I-O", "9/065\n"),
        (MANUAL, "INPUT", AUTOLOCK, "I-O", BOTH),
        (AUTOLOCK, "EXTEND", MANUAL, "INPUT", BOTH),
        (MANUAL, "INPUT", AUTOMATIC, "INPUT", BOTH),
        (MANUAL, "INPUT", "", "INPUT", BOTH),
    ];
    let all: Vec<_> = ways.iter().flat_map(|way| cases.iter().enumerate().map(|(i, case)| (*way, i, *case))).collect();
    parallel::each(&all, || (), |_, (first, i, (theirs, held, own, mode, expected))| {
        let name = format!("{first:?}-{i}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let program = |what: &str, clause: &str, mode: &str, then: &str, way: Way| {
            let (head, clause) = if clause == AUTOLOCK { (AUTOLOCK, "") } else { ("", clause) };
            Program::new(&format!("{what}-{name}"), &opening(head, &format!("SEQUENTIAL {clause}"), mode, then), "MF", way)
        };
        let seconds: Vec<Program> = ways.iter().map(|way| program("second", own, mode, "CONTINUE", *way)).collect();
        let holding = program("first", theirs, held, "ACCEPT W", *first).holding(&folder);
        for second in &seconds {
            let what = format!("{:?}: {own} {mode} after {first:?} {theirs} {held}", second.way);
            assert_eq!(second.shown(&folder), *expected, "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
        assert_eq!(holding.end(), "00\n", "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// A run which tries again and again to write a sequential file that another run reads has 9/065 each time (HRLHLHPDFA07), and does not keep out a third one
/// which reads it too: one without a clause beside readers with LOCK MODE, and one with AUTOLOCK beside those which share only with readers.
#[test]
fn one_which_fails_keeps_no_reader_out_hrlhlhpdfa07() {
    let place = Place::new("fails");
    let there = made(&place, "SEQUENTIAL", "MF");
    let ways = ways();
    let ways: Vec<_> = ways.iter().flat_map(|way| [(*way, "", "I-O", "SEQUENTIAL LOCK MODE IS MANUAL"), (*way, "$SET AUTOLOCK", "EXTEND", "SEQUENTIAL SHARING WITH READ ONLY")]).collect();
    // It goes on after a line until there is the file `stop`, and counts what is not 9/065. What it displays is there at the latest at an ACCEPT.
    let tries = "MOVE 0 TO N OPEN MODE F IF S1 NOT = '9' OR S2 NOT = X'41' ADD 1 TO N END-IF DISPLAY '00' ACCEPT W MOVE '35' TO T \
         PERFORM UNTIL T = '00' OPEN MODE F IF S1 NOT = '9' OR S2 NOT = X'41' ADD 1 TO N END-IF OPEN INPUT H END-PERFORM CLOSE H ACCEPT W DISPLAY N";
    let writer = |head: &str, mode: &str| source(head, "SEQUENTIAL", &tries.replace("MODE", mode))
        .replace("DATA DIVISION.", "    SELECT H ASSIGN TO \"stop\" ORGANIZATION SEQUENTIAL FILE STATUS T.\nDATA DIVISION.")
        .replace("WORKING-STORAGE SECTION.", "FD H.\n01 RH PIC X.\nWORKING-STORAGE SECTION.\n01 T PIC X(2).");
    let reads = "MOVE 0 TO N PERFORM 100 TIMES OPEN INPUT F IF S = '00' CLOSE F ELSE ADD 1 TO N END-IF END-PERFORM DISPLAY N";
    parallel::each(&ways, || (), |_, (way, head, mode, of_reader)| {
        let first = Program::new("first", &opening("", of_reader, "INPUT", "ACCEPT W"), "MF", *way);
        let writer = Program::new("writer", &writer(head, mode), "MF", *way);
        for (other, ..) in ways.iter().filter(|w| w.2 == *mode) {
            let what = format!("{other:?} beside {way:?}, {mode}");
            let folder = place.data(&format!("data-{way:?}-{other:?}-{mode}"), Some(&there));
            let reader = Program::new(&format!("reader-{way:?}"), &source("", of_reader, reads), "MF", *other);
            let holding = first.holding(&folder);
            let mut failing = writer.holding(&folder);
            failing.go_on();
            assert_eq!(reader.shown(&folder), "000\n", "{what}");
            fs::write(folder.join("stop"), b"").unwrap();
            assert_eq!(failing.end(), "000\n", "{what}");
            assert_eq!(holding.end(), "00\n", "{what}");
            assert_eq!(names(&folder), ["data", "stop"], "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
    });
}

/// While something keeps the gate, as a run which the system stopped, two runs with AUTOLOCK extend a sequential file together all the same (HRCDRHCDIR1F), and
/// one which reads it and shares it only with readers has 9/065 (HRLHLHPDFA07).
#[test]
fn a_gate_which_stays_closed_keeps_no_writer_out_hrlhlhpdfa07() {
    let place = Place::new("closed-gate");
    let there = made(&place, "SEQUENTIAL", "MF");
    let ways = ways();
    parallel::each(&ways, || (), |_, way| {
        let first = Program::new("first", &opening("$SET AUTOLOCK", "SEQUENTIAL", "EXTEND", "ACCEPT W"), "MF", *way);
        for other in &ways {
            let what = format!("{other:?} beside {way:?}");
            let folder = place.data(&format!("data-{way:?}-{other:?}"), Some(&there));
            let second = |name: &str, head: &str, organization: &str, mode: &str| Program::new(&format!("{name}-{way:?}"), &opening(head, organization, mode, "CONTINUE"), "MF", *other);
            let (writer, reader) = (second("writer", "$SET AUTOLOCK", "SEQUENTIAL", "EXTEND"), second("reader", "", "SEQUENTIAL SHARING WITH READ ONLY", "INPUT"));
            let gate = cobaltite_runtime::run_lock::wait(&folder.join("data.cobaltite-gate"), 1).unwrap().unwrap();
            let holding = first.holding(&folder);
            assert_eq!(writer.shown(&folder), "00\n00\n", "{what}");
            assert_eq!(reader.shown(&folder), "9/065\n", "{what}");
            assert_eq!(holding.end(), "00\n", "{what}");
            drop(gate);
            assert_eq!(names(&folder), ["data"], "{what}");
        }
    });
}

/// The second example of docs/using/input/README.md: a log which each run has for itself by OPEN WITH LOCK (HRLHLHPDFA07), and which is tried again while
/// another run has it (9/065, BKFHFHSHAFS012). It holds for a line sequential file too, for which LOCK MODE is documentary (HRLHLHPDF209), with RM, which
/// makes a sequential file one, and with RM"ANSI" (HRCDRHCDIR5R).
#[test]
fn the_log_of_the_guide_hrlhlhpdfa07_hrlhlhpdf209_bkfhfhshafs012_hrcdrhcdir5r() {
    let place = Place::new("guide");
    let log = |head: &str, organization: &str, then: &str| {
        format!(
            "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT OPTIONAL LOG-FILE ASSIGN TO \"app.log\"\n  ORGANIZATION {organization}\n  FILE STATUS IS LOG-STATUS.\n\
             DATA DIVISION.\nFILE SECTION.\nFD LOG-FILE.\n01 LOG-RECORD PIC X(5).\nWORKING-STORAGE SECTION.\n01 LOG-STATUS PIC X(2).\n01 TRIES PIC 9(3).\n01 W PIC X(2).\n\
             PROCEDURE DIVISION.\nPERFORM WITH TEST AFTER VARYING TRIES FROM 1 BY 1\n  UNTIL LOG-STATUS NOT = X\"3941\" OR TRIES = 100\n  OPEN EXTEND LOG-FILE WITH LOCK\nEND-PERFORM\n\
             IF LOG-STATUS = X\"3941\"\n  DISPLAY \"app.log is in use\"\nELSE\n  DISPLAY LOG-STATUS {then} WRITE LOG-RECORD FROM \"line \" CLOSE LOG-FILE DISPLAY TRIES\nEND-IF\nSTOP RUN.\n"
        )
    };
    parallel::each(&ways(), || (), |_, &way| {
        let cases = [
            ("plain", "", "SEQUENTIAL", false),
            ("lines", "", "LINE SEQUENTIAL", true),
            ("ansi", "$SET RM\"ANSI\"", "SEQUENTIAL", false),
            ("ansi-lines", "$SET RM\"ANSI\"", "LINE SEQUENTIAL", true),
            ("rm", RM_ON_CONSOLE, "SEQUENTIAL", true),
        ];
        for (name, head, organization, is_lines) in cases {
            let folder = place.data(&format!("data-{name}-{way:?}"), None);
            fs::write(folder.join("app.log"), b"").unwrap();
            let first = Program::new(&format!("first-{name}"), &log(head, organization, "ACCEPT W"), "MF:LEVEL-19", way);
            let second = Program::new(&format!("second-{name}"), &log(head, organization, ""), "MF:LEVEL-19", way);
            let holding = first.holding(&folder);
            assert_eq!(second.shown(&folder), "app.log is in use\n", "{name}: {way:?}");
            assert_eq!(holding.end(), "001\n", "{name}: {way:?}");
            assert_eq!(second.shown(&folder), "00\n001\n", "{name}: {way:?}");
            let written = String::from_utf8(fs::read(folder.join("app.log")).unwrap()).unwrap().replace("\r\n", "\n");
            assert_eq!(written, if is_lines { "line\nline\n" } else { "line line " }, "{name}: {way:?}");
            // OPTIONAL has the first run make the file.
            fs::remove_file(folder.join("app.log")).unwrap();
            assert_eq!(second.shown(&folder), "05\n001\n", "{name}: {way:?}");
        }
    });
}

/// The first example of the part "Files which another run has open" of docs/using/input/README.md, the same in its three languages: a log which two runs extend
/// together, each record whole (HRLHLHPDF611, HRLHLHPDFB03), also one of lines with AUTOLOCK (HRCDRHCDIR1F), and which a third one reads meanwhile.
#[test]
fn the_common_log_of_the_guide_hrlhlhpdf611_hrlhlhpdfb03_hrcdrhcdir1f() {
    let place = Place::new("common-log");
    let [select, item, statements] = example_of_the_guide("\"app.log\"");
    let (select, item, statements) = (select.as_str(), item.as_str(), statements.as_str());
    let program = |head: &str, select: &str, statements: &str| {
        format!(
            "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\nDATA DIVISION.\nFILE SECTION.\nFD LOG-FILE.\n01 LOG-RECORD PIC X(5).\n\
             WORKING-STORAGE SECTION.\n{item}\n01 W PIC X(2).\nPROCEDURE DIVISION.\nMOVE \"line \" TO LOG-RECORD\n{statements}\nCLOSE LOG-FILE DISPLAY LOG-STATUS STOP RUN.\n"
        )
    };
    let lines = select.replace("ORGANIZATION SEQUENTIAL", "ORGANIZATION LINE SEQUENTIAL").replace("LOCK MODE IS AUTOMATIC\n", "");
    assert!(lines != select && !lines.contains("LOCK MODE"));
    // The first run displays 00 when it has the file open, and writes only after a line of its input.
    let held = |statements: &str| statements.replacen("LOG-FILE\n", "LOG-FILE\nDISPLAY \"00\" ACCEPT W\n", 1);
    parallel::each(&ways(), || (), |_, &way| {
        for (name, head, select, written) in [("records", "", select, "line line "), ("lines", "$SET AUTOLOCK", lines.as_str(), "line\nline\n")] {
            let folder = place.data(&format!("data-{name}-{way:?}"), None);
            let first = Program::new(&format!("first-{name}"), &program(head, select, &held(statements)), "MF:LEVEL-19", way);
            let second = Program::new(&format!("second-{name}"), &program(head, select, statements), "MF:LEVEL-19", way);
            let reads = Program::new(&format!("reads-{name}"), &program(head, select, "OPEN INPUT LOG-FILE READ LOG-FILE DISPLAY LOG-RECORD"), "MF:LEVEL-19", way);
            let holding = first.holding(&folder);
            assert_eq!(second.shown(&folder), "00\n", "{name}: {way:?}");
            assert_eq!(reads.shown(&folder), "line \n00\n", "{name}: {way:?}");
            assert_eq!(holding.end(), "00\n", "{name}: {way:?}");
            let bytes = String::from_utf8(fs::read(folder.join("app.log")).unwrap()).unwrap().replace("\r\n", "\n");
            assert_eq!(bytes, written, "{name}: {way:?}");
        }
    });
}

/// The text of the part "Files which another run has open" in this language.
fn guide(language: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/input/README.md"));
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// The first example of the guide which has this text, the same in its three languages: the SELECT, the items, and the statements.
fn example_of_the_guide(text: &str) -> [String; 3] {
    let example = |language: &str| {
        let guide = guide(language);
        let block = guide.split("```cobol\n").find(|b| b.contains(text)).unwrap().split("\n```").next().unwrap();
        block.lines().map(str::trim).collect::<Vec<_>>().join("\n")
    };
    let one = example("");
    for language in ["zh/", "ja/"] {
        assert_eq!(example(language), one, "{language}");
    }
    let (select, rest) = one.split_once("\n*> ...\n").unwrap();
    let (items, statements) = rest.split_once("\n*> In the PROCEDURE DIVISION:\n").unwrap();
    [select, items, statements].map(String::from)
}

/// The third example of the guide: a number which many runs count up in one record, each READ WITH WAIT until the others have let it go (HRLHLHPDFB03). None of the
/// changes is lost, whichever ways run together (HRLHLHPDFA07, BKFHFHSHAFS008).
#[test]
fn the_counter_of_the_guide_hrlhlhpdfb03_hrlhlhpdfa07_bkfhfhshafs008() {
    let place = Place::new("counter");
    let [select, items, statements] = example_of_the_guide("\"counter.dat\"");
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\nDATA DIVISION.\nFILE SECTION.\nFD COUNTER-FILE.\n\
         01 COUNTER-RECORD.\n 02 COUNTER PIC 9(6).\nWORKING-STORAGE SECTION.\n{items}\n01 W PIC X(2).\nPROCEDURE DIVISION.\nACCEPT W\nPERFORM 40 TIMES\n{statements}\n\
         IF COUNTER-STATUS NOT = \"00\" DISPLAY COUNTER-STATUS END-IF\nEND-PERFORM\nDISPLAY \"done\" STOP RUN.\n"
    );
    let programs: Vec<Program> = ways().into_iter().map(|way| Program::new("counts", &text, "MF:LEVEL-19", way)).collect();
    // One which has the file open all the time, so that no lock is ever removed by the last one while another run comes, which on a busy machine can take longer than an
    // OPEN waits.
    let (before, after) = text.split_once("ACCEPT W\n").unwrap();
    let keeps = format!("{before}OPEN EXTEND COUNTER-FILE DISPLAY COUNTER-STATUS ACCEPT W CLOSE COUNTER-FILE\nSTOP RUN.{}", after.rsplit_once("STOP RUN.").unwrap().1);
    let keeps = Program::new("keeps", &keeps, "MF:LEVEL-19", Way::Run);
    let folder = place.data("data", None);
    fs::write(folder.join("counter.dat"), "000000").unwrap();
    let keeps = keeps.holding(&folder);
    let runs: Vec<(Way, Child)> = (0..9).map(|i| &programs[i % programs.len()]).map(|p| (p.way, p.started(&folder, "go"))).collect();
    for (way, run) in runs {
        let o = output_of(run);
        well(&format!("{way:?}"), &o);
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), "done", "{way:?}");
    }
    keeps.end();
    assert_eq!(fs::read_to_string(folder.join("counter.dat")).unwrap(), "000360");
    assert_eq!(names(&folder), ["counter.dat"]);
}

/// What the guide quotes for a relative or indexed file which another run describes differently (HRLHLHPDFA07): an indexed one has no record of its
/// keys then, as with that the other run gets 39.
#[test]
fn the_message_of_the_guide_for_an_indexed_file_hrlhlhpdfa07() {
    const MESSAGE: &str = "not supported: OPEN I-O of the file F (data), which another run has open, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed";
    for language in ["", "zh/", "ja/"] {
        assert!(guide(language).contains(&format!("`{MESSAGE}`")), "{language}");
    }
    let place = Place::new("guide-indexed");
    let organization = format!("{INDEXED} LOCK MODE IS AUTOMATIC");
    let there = OLD_FILE;
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(there));
        let longer = opening("", &organization, "I-O", "CONTINUE").replace("02 V PIC X(3)", "02 V PIC X(9)");
        let second = Program::new("second", &longer, "MF", way);
        let holding = Program::new("first", &opening("", &organization, "I-O", "ACCEPT W"), "MF", way).holding(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}: {errors}");
        assert!(errors.contains(MESSAGE), "{way:?}: {errors}");
        holding.end();
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
}

/// Each way beside each.
fn pairs() -> Vec<(Way, Way)> {
    let ways = ways();
    ways.iter().flat_map(|a| ways.iter().map(|b| (*a, *b))).collect()
}

const AUTOMATIC_RECORDS: &str = "SEQUENTIAL LOCK MODE IS AUTOMATIC";
const MANUAL_RECORDS: &str = "SEQUENTIAL LOCK MODE IS MANUAL";

/// A record of a sequential file which one run has locked: READ and REWRITE of another run have 9/068, the READ with the record in its area and the position still at it
/// (BKFHFHSHAFS010, BKFHFHSHAFS012, HRLHLHPDFB03, HRLHLHPDFB07); NODETECTLOCK has a READ which locks nothing go past it (HRCDRHCDIR2N). It
/// is free after the next statement for the file (BKFHFHSHAFS011), UNLOCK (HRLHLHPDFC0A), and when the run is killed.
#[test]
fn a_record_which_another_run_has_locked_bkfhfhshafs010_bkfhfhshafs012_hrlhlhpdfb03_hrlhlhpdfb07_hrlhlhpdfc0a_hrcdrhcdir2n_bkfhfhshafs011() {
    let place = Place::new("records");
    let there = made(&place, "SEQUENTIAL", "MF");
    parallel::each(&pairs(), || (), |_, &(one, two)| {
        let name = format!("{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let program = |head: &str, organization: &str, mode: &str, then: &str, way: Way| Program::new(&name, &opening(head, organization, mode, then), "MF", way);
        let holds = program("", AUTOMATIC_RECORDS, "I-O", "READ F DISPLAY 'has' ACCEPT W READ F PERFORM TELL ACCEPT W UNLOCK F PERFORM TELL ACCEPT W", one);
        let dies = program("", MANUAL_RECORDS, "I-O", "READ F WITH LOCK DISPLAY 'has' ACCEPT W", one);
        let reads = READS;
        let [both, input, blind] =
            [("", MANUAL_RECORDS, "I-O"), ("", AUTOMATIC_RECORDS, "INPUT"), ("$SET NODETECTLOCK", MANUAL_RECORDS, "I-O")].map(|(head, organization, mode)| program(head, organization, mode, reads, two));
        // It reads the record before it is locked, and has not locked it itself.
        let rewrites = source("", MANUAL_RECORDS, "OPEN I-O F READ F PERFORM TELL ACCEPT W MOVE 'bbb' TO V REWRITE R PERFORM TELL CLOSE F PERFORM TELL");
        let rewrites = Program::new(&name, &rewrites, "MF", two);
        let changes = program("", AUTOMATIC_RECORDS, "I-O", "READ F PERFORM TELL MOVE 'new' TO V REWRITE R PERFORM TELL", two);

        let writer = rewrites.holding(&folder);
        let mut holding = holds.having(&folder);
        assert_eq!(writer.end(), "9/068\n00\n", "{name}");
        assert_eq!((both.shown(&folder).as_str(), input.shown(&folder).as_str()), (LOCKED, LOCKED), "{name}");
        assert_eq!(blind.shown(&folder), FREE, "{name}");
        // The second record is locked now, and the first one is not.
        holding.go_on();
        holding.waits_for("00");
        assert_eq!(both.shown(&folder), SECOND_LOCKED, "{name}");
        assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n", "{name}");
        holding.go_on();
        holding.waits_for("00");
        assert_eq!(both.shown(&folder), FREE, "{name}");
        assert_eq!(holding.end(), "00\n", "{name}");

        let holding = dies.having(&folder);
        assert_eq!(both.shown(&folder), LOCKED, "{name}");
        holding.kill();
        assert_eq!(both.shown(&folder), FREE, "{name}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), String::from_utf8(there.clone()).unwrap().replacen("old", "new", 1).as_bytes(), "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// Two READs of a file with two records.
const READS: &str = "READ F PERFORM TELL DISPLAY K READ F PERFORM TELL DISPLAY K";
/// What that displays, with OPEN and CLOSE, if another run has locked the first record, at which the position stays, the second one, or none.
const LOCKED: &str = "00\n9/068\n001\n9/068\n001\n00\n";
const SECOND_LOCKED: &str = "00\n00\n001\n9/068\n002\n00\n";
const FREE: &str = "00\n00\n001\n00\n002\n00\n";
/// With NODETECTLOCK: only the second READ looks at locks.
const SECOND: &str = "READ F PERFORM TELL DISPLAY K READ F WITH LOCK PERFORM TELL DISPLAY K";

/// What else frees the locks which another run finds: COMMIT (HRLHLHPDF808), ROLLBACK (HRLHLHPDFB06), CANCEL, which closes the file (HRLHLHPDF805), and the end of the run with the file
/// open; and what else locks: WITH LOCK ON MULTIPLE RECORDS keeps each record (HRLHLHPDF409), and with WRITELOCK a REWRITE locks (HRCDRHCDIR7C).
#[test]
fn what_locks_and_frees_records_for_another_run_hrlhlhpdf808_hrlhlhpdfb06_hrlhlhpdf805_hrlhlhpdf409_hrcdrhcdir7c() {
    let place = Place::new("frees");
    let there = made(&place, "SEQUENTIAL", "MF");
    const MANY: &str = "SEQUENTIAL LOCK MODE IS MANUAL WITH LOCK ON MULTIPLE RECORDS";
    let one = |frees: &str| opening("", AUTOMATIC_RECORDS, "I-O", &format!("READ F DISPLAY 'has' ACCEPT W {frees} DISPLAY 'free' ACCEPT W"));
    let sub = source("", AUTOMATIC_RECORDS, "OPEN I-O F PERFORM TELL READ F DISPLAY 'has' GOBACK").replace("PROGRAM-ID. T.", "PROGRAM-ID. SUB.");
    let cancels = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(2).\nPROCEDURE DIVISION.\n    CALL 'SUB' ACCEPT W CANCEL 'SUB' DISPLAY 'free' ACCEPT W STOP RUN.\n\
         END PROGRAM T.\n{}\nEND PROGRAM SUB.\n",
        sub.trim()
    );
    let several = "READ F WITH LOCK READ F WITH LOCK DISPLAY 'has' ACCEPT W UNLOCK F DISPLAY 'free' ACCEPT W";
    let writes = "READ F REWRITE R READ F REWRITE R DISPLAY 'has' ACCEPT W COMMIT DISPLAY 'free' ACCEPT W";
    // The last: what is found of the second record, while the first one is locked.
    let cases = [
        ("commit", one("COMMIT"), FREE),
        ("rollback", one("ROLLBACK"), FREE),
        ("cancel", cancels, FREE),
        ("several", opening("", MANY, "I-O", several), SECOND_LOCKED),
        ("writelock", opening("$SET WRITELOCK", MANY, "I-O", writes), SECOND_LOCKED),
        // Without anything between the end of the run is the next one.
        ("stop", opening("", AUTOMATIC_RECORDS, "I-O", "READ F DISPLAY 'has' ACCEPT W STOP RUN"), FREE),
    ];
    let all: Vec<_> = pairs().into_iter().flat_map(|pair| (0..cases.len()).map(move |i| (pair, i))).collect();
    parallel::each(&all, || (), |_, &((one, two), i)| {
        let (kind, first, of_second) = &cases[i];
        let name = format!("{kind}-{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let reads = Program::new(&name, &opening("", MANUAL_RECORDS, "I-O", READS), "MF", two);
        let second = Program::new(&name, &opening("$SET NODETECTLOCK", MANUAL_RECORDS, "I-O", SECOND), "MF", two);
        let mut holding = Program::new(&name, first, "MF", one).having(&folder);
        assert_eq!((reads.shown(&folder).as_str(), second.shown(&folder).as_str()), (LOCKED, *of_second), "{name}");
        if *kind == "stop" {
            assert_eq!(holding.end(), "", "{name}");
            assert_eq!(reads.shown(&folder), FREE, "{name}");
        } else {
            holding.go_on();
            holding.waits_for("free");
            assert_eq!(reads.shown(&folder), FREE, "{name}");
            holding.end();
        }
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// Two runs which each have the file open by two names, hard links, and read and replace its records, one by the first name and one by the second, never wait for each
/// other (HRLHLHPDFA07, HRLHLHPDFB07).
#[cfg(unix)]
#[test]
fn two_names_of_a_file_in_two_runs_hrlhlhpdfa07_hrlhlhpdfb07() {
    let place = Place::new("two-names");
    let there = b"001old".repeat(2000);
    let by = |procedure: &str| {
        with_g(&source("", MANUAL_RECORDS, procedure)).replace("SELECT G ASSIGN TO \"data\" ORGANIZATION RELATIVE ACCESS SEQUENTIAL", &format!("SELECT G ASSIGN TO \"link\" ORGANIZATION {MANUAL_RECORDS}"))
    };
    let first = by("OPEN I-O F G PERFORM TELL ACCEPT W PERFORM UNTIL S NOT = '00' READ F IF S = '00' REWRITE R END-IF END-PERFORM PERFORM TELL CLOSE F G PERFORM TELL");
    let second = by("OPEN I-O G F PERFORM TELL ACCEPT W PERFORM UNTIL S NOT = '00' READ G IF S = '00' REWRITE RG END-IF END-PERFORM PERFORM TELL CLOSE G F PERFORM TELL");
    parallel::each(&pairs(), || (), |_, &(one, two)| {
        let name = format!("{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        fs::hard_link(folder.join("data"), folder.join("link")).unwrap();
        let (first, second) = (Program::new(&name, &first, "MF", one), Program::new(&name, &second, "MF", two));
        let (mut a, mut b) = (first.holding(&folder), second.holding(&folder));
        a.go_on();
        b.go_on();
        assert_eq!((a.rest().as_str(), b.rest().as_str()), ("10\n00\n", "10\n00\n"), "{name}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{name}");
    });
}

/// What the guide tells of a run which something stops in the middle of a READ or REWRITE: others wait until it goes on or ends (HRLHLHPDFB03).
#[test]
fn a_run_which_stops_in_the_middle_keeps_others_waiting_hrlhlhpdfb03() {
    use cobaltite_runtime::run_records::RunRecords;
    let place = Place::new("stopped");
    let there = made(&place, "SEQUENTIAL", "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let mut waiting = Program::new("waits", &opening("", AUTOMATIC_RECORDS, "I-O", "ACCEPT W READ F PERFORM TELL"), "MF", way).holding(&folder);
        let (runs, turn) = RunRecords::join(&folder.join("data.cobaltite-records")).unwrap();
        waiting.go_on();
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(waiting.child.try_wait().unwrap().is_none(), "{way:?}: it did not wait");
        drop((turn, runs));
        assert_eq!(waiting.rest(), "00\n00\n", "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
}

/// READ WITH WAIT (HRLHLHPDFB03), and each READ with RETRYLOCK (HRCDRHCDIR5P, HRFLRHEXFH1T), waits for the lock of another run, and gives the record as that one left it.
#[test]
fn a_read_waits_for_another_run_hrlhlhpdfb03_hrcdrhcdir5p_hrflrhexfh1t() {
    let place = Place::new("waits");
    let there = made(&place, "SEQUENTIAL", "MF");
    let kinds = [("wait", "", MANUAL_RECORDS, "I-O", "WITH WAIT"), ("retry", "$SET RETRYLOCK", AUTOMATIC_RECORDS, "I-O", ""), ("input", "$SET RETRYLOCK", MANUAL_RECORDS, "INPUT", "")];
    let cases: Vec<_> = pairs().into_iter().flat_map(|pair| kinds.map(|kind| (pair, kind))).collect();
    parallel::each(&cases, || (), |_, &((one, two), (kind, head, organization, mode, phrase))| {
        let name = format!("{kind}-{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let holds = Program::new(&name, &opening("", AUTOMATIC_RECORDS, "I-O", "READ F DISPLAY 'has' ACCEPT W MOVE 'new' TO V REWRITE R PERFORM TELL"), "MF", one);
        let waits = Program::new(&name, &opening(head, organization, mode, &format!("ACCEPT W READ F {phrase} PERFORM TELL DISPLAY V")), "MF", two);
        let holding = holds.having(&folder);
        let mut waiting = waits.holding(&folder);
        waiting.go_on();
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(waiting.child.try_wait().unwrap().is_none(), "{name}: it did not wait");
        assert_eq!(holding.end(), "00\n00\n", "{name}");
        assert_eq!(waiting.rest(), "00\nnew\n00\n", "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// A run which reads the file for INPUT finds what another one has replaced since, also what was in its buffer, while that one is there and after it has gone
/// (HRLHLHPDFA07, HRLHLHPDFB07).
#[test]
fn a_reader_finds_what_another_run_replaces_hrlhlhpdfa07_hrlhlhpdfb07() {
    let place = Place::new("read-again");
    let there = made(&place, "SEQUENTIAL", "MF");
    let three = [&there[..], b"003old"].concat();
    parallel::each(&pairs(), || (), |_, &(one, two)| {
        let name = format!("{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&three));
        let reads = Program::new(&name, &opening("", MANUAL_RECORDS, "INPUT", "READ F DISPLAY 'has' ACCEPT W READ F DISPLAY R ACCEPT W READ F DISPLAY R"), "MF", one);
        let replaces = "READ F READ F MOVE 'two' TO V REWRITE R ACCEPT W READ F MOVE 'six' TO V REWRITE R";
        let replaces = Program::new(&name, &opening("", MANUAL_RECORDS, "I-O", replaces), "MF", two);
        let mut reading = reads.having(&folder);
        let writing = replaces.holding(&folder);
        // At its ACCEPT it has replaced the second record.
        let second = "002two".as_bytes();
        while fs::read(folder.join("data")).unwrap()[6..12] != *second {
            writing.limit.is_kept();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        reading.go_on();
        reading.waits_for("002two");
        assert_eq!(writing.end(), "00\n", "{name}");
        assert_eq!(reading.end(), "003six\n00\n", "{name}");
    });
}

/// Runs which read a file to its end, again and again, while others extend it: no reader finds a part of a record (HRLHLHPDFB03, HRLHLHPDF611). A record takes
/// more than half a page of the disk, so that many of them cross into the next one.
#[test]
fn a_reader_beside_runs_which_extend_finds_whole_records_hrlhlhpdfb03_hrlhlhpdf611() {
    let place = Place::new("whole");
    let long = |procedure: &str| source("", AUTOMATIC_RECORDS, procedure).replace("02 V PIC X(3)", "02 V PIC X(2994)");
    let writes = "ACCEPT W MOVE '001' TO K MOVE ALL 'v' TO V PERFORM 20 TIMES OPEN EXTEND F PERFORM 25 TIMES WRITE R IF S NOT = '00' PERFORM TELL END-IF END-PERFORM CLOSE F END-PERFORM DISPLAY 'done'";
    let reads = "ACCEPT W PERFORM 25 TIMES OPEN INPUT F PERFORM UNTIL S1 NOT = '0' READ F NOT AT END IF S NOT = '00' OR V NOT = ALL 'v' DISPLAY 'PART ' S END-IF END-READ END-PERFORM \
         IF S NOT = '10' PERFORM TELL END-IF CLOSE F END-PERFORM DISPLAY 'done'";
    let ways = ways();
    let made = |text: &str| ways.iter().map(|way| Program::new("whole", &long(text), "MF:LEVEL-19", *way)).collect::<Vec<_>>();
    let (writers, readers) = (made(writes), made(reads));
    let folder = place.data("data", Some(b""));
    let runs: Vec<(Way, Child)> = writers.iter().chain(&readers).map(|p| (p.way, p.started(&folder, "go"))).collect();
    for (way, run) in runs {
        let o = output_of(run);
        well(&format!("{way:?}"), &o);
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), "done", "{way:?}");
    }
    assert_eq!(fs::metadata(folder.join("data")).unwrap().len(), 2997 * 500 * writers.len() as u64);
}

/// What the pages leave open of locks (HRLHLHPDFB03, HRLHLHPDF611, HRLHLHPDFC0A) is asked in the run which reaches it, also where another run has the lock:
/// what SHARING alone locks (UFI033), whether a lock is there after a statement which failed (UFI035), and whether UNLOCK
/// frees what another SELECT of its run has locked (UFI036). `unguaranteed` has the record free. UFI034 is of WITH IGNORE LOCK, which is not for sequential files.
#[test]
fn unsettled_locks_of_another_run_ufi033_ufi035_ufi036_hrlhlhpdfb03() {
    let place = Place::new("unsettled");
    let there = made(&place, "SEQUENTIAL", "MF");
    let of_record = "not supported: READ of a record of the file F, as it is not known whether another run still has it locked";
    // As the guide quotes it.
    assert!(["", "zh/", "ja/"].map(guide).iter().all(|text| text.contains(&format!("| `{}` |", of_record.split_once(", ").unwrap().1))));
    let opens = "(data), which another run has open";
    const ALL_OTHER: &str = "SEQUENTIAL SHARING WITH ALL OTHER";
    let g = |text: String| text.replace("ORGANIZATION RELATIVE ACCESS SEQUENTIAL", &format!("ORGANIZATION {AUTOMATIC_RECORDS}"));
    // The point, the first run, the second one, what that displays before it is refused, the text, and what it displays with the point accepted.
    let first = |organization: &str, then: &str| opening("", organization, "I-O", &format!("{then} DISPLAY 'has' ACCEPT W"));
    let reads = |n: usize| opening("", AUTOMATIC_RECORDS, "I-O", &format!("{} PERFORM TELL", "READ F ".repeat(n)));
    let cases = [
        ("UFI033", first(ALL_OTHER, "CONTINUE"), reads(1), "", opens, "00\n00\n00\n"),
        ("UFI033", first(AUTOMATIC_RECORDS, "CONTINUE"), opening("", ALL_OTHER, "I-O", "READ F PERFORM TELL"), "", opens, "00\n00\n00\n"),
        ("UFI035", first(AUTOMATIC_RECORDS, "READ F READ F READ F"), reads(2), "00\n", of_record, "00\n00\n00\n"),
        ("UFI036", g(with_g(&first(AUTOMATIC_RECORDS, "OPEN I-O G READ F UNLOCK G"))), reads(1), "00\n", of_record, "00\n00\n00\n"),
    ];
    let all: Vec<_> = pairs().into_iter().flat_map(|pair| (0..cases.len()).map(move |i| (pair, i))).collect();
    parallel::each(&all, || (), |_, &((one, two), i)| {
        let (code, first, second, before, text, accepted) = &cases[i];
        let name = format!("{i}-{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let refused = Program::new(&name, second, "MF", two);
        let goes_on = Program::by(&name, second, "MF", two, &[&format!("{code}=unguaranteed")]);
        // It has read the record before the other run has it, and replaces it then.
        let is_of_record = *text == of_record;
        let reads = if *code == "UFI035" { "READ F READ F" } else { "READ F" };
        let rewrites = source("", MANUAL_RECORDS, &format!("OPEN I-O F {reads} PERFORM TELL ACCEPT W MOVE 'new' TO V REWRITE R PERFORM TELL CLOSE F PERFORM TELL"));
        let level = format!("{code}=unguaranteed");
        let made = |levels: &[&str]| is_of_record.then(|| Program::by(&name, &rewrites, "MF", two, levels));
        let (refused_rewrite, rewrites) = (made(&[]), made(&[&level]));
        let first = Program::new(&name, first, "MF", one);

        let refused_rewrite = refused_rewrite.map(|p| p.holding_with(&folder, Stdio::piped()));
        let rewrites = rewrites.map(|p| p.holding(&folder));
        let holding = first.having(&folder);
        let (ended, out, errors) = refused.ran(&folder);
        assert_eq!((ended, out.as_str()), (Some(3), *before), "{name}: {errors}");
        assert!(errors.contains(text) && errors.contains(code), "{name}: {errors}");
        assert_eq!(goes_on.shown(&folder), *accepted, "{name}");
        if let Some(run) = refused_rewrite {
            let (ended, out, errors) = run.refused();
            assert_eq!((ended, out.as_str()), (Some(3), ""), "{name}: {errors}");
            assert!(errors.contains(&of_record.replace("READ", "REWRITE")) && errors.contains(code), "{name}: {errors}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{name}");
        }
        if let Some(run) = rewrites {
            assert_eq!(run.end(), "00\n00\n", "{name}");
            assert_ne!(fs::read(folder.join("data")).unwrap(), there, "{name}");
        }
        holding.end();
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// T, which has this procedure and calls SUB, with F as an EXTERNAL file whose programs differ in what they lock.
fn external(procedure: &str) -> String {
    let own = source("", AUTOMATIC_RECORDS, procedure).replace("FD F.", "FD F IS EXTERNAL.");
    let other = source("", MANUAL_RECORDS, "CONTINUE").replace("FD F.", "FD F IS EXTERNAL.").replace("PROGRAM-ID. T.", "PROGRAM-ID. SUB.").replace("STOP RUN", "GOBACK");
    format!("{}\nEND PROGRAM T.\n{}\nEND PROGRAM SUB.\n", own.trim(), other.trim())
}

/// Where a program which differs comes to an open EXTERNAL file, and other runs cannot be told of it, the run is refused (HRLHLHPDF409, HRLHLHPDF209).
#[test]
fn programs_which_differ_and_cannot_be_told_hrlhlhpdf409_hrlhlhpdf209() {
    use cobaltite_runtime::run_records::{Area, RunRecords};
    let place = Place::new("not-told");
    let there = made(&place, "SEQUENTIAL", "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let program = Program::new("differs", &external("OPEN I-O F PERFORM TELL CALL 'SUB' PERFORM TELL"), "MF:VC-2.3-U2", way);
        let (runs, turn) = RunRecords::join(&folder.join("data.cobaltite-records")).unwrap();
        assert!(runs.fill(Area::Differs).unwrap());
        drop(turn);
        let (code, out, errors) = program.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), "00\n"), "{way:?}: {errors}");
        assert!(errors.contains("not supported: the file F (") && errors.contains("data) is open I-O, and whether another run has it open cannot be found at ") && errors.contains("no lock is free"), "{way:?}: {errors}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
    });
}

/// Changes which a later version of Cobaltite keeps beside the data are not lost: no OPEN of any kind, in any dialect, opens the file, and both stay as they are (HRLHLHPDFA07).
#[test]
fn a_file_with_changes_of_a_later_version_is_not_opened_hrlhlhpdfa07() {
    // As the guide quotes it.
    const LATER: &str = "is of a later version of Cobaltite and can have changes which are not in the file yet";
    assert!(["", "zh/", "ja/"].map(guide).iter().all(|text| text.contains(&format!("`{LATER}`"))));
    let place = Place::new("later");
    let cases = [
        ("MF", RELATIVE, "I-O"),
        ("MF", "SEQUENTIAL LOCK MODE IS AUTOMATIC", "INPUT"),
        ("MF", "SEQUENTIAL", "OUTPUT"),
        ("GC", INDEXED, "I-O"),
        ("GC", "SEQUENTIAL", "EXTEND"),
    ];
    let all: Vec<_> = ways().into_iter().flat_map(|way| cases.map(|case| (way, case))).collect();
    let data: Vec<Vec<u8>> = cases.iter().map(|(dialect, organization, _)| made(&place, organization, dialect)).collect();
    parallel::each(&all, || (), |_, &(way, case)| {
        let (dialect, organization, mode) = case;
        let there = &data[cases.iter().position(|c| *c == case).unwrap()];
        let folder = place.data(&format!("data-{way:?}-{dialect}-{}-{mode}", &organization[..3]), Some(there));
        let beside = folder.join("data.cobaltite-records");
        let later = b"cobrec2\n12345678changes";
        fs::write(&beside, later).unwrap();
        let (code, out, errors) = Program::new("later", &opening("", organization, mode, "CONTINUE"), dialect, way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?} {case:?}: {errors}");
        let text = format!("not supported: OPEN {mode} of the file F (data): ");
        assert!(errors.contains(&text) && errors.contains(&format!("data.cobaltite-records {LATER}")), "{way:?} {case:?}: {errors}");
        assert_eq!((&fs::read(folder.join("data")).unwrap(), fs::read(&beside).unwrap().as_slice()), (there, &later[..]), "{way:?} {case:?}");
        assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{way:?} {case:?}");
        // The same for INPUT where an OPTIONAL file itself is not there.
        fs::remove_file(folder.join("data")).unwrap();
        let (code, out, errors) = Program::new("later", &optional(&opening("", organization, "INPUT", "CONTINUE")), dialect, way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?} {case:?}: {errors}");
        assert!(errors.contains("not supported: OPEN INPUT of the file F (data): ") && errors.contains(LATER), "{way:?} {case:?}: {errors}");
        assert_eq!(names(&folder), ["data.cobaltite-records"], "{way:?} {case:?}");
    });
}

/// Two runs which could have the file open with locks for records are refused at the OPEN where these cannot be done: where the two describe the records in
/// another way (HRLHLHPDFA07), for SORT USING, and where the programs which have an EXTERNAL file differ in what they lock (HRLHLHPDF409, HRLHLHPDF209), also at the CALL of
/// the one which differs.
#[test]
fn records_which_two_runs_cannot_share_hrlhlhpdfa07_hrlhlhpdf409_hrlhlhpdf209() {
    let place = Place::new("not-shared");
    let there = made(&place, "SEQUENTIAL", "MF");
    let holds = opening("", AUTOMATIC_RECORDS, "I-O", "READ F ACCEPT W");
    let longer = opening("", AUTOMATIC_RECORDS, "I-O", "CONTINUE").replace("02 V PIC X(3)", "02 V PIC X(9)");
    let sorts = source("", AUTOMATIC_RECORDS, "SORT O ON ASCENDING KEY O-VALUE USING F GIVING G DISPLAY 'SORTED'")
        .replace("DATA DIVISION.", "    SELECT O ASSIGN TO \"work\".\n    SELECT G ASSIGN TO \"sorted\".\nDATA DIVISION.")
        .replace("WORKING-STORAGE", "SD O.\n01 RO.\n 02 O-KEY PIC X(3).\n 02 O-VALUE PIC X(3).\nFD G.\n01 RG PIC X(6).\nWORKING-STORAGE");
    let differ = "is not the same in the programs which have the EXTERNAL file";
    let without_clause = external("CALL 'SUB' OPEN I-O F PERFORM TELL").replace(MANUAL_RECORDS, "SEQUENTIAL");
    let cases = [
        (&holds, longer, "", "do not describe its records in the same way, in the ORGANIZATION"),
        (&holds, sorts, "", "both may have it open (HRCDRHCDIR1F"),
        (&holds, external("CALL 'SUB' OPEN I-O F PERFORM TELL"), "", differ),
        (&holds, external("OPEN I-O F PERFORM TELL CALL 'SUB' PERFORM TELL"), "00\n", ", and another run has it open: "),
        // SUB without a clause shares F with no other run, T with all: the file is not there for both.
        (&holds, without_clause, "", "LOCK MODE or SHARING clause is not the same in the programs which have the EXTERNAL file F, and no page tells which program counts"),
        (&external("CALL 'SUB' OPEN I-O F PERFORM TELL ACCEPT W CLOSE F"), holds.clone(), "", differ),
        (&external("OPEN I-O F CALL 'SUB' PERFORM TELL ACCEPT W CLOSE F"), holds.clone(), "", differ),
    ];
    let all: Vec<_> = pairs().into_iter().flat_map(|pair| (0..cases.len()).map(move |i| (pair, i))).collect();
    parallel::each(&all, || (), |_, &((one, two), i)| {
        let (first, second, before, text) = &cases[i];
        let name = format!("{i}-{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let second = Program::new(&name, second, "MF:VC-2.3-U2", two);
        let holding = Program::new(&name, first, "MF:VC-2.3-U2", one).holding(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), *before), "{name}: {errors}");
        assert!(errors.contains(text), "{name}: {errors}");
        holding.end();
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// Where the runs cannot tell each other their locks for records, one with I-O goes on alone, and is refused beside another one; those for INPUT and EXTEND go on together. Each
/// warns of it, and a run which does not share the file has 9/065 (HRLHLHPDFA07).
#[test]
fn without_locks_for_records_the_run_goes_on_and_warns_hrlhlhpdfa07() {
    let place = Place::new("no-records");
    let there = made(&place, "SEQUENTIAL", "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        fs::write(folder.join("data.cobaltite-records"), "text").unwrap();
        let program = |organization: &str, mode: &str, then: &str| Program::new("alone", &opening("", organization, mode, then), "MF", way);
        let [alone, reads, extends] = ["I-O", "INPUT", "EXTEND"].map(|mode| program(AUTOMATIC_RECORDS, mode, "ACCEPT W"));
        let others = ["INPUT", "EXTEND"].map(|mode| program(AUTOMATIC_RECORDS, mode, "CONTINUE"));
        let plain = program("SEQUENTIAL", "I-O", "CONTINUE");
        let warned = |errors: &str, start: &str| {
            let told = errors.lines().filter(|l| l.starts_with(&format!("warning: {start}")) && l.contains(": no locks for records can be had at ") && l.contains("data.cobaltite-records: ")).count();
            assert_eq!((told, errors.lines().filter(|l| l.starts_with("warning: ")).count()), (1, 1), "{way:?}: {errors}");
        };
        const ALONE: &str = "no other run can have the file F (data) open until it is closed";
        const TOGETHER: &str = "the file F (data) is open without the locks between runs";
        for text in ["", "zh/", "ja/"].map(guide) {
            assert!(text.contains(&format!("`warning: {ALONE}: no locks for records can be had at ...`")) && text.contains(&format!("`warning: {TOGETHER}`")));
            assert!(text.contains("`and no locks for records can be had at`"));
        }
        for (first, start, goes) in [(&alone, ALONE, false), (&reads, TOGETHER, true), (&extends, TOGETHER, true)] {
            let holding = first.holding_with(&folder, Stdio::piped());
            let (code, out, errors) = alone.ran(&folder);
            assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?} after {start}: {errors}");
            assert!(errors.contains("not supported: OPEN I-O of the file F (data), which another run has open"), "{way:?}: {errors}");
            assert_eq!(errors.contains(", and no locks for records can be had at "), goes, "{way:?}: {errors}");
            for other in &others {
                let (code, out, errors) = other.ran(&folder);
                assert_eq!((code, out.as_str()), if goes { (Some(0), "00\n00\n") } else { (Some(3), "") }, "{way:?} after {start}: {errors}");
                if goes {
                    warned(&errors, TOGETHER);
                }
            }
            assert_eq!(plain.shown(&folder), "9/065\n", "{way:?} after {start}");
            let (code, out, errors) = holding.refused();
            assert_eq!((code, out.as_str()), (Some(0), "00\n"), "{way:?}: {errors}");
            warned(&errors, start);
        }
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
        assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{way:?}");
    });
}

/// LOCK MODE is documentary for a line sequential file (HRLHLHPDF209), which RM makes of a sequential one (HRCDRHCDIR5R): AUTOLOCK lets two runs have it open for
/// EXTEND and for I-O together, as its records are never locked (HRLHLHPDF611, HRCDRHCDIR1F), also with LOCK MODE IS EXCLUSIVE, and without AUTOLOCK the second
/// one has 9/065, also with LOCK MODE IS AUTOMATIC (HRLHLHPDFA07).
#[test]
fn lock_mode_of_lines_is_documentary_hrlhlhpdf209_hrcdrhcdir5r_hrlhlhpdf611_hrcdrhcdir1f() {
    let place = Place::new("lines");
    let cases = [
        ("exclusive", "$SET AUTOLOCK", "LINE SEQUENTIAL LOCK MODE IS EXCLUSIVE", "EXTEND", "00\n00\n"),
        ("both", "$SET AUTOLOCK", "LINE SEQUENTIAL", "I-O", "00\n00\n"),
        ("automatic", "", "LINE SEQUENTIAL LOCK MODE IS AUTOMATIC", "EXTEND", "9/065\n"),
        ("plain", "", "LINE SEQUENTIAL", "EXTEND", "9/065\n"),
        ("rm", RM_ON_CONSOLE, "SEQUENTIAL LOCK MODE IS AUTOMATIC", "EXTEND", "9/065\n"),
    ];
    parallel::each(&ways(), || (), |_, &way| {
        for (name, head, organization, mode, shown) in cases {
            let folder = place.data(&format!("data-{name}-{way:?}"), Some(b""));
            let program = |what: &str, then: &str| Program::new(&format!("{what}-{name}"), &optional(&opening(head, organization, mode, then)), "MF:LEVEL-19", way);
            let (first, second) = (program("first", "ACCEPT W"), program("second", "CONTINUE"));
            let holding = first.holding(&folder);
            assert_eq!(second.shown(&folder), shown, "{name}: {way:?}");
            assert_eq!(holding.end(), "00\n", "{name}: {way:?}");
            assert_eq!(names(&folder), ["data"], "{name}: {way:?}");
        }
    });
}

/// Many runs which extend one file at the same time, which the first of them makes: "Records that are appended to the file are in unspecified order" (HRLHLHPDFB03),
/// and each is there once and whole, in a file of records of one length, in one with the length of each and a header, of which there is one, and in one of lines.
#[test]
fn many_runs_extend_one_sequential_file_hrlhlhpdfb03_hrlhlhpdf611_hrcdrhcdir1f() {
    let place = Place::new("many-extend");
    let ways = ways();
    let kinds = [("fixed", "", "SEQUENTIAL LOCK MODE IS AUTOMATIC"), ("varying", "", "SEQUENTIAL LOCK MODE IS AUTOMATIC"), ("lines", "$SET AUTOLOCK", "LINE SEQUENTIAL")];
    parallel::each(&kinds, || (), |_, (name, head, organization)| {
        let described = |source: String| if *name == "varying" { optional(&source).replace("FD F.", "FD F RECORDING MODE IS V.") } else { optional(&source) };
        let writes = "ACCEPT W OPEN EXTEND F IF S1 NOT = '0' PERFORM TELL END-IF PERFORM VARYING N FROM 1 BY 1 UNTIL N > 200 MOVE W TO K MOVE N TO V WRITE R IF S NOT = '00' PERFORM TELL END-IF END-PERFORM \
             CLOSE F PERFORM TELL";
        let writes = described(source(head, organization, writes));
        let programs: Vec<Program> = ways.iter().map(|way| Program::new(&format!("writes-{name}"), &writes, "MF:LEVEL-19", *way)).collect();
        let reads = "OPEN INPUT F PERFORM UNTIL S1 NOT = '0' READ F NOT AT END DISPLAY R END-READ END-PERFORM PERFORM TELL CLOSE F";
        let list = Program::new(&format!("list-{name}"), &described(source(head, organization, reads)), "MF:LEVEL-19", Way::Run);
        for round in 0..3 {
            let folder = place.data(&format!("data-{name}-{round}"), None);
            let runs: Vec<(Way, Child)> = (0..9).map(|i| (i, &programs[i % programs.len()])).map(|(i, p)| (p.way, p.started(&folder, &format!("{:02}", i + 1)))).collect();
            for (way, run) in runs {
                let o = output_of(run);
                well(&format!("{name}: {way:?}"), &o);
                assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), "00", "{name}: {way:?}");
            }
            let shown = list.shown(&folder);
            let mut records: Vec<&str> = shown.lines().collect();
            assert_eq!(records.pop(), Some("10"), "{name}, round {round}");
            records.sort();
            let all: Vec<String> = (1..=9).flat_map(|run| (1..=200).map(move |n| format!("{run:02} {n:03}"))).collect();
            assert_eq!(records, all, "{name}, round {round}");
            // If the last two which extend the file let go of it at the same moment, their empty mark stays until the next run which extends it.
            let mut there = names(&folder);
            there.retain(|n| n != "data.cobaltite-writes");
            assert_eq!(there, ["data"], "{name}, round {round}");
        }
    });
}

/// A run which waits to make the file finds it made by another one: it has the status 00 and not 05, and writes no second header (HRLHLHPDFB03, HRLHLHPDFA07).
#[test]
fn a_file_which_another_run_made_meanwhile_hrlhlhpdfb03_hrlhlhpdfa07() {
    use cobaltite_runtime::run_lock::{take, Taken, TRIES};
    let place = Place::new("made-meanwhile");
    let organization = "SEQUENTIAL LOCK MODE IS AUTOMATIC";
    let described = |procedure: &str| optional(&source("", organization, procedure)).replace("FD F.", "FD F RECORDING MODE IS V.");
    let one = described("OPEN EXTEND F PERFORM TELL MOVE '001one' TO R WRITE R CLOSE F");
    let two = described("DISPLAY 'AT' ACCEPT W OPEN EXTEND F PERFORM TELL MOVE '002two' TO R WRITE R CLOSE F PERFORM TELL");
    let list = described("OPEN INPUT F PERFORM UNTIL S1 NOT = '0' READ F NOT AT END DISPLAY R END-READ END-PERFORM PERFORM TELL CLOSE F");
    parallel::each(&ways(), || (), |_, &way| {
        let [one, two, list] = [("one", &one), ("two", &two), ("list", &list)].map(|(name, text)| Program::new(name, text, "MF:LEVEL-19", way));
        let made = place.data(&format!("made-{way:?}"), None);
        assert_eq!(one.shown(&made), "05\n", "{way:?}");
        let folder = place.data(&format!("data-{way:?}"), None);
        let Ok(Taken::Lock(gate)) = take(&folder.join("data.cobaltite-gate"), true, TRIES) else { panic!("{way:?}: no gate") };
        let mut child = two.command(&folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        out.read_line(&mut line).unwrap();
        child.stdin.take().unwrap().write_all(b"go\n").unwrap();
        // It waits now, or is about to; either way the file is there before it can make one. It is made at once, with its header.
        std::thread::sleep(std::time::Duration::from_millis(200));
        fs::copy(made.join("data"), folder.join("new")).unwrap();
        fs::rename(folder.join("new"), folder.join("data")).unwrap();
        drop(gate);
        let mut rest = String::new();
        out.read_to_string(&mut rest).unwrap();
        well(&format!("{way:?}"), &child.wait_with_output().unwrap());
        assert_eq!((line.trim_end(), rest.replace("\r\n", "\n").as_str()), ("AT", "00\n00\n"), "{way:?}");
        assert_eq!(list.shown(&folder), "001one\n002two\n10\n", "{way:?}");
    });
}

/// Where no lock can be had, a run which writes a sequential file without a clause goes on, and warns of it once, as it does with the other files: another run
/// would have 9/065 (HRLHLHPDFA07).
#[test]
fn without_a_lock_a_sequential_file_warns_hrlhlhpdfa07() {
    let place = Place::new("no-lock-sequential");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        fs::write(folder.join(LOCK), "text").unwrap();
        let twice = optional(&source("", "SEQUENTIAL", "MOVE '001new' TO R PERFORM 2 TIMES OPEN EXTEND F WRITE R PERFORM TELL CLOSE F PERFORM TELL END-PERFORM"));
        let (code, out, errors) = Program::new("twice", &twice, "MF", way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n00\n"), "{way:?}: {errors}");
        warned(&errors, 1, &format!("{way:?}"));
        assert_eq!(fs::read(folder.join("data")).unwrap(), b"001new001new", "{way:?}");
        assert_eq!(names(&folder), ["data", LOCK], "{way:?}");
    });
}

/// The lock of a run which was killed is free at once. The empty file which it leaves goes with the next run.
#[test]
fn a_killed_run_keeps_nobody_out_bkfhfhshafs002() {
    let place = Place::new("killed");
    let there = made(&place, INDEXED, "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let first = Program::new("first", &opening("", INDEXED, "I-O", &format!("{} ACCEPT W", changing(1, "one"))), "MF", way);
        first.holding(&folder).kill();
        assert_eq!(names(&folder), ["data", LOCK], "{way:?}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
        let second = Program::new("second", &opening("", INDEXED, "I-O", &changing(2, "two")), "MF", way);
        assert_eq!(second.shown(&folder), "00\n00\n00\n00\n", "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
}

/// Two files of one run which are open INPUT on one path keep the file together: when one of them is closed, a run which would write is
/// still kept away (BKFHFHSHAFS012), and with AUTOLOCK in both runs opens with locks for records, as before that CLOSE (HRCDRHCDIR1F).
#[test]
fn a_file_of_two_closed_keeps_the_lock_bkfhfhshafs012_hrcdrhcdir1f() {
    let place = Place::new("both-files");
    let there = made(&place, RELATIVE, "MF");
    let ways = ways();
    parallel::each(&ways, || (), |_, way| {
        for (name, head) in [("plain", ""), ("autolock", "$SET AUTOLOCK")] {
            let folder = place.data(&format!("data-{name}-{way:?}"), Some(&there));
            let first = with_g(&source(head, RELATIVE_IN_ORDER, "OPEN INPUT F IF S1 = '0' OPEN INPUT G END-IF IF S1 = '0' CLOSE F END-IF PERFORM TELL ACCEPT W CLOSE G PERFORM TELL"));
            let second = |mode: &str, other: Way| Program::new(&format!("second-{name}-{mode}-{way:?}"), &opening(head, RELATIVE_IN_ORDER, mode, "CONTINUE"), "MF", other);
            let seconds: Vec<_> = ways.iter().map(|other| (other, second("I-O", *other), second("INPUT", *other))).collect();
            let holding = Program::new(&format!("first-{name}"), &first, "MF", *way).holding(&folder);
            // Each way beside this one.
            for (other, updates, reads) in &seconds {
                let what = format!("{name}: {other:?} beside {way:?}");
                let expected = if head.is_empty() { "9/065\n" } else { "00\n00\n" };
                assert_eq!(updates.shown(&folder), expected, "{what}");
                assert_eq!(reads.shown(&folder), "00\n00\n", "{what}");
            }
            assert_eq!(holding.end(), "00\n", "{name}: {way:?}");
            assert_eq!(names(&folder), ["data"], "{name}: {way:?}");
        }
    });
}

/// Three files of one run which are open INPUT on one indexed file, two described alike and one without the alternate key: each goes on from its own
/// position by its own key, and is not disturbed when another one is closed (HRLHLHCPRO01U019, HRLHLHPDFA07). The file does not tell its keys: with the
/// record of them the third one has 39 (KEYCHECK, HRCDRHCDIR3Z).
#[test]
fn readers_of_one_indexed_file_hrlhlhcpro01u019() {
    let place = Place::new("readers");
    let there = OLD_FILE;
    let alternate = format!("{INDEXED} ALTERNATE RECORD KEY V WITH DUPLICATES");
    let steps = "OPEN INPUT F PERFORM TELL OPEN INPUT G PERFORM TELL OPEN INPUT H PERFORM TELL \
         MOVE 'old' TO VG READ G KEY IS VG PERFORM TELL DISPLAY RG \
         READ F NEXT PERFORM TELL DISPLAY R READ G NEXT PERFORM TELL DISPLAY RG READ H NEXT PERFORM TELL DISPLAY RH \
         CLOSE G READ F NEXT PERFORM TELL DISPLAY R MOVE '001' TO KH READ H PERFORM TELL DISPLAY RH \
         OPEN INPUT G READ G NEXT PERFORM TELL DISPLAY RG READ F NEXT PERFORM TELL CLOSE F G H PERFORM TELL";
    let select = |name: &str, organization: &str| format!("    SELECT {name} ASSIGN TO \"data\" ORGANIZATION {organization} FILE STATUS S.\n");
    let g = select("G", "INDEXED ACCESS DYNAMIC RECORD KEY KG ALTERNATE RECORD KEY VG WITH DUPLICATES");
    let h = select("H", "INDEXED ACCESS DYNAMIC RECORD KEY KH");
    let text = source("", &alternate, steps)
        .replace("DATA DIVISION.", &format!("{g}{h}DATA DIVISION."))
        .replace("WORKING-STORAGE", "FD G.\n01 RG.\n 02 KG PIC X(3).\n 02 VG PIC X(3).\nFD H.\n01 RH.\n 02 KH PIC X(3).\n 02 VH PIC X(3).\nWORKING-STORAGE");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(there));
        let expected = "00\n00\n00\n02\n001old\n00\n001old\n00\n002old\n00\n001old\n00\n002old\n00\n001old\n00\n001old\n10\n00\n";
        assert_eq!(Program::new("readers", &text, "MF", way).shown(&folder), expected, "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
    });
}

/// The file on the disk is another one when a run which reads it opens it again for INPUT: the second description finds what is there now, and the
/// first one goes on in what it opened. Nobody who puts a file there by other means is kept out by a lock (HRLHLHCPRO01U019 tells only of
/// file connectors).
#[test]
fn a_file_replaced_between_two_readers_hrlhlhcpro01u019() {
    let place = Place::new("replaced");
    let there = made(&place, INDEXED, "MF");
    let folder = place.data("other", Some(&there));
    assert_eq!(Program::new("change", &opening("", INDEXED, "I-O", &changing(1, "new")), "MF", Way::Run).shown(&folder), "00\n00\n00\n00\n");
    let other = fs::read(folder.join("data")).unwrap();
    assert!(other != there);
    let steps = "OPEN INPUT F PERFORM TELL ACCEPT W OPEN INPUT G PERFORM TELL READ G NEXT PERFORM TELL DISPLAY RG \
         READ F NEXT PERFORM TELL DISPLAY R CLOSE F G PERFORM TELL";
    let text = source("", INDEXED, steps)
        .replace("DATA DIVISION.", "    SELECT G ASSIGN TO \"data\" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY KG FILE STATUS S.\nDATA DIVISION.")
        .replace("WORKING-STORAGE", "FD G.\n01 RG.\n 02 KG PIC X(3).\n 02 VG PIC X(3).\nWORKING-STORAGE");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let holding = Program::new("reads", &text, "MF", way).holding(&folder);
        fs::write(folder.join("put"), &other).unwrap();
        fs::rename(folder.join("put"), folder.join("data")).unwrap();
        assert_eq!(holding.end(), "00\n00\n001new\n00\n001old\n00\n", "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), other, "{way:?}");
    });
}

/// UFI024 with `unguaranteed`: a run with the file open INPUT opens it I-O too. Then it has it alone, also after CLOSE of the first
/// one, and it cannot while another run reads (6.2.2 of fhmusr of Object COBOL 4.1).
#[test]
fn a_reader_which_writes_too_has_the_file_alone_ufi024_fhmusr_6_2_2() {
    let place = Place::new("stronger");
    let there = made(&place, RELATIVE, "MF:OC-4.1");
    let ways = ways();
    parallel::each(&ways, || (), |_, way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let first = with_g(&source("", RELATIVE_IN_ORDER, "OPEN INPUT F IF S1 = '0' OPEN I-O G END-IF IF S1 = '0' CLOSE F END-IF PERFORM TELL IF S1 = '0' ACCEPT W CLOSE G PERFORM TELL END-IF"));
        let first = Program::by("first", &first, "MF:OC-4.1", *way, &["UFI024=unguaranteed"]);
        for other in &ways {
            let what = format!("{other:?} beside {way:?}");
            let program = |mode: &str, then: &str| Program::new(&format!("{mode}-{way:?}-{}", &then[..1]), &opening("", RELATIVE_IN_ORDER, mode, then), "MF:OC-4.1", *other);
            let (reads, updates, reading) = (program("INPUT", "CONTINUE"), program("I-O", "CONTINUE"), program("INPUT", "ACCEPT W"));
            let holding = first.holding(&folder);
            assert_eq!(reads.shown(&folder), "9/065\n", "{what}");
            assert_eq!(updates.shown(&folder), "9/065\n", "{what}");
            assert_eq!(holding.end(), "00\n", "{what}");
            let holding = reading.holding(&folder);
            assert_eq!(first.shown(&folder), "9/065\n", "{what}");
            assert_eq!(reads.shown(&folder), "00\n00\n", "{what}");
            assert_eq!(holding.end(), "00\n", "{what}");
        }
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
}

/// Runs which start at the same time and each add a record to a file which the first of them makes (OPTIONAL): whoever finds 9/065 tries
/// again, and in the end all records are there, so nobody empties what another run has just made (BKFHFHSHAFS002, BKFHFHSHAFS012).
#[test]
fn many_runs_at_once_lose_nothing_bkfhfhshafs002() {
    let place = Place::new("at-once");
    let adds = source("", RELATIVE, "ACCEPT W MOVE W TO N PERFORM WITH TEST AFTER UNTIL S1 NOT = '9' OPEN I-O F END-PERFORM MOVE N TO K MOVE 'new' TO V WRITE R PERFORM TELL CLOSE F PERFORM TELL")
        .replace("SELECT F", "SELECT OPTIONAL F");
    let ways = ways();
    let programs = parallel::each(&ways, || (), |_, way| Program::new("adds", &adds, "MF", *way));
    // On a machine with few processors the runs take turns, and one round takes long.
    let rounds = if parallel::jobs() < 8 { 3 } else { 10 };
    for round in 0..rounds {
        let folder = place.data(&format!("data-{round}"), None);
        let runs: Vec<(Way, Child)> = (0..9).map(|i| &programs[i % programs.len()]).enumerate().map(|(i, p)| (p.way, p.started(&folder, &format!("{:02}", i + 1)))).collect();
        for (way, run) in runs {
            let o = output_of(run);
            well(&format!("{way:?}"), &o);
            assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), "00\n00\n", "{way:?}");
            warned(&String::from_utf8_lossy(&o.stderr), 0, &format!("{way:?}"));
        }
        let bytes = fs::read(folder.join("data")).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        for i in 1..=9 {
            assert!(text.contains(&format!("{i:03}new")), "round {round}: the record {i} is lost");
        }
    }
}

/// Windows does not put the new file in the place of one which something else has open, as another run which looks at it before it finds the lock
/// (BKFHFHSHAFS002), or a scanner. CLOSE tries again until it is closed. If it stays open, CLOSE has the status 30, and the file is as it was.
#[cfg(windows)]
#[test]
fn close_while_something_has_the_file_open_bkfhfhshafs002() {
    use std::os::windows::fs::OpenOptionsExt;
    use std::time::{Duration, Instant};
    let place = Place::new("in-use");
    let there = made(&place, RELATIVE, "MF");
    let cases: Vec<(Way, bool)> = ways().iter().flat_map(|way| [(*way, false), (*way, true)]).collect();
    parallel::each(&cases, || (), |_, (way, stays)| {
        let steps = format!("OPEN I-O F PERFORM TELL {} ACCEPT W CLOSE F PERFORM TELL ACCEPT W", changing(1, "one"));
        let program = Program::new("in-use", &source("", RELATIVE, &steps), "MF", *way);
        for tried in 1.. {
            let what = format!("{way:?}, stays: {stays}, {tried}");
            let folder = place.data(&format!("data-{way:?}-{stays}-{tried}"), Some(&there));
            let told = place.0.join(format!("told-{way:?}-{stays}-{tried}"));
            let mut holding = program.holding_with(&folder, fs::File::create(&told).unwrap().into());
            // FILE_SHARE_READ and FILE_SHARE_WRITE without FILE_SHARE_DELETE, so that nobody can replace it, in whatever way.
            let looks = fs::OpenOptions::new().read(true).share_mode(3).open(folder.join("data")).unwrap();
            let start = Instant::now();
            holding.go_on();
            if *stays {
                assert_eq!(holding.end(), "00\n00\n30\n", "{what}");
                drop(looks);
                assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");
                assert_eq!(names(&folder), ["data"], "{what}");
                assert_eq!(unsaved(&fs::read_to_string(&told).unwrap()), 1, "{what}");
                break;
            }
            // The new file is there when CLOSE is about to put it in its place.
            let mut is_seen = false;
            while !is_seen && start.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(5));
                is_seen = names(&folder).iter().any(|name| name.ends_with(".new"));
            }
            std::thread::sleep(Duration::from_millis(100));
            drop(looks);
            // CLOSE began after `start` and tries for 5 seconds. Where the machine was too busy to close the file before that, it is done again.
            let is_in_time = is_seen && start.elapsed() < Duration::from_secs(5);
            let shown = holding.end();
            if is_in_time {
                assert_eq!(shown, "00\n00\n00\n", "{what}");
                assert!(String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).contains("001one"), "{what}");
                assert_eq!(names(&folder), ["data"], "{what}");
                assert_eq!(unsaved(&fs::read_to_string(&told).unwrap()), 0, "{what}");
                break;
            }
            assert!(tried < 20, "{what}: the machine is too busy, or CLOSE makes no new file: {shown}");
        }
    });
}

/// Runs with AUTOLOCK which come at the same time while one without it has the file all have 9/065: that they find each other does not
/// count (HRLHLHPDFA07).
#[test]
fn many_with_autolock_at_once_hrlhlhpdfa07_hrcdrhcdir1f() {
    let place = Place::new("autolock-at-once");
    let folder = place.data("data", Some(&made(&place, RELATIVE, "MF")));
    let ways = ways();
    let programs = parallel::each(&ways, || (), |_, way| Program::new("second", &opening("$SET AUTOLOCK", RELATIVE, "I-O", "CONTINUE"), "MF", *way));
    let holding = Program::new("first", &opening("", RELATIVE, "I-O", "ACCEPT W"), "MF", Way::Run).holding(&folder);
    for _ in 0..3 {
        let runs: Vec<(Way, Child)> = (0..9).map(|i| &programs[i % programs.len()]).map(|p| (p.way, p.started(&folder, ""))).collect();
        for (way, run) in runs {
            let o = output_of(run);
            well(&format!("{way:?}"), &o);
            assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), "9/065", "{way:?}");
        }
    }
    assert_eq!(holding.end(), "00\n");
}

/// Two runs which name one file in different ways find each other, and CLOSE writes the file and not the link to it, which stays one:
/// the conflict "can exist regardless of the location of the file connector" (HRLHLHCPRO01U019).
#[cfg(unix)]
#[test]
fn one_file_by_other_names_hrlhlhcpro01u019() {
    let place = Place::new("names");
    let there = made(&place, INDEXED, "MF");
    let ways = ways();
    let named = |name: &str, text: String| text.replace("\"data\"", &format!("\"{name}\""));
    let list = opening("", INDEXED, "INPUT", "PERFORM 2 TIMES READ F NEXT AT END DISPLAY 'END' END-READ DISPLAY R END-PERFORM");
    let list = Program::new("list", &list, "MF", Way::Run);
    parallel::each(&ways, || (), |_, way| {
        let first = Program::new("first", &opening("", INDEXED, "I-O", &format!("ACCEPT W {}", changing(1, "one"))), "MF", *way);
        for other in &ways {
            for (i, name) in ["link", "sub/link", "sub/../data"].into_iter().enumerate() {
                let what = format!("{name}: {other:?} beside {way:?}");
                let folder = place.data(&format!("data-{way:?}-{other:?}-{i}"), Some(&there));
                fs::create_dir(folder.join("sub")).unwrap();
                std::os::unix::fs::symlink("data", folder.join("link")).unwrap();
                std::os::unix::fs::symlink("../link", folder.join("sub/link")).unwrap();
                let second = Program::new(&format!("second-{i}-{way:?}"), &named(name, opening("", INDEXED, "I-O", &changing(2, "two"))), "MF", *other);
                let holding = first.holding(&folder);
                assert_eq!(second.shown(&folder), "9/065\n", "{what}");
                assert_eq!(holding.end(), "00\n00\n00\n", "{what}");
                assert_eq!(second.shown(&folder), "00\n00\n00\n00\n", "{what}");
                assert_eq!(list.shown(&folder), "00\n001one\n002two\n00\n", "{what}");
                assert!(folder.join("link").is_symlink() && folder.join("sub/link").is_symlink(), "{what}");
                assert_eq!(names(&folder), ["data", "link", "sub"], "{what}");
                assert_eq!(names(&folder.join("sub")), ["link"], "{what}");
            }
        }
    });
}

/// Two hard links are one file (HRLHLHPDFA07: the table of OPEN is of the file, not of its name): a run which opens it by one name keeps the runs out which open it by the
/// other one, 9/065, and CLOSE changes what both names have. Two which only read go together. Where both could have a relative or indexed file open the second one is
/// refused, as they do not have their records together. Every way beside every way.
#[cfg(unix)]
#[test]
fn hard_links_are_one_file_between_runs_hrlhlhpdfa07() {
    use std::os::unix::fs::MetadataExt;
    let place = Place::new("hard");
    let orgs = [INDEXED, RELATIVE, "SEQUENTIAL"];
    let there: Vec<(&str, Vec<u8>)> = orgs.iter().map(|&org| (org, made(&place, org, "MF"))).collect();
    let cases: Vec<(&str, Way, Way)> = orgs.iter().flat_map(|&org| pairs().into_iter().map(move |(one, two)| (org, one, two))).collect();
    parallel::each(&cases, || (), |_, &(org, one, two)| {
        let what = format!("{}: {one:?} beside {two:?}", &org[..3]);
        let there = &there.iter().find(|t| t.0 == org).unwrap().1;
        let folder = place.data(&format!("data-{}-{one:?}-{two:?}", &org[..3]), Some(there));
        fs::create_dir_all(folder.join("sub")).unwrap();
        fs::hard_link(folder.join("data"), folder.join("sub/hard")).unwrap();
        let by_other = |source: String| source.replace("\"data\"", "\"sub/hard\"");
        let next = |value: &str| format!("READ F NEXT PERFORM TELL MOVE '{value}' TO V REWRITE R PERFORM TELL");
        let writes = |value: &str| if org == "SEQUENTIAL" { next(value) } else { changing(1, value) };
        let first = Program::new("first", &opening("", org, "I-O", &format!("ACCEPT W {}", writes("one"))), "MF", one);
        let second = Program::new("second", &by_other(opening("", org, "I-O", &writes("two"))), "MF", two);
        let reads = Program::new("reads", &by_other(opening("", org, "INPUT", "CONTINUE")), "MF", two);
        let reader = Program::new("reader", &opening("", org, "INPUT", "ACCEPT W"), "MF", one);
        let shares = format!("{org} LOCK MODE IS AUTOMATIC");
        let shared = Program::new("shared", &opening("", &shares, "I-O", "ACCEPT W"), "MF", one);
        let also = Program::new("also", &by_other(opening("", &shares, "I-O", "CONTINUE")), "MF", two);

        let holding = first.holding(&folder);
        assert_eq!((second.shown(&folder).as_str(), reads.shown(&folder).as_str()), ("9/065\n", "9/065\n"), "{what}");
        assert_eq!(holding.end(), "00\n00\n00\n", "{what}");
        let has = |value: &str| {
            let [a, b] = ["data", "sub/hard"].map(|f| fs::read(folder.join(f)).unwrap());
            assert!(a == b && String::from_utf8_lossy(&a).contains(value) && String::from_utf8_lossy(&a).contains("002old"), "{what}: {}", a.escape_ascii());
        };
        has("001one");
        // By the other name the change is there, and the file stays one.
        assert_eq!(second.shown(&folder), "00\n00\n00\n00\n", "{what}");
        has("001two");
        assert_eq!(fs::metadata(folder.join("data")).unwrap().nlink(), 2, "{what}");

        let holding = reader.holding(&folder);
        assert_eq!((reads.shown(&folder).as_str(), second.shown(&folder).as_str()), ("00\n00\n", "9/065\n"), "{what}");
        assert_eq!(holding.end(), "00\n", "{what}");

        let holding = shared.holding(&folder);
        assert_eq!(second.shown(&folder), "9/065\n", "{what}");
        let (code, out, errors) = also.ran(&folder);
        if org == "SEQUENTIAL" {
            assert_eq!((code, out.as_str()), (Some(0), "00\n00\n"), "{what}: {errors}");
        } else {
            assert!(code != Some(0) && out.is_empty() && errors.contains("which another run has open by another name, a hard link: both could have it open (HRLHLHPDFA07)"), "{what}: {out}{errors}");
        }
        assert_eq!(holding.end(), "00\n", "{what}");
        assert_eq!(names(&folder), ["data", "sub"], "{what}");
        assert_eq!(names(&folder.join("sub")), ["hard"], "{what}");
    });
}

/// Where no lock can be had, as something else has its name, a program goes on as without other runs, with one warning for the file, and
/// what is there is not touched. OPEN OUTPUT does not empty the file, which another run can have open: CLOSE replaces it.
#[test]
fn without_a_lock_the_run_goes_on_and_warns() {
    let place = Place::new("no-lock");
    let there = made(&place, INDEXED, "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        fs::write(folder.join(LOCK), "text").unwrap();
        let twice = source("", INDEXED, &format!("PERFORM 2 TIMES OPEN I-O F PERFORM TELL {} CLOSE F PERFORM TELL END-PERFORM", changing(1, "one")));
        let (code, out, errors) = Program::new("twice", &twice, "MF", way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n00\n".repeat(2).as_str()), "{way:?}: {errors}");
        warned(&errors, 1, &format!("{way:?}"));
        assert!(errors.contains("so what one of them writes can be lost") && errors.contains("the file is not empty, so it is not one of these locks"), "{way:?}: {errors}");
        assert!(String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).contains("001one"), "{way:?}");

        let before = fs::read(folder.join("data")).unwrap();
        let anew = Program::new("anew", &opening("", INDEXED, "OUTPUT", "ACCEPT W MOVE '003new' TO R WRITE R PERFORM TELL"), "MF", way);
        let holding = anew.holding(&folder);
        assert_eq!(fs::read(folder.join("data")).unwrap(), before, "{way:?}");
        assert_eq!(holding.end(), "00\n00\n", "{way:?}");
        let after = fs::read(folder.join("data")).unwrap();
        let after = String::from_utf8_lossy(&after);
        assert!(after.contains("003new") && !after.contains("001one"), "{way:?}");
        assert_eq!(fs::read(folder.join(LOCK)).unwrap(), b"text", "{way:?}");
        assert_eq!(names(&folder), ["data", LOCK], "{way:?}");
    });
}

/// A file of the second lock which cannot be used does not keep two runs with AUTOLOCK from having the file open together: the table lets
/// both, and the locks for records are in their own file (HRCDRHCDIR1F, HRLHLHPDFA07).
#[test]
fn unknown_sharing_is_refused_hrcdrhcdir1f() {
    let place = Place::new("unknown-sharing");
    let there = made(&place, INDEXED, "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        fs::write(folder.join("data.cobaltite-shared"), "text").unwrap();
        let program = |name: &str, then: &str| Program::new(name, &opening("$SET AUTOLOCK", INDEXED, "I-O", then), "MF", way);
        let (first, second) = (program("first", "ACCEPT W"), program("second", "CONTINUE"));
        let holding = first.holding(&folder);
        assert_eq!(second.shown(&folder), "00\n00\n", "{way:?}");
        assert_eq!(holding.end(), "00\n", "{way:?}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
        assert_eq!(names(&folder), ["data", "data.cobaltite-shared"], "{way:?}");
    });
}

/// A name with which that of the lock would be too long, and a lock file left there which this run cannot open: the programs work as
/// before. One which only reads is not warned, and still is when it writes the file after that.
#[cfg(unix)]
#[test]
fn a_long_name_or_a_closed_lock_file_warns() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new("long");
    let there = made(&place, INDEXED, "MF");
    for way in ways() {
        let folder = place.data(&format!("data-long-{way:?}"), None);
        let long = format!("{}data", "n".repeat(238));
        fs::write(folder.join(&long), &there).unwrap();
        std::os::unix::fs::symlink(&long, folder.join("data")).unwrap();
        let (code, out, errors) = Program::new("updates", &opening("", INDEXED, "I-O", &changing(1, "one")), "MF", way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n00\n"), "{way:?}: {errors}");
        warned(&errors, 1, &format!("{way:?}"));
        assert!(String::from_utf8_lossy(&fs::read(folder.join(&long)).unwrap()).contains("001one"), "{way:?}");
        assert!(folder.join("data").is_symlink(), "{way:?}");

        let folder = place.data(&format!("data-left-{way:?}"), Some(&there));
        fs::write(folder.join(LOCK), "").unwrap();
        fs::set_permissions(folder.join(LOCK), fs::Permissions::from_mode(0o444)).unwrap();
        if fs::OpenOptions::new().write(true).open(folder.join(LOCK)).is_ok() {
            eprintln!("Skipped: the user can write every file.");
            continue;
        }
        let (code, out, errors) = Program::new("reads", &opening("", INDEXED, "INPUT", "CONTINUE"), "MF", way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n"), "{way:?}: {errors}");
        warned(&errors, 0, &format!("{way:?}"));
        let both = source("", INDEXED, &format!("OPEN INPUT F PERFORM TELL CLOSE F OPEN I-O F PERFORM TELL {} CLOSE F PERFORM TELL", changing(1, "one")));
        let (code, out, errors) = Program::new("both", &both, "MF", way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n00\n00\n"), "{way:?}: {errors}");
        warned(&errors, 1, &format!("{way:?}"));
    }
}

/// Where nothing can be made in the folder of the data there is no lock, which who writes is warned of. CLOSE writes the file in place then:
/// one which was changed, one opened OUTPUT with a record and without, which gets shorter, also by a link in another folder, and in other
/// dialects. A file which cannot be written either has 37 at OPEN in Micro Focus (HRLHLPDF613U907). Where it cannot be written any more since OPEN, and in other
/// dialects, CLOSE has 30, the file stays as it was, and it is told once that the changes are lost, also where the program does not close it.
#[cfg(unix)]
#[test]
fn a_folder_which_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new("read-only");
    let mode = |path: &Path, mode: u32| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    for dialect in ["MF", "GC"] {
        let there = made(&place, INDEXED, dialect);
        for way in ways() {
            let folder = place.data(&format!("data-{dialect}-{way:?}"), Some(&there));
            let links = place.data(&format!("links-{dialect}-{way:?}"), None);
            let data = folder.join("data");
            std::os::unix::fs::symlink(&data, links.join("data")).unwrap();
            let program = |name: &str, mode: &str, then: &str| Program::new(&format!("{name}-{dialect}"), &opening("", INDEXED, mode, then), dialect, way);
            let updates = program("updates", "I-O", &changing(1, "one"));
            // What the program is, what it displays, the warnings, and what is in the file then and what is not.
            let cases = [
                (program("reads", "INPUT", "CONTINUE"), "00\n00\n", 0, "001old", "001one"),
                (program("anew", "OUTPUT", "MOVE '003new' TO R WRITE R PERFORM TELL"), "00\n00\n00\n", 1, "003new", "old"),
                (program("empties", "OUTPUT", "CONTINUE"), "00\n00\n", 1, "", "old"),
            ];
            mode(&folder, 0o555);
            // For the superuser it can be written.
            if fs::write(folder.join("probe"), "").is_ok() {
                mode(&folder, 0o755);
                return eprintln!("Skipped: the user can write every folder.");
            }
            let mut seen = Vec::new();
            for at in [&folder, &links] {
                for (program, shown, times, has, has_not) in &cases {
                    fs::write(&data, &there).unwrap();
                    seen.push((program.ran(at), *shown, *times, *has, *has_not, fs::read(&data).unwrap()));
                }
                fs::write(&data, &there).unwrap();
                seen.push((updates.ran(at), "00\n00\n00\n00\n", 1, "001one", "001old", fs::read(&data).unwrap()));
            }
            fs::write(&data, &there).unwrap();
            mode(&data, 0o444);
            let (shown, times) = if dialect == "MF" { ("37\n", 0) } else { ("00\n00\n00\n30\n", 1) };
            seen.push((updates.ran(&folder), shown, times, "001old", "001one", fs::read(&data).unwrap()));
            mode(&data, 0o644);
            let since = program("since", "I-O", &format!("ACCEPT W {}", changing(1, "one")));
            seen.push((since.ran_protected(&folder, &data, 1), "00\n00\n00\n30\n", 1, "001old", "001one", fs::read(&data).unwrap()));
            // The first ACCEPT behind a CLOSE is for the next OPEN.
            let next = format!("OPEN I-O F PERFORM TELL ACCEPT W {} CLOSE F PERFORM TELL", changing(1, "one"));
            let twice = Program::new("twice", &source("", INDEXED, &format!("{next} ACCEPT W {next}")), dialect, way);
            seen.push((twice.ran_protected(&folder, &data, 2), "00\n00\n00\n30\n00\n00\n00\n30\n", 1, "001old", "001one", fs::read(&data).unwrap()));
            // Once in the run too where the program is made anew.
            let sub = source("", INDEXED, &next);
            for (name, attribute, procedure) in [("cancelled", "", "CALL 'SUB' CANCEL 'SUB' ACCEPT W CALL 'SUB'"), ("initial", " IS INITIAL", "CALL 'SUB' ACCEPT W CALL 'SUB'")] {
                let calls = within(&sub, attribute, procedure).replacen("PROCEDURE DIVISION.", "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(2).\nPROCEDURE DIVISION.", 1);
                let calls = Program::new(name, &calls, dialect, way);
                seen.push((calls.ran_protected(&folder, &data, 2), "00\n00\n00\n30\n00\n00\n00\n30\n", 1, "001old", "001one", fs::read(&data).unwrap()));
            }
            let left = format!("OPEN I-O F PERFORM TELL ACCEPT W {}", changing(1, "one"));
            let left = Program::new("left", &source("", INDEXED, &left), dialect, way).ran_protected(&folder, &data, 1);
            let cancelled = Program::new("cancels", &cancelling("ACCEPT W"), dialect, way).ran_protected(&folder, &data, 1);
            mode(&folder, 0o755);
            not_closed(&left, dialect, &format!("{dialect}, {way:?}, left open"));
            not_closed(&cancelled, dialect, &format!("{dialect}, {way:?}, CANCEL"));
            for (i, ((code, out, errors), shown, times, has, has_not, bytes)) in seen.into_iter().enumerate() {
                let what = format!("{dialect}, {way:?}, {i}");
                assert_eq!((code, out.as_str()), (Some(0), shown), "{what}: {errors}");
                warned(&errors, times, &what);
                assert_eq!(unsaved(&errors), usize::from(shown.contains("30\n")), "{what}: {errors}");
                let text = String::from_utf8_lossy(&bytes);
                assert!(text.contains(has) && !text.contains(has_not), "{what}: {text}");
            }
            assert_eq!(names(&folder), ["data"], "{dialect}, {way:?}");
            assert!(links.join("data").is_symlink() && names(&links) == ["data"], "{dialect}, {way:?}");
        }
    }
}

/// Two files of one run which have the records of a relative file together (HRCDRHCDIR1F): when CLOSE of the first one cannot save them, the second one,
/// which changed a record too, still can. So it is told that the changes are lost unless it does, and that they are lost when it cannot either.
#[cfg(unix)]
#[test]
fn records_of_two_files_which_cannot_be_saved_hrcdrhcdir1f() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new("unsaved-two");
    let there = made(&place, RELATIVE, "MF");
    let mode = |path: &Path, mode: u32| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    let steps = format!(
        "OPEN I-O F PERFORM TELL OPEN I-O G PERFORM TELL DISPLAY 'has' ACCEPT W {} READ G PERFORM TELL MOVE 'two' TO VG REWRITE RG PERFORM TELL CLOSE F PERFORM TELL CLOSE G PERFORM TELL",
        changing(1, "one")
    );
    let text = with_g(&source("$SET AUTOLOCK", RELATIVE, &steps));
    for way in ways() {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let both = Program::new("both", &text, "MF", way);
        mode(&folder, 0o555);
        let is_closed = fs::write(folder.join("probe"), "").is_err();
        let ran = is_closed.then(|| {
            let mut holding = both.holding_with(&folder, Stdio::piped());
            assert_eq!(holding.waits_for("has"), "00\nhas\n", "{way:?}");
            // OPEN I-O of a file which may only be read has 37 (HRLHLPDF613U907).
            mode(&folder.join("data"), 0o444);
            holding.refused()
        });
        mode(&folder, 0o755);
        let Some((code, out, errors)) = ran else { return eprintln!("Skipped: the user can write every folder.") };
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n00\n30\n30\n"), "{way:?}: {errors}");
        for told in [
            "warning: the file F (data) could not be saved, so the changes made to it since OPEN are lost unless another file of the run which has it open saves them at its CLOSE: ",
            "warning: the file G (data) could not be saved, so the changes made to it since OPEN are lost: ",
        ] {
            assert_eq!(errors.matches(told).count(), 1, "{way:?}: {errors}");
        }
        assert_eq!(errors.matches("could not be saved").count(), 2, "{way:?}: {errors}");
    }
}

/// The status of a full disk: the extended one 9/007 in Micro Focus, for every organization (BKFHFHFSTAS008 of Visual COBOL 2.3 Update 2 to 11.0,
/// hfq1742952287070 of 12.0), 34 in the others.
#[cfg(target_os = "linux")]
fn full(dialect: &str) -> &'static str {
    if dialect.starts_with("MF") { "9/007" } else { "34" }
}

/// Without FILE STATUS an error ends the run.
#[cfg(target_os = "linux")]
fn without_status(source: &str) -> String {
    source.replace(" FILE STATUS S.", ".")
}

/// On a full disk CLOSE has the status of it in each way, not the 30 of another error. The file stays as
/// it was, and it is told that the changes are lost, also for a file left open and at CANCEL. SORT ends the run, as GIVING cannot be closed, and so
/// does CLOSE without FILE STATUS, with the number 007 of Micro Focus (HRERRHRERR09).
#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_at_close_bkfhfhfstas008_hrerrhrerr09() {
    let place = Place::new("full");
    let cases: Vec<(&str, Way)> = ["MF", "GC"].into_iter().flat_map(|dialect| ways().into_iter().map(move |way| (dialect, way))).collect();
    let there: Vec<(&str, Vec<u8>)> = ["MF", "GC"].into_iter().map(|dialect| (dialect, made(&place, INDEXED, dialect))).collect();
    let gives = giving(INDEXED_IN_ORDER);
    parallel::each(&cases, || (), |_, &(dialect, way)| {
        let what = format!("{dialect}, {way:?}");
        let there = &there.iter().find(|t| t.0 == dialect).unwrap().1;
        let folder = place.data(&format!("data-{dialect}-{way:?}"), Some(there));
        let on_full = |name: &str, text: &str| {
            let ran = Program::new(name, text, dialect, way).ran_on_a_full_disk(&folder);
            // The new file is gone.
            assert_eq!(names(&folder), ["data"], "{what}, {name}");
            ran
        };
        let (code, out, errors) = on_full("updates", &opening("", INDEXED, "I-O", &changing(1, "one")));
        assert_eq!((code, out, unsaved(&errors)), (Some(0), format!("00\n00\n00\n{}\n", full(dialect)), 1), "{what}: {errors}");
        let (code, _, errors) = on_full("without", &without_status(&source("", INDEXED, &format!("OPEN I-O F {} CLOSE F DISPLAY 'AFTER'", changing(1, "one")))));
        assert_eq!((code, unsaved(&errors)), (of_an_error(dialect), 1), "{what}, without FILE STATUS: {errors}");
        assert!(errors.contains(&format!("closing F (data) failed with the status {}", full(dialect))), "{what}, without FILE STATUS: {errors}");
        not_closed(&on_full("left", &source("", INDEXED, &format!("OPEN I-O F PERFORM TELL {}", changing(1, "one")))), dialect, &format!("{what}, left open"));
        not_closed(&on_full("cancels", &cancelling("")), dialect, &format!("{what}, CANCEL"));
        assert_eq!(&fs::read(folder.join("data")).unwrap(), there, "{what}");
        if dialect == "MF" {
            let folder = place.data(&format!("giving-{way:?}"), Some(there));
            fs::write(folder.join("given"), "003new").unwrap();
            let (code, out, errors) = Program::new("gives", &gives, dialect, way).ran_on_a_full_disk(&folder);
            assert_eq!((code, out.as_str(), unsaved(&errors)), (of_an_error(dialect), "", 1), "{what}, GIVING: {errors}");
            assert!(errors.contains("closing F ") && errors.contains("failed with the status 9/007"), "{what}, GIVING: {errors}");
        }
    });
}

/// A program which sorts the file `given` into F.
#[cfg(target_os = "linux")]
fn giving(organization: &str) -> String {
    source("", organization, "SORT O ON ASCENDING KEY O-KEY USING G GIVING F DISPLAY 'SORTED'")
        .replace("DATA DIVISION.", "    SELECT O ASSIGN TO \"work\".\n    SELECT G ASSIGN TO \"given\".\nDATA DIVISION.")
        .replace("WORKING-STORAGE", "SD O.\n01 RO.\n 02 O-KEY PIC X(3).\n 02 O-VALUE PIC X(3).\nFD G.\n01 RG PIC X(6).\nWORKING-STORAGE")
}

/// A sequential file on a full disk has the status of it in each way: 9/007 in Micro Focus (BKFHFHFSTAS008, hfq1742952287070), 34 in GnuCOBOL. WRITE leaves its record in a
/// buffer, which WRITETHRU tells of (HRFLRHEXFH26), so CLOSE has the status, and it is told once that records may be missing: also at the end
/// of the run and at CANCEL, where no status can tell it, and for GIVING. A record too long for the buffer is written at once, and its WRITE
/// has the status. The header of records of different lengths is written by OPEN.
#[cfg(target_os = "linux")]
#[test]
fn a_sequential_file_on_a_full_disk_bkfhfhfstas008_hfq1742952287070_hrflrhexfh26() {
    let place = Place::new("full-sequential");
    let organizations = [("MF", "SEQUENTIAL"), ("MF:LEVEL-19", "LINE SEQUENTIAL"), ("MF:LEVEL-24", "SEQUENTIAL"), ("GC", "SEQUENTIAL"), ("GC", "LINE SEQUENTIAL")];
    let cases: Vec<(&str, &str, Way)> = organizations.into_iter().flat_map(|(dialect, organization)| ways().into_iter().map(move |way| (dialect, organization, way))).collect();
    let writes = "MOVE '003new' TO R WRITE R PERFORM TELL";
    let missing = |errors: &str| errors.matches("warning: the end of the file F (data) could not be written, so records may be missing in it although their WRITE was successful: ").count();
    parallel::each(&cases, || (), |_, &(dialect, organization, way)| {
        let what = format!("{dialect}, {organization}, {way:?}");
        let folder = place.data(&format!("data-{}-{}-{way:?}", dialect.replace(':', "-"), &organization[..3]), None);
        std::os::unix::fs::symlink("/dev/full", folder.join("data")).unwrap();
        let ran = |name: &str, text: &str| {
            let (code, out, errors) = Program::new(name, text, dialect, way).ran(&folder);
            let told = missing(&errors);
            (code, out, told, errors)
        };
        let (code, out, told, errors) = ran("writes", &opening("", organization, "OUTPUT", writes));
        assert_eq!((code, out, told), (Some(0), format!("00\n00\n{}\n", full(dialect)), 1), "{what}: {errors}");
        let twice = source("", organization, &format!("PERFORM 2 TIMES OPEN EXTEND F {writes} CLOSE F PERFORM TELL END-PERFORM"));
        let (code, out, told, errors) = ran("twice", &twice);
        assert_eq!((code, out, told), (Some(0), format!("00\n{0}\n00\n{0}\n", full(dialect)), 1), "{what}, twice: {errors}");
        let left = source("", organization, &format!("OPEN OUTPUT F PERFORM TELL {writes}"));
        let cancels = within(&left, "", "CALL 'SUB' CANCEL 'SUB' DISPLAY 'AFTER'");
        for (name, text) in [("left", &left), ("cancels", &cancels)] {
            let (code, out, told, errors) = ran(name, text);
            assert_eq!((code, out.as_str(), told), (of_an_error(dialect), "00\n00\n", 1), "{what}, {name}: {errors}");
            assert!(errors.lines().any(|l| l == "F could not be written"), "{what}, {name}: {errors}");
        }
        if organization == "SEQUENTIAL" {
            let long = opening("", organization, "OUTPUT", writes).replace(" 02 V PIC X(3).", " 02 V PIC X(9000).");
            let (code, out, told, errors) = ran("long", &long);
            assert_eq!((code, out, told), (Some(0), format!("00\n{}\n00\n", full(dialect)), 0), "{what}, long: {errors}");
            let without = without_status(&source("", organization, &format!("OPEN OUTPUT F {writes} DISPLAY 'AFTER'"))).replace(" 02 V PIC X(3).", " 02 V PIC X(9000).");
            let (code, _, told, errors) = ran("without", &without);
            assert_eq!((code, told), (of_an_error(dialect), 0), "{what}, without FILE STATUS: {errors}");
            assert!(errors.contains(&format!("writing F (data) failed with the status {}", full(dialect))), "{what}, without FILE STATUS: {errors}");
        }
        if dialect == "MF" {
            let varying = opening("", organization, "OUTPUT", writes).replace("FD F.", "FD F RECORDING MODE V.");
            let (code, out, told, errors) = ran("varying", &varying);
            assert_eq!((code, out.as_str(), told), (Some(0), "9/007\n", 0), "{what}, varying: {errors}");
            // FDCLEAR clears the record area after the status 9/007 too: our reading of HRLHLHPDFC0E and HRCDRHCDIR35.
            if organization == "SEQUENTIAL" {
                let clears = format!("$SET FDCLEAR\n{}", opening("", organization, "OUTPUT", "MOVE '003new' TO R WRITE R PERFORM TELL DISPLAY '[' R(1:6) ']'").trim_start());
                let long = clears.replace(" 02 V PIC X(3).", " 02 V PIC X(9000).");
                let (code, out, _, errors) = ran("clears", &long);
                assert_eq!((code, out), (Some(0), format!("00\n{}\n[      ]\n00\n", full(dialect))), "{what}, FDCLEAR: {errors}");
            }
            fs::write(folder.join("given"), "003new").unwrap();
            let (code, out, told, errors) = ran("gives", &giving(organization));
            assert_eq!((code, out.as_str(), told), (of_an_error(dialect), "", 1), "{what}, GIVING: {errors}");
            assert!(errors.contains("closing F ") && errors.contains("failed with the status 9/007"), "{what}, GIVING: {errors}");
        }
    });
}

/// With WRITETHROUGH (HRCDRHCDIR7D, deo1742953124871) the statement which writes has the status of a full disk (BKFHFHFSTAS008), not CLOSE, and nothing
/// is lost that had 00: so nothing is told. The same with WRITETHRU=ON of the file handler (HRFLRHEXFH26, yza1742952086742), in each way.
#[cfg(target_os = "linux")]
#[test]
fn writes_through_to_a_full_disk_hrcdrhcdir7d_hrflrhexfh26() {
    let place = Place::new("through");
    let indexed = made(&place, INDEXED, "MF");
    let relative = made(&place, RELATIVE, "MF");
    let by_configuration = [false, true];
    let cases: Vec<(bool, Way)> = by_configuration.into_iter().flat_map(|c| ways().into_iter().map(move |way| (c, way))).collect();
    parallel::each(&cases, || (), |_, &(configured, way)| {
        let what = format!("configured {configured}, {way:?}");
        let head = if configured { "" } else { "$SET WRITETHROUGH" };
        let with_configuration = |folder: PathBuf, text: &str| {
            if configured {
                fs::write(folder.join("extfh.cfg"), text).unwrap();
            }
            folder
        };
        let on = "[XFH-DEFAULT]\nWRITETHRU=ON\n";
        let writes = "MOVE '003new' TO R WRITE R PERFORM TELL";
        for (dialect, organization) in [("MF", "SEQUENTIAL"), ("MF:LEVEL-19", "LINE SEQUENTIAL")] {
            let folder = with_configuration(place.data(&format!("data-{configured}-{}-{way:?}", &organization[..3]), None), on);
            std::os::unix::fs::symlink("/dev/full", folder.join("data")).unwrap();
            let ran = |name: &str, text: &str| Program::new(name, text, dialect, way).ran(&folder);
            let (code, out, errors) = ran("writes", &opening(head, organization, "OUTPUT", writes));
            assert_eq!((code, out.as_str(), errors.contains("warning:")), (Some(0), "00\n9/007\n00\n", false), "{what}, {organization}: {errors}");
            // SORT is one operation.
            fs::write(folder.join("given"), "003new").unwrap();
            let gives = giving(organization).replacen("IDENTIFICATION", &format!("{head}\nIDENTIFICATION"), 1);
            let (code, _, errors) = ran("gives", &gives);
            assert_eq!(code, of_an_error(dialect), "{what}, {organization}, GIVING: {errors}");
            assert!(errors.contains("closing F ") && errors.contains("failed with the status 9/007"), "{what}, {organization}, GIVING: {errors}");
        }
        // INVALID KEY does not take it, a USE procedure does. After it the record is as it was.
        let changes = [
            ("REWRITE", "MOVE 'one' TO V REWRITE R INVALID KEY DISPLAY 'INVALID' END-REWRITE", "001", "00\nold\n"),
            ("WRITE", "MOVE '003new' TO R MOVE 3 TO N WRITE R INVALID KEY DISPLAY 'INVALID' END-WRITE", "003", "USED\n23\n"),
            ("DELETE", "DELETE F INVALID KEY DISPLAY 'INVALID' END-DELETE", "001", "00\nold\n"),
        ];
        let used = |text: String| {
            text.replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\nDECLARATIVES.\nDEC SECTION.\n    USE AFTER ERROR PROCEDURE ON F.\nDP.\n    DISPLAY 'USED'.\nEND DECLARATIVES.\nM SECTION.\nM1.\n")
        };
        for (organization, there) in [(INDEXED, &indexed), (RELATIVE, &relative)] {
            let folder = with_configuration(place.data(&format!("data-{configured}-{}-{way:?}", &organization[..3]), Some(there)), on);
            for (name, change, key, then) in changes {
                let steps = format!(
                    "MOVE 1 TO N MOVE '001' TO K READ F PERFORM TELL {change} PERFORM TELL MOVE '{key}' TO K MOVE {key} TO N READ F PERFORM TELL \
                     IF S1 = '0' DISPLAY V END-IF"
                );
                let (code, out, errors) = Program::new(name, &used(opening(head, organization, "I-O", &steps)), "MF", way).ran_on_a_full_disk(&folder);
                let expected = format!("00\n00\nUSED\n9/007\n{then}00\n");
                assert_eq!((code, out, errors.contains("warning:")), (Some(0), expected, false), "{what}, {organization}, {name}: {errors}");
                assert_eq!(&fs::read(folder.join("data")).unwrap(), there, "{what}, {organization}, {name}");
            }
        }
    });
}

/// WRITETHRU is ON or OFF (HRFLRHEXFH26, yza1742952086742). What another value does no page tells, so each way refuses it before the run does
/// anything, with the same words; so it is with another spelling of the name and before the first tag (HRFLRHEXFH0P, GUID-040699E3).
#[test]
fn another_value_of_writethru_is_refused_hrflrhexfh26_hrflrhexfh0p_guid_040699e3() {
    let place = Place::new("through-values");
    let cases = [
        ("on", "[XFH-DEFAULT]\nWRITETHRU=on\n", "WRITETHRU=on", "as WRITETHRU is ON or OFF (HRFLRHEXFH26)"),
        ("yes", "[*.dat]\nTRACE=OFF\nWRITETHRU=YES\n", "WRITETHRU=YES", "as WRITETHRU is ON or OFF (HRFLRHEXFH26)"),
        ("none", "[XFH-DEFAULT]\nWRITETHRU=ON\nWRITETHRU=\n", "WRITETHRU=", "as WRITETHRU is ON or OFF (HRFLRHEXFH26)"),
        ("name", "[XFH-DEFAULT]\nwritethru=ON\n", "writethru=ON", "as writethru is no option of the file handler configuration file of Visual COBOL 2.3 (HRFLRHEXFH0P)"),
        ("tag", "WRITETHRU=ON\n", "WRITETHRU=ON", "as it is before the first tag, and no page tells to which files it applies (GUID-040699E3)"),
    ];
    let writes = source("", "SEQUENTIAL", "DISPLAY 'BEFORE' OPEN OUTPUT F PERFORM TELL CLOSE F");
    let without_files = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY 'BEFORE'\nSTOP RUN.\n";
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        let programs = [Program::new("writes", &writes, "MF", way), Program::new("without files", without_files, "MF", way)];
        for (name, text, line, why) in cases {
            fs::write(folder.join("extfh.cfg"), text).unwrap();
            for program in &programs {
                let (code, out, errors) = program.ran(&folder);
                assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}, {name}: {errors}");
                let told = format!("not supported: the line \"{line}\" of the file handler configuration file extfh.cfg, {why}");
                assert!(errors.contains(&told), "{way:?}, {name}: {errors}");
            }
            assert_eq!(names(&folder), ["extfh.cfg"], "{way:?}, {name}");
        }
        fs::write(folder.join("extfh.cfg"), "[XFH-DEFAULT]\nWRITETHRU=OFF\n").unwrap();
        assert_eq!(programs[0].shown(&folder), "BEFORE\n00\n", "{way:?}");
    });
}

/// A COBDIR with several paths, as `[;] path-name [; path-name ] ...` (1.12 of prwrit, Object COBOL 4.1): no page tells whether the file handler
/// configuration file is looked for in each of them (BKFHFHCNFGU002 of Visual COBOL 8.0; 6.1 of fhcnfg, Server Express 4.0 SP2). Each way runs a
/// program where none of them has the file, with the one in the current folder if it is there, and refuses it before it does anything where one
/// has, with the same words, which the user guide has too. EXTFH comes first. MF tells no platform, so `;` and `:` both part the paths.
#[test]
fn a_cobdir_with_several_paths_bkfhfhcnfgu002() {
    let place = Place::new("cobdir");
    let writes = source("", "SEQUENTIAL", "DISPLAY 'BEFORE' OPEN OUTPUT F PERFORM TELL CLOSE F");
    let without_files = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY 'BEFORE'\nSTOP RUN.\n";
    let own = if cfg!(windows) { ';' } else { ':' };
    let cases: Vec<(Way, &str, char)> = ways().into_iter().flat_map(|way| [("MF", ';'), ("MF", ':'), ("MF:LEVEL-19", own)].map(|(d, s)| (way, d, s))).collect();
    parallel::each(&cases, || (), |_, &(way, dialect, separator)| {
        let what = format!("{way:?}, {dialect}, {separator}");
        let number = if separator == ';' { 1 } else { 2 };
        let folder = place.data(&format!("data-{way:?}-{}-{number}", dialect.len()), None);
        let (one, two) = (folder.join("one"), folder.join("two"));
        for f in [&one, &two] {
            fs::create_dir_all(f.join("etc")).unwrap();
        }
        // A path which is no folder stops nothing.
        fs::write(folder.join("own.lbr"), "").unwrap();
        let list = [&one, &folder.join("own.lbr"), &two].map(|f| f.display().to_string()).join(&separator.to_string());
        let programs = [(Program::new("writes", &writes, dialect, way), "BEFORE\n00\n"), (Program::new("without files", without_files, dialect, way), "BEFORE\n")];
        let ran = |program: &Program, cobdir: &str, extfh: Option<&str>| {
            let mut c = program.command(&folder);
            c.env("COBDIR", cobdir).env_remove("COBCONFIG").env_remove("COBCONFIG_").env_remove("EXTFH").envs(extfh.map(|f| ("EXTFH", f)));
            let o = output_of(c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
            let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
            (o.status.code(), text(&o.stdout), text(&o.stderr))
        };
        let runs = |cobdir: &str, extfh: Option<&str>| {
            for (program, expected) in &programs {
                let (code, out, errors) = ran(program, cobdir, extfh);
                assert_eq!((code, out.as_str()), (Some(0), *expected), "{what}, {cobdir}, {extfh:?}: {errors}");
            }
        };
        let refuses = |extfh: Option<&str>, told: &str| {
            let _ = fs::remove_file(folder.join("data"));
            for (program, _) in &programs {
                let (code, out, errors) = ran(program, &list, extfh);
                assert_eq!((code, out.as_str()), (Some(3), ""), "{what}, {extfh:?}: {errors}");
                assert!(errors.contains(told), "{what}, {extfh:?}: {told}\n{errors}");
            }
            assert!(!folder.join("data").exists(), "{what}, {extfh:?}");
        };
        // None of them has the file.
        runs(&list, None);
        runs("c:\\a;c:\\b", None);
        runs("\"c:\\no such a\";\"c:\\no such b\"", None);
        runs("\"c:\\no such a\"", None);
        // The one in the current folder counts then.
        fs::write(folder.join("extfh.cfg"), "[XFH-DEFAULT]\nWRITETHRU=OFF\n").unwrap();
        runs(&list, None);
        fs::write(folder.join("extfh.cfg"), "[XFH-DEFAULT]\nWRITETHRU=no\n").unwrap();
        refuses(None, "not supported: the line \"WRITETHRU=no\" of the file handler configuration file extfh.cfg, as WRITETHRU is ON or OFF (HRFLRHEXFH26)");
        fs::remove_file(folder.join("extfh.cfg")).unwrap();
        // One has it, then two.
        for of in [&two, &one] {
            fs::write(of.join("etc").join("extfh.cfg"), "[XFH-DEFAULT]\nWRITETHRU=ON\n").unwrap();
            let told = format!(
                "not supported: COBDIR has several paths, {list}, and there is {}/etc/extfh.cfg, but no page tells whether the file handler \
                 configuration file is looked for in each of them (BKFHFHCNFGU002 of Visual COBOL 8.0; 6.1 of fhcnfg, Server Express 4.0 SP2): \
                 name it in EXTFH",
                of.display()
            );
            refuses(None, &told);
        }
        // The same in quotes, which are no part of a name but on UNIX.
        if dialect == "MF" && separator == ';' {
            let quoted = format!("\"{}\";\"{}\"", folder.join("none").display(), two.display());
            for (program, _) in &programs {
                let (code, out, errors) = ran(program, &quoted, None);
                assert_eq!((code, out.as_str()), (Some(3), ""), "{what}: {errors}");
                let told = format!("not supported: COBDIR has several paths, {quoted}, and there is {}/etc/extfh.cfg, but", two.display());
                assert!(errors.contains(&told), "{what}: {told}\n{errors}");
            }
            // One path alone in quotes: its file is read.
            let file = two.join("etc").join("extfh.cfg");
            fs::write(&file, "[XFH-DEFAULT]\nWRITETHRU=no\n").unwrap();
            for (program, _) in &programs {
                let (code, out, errors) = ran(program, &format!("\"{}\"", two.display()), None);
                assert_eq!((code, out.as_str()), (Some(3), ""), "{what}: {errors}");
                let told = format!("of the file handler configuration file {}/etc/extfh.cfg, as WRITETHRU is ON or OFF", two.display());
                assert!(errors.contains(&told), "{what}: {told}\n{errors}");
            }
        }
        // EXTFH beside it, which is read.
        fs::write(folder.join("own.cfg"), "[XFH-DEFAULT]\nWRITETHRU=ON\n").unwrap();
        runs(&list, Some("own.cfg"));
        fs::write(folder.join("own.cfg"), "[XFH-DEFAULT]\nWRITETHRU=no\n").unwrap();
        refuses(Some("own.cfg"), "of the file handler configuration file own.cfg, as WRITETHRU is ON or OFF (HRFLRHEXFH26)");
    });
    for language in ["", "zh/", "ja/"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/input/README.md"));
        let text = fs::read_to_string(path).unwrap();
        assert!(text.contains("`not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/extfh.cfg, but no page tells whether"), "{language}");
    }
}

/// The run-time configuration file with such a COBDIR (14.2 of cyconf, Server Express 4.0 SP2; 3.5.3 of fhname, Net Express 3.1): the same,
/// with COBCONFIG to name it. It is for native COBOL (HRRTRHRTCF01), so Java runs.
#[test]
fn cobconfig_with_several_paths_in_cobdir_hrrtrhrtcf01() {
    let place = Place::new("cobconfig");
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY 'BEFORE'\nSTOP RUN.\n";
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        let (one, two) = (folder.join("one"), folder.join("two"));
        fs::create_dir_all(two.join("etc")).unwrap();
        let list = format!("{};{}", one.display(), two.display());
        let program = Program::new("cobconfig", text, "MF", way);
        let ran = |named: Option<&str>| {
            let mut c = program.command(&folder);
            c.env("COBDIR", &list).env_remove("COBCONFIG").env_remove("COBCONFIG_").env_remove("EXTFH").envs(named.map(|f| ("COBCONFIG", f)));
            let o = output_of(c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
            (o.status.code(), String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), String::from_utf8_lossy(&o.stderr).into_owned())
        };
        let well = |(code, out, errors): (Option<i32>, String, String)| assert_eq!((code, out.as_str()), (Some(0), "BEFORE\n"), "{way:?}: {errors}");
        well(ran(None));
        fs::write(two.join("etc").join("cobconfig"), "set lock_mode=2\n").unwrap();
        fs::write(folder.join("own.cfg"), "# nothing\n").unwrap();
        well(ran(Some("own.cfg")));
        if way == Way::Java {
            return well(ran(None));
        }
        let (code, out, errors) = ran(None);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}: {errors}");
        let told = format!("not supported: COBDIR has several paths, {list}, and there is {}/etc/cobconfig, but no page tells", two.display());
        assert!(errors.contains(&told) && errors.contains("name it in COBCONFIG"), "{way:?}: {told}\n{errors}");
    });
}

/// After a WRITE which was taken back so, the printer is where it was: LINAGE-COUNTER is as before, and CLOSE has no line to end, which
/// would be the first thing in the file (HRCDRHCDIR7D).
#[cfg(target_os = "linux")]
#[test]
fn a_line_which_was_taken_back_moves_no_page_hrcdrhcdir7d() {
    let place = Place::new("through-page");
    let writes = "MOVE '003new' TO R WRITE R AFTER ADVANCING 2 LINES PERFORM TELL IF LINAGE-COUNTER = 1 DISPLAY 'FIRST' END-IF";
    let paged = opening("$SET WRITETHROUGH", "SEQUENTIAL", "OUTPUT", writes).replace("FD F.", "FD F LINAGE IS 5 LINES.");
    let advancing = opening("$SET WRITETHROUGH", "SEQUENTIAL", "OUTPUT", "MOVE '003new' TO R WRITE R AFTER ADVANCING 2 LINES PERFORM TELL");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        std::os::unix::fs::symlink("/dev/full", folder.join("data")).unwrap();
        for (name, text, expected) in [("paged", &paged, "00\n9/007\nFIRST\n00\n"), ("advancing", &advancing, "00\n9/007\n00\n")] {
            let (code, out, errors) = Program::new(name, text, "MF", way).ran(&folder);
            assert_eq!((code, out.as_str(), errors.contains("warning:")), (Some(0), expected, false), "{way:?}, {name}: {errors}");
        }
    });
}

/// "When using ANSI'74 or ANSI'85 file status codes" a full disk is 9/007 (BKFHFHFSTAS008), so NOANS85 asks for no other status. No program with it
/// runs here: each way refuses the directive itself (HRCDRHCDIR18), so none gets a status of ANSI'74 without a word.
#[test]
fn no_program_with_noans85_runs_bkfhfhfstas008_hrcdrhcdir18() {
    let place = Place::new("noans85");
    let cobol = place.0.join("T.cbl");
    fs::write(&cobol, opening("$SET NOANS85", "SEQUENTIAL", "OUTPUT", "MOVE '003new' TO R WRITE R PERFORM TELL")).unwrap();
    for way in ways() {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        let command = match way {
            Way::Run => "run",
            Way::Compiled => "compile",
            Way::Java => "java",
        };
        c.args([command, "--format", "FREE", "--dialect", "MF"]);
        match way {
            Way::Run => {}
            Way::Compiled => {
                c.args(native::options().unwrap()).arg("-o").arg(place.0.join("program"));
            }
            Way::Java => {
                c.arg("-o").arg(place.0.join("java"));
            }
        }
        let o = c.arg(&cobol).current_dir(&place.0).stdin(Stdio::null()).output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(!o.status.success() && text.contains("not supported: the option NOANS85, as the manuals give the file statuses of ANSI'74 for few"), "{way:?}: {text}");
        assert!(!place.0.join("data").exists(), "{way:?}");
    }
}

/// The example of the user guide for a full disk, in its three languages: WRITE has 9/007, and without FILE STATUS the run ends with the message
/// which the guide has (BKFHFHFSTAS008, HRCDRHCDIR7D, HRERRHRERR09).
#[cfg(target_os = "linux")]
#[test]
fn the_full_disk_of_the_guide_bkfhfhfstas008_hrcdrhcdir7d_hrerrhrerr09() {
    let place = Place::new("full-guide");
    let guide = |language: &str| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/input/README.md"));
        let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        let from = text.split("dialects/compatibility/execution.md#the-status-of-a-full-disk").nth(1).expect("the section on a full disk");
        let block = from.split("```cobol\n").nth(1).unwrap().split("\n```").next().unwrap();
        assert!(text.contains("`failed with the status 9/007`"), "{language}");
        // The message of `another_value_of_writethru_is_refused_…`.
        let refused = "`not supported: the line \"WRITETHRU=on\" of the file handler configuration file extfh.cfg, as WRITETHRU is ON or OFF (HRFLRHEXFH26)`";
        assert!(text.contains(refused), "{language}");
        block.lines().map(str::trim).collect::<Vec<_>>().join("\n")
    };
    let example = guide("");
    assert!(["zh/", "ja/"].iter().all(|l| guide(l) == example));
    let (select, rest) = example.split_once("\n*> ...\n").unwrap();
    let (item, statements) = rest.split_once("\n*> In the PROCEDURE DIVISION:\n").unwrap();
    let program = |select: &str, statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\nDATA DIVISION.\nFILE SECTION.\n             FD INVOICES.\n01 INVOICE PIC X(5).\nWORKING-STORAGE SECTION.\n{item}\nPROCEDURE DIVISION.\nOPEN OUTPUT INVOICES\nMOVE \"12345\" TO INVOICE\n{statements}\nSTOP RUN.\n"
        )
    };
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        std::os::unix::fs::symlink("/dev/full", folder.join("invoices.dat")).unwrap();
        assert_eq!(Program::new("guide", &program(select, statements), "MF", way).shown(&folder), "no room for the invoice\n", "{way:?}");
        let without = program(&select.replace("\nFILE STATUS IS INVOICE-STATUS.", "."), "WRITE INVOICE");
        let (code, _, errors) = Program::new("without", &without, "MF", way).ran(&folder);
        assert_eq!(code, of_an_error("MF"), "{way:?}: {errors}");
        assert!(errors.contains("failed with the status 9/007"), "{way:?}: {errors}");
    });
}

/// Converted file statuses as the user guide has them, in its three languages: a run whose `extfh.cfg` has CONVERTSTATUS (HRFLRHEXFH0V), or whose
/// variable COBFSTATCONV names a module for a program with the directive of that name (HRCDRHCDIR1W), stops before it does anything, with the
/// messages which the guide has. It runs with the statuses of Micro Focus once the line is gone, and once the variable is not set or the program
/// has the $SET of the guide.
#[test]
fn converted_statuses_of_the_guide_hrcdrhcdir1w_hrflrhexfh0v() {
    let place = Place::new("converted-guide");
    let of_extfh = "not supported: the line \"CONVERTSTATUS=hoststat\" of the file handler configuration file extfh.cfg, as what CONVERTSTATUS does is not done here (HRFLRHEXFH0V)";
    let of_variable = "not supported: the environment variable COBFSTATCONV is hoststat, and T was compiled with the directive COBFSTATCONV: the module which the variable names converts the file statuses (HRCDRHCDIR1W, BKFHFHFSTAS007), and it is not called here; unset the variable, or compile with NOCOBFSTATCONV";
    let guide = |language: &str| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/input/README.md"));
        let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        let section = text.split("<a id=\"converted-file-statuses\"></a>").nth(1).expect("the section on converted file statuses").split("\n## ").nth(1).unwrap();
        for message in [of_extfh.to_string(), of_variable.replace("and T was", "and PAYROLL was")] {
            assert!(section.contains(&format!("`{message}`")), "{language}: {message}");
        }
        let block = |kind: &str| section.split(&format!("```{kind}\n")).nth(1).unwrap().split("\n```").next().unwrap().to_string();
        (block("ini"), block("cobol"), block("toml"))
    };
    let example = guide("");
    assert!(["zh/", "ja/"].iter().all(|l| guide(l) == example));
    let (configuration, set, unset) = example;
    // The guide has the description which names no module.
    let description = unset.replace("COBFSTATCONV = false", "COBFSTATCONV = \"hoststat\"");
    assert_ne!(description, unset);
    let program = |head: &str| source(head, "SEQUENTIAL", "DISPLAY 'BEFORE' OPEN INPUT F PERFORM TELL");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        let [with, by_guide, without] = ["$SET COBFSTATCONV", set.trim(), ""].map(|head| Program::new(head, &program(head), "MF", way));
        let ran = |program: &Program, variable: Option<&str>, described: Option<&str>| {
            let mut c = program.command(&folder);
            c.env_remove("COBFSTATCONV").envs(variable.map(|v| ("COBFSTATCONV", v)));
            if let Some(text) = described {
                let file = folder.join("input.toml");
                fs::write(&file, text).unwrap();
                match way {
                    Way::Run => c.arg("--input").arg(&file),
                    Way::Compiled | Way::Java => c.env("COBALTITE_INPUT", &file),
                };
            }
            let o = output_of(c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
            let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
            (o.status.code(), text(&o.stdout), text(&o.stderr))
        };
        let refuses = |program: &Program, variable: Option<&str>, described: Option<&str>, told: &str| {
            let (code, out, errors) = ran(program, variable, described);
            assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}, {variable:?}, {described:?}: {errors}");
            assert!(errors.contains(told), "{way:?}, {variable:?}, {described:?}: {errors}");
        };
        let runs = |program: &Program, variable: Option<&str>, described: Option<&str>| {
            let (code, out, errors) = ran(program, variable, described);
            assert_eq!((code, out.as_str()), (Some(0), "BEFORE\n35\n"), "{way:?}, {variable:?}, {described:?}: {errors}");
        };
        fs::write(folder.join("extfh.cfg"), format!("{configuration}\n")).unwrap();
        for program in [&with, &by_guide, &without] {
            refuses(program, None, None, of_extfh);
        }
        fs::remove_file(folder.join("extfh.cfg")).unwrap();
        refuses(&with, Some("hoststat"), None, of_variable);
        refuses(&with, None, Some(&description), of_variable);
        // `false` in the description does not take back the variable of the computer.
        refuses(&with, Some("hoststat"), Some(&unset), of_variable);
        runs(&with, None, None);
        runs(&with, Some(""), None);
        runs(&with, None, Some(&unset));
        for program in [&by_guide, &without] {
            runs(program, Some("hoststat"), None);
            runs(program, None, Some(&description));
        }
    });
}

/// Record areas of files while open, as the user guide has them, in its three languages: a program compiled with HOSTFD
/// (HRCDRHCDIR8S) which uses its record area before OPEN, bytes after a shorter record (HRLHLHPDFB02) or bytes which nothing has filled since OPEN stops with the
/// messages which the guide has, until the points are unguaranteed. It runs in the three ways.
#[test]
fn record_areas_of_the_guide_hrcdrhcdir8s() {
    let place = Place::new("hostfd-guide");
    let of_039 = "not supported: FR is used, but the file F is not open (HOSTFD, HRCDRHCDIR8S)";
    let of_040 = "not supported: FB is used, but nothing has filled it since the file F was opened (HOSTFD, HRCDRHCDIR8S)";
    let of_041 = "not supported: FB is used, but READ left it undefined, as the record of F was shorter (HOSTFD, HRLHLHPDFB02)";
    let options = "--unspecified UFI039=unguaranteed --unspecified UFI040=unguaranteed --unspecified UFI041=unguaranteed";
    let guide = |language: &str| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/input/README.md"));
        let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        let section = text
            .split("<a id=\"record-areas-of-files-while-open-micro-focus\"></a>")
            .nth(1)
            .expect("the section on record areas of files while open")
            .split("\n## ")
            .nth(1)
            .unwrap()
            .split("\n<a id=")
            .next()
            .unwrap();
        for message in [of_039, of_040, of_041, options] {
            assert!(section.contains(&format!("`{message}`")), "{language}: {message}");
        }
        section.split("```cobol\n").nth(1).expect("the COBOL example").split("\n```").next().unwrap().to_string()
    };
    let example = guide("");
    assert!(["zh/", "ja/"].iter().all(|l| guide(l) == example), "the examples of the three languages differ");
    let program = |procedure: &str| {
        format!(
            "$SET HOSTFD\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO \"data\" ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
             01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n\
             {procedure}\n    STOP RUN.\n"
        )
    };
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        let ran = |program: &Program| {
            let o = output_of(program.command(&folder).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
            (o.status.code(), String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n"))
        };
        let with = Program::new("hostfd", &program(&example), "MF", way);
        let (code, out, errors) = ran(&with);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}: {errors}");
        assert!(errors.contains(of_039), "{way:?}: {errors}");
        let with_040 = Program::new("hostfd40", &program("OPEN OUTPUT F\n           DISPLAY '[' FB ']'\n           CLOSE F"), "MF", way);
        let (code, out, errors) = ran(&with_040);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}: {errors}");
        assert!(errors.contains(of_040), "{way:?}: {errors}");
        let shorter = program("OPEN OUTPUT F\n           MOVE 'one' TO GR\n           WRITE GR\n           CLOSE F\n           OPEN INPUT F\n           READ F\n           DISPLAY '[' FB ']'\n           CLOSE F")
            .replace("FD F.", "FD F RECORD VARYING FROM 3 TO 6.")
            .replace("WORKING-STORAGE", "01 GR PIC X(3).\nWORKING-STORAGE");
        let (code, out, errors) = ran(&Program::new("hostfd41", &shorter, "MF", way));
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}: {errors}");
        assert!(errors.contains(of_041), "{way:?}: {errors}");
        let without = Program::by("hostfd-both", &program(&example), "MF", way, &["UFI039=unguaranteed", "UFI040=unguaranteed", "UFI041=unguaranteed"]);
        let (code, out, errors) = ran(&without);
        assert_eq!((code, out.as_str()), (Some(0), "[   ]\n"), "{way:?}: {errors}");
        assert!(
            errors.contains("warning: UFI039 unspecified.files.hostfd-file-not-open") && errors.contains("warning: UFI040 unspecified.files.hostfd-after-open"),
            "{way:?}: {errors}"
        );
    });
}

/// With WRITETHROUGH each change is in the file as soon as its statement has ended, so also when the run is killed. It is for the files whose
/// SELECT is after it: "use $SET statements in your source so that the directive is in effect only for the part of the source containing the
/// file's SELECT statement" (deo1742953124871, HRCDRHCDIR7D). A file without it has nothing yet.
#[test]
fn changes_are_in_the_file_at_once_hrcdrhcdir7d_deo1742953124871() {
    let place = Place::new("through-at-once");
    let there = made(&place, INDEXED, "MF");
    parallel::each(&ways(), || (), |_, &way| {
        // It tells first that it has begun, then changes both, and tells it.
        let steps = "OPEN I-O F PERFORM TELL OPEN OUTPUT H MOVE '001' TO K READ F MOVE 'one' TO V REWRITE R WRITE RH FROM 'abc' DISPLAY 'CHANGED' ACCEPT W";
        let both = |first: &str, second: &str| {
            source(first, INDEXED, steps)
                .replace("DATA DIVISION.", &format!("{second}\n    SELECT H ASSIGN TO \"other\".\nDATA DIVISION."))
                .replace("WORKING-STORAGE", "FD H.\n01 RH PIC X(3).\nWORKING-STORAGE")
        };
        for (first, second) in [("$SET WRITETHRU", "$SET NOWRITETHRU"), ("", "$SET WRITETHROUGH"), ("$SET WRITETHROUGH", "")] {
            let what = format!("{first:?}, {second:?}, {way:?}");
            let folder = place.data(&format!("data-{}-{}-{way:?}", first.len(), second.len()), Some(&there));
            let mut holding = Program::new("both", &both(first, second), "MF", way).holding(&folder);
            holding.waits_for("CHANGED");
            let is_through = [first.contains("WRITETHR"), second.contains("SET WRITETHR") || second.is_empty()];
            let has = |name: &str, text: &str| String::from_utf8_lossy(&fs::read(folder.join(name)).unwrap()).contains(text);
            assert_eq!([has("data", "001one"), has("other", "abc")], is_through, "{what}");
            holding.kill();
        }
    });
}

/// An EXTERNAL file is written so if one of its programs which were called has WRITETHROUGH: "later", as without it, can be at once too
/// (yza1742952086742, HRCDRHCDIR7D).
#[cfg(target_os = "linux")]
#[test]
fn an_external_file_writes_through_by_one_program_hrcdrhcdir7d_yza1742952086742() {
    let place = Place::new("through-external");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        std::os::unix::fs::symlink("/dev/full", folder.join("data")).unwrap();
        let program = |head: &str, id: &str, procedure: &str| {
            source(head, "SEQUENTIAL", procedure).replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {id}.")).replace("FD F.", "FD F EXTERNAL.").replace("01 S.", "01 S EXTERNAL.")
        };
        let first = program("", "T", "OPEN OUTPUT F PERFORM TELL MOVE '003new' TO R CALL 'SUB' WRITE R PERFORM TELL CLOSE F PERFORM TELL");
        let second = program("$SET WRITETHROUGH", "SUB", "GOBACK") + "END PROGRAM SUB.\n";
        let (code, out, errors) = Program::new("external", &format!("{first}END PROGRAM T.\n{second}"), "MF", way).ran(&folder);
        assert_eq!((code, out.as_str(), errors.contains("warning:")), (Some(0), "00\n9/007\n00\n", false), "{way:?}: {errors}");
    });
}

/// SORT opens the file of USING, so it finds that another run has it.
#[test]
fn sort_using_a_file_of_another_run_hrlhlhcpro01u019() {
    let place = Place::new("sort");
    let there = made(&place, INDEXED, "MF");
    let sorts = source("", INDEXED_IN_ORDER, "SORT O ON ASCENDING KEY O-VALUE USING F GIVING G DISPLAY 'SORTED'")
        .replace("DATA DIVISION.", "    SELECT O ASSIGN TO \"work\".\n    SELECT G ASSIGN TO \"sorted\".\nDATA DIVISION.")
        .replace("WORKING-STORAGE", "SD O.\n01 RO.\n 02 O-KEY PIC X(3).\n 02 O-VALUE PIC X(3).\nFD G.\n01 RG PIC X(6).\nWORKING-STORAGE");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let sorts = Program::new("sorts", &sorts, "MF", way);
        let holding = Program::new("first", &opening("", INDEXED, "I-O", "ACCEPT W"), "MF", way).holding(&folder);
        let (code, out, errors) = sorts.ran(&folder);
        assert_eq!((code, out.as_str()), (of_an_error("MF"), ""), "{way:?}: {errors}");
        assert!(errors.contains("opening F ") && errors.contains("failed with the status 9/065"), "{way:?}: {errors}");
        holding.end();
        assert_eq!(sorts.shown(&folder), "SORTED\n", "{way:?}");
    });
}

/// CLOSE writes the file to which a symbolic link leads in every dialect, and the link stays one.
#[cfg(unix)]
#[test]
fn a_link_stays_one_in_other_dialects() {
    let place = Place::new("others-link");
    let there = made(&place, INDEXED, "GC");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        fs::write(folder.join("real"), &there).unwrap();
        std::os::unix::fs::symlink("real", folder.join("data")).unwrap();
        assert_eq!(Program::new("updates", &opening("", INDEXED, "I-O", &changing(1, "one")), "GC", way).shown(&folder), "00\n00\n00\n00\n", "{way:?}");
        assert!(folder.join("data").is_symlink(), "{way:?}");
        assert!(String::from_utf8_lossy(&fs::read(folder.join("real")).unwrap()).contains("001one"), "{way:?}");
        assert_eq!(names(&folder), ["data", "real"], "{way:?}");
    });
}

/// A record of a relative or indexed file which another run has locked: READ and REWRITE of the other run have 9/068, the READ with the record in
/// its area and the position still at it (BKFHFHSHAFS010, BKFHFHSHAFS012, HRLHLHPDFB03, HRLHLHPDFB07); REWRITE and the end of the run release
/// the lock, and the last run writes what the others changed. Every way beside every way.
#[test]
fn a_record_of_a_keyed_file_locked_by_another_run_bkfhfhshafs010_bkfhfhshafs012_hrlhlhpdfb03_hrlhlhpdfb07() {
    let place = Place::new("keyed-lock");
    let orgs = [INDEXED, RELATIVE];
    let there: Vec<(&str, Vec<u8>)> = orgs.iter().map(|&org| (org, made(&place, org, "MF"))).collect();
    let cases: Vec<(&str, Way, Way)> = orgs.iter().flat_map(|&org| pairs().into_iter().map(move |(one, two)| (org, one, two))).collect();
    parallel::each(&cases, || (), |_, &(org, one, two)| {
        let what = format!("{}: {one:?} beside {two:?}", &org[..3]);
        let there = &there.iter().find(|t| t.0 == org).unwrap().1;
        let folder = place.data(&format!("data-{}-{one:?}-{two:?}", &org[..3]), Some(there));
        let head = format!("{org} LOCK MODE IS AUTOMATIC");
        let holds = opening("", &head, "I-O", "MOVE '001' TO K MOVE 1 TO N READ F PERFORM TELL DISPLAY 'has' ACCEPT W MOVE 'one' TO V REWRITE R PERFORM TELL");
        let reads = opening("", &head, "I-O", "MOVE '001' TO K MOVE 1 TO N READ F PERFORM TELL MOVE '001' TO K MOVE 1 TO N MOVE 'two' TO V REWRITE R PERFORM TELL");
        let (holds, reads) = (Program::new("holds", &holds, "MF", one), Program::new("reads", &reads, "MF", two));
        let holding = holds.having(&folder);
        let second = reads.holding(&folder);
        assert_eq!(second.rest(), "9/068\n9/068\n00\n", "{what}");
        assert_eq!(holding.end(), "00\n00\n", "{what}");
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("001one") && data.contains("002old") && !data.contains("001two"), "{what}: {data}");
        assert_eq!(names(&folder), ["data"], "{what}");
    });
}

/// READ WITH WAIT (HRLHLHPDFB03), and each READ with RETRYLOCK (HRCDRHCDIR5P, HRFLRHEXFH1T), waits for the lock of another run on a relative or
/// indexed file, and gives the record as that one left it; every way beside every way.
#[test]
fn a_read_of_a_keyed_file_waits_for_another_run_hrlhlhpdfb03_hrcdrhcdir5p_hrflrhexfh1t() {
    let place = Place::new("keyed-waits");
    let there = made(&place, INDEXED, "MF");
    let kinds = [
        ("wait", "", "LOCK MODE IS MANUAL", "I-O", "WITH WAIT"),
        ("retry", "$SET RETRYLOCK", "LOCK MODE IS AUTOMATIC", "I-O", ""),
        ("input", "$SET RETRYLOCK", "LOCK MODE IS MANUAL", "INPUT", ""),
    ];
    let next: Vec<Program> = ways().into_iter().map(|way| Program::new("next", &opening("", INDEXED, "I-O", "CONTINUE"), "MF", way)).collect();
    let cases: Vec<_> = pairs().into_iter().flat_map(|pair| kinds.map(|kind| (pair, kind))).collect();
    parallel::each(&cases, || (), |_, &((one, two), (kind, head, clause, mode, phrase))| {
        let name = format!("{kind}-{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let holds = Program::new(&name, &opening("", &format!("{INDEXED} LOCK MODE IS AUTOMATIC"), "I-O", "MOVE '001' TO K MOVE 1 TO N READ F DISPLAY 'has' ACCEPT W MOVE 'new' TO V REWRITE R PERFORM TELL"), "MF", one);
        let waits = Program::new(&name, &opening(head, &format!("{INDEXED} {clause}"), mode, &format!("MOVE '001' TO K MOVE 1 TO N ACCEPT W READ F {phrase} PERFORM TELL DISPLAY V ACCEPT W")), "MF", two);
        let holding = holds.having(&folder);
        let mut waiting = waits.holding(&folder);
        waiting.go_on();
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(waiting.child.try_wait().unwrap().is_none(), "{name}: it did not wait");
        assert_eq!(holding.end(), "00\n00\n", "{name}");
        assert_eq!(waiting.end(), "00\nnew\n00\n", "{name}");
        // It closed the file after the other one.
        if mode == "INPUT" {
            // A reader which closes the file last leaves the changes beside it, and the next run which can write puts them into the data file.
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{name}");
            assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{name}");
            assert_eq!(next.iter().find(|n| n.way == two).unwrap().shown(&folder), "00\n00\n", "{name}");
        }
        assert_eq!(names(&folder), ["data"], "{name}");
        assert!(String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).contains("001new"), "{name}");
    });
}

/// Each READ goes by the last RETRYLOCK or NORETRYLOCK before it (HRCDRHCDIR5P, "$SET: Any"; HHBUCHCOMP08): of two for one file, one waits for the lock of
/// another run (HRFLRHEXFH1T), and the other one has 9/068; each organization, both orders, every way beside every way.
#[test]
fn each_read_waits_by_its_own_retrylock_hrcdrhcdir5p_hhbuchcomp08_hrflrhexfh1t() {
    let place = Place::new("own-retrylock");
    let orgs = ["SEQUENTIAL", INDEXED_IN_ORDER, "RELATIVE ACCESS SEQUENTIAL"];
    let there = orgs.map(|org| made(&place, org, "MF"));
    let cases: Vec<_> = (0..orgs.len()).flat_map(|org| pairs().into_iter().flat_map(move |pair| [true, false].map(|waits_first| (org, pair, waits_first)))).collect();
    parallel::each(&cases, || (), |_, &(org, (one, two), waits_first)| {
        let name = format!("{}-{one:?}-{two:?}-{waits_first}", &orgs[org][..3]);
        let folder = place.data(&format!("data-{name}"), Some(&there[org]));
        let organization = format!("{} LOCK MODE IS AUTOMATIC", orgs[org]);
        let (first, second) = if waits_first { ("RETRYLOCK", "NORETRYLOCK") } else { ("NORETRYLOCK", "RETRYLOCK") };
        let reads = format!("ACCEPT W\n$SET {first}\nREAD F PERFORM TELL DISPLAY R ACCEPT W\n$SET {second}\nREAD F PERFORM TELL DISPLAY R");
        let holds = Program::new(&name, &opening("", &organization, "I-O", "READ F DISPLAY 'has' ACCEPT W READ F DISPLAY 'next' ACCEPT W"), "MF", one);
        let reads = Program::new(&name, &opening("", &organization, "I-O", &reads), "MF", two);
        let mut holding = holds.having(&folder);
        let mut reading = reads.holding(&folder);
        // What it displayed before is written by its ACCEPT, and not while it waits.
        reading.go_on();
        // Whether it still runs while the other one keeps the record.
        let waits = |reading: &mut Holding| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            assert!(reading.child.try_wait().unwrap().is_none(), "{name}: it did not wait");
        };
        if waits_first {
            waits(&mut reading);
            // It frees the first record and locks the second one.
            holding.go_on();
            holding.waits_for("next");
            assert_eq!(reading.waits_for("001old"), "00\n001old\n", "{name}");
            assert_eq!(reading.end(), "9/068\n002old\n00\n", "{name}");
            assert_eq!(holding.end(), "00\n", "{name}");
        } else {
            assert_eq!(reading.waits_for("001old"), "9/068\n001old\n", "{name}");
            reading.go_on();
            waits(&mut reading);
            holding.go_on();
            holding.waits_for("next");
            assert_eq!(reading.rest(), "00\n001old\n00\n", "{name}");
            assert_eq!(holding.end(), "00\n", "{name}");
        }
        assert_eq!(names(&folder), ["data"], "{name}");
    });
}

/// Something else has the name of the file of changes beside a relative or indexed file: no OPEN of any mode removes it or changes it, the data file has what the
/// run wrote, and a run of Micro Focus tells it once. One which shares the file tells that it has no locks for records (HRLHLHPDFA07).
#[test]
fn something_else_with_the_name_of_the_changes_stays_hrlhlhpdfa07() {
    const FOREIGN: &str = "data.cobaltite-records, beside the file F (data), is not a file of changes of Cobaltite, and stays as it is";
    assert!(["", "zh/", "ja/"].map(guide).iter().all(|text| text.contains("`is not a file of changes of Cobaltite, and stays as it is`")));
    let place = Place::new("foreign");
    let mut all = Vec::new();
    for way in ways() {
        for org in [INDEXED_IN_ORDER, RELATIVE_IN_ORDER] {
            MODES.iter().for_each(|mode| all.push((way, org, "MF", "", *mode)));
            ["I-O", "OUTPUT"].iter().for_each(|mode| all.push((way, org, "MF", "$SET AUTOLOCK", *mode)));
            ["I-O", "OUTPUT"].iter().for_each(|mode| all.push((way, org, "GC", "", *mode)));
        }
    }
    let kinds = [(INDEXED_IN_ORDER, "MF"), (RELATIVE_IN_ORDER, "MF"), (INDEXED_IN_ORDER, "GC"), (RELATIVE_IN_ORDER, "GC")];
    let data = kinds.map(|(org, dialect)| made(&place, org, dialect));
    parallel::each(&all, || (), |_, &(way, org, dialect, head, mode)| {
        let what = format!("{way:?} {dialect} {head} {org} {mode}");
        let there = &data[kinds.iter().position(|k| *k == (org, dialect)).unwrap()];
        let folder = place.data(&format!("data-{way:?}-{dialect}-{}-{mode}-{}", &org[..3], !head.is_empty()), Some(there));
        fs::write(folder.join("data.cobaltite-records"), "text").unwrap();
        let then = match mode {
            "I-O" => "READ F MOVE 'new' TO V REWRITE R PERFORM TELL",
            "INPUT" => "READ F PERFORM TELL",
            _ => "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL",
        };
        let (code, out, errors) = Program::new("foreign", &opening(head, org, mode, then), dialect, way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n"), "{what}: {errors}");
        let warnings: Vec<&str> = errors.lines().filter(|l| l.starts_with("warning: ")).collect();
        match (dialect, head, mode) {
            ("GC", ..) => assert!(warnings.is_empty(), "{what}: {errors}"),
            (_, "$SET AUTOLOCK", "I-O") => assert!(warnings.len() == 1 && warnings[0].contains(": no locks for records can be had at "), "{what}: {errors}"),
            _ => assert!(warnings.len() == 1 && warnings[0].ends_with(FOREIGN), "{what}: {errors}"),
        }
        let bytes = fs::read(folder.join("data")).unwrap();
        assert_eq!(bytes.windows(3).any(|w| w == b"new"), mode != "INPUT", "{what}");
        assert_eq!(fs::read(folder.join("data.cobaltite-records")).unwrap(), b"text", "{what}");
        assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{what}");
    });
}

/// A file of changes which this run may not read can have changes which are not in the data file: no OPEN of any mode, organization and dialect opens the
/// file, and both stay as they are, so that no old record is read (HRLHLHPDFA07). With the permission the next run finds the changes.
#[cfg(unix)]
#[test]
fn changes_which_cannot_be_read_refuse_the_open_hrlhlhpdfa07() {
    use std::os::unix::fs::PermissionsExt;
    const UNREADABLE: &str = "cannot be read, and it can have changes which are not in the file yet";
    assert!(["", "zh/", "ja/"].map(guide).iter().all(|text| text.contains(&format!("`{UNREADABLE}`"))));
    let place = Place::new("unreadable");
    let may_read = |path: &Path, may: bool| fs::set_permissions(path, fs::Permissions::from_mode(if may { 0o644 } else { 0 })).unwrap();
    let probe = place.0.join("probe");
    fs::write(&probe, "text").unwrap();
    may_read(&probe, false);
    if fs::read(&probe).is_ok() {
        eprintln!("Skipped: the user of the tests may read every file.");
        return;
    }
    let orgs = [INDEXED_IN_ORDER, RELATIVE_IN_ORDER, "SEQUENTIAL"];
    let mut all = Vec::new();
    for way in ways() {
        for org in orgs {
            MODES.iter().for_each(|mode| all.push((way, org, "MF", "", *mode)));
            all.push((way, org, "MF", "$SET AUTOLOCK", "I-O"));
            all.push((way, org, "MF", "$SET AUTOLOCK", "INPUT"));
            ["INPUT", "I-O"].iter().for_each(|mode| all.push((way, org, "GC", "", *mode)));
        }
    }
    let kinds: Vec<_> = ["MF", "GC"].iter().flat_map(|dialect| orgs.map(|org| (org, *dialect))).collect();
    let data: Vec<Vec<u8>> = kinds.iter().map(|(org, dialect)| made(&place, org, dialect)).collect();
    parallel::each(&all, || (), |_, &(way, org, dialect, head, mode)| {
        let what = format!("{way:?} {dialect} {head} {org} {mode}");
        let there = &data[kinds.iter().position(|k| *k == (org, dialect)).unwrap()];
        let folder = place.data(&format!("data-{way:?}-{dialect}-{}-{mode}-{}", &org[..3], !head.is_empty()), Some(there));
        let side = folder.join("data.cobaltite-records");
        fs::write(&side, "cobrec1\n\0\0\0\0\0\0\0\x01").unwrap();
        may_read(&side, false);
        let (code, out, errors) = Program::new("unreadable", &opening(head, org, mode, "CONTINUE"), dialect, way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{what}: {errors}");
        assert!(errors.contains(&format!("not supported: OPEN {mode} of the file F (data): ")) && errors.contains(&format!("data.cobaltite-records {UNREADABLE}: ")), "{what}: {errors}");
        assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{what}");
        may_read(&side, true);
        assert_eq!((&fs::read(folder.join("data")).unwrap(), fs::read(&side).unwrap().as_slice()), (there, &b"cobrec1\n\0\0\0\0\0\0\0\x01"[..]), "{what}");
    });
    // The changes of a killed run.
    parallel::each(&ways(), || (), |_, &way| {
        for (org, there) in [(INDEXED, &data[0]), (RELATIVE, &data[1])] {
            let writes = opening("$SET AUTOLOCK", org, "I-O", "MOVE '003new' TO R MOVE '003' TO K MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
            let reads = Program::new("reads", &opening("", org, "I-O", "MOVE '003' TO K MOVE 3 TO N READ F PERFORM TELL DISPLAY R"), "MF", way);
            let folder = place.data(&format!("data-killed-{}-{way:?}", &org[..3]), Some(there));
            Program::new("writes", &writes, "MF", way).having(&folder).kill();
            let side = folder.join("data.cobaltite-records");
            may_read(&side, false);
            let (code, out, errors) = reads.ran(&folder);
            assert!((code, out.as_str()) == (Some(3), "") && errors.contains(UNREADABLE), "{org} {way:?}: {out} {errors}");
            may_read(&side, true);
            assert_eq!(reads.shown(&folder), "00\n00\n003new\n00\n", "{org} {way:?}");
        }
    });
}

/// A run which is killed keeps what it wrote before: the change is in the side file beside the data, a half entry at its end is cut off, and the
/// next run reads it, writes the data file and removes the side file (HRLHLHPDFA07).
#[test]
fn a_killed_run_keeps_the_changes_of_a_keyed_file_hrlhlhpdfa07() {
    let place = Place::new("keyed-killed");
    for org in [INDEXED, RELATIVE] {
        let there = made(&place, org, "MF");
        let name = &org[..3];
        for way in ways() {
            let folder = place.data(&format!("data-{name}-{way:?}"), Some(&there));
            let writes = opening("$SET AUTOLOCK", org, "I-O", "MOVE '003new' TO R MOVE '003' TO K MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
            let holding = Program::new("writes", &writes, "MF", way).having(&folder);
            holding.kill();
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{name} {way:?}");
            let side = folder.join("data.cobaltite-records");
            let bytes = fs::read(&side).unwrap();
            assert!(bytes.starts_with(b"cobrec2\n"), "{name} {way:?}");
            // Half an entry after them is cut off.
            let mut with_half = bytes.clone();
            with_half.extend([2u8, 0, 0, 0, 0, 0, 0, 0, 1]);
            fs::write(&side, &with_half).unwrap();
            let reads = opening("", org, "I-O", "MOVE '003' TO K MOVE 3 TO N READ F PERFORM TELL DISPLAY R");
            let (code, out, errors) = Program::new("reads", &reads, "MF", way).ran(&folder);
            assert_eq!((code, out.as_str()), (Some(0), "00\n00\n003new\n00\n"), "{name} {way:?}: {errors}");
            assert!(String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).contains("003new"), "{name} {way:?}");
            // The marks of the killed run are empty and nobody has a lock on them. A run which does not share the file does not look at them, and the
            // next one which shares it as the killed one did removes them.
            assert_eq!(names(&folder), ["data", "data.cobaltite-shared", "data.cobaltite-writes"], "{name} {way:?}");
            let shares = opening("$SET AUTOLOCK", org, "I-O", "CONTINUE");
            assert_eq!(Program::new("shares", &shares, "MF", way).shown(&folder), "00\n00\n", "{name} {way:?}");
            assert_eq!(names(&folder), ["data"], "{name} {way:?}");
        }
    }
}

/// Two files of a run have one relative or indexed file, one I-O and one INPUT, and the one which only reads is closed last: the changes of the other one
/// are in the data file then too, and nothing stays beside it (HRLHLHCPRO01U019, HRLHLHPDF209).
#[test]
fn a_reader_of_the_run_which_is_closed_last_saves_the_changes_hrlhlhcpro01u019_hrlhlhpdf209() {
    let place = Place::new("keyed-reader-last");
    let all: Vec<_> = ways().into_iter().flat_map(|way| [INDEXED, RELATIVE].map(|org| (way, org))).collect();
    let data = [INDEXED, RELATIVE].map(|org| made(&place, org, "MF"));
    parallel::each(&all, || (), |_, &(way, org)| {
        let name = format!("{}-{way:?}", &org[..3]);
        let folder = place.data(&format!("data-{name}"), Some(&data[usize::from(org == RELATIVE)]));
        let clause = |org: &str| format!("{org} LOCK MODE IS AUTOMATIC");
        let changes = "OPEN I-O F PERFORM TELL OPEN INPUT G PERFORM TELL MOVE '001new' TO R MOVE 1 TO N REWRITE R PERFORM TELL";
        let g = if org == RELATIVE { "RELATIVE ACCESS SEQUENTIAL" } else { "INDEXED ACCESS SEQUENTIAL RECORD KEY KG" };
        let program = |then: &str| {
            let text = with_g(&source("", &clause(org), &format!("{changes} {then}"))).replace("RELATIVE ACCESS SEQUENTIAL FILE STATUS", &format!("{} FILE STATUS", clause(g)));
            Program::new("both", &text, "MF:VC-2.3-U2", way)
        };
        for (i, then) in ["CLOSE F PERFORM TELL READ G DISPLAY RG CLOSE G PERFORM TELL", "READ G DISPLAY RG CLOSE G PERFORM TELL CLOSE F PERFORM TELL"].iter().enumerate() {
            fs::write(folder.join("data"), &data[usize::from(org == RELATIVE)]).unwrap();
            let (code, out, errors) = program(then).ran(&folder);
            let shown = if i == 0 { "00\n00\n00\n00\n001new\n00\n" } else { "00\n00\n00\n001new\n00\n00\n" };
            assert_eq!((code, out.as_str()), (Some(0), shown), "{name} {i}: {errors}");
            let bytes = fs::read(folder.join("data")).unwrap();
            assert!(bytes.windows(6).any(|w| w == b"001new") && !bytes.windows(6).any(|w| w == b"001old"), "{name} {i}");
            assert_eq!(names(&folder), ["data"], "{name} {i}");
        }
    });
}

/// A run was killed after CLOSE put the changes into the data file and before it removed them, or while the next one began again with that data file and had
/// cut the entries: each way finds by the header that the data file has them, applies nothing again and removes what is beside it (HRLHLHPDFA07).
#[test]
fn a_data_file_which_has_the_changes_beside_it_already_hrlhlhpdfa07() {
    let place = Place::new("keyed-has-changes");
    // As `sum` of run_records.
    let sum = |bytes: &[u8]| bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    for org in [INDEXED, RELATIVE] {
        let there = made(&place, org, "MF");
        let name = &org[..3];
        let first = place.data(&format!("data-left-{name}"), Some(&there));
        let writes = opening("$SET AUTOLOCK", org, "I-O", "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
        Program::new("writes", &writes, "MF", Way::Run).having(&first).kill();
        let side = first.join("data.cobaltite-records");
        let mut with_entries = fs::read(&side).unwrap();
        let state = |bytes: &[u8]| [(bytes.len() as u64).to_be_bytes(), sum(bytes).to_be_bytes()].concat();
        let at = with_entries.windows(16).position(|w| w == state(&there)).expect("the state before the changes") + 16;
        let list = |head: &str| opening(head, org, "I-O", "MOVE '003' TO K MOVE 3 TO N READ F PERFORM TELL DISPLAY R");
        assert_eq!(Program::new("list", &list(""), "MF", Way::Run).shown(&first), "00\n00\n003new\n00\n", "{name}");
        let changed = fs::read(first.join("data")).unwrap();
        with_entries[at..at + 16].copy_from_slice(&state(&changed));
        let cut = with_entries[..at + 16].to_vec();
        for way in ways() {
            for (i, beside) in [&with_entries, &cut].into_iter().enumerate() {
                for head in ["", "$SET AUTOLOCK"] {
                    let folder = place.data(&format!("data-{name}-{way:?}-{i}-{}", head.len()), Some(&changed));
                    fs::write(folder.join("data.cobaltite-records"), beside).unwrap();
                    let (code, out, errors) = Program::new("list", &list(head), "MF", way).ran(&folder);
                    assert_eq!((code, out.as_str()), (Some(0), "00\n00\n003new\n00\n"), "{name} {way:?} {i} {head}: {errors}");
                    assert_eq!(fs::read(folder.join("data")).unwrap(), changed, "{name} {way:?} {i} {head}");
                    assert_eq!(names(&folder), ["data"], "{name} {way:?} {i} {head}");
                }
            }
        }
    }
}

/// CLOSE on a full disk leaves the changes in the side file, and the next run writes them into the data file: the status is 9/007
/// (BKFHFHFSTAS008), and it is told once that the changes could not be saved.
#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_at_close_leaves_the_changes_of_a_keyed_file_bkfhfhfstas008() {
    let place = Place::new("keyed-full");
    for org in [INDEXED, RELATIVE] {
        let there = made(&place, org, "MF");
        let name = &org[..3];
        for way in ways() {
            let folder = place.data(&format!("data-{name}-{way:?}"), Some(&there));
            let updates = opening("$SET AUTOLOCK", org, "I-O", &changing(1, "one"));
            let (code, out, errors) = Program::new("updates", &updates, "MF", way).ran_on_a_full_disk(&folder);
            assert_eq!((code, out.as_str(), unsaved(&errors)), (Some(0), "00\n00\n00\n9/007\n", 1), "{name} {way:?}: {errors}");
            assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{name} {way:?}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{name} {way:?}");
            let list = opening("", org, "I-O", "MOVE '001' TO K MOVE 1 TO N READ F PERFORM TELL DISPLAY R");
            let (code, out, errors) = Program::new("list", &list, "MF", way).ran(&folder);
            assert_eq!((code, out.as_str()), (Some(0), "00\n00\n001one\n00\n"), "{name} {way:?}: {errors}");
            assert!(String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).contains("001one"), "{name} {way:?}");
            assert_eq!(names(&folder), ["data"], "{name} {way:?}");
        }
    }
}

/// Between runs two files which describe the records differently do not open together (HRLHLHPDFA07), and a run of another dialect refuses
/// the changes in the side file which a killed run of Micro Focus left, which it cannot apply; one of Micro Focus applies them.
#[test]
fn changes_beside_a_keyed_file_which_another_run_cannot_take_hrlhlhpdfa07() {
    let place = Place::new("keyed-side");
    let there = made(&place, RELATIVE, "MF");
    parallel::each(&ways().iter().enumerate().collect::<Vec<_>>(), || (), |_, &(i, way)| {
        // A run holding the file, beside one which describes the records longer.
        let folder = place.data(&format!("data-diff-{i}"), Some(&there));
        let head = format!("{RELATIVE} LOCK MODE IS AUTOMATIC");
        let holds = opening("", &head, "I-O", "ACCEPT W");
        let longer = opening("", &head, "I-O", "CONTINUE").replace("02 V PIC X(3)", "02 V PIC X(9)");
        let (holds, longer) = (Program::new("holds", &holds, "MF", *way), Program::new("longer", &longer, "MF", *way));
        let holding = holds.holding(&folder);
        let (code, out, errors) = longer.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?}: {errors}");
        assert!(errors.contains("which another run has open") && errors.contains("do not describe its records in the same way, in the keys"), "{way:?}: {errors}");
        assert_eq!(holding.end(), "00\n", "{way:?}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
    for language in ["", "zh/", "ja/"] {
        let guide = guide(language);
        assert!(guide.contains("has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them"), "{language}");
        assert!(guide.contains("does not have the length and checksum"), "{language}");
    }
    // A killed run of Micro Focus leaves its change; each way of a program of GnuCOBOL does not read the old data, and one of Micro Focus applies it.
    let first = place.data("data-left", Some(&there));
    let writes = opening("$SET AUTOLOCK", RELATIVE, "I-O", "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
    Program::new("writes", &writes, "MF", Way::Run).having(&first).kill();
    let side_bytes = fs::read(first.join("data.cobaltite-records")).unwrap();
    let data_bytes = fs::read(first.join("data")).unwrap();
    let all = ways();
    let cases: Vec<_> = all.iter().enumerate().collect();
    parallel::each(&cases, || (), |_, &(i, way)| {
        let name = format!("{i}-{way:?}");
        let folder = place.data(&format!("data-pending-{name}"), Some(&data_bytes));
        fs::write(folder.join("data.cobaltite-records"), &side_bytes).unwrap();
        let gc = opening("", RELATIVE, "INPUT", "CONTINUE");
        let (code, out, errors) = Program::new("gc", &gc, "GC", *way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{name} GC: {errors}");
        assert!(errors.contains("has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them"), "{name} GC: {errors}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), data_bytes, "{name} GC");
        // Micro Focus reads the change of the killed run, and then the data file is whole.
        let list = opening("", RELATIVE, "I-O", "MOVE 3 TO N READ F PERFORM TELL DISPLAY R");
        let (code, out, errors) = Program::new("list", &list, "MF", *way).ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n003new\n00\n"), "{name}: {errors}");
        assert!(String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).contains("003new"), "{name}");
        assert_eq!(names(&folder), ["data"], "{name}");
        assert_eq!(Program::new("gc", &gc, "GC", *way).shown(&folder), "00\n00\n", "{name}");
        // A data file which fits neither state of the side file is refused too, by this dialect and by Micro Focus.
        let corrupted = place.data(&format!("data-corrupt-{name}"), Some(&data_bytes));
        fs::write(corrupted.join("data.cobaltite-records"), &side_bytes).unwrap();
        let mut changed = data_bytes.clone();
        let at = changed.windows(3).position(|w| w == b"old").unwrap();
        changed[at + 1] = b'L';
        fs::write(corrupted.join("data"), &changed).unwrap();
        for (dialect, source) in [
            ("MF", opening("", RELATIVE, "I-O", "CONTINUE")),
            ("MF", opening("$SET AUTOLOCK", RELATIVE, "I-O", "CONTINUE")),
            ("GC", gc.clone()),
        ] {
            let (code, out, errors) = Program::new("fix", &source, dialect, *way).ran(&corrupted);
            assert_eq!((code, out.as_str()), (Some(3), ""), "{name} {dialect} corrupt: {errors}");
            assert!(errors.contains("the data file does not have the length and checksum which it had when the changes in ") && errors.contains("were written, so they cannot be applied"), "{name} {dialect} corrupt: {errors}");
            assert_eq!(fs::read(corrupted.join("data")).unwrap(), changed, "{name} {dialect} corrupt");
        }
    });
}



/// A full entry with a wrong checksum beside the data is refused with the side file named, by Micro Focus (plain and shared) and by GnuCOBOL
/// (HRLHLHPDFA07); nothing is changed.
#[test]
fn a_wrong_checksum_of_the_side_file_hrlhlhpdfa07() {
    let place = Place::new("keyed-checksum");
    let there = made(&place, RELATIVE, "MF");
    let first = place.data("data-left", Some(&there));
    let writes = opening("$SET AUTOLOCK", RELATIVE, "I-O", "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
    Program::new("writes", &writes, "MF", Way::Run).having(&first).kill();
    let side_bytes = fs::read(first.join("data.cobaltite-records")).unwrap();
    let data_bytes = fs::read(first.join("data")).unwrap();
    let mut bad = side_bytes.clone();
    *bad.last_mut().unwrap() ^= 1;
    let all = ways();
    let cases: Vec<_> = all.iter().enumerate().collect();
    parallel::each(&cases, || (), |_, &(i, way)| {
        let name = format!("{i}-{way:?}");
        let folder = place.data(&format!("data-bad-{name}"), Some(&data_bytes));
        fs::write(folder.join("data.cobaltite-records"), &bad).unwrap();
        for (dialect, source) in [
            ("MF", opening("", RELATIVE, "I-O", "CONTINUE")),
            ("MF", opening("$SET AUTOLOCK", RELATIVE, "I-O", "CONTINUE")),
            ("GC", opening("", RELATIVE, "INPUT", "CONTINUE")),
        ] {
            let (code, out, errors) = Program::new("opens", &source, dialect, *way).ran(&folder);
            assert_eq!((code, out.as_str()), (Some(3), ""), "{name} {dialect}: {errors}");
            assert!(errors.contains("cannot be read") && errors.contains("data.cobaltite-records"), "{name} {dialect}: {errors}");
            assert!(!errors.contains("does not have the length and checksum"), "{name} {dialect}: {errors}");
            if dialect == "GC" {
                assert!(errors.contains("a full entry has a wrong checksum, or the bytes are not entries"), "{name} {dialect}: {errors}");
            }
            assert_eq!(fs::read(folder.join("data")).unwrap(), data_bytes, "{name} {dialect}");
            // Bytes 8 to 15 count the runs which came and can replace records.
            let now = fs::read(folder.join("data.cobaltite-records")).unwrap();
            assert_eq!((&now[..8], &now[16..]), (&bad[..8], &bad[16..]), "{name} {dialect}");
        }
    });
}

/// A shared reader does not cut a half entry from the side file at READ, where it has the gate together with others; who has the gate alone does it, at
/// CLOSE (HRLHLHPDFA07).
#[test]
fn a_shared_reader_leaves_a_half_entry_uncut_hrlhlhpdfa07() {
    let place = Place::new("keyed-half");
    let there = made(&place, RELATIVE_IN_ORDER, "MF");
    for way in ways() {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let head = format!("{RELATIVE_IN_ORDER} LOCK MODE IS AUTOMATIC");
        let writes = opening("$SET AUTOLOCK", &head, "I-O", "READ F PERFORM TELL MOVE 'one' TO V REWRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
        let reads = opening("$SET AUTOLOCK", &head, "INPUT", "ACCEPT W READ F PERFORM TELL DISPLAY 'read' ACCEPT W");
        let (writes, reads) = (Program::new("writes", &writes, "MF", Way::Run), Program::new("reads", &reads, "MF", way));
        let writing = writes.having(&folder);
        let side = folder.join("data.cobaltite-records");
        let before = fs::read(&side).unwrap();
        let mut read = reads.holding(&folder);
        let mut with_half = before.clone();
        with_half.extend([1u8; 10]);
        fs::write(&side, &with_half).unwrap();
        read.go_on();
        read.waits_for("read");
        assert_eq!(fs::read(&side).unwrap(), with_half, "{way:?}: the shared reader cut the half entry");
        assert_eq!(read.end(), "00\n", "{way:?}");
        assert_eq!(writing.end(), "00\n", "{way:?}");
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("001one"), "{way:?}: {data}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
    }
}

/// A side file which cannot be read at READ, WRITE or START is refused before that statement does anything, naming the statement (HRLHLHPDFA07);
/// run, compiled and Java the same.
#[test]
fn a_side_file_error_at_read_write_and_start_hrlhlhpdfa07() {
    let place = Place::new("keyed-side-error");
    let there = made(&place, RELATIVE, "MF");
    let first = place.data("data-left", Some(&there));
    let writes = opening("$SET AUTOLOCK", RELATIVE, "I-O", "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
    Program::new("writes", &writes, "MF", Way::Run).having(&first).kill();
    let side_bytes = fs::read(first.join("data.cobaltite-records")).unwrap();
    let data_bytes = fs::read(first.join("data")).unwrap();
    // A relative file without keys: header 16 + 13 + 32 bytes, then the entries.
    let entry = side_bytes[61..].to_vec();
    assert!(!entry.is_empty() && entry.len() == 35);
    let all: Vec<_> = ways().into_iter().flat_map(|way| [("READ", way), ("WRITE", way), ("START", way)]).collect();
    parallel::each(&all, || (), |_, &(statement, way)| {
        let name = format!("{statement}-{way:?}");
        let folder = place.data(&format!("data-{name}"), Some(&data_bytes));
        let side = folder.join("data.cobaltite-records");
        fs::write(&side, &side_bytes).unwrap();
        let procedure = match statement {
            "READ" => "ACCEPT W MOVE 1 TO N READ F PERFORM TELL",
            "WRITE" => "ACCEPT W MOVE '004new' TO R MOVE 4 TO N WRITE R PERFORM TELL",
            _ => "ACCEPT W MOVE 1 TO N START F KEY = N PERFORM TELL",
        };
        let program = opening("$SET AUTOLOCK", RELATIVE, "I-O", procedure);
        let holder = Program::new("run", &program, "MF", way).holding_with(&folder, Stdio::piped());
        let mut bad_entry = entry.clone();
        *bad_entry.last_mut().unwrap() ^= 1;
        let mut bytes = fs::read(&side).unwrap();
        bytes.extend(bad_entry);
        fs::write(&side, &bytes).unwrap();
        let (code, out, errors) = holder.refused();
        assert_eq!((code, out.as_str()), (Some(3), ""), "{name}: {errors}");
        assert!(errors.contains(&format!("not supported: {statement} of a record of the file F: the changes beside the data file cannot be read: ")), "{name}: {errors}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), data_bytes, "{name}");
        assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{name}");
    });
}

/// Leftover entries of a side file which describes the records in another way are refused with the same message whether another run is there or not
/// (HRLHLHPDFA07); the message quotes the guide. The data file has no record of its keys: with that the OPEN looks at the keys before.
#[test]
fn leftover_entries_of_another_description_hrlhlhpdfa07() {
    const TEXT: &str = "describes the records in another way, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed";
    for language in ["", "zh/", "ja/"] {
        assert!(guide(language).contains(TEXT), "{language}");
    }
    let place = Place::new("keyed-description-left");
    let keys_v = "INDEXED ACCESS DYNAMIC RECORD KEY V";
    let keys_k = "INDEXED ACCESS DYNAMIC RECORD KEY K";
    let there = b"001AAA002BBB";
    let first = place.data("data-left", Some(there));
    let longer = opening("$SET AUTOLOCK", &format!("{keys_v} LOCK MODE IS AUTOMATIC"), "I-O", "MOVE '003CCC' TO R WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
    Program::new("longer", &longer, "MF", Way::Run).having(&first).kill();
    let side_bytes = fs::read(first.join("data.cobaltite-records")).unwrap();
    assert!(side_bytes.starts_with(b"cobrec2\n"));
    for way in ways() {
        for (kind, head) in [("plain", ""), ("shared", "$SET AUTOLOCK")] {
            let folder = place.data(&format!("data-{kind}-{way:?}"), Some(there));
            fs::write(folder.join("data.cobaltite-records"), &side_bytes).unwrap();
            let program = opening(head, keys_k, "I-O", "CONTINUE");
            let (code, out, errors) = Program::new("opens", &program, "MF", way).ran(&folder);
            assert_eq!((code, out.as_str()), (Some(3), ""), "{kind} {way:?}: {errors}");
            assert!(errors.contains(TEXT), "{kind} {way:?}: {errors}");
            assert!(!errors.contains("which another run has open"), "{kind} {way:?}: {errors}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{kind} {way:?}");
            assert_eq!(names(&folder), ["data", "data.cobaltite-records"], "{kind} {way:?}");
        }
    }
}


/// A run which opens a relative or indexed file after another run has changed it reads the entries beside the data; the last run writes them into
/// the data file (HRLHLHPDFA07). Every way beside every way.
#[test]
fn a_run_that_comes_later_reads_the_side_file_hrlhlhpdfa07() {
    let place = Place::new("keyed-later");
    let there = made(&place, INDEXED, "MF");
    let cases = pairs();
    parallel::each(&cases, || (), |_, &(one, two)| {
        let folder = place.data(&format!("data-{one:?}-{two:?}"), Some(&there));
        let head = format!("{INDEXED} LOCK MODE IS AUTOMATIC");
        let writes = opening("", &head, "I-O", "MOVE '003new' TO R MOVE '003' TO K MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
        let reads = opening("", &head, "I-O", "MOVE '003' TO K MOVE 3 TO N READ F PERFORM TELL DISPLAY R");
        let (writes, reads) = (Program::new("writes", &writes, "MF", one), Program::new("reads", &reads, "MF", two));
        let holding = writes.having(&folder);
        let (code, out, errors) = reads.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n003new\n00\n"), "{one:?} {two:?}: {errors}");
        assert_eq!(holding.end(), "00\n", "{one:?} {two:?}");
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("003new") && data.contains("001old"), "{one:?} {two:?}: {data}");
        assert_eq!(names(&folder), ["data"], "{one:?} {two:?}");
    });
}

/// A second SELECT of the same relative file in a run does not free the record which another run has locked (BKFHFHSHAFS010, HRLHLHPDFB03).
#[test]
fn a_second_select_does_not_free_the_lock_of_another_run_bkfhfhshafs010_hrlhlhpdfb03() {
    let place = Place::new("keyed-second-select");
    let there = made(&place, RELATIVE_IN_ORDER, "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let head = format!("{RELATIVE_IN_ORDER} LOCK MODE IS AUTOMATIC");
        let procedure = "OPEN I-O F PERFORM TELL READ F PERFORM TELL OPEN INPUT G PERFORM TELL DISPLAY 'has' ACCEPT W CLOSE G PERFORM TELL CLOSE F PERFORM TELL";
        let first = with_g(&source("", &head, procedure)).replace(
            "ORGANIZATION RELATIVE ACCESS SEQUENTIAL FILE STATUS S.",
            "ORGANIZATION RELATIVE ACCESS SEQUENTIAL LOCK MODE IS AUTOMATIC FILE STATUS S.",
        );
        // The RELATIVE KEY has the number of the record already, so that UFI037 is not asked.
        let second = opening("", &format!("{RELATIVE_IN_ORDER} LOCK MODE IS MANUAL"), "INPUT", "MOVE 1 TO N READ F PERFORM TELL");
        let (first, second) = (Program::new("first", &first, "MF", way), Program::new("second", &second, "MF", way));
        let holding = first.having(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n9/068\n00\n"), "{way:?}: {errors}");
        holding.end();
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
}

/// Two descriptions of one relative file in one run share its records and its changes beside it: closing the first leaves the other able to change
/// and close it, and the data file has everything, also the changes of a killed run which were there (HRCDRHCDIR1F).
#[test]
fn two_descriptions_of_one_keyed_file_with_left_changes_hrcdrhcdir1f() {
    let place = Place::new("keyed-two-descriptions");
    let there = made(&place, RELATIVE_IN_ORDER, "MF");
    let first = place.data("data-left", Some(&there));
    let writes = opening("$SET AUTOLOCK", RELATIVE, "I-O", "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
    Program::new("writes", &writes, "MF", Way::Run).having(&first).kill();
    let side_bytes = fs::read(first.join("data.cobaltite-records")).unwrap();
    let data_bytes = fs::read(first.join("data")).unwrap();
    for way in ways() {
        let folder = place.data(&format!("data-{way:?}"), Some(&data_bytes));
        fs::write(folder.join("data.cobaltite-records"), &side_bytes).unwrap();
        let text = with_g(&source("", RELATIVE_IN_ORDER, "OPEN INPUT F PERFORM TELL OPEN I-O G PERFORM TELL CLOSE F PERFORM TELL READ G PERFORM TELL MOVE 'new' TO VG REWRITE RG PERFORM TELL CLOSE G PERFORM TELL"));
        let program = Program::by("both", &text, "MF:OC-4.1", way, &["UFI024=unguaranteed"]);
        let (code, out, errors) = program.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n00\n00\n00\n"), "{way:?}: {errors}");
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("001new") && data.contains("002old") && data.contains("003new"), "{way:?}: {data}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
    }
}

/// The point UFI037 between runs: a READ NEXT of a relative record which another run has locked, whose RELATIVE KEY has not its number
/// (HRLHLHPDFB03). The first use of the item is refused, and a run which does not use it goes on. Its value is that the item stays; UFI033 and UFI035 are asked between runs too (HRCDRHCDIR1F, HRLHLHPDFB03).
#[test]
fn unsettled_locks_of_another_run_keyed_ufi033_ufi035_ufi037_hrlhlhpdfb03() {
    let place = Place::new("keyed-unsettled");
    let there = made(&place, INDEXED_IN_ORDER, "MF");
    let they: Vec<u8> = made(&place, RELATIVE_IN_ORDER, "MF");
    let ways = ways();
    let all: Vec<_> = ways.iter().enumerate().collect();
    parallel::each(&all, || (), |_, &(i, way)| {
        // UFI033: I-O with SHARING only beside one which locks records: refused at OPEN, accepted opens.
        let folder = place.data(&format!("data-033-{i}"), Some(&there));
        let first = opening("", &format!("{INDEXED_IN_ORDER} SHARING WITH ALL OTHER"), "I-O", "DISPLAY 'has' ACCEPT W");
        let second = opening("", &format!("{INDEXED_IN_ORDER} LOCK MODE IS AUTOMATIC"), "I-O", "READ F PERFORM TELL");
        let accepted = Program::by("second", &second, "MF", *way, &["UFI033=unguaranteed"]);
        let (first, second) = (Program::new("first", &first, "MF", *way), Program::new("second", &second, "MF", *way));
        let holding = first.having(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{way:?} UFI033: {errors}");
        assert!(errors.contains("which another run has open") && errors.contains("UFI033"), "{way:?} UFI033: {errors}");
        assert_eq!(accepted.shown(&folder), "00\n00\n00\n", "{way:?} UFI033 accepted");
        holding.end();
        assert_eq!(names(&folder), ["data"], "{way:?} UFI033");

        // UFI035: a lock of a file which locks one record stays in doubt after a statement which failed.
        let folder = place.data(&format!("data-035-{i}"), Some(&there));
        let first = opening("", &format!("{INDEXED_IN_ORDER} LOCK MODE IS AUTOMATIC"), "I-O", "READ F READ F READ F DISPLAY 'has' ACCEPT W");
        let second = opening("", &format!("{INDEXED_IN_ORDER} LOCK MODE IS AUTOMATIC"), "I-O", "READ F READ F PERFORM TELL");
        let accepted = Program::by("second", &second, "MF", *way, &["UFI035=unguaranteed"]);
        let (first, second) = (Program::new("first", &first, "MF", *way), Program::new("second", &second, "MF", *way));
        let holding = first.having(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), "00\n"), "{way:?} UFI035: {errors}");
        assert!(errors.contains("as it is not known whether another run still has it locked") && errors.contains("UFI035"), "{way:?} UFI035: {errors}");
        assert_eq!(accepted.shown(&folder), "00\n00\n00\n", "{way:?} UFI035 accepted");
        holding.end();
        assert_eq!(names(&folder), ["data"], "{way:?} UFI035");

        // UFI037: READ NEXT of a relative file finds the record which another run has locked, and the RELATIVE KEY has another number.
        let folder = place.data(&format!("data-037-{i}"), Some(&they));
        let first = opening("", &format!("{RELATIVE_IN_ORDER} LOCK MODE IS AUTOMATIC"), "I-O", "READ F DISPLAY 'has' ACCEPT W");
        let second = opening("", &format!("{RELATIVE_IN_ORDER} LOCK MODE IS MANUAL"), "INPUT", "MOVE 0 TO N READ F PERFORM TELL DISPLAY N");
        let accepted = Program::by("second", &second, "MF", *way, &["UFI037=unguaranteed"]);
        let unused = Program::new("unused", &second.replace("DISPLAY N ", ""), "MF", *way);
        let global = opening("", &format!("{RELATIVE_IN_ORDER} LOCK MODE IS MANUAL"), "INPUT", "MOVE 0 TO N READ F PERFORM TELL").replace("01 N PIC", "01 N GLOBAL PIC");
        let global = Program::new("global", &global, "MF", *way);
        let (first, second) = (Program::new("first", &first, "MF", *way), Program::new("second", &second, "MF", *way));
        let holding = first.having(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), "00\n9/068\n"), "{way:?} UFI037: {errors}");
        assert!(errors.contains("N is used, but READ NEXT or PREVIOUS of the file F came to a locked record (9/068)") && errors.contains("UFI037"), "{way:?} UFI037: {errors}");
        assert_eq!(unused.shown(&folder), "00\n9/068\n00\n", "{way:?} UFI037 without a use");
        assert_eq!(accepted.shown(&folder), "00\n9/068\n000\n00\n", "{way:?} UFI037 accepted");
        // Where the uses of the item are not followed the READ is refused, and its text names the run.
        let (code, out, errors) = global.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), "00\n"), "{way:?} UFI037 at the READ: {errors}");
        let text = "READ NEXT or PREVIOUS of the file F, whose next record another run has locked, as its RELATIVE KEY has another number (UFI037 ";
        assert!(errors.contains(text), "{way:?} UFI037 at the READ: {errors}");
        holding.end();
        assert_eq!(names(&folder), ["data"], "{way:?} UFI037");

        // UFI034: READ WITH IGNORE LOCK of an AUTOMATIC file locks the record with a doubt which another run asks.
        let folder = place.data(&format!("data-034-{i}"), Some(&there));
        let first = opening("", &format!("{INDEXED_IN_ORDER} LOCK MODE IS AUTOMATIC"), "I-O", "READ F WITH IGNORE LOCK DISPLAY 'has' ACCEPT W");
        let second = opening("", &format!("{INDEXED_IN_ORDER} LOCK MODE IS AUTOMATIC"), "I-O", "READ F PERFORM TELL");
        let accepted = Program::by("second", &second, "MF", *way, &["UFI034=unguaranteed"]);
        let (first, second) = (Program::new("first", &first, "MF", *way), Program::new("second", &second, "MF", *way));
        let holding = first.having(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), "00\n"), "{way:?} UFI034: {errors}");
        assert!(errors.contains("as it is not known whether another run still has it locked") && errors.contains("UFI034"), "{way:?} UFI034: {errors}");
        assert_eq!(accepted.shown(&folder), "00\n00\n00\n", "{way:?} UFI034 accepted");
        holding.end();
        assert_eq!(names(&folder), ["data"], "{way:?} UFI034");
    });
}

/// UFI028 between runs: another run deleted the record after the READ, and the REWRITE with sequential access is refused by default and has
/// the status 23 with unguaranteed (HRLHLHPDFB07, HRLHLHPDF80B).
#[test]
fn a_record_deleted_by_another_run_keyed_ufi028_hrlhlhpdfb07_hrlhlhpdf80b() {
    let place = Place::new("keyed-ufi028");
    let there = made(&place, INDEXED_IN_ORDER, "MF");
    let head = format!("{INDEXED_IN_ORDER} LOCK MODE IS MANUAL");
    let cases: Vec<_> = pairs().into_iter().enumerate().collect();
    parallel::each(&cases, || (), |_, &(n, (one, two))| {
        let name = format!("{n}-{one:?}-{two:?}");
        let folder = place.data(&format!("data-{name}"), Some(&there));
        let first = opening("", &head, "I-O", "READ F PERFORM TELL DISPLAY 'has' ACCEPT W MOVE 'x' TO V REWRITE R PERFORM TELL");
        let second = opening("", &head, "I-O", "READ F DELETE F PERFORM TELL");
        let accepted = Program::by("first", &first, "MF", one, &["UFI028=unguaranteed"]);
        let (first, second) = (Program::new("first", &first, "MF", one), Program::new("second", &second, "MF", two));
        let mut holding = first.holding_with(&folder, Stdio::piped());
        holding.waits_for("has");
        assert_eq!(second.shown(&folder), "00\n00\n00\n", "{name}");
        let refused = holding.refused();
        assert_eq!((refused.0, refused.1.as_str()), (Some(3), ""), "{name}: {}", refused.2);
        assert!(refused.2.contains("as another file deleted it meanwhile") && refused.2.contains("UFI028"), "{name}: {}", refused.2);
        let folder2 = place.data(&format!("data2-{name}"), Some(&there));
        let holding2 = accepted.having(&folder2);
        assert_eq!(second.shown(&folder2), "00\n00\n00\n", "{name} accepted");
        assert_eq!(holding2.end(), "23\n00\n", "{name} accepted");
        let finish = opening("", &head, "I-O", "CONTINUE");
        assert_eq!(Program::new("finish", &finish, "MF", one).shown(&folder), "00\n00\n", "{name} finish");
        assert_eq!(Program::new("finish", &finish, "MF", one).shown(&folder2), "00\n00\n", "{name} finish 2");
        let list = opening("", &head, "INPUT", "READ F PERFORM TELL DISPLAY R");
        assert_eq!(Program::new("list", &list, "MF", one).shown(&folder), "00\n00\n002old\n00\n", "{name}");
        assert_eq!(Program::new("list", &list, "MF", one).shown(&folder2), "00\n00\n002old\n00\n", "{name} 2");
    });
}

/// UFI036 between runs: UNLOCK of one SELECT of the run unit leaves another SELECT's lock on the same path in doubt
/// (HRLHLHPDFC0A, BKFHFHSHAFS011); its value is that the lock is free.
#[test]
fn unlock_of_another_select_between_runs_keyed_ufi036_hrlhlhpdfc0a() {
    let place = Place::new("keyed-ufi036");
    let there = made(&place, RELATIVE_IN_ORDER, "MF");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let head = format!("{RELATIVE_IN_ORDER} LOCK MODE IS AUTOMATIC");
        let procedure = "OPEN I-O F PERFORM TELL OPEN I-O G PERFORM TELL READ F PERFORM TELL UNLOCK G DISPLAY 'has' ACCEPT W CLOSE G PERFORM TELL CLOSE F PERFORM TELL";
        let first = with_g(&source("", &head, procedure)).replace(
            "ORGANIZATION RELATIVE ACCESS SEQUENTIAL FILE STATUS S.",
            "ORGANIZATION RELATIVE ACCESS SEQUENTIAL LOCK MODE IS AUTOMATIC FILE STATUS S.",
        );
        let second = opening("", &head, "I-O", "READ F PERFORM TELL");
        let accepted = Program::by("second", &second, "MF", way, &["UFI036=unguaranteed"]);
        let (first, second) = (Program::new("first", &first, "MF", way), Program::new("second", &second, "MF", way));
        let holding = first.having(&folder);
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), "00\n"), "{way:?}: {errors}");
        assert!(errors.contains("as it is not known whether another run still has it locked") && errors.contains("UFI036"), "{way:?}: {errors}");
        assert_eq!(accepted.shown(&folder), "00\n00\n00\n", "{way:?} accepted");
        holding.end();
        assert_eq!(names(&folder), ["data"], "{way:?}");
    });
}

/// F and G of one program, both the file at `data` with this organization, G without a clause.
fn with_both(org: &str, clause: &str, procedure: &str) -> String {
    let g = if org == RELATIVE { "RELATIVE ACCESS SEQUENTIAL" } else { "INDEXED ACCESS SEQUENTIAL RECORD KEY KG" };
    with_g(&source("", &format!("{org} {clause}"), procedure)).replace("ORGANIZATION RELATIVE ACCESS SEQUENTIAL FILE STATUS", &format!("ORGANIZATION {g} FILE STATUS"))
}

const F_FOR_ALL: &str = "OPEN INPUT SHARING WITH ALL OTHER F PERFORM TELL";
const G_FOR_READERS: &str = "OPEN INPUT G PERFORM TELL";
/// The run has G open, which lets nobody write, and F, which lets all, and closes G: F was opened after G, or closed and opened again while G was open.
const F_BESIDE_G: [(&str, &[&str]); 2] =
    [("after", &[G_FOR_READERS, F_FOR_ALL, "CLOSE G PERFORM TELL"]), ("again", &[F_FOR_ALL, G_FOR_READERS, "CLOSE F PERFORM TELL", F_FOR_ALL, "CLOSE G PERFORM TELL"])];

/// SHARING WITH ALL OTHER "allows concurrent access to a file through other file connectors specifying input, I-O, or extend mode", also of "different run
/// units" (Sharing Mode, HRLHLHCPRO01U019; table of OPEN, HRLHLHPDFA07): F reads what another run has changed since, also where it has its records together with G,
/// which no other run could change the file beside. Every way beside every way; with the changes of a killed run beside the data file each beside itself.
#[test]
fn a_second_select_reads_the_changes_of_another_run_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let place = Place::new("keyed-second-reads");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    let left = orgs.map(|org| {
        let folder = place.data(&format!("left-{}", &org[..3]), Some(&there[usize::from(org == RELATIVE)]));
        let writes = opening("$SET AUTOLOCK", org, "I-O", "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
        Program::new("left", &writes, "MF", Way::Run).having(&folder).kill();
        fs::read(folder.join("data.cobaltite-records")).unwrap()
    });
    let mut cases = Vec::new();
    for org in orgs {
        for (kind, opens) in F_BESIDE_G {
            cases.extend(pairs().into_iter().map(|(one, two)| (org, kind, opens, one, two, false)));
            cases.extend(ways().into_iter().map(|way| (org, kind, opens, way, way, true)));
        }
    }
    parallel::each(&cases, || (), |_, &(org, kind, opens, one, two, has_left)| {
        let what = format!("{}-{kind}-{one:?}-{two:?}{}", &org[..3], if has_left { "-left" } else { "" });
        let which = usize::from(org == RELATIVE);
        let folder = place.data(&what, Some(&there[which]));
        if has_left {
            fs::write(folder.join("data.cobaltite-records"), &left[which]).unwrap();
        }
        let third = if has_left { "MOVE '003' TO K MOVE 3 TO N READ F PERFORM TELL DISPLAY R" } else { "" };
        let reads = format!("{} DISPLAY 'has' ACCEPT W MOVE '001' TO K MOVE 1 TO N READ F PERFORM TELL DISPLAY R {third} CLOSE F PERFORM TELL", opens.join(" "));
        let reads = Program::new(&what, &with_both(org, "", &reads), "MF", one);
        let changes = opening("", &format!("{org} LOCK MODE IS AUTOMATIC"), "I-O", &changing(1, "new"));
        let changes = Program::new(&what, &changes, "MF", two);
        let next = Program::new(&what, &opening("", org, "I-O", "CONTINUE"), "MF", two);

        let holding = reads.having(&folder);
        assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n", "{what}");
        assert_eq!(holding.end(), if has_left { "00\n001new\n00\n003new\n00\n" } else { "00\n001new\n00\n" }, "{what}");
        // The changes stay beside the data file until one closes it which can write.
        assert_eq!(fs::read(folder.join("data")).unwrap(), there[which], "{what}");
        assert_eq!(next.shown(&folder), "00\n00\n", "{what}");
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("001new") && data.contains("002old") && data.contains("003new") == has_left, "{what}: {data}");
    });
}

/// Something else than a run removes the file beside the data, while G has records of which a part is only there: F, which is opened again and would read on in it,
/// is refused, and does not go on without the changes (HRLHLHCPRO01U019, HRLHLHPDFA07). The guide has the message.
#[cfg(unix)]
#[test]
fn a_second_select_whose_changes_were_removed_is_refused_hrlhlhcpro01u019_hrlhlhpdfa07() {
    const MESSAGE: &str = "they are gone, as something else removed the file";
    for language in ["", "zh/", "ja/"] {
        assert!(guide(language).contains(&format!("| `{MESSAGE}` |")), "{language}");
    }
    let place = Place::new("keyed-second-gone");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    let cases: Vec<_> = ways().into_iter().flat_map(|way| orgs.map(|org| (way, org))).collect();
    parallel::each(&cases, || (), |_, &(way, org)| {
        let what = format!("{}-{way:?}", &org[..3]);
        let folder = place.data(&what, Some(&there[usize::from(org == RELATIVE)]));
        let steps = format!(
            "{F_FOR_ALL} DISPLAY 'has' ACCEPT W MOVE '001' TO K MOVE 1 TO N READ F PERFORM TELL DISPLAY R {G_FOR_READERS} CLOSE F PERFORM TELL DISPLAY 'closed' ACCEPT W {F_FOR_ALL}"
        );
        let first = Program::new(&what, &with_both(org, "", &steps), "MF", way);
        let writes = Program::new(&what, &opening("", &format!("{org} LOCK MODE IS AUTOMATIC"), "I-O", &changing(1, "new")), "MF", way);
        let mut holding = first.holding_with(&folder, Stdio::piped());
        holding.waits_for("has");
        assert_eq!(writes.shown(&folder), "00\n00\n00\n00\n", "{what}");
        holding.go_on();
        holding.waits_for("001new");
        holding.waits_for("closed");
        fs::remove_file(folder.join("data.cobaltite-records")).unwrap();
        let (code, out, errors) = holding.refused();
        assert_eq!((code, out.as_str()), (Some(3), ""), "{what}: {errors}");
        assert!(errors.contains("not supported: OPEN INPUT of the file F (data): the changes in ") && errors.contains(&format!(" cannot be read: {MESSAGE}")), "{what}: {errors}");
    });
}

/// The same, but another run has made the file anew: the CLOSE of the run whose changes were in it tells that they are lost, with the status 30, and leaves both files to
/// the other run, which has read the data file without them (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[test]
fn changes_whose_file_was_removed_and_made_anew_are_told_hrlhlhcpro01u019_hrlhlhpdfa07() {
    const MESSAGE: &str = "which had them, and the file was opened or changed without them since";
    for language in ["", "zh/", "ja/"] {
        assert!(guide(language).contains(&format!("| `{MESSAGE}` |")), "{language}");
    }
    let place = Place::new("keyed-second-anew");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    let cases: Vec<_> = ways().into_iter().flat_map(|way| orgs.map(|org| (way, org))).collect();
    parallel::each(&cases, || (), |_, &(way, org)| {
        let what = format!("{}-{way:?}", &org[..3]);
        let there = &there[usize::from(org == RELATIVE)];
        let folder = place.data(&what, Some(there));
        let writes = "OPEN I-O H PERFORM TELL MOVE '001new' TO RH MOVE 1 TO N REWRITE RH PERFORM TELL CLOSE H PERFORM TELL";
        let steps = format!("{F_FOR_ALL} {writes} {G_FOR_READERS} {CLOSE_F} DISPLAY 'closed' ACCEPT W {CLOSE_G}");
        let first = Program::new(&what, &with_h(org, LOCK_MODE, &with_both(org, "", &steps)), "MF", way);
        let other = Program::new(&what, &with_both(org, "", &format!("{F_FOR_ALL} DISPLAY 'has' ACCEPT W {READ_F} {CLOSE_F}")), "MF", way);
        let mut holding = first.holding_with(&folder, Stdio::piped());
        holding.waits_for("closed");
        let side = folder.join("data.cobaltite-records");
        fs::remove_file(&side).unwrap();
        let beside = other.having(&folder);
        let (code, out, errors) = holding.refused();
        assert_eq!((code, out.as_str(), unsaved_g(&errors)), (Some(0), "30\n", 1), "{what}: {errors}");
        assert!(errors.contains(MESSAGE), "{what}: {errors}");
        assert!(side.exists() && fs::read(folder.join("data")).unwrap() == *there, "{what}");
        assert_eq!(beside.end(), "00\n001old\n00\n", "{what}");
    });
}

fn unsaved_g(errors: &str) -> usize {
    errors.matches("warning: the file G (data) could not be saved, so the changes made to it since OPEN are lost: something else removed ").count()
}

/// The same with a run B which has the removed file too, and has written to the data file before: it closes last and does not write the lost changes over those of the third
/// run either, also when that has ended and has removed its own file, and tells that they are lost. So does the first run, if the third one has made its file before that
/// closes (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[test]
fn lost_changes_are_not_written_over_those_of_another_run_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let place = Place::new("keyed-second-over");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    let cases: Vec<_> = ways().into_iter().flat_map(|way| orgs.map(|org| (way, org))).flat_map(|(way, org)| ["before", "after", "ended"].map(|kind| (way, org, kind))).collect();
    parallel::each(&cases, || (), |_, &(way, org, kind)| {
        let what = format!("{}-{kind}-{way:?}", &org[..3]);
        let folder = place.data(&what, Some(&there[usize::from(org == RELATIVE)]));
        let program = |steps: &str| Program::new(&what, &with_h(org, LOCK_MODE, &with_both(org, "", steps)), "MF", way);
        let writes = |n: u32, text: &str| format!("OPEN I-O H PERFORM TELL MOVE '00{n}{text}' TO RH MOVE {n} TO N REWRITE RH PERFORM TELL");
        let last = program(&format!("OPEN I-O H PERFORM TELL {F_FOR_ALL} CLOSE H PERFORM TELL DISPLAY 'has' ACCEPT W {CLOSE_F}"));
        let first = program(&format!("{F_FOR_ALL} {} CLOSE H PERFORM TELL {G_FOR_READERS} {CLOSE_F} DISPLAY 'has' ACCEPT W {CLOSE_G}", writes(1, "new")));
        let third = program(&format!("{F_FOR_ALL} DISPLAY 'has' ACCEPT W {} DISPLAY 'wrote' ACCEPT W CLOSE H PERFORM TELL {CLOSE_F}", writes(2, "two")));

        let mut last_one = last.holding_with(&folder, Stdio::piped());
        last_one.waits_for("has");
        let mut first_one = first.holding_with(&folder, Stdio::piped());
        first_one.waits_for("has");
        fs::remove_file(folder.join("data.cobaltite-records")).unwrap();
        // While the first one has G nobody can write. Without another file in the place of the removed one its changes can still be saved by the last one.
        let (mut third_one, ended) = match kind {
            "before" => (third.having(&folder), first_one.refused()),
            _ => {
                let ended = first_one.refused();
                (third.having(&folder), ended)
            }
        };
        let (code, out, errors) = ended;
        let is_told = kind == "before";
        assert_eq!((code, out.as_str(), unsaved_g(&errors)), (Some(0), if is_told { "30\n" } else { "00\n" }, usize::from(is_told)), "{what}: {errors}");
        third_one.go_on();
        third_one.waits_for("wrote");
        let (rest, ended) = match kind {
            "ended" => (third_one.end(), last_one.refused()),
            _ => {
                let ended = last_one.refused();
                (third_one.end(), ended)
            }
        };
        assert_eq!(rest, "00\n00\n", "{what}");
        let (code, out, errors) = ended;
        assert_eq!((code, out.as_str()), (Some(0), "30\n"), "{what}: {errors}");
        assert!(errors.contains("warning: the file F (data) could not be saved") && errors.contains("the file was opened or changed without them since"), "{what}: {errors}");
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("001old") && data.contains("002two"), "{what}: {data}");
        assert_eq!(names(&folder), ["data"], "{what}");
    });
}

/// As long as G is open, whose INPUT without a clause shares with readers only, another run cannot write (HRLHLHCPRO01U019, HRLHLHPDFA07), whatever F does meanwhile:
/// also when F was closed, opened again and closed before G. Nothing stays beside the data file, also where the run ends with both open.
#[test]
fn a_second_select_leaves_nothing_beside_the_file_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let place = Place::new("keyed-second-ends");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    let steps = |all: &[&str]| all.join(" ");
    let kinds = [
        ("stops", steps(&[F_FOR_ALL, G_FOR_READERS, "DISPLAY 'has' ACCEPT W"]), ""),
        ("stops-other", steps(&[G_FOR_READERS, F_FOR_ALL, "DISPLAY 'has' ACCEPT W"]), ""),
        (
            "before",
            steps(&[F_FOR_ALL, G_FOR_READERS, "CLOSE F PERFORM TELL", F_FOR_ALL, "CLOSE F PERFORM TELL DISPLAY 'has' ACCEPT W READ G PERFORM TELL DISPLAY RG CLOSE G PERFORM TELL"]),
            "00\n001old\n00\n",
        ),
    ];
    let cases: Vec<_> = ways().into_iter().flat_map(|way| orgs.map(|org| (way, org))).flat_map(|(way, org)| kinds.iter().map(move |kind| (way, org, kind))).collect();
    parallel::each(&cases, || (), |_, (way, org, (kind, procedure, rest))| {
        let what = format!("{}-{kind}-{way:?}", &org[..3]);
        let folder = place.data(&what, Some(&there[usize::from(*org == RELATIVE)]));
        let first = Program::new(&what, &with_both(org, "", procedure), "MF", *way);
        let writes = Program::new(&what, &opening("", &format!("{org} LOCK MODE IS AUTOMATIC"), "I-O", &changing(1, "new")), "MF", *way);
        let holding = first.having(&folder);
        assert_eq!(writes.shown(&folder), "9/065\n", "{what}");
        assert_eq!(holding.end(), *rest, "{what}");
        assert_eq!(names(&folder), ["data"], "{what}");
        assert_eq!(writes.shown(&folder), "00\n00\n00\n00\n", "{what}");
        assert_eq!(names(&folder), ["data"], "{what}");
    });
}

/// EXTEND of a relative file with SHARING WITH ALL OTHER beside two other runs, one for INPUT which shares with all and one without a clause, which shares with
/// readers only: that one keeps it out, so by the table it is 9/065 (HRLHLHPDFA07) and not the point UFI025, whichever of the two was first.
#[test]
fn extend_beside_two_readers_of_which_one_shares_with_readers_hrlhlhpdfa07() {
    let place = Place::new("three-runs");
    let there = made(&place, RELATIVE, "MF");
    let text = |open: &str, then: &str| source("", RELATIVE_IN_ORDER, &format!("OPEN {open} PERFORM TELL IF S1 = '0' {then} CLOSE F PERFORM TELL END-IF"));
    let ways = ways();
    parallel::each(&[0, 1], || (), |_, &i| {
        let folder = place.data(&format!("data-{i}"), Some(&there));
        let mut opens = ["INPUT F", "INPUT SHARING WITH ALL OTHER F"];
        opens.rotate_left(i);
        let readers = opens.map(|open| Program::new("reader", &text(open, "ACCEPT W"), "MF", ways[i % ways.len()]));
        let extend = source("", &format!("{RELATIVE_IN_ORDER} LOCK MODE IS AUTOMATIC"), "OPEN EXTEND SHARING WITH ALL OTHER F PERFORM TELL");
        let extends: Vec<Program> = ways.iter().map(|way| Program::new("extends", &extend, "MF", *way)).collect();
        let holding = readers.each_ref().map(|r| r.holding(&folder));
        for extends in &extends {
            let (code, out, errors) = extends.ran(&folder);
            assert_eq!((code, out.as_str()), (Some(0), "9/065\n"), "{i} {:?}: {errors}", extends.way);
        }
        for reader in holding {
            assert_eq!(reader.end(), "00\n", "{i}");
        }
        assert_eq!(names(&folder), ["data"], "{i}");
    });
}

/// A third file H of the program at `data`, with this clause.
fn with_h(org: &str, clause: &str, source: &str) -> String {
    let h = if org == RELATIVE { RELATIVE } else { "INDEXED ACCESS DYNAMIC RECORD KEY KH" };
    source
        .replace("DATA DIVISION.", &format!("    SELECT H ASSIGN TO \"data\" ORGANIZATION {h} {clause} FILE STATUS S.\nDATA DIVISION."))
        .replace("WORKING-STORAGE", "FD H.\n01 RH.\n 02 KH PIC X(3).\n 02 VH PIC X(3).\nWORKING-STORAGE")
}

const LOCK_MODE: &str = "LOCK MODE IS AUTOMATIC";
const H_FOR_ALL: &str = "OPEN INPUT SHARING WITH ALL OTHER H PERFORM TELL";
const CLOSE_F: &str = "CLOSE F PERFORM TELL";
const CLOSE_G: &str = "CLOSE G PERFORM TELL";
const READ_F: &str = "MOVE '001' TO K MOVE 1 TO N READ F PERFORM TELL DISPLAY R";
const READ_H: &str = "MOVE '001' TO KH MOVE 1 TO N READ H PERFORM TELL DISPLAY RH";

/// Up to three files of a run have one relative or indexed file, opened and closed in several orders, by SHARING of the OPEN or of the SELECT, or by LOCK MODE, with COMMIT,
/// ROLLBACK and UNLOCK between, and with STOP RUN or CANCEL in the place of CLOSE (HRLHLHPDF808, HRLHLHPDFB06, HRLHLHPDFC0A, HRLHLHPDF805): the one which shares with all
/// always reads what another run has changed, also if that one was killed after it, and nothing of either run is lost (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[test]
fn files_of_one_run_in_every_order_read_the_changes_of_another_run_hrlhlhcpro01u019_hrlhlhpdfa07_hrlhlhpdf805() {
    let place = Place::new("keyed-orders");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    const PLAIN_F: &str = "OPEN INPUT F PERFORM TELL";
    const FREES: &str = "COMMIT ROLLBACK UNLOCK F";
    const H_WRITES: &str = "OPEN I-O H PERFORM TELL MOVE '002' TO KH MOVE 2 TO N READ H PERFORM TELL MOVE 'two' TO VH REWRITE RH PERFORM TELL";
    const READ_F_2: &str = "MOVE '002' TO K MOVE 2 TO N READ F PERFORM TELL DISPLAY R";
    let new = "00\n001new\n00\n";
    // The clause of F, what the run does before the other one changes a record, what after that, and what it displays then.
    let cases: Vec<(&str, &str, Vec<&str>, Vec<&str>, &str)> = vec![
        ("three", "", vec![G_FOR_READERS, F_FOR_ALL, H_FOR_ALL, CLOSE_G, CLOSE_F], vec![READ_H, "CLOSE H PERFORM TELL"], new),
        ("three-g-last", "", vec![F_FOR_ALL, G_FOR_READERS, H_FOR_ALL, CLOSE_F, CLOSE_G], vec![READ_H, "CLOSE H PERFORM TELL"], new),
        ("three-later", "", vec![F_FOR_ALL, G_FOR_READERS, CLOSE_F, H_FOR_ALL, CLOSE_G], vec![READ_H, "CLOSE H PERFORM TELL"], new),
        ("g-twice", "", vec![G_FOR_READERS, F_FOR_ALL, CLOSE_G, G_FOR_READERS, CLOSE_F, F_FOR_ALL, CLOSE_G], vec![READ_F, CLOSE_F], new),
        ("select", "SHARING WITH ALL OTHER", vec![G_FOR_READERS, PLAIN_F, CLOSE_G], vec![READ_F, CLOSE_F], new),
        ("lock-mode", LOCK_MODE, vec![F_FOR_ALL, G_FOR_READERS, CLOSE_F, PLAIN_F, CLOSE_G], vec![READ_F, CLOSE_F], new),
        ("frees", LOCK_MODE, vec![G_FOR_READERS, PLAIN_F, CLOSE_G, FREES], vec![FREES, READ_F, CLOSE_F], new),
        ("stop", "", vec![G_FOR_READERS, F_FOR_ALL, CLOSE_G], vec![READ_F], "00\n001new\n"),
        ("killed", "", vec![F_FOR_ALL, G_FOR_READERS, CLOSE_F, F_FOR_ALL, CLOSE_G], vec![READ_F, CLOSE_F], new),
        ("cancel", "", vec!["CALL 'SUB'", F_FOR_ALL, "CANCEL 'SUB'"], vec![READ_F, CLOSE_F], new),
        ("writes", "", vec![G_FOR_READERS, F_FOR_ALL, CLOSE_G, H_WRITES], vec![READ_F, READ_F_2, "CLOSE H PERFORM TELL", CLOSE_F], "00\n001new\n00\n002two\n00\n00\n"),
        ("writes-again", "", vec![F_FOR_ALL, G_FOR_READERS, CLOSE_F, F_FOR_ALL, CLOSE_G, H_WRITES], vec![READ_F, READ_F_2, CLOSE_F], "00\n001new\n00\n002two\n00\n"),
    ];
    let all: Vec<_> = ways().into_iter().flat_map(|way| orgs.map(|org| (way, org))).flat_map(|(way, org)| cases.iter().map(move |case| (way, org, case))).collect();
    parallel::each(&all, || (), |_, &(way, org, (kind, clause, before, after, shown))| {
        let what = format!("{}-{kind}-{way:?}", &org[..3]);
        let which = usize::from(org == RELATIVE);
        let folder = place.data(&what, Some(&there[which]));
        let procedure = format!("{} DISPLAY 'has' ACCEPT W {}", before.join(" "), after.join(" "));
        let mut reads = with_h(org, LOCK_MODE, &with_both(org, clause, &procedure));
        if *kind == "cancel" {
            let sub = source("", org, "OPEN INPUT F PERFORM TELL").replace("PROGRAM-ID. T.", "PROGRAM-ID. SUB.").replace("STOP RUN", "GOBACK");
            reads = format!("{reads}END PROGRAM T.\n{}\nEND PROGRAM SUB.\n", sub.trim());
        }
        let reads = Program::new(&what, &reads, "MF", way);
        let then = if *kind == "killed" { "DISPLAY 'has' ACCEPT W" } else { "" };
        let changes = Program::new(&what, &opening("", &format!("{org} {LOCK_MODE}"), "I-O", &format!("{} {then}", changing(1, "new"))), "MF", way);
        let next = Program::new(&what, &opening("", org, "I-O", "CONTINUE"), "MF", way);

        let holding = reads.having(&folder);
        match *kind {
            "killed" => changes.having(&folder).kill(),
            _ => assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n", "{what}"),
        }
        assert_eq!(holding.end(), *shown, "{what}");
        let is_written = kind.starts_with("writes");
        if is_written {
            // The last file which is closed only reads, or the run ends with the one which writes.
            assert_eq!(names(&folder), ["data"], "{what}");
        } else {
            assert_eq!(fs::read(folder.join("data")).unwrap(), there[which], "{what}");
            assert_eq!(next.shown(&folder), "00\n00\n", "{what}");
        }
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("001new") && data.contains(if is_written { "002two" } else { "002old" }), "{what}: {data}");
    });
}

/// A third file of the run is open I-O, after one for INPUT which joined or left the records of another one: the record which it locks is locked for another run too (BKFHFHSHAFS010),
/// until COMMIT (HRLHLHPDF808), ROLLBACK (HRLHLHPDFB06), UNLOCK (HRLHLHPDFC0A), CLOSE (BKFHFHSHAFS008) or the end of the run.
#[test]
fn a_record_locked_by_a_third_file_is_locked_for_another_run_bkfhfhshafs010_hrlhlhpdf808_hrlhlhpdfb06_hrlhlhpdfc0a_bkfhfhshafs008() {
    let place = Place::new("keyed-third-locks");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    const FREES: [&str; 5] = ["COMMIT", "ROLLBACK", "UNLOCK H", "CLOSE H", "STOP RUN"];
    let mut cases = Vec::new();
    for way in ways() {
        for org in orgs {
            cases.extend(F_BESIDE_G.iter().flat_map(|(kind, opens)| FREES.map(|frees| (way, org, *kind, *opens, frees))));
        }
    }
    parallel::each(&cases, || (), |_, &(way, org, kind, opens, frees)| {
        let what = format!("{}-{kind}-{}-{way:?}", &org[..3], frees.replace(' ', "-"));
        let folder = place.data(&what, Some(&there[usize::from(org == RELATIVE)]));
        let procedure = format!(
            "{} OPEN I-O H PERFORM TELL MOVE '001' TO KH MOVE 1 TO N READ H PERFORM TELL DISPLAY 'has' ACCEPT W {frees} DISPLAY 'free' ACCEPT W {READ_F}",
            opens.join(" ")
        );
        let locks = Program::new(&what, &with_h(org, LOCK_MODE, &with_both(org, "", &procedure)), "MF", way);
        let changes = opening("", &format!("{org} {LOCK_MODE}"), "I-O", "MOVE '001' TO K MOVE 1 TO N READ F PERFORM TELL IF S1 = '0' MOVE 'new' TO V REWRITE R PERFORM TELL END-IF");
        let changes = Program::new(&what, &changes, "MF", way);
        let mut holding = locks.having(&folder);
        assert_eq!(changes.shown(&folder), "00\n9/068\n00\n", "{what}");
        if frees == "STOP RUN" {
            assert_eq!(holding.end(), "", "{what}");
            assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n", "{what}");
        } else {
            holding.go_on();
            holding.waits_for("free");
            assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n", "{what}");
            assert_eq!(holding.end(), "00\n001new\n", "{what}");
        }
        let data = String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();
        assert!(data.contains("001new") && data.contains("002old"), "{what}: {data}");
        assert_eq!(names(&folder), ["data"], "{what}");
    });
}

/// The same with records whose length varies, and with an alternate key which has duplicates: F reads by it in the order which the change of the other run gives, both when it joins the records
/// of G and when it does so again (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[test]
fn a_second_select_reads_varying_records_and_alternate_keys_of_another_run_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let place = Place::new("keyed-second-forms");
    let varying = |text: String| ["F", "G"].iter().fold(text, |text, f| text.replace(&format!("FD {f}."), &format!("FD {f} RECORD IS VARYING IN SIZE FROM 4 TO 6 CHARACTERS.")));
    let alternate = |text: String| text.replace("RECORD KEY KG", "RECORD KEY KG ALTERNATE RECORD KEY VG WITH DUPLICATES").replace("RECORD KEY K ", "RECORD KEY K ALTERNATE RECORD KEY V WITH DUPLICATES ");
    type Form<'a> = &'a (dyn Fn(String) -> String + Sync);
    const BY_V: &str = "MOVE 'old' TO V READ F KEY IS V PERFORM TELL DISPLAY R READ F NEXT PERFORM TELL";
    let forms: [(&str, &str, Form, &str, &str); 3] = [
        ("varying", INDEXED, &varying, READ_F, "00\n001new\n00\n"),
        ("varying", RELATIVE, &varying, READ_F, "00\n001new\n00\n"),
        ("alternate", INDEXED, &alternate, BY_V, "00\n002old\n10\n00\n"),
    ];
    let cases: Vec<_> = ways().into_iter().flat_map(|way| forms.iter().flat_map(move |form| F_BESIDE_G.map(|order| (way, form, order)))).collect();
    parallel::each(&cases, || (), |_, &(way, (form, org, change, reads, shown), (kind, opens))| {
        let what = format!("{form}-{}-{kind}-{way:?}", &org[..3]);
        let folder = place.data(&what, None);
        let makes = "OPEN OUTPUT F MOVE '001old' TO R MOVE 1 TO N WRITE R MOVE '002old' TO R MOVE 2 TO N WRITE R CLOSE F PERFORM TELL";
        let makes = Program::new(&what, &change(source("", org, makes)), "MF", way);
        let reads = format!("{} DISPLAY 'has' ACCEPT W {reads} CLOSE F PERFORM TELL", opens.join(" "));
        let reads = Program::new(&what, &change(with_both(org, "", &reads)), "MF", way);
        let changes = Program::new(&what, &change(opening("", &format!("{org} {LOCK_MODE}"), "I-O", &changing(1, "new"))), "MF", way);
        assert_eq!(makes.shown(&folder), "00\n", "{what}");
        let holding = reads.having(&folder);
        assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n", "{what}");
        assert_eq!(holding.end(), *shown, "{what}");
    });
}

/// The other run has the file open I-O first: G, which shares with readers only, has 9/065 beside F, and F still reads what is changed after that. Where what the runs tell each other cannot
/// be kept, here as a folder has its name, F goes on, and nobody can change the file beside it: the other run is refused (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[test]
fn a_second_select_beside_a_run_which_was_first_or_without_locks_for_records_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let place = Place::new("keyed-second-first");
    let orgs = [INDEXED, RELATIVE];
    let there = orgs.map(|org| made(&place, org, "MF"));
    let cases: Vec<_> = ways().into_iter().flat_map(|way| orgs.map(|org| (way, org))).collect();
    parallel::each(&cases, || (), |_, &(way, org)| {
        let what = format!("{}-{way:?}", &org[..3]);
        let which = usize::from(org == RELATIVE);
        let program = |text: &str| Program::new(&what, text, "MF", way);
        let clause = format!("{org} {LOCK_MODE}");
        let waits = program(&opening("", &clause, "I-O", &format!("ACCEPT W {}", changing(1, "new"))));
        let changes = program(&opening("", &clause, "I-O", &changing(1, "new")));
        let beside = program(&with_both(org, "", &format!("{F_FOR_ALL} {G_FOR_READERS} DISPLAY 'has' ACCEPT W {READ_F} {CLOSE_F}")));
        let after = program(&with_both(org, "", &format!("{G_FOR_READERS} {F_FOR_ALL} {CLOSE_G} DISPLAY 'has' ACCEPT W {READ_F} {CLOSE_F}")));

        let folder = place.data(&what, Some(&there[which]));
        let first = waits.holding(&folder);
        let mut second = beside.holding(&folder);
        second.waits_for("9/065");
        second.waits_for("has");
        assert_eq!(first.end(), "00\n00\n00\n", "{what}");
        assert_eq!(second.end(), "00\n001new\n00\n", "{what}");

        let folder = place.data(&format!("{what}-without"), Some(&there[which]));
        fs::create_dir(folder.join("data.cobaltite-records")).unwrap();
        let holding = after.having(&folder);
        let (code, out, errors) = changes.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(3), ""), "{what}: {errors}");
        assert!(errors.contains("which another run has open, and no locks for records can be had at "), "{what}: {errors}");
        assert_eq!(holding.end(), "00\n001old\n00\n", "{what}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there[which], "{what}");
    });
}

/// A file which is made has the record of its keys from the OPEN on, as the keys are fixed attributes of the file from then (HRLHLHGLOS01): the run is
/// killed before its CLOSE, the records are lost, and a program with other keys gets 39 (HRLHLPDF613U907).
#[test]
fn a_file_which_is_made_has_its_keys_from_the_open_on_hrlhlhglos01() {
    let place = Place::new("made-and-killed");
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), None);
        let makes = opening("", INDEXED, "OUTPUT", "MOVE '001new' TO R WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
        let reads = |keys: &str| Program::new("reads", &opening("", &format!("INDEXED ACCESS DYNAMIC RECORD KEY {keys}"), "INPUT", "READ F NEXT PERFORM TELL"), "MF", way);
        let (same, other) = (reads("K"), reads("V"));
        Program::new("makes", &makes, "MF", way).having(&folder).kill();
        let bytes = fs::read(folder.join("data")).unwrap();
        assert!(bytes.starts_with(b"cobaltite indexed file 2\n") && bytes.len() == 75, "{way:?}: {}", bytes.escape_ascii());
        assert_eq!(same.shown(&folder), "00\n10\n00\n", "{way:?}");
        assert_eq!(other.shown(&folder), "39\n", "{way:?}");
    });
}

/// A second run with other keys beside one which has the file I-O and shares it. With KEYCHECK it gets 39, where the file has the record of its keys
/// (HRLHLPDF613U907, HRCDRHCDIR3Z), and nothing is left beside the data; a file which is not shared gives 9/065 before the keys are looked at. With
/// NOKEYCHECK and fewer keys both have the file, and what one writes the other finds by the key which the first does not name (mgfile of Server Express
/// 4.0 SP2, HRLHLHPDFA07).
#[test]
fn a_second_run_with_other_keys_hrlhlpdf613u907_hrcdrhcdir3z() {
    let place = Place::new("other-keys");
    let both = "INDEXED ACCESS DYNAMIC RECORD KEY K ALTERNATE RECORD KEY V WITH DUPLICATES";
    let there = made(&place, both, "MF");
    let shared = |keys: &str| format!("{keys} LOCK MODE IS AUTOMATIC");
    let cases = pairs();
    parallel::each(&cases, || (), |_, &(one, two)| {
        let what = format!("{one:?}-{two:?}");
        let holds = Program::new("holds", &opening("", &shared(both), "I-O", "ACCEPT W"), "MF", one);
        let alone = Program::new("alone", &opening("", both, "I-O", "ACCEPT W"), "MF", one);
        let checked = Program::new("checked", &opening("", &shared(INDEXED), "I-O", "CONTINUE"), "MF", two);
        let writes = opening("$SET NOKEYCHECK", &shared(INDEXED), "I-O", "MOVE '003new' TO R WRITE R PERFORM TELL");
        let writes = Program::new("writes", &writes, "MF", two);
        let finds = opening("", &shared(both), "I-O", "ACCEPT W MOVE 'new' TO V READ F KEY IS V PERFORM TELL DISPLAY R");
        let finds = Program::new("finds", &finds, "MF", one);

        let folder = place.data(&format!("checked-{what}"), Some(&there));
        let holding = holds.holding(&folder);
        assert_eq!(checked.shown(&folder), "39\n", "{what}");
        assert_eq!(holding.end(), "00\n", "{what}");
        assert_eq!(names(&folder), ["data"], "{what}");
        let holding = alone.holding(&folder);
        assert_eq!(checked.shown(&folder), "9/065\n", "{what}");
        assert_eq!(holding.end(), "00\n", "{what}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), there, "{what}");

        let folder = place.data(&format!("unchecked-{what}"), Some(&there));
        let holding = finds.holding(&folder);
        assert_eq!(writes.shown(&folder), "00\n00\n00\n", "{what}");
        assert_eq!(holding.end(), "00\n003new\n00\n", "{what}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), [&there[..], b"003new"].concat(), "{what}");
        assert_eq!(names(&folder), ["data"], "{what}");
    });
}

/// The routines for byte-stream files beside another run (MLB-050): what the deny-modes do not allow is 9/065, x"3941" (HRCLRHCALL3G,
/// HRFLRHFSTA02), also against a COBOL OPEN I-O; two which only read and deny no reading have the file together. What the deny-modes would allow but the locks cannot
/// tell is refused, and nothing of the file changes.
#[test]
fn byte_stream_files_in_two_runs_hrclrhcall3g_hrflrhfsta02() {
    let place = Place::new("byte-streams");
    let ways = ways();
    let text = |access: u8, deny: u8, waits: bool| {
        let hold = if waits { "ACCEPT W" } else { "CONTINUE" };
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X COMP-X VALUE {access}.\n01 D PIC X COMP-X VALUE {deny}.\n\
             01 Z PIC X COMP-X VALUE 0.\n01 H PIC X(4) COMP-5.\n01 W PIC X(2).\n01 N PIC 9(5).\nPROCEDURE DIVISION.\nCALL \"CBL_OPEN_FILE\" USING \"data\" A D Z H\n\
             IF RETURN-CODE = 0 DISPLAY '00' {hold} ELSE MOVE RETURN-CODE TO N DISPLAY N END-IF\nMOVE 0 TO RETURN-CODE\nSTOP RUN.\n"
        )
    };
    let program = |name: &str, text: &str| parallel::each(&ways, || (), |_, way| Program::new(name, text, "MF", *way));
    let alone = program("alone", &text(3, 0, true));
    let readers = program("readers", &text(1, 1, true));
    let shares = program("shares", &text(3, 3, true));
    let cobol = program("cobol", &opening("", RELATIVE, "I-O", "ACCEPT W"));
    // COBOL files which write beside others: one which denies writing cannot be beside them, whoever comes first.
    let shared = program("shared", &opening("$SET AUTOLOCK", RELATIVE, "I-O", "ACCEPT W"));
    let comes = program("comes", &opening("$SET AUTOLOCK", RELATIVE, "I-O", "CONTINUE"));
    let allows = program("allows", &text(1, 3, false));
    let reads = program("reads", &text(1, 1, false));
    let writes = program("writes", &text(3, 0, false));
    let both = program("both", &text(3, 3, false));
    let there = made(&place, RELATIVE, "MF");
    let mut cases = Vec::new();
    for first in 0..ways.len() {
        for second in 0..ways.len() {
            cases.push((&alone[first], &reads[second], Some("14657\n")));
            cases.push((&readers[first], &reads[second], Some("00\n")));
            cases.push((&readers[first], &writes[second], Some("14657\n")));
            cases.push((&cobol[first], &reads[second], Some("14657\n")));
            cases.push((&shares[first], &both[second], None));
            cases.push((&shared[first], &reads[second], Some("14657\n")));
            cases.push((&shared[first], &allows[second], Some("00\n")));
            cases.push((&readers[first], &comes[second], Some("9/065\n")));
        }
    }
    let cases: Vec<_> = cases.into_iter().enumerate().collect();
    parallel::each(&cases, || (), |_, (i, (first, second, expected))| {
        let folder = place.data(&format!("data-{i}"), Some(&there));
        let held = first.holding(&folder);
        let (code, out, errors) = second.ran(&folder);
        match expected {
            Some(expected) => assert_eq!((code, out.as_str()), (Some(0), *expected), "{i} {:?} beside {:?}: {errors}", second.way, first.way),
            None => assert!(code != Some(0) && out.is_empty() && errors.contains("which another run has open with a deny-mode by which both could have it"), "{i}: {out}{errors}"),
        }
        held.end();
        assert_eq!((fs::read(folder.join("data")).unwrap(), names(&folder)), (there.clone(), vec!["data".to_string()]), "{i}");
    });
}

/// A run which reads a byte-stream file, lets others write it, and opens it once more to write, while another run reads it: denied (14657) where that one denies writing, and not done where both could
/// have it. That this run has the mark of those which let others write does not tell that the other one has it too.
#[test]
fn a_second_handle_of_a_byte_stream_file_beside_another_run_hrclrhcall3g() {
    let place = Place::new("byte-streams-twice");
    let ways = ways();
    let text = |deny: u8, then: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X COMP-X VALUE 1.\n01 D PIC X COMP-X VALUE {deny}.\n\
             01 Z PIC X COMP-X VALUE 0.\n01 H PIC X(4) COMP-5.\n01 W PIC X(2).\n01 N PIC 9(5).\nPROCEDURE DIVISION.\nCALL \"CBL_OPEN_FILE\" USING \"data\" A D Z H\n{then}\nSTOP RUN.\n"
        )
    };
    let again = "MOVE 3 TO A CALL \"CBL_OPEN_FILE\" USING \"data\" A D Z H MOVE RETURN-CODE TO N DISPLAY N MOVE 0 TO RETURN-CODE";
    let program = |name: &str, text: &str| parallel::each(&ways, || (), |_, way| Program::new(name, text, "MF", *way));
    let twice = program("twice", &text(3, again));
    let denies = program("denies", &text(1, "DISPLAY '00' ACCEPT W"));
    let allows = program("allows-3", &text(3, "DISPLAY '00' ACCEPT W"));
    let there = made(&place, RELATIVE, "MF");
    for way in 0..ways.len() {
        for (other, is_denied) in [(&denies[0], true), (&allows[0], false)] {
            let what = format!("{:?}, {is_denied}", ways[way]);
            let folder = place.data(&format!("data-{way}-{is_denied}"), Some(&there));
            let held = other.holding(&folder);
            let (code, out, errors) = twice[way].ran(&folder);
            match is_denied {
                true => assert_eq!((code, out.as_str()), (Some(0), "14657\n"), "{what}: {errors}"),
                false => assert!(code != Some(0) && out.is_empty() && errors.contains("which another run has open with a deny-mode by which both could have it"), "{what}: {out}{errors}"),
            }
            held.end();
            assert_eq!(names(&folder), ["data"], "{what}");
        }
    }
}

/// A run which reads a byte-stream file has the lock for itself only while a second handle writes: when that one could not be opened, as the file may only be read, and when it is closed, other runs read
/// the file again.
#[cfg(unix)]
#[test]
fn a_handle_which_failed_or_is_closed_keeps_no_reader_out_hrclrhcall3g() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new("byte-streams-back");
    let ways = ways();
    let text = |then: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X COMP-X VALUE 1.\n01 D PIC X COMP-X VALUE 3.\n01 Z PIC X COMP-X VALUE 0.\n\
             01 H PIC X(4) COMP-5.\n01 H2 PIC X(4) COMP-5.\n01 W PIC X(2).\n01 N PIC 9(5).\nPROCEDURE DIVISION.\nCALL \"CBL_OPEN_FILE\" USING \"data\" A D Z H\nMOVE RETURN-CODE TO N\n{then}\n\
             MOVE 0 TO RETURN-CODE\nSTOP RUN.\n"
        )
    };
    let second = "MOVE 3 TO A CALL \"CBL_OPEN_FILE\" USING \"data\" A D Z H2";
    let program = |name: &str, text: &str| parallel::each(&ways, || (), |_, way| Program::new(name, text, "MF", *way));
    let fails = program("fails", &text(&format!("{second} IF N = 0 AND RETURN-CODE NOT = 0 DISPLAY '00' ELSE DISPLAY 'opened' END-IF ACCEPT W")));
    let closes = program(
        "closes",
        &text(&format!("{second} IF N = 0 AND RETURN-CODE = 0 DISPLAY '00' ELSE DISPLAY 'not opened' END-IF ACCEPT W CALL \"CBL_CLOSE_FILE\" USING H2 DISPLAY 'closed' ACCEPT W")),
    );
    let reads = Program::new("reads-too", &text("DISPLAY N"), "MF", Way::Run);
    let there = made(&place, RELATIVE, "MF");
    for (way, (fails, closes)) in ways.iter().zip(fails.iter().zip(&closes)) {
        let folder = place.data(&format!("data-{way:?}"), Some(&there));
        let mut held = closes.holding(&folder);
        held.go_on();
        held.waits_for("closed");
        assert_eq!(reads.shown(&folder), "00000\n", "{way:?}: closed");
        assert_eq!(held.end(), "", "{way:?}");
        let data = folder.join("data");
        fs::set_permissions(&data, fs::Permissions::from_mode(0o444)).unwrap();
        if fs::OpenOptions::new().append(true).open(&data).is_ok() {
            return eprintln!("Skipped: the user can write every file.");
        }
        let held = fails.holding(&folder);
        assert_eq!(reads.shown(&folder), "00000\n", "{way:?}: failed");
        assert_eq!(held.end(), "", "{way:?}");
        assert_eq!(names(&folder), ["data"], "{way:?}");
        fs::set_permissions(&data, fs::Permissions::from_mode(0o644)).unwrap();
    }
}

/// The routines for whole files beside another run (MLF-018): a file which that one has open by a COBOL OPEN is neither deleted, renamed nor
/// copied, onto or from it (HRCLRHCALL1S, HRCLRHCALL3R, HRCLRHCALL1M). It is said, and nothing changes.
#[test]
fn whole_files_in_two_runs_hrclrhcall1s_hrclrhcall3r_hrclrhcall1m() {
    let place = Place::new("whole-files");
    let ways = ways();
    let program = |name: &str, text: &str| parallel::each(&ways, || (), |_, way| Program::new(name, text, "MF", *way));
    let holds = program("holds", &opening("", RELATIVE, "I-O", "ACCEPT W"));
    // One which writes beside others, and one which only reads: only beside this one the file can be copied, which is reading too (HRLHLHPDFA07).
    let shares = program("shares", &opening("$SET AUTOLOCK", RELATIVE, "I-O", "ACCEPT W"));
    let reads = program("reads", &opening("", RELATIVE, "INPUT", "ACCEPT W"));
    const COPIES: usize = 2;
    let calls = ["CBL_DELETE_FILE\" USING \"data\"", "CBL_RENAME_FILE\" USING \"data\" \"new\"", "CBL_COPY_FILE\" USING \"data\" \"new\"", "CBL_COPY_FILE\" USING \"other\" \"data\""];
    let others: Vec<_> = calls
        .iter()
        .enumerate()
        .map(|(i, call)| {
            let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION.\nCALL \"{call}\nDISPLAY 'done'\nSTOP RUN.\n");
            program(&format!("other-{i}"), &text)
        })
        .collect();
    let there = made(&place, RELATIVE, "MF");
    // No level lets the file go.
    let deletes = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nCALL \"{}\nDISPLAY 'done'\nSTOP RUN.\n", calls[0]);
    let accepting = parallel::each(&ways, || (), |_, way| Program::by("accepting", &deletes, "MF", *way, &["UCA060=unguaranteed"]));
    let mut cases: Vec<_> = accepting.iter().map(|program| (&holds[0], program, false)).collect();
    for first in 0..ways.len() {
        for (other, programs) in others.iter().enumerate() {
            for second in programs {
                cases.push((&holds[first], second, false));
                cases.push((&shares[first], second, false));
                cases.push((&reads[first], second, other == COPIES));
            }
        }
    }
    let cases: Vec<_> = cases.into_iter().enumerate().collect();
    parallel::each(&cases, || (), |_, (i, (first, second, goes_on))| {
        let folder = place.data(&format!("data-{i}"), Some(&there));
        fs::write(folder.join("other"), "other").unwrap();
        let held = first.holding(&folder);
        let (code, out, errors) = second.ran(&folder);
        if *goes_on {
            assert_eq!((code, out.as_str()), (Some(0), "done\n"), "{i} {:?} beside {:?}: {errors}", second.way, first.way);
            assert_eq!(fs::read(folder.join("new")).unwrap(), there, "{i}");
            held.end();
            return assert_eq!(names(&folder), ["data", "new", "other"], "{i}");
        }
        let is_told = errors.contains("UCA060") && errors.contains("of a file which another run has open, which is not done here: nothing was changed (");
        assert!(code != Some(0) && out.is_empty() && is_told, "{i} {:?} beside {:?}: {out}{errors}", second.way, first.way);
        held.end();
        assert_eq!((fs::read(folder.join("data")).unwrap(), names(&folder)), (there.clone(), vec!["data".to_string(), "other".to_string()]), "{i}");
        // And when that run has ended it is done.
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "done\n"), "{i}: {errors}");
    });
}

/// A call of each routine which gets the file `data`, and whether that file is there.
const BESIDE: [(&str, bool); 11] = [
    ("CBL_DELETE_FILE\" USING \"data\"", true),
    ("CBL_RENAME_FILE\" USING \"data\" \"new\"", true),
    ("CBL_RENAME_FILE\" USING \"other\" \"data\"", false),
    ("CBL_COPY_FILE\" USING \"data\" \"new\"", true),
    ("CBL_COPY_FILE\" USING \"other\" \"data\"", true),
    ("CBL_COPY_FILE\" USING \"other\" \"data\"", false),
    ("CBL_CHECK_FILE_EXIST\" USING \"data\" D", true),
    ("CBL_OPEN_FILE\" USING \"data\" A B Z H", true),
    ("CBL_OPEN_FILE\" USING \"data\" B Z Z H", true),
    ("CBL_CREATE_FILE\" USING \"data\" B Z Z H", true),
    ("CBL_CREATE_FILE\" USING \"data\" B Z Z H", false),
];

/// A program which calls the routine, in each way.
fn calling(call: &str) -> Vec<Program> {
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X COMP-X VALUE 1.\n01 B PIC X COMP-X VALUE 3.\n\
         01 Z PIC X COMP-X VALUE 0.\n01 H PIC X(4) COMP-5.\n01 D PIC X(16).\nPROCEDURE DIVISION.\nCALL \"{call}\nDISPLAY 'done'\nMOVE 0 TO RETURN-CODE\nSTOP RUN.\n"
    );
    parallel::each(&ways(), || (), |_, way| Program::new(call, &text, "MF", *way))
}

fn guide_on_routines(language: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/library-routines.md"));
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// The routines for files beside a file of changes which this run may not read (MLF-105, MLB-079): it can have changes which are not in the data, so, as
/// OPEN does (HRLHLHPDFA07), each of them stops before anything is changed, and both files stay. With the permission the file can be deleted.
#[cfg(unix)]
#[test]
fn the_routines_for_files_beside_changes_which_cannot_be_read_hrclrhcall1s_hrclrhcall1m_hrclrhcall3r_hrclrhcall1o() {
    use std::os::unix::fs::PermissionsExt;
    const WHY: &str = "cannot be read, and it can have changes which are not in the file yet";
    assert!(["", "zh/", "ja/"].map(guide_on_routines).iter().all(|text| text.contains(&format!("`{WHY}`"))));
    let place = Place::new("unreadable-changes");
    let may_read = |path: &Path, may: bool| fs::set_permissions(path, fs::Permissions::from_mode(if may { 0o644 } else { 0 })).unwrap();
    let probe = place.0.join("probe");
    fs::write(&probe, "text").unwrap();
    may_read(&probe, false);
    if fs::read(&probe).is_ok() {
        eprintln!("Skipped: the user of the tests may read every file.");
        return;
    }
    // Nothing is left to be put into the data by it.
    let done = b"cobrec1\n\0\0\0\0\0\0\0\0";
    let programs: Vec<_> = BESIDE.iter().map(|(call, is_there)| (calling(call), *is_there)).collect();
    let cases: Vec<_> = programs.iter().flat_map(|(all, is_there)| all.iter().map(move |p| (p, *is_there))).enumerate().collect();
    parallel::each(&cases, || (), |_, (i, (program, is_there))| {
        let folder = place.data(&format!("data-{i}"), is_there.then_some(b"text".as_slice()));
        let side = folder.join("data.cobaltite-records");
        fs::write(&side, done).unwrap();
        fs::write(folder.join("other"), "other").unwrap();
        may_read(&side, false);
        let before = names(&folder);
        let (code, out, errors) = program.ran(&folder);
        may_read(&side, true);
        let is_told = errors.contains(&format!("data.cobaltite-records {WHY}: ")) && errors.contains("; nothing was changed (");
        assert!(code != Some(0) && out.is_empty() && is_told, "{i} {:?}: {out}{errors}", program.way);
        assert_eq!((names(&folder), fs::read(&side).unwrap().as_slice()), (before, done.as_slice()), "{i}");
        assert_eq!(fs::read(folder.join("data")).ok(), is_there.then(|| b"text".to_vec()), "{i}");
        assert_eq!(fs::read(folder.join("other")).unwrap(), b"other", "{i}");
    });
    parallel::each(&programs[0].0, || (), |_, program| {
        let folder = place.data(&format!("may-{:?}", program.way), Some(b"text"));
        fs::write(folder.join("data.cobaltite-records"), done).unwrap();
        assert_eq!(program.shown(&folder), "done\n", "{:?}", program.way);
        assert!(names(&folder).is_empty(), "{:?}", program.way);
    });
}

/// The routines for files beside changes which a run that was ended has left (MLF-103, MLB-078): as OPEN refuses a file with changes which it cannot
/// apply (HRLHLHPDFA07), each of them stops before anything is changed. Of a file in which all changes are, what is beside it goes with it; a file of
/// others with that name stays.
#[test]
fn the_routines_for_files_beside_changes_which_were_left_hrclrhcall1s_hrclrhcall1m_hrclrhcall3r_hrclrhcall1o() {
    let place = Place::new("left-changes");
    let there = made(&place, RELATIVE, "MF");
    let writes = opening("$SET AUTOLOCK", RELATIVE, "I-O", "MOVE '003new' TO R MOVE 3 TO N WRITE R PERFORM TELL DISPLAY 'has' ACCEPT W");
    let killed = place.data("killed", Some(&there));
    Program::new("writes", &writes, "MF", Way::Run).having(&killed).kill();
    let pending = fs::read(killed.join("data.cobaltite-records")).unwrap();
    assert_eq!(fs::read(killed.join("data")).unwrap(), there);
    let programs: Vec<_> = BESIDE.iter().map(|(call, _)| calling(call)).collect();
    let mut wrong = pending.clone();
    *wrong.last_mut().unwrap() ^= 0xFF;
    let later = b"cobrec2\n12345678changes".to_vec();
    let sides = [
        (&pending, "has changes of Micro Focus programs which are not in the data file yet"),
        (&later, "is of a later version of Cobaltite and can have changes which are not in the file yet"),
        (&wrong, "has changes which cannot be read"),
    ];
    for guide in ["", "zh/", "ja/"].map(guide_on_routines) {
        sides.iter().for_each(|(_, why)| assert!(guide.contains(&format!("`{why}")), "{why}"));
        assert!(guide.contains("`has changes for a data file of another length or checksum"));
    }
    let mut cases = Vec::new();
    for (i, (_, is_there)) in BESIDE.iter().enumerate() {
        for program in &programs[i] {
            for (side, why) in sides {
                // Without the data file the state of it is another one, unless the file cannot be read at all.
                let why = if *is_there || side == &later { why } else { "has changes for a data file of another length or checksum, so it is not known whether they are in it" };
                cases.push((program, *is_there, side, why));
            }
        }
    }
    let cases: Vec<_> = cases.into_iter().enumerate().collect();
    parallel::each(&cases, || (), |_, (i, (program, is_there, side, why))| {
        let folder = place.data(&format!("left-{i}"), is_there.then_some(there.as_slice()));
        fs::write(folder.join("data.cobaltite-records"), side).unwrap();
        fs::write(folder.join("other"), "other").unwrap();
        let before = names(&folder);
        let (code, out, errors) = program.ran(&folder);
        let told = format!("data.cobaltite-records {why}; nothing was changed (");
        assert!(code != Some(0) && out.is_empty() && errors.contains(&told), "{i} {:?}: {told}\n{out}{errors}", program.way);
        assert_eq!((names(&folder), &fs::read(folder.join("data.cobaltite-records")).unwrap()), (before, *side), "{i}");
        assert_eq!(fs::read(folder.join("data")).ok(), is_there.then(|| there.clone()), "{i}");
    });
    // With all changes in the file, and beside something which is none of these.
    let done = b"cobrec1\n\0\0\0\0\0\0\0\0".to_vec();
    let cases: Vec<_> = programs[0].iter().flat_map(|p| [(p, &done, false), (p, &there, true)]).enumerate().collect();
    parallel::each(&cases, || (), |_, (i, (program, side, stays))| {
        let folder = place.data(&format!("gone-{i}"), Some(&there));
        fs::write(folder.join("data.cobaltite-records"), side).unwrap();
        assert_eq!(program.shown(&folder), "done\n", "{i} {:?}", program.way);
        assert_eq!(names(&folder), if *stays { vec!["data.cobaltite-records"] } else { Vec::new() }, "{i} {:?}", program.way);
    });
}

/// SUPPRESS of an alternate key between runs (fhmisc of Server Express 4.0 SP2, HRLHLHPDF209, HRLHLHPDFA07), every way beside every way: a run finds which
/// records are not in the index of the key by the changes beside the data, whether it had the file open before them, opened it after them, or comes after a
/// run which was killed. A second record with the suppressed value gives 00 too where the first one is of another run (HRLHLPDF613U903). A
/// program without SUPPRESS has another key: 39 (HRLHLPDF613U907).
#[test]
fn a_suppressed_key_of_two_runs_fhmisc_hrlhlhpdf209_hrlhlhpdfa07() {
    const KEYS: &str = "INDEXED ACCESS DYNAMIC RECORD KEY K ALTERNATE RECORD KEY V WITH DUPLICATES";
    let place = Place::new("suppressed-key");
    let suppressing = format!("{KEYS} SUPPRESS WHEN ALL 'A'");
    let there = made(&place, &suppressing, "MF");
    assert!(there.starts_with(b"cobaltite indexed file 3\n"), "{}", there.escape_ascii());
    let shared = |keys: &str| format!("{keys} LOCK MODE IS AUTOMATIC");
    let write = "MOVE '003AAA' TO R WRITE R PERFORM TELL";
    let by_value = "MOVE 'AAA' TO V READ F KEY IS V PERFORM TELL";
    let by_number = "MOVE '003' TO K READ F PERFORM TELL DISPLAY R";
    let next = "READ F NEXT PERFORM TELL";
    let cases = pairs();
    parallel::each(&cases, || (), |_, &(one, two)| {
        let what = format!("{one:?}-{two:?}");
        let program = |name: &str, keys: &str, then: &str, way: Way| Program::new(name, &opening("", &shared(keys), "I-O", then), "MF", way);
        let data = |folder: &Path| String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).into_owned();

        // The first run had the file open before the changes of the second one.
        let folder = place.data(&format!("before-{what}"), Some(&there));
        let in_order = format!("MOVE LOW-VALUES TO V START F KEY IS NOT LESS THAN V PERFORM TELL {next} DISPLAY R {next} DISPLAY R {next}");
        let back = "MOVE 'zzz' TO V REWRITE R PERFORM TELL READ F KEY IS V PERFORM TELL DISPLAY R";
        let finds = program("finds", &suppressing, &format!("ACCEPT W {by_value} {in_order} {by_number} {back}"), one);
        let changes = program("changes", &suppressing, &format!("{write} {}", changing(2, "new")), two);
        let holding = finds.holding(&folder);
        assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n00\n", "{what}");
        assert_eq!(holding.end(), "23\n00\n00\n002new\n00\n001old\n10\n00\n003AAA\n00\n00\n003zzz\n00\n", "{what}");
        let is = data(&folder);
        assert!(is.starts_with("cobaltite indexed file 3\n") && ["001old", "002new", "003zzz"].iter().all(|r| is.contains(r)), "{what}: {is}");
        assert_eq!(names(&folder), ["data"], "{what}");

        // The second run opens it after the change of the first one, and writes another record with the value.
        let folder = place.data(&format!("after-{what}"), Some(&there));
        let writes = program("writes", &suppressing, &format!("{write} DISPLAY 'has' ACCEPT W"), one);
        let repeats = program("repeats", &suppressing, &format!("{by_value} {by_number} MOVE '004AAA' TO R WRITE R PERFORM TELL MOVE '004' TO K READ F PERFORM TELL DISPLAY R"), two);
        let plain = program("plain", KEYS, "CONTINUE", two);
        let holding = writes.having(&folder);
        assert_eq!(repeats.shown(&folder), "00\n23\n00\n003AAA\n00\n00\n004AAA\n00\n", "{what}");
        // One without SUPPRESS does not get it, and changes nothing.
        assert_eq!(plain.shown(&folder), "39\n", "{what}");
        assert_eq!(holding.end(), "00\n", "{what}");
        let is = data(&folder);
        assert!(is.contains("003AAA") && is.contains("004AAA"), "{what}: {is}");
        assert_eq!(names(&folder), ["data"], "{what}");

        // The first run is killed: its change is only beside the data.
        let folder = place.data(&format!("killed-{what}"), Some(&there));
        writes.having(&folder).kill();
        assert!(!data(&folder).contains("003AAA"), "{what}");
        let later = program("later", &suppressing, &format!("{by_value} {by_number}"), two);
        assert_eq!(later.shown(&folder), "00\n23\n00\n003AAA\n00\n", "{what}");
        assert!(data(&folder).contains("003AAA"), "{what}");
        assert_eq!(names(&folder), ["data"], "{what}");
    });
}

/// What breaks off the first write into the file `data` before its last two bytes: `kill` ends the process, `error` has the write fail (EIO). It is loaded into the
/// process, as no file system does either when it is told.
#[cfg(target_os = "linux")]
const BREAKS: &str = r#"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static int breaks(int fd) {
    char link[64], file[4096];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, file, sizeof file - 1);
    if (n < 5 || !getenv("BREAKS")) return 0;
    file[n] = 0;
    return strcmp(file + n - 5, "/data") == 0;
}
static ssize_t broken(void) {
    if (strcmp(getenv("BREAKS"), "kill") == 0) kill(getpid(), SIGKILL);
    errno = EIO;
    return -1;
}
ssize_t write(int fd, const void *from, size_t n) {
    ssize_t (*real)(int, const void *, size_t) = dlsym(RTLD_NEXT, "write");
    if (!breaks(fd)) return real(fd, from, n);
    real(fd, from, n - 2);
    return broken();
}
ssize_t pwrite64(int fd, const void *from, size_t n, off64_t at) {
    ssize_t (*real)(int, const void *, size_t, off64_t) = dlsym(RTLD_NEXT, "pwrite64");
    if (!breaks(fd)) return real(fd, from, n, at);
    real(fd, from, n - 2, at);
    return broken();
}
"#;

/// CLOSE writes a file with several names, or one in a folder closed to the run, where it is. If that is broken off in the middle, by a kill or by an error of the
/// disk, the file has parts of both contents. All of the new content is in a copy then, OPEN by each name is refused in each way and tells where that is, and
/// with the copy put over the file all changes are there.
#[cfg(target_os = "linux")]
#[test]
fn a_file_written_in_place_is_broken_off_hrlhlhpdfa07() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let place = Place::new("broken-off");
    // The message in the guides, with the name of a copy as there.
    let guides = ["docs", "docs/zh", "docs/ja"].map(|d| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(d).join("using/indexed-files.md")).unwrap());
    let library = place.0.join("breaks.so");
    fs::write(place.0.join("breaks.c"), BREAKS).unwrap();
    let made_library = Command::new("cc").args(["-shared", "-fPIC", "-o"]).arg(&library).arg(place.0.join("breaks.c")).arg("-ldl").output().unwrap();
    assert!(made_library.status.success(), "{}", String::from_utf8_lossy(&made_library.stderr));
    let mode = |path: &Path, mode: u32| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    let kinds = [(INDEXED, "MF"), (RELATIVE, "MF"), (INDEXED, "GC")];
    let there: Vec<Vec<u8>> = kinds.iter().map(|&(org, dialect)| made(&place, org, dialect)).collect();
    let mut cases = Vec::new();
    for kind in 0..kinds.len() {
        for way in ways() {
            cases.extend([(true, "kill"), (true, "error"), (false, "kill"), (false, "error")].map(|(is_linked, how)| (kind, way, is_linked, how)));
        }
    }
    parallel::each(&cases, || (), |_, &(kind, way, is_linked, how)| {
        let (org, dialect) = kinds[kind];
        let what = format!("{} {dialect} {way:?}, linked: {is_linked}, {how}", &org[..3]);
        let folder = place.data(&format!("data-{kind}-{way:?}-{is_linked}-{how}"), Some(&there[kind]));
        fs::create_dir(folder.join("sub")).unwrap();
        let mut by = vec![folder.clone()];
        if is_linked {
            fs::hard_link(folder.join("data"), folder.join("sub/data")).unwrap();
            by.push(folder.join("sub"));
        }
        let changes = Program::new("changes", &opening("", org, "I-O", &format!("{} {}", changing(1, "one"), changing(2, "two"))), dialect, way);
        let reads: Vec<Program> = ways().into_iter().map(|way| Program::new("reads", &opening("", org, "INPUT", "CONTINUE"), dialect, way)).collect();
        let writes = Program::new("writes", &opening("", org, "OUTPUT", "CONTINUE"), dialect, way);
        if !is_linked {
            mode(&folder, 0o555);
            if fs::write(folder.join("probe"), "").is_ok() {
                return eprintln!("Skipped: the user can write every folder.");
            }
        }
        let o = output_of(changes.command(&folder).env("LD_PRELOAD", &library).env("BREAKS", how).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
        let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
        let mixed = fs::read(folder.join("data")).unwrap();
        assert!(mixed != there[kind], "{what}: {out}{errors}");
        let m = fs::metadata(folder.join("data")).unwrap();
        let names_of = format!("cobaltite-{:x}-{:x}-", m.dev(), m.ino());
        let note = Path::new("/var/tmp").join(format!("{names_of}unfinished"));
        let copy = PathBuf::from(fs::read_to_string(&note).unwrap());
        let is_beside = copy.parent() == Some(&fs::canonicalize(&folder).unwrap());
        assert!(is_beside == is_linked && copy.extension().unwrap() == "whole", "{what}: {copy:?}");
        let new = fs::read(&copy).unwrap();
        let has = |bytes: &[u8], value: &str| String::from_utf8_lossy(bytes).contains(value);
        assert!(new != mixed && has(&new, "001one") && has(&new, "002two"), "{what}");
        assert_eq!(fs::metadata(&copy).unwrap().permissions().mode() & 0o777, 0o600, "{what}");
        if how == "kill" {
            assert_eq!(o.status.code(), None, "{what}: {out}{errors}");
        } else {
            assert_eq!((o.status.code(), out.as_str()), (Some(0), "00\n00\n00\n00\n00\n30\n"), "{what}: {errors}");
            assert!(unsaved(&errors) == 1 && errors.contains(&format!("all of the new content is in {}", copy.display())), "{what}: {errors}");
        }
        for at in &by {
            for (mode, program) in reads.iter().map(|p| ("INPUT", p)).chain([("OUTPUT", &writes)]) {
                let (code, out, errors) = program.ran(at);
                let told = format!("not supported: OPEN {mode} of the file F (data): a run was broken off while it wrote the file where it is");
                assert!(code != Some(0) && out.is_empty() && errors.contains(&told) && errors.contains(&format!("(cp {} data, which", copy.display())), "{what}, {:?}: {out}{errors}", program.way);
                if mode == "INPUT" {
                    let shown = errors.lines().find_map(|l| l.find("not supported: OPEN").map(|i| l[i..].replace(copy.to_str().unwrap(), "/data/data.4711.whole"))).unwrap();
                    assert!(guides.iter().all(|g| g.lines().any(|l| shown.starts_with(l) && l.starts_with("not supported: OPEN"))), "{what}: {shown}");
                }
            }
        }
        assert_eq!(fs::read(folder.join("data")).unwrap(), mixed, "{what}");
        // What the message says: all names have the new content, and the next OPEN clears the copy away.
        assert!(Command::new("cp").arg(&copy).arg(folder.join("data")).status().unwrap().success(), "{what}");
        for at in &by {
            assert_eq!(reads[kind % reads.len()].shown(at), "00\n00\n", "{what}");
            assert_eq!(fs::read(at.join("data")).unwrap(), new, "{what}");
        }
        assert!(!copy.exists() && !note.exists(), "{what}");
        assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n00\n00\n", "{what}");
        mode(&folder, 0o755);
        assert_eq!(names(&folder), ["data", "sub"], "{what}");
        assert!(!fs::read_dir("/var/tmp").unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with(&names_of)), "{what}");
    });
}

/// The folder is closed, so the copy is in `/var/tmp`, where everybody can make files. A link which has the name of the copy there is not followed: what it leads
/// to stays as it is, and is not made. Where the name cannot be had there is no copy, which is told, and the file is written.
#[cfg(target_os = "linux")]
#[test]
fn a_copy_in_the_folder_of_all_follows_no_link_hrlhlhpdfa07() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let place = Place::new("planted");
    let there = made(&place, INDEXED, "MF");
    let cases: Vec<(Way, &str)> = ways().into_iter().flat_map(|way| ["link", "to nothing", "folder"].map(|planted| (way, planted))).collect();
    parallel::each(&cases, || (), |_, &(way, planted)| {
        let what = format!("{way:?}, {planted}");
        let folder = place.data(&format!("data-{way:?}-{}", planted.replace(' ', "-")), Some(&there));
        let victim = place.0.join(format!("victim-{way:?}-{}", planted.replace(' ', "-")));
        if planted == "link" {
            fs::write(&victim, "of another one").unwrap();
        }
        let changes = Program::new("changes", &opening("", INDEXED, "I-O", &changing(1, "one")), "MF", way);
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
        if fs::write(folder.join("probe"), "").is_ok() {
            return eprintln!("Skipped: the user can write every folder.");
        }
        let m = fs::metadata(folder.join("data")).unwrap();
        let names_of = format!("cobaltite-{:x}-{:x}-", m.dev(), m.ino());
        // The shell becomes the program, which so has the same number.
        let plants = if planted == "folder" { "mkdir -p \"$1/x\"" } else { "ln -s \"$0\" \"$1\"" };
        let plain = changes.command(&folder);
        let mut c = Command::new("sh");
        c.arg("-c").arg(format!("set -- \"/var/tmp/{names_of}$$.new\" \"$@\" && {plants} && shift && exec \"$@\"")).arg(&victim).arg(plain.get_program()).args(plain.get_args());
        c.current_dir(&folder).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").stdout(Stdio::piped()).stderr(Stdio::piped());
        let o = output_of(c.spawn().unwrap());
        let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        let left: Vec<PathBuf> = fs::read_dir("/var/tmp").unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&names_of)).map(|e| e.path()).collect();
        if planted == "folder" {
            left.iter().for_each(|l| fs::remove_dir_all(l).unwrap());
        }
        assert_eq!((o.status.code(), out.as_str()), (Some(0), "00\n00\n00\n00\n"), "{what}: {errors}");
        assert!(String::from_utf8_lossy(&fs::read(folder.join("data")).unwrap()).contains("001one"), "{what}");
        assert_eq!(left.len(), usize::from(planted == "folder"), "{what}: {left:?}");
        assert_eq!(errors.contains("no copy of it can be made: "), planted == "folder", "{what}: {errors}");
        assert_eq!(fs::read_to_string(&victim).ok().as_deref(), (planted == "link").then_some("of another one"), "{what}");
    });
}

/// What tells another owner of the files whose paths end as one of `OWNED` says (`<end>=<number>`, with `:` between them), as a test can make none of another user.
#[cfg(target_os = "linux")]
const OWNED: &str = r#"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
static int owner(const char *path, unsigned *uid) {
    const char *owned = getenv("OWNED");
    char all[512], *rest;
    if (!owned || !path) return 0;
    snprintf(all, sizeof all, "%s", owned);
    for (char *one = strtok_r(all, ":", &rest); one; one = strtok_r(NULL, ":", &rest)) {
        char *number = strchr(one, '=');
        *number++ = 0;
        size_t n = strlen(path), e = strlen(one);
        if (n >= e && strcmp(path + n - e, one) == 0) { *uid = atoi(number); return 1; }
    }
    return 0;
}
static int owner_of_open(int fd, unsigned *uid) {
    char link[64], file[4096];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, file, sizeof file - 1);
    if (n < 0) return 0;
    file[n] = 0;
    return owner(file, uid);
}
#define REAL(name, ...) ((int (*)(__VA_ARGS__))dlsym(RTLD_NEXT, name))
int stat64(const char *p, struct stat64 *b) { unsigned u; int r = REAL("stat64", const char *, struct stat64 *)(p, b); if (!r && owner(p, &u)) b->st_uid = u; return r; }
int lstat64(const char *p, struct stat64 *b) { unsigned u; int r = REAL("lstat64", const char *, struct stat64 *)(p, b); if (!r && owner(p, &u)) b->st_uid = u; return r; }
int fstat64(int fd, struct stat64 *b) { unsigned u; int r = REAL("fstat64", int, struct stat64 *)(fd, b); if (!r && owner_of_open(fd, &u)) b->st_uid = u; return r; }
int stat(const char *p, struct stat *b) { return stat64(p, (struct stat64 *)b); }
int lstat(const char *p, struct stat *b) { return lstat64(p, (struct stat64 *)b); }
int fstat(int fd, struct stat *b) { return fstat64(fd, (struct stat64 *)b); }
int __xstat64(int v, const char *p, struct stat64 *b) { return stat64(p, b); }
int __lxstat64(int v, const char *p, struct stat64 *b) { return lstat64(p, b); }
int __fxstat64(int v, int fd, struct stat64 *b) { return fstat64(fd, b); }
int statx(int fd, const char *p, int flags, unsigned mask, struct statx *b) {
    unsigned u;
    int r = REAL("statx", int, const char *, int, unsigned, struct statx *)(fd, p, flags, mask, b);
    if (!r && (p && *p ? owner(p, &u) : owner_of_open(fd, &u))) b->stx_uid = u;
    return r;
}
"#;

/// Everybody can make files in `/var/tmp`. A note there, or the copy which it names, from a user who is neither that of the run, root nor the owner of the file: OPEN
/// is refused, as it can be genuine, but the message names the user and does not tell to copy that file over the data. From the others it counts as before. A note
/// which is a link or a pipe is none.
#[cfg(target_os = "linux")]
#[test]
fn a_note_of_another_user_hrlhlhpdfa07() {
    use std::os::unix::fs::MetadataExt;
    let place = Place::new("strangers");
    let guides = ["docs", "docs/zh", "docs/ja"].map(|d| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(d).join("using/indexed-files.md")).unwrap());
    let library = place.0.join("owned.so");
    fs::write(place.0.join("owned.c"), OWNED).unwrap();
    let made_library = Command::new("cc").args(["-shared", "-fPIC", "-o"]).arg(&library).arg(place.0.join("owned.c")).arg("-ldl").output().unwrap();
    assert!(made_library.status.success(), "{}", String::from_utf8_lossy(&made_library.stderr));
    let there = made(&place, INDEXED, "MF");
    // No user has this number, so it is the name too.
    let owners = [
        ("-unfinished=3999999", true), (".whole=3999999", true), ("-unfinished=3999999:.whole=3999999", true), ("-unfinished=0:.whole=0", false), ("", false),
        ("-unfinished=3999999:.whole=3999999:/data=3999999", false), ("-unfinished=3999999:.whole=3999999:/data=3999998", true),
    ];
    let cases: Vec<(Way, usize)> = ways().into_iter().flat_map(|way| (0..owners.len() + 2).map(move |n| (way, n))).collect();
    parallel::each(&cases, || (), |_, &(way, number)| {
        let what = format!("{way:?}, {}", owners.get(number).map_or(["a link", "a pipe"][number % owners.len() % 2], |o| o.0));
        let folder = place.data(&format!("data-{way:?}-{number}"), Some(&there));
        let m = fs::metadata(folder.join("data")).unwrap();
        let names_of = format!("/var/tmp/cobaltite-{:x}-{:x}-", m.dev(), m.ino());
        // No process has so high a number.
        let (note, copy) = (PathBuf::from(format!("{names_of}unfinished")), PathBuf::from(format!("{names_of}4999999.whole")));
        fs::write(&copy, "of another one").unwrap();
        let reads = Program::new("reads", &opening("", INDEXED, "INPUT", "CONTINUE"), "MF", way);
        match number.checked_sub(owners.len()) {
            None => fs::write(&note, copy.to_str().unwrap()).unwrap(),
            Some(0) => {
                fs::write(place.0.join(format!("linked-{way:?}")), copy.to_str().unwrap()).unwrap();
                std::os::unix::fs::symlink(place.0.join(format!("linked-{way:?}")), &note).unwrap();
            }
            Some(_) => assert!(Command::new("mkfifo").arg(&note).status().unwrap().success()),
        }
        let owned = owners.get(number).map_or("", |o| o.0);
        let o = output_of(reads.command(&folder).env("LD_PRELOAD", &library).env("OWNED", owned).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap());
        let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
        let is_kept = copy.exists();
        for made in [&note, &copy] {
            let _ = fs::remove_file(made);
        }
        assert!(is_kept, "{what}");
        let Some(&(_, is_strange)) = owners.get(number) else {
            return assert_eq!((o.status.code(), out.as_str()), (Some(0), "00\n00\n"), "{what}: {errors}");
        };
        assert!(o.status.code() != Some(0) && out.is_empty(), "{what}: {out}{errors}");
        let (note, copy) = (note.display(), copy.display());
        let warned = "not from that of this run, root or the owner of the file, and everybody can make files in /var/tmp";
        let strange = format!(
            "not supported: OPEN INPUT of the file F (data): by {note} a run was broken off while it wrote the file where it is, or is writing it now, so it can have parts of its \
             old and its new content; the file was not opened. But this is from the user 3999999, {warned}. Only if 3999999 says that {copy} is from a run of theirs, copy that \
             over the file; else delete {note}, or have 3999999 or root delete it"
        );
        assert_eq!(errors.contains(&strange), is_strange, "{what}: {errors}");
        assert_eq!(errors.contains(&format!("(cp {copy} data, which")), !is_strange, "{what}: {errors}");
        assert!(guides.iter().all(|g| g.contains(warned)), "{what}");
    });
}

/// The disk is full before the copy of the new content is there: the file with two names stays as it was, and is opened as before.
#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_leaves_a_file_with_two_names_bkfhfhfstas008() {
    let place = Place::new("full-linked");
    for (org, dialect) in [(INDEXED, "MF"), (RELATIVE, "MF"), (INDEXED, "GC")] {
        let there = made(&place, org, dialect);
        parallel::each(&ways(), || (), |_, &way| {
            let what = format!("{} {dialect} {way:?}", &org[..3]);
            let folder = place.data(&format!("data-{}-{dialect}-{way:?}", &org[..3]), Some(&there));
            fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
            let changes = Program::new("changes", &opening("", org, "I-O", &changing(1, "one")), dialect, way);
            let (code, out, errors) = changes.ran_on_a_full_disk(&folder);
            assert_eq!((code, out, unsaved(&errors)), (Some(0), format!("00\n00\n00\n{}\n", full(dialect)), 1), "{what}: {errors}");
            assert_eq!(names(&folder), ["data", "hard"], "{what}");
            assert_eq!((&fs::read(folder.join("data")).unwrap(), &fs::read(folder.join("hard")).unwrap()), (&there, &there), "{what}");
            assert_eq!(changes.shown(&folder), "00\n00\n00\n00\n", "{what}");
        });
    }
}

/// The mark of a run which has the file by another name cannot be opened: whether a run has the file is not known, and that is told, not taken as free. The own mark
/// cannot be made: the marks of others count all the same.
#[cfg(unix)]
#[test]
fn marks_of_hard_links_which_cannot_be_used_hrlhlhpdfa07() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let place = Place::new("marks");
    let there = made(&place, INDEXED, "MF");
    parallel::each(&pairs(), || (), |_, &(one, two)| {
        let what = format!("{one:?} beside {two:?}");
        let folder = place.data(&format!("data-{one:?}-{two:?}"), Some(&there));
        fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
        let m = fs::metadata(folder.join("data")).unwrap();
        let begin = format!("cobaltite-{:x}-{:x}-", m.dev(), m.ino());
        let marks = || -> Vec<PathBuf> {
            let all = fs::read_dir("/var/tmp").unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&begin) && !e.file_name().to_string_lossy().ends_with("gate"));
            all.map(|e| e.path()).collect()
        };
        let holds = Program::new("holds", &opening("", INDEXED, "I-O", "ACCEPT W"), "MF", one);
        let second = Program::new("second", &opening("", INDEXED, "I-O", "CONTINUE").replace("\"data\"", "\"hard\""), "MF", two);
        // The name of its mark: a run which has the file by that name shows it.
        let shows = Program::new("shows", &opening("", INDEXED, "I-O", "ACCEPT W").replace("\"data\"", "\"hard\""), "MF", two);
        let showing = shows.holding(&folder);
        let own = marks();
        assert_eq!(own.len(), 1, "{what}: {own:?}");
        assert_eq!(showing.end(), "00\n", "{what}");
        // One which only reads is told too, as a run which writes the file by another name does not find it.
        let reading = |statements: &str| opening("", INDEXED, "INPUT", statements).replace("\"data\"", "\"hard\"");
        let showing = Program::new("shows-read", &reading("ACCEPT W"), "MF", two).holding(&folder);
        let of_reader = marks();
        assert!(of_reader.len() == 1 && of_reader != own, "{what}: {of_reader:?}");
        assert_eq!(showing.end(), "00\n", "{what}");
        let without = |mark: &Path| format!("other runs are not kept from the file F ({}) while it is open, so what one of them writes can be lost: no lock can be had at {}: ", "hard", mark.display());
        fs::write(&of_reader[0], "x").unwrap();
        let (code, out, errors) = Program::new("reads", &reading("CONTINUE"), "MF", two).ran(&folder);
        assert_eq!((code, out.as_str(), errors.matches(&without(&of_reader[0])).count()), (Some(0), "00\n00\n", 1), "{what}: {errors}");
        fs::remove_file(&of_reader[0]).unwrap();

        let holding = holds.holding(&folder);
        let theirs = marks();
        assert_eq!(theirs.len(), 1, "{what}: {theirs:?}");
        // Something else has the name.
        fs::write(&own[0], "x").unwrap();
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str(), errors.matches(&without(&own[0])).count()), (Some(0), "9/065\n", 1), "{what}: {errors}");
        fs::remove_file(&own[0]).unwrap();

        fs::set_permissions(&theirs[0], fs::Permissions::from_mode(0)).unwrap();
        if fs::File::open(&theirs[0]).is_ok() {
            holding.end();
            return eprintln!("Skipped: the user can open every file.");
        }
        let (code, out, errors) = second.ran(&folder);
        assert_eq!((code, out.as_str()), (Some(0), "00\n00\n"), "{what}: {errors}");
        assert!(errors.contains(&format!("no lock can be had at {}: ", theirs[0].display())), "{what}: {errors}");
        fs::set_permissions(&theirs[0], fs::Permissions::from_mode(0o666)).unwrap();
        assert_eq!(holding.end(), "00\n", "{what}");
        assert_eq!(marks(), Vec::<PathBuf>::new(), "{what}");
    });
}

/// UFI061: BKCGCGRMSCS003 has no status of RM/COBOL for a corrupt index, 9/041, so with FILETYPE"21" and FILE STATUS the run ends at the OPEN. With `unguaranteed` it is
/// 98, that of RM/COBOL itself (User's Guide 12, p. 436).
#[test]
fn a_corrupt_index_with_statuses_of_rm_cobol_ufi061_bkcgcgrmscs003() {
    let place = Place::new("corrupt-rm");
    let there = made(&place, INDEXED, "MF");
    // Cut in the record of its keys.
    let broken = &there[..12];
    parallel::each(&ways(), || (), |_, &way| {
        let folder = place.data(&format!("data-{way:?}"), Some(broken));
        let text = opening("$SET FILETYPE\"21\"", INDEXED, "INPUT", "DISPLAY 'AFTER'");
        let (code, out, errors) = Program::new("opens", &text, "MF", way).ran(&folder);
        assert!(code != Some(0) && out.is_empty(), "{way:?}: {code:?} {out}{errors}");
        assert!(errors.contains("not supported: opening F with FILE STATUS and FILETYPE\"21\", which failed with the status 9/041, for which no page") && errors.contains("UFI061"), "{way:?}: {errors}");
        let (code, out, errors) = Program::by("opens", &text, "MF", way, &["UFI061=unguaranteed"]).ran(&folder);
        assert!(code == Some(0) && out.starts_with("98\n"), "{way:?}: {code:?} {out}{errors}");
        assert_eq!(fs::read(folder.join("data")).unwrap(), broken, "{way:?}");
    });
}

/// FILETYPE"21" gives the statuses of RM/COBOL (BKCGCGRMSCS003): 93 for a file which another run has, 99 for a record which it has locked, in two characters, and
/// 9/057 for 99 in the message of a run without FILE STATUS. With RM"ANSI", FILE STATUS and a USE procedure for the file a READ does not wait
/// (HRLHLHDRMF01U924, HRCDRHCDIR5P): the procedure runs, and sees 99.
#[test]
fn statuses_of_rm_cobol_between_runs_bkcgcgrmscs003() {
    let place = Place::new("rm-statuses");
    const RM: &str = "$SET FILETYPE\"21\"";
    const DECLARED: &str = "PROCEDURE DIVISION.\nDECLARATIVES.\nD1 SECTION.\n    USE AFTER STANDARD ERROR PROCEDURE ON F.\nD1-P.\n    DISPLAY 'USE ' S.\nEND DECLARATIVES.\nMAIN SECTION.\nP1.\n";
    let orgs = ["SEQUENTIAL", RELATIVE, INDEXED];
    let there: Vec<(&str, Vec<u8>)> = orgs.iter().map(|&org| (org, made(&place, org, "MF"))).collect();
    let cases: Vec<(&str, Way, Way)> = orgs.iter().flat_map(|&org| pairs().into_iter().map(move |(one, two)| (org, one, two))).collect();
    parallel::each(&cases, || (), |_, &(org, one, two)| {
        let what = format!("{}: {one:?} beside {two:?}", &org[..3]);
        let there = &there.iter().find(|t| t.0 == org).unwrap().1;
        let folder = place.data(&format!("data-{}-{one:?}-{two:?}", &org[..3]), Some(there));
        let first = "MOVE '001' TO K MOVE 1 TO N READ F";
        let automatic = format!("{org} LOCK MODE IS AUTOMATIC");
        let holds = Program::new("holds", &opening("", &automatic, "I-O", &format!("{first} DISPLAY 'has' ACCEPT W")), "MF", one);
        // A sequential REWRITE needs the record which was read.
        let (rewrites, expected) = if org == "SEQUENTIAL" { ("", "00\n99\n00\n") } else { ("MOVE '001' TO K MOVE 1 TO N MOVE 'two' TO V REWRITE R PERFORM TELL", "00\n99\n99\n00\n") };
        let reads = Program::new("reads", &opening(RM, &automatic, "I-O", &format!("{first} PERFORM TELL {rewrites}")), "MF", two);
        let alone = Program::new("alone", &opening(RM, &format!("{org} LOCK MODE IS EXCLUSIVE"), "INPUT", "CONTINUE"), "MF", two);
        let ends = Program::new("ends", &source(RM, &automatic, &format!("OPEN I-O F {first} DISPLAY 'AFTER'")).replace(" FILE STATUS S.", "."), "MF", two);
        let declared = source(&format!("{RM} RM\"ANSI\""), org, &format!("OPEN I-O F PERFORM TELL {first} PERFORM TELL CLOSE F PERFORM TELL")).replace("PROCEDURE DIVISION.\n", DECLARED);
        let declared = Program::new("declared", &declared, "MF", two);

        let holding = holds.having(&folder);
        assert_eq!(reads.shown(&folder), expected, "{what}");
        assert_eq!(alone.shown(&folder), "93\n", "{what}");
        let (code, out, errors) = ends.ran(&folder);
        assert!(code != Some(0) && out.is_empty() && errors.contains("failed with the status 9/057"), "{what}: {code:?} {out}{errors}");
        assert_eq!(declared.shown(&folder), "00\nUSE 99\n99\n00\n", "{what}");
        assert_eq!(holding.end(), "00\n", "{what}");
        assert_eq!(&fs::read(folder.join("data")).unwrap(), there, "{what}");
    });
}

/// UFI061: BKCGCGRMSCS003 has no status of RM/COBOL for a full disk, so with FILETYPE"21" and FILE STATUS the run ends where it happens. With `unguaranteed` it is
/// the one which RM/COBOL itself has: 34 for a sequential file (User's Guide 12, p. 424), 24 for an indexed or relative one (p. 423).
#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_with_statuses_of_rm_cobol_ufi061_bkcgcgrmscs003() {
    let place = Place::new("full-rm");
    const RM: &str = "$SET FILETYPE\"21\"";
    let there: Vec<(&str, Vec<u8>)> = [INDEXED, RELATIVE].iter().map(|&org| (org, made(&place, org, "MF"))).collect();
    let refused = |what: &str, ran: (Option<i32>, String, String), before: &str| {
        let (code, out, errors) = ran;
        assert!(code != Some(0) && out == before, "{what}: {code:?} {out}{errors}");
        assert!(errors.contains("not supported: closing F with FILE STATUS and FILETYPE\"21\", which failed with the status 9/007, for which no page") && errors.contains("UFI061"), "{what}: {errors}");
    };
    parallel::each(&ways(), || (), |_, &way| {
        let program = |name: &str, text: &str, levels: &[&str]| Program::by(name, &text.replace("CLOSE F PERFORM TELL", "CLOSE F PERFORM TELL DISPLAY 'AFTER'"), "MF", way, levels);
        let accepts = ["UFI061=unguaranteed"];
        let folder = place.data(&format!("data-seq-{way:?}"), None);
        std::os::unix::fs::symlink("/dev/full", folder.join("data")).unwrap();
        let writes = opening(RM, "SEQUENTIAL", "OUTPUT", "MOVE '003new' TO R WRITE R PERFORM TELL");
        refused(&format!("{way:?}"), program("writes", &writes, &[]).ran(&folder), "00\n00\n");
        assert_eq!(program("writes", &writes, &accepts).shown(&folder), "00\n00\n34\nAFTER\n", "{way:?}");
        for (org, there) in &there {
            let what = format!("{way:?} {}", &org[..3]);
            let folder = place.data(&format!("data-{}-{way:?}", &org[..3]), Some(there));
            let changes = opening(RM, org, "I-O", &changing(1, "one"));
            refused(&what, program("changes", &changes, &[]).ran_on_a_full_disk(&folder), "00\n00\n00\n");
            let (code, out, errors) = program("changes", &changes, &accepts).ran_on_a_full_disk(&folder);
            assert_eq!((code, out.as_str()), (Some(0), "00\n00\n00\n24\nAFTER\n"), "{what}: {errors}");
            assert_eq!(&fs::read(folder.join("data")).unwrap(), there, "{what}");
        }
    });
}
