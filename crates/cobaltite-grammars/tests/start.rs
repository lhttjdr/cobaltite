//! The work of a start, by count: the embedded grammar files are parsed when the crate is built and
//! not again, and of a user's files each is parsed once (`design/grammar-files.md`).

use cobaltite_core::grammar::{Grammars, Node};
use cobaltite_grammars::{build_grammars, build_grammars_from, GrammarSources, COBOL};
use cobaltite_kg::texts_parsed;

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

    /// The grammars with this folder, and how many texts were parsed for them.
    fn build(&self) -> (Grammars, usize) {
        build(&GrammarSources::from_dir(&self.0).unwrap())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn build(sources: &GrammarSources) -> (Grammars, usize) {
    let before = texts_parsed();
    let (g, _) = build_grammars_from(sources, Default::default()).unwrap();
    (g, texts_parsed() - before)
}

#[test]
fn embedded_grammars_are_not_parsed() {
    let before = texts_parsed();
    build_grammars();
    assert_eq!(texts_parsed() - before, 0);
}

#[test]
fn only_the_file_of_a_user_is_parsed() {
    let cics = GrammarSources::default().cics.text;
    let changed = format!("{cics}\ndef ruleOfTheUser = NEXT end\n");
    let (g, parsed) = Folder::new("changed", &[("CICS.kg", &changed)]).build();
    assert!(g.rule("cics", "ruleOfTheUser").is_some());
    assert_eq!(parsed, 1);

    // The same without a change: it is a file of the user all the same.
    let (_, parsed) = Folder::new("same", &[("CICS.kg", &cics)]).build();
    assert_eq!(parsed, 1);
}

#[test]
fn only_the_extension_of_a_user_is_parsed() {
    let (g, parsed) = Folder::new("extension", &[("Our.kg", "grammar Our extends Cobol.\ndef ruleOfTheUser = NEXT end\n")]).build();
    assert!(g.rule(COBOL, "ruleOfTheUser").is_some() && g.rule(COBOL, "compilationGroup").is_some());
    assert_eq!(parsed, 1);
}

/// `def` with the name of a built-in rule replaces that (docs/execution/semantic-rules.md): the body
/// is the one of the user, not the stored one.
#[test]
fn an_extension_replaces_a_stored_rule() {
    let body = |g: &Grammars| {
        let rule = g.rule(COBOL, "paragraphName").unwrap();
        g.future_body(rule).unwrap()
    };
    let is_users = |g: &Grammars| matches!(g.node(body(g)), Node::Keyword { word, .. } if &**word == "ONLY-THIS");
    assert!(!is_users(&build_grammars().0));
    let (g, parsed) = Folder::new("replaces", &[("Our.kg", "grammar Our extends Cobol.\ndef paragraphName = ONLY-THIS end\n")]).build();
    assert!(is_users(&g), "{}", g.describe(body(&g)));
    assert_eq!(parsed, 1);
}

/// A file of a user can have the line ends of two systems, as after lines were added on another one.
#[test]
fn a_file_with_two_kinds_of_line_ends_is_read() {
    let windows = "grammar Our extends Cobol.\r\ndef ruleOfTheUser = NEXT end\r\n";
    let unix = "def otherRule = NEXT end\n";
    for text in [format!("{windows}\n{unix}"), format!("{}\r\n{}", windows.replace('\r', ""), unix.replace('\n', "\r\n"))] {
        let (g, parsed) = Folder::new("line-ends", &[("Our.kg", &text)]).build();
        assert!(g.rule(COBOL, "ruleOfTheUser").is_some() && g.rule(COBOL, "otherRule").is_some(), "{text:?}");
        assert_eq!(parsed, 1);
    }
}

/// A text changed in memory keeps the name of the embedded file: the text decides.
#[test]
fn a_changed_text_is_parsed_whatever_its_name() {
    let mut sources = GrammarSources::default();
    sources.cics.text += "\ndef ruleOfTheUser = NEXT end\n";
    let (g, parsed) = build(&sources);
    assert!(g.rule("cics", "ruleOfTheUser").is_some());
    assert_eq!(parsed, 1);
}
