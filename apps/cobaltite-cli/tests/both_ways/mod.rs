//! Programs of Micro Focus which run with `cobaltite run` and compiled, in a folder of their own: both have to do the same.

use super::native;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

pub fn cobaltite() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.env_remove("ORACLE_HOME");
    command
}

/// A folder of its own, which is there until the test succeeded.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new(name: &str) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{name}-{}", env!("CARGO_CRATE_NAME"), std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        // The end of a line is of the platform (BKFHFHORGSS005).
        std::fs::write(folder.join("unix.toml"), "format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\n").unwrap();
        Folder(folder)
    }

    /// From now on the programs run by the rules of this release, on UNIX: `--dialect MF` would take the last one.
    #[allow(dead_code, reason = "Not all tests need it.")]
    pub fn release(&self, syntax: &str) {
        std::fs::write(self.0.join("unix.toml"), format!("format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\nsyntax = \"{syntax}\"\n")).unwrap();
    }

    pub fn write(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.0.join(name), bytes).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// A program in fixed format with `$SET set`.
pub fn program(name: &str, set: &str, data: &str, procedure: &str) -> String {
    whole(set, &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}"))
}

pub fn whole(set: &str, text: &str) -> String {
    format!("      $SET {set}\n") + &text.lines().map(|l| format!("       {l}\n")).collect::<String>()
}

/// What a run gives: its output, its messages without the rules which are only assumed and the warnings of accepted points, which
/// compile tells and not the program, and its exit code.
pub type Ended = (String, String, Option<i32>);

pub fn ended(o: &Output) -> Ended {
    let errors = String::from_utf8_lossy(&o.stderr);
    let errors = errors.lines().filter(|l| !l.contains(": warning: ") && !l.starts_with("warning: ") && !l.starts_with("What the program does may depend on rules")).map(|l| format!("{l}\n")).collect();
    (String::from_utf8_lossy(&o.stdout).into_owned(), errors, o.status.code())
}

/// The programs, of which the first is started, in `folder`: with `run` and, where it can be, compiled. Both have to end alike.
#[track_caller]
pub fn both(folder: &Folder, programs: &[String], options: &[&str], env: &[(&str, &str)]) -> Ended {
    let mut first = None;
    each_way(folder, programs, options, env, |way, start| {
        let ended = start();
        assert_eq!(&ended, first.get_or_insert_with(|| ended.clone()), "{way}, and run");
    });
    first.unwrap()
}

/// Gives `check` the name of each way to run the programs, and what starts them so.
#[track_caller]
pub fn each_way(folder: &Folder, programs: &[String], options: &[&str], env: &[(&str, &str)], mut check: impl FnMut(&str, &dyn Fn() -> Ended)) {
    let sources: Vec<PathBuf> = (0..programs.len()).map(|i| folder.0.join(format!("p{i}.cbl"))).collect();
    for (path, text) in sources.iter().zip(programs) {
        std::fs::write(path, text).unwrap();
    }
    let output = |mut c: Command| {
        let mut child = c.envs(env.iter().copied()).current_dir(&folder.0).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        // A program which does not read it may have ended.
        let _ = child.stdin.take().unwrap().write_all(b"typed\n");
        ended(&child.wait_with_output().unwrap())
    };
    check("run", &|| {
        let mut c = cobaltite();
        c.args(["run", "--rules"]).arg(folder.0.join("unix.toml")).args(options).args(&sources);
        output(c)
    });
    match native::options() {
        Ok(native) => {
            let executable = compiled(folder, &sources, native, options);
            check("compiled", &|| output(Command::new(&executable)));
        }
        Err(why) => eprintln!("Skipped: {why}."),
    }
}

#[track_caller]
pub fn compiled(folder: &Folder, sources: &[PathBuf], native: &[String], options: &[&str]) -> PathBuf {
    let executable = folder.0.join("compiled");
    let o = cobaltite().arg("compile").args(native).arg("--rules").arg(folder.0.join("unix.toml")).args(options).args(sources).arg("-o").arg(&executable).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    executable
}

/// It ends well and shows `expected`.
#[track_caller]
pub fn shows(folder: &Folder, programs: &[String], options: &[&str], env: &[(&str, &str)], expected: &str) {
    assert_eq!(both(folder, programs, options, env), (expected.to_string(), String::new(), Some(0)));
}

/// `run` and `compile` refuse the programs with a message which has `why`: nothing is executed, and no program is made.
#[allow(dead_code, reason = "Not all tests need it.")]
#[track_caller]
pub fn refuses(folder: &Folder, programs: &[String], options: &[&str], why: &str) {
    let sources: Vec<PathBuf> = (0..programs.len()).map(|i| folder.0.join(format!("p{i}.cbl"))).collect();
    for (path, text) in sources.iter().zip(programs) {
        std::fs::write(path, text).unwrap();
    }
    let executable = folder.0.join("refused");
    let mut commands = vec![vec!["run".to_string()]];
    match native::options() {
        Ok(native) => commands.push([&["compile".to_string(), "-o".to_string(), executable.display().to_string()], native].concat()),
        Err(why) => eprintln!("Skipped: {why}."),
    }
    for command in commands {
        let o = cobaltite().args(&command).arg("--rules").arg(folder.0.join("unix.toml")).args(options).args(&sources).current_dir(&folder.0).stdin(Stdio::null()).output().unwrap();
        let (out, errors, code) = ended(&o);
        assert!(out.is_empty() && errors.contains(why) && code == Some(1) && !executable.exists(), "{}: {code:?} {out}{errors}", command[0]);
    }
}

/// It shows `expected` and then stops with a message which has `why`.
#[track_caller]
pub fn stops(folder: &Folder, programs: &[String], options: &[&str], expected: &str, why: &str) {
    let (out, errors, code) = both(folder, programs, options, &[]);
    assert_eq!(out, expected, "{errors}");
    assert!(errors.contains(why) && errors.lines().count() == 1 && code != Some(0), "{code:?} {errors}");
}
