//! What the crate embeds, made ready:
//!
//! - the tables of reserved words of `words/mf` listed for `src/dialects.rs`, so that none has to be named in the code;
//! - the rule definitions of the grammar files of `kg` (`cobaltite_kg::stored`), so that no program has to parse them.

use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    word_tables();
    grammars();
}

fn word_tables() {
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

/// `Cobol.kg.stored` for `Cobol.kg`, and so on. Cargo runs this again when a file of `kg` changes, and
/// when the loader does: that is a part of this program.
fn grammars() {
    println!("cargo:rerun-if-changed=kg");
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("kg");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    std::thread::scope(|scope| {
        for file in ["SQL.kg", "CICS.kg", "Directives.kg", "CobolPreprocessing.kg", "Cobol.kg"] {
            let (path, out) = (folder.join(file), out.join(format!("{file}.stored")));
            let store = move || {
                let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let def = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), &path.display().to_string(), &text).unwrap_or_else(|e| panic!("{e}"));
                let stored = cobaltite_kg::stored::write(&def).unwrap_or_else(|e| panic!("internal error: {}: {e}", path.display()));
                fs::write(&out, stored).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
            };
            // The parser is recursive, and the main thread of Windows has a stack of 1 MB.
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(scope, store).unwrap();
        }
    });
}
