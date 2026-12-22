//! Literals with characters which the encoding of the source has more than one code for keep the
//! code which the source has, in Java as in the interpreter (T0273, T0277). In Shift_JIS (CP932) ≒
//! is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), 纊 X'ED40' (NEC-selected IBM extension) and
//! X'FA5C' (IBM extension). For Micro Focus the two codes are two characters (HRLHLHDBCS0ZU902), and
//! a literal is not converted while RUNTIME-ENCODING is the encoding of the source (SOURCE-ENCODING
//! GUID-8D8BB85B, RUNTIME-ENCODING GUID-12D27CD2). Java writes each literal as the bytes which the
//! lowering gives (`texts.rs`), so the programs of `two_code_literals.rs` of cobaltite-interp, read
//! from files, show and write the same bytes in both.

mod common;

use cobaltite_parser::SourceFormat;
use cobaltite_semantics::Dialect;
use common::{check_groups_by, interpreted_by, with_rules, with_source_files};

const NEAR_NEC: &[u8] = b"\x87\x90";
const NEAR_JIS: &[u8] = b"\x81\xE0";
const KOU_NEC: &[u8] = b"\xED\x40";
const KOU_IBM: &[u8] = b"\xFA\x5C";

/// Bytes as a source of [`with_source_files`]: a character for each byte, X'40' (the second byte of
/// 纊 of NEC) as U+0140, and `{folder}` as `@`, the folder of the files.
fn source(parts: &[&[u8]]) -> String {
    let text: String = parts.concat().into_iter().map(|b| if b == b'@' { '\u{140}' } else { char::from(b) }).collect();
    text.replace("{folder}", "@")
}

/// Bytes as what a program shows: a character for each byte.
fn text(parts: &[&[u8]]) -> String {
    parts.concat().into_iter().map(char::from).collect()
}

/// The bytes which the program shows and which it writes to `OUT.TXT`, read in Shift_JIS from a
/// file in `format` with `copybooks`, by Micro Focus on UNIX: in Java the same as in the interpreter.
fn checked(what: &str, source: &str, format: SourceFormat, copybooks: &[(&str, &[u8])]) -> (String, Option<Vec<u8>>) {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    let group = vec![vec![source.to_string()]];
    with_rules(rules, || {
        with_source_files(what, "Shift_JIS", format, copybooks, || {
            check_groups_by(what, &group, &[], Dialect::MicroFocus);
            let here = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-shown-{}", std::process::id()));
            std::fs::create_dir_all(&here).unwrap();
            let shown = interpreted_by(&[source.replace('@', &here.display().to_string())], Dialect::MicroFocus);
            let written = std::fs::read(here.join("OUT.TXT")).ok();
            let _ = std::fs::remove_dir_all(&here);
            (shown, written)
        })
    })
}

/// SOURCE-ENCODING GUID-8D8BB85B, HRLHLHDBCS0ZU902: each literal has the bytes of the source; ≒ of
/// NEC and ≒ of JIS X 0208 are two characters, in VALUE, MOVE, ALL, DISPLAY, WRITE to a LINE
/// SEQUENTIAL file, 88 values, comparisons and a 78 constant, and so are the two codes of 纊.
#[test]
fn literals_keep_the_codes_of_the_source_guid_8d8bb85b_hrlhlhdbcs0zu902() {
    let source = source(&[
        b"IDENTIFICATION DIVISION.\nPROGRAM-ID. TWOCODES.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"{folder}/OUT.TXT\" ORGANIZATION LINE SEQUENTIAL.\n\
          DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n78 K VALUE '",
        NEAR_JIS,
        b"'.\n01 V PIC X(4) VALUE '",
        NEAR_NEC,
        NEAR_JIS,
        b"'.\n01 W PIC X(2).\n    88 IS-NEC VALUE '",
        NEAR_NEC,
        b"'.\n    88 IS-JIS VALUE '",
        NEAR_JIS,
        b"'.\n01 A PIC X(4).\n01 G PIC X(4) VALUE '",
        KOU_NEC,
        KOU_IBM,
        b"'.\nPROCEDURE DIVISION.\n    DISPLAY V\n    DISPLAY '",
        NEAR_JIS,
        b"'\n    MOVE '",
        NEAR_NEC,
        b"' TO W\n    IF IS-NEC DISPLAY 'NEC' END-IF\n    IF IS-JIS DISPLAY 'JIS' END-IF\n    IF W = '",
        NEAR_JIS,
        b"' DISPLAY 'SAME' ELSE DISPLAY 'DIFFERENT' END-IF\n    MOVE ALL '",
        NEAR_JIS,
        b"' TO A\n    DISPLAY A\n    DISPLAY K\n    DISPLAY G\n    OPEN OUTPUT F\n    WRITE R FROM '",
        NEAR_NEC,
        KOU_IBM,
        KOU_NEC,
        b"'\n    CLOSE F\n    STOP RUN.\n",
    ]);
    let expected = text(&[NEAR_NEC, NEAR_JIS, b"\n", NEAR_JIS, b"\nNEC\nDIFFERENT\n", NEAR_JIS, NEAR_JIS, b"\n", NEAR_JIS, b"\n", KOU_NEC, KOU_IBM, b"\n"]);
    assert_eq!(checked("two-codes-free", &source, SourceFormat::FREE, &[]), (expected, Some([NEAR_NEC, KOU_IBM, KOU_NEC, b"\n"].concat())));
}

/// GUID-8D8BB85B, HRLHLHDBCS0ZU902: the codes hold through a literal continued from column 72 (each
/// piece its own; Micro Focus cuts the line at column 72 in bytes), a copybook, and a literal which
/// COPY REPLACING puts into a copybook (that of the program).
#[test]
fn codes_through_continuation_copy_and_replacing_guid_8d8bb85b() {
    let source = source(&[
        b"       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TWOCODES.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n",
        b"       01 C PIC X(50) VALUE 'A",
        NEAR_NEC,
        &[b'B'; 41],
        b"\n      -    '",
        NEAR_JIS,
        b"C'.\n           COPY BOOK.\n           COPY BK2 REPLACING ==:V:== BY =='",
        NEAR_JIS,
        b"'==.\n       PROCEDURE DIVISION.\n           DISPLAY C.\n           DISPLAY D.\n           DISPLAY E.\n           STOP RUN.\n",
    ]);
    let book = [b"       01 D PIC X(4) VALUE '", KOU_NEC, KOU_IBM, b"'.\n"].concat();
    let copybooks: [(&str, &[u8]); 2] = [("BOOK.cpy", &book), ("BK2.cpy", b"       01 E PIC X(2) VALUE :V:.\n")];
    let expected = text(&[b"A", NEAR_NEC, &[b'B'; 40], NEAR_JIS, b"C    \n", KOU_NEC, KOU_IBM, b"\n", NEAR_JIS, b"\n"]);
    assert_eq!(checked("two-codes-fixed", &source, SourceFormat::FIXED, &copybooks), (expected, None));
}
