//! `kgg`: translates Koopa grammar files (`.kg`) into Rust.
//!
//! Usage: `kgg <file.kg | folder> [output folder]`. Each `Foo.kg` becomes
//! `foo.rs` (snake case) next to it, or in the output folder if given.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn snake(name: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            let prev_lower = i > 0 && chars[i - 1].is_lowercase();
            let next_lower = i + 1 < chars.len() && chars[i + 1].is_lowercase();
            if i > 0 && (prev_lower || (next_lower && chars[i - 1].is_uppercase())) {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn collect(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let mut entries: Vec<_> = std::fs::read_dir(path).unwrap().flatten().map(|e| e.path()).collect();
        entries.sort();
        for e in entries {
            collect(&e, out);
        }
    } else if path.extension().map(|e| e == "kg").unwrap_or(false) {
        out.push(path.to_path_buf());
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(input) = args.first() else {
        eprintln!("usage: kgg <file.kg | folder> [output folder]");
        return ExitCode::FAILURE;
    };
    let out_dir = args.get(1).map(PathBuf::from);
    let mut files = Vec::new();
    collect(Path::new(input), &mut files);
    if files.is_empty() {
        eprintln!("no .kg files found in {}", input);
        return ExitCode::FAILURE;
    }
    let grammars = cobaltite_kg::kg_grammars();
    let mut failed = false;
    for file in files {
        println!("Reading {} ...", file.display());
        match cobaltite_kg::translate_file(&grammars, &file) {
            Ok(code) => {
                let stem = file.file_stem().unwrap().to_string_lossy();
                let dir = out_dir.clone().unwrap_or_else(|| file.parent().unwrap().to_path_buf());
                let target = dir.join(format!("{}.rs", snake(&stem)));
                std::fs::write(&target, code).expect("write generated code");
                println!("Generated {}", target.display());
            }
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
