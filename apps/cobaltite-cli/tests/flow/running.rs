//! The programs of `tests/compile` and `tests/flow/programs` with the options which stand beside them, for `flow_trace.rs` and
//! `reads.rs`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn words(programs: &str, name: &str, extension: &str) -> Vec<String> {
    let text = fs::read_to_string(Path::new(programs).join(format!("{name}.{extension}"))).unwrap_or_default();
    text.split_whitespace().map(|w| w.replace("{programs}", programs)).collect()
}

/// Runs a program as `tests/compile.rs` does, with the file which the environment variable names, and gives that file and
/// what the command wrote to the errors.
pub fn recorded(programs: &str, name: &str, work: &Path, variable: &str) -> (PathBuf, String) {
    let folder = work.join(name);
    fs::create_dir_all(&folder).unwrap();
    let at = |file: String| Some(Path::new(programs).join(file)).filter(|p| p.exists());
    let (debugging, arguments): (Vec<String>, Vec<String>) = words(programs, name, "execute").into_iter().partition(|w| w == "--debugging");
    let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    command.env_remove("ORACLE_HOME").arg("run");
    let mcs = words(programs, name, "mcs").first().and_then(|m| at(m.clone()));
    for (option, file) in [("--input", at(format!("{name}.toml"))), ("--mcs", mcs), ("--rules", at(format!("rules/{name}.toml")))] {
        if let Some(file) = file {
            command.arg(option).arg(file);
        }
    }
    let environment = fs::read_to_string(Path::new(programs).join(format!("{name}.env"))).unwrap_or_default();
    let environment = environment.lines().filter_map(|l| l.split_once('=')).map(|(n, v)| (n, v.replace('@', &folder.display().to_string()).replace("{programs}", programs)));
    let trace = work.join(format!("{name}.flow"));
    let input = fs::File::open(Path::new(programs).join(format!("{name}.in"))).map_or_else(|_| Stdio::null(), Stdio::from);
    let output = command
        .args(words(programs, name, "args"))
        .args(&debugging)
        .arg(Path::new(programs).join(format!("{name}.cbl")))
        .args(words(programs, name, "sources").iter().map(|s| Path::new(programs).join(s)))
        .arg("--")
        .args(&arguments)
        .envs(environment)
        .env(variable, &trace)
        .current_dir(&folder)
        .stdin(input)
        .output()
        .unwrap();
    (trace, String::from_utf8_lossy(&output.stderr).into_owned())
}
