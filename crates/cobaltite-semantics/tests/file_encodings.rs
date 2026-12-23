//! The encoding of each file of a program is given to the model, not taken from the thread which analyses: the
//! reader records the encoding it read each file in (`Options::source_bytes`), and `Options::encoding` is that of
//! text which was not read from a file. A byte order mark of UTF-8 makes its file UTF-8 (SOURCE-ENCODING,
//! GUID-8D8BB85B of Visual COBOL 11.0), so the currency string of Micro Focus, at most 32 bytes (HRLHLHPDF205), is
//! counted in UTF-8 there, whatever the thread knows when the model is made (the LSP and `analyze` need not
//! analyse on the thread which parsed).

use std::path::PathBuf;

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

/// Eleven kanji: 22 bytes of Shift_JIS, 33 of UTF-8.
const ELEVEN: &str = "漢字漢字漢字漢字漢字漢";

const LONG: &str = "can only have 32 bytes, by HRLHLHPDF205";

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn currency(literal: &str) -> String {
    format!("       SPECIAL-NAMES.\n           CURRENCY SIGN IS\n               '{literal}'\n               WITH PICTURE SYMBOL '#'.\n")
}

fn program(names: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n{names}       PROCEDURE DIVISION.\n           STOP RUN.\n")
}

fn issues(model: &Model) -> Vec<String> {
    model.programs.iter().flat_map(|p| p.issues.iter().map(|i| i.text.clone())).collect()
}

/// A copybook with the byte order mark of UTF-8 under sources in Shift_JIS is UTF-8 (GUID-8D8BB85B): its eleven
/// kanji are 33 bytes. The model counts them so also where the thread which analyses has forgotten the mark and
/// has the sources in Shift_JIS, as the reader recorded the encoding of the copybook with its codes.
#[test]
fn marked_copybook_counts_in_utf8_whatever_the_thread_guid_8d8bb85b() {
    let f = Folder(std::env::temp_dir().join(format!("cobaltite-semantics-file-encodings-{}", std::process::id())));
    std::fs::create_dir_all(&f.0).unwrap();
    std::fs::write(f.0.join("P.cbl"), program("           COPY BOOK.\n")).unwrap();
    std::fs::write(f.0.join("BOOK.cpy"), [&b"\xEF\xBB\xBF"[..], currency(ELEVEN).as_bytes()].concat()).unwrap();
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let config = ParserConfig { format: SourceFormat::FIXED, preprocessing: true, copybook_paths: vec![f.0.clone()], ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_file(&f.0.join("P.cbl")).unwrap();
    assert!(results.valid, "{:?}", results.errors);
    // The thread forgets the mark: the copybook is read again without it.
    std::fs::write(f.0.join("BOOK.cpy"), currency("$").as_bytes()).unwrap();
    cobaltite_core::util::read_source_file_checked(f.0.join("BOOK.cpy"), true).unwrap();
    assert!(!cobaltite_core::util::any_read_with_byte_order_mark());
    let options = Options { source_bytes: std::sync::Arc::new(results.source_bytes.clone()), ..Options::of(Dialect::MicroFocus) };
    let model = analyze(&results.tree.unwrap(), options);
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert!(issues(&model).iter().any(|t| t.contains(LONG)), "{:?}", issues(&model));
}

/// Text which was not read from a file has the encoding of `Options::encoding`, not that of the thread: eleven kanji
/// are 22 bytes in Shift_JIS, 33 in UTF-8 (`None`).
#[test]
fn text_not_read_counts_in_the_encoding_of_the_options_guid_8d8bb85b() {
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&program(&currency(ELEVEN)));
    assert!(results.valid, "{:?}", results.errors);
    let tree = results.tree.unwrap();
    let with = |encoding: Option<&str>| issues(&analyze(&tree, Options { encoding: encoding.map(str::to_string), ..Options::of(Dialect::MicroFocus) }));
    assert!(!with(Some("Shift_JIS")).iter().any(|t| t.contains(LONG)), "{:?}", with(Some("Shift_JIS")));
    assert!(with(None).iter().any(|t| t.contains(LONG)), "{:?}", with(None));
    // Options::of takes the encoding of the sources of the thread which makes them.
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let options = Options::of(Dialect::MicroFocus);
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert_eq!(options.encoding.as_deref(), Some("Shift_JIS"));
    assert!(!issues(&analyze(&tree, options)).iter().any(|t| t.contains(LONG)));
}
