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
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(dialect)).clone();
    rules.platform = Some(Platform::Windows);
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(dialect) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true }).map_err(|e| e.into_iter().map(|e| e.text).collect())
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
        assert_eq!(shown("CURRENCY SIGN IS X\"40\"", "@@9.99", dialect), "[ @5.00]\n", "{dialect:?}");
        assert_eq!(shown("CURRENCY SIGN IS X'40'", "@@9.99", dialect), "[ @5.00]\n", "{dialect:?}");
        assert_eq!(shown("CURRENCY SIGN IS X\"24\"", "$$9.99", dialect), "[ $5.00]\n", "{dialect:?}");
        assert_eq!(shown("CURRENCY SIGN IS \"@\"", "@@9.99", dialect), "[ @5.00]\n", "{dialect:?}");
        // Not hexadecimal.
        refused("CURRENCY SIGN IS X\"4\"", "9", dialect, "not a right hexadecimal literal");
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

/// A currency string of PICTURE SYMBOL which is not its symbol, as EUR for U: editing puts in only
/// the symbol, so a picture with it is refused for IBM and Micro Focus. cobc 3.2 puts in the
/// symbol: "EUR" WITH PICTURE SYMBOL "@" edits 5 in @@9.99 as "[ @5.00]".
#[test]
fn currency_strings() {
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        refused("CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"@\"", "@@9.99", dialect, "stands for \"EUR\" by PICTURE SYMBOL");
        // Where no picture has it.
        assert_eq!(shown("CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"@\"", "Z9.99", dialect), "[ 5.00]\n");
    }
    assert_eq!(shown("CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"@\"", "@@9.99", Dialect::GnuCobol), "[ @5.00]\n");
}
