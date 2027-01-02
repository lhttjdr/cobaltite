//! Each COBOL program of the repository runs in the three ways, `cobaltite run`, compiled and Java, and all that can be seen is
//! compared: the output, the messages, the exit status and the files. No expected result is needed, so the programs are taken from the
//! tests of all crates without being registered (`three_ways/corpus.rs`, and the `.cbl` files in the folders of tests), and a new test
//! brings its programs along.
//!
//! - `three_ways/not_yet.tsv` has the refusals of compiled programs and Java for what `run` does: the way, a part of the
//!   message, and why. One which fits no line is an error, and so is a line which no program needs. A line can have the number of
//!   its programs too, which is then checked; none has it, as each new test would change it.
//! - `three_ways/messages.tsv` has the messages which are not the same where all else is: the way, a part of that of `run`, a part of that
//!   of the way (`(none)`: the way says nothing there), and why. The same holds for it.
//! - `three_ways/differences.tsv` has the programs which do not do the same: what differs, the program, the cause. The same holds for it,
//!   for each program which runs, also when only a part of them does.
//!
//! By default a small part of the programs runs, chosen by their hashes. `COBALTITE_GOLDEN=full` runs all of them:
//!
//!     COBALTITE_GOLDEN=full cargo test -p cobaltite-cli --test three_ways -- --nocapture
//!
//! 16 programs run at once, all ways counted together; `COBALTITE_TEST_JOBS` sets another number, up to that of the processors.
//!
//! `COBALTITE_THREE_WAYS=<name>,…` runs only those of files, tests, programs or cases of the tables: `three_ways/selection.rs` has the forms
//! of a name. A name for which there is nothing fails, and so does a selection with `COBALTITE_GOLDEN=full`. Its end tells how many ran.
//!
//! How many programs ran in each way, and which were not compared and why, is in `target/tmp/three-ways-summary.txt`, of which the test
//! shows the first lines also when it passes. What differs is left in `target/tmp/three-ways-<process>/found.txt` until the next run, and
//! `refused.tsv` there tells which refusals keep how many programs.
//!
//! `results_of_run` runs them only with `run` and tells whose result is not the one in `three_ways/results.tsv`: `three_ways/results.rs`.
#![cfg(target_os = "linux")]

#[path = "../../../crates/cobaltite-java/tests/common/compiler.rs"]
#[allow(dead_code, reason = "Its pool is for tests without workers.")]
mod compiler;
#[path = "three_ways/corpus.rs"]
mod corpus;
#[path = "three_ways/generated.rs"]
mod generated;
mod native;
#[path = "three_ways/results.rs"]
mod results;
#[path = "three_ways/selection.rs"]
mod selection;
mod short_lines;
#[path = "three_ways/ways.rs"]
mod ways;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use selection::Selection;
use ways::{Case, Kit, Outcome};

/// So many lines on the programs which are gone are shown, the largest first.
const SHOWN: usize = 40;

/// One in so many programs runs by default.
const PART: u32 = 100;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

/// The programs which are files in the folders of tests, with the dialect which `<name>.args` has. Those with other options or with more
/// files, such as a description of the input, belong to a test of their own.
fn in_files(folder: &Path, found: &mut Vec<(PathBuf, String, String)>) {
    let paths: BTreeSet<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect();
    for path in &paths {
        if path.is_dir() {
            in_files(path, found);
        }
        if path.extension().is_none_or(|e| e != "cbl") {
            continue;
        }
        let has_more = paths.iter().any(|p| p != path && p.file_stem() == path.file_stem() && !p.extension().is_some_and(|e| ["args", "shows", "in"].iter().any(|n| e == *n)));
        let options = fs::read_to_string(path.with_extension("args")).unwrap_or_default();
        let options: Vec<&str> = options.split_whitespace().collect();
        let dialect = match options[..] {
            [] => "IBM",
            ["--dialect", dialect] => dialect,
            _ => continue,
        };
        if let Some(source) = fs::read_to_string(path).ok().filter(|_| !has_more) {
            found.push((path.clone(), source, dialect.to_string()));
        }
    }
}

/// Sources which run together, with the one first which `java` can start: `run` and `compile` start the first one, and only the class of
/// a program which no other one calls has a `main`.
fn with_start_first(mut sources: Vec<String>) -> Vec<String> {
    let upper: Vec<String> = sources.iter().map(|s| s.to_uppercase()).collect();
    let is_called = |i: usize| {
        let after = upper[i].split("PROGRAM-ID").nth(1).unwrap_or_default().trim_start_matches(['.', ' ', '\n', '\'', '"']);
        let id = after.split(['.', ' ', '\n', '\'', '"']).next().unwrap_or_default();
        let calls = ['\'', '"'].map(|q| format!("CALL {q}{id}{q}"));
        upper.iter().enumerate().any(|(j, s)| j != i && calls.iter().any(|c| s.contains(c)))
    };
    if is_called(0) {
        if let Some(first) = (1..sources.len()).find(|&i| !is_called(i)) {
            let first = sources.remove(first);
            sources.insert(0, first);
        }
    }
    sources
}

#[test]
fn the_program_which_nobody_calls_starts() {
    let [sub, main, other] = ["PROGRAM-ID. S.\nGOBACK.", "PROGRAM-ID. M.\nCall 's'.", "PROGRAM-ID. 'O'.\nGOBACK."].map(String::from);
    let ordered = |all: &[&String]| with_start_first(all.iter().map(|s| s.to_string()).collect());
    assert_eq!(ordered(&[&sub, &main]), [main.clone(), sub.clone()]);
    assert_eq!(ordered(&[&sub, &other, &main]), [other.clone(), sub.clone(), main.clone()]);
    assert_eq!(ordered(&[&main, &sub]), [main.clone(), sub.clone()]);
    assert_eq!(ordered(&[&sub]), [sub]);
}

/// The name of a program: the hash is that of its dialect and its sources.
fn named(place: &str, dialect: &str, sources: &[String]) -> String {
    use sha2::Digest;
    let hash = sha2::Sha256::digest(format!("{dialect}\n{}", sources.join("\n=\n")));
    format!("{place}#{}", hash.iter().take(4).map(|b| format!("{b:02x}")).collect::<String>())
}

fn cases() -> (Vec<Case>, Vec<Vec<String>>, corpus::Programs) {
    cases_in(&root())
}

/// The programs of all tests of a tree, each once for each dialect, and beside each the names which it has in further tests.
fn cases_in(root: &Path) -> (Vec<Case>, Vec<Vec<String>>, corpus::Programs) {
    let in_folder = |f: PathBuf| fs::read_dir(f).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let crates = ["crates", "apps"].iter().flat_map(|top| in_folder(root.join(top)));
    let folders: Vec<PathBuf> = crates.map(|c| c.join("tests")).collect();
    let mut files: Vec<PathBuf> = folders.iter().flat_map(|c| in_folder(c.clone())).filter(|f| f.extension().is_some_and(|e| e == "rs")).collect();
    files.sort();
    let mut of_tests = corpus::Programs::default();
    for mut of_file in each(&files, || (), |_, f| corpus::of_file(root, f)) {
        of_tests.found.append(&mut of_file.found);
        of_tests.without.append(&mut of_file.without);
        of_tests.cut.append(&mut of_file.cut);
    }
    let mut programs = std::mem::take(&mut of_tests.found);
    let mut alone = Vec::new();
    folders.iter().for_each(|f| in_files(f, &mut alone));
    alone.sort();
    programs.extend(alone.into_iter().map(|(path, source, dialect)| corpus::Found { place: path.strip_prefix(root).unwrap().display().to_string(), sources: vec![source], dialects: BTreeSet::from([dialect]) }));
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let (mut all, mut others): (Vec<Case>, Vec<Vec<String>>) = Default::default();
    for found in programs {
        // Tests which name no dialect take the default.
        let dialects = if found.dialects.is_empty() { BTreeSet::from(["IBM".to_string()]) } else { found.dialects };
        for dialect in dialects {
            let id = named(&found.place, &dialect, &found.sources);
            let hash = id.rsplit_once('#').unwrap().1.to_string();
            if let Some(first) = seen.get(&hash) {
                others[*first].push(id);
                continue;
            }
            seen.insert(hash, all.len());
all.push(Case { id, sources: with_start_first(found.sources.clone()), dialect, is_only_read: false, is_only_run: false, is_only_ids: false, rules: None, is_only_covered: false });
            others.push(Vec::new());
        }
    }
    (all, others, of_tests)
}

/// The hash of each program of a tree, as the list of results has it, and all its names. Without the generated ones.
fn programs_in(root: &Path) -> Vec<(String, Vec<String>)> {
    let key = |dialect: &str, sources: &[String]| named("", dialect, sources)[1..].to_string();
    let (all, others, _) = cases_in(root);
    let of_tests = all.into_iter().zip(others).map(|(c, others)| (key(&c.dialect, &c.sources), std::iter::once(c.id).chain(others).collect()));
    let of_tables = selection::table_cases(root, &root.join("apps/cobaltite-cli/tests")).into_iter().map(|c| {
        let sources = vec![c.source];
        (key(&c.dialect, &sources), vec![named(&c.place, &c.dialect, &sources)])
    });
    of_tests.chain(of_tables).collect()
}

/// The programs of the tree with which the list of results was made, which is that of its commit. It is only read. `Err`: why there is none.
fn programs_of_the_list(work: &Path) -> Result<Vec<(String, Vec<String>)>, String> {
    let git = |args: &[&str]| {
        let o = Command::new("git").args(args).current_dir(root()).output().map_err(|e| e.to_string())?;
        if o.status.success() { Ok(o.stdout) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
    };
    let commit = String::from_utf8(git(&["log", "-1", "--format=%H", "--", results::FILE])?).unwrap().trim().to_string();
    if commit.is_empty() {
        return Err("no commit has the list".into());
    }
    let there = work.join("of-the-list");
    fs::create_dir_all(&there).unwrap();
    let archive = work.join("of-the-list.tar");
    git(&["archive", "-o", archive.to_str().unwrap(), &commit, "crates", "apps", "docs", "design"])?;
    let o = Command::new("tar").arg("-xf").arg(&archive).arg("-C").arg(&there).output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).trim().to_string());
    }
    Ok(programs_in(&there.canonicalize().unwrap()))
}

/// Keeps the folder of a run as long as this is there. The lock is given back by a call, not only by closing the file: it belongs to the open file, and a
/// process which another thread starts has that one too until its program is there.
struct Held(fs::File);

impl Drop for Held {
    fn drop(&mut self) {
        use std::os::fd::AsRawFd;
        // SAFETY: the file is open.
        unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_UN) };
    }
}

fn held(work: &Path) -> Held {
    let file = fs::File::create(work.join("lock")).unwrap();
    assert!(is_free(&file), "{} is that of another run", work.display());
    Held(file)
}

/// Takes the lock of a folder, unless a process has it.
fn is_free(lock: &fs::File) -> bool {
    use std::os::fd::AsRawFd;
    // SAFETY: the file is open.
    unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) == 0 }
}

/// Removes the folders which runs before this one left, as they failed or were interrupted. One without a lock may be about to get it.
fn remove_ended(folder: &Path) {
    let is_old = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > Duration::from_secs(600)));
    for path in fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        let is_of_a_run = path.file_name().unwrap().to_string_lossy().rsplit_once('-').filter(|(kind, _)| ["three-ways", "run-results"].contains(kind)).is_some_and(|(_, n)| n.bytes().all(|b| b.is_ascii_digit()));
        if is_of_a_run && fs::File::open(path.join("lock")).map_or_else(|_| is_old(&path), |lock| is_free(&lock)) {
            let _ = fs::remove_dir_all(&path);
        }
    }
}

/// Whether an id is taken when only a part runs.
fn is_in_part(id: &str) -> bool {
    use sha2::Digest;
    sha2::Sha256::digest(id).iter().take(4).fold(0u32, |n, b| n << 8 | u32::from(*b)) % PART == 0
}

/// The processors which this process may use.
fn processors() -> Vec<usize> {
    // SAFETY: the set is a plain value, which the call fills up to its size.
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        assert_eq!(libc::sched_getaffinity(0, size_of::<libc::cpu_set_t>(), &mut set), 0);
        (0..libc::CPU_SETSIZE as usize).filter(|i| libc::CPU_ISSET(*i, &set)).collect()
    }
}

/// Keeps this thread, and each process which it starts from now on, on one processor. The JVMs, which take a thread for each processor
/// they see, take one then.
fn stay_on(processor: usize) {
    // SAFETY: as in `processors`.
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(processor, &mut set);
        assert_eq!(libc::sched_setaffinity(0, size_of::<libc::cpu_set_t>(), &set), 0);
    }
}

/// The two tests which run all programs do so one after the other, for the same reason as [`AT_ONCE`].
static ALONE: Mutex<()> = Mutex::new(());

/// How many programs run at once, in all ways together, unless `COBALTITE_TEST_JOBS` has another number.
const AT_ONCE: usize = 16;

/// What `work` gives for each, in their order. Each thread waits for one program at a time, whichever way it runs, and shares a processor
/// with all it starts: so no more programs run at once than there are threads, and never more than there are processors.
fn each<C: Sync, S, R: Send>(cases: &[C], start: impl Fn() -> S + Sync, work: impl Fn(&mut S, &C) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let all: Vec<Mutex<Option<R>>> = cases.iter().map(|_| Mutex::new(None)).collect();
    let mut processors = processors();
    let jobs = std::env::var("COBALTITE_TEST_JOBS").ok().and_then(|j| j.parse().ok()).filter(|j| *j > 0).unwrap_or(AT_ONCE);
    // Not the same for each run on the machine.
    let first = std::process::id() as usize % processors.len();
    processors.rotate_left(first);
    processors.truncate(jobs.min(cases.len()));
    let (next, results, start, work) = (&next, &all, &start, &work);
    std::thread::scope(|scope| {
        for processor in processors {
            let one = move || {
                stay_on(processor);
                let mut state = start();
                while let Some(i) = Some(next.fetch_add(1, Ordering::Relaxed)).filter(|i| *i < cases.len()) {
                    *results[i].lock().unwrap() = Some(work(&mut state, &cases[i]));
                }
            };
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(scope, one).unwrap();
        }
    });
    all.into_iter().map(|r| r.into_inner().unwrap().expect("each case has a result")).collect()
}

/// A process of [`three_ways_worker`], and the lines which it answers.
struct Worker {
    child: Child,
    input: ChildStdin,
    answers: Receiver<String>,
    dated: bool,
}

impl Worker {
    /// `dated`: programs are compiled on [`ways::A_DAY`].
    fn start(work: &Path, dated: bool) -> Worker {
        // Programs which only `run` runs need none.
        let options = native::options().unwrap_or_default();
        let after = |name: &str| options.iter().position(|o| o == name).map(|i| options[i + 1].clone()).unwrap_or_default();
        let mut child = ways::guarded(&mut Command::new(std::env::current_exe().unwrap()), None)
            .args(["three_ways_worker", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
            .env("THREE_WAYS_WORK", work)
            .env("THREE_WAYS_NATIVE", format!("{}\n{}", after("--clang"), after("--native-lib")))
            .env("LC_ALL", "C.UTF-8")
            .env_remove("ORACLE_HOME")
            .envs(dated.then_some(("SOURCE_DATE_EPOCH", ways::A_DAY)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(fs::OpenOptions::new().create(true).append(true).open(work.join("workers.err")).unwrap())
            .spawn()
            .unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (send, answers) = mpsc::channel();
        std::thread::spawn(move || {
            // The first follows what the test harness writes, without the end of a line.
            for line in output.lines().map_while(Result::ok) {
                if let Some((_, answer)) = line.split_once("@@ ") {
                    let _ = send.send(answer.to_string());
                }
            }
        });
        Worker { input: child.stdin.take().unwrap(), child, answers, dated }
    }

    /// None if the worker did not come to an answer: it is replaced.
    fn ask(&mut self, work: &Path, number: usize, case: &Case) -> Option<Outcome> {
        let asked = self.input.write_all(ways::ask(work, number, case).as_bytes()).and_then(|()| self.input.flush());
        let answer = asked.ok().and_then(|()| self.answers.recv_timeout(Duration::from_secs(180)).ok());
        let answer = answer.and_then(|a| a.strip_prefix(&format!("{number} ")).map(|a| Outcome::of_json(&serde_json::from_str(a).unwrap())));
        if answer.is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
            *self = Worker::start(work, self.dated);
        }
        answer
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Not a test: a process of [`three_ways`], see [`ways::worker`].
#[test]
#[ignore = "a process of three_ways"]
fn three_ways_worker() {
    let Some(work) = std::env::var_os("THREE_WAYS_WORK") else { return };
    // Parsing goes deep.
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || ways::worker(Path::new(&work))).unwrap().join().unwrap();
}

/// The lines of a table, without its comments, with so many columns.
fn table(text: &str, columns: std::ops::RangeInclusive<usize>) -> Vec<Vec<&str>> {
    let lines = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| l.split('\t').collect::<Vec<_>>()).inspect(|l| assert!(columns.contains(&l.len()), "{l:?}")).collect()
}

/// What differs in a case, with its sources and what each way showed.
fn told(case: &Case, o: &Outcome) -> String {
    format!("@@@@ {}\t{}\t{}\n{}\n{}\n", o.differs.join(", "), case.id, case.dialect, case.sources.join("\n=====\n"), o.shown)
}

/// The cases in the workers, and then with the real commands what differs there, what stopped a worker, and `always`.
fn compared(kit: &Kit, cases: &[Case], messages: &[Vec<&str>], always: impl Fn(usize, &Case) -> bool) -> Vec<Outcome> {
    static NUMBER: AtomicUsize = AtomicUsize::new(0);
    let base = NUMBER.fetch_add(cases.len(), Ordering::Relaxed);
    let numbered: Vec<(usize, &Case)> = cases.iter().enumerate().collect();
    let first = each(&numbered, || Worker::start(&kit.work, false), |worker, (n, case)| worker.ask(&kit.work, base + n, case));
    let of_workers: String = cases.iter().zip(&first).filter_map(|(c, o)| Some((c, o.as_ref()?))).filter(|(_, o)| !o.differs.is_empty()).map(|(c, o)| told(c, o)).collect();
    fs::write(kit.work.join(format!("workers-{base}.txt")), of_workers).unwrap();
    let again: Vec<(usize, &Case)> = numbered.into_iter().filter(|(n, c)| !c.is_only_read && first[*n].as_ref().is_none_or(|o| o.left_out.is_none() && (always(*n, c) || !o.differs.is_empty() && !has_known_messages(o, &c.dialect, messages)))).collect();
    let servers = AtomicUsize::new(base);
    let server = || compiler::Server::start(&kit.work.join("runtime"), servers.fetch_add(1, Ordering::Relaxed), false);
    let second = each(&again, server, |server, (n, case)| kit.commands(server, case, base + n));
    let mut real: Vec<Option<Outcome>> = first.iter().map(|_| None).collect();
    again.iter().zip(second).for_each(|((n, _), o)| real[*n] = Some(o));
    first.into_iter().zip(real).map(|(worker, real)| ways::settled(worker, real)).collect()
}

/// The line of `messages.tsv` for messages which differ. No line is for a position which is another one: it sends the reader to a wrong
/// place.
/// A way with ` (not MF)` behind it has its line only for programs of other dialects than Micro Focus.
fn known_message(m: &[String; 3], dialect: &str, messages: &[Vec<&str>]) -> Option<usize> {
    let ((here, ours), (there, theirs)) = (ways::position(&m[1]), ways::position(&m[2]));
    if there.is_some() && there != here {
        return None;
    }
    messages.iter().position(|l| {
        let is_of_way = match l[0].strip_suffix(" (not MF)") {
            Some(way) => way == m[0] && !dialect.starts_with("MF"),
            None => l[0] == m[0],
        };
        is_of_way
            && match l[1] {
                "(position)" => ours == theirs,
                "(code)" => ours.strip_prefix(theirs).is_some_and(|rest| rest.starts_with(" (U") && rest.ends_with(')')),
                part => m[1].contains(part) && if l[2] == "(none)" { m[2].is_empty() } else { m[2].contains(l[2]) },
            }
    })
}

/// Whether nothing but messages differs, and `messages.tsv` has them.
fn has_known_messages(o: &Outcome, dialect: &str, messages: &[Vec<&str>]) -> bool {
    o.differs.iter().all(|d| d.ends_with(" errors")) && o.messages.iter().all(|m| known_message(m, dialect, messages).is_some())
}

/// The generated programs: which ways take each snippet, then those which the same ways take together, then each alone of a
/// source which shows a difference or stops before its end.
fn generated(kit: &Kit, messages: &[Vec<&str>], is_taken: impl Fn(&str) -> bool, summary: &mut Vec<String>) -> (Vec<Case>, Vec<Outcome>) {
    let id = |s: &generated::Snippet| format!("generated::{}", s.name);
    let snippets: Vec<generated::Snippet> = generated::snippets().into_iter().filter(|s| is_taken(&id(s))).collect();
let case = |all: &[&generated::Snippet], id: String, is_only_read| Case { id, sources: vec![generated::together(all)], dialect: all[0].dialect.clone(), is_only_read, is_only_run: false, is_only_ids: false, rules: None, is_only_covered: false };
    let read: Vec<Case> = snippets.iter().map(|s| case(&[s], id(s), true)).collect();
    let mut outcomes = compared(kit, &read, messages, |_, _| false);
    let of_read = outcomes.clone();
    let mut alike: BTreeMap<(String, &str, Vec<&str>), Vec<usize>> = BTreeMap::new();
    for (i, o) in of_read.iter().enumerate().filter(|(_, o)| !o.not_run && o.left_out.is_none()) {
        let mut ways: Vec<&str> = o.refused.iter().map(|r| r.0.as_str()).collect();
        ways.dedup();
        if ways.len() < 2 {
            alike.entry((snippets[i].dialect.clone(), snippets[i].set, ways)).or_default().push(i);
        }
    }
    let groups: Vec<(Vec<&str>, Vec<usize>)> = alike.into_iter().flat_map(|((_, _, ways), all)| all.chunks(20).map(|g| (ways.clone(), g.to_vec())).collect::<Vec<_>>()).collect();
    let of_group = |(n, (_, g)): (usize, &(Vec<&str>, Vec<usize>))| case(&g.iter().map(|i| &snippets[*i]).collect::<Vec<_>>(), format!("generated::group {n}"), false);
    let together: Vec<Case> = groups.iter().enumerate().map(of_group).collect();
    let made = each(&together.iter().enumerate().collect::<Vec<_>>(), || Worker::start(&kit.work, false), |worker, (n, case)| worker.ask(&kit.work, 1_000_000 + n, case));
    // Taken by Java alone.
    let is_split = |ways: &[&str], o: &Option<Outcome>| o.as_ref().is_none_or(|o| ways::is_to_be_split(ways, o));
    let split: BTreeSet<usize> = groups.iter().zip(made).filter(|((ways, _), o)| is_split(ways, o)).flat_map(|((_, g), _)| g.iter().copied()).collect();
    let mut alone: BTreeSet<usize> = (0..snippets.len()).filter(|i| !outcomes[*i].differs.is_empty()).collect();
    alone.extend(split);
    let cases: Vec<Case> = snippets.iter().map(|s| case(&[s], id(s), false)).collect();
    let these: Vec<Case> = alone.iter().map(|i| cases[*i].clone()).collect();
    summary.push(format!("{} generated: {} sources of 20 of them, {} run alone", snippets.len(), groups.len(), these.len()));
    for (i, o) in alone.into_iter().zip(compared(kit, &these, messages, |_, _| false)) {
        outcomes[i] = o;
    }
    (cases, outcomes)
}

/// `not_yet.tsv`, `messages.tsv` and `differences.tsv`.
struct Tables<'a> {
    not_yet: Vec<Vec<&'a str>>,
    messages: Vec<Vec<&'a str>>,
    differences: Vec<Vec<&'a str>>,
}

struct Judged<'a> {
    /// What fails the test.
    wrong: Vec<String>,
    /// Each program with a difference, known or not.
    found: String,
    /// The refusals of each way, with how many programs have them and one of these.
    refused: BTreeMap<(&'a str, &'a str), (usize, &'a str)>,
}

/// Whether a line of `differences.tsv` is about a program. Its name can end with `*`.
fn is_of(line: &[&str], id: &str) -> bool {
    line[1].strip_suffix('*').map_or(line[1] == id, |start| id.starts_with(start))
}

/// Whether a line is about two processes whose order nobody decides, or about the time.
fn is_sometimes(line: &[&str]) -> bool {
    line[2].starts_with("sometimes: ")
}

/// Whether a line of `differences.tsv` has what differs: just that, not what a later defect of the program would show. Where the order
/// of two processes or the time decides that is another thing each time, but no way stops with a panic or without an end for it.
fn has(line: &[&str], what: &str) -> bool {
    let is_order = || !["panics", "no end", "not made", "not made in time"].iter().any(|w| what.ends_with(w));
    line[0] == what || is_sometimes(line) && is_order() && (what.starts_with(line[0]) || what.starts_with("run "))
}

/// The outcomes against the tables. A line of `differences.tsv` about a program which ran has to be needed. With `is_full`, all programs
/// were run, and each line has to be.
fn judged<'a>(tables: &Tables, cases: &'a [Case], outcomes: &'a [Outcome], is_full: bool) -> Judged<'a> {
    let (mut wrong, mut found) = (Vec::new(), String::new());
    let mut refused: BTreeMap<(&str, &str), (usize, &str)> = BTreeMap::new();
    let mut needed = vec![0; tables.not_yet.len()];
    let mut known = vec![false; tables.differences.len()];
    let mut ran = vec![false; tables.differences.len()];
    let mut worded = vec![false; tables.messages.len()];
    let mut unknown: BTreeMap<String, (usize, &str)> = BTreeMap::new();
    for (case, o) in cases.iter().zip(outcomes) {
        if o.left_out.is_none() {
            tables.differences.iter().zip(&mut ran).filter(|(l, _)| l[1] == case.id).for_each(|(_, r)| *r = true);
        }
        for (way, why) in &o.refused {
            refused.entry((way, why)).or_insert((0, &case.id)).0 += 1;
        }
        for (l, n) in tables.not_yet.iter().zip(&mut needed) {
            *n += usize::from(o.refused.iter().any(|(way, why)| l[0] == way && why.contains(l[1])));
        }
        for d in &o.differs {
            let mut is_known = false;
            tables.differences.iter().zip(&mut known).filter(|(l, _)| is_of(l, &case.id) && has(l, d)).for_each(|(_, k)| {
                *k = true;
                is_known = true;
            });
            if is_known {
                continue;
            }
            if let Some(way) = d.strip_suffix(" errors") {
                let of_way = || o.messages.iter().filter(|m| m[0] == way);
                of_way().filter_map(|m| known_message(m, &case.dialect, &tables.messages)).for_each(|l| worded[l] = true);
                of_way().filter(|m| known_message(m, &case.dialect, &tables.messages).is_none()).for_each(|m| unknown.entry(format!("{}: {} ==> {}", m[0], m[1], m[2])).or_insert((0, &case.id)).0 += 1);
            } else {
                wrong.push(format!("{d}\t{}\t{}", case.id, case.dialect));
            }
        }
        if !o.differs.is_empty() {
            found += &told(case, o);
        }
    }
    wrong.extend(unknown.into_iter().map(|(m, (n, id))| format!("messages.tsv does not have this of {n} programs: {m}\t{id}")));
    for ((way, why), (n, id)) in &refused {
        if !tables.not_yet.iter().any(|l| l[0] == *way && why.contains(l[1])) {
            wrong.push(format!("{way} refuses {n} programs, which not_yet.tsv does not have: {why}\t{id}"));
        }
    }
    let unneeded = tables.differences.iter().enumerate().filter(|(i, l)| (is_full || ran[*i]) && !known[*i] && !is_sometimes(l));
    wrong.extend(unneeded.map(|(_, l)| format!("differences.tsv: this does not differ any more: {}", l.join("\t"))));
    if is_full {
        for (l, n) in tables.not_yet.iter().zip(needed) {
            match l.get(3).map(|c| c.parse::<usize>().unwrap()) {
                _ if n == 0 => wrong.push(format!("not_yet.tsv: no program needs the line any more: {}", l.join("\t"))),
                Some(count) if n != count => wrong.push(format!("not_yet.tsv: the line is for {count} programs, but {n} have the refusal, see refused.tsv: {}", l.join("\t"))),
                _ => {}
            }
        }
        wrong.extend(tables.messages.iter().zip(worded).filter(|(_, n)| !n).map(|(l, _)| format!("messages.tsv: no program needs the line any more: {}", l.join("\t"))));
    }
    Judged { wrong, found, refused }
}

#[test]
fn three_ways() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let is_full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let selection = Selection::new(std::env::var(selection::VARIABLE).ok().as_deref(), is_full, || selection::rows(&root())).unwrap_or_else(|why| panic!("{why}"));
    if let Err(why) = native::options() {
        // What was asked for is not passed over.
        assert!(selection.is_none(), "{why}");
        return eprintln!("Skipped: {why}.");
    }
    let start = Instant::now();
    let not_yet = table(include_str!("three_ways/not_yet.tsv"), 3..=4);
    let messages = table(include_str!("three_ways/messages.tsv"), 4..=4);
    let differences = table(include_str!("three_ways/differences.tsv"), 3..=3);
    let is_taken = |id: &str| match &selection {
        Some(s) => s.takes(&[id], &[]),
        None => is_full || is_in_part(id),
    };
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    remove_ended(&folder);
    let work = folder.join(format!("three-ways-{}", std::process::id()));
    let kit = Kit::new(&work);
    let _lock = held(&work);
    let (all, others, of_tests) = cases();
    let mut summary = Vec::new();
    let mut of_all = all.len();
    // Of a selection, the lines about what it takes.
    let is_judged = |line: &str| selection.as_ref().is_none_or(|s| s.takes(&[line], &[]));
    let missing: Vec<&str> = differences.iter().filter(|d| !d[1].starts_with("generated::") && is_judged(d[1]) && !all.iter().any(|c| is_of(d, &c.id))).map(|d| d[1]).collect();
    let missing: Vec<String> = missing.iter().map(|d| format!("differences.tsv: the program is in no test any more: {d}")).collect();
    let mut names: Vec<Vec<String>> = Vec::new();
    let mut cases: Vec<Case> = Vec::new();
    for (case, others) in all.into_iter().zip(others) {
        let ids: Vec<&str> = [&case.id].into_iter().chain(&others).map(String::as_str).collect();
        if selection.as_ref().map_or_else(|| is_taken(&case.id), |s| s.takes(&ids, &case.sources)) {
            names.push(ids.into_iter().map(String::from).collect());
            cases.push(case);
        }
    }
    // The cases of the tables have tests which run them in the three ways, so only a selection takes them.
    let mut of_table = selection::KnownOf::new();
    let mut need_more = Vec::new();
    if let Some(s) = &selection {
        for c in selection::table_cases(&root(), &Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap().join("tests")) {
            of_all += 1;
            let sources = vec![c.source];
            let id = named(&c.place, &c.dialect, &sources);
            if c.needs_more {
                need_more.push(c.place);
            } else if s.takes(&[&id], &[]) {
                of_table.insert(id.clone(), c.known);
                names.push(vec![id.clone()]);
cases.push(Case { id, sources, dialect: c.dialect, is_only_read: false, is_only_run: false, is_only_ids: false, rules: c.rules.map(String::from), is_only_covered: false });
            }
        }
    }
    let mut only = Vec::new();
    if let Some(s) = &selection {
        let snippets = generated::snippets();
        let generated: Vec<String> = snippets.iter().map(|s| format!("generated::{}", s.name)).filter(|id| is_taken(id)).collect();
        let of_the_tests = names.iter().zip(&cases).map(|(ids, c)| (ids.iter().map(String::as_str).collect(), &c.sources[..]));
        let taken: Vec<(Vec<&str>, &[String])> = of_the_tests.chain(generated.iter().map(|id| (vec![id.as_str()], &[][..]))).collect();
        let known: Vec<&str> = of_tests.without.iter().chain(&need_more).map(String::as_str).collect();
        let not_there = s.missing(&taken, &known);
        // Before anything runs.
        assert!(not_there.unknown.is_empty(), "{}", not_there.unknown.join("\n"));
        only = not_there.without;
        only.push(format!("{} of {} programs, not a whole run ({})", taken.len(), of_all + snippets.len(), selection::VARIABLE));
    }
    let part = cases.len() / 32 + 1;
    let mut outcomes = compared(&kit, &cases, &messages, |n, c| n % part == 0 || differences.iter().any(|d| is_of(d, &c.id)));
    for (case, o) in cases.iter().zip(&mut outcomes) {
        if let Some(known) = of_table.get(&case.id) {
            *o = selection::without_known(std::mem::take(o), known);
        }
    }
    summary.push(format!("{} of {of_all} programs of the tests, in {} s", cases.len(), start.elapsed().as_secs()));
    let (more, of_more) = generated(&kit, &messages, is_taken, &mut summary);
    cases.extend(more);
    outcomes.extend(of_more);
    let tables = Tables { not_yet, messages, differences };
    let Judged { mut wrong, found, refused } = judged(&tables, &cases, &outcomes, is_full);
    wrong.extend(missing);
    fs::write(work.join("found.txt"), &found).unwrap();
    let list: String = refused.iter().map(|((way, why), (n, id))| format!("{n}\t{way}\t{}\t{id}\n", why.replace(['\n', '\t'], " "))).collect();
    fs::write(work.join("refused.tsv"), list).unwrap();
    let count = |f: &dyn Fn(&Outcome) -> bool| outcomes.iter().filter(|o| f(o)).count();
    let in_way = |way: &'static str| count(&|o| !o.not_run && o.left_out.is_none() && !o.refused.iter().any(|r| r.0 == way));
    summary.push(format!("{} programs: {} refused by run too, {} compiled, {} in Java, {} differ, in {} s", cases.len(), count(&|o| o.not_run), in_way("compiled"), in_way("java"), count(&|o| !o.differs.is_empty()), start.elapsed().as_secs()));
    // Each kind of what is not compared, or not wholly, with the programs in it.
    let mut lost: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (case, o) in cases.iter().zip(&outcomes) {
        let why = o.left_out.iter().map(|why| format!("not compared: {why}"));
        let pipes = tables.differences.iter().filter(|l| is_sometimes(l) && is_of(l, &case.id)).map(|l| format!("may differ: {}", l[2]));
        let run = o.differs.iter().filter(|d| ["run no end", "run not the same twice"].contains(&d.as_str())).map(|d| format!("nothing to compare with: {d}"));
        why.chain(pipes).chain(run).collect::<BTreeSet<_>>().into_iter().for_each(|why| lost.entry(why).or_default().push(&case.id));
    }
    lost.insert("tests in which no program is found".into(), of_tests.without.iter().map(String::as_str).collect());
    lost.insert("tests followed only in part, as they have too many steps".into(), of_tests.cut.iter().map(String::as_str).collect());
    summary.extend(lost.iter().map(|(why, all)| format!("{} {why}", all.len())));
    summary.extend(only);
    let file = folder.join("three-ways-summary.txt");
    let lists: String = lost.iter().map(|(why, all)| format!("\n{why}\n{}\n", all.iter().map(|id| format!("  {id}")).collect::<Vec<_>>().join("\n"))).collect();
    fs::write(&file, format!("{}\n{lists}", summary.join("\n"))).unwrap();
    // Not by a macro, whose output the harness keeps when the test passes.
    let shown = format!("three_ways: {}\nthree_ways: the programs of each kind are in {}\n", summary.join("\nthree_ways: "), file.display());
    std::io::stderr().write_all(shown.as_bytes()).unwrap();
    assert!(wrong.is_empty(), "{} are wrong, see {}:\n{}", wrong.len(), work.join("found.txt").display(), wrong.join("\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// What `run` does with each program, against `three_ways/results.tsv`: which results a change altered. Only when it is asked for, with
/// `COBALTITE_RUN_RESULTS=1` or in a full test. A change is no failure here: `tools/dev/precheck.sh` wants to have it told.
#[test]
fn results_of_run() {
    let is_full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    if !is_full && std::env::var_os("COBALTITE_RUN_RESULTS").is_none() {
        return;
    }
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let selection = Selection::new(std::env::var(selection::VARIABLE).ok().as_deref(), is_full, || selection::rows(&root())).unwrap_or_else(|why| panic!("{why}"));
    let start = Instant::now();
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    remove_ended(&folder);
    let work = folder.join(format!("run-results-{}", std::process::id()));
    Kit::new(&work);
    let _lock = held(&work);
    let mut seen = BTreeSet::new();
    let mut cases: Vec<Case> = Vec::new();
    let mut take = |id: String, others: &[String], sources: Vec<String>, dialect: String| {
        let ids: Vec<&str> = [&id].into_iter().chain(others).map(String::as_str).collect();
        if selection.as_ref().is_none_or(|s| s.takes(&ids, &sources)) && seen.insert(named("", &dialect, &sources)) {
cases.push(Case { id, sources, dialect, is_only_read: false, is_only_run: true, is_only_ids: false, rules: None, is_only_covered: false });
        }
    };
    let (all, others, _) = crate::cases();
    all.into_iter().zip(others).for_each(|(c, others)| take(c.id, &others, c.sources, c.dialect));
    for c in selection::table_cases(&root(), &Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap().join("tests")).into_iter().filter(|c| !c.needs_more) {
        let sources = vec![c.source];
        take(named(&c.place, &c.dialect, &sources), &[], sources, c.dialect);
    }
    for s in generated::snippets() {
        take(format!("generated::{}", s.name), &[], vec![generated::together(&[&s])], s.dialect.clone());
    }
    assert!(!cases.is_empty(), "{} names no program", selection::VARIABLE);
    let ran = |some: &[usize]| -> Vec<results::Result> {
        let numbered: Vec<(usize, &Case)> = some.iter().map(|&n| (n, &cases[n])).collect();
        let outcomes = each(&numbered, || Worker::start(&work, true), |worker, (n, case)| worker.ask(&work, *n, case));
        let of = |(&n, o): (&usize, Option<Outcome>)| {
            let c = &cases[n];
            let is = match o {
                Some(Outcome { left_out: Some(why), .. }) => Err(why),
                o => Ok(o.and_then(|o| o.result).unwrap_or_else(|| results::STOPPED.into())),
            };
            results::Result { id: &c.id, dialect: &c.dialect, key: named("", &c.dialect, &c.sources)[1..].to_string(), is }
        };
        some.iter().zip(outcomes).map(of).collect()
    };
    let mut of_run = ran(&(0..cases.len()).collect::<Vec<_>>());
    // Read now: a new list needs no new build.
    let before = fs::read_to_string(root().join(results::FILE)).unwrap_or_default();
    let before = results::read(&before);
    let once_more: Vec<usize> = (0..cases.len()).filter(|&n| results::can_be_the_load(&before, &of_run[n])).collect();
    if !once_more.is_empty() {
        once_more.iter().zip(ran(&once_more)).for_each(|(&n, r)| of_run[n] = r);
    }
    // On a line of its own, whatever the harness has written before.
    let mut shown: String = std::iter::once(String::new()).chain(results::changed(&before, &of_run)).chain(results::summary(&before, &of_run, selection.is_none(), start.elapsed().as_secs())).map(|l| l + "\n").collect();
    if selection.is_none() {
        let list = folder.join("run-results.tsv");
        fs::write(&list, results::list(&before, &of_run)).unwrap();
        shown += &format!("run results: the new list is {}\n", list.display());
        let keys: BTreeSet<&str> = of_run.iter().map(|r| &*r.key).collect();
        let gone: BTreeSet<&str> = before.keys().copied().filter(|k| !keys.contains(k)).collect();
        let new: BTreeSet<&str> = of_run.iter().filter(|r| r.is.is_ok() && !before.contains_key(&*r.key)).map(|r| &*r.key).collect();
        if !gone.is_empty() {
            let lines = match programs_of_the_list(&work) {
                Ok(then) => results::by_test(&gone, &new, &then, &programs_in(&root())),
                Err(why) => vec![format!("the tests of the programs which are gone are not known: {why}")],
            };
            let file = folder.join("run-results-by-test.txt");
            fs::write(&file, lines.join("\n") + "\n").unwrap();
            lines.iter().take(SHOWN).for_each(|l| shown += &format!("run results: {l}\n"));
            shown += &format!("run results: {} lines on what is gone and new, by test, are in {}\n", lines.len(), file.display());
        }
    }
    std::io::stderr().write_all(shown.as_bytes()).unwrap();
    fs::remove_dir_all(&work).unwrap();
}

/// What `run` displays of a snippet, and with what it ends if it fails, without the position. `None` if it is refused. `number` is one which
/// no other snippet has: the file of the snippet has it in its name.
fn ran(snippet: &generated::Snippet, folder: &Path, number: usize) -> Option<(String, Option<String>)> {
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
    let file = format!("\"{}/{number}U\"", folder.display());
    let source = generated::together(&[snippet]).replace("\"G0XU\"", &file);
    let (syntax, rules) = ways::rules_of_dialect(&snippet.dialect).unwrap();
    let config = ParserConfig { format: SourceFormat::FREE, executing: true, dialect: Some(syntax), ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    let tree = results.tree.filter(|_| results.valid)?;
    let options = cobaltite_semantics::Options { rules, ..Default::default() };
    let lowered = cobaltite_ir::lower(&cobaltite_semantics::analyze(&tree, options), cobaltite_ir::Options { utf8: true, coverage: false }).ok()?;
    let programs = cobaltite_ir::join(vec![lowered]);
    let mut out = Vec::new();
    let input = &mut &b"1\n2\n"[..];
    let world = cobaltite_interp::World { input, out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let why = match cobaltite_interp::run_in(&programs, world) {
        Ok(_) => None,
        Err(cobaltite_interp::Failure::Program { text, .. }) => Some(text),
        Err(e) => Some(e.to_string()),
    };
    Some((out.into_iter().map(char::from).collect(), why))
}

/// The snippets which `is_wanted` takes, each with what it gives.
fn of_snippets<R: Send>(is_wanted: impl Fn(&generated::Snippet) -> bool, work: impl Fn(&generated::Snippet, &Path, usize) -> R + Sync) -> Vec<R> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("snippets-{}-{:?}", std::process::id(), std::thread::current().id()));
    fs::create_dir_all(&folder).unwrap();
    let snippets: Vec<generated::Snippet> = generated::snippets().into_iter().filter(|s| is_wanted(s)).collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..processors().len().max(1) {
            // Parsing goes deep.
            let step = || while let Some((n, s)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|n| Some((n, snippets.get(n)?))) {
                let of_it = work(s, &folder, n);
                done.lock().unwrap().push((n, of_it));
            };
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(scope, step).unwrap();
        }
    });
    fs::remove_dir_all(&folder).unwrap();
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(n, _)| *n);
    done.into_iter().map(|(_, r)| r).collect()
}

/// TWC-047: a statement with an item which cannot be found does the same while some bytes elsewhere are not known as without them. No list
/// of what a statement looks at is asked for that, so one which forgets the rule in all three ways is found too.
#[test]
fn marks_change_nothing() {
    let compared = of_snippets(
        |s| s.without_marks().is_some(),
        |s, folder, n| {
            let without = s.without_marks().unwrap();
            let (with, without) = (ran(s, folder, 2 * n), ran(&without, folder, 2 * n + 1));
            (with.is_some(), (with != without).then(|| format!("{}\n  with:    {with:?}\n  without: {without:?}", s.name)))
        },
    );
    let ran = compared.iter().filter(|(is, _)| *is).count();
    assert!(ran > 700, "only {ran} programs run");
    let wrong: Vec<String> = compared.into_iter().filter_map(|(_, w)| w).collect();
    assert!(wrong.is_empty(), "{} of {ran} programs do something else while some bytes are not known:\n{}", wrong.len(), wrong.join("\n"));
}

/// TWC-048: a receiver which an earlier one moves is looked at where it is then (HRLHLHDPF60RU032, HRLHLHPDFA02, HRLHLHPDFC03; Language
/// Reference of Enterprise COBOL 6.4, pp. 298 and 401).
#[test]
fn a_turn_asks_for_the_new_place_hrlhlhdpf60ru032_hrlhlhpdfa02_hrlhlhpdfc03() {
    let wrong = of_snippets(
        |s| s.goes_on.is_some(),
        |s, folder, n| {
            let did = ran(s, folder, n);
            let is_right = match (&did, s.goes_on.unwrap()) {
                (Some((out, None)), true) => out.contains(generated::END),
                (Some((out, Some(why))), false) => out.ends_with("IN\n") && why.contains("TN is used, but"),
                _ => false,
            };
            (!is_right).then(|| format!("{}: {did:?}", s.name))
        },
    );
    assert_eq!(wrong.len(), 70);
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} programs are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// TWC-049: a known difference of the probe has the whole name of its program, and a program of [`generated`] whose receivers move has none.
#[test]
fn differences_of_the_probe_have_whole_names() {
    let text = include_str!("three_ways/differences.tsv").replace("\r\n", "\n");
    let differences = table(&text, 3..=3);
    let probe: BTreeSet<String> = generated::snippets().into_iter().filter(|s| s.goes_on.is_some() || s.without_marks().is_some()).map(|s| format!("generated::{}", s.name)).collect();
    for line in differences.iter().filter(|d| d[1].starts_with("generated::")) {
        let is_wide = line[1].ends_with('*') && probe.iter().any(|name| name.starts_with(line[1].trim_end_matches('*')));
        assert!(!is_wide, "a line for several programs of the probe hides the next defect: {line:?}");
        assert!(!line[1].contains(" turn-"), "a receiver is not looked at when its turn comes: {line:?}");
    }
}

/// COV-016: each statement of each program of the tests has in coverage the id which it has in the graph (docs/ai/graph-export/README.md, "Ids"),
/// those with EXEC SQL, CICS and DL/I among them. A part of the programs; all of them with `COBALTITE_GOLDEN=full`.
#[test]
fn ids_of_coverage_are_those_of_the_graph() {
    let is_full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let work = folder.join(format!("coverage-ids-{}", std::process::id()));
    Kit::new(&work);
    let mut cases: Vec<Case> = crate::cases().0;
    let tables = selection::table_cases(&root(), &Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap().join("tests"));
cases.extend(tables.into_iter().filter(|c| !c.needs_more).map(|c| Case { id: named(&c.place, &c.dialect, std::slice::from_ref(&c.source)), sources: vec![c.source], dialect: c.dialect, is_only_read: false, is_only_run: false, is_only_ids: false, rules: c.rules.map(String::from), is_only_covered: false }));
    cases.retain(|c| is_full || is_in_part(&c.id));
    cases.iter_mut().for_each(|c| c.is_only_ids = true);
    let numbered: Vec<(usize, &Case)> = cases.iter().enumerate().collect();
    let outcomes = each(&numbered, || Worker::start(&work, false), |worker, (n, case)| worker.ask(&work, *n, case));
    let (mut wrong, mut compared, mut statements) = (Vec::new(), 0, 0);
    // What cannot be compared, by the dialect of the program alone: known before anything is read, so no defect of the analysis or of
    // the lowering can put a program here.
    const NEVER: [&str; 3] = ["a dialect which is not known", "a dialect without rules", "a version whose storage rules are not known"];
    let mut never: BTreeMap<String, usize> = BTreeMap::new();
    // Of those compared: with EXEC SQL, CICS or DL/I; with WHENEVER; with INVOKE; with a declarative.
    let mut kinds = [0; 4];
    for (case, outcome) in cases.iter().zip(outcomes) {
        match outcome {
            None => wrong.push(format!("{} ({}): no answer", case.id, case.dialect)),
            Some(o) => {
                if let Some(why) = o.left_out.as_ref().filter(|why| NEVER.contains(&why.as_str())) {
                    *never.entry(why.clone()).or_default() += 1;
                }
                wrong.extend(o.differs.iter().map(|d| format!("{} ({}): {d}", case.id, case.dialect)));
                let count: usize = o.result.and_then(|n| n.parse().ok()).unwrap_or(0);
                compared += usize::from(count > 0);
                if count > 0 {
                    let has = |word: &str| case.sources.iter().any(|s| s.to_uppercase().contains(word));
                    let is = [case.needs_a_description(), has("WHENEVER "), has("INVOKE "), has("DECLARATIVES")];
                    kinds.iter_mut().zip(is).for_each(|(n, is)| *n += usize::from(is));
                }
                statements += count;
            }
        }
    }
    eprintln!("ids of coverage: {statements} statements of {compared} programs, of {}; with EXEC, WHENEVER, INVOKE, declaratives: {kinds:?}", cases.len());
    for (why, n) in &never {
        eprintln!("ids of coverage: not counted: {n} programs, {why}");
    }
    let comparable = cases.len() - never.values().sum::<usize>();
    eprintln!("ids of coverage: {compared} of {comparable} programs which can be compared");
    let _ = fs::remove_dir_all(&work);
    assert!(!is_full || kinds.iter().all(|n| *n > 0), "{kinds:?}");
    assert!(compared * 2 > comparable, "only {compared} of {comparable} programs were compared");
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// The program with a STOP RUN behind one of its sentences, which the hash of its name chooses: the programs of the tests execute nearly all
/// they have, and of what is not executed is to be told too.
fn cut_short(case: &Case) -> Option<Case> {
    use sha2::Digest;
    let source = case.sources.first()?;
    let lines: Vec<&str> = source.lines().collect();
    let start = lines.iter().position(|l| l.to_uppercase().contains("PROCEDURE DIVISION"))?;
    let is_sentence = |l: &str| {
        let upper = l.to_uppercase();
        let indent = l.len() - l.trim_start().len();
        indent >= 4 && l.trim_end().ends_with('.') && !["DECLARATIVES", "SECTION", "DIVISION", "USE ", "END PROGRAM", "EXEC", "COPY", "PIC", "PROGRAM-ID"].iter().any(|w| upper.contains(w))
    };
    let all: Vec<usize> = (start + 1..lines.len()).filter(|&i| is_sentence(lines[i])).collect();
    let hash = sha2::Sha256::digest(&case.id).iter().take(4).fold(0usize, |n, b| n << 8 | usize::from(*b));
    let at = *all.get(hash % all.len().max(1))?;
    let mut lines: Vec<String> = lines.into_iter().map(String::from).collect();
    lines.insert(at + 1, "           STOP RUN.".into());
    let sources = std::iter::once(lines.join("\n") + "\n").chain(case.sources[1..].iter().cloned()).collect();
    Some(Case { id: format!("{} cut short", case.id), sources, ..case.clone() })
}

/// COV-132: each 0 and 1 which `coverage jacoco` tells of a statement, an edge, a section or a paragraph is what `run --coverage` counts, for the
/// programs of all tests which Java runs, each as it is and cut short. A part of the programs; all of them with `COBALTITE_GOLDEN=full`.
#[test]
fn coverage_of_java_is_that_of_run() {
    if ways::jacoco().is_none() {
        return eprintln!("Skipped: jacocoagent.jar and jacococli.jar are not in JACOCO_LIB or ~/jacoco/lib.");
    }
    let is_full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("coverage-java-{}", std::process::id()));
    Kit::new(&work);
    let mut cases: Vec<Case> = crate::cases().0;
    let tables = selection::table_cases(&root(), &Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap().join("tests"));
    cases.extend(tables.into_iter().filter(|c| !c.needs_more).map(|c| Case { id: named(&c.place, &c.dialect, std::slice::from_ref(&c.source)), sources: vec![c.source], dialect: c.dialect, is_only_read: false, is_only_run: false, is_only_ids: false, rules: c.rules.map(String::from), is_only_covered: false }));
    cases.retain(|c| is_full || is_in_part(&c.id));
    let short: Vec<Case> = cases.iter().filter_map(cut_short).collect();
    cases.extend(short);
    cases.iter_mut().for_each(|c| c.is_only_covered = true);
    let numbered: Vec<(usize, &Case)> = cases.iter().enumerate().collect();
    let outcomes = each(&numbered, || Worker::start(&work, false), |worker, (n, case)| worker.ask(&work, *n, case));
    let (mut wrong, mut compared, mut told) = (Vec::new(), 0, [0u64; 2]);
    let (mut not_known, mut left_out): (BTreeMap<String, u64>, BTreeMap<String, u64>) = Default::default();
    for (case, outcome) in cases.iter().zip(outcomes) {
        let Some(o) = outcome else {
            wrong.push(format!("{} ({}): no answer", case.id, case.dialect));
            continue;
        };
        wrong.extend(o.differs.iter().map(|d| format!("{} ({}): {d}", case.id, case.dialect)));
        if let Some(result) = o.result.map(|r| serde_json::from_str::<serde_json::Value>(&r).unwrap()) {
            compared += 1;
            told[0] += result["zeros"].as_u64().unwrap();
            told[1] += result["ones"].as_u64().unwrap();
            result["not_known"].as_object().unwrap().iter().for_each(|(why, n)| *not_known.entry(why.clone()).or_default() += n.as_u64().unwrap());
        } else if o.differs.is_empty() {
            *left_out.entry(o.left_out.unwrap_or_else(|| "a program which run does not take".into())).or_default() += 1;
        }
    }
    let list = |all: &BTreeMap<String, u64>| all.iter().map(|(why, n)| format!("\n  {n} {why}")).collect::<String>();
    eprintln!("coverage of Java: {compared} of {} programs; told 0: {}, told 1: {}; not known:{}\nnot compared:{}", cases.len(), told[0], told[1], list(&not_known), list(&left_out));
    let _ = fs::remove_dir_all(&work);
    assert!(compared * 5 > cases.len() && told[0] > 0, "only {compared} of {} programs were compared", cases.len());
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// The outcomes which are wrong, and those which a line of a table allows.
#[test]
fn differences_need_a_line() {
let case = |id: &str| Case { id: id.into(), sources: vec!["x".into()], dialect: "MF".into(), is_only_read: false, is_only_run: false, is_only_ids: false, rules: None, is_only_covered: false };
    let not_yet = vec![vec!["java", "USAGE BIT", "bits"]];
    let messages = vec![vec!["java", "(position)", "(position)", "none"], vec!["java", "(code)", "(code)", "none"], vec!["java", " is too small for ", "no room for ", "names"]];
    let judge = |differences: Vec<Vec<&'static str>>, id: &str, outcome: Outcome, is_full: bool| {
        judged(&Tables { not_yet: not_yet.clone(), messages: messages.clone(), differences }, &[case(id)], &[outcome], is_full).wrong
    };
    let differs = |what: &str| Outcome { differs: vec![what.into()], ..Default::default() };
    let told = |ours: &str, theirs: &str| Outcome { differs: vec!["java errors".into()], messages: vec![["java".into(), ours.into(), theirs.into()]], ..Default::default() };
    let refused = |why: &str| Outcome { refused: vec![("java".into(), why.into())], ..Default::default() };
    for what in ["run panics", "compiled panics", "run no end", "run not the same twice", "java no end", "compiled not made in time"] {
        assert_eq!(judge(vec![], "a", differs(what), false), [format!("{what}\ta\tMF")]);
    }
    for what in ["java status", "java out", "compiled files", "java takes what run refuses", "java not made"] {
        assert_eq!(judge(vec![], "a", differs(what), false), [format!("{what}\ta\tMF")]);
    }
    assert!(judge(vec![vec!["java status", "a", "a defect"]], "a", differs("java status"), false).is_empty());
    let later = judge(vec![vec!["java status", "a", "a defect"]], "a", differs("java panics"), false);
    assert_eq!(later, ["java panics\ta\tMF", "differences.tsv: this does not differ any more: java status\ta\ta defect"], "a line has its symptom, not a later one");
    assert!(judge(vec![vec!["java", "a", "sometimes: two processes"]], "a", differs("java out"), false).is_empty());
    assert!(judge(vec![vec!["java", "a", "sometimes: two processes"]], "a", differs("run not the same twice"), false).is_empty());
    for what in ["java panics", "java no end", "java not made", "run panics", "compiled out"] {
        assert_eq!(judge(vec![vec!["java", "a", "sometimes: two processes"]], "a", differs(what), false).len(), 1, "{what} is not for the order of two processes");
    }
    assert_eq!(judge(vec![vec!["compiled status", "b", "a defect"]], "a", differs("java status"), false).len(), 1, "of another program");
    assert!(judge(vec![vec!["java out", "generated::MF accept*", "a defect"]], "generated::MF accept x", differs("java out"), false).is_empty());
    assert!(judge(vec![], "a", told("p.cbl:1:2: C is too small for 7", "p.cbl:1:2: there is no room for 7"), false).is_empty());
    assert!(judge(vec![], "a", told("p.cbl:1:2: stopped", "stopped"), false).is_empty());
    let none = vec![vec!["java", " is used, with bytes", "(none)", "nothing there"]];
    assert_eq!(known_message(&["java".into(), "x is used, with bytes of the LOCAL-STORAGE SECTION".into(), String::new()], "MF", &none), Some(0));
    assert_eq!(known_message(&["java".into(), "x is used, with bytes of the LOCAL-STORAGE SECTION".into(), "other words".into()], "MF", &none), None);
    assert!(judge(vec![], "a", told("p.cbl:1:2: stopped (UOO001 a.b)", "p.cbl:1:2: stopped"), false).is_empty());
    assert_eq!(judge(vec![], "a", told("p.cbl:1:2: stopped", "p.cbl:1:2: ended"), false).len(), 1);
    for there in ["p.cbl:2:2", "p.cbl:1:3", "q.cbl:1:2"] {
        assert_eq!(judge(vec![], "a", told("p.cbl:1:2: stopped", &format!("{there}: stopped")), false).len(), 1, "a wrong position");
        assert_eq!(judge(vec![], "a", told("p.cbl:1:2: C is too small for 7", &format!("{there}: there is no room for 7")), false).len(), 1, "a wrong position");
    }
    assert!(judge(vec![], "a", refused("not supported in Java: USAGE BIT"), false).is_empty());
    assert_eq!(judge(vec![], "a", refused("not supported in Java: SORT"), false).len(), 1);
    assert_eq!(judge(vec![], "a", refused("N is not known"), false).len(), 1, "whatever its words");
    // A line about a program which ran has to be needed, and in a run of all programs each line.
    assert_eq!(judge(vec![vec!["java out", "a", "a defect"]], "a", Outcome::default(), false), ["differences.tsv: this does not differ any more: java out\ta\ta defect"]);
    assert!(judge(vec![vec!["java out", "b", "a defect"], vec!["java out", "a*", "a defect"]], "a", Outcome::default(), false).is_empty(), "they did not run, or not all");
    let counted = |count: &'static str| judged(&Tables { not_yet: vec![vec!["java", "SORT ", "tables", count]], messages: vec![], differences: vec![] }, &[case("a"), case("b")], &[refused("SORT of A"), refused("SORT of B")], true).wrong;
    assert!(counted("2").is_empty());
    assert_eq!(counted("1"), ["not_yet.tsv: the line is for 1 programs, but 2 have the refusal, see refused.tsv: java\tSORT \ttables\t1"]);
    let unused = judge(vec![vec!["java", "a", "a defect"], vec!["java", "b", "sometimes: two processes"]], "a", Outcome::default(), true);
    let left_out = || Outcome { left_out: Some("EXEC SQL".into()), ..Default::default() };
    assert!(judge(vec![vec!["java", "a", "a defect"]], "a", left_out(), true).iter().any(|w| w.starts_with("differences.tsv")), "a program which is not compared needs no line");
    assert!(judge(vec![vec!["java", "a", "a defect"]], "a", left_out(), false).is_empty(), "it did not run");
    assert_eq!(unused.iter().filter(|w| w.starts_with("not_yet.tsv")).count(), 1, "{unused:?}");
    assert_eq!(unused.iter().filter(|w| w.starts_with("messages.tsv")).count(), 3, "{unused:?}");
    assert_eq!(unused.iter().filter(|w| w.starts_with("differences.tsv")).collect::<Vec<_>>(), ["differences.tsv: this does not differ any more: java\ta\ta defect"]);
}

/// STR-245 (HRLHLHPDF101): no program of the tests has text before its header which Micro Focus takes for a program of its own, so
/// that nothing of it would be executed: neither those in the text of tests nor those in the files of cases. Only the rows for that, and the tests of
/// the same rows and of their page of the guide.
#[test]
fn no_other_program_of_the_tests_has_text_before_it() {
    // The words of a source, without comments and directives; numbers of lines in columns 1 to 6 are no words.
    let words = |source: &str| -> Vec<String> {
        let lines = source.lines().map(str::trim).filter(|l| !l.starts_with(['*', '$', '/']) && !l.starts_with(">>"));
        lines.flat_map(|l| l.split("*>").next().unwrap_or_default().split_whitespace()).map(|w| w.trim_end_matches('.').to_uppercase()).skip_while(|w| w.chars().all(|c| c.is_ascii_digit())).collect()
    };
    let has_text_before = |source: &str| {
        let words = words(source);
        let is_of_division = |w: &str| ["CLASS-CONTROL", "ENVIRONMENT", "CONFIGURATION", "SOURCE-COMPUTER", "OBJECT-COMPUTER", "SPECIAL-NAMES", "REPOSITORY", "INPUT-OUTPUT", "FILE-CONTROL", "I-O-CONTROL", "OBJECT", "DATA", "FILE", "WORKING-STORAGE", "LOCAL-STORAGE", "LINKAGE"].contains(&w);
        let is_header = |at: usize| matches!(words.get(at).map(String::as_str), Some("IDENTIFICATION" | "ID")) && words.get(at + 1).is_some_and(|w| w == "DIVISION");
        let start = if is_header(0) { 2 } else { 0 };
        let next = (start..words.len()).find(|&i| is_header(i) || ["PROCEDURE", "PROGRAM-ID", "CLASS-ID", "FUNCTION-ID", "INTERFACE-ID"].contains(&&*words[i]) || words[i] == "END" && words.get(i + 1).is_some_and(|w| w == "PROGRAM"));
        let is_first = words.get(start).is_some_and(|w| is_of_division(w)) || start > 0 && is_header(start);
        is_first && next.is_some_and(|i| is_header(i) || words[i].ends_with("-ID"))
    };
    assert!(has_text_before("ENVIRONMENT DIVISION.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.") && has_text_before("ID DIVISION.\nID DIVISION.\nPROGRAM-ID. M."));
    assert!(!has_text_before("*> A\n$SET X\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.") && !has_text_before("DATA DIVISION.\nPROCEDURE DIVISION.\nEND PROGRAM.\nPROGRAM-ID. M."));
    let (all, _, _) = cases();
    let micro_focus = all.iter().filter(|c| c.dialect.to_uppercase().starts_with("MF"));
    let in_tests = micro_focus.filter(|c| c.sources.iter().any(|s| has_text_before(s))).map(|c| c.id.split('#').next().unwrap().to_string());
    let in_files = fs::read_dir(root().join("apps/cobaltite-cli/tests")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "txt"));
    let mut seen = 0;
    let of_files: Vec<String> = in_files.flat_map(|p| {
        let text = fs::read_to_string(&p).unwrap();
        let cases: Vec<(String, String)> = text.split("=== ").skip(1).filter_map(|c| {
            let (title, rest) = c.split_once('\n')?;
            let source = rest.lines().skip_while(|l| l.starts_with("--- ")).take_while(|l| !l.starts_with("--- ")).map(|l| format!("{l}\n")).collect();
            Some((title.split(' ').next().unwrap_or_default().to_string(), source))
        }).collect();
        seen += cases.len();
        cases.into_iter().filter(|(_, s)| has_text_before(s)).map(|(id, _)| id).collect::<Vec<_>>()
    }).collect();
    assert!(seen > 1000, "{seen} programs in the files of cases");
    let found: BTreeSet<String> = in_tests.chain(of_files).filter(|id| !["source_units.rs", "guide_source_units.rs"].iter().any(|f| id.starts_with(&format!("apps/cobaltite-cli/tests/{f}::")))).collect();
    let rows = (206..=216).map(|n| format!("STR-{n}"));
    // PGA-135: the address of such a text is NULL (HRLHLHPDF101).
    let address = "apps/cobaltite-cli/tests/program_address.rs::addresses_of_what_is_hardly_a_program_hrlhlhpdf601_hrlhlhpdfx01_hrlhlhpdf101";
    // A debugging line with REPLACE before the first statement, which the reader of the tests takes for the start of a program (HRLHLHCOMP03).
    let debugging = "apps/cobaltite-cli/tests/debugging_lines.rs::replace_and_include_in_column_8_hrlhlhcomp03";
    // The prose of docs/using/other-results.md before a program, which the reader of the tests takes for text before a program.
    let two_names = "apps/cobaltite-cli/tests/user_function_cases.rs::same_area_beside_a_function_as_the_guide_tells_hrlhlhpdf20a";
    assert_eq!(found, rows.chain([address, debugging, two_names].map(String::from)).collect());
}

/// A program of a test whose text is one line of more than 256 bytes (HRLHLHINTR01U008) runs, with the name of that text; one of a test about
/// the length is refused.
#[test]
fn long_lines_of_programs_are_parted_hrlhlhintr01u008() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("run-results-{}9", std::process::id()));
    Kit::new(&work);
    let _lock = held(&work);
    let body = format!("PROGRAM-ID. T. PROCEDURE DIVISION. {} DISPLAY '{}'. STOP RUN.\n", "DISPLAY 'one' UPON CONSOLE. ".repeat(12), "a  b ".repeat(20));
    let case = |test: &str, dialect: &str| {
        let sources = vec![body.clone()];
Case { id: named(&format!("x.rs::{test}"), dialect, &sources), sources, dialect: dialect.into(), is_only_read: false, is_only_run: true, is_only_ids: false, rules: None, is_only_covered: false }
    };
    let (long, about, gc) = (case("long", "MF"), case("of_hrlhlhintr01u008", "MF"), case("long", "GC"));
    assert!(long.written()[0].lines().count() > 2 && long.written()[0].lines().all(|l| l.len() <= 256));
    assert_eq!((long.written()[0].replace('\n', " ").trim_end(), &long.sources[0]), (body.trim_end(), &body));
    assert_eq!((about.written(), gc.written()), (about.sources.clone(), gc.sources.clone()));
    let mut worker = Worker::start(&work, true);
    let mut result = |n: usize, case: &Case| worker.ask(&work, n, case).unwrap().result.unwrap();
    let (ran, refused) = (result(0, &long), result(1, &about));
    assert!(ran.starts_with("0 ") && ran != "0 - - -" && refused.starts_with("refused "), "{ran}, {refused}");
    // A part which began with `*` or `/` would be a comment.
    let sum = format!("{}* 2 / 3 - 1 D OF E", "A ".repeat(76));
    let parts = short_lines::parted(&sum);
    assert!(parts.contains('\n') && !parts.lines().any(|l| l.starts_with(['*', '/', '-']) || l.starts_with("D ")), "{parts}");
    drop(worker);
    fs::remove_dir_all(&work).unwrap();
}

/// Programs are found where a test makes them, without being registered.
#[test]
fn programs_are_found_in_the_text_of_tests() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("three-ways-corpus-{}", std::process::id()));
    fs::create_dir_all(root.join("programs")).unwrap();
    let text = r##"
        fn program(body: &str) -> String { format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n{body}\n") }
        #[test]
        fn one() { for body in ["DISPLAY 1.", "DISPLAY 2."] { elsewhere::run(&program(body), "GC"); } }
        #[test]
        fn two() { elsewhere::run_all(&[program("CALL 'S'."), "PROGRAM-ID. S.".to_string()]); }
        #[test]
        fn three() { assert_eq!(1, 1); }
        #[test]
        fn four() { for a in [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29] { for b in [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29] { for c in [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29] { for d in [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29] { let _ = a; } } } } }
        const RUNTIME: [(&str, &str); 1] = [("Cobol", cobaltite_java::RUNTIME)];
        #[test]
        fn five() { for (name, text) in RUNTIME { elsewhere::write(name, text); } elsewhere::run(&program("DISPLAY 5."), "GC"); }
        fn not_a_test() { elsewhere::run(&program("DISPLAY 3."), "GC"); }
    "##;
    fs::write(root.join("a.rs"), text).unwrap();
    let corpus::Programs { found, without, cut } = corpus::of_file(&root, &root.join("a.rs"));
    assert_eq!((without, cut), (vec!["a.rs::three".to_string(), "a.rs::four".to_string()], vec!["a.rs::four".to_string()]), "what is not found is told");
    let shown: Vec<String> = found.iter().map(|f| format!("{} {} {:?}", f.place, f.sources.iter().map(|s| s.lines().last().unwrap()).collect::<Vec<_>>().join(" + "), f.dialects)).collect();
    assert_eq!(shown, ["a.rs::one DISPLAY 1. {\"GC\"}", "a.rs::one DISPLAY 2. {\"GC\"}", "a.rs::two CALL 'S'. + PROGRAM-ID. S. {}", "a.rs::five DISPLAY 5. {\"GC\"}"]);
    for (name, text) in [("a.cbl", "A"), ("a.args", "--dialect MF"), ("b.cbl", "B"), ("c.cbl", "C"), ("c.toml", ""), ("d.cbl", "D"), ("d.args", "--dialect MF --sql oracle")] {
        fs::write(root.join("programs").join(name), text).unwrap();
    }
    let mut files = Vec::new();
    in_files(&root, &mut files);
    assert_eq!(files.iter().map(|(_, source, dialect)| format!("{source} {dialect}")).collect::<Vec<_>>(), ["A MF", "B IBM"], "those with more files or options have tests of their own");
    fs::remove_dir_all(&root).unwrap();
}

/// A run which was stopped cannot remove its folder.
#[test]
fn folders_of_ended_runs_are_removed() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("three-ways-folders-{}", std::process::id()));
    for name in ["three-ways-1", "three-ways-2", "three-ways-3", "three-ways-folders-4"] {
        fs::create_dir_all(root.join(name)).unwrap();
    }
    let ended = held(&root.join("three-ways-1"));
    // The same open file, as a process has it which another thread is starting.
    let theirs = ended.0.try_clone().unwrap();
    drop(ended);
    let lock = held(&root.join("three-ways-2"));
    remove_ended(&root);
    let left: BTreeSet<String> = fs::read_dir(&root).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    assert_eq!(left.into_iter().collect::<Vec<_>>(), ["three-ways-2", "three-ways-3", "three-ways-folders-4"], "one runs, one is just made, one is of a test");
    drop((lock, theirs));
    fs::remove_dir_all(&root).unwrap();
}

/// No more run at once than `AT_ONCE`, or `COBALTITE_TEST_JOBS`, or there are processors; and what a worker starts sees one processor.
#[test]
fn a_worker_has_one_processor() {
    let all = processors();
    let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let cases: Vec<usize> = (0..all.len() * 3).collect();
    let seen = each(&cases, || (), |_, _| {
        most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
        let shown = Command::new("nproc").env_remove("OMP_NUM_THREADS").output().unwrap().stdout;
        now.fetch_sub(1, Ordering::SeqCst);
        String::from_utf8(shown).unwrap().trim().to_string()
    });
    assert!(seen.iter().all(|n| n == "1"), "{seen:?}");
    let limit = std::env::var("COBALTITE_TEST_JOBS").ok().and_then(|j| j.parse().ok()).filter(|j| *j > 0).unwrap_or(AT_ONCE);
    assert!(most.into_inner() <= all.len().min(limit));
    assert_eq!(processors(), all, "the thread of the test itself is not kept");
}

/// No two vertices of a graph have one id (docs/ai/graph-export/README.md, Ids): the programs of the case tables, each a project of its own. All cases of
/// CALL, whose names can be those of programs which are missing, and a part of the others; all of them with `COBALTITE_GOLDEN=full`.
#[test]
fn ids_of_the_graphs_of_the_case_tables() {
    let is_full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let work = std::env::temp_dir().join(format!("cobaltite-graph-ids-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let mut cases = selection::table_cases(&root(), &Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap().join("tests"));
    cases.retain(|c| is_full || c.place.contains("/call_cases.txt::") || is_in_part(&c.place));
    let numbered: Vec<_> = cases.iter().enumerate().collect();
    let wrong: Vec<String> = each(&numbered, || (), |_, (n, case)| {
        let (project, out) = (work.join(format!("{n}/p")), work.join(format!("{n}/out")));
        fs::create_dir_all(project.join("src")).unwrap();
        let dialect = case.dialect.split(['+', ',']).next().unwrap();
        // A project writes a dialect in small letters, but with a version as it is.
        let dialect = if dialect.contains(':') { dialect.to_string() } else { dialect.to_lowercase() };
        fs::write(project.join("cobaltite.toml"), format!("[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n")).unwrap();
        let mut files = case.source.split("*>file ");
        fs::write(project.join("src/m.cbl"), files.next().unwrap()).unwrap();
        for (name, text) in files.map(|f| f.split_once('\n').unwrap()) {
            let path = project.join("src").join(name.trim());
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, text).unwrap();
        }
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--compress", "none", "--project"]).arg(&project).arg("-o").arg(&out).output().unwrap();
        let graph = fs::read_to_string(out.join("graph.ndjson"));
        let _ = fs::remove_dir_all(work.join(n.to_string()));
        let Ok(graph) = graph else { return Some(format!("{}: no graph: {}", case.place, String::from_utf8_lossy(&made.stderr))) };
        let mut ids = BTreeSet::new();
        let vertices = graph.lines().map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()).filter(|v| v["type"] == "node");
        let twice: Vec<String> = vertices.map(|v| v["id"].as_str().unwrap().to_string()).filter(|id| !ids.insert(id.clone())).collect();
        (!twice.is_empty()).then(|| format!("{}: two vertices have the id {}", case.place, twice.join(", ")))
    })
    .into_iter()
    .flatten()
    .collect();
    let _ = fs::remove_dir_all(&work);
    eprintln!("ids of the graphs of {} programs", cases.len());
    assert!(cases.len() > 600 && wrong.is_empty(), "{} of {} programs:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

/// Two programs which call each other have no class with `main`: the note of `cobaltite java` is taken as a refusal of Java, for
/// `not_yet.tsv`, and nothing is wrong besides.
#[test]
fn a_class_which_cannot_start_is_not_yet() {
    if let Err(why) = native::options() {
        return eprintln!("Skipped: {why}.");
    }
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("no-main-{}", std::process::id()));
    let kit = Kit::new(&work);
    let mut server = compiler::Server::start(&work.join("runtime"), 0, false);
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. a RECURSIVE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION.\n    ADD 1 TO K.\n    IF K < 2 CALL 'b'.\n    DISPLAY 'A ' K.\n    GOBACK.\nEND PROGRAM a.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. b RECURSIVE.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION.\n    CALL 'a'.\n    GOBACK.\nEND PROGRAM b.\n";
    let case = Case { id: "a".into(), sources: vec![source.into()], dialect: "MF".into(), is_only_read: false, is_only_run: false, is_only_ids: false, rules: None, is_only_covered: false };
    let outcome = kit.commands(&mut server, &case, 0);
    assert_eq!((outcome.differs, outcome.silent), (Vec::new(), vec!["java".to_string()]), "{}", outcome.shown);
    assert!(matches!(outcome.refused.as_slice(), [(way, why)] if way == "java" && why.contains("no class has a main and none can start a run")), "{:?}", outcome.refused);
    drop(server);
    let _ = fs::remove_dir_all(&work);
}
