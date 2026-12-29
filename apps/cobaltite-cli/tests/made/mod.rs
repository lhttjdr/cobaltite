//! A program of the tests of the library routines for files, run with `run`, compiled and in Java, each time in a folder of its own.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::library::shown;
use crate::native;

pub const MF: [&str; 4] = ["--format", "FREE", "--dialect", "MF"];

/// A program made ready for each way.
pub struct Made {
    folder: PathBuf,
    pub ways: Vec<(&'static str, PathBuf)>,
    options: Vec<String>,
}

impl Made {
    pub fn new(folder: &Path, source: &[u8], options: &[&str]) -> Made {
        fs::create_dir_all(folder).unwrap();
        let cobol = folder.join("m.cbl");
        fs::write(&cobol, source).unwrap();
        let options: Vec<String> = MF.iter().chain(options).map(|o| o.to_string()).collect();
        let cobaltite = |command: &str| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.arg(command).args(&options).arg(&cobol).env_remove("COBALTITE_INPUT");
            c
        };
        let mut ways = vec![("run", cobol.clone())];
        match native::options() {
            Ok(native) => {
                let made = cobaltite("compile").args(native).arg("-o").arg(folder.join("program")).output().unwrap();
                assert!(made.status.success(), "{}", shown(&made));
                ways.push(("compiled", folder.join("program")));
            }
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        }
        let java = folder.join("java");
        let made = cobaltite("java").arg("-o").arg(&java).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let sources = fs::read_dir(&java).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java"));
        let made = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&java).args(sources).output().expect("javac has to be on the PATH");
        assert!(made.status.success(), "{}", shown(&made));
        ways.push(("java", java));
        Made { folder: folder.to_path_buf(), ways, options }
    }

    /// Runs it in each way in a folder of its own, which `before` fills, with these variables; `after` looks at what it did.
    pub fn each(&self, variables: &[(&str, &str)], before: &dyn Fn(&Path), after: &dyn Fn(&str, &Path, &Output)) {
        for (way, program) in &self.ways {
            let here = self.folder.join(format!("in-{way}"));
            let _ = fs::remove_dir_all(&here);
            fs::create_dir_all(&here).unwrap();
            before(&here);
            let mut c = match *way {
                "run" => {
                    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
                    c.arg("run").args(&self.options).arg(program);
                    c
                }
                "compiled" => Command::new(program),
                _ => {
                    let mut c = Command::new("java");
                    c.args(["-XX:-UsePerfData", "-XX:TieredStopAtLevel=1", "-cp"]).arg(program).arg("M");
                    c
                }
            };
            c.current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").envs(variables.iter().copied());
            after(way, &here, &c.output().unwrap());
        }
    }
}

/// The program ended well and displayed this.
pub fn is(way: &str, out: &Output, expected: &str) {
    assert!(out.status.success(), "{way}: {}", shown(out));
    assert_eq!(String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"), expected, "{way}: {}", shown(out));
}

/// What is in a folder.
pub fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    names.sort();
    names
}
