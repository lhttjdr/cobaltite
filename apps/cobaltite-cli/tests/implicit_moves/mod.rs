//! An implicit MOVE of a file statement beside the written one: what `into_moves.rs` and `from_moves.rs` have in common. A program runs in each way, and
//! gives the bytes of its file `out`, or what it told.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::{native, parallel};

/// The dialect and the directives of a program. With `db` in its name it is in Shift_JIS.
pub struct Way {
    pub name: &'static str,
    pub dialect: &'static str,
    pub directives: &'static str,
}

/// What a way told, without the places in the program, and without what INTO and FROM say behind the words of MOVE.
pub fn told(o: &Output) -> BTreeSet<String> {
    let all = format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let is_told = |l: &&str| !l.trim().is_empty() && !l.contains("may depend on rules") && !l.contains(": note:");
    all.lines()
        .filter(is_told)
        .map(|l| {
            let l = [": READ INTO moves ", ": WRITE FROM moves ", ": REWRITE FROM moves ", ": RELEASE FROM moves "].iter().fold(l, |l, words| l.split(words).next().unwrap());
            // The path, the line and the column.
            let mut rest = l;
            if let Some((_, behind)) = l.split_once("m.cbl:") {
                rest = behind.trim_start_matches(|c: char| c.is_ascii_digit() || c == ':').trim_start();
            }
            rest.to_string()
        })
        .collect()
}

pub const TRANSLATED: &str = "translated";

#[derive(PartialEq, Debug)]
pub enum Result {
    /// Not executed, or not to its end.
    Ended(BTreeSet<String>),
    Bytes(Vec<u8>),
}

pub fn of(o: &Output, folder: &Path) -> Result {
    match o.status.success() && String::from_utf8_lossy(&o.stdout).contains("done") {
        true => Result::Bytes(fs::read(folder.join("out")).unwrap()),
        false => Result::Ended(told(o)),
    }
}

pub fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The runtime of Java, which is the same for all programs: compiled once.
pub struct Runtime(PathBuf);

impl Runtime {
    /// `source`: a program for IBM which has files, numbers of each kind and edited items.
    pub fn made(folder: PathBuf, source: &str) -> Runtime {
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("m.cbl"), source).unwrap();
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["java", "--format", "FREE", "--dialect", "IBM", "-o", ".", "m.cbl"]).current_dir(&folder).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let runtime = Runtime(folder);
        let sources: Vec<String> = names(&runtime.0).into_iter().filter(|n| is_of_runtime(n)).collect();
        javac(&runtime.0, None, &sources);
        runtime
    }

    fn has(&self, name: &str) -> bool {
        is_of_runtime(name) && self.0.join(name).exists()
    }
}

pub fn is_of_runtime(name: &str) -> bool {
    ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| name.starts_with(r))
}

/// The files of Java in a folder.
pub fn names(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect()
}

pub fn javac(folder: &Path, classes: Option<&Path>, sources: &[String]) {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = classes {
        c.arg("-cp").arg(classes);
    }
    let made = c.args(sources).current_dir(folder).output().unwrap();
    assert!(made.status.success(), "{}: {}", folder.display(), shown(&made));
}

/// Runs the program one way in a folder of its own. `rules`: UNIX for Micro Focus.
pub fn result(way: &str, setting: &Way, source: &str, folder: &Path, rules: Option<&Path>, runtime: &Runtime) -> Result {
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join("m.cbl"), source).unwrap();
    let cobaltite = |command: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(["--format", "FREE", "--dialect", setting.dialect]).current_dir(folder).stdin(Stdio::null());
        if setting.dialect == "MF" && setting.name.contains("db") {
            c.args(["--encoding", "Shift_JIS"]);
        }
        if let Some(rules) = rules.filter(|_| setting.dialect == "MF") {
            c.arg("--rules").arg(rules);
        }
        if !setting.directives.is_empty() {
            c.args(["--directives", setting.directives]);
        }
        c
    };
    match way {
        "run" => of(&cobaltite("run").arg("m.cbl").output().unwrap(), folder),
        "compiled" => {
            let made = cobaltite("compile").args(native::options().unwrap()).args(["-o", "program", "m.cbl"]).output().unwrap();
            match made.status.success() {
                true => of(&Command::new(folder.join("program")).current_dir(folder).stdin(Stdio::null()).output().unwrap(), folder),
                false => Result::Ended(told(&made)),
            }
        }
        _ => {
            let made = cobaltite("java").args(["-o", ".", "m.cbl"]).output().unwrap();
            if way == "translated" {
                let mut all = told(&made);
                all.insert(if made.status.success() { TRANSLATED.to_string() } else { "refused".to_string() });
                return Result::Ended(all);
            }
            if !made.status.success() {
                return Result::Ended(told(&made));
            }
            let sources: Vec<String> = names(folder).into_iter().filter(|n| !runtime.has(n)).collect();
            javac(folder, Some(&runtime.0), &sources);
            let classes = std::env::join_paths([folder, &runtime.0]).unwrap();
            of(&Command::new("java").args(["-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(folder).stdin(Stdio::null()).output().unwrap(), folder)
        }
    }
}

/// Many pairs of a program with an implicit MOVE and one with the written MOVE.
pub struct Crossing {
    work: PathBuf,
    rules: PathBuf,
    runtime: Runtime,
}

impl Crossing {
    /// `source`: as for [`Runtime::made`].
    pub fn new(name: &str, source: &str) -> Crossing {
        let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work).unwrap();
        let rules = work.join("unix.toml");
        fs::write(&rules, "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
        if let Err(why) = native::options() {
            eprintln!("Skipped: compiled programs: {why}.");
        }
        let runtime = Runtime::made(work.join("runtime"), source);
        Crossing { work, rules, runtime }
    }

    pub fn end(self) {
        fs::remove_dir_all(&self.work).unwrap();
    }

    /// What differs. `program`: the program with these pairs, with the implicit MOVE of `phrase` or with the written one; it writes 20 bytes to `out` for
    /// each pair, and shows `done` at its end.
    ///
    /// What runs with `run` goes into one program for compiled programs and one for Java, as each takes seconds to make. What Java refuses, both
    /// programs of a pair, stays out of that one.
    pub fn wrong<P: Copy + Debug + Send + Sync>(
        &self,
        setting: &Way,
        phrase: &str,
        pairs: &[P],
        program: impl Fn(&[P], bool) -> String + Sync,
        compiled: impl Fn(&P) -> bool + Sync,
    ) -> Vec<String> {
        let numbered: Vec<(usize, P)> = pairs.iter().copied().enumerate().collect();
        let (name, work, rules, runtime, is_compiled) = (setting.name, &self.work, &self.rules, &self.runtime, native::options().is_ok());
        let differs = |way: &str, pair: &P, a: &Result, b: &Result| format!("{name} {way}: {pair:?}\n{phrase}: {a:?}\nMOVE: {b:?}");
        let first = parallel::each(&numbered, || (), |_, (i, pair)| {
            // A folder is there only while its result is made: with the runtime of Java they are 4 MB each. `differs` has all that is told.
            let both = |way: &str| {
                [true, false].map(|is_phrase| {
                    let folder = work.join(name).join(format!("{i}-{is_phrase}"));
                    let done = result(way, setting, &program(&[*pair], is_phrase), &folder, Some(rules), runtime);
                    fs::remove_dir_all(&folder).unwrap();
                    done
                })
            };
            let [a, b] = both("run");
            if a != b {
                return (Some(differs("run", pair, &a, &b)), false, false, false);
            }
            // The words with which Java does not translate it. Where the run ends early, each way is one program.
            let [x, y] = both("translated");
            if x != y {
                return (Some(differs("java", pair, &x, &y)), false, false, false);
            }
            let is_translated = matches!(&x, Result::Ended(told) if told.contains(TRANSLATED));
            let is_compiled = is_compiled && compiled(pair);
            if let Result::Ended(_) = a {
                for way in [("compiled", is_compiled), ("java", is_translated)].into_iter().filter(|w| w.1).map(|w| w.0) {
                    let [x, y] = both(way);
                    if x != y {
                        return (Some(differs(way, pair, &x, &y)), false, false, false);
                    }
                }
                return (None, false, false, false);
            }
            (None, true, is_translated, is_compiled)
        });
        let count = first.iter().filter(|f| f.1).count();
        assert!(count > 0, "{name}: no program runs");
        eprintln!("{name}: {} pairs, {count} run, {} in Java", first.len(), first.iter().filter(|f| f.2).count());
        let runs = |in_java: bool| {
            numbered
                .iter()
                .zip(&first)
                .filter(|(_, f)| f.1 && if in_java { f.2 } else { f.3 })
                .map(|((_, p), _)| *p)
                .collect::<Vec<_>>()
        };
        let mut wrong: Vec<String> = first.iter().filter_map(|f| f.0.clone()).collect();
        let ways: Vec<(&str, Vec<P>)> = [("compiled", runs(false)), ("java", runs(true))].into_iter().filter(|(w, all)| (*w == "java" || is_compiled) && !all.is_empty()).collect();
        // A method of Java has 64 KB at most.
        let parts: Vec<(&str, usize, Vec<P>)> = ways.iter().flat_map(|(w, all)| all.chunks(60).enumerate().map(move |(n, c)| (*w, n, c.to_vec()))).collect();
        wrong.extend(parallel::each(&parts, || (), |_, (way, n, all)| {
            let of = |way: &str, is_phrase: bool| {
                let folder = work.join(name).join(format!("{way}-{n}-{is_phrase}"));
                let done = result(way, setting, &program(all, is_phrase), &folder, Some(rules), runtime);
                fs::remove_dir_all(&folder).unwrap();
                done
            };
            // Both ways make this in folders of their own.
            let expected = result("run", setting, &program(all, false), &work.join(name).join(format!("{way}-{n}-expected")), Some(rules), runtime);
            [true, false].into_iter().find_map(|is_phrase| {
                let is = of(way, is_phrase);
                if is == expected {
                    return None;
                }
                let (Result::Bytes(a), Result::Bytes(b)) = (&is, &expected) else { return Some(format!("{name} {way} {n} {phrase} {is_phrase}: {is:?}")) };
                let pair = a.chunks(20).zip(b.chunks(20)).position(|(a, b)| a != b).unwrap_or(0);
                Some(format!("{name} {way} {phrase} {is_phrase}: {:?}\nis {:?}\nrun, MOVE {:?}", all[pair], a.chunks(20).nth(pair), b.chunks(20).nth(pair)))
            })
        }).into_iter().flatten());
        wrong
    }
}
