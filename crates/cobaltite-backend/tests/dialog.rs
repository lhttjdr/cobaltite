//! The control block of Dialog System of Micro Focus.

use cobaltite_api::*;
use cobaltite_backend::CobaltiteBackend;

fn parsed(name: &str, copy: &str) -> (CobaltiteBackend, ParseResult) {
    let program = format!(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIALOG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY {copy}.
       01  DATA-BLOCK  PIC X(10).
       PROCEDURE DIVISION.
       MAIN-PARA.
           INITIALIZE DS-CONTROL-BLOCK
           MOVE 2 TO DS-VERSION-NO
           MOVE DS-NEW-SET TO DS-CONTROL
           MOVE \"START\" TO DS-SET-NAME
           CALL \"DSGRUN\" USING DS-CONTROL-BLOCK DATA-BLOCK
           IF NOT DS-NO-ERROR DISPLAY DS-ERROR-CODE.
           GOBACK.
"
    );
    let file = std::env::temp_dir().join(format!("cobaltite-dialog-{name}-{}.cbl", std::process::id()));
    std::fs::write(&file, program).unwrap();
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { preprocessing: true, dialect: Dialect::Mf, ..Default::default() };
    let r = b.parse(&ParseRequest { path: file.to_string_lossy().into_owned(), settings }).unwrap();
    std::fs::remove_file(&file).unwrap();
    (b, r)
}

#[test]
fn control_block() {
    for (name, copy) in [("upper", "\"DS-CNTRL.MF\""), ("lower", "\"ds-cntrl.mf\"")] {
        let (b, r) = parsed(name, copy);
        assert!(r.valid_input && r.messages.is_empty(), "{:?}", r.messages);
        let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Mf, ..Default::default() }).unwrap();
        assert!(s.messages.is_empty(), "{:?}", s.messages);
        let size = |name: &str| s.layouts[0].rows.iter().find(|r| r.name == name).unwrap().size;
        let groups = ["DS-VERSION-NUMBERS", "DS-OUTPUT-FIELDS", "DS-INPUT-FIELDS", "DS-CONTROL-BLOCK"];
        assert_eq!(groups.map(size), [6, 90, 304, 400].map(Some));
    }
}

/// The one for ANSI COBOL has other usages, which we do not know.
#[test]
fn not_for_other_names() {
    let (_, r) = parsed("ans", "\"DS-CNTRL.ANS\"");
    assert!(r.messages.iter().any(|m| format!("{m:?}").contains("DS-CNTRL.ANS")), "{:?}", r.messages);
}
