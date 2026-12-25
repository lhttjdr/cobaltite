//! A grammar file is UTF-8, whatever the encoding of the COBOL sources is: bytes which are no
//! character of UTF-8 are an error which names the file, not U+FFFD in a rule.

#[test]
fn grammar_files_are_strict_utf8() {
    let dir = std::env::temp_dir().join(format!("cobaltite-grammar-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("SQL.kg");
    std::fs::write(&file, b"grammar SQL.\n# \x8A\xBF\n").unwrap();
    let e = cobaltite_grammars::GrammarSources::default().with_file(&file).unwrap_err().to_string();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(e.contains("SQL.kg") && e.contains("bytes X'8A' at offset 15 are no character of UTF-8"), "{e}");
}
