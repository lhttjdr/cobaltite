//! Relative and indexed files of GnuCOBOL, IBM and ISO 1985: one run writes a file, or several read it. The OPEN which another run keeps out gives 61
//! (cobc 3.2, measured) or 93 ("Resource unavailable", Enterprise COBOL 6.5 Language Reference, p. 312, with SHAREOPTIONS 1, z/OS DFSMS Using Data Sets,
//! SC23-6855-02, p. 199), and in ISO 1985, which leaves 9x to the implementor (X3.23-1985, VIII-5 and IX-6), the run ends with a message.
//!
//! Most tests run one program, [`steps`], which takes what it does from ACCEPT, one line for each statement, and displays the status of each. So several runs
//! can be led through any order, and each program is made once for all tests.

use super::*;

#[path = "one_store.rs"]
mod one_store;

/// The dialects, and the status of an OPEN which another run keeps out; none where the run ends.
const OTHERS: [(&str, Option<&str>); 3] = [("GC", Some("61")), ("IBM:6.4", Some("93")), ("ISO:1985", None)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Org {
    Relative,
    Indexed,
}

const ORGS: [Org; 2] = [Org::Relative, Org::Indexed];

/// The files F and G with ACCESS DYNAMIC and H with ACCESS SEQUENTIAL, all at `data`, with records of a key of 3 characters and a value of 3. A step is the
/// letter of the file, what is done, the digit of the record and the new value: I, U, O, E open it INPUT, I-O, OUTPUT, EXTEND; C closes it, L WITH LOCK; R reads a
/// record by its key, N the next one; W writes one; X reads and rewrites one, V rewrites without a READ; D deletes one. "." ends the run,
/// and so does the end of the input: a run whose test has failed does not go on for ever.
fn steps(org: Org) -> String {
    let file = |f: char, access: &str| {
        let keys = match org {
            Org::Relative => "RELATIVE KEY N".to_string(),
            Org::Indexed => format!("RECORD KEY K{f}"),
        };
        let kind = if org == Org::Relative { "RELATIVE" } else { "INDEXED" };
        format!("SELECT {f} ASSIGN TO \"data\" ORGANIZATION {kind} ACCESS {access} {keys} FILE STATUS S.\n")
    };
    let does = |f: char| {
        let extend = if f == 'H' { "WHEN \"E\" OPEN EXTEND H\n" } else { "" };
        let read = if f == 'H' { "READ H" } else { &format!("READ {f}") };
        format!(
            "DO-{f}.\nMOVE SPACES TO SHOWN.\nMOVE N TO K{f}.\nMOVE A4 TO V{f}.\nEVALUATE A2\nWHEN \"I\" OPEN INPUT {f}\nWHEN \"U\" OPEN I-O {f}\nWHEN \"O\" OPEN OUTPUT {f}\n{extend}\
             WHEN \"C\" CLOSE {f}\nWHEN \"L\" CLOSE {f} WITH LOCK\nWHEN \"R\" {read} MOVE R{f} TO SHOWN\nWHEN \"N\" READ {f} NEXT RECORD MOVE R{f} TO SHOWN\nWHEN \"W\" WRITE R{f}\n\
             WHEN \"X\" {read} IF S = \"00\" MOVE A4 TO V{f} REWRITE R{f} END-IF\nWHEN \"V\" REWRITE R{f}\nWHEN \"D\" DELETE {f}\nEND-EVALUATE.\n\
             IF S = \"00\" AND SHOWN NOT = SPACES DISPLAY S \" \" SHOWN ELSE DISPLAY S.\n"
        )
    };
    let record = |f: char| format!("FD {f}.\n01 R{f}.\n 02 K{f} PIC X(3).\n 02 V{f} PIC X(3).\n");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{}{}{}DATA DIVISION.\nFILE SECTION.\n{}{}{}\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 9(3).\n01 SHOWN PIC X(6).\n01 A.\n 02 A1 PIC X.\n 02 A2 PIC X.\n 02 A3 PIC 9.\n 02 A4 PIC X(3).\n\
         PROCEDURE DIVISION.\nMAIN-P.\nMOVE \".\" TO A.\nACCEPT A.\nIF A1 = \".\" OR SPACE STOP RUN.\nMOVE 0 TO N.\nIF A3 NUMERIC MOVE A3 TO N.\n\
         IF A1 = \"F\" PERFORM DO-F.\nIF A1 = \"G\" PERFORM DO-G.\nIF A1 = \"H\" PERFORM DO-H.\nGO TO MAIN-P.\n{}{}{}",
        file('F', "DYNAMIC"),
        file('G', "DYNAMIC"),
        file('H', "SEQUENTIAL"),
        record('F'),
        record('G'),
        record('H'),
        does('F'),
        does('G'),
        does('H'),
    )
}

/// The same program in each of the ways.
fn in_ways(name: &str, text: &str, dialect: &str, ways: &[Way]) -> Vec<Program> {
    parallel::each(ways, || (), |_, way| Program::new(name, text, dialect, *way))
}

/// A run which is told one step after the other.
struct Session {
    child: Child,
    out: BufReader<ChildStdout>,
    limit: Limit,
    what: String,
    /// The name of the data file in the messages of OPEN, `data` unless a test opens the other one of a hard link.
    file: String,
    _held: Held,
}

impl Session {
    fn of(mut command: Command, way: Way, what: String) -> Session {
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let limit = Limit::of(&child);
        let out = BufReader::new(child.stdout.take().unwrap());
        Session { child, out, limit, what, file: "data".into(), _held: Held::new(way) }
    }

    fn on(mut self, file: &str) -> Session {
        self.file = file.into();
        self
    }

    fn new(program: &Program, folder: &Path) -> Session {
        Session::of(program.command(folder), program.way, format!("{} {:?}", program.dialect, program.way))
    }

    /// Does one step and gives the line which it displays; empty if the run has ended instead.
    fn does(&mut self, step: &str) -> String {
        if let Err(e) = self.child.stdin.as_mut().unwrap().write_all(format!("{step}\n").as_bytes()) {
            self.limit.is_kept();
            let mut errors = String::new();
            let _ = self.child.stderr.take().unwrap().read_to_string(&mut errors);
            panic!("{}: it ended before {step}: {e}: {errors}", self.what);
        }
        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        self.limit.is_kept();
        line.trim_end().to_string()
    }

    /// Does the steps, which are parted by spaces, and gives their lines, parted by ", ".
    fn all(&mut self, steps: &str) -> String {
        steps.split(' ').map(|s| self.does(s)).collect::<Vec<_>>().join(", ")
    }

    /// Lets it end: the exit code and what it wrote on the standard error.
    fn ends(mut self) -> (Option<i32>, String) {
        // It can have ended by itself.
        let _ = self.child.stdin.take().unwrap().write_all(b".\n");
        let (mut out, mut errors) = (String::new(), String::new());
        self.out.read_to_string(&mut out).unwrap();
        self.child.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
        self.limit.is_kept();
        assert_eq!(out, "", "{}: {errors}", self.what);
        // `run` tells it once for each dialect with such rules.
        let errors = errors.split_inclusive('\n').filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed: ")).collect();
        (self.child.wait().unwrap().code(), errors)
    }

    /// The same for one which has nothing to tell.
    fn ends_well(self) {
        let what = self.what.clone();
        assert_eq!(self.ends(), (Some(0), String::new()), "{what}");
    }

    /// As the system or a user stops it.
    fn kill(self) {}

    /// Does an OPEN which another run keeps out. The run goes on after it only where the dialect has a status.
    fn is_kept_out(mut self, step: &str, status: Option<&str>) -> Option<Session> {
        let line = self.does(step);
        let what = format!("{}: {step}", self.what);
        let Some(status) = status else {
            let file = format!("{} ({})", &step[..1], self.file);
            assert_eq!(line, "", "{what}");
            let (code, errors) = self.ends();
            assert_eq!(code, Some(3), "{what}: {errors}");
            no_status(&errors, &file, mode_of(step), &what);
            return None;
        };
        assert_eq!(line, status, "{what}");
        Some(self)
    }
}

/// A test which fails leaves no run behind: without its input it would go on for ever.
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn mode_of(step: &str) -> &'static str {
    match &step[1..2] {
        "I" => "INPUT",
        "U" => "I-O",
        "O" => "OUTPUT",
        _ => "EXTEND",
    }
}

/// The message of ISO 1985, whole.
fn no_status(errors: &str, file: &str, mode: &str, what: &str) {
    let text = format!(
        "not supported: OPEN {mode} of the file {file}, which another run has open: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is \
         none here; the file was not opened. Start this run again when the other one has closed it"
    );
    assert!(errors.contains(&text), "{what}: {errors}");
}

/// In one run of its own, which has to end well.
fn done(program: &Program, folder: &Path, steps: &str) -> String {
    let mut session = Session::new(program, folder);
    let out = session.all(steps);
    session.ends_well();
    out
}

/// A run which does this first and then comes to an OPEN which another run keeps out.
fn kept_out(program: &Program, folder: &Path, step: &str, status: Option<&str>) {
    if let Some(session) = Session::new(program, folder).is_kept_out(step, status) {
        session.ends_well();
    }
}

/// The file with the records 001 and 002, both with the value `old`.
fn old(place: &Place, program: &Program, name: &str) -> Vec<u8> {
    let folder = place.data(&format!("make-{name}"), None);
    assert_eq!(done(program, &folder, "FO FW1old FW2old FC"), "00, 00, 00, 00", "{name}");
    fs::read(folder.join("data")).unwrap()
}

/// What one test needs of a dialect and an organization: the program in each way, that of `run` first, and the file.
struct Kit {
    dialect: &'static str,
    status: Option<&'static str>,
    org: Org,
    programs: Vec<Program>,
    there: Vec<u8>,
}

impl Kit {
    fn name(&self) -> String {
        format!("{}-{:?}", self.dialect.replace(':', "-"), self.org)
    }

    fn data(&self, place: &Place, name: &str) -> PathBuf {
        place.data(&format!("{}-{name}", self.name()), Some(&self.there))
    }

    fn run(&self) -> &Program {
        &self.programs[0]
    }
}

fn kits(place: &Place, dialects: &[&str], orgs: &[Org]) -> Vec<Kit> {
    let ways = ways();
    let mut kits = Vec::new();
    for (dialect, status) in OTHERS.into_iter().filter(|(d, _)| dialects.contains(d)) {
        for &org in orgs {
            let programs = in_ways("steps", &steps(org), dialect, &ways);
            let there = old(place, &programs[0], &format!("{}-{org:?}", dialect.replace(':', "-")));
            kits.push(Kit { dialect, status, org, programs, there });
        }
    }
    kits
}

const ALL: [&str; 3] = ["GC", "IBM:6.4", "ISO:1985"];

/// FBR-140 to FBR-143. Each pair of modes: only INPUT goes beside INPUT. The OPEN which another run keeps out changes nothing, also OPEN OUTPUT.
#[test]
fn modes_of_two_runs_sc23_6855_02() {
    let place = Place::new("dialects-modes");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, char)> = kits.iter().flat_map(|k| ['I', 'O', 'U', 'E'].map(|mode| (k, mode))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, held)| {
            let folder = kit.data(&place, &held.to_string());
            let mut first = Session::new(kit.run(), &folder);
            assert_eq!(first.does(&format!("H{held}")), "00", "{}: {held}", kit.name());
            let before = fs::read(folder.join("data")).unwrap();
            for second in &kit.programs {
                for mode in ['I', 'O', 'U', 'E'] {
                    let what = format!("{}: {:?}: {mode} beside {held}", kit.name(), second.way);
                    match (held, mode) {
                        ('I', 'I') => assert_eq!(done(second, &folder, "HI HN HC"), "00, 00 001old, 00", "{what}"),
                        _ => kept_out(second, &folder, &format!("H{mode}"), kit.status),
                    }
                    assert_eq!(fs::read(folder.join("data")).unwrap(), before, "{what}");
                }
            }
            assert_eq!(first.does("HC"), "00");
            first.ends_well();
            assert_eq!(names(&folder), ["data"], "{}: {held}", kit.name());
        },
    );
}

/// FBR-144. Two runs which change a record each: the second one is kept out and changes nothing; when it comes again both changes are there. Each way beside each.
#[test]
fn updates_of_two_runs_sc23_6855_02() {
    let place = Place::new("dialects-updates");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, &Program, &Program)> = kits.iter().flat_map(|k| k.programs.iter().flat_map(move |a| k.programs.iter().map(move |b| (k, a, b)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, one, two)| {
            let what = format!("{}: {:?} beside {:?}", kit.name(), two.way, one.way);
            let folder = kit.data(&place, &format!("{:?}-{:?}", one.way, two.way));
            let mut first = Session::new(one, &folder);
            assert_eq!(first.all("FU FX1one"), "00, 00", "{what}");
            let second = Session::new(two, &folder).is_kept_out("FU", kit.status);
            assert_eq!(fs::read(folder.join("data")).unwrap(), kit.there, "{what}");
            assert_eq!(first.does("FC"), "00", "{what}");
            first.ends_well();
            // One which goes on after the status opens it now.
            let mut second = second.unwrap_or_else(|| Session::new(two, &folder));
            assert_eq!(second.all("FU FX2two FC FI FR1 FR2 FC"), "00, 00, 00, 00, 00 001one, 00 002two, 00", "{what}");
            second.ends_well();
            assert_eq!(names(&folder), ["data"], "{what}");
        },
    );
}

/// FBR-145. A run of Micro Focus beside one of GnuCOBOL or IBM, in both orders: each has the status of its own dialect (HRLHLHPDFA07).
#[test]
fn beside_a_run_of_micro_focus_hrlhlhpdfa07() {
    let place = Place::new("dialects-mf");
    for org in ORGS {
        let mf = Program::new("steps", &steps(org), "MF", Way::Run);
        let there = old(&place, &mf, &format!("MF-{org:?}"));
        for (dialect, status) in &OTHERS[..2] {
            let other = Program::new("steps", &steps(org), dialect, Way::Run);
            let folder = place.data(&format!("{org:?}-{}", dialect.replace(':', "-")), Some(&there));
            for (one, two, status) in [(&mf, &other, status.unwrap()), (&other, &mf, "9A")] {
                for held in ["FU", "FI"] {
                    let what = format!("{org:?}: {} beside {} {held}", two.dialect, one.dialect);
                    let mut first = Session::new(one, &folder);
                    assert_eq!(first.does(held), "00", "{what}");
                    let read = if held == "FI" { "00, 00" } else { &format!("{status}, 42") };
                    assert_eq!(done(two, &folder, "FI FC"), read, "{what}");
                    assert_eq!(done(two, &folder, "FU"), status, "{what}");
                    assert_eq!(first.does("FC"), "00", "{what}");
                    first.ends_well();
                    assert_eq!(names(&folder), ["data"], "{what}");
                }
            }
        }
    }
}

/// FBR-146 and FBR-147. Micro Focus with LOCK MODE IS AUTOMATIC, which shares the file, has it I-O: a reader of another dialect finds the mark of the writer. Once
/// a record is changed the changes beside the file refuse the OPEN before the lock is asked for.
#[test]
fn beside_a_shared_file_of_micro_focus_hrlhlhpdfa07() {
    let place = Place::new("dialects-mf-shared");
    let text = steps(Org::Relative).replace("FILE STATUS S.", "LOCK MODE IS AUTOMATIC FILE STATUS S.");
    let mf = Program::new("shared", &text, "MF", Way::Run);
    let there = old(&place, &mf, "MF");
    for (dialect, status) in &OTHERS[..2] {
        let other = Program::new("steps", &steps(Org::Relative), dialect, Way::Run);
        let folder = place.data(&dialect.replace(':', "-"), Some(&there));
        let mut first = Session::new(&mf, &folder);
        assert_eq!(first.does("FU"), "00", "{dialect}");
        for mode in ["FI", "FU", "FO"] {
            kept_out(&other, &folder, mode, *status);
        }
        assert_eq!(first.does("FX1one"), "00", "{dialect}");
        for mode in ["FI", "FU"] {
            let mut second = Session::new(&other, &folder);
            assert_eq!(second.does(mode), "", "{dialect}");
            let (code, errors) = second.ends();
            assert_eq!(code, Some(3), "{dialect}: {errors}");
            assert!(errors.contains("has changes of Micro Focus programs which are not in the data file yet"), "{dialect}: {errors}");
        }
        assert_eq!(first.does("FC"), "00", "{dialect}");
        first.ends_well();
        assert_eq!(done(&other, &folder, "FI FR1 FC"), "00, 00 001one, 00", "{dialect}");
    }
}

/// FBR-148. The clauses of GnuCOBOL for sharing change nothing, as in cobc 3.2: with each of them two runs read, and only one writes.
#[test]
fn clauses_of_gnucobol_change_nothing() {
    let place = Place::new("dialects-clauses");
    let plain = steps(Org::Relative);
    let select = |clause: &str| plain.replace("FILE STATUS S.", &format!("{clause} FILE STATUS S."));
    let open = |sharing: &str, lock: &str| {
        ["F", "G", "H"].iter().fold(plain.clone(), |text, f| {
            text.replace(&format!("OPEN INPUT {f}\n"), &format!("OPEN INPUT {sharing} {f} {lock}\n"))
                .replace(&format!("OPEN I-O {f}\n"), &format!("OPEN I-O {sharing} {f} {lock}\n"))
        })
    };
    let texts = [
        select("LOCK MODE IS MANUAL"),
        select("LOCK MODE IS AUTOMATIC"),
        select("LOCK MODE IS EXCLUSIVE"),
        select("LOCK MODE IS MANUAL WITH LOCK ON MULTIPLE RECORDS"),
        select("SHARING WITH ALL OTHER"),
        select("SHARING WITH NO OTHER"),
        open("SHARING WITH ALL OTHER", ""),
        open("SHARING WITH NO OTHER", ""),
        open("", "WITH LOCK"),
    ];
    let there = old(&place, &Program::new("steps", &plain, "GC", Way::Run), "GC");
    let ways = ways();
    let texts: Vec<(usize, String)> = texts.into_iter().enumerate().collect();
    parallel::each(
        &texts,
        || (),
        |_, (i, text)| {
            assert_ne!(text, &plain, "{i}");
            let programs: Vec<Program> = ways.iter().map(|way| Program::new(&format!("clauses-{i}"), text, "GC", *way)).collect();
            let folder = place.data(&format!("data-{i}"), Some(&there));
            for (held, reads) in [("FI", "00, 00"), ("FU", "61, 42")] {
                let mut first = Session::new(&programs[0], &folder);
                assert_eq!(first.does(held), "00", "{i}");
                for second in &programs {
                    assert_eq!(done(second, &folder, "FI FC"), reads, "{i}, {:?}, beside {held}", second.way);
                    assert_eq!(done(second, &folder, "FU"), "61", "{i}, {:?}, beside {held}", second.way);
                }
                assert_eq!(first.does("FC"), "00", "{i}");
                first.ends_well();
            }
        },
    );
}

/// FBR-149. Two files of one run on one relative file are both open I-O, and both changes are kept.
#[test]
fn two_files_of_one_run_relative_ix_33() {
    let place = Place::new("dialects-one-run");
    for kit in kits(&place, &ALL, &[Org::Relative]) {
        for program in &kit.programs {
            for (i, close) in ["FC GC", "GC FC"].into_iter().enumerate() {
                let folder = kit.data(&place, &format!("{:?}-{i}", program.way));
                let steps = format!("FU GU FX1one GX2two {close} FI FR1 FR2 FC");
                assert_eq!(done(program, &folder, &steps), "00, 00, 00, 00, 00, 00, 00, 00 001one, 00 002two, 00", "{}: {:?}, {close}", kit.name(), program.way);
            }
        }
    }
}

/// FBR-150. In GnuCOBOL each of two files on one indexed file has it as it was at OPEN, and the CLOSE which comes last wins, as in cobc 3.2 with BDB.
#[test]
fn two_files_of_one_run_on_an_indexed_file_of_gnucobol() {
    let place = Place::new("dialects-one-run-gc");
    let kit = kits(&place, &["GC"], &[Org::Indexed]).remove(0);
    for program in &kit.programs {
        for (i, (close, found)) in [("FC GC", "00 001old, 00 002two"), ("GC FC", "00 001one, 00 002old")].into_iter().enumerate() {
            let folder = kit.data(&place, &format!("{:?}-{i}", program.way));
            let steps = format!("FU GU FX1one GX2two {close} FI FR1 FR2 FC");
            assert_eq!(done(program, &folder, &steps), format!("00, 00, 00, 00, 00, 00, 00, {found}, 00"), "{:?}, {close}", program.way);
        }
    }
}

/// FBR-159. The run keeps the file for itself alone until its last SELECT which can write is closed. While only one which reads is open after that, others read too.
#[test]
fn the_lock_goes_with_the_last_file_of_the_run() {
    let place = Place::new("dialects-last");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, &Program)> = kits.iter().flat_map(|k| k.programs.iter().map(move |p| (k, p))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, program)| {
            for (i, (opens, first, last, only_reads)) in
                [("FU GI", "FC", "GC", true), ("FI GU", "GC", "FC", true), ("FU GU", "FC", "GC", false), ("FU GI", "GC", "FC", false)].into_iter().enumerate()
            {
                let what = format!("{}: {:?}: {opens}", kit.name(), program.way);
                let folder = kit.data(&place, &format!("{:?}-{i}", program.way));
                let mut holds = Session::new(program, &folder);
                assert_eq!(holds.all(&format!("{opens} {first}")), "00, 00, 00", "{what}");
                match only_reads {
                    true => assert_eq!(done(kit.run(), &folder, "FI FR1 FC"), "00, 00 001old, 00", "{what}"),
                    false => kept_out(kit.run(), &folder, "FI", kit.status),
                }
                kept_out(kit.run(), &folder, "FU", kit.status);
                assert_eq!(holds.does(last), "00", "{what}");
                assert_eq!(done(kit.run(), &folder, "FU FC"), "00, 00", "{what}");
                holds.ends_well();
                assert_eq!(names(&folder), ["data"], "{what}");
            }
        },
    );
}

/// FBR-160. A run which reads the file, as another one does, does not get it for writing too, and goes on reading.
#[test]
fn a_reader_which_writes_too_beside_another_reader_sc23_6855_02() {
    let place = Place::new("dialects-reader");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, &Program)> = kits.iter().flat_map(|k| k.programs.iter().map(move |p| (k, p))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, program)| {
            let what = format!("{}: {:?}", kit.name(), program.way);
            let folder = kit.data(&place, &format!("{:?}", program.way));
            let mut other = Session::new(kit.run(), &folder);
            assert_eq!(other.does("FI"), "00", "{what}");
            let mut reads = Session::new(program, &folder);
            assert_eq!(reads.does("FI"), "00", "{what}");
            if let Some(mut reads) = reads.is_kept_out("GU", kit.status) {
                assert_eq!(reads.all("FR1 GI GR2 FC GC"), "00 001old, 00, 00 002old, 00, 00", "{what}");
                reads.ends_well();
            }
            assert_eq!(other.all("FR1 FC"), "00 001old, 00", "{what}");
            other.ends_well();
            assert_eq!(names(&folder), ["data"], "{what}");
        },
    );
}

/// FBR-196. An OPEN which fails gives back what it took of the lock: beside F, which only reads, OPEN OUTPUT of a file which may only be read has 37, and other runs still read. So it is in
/// Micro Focus, where a version which does not look at its run unit opens both (UFI024).
#[cfg(unix)]
#[test]
fn an_open_which_fails_keeps_no_reader_out_ufi024() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new("dialects-failed");
    let kits = kits(&place, &ALL, &ORGS);
    let ways = ways();
    let old_mf: Vec<Program> = parallel::each(&ways, || (), |_, way| Program::by("steps", &steps(Org::Relative), "MF:OC-4.1", *way, &["UFI024=unguaranteed"]));
    let there = old(&place, &old_mf[0], "MF-OC-4.1");
    let mut cases: Vec<(&Program, &Program, &[u8], &str, String)> =
        kits.iter().flat_map(|k| k.programs.iter().map(move |p| (p, k.run(), &k.there[..], "GO", format!("{}: {:?}", k.name(), p.way)))).collect();
    // I-O of such a file has 37 in Micro Focus.
    cases.extend(old_mf.iter().map(|p| (p, &old_mf[0], &there[..], "GU", format!("MF:OC-4.1: {:?}", p.way))));
    parallel::each(
        &cases,
        || (),
        |_, (program, other, there, fails, what)| {
            let folder = place.data(&what.replace([':', ' '], "-"), Some(there));
            let data = folder.join("data");
            fs::set_permissions(&data, fs::Permissions::from_mode(0o444)).unwrap();
            if fs::OpenOptions::new().append(true).open(&data).is_ok() {
                return eprintln!("Skipped: the user can write every file.");
            }
            let mut reads = Session::new(program, &folder);
            assert_eq!(reads.all(&format!("FI {fails}")), "00, 37", "{what}");
            assert_eq!(done(other, &folder, "FI FR1 FC"), "00, 00 001old, 00", "{what}");
            assert_eq!(reads.all("FR1 FC"), "00 001old, 00", "{what}");
            let (code, errors) = reads.ends();
            assert_eq!(code, Some(0), "{what}: {errors}");
            assert_eq!(names(&folder), ["data"], "{what}");
            fs::set_permissions(&data, fs::Permissions::from_mode(0o644)).unwrap();
        },
    );
}

/// FBR-046. In Micro Focus a run which has the file for reading and for writing has it alone from then on, also after the CLOSE of the one which writes.
#[test]
fn an_older_version_keeps_the_file_alone_ufi024_fhmusr_6_2_2() {
    let place = Place::new("dialects-stays");
    let programs: Vec<Program> = parallel::each(&ways(), || (), |_, way| Program::by("steps", &steps(Org::Relative), "MF:OC-4.1", *way, &["UFI024=unguaranteed"]));
    let there = old(&place, &programs[0], "MF-OC-4.1-stays");
    for program in &programs {
        let folder = place.data(&format!("{:?}", program.way), Some(&there));
        let mut first = Session::new(program, &folder);
        assert_eq!(first.all("FI GU GC"), "00, 00, 00", "{:?}", program.way);
        assert_eq!(done(&programs[0], &folder, "FI"), "9A", "{:?}", program.way);
        assert_eq!(first.does("FC"), "00", "{:?}", program.way);
        assert_eq!(done(&programs[0], &folder, "FI FC"), "00, 00", "{:?}", program.way);
        assert_eq!(first.ends().0, Some(0), "{:?}", program.way);
    }
}

/// FBR-163. The lock of a run which was killed is free at once, and the next run takes the empty file away. On Windows it can take a moment: FBR-164.
#[test]
fn a_killed_run_keeps_nobody_out() {
    let place = Place::new("dialects-killed");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, &Program)> = kits.iter().flat_map(|k| k.programs.iter().map(move |p| (k, p))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, program)| {
            let what = format!("{}: {:?}", kit.name(), program.way);
            let folder = kit.data(&place, &format!("{:?}", program.way));
            let mut first = Session::new(program, &folder);
            assert_eq!(first.all("FU FX1one"), "00, 00", "{what}");
            first.kill();
            assert_eq!(names(&folder), ["data", LOCK], "{what}");
            assert_eq!(done(program, &folder, "FU FR1 FX2two FC"), "00, 00 001old, 00, 00", "{what}");
            assert_eq!(names(&folder), ["data"], "{what}");
        },
    );
}

/// FBR-164. How long an OPEN takes in Windows while another run has the file: 0.2 seconds more for I-O, and not 20 times that for INPUT.
#[cfg(windows)]
#[test]
fn an_open_beside_another_run_ends_soon_on_windows() {
    let place = Place::new("dialects-soon");
    for kit in kits(&place, &["GC"], &ORGS) {
        for program in &kit.programs {
            let folder = kit.data(&place, &format!("{:?}", program.way));
            let mut first = Session::new(kit.run(), &folder);
            assert_eq!(first.does("FU"), "00");
            let mut second = Session::new(program, &folder);
            // The start of the run does not count.
            assert_eq!(second.does("FC"), "42");
            for mode in ["FI", "FU"] {
                let start = Instant::now();
                assert_eq!(second.does(mode), "61", "{:?}, {mode}", program.way);
                assert!(start.elapsed().as_secs_f32() < 3.0, "{:?}, {mode}: {:?}", program.way, start.elapsed());
            }
            second.ends_well();
            assert_eq!(first.does("FC"), "00");
            first.ends_well();
        }
    }
}

/// The folder while nothing can be made in it, or none for a user who can write every folder.
#[cfg(unix)]
struct Closed<'a>(&'a Path);

#[cfg(unix)]
impl Closed<'_> {
    fn new(folder: &Path) -> Option<Closed<'_>> {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).unwrap();
        let closed = Closed(folder);
        if fs::write(folder.join("probe"), "").is_ok() {
            eprintln!("Skipped: the user can write every folder.");
            return None;
        }
        Some(closed)
    }
}

#[cfg(unix)]
impl Drop for Closed<'_> {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o755));
        let _ = fs::remove_file(self.0.join("probe"));
    }
}

/// FBR-165 and FBR-166. Where no file can be made beside the data an OPEN which writes goes on with one warning for the file, and INPUT without one. OPEN OUTPUT
/// empties the file at once, as before, and not at CLOSE as in Micro Focus: a run which is killed then leaves it empty.
#[cfg(unix)]
#[test]
fn a_folder_in_which_no_lock_can_be_made() {
    let place = Place::new("dialects-folder");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, &Program)> = kits.iter().flat_map(|k| k.programs.iter().map(move |p| (k, p))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, program)| {
            let what = format!("{}: {:?}", kit.name(), program.way);
            let folder = kit.data(&place, &format!("{:?}", program.way));
            let Some(closed) = Closed::new(&folder) else {
                return;
            };
            assert_eq!(done(program, &folder, "FI FR1 FC"), "00, 00 001old, 00", "{what}");
            let mut writes = Session::new(program, &folder);
            assert_eq!(writes.all("FU FX1one FC HE HC FI FR1 FC"), "00, 00, 00, 00, 00, 00, 00 001one, 00", "{what}");
            let (code, errors) = writes.ends();
            assert_eq!(code, Some(0), "{what}: {errors}");
            warned(&errors, 1, &what);
            let mut empties = Session::new(program, &folder);
            assert_eq!(empties.does("FO"), "00", "{what}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), b"", "{what}");
            empties.kill();
            assert_eq!(done(program, &folder, "FI FR1 FC"), "00, 23, 00", "{what}");
            drop(closed);
            assert_eq!(names(&folder), ["data"], "{what}");
        },
    );
}

/// FBR-167 and FBR-168. A file which may only be read opens as before, and no lock stays beside it. While another run has it GnuCOBOL gives 61, where cobc 3.2 has
/// 37: the lock is asked for first.
#[cfg(unix)]
#[test]
fn a_file_which_may_only_be_read() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new("dialects-protected");
    for kit in kits(&place, &ALL, &ORGS) {
        let folder = kit.data(&place, "data");
        let data = folder.join("data");
        fs::set_permissions(&data, fs::Permissions::from_mode(0o444)).unwrap();
        if fs::OpenOptions::new().append(true).open(&data).is_ok() {
            return eprintln!("Skipped: the user can write every file.");
        }
        for program in &kit.programs {
            assert_eq!(done(program, &folder, "HI HC HU HC HE HC HO"), "00, 00, 00, 00, 00, 00, 37", "{}: {:?}", kit.name(), program.way);
            assert_eq!(names(&folder), ["data"], "{}: {:?}", kit.name(), program.way);
        }
        if kit.dialect == "GC" {
            fs::set_permissions(&data, fs::Permissions::from_mode(0o644)).unwrap();
            let mut first = Session::new(kit.run(), &folder);
            assert_eq!(first.does("FU"), "00");
            fs::set_permissions(&data, fs::Permissions::from_mode(0o444)).unwrap();
            for program in &kit.programs {
                assert_eq!(done(program, &folder, "FU"), "61", "{:?}, {:?}", kit.org, program.way);
            }
            first.kill();
        }
        fs::set_permissions(&data, fs::Permissions::from_mode(0o644)).unwrap();
    }
}

/// FBR-169. What is no regular file takes no lock, and none is kept for an OPTIONAL file which is not there: two runs which find none are both open.
#[cfg(unix)]
#[test]
fn a_device_and_an_optional_file_which_is_not_there() {
    let place = Place::new("dialects-optional");
    let text = steps(Org::Relative).replace("SELECT F ", "SELECT OPTIONAL F ").replace("SELECT H ASSIGN TO \"data\"", "SELECT H ASSIGN TO \"/dev/null\"");
    for dialect in ALL {
        let program = Program::new("optional", &text, dialect, Way::Run);
        let folder = place.data(&dialect.replace(':', "-"), None);
        let mut one = Session::new(&program, &folder);
        assert_eq!(one.all("FI HO"), "05, 00", "{dialect}");
        assert_eq!(done(&program, &folder, "FI FC HO HC HI HC"), "05, 00, 00, 00, 00, 00", "{dialect}");
        assert_eq!(names(&folder), [""; 0], "{dialect}");
        assert_eq!(one.all("FC HC FU FC"), "00, 00, 05, 00", "{dialect}");
        one.ends_well();
        assert_eq!(names(&folder), ["data"], "{dialect}");
    }
}

/// FBR-170. A symbolic link and a hard link lead to the same file, so another run is kept out by each name.
#[cfg(unix)]
#[test]
fn other_names_of_the_file() {
    let place = Place::new("dialects-names");
    let kits = kits(&place, &ALL[..2], &ORGS);
    let ways = ways();
    let cases: Vec<(&Kit, &str, Way)> = kits.iter().flat_map(|k| ways.iter().flat_map(move |w| ["link", "hard"].map(|n| (k, n, *w)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, name, way)| {
            let what = format!("{}: {name}, {way:?}", kit.name());
            let folder = kit.data(&place, &format!("{name}-{way:?}"));
            std::os::unix::fs::symlink("data", folder.join("link")).unwrap();
            if *name == "hard" {
                fs::hard_link(folder.join("data"), folder.join("hard")).unwrap();
            }
            let other = Program::new(name, &steps(kit.org).replace("\"data\"", &format!("\"{name}\"")), kit.dialect, *way);
            let mut first = Session::new(kit.run(), &folder);
            assert_eq!(first.does("FU"), "00", "{what}");
            for mode in ["FI", "FU"] {
                assert_eq!(done(&other, &folder, mode), kit.status.unwrap(), "{what}");
            }
            assert_eq!(first.all("FX1one FC"), "00, 00", "{what}");
            first.ends_well();
            assert_eq!(done(&other, &folder, "FU FR1 FC"), "00, 00 001one, 00", "{what}");
        },
    );
}

/// A program of its own with the file F at `data`, `working` and `procedure`, and whatever follows. An ACCEPT W parts what is displayed.
fn plain(name: &str, org: Org, file: &str, working: &str, procedure: &str) -> String {
    let (kind, key) = if org == Org::Relative { ("RELATIVE", "") } else { ("INDEXED", "RECORD KEY K") };
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO \"data\" ORGANIZATION {kind} ACCESS SEQUENTIAL {key} FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F{file}.\n01 R.\n 02 K PIC X(3).\n 02 V PIC X(3).\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 W PIC X.\n{working}PROCEDURE DIVISION.\n{procedure}\n"
    )
}

/// FBR-171. An EXTERNAL file which the main program opened and a called one changed is one file: it is kept until its CLOSE.
#[test]
fn an_external_file_sc23_6855_02() {
    let place = Place::new("dialects-external");
    let kits = kits(&place, &ALL, &ORGS);
    let ways = ways();
    let cases: Vec<(&Kit, Way)> = kits.iter().flat_map(|k| ways.iter().map(move |w| (k, *w))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way)| {
            let what = format!("{}: {way:?}", kit.name());
            let sub = plain("SUB1", kit.org, " IS EXTERNAL", "", "P. READ F. MOVE \"one\" TO V. REWRITE R. EXIT PROGRAM.\nEND PROGRAM SUB1.");
            let main = "P. ACCEPT W. OPEN I-O F. CALL \"SUB1\". DISPLAY S. ACCEPT W. CLOSE F. DISPLAY S. ACCEPT W. STOP RUN.";
            let text = format!("{}{sub}END PROGRAM T.\n", plain("T", kit.org, " IS EXTERNAL", "", main));
            let program = Program::new("external", &text, kit.dialect, *way);
            let folder = kit.data(&place, &format!("{way:?}"));
            let mut first = Session::new(&program, &folder);
            assert_eq!(first.does("x"), "00", "{what}");
            for mode in ["FI", "FU"] {
                kept_out(kit.run(), &folder, mode, kit.status);
            }
            assert_eq!(first.does("x"), "00", "{what}");
            assert_eq!(done(kit.run(), &folder, "FU FR1 FC"), "00, 00 001one, 00", "{what}");
            first.ends_well();
        },
    );
}

/// FBR-172. A file which a called program left open is kept until CANCEL, and one which is still open at STOP RUN until the end of the run; the changes are in the
/// file. After CLOSE and a new OPEN it is kept again, and after CLOSE WITH LOCK others have it.
#[test]
fn a_file_which_is_left_open_sc23_6855_02() {
    let place = Place::new("dialects-left");
    let kits = kits(&place, &ALL, &ORGS);
    let ways = ways();
    let cases: Vec<(&Kit, usize, Way)> = kits.iter().flat_map(|k| ways.iter().enumerate().map(move |(i, w)| (k, i, *w))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, i, way)| {
            let what = format!("{}: {way:?}", kit.name());
            let sub = plain("SUB1", kit.org, "", "", "P. OPEN I-O F. READ F. MOVE \"one\" TO V. REWRITE R. DISPLAY S. EXIT PROGRAM.\nEND PROGRAM SUB1.");
            let text = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X.\nPROCEDURE DIVISION.\n\
             P. ACCEPT W. CALL \"SUB1\". ACCEPT W. CANCEL \"SUB1\". DISPLAY \"gone\". ACCEPT W. STOP RUN.\n{sub}END PROGRAM T.\n"
            );
            let cancels = Program::new("cancels", &text, kit.dialect, *way);
            let folder = kit.data(&place, &format!("cancel-{way:?}"));
            let mut first = Session::new(&cancels, &folder);
            assert_eq!(first.does("x"), "00", "{what}");
            kept_out(kit.run(), &folder, "FI", kit.status);
            assert_eq!(first.does("x"), "gone", "{what}");
            assert_eq!(done(kit.run(), &folder, "FU FR1 FC"), "00, 00 001one, 00", "{what}");
            first.ends_well();

            let folder = kit.data(&place, &format!("left-{way:?}"));
            let mut first = Session::new(&kit.programs[*i], &folder);
            assert_eq!(first.all("FU FC FU FX1one"), "00, 00, 00, 00", "{what}");
            kept_out(kit.run(), &folder, "FI", kit.status);
            first.ends_well();
            assert_eq!(done(kit.run(), &folder, "FU FR1 FC"), "00, 00 001one, 00", "{what}");

            let mut first = Session::new(&kit.programs[*i], &folder);
            assert_eq!(first.all("FU FL FU"), "00, 00, 38", "{what}");
            assert_eq!(done(kit.run(), &folder, "FU FC"), "00, 00", "{what}");
            first.ends_well();
            assert_eq!(names(&folder), ["data"], "{what}");
        },
    );
}

/// FBR-173 and FBR-174. SORT opens the file of USING or GIVING, which another run has. GnuCOBOL goes on with SORT-RETURN 16, nothing in the output and the status as it was
/// (cobc 3.2, measured); in IBM and ISO 1985 the run ends, and nothing is written.
#[test]
fn sort_with_a_file_of_another_run() {
    let place = Place::new("dialects-sort");
    let kits = kits(&place, &ALL, &[Org::Relative]);
    let ways = ways();
    let cases: Vec<(&Kit, Way, bool)> = kits.iter().flat_map(|k| ways.iter().flat_map(move |w| [true, false].map(|using| (k, *w, using)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way, is_using)| {
            let what = format!("{}: {way:?}, {}", kit.name(), if *is_using { "USING" } else { "GIVING" });
            let sorts = if *is_using { "USING F GIVING O" } else { "USING O GIVING F" };
            // Java does not translate SORT-RETURN.
            let has_return = kit.dialect == "GC" && *way != Way::Java;
            let shown = if has_return { "MOVE SORT-RETURN TO C. DISPLAY S \" \" C." } else { "DISPLAY S." };
            let text =
                plain("T", Org::Relative, "", "01 C PIC 9(4).\n", &format!("P. ACCEPT W. MOVE \"--\" TO S. SORT D ON ASCENDING KEY DR {sorts}. {shown} ACCEPT W. STOP RUN."))
                    .replace("DATA DIVISION.", "SELECT O ASSIGN TO \"other\" ORGANIZATION SEQUENTIAL.\nSELECT D ASSIGN TO \"work\".\nDATA DIVISION.")
                    .replace("WORKING-STORAGE", "FD O.\n01 Q PIC X(6).\nSD D.\n01 DR PIC X(6).\nWORKING-STORAGE");
            // The status which another run gives is told by the end of the run where the program has no FILE STATUS.
            let text = if kit.dialect == "GC" { text } else { text.replace(" FILE STATUS S.", ".") };
            let program = Program::new("sorts", &text, kit.dialect, *way);
            let folder = kit.data(&place, &format!("{way:?}-{is_using}"));
            fs::write(folder.join("other"), "009new").unwrap();
            let mut first = Session::new(kit.run(), &folder);
            assert_eq!(first.does("FU"), "00", "{what}");
            let mut second = Session::new(&program, &folder);
            let line = second.does("x");
            let (code, errors) = second.ends();
            let other = fs::read_to_string(folder.join("other")).unwrap();
            match (kit.dialect, kit.status) {
                ("GC", _) => {
                    assert_eq!((line.as_str(), code), (if has_return { "-- 0016" } else { "--" }, Some(0)), "{what}: {errors}");
                    assert_eq!(other, if *is_using { "" } else { "009new" }, "{what}");
                }
                (_, Some(status)) => {
                    assert_eq!((line.as_str(), code), ("", Some(3)), "{what}: {errors}");
                    assert!(errors.contains(&format!("opening F (data) failed with the status {status}")), "{what}: {errors}");
                    assert_eq!(other, "009new", "{what}");
                }
                _ => {
                    assert_eq!((line.as_str(), code), ("", Some(3)), "{what}: {errors}");
                    no_status(&errors, "F (data)", if *is_using { "INPUT" } else { "OUTPUT" }, &what);
                    assert_eq!(other, "009new", "{what}");
                }
            }
            assert_eq!(fs::read(folder.join("data")).unwrap(), kit.there, "{what}");
            assert_eq!(first.does("FC"), "00", "{what}");
            first.ends_well();
        },
    );
}

/// FBR-199. SORT with a USE procedure for the file of USING: IBM performs it with 93, and the run ends after it unless it puts 16 into SORT-RETURN; GnuCOBOL does not perform it;
/// in ISO 1985 the run ends before it.
#[test]
fn sort_with_a_file_of_another_run_and_a_use_procedure() {
    let place = Place::new("dialects-sort-use");
    let kits = kits(&place, &ALL, &[Org::Relative]);
    let ways = ways();
    let cases: Vec<(&Kit, Way, bool)> = kits.iter().flat_map(|k| ways.iter().flat_map(move |w| [false, true].map(|goes_on| (k, *w, goes_on)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way, goes_on)| {
            // Java does not translate SORT-RETURN.
            if *goes_on && (*way == Way::Java || kit.dialect != "IBM:6.4") {
                return;
            }
            let what = format!("{}: {way:?}, {goes_on}", kit.name());
            let more = if *goes_on { " MOVE 16 TO SORT-RETURN." } else { "" };
            let body = format!(
                "DECLARATIVES.\nBAD SECTION.\n    USE AFTER STANDARD ERROR PROCEDURE ON F.\nB. DISPLAY \"used \" S \" \" WITH NO ADVANCING.{more}\nEND DECLARATIVES.\n\
                 MAIN SECTION.\nP. ACCEPT W. MOVE \"--\" TO S. SORT D ON ASCENDING KEY DR USING F GIVING O. DISPLAY \"goes on\". ACCEPT W. STOP RUN."
            );
            let text = plain("T", Org::Relative, "", "", &body)
                .replace("DATA DIVISION.", "SELECT O ASSIGN TO \"other\" ORGANIZATION SEQUENTIAL.\nSELECT D ASSIGN TO \"work\".\nDATA DIVISION.")
                .replace("WORKING-STORAGE", "FD O.\n01 Q PIC X(6).\nSD D.\n01 DR PIC X(6).\nWORKING-STORAGE");
            let program = Program::new("sorts-use", &text, kit.dialect, *way);
            let folder = kit.data(&place, &format!("{way:?}-{goes_on}"));
            fs::write(folder.join("other"), "009new").unwrap();
            let mut first = Session::new(kit.run(), &folder);
            assert_eq!(first.does("FU"), "00", "{what}");
            let mut second = Session::new(&program, &folder);
            let line = second.does("x");
            let (code, errors) = second.ends();
            match kit.dialect {
                "GC" => assert_eq!((line.as_str(), code), ("goes on", Some(0)), "{what}: {errors}"),
                "ISO:1985" => {
                    assert_eq!((line.as_str(), code), ("", Some(3)), "{what}: {errors}");
                    no_status(&errors, "F (data)", "INPUT", &what);
                }
                _ if *goes_on => assert_eq!((line.as_str(), code), ("used 93 goes on", Some(0)), "{what}: {errors}"),
                _ => {
                    assert_eq!((line.as_str(), code), ("used 93", Some(3)), "{what}: {errors}");
                    assert!(errors.contains("SORT and MERGE after the USE procedure for F came to its end, unless that puts 16 in SORT-RETURN"), "{what}: {errors}");
                }
            }
            assert_eq!(fs::read(folder.join("data")).unwrap(), kit.there, "{what}");
            assert_eq!(first.does("FC"), "00", "{what}");
            first.ends_well();
        },
    );
}

/// FBR-175 and FBR-177. Without a FILE STATUS the run ends and tells the status, and a USE procedure is performed; in ISO 1985, which has no status, the run ends with
/// the message, whatever the program has.
#[test]
fn without_a_status_and_with_a_use_procedure() {
    let place = Place::new("dialects-use");
    let kits = kits(&place, &ALL, &[Org::Relative]);
    let ways = ways();
    let cases: Vec<(&Kit, Way)> = kits.iter().flat_map(|k| ways.iter().map(move |w| (k, *w))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way)| {
            let what = format!("{}: {way:?}", kit.name());
            let body = "MAIN SECTION.\nP. ACCEPT W. OPEN I-O F. DISPLAY \"goes on\". ACCEPT W. STOP RUN.";
            let bare = plain("T", Org::Relative, "", "", body).replace(" FILE STATUS S.", ".");
            let used = "DECLARATIVES.\nBAD SECTION.\n    USE AFTER STANDARD ERROR PROCEDURE ON I-O.\nB. DISPLAY \"used\" WITH NO ADVANCING.\nEND DECLARATIVES.\n";
            let uses = plain("T", Org::Relative, "", "", &format!("{used}{body}"));
            let bare = Program::new("bare", &bare, kit.dialect, *way);
            let uses = Program::new("uses", &uses, kit.dialect, *way);
            let folder = kit.data(&place, &format!("{way:?}"));
            let mut first = Session::new(kit.run(), &folder);
            assert_eq!(first.does("FU"), "00", "{what}");
            let mut second = Session::new(&bare, &folder);
            assert_eq!(second.does("x"), "", "{what}");
            let (code, errors) = second.ends();
            assert_eq!(code, Some(3), "{what}: {errors}");
            match kit.status {
                Some(status) => {
                    assert!(errors.contains(&format!("opening F (data) failed with the status {status}")), "{what}: {errors}");
                    let mut second = Session::new(&uses, &folder);
                    assert_eq!(second.does("x"), "usedgoes on", "{what}");
                    second.ends_well();
                }
                None => {
                    no_status(&errors, "F (data)", "I-O", &what);
                    let mut second = Session::new(&uses, &folder);
                    assert_eq!(second.does("x"), "", "{what}");
                    let (code, errors) = second.ends();
                    assert_eq!(code, Some(3), "{what}: {errors}");
                    no_status(&errors, "F (data)", "I-O", &what);
                }
            }
            assert_eq!(first.does("FC"), "00", "{what}");
            first.ends_well();
        },
    );
}

/// FBR-176. The functions for the last exception after 61, as in cobc 3.2.
#[test]
fn exception_functions_of_gnucobol_after_61() {
    let place = Place::new("dialects-exception");
    let kit = kits(&place, &["GC"], &[Org::Relative]).remove(0);
    let shows = "P. ACCEPT W. OPEN I-O F. DISPLAY FUNCTION TRIM (FUNCTION EXCEPTION-STATUS) \" \" FUNCTION EXCEPTION-FILE. ACCEPT W. STOP RUN.";
    let shows = Program::new("exception", &plain("T", Org::Relative, "", "", shows), "GC", Way::Run);
    let folder = kit.data(&place, "data");
    let mut first = Session::new(kit.run(), &folder);
    assert_eq!(first.does("FU"), "00");
    let mut second = Session::new(&shows, &folder);
    assert_eq!(second.does("x"), "EC-I-O-FILE-SHARING 61F");
    second.ends_well();
    assert_eq!(first.does("FC"), "00");
    first.ends_well();
}

/// FBR-178 and FBR-179. The rules tell how files are, not the name of the dialect: with `--rules` the status is that of the rules given. By their own rules ACU, RM, Fujitsu and
/// Hitachi run no program with a relative file.
#[test]
fn the_rules_tell_the_status_and_not_the_dialect() {
    let place = Place::new("dialects-rules");
    let folder = place.data("data", None);
    let cobol = folder.join("T.cbl");
    fs::write(&cobol, short_lines::parted(&steps(Org::Relative))).unwrap();
    let run = |dialect: &str, rules: Option<&str>| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args(["run", "--format", "FREE", "--dialect", dialect]).args(rules.iter().flat_map(|r| ["--rules", r])).arg(&cobol).current_dir(&folder).env_remove("COBALTITE_INPUT");
        Session::of(c, Way::Run, format!("{dialect} {rules:?}"))
    };
    for (rules, status) in [("IBM", Some("93")), ("GC", Some("61")), ("ISO1985", None), ("MF", Some("9A"))] {
        let mut first = run("ACU", Some(rules));
        assert_eq!(first.all("FO FW1old FC FU"), "00, 00, 00, 00", "{rules}");
        if let Some(second) = run("ACU", Some(rules)).is_kept_out("FU", status) {
            second.ends_well();
        }
        assert_eq!(first.does("FC"), "00", "{rules}");
        first.ends_well();
    }
    for dialect in ["ACU", "RM", "FUJITSU", "HITACHI"] {
        let (code, errors) = run(dialect, None).ends();
        assert!(code != Some(0) && !errors.is_empty(), "{dialect}: {errors}");
    }
}

/// FBR-052. A sequential file of GnuCOBOL takes no lock: not yet, cobc 3.2 has 61 for it too.
#[test]
fn a_sequential_file_of_gnucobol_takes_no_lock() {
    let place = Place::new("dialects-sequential");
    for organization in ["SEQUENTIAL", "LINE SEQUENTIAL"] {
        let programs = in_ways("sequential", &source("", organization, "OPEN EXTEND F PERFORM TELL ACCEPT W CLOSE F"), "GC", &ways());
        for program in &programs {
            let folder = place.data(&format!("{}-{:?}", organization.replace(' ', "-"), program.way), Some(b"001old"));
            let first = program.holding(&folder);
            assert_eq!(names(&folder), ["data"], "{organization}, {:?}", program.way);
            assert_eq!(program.holding(&folder).end(), "", "{organization}, {:?}", program.way);
            assert_eq!(first.end(), "", "{organization}, {:?}", program.way);
        }
    }
}

/// The part of docs/using/other-results.md under this heading, in each of its three languages.
fn parts_of_the_guide(headings: [&str; 3]) -> [String; 3] {
    let pages = [
        include_str!("../../../../docs/using/other-results.md"),
        include_str!("../../../../docs/zh/using/other-results.md"),
        include_str!("../../../../docs/ja/using/other-results.md"),
    ];
    let mut parts = pages.into_iter().zip(headings).map(|(page, heading)| {
        let page = page.replace('\r', "");
        let (_, part) = page.split_once(&format!("\n## {heading}\n")).unwrap_or_else(|| panic!("{heading}"));
        part.split("\n## ").next().unwrap().to_string()
    });
    [(); 3].map(|_| parts.next().unwrap())
}

/// The first block of this kind in each of them, which is the same in all.
fn block(parts: &[String; 3], kind: &str) -> String {
    let blocks: Vec<&str> = parts.iter().map(|p| p.split_once(&format!("```{kind}\n")).unwrap().1.split("```").next().unwrap()).collect();
    assert!(blocks.iter().all(|b| *b == blocks[0]), "{kind}");
    blocks[0].to_string()
}

/// The example of the guide, BUSY, asks for the status, and the guide quotes what the others are told: the statuses, the message of ISO 1985 and the warning.
#[test]
fn the_program_of_the_guide_for_a_file_of_another_run() {
    let parts =
        parts_of_the_guide(["A relative or indexed file which another run has open", "另一个运行打开着的相对文件或索引文件", "別の実行が開いている相対ファイルと索引ファイル"]);
    let (source, shown) = (block(&parts, "cobol"), block(&parts, "text"));
    let no_status =
        "not supported: OPEN I-O of the file STOCK (stock.dat), which another run has open: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and \
                     there is none here; the file was not opened. Start this run again when the other one has closed it";
    for part in &parts {
        for text in [no_status, "opening STOCK (stock.dat) failed with the status 61", "other runs are not kept from the file"] {
            assert!(part.contains(&format!("`{text}`")), "{text}");
        }
    }
    // In fixed format in the guide, and free here.
    let source = source.lines().map(str::trim_start).collect::<Vec<_>>().join("\n").replace("PROGRAM-ID. BUSY.", "PROGRAM-ID. T.");
    let bare = source.replace("RELATIVE KEY IS STOCK-NUMBER\nFILE STATUS IS FILE-STATE.", "RELATIVE KEY IS STOCK-NUMBER.");
    assert_ne!(bare, source);
    let place = Place::new("dialects-guide");
    let kits = kits(&place, &ALL, &[Org::Relative]);
    for kit in &kits {
        let holds = Program::new("holds", &steps(Org::Relative).replace("\"data\"", "\"stock.dat\""), kit.dialect, Way::Run);
        let busy = in_ways("busy", &source, kit.dialect, &ways());
        let bare = in_ways("bare", &bare, kit.dialect, &ways());
        let folder = place.data(&kit.name(), None);
        fs::write(folder.join("stock.dat"), &kit.there).unwrap();
        for (busy, bare) in busy.iter().zip(&bare) {
            let what = format!("{}: {:?}", kit.name(), busy.way);
            let mut first = Session::new(&holds, &folder);
            assert_eq!(first.does("FU"), "00", "{what}");
            let (code, out, errors) = busy.ran(&folder);
            match kit.status {
                Some(status) => {
                    assert_eq!((code, &out), (Some(0), &shown), "{what}: {errors}");
                    let (code, _, errors) = bare.ran(&folder);
                    assert!(code == Some(3) && errors.contains(&format!("opening STOCK (stock.dat) failed with the status {status}")), "{what}: {errors}");
                }
                None => assert!(code == Some(3) && out.is_empty() && errors.contains(no_status), "{what}: {out}{errors}"),
            }
            assert_eq!(first.does("FC"), "00", "{what}");
            first.ends_well();
            assert_eq!(busy.shown(&folder), "00 001old\n", "{what}");
        }
    }
}

// -- programs of two dialects in one run ------------------------------------------------------------------------------------------------------------

/// A project whose program T is of one dialect and whose program SUB1, in the folder `sub`, is of Micro Focus. T calls SUB1.
struct Mixed {
    way: Way,
    what: String,
    file: PathBuf,
    levels: Vec<String>,
}

impl Mixed {
    fn new(dialect: &str, main: &str, sub: &str, way: Way) -> Mixed {
        Mixed::by(dialect, "dialect = \"mf\"", main, sub, way, &[])
    }

    /// `of_sub`: the settings of the program of Micro Focus. `levels`: for points which no manual settles.
    fn by(dialect: &str, of_sub: &str, main: &str, sub: &str, way: Way, levels: &[&str]) -> Mixed {
        assert_eq!(HELD.get(), 0, "it has to be made before a run has the file open");
        let levels: Vec<String> = levels.iter().flat_map(|l| ["--unspecified".to_string(), l.to_string()]).collect();
        // The settings have the names in small letters.
        let dialect = dialect.split(":6").next().unwrap().to_lowercase();
        let file = once(format!("mixed {way:?} {dialect} {of_sub} {levels:?} {main} {sub}"), |folder| {
            fs::create_dir_all(folder.join("sub")).unwrap();
            fs::write(
                folder.join("cobaltite.toml"),
                format!("[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n[[override]]\nfiles = \"sub/**\"\n{of_sub}\n"),
            )
            .unwrap();
            fs::write(folder.join("T.cbl"), short_lines::parted(main)).unwrap();
            fs::write(folder.join("sub/SUB1.cbl"), short_lines::parted(sub)).unwrap();
            let cobaltite = |command: &str| {
                let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
                c.args([command, "--project", "."]).args(&levels).args(["T.cbl", "sub/SUB1.cbl"]).current_dir(folder);
                c
            };
            match way {
                Way::Run => folder.to_path_buf(),
                Way::Compiled => {
                    well("mixed", &cobaltite("compile").args(native::options().unwrap()).args(["-o", "program"]).output().unwrap());
                    folder.join("program")
                }
                Way::Java => {
                    let own = folder.join("java");
                    well("mixed", &cobaltite("java").args(["-o", "java"]).output().unwrap());
                    let sources: Vec<PathBuf> = fs::read_dir(&own).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
                    javac("mixed", &own, &own, &sources);
                    own
                }
            }
        });
        Mixed { way, what: format!("{dialect} with MF, {way:?}"), file, levels }
    }

    fn session(&self, folder: &Path) -> Session {
        let mut c = match self.way {
            Way::Run => {
                let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
                c.args(["run", "--project"]).arg(&self.file).args(&self.levels).arg(self.file.join("T.cbl")).arg(self.file.join("sub/SUB1.cbl"));
                c
            }
            Way::Compiled => Command::new(&self.file),
            Way::Java => {
                let mut c = Command::new("java");
                c.args(["-XX:-UsePerfData", "-XX:TieredStopAtLevel=1", "-cp"]).arg(&self.file).arg("T");
                c
            }
        };
        c.current_dir(folder).env_remove("COBALTITE_INPUT");
        Session::of(c, self.way, self.what.clone())
    }
}

/// Those in which a program of `dialect` with one of Micro Focus runs: IBM with Micro Focus is not compiled ("different rules for CALL").
fn mixed_ways(dialect: &str) -> Vec<Way> {
    ways().into_iter().filter(|way| *way != Way::Compiled || !dialect.starts_with("IBM")).collect()
}

/// The program SUB1 of Micro Focus, which does one thing for each CALL.
fn sub_of_micro_focus(org: Org, procedure: &str) -> String {
    plain("SUB1", org, "", "01 DATA-NAME PIC X(5) VALUE \"data \".\n01 COPY-NAME PIC X(5) VALUE \"copy \".\n01 READS PIC X COMP-X VALUE 1.\n01 DENIES PIC X COMP-X VALUE 3.\n01 ZERO-BYTE PIC X COMP-X VALUE 0.\n01 H PIC X(4) COMP-5.\n01 C PIC S9(9) COMP-5.\n", procedure)
}

/// FBR-161. The table of OPEN is for every file connector (HRLHLHPDFA07): a program of Micro Focus gets 9/065 for a file which another program of its run has open, whatever its
/// dialect, unless both read. Nothing of the file is changed.
#[test]
fn a_program_of_micro_focus_beside_a_file_of_its_run_hrlhlhpdfa07() {
    let place = Place::new("dialects-mixed");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, Way, &str)> = kits.iter().flat_map(|k| mixed_ways(k.dialect).into_iter().flat_map(move |w| ["I-O", "INPUT"].map(|mode| (k, w, mode)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way, mode)| {
            let main = plain("T", kit.org, "", "", &format!("P. ACCEPT W. OPEN {mode} F. CALL \"SUB1\". ACCEPT W. CLOSE F. DISPLAY S. ACCEPT W. STOP RUN."));
            let sub = sub_of_micro_focus(kit.org, &format!("P. OPEN {mode} F. DISPLAY S. IF S = \"00\" CLOSE F. GOBACK."));
            let program = Mixed::new(kit.dialect, &main, &sub, *way);
            let what = format!("{}: {way:?}, {mode}", kit.name());
            let folder = kit.data(&place, &format!("{way:?}-{mode}"));
            let mut session = program.session(&folder);
            assert_eq!(session.does("x"), if *mode == "INPUT" { "00" } else { "9A" }, "{what}");
            assert_eq!(session.does("x"), "00", "{what}");
            session.ends_well();
            assert_eq!(fs::read(folder.join("data")).unwrap(), kit.there, "{what}");
            assert_eq!(names(&folder), ["data"], "{what}");
        },
    );
}

/// FBR-189. The other way round, a program which opens a file that one of Micro Focus has left open in the run gets 00, as for two files of one dialect. The records of a
/// relative file are one store for both.
#[test]
fn a_relative_file_which_micro_focus_left_open_ix_33() {
    let place = Place::new("dialects-mixed-left");
    for kit in kits(&place, &ALL, &[Org::Relative]) {
        for way in mixed_ways(kit.dialect) {
            assert_eq!(left_open(&place, &kit, way), "00 00, 001one, 002two", "{}: {way:?}", kit.name());
        }
    }
}

/// SUB1 of Micro Focus changes record 1 and leaves the file open; then T opens it I-O, changes record 2 and closes it, and CANCEL closes that of SUB1. The status of the OPEN and
/// of the REWRITE of T, and the two records then.
fn left_open(place: &Place, kit: &Kit, way: Way) -> String {
    let main = plain(
        "T",
        kit.org,
        "",
        "01 S1 PIC XX.\n",
        "P. ACCEPT W. CALL \"SUB1\". OPEN I-O F. MOVE S TO S1. READ F. READ F. MOVE \"two\" TO V. REWRITE R. DISPLAY S1 \" \" S.\n\
         ACCEPT W. CLOSE F. CANCEL \"SUB1\". OPEN INPUT F. READ F. DISPLAY R. ACCEPT W. READ F. DISPLAY R. CLOSE F. ACCEPT W. STOP RUN.",
    );
    let sub = sub_of_micro_focus(kit.org, "P. OPEN I-O F. READ F. MOVE \"one\" TO V. REWRITE R. GOBACK.");
    let program = Mixed::new(kit.dialect, &main, &sub, way);
    let folder = kit.data(place, &format!("left-{way:?}"));
    let mut session = program.session(&folder);
    let out = session.all("x x x");
    session.ends_well();
    assert_eq!(names(&folder), ["data"], "{}: {way:?}", kit.name());
    out
}

/// FBR-162. A program of Micro Focus copies, opens as bytes or deletes a file which another program of its run has open: the points UCA060, UCA056 and UFI069, as for a file of
/// Micro Focus (HRCLRHCALL1M, HRLHLHPDF80C are silent).
#[test]
fn routines_of_micro_focus_beside_a_file_of_the_run_uca060_uca056_ufi069() {
    let place = Place::new("dialects-routines");
    let kits = kits(&place, &ALL[..2], &[Org::Relative]);
    let calls = [
        ("UCA060", "CALL \"CBL_COPY_FILE\" USING DATA-NAME COPY-NAME RETURNING C"),
        ("UCA056", "CALL \"CBL_OPEN_FILE\" USING DATA-NAME READS DENIES ZERO-BYTE H RETURNING C"),
        ("UFI069", "DELETE FILE F"),
    ];
    let cases: Vec<(&Kit, Way, usize)> = kits.iter().flat_map(|k| mixed_ways(k.dialect).into_iter().flat_map(move |w| (0..3).map(move |i| (k, w, i)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, &(kit, way, i)| {
            let (code, call) = calls[i];
            let main = plain("T", kit.org, "", "", "P. ACCEPT W. OPEN I-O F. CALL \"SUB1\". DISPLAY \"goes on\". ACCEPT W. CLOSE F. STOP RUN.");
            let program = Mixed::new(kit.dialect, &main, &sub_of_micro_focus(kit.org, &format!("P. {call}. GOBACK.")), way);
            let what = format!("{}: {way:?}, {code}", kit.name());
            let folder = kit.data(&place, &format!("{way:?}-{code}"));
            let mut session = program.session(&folder);
            assert_eq!(session.does("x"), "", "{what}");
            let (status, errors) = session.ends();
            assert_eq!(status, Some(3), "{what}: {errors}");
            assert!(errors.contains(code), "{what}: {errors}");
            assert_eq!(fs::read(folder.join("data")).unwrap(), kit.there, "{what}");
            assert!(!folder.join("copy").exists(), "{what}");
        },
    );
}

/// FBR-197. The versions of Micro Focus which do not look at the files of their run unit ask UFI024 for a file which a program of another dialect in the run has open, as for one of
/// Micro Focus: refused at the default, both open with `unguaranteed`. INPUT beside INPUT is no question.
#[test]
fn an_older_version_of_micro_focus_beside_a_file_of_its_run_ufi024() {
    let place = Place::new("dialects-older");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, Way, &str)> = kits.iter().flat_map(|k| mixed_ways(k.dialect).into_iter().flat_map(move |w| ["mf:level-10", "mf:oc-4.1"].map(|v| (k, w, v)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way, version)| {
            let what = format!("{}: {way:?}, {version}", kit.name());
            let of_sub = format!("dialect = \"{version}\"\nrules = [\"MF\"]");
            let main = |mode: &str| plain("T", kit.org, "", "", &format!("P. ACCEPT W. OPEN {mode} F. CALL \"SUB1\". ACCEPT W. CLOSE F. DISPLAY S. ACCEPT W. STOP RUN."));
            let sub = |mode: &str| sub_of_micro_focus(kit.org, &format!("P. OPEN {mode} F. DISPLAY S. IF S = \"00\" CLOSE F. GOBACK."));
            let program = |mode: &str, levels: &[&str]| Mixed::by(kit.dialect, &of_sub, &main(mode), &sub(mode), *way, levels);
            let (refused, accepted, reads) = (program("I-O", &[]), program("I-O", &["UFI024=unguaranteed"]), program("INPUT", &[]));
            let folder = kit.data(&place, &format!("{way:?}-{}", version.replace(':', "-")));
            let mut session = refused.session(&folder);
            assert_eq!(session.does("x"), "", "{what}");
            let (code, errors) = session.ends();
            assert!(code == Some(3) && errors.contains("UFI024"), "{what}: {code:?} {errors}");
            for program in [accepted, reads] {
                let mut session = program.session(&folder);
                assert_eq!(session.all("x x"), "00, 00", "{what}");
                let (code, errors) = session.ends();
                assert_eq!(code, Some(0), "{what}: {errors}");
            }
            assert_eq!(fs::read(folder.join("data")).unwrap(), kit.there, "{what}");
            assert_eq!(names(&folder), ["data"], "{what}");
        },
    );
}

/// FBR-200. With LOCK MODE IS AUTOMATIC the changes of the program of Micro Focus are beside the file until its CLOSE, and the caller of another dialect cannot apply them: its OPEN is refused, as in
/// another run (FBR-147), and the change is not lost.
#[test]
fn a_shared_file_which_micro_focus_changed_and_left_open_hrlhlhpdfa07() {
    let place = Place::new("dialects-mixed-shared");
    let kits = kits(&place, &ALL, &ORGS);
    let cases: Vec<(&Kit, Way, &str)> = kits.iter().flat_map(|k| mixed_ways(k.dialect).into_iter().flat_map(move |w| ["INPUT", "I-O"].map(|mode| (k, w, mode)))).collect();
    parallel::each(
        &cases,
        || (),
        |_, (kit, way, mode)| {
            let what = format!("{}: {way:?}, {mode}", kit.name());
            let main = plain("T", kit.org, "", "", &format!("P. ACCEPT W. CALL \"SUB1\". OPEN {mode} F. DISPLAY \"goes on\". ACCEPT W. STOP RUN."));
            let sub =
                sub_of_micro_focus(kit.org, "P. OPEN I-O F. READ F. MOVE \"one\" TO V. REWRITE R. GOBACK.").replace("FILE STATUS S.", "LOCK MODE IS AUTOMATIC FILE STATUS S.");
            let program = Mixed::new(kit.dialect, &main, &sub, *way);
            let folder = kit.data(&place, &format!("{way:?}-{mode}"));
            let mut session = program.session(&folder);
            assert_eq!(session.does("x"), "", "{what}");
            let (code, errors) = session.ends();
            assert_eq!(code, Some(3), "{what}: {errors}");
            assert!(errors.contains("has changes of Micro Focus programs which are not in the data file yet"), "{what}: {errors}");
            let left: Vec<u8> = names(&folder).iter().flat_map(|name| fs::read(folder.join(name)).unwrap()).collect();
            assert!(String::from_utf8_lossy(&left).contains("001one"), "{what}: {:?}", names(&folder));
        },
    );
}
