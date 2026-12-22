//! The communication module in Java. The translation refuses every program with a CD, naming the CD, so the names
//! in its area (SYMBOLIC QUEUE, SUB-QUEUE-1 to 3, SOURCE, TERMINAL, DESTINATION: items of 12 character positions,
//! atcomm of Server Express 4.0 SP2) are never read in Java in any encoding. The interpreter and compiled programs
//! read them in the encoding of the source (`communication_names_in_source_encoding.rs` of cobaltite-interp).

mod common;

use cobaltite_semantics::Dialect;
use common::{translated_together, with_encoding};

/// atcomm: a program read in Shift_JIS or EUC-JP which moves Japanese names to the area of its CDs is refused as a
/// whole, with the communication module, and not translated with names in other bytes.
#[test]
fn cd_names_in_shift_jis_and_euc_jp_are_refused_with_the_module_atcomm() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nCOMMUNICATION SECTION.\n\
                  CD I FOR INPUT SYMBOLIC QUEUE IS IQ SYMBOLIC SOURCE IS ISRC MESSAGE COUNT IS ICNT STATUS KEY IS ISTAT.\n\
                  CD B FOR INITIAL I-O SYMBOLIC TERMINAL IS BTERM TEXT LENGTH IS BLEN STATUS KEY IS BSTAT.\n\
                  PROCEDURE DIVISION.\n    MOVE '受注' TO IQ\n    ACCEPT I COUNT\n    MOVE '端末' TO ISRC\n\
                  \x20   DISABLE INPUT TERMINAL I KEY 'K'\n    DISPLAY BTERM\n    STOP RUN.\n";
    for encoding in ["Shift_JIS", "EUC-JP"] {
        let errors = with_encoding(encoding, || translated_together(&[source.to_string()], Dialect::GnuCobol)).map(|_| ()).unwrap_err();
        for cd in ["I", "B"] {
            let expected = format!("not supported in Java: the communication module, which {cd} is for");
            assert!(errors.contains(&expected), "{encoding}: {errors:?}");
        }
    }
}
