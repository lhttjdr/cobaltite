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

/// The programs of a source for Micro Focus in an encoding, with levels of the policy.
fn euro_in(encoding: &str, source: &str, levels: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    cobaltite_core::util::set_thread_source_encoding(Some(encoding)).unwrap();
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take(levels).unwrap();
    let options = Options { rules: rules.into(), encoding: Some(encoding.to_string()), ..Options::of(Dialect::MicroFocus) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: encoding == "UTF-8", coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    programs
}

/// The bytes which a program in an encoding shows.
#[track_caller]
fn euro_shown(encoding: &str, source: &str) -> Vec<u8> {
    let programs = euro_in(encoding, source, "refuse").unwrap_or_else(|e| panic!("{encoding}: {e:?}\n{source}"));
    let mut out = Vec::new();
    run(&programs, &mut out, &mut Vec::new()).unwrap();
    out
}

/// A program with `names` in SPECIAL-NAMES, `data` and `procedure`.
fn euro_source(names: &str, data: &str, procedure: &str) -> String {
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{names}.\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN."
    );
    text.lines().map(|l| format!("       {l}\n")).collect()
}

const EURO: &str = "CURRENCY SIGN IS \"\u{20AC}\"\n    WITH PICTURE SYMBOL \"Q\"";

/// The euro in each encoding: three bytes, two (〒, as Shift_JIS has no euro) and one.
const ENCODINGS: [(&str, char, &[u8]); 3] = [("UTF-8", '\u{20AC}', b"\xE2\x82\xAC"), ("Shift_JIS", '\u{3012}', b"\x81\xA7"), ("windows-1252", '\u{20AC}', b"\x80")];

/// [MF] A currency string of a character which is not in ASCII, as the euro for Q in the tutorial on JSON GENERATE
/// (abk1742952287635, cpb1742952288102): an edited number has its bytes in the encoding of the source, fixed and floating, with
/// DECIMAL-POINT IS COMMA and BLANK WHEN ZERO, and a number is taken out of it again (HRLHLHPDF205, HRLHLHPDF40G).
#[test]
fn currency_string_beyond_ascii_hrlhlhpdf205_abk1742952287635() {
    for (encoding, character, bytes) in ENCODINGS {
        let names = EURO.replace('\u{20AC}', &character.to_string());
        let shows = |names: &str, picture: &str, procedure: &str, expected: &str| {
            let source = euro_source(names, &format!("01 E PIC {picture}.\n01 N PIC 9(5)."), procedure);
            let expected: Vec<u8> = expected.split('@').collect::<Vec<_>>().iter().enumerate().flat_map(|(i, part)| [if i == 0 { &[][..] } else { bytes }, part.as_bytes()].concat()).collect();
            assert_eq!(euro_shown(encoding, &source), expected, "{encoding} {picture} {procedure}");
        };
        shows(&names, "Q99,999", "MOVE 40000 TO E\nDISPLAY E", "@40,000\n");
        shows(&names, "q99,999", "MOVE 40000 TO E\nDISPLAY E", "@40,000\n");
        shows(&names, "QQQ,QQ9", "MOVE 1234 TO E\nDISPLAY E", " @1,234\n");
        shows(&names, "Q99,999", "MOVE 40000 TO E\nMOVE E TO N\nDISPLAY N", "40000\n");
        shows(&names, "Q99,999", "MOVE 40000 TO E\nCOMPUTE N = FUNCTION NUMVAL-C(E)\nDISPLAY N", "40000\n");
        shows(&names, "Q99,999", &format!("MOVE 40000 TO E\nIF E = \"{character}40,000\" DISPLAY \"same\""), "same\n");
        shows(&format!("{names}\n    DECIMAL-POINT IS COMMA"), "Q99.999,99", "MOVE 40000,5 TO E\nDISPLAY E", "@40.000,50\n");
        shows(&names, "Q99 BLANK WHEN ZERO", "MOVE 0 TO E\nDISPLAY \"[\" E", &format!("[{}\n", " ".repeat(bytes.len() + 2)));
        // Each picture has the string of its symbol.
        shows(&format!("{names}\n    CURRENCY SIGN IS \"EUR\"\n    PICTURE SYMBOL \"U\""), "Q99.\n01 F PIC U99", "MOVE 5 TO E F\nDISPLAY E F", "@05EUR05\n");
    }
}

/// [MF] JSON GENERATE and XML GENERATE of the group whose last item has the euro end the run, at every level: no page tells the code page from
/// which characters beyond ASCII become UTF-8 (UXJ025), though the tutorial shows `"salary":"€40,000"` (cpb1742952288102).
#[test]
fn currency_string_beyond_ascii_in_json_and_xml_cpb1742952288102() {
    let data = "01 G.\n  05 K PIC 9.\n  05 SALARY PIC Q99,999.\n01 R PIC X(80).\n01 C PIC 99.";
    for encoding in ["UTF-8", "windows-1252"] {
        for verb in ["JSON", "XML"] {
            let source = euro_source(EURO, data, &format!("MOVE 1 TO K\nMOVE 40000 TO SALARY\nDISPLAY \"runs\"\n{verb} GENERATE R FROM G COUNT IN C\nDISPLAY R(1:C)"));
            for level in ["refuse", "unguaranteed"] {
                let mut out = Vec::new();
                let Err(cobaltite_interp::Failure::Program { text, .. }) = run(&euro_in(encoding, &source, level).unwrap(), &mut out, &mut Vec::new()) else { panic!("{encoding} {verb} {level}") };
                assert!(text.starts_with(&format!("not supported: characters other than ASCII in SALARY for {verb} GENERATE of Micro Focus (UXJ025 ")), "{text}");
                assert_eq!(out, b"runs\n");
            }
        }
    }
}

/// [MF] UDT066: where the string has a character of several bytes, a place which needs the length of the item is refused before anything
/// runs, as "the number of characters" does not tell whether these are bytes (HRLHLHPDF40G); at `unguaranteed` they are, with a warning. A character of
/// one byte has no such places.
#[test]
fn length_of_a_wide_currency_string_udt066_hrlhlhpdf40g() {
    let one = "01 E PIC Q99.";
    let places = [
        ("01 G.\n  05 E PIC Q99.\n  05 B PIC X.", "MOVE 5 TO E", "B, which is behind E in its group"),
        ("01 G.\n  05 E PIC Q99 OCCURS 2.", "MOVE 5 TO E(1)", "E in a table"),
        ("01 E PIC Q99.\n01 X REDEFINES E PIC X(3).", "MOVE 5 TO E", "a REDEFINES of E"),
        ("01 X PIC X(9).\n01 E REDEFINES X PIC Q99.", "MOVE 5 TO E", "the REDEFINES of E"),
        ("01 G.\n  05 E PIC Q99.\n  66 M RENAMES E.", "MOVE 5 TO E", "the RENAMES of M"),
        ("01 G.\n  05 E PIC Q99.\n01 X PIC X(9).", "MOVE G TO X", "G is used here"),
        (one, "MOVE LENGTH OF E TO N", "E is used here"),
        (one, "MOVE FUNCTION LENGTH(E) TO N", "E is used here"),
        (one, "MOVE E(1:1) TO X9", "E is used here"),
        (one, "CALL \"S\" USING E", "E is used here"),
    ];
    for (data, procedure, expected) in places {
        let source = euro_source(EURO, &format!("{data}\n01 N PIC 99.\n01 X9 PIC X(9)."), &format!("DISPLAY \"runs\"\n{procedure}"));
        for level in ["refuse", "measured"] {
            let errors = euro_in("UTF-8", &source, level).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(expected) && e.contains("(UDT066 unspecified.data.length-of-wide-currency-string-mf")), "{procedure}: {errors:?}");
        }
        if !procedure.starts_with("CALL") {
            assert!(euro_in("windows-1252", &source, "refuse").is_ok_and(|p| p[0].unspecified_notices.is_empty()), "{procedure}");
            let accepted = euro_in("UTF-8", &source, "UDT066=unguaranteed").unwrap_or_else(|e| panic!("{procedure}: {e:?}"));
            assert_eq!(accepted[0].unspecified_notices.iter().map(|n| n.code.to_string()).collect::<Vec<_>>(), ["UDT066"], "{procedure}");
        }
    }
    // The three bytes of the euro and two digits.
    let source = euro_source(EURO, "01 G.\n  05 E PIC Q99.\n  05 B PIC X VALUE \"b\".\n01 N PIC 99.", "MOVE 5 TO E\nMOVE LENGTH OF E TO N\nDISPLAY N G");
    let mut out = Vec::new();
    run(&euro_in("UTF-8", &source, "UDT066=unguaranteed").unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "05\u{20AC}05b\n");
    let file = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           CURRENCY SIGN IS \"\u{20AC}\"\n           PICTURE SYMBOL \"Q\".\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO \"f.dat\".\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 E PIC Q99.\n       PROCEDURE DIVISION.\n           DISPLAY \"runs\".\n           STOP RUN.\n";
    let errors = euro_in("UTF-8", file, "refuse").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("E in the record of a file") && e.contains("(UDT066 ")), "{errors:?}");
}

/// [MF] The analysis gives the length by bytes, and says that it is only assumed (UDT066, HRLHLHPDF40G): for the item, its group and what is behind it, not
/// for what is before it or in another record.
#[test]
fn length_of_a_wide_currency_string_is_assumed_udt066_hrlhlhpdf40g() {
    let source = euro_source(EURO, "01 G.\n  05 A PIC X.\n  05 E PIC Q99.\n  05 B PIC X.\n01 N PIC 99.", "MOVE 5 TO E");
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
    let tree = results.tree.unwrap();
    for (encoding, size, assumed) in [("UTF-8", 5, true), ("windows-1252", 3, false)] {
        let model = cobaltite_semantics::analyze(&tree, Options { encoding: Some(encoding.to_string()), ..Options::of(Dialect::MicroFocus) });
        let found: Vec<_> = model.programs[0].items.iter().map(|i| i.layout.map(|l| (l.offset, l.size, l.assumed)).unwrap()).collect();
        assert_eq!(found, [(0, size + 2, assumed), (0, 1, false), (1, size, assumed), (1 + size, 1, assumed), (0, 2, false)], "{encoding}");
    }
}

/// [MF] The euro without PICTURE SYMBOL is "a single character" which is not on the list of syntax rule 22 (HRLHLHPDF205), and so the
/// symbol too, where it is one byte. Where it has several, whether it is a single character is the point UDT067.
#[test]
fn wide_currency_sign_without_picture_symbol_udt067_hrlhlhpdf205() {
    let source = euro_source("CURRENCY SIGN IS \"\u{20AC}\"", "01 E PIC \u{20AC}99.", "MOVE 5 TO E\nDISPLAY E");
    assert_eq!(euro_shown("windows-1252", &source), b"\x8005\n");
    for level in ["refuse", "unguaranteed"] {
        let errors = euro_in("UTF-8", &source, level).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("write PICTURE SYMBOL") && e.contains("(UDT067 ")), "{errors:?}");
    }
    // The analysis has no length for the item, nor for its group, and `check` tells why; in windows-1252 it is 3.
    let source = euro_source("CURRENCY SIGN IS \"\u{20AC}\"", "01 G.\n  05 E PIC \u{20AC}99.", "STOP RUN");
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
    let tree = results.tree.unwrap();
    for (encoding, expected) in [("UTF-8", None), ("windows-1252", Some(3))] {
        let model = cobaltite_semantics::analyze(&tree, Options { encoding: Some(encoding.to_string()), ..Options::of(Dialect::MicroFocus) });
        let program = &model.programs[0];
        assert_eq!(program.items.iter().map(|i| i.layout.map(|l| l.size)).collect::<Vec<_>>(), [expected; 2], "{encoding}");
        let told = program.issues.iter().filter(|i| i.id == cobaltite_semantics::ids::DATA_PICTURE && i.certainty == cobaltite_semantics::Certainty::Sure && i.text.contains("(UDT067 ")).count();
        assert_eq!(told, usize::from(expected.is_none()), "{encoding}: {:?}", program.issues);
    }
}

/// [IBM] A sign which is not in ASCII, without PICTURE SYMBOL, has one position for each symbol of the picture ("CURRENCY SIGN clause" and
/// p. 210 of the Language Reference of Enterprise COBOL 6.4), so that the length of the item is known; editing with it is refused.
#[test]
fn pound_sign_without_picture_symbol_enterprise_cobol_6_4_p210() {
    let source = source("CURRENCY SIGN IS \"\u{A3}\"", "\u{A3}99");
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
    let options = Options { encoding: Some("UTF-8".into()), ..Options::of(Dialect::Ibm) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let item = model.programs[0].items.iter().find(|i| i.name.as_deref() == Some("E")).unwrap();
    assert_eq!(item.picture.as_ref().map(|p| p.positions), Some(3));
    let errors = lowered(&source, Dialect::Ibm).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the currency sign \u{A3} is not supported")), "{errors:?}");
}

/// [MF] In a source in Shift_JIS the byte X'5C', shown as a yen sign, is the currency sign and symbol (HRLHLHPDF205).
#[test]
fn yen_sign_of_shift_jis_as_currency_sign_hrlhlhpdf205() {
    let source = euro_source("CURRENCY SIGN IS \"\\\"", "01 E PIC \\\\9.", "MOVE 5 TO E\nDISPLAY E");
    assert_eq!(euro_shown("Shift_JIS", &source), b" \x5C5\n");
}

/// [MF] What the string cannot be: with CHARSET"EBCDIC" its bytes at run time are not known here, a national item does not take it,
/// and a national literal is none (HRLHLHPDF205: "must be an alphanumeric literal"). A program which has the clause and no picture with the symbol runs.
#[test]
fn currency_string_beyond_ascii_refused_hrlhlhpdf205() {
    let procedure = "DISPLAY \"runs\"\nMOVE 5 TO E";
    let errors = |source: &str| euro_in("UTF-8", source, "refuse").map(|_| ()).unwrap_err();
    let ebcdic = errors(&format!("      $SET CHARSET\"EBCDIC\"\n{}", euro_source(EURO, "01 E PIC Q99.", procedure)));
    assert!(ebcdic.iter().any(|e| e.contains("with CHARSET\"EBCDIC\" or RUNTIME-ENCODING, as its bytes at run time are not known here")), "{ebcdic:?}");
    let national = errors(&euro_source(EURO, "01 E PIC Q99 USAGE NATIONAL.", procedure));
    assert!(national.iter().any(|e| e.contains("not supported: E, and other items with USAGE NATIONAL")), "{national:?}");
    let literal = errors(&euro_source("CURRENCY SIGN IS N\"E\"\n    PICTURE SYMBOL \"Q\"", "01 E PIC Q99.", procedure));
    assert!(literal.iter().any(|e| e.contains("N\"E\" cannot be the currency sign")), "{literal:?}");
    assert_eq!(euro_shown("UTF-8", &euro_source(EURO, "01 E PIC 99.", "MOVE 5 TO E\nDISPLAY E")), b"05\n");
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
/// a wrong escape sequence, and an escape sequence with CHARSET"EBCDIC" (UDT062). One
/// without a character is a space (COBCH1178, son1742953227627), which cannot be the sign.
#[test]
fn control_literals_as_currency_sign_oleqf36k47ngfveyohp92w() {
    let mf = Dialect::MicroFocus;
    assert_eq!(shown("CURRENCY SIGN IS c\"@\"", "@@9.99", mf), "[ @5.00]\n");
    assert_eq!(shown("CURRENCY SIGN IS C'@'", "@@9.99", mf), "[ @5.00]\n");
    assert_eq!(shown("CURRENCY SIGN IS c\"\\\\\" PICTURE SYMBOL C\"@\"", "@@9.99", mf), "[ \\5.00]\n");
    refused("CURRENCY SIGN IS c\"\\N\"", "9", mf, "\\N is no escape sequence");
    refused("CURRENCY SIGN IS c\"\"", "9", mf, "c\"\" cannot be the currency sign, as ' ' cannot be one, by HRLHLHPDF205");
    let ebcdic = format!("      $SET CHARSET\"EBCDIC\"\n{}", source("CURRENCY SIGN IS c\"\\\\\" PICTURE SYMBOL \"@\"", "9"));
    let e = lowered(&ebcdic, mf).map(|_| ()).unwrap_err();
    assert!(e.iter().any(|e| e.contains("(UDT062 unspecified.data.control-literal-ebcdic-mf")), "{e:?}");
}
