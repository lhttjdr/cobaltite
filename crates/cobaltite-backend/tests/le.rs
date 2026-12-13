//! The built-in copybooks of Language Environment.

use cobaltite_api::*;
use cobaltite_backend::CobaltiteBackend;

#[test]
fn feedback_codes() {
    // As in the Programming Guide.
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. LET.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  FC.
           02  CONDITION-TOKEN-VALUE.
           COPY CEEIGZCT.
           COPY IGZIGZCT.
               03  CASE-1-CONDITION-ID.
                   04  SEVERITY    PIC S9(4) BINARY.
                   04  MSG-NO      PIC S9(4) BINARY.
               03  CASE-SEV-CTL    PIC X.
               03  FACILITY-ID     PIC XXX.
           02  I-S-INFO            PIC S9(9) BINARY.
       PROCEDURE DIVISION.
       MAIN-PARA.
           CALL 'CEELOCT' USING OMITTED OMITTED OMITTED FC.
           IF NOT CEE000 OF FC DISPLAY MSG-NO.
           IF CEE2EB OR CEE2EO OF FC OR CEE36V DISPLAY SEVERITY.
           IF IGZ031 OF FC DISPLAY FACILITY-ID.
           GOBACK.
";
    let file = std::env::temp_dir().join(format!("cobaltite-le-{}.cbl", std::process::id()));
    std::fs::write(&file, program).unwrap();
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { preprocessing: true, ..Default::default() };
    let r = b.parse(&ParseRequest { path: file.to_string_lossy().into_owned(), settings }).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(r.valid_input && r.messages.is_empty(), "{:?}", r.messages);
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap();
    let row = |name: &str| s.layouts[0].rows.iter().find(|r| r.name == name).unwrap().size;
    assert_eq!((row("FC"), row("CONDITION-TOKEN-VALUE")), (Some(12), Some(8)));
    assert!(s.messages.is_empty(), "{:?}", s.messages);
}

/// The last three characters of a code are the number of its message, with base 32.
#[test]
fn codes_fit_their_values() {
    let digit = |c: char| c.to_digit(32).unwrap();
    let cee = (include_str!("../../cobaltite-copybooks/builtin/le/CEEIGZCT.cpy"), 0xC3C5C5, 697);
    let igz = (include_str!("../../cobaltite-copybooks/builtin/le/IGZIGZCT.cpy"), 0xC9C7E9, 188);
    for (text, facility, count) in [cee, igz] {
        let mut n = 0;
        for line in text.lines().filter(|l| l.contains(" 88 ")) {
            let code = line.split_whitespace().nth(1).unwrap();
            let number = code[3..].chars().fold(0, |n, c| n * 32 + digit(c));
            for value in line.split("X'").skip(1).map(|v| &v[..16]) {
                let part = |r: std::ops::Range<usize>| u32::from_str_radix(&value[r], 16).unwrap();
                let severity = part(0..4);
                let control = if number == 0 { (0, 0) } else { (0x41 | severity << 3, facility) };
                assert_eq!((part(4..8), (part(8..10), part(10..16))), (number, control), "{line}");
            }
            n += 1;
        }
        assert_eq!(n, count);
    }
}
