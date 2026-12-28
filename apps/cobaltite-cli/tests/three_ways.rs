//! Each COBOL program of the repository runs in the three ways, `cobaltite run`, compiled and Java, and all that can be seen is
//! compared: the output, the messages, the exit status and the files. No expected result is needed, so the programs are taken from the
//! tests of all crates without being registered (`three_ways/corpus.rs`, and the `.cbl` files in the folders of tests), and a new test
//! brings its programs along.
//!
//! - `three_ways/not_yet.tsv` has the refusals of compiled programs and Java for what `run` does: the way, a part of the
//!   message, and why. One which fits no line is an error, and so is a line which no program needs.
//! - `three_ways/messages.tsv` has the messages which are not the same where all else is: the way, a part of that of `run`, a part of that
//!   of the way, and why. The same holds for it.
//! - `three_ways/differences.tsv` has the programs which do not do the same, each with the cause. The same holds for it.
//!
//! By default a small part of the programs runs, chosen by their hashes. `COBALTITE_GOLDEN=full` runs all of them:
//!
//!     COBALTITE_GOLDEN=full cargo test -p cobaltite-cli --test three_ways -- --nocapture
//!
//! 16 programs run at once, all ways counted together; `COBALTITE_TEST_JOBS` sets another number, up to that of the processors.
//!
//! `COBALTITE_THREE_WAYS=<text>,…` runs those whose id, `<file>::<test>#<hash>`, or source has one of the texts, with the real commands. What differs is left in
//! `target/tmp/three-ways-<process>/found.txt`, and `refused.tsv` there tells which refusals keep how many programs.
#![cfg(target_os = "linux")]

#[path = "../../../crates/cobaltite-java/tests/common/compiler.rs"]
#[allow(dead_code, reason = "Its pool is for tests without workers.")]
mod compiler;
#[path = "three_ways/corpus.rs"]
mod corpus;
#[path = "three_ways/generated.rs"]
mod generated;
mod native;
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

use ways::{Case, Kit, Outcome};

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

/// The programs of all tests, each once for each dialect.
fn cases() -> Vec<Case> {
    use sha2::Digest;
    let root = root();
    let in_folder = |f: PathBuf| fs::read_dir(f).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let crates = ["crates", "apps"].iter().flat_map(|top| in_folder(root.join(top)));
    let folders: Vec<PathBuf> = crates.map(|c| c.join("tests")).collect();
    let mut files: Vec<PathBuf> = folders.iter().flat_map(|c| in_folder(c.clone())).filter(|f| f.extension().is_some_and(|e| e == "rs")).collect();
    files.sort();
    let mut programs: Vec<corpus::Found> = each(&files, || (), |_, f| corpus::of_file(&root, f)).into_iter().flatten().collect();
    let mut alone = Vec::new();
    folders.iter().for_each(|f| in_files(f, &mut alone));
    alone.sort();
    programs.extend(alone.into_iter().map(|(path, source, dialect)| corpus::Found { place: path.strip_prefix(&root).unwrap().display().to_string(), sources: vec![source], dialects: BTreeSet::from([dialect]) }));
    let mut seen = BTreeSet::new();
    let mut all = Vec::new();
    for found in programs {
        // Tests which name no dialect take the default.
        let dialects = if found.dialects.is_empty() { BTreeSet::from(["IBM".to_string()]) } else { found.dialects };
        for dialect in dialects {
            let hash = sha2::Sha256::digest(format!("{dialect}\n{}", found.sources.join("\n=\n")));
            let hash: String = hash.iter().take(4).map(|b| format!("{b:02x}")).collect();
            if seen.insert(hash.clone()) {
                all.push(Case { id: format!("{}#{hash}", found.place), sources: found.sources.clone(), dialect, is_only_read: false });
            }
        }
    }
    all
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

/// How many programs run at once, in all ways together, unless `COBALTITE_TEST_JOBS` has another number.
const AT_ONCE: usize = 16;

/// What `work` gives for each, in their order. Each thread waits for one program at a time, whichever way it runs, and shares a processor
/// with all it starts: so no more programs run at once than there are threads, and never more than there are processors.
fn each<C: Sync, S, R: Send>(cases: &[C], start: impl Fn() -> S + Sync, work: impl Fn(&mut S, &C) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let all: Vec<Mutex<Option<R>>> = cases.iter().map(|_| Mutex::new(None)).collect();
    let mut processors = processors();
    let jobs = std::env::var("COBALTITE_TEST_JOBS").ok().and_then(|j| j.parse().ok()).filter(|j| *j > 0).unwrap_or(AT_ONCE);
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
}

impl Worker {
    fn start(work: &Path) -> Worker {
        let options = native::options().unwrap();
        let after = |name: &str| options[options.iter().position(|o| o == name).unwrap() + 1].clone();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["three_ways_worker", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
            .env("THREE_WAYS_WORK", work)
            .env("THREE_WAYS_NATIVE", format!("{}\n{}", after("--clang"), after("--native-lib")))
            .env("LC_ALL", "C.UTF-8")
            .env_remove("ORACLE_HOME")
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
        Worker { input: child.stdin.take().unwrap(), child, answers }
    }

    /// None if the worker did not come to an answer: it is replaced.
    fn ask(&mut self, work: &Path, number: usize, case: &Case) -> Option<Outcome> {
        let asked = self.input.write_all(ways::ask(work, number, case).as_bytes()).and_then(|()| self.input.flush());
        let answer = asked.ok().and_then(|()| self.answers.recv_timeout(Duration::from_secs(180)).ok());
        let answer = answer.and_then(|a| a.strip_prefix(&format!("{number} ")).map(|a| Outcome::of_json(&serde_json::from_str(a).unwrap())));
        if answer.is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
            *self = Worker::start(work);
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
fn table(text: &str, columns: usize) -> Vec<Vec<&str>> {
    let lines = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| l.split('\t').collect::<Vec<_>>()).inspect(|l| assert_eq!(l.len(), columns, "{l:?}")).collect()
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
    let first = each(&numbered, || Worker::start(&kit.work), |worker, (n, case)| worker.ask(&kit.work, base + n, case));
    let of_workers: String = cases.iter().zip(&first).filter_map(|(c, o)| Some((c, o.as_ref()?))).filter(|(_, o)| !o.differs.is_empty()).map(|(c, o)| told(c, o)).collect();
    fs::write(kit.work.join(format!("workers-{base}.txt")), of_workers).unwrap();
    let again: Vec<(usize, &Case)> = numbered.into_iter().filter(|(n, c)| !c.is_only_read && first[*n].as_ref().is_none_or(|o| o.left_out.is_none() && (always(*n, c) || !o.differs.is_empty() && !has_known_messages(o, messages)))).collect();
    let servers = AtomicUsize::new(base);
    let server = || compiler::Server::start(&kit.work.join("runtime"), servers.fetch_add(1, Ordering::Relaxed), false);
    let second = each(&again, server, |server, (n, case)| kit.commands(server, case, base + n));
    let no_answer: Vec<bool> = first.iter().map(Option::is_none).collect();
    let mut outcomes: Vec<Outcome> = first.into_iter().map(Option::unwrap_or_default).collect();
    for ((n, _), real) in again.iter().zip(second) {
        // The messages of a refusal are those of the worker, if it came to an answer.
        let o = &mut outcomes[*n];
        let refused = if no_answer[*n] { real.refused.clone() } else { std::mem::take(&mut o.refused) };
        *o = Outcome { refused, is_at_the_end: o.is_at_the_end, ..real };
    }
    outcomes
}

/// The line of `messages.tsv` for messages which differ.
fn known_message(m: &[String; 3], messages: &[Vec<&str>]) -> Option<usize> {
    let (ours, theirs) = (without_position(&m[1]), without_position(&m[2]));
    messages.iter().position(|l| {
        l[0] == m[0]
            && match l[1] {
                "(position)" => ours == theirs,
                "(code)" => ours.strip_prefix(theirs).is_some_and(|rest| rest.starts_with(" (U") && rest.ends_with(')')),
                part => m[1].contains(part) && m[2].contains(l[2]),
            }
    })
}

/// A message without the `<file>:<line>:<column>: ` before it.
fn without_position(message: &str) -> &str {
    message.split_once(": ").filter(|(place, _)| place.rsplitn(3, ':').take(2).all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))).map_or(message, |(_, text)| text)
}

/// Whether nothing but messages differs, and `messages.tsv` has them.
fn has_known_messages(o: &Outcome, messages: &[Vec<&str>]) -> bool {
    o.differs.iter().all(|d| d.ends_with(" errors")) && o.messages.iter().all(|m| known_message(m, messages).is_some())
}

/// The generated programs: which ways take each snippet, then those which the same ways take together, then each alone of a
/// source which shows a difference or stops before its end.
fn generated(kit: &Kit, messages: &[Vec<&str>], is_taken: impl Fn(&str) -> bool) -> (Vec<Case>, Vec<Outcome>) {
    let id = |s: &generated::Snippet| format!("generated::{}", s.name);
    let snippets: Vec<generated::Snippet> = generated::snippets().into_iter().filter(|s| is_taken(&id(s))).collect();
    let case = |all: &[&generated::Snippet], id: String, is_only_read| Case { id, sources: vec![generated::together(all)], dialect: all[0].dialect.clone(), is_only_read };
    let read: Vec<Case> = snippets.iter().map(|s| case(&[s], id(s), true)).collect();
    let mut outcomes = compared(kit, &read, messages, |_, _| false);
    let mut alike: BTreeMap<(String, Vec<&str>), Vec<usize>> = BTreeMap::new();
    for (i, o) in outcomes.iter().enumerate().filter(|(_, o)| !o.not_run && o.left_out.is_none()) {
        let mut ways: Vec<&str> = o.refused.iter().map(|r| r.0.as_str()).collect();
        ways.dedup();
        if ways.len() < 2 {
            alike.entry((snippets[i].dialect.clone(), ways)).or_default().push(i);
        }
    }
    let groups: Vec<Vec<usize>> = alike.into_values().flat_map(|all| all.chunks(20).map(<[usize]>::to_vec).collect::<Vec<_>>()).collect();
    let of_group = |(n, g): (usize, &Vec<usize>)| case(&g.iter().map(|i| &snippets[*i]).collect::<Vec<_>>(), format!("generated::group {n}"), false);
    let together: Vec<Case> = groups.iter().enumerate().map(of_group).collect();
    let made = each(&together.iter().enumerate().collect::<Vec<_>>(), || Worker::start(&kit.work), |worker, (n, case)| worker.ask(&kit.work, 1_000_000 + n, case));
    // Taken by Java alone.
    let mut alone: Vec<usize> = (0..snippets.len()).filter(|i| !outcomes[*i].differs.is_empty()).collect();
    alone.extend(groups.iter().zip(made).filter(|(_, o)| o.as_ref().is_none_or(|o| !o.differs.is_empty() || !o.is_at_the_end)).flat_map(|(g, _)| g.iter().copied()));
    let cases: Vec<Case> = snippets.iter().map(|s| case(&[s], id(s), false)).collect();
    let these: Vec<Case> = alone.iter().map(|i| cases[*i].clone()).collect();
    println!("{} generated: {} sources of 20 of them, {} run alone", snippets.len(), groups.len(), these.len());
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

/// The outcomes against the tables. With `is_full`, all programs were run, and a line which none needs is wrong too.
fn judged<'a>(tables: &Tables, cases: &'a [Case], outcomes: &'a [Outcome], is_full: bool) -> Judged<'a> {
    let (mut wrong, mut found) = (Vec::new(), String::new());
    let mut refused: BTreeMap<(&str, &str), (usize, &str)> = BTreeMap::new();
    let mut needed = vec![false; tables.not_yet.len()];
    let mut known = vec![false; tables.differences.len()];
    let mut worded = vec![false; tables.messages.len()];
    let mut unknown: BTreeMap<String, (usize, &str)> = BTreeMap::new();
    for (case, o) in cases.iter().zip(outcomes) {
        if o.left_out.is_some() {
            // Whether it still differs is not known.
            tables.differences.iter().zip(&mut known).filter(|(l, _)| is_of(l, &case.id)).for_each(|(_, k)| *k = true);
        }
        for (way, why) in &o.refused {
            refused.entry((way, why)).or_insert((0, &case.id)).0 += 1;
            tables.not_yet.iter().zip(&mut needed).filter(|(l, _)| l[0] == way && why.contains(l[1])).for_each(|(_, n)| *n = true);
        }
        for d in &o.differs {
            let mut is_known = false;
            tables.differences.iter().zip(&mut known).filter(|(l, _)| is_of(l, &case.id) && d.starts_with(l[0])).for_each(|(_, k)| {
                *k = true;
                is_known = true;
            });
            if is_known {
                continue;
            }
            if let Some(way) = d.strip_suffix(" errors") {
                let of_way = || o.messages.iter().filter(|m| m[0] == way);
                of_way().filter_map(|m| known_message(m, &tables.messages)).for_each(|l| worded[l] = true);
                of_way().filter(|m| known_message(m, &tables.messages).is_none()).for_each(|m| unknown.entry(format!("{}: {} ==> {}", m[0], m[1], m[2])).or_insert((0, &case.id)).0 += 1);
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
    if is_full {
        wrong.extend(tables.not_yet.iter().zip(needed).filter(|(_, n)| !n).map(|(l, _)| format!("not_yet.tsv: no program needs the line any more: {}", l.join("\t"))));
        wrong.extend(tables.messages.iter().zip(worded).filter(|(_, n)| !n).map(|(l, _)| format!("messages.tsv: no program needs the line any more: {}", l.join("\t"))));
        wrong.extend(tables.differences.iter().zip(known).filter(|(l, k)| !k && !l[2].starts_with("sometimes: ")).map(|(l, _)| format!("differences.tsv: it does the same now: {}", l.join("\t"))));
    }
    Judged { wrong, found, refused }
}

#[test]
fn three_ways() {
    if let Err(why) = native::options() {
        return eprintln!("Skipped: {why}.");
    }
    let start = Instant::now();
    let is_full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let only = std::env::var("COBALTITE_THREE_WAYS").ok();
    let not_yet = table(include_str!("three_ways/not_yet.tsv"), 3);
    let messages = table(include_str!("three_ways/messages.tsv"), 4);
    let differences = table(include_str!("three_ways/differences.tsv"), 3);
    let is_taken = |id: &str| match &only {
        Some(texts) => texts.split(',').any(|t| id.contains(t)),
        None => is_full || is_in_part(id),
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("three-ways-{}", std::process::id()));
    let kit = Kit::new(&work);
    let mut cases = cases();
    let of_all = cases.len();
    let missing: Vec<&str> = differences.iter().filter(|d| !d[1].starts_with("generated::") && !cases.iter().any(|c| is_of(d, &c.id))).map(|d| d[1]).collect();
    let missing: Vec<String> = missing.iter().map(|d| format!("differences.tsv: the program is in no test any more: {d}")).collect();
    cases.retain(|c| is_taken(&c.id) || only.as_ref().is_some_and(|texts| texts.split(',').any(|t| c.sources.iter().any(|s| s.contains(t)))));
    let part = cases.len() / 32 + 1;
    let mut outcomes = compared(&kit, &cases, &messages, |n, c| only.is_some() || n % part == 0 || differences.iter().any(|d| is_of(d, &c.id)));
    println!("{} of {of_all} programs of the tests: {:?}", cases.len(), start.elapsed());
    let (more, of_more) = generated(&kit, &messages, is_taken);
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
    println!("{} programs: {} not run, {} compiled, {} in Java, {} differ. {:?}", cases.len(), count(&|o| o.not_run), in_way("compiled"), in_way("java"), count(&|o| !o.differs.is_empty()), start.elapsed());
    let mut left_out = BTreeMap::new();
    outcomes.iter().filter_map(|o| o.left_out.as_ref()).for_each(|why| *left_out.entry(why).or_insert(0) += 1);
    left_out.iter().for_each(|(why, n)| println!("left out: {n}, {why}"));
    assert!(wrong.is_empty(), "{} are wrong, see {}:\n{}", wrong.len(), work.join("found.txt").display(), wrong.join("\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The outcomes which are wrong, and those which a line of a table allows.
#[test]
fn differences_need_a_line() {
    let case = |id: &str| Case { id: id.into(), sources: vec!["x".into()], dialect: "MF".into(), is_only_read: false };
    let not_yet = vec![vec!["java", "USAGE BIT", "bits"]];
    let messages = vec![vec!["java", "(position)", "(position)", "none"], vec!["java", "(code)", "(code)", "none"], vec!["java", " is too small for ", "no room for ", "names"]];
    let judge = |differences: Vec<Vec<&'static str>>, id: &str, outcome: Outcome, is_full: bool| {
        judged(&Tables { not_yet: not_yet.clone(), messages: messages.clone(), differences }, &[case(id)], &[outcome], is_full).wrong
    };
    let differs = |what: &str| Outcome { differs: vec![what.into()], ..Default::default() };
    let told = |ours: &str, theirs: &str| Outcome { differs: vec!["java errors".into()], messages: vec![["java".into(), ours.into(), theirs.into()]], ..Default::default() };
    let refused = |why: &str| Outcome { refused: vec![("java".into(), why.into())], ..Default::default() };
    for what in ["java status", "java out", "compiled files", "java takes what run refuses", "java not made"] {
        assert_eq!(judge(vec![], "a", differs(what), false), [format!("{what}\ta\tMF")]);
    }
    assert!(judge(vec![vec!["java", "a", "a defect"]], "a", differs("java status"), false).is_empty());
    assert_eq!(judge(vec![vec!["compiled", "a", "a defect"]], "a", differs("java status"), false).len(), 1, "of the other way");
    assert!(judge(vec![vec!["java", "generated::MF accept*", "a defect"]], "generated::MF accept x", differs("java out"), false).is_empty());
    assert!(judge(vec![], "a", told("p.cbl:1:2: C is too small for 7", "p.cbl:1:2: there is no room for 7"), false).is_empty());
    assert!(judge(vec![], "a", told("p.cbl:1:2: stopped", "stopped"), false).is_empty());
    assert!(judge(vec![], "a", told("p.cbl:1:2: stopped (UOO001 a.b)", "p.cbl:1:2: stopped"), false).is_empty());
    assert_eq!(judge(vec![], "a", told("p.cbl:1:2: stopped", "p.cbl:1:2: ended"), false).len(), 1);
    assert!(judge(vec![], "a", refused("not supported in Java: USAGE BIT"), false).is_empty());
    assert_eq!(judge(vec![], "a", refused("not supported in Java: SORT"), false).len(), 1);
    // In a run of all programs each line has to be needed.
    let unused = judge(vec![vec!["java", "a", "a defect"], vec!["java", "b", "sometimes: two processes"]], "a", Outcome::default(), true);
    let left_out = Outcome { left_out: Some("no end".into()), ..Default::default() };
    assert!(!judge(vec![vec!["java", "a", "a defect"]], "a", left_out, true).iter().any(|w| w.starts_with("differences.tsv")));
    assert_eq!(unused.iter().filter(|w| w.starts_with("not_yet.tsv")).count(), 1, "{unused:?}");
    assert_eq!(unused.iter().filter(|w| w.starts_with("messages.tsv")).count(), 3, "{unused:?}");
    assert_eq!(unused.iter().filter(|w| w.starts_with("differences.tsv")).collect::<Vec<_>>(), ["differences.tsv: it does the same now: java\ta\ta defect"]);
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
        fn not_a_test() { elsewhere::run(&program("DISPLAY 3."), "GC"); }
    "##;
    fs::write(root.join("a.rs"), text).unwrap();
    let found = corpus::of_file(&root, &root.join("a.rs"));
    let shown: Vec<String> = found.iter().map(|f| format!("{} {} {:?}", f.place, f.sources.iter().map(|s| s.lines().last().unwrap()).collect::<Vec<_>>().join(" + "), f.dialects)).collect();
    assert_eq!(shown, ["a.rs::one DISPLAY 1. {\"GC\"}", "a.rs::one DISPLAY 2. {\"GC\"}", "a.rs::two CALL 'S'. + PROGRAM-ID. S. {}"]);
    for (name, text) in [("a.cbl", "A"), ("a.args", "--dialect MF"), ("b.cbl", "B"), ("c.cbl", "C"), ("c.toml", ""), ("d.cbl", "D"), ("d.args", "--dialect MF --sql oracle")] {
        fs::write(root.join("programs").join(name), text).unwrap();
    }
    let mut files = Vec::new();
    in_files(&root, &mut files);
    assert_eq!(files.iter().map(|(_, source, dialect)| format!("{source} {dialect}")).collect::<Vec<_>>(), ["A MF", "B IBM"], "those with more files or options have tests of their own");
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
