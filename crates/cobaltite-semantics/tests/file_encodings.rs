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
/// are 22 bytes in Shift_JIS, 33 in UTF-8, given by its name or as an empty label.
#[test]
fn text_not_read_counts_in_the_encoding_of_the_options_guid_8d8bb85b() {
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&program(&currency(ELEVEN)));
    assert!(results.valid, "{:?}", results.errors);
    let tree = results.tree.unwrap();
    let with = |encoding: Option<&str>| issues(&analyze(&tree, Options { encoding: encoding.map(str::to_string), ..Options::of(Dialect::MicroFocus) }));
    assert!(!with(Some("Shift_JIS")).iter().any(|t| t.contains(LONG)), "{:?}", with(Some("Shift_JIS")));
    for utf8 in ["UTF-8", ""] {
        assert!(with(Some(utf8)).iter().any(|t| t.contains(LONG)), "{utf8:?}: {:?}", with(Some(utf8)));
    }
}

/// `Options::of` and `Options::default` take nothing from the thread which makes them (T0305): no encoding is given,
/// whatever encoding of the sources the thread has, and text which was not read is then not taken to be UTF-8: a
/// currency string of Micro Focus with characters other than ASCII, at most 32 bytes (HRLHLHPDF205), is refused, as
/// how many bytes it has is not known; one of ASCII is not, as each of its characters is one byte in every encoding
/// which is read. A hexadecimal currency sign is refused too, as which characters its bytes are is not known.
#[test]
fn an_encoding_which_is_not_given_is_refused_not_utf8_hrlhlhpdf205() {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let (of, default) = (Options::of(Dialect::MicroFocus), Options::default());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert_eq!((of.encoding.as_deref(), default.encoding.as_deref()), (None, None));
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let not_given = |names: &str| {
        let results = parser.parse_string(&program(names));
        assert!(results.valid, "{:?}", results.errors);
        issues(&analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus)))
    };
    let refused = not_given(&currency("漢"));
    let why = "as it is not known how many bytes '漢' has, as the encoding of the text, which was not read from a file, is not given, and it can only have 32 bytes, by HRLHLHPDF205";
    assert!(refused.iter().any(|t| t.contains(why)), "{refused:?}");
    assert!(not_given(&currency("EUR")).is_empty(), "{:?}", not_given(&currency("EUR")));
    assert!(not_given(&currency(&"E".repeat(33))).iter().any(|t| t.contains(LONG)));
    let hexadecimal = not_given("       SPECIAL-NAMES.\n           CURRENCY SIGN IS X\"24\".\n");
    let why = "X\"24\" cannot be the currency sign, as it is not known which characters its bytes are, as the encoding of the text, which was not read from a file, is not given";
    assert!(hexadecimal.iter().any(|t| t.contains(why)), "{hexadecimal:?}");
    // Given, the same are counted and read in it.
    let results = parser.parse_string(&program("       SPECIAL-NAMES.\n           CURRENCY SIGN IS X\"24\".\n"));
    let given = issues(&analyze(&results.tree.unwrap(), Options { encoding: Some("Shift_JIS".into()), ..Options::of(Dialect::MicroFocus) }));
    assert!(given.is_empty(), "{given:?}");
}

/// A label which is no encoding is not counted in UTF-8 either (cobaltite_core::util::encoded_length): the currency
/// string is refused, naming it.
#[test]
fn an_encoding_which_is_not_known_is_refused_hrlhlhpdf205() {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&program(&currency("EUR")));
    let found = issues(&analyze(&results.tree.unwrap(), Options { encoding: Some("no-such-code-set".into()), ..Options::of(Dialect::MicroFocus) }));
    let why = "as no-such-code-set, the encoding of the source, is no encoding which is known, so that it is not known how many bytes 'E' has, and it can only have 32 bytes, by HRLHLHPDF205";
    assert!(found.iter().any(|t| t.contains(why)), "{found:?}");
}

/// A hexadecimal currency sign is read in the encoding of its own file, as the reader recorded it, not in that of the
/// thread which analyses nor in `Options::encoding` (T0305): X"8160" is 〜 in Shift_JIS, two bytes, within the 32 of a
/// currency string of Micro Focus (HRLHLHPDF205), and no character in UTF-8, so that read in UTF-8 it is refused.
#[test]
fn hexadecimal_currency_sign_in_the_encoding_of_its_file_hrlhlhpdf205() {
    let f = Folder(std::env::temp_dir().join(format!("cobaltite-semantics-hexadecimal-sign-{}", std::process::id())));
    std::fs::create_dir_all(&f.0).unwrap();
    let names = "       SPECIAL-NAMES.\n           CURRENCY SIGN IS X\"8160\"\n               WITH PICTURE SYMBOL '#'.\n";
    std::fs::write(f.0.join("P.cbl"), program(names)).unwrap();
    let read_in = |encoding: Option<&str>| {
        cobaltite_core::util::set_thread_source_encoding(encoding).unwrap();
        let config = ParserConfig { format: SourceFormat::FIXED, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_file(&f.0.join("P.cbl")).unwrap();
        // The thread which analyses has the sources in UTF-8, as has the text of the options.
        cobaltite_core::util::set_thread_source_encoding(None).unwrap();
        assert!(results.valid, "{:?}", results.errors);
        let options = Options { source_bytes: std::sync::Arc::new(results.source_bytes.clone()), encoding: Some("UTF-8".into()), ..Options::of(Dialect::MicroFocus) };
        issues(&analyze(&results.tree.unwrap(), options))
    };
    let sjis = read_in(Some("Shift_JIS"));
    assert!(sjis.is_empty(), "{sjis:?}");
    let utf8 = read_in(None);
    let why = "X\"8160\" cannot be the currency sign, as its bytes are not characters in the encoding of the source";
    assert!(utf8.iter().any(|t| t.contains(why)), "{utf8:?}");
}
