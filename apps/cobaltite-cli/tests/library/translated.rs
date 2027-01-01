//! The programs of the cases in Java, for tests which run each case in each way.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use super::{cobaltite, shown, Case};

fn javac(folder: &Path, runtime: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = runtime {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

fn java_files(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect()
}

/// The classes of the runtime, which are the same for all programs: compiled once, with the first case.
pub fn runtime(work: &Path, case: &Case) -> PathBuf {
    let runtime = work.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    fs::write(runtime.join("m.cbl"), &case.source).unwrap();
    let made = cobaltite("java", case, &runtime).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let made = javac(&runtime, None, &java_files(&runtime));
    assert!(made.status.success(), "{}", shown(&made));
    fs::remove_file(runtime.join("M.class")).unwrap();
    runtime
}

/// What the translation of a case said, if it was refused: `Err`; else its run, whose first program is M.
pub fn translated(case: &Case, here: &Path, runtime: &Path) -> Result<Output, Output> {
    let made = cobaltite("java", case, here).args(["-o", "java"]).output().unwrap();
    if !made.status.success() {
        return Err(made);
    }
    let own = here.join("java");
    let files: Vec<String> = java_files(&own).into_iter().filter(|n| !runtime.join(n).with_extension("class").exists()).collect();
    let made = javac(&own, Some(runtime), &files);
    assert!(made.status.success(), "{}: javac: {}", case.title, shown(&made));
    let classes = std::env::join_paths([own.as_path(), runtime]).unwrap();
    let mut java = Command::new("java");
    java.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(here).stdin(Stdio::null());
    let ran = java.env("COBALTITE_INPUT", here.join("in.toml")).output().unwrap();
    let _ = fs::remove_dir_all(&own);
    Ok(ran)
}
