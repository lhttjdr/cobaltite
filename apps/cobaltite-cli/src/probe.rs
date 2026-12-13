//! `probe`: finds the rules of a compiler which are not built in.

use std::path::Path;
use std::process::ExitCode;

use cobaltite_rules::probe;

use crate::Options;

pub fn cmd_probe(o: &Options) -> ExitCode {
    let fail = |path: &Path, e: &dyn std::fmt::Display, code: u8| {
        eprintln!("{}: {e}", path.display());
        ExitCode::from(code)
    };
    if o.args.is_empty() {
        let Some(folder) = &o.output else {
            eprintln!("Use -o <folder> for the programs, or give the files with what they displayed.");
            return ExitCode::from(2);
        };
        if let Err(e) = std::fs::create_dir_all(folder) {
            return fail(folder, &e, 3);
        }
        for (name, text) in probe::programs() {
            let path = folder.join(format!("{name}.cbl"));
            if let Err(e) = std::fs::write(&path, text) {
                return fail(&path, &e, 3);
            }
            eprintln!("{}", path.display());
        }
        return ExitCode::SUCCESS;
    }

    let mut displayed = String::new();
    for file in &o.args {
        match std::fs::read(file) {
            // Only the lines of the programs matter, and these are in ASCII.
            Ok(bytes) => displayed.push_str(&String::from_utf8_lossy(&bytes)),
            Err(e) => return fail(Path::new(file), &e, 3),
        }
        displayed.push('\n');
    }
    let target = o.output.as_deref();
    let name = target.and_then(|t| t.file_stem()).map_or("measured".into(), |n| n.to_string_lossy().into_owned());
    // Paths are relative to the file they are in.
    let elsewhere = target.and_then(|t| t.parent()).is_some_and(|p| !p.as_os_str().is_empty());
    let extends = o.extends.iter().map(|e| match std::path::absolute(e) {
        Ok(path) if elsewhere && e.ends_with(".toml") => path.display().to_string(),
        _ => e.clone(),
    });
    let text = match probe::rules(&displayed, &name, &o.rules, &extends.collect::<Vec<_>>()) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    match target {
        None => print!("{text}"),
        Some(path) => {
            if let Err(e) = std::fs::write(path, text) {
                return fail(path, &e, 3);
            }
        }
    }
    ExitCode::SUCCESS
}
