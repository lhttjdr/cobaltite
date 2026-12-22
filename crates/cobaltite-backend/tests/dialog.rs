//! The control blocks of Dialog System of Micro Focus.

use cobaltite_api::*;
use cobaltite_backend::CobaltiteBackend;

fn parsed(name: &str, copy: &str, error: &str) -> (CobaltiteBackend, ParseResult) {
    parsed_for(DialogSystem::ByNames, name, copy, error)
}

fn parsed_for(dialog_system: DialogSystem, name: &str, copy: &str, error: &str) -> (CobaltiteBackend, ParseResult) {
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
           IF NOT DS-NO-ERROR DISPLAY {error}.
           GOBACK.
"
    );
    let file = std::env::temp_dir().join(format!("cobaltite-dialog-{name}-{}.cbl", std::process::id()));
    std::fs::write(&file, program).unwrap();
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { preprocessing: true, dialect: Dialect::Mf, dialog_system, rules: vec![windows_rules()], ..Default::default() };
    let r = b.parse(&ParseRequest { path: file.to_string_lossy().into_owned(), settings }).unwrap();
    std::fs::remove_file(&file).unwrap();
    (b, r)
}

/// The rules of Micro Focus on Windows: the control blocks are in upper case, "DS-CNTRL.MF" and
/// the like, and on Windows, where names match without case, the default COPYEXT takes them
/// (HRCDRHCDIR27 of Visual COBOL 11.0). Each call writes its own file: the tests run at once, and
/// one which rewrote a shared file while another read it made the other see an empty file.
fn windows_rules() -> String {
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!("cobaltite-dialog-rules-{}-{call}.toml", std::process::id()));
    std::fs::write(&file, "format = 1\nname = \"dialog-windows\"\nextends = [\"MF\"]\nplatform = \"windows\"\n").unwrap();
    file.to_string_lossy().into_owned()
}

#[test]
fn control_block() {
    for (name, copy) in [("upper", "\"DS-CNTRL.MF\""), ("lower", "\"ds-cntrl.mf\"")] {
        let (b, r) = parsed(name, copy, "DS-ERROR-CODE");
        assert!(r.valid_input && r.messages.is_empty(), "{:?}", r.messages);
        let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Mf, ..Default::default() }).unwrap();
        assert!(s.messages.is_empty(), "{:?}", s.messages);
        let size = |name: &str| s.layouts[0].rows.iter().find(|r| r.name == name).unwrap().size;
        let groups = ["DS-VERSION-NUMBERS", "DS-OUTPUT-FIELDS", "DS-INPUT-FIELDS", "DS-CONTROL-BLOCK"];
        assert_eq!(groups.map(size), [6, 90, 304, 400].map(Some));
    }
}

/// They have the same name, and the names which a program uses tell which one it is for.
#[test]
fn character_mode() {
    for (name, copy) in [("mf", "\"DS-CNTRL.MF\""), ("ansi", "'ds-cntrl.ans'")] {
        let (b, r) = parsed(name, copy, "DS-SYSTEM-ERROR-NO DS-PANEL-NAME");
        assert!(r.valid_input && r.messages.is_empty(), "{:?}", r.messages);
        let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Mf, ..Default::default() }).unwrap();
        assert!(s.messages.is_empty(), "{:?}", s.messages);
        let size = |name: &str| s.layouts[0].rows.iter().find(|r| r.name == name).unwrap().size;
        let groups = ["DS-VERSION-NUMBERS", "DS-INPUT-FIELDS", "DS-OUTPUT-FIELDS", "DS-CONTROL-BLOCK"];
        assert_eq!(groups.map(size), [5, 35, 44, 84].map(Some), "{name}");
    }
}

/// The setting is stronger than the names.
#[test]
fn by_setting() {
    for (mode, size) in [(DialogSystem::ByNames, 400), (DialogSystem::Graphical, 400), (DialogSystem::Character, 84)] {
        let (b, r) = parsed_for(mode, &format!("{mode:?}"), "'DS-CNTRL.MF'", "DS-SET-NAME");
        assert!(r.valid_input && r.messages.is_empty(), "{:?}", r.messages);
        let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Mf, ..Default::default() }).unwrap();
        let block = s.layouts[0].rows.iter().find(|r| r.name == "DS-CONTROL-BLOCK").unwrap();
        assert_eq!(block.size, Some(size), "{mode:?}");
    }
    let (_, r) = parsed_for(DialogSystem::Graphical, "no-ans", "'DS-CNTRL.ANS'", "DS-PANEL-NAME");
    assert!(r.messages.iter().any(|m| format!("{m:?}").contains("DS-CNTRL.ANS")), "{:?}", r.messages);
}

/// That for ANSI COBOL and graphical screens is not known.
#[test]
fn not_for_other_names() {
    let (_, r) = parsed("ans", "\"DS-CNTRL.ANS\"", "DS-ERROR-CODE");
    assert!(r.messages.iter().any(|m| format!("{m:?}").contains("DS-CNTRL.ANS")), "{:?}", r.messages);
}
