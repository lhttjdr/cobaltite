//! The CURRENCY SIGN clause: which literals can be the currency sign and the currency symbol, by the
//! clause on p. 129-130 of the Language Reference of Enterprise COBOL 6.4 for IBM, HRLHLHPDF205 for
//! Micro Focus, and for GnuCOBOL what cobc 3.2 does (its manual does not have the clause, and the
//! Programmer's Guide of OpenCOBOL 1.1 only says "any single character"). Each lets literal-6 be any
//! alphanumeric literal, so also a hexadecimal one.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

const DIALECTS: [Dialect; 3] = [Dialect::Ibm, Dialect::MicroFocus, Dialect::GnuCobol];

/// A program in fixed format with `names` in SPECIAL-NAMES, which moves 5 to an item with `picture`
/// and shows it between brackets.
fn source(names: &str, picture: &str) -> String {
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n\
         {names}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E PIC {picture}.\nPROCEDURE DIVISION.\n\
         MOVE 5 TO E\nDISPLAY \"[\" E \"]\"\nSTOP RUN."
    );
    text.lines().map(|l| format!("       {l}\n")).collect()
}

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_in(source, dialect, "UTF-8")
}

/// As [`lowered`], for a source in `encoding`, which the model is given (`Options::encoding`): the text is not read from a
/// file, and the model takes no encoding from the thread.
fn lowered_in(source: &str, dialect: Dialect, encoding: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(dialect)).clone();
    rules.platform = Some(Platform::Windows);
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, encoding: Some(encoding.to_string()), ..Options::of(dialect) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What the program shows.
#[track_caller]
fn shown(names: &str, picture: &str, dialect: Dialect) -> String {
    let programs = lowered(&source(names, picture), dialect).unwrap_or_else(|e| panic!("{dialect:?} {names}: {e:?}"));
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// Why it is refused, which must have `expected`.
#[track_caller]
fn refused(names: &str, picture: &str, dialect: Dialect, expected: &str) {
    let e = lowered(&source(names, picture), dialect).map(|_| ()).unwrap_err();
    assert!(e.iter().any(|e| e.contains(expected)), "{dialect:?} {names}: {expected}: {e:?}");
}

/// A hexadecimal literal is an alphanumeric one, and so can be the currency sign: X"40" is `@`, and
/// X"24" is `$`. As cobc 3.2 shows "[ @5.00]" for X"40" with @@9.99 in all its -std.
#[test]
fn hexadecimal_literals() {
    for dialect in DIALECTS {
        // Only hexadecimal digits, in pairs: no sign, as `from_str_radix` would take.
        for literal in ["X\"+4\"", "X\"-1\"", "X\"G0\""] {
            refused(&format!("CURRENCY SIGN IS {literal}"), "9", dialect, "as it is not a right hexadecimal literal");
        }
        assert_eq!(shown("CURRENCY SIGN IS X\"40\"", "@@9.99", dialect), "[ @5.00]\n", "{dialect:?}");
        assert_eq!(shown("CURRENCY SIGN IS X'40'", "@@9.99", dialect), "[ @5.00]\n", "{dialect:?}");
        assert_eq!(shown("CURRENCY SIGN IS X\"24\"", "$$9.99", dialect), "[ $5.00]\n", "{dialect:?}");
        assert_eq!(shown("CURRENCY SIGN IS \"@\"", "@@9.99", dialect), "[ @5.00]\n", "{dialect:?}");
        // Not hexadecimal.
        // An odd number of digits only for Micro Focus, with a zero before them (HRLHLHCLANU014F001): X"4" is X"04".
        match dialect {
            Dialect::MicroFocus => assert_eq!(shown("CURRENCY SIGN IS X\"4\"", "9", dialect), "[5]\n"),
            _ => refused("CURRENCY SIGN IS X\"4\"", "9", dialect, "not a right hexadecimal literal"),
        }
        refused("CURRENCY SIGN IS X\"4G\"", "9", dialect, "not a right hexadecimal literal");
    }
}

/// Without PICTURE SYMBOL the literal is one character, for IBM ("Must be a single character"),
/// Micro Focus (HRLHLHPDF205) and cobc 3.2 ("currency symbol must be one character long"), also
/// when it is a hexadecimal literal. Doubled quotes are one.
#[test]
fn one_character() {
    for dialect in DIALECTS {
        for names in ["CURRENCY SIGN IS X\"4041\"", "CURRENCY SIGN IS \"@@\"", "CURRENCY SIGN IS \"\""] {
            refused(names, "9", dialect, "must be one character without PICTURE SYMBOL");
        }
        // One quote, which none of them allow.
        refused("CURRENCY SIGN IS \"\"\"\"", "9", dialect, "'\"' cannot be one");
        refused("CURRENCY SIGN IS X\"22\"", "9", dialect, "'\"' cannot be one");
    }
}

/// The characters which each one excludes without PICTURE SYMBOL. IBM: 0-9, A B C D E G N P R S U V X
/// Z in both cases, space and + - , . * / ; ( ) " = ', and lower case f h i j k l m o q t w y are
/// allowed. Micro Focus (HRLHLHPDF205): 0-9, A B D L P S V X Z in both cases and space, for MF also
/// E, N and G but not C and R, and + - , . * / ; ( ) " =; a currency symbol in lower case is that in
/// upper case. cobc 3.2: 0-9, A B C D E N P R S V X Z in both cases, space and + - , . * / ; ( ) " = '.
#[test]
fn excluded_characters() {
    let excluded = |dialect: Dialect, chars: &str| {
        for c in chars.chars() {
            refused(&format!("CURRENCY SIGN IS \"{c}\""), "9", dialect, &format!("{c:?} cannot be one"));
        }
    };
    let allowed = |dialect: Dialect, chars: &str| {
        for c in chars.chars() {
            assert!(lowered(&source(&format!("CURRENCY SIGN IS \"{c}\""), "9"), dialect).is_ok(), "{dialect:?} {c}");
        }
    };
    let common = "0123456789 ABDPSVXZabdpsvxz+-,.*/;()=";
    excluded(Dialect::Ibm, common);
    excluded(Dialect::Ibm, "CEGNRUcegnru'");
    allowed(Dialect::Ibm, "fhijklmoqtwy@#");
    excluded(Dialect::MicroFocus, common);
    excluded(Dialect::MicroFocus, "LlENGeng");
    allowed(Dialect::MicroFocus, "CRUcru'@#");
    excluded(Dialect::GnuCobol, common);
    excluded(Dialect::GnuCobol, "CENRcenr'");
    allowed(Dialect::GnuCobol, "GULgul@#");
    // As cobc 3.2 shows it.
    assert_eq!(shown("CURRENCY SIGN IS \"U\"", "UU9.99", Dialect::GnuCobol), "[ U5.00]\n");
    assert_eq!(shown("CURRENCY SIGN IS X\"55\"", "UU9.99", Dialect::MicroFocus), "[ U5.00]\n");
}

/// With PICTURE SYMBOL, literal-6 is the currency string, of one or more characters, and literal-7
/// the symbol. IBM excludes 0-9 and + - . , from the string; Micro Focus 0-9 and + - , . *, wants a
/// character which is not a space, and at most 32 bytes (HRLHLHPDF205); cobc 3.2 refuses what Micro
/// Focus does. literal-7 is one character, which is excluded as literal-6 is without PICTURE SYMBOL
/// (for Micro Focus without L, which it allows there; for IBM and cobc 3.2 the same).
#[test]
fn picture_symbols() {
    for dialect in DIALECTS {
        refused("CURRENCY SIGN IS \"E1\" PICTURE SYMBOL \"@\"", "9", dialect, "'1' cannot be in it");
        refused("CURRENCY SIGN IS \"E+\" PICTURE SYMBOL \"@\"", "9", dialect, "'+' cannot be in it");
        refused("CURRENCY SIGN IS \"@\" PICTURE SYMBOL \"AB\"", "9", dialect, "must be one character");
        refused("CURRENCY SIGN IS \"@\" PICTURE SYMBOL \"Z\"", "9", dialect, "'Z' cannot be one");
        refused("CURRENCY SIGN IS \"@\" PICTURE SYMBOL X\"5A\"", "9", dialect, "'Z' cannot be one");
        // The same symbol as the string.
        assert_eq!(shown("CURRENCY SIGN IS \"@\" PICTURE SYMBOL \"@\"", "@@9.99", dialect), "[ @5.00]\n");
        assert_eq!(shown("CURRENCY SIGN IS X\"40\" PICTURE SYMBOL X\"40\"", "@@9.99", dialect), "[ @5.00]\n");
    }
    refused("CURRENCY SIGN IS \"E*R\" PICTURE SYMBOL \"@\"", "9", Dialect::MicroFocus, "'*' cannot be in it");
    refused("CURRENCY SIGN IS \"E*R\" PICTURE SYMBOL \"@\"", "9", Dialect::GnuCobol, "'*' cannot be in it");
    assert!(lowered(&source("CURRENCY SIGN IS \"E*R\" PICTURE SYMBOL \"@\"", "9"), Dialect::Ibm).is_ok());
    refused("CURRENCY SIGN IS \"  \" PICTURE SYMBOL \"@\"", "9", Dialect::MicroFocus, "not a space");
    refused("CURRENCY SIGN IS \"  \" PICTURE SYMBOL \"@\"", "9", Dialect::GnuCobol, "not a space");
    let long = format!("CURRENCY SIGN IS\n    \"{}\"\n    PICTURE SYMBOL \"@\"", "Y".repeat(33));
    refused(&long, "9", Dialect::MicroFocus, "only have 32 bytes");
    assert!(lowered(&source(&long, "9"), Dialect::Ibm).is_ok());
    assert!(lowered(&source(&long.replace(&"Y".repeat(33), &"Y".repeat(32)), "9"), Dialect::MicroFocus).is_ok());
}

/// A currency string of PICTURE SYMBOL which is not its symbol, as EUR for @: the first occurrence of the
/// symbol adds the characters of the string to the size of the item, each other one adds one, and editing
/// puts in the string where the symbol would be, by fixed or floating insertion (p. 129-130, 210 and 221-223
/// of the Language Reference of Enterprise COBOL 6.4; HRLHLHPDF205 and HRLHLHPDF40G). Moving from the item
/// takes the string off again. cobc 3.2 puts in the symbol: "EUR" WITH PICTURE SYMBOL "@" edits 5 in @@9.99
/// as "[ @5.00]", which GnuCOBOL follows.
#[test]
fn currency_strings() {
    let eur = "CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"@\"";
    let program = |picture: &str, procedure: &str| {
        source(eur, picture).replace("MOVE 5 TO E\n", &format!("{}\n", procedure.replace('\n', "\n       ")))
            .replace("01 E PIC", "01 N PIC 9(3)V99.\n       01 L PIC 99.\n       01 E PIC")
    };
    let edited = |picture: &str, procedure: &str, dialect: Dialect| {
        let programs = lowered(&program(picture, procedure), dialect).unwrap_or_else(|e| panic!("{picture}: {e:?}"));
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        String::from_utf8(out).unwrap()
    };
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        // Fixed insertion: 3 + 4 characters.
        let fixed = "MOVE 5 TO E\nMOVE FUNCTION LENGTH(E) TO L\nDISPLAY L";
        assert_eq!(edited("@9.99", fixed, dialect), "07\n[EUR5.00]\n", "{dialect:?}");
        // Floating insertion: 3 + 2 for the @, and 4.
        let floating = "MOVE 5 TO E\nDISPLAY \"[\" E \"]\"\nMOVE 123.45 TO E\nDISPLAY \"[\" E \"]\"\n\
                        MOVE 0 TO E\nDISPLAY \"[\" E \"]\"\nMOVE FUNCTION LENGTH(E) TO L\nDISPLAY L";
        assert_eq!(edited("@@@9.99", floating, dialect), "[  EUR5.00]\n[EUR123.45]\n[  EUR0.00]\n09\n[  EUR0.00]\n", "{dialect:?}");
        // All digits floating: zero is all spaces, as many as the item has.
        assert_eq!(edited("@@@@", "MOVE 0 TO E", dialect), "[      ]\n", "{dialect:?}");
        assert_eq!(edited("@@@@", "MOVE 12 TO E", dialect), "[ EUR12]\n", "{dialect:?}");
        // With CR after it.
        assert_eq!(edited("@@9.99CR", "MOVE -5 TO E", dialect), "[ EUR5.00CR]\n", "{dialect:?}");
        // Moved back to a number.
        let back = "MOVE 12.5 TO E\nMOVE E TO N\nDISPLAY N\nMOVE 0 TO E\nMOVE E TO N\nDISPLAY N\nMOVE 12.5 TO E";
        assert_eq!(edited("@@@9.99", back, dialect), "01250\n00000\n[ EUR12.50]\n", "{dialect:?}");
        // With * for every digit, zero is all asterisks but the decimal point, also where the string would
        // be (p. 224; HRLHLHPDF40G), and back to a number.
        let stars = "MOVE 0 TO E\nDISPLAY \"[\" E \"]\"\nMOVE E TO N\nDISPLAY N\nMOVE 5 TO E";
        assert_eq!(edited("@***.**", stars, dialect), "[******.**]\n00000\n[EUR**5.00]\n", "{dialect:?}");
        // BLANK WHEN ZERO: all spaces.
        let blank = "MOVE 0 TO E\nDISPLAY \"[\" E \"]\"\nMOVE E TO N\nDISPLAY N\nMOVE 5 TO E";
        assert_eq!(edited("@Z9.99 BLANK WHEN ZERO", blank, dialect), "[        ]\n00000\n[EUR 5.00]\n", "{dialect:?}");
        // Where no picture has it.
        assert_eq!(shown(eur, "Z9.99", dialect), "[ 5.00]\n");
    }
    assert_eq!(shown(eur, "@@9.99", Dialect::GnuCobol), "[ @5.00]\n");
}

/// A currency symbol in lower case, which IBM and Micro Focus allow (p. 129-130 of the Language Reference of
/// Enterprise COBOL 6.4; HRLHLHPDF205): without PICTURE SYMBOL it is also the currency string, which editing puts
/// in as it is. Micro Focus takes the symbol in upper case in a picture as the same symbol; for IBM "D" and "d"
/// are different symbols ("Unlike all other PICTURE clause symbols, currency symbols are case sensitive", p. 129),
/// so that with "f" an "F" in a picture is no symbol and the item is refused, and two which differ only in case
/// are refused, as pictures are read here in upper case.
#[test]
fn symbols_in_lower_case() {
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        assert_eq!(shown("CURRENCY SIGN IS \"f\"", "ff9.99", dialect), "[ f5.00]\n", "{dialect:?}");
        assert_eq!(shown("CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"f\"", "f9.99", dialect), "[EUR5.00]\n", "{dialect:?}");
    }
    assert_eq!(shown("CURRENCY SIGN IS \"f\"", "FF9.99", Dialect::MicroFocus), "[ f5.00]\n");
    let case = "which is not the currency symbol 'f', as currency symbols are case sensitive (the CURRENCY SIGN clause, p. 129 of the Language Reference of Enterprise COBOL 6.4)";
    refused("CURRENCY SIGN IS \"f\"", "FF9.99", Dialect::Ibm, &format!("picture FF9.99 has 'F', {case}"));
    refused("CURRENCY SIGN IS \"f\"", "fF9.99", Dialect::Ibm, &format!("picture fF9.99 has 'F', {case}"));
    refused("CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"f\"", "F9.99", Dialect::Ibm, &format!("picture F9.99 has 'F', {case}"));
    // Upper case symbols are not changed by it.
    assert_eq!(shown("CURRENCY SIGN IS \"F\"", "FF9.99", Dialect::Ibm), "[ F5.00]\n");
    refused("CURRENCY SIGN IS \"F\" CURRENCY SIGN IS \"f\"", "9", Dialect::Ibm, "\"F\" and \"f\", which differ only in case");
}


/// The 32 bytes of a currency string of Micro Focus (HRLHLHPDF205) are bytes of the encoding of the source,
/// counted per character: ≒, which Shift_JIS has twice (X'81E0' and X'8790', the NEC duplicates), has two
/// bytes either way, not the three of UTF-8, so that sixteen of them are 32 bytes. A U+FFFD, which stands for
/// bytes which were no character of the encoding, has no known length: refused, not counted as UTF-8.
#[test]
fn currency_string_bytes_in_the_encoding_of_the_source() {
    let string = |s: &str| format!("CURRENCY SIGN IS\n    \"{s}\"\n    PICTURE SYMBOL \"@\"");
    let errors = |s: &str| {
        cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
        let found = lowered_in(&source(&string(s), "9"), Dialect::MicroFocus, "Shift_JIS").err().unwrap_or_default();
        cobaltite_core::util::set_thread_source_encoding(None).unwrap();
        found
    };
    let sixteen = errors(&"≒".repeat(16));
    assert!(!sixteen.iter().any(|e| e.contains("bytes")), "{sixteen:?}");
    assert!(errors(&"≒".repeat(17)).iter().any(|e| e.contains("can only have 32 bytes, by HRLHLHPDF205")));
    let bad = errors("E\u{FFFD}");
    let why = "has bytes which are no character of Shift_JIS, the encoding of the source, so that it is not known how many bytes it has";
    assert!(bad.iter().any(|e| e.contains(why) && e.contains("HRLHLHPDF205")), "{bad:?}");
}

/// [MF] A currency string of characters other than ASCII is refused where a picture uses it (the
/// semantics, `Picture`), so that the IR and Java, which edit with the bytes of the string
/// (`with_currency_string`), never get its UTF-8 bytes in place of those of the source: ≒ is X'81E0'
/// or X'8790' in Shift_JIS, E2 89 92 in UTF-8 (HRLHLHPDF205).
#[test]
fn currency_string_beyond_ascii_is_refused_in_a_picture_hrlhlhpdf205() {
    let names = "CURRENCY SIGN IS\n    \"\u{2252}\"\n    PICTURE SYMBOL \"@\"";
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let e = lowered_in(&source(names, "@9"), Dialect::MicroFocus, "Shift_JIS").map(|_| ()).unwrap_err();
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert!(e.iter().any(|e| e.contains("whose currency string \"\u{2252}\" has characters not in ASCII, in which numbers are edited here")), "{e:?}");
}

/// [MF] The CURRENCY SIGN clause can be repeated (HRLHLHPDF205): the first one takes the place of the default `$` of
/// CURRENCY-SIGN (HRCDRHCDIR2B), the next ones add their symbols, also after a first one of `$`.
#[test]
fn repeated_clauses_after_the_default_sign_hrlhlhpdf205() {
    let names = "CURRENCY SIGN IS \"$\"\n    CURRENCY SIGN IS \"F\"";
    assert_eq!(shown(names, "$$9", Dialect::MicroFocus), "[ $5]\n");
    assert_eq!(shown(names, "FF9", Dialect::MicroFocus), "[ F5]\n");
    let names = "CURRENCY SIGN IS \"F\"\n    CURRENCY SIGN IS \"$\"";
    assert_eq!(shown(names, "$$9", Dialect::MicroFocus), "[ $5]\n");
    assert_eq!(shown(names, "FF9", Dialect::MicroFocus), "[ F5]\n");
}

/// [MF] CURRENCY-SIGN"92" in a source in Shift_JIS, where the byte X'5C' is shown as a yen sign: the picture
/// with that byte is edited with it (HRCDRHCDIR2B), and `$` is then no currency symbol.
#[test]
fn currency_sign_92_in_shift_jis_hrcdrhcdir2b() {
    let program = |picture: &str| {
        let text = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E PIC {picture}.\n\
             PROCEDURE DIVISION.\nMOVE 5 TO E\nDISPLAY \"[\" E \"]\"\nSTOP RUN."
        );
        "      $SET CURRENCY-SIGN\"92\"\n".to_string() + &text.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let yen = lowered_in(&program("\\\\\\9"), Dialect::MicroFocus, "Shift_JIS");
    let dollar = lowered_in(&program("$$$9"), Dialect::MicroFocus, "Shift_JIS").map(|_| ());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let mut out = Vec::new();
    run(&yen.unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(out, b"[  \x5C5]\n");
    let errors = dollar.unwrap_err();
    assert!(errors.iter().any(|e| e == r#"the length of E is not known: unsupported symbol $ in picture $$$9, which is no currency symbol with CURRENCY-SIGN"92", that is \ alone (HRCDRHCDIR2B)"#), "{errors:?}");
}

/// literal-6 and literal-7 "must be an alphanumeric literal" (HRLHLHPDF205 of Enterprise Developer 2.1, oLEqF36k47ngfVeYoHp92w
/// of Visual COBOL 12.0), and a control literal is one (sDXRGYUoaJHOkfAISrLPSQ of 12.0). What is refused in one is refused here:
/// a wrong escape sequence, the empty one (UDT063), and an escape sequence with CHARSET"EBCDIC" (UDT062).
#[test]
fn control_literals_as_currency_sign_oleqf36k47ngfveyohp92w() {
    let mf = Dialect::MicroFocus;
    assert_eq!(shown("CURRENCY SIGN IS c\"@\"", "@@9.99", mf), "[ @5.00]\n");
    assert_eq!(shown("CURRENCY SIGN IS C'@'", "@@9.99", mf), "[ @5.00]\n");
    assert_eq!(shown("CURRENCY SIGN IS c\"\\\\\" PICTURE SYMBOL C\"@\"", "@@9.99", mf), "[ \\5.00]\n");
    refused("CURRENCY SIGN IS c\"\\N\"", "9", mf, "\\N is no escape sequence");
    refused("CURRENCY SIGN IS c\"\"", "9", mf, "(UDT063 unspecified.data.empty-control-literal-mf");
    let ebcdic = format!("      $SET CHARSET\"EBCDIC\"\n{}", source("CURRENCY SIGN IS c\"\\\\\" PICTURE SYMBOL \"@\"", "9"));
    let e = lowered(&ebcdic, mf).map(|_| ()).unwrap_err();
    assert!(e.iter().any(|e| e.contains("(UDT062 unspecified.data.control-literal-ebcdic-mf")), "{e:?}");
}
