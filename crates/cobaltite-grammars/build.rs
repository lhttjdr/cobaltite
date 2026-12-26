//! Lists the tables of reserved words of `words/mf` for `src/dialects.rs`, so that none has to be named in the code.

use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=words/mf");
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("words/mf");
    let entries = fs::read_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let mut files: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect();
    files.sort();
    let mut out = String::from("const WORD_TABLES: &[(&str, &str)] = &[\n");
    for file in &files {
        let name = file.file_stem().unwrap().to_str().unwrap();
        out += &format!("    ({name:?}, include_str!({:?})),\n", file.to_str().unwrap());
    }
    out += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("word_tables.rs"), out).unwrap();
}
