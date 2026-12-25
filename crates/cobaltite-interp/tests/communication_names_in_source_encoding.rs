//! The names in the area of a CD (SYMBOLIC QUEUE, SUB-QUEUE-1 to 3, SOURCE, TERMINAL and DESTINATION) in a
//! source read in Shift_JIS or EUC-JP. They are alphanumeric items of 12 character positions (`PIC X(12)`,
//! atcomm of Server Express 4.0 SP2), so a literal moved there has the bytes of its characters in the encoding
//! of the source, and the name is those bytes read in it. Bytes which are no character of it are refused,
//! naming the field and the CD, before the statement asks the message control system, as they would name
//! another queue or terminal, or none. What the program was started for is put there in that encoding, and a
//! name which it cannot hold in the 12 bytes is refused rather than cut.
//!
//! Compiled programs check the same with `tests/compile/mcs-names-*.cbl` of cobaltite-cli.

use std::path::Path;

use cobaltite_interp::{run_in, Failure, World};
use cobaltite_mcs::{Configuration, Control, Local, Started};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

const ENCODINGS: [(&str, &[u8]); 2] = [("Shift_JIS", b"\x81\xFD"), ("EUC-JP", b"\x8E\xFF")];

const MCS: &str = "format = 1\nqueues = [{ name = ['Q', 'A'] }]\nterminals = [{ name = 'T' }]\n";

/// The program, read in `encoding` as `cobaltite run --encoding` has it.
fn lowered(source: &str, encoding: &str) -> Vec<cobaltite_ir::Program> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    cobaltite_core::util::set_thread_source_encoding(Some(encoding)).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::GnuCobol));
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false });
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let programs = lowered.unwrap_or_else(|e| panic!("{encoding}: {:?}\n{source}", e.into_iter().map(|e| e.text).collect::<Vec<_>>()));
    assert_eq!(programs[0].source_encoding.as_deref(), Some(encoding));
    programs
}

/// What the program shows, read in `encoding`, and why it ended early, if it did.
fn shown(procedure: &str, encoding: &str, started: Option<Started>) -> String {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(8) VALUE 'hello'.\n\
         COMMUNICATION SECTION.\nCD I FOR INPUT SYMBOLIC QUEUE IS IQ SYMBOLIC SUB-QUEUE-1 IS IQ1 SYMBOLIC SOURCE IS ISRC\n\
         MESSAGE COUNT IS ICNT STATUS KEY IS ISTAT.\n\
         CD B FOR INITIAL I-O SYMBOLIC TERMINAL IS BTERM TEXT LENGTH IS BLEN STATUS KEY IS BSTAT.\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    );
    let programs = lowered(&source, encoding);
    let mut mcs = Local::new(&Configuration::parse(MCS, "mcs.toml", Path::new("")).unwrap(), Default::default(), started).unwrap();
    let mut out = Vec::new();
    let world = World {
        input: &mut &b""[..],
        out: &mut out,
        errors: &mut Vec::new(),
        now: &cobaltite_interp::now,
        switches: Vec::new(),
        arguments: Vec::new(),
        debugging: false,
        mcs: Some(&mut mcs as &mut dyn Control),
        described: None,
        terminal: None,
    };
    let result = run_in(&programs, world);
    let mut text = cobaltite_core::util::decode_strict_with(&out, Some(encoding)).unwrap();
    match result {
        Ok(_) => {}
        Err(Failure::Program { text: wrong, .. }) => text += &wrong,
        Err(other) => panic!("{other}"),
    }
    text
}

/// atcomm: the names of a queue are the characters of the items in the encoding of the source. A Japanese
/// name is read whole (表 is X'955C' in Shift_JIS, with a trail byte which is ASCII), and is not one which
/// the message control system knows (20); the queue Q/A is.
#[test]
fn communication_names_of_a_queue_in_shift_jis_and_euc_jp_atcomm() {
    let procedure = "    MOVE '受注' TO IQ\n    MOVE SPACES TO IQ1\n    ACCEPT I COUNT\n    DISPLAY ISTAT\n\
                     \x20   MOVE 'Q' TO IQ\n    MOVE '表' TO IQ1\n    ACCEPT I COUNT\n    DISPLAY ISTAT\n\
                     \x20   MOVE 'A' TO IQ1\n    ACCEPT I COUNT\n    DISPLAY ISTAT ICNT\n\
                     \x20   MOVE 'T' TO ISRC\n    DISABLE INPUT TERMINAL I KEY 'K'\n    DISPLAY ISTAT\n\
                     \x20   MOVE '端末' TO ISRC\n    DISABLE INPUT TERMINAL I KEY 'K'\n    DISPLAY ISTAT";
    for (encoding, _) in ENCODINGS {
        assert_eq!(shown(procedure, encoding, None), "20\n20\n00000000\n00\n21\n", "{encoding}");
    }
}

/// atcomm: bytes in SYMBOLIC QUEUE, SUB-QUEUE-1, SOURCE or TERMINAL which are no character of the encoding are
/// refused, with the field, the CD and the bytes, and the statement does nothing.
#[test]
fn communication_names_with_bytes_of_no_character_are_refused_atcomm() {
    for (encoding, bad) in ENCODINGS {
        let hex: String = bad.iter().map(|b| format!("{b:02X}")).collect();
        let literal = format!("X\"{hex}\"");
        let refused = |field: &str, cd: &str| {
            format!("not supported: the {field} of {cd}: bytes X'{hex}' at offset 0 are no character of {encoding}, the encoding in which the source is read")
        };
        let cases = [
            (format!("    MOVE {literal} TO IQ\n    ACCEPT I COUNT"), refused("SYMBOLIC QUEUE", "I")),
            (format!("    MOVE 'Q' TO IQ\n    MOVE {literal} TO IQ1\n    RECEIVE I MESSAGE INTO X"), refused("SYMBOLIC SUB-QUEUE-1", "I")),
            (format!("    MOVE {literal} TO ISRC\n    ENABLE INPUT TERMINAL I KEY 'K'"), refused("SYMBOLIC SOURCE", "I")),
            (format!("    MOVE {literal} TO BTERM\n    MOVE 5 TO BLEN\n    SEND B FROM X WITH EMI"), refused("SYMBOLIC TERMINAL", "B")),
        ];
        for (statements, expected) in cases {
            let procedure = format!("    DISPLAY 'BEFORE'\n{statements}\n    DISPLAY 'AFTER'");
            assert_eq!(shown(&procedure, encoding, None), format!("BEFORE\n{expected}"), "{encoding}: {statements}");
        }
    }
}

/// atcomm: SYMBOLIC TERMINAL of a CD with INITIAL I-O gets the terminal which the run was started for
/// (`--started-by-terminal`), in the bytes of the encoding of the source, which a SEND reads back as the same
/// name. One which does not fit in 12 bytes there, or has a character which the encoding does not have, is
/// refused when the program starts.
#[test]
fn communication_started_names_in_shift_jis_and_euc_jp_atcomm() {
    let procedure = "    DISPLAY BTERM '|'\n    IF BTERM = '端末' DISPLAY 'SAME' END-IF\n    MOVE 5 TO BLEN\n    SEND B FROM X WITH EMI\n    DISPLAY BSTAT";
    for (encoding, _) in ENCODINGS {
        assert_eq!(shown(procedure, encoding, Some(Started::Terminal("端末".into()))), "端末        |\nSAME\n20\n", "{encoding}");
        let long = shown(procedure, encoding, Some(Started::Terminal("日本語の端末名".into())));
        let expected = format!("not supported: the SYMBOLIC TERMINAL of B: 日本語の端末名 has 14 bytes in {encoding}, the encoding in which the source is read, and the item 12");
        assert_eq!(long, expected, "{encoding}");
    }
    let korean = Started::Terminal("한국".into());
    assert_eq!(
        shown("    DISPLAY 'AFTER'", "Shift_JIS", Some(korean)),
        "not supported: the SYMBOLIC TERMINAL of B: 한국 has 한, which is no character of Shift_JIS, the encoding in which the source is read"
    );
}
