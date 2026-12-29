//! Runs which open, change and close one relative or indexed file of Micro Focus in every order: up to three runs, each a process of its own, by `cobaltite run`
//! and translated to Java, with up to three descriptions of the file in the first one. The orders are generated and not written by hand, and what each
//! statement has to give comes from a model which is as simple as the pages:
//!
//! - SHARING WITH ALL OTHER lets other runs write, INPUT without a clause only read, and I-O without one lets nobody (Sharing Mode, HRLHLHCPRO01U019; table of
//!   OPEN, HRLHLHPDFA07). LOCK MODE IS AUTOMATIC shares as SHARING WITH ALL OTHER (BKFHFHSHAFS002). An OPEN which is kept out has 9/065 (BKFHFHSHAFS012).
//! - A READ gives the last change which a statement of any run has made, and 9/068 where another file has the record locked (BKFHFHSHAFS010).
//! - What a run changed alone is lost if it is killed before its CLOSE; what it changed together with others is not.
//!
//! The normal test takes all orders of a few turns, however long that is, and then longer ones by a fixed seed, for about a minute in all. Orders which were
//! wrong once are taken with compiled programs too. More by variables:
//! COBALTITE_SEQUENCE_STEPS=<n> takes all orders of up to n steps, COBALTITE_SEQUENCES=<n> so many of the seed (COBALTITE_SEQUENCE_SEED), without a limit of time.
//! The shortest order which fails is told.

mod native;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Run,
    /// Only the known orders: the runtime is that of run.
    Compiled,
    Java,
}

/// Those of the known orders.
fn ways() -> Vec<Way> {
    match native::options() {
        Ok(_) => vec![Way::Run, Way::Compiled, Way::Java],
        Err(why) => {
            eprintln!("Skipped: compiled programs: {why}.");
            vec![Way::Run, Way::Java]
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Org {
    Relative,
    Indexed,
}

/// How a file is opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// INPUT without a clause: others can only read.
    Readers,
    /// INPUT SHARING WITH ALL OTHER.
    All,
    /// I-O of the SELECT with LOCK MODE IS AUTOMATIC.
    Writes,
    /// I-O without a clause: nobody else.
    Alone,
}

/// One description of the file in one run. F and G are alike and have no clause, H has LOCK MODE IS AUTOMATIC, and L has longer records.
type File = (usize, char);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Open(File, Kind),
    Close(File),
    Rewrite(File, u8),
    /// REWRITE with the value of the beginning, which the record can have already: then the data file can stay as it was.
    Back(File, u8),
    Write(File, u8),
    /// Without a lock.
    Read(File, u8),
    /// READ of a file with LOCK MODE IS AUTOMATIC, which locks the record.
    Lock(File, u8),
    /// STOP RUN with all files which are open.
    Stop(usize),
    Kill(usize),
}

fn select(name: char, org: Org) -> String {
    let clause = if name == 'H' { "LOCK MODE IS AUTOMATIC" } else { "" };
    let org = match org {
        Org::Relative => "RELATIVE ACCESS DYNAMIC RELATIVE KEY N".to_string(),
        Org::Indexed => format!("INDEXED ACCESS DYNAMIC RECORD KEY K{name}"),
    };
    format!("    SELECT {name} ASSIGN TO \"data\" ORGANIZATION {org} {clause} FILE STATUS S.\n")
}

const NAMES: [char; 4] = ['F', 'G', 'H', 'L'];

/// Executes one step for each line of its standard input, and displays the status, and the record of a READ which gave one.
fn source(org: Org) -> String {
    let names: Vec<char> = NAMES.into_iter().filter(|&n| n != 'L' || org == Org::Relative).collect();
    let selects: String = names.iter().map(|&n| select(n, org)).collect();
    let records: String = names.iter().map(|n| format!("FD {n}.\n01 R{n}.\n 02 K{n} PIC X(3).\n 02 V{n} PIC X({}).\n", if *n == 'L' { 7 } else { 3 })).collect();
    let steps: String = names
        .iter()
        .map(|n| {
            // Only a file with LOCK MODE can have the phrase (HRERRHSERR9V); the records of the others are not locked.
            let no_lock = if *n == 'H' { " WITH NO LOCK" } else { "" };
            let mut all = vec![
                ("OI", format!("OPEN INPUT {n}")),
                ("OA", format!("OPEN INPUT SHARING WITH ALL OTHER {n}")),
                ("OB", format!("OPEN I-O {n}")),
                ("C ", format!("CLOSE {n}")),
                ("RW", format!("MOVE CV TO V{n} REWRITE R{n}")),
                ("WR", format!("MOVE CV TO V{n} WRITE R{n}")),
                ("RD", format!("MOVE SPACES TO V{n} READ {n}{no_lock} MOVE V{n} TO CV")),
            ];
            if *n == 'H' {
                all.push(("RL", format!("MOVE SPACES TO V{n} READ {n} MOVE V{n} TO CV")));
            }
            let all: String = all.into_iter().map(|(op, text)| format!("      WHEN '{op}{n}' MOVE CK TO K{n} {text}\n")).collect();
            all
        })
        .collect();
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{selects}DATA DIVISION.\nFILE SECTION.\n{records}\
         WORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n01 N PIC 9(3).\n01 C.\n 02 OP PIC X(3).\n 02 CK PIC X(3).\n 02 CV PIC X(3).\nPROCEDURE DIVISION.\n\
         ONE-STEP.\n    ACCEPT C\n    IF OP = 'END' STOP RUN END-IF\n    IF CK NUMERIC MOVE CK TO N END-IF\n    EVALUATE OP\n{steps}    END-EVALUATE\n    \
         IF S1 = '9' AND S2 = X'41' DISPLAY '9/065' ELSE IF S1 = '9' AND S2 = X'44' DISPLAY '9/068' ELSE\n    \
         IF OP(1:1) = 'R' AND OP(2:1) NOT = 'W' AND S1 = '0' DISPLAY S ' ' CV ELSE DISPLAY S END-IF END-IF END-IF\n    GO TO ONE-STEP.\n"
    )
}

fn well(what: &str, o: &Output) {
    assert!(o.status.success(), "{what}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
}

fn cobaltite(command: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.args([command, "--format", "FREE", "--dialect", "MF"]);
    c
}

/// The program for each way and organization.
struct Programs {
    place: PathBuf,
}

impl Programs {
    fn new() -> Programs {
        let place = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("two-runs-sequences-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&place);
        for org in [Org::Relative, Org::Indexed] {
            let folder = place.join(format!("{org:?}"));
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("T.cbl"), source(org)).unwrap();
            if let Ok(options) = native::options() {
                well("compile", &cobaltite("compile").args(options).arg(folder.join("T.cbl")).arg("-o").arg(folder.join("program")).output().unwrap());
            }
            let java = folder.join("java");
            well("java", &cobaltite("java").arg("-o").arg(&java).arg(folder.join("T.cbl")).output().unwrap());
            let sources: Vec<PathBuf> = fs::read_dir(&java).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
            well("javac", &Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&java).args(&sources).output().expect("javac has to be on the PATH"));
        }
        Programs { place }
    }

    fn start(&self, way: Way, org: Org, folder: &Path) -> Process {
        let own = self.place.join(format!("{org:?}"));
        let mut c = match way {
            Way::Run => {
                let mut c = cobaltite("run");
                c.arg(own.join("T.cbl"));
                c
            }
            Way::Compiled => Command::new(own.join("program")),
            Way::Java => {
                let mut c = Command::new("java");
                c.args(["-XX:-UsePerfData", "-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-Xmx64m", "-cp"]).arg(own.join("java")).arg("T");
                c
            }
        };
        let errors = folder.parent().unwrap().join(format!("errors-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        let mut child = c.current_dir(folder).env_remove("COBALTITE_INPUT").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(fs::File::create(&errors).unwrap()).spawn().unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let (tell, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || out.lines().map_while(Result::ok).try_for_each(|line| tell.send(line)));
        Process { child, lines, errors }
    }
}

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Drop for Programs {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.place);
        }
    }
}

/// A run which waits for its next step.
struct Process {
    child: Child,
    lines: Receiver<String>,
    errors: PathBuf,
}

impl Process {
    /// What it displays for a step. If it ends instead, why.
    fn does(&mut self, line: &str) -> String {
        let sent = self.child.stdin.as_mut().unwrap().write_all(format!("{line}\n").as_bytes());
        match self.lines.recv_timeout(LIMIT) {
            Ok(line) if sent.is_ok() => line.trim_end().into(),
            Err(RecvTimeoutError::Timeout) => format!("nothing for {} s", LIMIT.as_secs()),
            _ => {
                let _ = self.child.wait();
                format!("ended: {}", fs::read_to_string(&self.errors).unwrap_or_default().trim())
            }
        }
    }

    /// Lets it come to its STOP RUN. What is wrong then.
    fn stop(mut self) -> Result<(), String> {
        let _ = self.child.stdin.as_mut().unwrap().write_all(b"END\n");
        let code = self.child.wait().map_err(|e| e.to_string())?;
        let errors = fs::read_to_string(&self.errors).unwrap_or_default();
        // `cobaltite run` tells at the end on which assumed rules the program can depend.
        let errors: String = errors.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed")).collect();
        if code.success() && errors.is_empty() { Ok(()) } else { Err(format!("{code}: {errors}")) }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_file(&self.errors);
    }
}

#[derive(Clone, Debug)]
struct Opened {
    kind: Kind,
    locked: Option<u8>,
    /// For [`Kind::Alone`]: the records before it, which are there again if the run is killed.
    before: Option<BTreeMap<u8, String>>,
}

/// What the file has and who has it open.
#[derive(Clone, Debug)]
struct Model {
    data: BTreeMap<u8, String>,
    open: BTreeMap<File, Opened>,
    /// Changes are beside the data file, or can be.
    pending: bool,
    /// The runs which have had it open so that they can change it, and not closed all of their files since: only such a run puts what is beside the data file
    /// into it, with its last CLOSE and if no other run has it open.
    writers: BTreeSet<usize>,
    was_killed: bool,
    changes: usize,
}

fn go_together(a: Kind, b: Kind) -> bool {
    use Kind::*;
    match (a, b) {
        (Alone, _) | (_, Alone) | (Readers, Writes) | (Writes, Readers) => false,
        (Readers | All | Writes, Readers | All | Writes) => true,
    }
}

impl Model {
    fn new(records: u8) -> Model {
        Model { data: (1..=records).map(|n| (n, "old".to_string())).collect(), open: BTreeMap::new(), pending: false, writers: BTreeSet::new(), was_killed: false, changes: 0 }
    }

    /// Whether the step is one which the pages settle and which is done here.
    fn can_do(&self, step: Step) -> bool {
        let writer = |f: &File| self.open.get(f).is_some_and(|o| matches!(o.kind, Kind::Writes | Kind::Alone));
        // A failed statement of a file with a lock leaves it open whether the record is still locked (UFI035).
        let succeeds = |f: &File, is_well: bool| is_well || self.open[f].locked.is_none();
        let others = |f: &File, n| self.open.iter().any(|(g, o)| g != f && o.locked == Some(n));
        match step {
            Step::Open(f, kind) => {
                // Two runs which describe the records in different ways, one with I-O, are refused.
                let differs = |g: &File, o: &Opened| g.0 != f.0 && (g.1 == 'L') != (f.1 == 'L') && matches!((kind, o.kind), (Kind::All, Kind::Writes) | (Kind::Writes, Kind::All));
                // Changes of the others' length beside the file are refused to one with longer records, but not where it has its records together with one of its run.
                let has_its_records = kind == Kind::Readers && self.open.keys().any(|g| g.0 == f.0);
                !self.open.contains_key(&f) && !(f.1 == 'L' && self.pending && !has_its_records) && !self.open.iter().any(|(g, o)| differs(g, o))
            }
            Step::Close(f) => self.open.contains_key(&f),
            Step::Rewrite(f, n) | Step::Back(f, n) => writer(&f) && succeeds(&f, self.data.contains_key(&n) && !others(&f, n)),
            Step::Write(f, n) => writer(&f) && succeeds(&f, !self.data.contains_key(&n)),
            Step::Read(f, n) | Step::Lock(f, n) => {
                let is_lock = matches!(step, Step::Lock(..));
                self.open.contains_key(&f) && (!is_lock || f.1 == 'H' && writer(&f)) && succeeds(&f, self.data.contains_key(&n) && !others(&f, n))
            }
            Step::Stop(_) | Step::Kill(_) => true,
        }
    }

    /// Does it: what the run has to tell.
    fn does(&mut self, step: Step, value: &str) -> String {
        let locked = |model: &Model, f: File, n: u8| model.open.iter().any(|(g, o)| *g != f && o.locked == Some(n));
        match step {
            Step::Open(f, kind) => {
                if self.open.values().any(|o| !go_together(o.kind, kind)) {
                    return "9/065".into();
                }
                // Two of one run, one of which can change the file, have to describe it in the same way (HRLHLHPDFA07, HRLHLPDF613U907).
                if self.open.iter().any(|(g, o)| g.0 == f.0 && (g.1 == 'L') != (f.1 == 'L') && (kind == Kind::Writes || o.kind == Kind::Writes)) {
                    return "39".into();
                }
                let before = (kind == Kind::Alone && !self.pending).then(|| self.data.clone());
                self.open.insert(f, Opened { kind, locked: None, before });
                if matches!(kind, Kind::Writes | Kind::Alone) {
                    self.writers.insert(f.0);
                }
                "00".into()
            }
            Step::Close(f) => {
                self.open.remove(&f);
                if self.open.keys().all(|g| g.0 != f.0) && self.writers.remove(&f.0) && self.open.is_empty() {
                    self.pending = false;
                }
                "00".into()
            }
            Step::Rewrite(f, n) | Step::Back(f, n) | Step::Write(f, n) => {
                let is_new = matches!(step, Step::Write(..));
                if is_new == self.data.contains_key(&n) {
                    return if is_new { "22" } else { "23" }.into();
                }
                if locked(self, f, n) {
                    return "9/068".into();
                }
                self.data.insert(n, value.into());
                let open = self.open.get_mut(&f).unwrap();
                open.locked = None;
                self.pending |= open.kind == Kind::Writes;
                "00".into()
            }
            Step::Read(f, n) | Step::Lock(f, n) => {
                let Some(value) = self.data.get(&n).cloned() else { return "23".into() };
                if locked(self, f, n) {
                    return "9/068".into();
                }
                self.open.get_mut(&f).unwrap().locked = matches!(step, Step::Lock(..)).then_some(n);
                format!("00 {value}")
            }
            Step::Stop(run) => {
                let all: Vec<File> = self.open.keys().filter(|f| f.0 == run).copied().collect();
                all.into_iter().for_each(|f| drop(self.does(Step::Close(f), "")));
                String::new()
            }
            Step::Kill(run) => {
                self.was_killed = true;
                self.writers.remove(&run);
                let all: Vec<File> = self.open.keys().filter(|f| f.0 == run).copied().collect();
                for f in all {
                    if let Some(before) = self.open.remove(&f).unwrap().before {
                        self.data = before;
                    }
                }
                String::new()
            }
        }
    }
}

/// Three runs with a folder of their own, which do one sequence after the other.
struct Bench<'a> {
    programs: &'a Programs,
    folder: PathBuf,
    org: Org,
    ways: [Way; 3],
    runs: [Option<Process>; 3],
    /// The data file with one record and with two.
    data: [Vec<u8>; 2],
    /// The step whose run removes the file beside the data and is taken for killed before it marks the removed file: the mark is taken away.
    unmarks: Option<usize>,
    /// With it: the run is taken for killed before it removes the file, which has its name again.
    keeps: bool,
}

impl<'a> Bench<'a> {
    fn new(programs: &'a Programs, org: Org, ways: [Way; 3]) -> Bench<'a> {
        let folder = programs.place.join(format!("bench-{}", NEXT.fetch_add(1, Ordering::Relaxed))).join("data-of-it");
        fs::create_dir_all(&folder).unwrap();
        let mut bench = Bench { programs, folder, org, ways, runs: [None, None, None], data: Default::default(), unmarks: None, keeps: false };
        fs::write(bench.folder.join("data"), b"").unwrap();
        for n in 1..=2 {
            for step in [Step::Open((0, 'F'), Kind::Alone), Step::Write((0, 'F'), n), Step::Close((0, 'F'))] {
                assert_eq!(bench.tells(step, "old"), "00", "{step:?}");
            }
            bench.data[usize::from(n) - 1] = fs::read(bench.folder.join("data")).unwrap();
        }
        bench
    }

    fn tells(&mut self, step: Step, value: &str) -> String {
        let (op, (run, name), n) = match step {
            Step::Open(f, Kind::Readers) => ("OI", f, 1),
            Step::Open(f, Kind::All) => ("OA", f, 1),
            Step::Open(f, Kind::Writes | Kind::Alone) => ("OB", f, 1),
            Step::Close(f) => ("C ", f, 1),
            Step::Rewrite(f, n) | Step::Back(f, n) => ("RW", f, n),
            Step::Write(f, n) => ("WR", f, n),
            Step::Read(f, n) => ("RD", f, n),
            Step::Lock(f, n) => ("RL", f, n),
            Step::Stop(run) => return self.runs[run].take().map_or(Ok(()), Process::stop).err().unwrap_or_default(),
            Step::Kill(run) => {
                drop(self.runs[run].take());
                return String::new();
            }
        };
        let process = self.runs[run].get_or_insert_with(|| self.programs.start(self.ways[run], self.org, &self.folder));
        process.does(&format!("{op}{name}00{n}{value}"))
    }

    /// Does a sequence, and then has each open file read each record, closes all, and looks at what is there.
    fn check(&mut self, records: u8, steps: &[Step]) -> Result<(), String> {
        for e in fs::read_dir(&self.folder).unwrap().flatten() {
            let _ = fs::remove_file(e.path());
        }
        fs::write(self.folder.join("data"), &self.data[usize::from(records) - 1]).unwrap();
        let result = self.checked(records, steps);
        if result.is_err() {
            self.runs = [None, None, None];
        }
        result
    }

    fn does(&mut self, model: &mut Model, step: Step) -> Result<(), String> {
        model.changes += 1;
        let value = if matches!(step, Step::Back(..)) { "old".to_string() } else { format!("{:03}", model.changes) };
        let wanted = model.does(step, &value);
        let told = self.tells(step, &value);
        if told == wanted { Ok(()) } else { Err(format!("{step:?} gave `{told}` and not `{wanted}`")) }
    }

    fn checked(&mut self, records: u8, steps: &[Step]) -> Result<(), String> {
        let mut model = Model::new(records);
        for (i, &step) in steps.iter().enumerate() {
            let path = self.folder.join("data.cobaltite-records");
            let side = if self.unmarks == Some(i) { Some(fs::File::options().write(true).open(&path).unwrap()) } else { None };
            let other_name = self.folder.with_file_name("kept");
            if side.is_some() && self.keeps {
                fs::hard_link(&path, &other_name).unwrap();
            }
            self.does(&mut model, step)?;
            if let Some(mut side) = side {
                assert!(!path.exists(), "{step:?} has to remove it");
                side.write_all(b"c").unwrap();
                if self.keeps {
                    fs::rename(&other_name, &path).unwrap();
                    model.was_killed = true;
                }
            }
        }
        let open: Vec<File> = model.open.keys().copied().collect();
        for &f in &open {
            for n in 1..=3 {
                if model.can_do(Step::Read(f, n)) {
                    self.does(&mut model, Step::Read(f, n)).map_err(|e| format!("at the end {e}"))?;
                }
            }
        }
        for &f in &open {
            self.does(&mut model, Step::Close(f)).map_err(|e| format!("at the end {e}"))?;
        }
        let mut names: Vec<String> = fs::read_dir(&self.folder).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        if !model.was_killed && !model.pending && names != ["data"] {
            return Err(format!("at the end there is {names:?}"));
        }
        // Who has it alone puts what is still beside the data file into it.
        let f = (1, 'F');
        for step in [Step::Open(f, Kind::Alone), Step::Read(f, 1), Step::Read(f, 2), Step::Read(f, 3), Step::Close(f)] {
            self.does(&mut model, step).map_err(|e| format!("afterwards {e}"))?;
        }
        // A run which only read and was killed leaves an empty one.
        let left = fs::metadata(self.folder.join("data.cobaltite-records")).is_ok_and(|m| m.len() > 0);
        if left { Err("the changes are still beside the data file after a CLOSE of who had it alone".into()) } else { Ok(()) }
    }

    /// The steps without those which it fails without.
    fn shortened(&mut self, records: u8, steps: &[Step]) -> Vec<Step> {
        let mut now = steps.to_vec();
        let mut at = 0;
        while at < now.len() {
            let mut less = now.clone();
            less.remove(at);
            if is_possible(records, &less) && self.check(records, &less).is_err() {
                now = less;
                at = 0;
            } else {
                at += 1;
            }
        }
        now
    }
}

fn is_possible(records: u8, steps: &[Step]) -> bool {
    let mut model = Model::new(records);
    steps.iter().all(|&step| {
        let can = model.can_do(step);
        if can {
            model.does(step, "");
        }
        can
    })
}

/// Files which take turns: each is opened, and closed again. One which can write changes the first record as soon as it is open.
type Cast = Vec<(File, Kind)>;

fn casts(org: Org) -> Vec<Cast> {
    use Kind::*;
    let mut seconds = vec![('G', Readers), ('G', All), ('H', Writes), ('H', All)];
    if org == Org::Relative {
        seconds.extend([('L', Readers), ('L', All)]);
    }
    let thirds = [None, Some(('F', All)), Some(('F', Readers)), Some(('H', Writes))];
    let mut all = Vec::new();
    for first in [Readers, All] {
        for &(name, kind) in &seconds {
            for writer in [('H', Writes), ('F', Alone)] {
                for third in thirds {
                    let mut cast = vec![((0, 'F'), first), ((0, name), kind), ((1, writer.0), writer.1)];
                    cast.extend(third.map(|(name, kind)| ((2, name), kind)));
                    all.push(cast);
                }
            }
            // Three descriptions in the first run.
            let last = if name == 'H' { ('G', All) } else { ('H', Writes) };
            all.push(vec![((0, 'F'), first), ((0, name), kind), ((0, last.0), last.1), ((1, 'H'), Writes)]);
        }
    }
    all
}

/// All ways to open each description of the first run and two of the second one: only for the orders by chance.
fn all_kinds(org: Org) -> Cast {
    use Kind::*;
    let mut all = vec![((0, 'F'), Readers), ((0, 'F'), All), ((0, 'G'), Readers), ((0, 'G'), All), ((0, 'H'), Writes)];
    if org == Org::Relative {
        all.extend([((0, 'L'), Readers), ((0, 'L'), All)]);
    }
    all.extend([((1, 'F'), All), ((1, 'F'), All), ((1, 'H'), Writes), ((1, 'H'), Writes), ((1, 'G'), Readers), ((2, 'H'), Writes), ((2, 'F'), All), ((2, 'F'), Alone)]);
    all
}

/// What the next one of the cast does. None if its OPEN would fail or be refused.
fn turn(model: &Model, (f, kind): (File, Kind)) -> Option<Vec<Step>> {
    if let Some(open) = model.open.get(&f) {
        // The same description can be in the cast again, opened in another way.
        return (open.kind == kind).then(|| vec![Step::Close(f)]);
    }
    let open = Step::Open(f, kind);
    if !model.can_do(open) || model.clone().does(open, "") != "00" {
        return None;
    }
    Some(if matches!(kind, Kind::Writes | Kind::Alone) { vec![open, Step::Rewrite(f, 1)] } else { vec![open] })
}

/// All orders of `turns` turns of a cast, each only where none of them fails.
fn orders(cast: &Cast, turns: usize, model: &Model, steps: &mut Vec<Step>, each: &mut dyn FnMut(&[Step]) -> bool) -> bool {
    if turns == 0 {
        return each(steps);
    }
    for &one in cast {
        let Some(more) = turn(model, one) else { continue };
        let mut next = model.clone();
        more.iter().for_each(|&s| drop(next.does(s, "")));
        let had = steps.len();
        steps.extend(more);
        let goes_on = orders(cast, turns - 1, &next, steps, each);
        steps.truncate(had);
        if !goes_on {
            return false;
        }
    }
    true
}

/// One with longer records can open a relative file alone only while that has a single record.
fn records_of(cast: &Cast) -> u8 {
    if cast.iter().any(|(f, _)| f.1 == 'L') { 1 } else { 2 }
}

struct Random(u64);

impl Random {
    fn of(seed: u64, i: u64) -> Random {
        let mut random = Random((seed << 40 ^ (i + 1)).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..3 {
            random.below(2);
        }
        random
    }

    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }
}

/// Longer ones: the turns of a cast in some order, with OPENs which fail, and other statements, also the end of a run, between them.
fn by_chance(random: &mut Random, cast: &Cast) -> Vec<Step> {
    let records = records_of(cast);
    let mut model = Model::new(records);
    let mut steps = Vec::new();
    let last = if records == 1 { 1 } else { 3 };
    let ends = random.below(8) == 0;
    let turns = if cast.len() > 4 { 8 + random.below(13) } else { 6 + random.below(6) };
    for _ in 0..turns {
        let one = cast[random.below(cast.len())];
        let n = 1 + random.below(last) as u8;
        let next = match random.below(12) {
            0 => turn(&model, one).map_or_else(Vec::new, |steps| steps[..1].to_vec()),
            1..=6 => turn(&model, one).unwrap_or_else(|| vec![Step::Open(one.0, one.1)]),
            7 => vec![Step::Read(one.0, n)],
            8 => vec![if random.below(2) == 0 { Step::Rewrite(one.0, n) } else { Step::Back(one.0, n) }],
            9 if records > 1 => vec![Step::Write(one.0, n)],
            10 => vec![Step::Lock(one.0, n)],
            11 if ends => vec![if random.below(2) == 0 { Step::Stop(one.0 .0) } else { Step::Kill(one.0 .0) }],
            _ => vec![],
        };
        let is_back = random.below(4) == 0;
        for step in next {
            let step = match step {
                Step::Rewrite(f, n) if is_back => Step::Back(f, n),
                step => step,
            };
            if model.can_do(step) {
                model.does(step, "");
                steps.push(step);
            }
        }
    }
    steps
}

fn number(name: &str) -> Option<u64> {
    std::env::var(name).ok().map(|v| v.parse().unwrap_or_else(|_| panic!("{name} has to be a number")))
}

struct Failure {
    org: Org,
    ways: [Way; 3],
    records: u8,
    steps: Vec<Step>,
    why: String,
}

/// Orders which gave an old record, a wrong status or an error once: longer than those which are all taken.
fn known() -> Vec<(u8, Vec<Step>)> {
    use Kind::*;
    use Step::*;
    let (f, g, h, long) = ((0, 'F'), (0, 'G'), (0, 'H'), (0, 'L'));
    let (writer, third) = ((1, 'H'), (2, 'F'));
    let changed = [Open(writer, Writes), Rewrite(writer, 1)];
    let then = |steps: &[Step], more: &[Step]| [steps, more].concat();
    vec![
        (2, then(&[Open(g, Readers), Open(f, All), Close(g)], &changed)),
        (2, then(&[Open(f, All), Open(g, Readers), Close(f), Open(f, All), Close(g)], &changed)),
        // The last run which leaves removes the file beside the data, which G still has.
        (2, then(&[Open(f, All), Open(g, Readers), Open(third, All), Close(f), Close(third), Open(f, All), Close(g)], &then(&changed, &[Close(writer)]))),
        (2, then(&[Open(f, All)], &then(&changed, &[Close(writer), Open(g, Readers), Close(f), Open(f, All), Close(g), Open(h, Writes), Rewrite(h, 2)]))),
        (1, then(&[Open(long, Readers), Open(f, All), Close(long)], &changed)),
        (1, then(&[Open(f, All), Open(long, Readers), Close(f), Open(f, All), Close(long)], &changed)),
        (1, then(&[Open(long, Readers), Open(f, All), Close(f), Open(f, All), Close(long)], &then(&changed, &[Close(writer)]))),
        (1, vec![Open(long, All), Open(f, All), Close(long), Open(h, Writes), Rewrite(h, 1)]),
        // The one with longer records is the last one which is closed, and puts the changes into the data file.
        (1, vec![Open(f, All), Open(h, Writes), Rewrite(h, 1), Write(h, 2), Close(h), Open(long, Readers), Close(f)]),
        // The one with longer records was the first which other runs could join, and the changes are written by the one which is open last.
        (1, then(&[Open(f, Readers), Open(long, All), Open(g, All), Close(f), Close(long), Open(h, Writes), Rewrite(h, 1)], &changed)),
        (1, vec![Open(f, Readers), Open(long, All), Open(g, All), Close(f), Close(long), Open(h, Writes), Rewrite(h, 1), Kill(0), Open(writer, Writes)]),
        // The last user puts the changes into the data file while G has read them, and only shares with readers.
        (2, then(&[Open((1, 'F'), All), Open(writer, Writes), Rewrite(writer, 1), Close(writer), Open(g, Readers), Close((1, 'F')), Open(f, All), Close(g)], &[Open((2, 'H'), Writes), Rewrite((2, 'H'), 1)])),
        // G had them from the side file of its run, and is closed when another run has a new one.
        (
            2,
            then(
                &[Open(f, All), Open(h, Writes), Rewrite(h, 1), Open((1, 'F'), All), Open(writer, Writes), Rewrite(writer, 1), Close(writer), Close(h)],
                &[Open(g, Readers), Close(f), Close((1, 'F')), Open(third, All), Close(g), Open(writer, Writes), Rewrite(writer, 2)],
            ),
        ),
        // The last user has put the changes into the data file, which has the same bytes as before: one is no change, and two take each other back.
        (1, then(&unchanged(&[Back(writer, 1)]), &[Open((2, 'H'), Writes), Rewrite((2, 'H'), 1)])),
        (1, then(&unchanged(&[Rewrite(writer, 1), Back(writer, 1)]), &[Open((2, 'H'), Writes), Rewrite((2, 'H'), 1)])),
    ]
}

/// The second run changes the record so and is the last user of the file beside the data, while the first one has read that and is no user; then this one is a user
/// again.
fn unchanged(changes: &[Step]) -> Vec<Step> {
    use Kind::*;
    use Step::*;
    let (f, g, reader, writer) = ((0, 'F'), (0, 'G'), (1, 'F'), (1, 'H'));
    [&[Open(reader, All), Open(writer, Writes)], changes, &[Close(writer), Open(g, Readers), Close(reader), Open(f, All), Close(g)]].concat()
}

/// After so many the test ends.
const ENOUGH: usize = 20;
/// So many by the seed are done, however long all orders took.
const LEAST: u64 = 500;

#[test]
fn every_order_of_open_change_and_close_of_three_runs_hrlhlhcpro01u019_hrlhlhpdfa07_bkfhfhshafs010() {
    let (all_of, by_seed) = (number("COBALTITE_SEQUENCE_STEPS"), number("COBALTITE_SEQUENCES"));
    let is_long = all_of.is_some() || by_seed.is_some();
    let turns = all_of.unwrap_or(if is_long { 0 } else { 3 }) as usize;
    let wanted = by_seed.unwrap_or(if is_long { 0 } else { u64::MAX });
    let seed = number("COBALTITE_SEQUENCE_SEED").unwrap_or(859);
    let programs = Programs::new();
    // The first compiled program can have to wait for its runtime, which is built then.
    let end = (!is_long).then(|| Instant::now() + Duration::from_secs(50));
    let mut every: Vec<(Org, Way, Cast)> = Vec::new();
    for org in [Org::Relative, Org::Indexed] {
        for way in [Way::Run, Way::Java] {
            every.extend(casts(org).into_iter().map(|cast| (org, way, cast)));
        }
    }
    let (next, in_order, group, chance) = (AtomicUsize::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    // Also a slow machine, on which all orders take the whole time, does some by the seed.
    let is_over = || end.is_some_and(|end| Instant::now() > end) && chance.load(Ordering::Relaxed) >= LEAST;
    let failed: Mutex<Vec<Failure>> = Mutex::new(Vec::new());
    let goes_on = || failed.lock().unwrap().len() < ENOUGH;
    let check = |bench: &mut Bench, records: u8, steps: &[Step]| {
        if bench.check(records, steps).is_err() {
            let steps = bench.shortened(records, steps);
            let why = bench.check(records, &steps).err().unwrap_or("only sometimes".into());
            failed.lock().unwrap().push(Failure { org: bench.org, ways: bench.ways, records, steps, why });
        }
    };
    for org in [Org::Relative, Org::Indexed] {
        // Each run in the same way, and in two ways in turn.
        let mixed = [[Way::Run, Way::Java, Way::Run], [Way::Java, Way::Run, Way::Java]];
        for ways in ways().into_iter().map(|way| [way; 3]).chain(mixed) {
            let mut bench = Bench::new(&programs, org, ways);
            for (records, steps) in known().into_iter().filter(|(_, steps)| org == Org::Relative || steps.iter().all(|s| !format!("{s:?}").contains('L'))) {
                assert!(is_possible(records, &steps), "{steps:?}");
                if let Err(why) = bench.check(records, &steps) {
                    failed.lock().unwrap().push(Failure { org, ways, records, steps, why });
                }
            }
        }
    }
    // Each has three runs, of which one at a time works.
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                // Whose processes go on with the next cast, as the start of Java takes far longer than a sequence.
                let mut had: Option<Bench> = None;
                while let Some((org, way, cast)) = every.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let is_same = |b: &Bench| b.org == *org && b.ways == [*way; 3];
                    let bench = had.take().filter(is_same).unwrap_or_else(|| Bench::new(&programs, *org, [*way; 3]));
                    let bench = had.insert(bench);
                    let records = records_of(cast);
                    for n in 1..=turns {
                        let mut each = |steps: &[Step]| {
                            in_order.fetch_add(1, Ordering::Relaxed);
                            check(bench, records, steps);
                            goes_on()
                        };
                        if !orders(cast, n, &Model::new(records), &mut Vec::new(), &mut each) {
                            return;
                        }
                    }
                }
                drop(had);
                // Those by chance in groups, each with the same three runs, whose processes go on.
                const GROUP: u64 = 500;
                while goes_on() && !is_over() {
                    let first = group.fetch_add(1, Ordering::Relaxed) * GROUP;
                    if first >= wanted {
                        return;
                    }
                    let mut random = Random::of(seed, first);
                    let org = [Org::Relative, Org::Indexed][random.below(2)];
                    let ways = [(); 3].map(|()| [Way::Run, Way::Java][random.below(2)]);
                    let mut bench = Bench::new(&programs, org, ways);
                    let (casts, wide) = (casts(org), all_kinds(org));
                    for _ in first..wanted.min(first + GROUP) {
                        let cast = if random.below(2) == 0 { &wide } else { &casts[random.below(casts.len())] };
                        chance.fetch_add(1, Ordering::Relaxed);
                        check(&mut bench, records_of(cast), &by_chance(&mut random, cast));
                        if !goes_on() || is_over() {
                            return;
                        }
                    }
                }
            });
        }
    });
    assert!(!failed.lock().unwrap().is_empty() || chance.load(Ordering::Relaxed) >= wanted.min(LEAST), "no order by the seed was done");
    println!("{} sequences: all of up to {turns} turns ({}), and {} by the seed {seed}", in_order.load(Ordering::Relaxed) + chance.load(Ordering::Relaxed), in_order.into_inner(), chance.into_inner());
    let mut failed = failed.into_inner().unwrap();
    failed.sort_by_key(|f| f.steps.len());
    let texts: Vec<String> = failed.iter().take(12).map(|f| format!("{:?} {:?} with {} record(s): {:?}: {}", f.org, f.ways, f.records, f.steps, f.why)).collect();
    assert!(failed.is_empty(), "{} failed; the shortest ones:\n{}", failed.len(), texts.join("\n"));
}

/// The last user of the file beside the data is killed after it has put the changes into the data file and removed that one, and before the mark which tells it to who
/// still has the removed file. Changes of others are not lost by it, and an OPEN is not refused (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[cfg(unix)]
#[test]
fn a_run_killed_before_it_marks_the_removed_file_hrlhlhcpro01u019_hrlhlhpdfa07() {
    use Kind::*;
    use Step::*;
    let programs = Programs::new();
    let (f, g, h, reader, writer, third) = ((0, 'F'), (0, 'G'), (0, 'H'), (1, 'F'), (1, 'H'), (2, 'F'));
    let after = [Open((2, 'H'), Writes), Rewrite((2, 'H'), 1)];
    let orders = [
        // The CLOSE of G, which is no user any more, leaves the file which has the name now to the third run.
        vec![
            Open(f, All), Open(h, Writes), Rewrite(h, 1), Open(reader, All), Open(writer, Writes), Rewrite(writer, 1), Close(writer), Close(h), Open(g, Readers), Close(f), Close(reader), Open(third, All), Close(g),
            Open(writer, Writes), Rewrite(writer, 2),
        ],
        // The changes left the data file as it was.
        [unchanged(&[Back(writer, 1)]), after.to_vec()].concat(),
        [unchanged(&[Rewrite(writer, 1)]), after.to_vec()].concat(),
    ];
    for org in [Org::Relative, Org::Indexed] {
        for ways in ways().into_iter().map(|way| [way; 3]).chain([[Way::Run, Way::Java, Way::Run], [Way::Java, Way::Run, Way::Java]]) {
            for steps in &orders {
                assert!(is_possible(2, steps), "{steps:?}");
                let mut bench = Bench::new(&programs, org, ways);
                bench.unmarks = steps.iter().position(|s| *s == Close(reader));
                if let Err(why) = bench.check(2, steps) {
                    panic!("{org:?} {ways:?}: {steps:?}: {why}");
                }
            }
        }
    }
}

/// The last user is killed after it has put the changes into the data file, and before it removes the file beside the data. Another run begins again with that, while the
/// first one still has records from it: a READ of them goes on, and so does an OPEN by which it is a user again (HRLHLHCPRO01U019, HRLHLHPDFA07).
#[cfg(unix)]
#[test]
fn a_run_killed_before_it_removes_the_file_hrlhlhcpro01u019_hrlhlhpdfa07() {
    use Kind::*;
    use Step::*;
    let programs = Programs::new();
    let (f, g, h, reader, writer, third) = ((0, 'F'), (0, 'G'), (0, 'H'), (1, 'F'), (1, 'H'), (2, 'F'));
    for org in [Org::Relative, Org::Indexed] {
        for ways in ways().into_iter().map(|way| [way; 3]).chain([[Way::Run, Way::Java, Way::Run], [Way::Java, Way::Run, Way::Java]]) {
            let others = [Open(third, All), Read(g, 1), Read(third, 1), Open(f, All), Close(g), Open(writer, Writes), Rewrite(writer, 2), Read(f, 2)];
            // The first run is the one which comes next.
            let itself = [Open(f, All), Read(f, 1), Close(g), Open(writer, Writes), Rewrite(writer, 2), Read(f, 2), Open(third, All), Read(third, 2)];
            // The first run can have written before, so that its CLOSE is one which could put changes into the data file.
            let wrote = [Open(f, All), Open(h, Writes), Rewrite(h, 1), Close(h)];
            let read = [Open(f, All)];
            let mut all = Vec::new();
            for before in [&wrote[..], &read] {
                for change in [Rewrite(writer, 1), Back(writer, 1)] {
                    for then in [&others, &itself] {
                        let first = [Open(reader, All), Open(writer, Writes), change, Read(f, 1), Close(writer), Open(g, Readers), Close(f), Close(reader)];
                        all.push([before, &first, then].concat());
                    }
                }
            }
            for steps in all {
                assert!(is_possible(2, &steps), "{steps:?}");
                let mut bench = Bench::new(&programs, org, ways);
                (bench.unmarks, bench.keeps) = (steps.iter().position(|s| *s == Close(reader)), true);
                if let Err(why) = bench.check(2, &steps) {
                    panic!("{org:?} {ways:?}: {steps:?}: {why}");
                }
            }
        }
    }
}
