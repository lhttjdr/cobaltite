//! The work of a start, by count: the embedded grammar files are parsed when the crate is built and
//! not again, and of a user's files each is parsed once (`design/grammar-files.md`).

use cobaltite_grammars::{build_grammars, build_grammars_from, GrammarSources, COBOL};
use cobaltite_kg::take_parsed;

/// A folder of its own with these files, removed at the end.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let dir = std::env::temp_dir().join(format!("cobaltite-start-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (file, text) in files {
            std::fs::write(dir.join(file), text).unwrap();
        }
        Folder(dir)
    }

    fn path(&self, file: &str) -> String {
        self.0.join(file).display().to_string()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn embedded_grammars_are_not_parsed() {
    take_parsed();
    build_grammars();
    assert_eq!(take_parsed(), Vec::<String>::new());
}

#[test]
fn only_the_file_of_a_user_is_parsed() {
    let cics = GrammarSources::default().cics.text;
    let changed = format!("{cics}\ndef ruleOfTheUser = NEXT end\n");
    let folder = Folder::new("changed", &[("CICS.kg", &changed)]);
    take_parsed();
    let (g, _) = build_grammars_from(&GrammarSources::from_dir(&folder.0).unwrap(), Default::default()).unwrap();
    assert_eq!(take_parsed(), [folder.path("CICS.kg")]);
    assert!(g.rule("cics", "ruleOfTheUser").is_some());

    // The same without a change: it is a file of the user all the same.
    let folder = Folder::new("same", &[("CICS.kg", &cics)]);
    build_grammars_from(&GrammarSources::from_dir(&folder.0).unwrap(), Default::default()).unwrap();
    assert_eq!(take_parsed(), [folder.path("CICS.kg")]);
}

#[test]
fn only_the_extension_of_a_user_is_parsed() {
    let folder = Folder::new("extension", &[("Our.kg", "grammar Our extends Cobol.\ndef ruleOfTheUser = NEXT end\n")]);
    take_parsed();
    let (g, _) = build_grammars_from(&GrammarSources::from_dir(&folder.0).unwrap(), Default::default()).unwrap();
    assert_eq!(take_parsed(), [folder.path("Our.kg")]);
    assert!(g.rule(COBOL, "ruleOfTheUser").is_some() && g.rule(COBOL, "compilationGroup").is_some());
}

/// A text changed in memory keeps the name of the embedded file: the text decides.
#[test]
fn a_changed_text_is_parsed_whatever_its_name() {
    let mut sources = GrammarSources::default();
    sources.cics.text += "\ndef ruleOfTheUser = NEXT end\n";
    take_parsed();
    let (g, _) = build_grammars_from(&sources, Default::default()).unwrap();
    assert_eq!(take_parsed(), ["CICS.kg"]);
    assert!(g.rule("cics", "ruleOfTheUser").is_some());
}
