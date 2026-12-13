//! The built-in copybooks of IBM MQ.

use cobaltite_api::*;
use cobaltite_backend::CobaltiteBackend;

#[test]
fn mq_copybooks() {
    let mut program = String::from(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MQT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  MQ-CONSTANTS.
           COPY CMQV.
",
    );
    let names = ["MD", "OD", "GMO", "PMO", "TM", "TMC2", "DLH"];
    for (suffix, section) in [("V", ""), ("L", "       LINKAGE SECTION.\n")] {
        program += section;
        for n in names {
            program += &format!("       01  {n}-{suffix}.\n           COPY CMQ{n}{suffix}.\n");
        }
    }
    program += "       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE MQFMT-STRING TO MQMD-FORMAT OF MD-V.
           COMPUTE MQGMO-OPTIONS OF GMO-V = MQGMO-WAIT + MQGMO-CONVERT.
           CALL 'MQGET' USING MD-V GMO-V.
           IF MQMD-FEEDBACK OF MD-L = MQRC-NO-MSG-AVAILABLE
               MOVE MQMI-NONE TO MQMD-MSGID OF MD-V
           END-IF.
           IF MQMD-ENCODING OF MD-V = MQENC-NATIVE
               CALL 'MQPUT' USING MD-V
           END-IF.
           GOBACK.
";
    let file = std::env::temp_dir().join(format!("cobaltite-mq-{}.cbl", std::process::id()));
    std::fs::write(&file, program).unwrap();
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { preprocessing: true, ..Default::default() };
    let r = b.parse(&ParseRequest { path: file.to_string_lossy().into_owned(), settings }).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(r.valid_input && r.messages.is_empty(), "{:?}", r.messages);
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap();
    assert!(s.messages.is_empty(), "{:?}", s.messages);
    let sizes: Vec<_> = s.layouts[0].rows.iter().filter(|r| r.depth == 0).skip(1).map(|r| r.size.unwrap()).collect();
    // The lengths which IBM gives, but with pointers of 4 bytes. MQ_..._LENGTH_... has them for 8 bytes.
    let lengths = [364, 400, 112, 176, 684, 732, 172];
    assert_eq!(sizes, [lengths, lengths].concat());
}
