//! Strict mode: what a dialect does not have gets reported, and nothing else.

use std::rc::Rc;

use koopa_core::grammar::Grammars;
use koopa_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat, DIALECTS};

thread_local! {
    static GRAMMARS: Rc<Grammars> = Rc::new(koopa_grammars::build_grammars().0);
}

fn parse(source: &str, dialect: &str) -> ParseResults {
    let strict = Some(Dialect::from_name(dialect).unwrap());
    let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
    CobolParser::with_grammars(config, GRAMMARS.with(Rc::clone)).unwrap().parse_string(source)
}

fn program(data: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\nMAIN.\n{statements}\n"
    )
}

/// The words at which strict mode objects.
fn objections(source: &str, dialect: &str) -> Vec<String> {
    let r = parse(source, dialect);
    assert!(r.valid, "{:?} in {}", r.errors, source);
    r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect()
}

/// Who objects to the statement.
fn who(data: &str, statement: &str) -> Vec<&'static str> {
    let source = program(data, statement);
    DIALECTS.iter().map(|d| d.name).filter(|d| !objections(&source, d).is_empty()).collect()
}

#[test]
fn common_syntax_is_for_all() {
    let data = "01 A PIC X(5) VALUE SPACES.\n01 T. 05 E OCCURS 5 INDEXED BY I PIC 9.";
    for s in [
        "DISPLAY A. STOP RUN.",
        "PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5 ADD 1 TO E (I) END-PERFORM.",
        "IF A = 'X' OR A NOT = 'Y' MOVE A TO T ELSE NEXT SENTENCE.",
        "ACCEPT A FROM DATE.",
        "EVALUATE TRUE WHEN A = 'X' CONTINUE WHEN OTHER EXIT PROGRAM END-EVALUATE.",
        "COMPUTE E (1) ROUNDED = 2 * (3 + 4) ON SIZE ERROR STOP RUN END-COMPUTE.",
    ] {
        assert_eq!(who(data, s), Vec::<&str>::new(), "{s}");
    }
}

#[test]
fn syntax_of_some() {
    let d = "01 A PIC X(5).";
    assert_eq!(who(d, "UNLOCK F."), ["IBM", "ILE"]);
    assert_eq!(who(d, "STOP RUN RETURNING 4."), ["IBM", "ILE", "TANDEM", "ISO"]);
    assert_eq!(who(d, "LOCKFILE F."), ["IBM", "ILE", "MF", "GC", "ACU", "RM", "FUJITSU", "HITACHI", "ISO"]);
    assert_eq!(who(d, "EXHIBIT NAMED A."), ["IBM", "ILE", "TANDEM", "ISO"]);
    assert_eq!(who("01 A BINARY-LONG.", "CONTINUE."), ["IBM", "ILE", "TANDEM"]);
    assert_eq!(who("78 N VALUE 5.", "CONTINUE."), ["IBM", "ILE", "TANDEM", "ISO"]);
}

/// From the manual of Hitachi's extensions (3021-3-605-60), which lists all sections, too.
#[test]
fn fujitsu_and_hitachi() {
    let others = ["IBM", "ILE", "MF", "GC", "ACU", "RM", "TANDEM", "ISO"];
    let but = |d: &str| DIALECTS.iter().map(|x| x.name).filter(|x| *x != d).collect::<Vec<_>>();
    // GnuCOBOL 3.2 has these, too.
    let no_nc: Vec<_> = others.into_iter().filter(|x| *x != "GC").collect();
    assert_eq!(who("01 A PIC N VALUE NC'A'.", "CONTINUE."), no_nc);
    assert_eq!(who("01 A PIC N VALUE ND'A'.", "CONTINUE."), but("HITACHI"));
    assert_eq!(who("", "COMPUTE A = B AND NOT C."), others);
    assert_eq!(who("01 A PIC N POINT-9.", "CONTINUE."), but("HITACHI"));
    assert_eq!(who("CONSTANT SECTION.\n01 A PIC X VALUE 'A'.", "CONTINUE."), but("FUJITSU"));
    assert_eq!(who("BASED-STORAGE SECTION.\n01 A PIC X.", "CONTINUE."), but("FUJITSU"));
}

/// Words with a number are several tokens.
#[test]
fn words_with_numbers() {
    let uses = |data: &str| {
        let r = parse(&program(data, "CONTINUE."), "IBM");
        r.dialect_uses.iter().map(|u| (u.mark.rule.to_string(), u.mark.dialects.len())).collect::<Vec<_>>()
    };
    // Not the name of a type.
    assert_eq!(who("01 A POINTER-32.", "CONTINUE."), ["ILE", "GC", "ACU", "RM", "FUJITSU", "HITACHI", "TANDEM", "ISO"]);
    assert_eq!(uses("01 A PIC N MODE-2."), [("characterTypeClause".to_string(), 1)]);
}

#[test]
fn says_where_and_why() {
    let r = parse(&program("01 A PIC X.\n01 B COMP-X PIC 99.", "DISPLAY A AT 0101."), "IBM");
    let said: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
    assert_eq!(
        said,
        [
            "4:6: COMP-X: IBM Enterprise COBOL for z/OS does not have this usage operand.",
            "7:11: AT: IBM Enterprise COBOL for z/OS does not have this dt at positioning.",
        ]
    );
    assert!(r.valid);
    let r = parse(&program("", "LOCKFILE F."), "GC");
    assert_eq!(r.warnings[0].text, "LOCKFILE: GnuCOBOL does not have this lock file statement, only HP NonStop COBOL.");
}

#[test]
fn only_the_outermost_is_reported() {
    // The positioning is part of a statement which is not there at all.
    let source = program("01 A PIC X.", "TRY DISPLAY A AT 0101 CATCH DISPLAY 'X' END-TRY.");
    assert_eq!(objections(&source, "IBM"), ["TRY"]);
}

#[test]
fn names_which_are_reserved() {
    let source = program("01 JSON PIC X.\n01 TALLY-2 PIC X.\n01 FILLER PIC X.", "CONTINUE.\nTITLE-1.\nSTOP RUN.");
    assert_eq!(objections(&source, "TANDEM"), Vec::<String>::new());
    let source = program("01 LOCKFILE PIC X.\n01 GENERIC PIC X.", "CONTINUE.");
    assert_eq!(objections(&source, "TANDEM"), ["LOCKFILE", "GENERIC"]);
    assert_eq!(objections(&source, "IBM"), Vec::<String>::new());
    let r = parse(&source, "TANDEM");
    assert_eq!(r.warnings[0].text, "LOCKFILE is a reserved word of HP NonStop COBOL.");
}

#[test]
fn lists_of_reserved_words() {
    for d in DIALECTS {
        // Nobody can do without these.
        for word in ["MOVE", "perform", "ZERO", "ACCEPT", "WRITE", "PROCEDURE"] {
            assert_ne!(d.reserves(word), Some(false), "{word} for {}", d.name);
        }
        assert_ne!(d.reserves("CUSTOMER"), Some(true));
    }
    let known: Vec<&str> = DIALECTS.iter().filter(|d| d.reserves("MOVE").is_some()).map(|d| d.name).collect();
    assert_eq!(known, ["IBM", "ILE", "GC", "TANDEM"]);
}

#[test]
fn unmarked_mode_is_silent() {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&program("01 A COMP-X PIC 9.", "UNLOCK F."));
    assert!(r.valid && r.warnings.is_empty());
    let rules: Vec<&str> = r.dialect_uses.iter().map(|u| &*u.mark.rule).collect();
    assert_eq!(rules, ["usageOperand", "unlockStatement"]);
}

/// Checked with cobc 3.2, see the example compare_cobc of koopa-semantics.
#[test]
fn usages_and_types() {
    let but = |d: &[&str]| DIALECTS.iter().map(|x| x.name).filter(|x| !d.contains(x)).collect::<Vec<_>>();
    assert_eq!(who("01 A PIC U(5) USAGE UTF-8.", "CONTINUE."), but(&["IBM", "MF", "GC"]));
    assert_eq!(who("01 A FLOAT-DECIMAL-16.", "CONTINUE."), ["IBM", "ILE", "TANDEM"]);
    assert_eq!(who("01 A USAGE FLOAT-BINARY-128.", "CONTINUE."), ["IBM", "ILE", "GC", "TANDEM"]);
    assert_eq!(who("01 A USAGE MY-TYPE.", "CONTINUE."), but(&["MF", "FUJITSU", "GC"]));
    assert_eq!(who("01 A PIC LX(5) DEPENDING ON N.", "CONTINUE."), but(&["GC"]));
}

#[test]
fn names_of_programs_in_gnucobol() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. LINAGE.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 POS PIC 9.\n\
                  PROCEDURE DIVISION.\nSTOP RUN.\nEND PROGRAM LINAGE.\n";
    assert_eq!(objections(source, "GC"), Vec::<String>::new());
    assert_eq!(objections(source, "IBM"), ["LINAGE"]);
    // Other names are no different from before.
    assert_eq!(objections(&program("01 LINAGE PIC X.", "CONTINUE."), "GC"), ["LINAGE"]);
}
