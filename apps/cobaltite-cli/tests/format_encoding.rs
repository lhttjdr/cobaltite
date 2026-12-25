//! `cobaltite format` and the encoding of the reader of the process: in a test binary of its own,
//! as it sets the encoding of the whole process (docs/using/formatter.md, encodings and widths).

use cobaltite_cli::format::format_bytes;
use cobaltite_core::util::{set_source_encoding, set_thread_source_encoding, source_encoding, thread_source_encoding};
use cobaltite_parser::{CobolParser, Dialect, ParserConfig};

const PROGRAM: &str = "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. ENC.\r\n       PROCEDURE DIVISION.\r\n           DISPLAY \"ｱ\".\r\n           STOP RUN.\r\n";

/// Formatting a file reads it with its own encoding on this thread and then gives the thread back
/// its own setting: a thread without one goes on following the process, so a later
/// `set_source_encoding` takes effect; a thread with one keeps it.
#[test]
fn formatting_leaves_the_encoding_of_the_reader_as_it_was() {
    let parser = CobolParser::new(ParserConfig { dialect: Some(Dialect::from_name("MF").unwrap()), ..ParserConfig::default() }).unwrap();
    let euc = cobaltite_core::util::encode_with(PROGRAM, Some("EUC-JP")).unwrap();
    set_source_encoding(Some("GBK")).unwrap();
    assert_eq!(format_bytes(&parser, None, &euc, Some("EUC-JP"), true), Ok(euc.clone()));
    assert_eq!(thread_source_encoding(), None);
    set_source_encoding(Some("Shift_JIS")).unwrap();
    assert_eq!(source_encoding().as_deref(), Some("Shift_JIS"));

    set_thread_source_encoding(Some("GB18030")).unwrap();
    assert_eq!(format_bytes(&parser, None, &euc, Some("EUC-JP"), true), Ok(euc.clone()));
    assert_eq!(thread_source_encoding().as_deref(), Some("GB18030"));
    set_thread_source_encoding(None).unwrap();
    set_source_encoding(None).unwrap();
}
