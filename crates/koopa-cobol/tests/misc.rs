//! Tests for copybook lookup and Replacing (with a custom in-band extractor).

use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;

use koopa_cobol::sources::replacing::ReplacementDataExtractor;
use koopa_cobol::sources::{locate_sql_include_file, ReplacementData, Replacing, ReplacingPhrase};
use koopa_cobol::{CobolProject, CopybookPaths, Copybooks, ParserKind, StandardCobolProject};
use koopa_core::sources::{ListSource, Source};
use koopa_core::{Data, NodeName, Position, Token};

#[test]
fn copybook_lookup() {
    let root = std::env::temp_dir().join(format!("koopa-cobol-test-{}", std::process::id()));
    let src = root.join("src");
    let lib = root.join("lib");
    let sub = lib.join("SUB");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(src.join("PROG.cbl"), "").unwrap();
    std::fs::write(src.join("LOCAL.cpy"), "").unwrap();
    std::fs::write(lib.join("Shared.CPY"), "").unwrap();
    std::fs::write(lib.join("SQLCA"), "").unwrap();
    std::fs::write(lib.join("NOTCOPY.txt"), "").unwrap();
    std::fs::write(sub.join("INLIB.cpy"), "").unwrap();

    let prog = src.join("PROG.cbl");
    let mut project = StandardCobolProject::new();
    project.add_copybook_path(lib.clone()).unwrap();
    assert!(project.add_copybook_path(root.join("missing")).is_err());

    assert_eq!(project.locate_copybook("LOCAL", None, Some(&prog)), Some(src.join("LOCAL.cpy")));
    assert_eq!(project.locate_copybook("\"shared\"", None, Some(&prog)), Some(lib.join("Shared.CPY")));
    assert_eq!(project.locate_copybook("INLIB", Some("'SUB'"), Some(&prog)), Some(sub.join("INLIB.cpy")));
    assert_eq!(project.locate_copybook("NOTCOPY", None, Some(&prog)), None);
    // The source file itself is excluded.
    assert_eq!(project.locate_copybook("PROG.cbl", None, Some(&prog)), None);
    assert_eq!(project.parser_for(Some(&src.join("LOCAL.cpy"))), ParserKind::Copybook);
    assert_eq!(project.parser_for(Some(&prog)), ParserKind::CompilationGroup);

    let mut copybooks = Copybooks::new();
    copybooks.add_path(lib.clone());
    assert_eq!(copybooks.locate("Shared", None, None), Some(lib.join("Shared.CPY")));

    assert_eq!(locate_sql_include_file("SQLCA", Some(&prog), project.copybook_paths()), Some(lib.join("SQLCA")));
    assert_eq!(locate_sql_include_file("SQLCA", Some(&prog), None), None);

    let _ = std::fs::remove_dir_all(&root);
}

fn tok(text: &str, pos: i32) -> Data {
    let p = Position::new(None, pos, 1, pos);
    Data::Token(Token::new(text, p.clone(), p, &[]))
}

/// Replaces a single word by another.
struct Word(&'static str, &'static str);

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} BY {}", self.0, self.1)
    }
}

impl ReplacingPhrase for Word {
    fn applied_to(&self, source: &mut dyn Source, replacement: &mut VecDeque<Data>) -> bool {
        let d = source.next().unwrap();
        if d.as_token().map(|t| t.text() == self.0).unwrap_or(false) {
            replacement.push_back(tok(self.1, 0));
            true
        } else {
            source.unshift(d);
            false
        }
    }
}

#[test]
fn replacing_applies_in_band_instructions() {
    // Markers named "on"/"off" stand in for in-band ReplacementData.
    let phrases: Rc<Vec<Rc<dyn ReplacingPhrase>>> = Rc::new(vec![Rc::new(Word("A", "X"))]);
    let p = phrases.clone();
    let extract: ReplacementDataExtractor = Box::new(move |d: &Data| match d {
        Data::Start(n) if &*n.name == "on" => Some(ReplacementData::new(true, false, p.clone())),
        Data::Start(n) if &*n.name == "off" => Some(ReplacementData::new(false, false, p.clone())),
        _ => None,
    });
    let input = vec![
        tok("A", 1),
        Data::Start(NodeName::new("t", "on")),
        tok("A", 2),
        tok(",", 3),
        tok("B", 4),
        tok("A", 5),
        Data::Start(NodeName::new("t", "off")),
        tok("A", 6),
    ];
    let mut r = Replacing::with_extractor(Box::new(ListSource::new(input)), extract);
    let mut out = Vec::new();
    while let Some(d) = r.next() {
        out.push(d.as_token().unwrap().text().to_string());
    }
    assert_eq!(out, vec!["A", "X", ",", "B", "X", "A"]);
}
