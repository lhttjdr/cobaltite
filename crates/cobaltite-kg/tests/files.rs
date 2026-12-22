//! A grammar file is UTF-8, whatever the encoding of the COBOL sources is: bytes which are no
//! character of UTF-8 are an error which names the file, not U+FFFD in a rule.

#[test]
fn grammar_files_are_strict_utf8() {
    let dir = std::env::temp_dir().join(format!("cobaltite-kg-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Bad.kg");
    // "漢" in Shift_JIS, in a comment: a character there, but not of UTF-8.
    std::fs::write(&file, b"grammar Bad.\n# \x8A\xBF\ndef x = 'x' end\n").unwrap();
    // The encoding of the sources does not count.
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let e = cobaltite_kg::translate_file(&cobaltite_kg::kg_grammars(), &file).unwrap_err().to_string();
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(e.contains("Bad.kg") && e.contains("bytes X'8A' at offset 15 are no character of UTF-8"), "{e}");
}
