//! `cobaltite format` (docs/using/formatter.md): what it refuses, and the checks every result has to
//! pass, the same tree (but for layout) and the same result when formatted again.
//!
//! The cobol85 test suite (CCVS85, by NIST) is taken from the Java project, found via
//! `KOOPA_JAVA` or as a `koopa` folder next to one of this crate's ancestors. By default every
//! tenth file is formatted; `COBALTITE_GOLDEN=full` formats all.

mod parallel;

use std::path::{Path, PathBuf};

use cobaltite_cli::format::{difference, encode_keeping, format_bytes, format_text, format_text_with, shape, LetterCase, Refusal, Style};
use cobaltite_cobol::util::{char_width_in_columns, width_in_columns};
use cobaltite_parser::{CobolParser, Dialect, ParserConfig, SourceFormat};

fn java_root() -> PathBuf {
    if let Ok(base) = std::env::var("KOOPA_JAVA") {
        return PathBuf::from(base);
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in here.ancestors() {
        let candidate = dir.join("koopa");
        if candidate.join("testsuite").is_dir() && candidate.join("src").is_dir() {
            return candidate;
        }
    }
    panic!("cannot find the Java koopa project; set KOOPA_JAVA");
}

fn full() -> bool {
    std::env::var("COBALTITE_GOLDEN").map(|v| v == "full").unwrap_or(false)
}

fn parser(config: ParserConfig) -> CobolParser {
    CobolParser::new(config).unwrap()
}

/// A parser of fixed format for each thread of [`parallel::each`], all with the same grammars.
fn fixed_parsers() -> impl Fn() -> CobolParser + Sync {
    move || CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..ParserConfig::default() }).unwrap()
}

/// What formatting one file of the suite gave, for [`cobol85`].
enum Outcome {
    Formatted { changed: bool, failure: Option<String> },
    Refused(String),
    Failed(String),
}

fn fixed() -> CobolParser {
    parser(ParserConfig::default())
}

/// One fixed-format line: the text from column `col` on, and the identification area at column
/// 73 if it is not empty.
fn at(seq: usize, col: usize, text: &str, ident: &str) -> String {
    let mut s = format!("{:06} ", seq);
    while s.chars().count() < col - 1 {
        s.push(' ');
    }
    s.push_str(text);
    if !ident.is_empty() {
        let w = width_in_columns(&s);
        if w < 72 {
            s.push_str(&" ".repeat((72 - w) as usize));
        }
        s.push_str(ident);
    }
    s.push_str("\r\n");
    s
}

/// The characters of a line past column 72, where only the identification area is.
fn beyond_72(line: &str) -> String {
    let mut col = 0;
    let mut out = String::new();
    for c in line.chars() {
        col += char_width_in_columns(c);
        if col > 72 {
            out.push(c);
        }
    }
    out
}

/// A program in fixed format: the divisions in their columns and the procedure division given.
fn program_with(env: &[(usize, &str)], proc: &[(usize, &str)]) -> String {
    let mut lines: Vec<(char, usize, &str)> = vec![(' ', 8, "IDENTIFICATION DIVISION."), (' ', 8, "PROGRAM-ID. FMT.")];
    for (col, text) in env {
        lines.push((' ', *col, text));
    }
    lines.extend([
        (' ', 8, "DATA DIVISION."),
        (' ', 8, "WORKING-STORAGE SECTION."),
        (' ', 8, "01 A PIC X(4)."),
        (' ', 8, "01 B PIC X(4)."),
        ('*', 8, "A COMMENT LINE"),
        (' ', 8, "PROCEDURE DIVISION."),
    ]);
    for (col, text) in proc {
        lines.push((' ', *col, text));
    }
    let mut out = String::new();
    for (i, (ind, col, text)) in lines.into_iter().enumerate() {
        let seq = (i + 1) * 100;
        let mut s = format!("{:06}{}", seq, ind);
        if ind == ' ' {
            while s.chars().count() < col - 1 {
                s.push(' ');
            }
        }
        s.push_str(text);
        let w = width_in_columns(&s);
        if w < 72 {
            s.push_str(&" ".repeat((72 - w) as usize));
        }
        s.push_str("FMT\r\n");
        out.push_str(&s);
    }
    out
}

fn program(proc: &[(usize, &str)]) -> String {
    program_with(&[], proc)
}

/// A file already laid out stays as it is.
#[test]
fn a_fixed_file_already_laid_out_stays_as_it_is() {
    let parser = fixed();
    let text = program(&[(12, "MOVE A TO B."), (12, "DISPLAY B."), (12, "STOP RUN.")]);
    assert_eq!(format_text(&parser, None, &text).as_deref(), Ok(text.as_str()));
    // A byte order mark, and Ctrl-Z at the end, stay where they are.
    for (before, after) in [(&b"\xEF\xBB\xBF"[..], &b""[..]), (b"", b"\x1A"), (b"\xEF\xBB\xBF", b"\x1A\r\n\x1A")] {
        let bytes = [before, text.as_bytes(), after].concat();
        assert_eq!(format_bytes(&parser, None, &bytes, None, true), Ok(bytes.clone()));
    }
}

/// A file which begins with the byte order mark of UTF-8 is UTF-8 also where the sources are Shift_JIS, as the
/// parser reads it (SOURCE-ENCODING is overridden by the mark, GUID-8D8BB85B of Visual COBOL 11.0): laid out in
/// UTF-8 and written back with the mark, its bytes as they were.
#[test]
fn a_byte_order_mark_keeps_utf8_under_shift_jis_guid_8d8bb85b() {
    let parser = fixed();
    let text = program(&[(12, "DISPLAY \"\u{6F22}\u{5B57}\"."), (12, "STOP RUN.")]);
    let bytes = [&b"\xEF\xBB\xBF"[..], text.as_bytes()].concat();
    assert_eq!(format_bytes(&parser, None, &bytes, Some("Shift_JIS"), true), Ok(bytes.clone()));
}

/// A file which begins with the byte order mark of UTF-16 (X'FFFE', X'FEFF') would be UTF-16 for Micro Focus
/// (SOURCE-ENCODING, GUID-8D8BB85B of Visual COBOL 11.0): under another encoding it is refused, naming the mark, as
/// the parser refuses it, and nothing is written.
#[test]
fn a_utf16_byte_order_mark_is_refused_guid_8d8bb85b() {
    let parser = fixed();
    let text = program(&[(12, "DISPLAY \"A\"."), (12, "STOP RUN.")]);
    for (mark, name, hex) in [(&b"\xFF\xFE"[..], "UTF-16LE", "FFFE"), (&b"\xFE\xFF"[..], "UTF-16BE", "FEFF")] {
        let bytes = [mark, text.as_bytes()].concat();
        for encoding in [None, Some("Shift_JIS")] {
            match format_bytes(&parser, None, &bytes, encoding, true) {
                Err(Refusal::NotEncoded(why)) => assert!(
                    why.starts_with(&format!("not supported: the file begins with X'{hex}', the byte order mark of {name}, which makes it {name} for Micro Focus (SOURCE-ENCODING, GUID-8D8BB85B)")),
                    "{why}"
                ),
                other => panic!("{name} {encoding:?}: {other:?}"),
            }
        }
    }
}

/// A file of Shift_JIS is written back in Shift_JIS, its bytes as they were.
#[test]
fn shift_jis_stays_shift_jis() {
    let parser = fixed();
    let text = program(&[(12, "DISPLAY \"\u{3042}\u{3044}\"."), (12, "STOP RUN.")]);
    let bytes = cobaltite_core::util::encode_with(&text, Some("Shift_JIS")).unwrap();
    assert_ne!(bytes, text.as_bytes());
    assert_eq!(format_bytes(&parser, None, &bytes, Some("Shift_JIS"), true), Ok(bytes.clone()));
    // Bytes which are no characters of the encoding cannot be written back as they were.
    let mut broken = text.into_bytes();
    let at = broken.iter().position(|&b| b == b'"').unwrap() + 1;
    broken.insert(at, 0xFF);
    let line = 1 + broken[..at].iter().filter(|&&b| b == b'\n').count();
    let refused = |how: String| Err(Refusal::NotEncoded(how));
    assert_eq!(format_bytes(&parser, None, &broken, None, true), refused(format!("its bytes X'FF' on line {line} are no character of UTF-8")));
    // EUC-JP read as Shift_JIS: B4, C1 and BB are half-width katakana there, and FA, which begins a
    // character, is none before the quote (cobaltite_parser::bad_bytes).
    let euc = program(&[(12, "DISPLAY \"\u{6F22}\u{5B57}\"."), (12, "STOP RUN.")]);
    let bytes = cobaltite_core::util::encode_with(&euc, Some("EUC-JP")).unwrap();
    let line = 1 + euc[..euc.find('\u{6F22}').unwrap()].matches('\n').count();
    assert_eq!(format_bytes(&parser, None, &bytes, Some("Shift_JIS"), true), refused(format!("its bytes X'FA' on line {line} are no character of Shift_JIS")));
    // Shift_JIS read as UTF-8 has four, one for each byte: the first is named.
    let sjis = cobaltite_core::util::encode_with(&euc, Some("Shift_JIS")).unwrap();
    assert_eq!(format_bytes(&parser, None, &sjis, None, true), refused(format!("its bytes X'8A' on line {line} and 3 more are no character of UTF-8")));
}

/// Characters which Shift_JIS (CP932) has two codes for keep the code of the file: ≒ is X'8790'
/// (NEC row 13) and X'81E0' (JIS X 0208), 纊 X'ED40' (NEC-selected IBM extension) and X'FA5C'
/// (IBM extension). For Micro Focus the two codes are two characters (HRLHLHDBCS01S007 of Visual
/// COBOL; T0273 S4), so the formatter writes back the codes of the file in their order, in
/// literals and in comments, also where the layout moves them. The bytes are those of the same
/// file with other characters of two bytes in their places (あいうえ), formatted, with the codes
/// put back.
#[test]
fn two_code_characters_of_shift_jis_keep_their_codes() {
    let parser = fixed();
    let sjis = Some("Shift_JIS");
    let text = program(&[(12, "DISPLAY \"\u{3042}\"."), (14, "DISPLAY   \"X\u{3044}\" ."), (12, "STOP RUN.")]).replace("A COMMENT LINE", "A COMMENT \u{3046}\u{3048}");
    let placeholders = cobaltite_core::util::encode_with(&text, sjis).unwrap();
    // X'82A0' X'82A2' X'82A4' X'82A6': あ い う え.
    let with = |bytes: &[u8], codes: [&[u8]; 4]| {
        let mut out = bytes.to_vec();
        for (i, code) in codes.iter().enumerate() {
            let place = [0x82, 0xA0 + 2 * i as u8];
            let at = out.windows(2).position(|w| w == place).unwrap();
            out[at..at + 2].copy_from_slice(code);
        }
        out
    };
    let laid_out = format_bytes(&parser, None, &placeholders, sjis, true).unwrap();
    assert_ne!(laid_out, placeholders, "the layout has to move them");
    let (near_nec, near_jis, kou_nec, kou_ibm): (&[u8], &[u8], &[u8], &[u8]) = (b"\x87\x90", b"\x81\xE0", b"\xED\x40", b"\xFA\x5C");
    for codes in [
        // X'8790' alone, X'81E0' alone, both in one file, and 纊 in both codes in a comment.
        [near_nec, near_nec, b"\x82\xA4", b"\x82\xA6"],
        [near_jis, near_jis, b"\x82\xA4", b"\x82\xA6"],
        [near_nec, near_jis, b"\x82\xA4", b"\x82\xA6"],
        [near_jis, near_nec, kou_ibm, kou_nec],
        [b"\x82\xA0", b"\x82\xA2", kou_nec, kou_ibm],
    ] {
        let file = with(&placeholders, codes);
        let formatted = format_bytes(&parser, None, &file, sjis, true);
        assert_eq!(formatted, Ok(with(&laid_out, codes)), "{codes:02X?}");
        // Formatted again, it stays as it is.
        let again = formatted.unwrap();
        assert_eq!(format_bytes(&parser, None, &again, sjis, true), Ok(again.clone()));
    }
}

/// Where the characters with two codes of the result are not those of the file, one after the
/// other, their codes are not known, and the file is refused as a defect of the formatter
/// (HRLHLHDBCS01S007; T0273 S4).
#[test]
fn two_code_characters_changed_by_the_result_are_refused() {
    let sjis = Some("Shift_JIS");
    let kept: [(char, &[u8]); 2] = [('\u{2252}', b"\x87\x90"), ('\u{7E8A}', b"\xFA\x5C")];
    assert_eq!(encode_keeping("A\u{2252}B\u{7E8A}", sjis, &kept), Ok(b"A\x87\x90B\xFA\x5C".to_vec()));
    let changed = |how: &str| Err(Refusal::Changed(how.into()));
    assert_eq!(
        encode_keeping("\u{7E8A}\u{2252}", sjis, &kept),
        changed("character 1 of those which Shift_JIS has more than one code for is '≒' in the file and '纊' in the result")
    );
    assert_eq!(encode_keeping("\u{2252}", sjis, &kept), changed("the result has 1 characters which Shift_JIS has more than one code for, the file 2"));
    // One which the file has not: no code is known for it.
    assert_eq!(encode_keeping("\u{2252}\u{7E8A}\u{2160}", sjis, &kept), Err(Refusal::NotEncoded("'Ⅰ' of the result is not a character of Shift_JIS".into())));
}

/// What cannot be parsed, and what the parser did not understand, is not formatted
/// (docs/using/formatter.md, "Guarantees").
#[test]
fn what_is_not_understood_is_refused() {
    let parser = fixed();
    let broken = "000100 IDENTIFICATION DIVISION.\r\n000200 PROGRAM-ID FMT FMT FMT.\r\n000300 (((\r\n";
    let refusal = format_text(&parser, None, broken).unwrap_err();
    assert!(matches!(refusal, Refusal::NotParsed(_) | Refusal::NotUnderstood(_)), "{refusal}");
    let unknown = program(&[(12, "FROBNICATE A WITH B."), (12, "STOP RUN.")]);
    let refusal = format_text(&parser, None, &unknown).unwrap_err();
    assert!(matches!(refusal, Refusal::NotParsed(ref why) if why.starts_with("9:")), "{refusal}");
    // Skipped text, as in RL302M of the cobol85 suite.
    let skipped = unknown_entry();
    match format_text(&parser, None, &skipped) {
        Err(Refusal::NotUnderstood(places)) => assert_eq!(places, ["6:12 \"FROBNICATE\""]),
        other => panic!("{other:?}"),
    }
}

/// A program with an entry of the I-O-CONTROL paragraph which the parser does not know.
fn unknown_entry() -> String {
    program_with(
        &[(8, "ENVIRONMENT DIVISION."), (8, "INPUT-OUTPUT SECTION."), (8, "I-O-CONTROL."), (12, "FROBNICATE.")],
        &[(12, "STOP RUN.")],
    )
}

/// The comparison of the trees finds a change of what the program says, but not one of layout.
#[test]
fn the_comparison_finds_changes() {
    let parser = fixed();
    let shape_of = |text: &str| shape(parser.parse_text(None, text).tree.as_ref().unwrap());
    let one = shape_of(&program(&[(12, "MOVE A TO B."), (12, "STOP RUN.")]));
    let layout = shape_of(&program(&[(12, "MOVE    A  TO B."), (12, "STOP RUN.")]));
    assert_eq!(difference(&one, &layout), None);
    let swapped = shape_of(&program(&[(12, "MOVE B TO A."), (12, "STOP RUN.")]));
    let how = difference(&one, &swapped).unwrap();
    assert!(how.contains("\"A\" became \"B\""), "{how}");
    // A comment is part of it, so that none gets lost.
    let commented = shape_of(&program_with(&[], &[(12, "MOVE A TO B."), (12, "STOP RUN.")]).replace("000900     MOVE", "000900*A COMMENT\r\n000900     MOVE"));
    assert!(difference(&one, &commented).is_some());
    // The sequence numbers are not: renumbering them is an option.
    let renumbered = shape_of(&program(&[(12, "MOVE A TO B."), (12, "STOP RUN.")]).replace("000900", "123456"));
    assert_eq!(difference(&one, &renumbered), None);
}

/// Areas A and B, single spaces, no spaces before periods and the punctuation, the sequence
/// and identification areas kept, and comment and debugging lines as they were.
#[test]
fn fixed_format_lays_out_the_areas() {
    let parser = fixed();
    let ident = |body: &str, id: &str| {
        let mut s = body.to_string();
        let w = s.chars().count();
        if w < 72 {
            s.push_str(&" ".repeat(72 - w));
        }
        s.push_str(id);
        s.push_str("\r\n");
        s
    };
    let input = [
        "000100  IDENTIFICATION   DIVISION .\r\n".to_string(),
        ident("000200   PROGRAM-ID.   FMT .", "ID1"),
        at(300, 8, "AUTHOR.   Someone  .", ""),
        at(400, 8, "DATA   DIVISION .", ""),
        at(500, 8, "WORKING-STORAGE   SECTION.", ""),
        ident("000600     01    A    PIC  X(4)  .", "ID2"),
        "000700                    05   B   PIC   X(2) .\r\n".to_string(),
        "000800*  a comment line,  as it was\r\n".to_string(),
        "000900/PAGE\r\n".to_string(),
        "001000D     DISPLAY   A.\r\n".to_string(),
        at(1100, 8, "PROCEDURE   DIVISION .", ""),
        "001200     MOVE   A    TO    B .\r\n".to_string(),
        "001250     DISPLAY  A  *>  keep   this\r\n".to_string(),
        at(1300, 12, "STOP   RUN .", ""),
        "001400     END PROGRAM FMT .\r\n".to_string(),
    ]
    .concat();
    let got = format_text(&parser, None, &input).unwrap();
    let expected = [
        "000100 IDENTIFICATION DIVISION.\r\n".to_string(),
        ident("000200 PROGRAM-ID. FMT.", "ID1"),
        at(300, 8, "AUTHOR. Someone.", ""),
        at(400, 8, "DATA DIVISION.", ""),
        at(500, 8, "WORKING-STORAGE SECTION.", ""),
        ident("000600 01 A PIC X(4).", "ID2"),
        at(700, 12, "05 B PIC X(2).", ""),
        "000800*  a comment line,  as it was\r\n".to_string(),
        "000900/PAGE\r\n".to_string(),
        "001000D     DISPLAY   A.\r\n".to_string(),
        at(1100, 8, "PROCEDURE DIVISION.", ""),
        at(1200, 12, "MOVE A TO B.", ""),
        at(1250, 12, "DISPLAY A *>  keep   this", ""),
        at(1300, 12, "STOP RUN.", ""),
        at(1400, 8, "END PROGRAM FMT.", ""),
    ]
    .concat();
    assert_eq!(got, expected);
}

/// Long lines are broken between tokens at column 72; the new line starts in area B with a blank
/// sequence area.
#[test]
fn long_lines_are_broken_between_tokens() {
    let parser = fixed();
    // In area A of the source (column 8) the statement ends at column 72; in area B, where it
    // belongs, it would end at 76.
    let line = format!("DISPLAY \"{}\" \"{}\".", "A".repeat(39), "B".repeat(12));
    let input = program(&[(8, &line), (12, "STOP RUN.")]);
    let got = format_text(&parser, None, &input).unwrap();
    // DISPLAY is columns 12 to 18; the first literal of 42 columns ends at 61; the second, with
    // its period, would end at 76, so it starts the next line in area B.
    let expected = [
        program(&[]),
        at(900, 12, &format!("DISPLAY \"{}\"", "A".repeat(39)), "FMT"),
        format!("{}\"{}\".\r\n", " ".repeat(14), "B".repeat(12)),
        at(1000, 12, "STOP RUN.", "FMT"),
    ]
    .concat();
    assert_eq!(got, expected);
    for l in got.lines() {
        assert!(matches!(beyond_72(l).as_str(), "" | "FMT"), "past column 72: {l:?}");
    }
    // Formatting the result again gives it again.
    assert_eq!(format_text(&parser, None, &got).as_deref(), Ok(got.as_str()));
}

/// A literal which does not fit on a line, even in area B, leaves its line as it was.
#[test]
fn a_literal_which_does_not_fit_stays_as_it_was() {
    let parser = fixed();
    let literal = format!("\"{}\".", "X".repeat(60));
    // On its own line starting in area A (column 8): 8 + 62 - 1 = 69, which fits there, but in
    // area B it would end at column 73.
    let input = [at(900, 12, "DISPLAY", ""), format!("{:06} {}\r\n", 1000, literal), at(1100, 12, "STOP RUN.", "")].concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, input);
}

/// `--renumber`: the lines which have numbers are numbered again, the others stay without;
/// a line broken in two gets two numbers.
#[test]
fn renumber() {
    let parser = fixed();
    let line = format!("DISPLAY \"{}\" \"{}\".", "A".repeat(39), "B".repeat(12));
    let input = program(&[(8, &line), (12, "STOP RUN.")]);
    let stop = at(1000, 12, "STOP RUN.", "FMT");
    let input = input.replacen(&stop, &format!("           MOVE A TO B.\r\n{stop}"), 1);
    let style = Style { renumber: Some(10), ..Style::default() };
    let got = format_text_with(&parser, None, &input, &style).unwrap();
    let lines: Vec<&str> = got.lines().collect();
    let mut expected = 10;
    for l in &lines {
        if l.starts_with("           MOVE A TO B.") {
            continue;
        }
        assert_eq!(&l[..6], &format!("{:06}", expected), "{l:?}");
        expected += 10;
    }
    assert_eq!(expected, 120, "the wrapped line and the numbered lines: {got}");
    // Without `--renumber` the numbers are kept.
    let kept = format_text(&parser, None, &input).unwrap();
    assert!(kept.contains("000900") && kept.contains("001000"), "{kept}");
    // A step which passes 999999 is refused.
    let refusal = format_text_with(&parser, None, &input, &Style { renumber: Some(999_999), ..Style::default() }).unwrap_err();
    assert!(matches!(refusal, Refusal::Renumber(_)), "{refusal}");
}

/// Columns are counted as the compiler counts them: a double-byte character takes two.
#[test]
fn double_byte_characters_take_two_columns() {
    let parser = fixed();
    let wide = "あ".repeat(25);
    let line = format!("DISPLAY \"{wide}\" \"x\".");
    let input = program(&[(8, &line), (12, "STOP RUN.")]);
    let got = format_text(&parser, None, &input).unwrap();
    // DISPLAY is columns 12 to 18; the literal of 27 characters is 52 columns, to 71; "x". does
    // not fit after it and starts the next line in area B.
    let expected = [
        program(&[]),
        at(900, 12, &format!("DISPLAY \"{wide}\""), "FMT"),
        format!("{}\"x\".\r\n", " ".repeat(14)),
        at(1000, 12, "STOP RUN.", "FMT"),
    ]
    .concat();
    assert_eq!(got, expected);
    for l in got.lines() {
        assert!(matches!(beyond_72(l).as_str(), "" | "FMT"), "past column 72: {l:?}");
    }
    // In Shift_JIS the bytes are those of the encoding, and the columns are the same.
    let bytes = cobaltite_core::util::encode_with(&input, Some("Shift_JIS")).unwrap();
    let out = format_bytes(&parser, None, &bytes, Some("Shift_JIS"), true).unwrap();
    let want = cobaltite_core::util::encode_with(&expected, Some("Shift_JIS")).unwrap();
    assert_eq!(out, want);
}

/// A program in fixed format whose procedure division has a line with `seq` as its sequence
/// area, if given, the statement written at column 16, and from column `col` a DISPLAY of a literal
/// of `literal` and "x".
fn columns_program(seq: Option<&str>, literal: &str, col: usize) -> String {
    let mut lines = vec![
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. COLS.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 W PIC X(4).", ""),
        at(600, 8, "PROCEDURE DIVISION.", ""),
    ];
    if let Some(seq) = seq {
        lines.push(format!("{seq} {}DISPLAY   W .\r\n", " ".repeat(8)));
    }
    lines.push(at(800, col, &format!("DISPLAY \"{literal}\" \"x\"."), ""));
    lines.push(at(900, 12, "STOP RUN.", ""));
    lines.concat()
}

/// What the formatter makes of [`columns_program`] from column 8 where the columns are bytes: the
/// statement after `seq` in column 12 of the bytes, and the DISPLAY in column 12 with "x" on a line
/// of its own, as it would pass column 72.
fn columns_laid_out(seq: Option<&str>, literal: &str) -> String {
    let mut lines = vec![
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. COLS.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 W PIC X(4).", ""),
        at(600, 8, "PROCEDURE DIVISION.", ""),
    ];
    if let Some(seq) = seq {
        lines.push(format!("{seq} {}DISPLAY W.\r\n", " ".repeat(4)));
    }
    lines.push(at(800, 12, &format!("DISPLAY \"{literal}\""), ""));
    lines.push(plain(15, "\"x\"."));
    lines.push(at(900, 12, "STOP RUN.", ""));
    lines.concat()
}

/// A dialect by name, with Pro*COBOL (its latest version) after `+PRO`, as `ILE+PRO`.
fn dialect_of(name: &str) -> Dialect {
    match name.strip_suffix("+PRO") {
        Some(base) => Dialect::from_name(base).unwrap().with_pro_cobol(Some(cobaltite_grammars::pro_cobol::LATEST)).unwrap(),
        None => Dialect::from_name(name).unwrap(),
    }
}

/// Formats `input` in `encoding` with `dialect` (see [`dialect_of`]), checks that the result is
/// `expected` and stays as it is when formatted again.
fn formats_in(dialect: Option<&str>, encoding: &str, input: &str, expected: &str) {
    let parser = parser(ParserConfig { dialect: dialect.map(dialect_of), ..ParserConfig::default() });
    let bytes = cobaltite_core::util::encode_with(input, Some(encoding)).unwrap();
    let out = format_bytes(&parser, None, &bytes, Some(encoding), true).unwrap_or_else(|r| panic!("{dialect:?} {encoding}: {r}"));
    let decoded = cobaltite_core::util::decode_bytes_with(&out, Some(encoding));
    assert_eq!(decoded, expected, "{dialect:?} {encoding}");
    assert_eq!(format_bytes(&parser, None, &out, Some(encoding), true), Ok(out.clone()), "{dialect:?} {encoding}");
    // The reader of the thread is as it was.
    assert_eq!(cobaltite_core::util::source_encoding(), std::env::var("COBALTITE_ENCODING").ok());
}

/// The formatter counts the columns as the reader does: bytes of the encoding where the dialect
/// counts a column as a byte (`Dialect::counts_bytes`). A katakana of half width is two bytes in
/// EUC-JP, so the sequence area of six columns holds three of them, and a DISPLAY of a literal of
/// 24 moved from column 8 to 12 ends in column 69, after which "x" no longer fits before column 73.
/// - Micro Focus: a half-width katakana of EUC "moves source code" (FLAGEUC, message 1092, Visual
///   COBOL 8.0, HRCDRHCDIRCH); "250 single-byte or 125 double-byte characters" a line
///   (HRLHLHINTR01U999);
/// - IBM: a column is "a byte position within a print line or within a reference format line"
///   (Enterprise COBOL 6.4 Language Reference, SC27-8713-03, glossary, p. 809);
/// - GnuCOBOL: cobc 3.2 measured (docs/evidence/micro-focus.md, euc-halfwidth-kana-columns);
/// - Pro*COBOL: bytes with any dialect, the user's decision of 2026-12-22 (docs/evidence/sql.md,
///   procobol-multibyte-columns): ILE with Pro*COBOL counts bytes, ILE alone does not.
///
/// Without a dialect, and with ILE alone, the columns are those of Koopa, one for a katakana of
/// half width: the DISPLAY with "x" then fits on one line in column 12.
#[test]
fn columns_are_bytes_of_euc_half_width_katakana_where_the_dialect_counts_bytes() {
    let kana = "ｱ".repeat(24);
    for dialect in ["MF", "IBM", "GC", "MF+PRO", "ILE+PRO"] {
        formats_in(Some(dialect), "EUC-JP", &columns_program(Some("ｱｲｳ"), &kana, 8), &columns_laid_out(Some("ｱｲｳ"), &kana));
    }
    let (from_8, at_12) = (columns_program(None, &kana, 8), columns_program(None, &kana, 12));
    formats_in(None, "EUC-JP", &from_8, &at_12);
    formats_in(Some("ILE"), "EUC-JP", &from_8, &at_12);
}

/// The same in UTF-8, whose bytes are the columns of MF, IBM and GC too (docs/evidence/README.md,
/// utf8-source-columns): é has two bytes, so the sequence area holds three, and a literal of 24 é is
/// 48 bytes, after which "x" no longer fits before column 73.
/// - Micro Focus, on indirect evidence: "256 bytes of source when represented in UTF8 encoding"
///   (Visual COBOL 12.0, qEqyn_rdUHZxTI1S~ofKyA) and the glossary, UlZubuEfG3a7MzmmzMWEYg;
/// - IBM: "a byte position" (COBOL for Linux on x86 1.2, SC28-3117-01, p. 648; UTF-8 source,
///   SC28-3118-01, p. 205);
/// - GnuCOBOL: cobc 3.2 measured.
///
/// Without a dialect, and with ILE, é takes one column, and the DISPLAY with "x" fits in column 12.
#[test]
fn columns_are_bytes_of_utf8_where_the_dialect_counts_bytes() {
    let accents = "é".repeat(24);
    for dialect in ["MF", "IBM", "GC"] {
        formats_in(Some(dialect), "UTF-8", &columns_program(Some("ééé"), &accents, 8), &columns_laid_out(Some("ééé"), &accents));
    }
    let (from_8, at_12) = (columns_program(None, &accents, 8), columns_program(None, &accents, 12));
    formats_in(None, "UTF-8", &from_8, &at_12);
    formats_in(Some("ILE"), "UTF-8", &from_8, &at_12);
}

/// The same with § and × of Shift_JIS, two bytes each and one column for Koopa (pages as in
/// [`columns_are_bytes_of_euc_half_width_katakana_where_the_dialect_counts_bytes`]).
#[test]
fn columns_are_bytes_of_shift_jis_section_and_times_where_the_dialect_counts_bytes() {
    let signs = "§×".repeat(12);
    for dialect in ["MF", "IBM", "GC", "MF+PRO", "ILE+PRO"] {
        formats_in(Some(dialect), "Shift_JIS", &columns_program(Some("§×§"), &signs, 8), &columns_laid_out(Some("§×§"), &signs));
    }
    let (from_8, at_12) = (columns_program(None, &signs, 8), columns_program(None, &signs, 12));
    formats_in(None, "Shift_JIS", &from_8, &at_12);
    formats_in(Some("ILE"), "Shift_JIS", &from_8, &at_12);
}

/// An encoding which is not known is refused: the reader could not count the columns in its bytes.
#[test]
fn an_unknown_encoding_is_refused() {
    let parser = parser(ParserConfig { dialect: Some(Dialect::from_name("MF").unwrap()), ..ParserConfig::default() });
    let text = columns_program(None, "A", 12);
    let refusal = format_bytes(&parser, None, text.as_bytes(), Some("no-such-thing"), true).unwrap_err();
    assert_eq!(refusal, Refusal::NotEncoded("its encoding no-such-thing is not known".into()));
    assert_eq!(cobaltite_core::util::thread_source_encoding(), None);
}

/// With --project each file is formatted with its own encoding (an override), and its columns are
/// bytes there for Micro Focus (pages as in
/// [`columns_are_bytes_of_euc_half_width_katakana_where_the_dialect_counts_bytes`]): katakana of
/// half width in an EUC-JP file, § and × in a Shift_JIS one, both through `Session::formatting`.
#[test]
fn the_command_with_a_project_counts_bytes_of_each_file() {
    let root = std::env::temp_dir().join(format!("cobaltite-format-bytes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("cobaltite.toml"),
        "[project]\nname = \"bytes\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nencoding = \"Shift_JIS\"\n\n[[override]]\nfiles = \"src/EUC.cbl\"\nencoding = \"EUC-JP\"\n",
    )
    .unwrap();
    let files = [("src/EUC.cbl", "EUC-JP", "ｱ".repeat(24), "ｱｲｳ"), ("src/SJIS.cbl", "Shift_JIS", "§×".repeat(12), "§×§")];
    for (name, encoding, literal, seq) in &files {
        let bytes = cobaltite_core::util::encode_with(&columns_program(Some(seq), literal, 8), Some(encoding)).unwrap();
        std::fs::write(root.join(name), bytes).unwrap();
    }
    let paths: Vec<String> = files.iter().map(|f| root.join(f.0).to_str().unwrap().to_string()).collect();
    let mut args = vec!["format", "--project", root.to_str().unwrap()];
    args.extend(paths.iter().map(String::as_str));
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(&args).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    for (name, encoding, literal, seq) in &files {
        let want = cobaltite_core::util::encode_with(&columns_laid_out(Some(seq), literal), Some(encoding)).unwrap();
        assert_eq!(std::fs::read(root.join(name)).unwrap(), want, "{name}");
    }
    std::fs::remove_dir_all(&root).unwrap();
}

/// A line which takes no sequence number or identification area from its source line: one of
/// the parts of a line split into several.
fn plain(col: usize, text: &str) -> String {
    format!("{}{}\r\n", " ".repeat(col - 1), text)
}

/// Each statement on a line of its own, nested statements indented by --indent, and ELSE,
/// WHEN and the scope terminators aligned with their statement.
#[test]
fn statements_one_per_line_with_indent() {
    let parser = fixed();
    let input = program(&[
        (8, "PAR1. MOVE A TO B. DISPLAY \"X\"."),
        (8, "IF A = \"1\" THEN MOVE A TO B DISPLAY \"Y\" ELSE DISPLAY \"Z\" END-IF."),
        (8, "EVALUATE B WHEN \"A\" DISPLAY \"A\""),
        (8, "WHEN OTHER DISPLAY \"O\" END-EVALUATE."),
        (12, "STOP RUN."),
    ]);
    let expected = [
        program(&[]),
        at(900, 8, "PAR1.", "FMT"),
        plain(12, "MOVE A TO B."),
        plain(12, "DISPLAY \"X\"."),
        at(1000, 12, "IF A = \"1\" THEN", "FMT"),
        plain(15, "MOVE A TO B"),
        plain(15, "DISPLAY \"Y\""),
        plain(12, "ELSE"),
        plain(15, "DISPLAY \"Z\""),
        plain(12, "END-IF."),
        at(1100, 12, "EVALUATE B", "FMT"),
        plain(15, "WHEN \"A\""),
        plain(18, "DISPLAY \"A\""),
        at(1200, 15, "WHEN OTHER", "FMT"),
        plain(18, "DISPLAY \"O\""),
        plain(12, "END-EVALUATE."),
        at(1300, 12, "STOP RUN.", "FMT"),
    ]
    .concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, expected);
    assert_eq!(format_text(&parser, None, &got).as_deref(), Ok(got.as_str()));
}

/// A statement spread over several source lines is joined when it fits, and keeps the sequence
/// number and identification area of the line where it begins.
#[test]
fn statements_on_several_lines_are_joined() {
    let parser = fixed();
    let input = program(&[(12, "MOVE A"), (12, "TO B."), (12, "STOP RUN.")]);
    let expected = [program(&[]), at(900, 12, "MOVE A TO B.", "FMT"), at(1100, 12, "STOP RUN.", "FMT")].concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, expected);
}

/// Comments at the end of a line stay with the line they follow.
#[test]
fn comments_stay_with_their_line() {
    let parser = fixed();
    let input = program(&[(12, "MOVE A TO B. *> note"), (12, "IF A = \"1\" THEN *> why"), (12, "DISPLAY \"Y\" END-IF.")]);
    let expected = [
        program(&[]),
        at(900, 12, "MOVE A TO B. *> note", "FMT"),
        at(1000, 12, "IF A = \"1\" THEN *> why", "FMT"),
        at(1100, 15, "DISPLAY \"Y\"", "FMT"),
        plain(12, "END-IF."),
    ]
    .concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, expected);
}

/// --indent sets the columns of one level of nesting; without --one-statement-per-line the
/// statements stay on the source lines.
#[test]
fn indent_and_one_statement_per_line() {
    let parser = fixed();
    let input = program(&[(8, "IF A = \"1\" THEN DISPLAY \"Y\" END-IF.")]);
    let style = Style { indent: 2, ..Style::default() };
    let got = format_text_with(&parser, None, &input, &style).unwrap();
    let expected = [program(&[]), at(900, 12, "IF A = \"1\" THEN", "FMT"), plain(14, "DISPLAY \"Y\""), plain(12, "END-IF.")].concat();
    assert_eq!(got, expected);
    let style = Style { one_statement_per_line: false, ..Style::default() };
    let got = format_text_with(&parser, None, &input, &style).unwrap();
    let expected = [program(&[]), at(900, 12, "IF A = \"1\" THEN DISPLAY \"Y\" END-IF.", "FMT")].concat();
    assert_eq!(got, expected);
}

/// --case changes the case of reserved words only: user-defined names, literals and the
/// identification area keep theirs.
#[test]
fn case_of_reserved_words() {
    let mf = || parser(ParserConfig { dialect: Some(Dialect::from_name("MF").unwrap()), ..ParserConfig::default() });
    let input = [
        at(100, 8, "identification division.", "ID"),
        at(200, 8, "program-id. MyProg.", "ID"),
        at(300, 8, "data division.", "ID"),
        at(400, 8, "working-storage section.", "ID"),
        at(500, 8, "01 MyVar pic X(4).", "ID"),
        at(600, 8, "procedure division.", "ID"),
        at(700, 12, "move MyVar to OtherVar.", "ID"),
        at(800, 12, "display MyVar.", "ID"),
        at(900, 12, "stop run.", "ID"),
    ]
    .concat();
    let upper_style = Style { case: LetterCase::Upper, ..Style::default() };
    let upper = format_text_with(&mf(), None, &input, &upper_style).unwrap();
    let expected = [
        at(100, 8, "IDENTIFICATION DIVISION.", "ID"),
        at(200, 8, "PROGRAM-ID. MyProg.", "ID"),
        at(300, 8, "DATA DIVISION.", "ID"),
        at(400, 8, "WORKING-STORAGE SECTION.", "ID"),
        at(500, 8, "01 MyVar PIC X(4).", "ID"),
        at(600, 8, "PROCEDURE DIVISION.", "ID"),
        at(700, 12, "MOVE MyVar TO OtherVar.", "ID"),
        at(800, 12, "DISPLAY MyVar.", "ID"),
        at(900, 12, "STOP RUN.", "ID"),
    ]
    .concat();
    assert_eq!(upper, expected);
    assert_eq!(format_text_with(&mf(), None, &upper, &upper_style).as_deref(), Ok(upper.as_str()));

    let mixed = [
        at(100, 8, "IDENTIFICATION DIVISION.", "ID"),
        at(200, 8, "PROGRAM-ID. MyProg.", "ID"),
        at(300, 8, "DATA DIVISION.", "ID"),
        at(400, 8, "WORKING-STORAGE SECTION.", "ID"),
        at(500, 8, "01 MyVar PIC X(4) VALUE \"AbC\".", "ID"),
        at(600, 8, "PROCEDURE DIVISION.", "ID"),
        at(700, 12, "MOVE \"AbC\" TO MyVar.", "ID"),
        at(800, 12, "DISPLAY \"AbC\" MyVar.", "ID"),
        at(900, 12, "STOP RUN.", "ID"),
    ]
    .concat();
    let lower_style = Style { case: LetterCase::Lower, ..Style::default() };
    let lower = format_text_with(&mf(), None, &mixed, &lower_style).unwrap();
    let expected_lower = [
        at(100, 8, "identification division.", "ID"),
        at(200, 8, "program-id. MyProg.", "ID"),
        at(300, 8, "data division.", "ID"),
        at(400, 8, "working-storage section.", "ID"),
        at(500, 8, "01 MyVar pic X(4) value \"AbC\".", "ID"),
        at(600, 8, "procedure division.", "ID"),
        at(700, 12, "move \"AbC\" to MyVar.", "ID"),
        at(800, 12, "display \"AbC\" MyVar.", "ID"),
        at(900, 12, "stop run.", "ID"),
    ]
    .concat();
    assert_eq!(lower, expected_lower);
    assert_eq!(format_text_with(&mf(), None, &lower, &lower_style).as_deref(), Ok(lower.as_str()));

    // Without a dialect, words in the positions of keywords change, not the names.
    let input = program(&[(12, "move a to b.")]);
    let upper = format_text_with(&fixed(), None, &input, &upper_style).unwrap();
    assert!(upper.contains("000900     MOVE a TO b."), "{upper}");
}

/// Free format has no areas: headers, data entries and statements begin at column 1, nested
/// statements are indented, and without --width there is no right margin.
#[test]
fn free_format_layout() {
    let parser = parser(ParserConfig { format: SourceFormat::FREE, ..ParserConfig::default() });
    let input = [
        "identification   division.\r\n",
        "program-id. FMT.\r\n",
        "data division.\r\n",
        "working-storage section.\r\n",
        "01   A   PIC  X(4).\r\n",
        "01 B PIC X(4).\r\n",
        "procedure division.\r\n",
        "     move   A  to  B .\r\n",
        "if A = \"1\" then display \"Y\" else display \"Z\" end-if.\r\n",
        "stop run.\r\n",
    ]
    .concat();
    let expected = [
        "identification division.\r\n",
        "program-id. FMT.\r\n",
        "data division.\r\n",
        "working-storage section.\r\n",
        "01 A PIC X(4).\r\n",
        "01 B PIC X(4).\r\n",
        "procedure division.\r\n",
        "move A to B.\r\n",
        "if A = \"1\" then\r\n",
        "   display \"Y\"\r\n",
        "else\r\n",
        "   display \"Z\"\r\n",
        "end-if.\r\n",
        "stop run.\r\n",
    ]
    .concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, expected);
    assert_eq!(format_text(&parser, None, &got).as_deref(), Ok(got.as_str()));

    // --width gives a right margin: a line past it is broken and continues one level deeper.
    let long = "display \"1234567890\" \"abcdefghij\" \"klmnopqrst\".";
    let input = format!("identification division.\r\nprogram-id. FMT.\r\nprocedure division.\r\n     {long}\r\nstop run.\r\n");
    let wide_style = Style { width: Some(40), ..Style::default() };
    let got = format_text_with(&parser, None, &input, &wide_style).unwrap();
    let expected = [
        "identification division.\r\n",
        "program-id. FMT.\r\n",
        "procedure division.\r\n",
        "display \"1234567890\" \"abcdefghij\"\r\n",
        "   \"klmnopqrst\".\r\n",
        "stop run.\r\n",
    ]
    .concat();
    assert_eq!(got, expected);
    // Without --width the line stays whole, though it is longer than 72 columns.
    let got = format_text(&parser, None, &input).unwrap();
    assert!(got.contains(&format!("\r\n{long}\r\n")), "{got}");
}

/// JSON PARSE WITH DETAIL (AseJ0ppO6JrB4gBS5rE5FA of Visual COBOL 11.0) stays with its statement, END-JSON has its own line.
#[test]
fn json_parse_with_detail_asej0ppo6jrb4gbs5re5fa() {
    let parser = parser(ParserConfig { format: SourceFormat::FREE, ..ParserConfig::default() });
    let program = |statement: &str| {
        format!("identification division.\r\nprogram-id. FMT.\r\ndata division.\r\nworking-storage section.\r\n01 g pic x.\r\n01 d pic x(20).\r\nprocedure division.\r\n{statement}stop run.\r\n")
    };
    let expected = program("json parse d into g with detail\r\nend-json.\r\n");
    assert_eq!(format_text(&parser, None, &program("json   parse d into g\r\n   with   detail end-json.\r\n")).as_deref(), Ok(expected.as_str()));
}

/// $SET SOURCEFORMAT switches the format within a file: each line is laid out in the format
/// the parser gave it, and the directive lines stay as they were.
#[test]
fn sourceformat_switch() {
    let parser = parser(ParserConfig { dialect: Some(Dialect::from_name("MF").unwrap()), ..ParserConfig::default() });
    let input = [
        at(100, 8, "identification division.", ""),
        at(200, 8, "program-id. FMT.", ""),
        at(300, 8, "data division.", ""),
        at(400, 8, "working-storage section.", ""),
        at(500, 8, "01 A PIC X(4).", ""),
        at(600, 8, "procedure division.", ""),
        at(700, 12, "move   A   to   B .", ""),
        "       $SET SOURCEFORMAT\"FREE\"\r\n".to_string(),
        "  move   A  to  B .\r\n".to_string(),
        "$SET SOURCEFORMAT\"FIXED\"\r\n".to_string(),
        at(900, 12, "stop   run .", ""),
    ]
    .concat();
    let expected = [
        at(100, 8, "identification division.", ""),
        at(200, 8, "program-id. FMT.", ""),
        at(300, 8, "data division.", ""),
        at(400, 8, "working-storage section.", ""),
        at(500, 8, "01 A PIC X(4).", ""),
        at(600, 8, "procedure division.", ""),
        at(700, 12, "move A to B.", ""),
        "       $SET SOURCEFORMAT\"FREE\"\r\n".to_string(),
        "move A to B.\r\n".to_string(),
        "$SET SOURCEFORMAT\"FIXED\"\r\n".to_string(),
        at(900, 12, "stop run.", ""),
    ]
    .concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, expected);
}

/// >>SOURCE FORMAT switches the format too.
#[test]
fn source_format_directive() {
    let input = [
        at(100, 8, "identification division.", ""),
        at(200, 8, "program-id. FMT.", ""),
        at(300, 8, "procedure division.", ""),
        at(400, 12, "move   A   to   B .", ""),
        "       >>SOURCE FORMAT IS FREE\r\n".to_string(),
        "  display   A .\r\n".to_string(),
        ">>SOURCE FORMAT IS FIXED\r\n".to_string(),
        at(700, 12, "stop   run .", ""),
    ]
    .concat();
    let expected = [
        at(100, 8, "identification division.", ""),
        at(200, 8, "program-id. FMT.", ""),
        at(300, 8, "procedure division.", ""),
        at(400, 12, "move A to B.", ""),
        "       >>SOURCE FORMAT IS FREE\r\n".to_string(),
        "display A.\r\n".to_string(),
        ">>SOURCE FORMAT IS FIXED\r\n".to_string(),
        at(700, 12, "stop run.", ""),
    ]
    .concat();
    let got = format_text(&fixed(), None, &input).unwrap();
    assert_eq!(got, expected);
}

/// A Shift_JIS file with DBCS literals and comments: the bytes are those of Shift_JIS, the
/// columns count a DBCS character as two, and a line wraps before a literal which would pass
/// column 72.
#[test]
fn shift_jis_sample_with_dbcs() {
    let parser = fixed();
    let comment = format!("{:06}*日本語のコメント\r\n", 600);
    let literal = "DISPLAY \"あいうえおかきくけこさしすせそたちつてと\" \"なにぬねの\".";
    let input = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. SJIS.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 MSG PIC X(20).", ""),
        comment.clone(),
        at(700, 8, "PROCEDURE DIVISION.", ""),
        at(800, 12, "MOVE \"こんにちは\" TO MSG.", ""),
        at(900, 8, literal, ""),
        at(1000, 12, "DISPLAY   MSG   *> 日本語注記", ""),
        at(1100, 12, "STOP RUN.", ""),
    ]
    .concat();
    let expected = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. SJIS.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 MSG PIC X(20).", ""),
        comment,
        at(700, 8, "PROCEDURE DIVISION.", ""),
        at(800, 12, "MOVE \"こんにちは\" TO MSG.", ""),
        at(900, 12, "DISPLAY \"あいうえおかきくけこさしすせそたちつてと\"", ""),
        format!("{}\"なにぬねの\".\r\n", " ".repeat(14)),
        at(1000, 12, "DISPLAY MSG *> 日本語注記", ""),
        at(1100, 12, "STOP RUN.", ""),
    ]
    .concat();
    let bytes = cobaltite_core::util::encode_with(&input, Some("Shift_JIS")).unwrap();
    assert_ne!(bytes, input.as_bytes());
    let out = format_bytes(&parser, None, &bytes, Some("Shift_JIS"), true).unwrap();
    assert_eq!(out, cobaltite_core::util::encode_with(&expected, Some("Shift_JIS")).unwrap());
    assert!(out.iter().any(|&b| b >= 0x80));
    assert_eq!(format_bytes(&parser, None, &out, Some("Shift_JIS"), true), Ok(out.clone()));
    let decoded = cobaltite_core::util::decode_bytes_with(&out, Some("Shift_JIS"));
    assert_eq!(decoded, expected);
    for l in decoded.lines() {
        assert!(beyond_72(l).is_empty(), "past column 72: {l:?}");
    }
}

/// The same for EUC-JP, with DBCS literals and a DBCS comment after code.
#[test]
fn euc_jp_sample_with_dbcs() {
    let parser = fixed();
    let comment = format!("{:06}*日本語の注記\r\n", 600);
    let input = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. EUC.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 MSG PIC X(20).", ""),
        comment.clone(),
        at(700, 8, "PROCEDURE DIVISION.", ""),
        at(800, 12, "MOVE   \"こんにちは\"   TO   MSG . *> 注記", ""),
        at(900, 8, "IF \"あ\" = \"あ\" THEN DISPLAY \"い\" ELSE DISPLAY \"う\" END-IF.", ""),
        at(1000, 12, "STOP RUN.", ""),
    ]
    .concat();
    let expected = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. EUC.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 MSG PIC X(20).", ""),
        comment,
        at(700, 8, "PROCEDURE DIVISION.", ""),
        at(800, 12, "MOVE \"こんにちは\" TO MSG. *> 注記", ""),
        at(900, 12, "IF \"あ\" = \"あ\" THEN", ""),
        format!("{}DISPLAY \"い\"\r\n", " ".repeat(14)),
        format!("{}ELSE\r\n", " ".repeat(11)),
        format!("{}DISPLAY \"う\"\r\n", " ".repeat(14)),
        format!("{}END-IF.\r\n", " ".repeat(11)),
        at(1000, 12, "STOP RUN.", ""),
    ]
    .concat();
    let bytes = cobaltite_core::util::encode_with(&input, Some("EUC-JP")).unwrap();
    assert_ne!(bytes, input.as_bytes());
    let out = format_bytes(&parser, None, &bytes, Some("EUC-JP"), true).unwrap();
    assert_eq!(out, cobaltite_core::util::encode_with(&expected, Some("EUC-JP")).unwrap());
    assert!(out.iter().any(|&b| b >= 0x80));
    assert_eq!(format_bytes(&parser, None, &out, Some("EUC-JP"), true), Ok(out.clone()));
}

/// An EXEC block has its own rules: the EXEC line at the statement's column, the lines between
/// moved as a whole, END-EXEC alone aligned with EXEC, and nothing inside changed.
#[test]
fn exec_block_layout() {
    let input = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. EX.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 W PIC X(4).", ""),
        at(600, 8, "PROCEDURE DIVISION.", ""),
        at(700, 12, "IF W = \"1\" THEN", ""),
        at(800, 16, "EXEC SQL", ""),
        at(900, 20, "SELECT  A ,B", ""),
        at(1000, 20, "INTO :W", ""),
        at(1100, 20, "FROM T", ""),
        at(1200, 24, "END-EXEC", ""),
        at(1300, 12, "END-IF.", ""),
        at(1400, 12, "STOP RUN.", ""),
    ]
    .concat();
    let expected = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. EX.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 W PIC X(4).", ""),
        at(600, 8, "PROCEDURE DIVISION.", ""),
        at(700, 12, "IF W = \"1\" THEN", ""),
        at(800, 15, "EXEC SQL", ""),
        at(900, 19, "SELECT  A ,B", ""),
        at(1000, 19, "INTO :W", ""),
        at(1100, 19, "FROM T", ""),
        at(1200, 15, "END-EXEC", ""),
        at(1300, 12, "END-IF.", ""),
        at(1400, 12, "STOP RUN.", ""),
    ]
    .concat();
    let got = format_text(&fixed(), None, &input).unwrap();
    assert_eq!(got, expected);
    assert_eq!(format_text(&fixed(), None, &got).as_deref(), Ok(got.as_str()));

    // A block on one line stays on one line, at the statement's column; --case does not change
    // what is inside it.
    let input = [
        at(100, 8, "identification division.", ""),
        at(200, 8, "program-id. EX.", ""),
        at(300, 8, "procedure division.", ""),
        at(400, 8, "exec   cics  send text from(W)  end-exec.", ""),
        at(500, 12, "stop run.", ""),
    ]
    .concat();
    let upper = Style { case: LetterCase::Upper, ..Style::default() };
    let got = format_text_with(&fixed(), None, &input, &upper).unwrap();
    let expected = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. EX.", ""),
        at(300, 8, "PROCEDURE DIVISION.", ""),
        at(400, 12, "exec   cics  send text from(W)  end-exec.", ""),
        at(500, 12, "STOP RUN.", ""),
    ]
    .concat();
    assert_eq!(got, expected);
}

/// In fixed format, a block which cannot move without passing column 72 stays at its columns.
#[test]
fn exec_block_kept_when_it_would_not_fit() {
    let long = format!("SELECT '{}' FROM T", "a".repeat(46));
    let input = [
        at(100, 8, "IDENTIFICATION DIVISION.", ""),
        at(200, 8, "PROGRAM-ID. EX.", ""),
        at(300, 8, "DATA DIVISION.", ""),
        at(400, 8, "WORKING-STORAGE SECTION.", ""),
        at(500, 8, "01 W PIC X(4).", ""),
        at(600, 8, "PROCEDURE DIVISION.", ""),
        at(700, 8, "EXEC SQL", ""),
        at(800, 8, &long, ""),
        at(900, 8, "END-EXEC.", ""),
        at(1000, 12, "STOP RUN.", ""),
    ]
    .concat();
    let got = format_text(&fixed(), None, &input).unwrap();
    assert_eq!(got, input);
}

/// EXEC blocks in free format move with the nesting too.
#[test]
fn exec_block_in_free_format() {
    let parser = parser(ParserConfig { format: SourceFormat::FREE, ..ParserConfig::default() });
    let input = [
        "identification division.\r\n",
        "program-id. EX.\r\n",
        "procedure division.\r\n",
        "if W = \"1\" then\r\n",
        "        exec sql\r\n",
        "            select a\r\n",
        "            into :w\r\n",
        "            from t\r\n",
        "          end-exec\r\n",
        "end-if.\r\n",
        "stop run.\r\n",
    ]
    .concat();
    let expected = [
        "identification division.\r\n",
        "program-id. EX.\r\n",
        "procedure division.\r\n",
        "if W = \"1\" then\r\n",
        "   exec sql\r\n",
        "       select a\r\n",
        "       into :w\r\n",
        "       from t\r\n",
        "   end-exec\r\n",
        "end-if.\r\n",
        "stop run.\r\n",
    ]
    .concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, expected);
    assert_eq!(format_text(&parser, None, &got).as_deref(), Ok(got.as_str()));
}

/// A group of tokens which cannot be broken, as a subscript in parentheses, moves to the next
/// line as a whole, and the sentence keeps its indentation instead of falling back.
#[test]
fn a_group_with_parentheses_moves_as_a_whole() {
    let compute = "COMPUTE T3-AMOUNT ROUNDED = T3-AMOUNT + T3-LINE-AMNT (WS-INDEX)";
    assert!(compute.len() <= 65, "the input line must fit in fixed format: {}", compute.len());
    let input = program(&[
        (12, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2"),
        (8, compute),
        (12, "END-COMPUTE"),
        (12, "END-PERFORM."),
    ]);
    let expected = [
        program(&[]),
        at(900, 12, "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2", "FMT"),
        at(1000, 15, "COMPUTE T3-AMOUNT ROUNDED = T3-AMOUNT + T3-LINE-AMNT", "FMT"),
        plain(18, "(WS-INDEX)"),
        at(1100, 15, "END-COMPUTE", "FMT"),
        at(1200, 12, "END-PERFORM.", "FMT"),
    ]
    .concat();
    let got = format_text(&fixed(), None, &input).unwrap();
    assert_eq!(got, expected);
    assert_eq!(format_text(&fixed(), None, &got).as_deref(), Ok(got.as_str()));
}

/// The colons of the placeholders of a copybook (`:TAG:`) stay where they were: a space before
/// one which had a space, and none inside.
#[test]
fn placeholders_keep_their_colons() {
    let parser = fixed();
    let input = "       01  :TAG:-REC.\r\n           05  :TAG:-LINES OCCURS 2 TIMES INDEXED BY :TAG:-IX.\r\n";
    let expected = "       01 :TAG:-REC.\r\n           05 :TAG:-LINES OCCURS 2 TIMES INDEXED BY :TAG:-IX.\r\n";
    let got = format_text(&parser, Some(Path::new("REC.cpy")), input).unwrap();
    assert_eq!(got, expected);
}

/// `A-(B)-D` stays as it is written, as two minus signs in a program (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68) and as a word with a placeholder in a
/// copybook (HRLHLHCOMP02 of Visual COBOL 11.0).
#[test]
fn hyphens_before_parentheses_stay() {
    let parser = fixed();
    let line = "           COMPUTE C = A-(B)-D.\r\n";
    let program = format!("       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. FMT.\r\n       PROCEDURE DIVISION.\r\n{line}           STOP RUN.\r\n");
    assert_eq!(format_text(&parser, None, &program).as_deref(), Ok(program.as_str()));
    let copybook = "           MOVE A-(B)-D TO C.\r\n";
    assert_eq!(format_text(&parser, Some(Path::new("SUM.cpy")), copybook).as_deref(), Ok(copybook));
}

/// VARIABLE format has no right margin: a line is not broken, however long.
#[test]
fn variable_format_has_no_right_margin() {
    let parser = parser(ParserConfig { format: SourceFormat::VARIABLE, ..ParserConfig::default() });
    let long = format!("DISPLAY \"{}\" \"{}\".", "A".repeat(39), "B".repeat(12));
    let text = [
        "       IDENTIFICATION DIVISION.\r\n",
        "       PROGRAM-ID. FMT.\r\n",
        "       PROCEDURE DIVISION.\r\n",
        &format!("           {long}\r\n"),
        "           STOP RUN.\r\n",
    ]
    .concat();
    assert!(width_in_columns(text.lines().nth(3).unwrap()) > 72);
    assert_eq!(format_text(&parser, None, &text).as_deref(), Ok(text.as_str()));
}

/// Lines whose layout is not ours are kept as they were: EXEC blocks, pseudo-text and compiler
/// directives.
#[test]
fn kept_lines() {
    let parser = fixed();
    let input = [
        at(100, 8, "IDENTIFICATION DIVISION.", "FMT"),
        at(200, 8, "PROGRAM-ID. FMT.", "FMT"),
        at(300, 8, "DATA DIVISION.", "FMT"),
        at(400, 8, "WORKING-STORAGE SECTION.", "FMT"),
        at(500, 8, "01 A PIC X(6).", "FMT"),
        at(600, 8, "PROCEDURE DIVISION.", "FMT"),
        "000800           COPY   MYCOPY   REPLACING  ==A  B==  BY  ==C==.\r\n".to_string(),
        "000900           REPLACE  ==X  Y==  BY  ==Z==.\r\n".to_string(),
        at(1000, 8, ">>SOURCE FORMAT IS FIXED", "FMT"),
        at(1100, 12, "STOP RUN.", "FMT"),
    ]
    .concat();
    let got = format_text(&parser, None, &input).unwrap();
    assert_eq!(got, input);
}

/// Every program of the suite is formatted, or refused because it cannot be parsed or was not
/// understood; a result is the same tree, and formatting it again gives it again.
#[test]
fn cobol85() {
    let folder = java_root().join("testsuite/cobol85");
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file() && is_source(p)).collect();
    files.sort();
    if !full() {
        files = files.into_iter().step_by(10).collect();
    }
    // The files are formatted on several threads, each with its own parser; the counts and
    // messages are taken in the order of the files, as before.
    let outcomes = parallel::each(&files, fixed_parsers(), |parser, file| {
        let bytes = std::fs::read(file).unwrap();
        match format_bytes(parser, Some(file), &bytes, None, true) {
            Ok(out) => {
                let failure = match format_bytes(parser, Some(file), &out, None, true) {
                    Ok(again) if again == out => None,
                    Ok(_) => Some(format!("{}: not idempotent", file.display())),
                    Err(e) => Some(format!("{}: the result is refused: {e}", file.display())),
                };
                Outcome::Formatted { changed: out != bytes, failure }
            }
            Err(e @ (Refusal::NotParsed(_) | Refusal::NotUnderstood(_))) => Outcome::Refused(format!("{}: {e}", file.display())),
            Err(e) => Outcome::Failed(format!("{}: {e}", file.display())),
        }
    });
    let (mut formatted, mut changed, mut refused, mut failures) = (0, 0, Vec::new(), Vec::new());
    for outcome in outcomes {
        match outcome {
            Outcome::Formatted { changed: c, failure } => {
                formatted += 1;
                if c {
                    changed += 1;
                }
                failures.extend(failure);
            }
            Outcome::Refused(r) => refused.push(r),
            Outcome::Failed(f) => failures.push(f),
        }
    }
    eprintln!("{} files: {} formatted ({} changed), {} refused", files.len(), formatted, changed, refused.len());
    for r in &refused {
        eprintln!("  {r}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(formatted * 10 >= files.len() * 9, "too many refused: {}", refused.len());
    assert!(changed > 0, "no file was changed: the layout did nothing");
}

/// With --case upper and lower, every program of the suite is formatted or refused as before,
/// and formatting it again gives it again.
#[test]
fn cobol85_case() {
    let folder = java_root().join("testsuite/cobol85");
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file() && is_source(p)).collect();
    files.sort();
    if !full() {
        files = files.into_iter().step_by(10).collect();
    }
    // Each case with each file, on several threads, each with its own parser; the messages are in
    // the order of before, all files of upper case first.
    let cases: Vec<(LetterCase, &PathBuf)> = [LetterCase::Upper, LetterCase::Lower].into_iter().flat_map(|case| files.iter().map(move |f| (case, f))).collect();
    let failures: Vec<String> = parallel::each(&cases, fixed_parsers(), |parser, (case, file)| {
        let style = Style { case: *case, ..Style::default() };
        let bytes = std::fs::read(file).unwrap();
        match format_bytes_with_style(parser, file, &bytes, &style) {
            Ok(out) => match format_bytes_with_style(parser, file, &out, &style) {
                Ok(again) if again == out => None,
                Ok(_) => Some(format!("{} ({case:?}): not idempotent", file.display())),
                Err(e) => Some(format!("{} ({case:?}): the result is refused: {e}", file.display())),
            },
            Err(Refusal::NotParsed(_) | Refusal::NotUnderstood(_)) => None,
            Err(e) => Some(format!("{} ({case:?}): {e}", file.display())),
        }
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn format_bytes_with_style(parser: &CobolParser, file: &Path, bytes: &[u8], style: &Style) -> Result<Vec<u8>, Refusal> {
    cobaltite_cli::format::format_bytes_with(parser, Some(file), bytes, None, true, style)
}

/// With --project, each file is read with the settings of the project for it (here Micro Focus,
/// Pro*COBOL, fixed format and Shift_JIS), as check and lint read it, but never preprocessed: the
/// COPY statement stays, and the bytes stay Shift_JIS. Without the project the same file is
/// refused, as its bytes are not UTF-8; options which the project has settings for are refused
/// together with --project.
#[test]
fn the_command_with_a_project() {
    let root = std::env::temp_dir().join(format!("cobaltite-format-project-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("copy")).unwrap();
    std::fs::write(
        root.join("cobaltite.toml"),
        "[project]\nname = \"sjis\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"oracle\"\nencoding = \"Shift_JIS\"\n\n[copybooks]\npaths = [\"copy\"]\nextensions = [\"cpy\"]\n",
    )
    .unwrap();
    std::fs::write(root.join("copy/REC.cpy"), "       01 R PIC X(4).\r\n").unwrap();
    let lines = |data: &str, display: (usize, &str)| {
        [
            at(100, 8, "IDENTIFICATION DIVISION.", ""),
            at(200, 8, "PROGRAM-ID. P.", ""),
            at(300, 8, "DATA DIVISION.", ""),
            at(400, 8, "WORKING-STORAGE SECTION.", ""),
            at(500, 12, "COPY   REC.", ""),
            at(600, 8, data, ""),
            at(700, 8, "PROCEDURE DIVISION.", ""),
            at(800, 12, "EXEC SQL SELECT 1 INTO :W FROM DUAL END-EXEC.", ""),
            at(900, display.0, display.1, ""),
            at(1000, 12, "STOP RUN.", ""),
        ]
        .concat()
    };
    let messy = lines("01   W   PIC  X(10)  VALUE  \"日本語\" .", (16, "DISPLAY   W ."));
    let tidy = lines("01 W PIC X(10) VALUE \"日本語\".", (12, "DISPLAY W."));
    let sjis = |text: &str| cobaltite_core::util::encode_with(text, Some("Shift_JIS")).unwrap();
    let file = root.join("src/P.cbl");
    std::fs::write(&file, sjis(&messy)).unwrap();
    let run = |args: &[&str]| std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(args).output().unwrap();
    let (root_s, file_s) = (root.to_str().unwrap(), file.to_str().unwrap());
    // Without the project: not UTF-8, so refused, and left as it is.
    let out = run(&["format", file_s]);
    assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stderr).contains("are no character of UTF-8"), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::read(&file).unwrap(), sjis(&messy));
    // With it: --check lists the file and changes nothing.
    let out = run(&["format", "--project", root_s, "--check", file_s]);
    assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), file_s);
    assert_eq!(std::fs::read(&file).unwrap(), sjis(&messy));
    // Formatted: the bytes are Shift_JIS, the COPY statement is as it was.
    let out = run(&["format", "--project", root_s, file_s]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::read(&file).unwrap(), sjis(&tidy));
    let out = run(&["format", "--project", root_s, "--check", file_s]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    // The project tells how to read the sources: --dialect with it is an error.
    let out = run(&["format", "--project", root_s, "--dialect", "MF", file_s]);
    assert_eq!(out.status.code(), Some(2));
    std::fs::remove_dir_all(&root).unwrap();
}

/// The command itself: --check changes nothing, and fails for a file which would change;
/// a file which is refused is left as it is; --renumber numbers the lines again.
#[test]
fn the_command() {
    let dir = std::env::temp_dir().join(format!("cobaltite-format-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("GOOD.cbl");
    let messy = dir.join("MESSY.cbl");
    let bad = dir.join("BAD.cbl");
    let text = program(&[(12, "MOVE A TO B."), (12, "STOP RUN.")]);
    let old = at(900, 12, "MOVE A TO B.", "FMT");
    let messy_line = at(900, 20, "MOVE    A   TO   B  .", "FMT");
    let messy_text = text.replace(&old, &messy_line);
    assert_ne!(messy_text, text);
    let unknown = unknown_entry();
    std::fs::write(&good, &text).unwrap();
    std::fs::write(&messy, &messy_text).unwrap();
    std::fs::write(&bad, &unknown).unwrap();
    let run = |args: &[&str]| std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(args).output().unwrap();
    let out = run(&["format", "--check", good.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.is_empty());
    // --check lists the file which would change, changes nothing, and fails.
    let out = run(&["format", "--check", messy.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), messy.to_str().unwrap());
    assert_eq!(std::fs::read_to_string(&messy).unwrap(), messy_text);
    // A refused file is left as it is.
    let out = run(&["format", messy.to_str().unwrap(), bad.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("BAD.cbl: not formatted") && err.contains("FROBNICATE"), "{err}");
    assert_eq!(std::fs::read_to_string(&messy).unwrap(), text);
    assert_eq!(std::fs::read_to_string(&bad).unwrap(), unknown);
    // Numbered again: 000010, 000020, ...
    let out = run(&["format", "--renumber", good.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let renumbered = std::fs::read_to_string(&good).unwrap();
    assert!(renumbered.starts_with("000010 IDENTIFICATION DIVISION."), "{renumbered}");
    assert!(renumbered.contains("\r\n000090     MOVE A TO B."), "{renumbered}");
    // --case: reserved words lower case, user names as they were.
    let out = run(&["format", "--case", "lower", good.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let lowered = std::fs::read_to_string(&good).unwrap();
    assert!(lowered.starts_with("000010 identification division."), "{lowered}");
    assert!(lowered.contains("\r\n000090     move A to B."), "{lowered}");
    // A step or an indent or a case which is not valid is an error of the command line.
    let out = run(&["format", "--renumber=0", good.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    let out = run(&["format", "--indent", "99", good.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    let out = run(&["format", "--case", "mixed", good.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    let out = run(&["format", "--width", "10", good.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    let out = run(&["format", "--preprocess", good.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The programs and copybooks of the suite, not its data and its README.
fn is_source(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_uppercase().as_str(), "CBL" | "CPY"))
}
