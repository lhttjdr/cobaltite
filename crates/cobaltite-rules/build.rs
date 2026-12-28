//! Lists the files of `releases`, `directives` and `directive-sets` for `src/releases.rs`, `src/directive_files.rs` and
//! `src/directive_sets.rs`, so that none has to be named in the code.

use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    list("releases", "release_files.rs");
    list("directives", "directive_files.rs");
    list("directive-sets", "directive_set_files.rs");
}

/// Writes `out`, which has the constant `FILES`: the name of each file of `folder` without its ending, and its text.
fn list(folder: &str, out: &str) {
    println!("cargo:rerun-if-changed={folder}");
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join(folder);
    let entries = fs::read_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let mut files: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    files.sort();
    let mut text = String::from("const FILES: &[(&str, &str)] = &[\n");
    for file in &files {
        let name = file.file_stem().unwrap().to_str().unwrap();
        text += &format!("    ({name:?}, include_str!({:?})),\n", file.to_str().unwrap());
    }
    text += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join(out), text).unwrap();
}
