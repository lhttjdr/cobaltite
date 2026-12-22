//! Names which a program gives, of programs (CALL, CANCEL, HRLHLHPDF902 ENTRY), methods (INVOKE,
//! HRLHLHOOXT07 METHOD-ID) and files (ASSIGN), in a source read in Shift_JIS or EUC-JP, in Java. A
//! literal has the bytes of its characters in the encoding of the source, and so has an item to
//! which one was moved (prnals 8.11 of Server Express 2.0: the name is the characters of the run
//! unit), so the name is those bytes read in it. A literal is read when the program is translated;
//! an item when it runs, by `Cobol.nameOf`, which reads as `decode_strict_with` of cobaltite-core:
//! `decoders_are_those_of_cobaltite_core` compares the two for every sequence of one and two bytes,
//! and of three in EUC-JP.
//!
//! The programs and what they show are those of `run_time_names_in_source_encoding.rs` of
//! cobaltite-interp, by which the interpreter does the same.

mod common;

use cobaltite_semantics::Dialect;
use common::{java_main, java_shown, translated_together, with_encoding, with_rules};

const ENCODINGS: [&str; 2] = ["Shift_JIS", "EUC-JP"];

/// What the programs show in Java, the first of them started, and why it failed, with the sources
/// read in `encoding`, with Micro Focus on UNIX.
fn shown(what: &str, sources: &[&str], encoding: &str) -> String {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Unix);
    let group = vec![sources.iter().map(|s| s.to_string()).collect::<Vec<_>>()];
    let what = format!("{what}-{}", encoding.replace(['-', '_'], ""));
    with_rules(rules, || with_encoding(encoding, || java_shown(&what, &group, Dialect::MicroFocus))).remove(0)
}

const CALLED: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"日本語\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C PIC 9 VALUE 0.\n\
                      PROCEDURE DIVISION.\n    ADD 1 TO C\n    DISPLAY \"IN \" C\n    GOBACK.\nENTRY \"入口\".\n    DISPLAY \"ENTRY\"\n    GOBACK.\n\
                      END PROGRAM \"日本語\".\n";

fn caller(data: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC X(20) VALUE \"日本語\".\n\
         01 E PIC X(20) VALUE \"入口\".\n{data}\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM MAIN.\n"
    )
}

/// HRLHLHPDF902: CALL of a literal or an item with the Japanese PROGRAM-ID and ENTRY name finds them, in
/// Shift_JIS and EUC-JP; CANCEL of the name makes the next CALL find the program in its initial state.
#[test]
fn call_and_cancel_japanese_programs_hrlhlhpdf902() {
    let statements = "    CALL \"日本語\"\n    CALL N\n    CALL \"入口\"\n    CALL E\n    CANCEL \"日本語\"\n    CALL N\n    CANCEL N\n    CALL \"日本語\"";
    for encoding in ENCODINGS {
        assert_eq!(shown("names-call", &[&caller("", statements), CALLED], encoding), "IN 1\nIN 2\nENTRY\nENTRY\nIN 1\nIN 1\n", "{encoding}");
    }
}

/// A name in an item with bytes which are no character of the encoding is refused when the program
/// runs, with the item and the bytes, before CALL or CANCEL looks for a program; in a literal it is
/// refused when the program is translated.
#[test]
fn names_with_bytes_of_no_character_are_refused() {
    let shown_euc = shown("names-bad", &[&caller("", "    MOVE X\"8EFF\" TO N\n    CANCEL N\n    DISPLAY \"AFTER\""), CALLED], "EUC-JP");
    let expected = "not supported: the name of the program in N: bytes X'8EFF' at offset 0 are no character of EUC-JP, the encoding in which the source is read";
    assert!(shown_euc.contains(expected) && !shown_euc.contains("AFTER"), "{shown_euc}");
    let shown_sjis = shown("names-bad", &[&caller("", "    DISPLAY \"BEFORE\"\n    MOVE X\"81FD\" TO N\n    CALL N\n    DISPLAY \"AFTER\""), CALLED], "Shift_JIS");
    let expected = "not supported: the name of the program in N: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(shown_sjis.starts_with("BEFORE\n") && shown_sjis.contains(expected) && !shown_sjis.contains("AFTER"), "{shown_sjis}");
    let errors = with_encoding("Shift_JIS", || translated_together(&[caller("", "    CALL X\"81FD\""), CALLED.to_string()], Dialect::MicroFocus)).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("CALL X'81FD': bytes X'81FD' at offset 0 are no character of Shift_JIS")), "{errors:?}");
}

/// [MF] METHOD-ID with a Japanese literal (HRLHLHOOXT07): INVOKE with that literal, or an item which has it,
/// finds the method; with bytes of no character it is refused.
#[test]
fn invoke_japanese_method_hrlhlhooxt07() {
    let method = |name: &str, statements: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let class = format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         CLASS-OBJECT.\n{}END CLASS-OBJECT.\nOBJECT.\n{}END OBJECT.\nEND CLASS Account.\n",
        method("作成", "    DISPLAY \"MADE\""),
        method("入金", "    DISPLAY \"DEPOSIT\""),
    );
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 M PIC X(10) VALUE \"入金\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    for encoding in ENCODINGS {
        let statements = "    INVOKE Account \"作成\"\n    INVOKE Account \"new\" RETURNING A\n    INVOKE A \"入金\"\n    INVOKE A M";
        assert_eq!(shown("names-invoke", &[&client(statements), &class], encoding), "MADE\nDEPOSIT\nDEPOSIT\n", "{encoding}");
    }
    let statements = "    INVOKE Account \"new\" RETURNING A\n    MOVE X\"81FD\" TO M\n    INVOKE A M";
    let shown = shown("names-invoke-bad", &[&client(statements), &class], "Shift_JIS");
    let expected = "not supported: the name of the method in M: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(shown.contains(expected), "{shown}");
}

fn writer(select: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO {select} FILE STATUS S.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 V PIC X(200).\n\
         PROCEDURE DIVISION.\n{statements}\n    OPEN OUTPUT F\n    DISPLAY S\n    WRITE R FROM \"abc\"\n    CLOSE F\n    STOP RUN.\n"
    )
}

/// The Japanese name of a file in ASSIGN, a literal or an item (BKFHFHNAMEU002), on UNIX: its bytes go
/// to the file system as the program has them, as in the interpreter. Java gives a name to the file
/// system as characters, which the JVM makes bytes in its encoding of file names (UTF-8 here): a
/// program in UTF-8 opens the file of those characters; one in Shift_JIS or EUC-JP is refused, as
/// Java would open a file of other bytes. Bytes which are no character are refused too.
#[test]
fn assign_japanese_file_names_bkfhfhnameu002() {
    for encoding in ["UTF-8", "Shift_JIS", "EUC-JP"] {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("names-files-{}-{}", encoding.replace('-', "_"), std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("日本")).unwrap();
        let file = dir.join("日本").join("データ.txt");
        let select = format!("\"{}\"", file.display().to_string().replace('\\', "/"));
        let other = dir.join("日本").join("帳票.txt");
        let moved = format!("    MOVE \"{}\" TO V", other.display().to_string().replace('\\', "/"));
        let by_literal = shown("names-assign", &[&writer(&select, "")], encoding);
        let by_item = shown("names-assign", &[&writer("V", &moved)], encoding);
        if encoding == "UTF-8" {
            assert_eq!((by_literal.as_str(), by_item.as_str()), ("00\n", "00\n"));
            assert_eq!((std::fs::read(&file).unwrap(), std::fs::read(&other).unwrap()), (b"abc".to_vec(), b"abc".to_vec()));
        } else {
            let refused = "whose bytes go to the file system of UNIX as the program has them";
            assert!(by_literal.contains(refused) && by_literal.contains("not supported in Java: the name to which the file F is assigned"), "{by_literal}");
            assert!(by_item.contains(refused) && by_item.contains("which the JVM makes bytes in UTF-8"), "{by_item}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    let shown = shown("names-assign-bad", &[&writer("V", "    MOVE X\"81FD\" TO V")], "Shift_JIS");
    let expected = "not supported: the name to which the file F is assigned: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(shown.contains(expected), "{shown}");
}

/// SORT USING and GIVING (BKFHFHNAMEU002 for the names) open their files as OPEN does: on UNIX a
/// Japanese name of a program in UTF-8 is the file of those characters; one in Shift_JIS or EUC-JP
/// is refused on a JVM in UTF-8, never a file of other bytes.
#[test]
fn sort_files_with_japanese_names_bkfhfhnameu002() {
    for encoding in ["UTF-8", "Shift_JIS", "EUC-JP"] {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("names-sort-{}-{}", encoding.replace('-', "_"), std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("日本")).unwrap();
        let (from, to) = (dir.join("日本").join("入力.dat"), dir.join("日本").join("出力.dat"));
        std::fs::write(&from, b"cbaabc").unwrap();
        let path = |p: &std::path::Path| p.display().to_string().replace('\\', "/");
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT I ASSIGN TO \"{}\".\n\
             SELECT O ASSIGN TO \"{}\".\n    SELECT W ASSIGN TO \"work\".\nDATA DIVISION.\nFILE SECTION.\nFD I.\n01 IR PIC X(3).\nFD O.\n01 OUT-R PIC X(3).\n\
             SD W.\n01 WR PIC X(3).\nPROCEDURE DIVISION.\n    SORT W ON ASCENDING KEY WR USING I GIVING O\n    DISPLAY \"SORTED\"\n    STOP RUN.\n",
            path(&from),
            path(&to)
        );
        let sorted = shown("names-sort", &[&source], encoding);
        if encoding == "UTF-8" {
            assert_eq!(sorted, "SORTED\n");
            assert_eq!(std::fs::read(&to).unwrap(), b"abccba");
        } else {
            let refused = "not supported in Java: the name to which the file I is assigned";
            assert!(sorted.contains(refused) && sorted.contains("whose bytes go to the file system of UNIX") && !sorted.contains("SORTED"), "{sorted}");
            assert!(!to.exists());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// On UNIX the value of an environment variable which gives the place of a file (dd_ of Micro Focus,
/// BKFHFHNAMEU002) goes to the file system as its bytes; Java has it as characters of the encoding of
/// file names of the JVM, so a value with bytes which are no character of it is refused.
#[cfg(unix)]
#[test]
fn environment_values_with_bytes_of_no_character_are_refused_bkfhfhnameu002() {
    use std::os::unix::ffi::OsStringExt;
    let value = std::ffi::OsString::from_vec(b"/tmp/\x81\xFD".to_vec());
    let shown = common::with_env("dd_JPBAD", value, || shown("names-env-bad", &[&writer("\"JPBAD/x.txt\"", "")], "UTF-8"));
    let expected = "not supported in Java: the value of the environment variable dd_JPBAD, which gives the file";
    assert!(shown.contains(expected) && shown.contains("has bytes which are no character of UTF-8"), "{shown}");
}

/// `Cobol.nameOf` reads as `decode_strict_with` of cobaltite-core, which is the WHATWG encoding
/// standard of encoding_rs: the same characters, or the same bytes refused at the same offset, for
/// every byte, every two bytes after one of Shift_JIS or EUC-JP which can begin a character, every
/// three of EUC-JP after X'8F', and sequences of UTF-8 at the bounds of each byte.
#[test]
fn decoders_are_those_of_cobaltite_core() {
    let mut cases: Vec<(&str, Vec<u8>)> = Vec::new();
    for decoder in ["Shift_JIS", "EUC-JP", "UTF-8", "ISO-8859-1", "US-ASCII"] {
        cases.extend((0..=255u8).map(|b| (decoder, vec![b])));
        cases.extend((0..=255u8).map(|b| (decoder, vec![b'A', b, b'B'])));
    }
    for decoder in ["Shift_JIS", "EUC-JP", "UTF-8"] {
        cases.extend((0x80..=0xFFu8).flat_map(|a| (0..=255u8).map(move |b| (decoder, vec![a, b]))));
    }
    cases.extend((0xA1..=0xFEu8).flat_map(|a| (0..=255u8).map(move |b| ("EUC-JP", vec![0x8F, a, b]))));
    cases.extend((0..=255u8).map(|b| ("EUC-JP", vec![0x8F, b])));
    let bounds = [0x00, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0xC0, 0xFF];
    for a in 0xE0..=0xF7u8 {
        for b in bounds {
            cases.extend((0..=255u8).map(|c| ("UTF-8", vec![a, b, c])));
            for c in [0x7F, 0x80, 0xBF, 0xC0] {
                cases.extend(bounds.iter().map(|&d| ("UTF-8", vec![a, b, c, d])));
            }
        }
    }
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02X}")).collect::<String>();
    let expected: String = cases
        .iter()
        .map(|(decoder, bytes)| match cobaltite_core::util::decode_strict_with(bytes, Some(decoder)) {
            Ok(text) => format!("={}\n", hex(text.as_bytes())),
            Err(e) => format!("!not supported: N: {e}, the encoding in which the source is read\n"),
        })
        .collect();
    let input: String = cases.iter().map(|(decoder, bytes)| format!("{decoder}\t{}\n", hex(bytes))).collect();
    let out = java_main("names-decoders", "NameCheck", NAME_CHECK, input.as_bytes());
    let out = String::from_utf8(out).unwrap();
    let wrong: Vec<String> = cases
        .iter()
        .zip(expected.lines().zip(out.lines()))
        .filter(|(_, (a, b))| a != b)
        .take(20)
        .map(|((decoder, bytes), (a, b))| format!("{decoder} {}: {a}, but in Java {b}", hex(bytes)))
        .collect();
    assert!(wrong.is_empty() && out.lines().count() == cases.len(), "{} of {} lines:\n{}", out.lines().count(), cases.len(), wrong.join("\n"));
}

/// Reads lines of a decoder and bytes in hexadecimal, and writes for each what `Cobol.nameOf` makes of them.
const NAME_CHECK: &str = r#"
import java.io.*;
import java.nio.charset.StandardCharsets;

public class NameCheck {
    public static void main(String[] args) throws IOException {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.ISO_8859_1));
        StringBuilder out = new StringBuilder();
        String digits = "0123456789ABCDEF";
        String line;
        while ((line = in.readLine()) != null) {
            String[] parts = line.split("\t", -1);
            StringBuilder chars = new StringBuilder();
            for (int i = 0; i < parts[1].length(); i += 2) {
                chars.append((char) Integer.parseInt(parts[1].substring(i, i + 2), 16));
            }
            try {
                String name = Cobol.nameOf(chars.toString(), parts[0], parts[0], "N");
                out.append('=');
                for (byte b : name.getBytes(StandardCharsets.UTF_8)) {
                    out.append(digits.charAt((b >> 4) & 15)).append(digits.charAt(b & 15));
                }
            } catch (IllegalStateException e) {
                out.append('!').append(e.getMessage());
            }
            out.append('\n');
        }
        System.out.write(out.toString().getBytes(StandardCharsets.UTF_8));
        System.out.flush();
    }
}
"#;
