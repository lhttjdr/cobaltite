//! What an editor is told about a file after a change is exactly the same as if
//! it was opened like that: the outline, the messages, the index, and what the
//! names stand for, each with its place.
//!
//! `COBALTITE_CHANGES` and `COBALTITE_CHANGES_START` are as in the test of the same
//! name of `cobaltite-parser`, which compares the syntax trees.

#[path = "../../cobaltite-parser/tests/common/edits.rs"]
mod edits;
#[path = "../../../apps/cobaltite-cli/tests/parallel/mod.rs"]
mod parallel;
#[path = "../../cobaltite-parser/tests/common/programs.rs"]
mod programs;

use std::path::Path;

use cobaltite_api::{Backend, Dialect, FileIndex, OutlineItem, ParseResult, ParserSettings, SourceFormat, TokenInfo};
use cobaltite_backend::CobaltiteBackend;
use edits::Editor;
use programs::{FREE, PREPROCESSED};

fn number(variable: &str, usual: u64) -> u64 {
    std::env::var(variable).map_or(usual, |n| n.parse().expect("a number"))
}

/// What both ways of parsing give.
fn common(r: ParseResult) -> ParseResult {
    let token = |t: TokenInfo| TokenInfo { categories: Vec::new(), tags: Vec::new(), ..t };
    let tokens = r.tokens.into_iter().map(token).collect();
    ParseResult { parse_id: 0, elapsed_ms: 0, tree: None, tokens, ..r }
}

fn without_time(mut entry: FileIndex) -> FileIndex {
    entry.row.elapsed_ms = 0;
    entry
}

fn count(items: &[OutlineItem]) -> usize {
    items.iter().map(|i| 1 + count(&i.children)).sum()
}

#[test]
fn changes_give_the_same_analysis() {
    let copybooks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cobaltite-parser/tests/copybooks");
    let preprocessed = ParserSettings {
        preprocessing: true,
        strict: true,
        copybook_paths: vec![copybooks.to_string_lossy().into_owned()],
        ..Default::default()
    };
    let (changes, start) = (number("COBALTITE_CHANGES", 120), number("COBALTITE_CHANGES_START", 1));
    // The three files at once, each with backends of its own.
    let all: Vec<(usize, &str, &str, ParserSettings)> = [
        ("X.CBL", PREPROCESSED, preprocessed.clone()),
        ("Y.CBL", PREPROCESSED, ParserSettings { dialect: Dialect::Gc, ..Default::default() }),
        ("Z.CBL", FREE, ParserSettings { format: SourceFormat::Free, dialect: Dialect::Mf, ..preprocessed }),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (file, program, settings))| (i, file, program, settings))
    .collect();
    let outlined: usize = parallel::each(&all, || (), |_, (i, file, program, settings)| {
        let (again, whole) = (CobaltiteBackend::new(), CobaltiteBackend::new());
        let file = *file;
        let mut outlined = 0;
        let mut editor = Editor::new(program, start * 10 + *i as u64);
        again.parse_again(file, editor.text.clone(), settings).unwrap();
        let mut is_valid = true;
        for n in 0..changes {
            let text = editor.edit(is_valid).to_string();
            let a = again.parse_again(file, text.clone(), settings).unwrap();
            let b = whole.parse_text(file, text.clone(), settings).unwrap();
            let context = format!("change {n} of {file}, from {start}:\n{text}");
            let entries = (again.index_parsed(&a, settings).unwrap(), whole.index_parsed(&b, settings).unwrap());
            assert_eq!(without_time(entries.0), without_time(entries.1), "{context}");
            let names = again.names(a.parse_id, settings).unwrap();
            let semantics = whole.semantics(b.parse_id, settings).unwrap();
            assert_eq!(names.definitions, semantics.definitions, "{context}");
            assert_eq!(names.uses, semantics.uses, "{context}");
            assert_eq!(names.messages, semantics.messages, "{context}");
            again.release(a.parse_id);
            whole.release(b.parse_id);
            is_valid = b.valid_input;
            outlined += count(&b.outline);
            assert!(a.tree.is_none());
            assert_eq!(common(a), common(b), "{context}");
        }
        again.forget(file);
        outlined
    })
    .into_iter()
    .sum();
    assert!(outlined as u64 > changes * 10, "{outlined}");
}
