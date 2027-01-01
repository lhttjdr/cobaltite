//! Strict mode: what a dialect does not have gets reported, and nothing else.

#[path = "../../../apps/cobaltite-cli/tests/parallel/mod.rs"]
mod parallel;

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, Directives, ParseResults, ParserConfig, SourceFormat, DIALECTS};

fn parse(source: &str, dialect: &str) -> ParseResults {
    let strict = Some(Dialect::from_name(dialect).unwrap());
    let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
    CobolParser::new(config).unwrap().parse_string(source)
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

/// Whether a statement was skipped: no rule took it, so it is its verb and what follows, as
/// `cobaltite` reports skipped text.
fn skipped_statement(tree: &Rc<Tree>) -> bool {
    (tree.is_node_named("statement") && tree.children().iter().any(|c| c.is_node_named("verb")))
        || tree.children().iter().any(skipped_statement)
}

/// The same, parsed as the command line and the backend do: with the dialect too, whose names are
/// names and whose NOTE starts a comment (`ParserConfig::dialect`).
fn objections_as_the_dialect(source: &str, dialect: &str) -> Vec<String> {
    let strict = Some(Dialect::from_name(dialect).unwrap());
    let config = ParserConfig { format: SourceFormat::FREE, strict, dialect: strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(source);
    assert!(r.valid, "{:?} in {}", r.errors, source);
    r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect()
}

/// Who objects to the statement.
fn who(data: &str, statement: &str) -> Vec<&'static str> {
    let source = program(data, statement);
    DIALECTS.iter().map(|d| d.name).filter(|d| !objections(&source, d).is_empty()).collect()
}

/// A data item in ASSIGN can be qualified for Micro Focus ("All data-names can be qualified", HRLHLHPDF209), GnuCOBOL (cobc 3.2,
/// measured), RM/COBOL ("data-name-1 may be qualified", p. 80 of the Language Reference 12), ACUCOBOL-GT (pp. 4-26 and 5-11 of the
/// Reference Manual 8.1.3) and Fujitsu (pp. 27 and 116 of B1WD-3304-01ENZ0). IBM has an assignment-name there (assignment-name-1 of
/// the ASSIGN clause), which is no data item, and of Hitachi no page here tells it (p. 431 of 3020-3-D45-Q0 has only the data name).
#[test]
fn qualified_name_in_assign_hrlhlhpdf209() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
                  SELECT F ASSIGN TO N OF G 'b.txt' ORGANIZATION SEQUENTIAL.\nDATA DIVISION. FILE SECTION. FD F. 01 R PIC X.\n\
                  WORKING-STORAGE SECTION. 01 G. 05 N PIC X(9).\nPROCEDURE DIVISION.\nMAIN. STOP RUN.\n";
    let results = parse(source, "MF");
    fn below(tree: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
        tree.children().iter().find_map(|c| if c.is_node_named(name) { Some(c.clone()) } else { below(c, name) })
    }
    let clause = below(&results.tree.unwrap(), "assignToClause").unwrap();
    assert!(clause.child_named("qualifier").is_some() && clause.child_named("name").is_some());
    for dialect in ["MF", "GC", "RM", "ACU", "FUJITSU"] {
        assert_eq!(objections(source, dialect), [""; 0], "{dialect}");
    }
    for dialect in ["IBM", "HITACHI"] {
        assert_eq!(objections(source, dialect), ["OF"], "{dialect}");
    }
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
    assert_eq!(who(d, "EXHIBIT NAMED A."), ["IBM", "ILE", "RM", "FUJITSU", "TANDEM", "ISO"]);
    assert_eq!(who("01 A BINARY-LONG.", "CONTINUE."), ["IBM", "ILE", "ACU", "RM", "TANDEM"]);
    assert_eq!(who("78 N VALUE 5.", "CONTINUE."), ["IBM", "ILE", "TANDEM", "ISO"]);
    // Empty parentheses after a function without arguments, as cobc 3.2 takes them.
    let others = ["IBM", "ILE", "MF", "ACU", "RM", "FUJITSU", "HITACHI", "TANDEM", "ISO"];
    for f in ["PI", "E", "SECONDS-PAST-MIDNIGHT", "EXCEPTION-STATUS", "MODULE-ID"] {
        assert_eq!(who(d, &format!("MOVE FUNCTION {f} () TO A.")), others, "{f}");
    }
}

/// The program text of each `mnemonicName` of a tree.
fn mnemonic_names(tree: &Rc<Tree>) -> Vec<String> {
    if tree.is_node_named("mnemonicName") {
        return vec![tree.tokens().iter().filter(|t| t.has_tag(cobaltite_core::Tag::PROGRAM_TEXT_AREA)).map(|t| t.text()).collect::<String>().trim().to_string()];
    }
    tree.children().iter().flat_map(mnemonic_names).collect()
}

/// ENTRY of Fujitsu with a linkage, WITH and LINKAGE being optional (NetCOBOL V12.2 Language Reference B1WD-3477-04ENZ0, p. 293). C0 is
/// another word than C: no linkage, and the call convention of Micro Focus (HRLHLHPDF902). Row CALLS-1763.
#[test]
fn linkage_of_entry_and_names_which_begin_like_it_p293() {
    let source = |linkage: &str| format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. LINKAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\nMAIN.\nGOBACK.\nENTRY \"E\" {linkage}.\nGOBACK.\n");
    let names = |linkage: &str| {
        let r = parse(&source(linkage), "FUJITSU");
        assert!(r.valid, "{linkage}: {:?}", r.errors);
        mnemonic_names(&r.tree.unwrap())
    };
    for linkage in ["C USING A", "WITH C LINKAGE", "PASCAL", "STDCALL LINKAGE"] {
        assert_eq!(objections(&source(linkage), "FUJITSU"), Vec::<String>::new(), "{linkage}");
        assert!(names(linkage).is_empty(), "{linkage}");
    }
    for name in ["C0", "C_X", "PASCAL1", "STDCALL2"] {
        assert_eq!(names(name), [name]);
    }
}

/// The name C0 with C at the end of a line and 0 on the continuation (HRLHLHCPRO01U070 of Enterprise Developer 2.1), and CONV in two parts,
/// behind the literal of ENTRY. Row KGFILE-022.
#[test]
fn a_name_over_a_continuation_begins_like_a_linkage_hrlhlhcpro01u070() {
    for (first, second) in [("C", "0"), ("C", "ONV")] {
        // Column 72 is the last one: the word goes on to it.
        let line = |text: &str| format!("       {text}\n");
        let entry = format!("{:<71}{first}\n      -    {second}.\n", "           ENTRY \"E\"");
        let source = [line("IDENTIFICATION DIVISION."), line("PROGRAM-ID. P."), line("PROCEDURE DIVISION."), line("    GOBACK."), entry, line("    GOBACK.")].concat();
        let config = ParserConfig { format: SourceFormat::FIXED, dialect: Some(Dialect::from_name("MF").unwrap()), ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{first}{second}: {:?}", r.errors);
        assert_eq!(mnemonic_names(&r.tree.unwrap()), [format!("{first}{second}")]);
    }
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
    // [Fujitsu] A nested program without a procedure division (1.6, format 2, p. 39 of V12.2); a header
    // without its period, as an edit leaves it, must not recurse without end.
    let nested = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nIDENTIFICATION DIVISION. PROGRAM-ID. Q.\nIDENTIFICATION DIVISION. PROGRAM-ID. R.\nEND PROGRAM R.\nEND PROGRAM Q.\nEND PROGRAM P.\n";
    assert!(parse(nested, "FUJITSU").errors.is_empty());
    parse("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nIDENTIFICATION DIVISION\nPROGRAM-ID. N.\n", "FUJITSU");
}

/// Words with a number are several tokens.
#[test]
fn words_with_numbers() {
    let uses = |data: &str| {
        let r = parse(&program(data, "STOP RUN."), "IBM");
        r.dialect_uses.iter().map(|u| (u.mark.rule.to_string(), u.mark.dialects.len())).collect::<Vec<_>>()
    };
    // Not the name of a type.
    assert_eq!(who("01 A POINTER-32.", "CONTINUE."), ["ILE", "GC", "ACU", "RM", "FUJITSU", "HITACHI", "TANDEM", "ISO"]);
    assert_eq!(uses("01 A PIC N MODE-2."), [("omittedEnvironmentDivision".to_string(), 3), ("characterTypeClause".to_string(), 1)]);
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

/// They are several tokens.
#[test]
fn words_with_digits_are_shown_whole() {
    let source = program("01 POINTER-32 PIC X. 01 B USAGE POINTER-32. 01 C USAGE MY-9-TYPE-2.", "CONTINUE.");
    assert_eq!(objections(&source, "IBM"), ["MY-9-TYPE-2", "POINTER-32"]);
    let r = parse(&source, "IBM:6.2");
    let warnings: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
    assert_eq!(
        warnings,
        [
            "3:33: POINTER-32: IBM Enterprise COBOL for z/OS 6.2 does not have this usage operand, which came with 6.3.",
            "3:56: MY-9-TYPE-2: IBM Enterprise COBOL for z/OS does not have this usage operand, \
             only Micro Focus, Fujitsu NetCOBOL, GnuCOBOL.",
        ]
    );
}

#[test]
fn lists_of_reserved_words() {
    for d in DIALECTS.iter().flat_map(|d| d.all_versions()) {
        // Nobody can do without these.
        for word in ["MOVE", "perform", "ZERO", "ACCEPT", "WRITE", "PROCEDURE"] {
            assert_ne!(d.reserves(word), Some(false), "{word} for {}", d.full_name());
        }
        assert_ne!(d.reserves("CUSTOMER"), Some(true));
    }
    let known = DIALECTS.iter().filter(|d| d.all_versions().any(|d| d.reserves("MOVE").is_some()));
    let known: Vec<&str> = known.map(|d| d.name).collect();
    assert_eq!(known, ["IBM", "ILE", "MF", "GC", "RM", "FUJITSU", "TANDEM", "ISO"]);
    assert_eq!(Dialect::from_name("ISO").unwrap().reserves("MOVE"), None);
    // Words come and go.
    assert_eq!(editions("01 GOBACK PIC X.", "CONTINUE."), ["2002", "2014"]);
    assert_eq!(editions("01 AUTHOR PIC X.", "CONTINUE."), ["1985"]);
    assert_eq!(editions("01 FUNCTION-POINTER PIC X.", "CONTINUE."), ["2014"]);
    assert_eq!(editions("01 QUEUE PIC X.", "CONTINUE."), ["1985", "2002"]);
    assert_eq!(versions("IBM", "01 JSON PIC X.", "CONTINUE."), ["6.1", "6.2", "6.3", "6.4"]);
    // Net Express 4.0 (level 12) is the first which reserves it (`lrares`).
    assert_eq!(versions("MF", "01 XML PIC X.", "CONTINUE.").first().unwrap(), "NE-4.0");
}

/// Each version of Micro Focus reserves the words of the table of its product (`lrares` of
/// Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 and Server Express 2.0 and 2.2 SP1; `lhares01`
/// of Net Express 5.0 and 5.1 WrapPack 1 and Server Express 4.0 SP1, SP2 and 5.0; HRLHLHARES01U005 and
/// HRLHLHARES04 of 2.1 to 11.0; the Reserved Words Table of 12.0) up to its level (HRCDRHCDIR4E). Levels 1 to 9 take the table of
/// Appendix D of the Language Reference of Micro Focus COBOL for UNIX, as HP printed it for MPE/iX
/// 5.0 (pp. 81 to 83: the levels of MF(1) to MF(10), COBOL 3.2); 13 to 15 that of Net Express
/// 5.0 with the words which the guides "Upgrading to Visual COBOL" of 2.0 and 10.0 (pp. 5 and 6)
/// list as added at 14 and 15, as none of their own is here; the tables of 2.1 to 2.3 the words
/// which these guides list as added at 16, which they cannot mark.
#[test]
fn micro_focus_versions_of_reserved_words() {
    let all: Vec<Dialect> = Dialect::from_name("MF").unwrap().all_versions().collect();
    let names: Vec<&str> = all.iter().map(|d| d.version.unwrap()).collect();
    assert_eq!(names.join(" "), "LEVEL-1 LEVEL-2 LEVEL-3 LEVEL-4 LEVEL-5 LEVEL-6 LEVEL-7 LEVEL-8 LEVEL-9 COBOL-3.2 OC-4.1 NE-3.0 NE-3.1 SX-2.0 SX-2.2 NE-4.0 SX-4.0-SP1 SX-4.0-SP2 NE-5.0 SX-5.0 NE-5.1 LEVEL-13 LEVEL-14 LEVEL-15 VC-2.1 VC-2.2 VC-2.2-U1 VC-2.2-U2 VC-2.3 VC-2.3-U1 VC-2.3-U2 VC-3.0 VC-4.0 VC-5.0 VC-6.0 VC-7.0 VC-8.0 VC-9.0 VC-10.0 VC-11.0 VC-12.0");
    // The versions which reserve the word, with these directives from outside.
    let which = |word: &str, outside: &[&str]| {
        let directives = Directives { outside: outside.iter().map(|d| d.to_string()).collect(), ..Default::default() };
        let all = all.iter().map(|d| d.with_outside(&directives).unwrap());
        all.filter(|d| d.reserves(word).unwrap()).map(|d| d.version.unwrap()).collect::<Vec<_>>().join(" ")
    };
    // The versions from one to another.
    let span = |from: &str, to: &str| {
        let at = |v: &str| names.iter().position(|n| *n == v).unwrap();
        names[at(from)..=at(to)].join(" ")
    };
    let all_but = |but: &[&str]| names.iter().filter(|n| !but.contains(n)).copied().collect::<Vec<_>>().join(" ");
    // MF has BINARY from level 7, but ANS85, which is on by default, reserves it at every level
    // (HRCDRHCDIR18); the level only changes the words of Micro Focus itself (HRCDRHCDIR4E).
    assert_eq!(which("MOVE", &[]), all_but(&[]));
    assert_eq!(which("BINARY", &[]), all_but(&[]));
    // FORMAT (MF7): Object COBOL 4.1, Net Express 3.0 and 4.0, Server Express 4.0 SP1; not Net Express 3.1 and Server
    // Express 2.0 and 2.2 SP1, whose tables are otherwise those of Net Express 3.0, nor Net Express
    // 5.0, 5.1 and Server Express 4.0 SP2, nor 2.1 on.
    assert_eq!(which("FORMAT", &[]), format!("{} NE-3.0 NE-4.0 SX-4.0-SP1", span("LEVEL-7", "OC-4.1")));
    // INTRINSIC (MF12): Net Express 5.0 and 5.1 WrapPack 1 and Server Express 5.0; not Server Express 4.0 SP2, whose
    // table differs from theirs only in it, nor 2.1 on; 13 to 15 by that of Net Express 5.0.
    assert_eq!(which("INTRINSIC", &[]), "NE-5.0 SX-5.0 NE-5.1 LEVEL-13 LEVEL-14 LEVEL-15");
    // The words of screens: Object COBOL 4.1 (MF3), Server Express 4.0 SP2 and Net Express 5.0;
    // Net Express 3.0 to 4.0 have them only in their syntax, 2.1 to 5.0 as context-sensitive.
    assert_eq!(which("AUTO", &[]), format!("{} SX-4.0-SP2 NE-5.0 SX-5.0 NE-5.1 LEVEL-13 LEVEL-14 LEVEL-15", span("LEVEL-3", "OC-4.1")));
    // RECURSIVE (MF12): Net Express 4.0 to 5.1 and Server Express 4.0 SP1 and SP2, not 2.1 on.
    assert_eq!(which("RECURSIVE", &[]), "NE-4.0 SX-4.0-SP1 SX-4.0-SP2 NE-5.0 SX-5.0 NE-5.1 LEVEL-13 LEVEL-14 LEVEL-15");
    // FIXED (MF3): all tables up to 8.0; 9.0 on have it only as context-sensitive (HRLHLHARES04 of 9.0; the
    // Context-sensitive Words Tables of 10.0 to 12.0).
    assert_eq!(which("FIXED", &[]), format!("{} VC-8.0", span("LEVEL-3", "VC-7.0")));
    // POINTER-32 (MF22): 8.0 on.
    assert_eq!(which("POINTER-32", &[]), "VC-8.0 VC-9.0 VC-10.0 VC-11.0 VC-12.0");
    // NAME (MF3): context-sensitive from 2.2 Update 2 on (HRLHLHARES04 of 2.2 Update 2 and 2.3).
    assert_eq!(which("NAME", &[]), span("LEVEL-3", "VC-2.2-U1"));
    // The names of SQL types (MF1): Server Express 4.0 SP2, Net Express 5.0 and 5.1 and 2.1 to 5.0; from 6.0 on
    // context-sensitive. CHAR-VARYING with them: the context tables of 6.0 to 11.0 list every other
    // SQL type, and it is one (GUID-4F4D6B22 of 11.0).
    for word in ["BLOB", "CHAR-VARYING", "SQL"] {
        assert_eq!(which(word, &[]), span("SX-4.0-SP2", "VC-5.0"), "{word}");
    }
    // Net Express 4.0 does not have these, Server Express 4.0 SP2 and Net Express 5.0 do.
    for word in ["END-XML", "EXTERNAL-FORM", "FUNCTION-POINTER", "GET", "IMPLEMENTS"] {
        assert_eq!(which(word, &[]), span("SX-4.0-SP2", "VC-12.0"), "{word}");
    }
    // NESTED (MF12): from Server Express 4.0 SP1 on (lhares01 of the mirror of 4.0 SP1).
    assert_eq!(which("NESTED", &[]), span("SX-4.0-SP1", "VC-12.0"));
    assert_eq!(which("XML", &[]), span("NE-4.0", "VC-12.0"));
    assert_eq!(which("THREAD-LOCAL-STORAGE", &[]), span("NE-3.0", "VC-12.0"));
    // 2.1 has no level above 15, which adds OBJECT-REFERENCE.
    assert_eq!(which("OBJECT-REFERENCE", &[]), span("LEVEL-15", "VC-12.0"));
    // The tables of 2.3 Update 1 on date JOINING back to 13 (HRLHLHARES01U005 of ED23U1, VC23U2), but 2.3 Update 1 is the
    // first which has it.
    assert_eq!(which("JOINING", &[]), span("VC-2.3-U1", "VC-12.0"));
    // The words added at 14 and 15 by the guides "Upgrading to Visual COBOL" of 2.0 and 10.0
    // (pp. 5 and 6): 14 and 15 have them from these lists, 2.1 to 2.3 not (2.3 Update 1 on do), as their own tables
    // have BIT and BOOLEAN only for ISO 2002, GROUP-USAGE not at all and DATA-POINTER as
    // context-sensitive (HRLHLHARES04), as later tables have it too.
    for word in ["BIT", "BOOLEAN", "GROUP-USAGE"] {
        assert_eq!(which(word, &[]), format!("LEVEL-14 LEVEL-15 {}", span("VC-2.3-U1", "VC-12.0")), "{word}");
    }
    assert_eq!(which("DATA-POINTER", &[]), "LEVEL-15");
    // And those added at 16 (Visual COBOL R4): the tables of 2.1 to 2.3, with no column above
    // MF15, list five of them with no mark (HRLHLHARES01U005).
    for word in ["ATTRIBUTES", "ENCODING", "NAMESPACE", "NAMESPACE-PREFIX", "XML-DECLARATION"] {
        assert_eq!(which(word, &[]), span("VC-2.1", "VC-5.0"), "{word}");
    }
    // The English tables of 10.0 to 12.0 (Reserved Words Table: ts_AAzlpNLhEtIU66aNXAg of 10.0,
    // FS3BfOSjm3z70o3SWTOicQ of 11.0, jutqn6Ry1JwIvl3NwdEOsg of 12.0) have VALIDATING at 16 again, and these
    // at their levels, which the tables of 6.0 to 9.0 have as context-sensitive or not at all: 10.0 those
    // of its new level 23 and before (release notes of 10.0, "a new default level (MF"23") of reserved
    // words", 666134), 11.0 also CONDITION-VALUE and IGNORING at 24 (release notes of 11.0).
    assert_eq!(which("VALIDATING", &[]), format!("{} VC-10.0 VC-11.0 VC-12.0", span("VC-2.1", "VC-5.0")));
    for word in ["CONSTANT", "LOC", "UTF-8", "BOOL", "BYTE-LENGTH", "CODEPAGE"] {
        assert_eq!(which(word, &[]), "VC-10.0 VC-11.0 VC-12.0", "{word}");
    }
    for word in ["CONDITION-VALUE", "IGNORING"] {
        assert_eq!(which(word, &[]), "VC-11.0 VC-12.0", "{word}");
    }
    assert_eq!(which("XML-SCHEMA", &[]), span("VC-2.1", "VC-12.0"));
    assert_eq!(which("JSON", &[]), span("VC-3.0", "VC-12.0"));
    assert_eq!(which("DECLARE", &[]), span("VC-6.0", "VC-12.0"));
    // Not in the tables of 2.3 Update 1 and 2 (HRLHLHARES01U005 of ED23U1, VC23U2), nor later.
    assert_eq!(which("TRANSACTION", &[]), span("LEVEL-7", "VC-2.3"));
    // 2.1 writes NCHAR "N CHAR".
    assert_eq!(which("NCHAR", &[]), span("LEVEL-5", "VC-12.0"));
    // The words of object orientation: up to Net Express 4.0 only with MF-OO (MFOO), and which of
    // them each table has; from Server Express 4.0 SP1 on by level (MF11; MF10 and MF11 from 4.0 SP2 on).
    assert_eq!(which("SELF", &[]), span("SX-4.0-SP1", "VC-12.0"));
    // Levels 1 to 9 have none of them, not even with MFOO, which reserves only SELFCLASS there
    // (MPE/iX 5.0, Appendix D, p. 83).
    assert_eq!(which("SELF", &["MF-OO"]), span("COBOL-3.2", "VC-12.0"));
    assert_eq!(which("METHOD", &[]), span("NE-3.0", "VC-12.0"));
    assert_eq!(which("METHOD", &["MFOO"]), span("COBOL-3.2", "VC-12.0"));
    assert_eq!(which("SELFCLASS", &["MFOO"]), all_but(&[]));
    assert_eq!(which("INVOKE", &[]), span("NE-4.0", "VC-12.0"));
    assert_eq!(which("CLASS-CONTROL", &["MF-OO"]), span("NE-3.0", "VC-12.0"));
    // DIALECT"MF" does not have MF-OO in its list (HRCDRHCDIRB7; rhcdirb7 of Server Express 4.0), so an earlier one stays:
    // SELF in Net Express 4.0, which reserves it only with MF-OO (`lrares`).
    let self_in_ne4 = |outside: &[&str]| which("SELF", outside).split(' ').any(|v| v == "NE-4.0");
    assert!(self_in_ne4(&["MF-OO", "DIALECT\"MF\""]) && !self_in_ne4(&["DIALECT\"MF\""]));
    assert!(!self_in_ne4(&["MF-OO", "DIALECT\"MF\"", "NOMF-OO"]));
    // SIGNED (MF12) is reserved by Server Express 4.0 SP2 and Net Express 5.0 (`lhares01`) and at 13 to 15
    // (that of Net Express 5.0), and context-sensitive from 2.1 on (HRLHLHARES04).
    assert_eq!(which("SIGNED", &[]), "SX-4.0-SP2 NE-5.0 SX-5.0 NE-5.1 LEVEL-13 LEVEL-14 LEVEL-15");
    // Levels 1 to 9 by the book of MPE/iX 5.0 (pp. 81 to 83), which agrees with Object COBOL 4.1 on
    // them but for these: MODIFIED, which Object COBOL 4.1 reserves from level 7, it does not
    // have; RIGHT-JUSTIFY it marks MF without a number, and is at 3, the level of LEFT-JUSTIFY in it
    // (p. 82) and of both in Object COBOL 4.1; REPEATED it reserves at 10, COBOL 3.2,
    // as the later tables do.
    assert_eq!(which("MODIFIED", &[]), span("OC-4.1", "VC-12.0"));
    assert_eq!(which("RIGHT-JUSTIFY", &[]), span("LEVEL-3", "VC-12.0"));
    assert_eq!(which("LEFT-JUSTIFY", &[]), span("LEVEL-3", "VC-12.0"));
    assert_eq!(which("REPEATED", &[]), span("COBOL-3.2", "VC-12.0"));
    // Only reserved in some contexts.
    for word in ["ELEMENT", "INITIALIZED", "UNBOUNDED"] {
        assert_eq!(which(word, &[]), "", "{word}");
    }
}

/// NetCOBOL by the appendix of the Language References of V10.2 to V12.2.
#[test]
fn versions_of_reserved_words() {
    // The first version which reserves it, and the first one which no longer does.
    let reserved = |dialect: &str, word: &str| {
        let all: Vec<Dialect> = Dialect::from_name(dialect).unwrap().all_versions().collect();
        let by: Vec<bool> = all.iter().map(|d| d.reserves(word).unwrap()).collect();
        let name = |i: usize| all.get(i).map_or("", |d| d.version.unwrap());
        let since = by.iter().position(|r| *r).unwrap_or(all.len());
        let until = since + by[since..].iter().take_while(|r| **r).count();
        assert!(!by[until..].contains(&true), "{word}");
        (name(since), name(until))
    };
    for (words, since) in [
        ("MOVE", "10.2"),
        ("LOCAL-STORAGE RECURSIVE", "10.4"),
        ("ENCODING CONV CONVERSION CONV-SIZE CONV-STATUS", "11"),
        ("COL COMP-6 COMPUTATIONAL-6", "11.1"),
        ("END-SEND TIMEOUT", ""),
    ] {
        for word in words.split(' ') {
            assert_eq!(reserved("FUJITSU", word), (since, ""), "{word}");
        }
    }
    // A name in one version, not in another.
    let source = program("01 ENCODING PIC X. 01 AUTO PIC X.", "MOVE ENCODING TO AUTO.");
    assert_eq!(objections(&source, "MF:LEVEL-20"), ["ENCODING"]);
    assert_eq!(objections(&source, "MF:LEVEL-22"), [""; 0]);
}

#[test]
fn unmarked_mode_is_silent() {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&program("01 A COMP-X PIC 9.", "UNLOCK F."));
    assert!(r.valid && r.warnings.is_empty());
    let rules: Vec<&str> = r.dialect_uses.iter().map(|u| &*u.mark.rule).collect();
    // The program has no environment division, which the standard of 1974 needs; UNLOCK without
    // RECORD is not before level 20 of Micro Focus (HRLHLHPDFC26IMG, lrpdfc26).
    assert_eq!(rules, ["omittedEnvironmentDivision", "usageOperand", "unlockStatement", "unlockStatement"]);
}

/// Whether each place with the word has it as a name, with `parser` of its dialect.
fn is_always_a_name_with(parser: &CobolParser, word: &str) -> bool {
    let data = format!("01 {word} PIC X. 01 B PIC X. 01 T. 05 E OCCURS 5 PIC X.");
    let statements = format!(
        "DISPLAY 'X' {word} 'Y'. DISPLAY {word}. MOVE 'A' TO {word} DISPLAY B {word} B. MOVE {word} TO B {word}\n\
         IF {word} = 'A' OR {word} DISPLAY {word} ELSE MOVE B TO {word}. MOVE B TO B {word} E ({word}).\n\
         ADD 1 TO {word} B. COMPUTE B = {word} + 1. PERFORM UNTIL {word} = B CALL 'X' USING {word} B {word} END-PERFORM.\n\
         STRING {word} DELIMITED BY SIZE B DELIMITED {word} INTO {word}. ACCEPT {word}. STOP RUN."
    );
    let r = parser.parse_string(&program(&data, &statements));
    let written = format!("{data} {statements}").split([' ', '.', '(', ')', '\n']).filter(|w| *w == word).count();
    r.valid && r.warnings.is_empty() && r.tree.is_some_and(|t| names(&t, word) == written)
}

/// Whether each place with the word has it as a name.
fn is_always_a_name(word: &str, dialect: &str) -> bool {
    let dialect = Dialect::from_name(dialect);
    let config = ParserConfig { format: SourceFormat::FREE, dialect, strict: dialect, ..Default::default() };
    is_always_a_name_with(&CobolParser::new(config).unwrap(), word)
}

fn names(tree: &Rc<Tree>, word: &str) -> usize {
    if tree.name() == Some("cobolWord") && tree.program_text() == word {
        return 1;
    }
    tree.children().iter().map(|c| names(c, word)).sum()
}

/// The words of the COBOL grammar which the dialect does not reserve, and which are not always
/// names when a program of the dialect defines them as data names.
fn names_elsewhere(dialect: &str) -> Vec<String> {
    let text = cobaltite_grammars::GrammarSources::default().cobol.text;
    let code = text.lines().map(|l| l.split('#').next().unwrap());
    let words = code.flat_map(|l| l.split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')).map(str::to_string));
    // Names which start with DFH are for CICS itself.
    let words: std::collections::BTreeSet<String> =
        words.filter(|w| w.len() > 1 && w.starts_with(|c: char| c.is_ascii_uppercase()) && !w.ends_with('-') && !w.starts_with("DFH")).collect();
    let d = Dialect::from_name(dialect).unwrap();
    let free: Vec<&String> = words.iter().filter(|w| d.reserves(w) == Some(false)).collect();
    assert!(free.len() > 100, "{dialect}: {}", free.len());
    // The words are tried on several threads, each with its own parser.
    let config = || ParserConfig { format: SourceFormat::FREE, dialect: Some(d), strict: Some(d), ..Default::default() };
    let results = parallel::each(&free, || CobolParser::new(config()).unwrap(), |parser, w| is_always_a_name_with(parser, w.as_str()));
    free.iter().zip(results).filter(|(_, ok)| !ok).map(|(w, _)| w.to_string()).collect()
}

/// Words of the grammar which a dialect does not reserve stay names in its programs, wherever a
/// data name goes. Nearly all of them are in syntax which the dialect does not have; where it has
/// the syntax, the word is a keyword only there. T0548: keyed by rule, the first words of the
/// configuration section and of LOCAL-STORAGE became keywords of the whole program, and so
/// CONSTRAINTS, CLASS-ATTRIBUTES and ASSEMBLY-ATTRIBUTES were reserved for Micro Focus and Fujitsu,
/// and LOCAL-STORAGE and REPOSITORY for NonStop COBOL; a check of IBM alone did not see it.
///
/// IBM has none left. For the others, the words which are still keywords somewhere though the
/// dialect does not reserve them are in `tests/names_elsewhere.tsv`: open defects of the grammar,
/// to be driven to zero. A word added to them fails, and so does one which is a name again (take
/// it out of the file; `COBALTITE_WRITE_NAMES=1` writes it anew).
#[test]
fn words_which_are_names_elsewhere() {
    use std::collections::{BTreeMap, BTreeSet};
    // ACU and HITACHI have no list of reserved words here, so no word is known to be free. Micro
    // Focus: the default and every version (words/mf has the tables of the products).
    let mut dialects: Vec<String> = ["IBM", "ILE", "MF", "GC", "RM", "FUJITSU", "TANDEM"].map(String::from).to_vec();
    dialects.extend(Dialect::from_name("MF").unwrap().all_versions().map(|d| d.full_name()));
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/names_elsewhere.tsv");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let known: BTreeMap<&str, BTreeSet<&str>> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.trim_end().split_once('\t').map_or((l.trim_end(), BTreeSet::new()), |(d, w)| (d, w.split(' ').collect())))
        .collect();
    let found: Vec<(&str, Vec<String>)> = dialects.iter().map(|d| (d.as_str(), names_elsewhere(d))).collect();
    if std::env::var("COBALTITE_WRITE_NAMES").is_ok() {
        let head = text.lines().take_while(|l| l.starts_with('#')).map(|l| format!("{l}\n")).collect::<String>();
        let rows: String = found.iter().filter(|(_, w)| !w.is_empty()).map(|(d, w)| format!("{d}\t{}\n", w.join(" "))).collect();
        std::fs::write(&file, head + &rows).unwrap();
    }
    let mut wrong = Vec::new();
    for (d, words) in &found {
        let words: BTreeSet<&str> = words.iter().map(String::as_str).collect();
        let was = known.get(d).cloned().unwrap_or_default();
        let new: Vec<&&str> = words.difference(&was).collect();
        let gone: Vec<&&str> = was.difference(&words).collect();
        if !new.is_empty() {
            wrong.push(format!("{d}: not reserved, but keywords: {new:?}"));
        }
        if !gone.is_empty() {
            wrong.push(format!("{d}: names now, to be taken out of names_elsewhere.tsv: {gone:?}"));
        }
    }
    assert!(known.keys().all(|d| dialects.iter().any(|x| x == d)), "names_elsewhere.tsv: a dialect which is not tried");
    assert_eq!(wrong, [""; 0]);
}

/// [MF] T0564: WITH is underlined before the phrases of the screen in DISPLAY format 3 and ACCEPT
/// format 5 (lrpdf822 of HRLHLHPDF80D and lrpdf805 of HRLHLHPDF801 of Enterprise Developer 2.3
/// Update 2; "a WITH phrase", syntax rule 1 of format 3 of lhpdf80d of Server Express 4.0 SP2). The
/// words of the phrases are no reserved words: none of the tables has them (HRLHLHARES01U005 of
/// 2.3 Update 2 and of Visual COBOL 9.0, lhares01 of Server Express 4.0 SP2, which reserves BLINK,
/// BELL and the like itself), and the context-sensitive ones are keywords only in the screen
/// section and SET (HRLHLHARES04). So a data item so named is displayed and accepted, and the
/// phrases are taken after WITH; without WITH they are not Micro Focus.
#[test]
fn micro_focus_screen_phrases_after_with_hrlhlhpdf80d() {
    let never = ["BLINKING", "BOLD", "COLOR", "COLOUR", "SCROLL", "UNDERLINED"];
    let unreserved = ["AUTO", "BACKGROUND-COLOUR", "BELL", "BLINK", "ERASE", "FOREGROUND-COLOR", "FULL", "HIGHLIGHT", "LOWLIGHT"];
    let unreserved = unreserved.iter().chain(&["REQUIRED", "REVERSE-VIDEO", "SECURE", "UNDERLINE"]);
    let mut tried = 0;
    for version in ["MF:VC-2.3-U2", "MF:VC-9.0", "MF:SX-4.0-SP2", "MF"] {
        let d = Dialect::from_name(version).unwrap();
        let free: Vec<&str> = never.iter().chain(unreserved.clone()).copied().filter(|w| d.reserves(w) == Some(false)).collect();
        for word in &free {
            assert!(is_always_a_name(word, version), "{version} {word}");
        }
        tried += free.len();
        // After WITH the phrases, as many as follow; after the next operand a word is an item again.
        let source = program("01 A PIC X. 01 COLOR PIC X.", "DISPLAY A WITH BLINK HIGHLIGHT A COLOR. ACCEPT A WITH AUTO. STOP RUN.");
        let config = ParserConfig { format: SourceFormat::FREE, dialect: Some(d), strict: Some(d), ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid && r.warnings.is_empty(), "{version}: {:?}", r.warnings);
        let tree = r.tree.unwrap();
        assert_eq!((count(&tree, "blinkPhrase"), count(&tree, "highPhrase"), count(&tree, "autoPhrase")), (1, 1, 1), "{version}");
        assert_eq!(names(&tree, "COLOR"), 2, "{version}");
    }
    // Every version leaves the six out, 2.3 Update 2 and 9.0 the other thirteen too.
    assert_eq!(tried, 6 + 19 + 19 + 19);
    // The words of the phrases as names and as phrases in one program.
    let source = program(
        "01 A PIC X. 01 BLINK PIC X. 01 AUTO PIC X.",
        "DISPLAY A WITH BLINK. DISPLAY A BLINK. DISPLAY BLINK WITH BLINK. ACCEPT AUTO WITH AUTO. ACCEPT AUTO. STOP RUN.",
    );
    let d = Dialect::from_name("MF:VC-2.3-U2");
    let config = ParserConfig { format: SourceFormat::FREE, dialect: d, strict: d, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(r.valid && r.warnings.is_empty(), "{:?}", r.warnings);
    let tree = r.tree.unwrap();
    assert_eq!((count(&tree, "blinkPhrase"), count(&tree, "autoPhrase")), (2, 1));
    assert_eq!((names(&tree, "BLINK"), names(&tree, "AUTO")), (3, 3));
    // Without WITH the phrases are not Micro Focus, whatever the directives: PREPROCESS"window1" has only
    // BEFORE TIME so (BKUIUIWNSYS003F001 of Visual COBOL 11.0).
    let window1 = "$SET PREPROCESS\"window1\" ENDP\n";
    let without = |set: &str, statement: &str| window1_program(set, statement, SourceFormat::FIXED).1.into_iter().map(|(_, t)| t).collect::<Vec<_>>();
    for set in ["", window1] {
        for (word, statement) in [("AUTO", "ACCEPT A AUTO."), ("SECURE", "ACCEPT A SECURE."), ("AUTO", "ACCEPT A AT 0101 AUTO.")] {
            let found = without(set, statement);
            assert_eq!(found.len(), 1, "{set}{statement} {found:?}");
            assert!(found[0].starts_with(&format!("{word}: ")) && found[0].ends_with(" does not have this screen phrase without WITH."), "{set}{found:?}");
        }
        let found = without(set, "DISPLAY A BLINK.");
        assert!(found.len() == 1 && found[0].ends_with(" does not have this display phrase without WITH."), "{set}{found:?}");
    }
    let found = without("", "ACCEPT A AT 0101 BEFORE TIME 5.");
    assert!(found.len() == 1 && found[0].ends_with(" does not have this time phrase without WITH, only with the directive PREPROCESS\"window1\"."), "{found:?}");
    assert_eq!(without(window1, "ACCEPT A AT 0101 BEFORE TIME 5."), [""; 0]);
    // Other dialects have them.
    let source = program("01 A PIC X.", "DISPLAY A BLINK. ACCEPT A AUTO. STOP RUN.");
    assert_eq!(objections(&source, "MF"), ["BLINK", "AUTO"]);
    assert_eq!(objections(&source, "ACU"), [""; 0]);
}

/// [MF] T0621: BOLD, BLINKING, UNDERLINED, COLOR, COLOUR and SCROLL are not among the phrases after
/// WITH in DISPLAY format 3 and ACCEPT format 5 of any version (lrpdf822 of HRLHLHPDF80D and lrpdf805
/// of HRLHLHPDF801 of 2.1 to 3.0; HRLHLHPDF822IMG and HRLHLHPDF805IMG of 4.0 to 11.0), nor in the
/// chapter for RM/COBOL (HRLHLHDRMF01U915, U916), and the table of reserved words gives them to
/// ACUCOBOL-GT alone (column ACU of HRLHLHARES01U005 of 2.3 Update 2). So after WITH too a data item
/// so named is the next operand, and without such an item strict mode reports the phrase.
#[test]
fn micro_focus_words_which_are_no_phrases_after_with_hrlhlhpdf80d() {
    let phrases = [
        ("BOLD", "boldPhrase", "BOLD"),
        ("BLINKING", "blinkPhrase", "BLINKING"),
        ("UNDERLINED", "linePhrase", "UNDERLINED"),
        ("COLOR", "colorPhrase", "COLOR 3"),
        ("COLOUR", "colorPhrase", "COLOUR 3"),
        ("SCROLL", "scrollPhrase", "SCROLL UP"),
    ];
    let versions = Dialect::from_name("MF").unwrap().all_versions().map(|d| d.full_name()).chain(["MF".to_string()]);
    let mut tried = 0;
    for version in versions {
        let d = Dialect::from_name(&version).unwrap();
        for (word, phrase, written) in phrases {
            assert_eq!(d.reserves(word), Some(false), "{version} {word}");
            let source = program(&format!("01 A PIC X. 01 {word} PIC X."), &format!("DISPLAY A WITH HIGHLIGHT {word}. DISPLAY A WITH HIGHLIGHT {word} WITH HIGHLIGHT. STOP RUN."));
            let config = ParserConfig { format: SourceFormat::FREE, dialect: Some(d), strict: Some(d), ..Default::default() };
            let r = CobolParser::new(config).unwrap().parse_string(&source);
            assert!(r.valid && r.warnings.is_empty(), "{version} {word}: {:?}", r.warnings);
            let tree = r.tree.unwrap();
            assert_eq!((count(&tree, phrase), count(&tree, "highPhrase"), names(&tree, word)), (0, 3, 3), "{version} {word}");
            // Not a phrase where no item has the name, in DISPLAY and in ACCEPT.
            for statement in [format!("DISPLAY A WITH HIGHLIGHT {written}."), format!("ACCEPT A WITH HIGHLIGHT {written}.")] {
                let r = parse(&program("01 A PIC X.", &statement), &version);
                let found: Vec<String> = r.warnings.iter().map(|w| w.to_string()).collect();
                assert!(found.len() == 1 && found[0].contains(&format!("{word}: ")) && found[0].contains(" does not have this ") && !found[0].contains("directive"), "{version} {statement} {found:?}");
            }
            tried += 1;
        }
    }
    assert!(tried > 6 * 40, "{tried}");
    // ACUCOBOL-GT has them (6.4.9 Common Screen Options: COLOR p. 6-25, SCROLL p. 6-51, UNDERLINED p. 6-55 of its Reference Manual 8.1.3).
    let source = program("01 A PIC X.", "DISPLAY A WITH BOLD. DISPLAY A WITH BLINKING. DISPLAY A WITH UNDERLINED. DISPLAY A WITH COLOR 3. DISPLAY A WITH SCROLL UP. STOP RUN.");
    assert_eq!(objections(&source, "ACU"), [""; 0]);
}

/// [MF] T0619: the tables reserve NEW, DECIMAL, RAISE, END-TRY and CONDITION-VALUE, and from 2.3 Update 1 on
/// CREATE, DECLARE and END-SYNC, for managed COBOL alone (column MGD of HRLHLHARES01U005 from 2.3 Update 1
/// on, whose directive is JVMGEN, on .NET ILGEN or DOTNET; column NET, of ILGEN, before), and CONSTANT,
/// EXCEPTION-OBJECT, RAISE and BIT with ISO2002 (column I2), but for the levels which reserve some of
/// them always; AWAIT is in none. ILGEN and DOTNET are for .NET COBOL only, JVMGEN is off by default, and none is
/// allowed in $SET (HRCDRHCDIRCR, HRCDRHCDIRBL, GUID-A042F670 of 2.3 Update 2), so a source does not say which it
/// is. But "extra reserved words needed by features outside ANS X3.23-1985 are reserved only when the
/// appropriate dialect-control directive is present" (HRLHLHNOTN of 2.1): a source which defines an
/// item of the name is native, and has it as a name everywhere.
#[test]
fn micro_focus_managed_words_are_names_in_native_code_hrlhlhares01u005() {
    let words = ["AWAIT", "BIT", "CONDITION-VALUE", "CONSTANT", "CREATE", "DECIMAL", "DECLARE", "END-SYNC", "END-TRY", "EXCEPTION-OBJECT", "NEW", "RAISE"];
    let mut tried = 0;
    for version in Dialect::from_name("MF").unwrap().all_versions().map(|d| d.full_name()).chain(["MF".to_string()]) {
        for word in words.iter().filter(|w| Dialect::from_name(&version).unwrap().reserves(w) == Some(false)) {
            assert!(is_always_a_name(word, &version), "{version} {word}");
            tried += 1;
        }
    }
    assert!(tried > 11 * 40, "{tried}");
    // Where the syntax of managed code would take the word by its text: an operand after another one, the start
    // of a sentence, the name of a paragraph.
    for version in ["MF:SX-4.0-SP2", "MF:VC-2.3-U2", "MF:VC-9.0"] {
        let d = Dialect::from_name(version);
        // DECLARE is a managed word, and a name in this native source, while the table of the version does not
        // reserve it by level; 9.0 reserves it at level 21 (HRLHLHARES01U005), so there END-SYNC names the section.
        let section = if d.unwrap().reserves("DECLARE") == Some(false) { "DECLARE" } else { "END-SYNC" };
        let source = program(
            "01 T. 05 E PIC X OCCURS 5. 01 NEW PIC 9. 01 RAISE PIC X. 01 DECIMAL PIC X. 01 CREATE PIC X.",
            &format!("P1. DISPLAY NEW E (1) RAISE. MOVE NEW TO DECIMAL. IF RAISE = CREATE DISPLAY CREATE T. PERFORM AWAIT. GO TO {section}.\nAWAIT. DISPLAY T.\n{section} SECTION. P2. STOP RUN."),
        );
        let r = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: d, strict: d, ..Default::default() }).unwrap().parse_string(&source);
        assert!(r.valid && r.warnings.is_empty(), "{version}: {:?} {:?}", r.errors, r.warnings);
        let tree = r.tree.unwrap();
        assert_eq!((names(&tree, "NEW"), names(&tree, "RAISE"), names(&tree, "DECIMAL"), names(&tree, "CREATE")), (3, 3, 2, 3), "{version}");
        assert_eq!((count(&tree, "creation"), count(&tree, "raiseStatement"), count(&tree, "createStatement")), (0, 0, 0), "{version}");
        // A file and an index make the source native too: these words are defined by nothing else.
        let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT NEW ASSIGN TO \"F\".\n\
                      DATA DIVISION. FILE SECTION.\nFD NEW.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n01 T. 05 E PIC X OCCURS 5 INDEXED BY CREATE.\n\
                      PROCEDURE DIVISION.\nMAIN.\nOPEN INPUT NEW. SET CREATE TO 1. DISPLAY E (CREATE). SET CREATE UP BY 1. CLOSE NEW. STOP RUN.\n";
        let r = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: d, strict: d, ..Default::default() }).unwrap().parse_string(source);
        assert!(r.valid && r.warnings.is_empty(), "{version}: {:?} {:?}", r.errors, r.warnings);
        let tree = r.tree.unwrap();
        assert_eq!((count(&tree, "openStatement"), count(&tree, "setStatement"), count(&tree, "closeStatement")), (1, 2, 1), "{version}");
        assert_eq!((count(&tree, "creation"), count(&tree, "createStatement")), (0, 0), "{version}");
        // A paragraph alone does so too, after the end of a line and after a comment: DECIMAL is then a name, of a
        // type in the entry of D, and not the keyword.
        for (format, margin, end) in [
            (SourceFormat::FIXED, "       ", ""),
            (SourceFormat::FIXED, "       ", " *> The end."),
            (SourceFormat::FREE, "", ""),
            (SourceFormat::FREE, "", " *> The end."),
        ] {
            let lines = [
                "IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01  D DECIMAL.",
                "PROCEDURE DIVISION.", "MAIN.", &format!("    STOP RUN.{end}"), "DECIMAL.", "    EXIT.",
            ]
            .map(|line| format!("{margin}{line}\n"))
            .concat();
            let r = CobolParser::new(ParserConfig { format, dialect: d, strict: d, ..Default::default() }).unwrap().parse_string(&lines);
            assert!(r.valid, "{version} {format:?} {end}: {:?}", r.errors);
            assert_eq!(count(&r.tree.unwrap(), "typedefName"), 1, "{version} {format:?} {end}");
        }
    }
}

/// [MF] T0619: where the source defines no such item, the words are the keywords of managed code, with the
/// directives of managed code and without (TRY: HRLHLHPDFC0H; RAISE: GUID-9208FB08; CREATE: GUID-057A5A55; NEW:
/// GUID-CF8F85BD; DECIMAL: GUID-2A637728).
/// With them the words are reserved (HRLHLHARES01U005, HRCDRHCDIRCR), and are no names.
#[test]
fn micro_focus_managed_words_as_keywords_hrlhlhares01u005() {
    let managed = |version: &str, directive: &str| {
        let directives = Directives { outside: vec![directive.to_string()], ..Default::default() };
        Dialect::from_name(version).unwrap().with_outside(&directives).unwrap()
    };
    let parse = |d: Dialect, source: &str| {
        let config = ParserConfig { format: SourceFormat::FREE, dialect: Some(d), strict: Some(d), ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(source);
        assert!(r.valid, "{:?} in {source}", r.errors);
        (r.tree.unwrap(), r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>())
    };
    // The DECIMAL which the SELECT of SQL names, and the sentence RAISE., define nothing.
    let source = program(
        "01 D DECIMAL. 01 O TYPE System.Object. 01 L LIST[TYPE System.String]. 01 N PIC 9(4).",
        "TRY SET O TO NEW System.Object() CREATE L CATCH RAISE END-TRY. SYNC O DISPLAY D END-SYNC.\n\
         EXEC SQL SELECT DECIMAL (A) INTO :N FROM T END-EXEC.\nRAISE. STOP RUN.",
    );
    // The last part of the name of a type is no paragraph (T0619: System.Decimal, BKDBDBDTYPS014 of 7.0), so
    // the type of D stays the keyword: in a native source, where DECIMAL is a name, it is a typedefName.
    let type_at_the_end = program(
        "01 D DECIMAL. 01 E TYPE System.Decimal.",
        "DECLARE F AS TYPE System.Decimal.\nTRY SET E TO D CATCH DISPLAY D END-TRY.\nSTOP RUN.",
    );
    // Each statement of managed code after a SET, which is no part of the SET (CREATE: GUID-057A5A55; DECLARE:
    // GUID-F772A985; SYNC: GUID-B920BABB; TRY: HRLHLHPDFC0H).
    let after_set = program(
        "01 O TYPE System.Object. 01 L LIST[TYPE System.String].",
        "SET O TO NEW System.Object() CREATE L.\nSET O TO NULL DECLARE X AS TYPE System.Object.\nSET O TO NULL SYNC O DISPLAY O END-SYNC.\n\
         SET O TO NULL TRY DISPLAY O CATCH DISPLAY O END-TRY.\nSTOP RUN.",
    );
    for version in ["MF:VC-2.3-U2", "MF:VC-9.0", "MF"] {
        for d in [Dialect::from_name(version).unwrap(), managed(version, "ILGEN"), managed(version, "JVMGEN\"SUB\""), managed(version, "DOTNET")] {
            let (tree, warnings) = parse(d, &source);
            assert_eq!(warnings, [""; 0], "{version}");
            let counts = ["tryStatement", "creation", "createStatement", "raiseStatement", "syncStatement"].map(|rule| count(&tree, rule));
            assert_eq!(counts, [1, 1, 1, 2, 1], "{version}");
            let (tree, warnings) = parse(d, &after_set);
            assert_eq!(warnings, [""; 0], "{version}");
            let counts = ["setStatement", "createStatement", "declareStatement", "syncStatement", "tryStatement"].map(|rule| count(&tree, rule));
            assert_eq!(counts, [4, 1, 1, 1, 1], "{version}");
            assert_eq!(skipped(&tree), 0, "{version}");
            let (tree, warnings) = parse(d, &type_at_the_end);
            assert_eq!(warnings, [""; 0], "{version}");
            assert_eq!((count(&tree, "declareStatement"), count(&tree, "tryStatement"), skipped(&tree)), (1, 1, 0), "{version}");
            assert_eq!(count(&tree, "typedefName"), 0, "{version}");
        }
        for directive in ["ILGEN", "JVMGEN", "DOTNET"] {
            let d = managed(version, directive);
            for word in ["CONDITION-VALUE", "CREATE", "DECIMAL", "DECLARE", "END-SYNC", "END-TRY", "NEW", "RAISE"] {
                assert_eq!(d.reserves(word), Some(true), "{version} {directive} {word}");
            }
            let (_, warnings) = parse(d, &program("01 LIST PIC X.", "STOP RUN."));
            assert!(warnings.len() == 1 && warnings[0].starts_with("LIST is a reserved word of ") && warnings[0].ends_with(&format!(" with {directive}.")), "{warnings:?}");
            // DIALECT leaves them, and the defaults are off.
            assert_eq!(managed(version, &format!("{directive} DIALECT\"MF\"")).reserves("NEW"), Some(true), "{version} {directive}");
            assert_eq!(managed(version, &format!("{directive} NO{directive}")).reserves("NEW"), Some(false), "{version} {directive}");
        }
        // Each switch is its own: ILGEN sets DOTNET (HRCDRHCDIRBL of 2.3 Update 2).
        for (directives, reserved) in [
            ("JVMGEN NOILGEN NODOTNET", true),
            ("JVMGEN ILGEN NOILGEN", true),
            ("ILGEN NOJVMGEN", true),
            ("DOTNET NOILGEN", true),
            ("ILGEN NODOTNET", false),
            ("DOTNET ILGEN NODOTNET", false),
        ] {
            assert_eq!(managed(version, directives).reserves("NEW"), Some(reserved), "{version} {directives}");
        }
        assert_eq!(managed(version, "ISO2002").reserves("EXCEPTION-OBJECT"), Some(true), "{version}");
    }
    // With a directive of managed code an item does not make the source native: CONSTANT, which 2.3 Update 2 does not
    // reserve, stays the clause of a field too (level 17; Cumulative Changes 12.0, p. 88).
    let constant = program("01 CONSTANT PIC X. 01 C PIC X CONSTANT VALUE 'A'.", "STOP RUN.");
    let (tree, warnings) = parse(managed("MF:VC-2.3-U2", "JVMGEN"), &constant);
    assert_eq!((warnings, skipped(&tree)), (Vec::new(), 0));
}

/// [MF] T0619: the words which ILGEN, DOTNET and JVMGEN reserve, by the table of each product: column NET of Server
/// Express 4.0 SP1 and SP2 and Net Express 5.0 (lhares01) and of 2.1 to 2.3, column MGD of 2.3 Update 1, 4.0 and 6.0
/// (HRLHLHARES01U005) and of the English tables from 10.0 on.
#[test]
fn micro_focus_managed_words_of_each_version_hrlhlhares01u005() {
    let managed = |version: &str, directive: &str| {
        let directives = Directives { outside: vec![directive.to_string()], ..Default::default() };
        Dialect::from_name(version).unwrap().with_outside(&directives).unwrap()
    };
    for (word, first, before, last) in [
        ("RAISE", "MF:SX-4.0-SP1", Some("MF:NE-4.0"), "MF:VC-12.0"),
        ("ENUM-ID", "MF:SX-4.0-SP2", Some("MF:SX-4.0-SP1"), "MF:VC-12.0"),
        ("DECIMAL", "MF:NE-5.0", Some("MF:SX-4.0-SP2"), "MF:VC-12.0"),
        ("CREATE", "MF:VC-2.3-U1", Some("MF:VC-2.3"), "MF:VC-12.0"),
        ("LIST", "MF:VC-2.3-U1", Some("MF:VC-2.2-U2"), "MF:VC-12.0"),
        ("PARENT", "MF:VC-2.3-U1", Some("MF:VC-2.3"), "MF:VC-5.0"),
        ("BYTE", "MF:VC-4.0", Some("MF:VC-3.0"), "MF:VC-12.0"),
        ("ATTACH", "MF:VC-6.0", Some("MF:VC-5.0"), "MF:VC-12.0"),
        ("NULLABLE", "MF:VC-6.0", Some("MF:VC-5.0"), "MF:VC-12.0"),
        ("PARENT", "MF:VC-2.3-U2", None, "MF:VC-4.0"),
    ] {
        for directive in ["ILGEN", "DOTNET", "JVMGEN"] {
            assert_eq!(managed(first, directive).reserves(word), Some(true), "{first} {directive} {word}");
            assert_eq!(managed(last, directive).reserves(word), Some(true), "{last} {directive} {word}");
            if let Some(before) = before {
                assert_eq!(managed(before, directive).reserves(word), Some(false), "{before} {directive} {word}");
            }
        }
        assert_eq!(Dialect::from_name(first).unwrap().reserves(word), Some(false), "{first} {word}");
    }
    assert_eq!(managed("MF:VC-6.0", "JVMGEN").reserves("PARENT"), Some(false));
    // CONSTANT, at level 21 for every program too.
    assert_eq!(managed("MF:VC-10.0", "MF\"20\"").reserves("CONSTANT"), Some(false));
    assert_eq!(managed("MF:VC-10.0", "MF\"20\" JVMGEN").reserves("CONSTANT"), Some(true));
    assert_eq!(managed("MF:VC-9.0", "JVMGEN").reserves("CONSTANT"), Some(false));
    // The message at the item.
    let warnings = |version: &str, directive: &str, word: &str| {
        let d = Some(managed(version, directive));
        let config = ParserConfig { format: SourceFormat::FREE, dialect: d, strict: d, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&program(&format!("01 {word} PIC X."), "STOP RUN."));
        assert!(r.valid, "{version} {word}: {:?}", r.errors);
        r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(warnings("MF:VC-2.3", "ILGEN", "LIST"), [""; 0]);
    assert_eq!(warnings("MF:VC-2.3-U2", "JVMGEN", "BYTE"), [""; 0]);
    let parent = warnings("MF:VC-2.3-U2", "JVMGEN", "PARENT");
    assert!(parent.len() == 1 && parent[0].starts_with("PARENT is a reserved word of ") && parent[0].ends_with(" with JVMGEN."), "{parent:?}");
}

/// How many unknown nodes hold text: an empty one stands after each SET.
fn skipped(tree: &Rc<Tree>) -> usize {
    usize::from(tree.name() == Some("unknown") && !tree.children().is_empty()) + tree.children().iter().map(skipped).sum::<usize>()
}

/// T0619: what follows a statement may start with a word which is not reserved (somethingFollowingAStatement).
/// In a dialect without that statement, an item or a paragraph of the name is what SET, CALL, ACCEPT and GO TO
/// take: CREATE L is a statement of Micro Focus only (GUID-057A5A55).
#[test]
fn words_of_statements_after_set_call_accept_and_go_to_guid_057a5a55() {
    let parse = |dialect: &str, source: &str| {
        let d = Dialect::from_name(dialect);
        let r = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: d, strict: d, ..Default::default() }).unwrap().parse_string(source);
        assert!(r.valid, "{dialect}: {:?} in {source}", r.errors);
        r.tree.unwrap()
    };
    let items = program(
        "01 CREATE PIC 9. 01 L PIC 9. 01 T. 05 E PIC 9 OCCURS 5 INDEXED BY I.",
        "ACCEPT CREATE. ACCEPT CREATE DISPLAY L. CALL \"Q\" USING CREATE L. CALL \"Q\" USING L CREATE DISPLAY L.\n\
         SET I TO CREATE. SET I TO CREATE DISPLAY L. STOP RUN.",
    );
    let paragraph = program(
        "01 L PIC 9.",
        "IF L = 1 GO TO CREATE ELSE DISPLAY L END-IF. IF L = 2 GO TO CREATE. GO TO CREATE.\nCREATE.\nDISPLAY L. STOP RUN.",
    );
    for dialect in ["IBM", "ILE", "GC", "RM", "FUJITSU", "TANDEM", "ISO:2014", "MF:VC-2.3-U2"] {
        let tree = parse(dialect, &items);
        let counts = ["acceptStatement", "callStatement", "setStatement", "displayStatement", "createStatement"].map(|rule| count(&tree, rule));
        assert_eq!((counts, skipped(&tree), skipped_statement(&tree)), ([2, 2, 2, 3, 0], 0, false), "{dialect}");
        assert_eq!(names(&tree, "CREATE"), 7, "{dialect}");
        let tree = parse(dialect, &paragraph);
        let counts = ["goToStatement", "displayStatement", "createStatement"].map(|rule| count(&tree, rule));
        assert_eq!((counts, skipped(&tree), skipped_statement(&tree)), ([3, 2, 0], 0, false), "{dialect}");
    }
    // [Fujitsu] Its TRY (12.8.3.14, p. 656 of V12.2) after the same statements.
    let source = program(
        "01 L PIC 9. 01 T. 05 E PIC 9 OCCURS 5 INDEXED BY I.",
        "SET I TO 1 TRY DISPLAY L CATCH DISPLAY L END-TRY. CALL \"Q\" USING L TRY DISPLAY L CATCH DISPLAY L END-TRY.\n\
         ACCEPT L TRY DISPLAY L CATCH DISPLAY L END-TRY. STOP RUN.",
    );
    let tree = parse("FUJITSU", &source);
    let counts = ["setStatement", "callStatement", "acceptStatement", "tryStatement"].map(|rule| count(&tree, rule));
    assert_eq!((counts, skipped(&tree), skipped_statement(&tree)), ([1, 1, 1, 3], 0, false));
    // [MF] CREATE after CALL and ACCEPT.
    let source = program(
        "01 N PIC 9. 01 O TYPE System.Object. 01 L LIST[TYPE System.String].",
        "CALL \"Q\" USING N CREATE L. ACCEPT N CREATE L. SET O TO NULL CREATE L. STOP RUN.",
    );
    let tree = parse("MF:VC-2.3-U2", &source);
    let counts = ["callStatement", "acceptStatement", "setStatement", "createStatement"].map(|rule| count(&tree, rule));
    assert_eq!((counts, skipped(&tree), skipped_statement(&tree)), ([1, 1, 1, 3], 0, false));
}

/// T0564: as Micro Focus, NetCOBOL and ILE COBOL have the phrases of the screen only after WITH:
/// - [Fujitsu] WITH is underlined (ACCEPT and DISPLAY of 10.3.3, format 2, pp. 492 and 495 of the
///   NetCOBOL V12.2 Language Reference, B1WD-3477-04ENZ0);
/// - [ILE] WITH is on the main line of the with-phrase (ACCEPT, format 7, p. 267, and DISPLAY, format
///   3, p. 312 of the ILE COBOL Language Reference 7.3).
///
/// RM/COBOL draws it so too, but its examples leave WITH out ("DISPLAY MENU-HEADER LINE 1 ERASE HIGH",
/// p. 311, "ACCEPT INPUT-NAME TAB PROMPT", p. 400 of the RM/COBOL Language Reference Manual), so
/// there the words stay keywords after the item.
#[test]
fn fujitsu_and_ile_screen_phrases_after_with() {
    for dialect in ["FUJITSU", "FUJITSU:11.1", "ILE"] {
        let d = Dialect::from_name(dialect).unwrap();
        for word in ["BLINKING", "BOLD", "COLOR", "COLOUR", "HIGH", "LOW", "LOWER", "SCROLL", "TAB", "TIME-OUT", "UPPER"] {
            assert_eq!(d.reserves(word), Some(false), "{dialect} {word}");
            assert!(is_always_a_name(word, dialect), "{dialect} {word}");
        }
        let data = "01 A PIC X. 01 COLOR PIC X.";
        let source = program(data, "DISPLAY A WITH BLINK HIGHLIGHT A COLOR. ACCEPT A WITH AUTO. STOP RUN.");
        assert_eq!(objections_as_the_dialect(&source, dialect), [""; 0], "{dialect}");
        let source = program(data, "DISPLAY A BLINK. ACCEPT A AUTO. STOP RUN.");
        assert_eq!(objections(&source, dialect), ["BLINK", "AUTO"], "{dialect}");
    }
    let source = program("01 A PIC X.", "DISPLAY A LINE 1 ERASE HIGH. ACCEPT A TAB PROMPT. STOP RUN.");
    assert_eq!(objections(&source, "RM"), [""; 0]);
}

/// TIME-OUT of Micro Focus without WITH is no fault, as the example of its rules has it so ("ACCEPT INPUT-FIELD TIME-OUT
/// AFTER +10", HRLHLHPDF801 of Enterprise Developer 2.1), with CONSOLE IS CRT and without; AFTER is needed
/// (HRLHLHPDF805IMG). Other phrases need WITH as before, and GnuCOBOL has neither rule.
#[test]
fn micro_focus_time_out_without_with_hrlhlhpdf801() {
    let found = |dialect: &str, statement: &str| {
        let r = parse(&program("01 INPUT-FIELD PIC X.", &format!("{statement} STOP RUN.")), dialect);
        assert!(r.valid, "{:?}", r.errors);
        r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>()
    };
    for statement in ["ACCEPT INPUT-FIELD TIME-OUT AFTER +10.", "ACCEPT INPUT-FIELD WITH TIME-OUT AFTER 10.", "ACCEPT INPUT-FIELD AT 0101 TIMEOUT AFTER 10."] {
        assert_eq!(found("MF", statement), [""; 0], "{statement}");
    }
    let crt = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION. SPECIAL-NAMES. CONSOLE IS CRT.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\nMAIN.\nACCEPT A TIME-OUT AFTER +10. STOP RUN.\n";
    assert_eq!(objections(crt, "MF"), [""; 0]);
    let without = found("MF", "ACCEPT INPUT-FIELD WITH TIMEOUT 10.");
    assert!(without.len() == 1 && without[0].ends_with(" does not have this timeout without after."), "{without:?}");
    assert_eq!(found("GC", "ACCEPT INPUT-FIELD WITH TIMEOUT 10."), [""; 0]);
    let auto = found("MF", "ACCEPT INPUT-FIELD AUTO TIME-OUT AFTER 10.");
    assert!(auto.len() == 1 && auto[0].ends_with(" does not have this screen phrase without WITH."), "{auto:?}");
}

/// [Fujitsu] T0620: "Words and clauses following identifier-1 can be specified in any order" (rule 3
/// of format 2 of ACCEPT, p. 493, and of DISPLAY, p. 496, of 10.3.3 of the NetCOBOL V12.2 Language
/// Reference, B1WD-3477-04ENZ0; the same rule on pp. 471 and 473 of V10.2, 492 and 495 of V11.1). UNIT is in
/// neither format, so it is reported after the position.
#[test]
fn fujitsu_screen_phrases_in_any_order_p493_p496() {
    fn orders(phrases: &[&'static str]) -> Vec<Vec<&'static str>> {
        if phrases.is_empty() {
            return vec![vec![]];
        }
        let mut out = Vec::new();
        for (i, first) in phrases.iter().enumerate() {
            let rest: Vec<&'static str> = phrases.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, p)| *p).collect();
            for mut order in orders(&rest) {
                order.insert(0, *first);
                out.push(order);
            }
        }
        out
    }
    let position = "AT LINE 1 COLUMN 2";
    for dialect in ["FUJITSU:10.2", "FUJITSU:11", "FUJITSU:11.1", "FUJITSU:12", "FUJITSU"] {
        for (verb, phrases) in [
            ("ACCEPT", [position, "FROM CRT", "MODE IS BLOCK", "WITH AUTO BLINK"]),
            ("DISPLAY", [position, "UPON CRT", "MODE IS BLOCK", "WITH BELL BLINK"]),
        ] {
            let all = orders(&phrases);
            assert_eq!(all.len(), 24);
            for order in all {
                let statement = format!("{verb} A {}.", order.join(" "));
                let source = program("01 A PIC X.", &format!("{statement} STOP RUN."));
                assert_eq!(objections_as_the_dialect(&source, dialect), [""; 0], "{dialect}: {statement}");
                let tree = parse(&source, dialect).tree.unwrap();
                let counts = ["dtLineColPositioning", "modeIsBlockPhrase", "screenEntryPhrase"].map(|rule| nodes_named(&tree, rule));
                assert_eq!(counts, [1, 1, 2], "{dialect}: {statement}");
            }
        }
        let source = program("01 A PIC X.", "ACCEPT A AT 0101 UNIT 3. STOP RUN.");
        assert_eq!(objections(&source, dialect), ["UNIT"], "{dialect}");
    }
    // The grammar does not count: a phrase written twice is not reported, though the format has each
    // once. So it is for MF and RM too (docs/dialects/compatibility-notes/strict-mode.md).
    for dialect in ["FUJITSU:10.2", "FUJITSU", "MF", "RM"] {
        for statement in ["ACCEPT A AT 0101 AT 0202.", "DISPLAY A AT 0101 AT 0202."] {
            let source = program("01 A PIC X.", &format!("{statement} STOP RUN."));
            assert_eq!(objections(&source, dialect), [""; 0], "{dialect}: {statement}");
        }
    }
}

/// T0564: syntax which these dialects do not have, and whose words they do not reserve, so the
/// words are names:
/// - EXECUTE for EXEC: [Fujitsu] the SQL prefix is "EXEC SQL" (8.1, p. 437 of V12.2); cobc 3.2 has
///   EXECUTE as a name (tests/gnucobol_words.rs);
/// - CALL ... AS NESTED: not in the CALL statement of [Fujitsu] V12.2 (6.4.6, p. 275) nor of [RM] 12
///   (p. 279);
/// - ACCEPT ... FROM ESCAPE KEY: not in the formats of ACCEPT of [Fujitsu] V12.2 (pp. 269 to 272,
///   491) nor of [ILE] 7.3; ON ESCAPE: only ON EXCEPTION in format 7 of ACCEPT of ILE (p. 266);
/// - POS for COLUMN: only COLUMN and COL in [Fujitsu] (pp. 491, 495) and [ILE] (p. 267), and
///   POSITION too in [RM] (p. 255);
/// - EJECT, SKIP1 and TITLE: neither manual, of [RM] 12 or of HP COBOL for TNS/E and TNS/X, has them;
/// - SELF and SUPER: the objects of INVOKE, which [ILE], [RM] and [TANDEM] do not have.
#[test]
fn words_of_syntax_which_a_dialect_does_not_have() {
    let wrong = std::cell::RefCell::new(Vec::new());
    let refused = |statement: &str, dialects: &[&str], word: &str| {
        let source = program("01 A PIC X.", &format!("{statement} STOP RUN."));
        for dialect in dialects {
            let found = objections(&source, dialect);
            if found != [word] {
                wrong.borrow_mut().push(format!("{dialect}: {statement} {found:?}"));
            }
        }
    };
    refused("EXECUTE SQL COMMIT END-EXEC.", &["FUJITSU", "ILE", "GC"], "EXECUTE");
    refused("CALL 'X' AS NESTED.", &["FUJITSU", "RM"], "'X'");
    refused("ACCEPT A FROM ESCAPE KEY.", &["FUJITSU", "ILE"], "A");
    refused("ACCEPT A ON ESCAPE CONTINUE.", &["ILE"], "ON");
    refused("ACCEPT A AT LINE 1 POS 1.", &["FUJITSU", "ILE", "RM"], "POS");
    refused("MOVE SELF TO A.", &["ILE", "RM", "TANDEM"], "SELF");
    refused("EJECT.", &["RM", "TANDEM"], "EJECT");
    refused("TITLE 'X'.", &["RM", "TANDEM"], "TITLE");
    assert_eq!(wrong.into_inner(), [""; 0]);
    for (dialect, words) in [
        ("FUJITSU", "ALLOCATE EXECUTE NESTED POS XML"),
        ("ILE", "ALLOCATE END-EXEC EXECUTE POS SELF SUPER"),
        ("RM", "ALLOCATE EJECT END-EXEC ENTRY EXECUTE FREE INVOKE NESTED POS READY SELF SKIP1 SUPER TITLE XML"),
        ("TANDEM", "EJECT END-EXEC ENTRY EXECUTE FREE GOBACK INVOKE READY SELF SKIP1 SUPER TITLE XML"),
    ] {
        for word in words.split(' ') {
            assert_eq!(Dialect::from_name(dialect).unwrap().reserves(word), Some(false), "{dialect} {word}");
            assert!(is_always_a_name(word, dialect), "{dialect} {word}");
        }
    }
}

/// [MF] T0564: END-EXEC is no reserved word of any table (HRLHLHARES01U005 of Enterprise
/// Developer 2.3 Update 2 and Visual COBOL 9.0, lhares01 of Server Express 4.0 SP2), only the end of
/// EXEC, which takes it itself: a data item may be so named.
#[test]
fn micro_focus_end_exec_is_a_name_hrlhlhares01u005() {
    for version in ["MF:VC-2.3-U2", "MF:VC-9.0", "MF:SX-4.0-SP2", "MF"] {
        assert_eq!(Dialect::from_name(version).unwrap().reserves("END-EXEC"), Some(false), "{version}");
        assert!(is_always_a_name("END-EXEC", version), "{version}");
    }
    let source = program("01 A PIC X. 01 END-EXEC PIC X.", "EXEC SQL COMMIT END-EXEC. DISPLAY A END-EXEC. STOP RUN.");
    assert_eq!(objections_as_the_dialect(&source, "MF"), [""; 0]);
    // Parsed without the names of the program, END-EXEC after a statement is the marker of others.
    assert_eq!(objections(&source, "MF"), ["END-EXEC"]);
    // VALIDATE is reserved only with ISO2002 (the column I2 of the same tables), and Micro Focus has
    // no VALIDATE statement: a word after a statement is no verb that starts another.
    for version in ["MF:VC-2.3-U2", "MF:VC-9.0", "MF:SX-4.0-SP2", "MF"] {
        assert_eq!(Dialect::from_name(version).unwrap().reserves("VALIDATE"), Some(false), "{version}");
        assert!(is_always_a_name("VALIDATE", version), "{version}");
    }
    assert_eq!(objections(&program("01 A PIC X.", "VALIDATE A. STOP RUN."), "MF"), ["VALIDATE"]);
}

/// [MF] T0564: with MS"2" the table of reserved words reserves SCREEN at any level of MF (the column
/// MS(2) of HRLHLHARES01U005 of Enterprise Developer 2.3 Update 2; words/MF-MS.txt), so the screen
/// section is there with it; without, not before level 3 (T0548), nor with MS"1".
#[test]
fn micro_focus_screen_section_with_ms2_hrlhlhares01u005() {
    let source = |set: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. SCREEN SECTION.\n01 S.\n05 VALUE 'X'.\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        )
    };
    assert_eq!(objections(&source("$SET MS\"2\"\n"), "MF:LEVEL-2"), [""; 0]);
    assert_eq!(objections(&source("$SET MS\"1\"\n"), "MF:LEVEL-2"), ["SCREEN"]);
    assert_eq!(objections(&source(""), "MF:LEVEL-2"), ["SCREEN"]);
    assert_eq!(objections(&source(""), "MF:LEVEL-3"), [""; 0]);
}

/// [MF] SD, FD and REPORT are reserved words from level 1 on (the table of reserved words,
/// HRLHLHARES01U005; words/mf), so they are no program-name or section-name, which
/// are user-defined words. Keyed by rule, the first words of the file and report sections are
/// keywords of the whole program, so a program which names something so is not valid (T0548;
/// before, keyed by name, they were taken as names).
#[test]
fn reserved_words_are_no_names_hrlhlhares01u005() {
    let parse_mf = |source: &str| {
        let mf = Dialect::from_name("MF").unwrap();
        CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: Some(mf), ..Default::default() }).unwrap().parse_string(source)
    };
    for word in ["SD", "FD", "REPORT"] {
        assert_eq!(Dialect::from_name("MF").unwrap().reserves(word), Some(true), "{word}");
        let program_name = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {word}.\nPROCEDURE DIVISION.\nMAIN.\n    GOBACK.\n");
        let section_name = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    PERFORM {word}.\n    GOBACK.\n{word} SECTION.\n    DISPLAY 'X'.\n");
        for source in [&program_name, &section_name] {
            assert!(!parse_mf(source).valid, "{word} taken as a name:\n{source}");
            let other = source.replace(word, &format!("{word}X"));
            let r = parse_mf(&other);
            assert!(r.valid && r.errors.is_empty(), "{:?}\n{other}", r.errors);
        }
    }
}

/// [ACU] DISPLAY SCREEN [SIZE] {80 | 132}, format 4 of DISPLAY (ACUCOBOL-GT 8.1.3 Reference Manual,
/// p. 6-152), with its exception phrases and END-DISPLAY: SCREEN is its key word, not a data item
/// to display (T0548). Only ACUCOBOL-GT has the format, so the others report it.
#[test]
fn acu_display_screen_size_p6_152() {
    for statement in ["DISPLAY SCREEN SIZE 80.", "DISPLAY SCREEN 132.", "DISPLAY SCREEN SIZE 132 ON EXCEPTION CONTINUE NOT ON EXCEPTION CONTINUE END-DISPLAY."] {
        let source = program("01 A PIC X.", statement);
        assert!(!complains(&source, "ACU"), "{statement}");
        let tree = parse(&source, "ACU").tree.unwrap();
        assert_eq!(nodes_named(&tree, "displayScreenSize"), 1, "{statement}");
        assert_eq!(nodes_named(&tree, "identifier"), 0, "{statement}");
    }
    let others: Vec<&str> = DIALECTS.iter().map(|d| d.name).filter(|d| *d != "ACU").collect();
    assert_eq!(who("01 A PIC X.", "DISPLAY SCREEN SIZE 80."), others);
}

/// A name which is also how some literals start, as N of N"text", does not keep syntax of
/// other dialects from starting with it.
#[test]
fn names_like_the_start_of_a_literal() {
    for word in ["N", "X", "Z", "G", "NC"] {
        let source = format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO 'F'.\nDATA DIVISION. FILE SECTION.\nFD F REPORT R.\nWORKING-STORAGE SECTION.\n\
             01 {word} PIC 99.\nREPORT SECTION.\nRD R.\n01 D TYPE DETAIL LINE PLUS 1.\n\
             05 COLUMN 1 PIC 99 SOURCE {word} + 1.\nPROCEDURE DIVISION.\nMAIN.\nGENERATE D.\n"
        );
        assert_eq!(objections(&source, "MF"), [word], "{word}");
    }
}

/// The report-name qualifies a report group in GENERATE and after UPON (HRLHLHRWRI17, HRLHLHRWRI10; X3.23-1985, XIII-52 and XIII-66;
/// SC26-4301-03, pp. 168 and 213). No dialect has an objection, as the names tell whether it is there; a subscript and `::` are no part
/// of it.
#[test]
fn a_report_name_after_a_report_group_hrlhlhrwri17() {
    let source = |upon: &str, generate: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO 'F'.\nDATA DIVISION. FILE SECTION.\nFD F REPORT R1.\nWORKING-STORAGE SECTION.\n\
             01 A PIC 99.\n01 B PIC 99.\nREPORT SECTION.\nRD R1 CONTROL FINAL.\n01 D1 TYPE DETAIL LINE PLUS 1.\n\
             05 COLUMN 1 PIC 99 SOURCE A.\n01 TYPE CONTROL FOOTING FINAL LINE PLUS 1.\n05 COLUMN 1 PIC 99 {upon}.\n\
             PROCEDURE DIVISION.\nMAIN.\n{generate}.\n"
        )
    };
    let upon = ["SUM A UPON D1 OF R1", "SUM A UPON D1 IN R1 D2 RESET ON FINAL", "SUM A UPON D2 D1 OF R1 SUM B UPON D3"];
    for dialect in ["MF", "IBM", "ISO:1985", "GC", "FUJITSU"] {
        for upon in upon {
            assert!(!complains(&source(upon, "GENERATE D1 OF R1"), dialect), "{dialect}: {upon}");
        }
        assert!(!complains(&source("SUM A", "GENERATE D1 IN R1 GENERATE R1"), dialect), "{dialect}");
        for generate in ["GENERATE D1 OF", "GENERATE D1 OF R1 (1)"] {
            assert!(complains(&source("SUM A", generate), dialect), "{dialect}: {generate}");
        }
    }
    assert!(complains(&source("SUM A", "GENERATE R1::D1"), "MF"));
}

/// Whether the parse says anything about the program: an error, a warning, a statement which no
/// rule took, or tokens which a rule skipped as water.
fn complains(source: &str, dialect: &str) -> bool {
    use cobaltite_core::data::Tag;
    let r = parse(source, dialect);
    let tree = r.tree.as_ref();
    !r.valid
        || !r.errors.is_empty()
        || !r.warnings.is_empty()
        || tree.is_none_or(skipped_statement)
        || tree.is_some_and(|t| t.tokens().iter().any(|t| t.has_tag(Tag::WATER)))
}

/// A decimal after GIVING or RETURNING of GOBACK: Micro Focus takes only an integer or an identifier
/// there (GOBACK, HRLHLHPDF908), so its strict mode reports `1.5`; GnuCOBOL takes it, as cobc 3.2
/// compiles `GOBACK RETURNING 1.5` and `GOBACK GIVING 1.5` (measured 2026-12-23). The stage
/// GobackStatement.stage of Koopa, which has no dialect, takes it since the `1` of `1.5` is no integer.
#[test]
fn a_decimal_after_goback() {
    let data = "01 A PIC 9.";
    for phrase in ["GIVING", "RETURNING"] {
        let integer = program(data, &format!("GOBACK {phrase} 1."));
        let decimal = program(data, &format!("GOBACK {phrase} 1.5."));
        assert!(!complains(&integer, "MF"), "MF: {phrase} 1");
        assert!(complains(&decimal, "MF"), "MF: {phrase} 1.5");
        assert!(!complains(&decimal, "GC"), "GC: {phrase} 1.5");
    }
}

/// GIVING or RETURNING of EXIT PROGRAM takes one operand, as that of GOBACK does:
/// - [MF] an identifier, with its qualifiers, subscripts and reference modification, ADDRESS OF an
///   identifier or an integer (EXIT, format 4, HRLHLHPDF907 and its picture HRLHLHPDF911IMG), and no other literal;
/// - [ACU] a numeric literal or item, also without GIVING (ACUCOBOL-GT 8.1.3 Reference Manual, EXIT PROGRAM, p. 6-227);
/// - [GnuCOBOL] cobc 3.2 takes the same identifiers (measured 2026-12-29).
#[test]
fn exit_program_gives_one_operand_hrlhlhpdf907() {
    let data = "01 I PIC 9. 01 G. 05 A PIC S9(9) COMP-5. 05 T PIC S9(9) COMP-5 OCCURS 3.";
    let exit = |rest: &str| program(data, &format!("EXIT PROGRAM {rest}."));
    let identifiers = ["A", "A OF G", "A IN G", "T(2)", "T(I)", "T OF G(I + 1)", "G(1:4)", "A OF G(1:2)"];
    for phrase in ["GIVING", "RETURNING"] {
        for operand in identifiers.into_iter().chain(["1", "-1"]) {
            let source = exit(&format!("{phrase} {operand}"));
            for dialect in ["MF", "MF:VC-2.3-U2", "ACU", "GC"] {
                assert!(!complains(&source, dialect), "{dialect}: {phrase} {operand}");
            }
            // An identifier is one in the tree, and no integer of the name of a constant.
            let xml = parse(&source, "MF").to_xml(false);
            let given = xml.split("<returningPhrase>").nth(1).and_then(|x| x.split("</returningPhrase>").next()).unwrap();
            assert_eq!(given.contains("<identifier>"), identifiers.contains(&operand), "{phrase} {operand}: {given}");
            assert!(!given.contains("<integerConstant>"), "{phrase} {operand}: {given}");
        }
        for operand in ["ADDRESS OF A", "ADDRESS OF A OF G", "ADDRESS OF T(2)"] {
            assert!(!complains(&exit(&format!("{phrase} {operand}")), "MF"), "MF: {phrase} {operand}");
        }
        // ZERO stands for a numeric literal (HRLHLHCLANU014F004), and `goback returning 0` is an example of GUID-3F646409.
        for dialect in ["MF", "GC"] {
            assert!(!complains(&exit(&format!("{phrase} ZERO")), dialect), "{dialect}: {phrase} ZERO");
        }
        // OF is underlined in the picture; and cobc 3.2 takes every literal (measured 2026-12-29).
        for operand in ["\"1\"", "1.5", "H\"07\""] {
            assert!(!complains(&exit(&format!("{phrase} {operand}")), "GC"), "GC: {phrase} {operand}");
        }
        // H"nn" is a numeric literal of Micro Focus (HRLHLHCLANU014F002).
        for operand in ["H\"07\"", "0"] {
            assert!(!complains(&exit(&format!("{phrase} {operand}")), "MF"), "MF: {phrase} {operand}");
        }
        for operand in ["\"1\"", "1.5", "A + 1", "SPACE", "ADDRESS A"] {
            assert!(complains(&exit(&format!("{phrase} {operand}")), "MF"), "MF: {phrase} {operand}");
        }
    }
    for operand in identifiers {
        assert!(!complains(&exit(operand), "ACU"), "ACU: {operand}");
    }
}

/// GIVING or RETURNING of STOP RUN: an identifier, ADDRESS OF one, or an integer with SIZE (HRLHLHPDFC06, its picture HRLHLHPDFC20IMG, where OF is
/// underlined at every level), or ZERO as a numeric literal (HRLHLHCLANU014F004). cobc 3.2 takes every literal (measured 2026-12-29).
#[test]
fn stop_run_gives_one_operand_hrlhlhpdfc06() {
    let data = "01 I PIC 9. 01 G. 05 A PIC S9(9) COMP-5. 05 T PIC S9(9) COMP-5 OCCURS 3.";
    let stop = |rest: &str| program(data, &format!("STOP RUN {rest}."));
    for phrase in ["GIVING", "RETURNING"] {
        for operand in ["A", "A OF G", "T(I)", "G(1:4)", "1", "-1", "0", "ZERO", "ZEROES"] {
            for dialect in ["MF", "MF:VC-2.3-U2", "GC"] {
                assert!(!complains(&stop(&format!("{phrase} {operand}")), dialect), "{dialect}: {phrase} {operand}");
            }
        }
        for operand in ["ADDRESS OF A", "1 SIZE 2", "1 SIZE IS 2", "H\"07\""] {
            assert!(!complains(&stop(&format!("{phrase} {operand}")), "MF"), "MF: {phrase} {operand}");
        }
        for operand in ["\"1\"", "1.5", "SPACE", "ADDRESS A"] {
            assert!(complains(&stop(&format!("{phrase} {operand}")), "MF"), "MF: {phrase} {operand}");
        }
        // cobc 3.2 has no SIZE (measured 2026-12-29).
        assert!(complains(&stop(&format!("{phrase} 1 SIZE 2")), "GC"), "GC: {phrase} 1 SIZE 2");
        for operand in ["\"1\"", "1.5", "H\"07\""] {
            assert!(!complains(&stop(&format!("{phrase} {operand}")), "GC"), "GC: {phrase} {operand}");
        }
    }
}

/// GIVING or RETURNING of GOBACK takes one operand, not an arithmetic expression, in each dialect
/// whose manual or compiler says what it takes:
/// - [MF] an integer, an identifier or ADDRESS OF (GOBACK, HRLHLHPDF908);
/// - [ACU] "a numeric literal or data item", with or without RETURNING or GIVING, and no RAISING
///   (ACUCOBOL-GT 8.1.3 Reference Manual, GOBACK Statement, p. 6-229);
/// - [GnuCOBOL] cobc 3.2 takes a literal of any class, a figurative constant and an identifier, and
///   refuses `1 + 2`, `A + 1`, `A * 2`, `-A` and `(1)` with "syntax error" (measured 2026-12-23);
/// - [RM] GOBACK has no phrase (RM/COBOL 12 Language Reference Manual, GOBACK Statement, p. 328);
/// - [Fujitsu] NetCOBOL has no GOBACK statement (NetCOBOL V11.1 Language Reference
///   B1WD-3304-05ENZ0, 6.4: EXIT PROGRAM is 6.4.20, GO TO 6.4.22), so it has no phrase either.
///
/// Hitachi stays unmarked: only the extensions volume of its COBOL2002 language manual is at hand
/// (3021-3-605), which has no GOBACK format.
#[test]
fn goback_gives_one_operand() {
    let data = "01 A PIC 9.";
    let goback = |rest: &str| program(data, &format!("GOBACK {rest}."));
    for phrase in ["GIVING", "RETURNING"] {
        for expression in ["1 + 2", "A + 1", "A * 2", "-A", "(1)"] {
            let source = goback(&format!("{phrase} {expression}"));
            for dialect in ["MF", "GC", "ACU", "RM", "FUJITSU"] {
                assert!(complains(&source, dialect), "{dialect}: {phrase} {expression}");
            }
            assert!(!complains(&source, "HITACHI"), "HITACHI: {phrase} {expression}");
        }
        let takes = |dialect: &str, operand: &str| !complains(&goback(&format!("{phrase} {operand}")), dialect);
        for operand in ["1", "1.5", "-1", "+1", "\"1\"", "X\"01\"", "H\"07\"", "ZERO", "A", "A(1:1)", "FUNCTION LENGTH(A)", "LENGTH OF A"] {
            assert!(takes("GC", operand), "GC: {phrase} {operand}");
        }
        for operand in ["1", "1.5", "-1", "A"] {
            assert!(takes("ACU", operand), "ACU: {phrase} {operand}");
        }
        for operand in ["\"1\"", "ZERO", "ADDRESS OF A"] {
            assert!(!takes("ACU", operand), "ACU: {phrase} {operand}");
        }
        // ZERO stands for a numeric literal (HRLHLHCLANU014F004), and `goback returning 0` is an example of GUID-3F646409.
        // H"nn" is a numeric literal (HRLHLHCLANU014F002).
        for operand in ["1", "0", "A", "ADDRESS OF A", "ZERO", "H\"07\""] {
            assert!(takes("MF", operand), "MF: {phrase} {operand}");
        }
        for operand in ["\"1\"", "SPACE"] {
            assert!(!takes("MF", operand), "MF: {phrase} {operand}");
        }
        for dialect in ["RM", "FUJITSU"] {
            assert!(!takes(dialect, "1"), "{dialect}: {phrase} 1");
        }
        // Unmarked: no literal of any class is reported for Hitachi.
        for operand in ["1", "1.5", "\"1\"", "ZERO", "X\"01\""] {
            assert!(takes("HITACHI", operand), "HITACHI: {phrase} {operand}");
        }
    }
    // [ACU] Without RETURNING or GIVING, a numeric literal too (p. 6-229); cobc 3.2 refuses GOBACK 1.
    assert!(!complains(&goback("1.5"), "ACU"));
    assert!(complains(&goback("1.5"), "GC"));
    // RAISING: GnuCOBOL takes it (cobc 3.2, -Wpending only); ACU, RM and Fujitsu have none.
    assert!(!complains(&goback("RAISING LAST"), "GC"));
    for dialect in ["ACU", "RM", "FUJITSU"] {
        assert!(complains(&goback("RAISING LAST"), dialect), "{dialect}: RAISING");
    }
}

/// A numeric literal is a character-string, and a character-string is delimited by separators, so
/// `.5E` is one character-string: not the literal `.5` and the alphabet-name `E` of a condition-name
/// (`VALUE literal [IN] alphabet-name`), as the parser took it. No dialect has such a word, nor
/// such a literal: `.` is no character of a COBOL word, and the exponent of a floating-point literal
/// has digits ([Fujitsu] COBOL文法書 1.2.3.1, p. 12; [MF] Numeric Literals HRLHLHCLANU014F002).
/// - ISO 1989:1985 4.2.1 Separators and 4.2.2 Character-Strings, p. IV-4;
/// - ISO/IEC 1989:2002 8.3.1 Character-strings, p. 68, and 8.3.2 Separators, p. 83;
/// - [MF] Character-strings HRLHLHCLANU905 and Separators HRLHLHCLANU904;
/// - [IBM] Enterprise COBOL for z/OS 6.4 Language Reference, chapter 3, Character-strings (p. 11),
///   and chapter 4, Separators (p. 49).
#[test]
fn a_numeric_literal_ends_at_a_separator() {
    let data = "01 A PIC S9V9.\n01 B PIC X(4).\n01 12E PIC 9.";
    for dialect in DIALECTS.iter().map(|d| d.name) {
        // What ends a numeric literal: a space, the period at the end of a sentence, a comma or a
        // semicolon, a parenthesis, a colon.
        for (data, statements) in [
            ("01 C PIC 9V9 VALUE .5.", "CONTINUE."),
            ("01 C PIC 9V9. 88 H VALUE .5 THRU .9.", "CONTINUE."),
            (data, "MOVE .5 TO A."),
            (data, "ADD .5, 1, -.5; +1.5 TO A."),
            (data, "MOVE B (1:2) TO B (3:2)."),
            (data, "COMPUTE A = (1.5 + -1) * +2."),
            // 12E is a COBOL word: a user-defined word has a letter.
            (data, "MOVE 1 TO 12E."),
            ("01 C. 05 D PIC X. 88 E VALUE 'A'.", "CONTINUE."),
        ] {
            let source = program(data, statements);
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).errors);
        }
        // A letter, a hyphen or an underscore right after the digits goes on with the literal.
        for (data, statements) in [
            ("01 C PIC 9V9. 88 H VALUE .5E.", "CONTINUE."),
            ("01 C PIC 9V9 VALUE .5E.", "CONTINUE."),
            ("01 C PIC 9V9 VALUE 1.5E.", "CONTINUE."),
            (data, "MOVE .5E TO A."),
            (data, "MOVE 1.5E TO A."),
            (data, "MOVE -.5X TO A."),
            (data, "MOVE +1A TO A."),
            (data, "MOVE 1.5-A TO A."),
            (data, "MOVE -1_2 TO A."),
            // T0307: a level-number is a character-string as well, so 05E, 05-E and 05_E are one
            // character-string and no level-number ([MF] HRLHLHCLANU905; cobc 3.2 takes 05E for a word).
            ("01 C. 05E PIC X.", "CONTINUE."),
            ("01 C. 05-E PIC X.", "CONTINUE."),
            ("01 C. 05_E PIC X.", "CONTINUE."),
            // The level-numbers which the grammar writes as literals (01, 1, 66, 78, 88) end at a
            // separator too; cobc 3.2 takes 88E, 66E, 78E, 01E and 1E for words (measured 2026-12-23).
            ("01 C. 05 D PIC X. 88E VALUE 'A'.", "CONTINUE."),
            ("01 C. 05 D PIC X.\n66E RENAMES D.", "CONTINUE."),
            ("78E VALUE 1.", "CONTINUE."),
            ("01E PIC X.", "CONTINUE."),
            ("1E PIC X.", "CONTINUE."),
        ] {
            assert!(complains(&program(data, statements), dialect), "{dialect}: {data} {statements}");
        }
    }
    // [GnuCOBOL] A sign after the decimal point and its digits starts another literal. T0321: cobc
    // 3.2 adds 1.5 and -2 in `ADD 1.5-2 TO A` (A is then -0.5), 1.5 and -.5 in `ADD 1.5-.5 TO A`
    // (1.0), and 1 and -.5 in `ADD 1-.5 TO A` (0.5), and refuses `MOVE 1.5-2 TO A` ("unexpected
    // Literal, expecting TO"), measured 2026-12-23; `78 ... VALUE` proved nothing, as cobc takes a
    // list of literals there. Strict mode of the others reports them.
    for statements in ["ADD 1.5-2 TO A.", "ADD 1.5-.5 TO A.", "ADD 1-.5 TO A."] {
        let source = program(data, statements);
        assert!(!complains(&source, "GC"), "GC: {statements} {:?}", parse(&source, "GC").warnings);
        for dialect in DIALECTS.iter().map(|d| d.name).filter(|d| *d != "GC") {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    assert!(complains(&program(data, "MOVE 1.5-2 TO A."), "GC"));
    // A floating-point literal, of the dialects which have one, ends after the digits of its exponent
    // ([MF] HRLHLHCLANU014F002; [Fujitsu] p. 12; [IBM] chapter 3, Rules for floating-point literal values, p. 45).
    for dialect in ["MF", "IBM", "FUJITSU"] {
        for statements in ["COMPUTE A = 1.5E+3.", "COMPUTE A = -.5E-3 + 1.5E3."] {
            assert!(!complains(&program(data, statements), dialect), "{dialect}: {statements}");
        }
        // T0307: a period and digits after the exponent go on with it too (cobc 3.2: "invalid
        // floating-point literal: '1.5E+3.5'"), as does an underscore.
        for statements in ["COMPUTE A = 1.5E+3A.", "COMPUTE A = 1.5E3-A.", "COMPUTE A = 1.5E+3.5.", "COMPUTE A = 1.5E3_X."] {
            assert!(complains(&program(data, statements), dialect), "{dialect}: {statements}");
        }
    }
}

/// T0316: an arithmetic operator, a relation character and an opening quote are no separators, so
/// they cannot end a numeric literal: `1*2`, `1=A` and `1'A'` are one character-string each, and
/// a word, a number, an operator or a relation character right after a closing quote is no
/// separator either (`'AB'TO`).
/// - [MF] Separators HRLHLHCLANU904 (an opening quote has a space or a left parenthesis before it; a
///   closing quote a space, a comma, a semicolon, a period, a right parenthesis or a pseudo-text
///   delimiter after it), Character-strings HRLHLHCLANU905, Numeric Literals HRLHLHCLANU014F002;
///   Arithmetic Operators HRLHLPDF603S001 and Relational Operators HRLHLHPDF60A (a space before and
///   after them); ISO 1989:1985 4.2.1, p. IV-4.
/// - T0321, the other vendors: [ACU] ACUCOBOL-GT 8.1.3 Reference Manual 2.1.4 (p. 2-8, 2-9) and
///   Arithmetic Expressions (p. 6-6); [RM] RM/COBOL 12 Language Reference Manual, Separators (p. 6,
///   7) and Arithmetic Operators (p. 205); [Fujitsu] NetCOBOL V11.1 Language Reference 1.2.1 (p. 2,
///   3) and rule 4 of arithmetic expressions (p. 242); [ILE] ILE COBOL Language Reference 7.3, p. 40
///   and p. 228; [Tandem] NonStop COBOL Manual 862332-003, p. 58 and p. 274.
/// - [GnuCOBOL] cobc 3.2 takes every case below (measured 2026-12-23 with `-std=default`, `mf`,
///   `ibm`, `cobol85` and `acu`), so `GC` takes them and strict mode of the others reports them.
/// - [Hitachi] COBOL2002 "supports the main functions of ISO/IEC 1989:2002" (言語 拡張仕様編 3021-3-605-60, はじめに), so ISO 2002 8.3.2 and 8.7 decide for it; its 標準仕様編 is not published online (T0321, docs/evidence/README.md).
#[test]
fn an_operator_or_a_quote_is_no_separator() {
    let data = "01 A PIC S9(4)V9.\n01 B PIC X(4).\n01 C PIC 9.";
    let unmarked = ["GC"];
    let cases = [
        // Right after a numeric literal.
        "COMPUTE A = 1*2.",
        "COMPUTE A = 1/2.",
        "COMPUTE A = 1**2.",
        "COMPUTE A = 1+C.",
        "COMPUTE A = 1.5*2.",
        "COMPUTE A = 1.5+C.",
        "COMPUTE A = -1*2.",
        "IF 1=C CONTINUE END-IF.",
        "IF 1<C CONTINUE END-IF.",
        "IF 1>C CONTINUE END-IF.",
        "IF 1>=C CONTINUE END-IF.",
        "IF 1<=C CONTINUE END-IF.",
        "IF 1.5=C CONTINUE END-IF.",
        "DISPLAY 1'A'.",
        "DISPLAY 1\"A\".",
        "DISPLAY 1.5'A'.",
        // Right after a closing quote.
        "MOVE 'AB'TO B.",
        "DISPLAY 'A'1.",
        "DISPLAY 'A'+1.",
        "IF 'A'=B CONTINUE END-IF.",
        "IF 'A'<B CONTINUE END-IF.",
        "IF B>'A'AND B<'C'CONTINUE END-IF.",
    ];
    for statements in cases {
        let source = program(data, statements);
        for dialect in unmarked {
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
        for dialect in DIALECTS.iter().map(|d| d.name).filter(|d| !unmarked.contains(d)) {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    // With the separators, every dialect takes them.
    for statements in [
        "COMPUTE A = 1 * 2 + C / 2.",
        "IF 1 = C OR 1.5 < A CONTINUE END-IF.",
        "DISPLAY 1 'A'.",
        "MOVE 'AB' TO B.",
        "DISPLAY 'A', 'B'; 'C'.",
        "IF B = ('A') CONTINUE END-IF.",
        "MOVE 'AB' TO B (1:2).",
    ] {
        for dialect in DIALECTS.iter().map(|d| d.name) {
            let source = program(data, statements);
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
    }
    // After the exponent of a floating-point literal ([MF] HRLHLHCLANU014F002); cobc 3.2 takes
    // COMPUTE A = 1.5E3*2 and DISPLAY 1.5E3'A'.
    for statements in ["COMPUTE A = 1.5E3*2.", "DISPLAY 1.5E3'A'."] {
        let source = program(data, statements);
        assert!(!complains(&source, "GC"), "GC: {statements}");
        for dialect in ["MF", "IBM", "FUJITSU"] {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
}

/// T0316, from the review of T0307: with DECIMAL-POINT IS COMMA the decimal point of a
/// floating-point literal is a comma, and a comma and digits after its exponent go on with it, as a
/// period and digits do after `1.5E+3` (HRLHLHCLANU014F002, HRLHLHCLANU904/905). cobc 3.2 reports
/// `1,5E+3,5` as an "invalid floating-point literal", and takes `1,5E+3` and `1,5E+3.5` (measured
/// 2026-12-23); for the others the period of `1,5E+3.5` is no separator, as no space follows it.
#[test]
fn a_floating_point_literal_with_a_decimal_comma_ends_at_a_separator() {
    let source = |statements: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
             SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A COMP-2.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\n"
        )
    };
    for dialect in ["MF", "IBM", "FUJITSU", "GC"] {
        assert!(!complains(&source("COMPUTE A = 1,5E+3."), dialect), "{dialect}: 1,5E+3");
        assert!(complains(&source("COMPUTE A = 1,5E+3,5."), dialect), "{dialect}: 1,5E+3,5");
        assert!(complains(&source("MOVE 1,5E+3,5 TO A."), dialect), "{dialect}: MOVE 1,5E+3,5");
    }
    assert!(!complains(&source("COMPUTE A = 1,5E+3.5."), "GC"));
    for dialect in ["MF", "IBM", "FUJITSU"] {
        assert!(complains(&source("COMPUTE A = 1,5E+3.5."), dialect), "{dialect}: 1,5E+3.5");
    }
}

/// A program with DECIMAL-POINT IS COMMA, or none, and then the statements given, in free format.
fn decimal_comma_program(clause: bool, statements: &str) -> String {
    let clause = if clause { "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n" } else { "" };
    format!(
        "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n{clause}\
         DATA DIVISION. WORKING-STORAGE SECTION.\n01 A PIC S9(4)V99.\n01 T.\n 05 E PIC 9 OCCURS 9.\n\
         PROCEDURE DIVISION.\nMAIN.\n{statements}\n"
    )
}

/// The numeric literals of the procedure divisions of a parse, as text.
fn numeric_literals(r: &ParseResults) -> Vec<String> {
    fn walk(tree: &Rc<Tree>, found: &mut Vec<String>, procedure: bool) {
        if procedure && matches!(tree.name(), Some("integerLiteral" | "decimal" | "floatingPoint")) {
            found.push(tree.tokens().iter().map(|t| t.text().to_string()).collect());
            return;
        }
        let procedure = procedure || tree.name() == Some("procedureDivision");
        tree.children().iter().for_each(|c| walk(c, found, procedure));
    }
    let mut found = Vec::new();
    walk(r.tree.as_ref().unwrap(), &mut found, false);
    found
}

/// T0341: DECIMAL-POINT IS COMMA exchanges the functions of comma and period in numeric literals, so
/// the parser reads the clause of each program before it parses (cobaltite_grammars::decimal_comma).
/// - [MF] Special-Names paragraph, HRLHLHPDF205 (Enterprise Developer 2.1 to 11.0); ISO/IEC
///   1989:2002 12.2.6, general rule 14 (p. 205); [IBM] Enterprise COBOL 6.4 Language Reference,
///   DECIMAL-POINT IS COMMA clause (p. 131). A literal may start with its decimal point (ISO/IEC
///   1989:2002 8.3.1.2.2.1, rule 3, p. 76).
/// - [GnuCOBOL] cobc 3.2 (measured 2026-12-23, `-std=default`, `mf`, `ibm`): with the clause it takes
///   `ADD 1,5 TO A` (1,50), `ADD ,5` (0,50), `ADD -,5`, `ADD +,5`, `ADD 1 ,5` (1,50), `ADD 1, 5` (6,00),
///   `ADD 1,5E+0`, and adds 1,5 and ,3 in `ADD 1,5,3` (1,80); it refuses `ADD 1.5`, `ADD 1,5.3` and
///   `ADD 1.5E+0`. Without it, `ADD 1,2` adds 1 and 2 (3.00), `ADD ,5` adds 5, `ADD 1.5,3` adds 4.50,
///   and `ADD 1,5E+0` is refused.
/// - A comma and digits right after a literal with a decimal comma go on with it (HRLHLHCLANU904/905),
///   so `1,5,3` is no literal; only `GC` takes it.
#[test]
fn the_decimal_point_is_the_one_of_the_program() {
    let comma = |statements: &str| decimal_comma_program(true, statements);
    let period = |statements: &str| decimal_comma_program(false, statements);
    for dialect in ["MF", "IBM", "FUJITSU", "ISO", "GC"] {
        for statements in ["ADD 1,5 TO A.", "ADD ,5 TO A.", "ADD -,5 TO A.", "ADD +,5 TO A.", "ADD 1 ,5 TO A.", "ADD 1, 5 TO A.", "COMPUTE A = 1,5 * 2."] {
            assert!(!complains(&comma(statements), dialect), "{dialect}: {statements}");
        }
        for statements in ["ADD 1.5 TO A.", "ADD 1,5.3 TO A.", "COMPUTE A = 1.5 * 2.", "MOVE .5 TO A."] {
            assert!(complains(&comma(statements), dialect), "{dialect}: {statements}");
        }
        for statements in ["ADD 1.5 TO A.", "MOVE .5 TO A.", "ADD 1, 2 TO A.", "ADD 1 ,2 TO A."] {
            assert!(!complains(&period(statements), dialect), "{dialect}: {statements}");
        }
        assert!(complains(&period("COMPUTE A = 1,5 * 2."), dialect), "{dialect}: COMPUTE A = 1,5 * 2");
    }
    for dialect in ["MF", "IBM", "FUJITSU", "GC"] {
        assert!(!complains(&comma("COMPUTE A = 1,5E+0."), dialect), "{dialect}: 1,5E+0");
        assert!(complains(&comma("COMPUTE A = 1.5E+0."), dialect), "{dialect}: 1.5E+0");
        assert!(!complains(&period("COMPUTE A = 1.5E+0."), dialect), "{dialect}: 1.5E+0");
        assert!(complains(&period("COMPUTE A = 1,5E+0."), dialect), "{dialect}: 1,5E+0");
    }
    // What the literals are.
    let literals = |source: String| numeric_literals(&parse(&source, "GC"));
    assert_eq!(literals(comma("ADD 1,5 TO A.")), ["1,5"]);
    assert_eq!(literals(comma("ADD ,5 TO A.")), [",5"]);
    assert_eq!(literals(comma("ADD -,5 TO A.")), ["-,5"]);
    assert_eq!(literals(comma("ADD 1 ,5 TO A.")), ["1", ",5"]);
    assert_eq!(literals(comma("ADD 1, 5 TO A.")), ["1", "5"]);
    assert_eq!(literals(comma("ADD 1,5,3 TO A.")), ["1,5", ",3"]);
    assert_eq!(literals(period("ADD 1,2 TO A.")), ["1", "2"]);
    assert_eq!(literals(period("ADD ,5 TO A.")), ["5"]);
    assert_eq!(literals(period("ADD 1.5,3 TO A.")), ["1.5", "3"]);
    assert!(!complains(&comma("ADD 1,5,3 TO A."), "GC"));
    for dialect in ["MF", "IBM", "FUJITSU", "ISO"] {
        assert!(complains(&comma("ADD 1,5,3 TO A."), dialect), "{dialect}: 1,5,3");
    }
    // [MF] With NODPC-IN-SUBSCRIPT, the default, the clause is off in subscripts (HRCDRHCDIRCG of
    // Visual COBOL 11.0), so E(1,2) has two; cobaltite_ir refuses it with DPC-IN-SUBSCRIPT.
    assert_eq!(literals(comma("MOVE 1 TO E(1,2).")), ["1", "1", "2"]);
}

/// T0341: without DECIMAL-POINT IS COMMA, a comma right between two digits is no separator, as a
/// comma is one only with a space after it ([MF] Separators HRLHLHCLANU904; ISO/IEC 1989:2002 8.3.2,
/// p. 83; [IBM] Enterprise COBOL 6.4 Language Reference, Separators, p. 49), so `ADD 1,2 TO A` and
/// `ADD 1.5,3 TO A` are refused, with or without strict mode.
/// - [GnuCOBOL] cobc 3.2 adds 1 and 2, and 1.5 and 3 (measured 2026-12-23): `GC` takes them.
/// - [MF] In subscripts it separates them: DPC-IN-SUBSCRIPT (HRCDRHCDIRCG of Visual COBOL 11.0) makes
///   it a decimal point only with DECIMAL-POINT IS COMMA, so `E(1,2)` has two subscripts otherwise.
///   Without a dialect it is the same.
#[test]
fn a_comma_between_digits_is_no_separator() {
    let period = |statements: &str| decimal_comma_program(false, statements);
    for dialect in ["MF", "IBM", "FUJITSU", "ISO", "HITACHI"] {
        for statements in ["ADD 1,2 TO A.", "ADD 1.5,3 TO A."] {
            assert!(complains(&period(statements), dialect), "{dialect}: {statements}");
        }
    }
    for dialect in ["IBM", "FUJITSU", "ISO", "HITACHI"] {
        assert!(complains(&period("MOVE 1 TO E(1,2)."), dialect), "{dialect}: E(1,2)");
    }
    for statements in ["ADD 1,2 TO A.", "ADD 1.5,3 TO A.", "MOVE 1 TO E(1,2)."] {
        assert!(!complains(&period(statements), "GC"), "GC: {statements}");
    }
    assert!(!complains(&period("MOVE 1 TO E(1,2)."), "MF"));
    // Not only in strict mode: the parse of a dialect refuses it as well.
    let parsed = |dialect: Option<&str>, statements: &str| {
        let dialect = dialect.map(|d| Dialect::from_name(d).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, dialect, ..Default::default() };
        CobolParser::new(config).unwrap().parse_string(&period(statements))
    };
    for dialect in [Some("MF"), Some("IBM"), None] {
        assert!(numeric_literals(&parsed(dialect, "ADD 1,2 TO A.")).is_empty(), "{dialect:?}");
    }
    assert_eq!(numeric_literals(&parsed(Some("GC"), "ADD 1,2 TO A.")), ["1", "2"]);
    assert_eq!(numeric_literals(&parsed(Some("MF"), "MOVE 1 TO E(1,2).")), ["1", "1", "2"]);
    assert_eq!(numeric_literals(&parsed(None, "MOVE 1 TO E(1,2).")), ["1", "1", "2"]);
}

/// T0341: the clause applies to the programs contained in its own, and not to the next one after
/// its end marker ([MF] HRLHLHPDF205: "All clauses specified in the Special-Names paragraph for a
/// source element also apply to source elements contained within that source element"; ISO/IEC
/// 1989:2002 12.2.3, general rule 1, p. 191, and 10.2, p. 171). cobc 3.2 adds 1,50 with `ADD 1,5
/// TO A` in a contained program, and 6.00 in the next one after `END PROGRAM` (measured 2026-12-23).
#[test]
fn the_decimal_point_of_a_contained_program() {
    let source = |end_first: bool, statements: &str| {
        let (inner_end, outer_end) = if end_first { ("END PROGRAM P.\n", "") } else { ("", "END PROGRAM P.\n") };
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
             SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 B PIC 9V9 VALUE 1,5.\n\
             PROCEDURE DIVISION.\nMAIN.\nCALL 'Q'.\n{inner_end}\
             IDENTIFICATION DIVISION. PROGRAM-ID. Q.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 A PIC S9(4)V99.\n\
             PROCEDURE DIVISION.\nMAIN.\n{statements}\nEND PROGRAM Q.\n{outer_end}"
        )
    };
    for dialect in ["MF", "IBM", "ISO"] {
        // Contained.
        assert!(!complains(&source(false, "ADD 1,5 TO A."), dialect), "{dialect}");
        assert!(complains(&source(false, "ADD 1.5 TO A."), dialect), "{dialect}");
        // The next one.
        assert!(!complains(&source(true, "ADD 1.5 TO A."), dialect), "{dialect}");
        assert!(complains(&source(true, "COMPUTE A = 1,5 * 2."), dialect), "{dialect}");
    }
    let literals = |source: String| numeric_literals(&parse(&source, "GC"));
    assert_eq!(literals(source(false, "ADD 1,5 TO A.")), ["1,5"]);
    assert_eq!(literals(source(true, "ADD 1,5 TO A.")), ["1", "5"]);
}

/// T0341: a parse again after a change uses what it kept only where the tokens have the same
/// decimal point as before (Kept::moved_to), so moving an END PROGRAM, which moves the next program
/// into one with DECIMAL-POINT IS COMMA or out of it, reads `1,5` as a fresh parse does.
#[test]
fn a_parse_again_has_the_decimal_point_of_each_program() {
    use cobaltite_parser::KeptParse;
    let program = |end_first: bool| {
        let (inner_end, outer_end) = if end_first { ("END PROGRAM P.\n", "") } else { ("", "END PROGRAM P.\n") };
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
             SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nPROCEDURE DIVISION.\nMAIN.\nCALL 'Q'.\n{inner_end}\
             IDENTIFICATION DIVISION. PROGRAM-ID. Q.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 A PIC S9(4)V99.\n\
             PROCEDURE DIVISION.\nMAIN.\nADD 1,5 TO A.\nADD 2,5 TO A.\nEND PROGRAM Q.\n{outer_end}"
        )
    };
    let strict = Some(Dialect::from_name("GC").unwrap());
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, strict, dialect: strict, ..Default::default() }).unwrap();
    let mut kept = KeptParse::default();
    for end_first in [true, false, true, false] {
        let text = program(end_first);
        let again = parser.parse_again(None, &text, &mut kept);
        let fresh = parser.parse_string(&text);
        assert_eq!(numeric_literals(&again), numeric_literals(&fresh), "{end_first}");
        let expected: &[&str] = if end_first { &["1", "5", "2", "5"] } else { &["1,5", "2,5"] };
        assert_eq!(numeric_literals(&again), expected, "{end_first}");
    }
}

/// T0341, a limit: a copybook parsed by itself does not tell whether the program which copies it has
/// DECIMAL-POINT IS COMMA (HRLHLHPDF205), so its decimal point is not known and either is taken, as
/// before: `1,5` and `1.5` are each one decimal there. Documented in Note 23.
#[test]
fn the_decimal_point_of_a_copybook_by_itself_is_not_known() {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_text(Some(std::path::Path::new("PARA.CPY")), "ADD 1,5 TO A.\nADD 1.5 TO A.\n");
    assert!(r.valid, "{:?}", r.errors);
    fn walk(tree: &Rc<Tree>, found: &mut Vec<String>) {
        if matches!(tree.name(), Some("integerLiteral" | "decimal" | "floatingPoint")) {
            found.push(tree.tokens().iter().map(|t| t.text().to_string()).collect());
            return;
        }
        tree.children().iter().for_each(|c| walk(c, found));
    }
    let mut found = Vec::new();
    walk(r.tree.as_ref().unwrap(), &mut found);
    assert_eq!(found, ["1,5", "1.5"]);
}

/// T0341: the clause in a copybook counts where the copybook is expanded. Where it is not (no
/// preprocessing), the decimal point of the program is not known, and either is taken, as before: a
/// limit, documented in Note 23.
#[test]
fn the_decimal_point_from_a_copybook() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let source = |statements: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n\
             \x20      CONFIGURATION SECTION.\n       COPY DPC.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n       01 A PIC S9(4)V99.\n       PROCEDURE DIVISION.\n\
             \x20          {statements}\n"
        )
    };
    let parse = |preprocessing: bool, statements: &str| {
        let strict = Some(Dialect::from_name("IBM").unwrap());
        let config = ParserConfig { preprocessing, copybook_paths: vec![folder.clone()], strict, dialect: strict, ..Default::default() };
        CobolParser::new(config).unwrap().parse_string(&source(statements))
    };
    let r = parse(true, "ADD 1,5 TO A.");
    assert!(r.valid && r.errors.is_empty() && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    assert_eq!(r.preprocessing_problems, Vec::<String>::new());
    assert_eq!(numeric_literals(&r), ["1,5"]);
    assert!(!parse(true, "ADD 1.5 TO A.").valid);
    for statements in ["ADD 1,5 TO A.", "ADD 1.5 TO A."] {
        let r = parse(false, statements);
        assert!(r.valid, "{statements}: {:?}", r.errors);
        assert_eq!(numeric_literals(&r), [&statements[4..7]]);
    }
}

/// T0462: the period is the decimal point of the literals of COPY and REPLACE statements and of
/// compiler directives, with DECIMAL-POINT IS COMMA as well: the clause "is not processed until after
/// the text manipulation stage of the compilation process and therefore does not impact literals
/// specified in compiler directives, COPY statements, or REPLACE statements" (ISO/IEC 1989:2002
/// 12.2.6, the note to general rule 14, p. 205). So `COPY ... REPLACING 1.5 BY 2` is taken there and
/// `1,5` is reported, whether the preprocessor parses the statement or the parser, where the COPY is
/// not expanded, and the statements after them keep the comma. [MF] Translating a compilation group
/// with COPY statements is logically the same as processing all of them first and then the
/// compilation group which results (HRLHLHCOMP02, general rules, Enterprise Developer 11.0).
/// - The period which ends the statement has a space after it and is not in pseudo-text; RM/COBOL
///   ends it with END-COPY (RM/COBOL Language Reference Manual, p. 44).
/// - The directives of the standard take their numbers with a period (`cdfNumber`); a numeric
///   literal of `$IF` of Micro Focus is zero or a positive integer (HRLHLHCOMP0N, syntax rule 2).
/// - [GnuCOBOL] cobc 3.2 takes the literals of COPY ... REPLACING as text, with either point:
///   `REPLACING V BY 1,5`, `BY 1.5`, `BY ,5` and `REPLACING 1,5 BY 2,5`, with the clause and without
///   it (measured 2026-12-25).
#[test]
fn the_decimal_point_of_copy_and_directives_is_the_period() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let fixed = |statements: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n\
             \x20      CONFIGURATION SECTION.\n       SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n\
             \x20      DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC S9(4)V99.\n\
             \x20      PROCEDURE DIVISION.\n           {statements}\n           ADD 1,5 TO A.\n"
        )
    };
    // Expanded: the preprocessor parses the COPY statement by itself.
    let expanded = |statements: &str, dialect: &str| {
        let strict = Some(Dialect::from_name(dialect).unwrap());
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![folder.clone()], strict, dialect: strict, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&fixed(statements));
        assert_eq!(r.preprocessing_problems, Vec::<String>::new(), "{statements}");
        assert_eq!(numeric_literals(&r).last().map(String::as_str), Some("1,5"), "{statements}");
        r.valid && r.errors.is_empty() && r.warnings.is_empty()
    };
    // Not expanded: the parser reads it, in a program with the clause.
    let kept = |statements: &str| decimal_comma_program(true, &format!("{statements}\nADD 1,5 TO A."));
    for dialect in ["MF", "IBM", "FUJITSU", "ISO", "GC"] {
        for statements in ["COPY NOOP REPLACING 1.5 BY 2.", "COPY NOOP REPLACING ==X. Y== BY ==Z== 1.5 BY 2."] {
            assert!(expanded(statements, dialect), "{dialect}: {statements}");
            assert!(!complains(&kept(statements), dialect), "{dialect}: {statements}");
        }
        let comma = "COPY NOOP REPLACING 1,5 BY 2.";
        assert_eq!(expanded(comma, dialect), dialect == "GC", "{dialect}: {comma}");
        assert_eq!(complains(&kept(comma), dialect), dialect != "GC", "{dialect}: {comma}");
    }
    assert_eq!(numeric_literals(&parse(&kept("COPY NOOP REPLACING 1.5 BY 2."), "IBM")), ["1.5", "2", "1,5"]);
    assert_eq!(numeric_literals(&parse(&kept("COPY NOOP REPLACING 1,5 BY 2."), "GC")), ["1,5", "2", "1,5"]);
    assert!(!complains(&kept("COPY NOOP REPLACING 1.5 BY 2 END-COPY"), "RM"));
    assert!(complains(&kept("COPY NOOP REPLACING 1,5 BY 2 END-COPY"), "RM"));
    // The directives of the standard take a period (cdfNumber of Directives.kg).
    for dialect in ["MF", "ISO"] {
        assert!(!complains(&kept(">>DEFINE CV1 AS 1.5"), dialect), "{dialect}");
    }
}

/// T0321: a sign with digits right after it is no binary operator, as a binary operator has a space
/// after it; `+2` in `C +2` is a literal, and two operands are no expression.
/// - [MF] Arithmetic Operators HRLHLPDF603S001; ISO/IEC 1989:2002 8.7.1 (p. 120); [IBM] Enterprise
///   COBOL 6.4 Language Reference, chapter 27, Arithmetic operators (p. 267); [ACU] ACUCOBOL-GT 8.1.3
///   Reference Manual, Arithmetic Expressions (p. 6-6); [RM] RM/COBOL 12 Language Reference Manual,
///   Arithmetic Operators (p. 205); [Fujitsu] NetCOBOL V11.1 Language Reference, rule 4 of arithmetic
///   expressions (p. 242); [ILE] ILE COBOL Language Reference 7.3, p. 228; [Tandem] NonStop COBOL
///   Manual 862332-003, p. 274.
/// - [GnuCOBOL] cobc 3.2 reads a sign and digits as a literal anywhere: it refuses `COMPUTE A = 1+2`,
///   `1 +2`, `C+2`, `C +2`, `(C)+2`, `C+.5`, `1.5+2` and `MOVE B(C+1:2) TO B`, and takes `1+ 2`,
///   `C+C`, `C + +2`, `C - -2` and `ADD 1+2 TO A` (3) (measured 2026-12-23 with `-std=default`, `mf`,
///   `ibm`, `cobol85` and `acu`).
/// - [Hitachi] reported, by ISO/IEC 1989:2002 (see the test above).
#[test]
fn a_sign_with_digits_after_it_is_no_operator() {
    let data = "01 A PIC S9(4)V9.\n01 B PIC X(4).\n01 C PIC 9.";
    // A space before the sign, none after it.
    for statements in ["COMPUTE A = 1 +2.", "COMPUTE A = C +2.", "COMPUTE A = C -2.", "COMPUTE A = (C) +2.", "COMPUTE A = C +.5.", "MOVE B (C +1:2) TO B."] {
        let source = program(data, statements);
        for dialect in DIALECTS.iter().map(|d| d.name) {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    // No space before it either: GnuCOBOL, which takes an operator right after a literal, refuses these.
    for statements in ["COMPUTE A = 1+2.", "COMPUTE A = C+2.", "COMPUTE A = 1.5+2.", "COMPUTE A = (C)+2.", "COMPUTE A = C+.5.", "MOVE B (C+1:2) TO B."] {
        assert!(complains(&program(data, statements), "GC"), "GC: {statements}");
    }
    // With a space after the operator, or a unary sign after it, every dialect takes them.
    for statements in ["COMPUTE A = C + 2.", "COMPUTE A = C - 2.", "COMPUTE A = C + +2.", "COMPUTE A = C - -2.", "COMPUTE A = C * -2.", "MOVE B (C + 1:2) TO B."] {
        for dialect in DIALECTS.iter().map(|d| d.name) {
            let source = program(data, statements);
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
    }
    for statements in ["COMPUTE A = 1+ 2.", "COMPUTE A = C+C."] {
        let source = program(data, statements);
        assert!(!complains(&source, "GC"), "GC: {statements} {:?}", parse(&source, "GC").warnings);
    }
    // In a list of operands +2 is the next one: ADD 1 +2 TO A adds 1 and +2 in every dialect, and
    // GnuCOBOL also takes ADD 1+2 TO A (3).
    for dialect in DIALECTS.iter().map(|d| d.name) {
        assert!(!complains(&program(data, "ADD 1 +2 TO A."), dialect), "{dialect}: ADD 1 +2");
    }
    assert!(!complains(&program(data, "ADD 1+2 TO A."), "GC"));
}

/// T0321: a closing quote right before an opening quote is no separator either ('A'"B"), and a
/// continued literal still is one: the quote which starts its continuation line is skipped text.
/// Each operator after a closing quote (from the review of T0316), and literals with a prefix.
/// - [MF] Separators HRLHLHCLANU904 (the closing delimiter has a space, a comma, a semicolon, a
///   period, a right parenthesis or a closing pseudo-text delimiter after it); the other vendors as
///   in `an_operator_or_a_quote_is_no_separator`.
/// - [GnuCOBOL] cobc 3.2 takes `DISPLAY 'A'"B"` (AB) and refuses `MOVE 'A'"B" TO B` ("unexpected
///   Literal, expecting TO"), so these are two literals for it; it takes `COMPUTE A = H'0A'*2`,
///   `H'0A'/2`, `H'0A'**2`, `H'0A'-C`, `IF H'0A'>C`, `MOVE X'41'TO B` and `DISPLAY N'A'1` (measured
///   2026-12-23 with `-std=default`, `mf`, `ibm`, `cobol85` and `acu`).
/// - A pseudo-text delimiter after a closing quote: pseudo-text is never parsed as literals, so
///   `REPLACE =='A'== BY =='B'==` is taken in each dialect.
#[test]
fn a_closing_quote_ends_at_a_separator() {
    let data = "01 A PIC S9(4)V9.\n01 B PIC X(4).\n01 C PIC 9.";
    let unmarked = ["GC"];
    let others = || DIALECTS.iter().map(|d| d.name).filter(|d| !unmarked.contains(d));
    for statements in ["DISPLAY 'A'\"B\".", "DISPLAY \"A\"'B'.", "IF 'A'>B CONTINUE END-IF."] {
        let source = program(data, statements);
        for dialect in unmarked {
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
        for dialect in others() {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    // A minus sign after a closing quote. cobc 3.2 reads it there as a concatenation operator, which
    // the grammar does not have: it takes DISPLAY 'A'-'B' (AB) and refuses DISPLAY 'A'-1 ("only
    // literals with the same category can be concatenated"); see Note 23.
    for statements in ["DISPLAY 'A'-1.", "MOVE 'A'-'B' TO B."] {
        for dialect in others() {
            assert!(complains(&program(data, statements), dialect), "{dialect}: {statements}");
        }
    }
    // Two literals, not one, so MOVE refuses them in every dialect.
    for dialect in DIALECTS.iter().map(|d| d.name) {
        assert!(complains(&program(data, "MOVE 'A'\"B\" TO B."), dialect), "{dialect}: MOVE 'A'\"B\"");
    }
    // A quote twice within a literal is one quote, and a space ends a literal.
    for statements in ["MOVE 'A''B' TO B.", "DISPLAY 'A' \"B\".", "REPLACE =='A'== BY =='B'==.\nDISPLAY 'A'."] {
        for dialect in DIALECTS.iter().map(|d| d.name) {
            let source = program(data, statements);
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
    }
    // Continued literals: their parts are one literal, as MOVE takes one sending item. The quote
    // which starts the continuation line is skipped text, which `spaced` lets through.
    // - Fixed format, a literal open at the end of its line (ISO 1989:1985 IV 7.2.2,
    //   p. IV-42).
    // - Fixed format, the closing quote in column 72: the continuation line starts with two
    //   quotes ([IBM] Enterprise COBOL 6.4 Language Reference, Continuation lines, p. 58).
    // - Free format, the floating continuation indicator 'ABC '- (ISO/IEC FCD 1989:2001 6.1.2 and 6.2.4, pp. 23 to 25).
    let head = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
                \x20      WORKING-STORAGE SECTION.\n       01 B PIC X(80).\n       PROCEDURE DIVISION.\n       MAIN.\n";
    let column_72 = format!("           MOVE '{}'\n      -    ''EFGH' TO B.\n", "A".repeat(54));
    assert_eq!(column_72.lines().next().unwrap().len(), 72);
    let forms = [
        (SourceFormat::FIXED, "           MOVE 'ABCDEFGHIJ\n      -    'EFGH' TO B.\n".to_string(), DIALECTS.iter().map(|d| d.name).collect::<Vec<_>>()),
        (SourceFormat::FIXED, column_72, DIALECTS.iter().map(|d| d.name).collect()),
        (SourceFormat::FREE, "MOVE 'ABC '-\n    'DEF' TO B.\n".to_string(), vec!["ISO", "GC"]),
    ];
    for (format, statements, dialects) in forms {
        let source = format!("{head}{statements}");
        for dialect in dialects {
            let strict = Some(Dialect::from_name(dialect).unwrap());
            let config = ParserConfig { format, strict, ..Default::default() };
            let r = CobolParser::new(config).unwrap().parse_string(&source);
            assert!(r.valid && r.errors.is_empty() && r.warnings.is_empty(), "{dialect}: {statements} {:?} {:?}", r.errors, r.warnings);
            assert!(!r.tree.as_ref().is_none_or(skipped_statement), "{dialect}: {statements}");
        }
    }
    // After a numeric literal with quotes: Micro Focus has H'...' (HRLHLHCLANU014F002).
    for (packed, spaced) in [
        ("COMPUTE A = H'0A'*2.", "COMPUTE A = H'0A' * 2."),
        ("COMPUTE A = H'0A'/2.", "COMPUTE A = H'0A' / 2."),
        ("COMPUTE A = H'0A'**2.", "COMPUTE A = H'0A' ** 2."),
        ("COMPUTE A = H'0A'-C.", "COMPUTE A = H'0A' - C."),
        ("IF H'0A'>C CONTINUE END-IF.", "IF H'0A' > C CONTINUE END-IF."),
        ("MOVE X'41'TO B.", "MOVE X'41' TO B."),
        ("MOVE N'A'TO B.", "MOVE N'A' TO B."),
    ] {
        assert!(!complains(&program(data, packed), "GC"), "GC: {packed}");
        assert!(complains(&program(data, packed), "MF"), "MF: {packed}");
        assert!(!complains(&program(data, spaced), "MF"), "MF: {spaced}");
    }
}

/// T0321: the concatenation operator has a space before and after it.
/// - [MF] "&", which must be immediately preceded and followed by the separator space (Language
///   Reference of COBOL for UNIX as reprinted for MPE/iX 5.0, issue of April 1994, page 6); the page
///   of Concatenation Expressions (HRLHLHCLANU014F006) says nothing of spaces, and Separators
///   (HRLHLHCLANU904) has no & among what may follow a closing delimiter or come before an opening one.
/// - ISO/IEC 1989:2002 8.7.3 (p. 120); [Fujitsu] NetCOBOL V11.1 Language Reference 1.2.1 (p. 3);
///   [RM] RM/COBOL 12 Language Reference Manual: & is no separator (p. 6, 7), Concatenation
///   Expressions (p. 27).
/// - [GnuCOBOL] cobc 3.2 takes `MOVE 'A'&'B' TO B`, `DISPLAY 'A' &'B'` and `DISPLAY 'A'& 'B'`
///   (measured 2026-12-23); [Hitachi] reported, by ISO/IEC 1989:2002 (see `an_operator_or_a_quote_is_no_separator`).
#[test]
fn a_concatenation_operator_has_spaces_around_it() {
    let data = "01 B PIC X(4).";
    for statements in ["MOVE 'A'&'B' TO B.", "MOVE 'A' &'B' TO B.", "MOVE 'A'& 'B' TO B."] {
        let source = program(data, statements);
        for dialect in ["GC"] {
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
        for dialect in ["MF", "FUJITSU", "RM", "HITACHI", "ISO"] {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    let spaced = program(data, "MOVE 'A' & 'B' TO B.");
    for dialect in ["MF", "FUJITSU", "RM", "ISO", "GC", "HITACHI"] {
        assert!(!complains(&spaced, dialect), "{dialect}: 'A' & 'B' {:?}", parse(&spaced, dialect).warnings);
    }
}

/// How many nodes of a tree have the name.
fn nodes_named(tree: &Rc<Tree>, name: &str) -> usize {
    usize::from(tree.name() == Some(name)) + tree.children().iter().map(|c| nodes_named(c, name)).sum::<usize>()
}

/// T0462: [GnuCOBOL] a minus sign right after the closing quote of a literal without a prefix, or
/// with N, concatenates, as `&` does: cobc 3.2 displays `AB` for `DISPLAY 'A'-'B'`,
/// `"A"-'B'` and `'A'-X'42'`, `ABC` for `'A'-'B'-'C'`, `'A'-'B'&'C'` and `'A'&'B'-'C'`, and `A"` for
/// `'A'-QUOTE`; it refuses `'A' -'B'`, `'A' - 'B'`, `X'41'-'B'` and `Z'A'-'B'` (measured 2026-12-25).
/// No other dialect has it: a closing quote has a separator after it ([MF] Separators HRLHLHCLANU904;
/// ISO/IEC 1989:2002 8.3.2, p. 83), and the minus sign is none.
/// T0480, measured with cobc 3.2 on 2026-12-25:
/// - It displays `AB` for `'A'- 'B'`, `'A'-  'B'`, `'A'- X'42'`, `NC'A'-N'B'`, `'A'- *> c` with `'B'`
///   on the next line, `DISPLAY'A'-'B'` and `VALUE'A'-'B'`, and `ABCD` for `'AB'-'C'- 'D'`. The minus
///   sign with more after it on its line is no floating literal continuation indicator, which ends its
///   line and has no inline comment after it (ISO/IEC FCD 1989:2001 6.2.4, p. 25, and 6.1.2.1, syntax
///   rule 2b, p. 23; `string` of cobaltite_core::sources::separation). A word right before the quote,
///   as VALUE, is no prefix.
/// - It refuses `NX'41'-N'B'` and `X'41'- 'B'`, and `ALL'A'-'B'` and `ALL 'A' & 'B'` ("unexpected
///   &"), which strict mode of `GC` reports (figurativeConstant of Cobol.kg).
#[test]
fn a_minus_sign_after_a_closing_quote_concatenates_for_gnucobol() {
    let data = "01 B PIC X(4).";
    let taken = [
        ("DISPLAY 'A'-'B'.", 1),
        ("DISPLAY \"A\"-'B'.", 1),
        ("DISPLAY 'A'-X'42'.", 1),
        ("DISPLAY 'A'-'B'-'C'.", 2),
        ("DISPLAY 'A'-'B'&'C'.", 2),
        ("DISPLAY 'A'&'B'-'C'.", 2),
        ("DISPLAY 'A'-QUOTE.", 1),
        ("DISPLAY N'A'-N'B'.", 1),
        ("MOVE 'A'-'B' TO B.", 1),
        ("DISPLAY 'A'- 'B'.", 1),
        ("DISPLAY 'A'-  'B'.", 1),
        ("DISPLAY 'A'- X'42'.", 1),
        ("DISPLAY 'AB'-'C'- 'D'.", 2),
        ("MOVE 'A'- 'B' TO B.", 1),
        ("DISPLAY NC'A'-N'B'.", 1),
        ("DISPLAY 'A'- *> c\n'B'.", 1),
        ("DISPLAY'A'-'B'.", 1),
    ];
    for (statements, joined) in taken {
        let source = program(data, statements);
        let r = parse(&source, "GC");
        assert!(!complains(&source, "GC"), "{statements}: {:?} {:?}", r.errors, r.warnings);
        assert_eq!(nodes_named(r.tree.as_ref().unwrap(), "concatenatedLiteral"), joined, "{statements}");
        for dialect in ["MF", "IBM", "FUJITSU", "ISO", "HITACHI"] {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    let value = program("01 V PIC X(3) VALUE'A'-'B'.", "DISPLAY V.");
    assert!(!complains(&value, "GC"), "{:?}", parse(&value, "GC").warnings);
    assert_eq!(nodes_named(parse(&value, "GC").tree.as_ref().unwrap(), "concatenatedLiteral"), 1);
    let refused = [
        "DISPLAY 'A' -'B'.",
        "DISPLAY 'A' - 'B'.",
        "DISPLAY X'41'-'B'.",
        "DISPLAY Z'A'-'B'.",
        "DISPLAY NX'41'-N'B'.",
        "DISPLAY X'41'- 'B'.",
        "MOVE ALL'A'-'B' TO B.",
        "MOVE ALL 'A' & 'B' TO B.",
    ];
    for statements in refused {
        assert!(complains(&program(data, statements), "GC"), "{statements}");
    }
    // A floating literal continuation indicator still ends its line.
    let floating = program(data, "MOVE 'AB'-  \n'CD' TO B.");
    for dialect in ["GC", "ISO"] {
        assert!(!complains(&floating, dialect), "{dialect}: {:?}", parse(&floating, dialect).warnings);
        assert_eq!(nodes_named(parse(&floating, dialect).tree.as_ref().unwrap(), "concatenatedLiteral"), 0, "{dialect}");
    }
}

/// T0462: a binary arithmetic operator has a space before and after it, whatever comes before or
/// after it, and so has the operator of a relative subscript:
/// - "They are represented by specific characters that shall be preceded by a space and followed by
///   a space except that no space is required between a left parenthesis and a unary operator or
///   between a unary operator and a left parenthesis" (ISO/IEC 1989:2002 8.7.1, p. 120); [MF]
///   Arithmetic Operators HRLHLPDF603S001 (Enterprise Developer 11.0); [IBM] Enterprise COBOL 6.4
///   Language Reference, Arithmetic operators (p. 267) and Relative subscripting: "The operators +
///   and - must be preceded and followed by a space" (p. 74); [ACU] p. 6-6; [RM] p. 205; [Fujitsu]
///   p. 242; [ILE] p. 228; [Tandem] p. 274 (see `a_sign_with_digits_after_it_is_no_operator`).
/// - [GnuCOBOL] cobc 3.2 takes `C*2`, `C/2`, `C**2`, `C*C`, `C+C`, `C +C`, `C *C`, `C* 2`, `C+ 2`,
///   `C -C`, `(C)*2` and `(C)+C`, and `E(C+ 1)` as a relative subscript (measured 2026-12-25). It
///   takes `C- 2`, `C-  C`, `(C- 2) * 3`, `A1- 2`, `C-(C)`, `C-(C)-C` and `E(C- 1)` as well, and refuses `DISPLAY C- 2`
///   (measured 2026-12-25; T0480): a word does not end with a hyphen (ISO/IEC FCD 1989:2001
///   8.3.1.1, p. 68), so the hyphen before a space is the operator (`word` of
///   cobaltite_core::sources::separation and `matches_word` of cobaltite-grammars).
/// - T0480, from the review of T0462: `E(C+1)`, unspaced on both sides, is reported in the other
///   dialects, where it is a relative subscript (p. 74 above).
/// - [Hitachi] reported, by ISO/IEC 1989:2002 (see `an_operator_or_a_quote_is_no_separator`).
#[test]
fn an_arithmetic_operator_has_a_space_before_and_after_it() {
    let data = "01 A PIC S9(4)V9.\n01 C PIC 9.\n01 A1 PIC 9.\n01 T.\n 05 E PIC 9 OCCURS 9.";
    let unspaced = [
        "COMPUTE A = C+C.",
        "COMPUTE A = C+ 2.",
        "COMPUTE A = C +C.",
        "COMPUTE A = C*2.",
        "COMPUTE A = C* 2.",
        "COMPUTE A = C *C.",
        "COMPUTE A = C*C.",
        "COMPUTE A = C/2.",
        "COMPUTE A = C**2.",
        "COMPUTE A = (C)*2.",
        "COMPUTE A = (C)+C.",
        "COMPUTE A = C -C.",
        "MOVE 1 TO E(C+ 1).",
        "COMPUTE A = C- 2.",
        "COMPUTE A = C-  C.",
        "COMPUTE A = (C- 2) * 3.",
        "COMPUTE A = A1- 2.",
        "COMPUTE A = C-(C).",
        "COMPUTE A = C-(C)-C.",
        "COMPUTE A = C-\n2.",
        "COMPUTE A = A1-\n2.",
        "MOVE 1 TO E(C- 1).",
        "MOVE 1 TO E(C+1).",
    ];
    for statements in unspaced {
        let source = program(data, statements);
        assert!(!complains(&source, "GC"), "GC: {statements} {:?}", parse(&source, "GC").warnings);
        for dialect in DIALECTS.iter().map(|d| d.name).filter(|d| *d != "GC") {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    let spaced = ["COMPUTE A = C + C.", "COMPUTE A = C * 2.", "COMPUTE A = C ** 2.", "COMPUTE A = (C) * 2.", "COMPUTE A = C * -2.", "COMPUTE A = (-C) * 2."];
    for statements in spaced {
        let source = program(data, statements);
        for dialect in DIALECTS.iter().map(|d| d.name) {
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
    }
    for dialect in ["MF", "IBM", "GC"] {
        let source = program(data, "MOVE 1 TO E(C + 1).");
        assert!(!complains(&source, dialect), "{dialect}: E(C + 1) {:?}", parse(&source, dialect).warnings);
    }
    // cobc 3.2 refuses DISPLAY C- 2 (syntax error at the minus sign), as the parser does.
    for dialect in DIALECTS.iter().map(|d| d.name) {
        assert!(complains(&program(data, "DISPLAY C- 2."), dialect), "{dialect}: DISPLAY C- 2");
    }
}

/// T0480: a word continued on the next line in fixed form, broken after a hyphen, is one word, though
/// the separation of tokens leaves the hyphen at the end of the line as a separator (ISO/IEC FCD
/// 1989:2001 6.2.4: a fixed continuation indicator continues a word, p. 25; 8.3.1.1, p. 68); where no
/// continuation line follows, the hyphen is the operator, as cobc 3.2 subtracts in `COMPUTE A = C-`
/// with `2` on the next line (measured 2026-12-25).
#[test]
fn a_word_continued_after_a_hyphen_is_one_word() {
    let head = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
                \x20      WORKING-STORAGE SECTION.\n       01 CONT-INUED PIC 9.\n       01 C PIC 9.\n\
                \x20      01 A PIC 9(4).\n       PROCEDURE DIVISION.\n       MAIN.\n";
    let fixed = |statements: &str, dialect: &str| {
        let strict = Some(Dialect::from_name(dialect).unwrap());
        let config = ParserConfig { format: SourceFormat::FIXED, strict, ..Default::default() };
        CobolParser::new(config).unwrap().parse_string(&format!("{head}{statements}"))
    };
    for dialect in ["MF", "IBM", "GC"] {
        let r = fixed("           MOVE 1 TO CONT-\n      -    INUED.\n", dialect);
        assert!(r.valid && r.errors.is_empty() && r.warnings.is_empty(), "{dialect}: {:?} {:?}", r.errors, r.warnings);
        assert!(!r.tree.as_ref().is_none_or(skipped_statement), "{dialect}");
    }
    let r = fixed("           COMPUTE A = C-\n               2.\n", "GC");
    assert!(r.valid && r.errors.is_empty() && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
}

/// T0480: a relational operator of characters has a space before and after it, whatever is next to
/// it, so strict mode reports `C=1`, `C= 1`, `C =1`, `C>1`, `C>=1`, `C NOT=1` and `(C)=1` in every
/// dialect but `GC`:
/// - "A space shall precede and follow each reserved word of the relational operator" (ISO/IEC FCD
///   1989:2001 8.7.5, p. 120), where `>`, `<`, `=`, `>=` and `<=` are special-character words, which
///   are required reserved words (8.3.1.1.3.1, p. 75); [MF] Relational Operators HRLHLHPDF60A (a space before and
///   after them); [IBM] Enterprise COBOL 6.4 Language Reference, Relation conditions: "Each relational
///   operator must be preceded and followed by a space" (p. 273); for the others a relation character
///   is no separator (the pages at `an_operator_or_a_quote_is_no_separator`), so `C=1` is one
///   character-string.
/// - A left parenthesis may come right before it, as in `A (= 'X' OR > 'Y')` (HRLHLHPDF60Q; ISO 8.3.2,
///   rule 9: a space after a separator is optional), see `micro_focus_has_these_with_the_words_of_ibm`.
/// - [GnuCOBOL] cobc 3.2 takes `C=5`, `C>4`, `C= 5`, `C<>4`, `C>=5` and `C NOT=4` (measured
///   2026-12-25).
/// - [Hitachi] reported, by ISO/IEC 1989:2002 (see `an_operator_or_a_quote_is_no_separator`).
#[test]
fn a_relational_operator_has_a_space_before_and_after_it() {
    let data = "01 C PIC 9.";
    let unspaced = [
        "IF C=1 CONTINUE END-IF.",
        "IF C= 1 CONTINUE END-IF.",
        "IF C =1 CONTINUE END-IF.",
        "IF C>1 CONTINUE END-IF.",
        "IF C<1 CONTINUE END-IF.",
        "IF C>=1 CONTINUE END-IF.",
        "IF C<=1 CONTINUE END-IF.",
        "IF C NOT=1 CONTINUE END-IF.",
        "IF (C)=1 CONTINUE END-IF.",
        "PERFORM UNTIL C>1\nADD 1 TO C\nEND-PERFORM.",
    ];
    for statements in unspaced {
        let source = program(data, statements);
        assert!(!complains(&source, "GC"), "GC: {statements} {:?}", parse(&source, "GC").warnings);
        for dialect in DIALECTS.iter().map(|d| d.name).filter(|d| *d != "GC") {
            assert!(complains(&source, dialect), "{dialect}: {statements}");
        }
    }
    for statements in ["IF C = 1 OR C > 2 OR C < 3 CONTINUE END-IF.", "IF C NOT = 1 CONTINUE END-IF.", "IF (C) = 1 CONTINUE END-IF."] {
        let source = program(data, statements);
        for dialect in DIALECTS.iter().map(|d| d.name) {
            assert!(!complains(&source, dialect), "{dialect}: {statements} {:?}", parse(&source, dialect).warnings);
        }
    }
    for dialect in ["MF", "IBM", "GC"] {
        let source = program(data, "IF C >= 1 AND C <= 2 CONTINUE END-IF.");
        assert!(!complains(&source, dialect), "{dialect}: {:?}", parse(&source, dialect).warnings);
    }
}

/// T0462: [GnuCOBOL] a sign with digits right after it starts a literal, also right after a name, so
/// `E(C+1)` has the two subscripts `C` and `+1`: cobc 3.2 reports "'E' requires one subscript" for a
/// table of one dimension, and takes `E2(C+1)` of one of two as `E2(C, 1)`, but `E(C+ 1)` and `E(C +
/// 1)` as relative subscripts (measured 2026-12-25). The dialect decides it, as the command line and
/// the backend parse (`ParserConfig::dialect`); the others have a relative subscript there, which
/// strict mode reports for the operator without spaces (test above).
#[test]
fn a_sign_with_digits_after_a_name_is_a_subscript_for_gnucobol() {
    let data = "01 C PIC 9.\n01 T.\n 05 R OCCURS 3.\n  10 E2 PIC 9 OCCURS 3.";
    let tree = |statements: &str, dialect: &str| {
        let strict = Some(Dialect::from_name(dialect).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, dialect: strict, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&program(data, statements));
        assert!(r.valid, "{dialect}: {statements} {:?}", r.errors);
        r.tree.unwrap()
    };
    let gc = tree("MOVE 1 TO E2(C+1).", "GC");
    assert_eq!((nodes_named(&gc, "subscript"), nodes_named(&gc, "relativeSubscript")), (2, 0));
    let gc = tree("MOVE 1 TO E2(C-1 C+ 1).", "GC");
    assert_eq!((nodes_named(&gc, "subscript"), nodes_named(&gc, "relativeSubscript")), (2, 1));
    let mf = tree("MOVE 1 TO E2(C+1).", "MF");
    assert_eq!((nodes_named(&mf, "subscript"), nodes_named(&mf, "relativeSubscript")), (1, 1));
}

/// `COLUMNS 1` of ISO 2002 in a report: Micro Focus does not reserve COLUMNS (HRLHLHARES01U005)
/// and has only COLUMN NUMBER (HRLHLHRWRI0S), but a word which an integer follows after a level
/// number is no name, so the clause is parsed and strict mode reports it. As a name, which it is
/// for the dialect (`ParserConfig::dialect`, as the command line and the backend parse), it is no
/// clause; strict mode alone, without the dialect, does not know the names of the dialect.
#[test]
fn columns_in_a_report_of_micro_focus() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
                  SELECT F ASSIGN TO 'F'.\nDATA DIVISION. FILE SECTION.\nFD F REPORT R.\nWORKING-STORAGE SECTION.\n\
                  01 A PIC X.\nREPORT SECTION.\nRD R.\n01 D TYPE DETAIL LINE PLUS 1.\n\
                  05 COLUMNS 1 PIC X SOURCE A.\nPROCEDURE DIVISION.\nMAIN.\nGENERATE D.\n";
    let as_the_dialect = |source: &str| objections_as_the_dialect(source, "MF");
    for objections in [objections(source, "MF"), as_the_dialect(source)] {
        assert_eq!(objections, ["COLUMNS"]);
    }
    assert_eq!(objections(&source.replace("COLUMNS", "COLUMN"), "MF"), [""; 0]);
    for name in ["COLUMNS", "COLS"] {
        let source = source.replace("05 COLUMNS 1 PIC X", &format!("05 {name} COLUMN 1 PIC X"));
        assert_eq!(as_the_dialect(&source), [""; 0], "{name}");
        assert_eq!(as_the_dialect(&source.replace("COLUMN 1 PIC X", "PIC X COLUMN 1")), [""; 0], "{name}");
    }
}

/// Checked with cobc 3.2, see the example compare_cobc of cobaltite-semantics.
#[test]
fn usages_and_types() {
    let but = |d: &[&str]| DIALECTS.iter().map(|x| x.name).filter(|x| !d.contains(x)).collect::<Vec<_>>();
    assert_eq!(who("01 A PIC U(5) USAGE UTF-8.", "CONTINUE."), but(&["IBM", "MF", "GC"]));
    assert_eq!(who("01 A FLOAT-DECIMAL-16.", "CONTINUE."), ["IBM", "ILE", "MF", "ACU", "RM", "FUJITSU", "TANDEM"]);
    assert_eq!(who("01 A USAGE FLOAT-BINARY-128.", "CONTINUE."), ["IBM", "ILE", "MF", "GC", "ACU", "RM", "FUJITSU", "TANDEM"]);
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

/// Which editions of the standard object to the statement.
fn editions(data: &str, statement: &str) -> Vec<String> {
    versions("ISO", data, statement)
}

/// Which versions of the dialect object to it.
fn versions(dialect: &str, data: &str, statement: &str) -> Vec<String> {
    let source = program(data, statement);
    let all = Dialect::from_name(dialect).unwrap().all_versions().map(|d| d.full_name());
    all.filter(|d| !objections(&source, d).is_empty()).map(|d| d.split_once(":").unwrap().1.to_string()).collect()
}

#[test]
fn editions_of_the_standard() {
    let d = "01 A PIC X(5).";
    // Came with a later one. From the lists of changes in the drafts, and what
    // IBM's manual calls extensions to the standard of 1985.
    let before_2002 = ["1985"];
    for s in [
        "GOBACK.",
        "EXIT PERFORM.",
        "MOVE FUNCTION ABS(1) TO A.",
        "MOVE X'41' TO A.",
        "MOVE N'a' TO A.",
        "CALL 'X' USING BY VALUE A.",
        "CALL 'X' RETURNING A.",
        "INITIALIZE A WITH FILLER.",
        "ACCEPT A FROM DATE YYYYMMDD.",
        "ALLOCATE A.",
        "STOP RUN WITH ERROR STATUS 1.",
        "SET P TO NULL.",
        "UNLOCK F.",
    ] {
        assert_eq!(editions(d, s), before_2002, "{s}");
    }
    let before_2014 = ["1985", "2002"];
    for s in [
        "IF A <> 'X' CONTINUE END-IF.",
        "COMPUTE N ROUNDED MODE IS TRUNCATION = 1 / 3.",
        "ADD 1 TO N ROUNDED MODE TOWARD-GREATER.",
        "MOVE FUNCTION TRIM(A) TO A.",
    ] {
        assert_eq!(editions(d, s), before_2014, "{s}");
    }
    let before_2023 = ["1985", "2002", "2014"];
    for s in ["DELETE FILE F.", "PERFORM UNTIL EXIT CONTINUE END-PERFORM.", "CONTINUE AFTER 5 SECONDS."] {
        assert_eq!(editions(d, s), before_2023, "{s}");
    }
    assert_eq!(editions("01 A BINARY-LONG.", "CONTINUE."), before_2002);
    assert_eq!(editions("01 A FLOAT-DECIMAL-16.", "CONTINUE."), before_2014);
    // Removed.
    for s in ["ALTER P1 TO PROCEED TO P2.", "STOP 'x'.", "GO TO."] {
        assert_eq!(editions(d, s), ["2002", "2014", "2023"], "{s}");
    }
    assert_eq!(editions(d, "ENABLE INPUT C KEY A."), ["2014", "2023"]);
    // A table of variable size needs its lower limit.
    assert_eq!(editions("01 N PIC 9. 01 T. 02 A PIC X OCCURS 5 DEPENDING ON N.", "CONTINUE.").len(), 4);
    assert!(editions("01 N PIC 9. 01 T. 02 A PIC X OCCURS 1 TO 5 DEPENDING ON N.", "CONTINUE.").is_empty());
    assert_eq!(editions("01 N PIC 9. 01 T. 02 A PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N.", "CONTINUE.").len(), 4);
    // In all of them, and in none.
    for s in ["COMPUTE N ROUNDED = FUNCTION LOG10(3).", "CALL 'X' USING BY CONTENT A.", "GO TO P1 P2 DEPENDING ON N."] {
        assert_eq!(editions(d, s), Vec::<String>::new(), "{s}");
    }
    for s in ["STOP RUN RETURNING 4.", "ACCEPT A FROM COMMAND-LINE.", "DISPLAY ERASE.", "SET P TO ENTRY 'X'."] {
        assert_eq!(editions(d, s).len(), 4, "{s}");
    }
}

/// From the migration guide of Enterprise COBOL 6.4, the levels of Micro Focus's
/// reserved words and its release notes, and those of NetCOBOL.
#[test]
fn versions_of_compilers() {
    // Those of Micro Focus by their levels, which its products are.
    let before = |dialect: &str, v: &str| -> Vec<String> {
        let all = Dialect::from_name(dialect).unwrap();
        if dialect == "MF" {
            let level: u32 = v.parse().unwrap();
            let all = all.all_versions().filter(|d| d.micro_focus_level().unwrap() < level);
            return all.map(|d| d.version.unwrap().to_string()).collect();
        }
        all.versions.iter().take_while(|x| **x != v).map(|x| x.to_string()).collect()
    };
    let d = "01 A PIC X. 01 N PIC 9(4). 01 P POINTER.";
    for (statement, since) in [
        ("SORT T ON ASCENDING KEY K.", "5.2"),
        ("PERFORM 2 TIMES EXIT PERFORM END-PERFORM.", "5.2"),
        ("ALLOCATE 10 CHARACTERS RETURNING P. FREE P.", "6.1"),
        ("JSON GENERATE A FROM N.", "6.1"),
        ("JSON PARSE A INTO N.", "6.2"),
        ("DISPLAY FUNCTION ULENGTH(A).", "5.1"),
        ("DISPLAY FUNCTION UUID4.", "6.1"),
        ("DISPLAY FUNCTION TRIM(A).", "6.2"),
        ("DISPLAY FUNCTION HEX-OF(A).", "6.2"),
        ("DISPLAY FUNCTION FORMATTED-DATE('YYYYMMDD' N).", "6.3"),
        ("COMPUTE N = FUNCTION SECONDS-PAST-MIDNIGHT.", "6.3"),
        ("PERFORM UNTIL EXIT CONTINUE END-PERFORM.", "6.4"),
    ] {
        assert_eq!(versions("IBM", d, statement), before("IBM", since), "{statement}");
    }
    assert_eq!(versions("IBM", "01 P USAGE POINTER-32.", "CONTINUE."), before("IBM", "6.3"));
    assert_eq!(versions("MF", "01 O OBJECT REFERENCE.", "INVOKE O 'm'."), before("MF", "11"));
    assert_eq!(versions("MF", "01 N BINARY-LONG.", "CONTINUE."), before("MF", "12"));
    assert_eq!(versions("MF", d, "ALLOCATE 10 CHARACTERS RETURNING P. FREE P."), before("MF", "19"));
    assert_eq!(versions("MF", d, "JSON GENERATE A FROM N."), before("MF", "19"));
    assert_eq!(versions("MF", d, "JSON PARSE A INTO N."), before("MF", "20"));
    assert_eq!(versions("MF", "01 P USAGE POINTER-32.", "CONTINUE."), before("MF", "22"));
    assert_eq!(versions("FUJITSU", "01 N PIC 9(4) COMP-6.", "CONTINUE."), before("FUJITSU", "12"));
    let says = |d: &str, data: &str, s: &str| parse(&program(data, s), d).warnings[0].text.clone();
    assert_eq!(
        says("IBM:6.1", d, "JSON PARSE A INTO N."),
        "JSON: IBM Enterprise COBOL for z/OS 6.1 does not have this json parse statement, which came with 6.2."
    );
}

#[test]
fn names_of_editions() {
    assert_eq!(Dialect::from_name("iso").unwrap().full_name(), "ISO:2023");
    assert_eq!(Dialect::from_name("iso:1985").unwrap().full_title(), "ISO standard COBOL 1985");
    assert_eq!(Dialect::from_name("GC").unwrap().full_name(), "GC");
    assert_eq!(Dialect::from_name("mf:level-12").unwrap().full_title(), "Micro Focus Net Express 5.1 (MFLEVEL 12)");
    assert_eq!(Dialect::from_name("mf:level-12").unwrap().full_name(), "MF:NE-5.1");
    assert_eq!(Dialect::from_name("MF:LEVEL-5").unwrap().full_title(), "Micro Focus MFLEVEL 5");
    assert_eq!(Dialect::from_name("MF").unwrap().full_name(), "MF:VC-12.0");
    assert_eq!(Dialect::from_name("IBM").unwrap().full_name(), "IBM:6.4");
    assert!(Dialect::from_name("ISO:1999").is_none() && Dialect::from_name("GC:3.2").is_none());
    let says = |d: &str, s: &str| parse(&program("01 A PIC X.", s), d).warnings[0].text.clone();
    assert_eq!(
        says("ISO:1985", "GOBACK."),
        "GOBACK: ISO standard COBOL 1985 does not have this goback statement, which came with 2002."
    );
    assert_eq!(
        says("ISO", "ALTER P1 TO P2."),
        "ALTER: ISO standard COBOL 2023 does not have this alter statement, which 2002 removed."
    );
    // Others are not concerned.
    assert!(objections(&program("01 A PIC X.", "GOBACK."), "GC").is_empty());
}

/// What strict mode says for Micro Focus of the program with these parts, in free format.
fn micro_focus(environment: &str, data: &str, statements: &str) -> Vec<String> {
    let source = format!(
        "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n{environment}\n\
         DATA DIVISION. {data}\nPROCEDURE DIVISION.\nMAIN.\n{statements}\n"
    );
    objections(&source, "MF")
}

/// KEY after INVALID and NOT INVALID: underlined in WRITE in all versions (lrpdfc34 of Net Express
/// 3.1, lrpdfc33 and lrpdfc34 of Server Express 4.0 SP2 and Enterprise Developer 3.0 to 5.0,
/// HRLHLHPDFC33IMG and HRLHLHPDFC34IMG of 6.0 to 11.0), in REWRITE from 5.0 on, level 20
/// (HRLHLHPDFC03IMG; not in lrpdfc03 of Object COBOL 4.1, Server Express 4.0 SP2 and Enterprise
/// Developer 3.0 and 4.0), and never in DELETE, READ and START (HRLHLHPDF818IMG, HRLHLHPDFB09IMG,
/// HRLHLHPDFC17IMG, and lrpdf818 and lrpdfc17 of 3.0).
#[test]
fn micro_focus_key_after_invalid() {
    let mf = Dialect::from_name("MF").unwrap();
    let all: Vec<String> = mf.all_versions().map(|d| d.version.unwrap().to_string()).collect();
    let from_20: Vec<String> =
        mf.all_versions().filter(|d| d.micro_focus_level().unwrap() >= 20).map(|d| d.version.unwrap().to_string()).collect();
    assert!(!from_20.is_empty() && from_20.len() < all.len());
    let d = "01 R PIC X.";
    let none: Vec<String> = Vec::new();
    for (statement, objecting) in [
        ("WRITE R INVALID KEY CONTINUE NOT INVALID KEY CONTINUE END-WRITE.", &none),
        ("WRITE R INVALID CONTINUE.", &all),
        ("WRITE R NOT INVALID CONTINUE.", &all),
        ("REWRITE R INVALID KEY CONTINUE NOT INVALID KEY CONTINUE END-REWRITE.", &none),
        ("REWRITE R INVALID CONTINUE.", &from_20),
        ("REWRITE R NOT INVALID CONTINUE.", &from_20),
        ("DELETE F INVALID CONTINUE NOT INVALID CONTINUE END-DELETE.", &none),
        ("READ F INVALID CONTINUE NOT INVALID CONTINUE END-READ.", &none),
        ("START F INVALID CONTINUE NOT INVALID CONTINUE END-START.", &none),
    ] {
        assert_eq!(&versions("MF", d, statement), objecting, "{statement}");
        let latest = if objecting.is_empty() { [""; 0].to_vec() } else { vec!["INVALID"] };
        assert_eq!(objections(&program(d, statement), "MF"), latest, "{statement}");
    }
    // Only Micro Focus draws it so; the standard of 1985 has KEY optional everywhere.
    assert_eq!(who(d, "WRITE R INVALID CONTINUE."), ["MF"]);
}

/// STRING: a group without DELIMITED from the product 2.3: the JVM COBOL reference draws DELIMITED
/// optional from 2.3 (GUID-F9CE37EA, named by the page GUID-0BD5F787 of ED23, kept in reference/;
/// that of 2.2 Update 1 and 2, level 18 as 2.3, draws it in every group), and HRLHLHPDFC07 of 5.0 on boxes the last group without it ANS85 ISO2002 MF (GUID-BEC9A678),
/// while lrpdfc21 of 2.1 to 4.0 draws DELIMITED in every group: a level does not tell managed from
/// native code (strict-mode note 4). SORT of a table: IN and ORDER after
/// DUPLICATES each optional (HRLHLHPDFC16IMG; HRLHLHDSNI01U962 the same). SET ... UP BY: LENGTH OF
/// without parentheses (HRLHLHPDFC11IMG, lrpdfc11). UNLOCK: RECORD or RECORDS may be left out from 5.0
/// on (HRLHLHPDFC26IMG), required in lrpdfc26 of 3.0 and 4.0. UNSTRING: OR between delimiters may
/// be left out, boxed OSVS MF, from 5.0 on (GUID-A38A015F), required in lrpdfc27 of 3.0 and 4.0.
#[test]
fn micro_focus_statements_by_level_and_drawing() {
    let mf = Dialect::from_name("MF").unwrap();
    let before_20: Vec<String> =
        mf.all_versions().filter(|d| d.micro_focus_level().unwrap() < 20).map(|d| d.version.unwrap().to_string()).collect();
    assert!(!before_20.is_empty());
    // Before the product 2.3: the levels before 18 and 2.2 Update 2, the one product of level 18 before it.
    let before_2_3: Vec<String> = mf
        .all_versions()
        .filter(|d| d.micro_focus_level().unwrap() < 18 || d.version == Some("VC-2.2-U2"))
        .map(|d| d.version.unwrap().to_string())
        .collect();
    assert!(before_2_3.contains(&"VC-2.2-U2".to_string()) && before_2_3.len() < before_20.len());
    let none: Vec<String> = Vec::new();
    let d = "01 A PIC X. 01 B PIC X(9).";
    for (statement, objecting) in [
        ("STRING A DELIMITED SIZE INTO B.", &none),
        ("STRING A INTO B.", &before_2_3),
        ("STRING A DELIMITED SIZE A INTO B.", &before_2_3),
        ("UNLOCK F RECORD.", &none),
        ("UNLOCK F RECORDS.", &none),
        ("UNLOCK F.", &before_20),
        ("UNSTRING A DELIMITED \",\" OR \";\" INTO B.", &none),
        ("UNSTRING A DELIMITED \",\" \";\" INTO B.", &before_20),
    ] {
        assert_eq!(&versions("MF", d, statement), objecting, "{statement}");
    }
    let t = "01 T. 05 E OCCURS 3 ASCENDING KEY IS K. 10 K PIC 9.";
    for statement in ["SORT E DUPLICATES.", "SORT E DUPLICATES IN.", "SORT E DUPLICATES ORDER.", "SORT E WITH DUPLICATES IN ORDER."] {
        assert_eq!(versions("MF", t, statement), none, "{statement}");
    }
    // SET ... UP BY: LENGTH OF without parentheses. HRLHLHPDFC11IMG of 4.0 to 11.0 draws them, but
    // neither the rule of the same page nor lrpdfc11 of 3.0, Net Express 3.1 and Object COBOL 4.1.
    // With them it is refused, which the known lines of HRLHLHPDFC11IMG in the diagram specs pin.
    let p = "01 P POINTER. 01 A PIC X.";
    assert_eq!(versions("MF", p, "SET P UP BY LENGTH OF A."), none);
}

/// REWRITE of a collection FROM a literal from level 16, as its KEY literal: the JVM COBOL reference of
/// 2.3 on draws `REWRITE collection FROM { literal | identifier } KEY ...` (GUID-7FC564F6); that of 2.1
/// to 2.2 Update 2 draws FROM an identifier alone, but the example of its page GUID-54161CCB has
/// `rewrite stringList from "ITEM REWRITE" key 0` from 2.1 on, and the message COBCH1644 of 2.2 to 2.2
/// Update 2 (GUID-CE0C473B, kept in reference/) names `rewrite stringlist from "New item" key 2` the
/// correct form (T0531). REWRITE of a record keeps no literal at level 19 (lrpdfc02, lrpdfc03 of 3.0
/// and 4.0; micro_focus_what_5_0_added): its missing KEY tells it apart. FLAG"OSVS", "DOSVS" and "VSC2"
/// report the literal as they report that of a record: OS/VS, DOS/VS COBOL and VS COBOL II have neither.
#[test]
fn micro_focus_rewrite_collection_from_a_literal_guid_7fc564f6() {
    let source = |statement: &str| format!("CLASS-ID C1.\nMETHOD-ID M1.\nPROCEDURE DIVISION.\n{statement}\nEND METHOD.\nEND CLASS C1.\n");
    let literal = source("REWRITE COL1 FROM \"LIT1\" KEY \"K1\".");
    // GUID-54161CCB (2.1 on) and GUID-CE0C473B (2.2, 2.2 Update 1 and 2).
    for level in ["MF:LEVEL-16", "MF:VC-2.1", "MF:VC-2.2", "MF:LEVEL-17", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:LEVEL-18", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:LEVEL-19", "MF:LEVEL-20", "MF"] {
        assert_eq!(objections(&literal, level), [""; 0], "{level}");
    }
    // Before level 16 there is no KEY of a collection (Cumulative Changes 12.0, p. 101).
    assert_ne!(objections(&literal, "MF:LEVEL-15"), [""; 0]);
    let identifier = source("REWRITE COL1 FROM ID1 KEY \"K1\".");
    for level in ["MF:LEVEL-16", "MF:LEVEL-17", "MF:VC-2.2-U2", "MF:LEVEL-19"] {
        assert_eq!(objections(&identifier, level), [""; 0], "{level}");
    }
    // Under FLAG the literal is reported, at every level, on top of what the program reports with an
    // identifier (in a program, as FLAG reports CLASS-ID first).
    let d = "01 COL1 PIC X. 01 ID1 PIC X.";
    for flag in ["OSVS", "DOSVS", "VSC2"] {
        let set = format!("$SET FLAG\"{flag}\" FLAGAS\"S\"
");
        for level in ["MF:VC-2.2", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-20", "MF"] {
            let with_literal = objections(&format!("{set}{}", program(d, "REWRITE COL1 FROM \"LIT1\" KEY \"K1\".")), level);
            let mut with_identifier = objections(&format!("{set}{}", program(d, "REWRITE COL1 FROM ID1 KEY \"K1\".")), level);
            with_identifier.push("\"LIT1\"".into());
            assert_eq!(with_literal, with_identifier, "{flag} {level}");
        }
    }
}

/// A working-storage entry with neither the header of the data division nor that of its section,
/// at levels 20 and 21: the general format of the data division of 5.0 to 7.0 (GUID-CDE1F36E) boxes
/// both brackets MF; lrcpro03 of 3.0 and 4.0 and HRLHLHPDF330IMG of 8.0 on do not box the second.
/// Only after the identification or the environment division: with no header at all before them,
/// the entries do not begin a program (else any wrong entry would).
#[test]
fn micro_focus_entries_without_data_division_and_section_headers_guid_cde1f36e() {
    let identification = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\n";
    let environment = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n";
    for before in [identification.to_string(), format!("{identification}{environment}"), environment.to_string()] {
        let source = format!("{before}01 A PIC X.\n77 B PIC X.\nPROCEDURE DIVISION.\nDISPLAY A B.\n");
        let xml = parse(&source, "MF:LEVEL-20").to_xml(false);
        assert!(xml.contains("<workingStorageSection>") && xml.contains("<dataDivision>"), "{xml}");
        for level in ["MF:LEVEL-20", "MF:LEVEL-21"] {
            assert_eq!(objections(&source, level), [""; 0], "{level} {before}");
        }
        for level in ["MF:LEVEL-19", "MF:LEVEL-22", "MF"] {
            assert_ne!(objections(&source, level), [""; 0], "{level} {before}");
        }
    }
    let alone = "01 A PIC X.\n77 B PIC X.\nPROCEDURE DIVISION.\nDISPLAY A B.\n";
    let xml = parse(alone, "MF:LEVEL-20").to_xml(false);
    assert!(!xml.contains("<workingStorageSection>"), "{xml}");
    // A word which begins 78 is no level 78: `78TH VALUE 1.` and `78-80 MAIN STREET.` begin no entry
    // (ISO 1989:1985 4.2.1; HRLHLHCLANU904, HRLHLHCLANU905), so the program is refused at its
    // identification division, not taken for data without its headers (design/program-structure.md; STR-413).
    for text in ["78TH VALUE 1.", "78-80 MAIN STREET."] {
        let source = format!("{identification}{text}\nPROCEDURE DIVISION.\nDISPLAY \"RAN\".\nSTOP RUN.\n");
        for level in ["MF:LEVEL-20", "MF:LEVEL-21"] {
            let r = parse(&source, level);
            assert!(!r.valid, "{level} {text}: {:?}", r.errors);
            assert!(r.errors[0].text.contains("Last successful match: programIdParagraph < programDefinition"), "{level} {text}: {}", r.errors[0].text);
        }
    }
}

/// A call prototype with its entries without the header of the data division or of a section, and its
/// ENTRY without the header of the procedure division: `sample.cpy` of the example of call prototypes
/// (HRLHLHEXAM02 of 3.0 to 11.0, HRLHLHEXAM01 of the Japanese 2.1 to 2.3 Update 2, lhexam02 of Server Express 4.0 SP2 and 5.1 WrapPack 2, and the Language
/// Reference - Additional Topics of COBOL 3.2, 1994), here with names of its own.
#[test]
fn micro_focus_call_prototype_without_headers_hrlhlhexam02() {
    let prototype = "PROGRAM-ID. \"c_types\" IS EXTERNAL.\n77 UCHAR PIC X IS TYPEDEF.\n77 INT PIC S9(9) COMP-5 IS TYPEDEF.\n\
                     01 PAIR IS TYPEDEF.\n02 N1 USAGE INT.\n02 N2 USAGE INT.\n\
                     ENTRY \"c_function\" USING BY VALUE INT BY REFERENCE UCHAR DELIMITED BY REFERENCE PAIR RETURNING INT.\n\
                     END PROGRAM \"c_types\".\n";
    let source = format!("{prototype}{}", program("01 P1 USAGE PAIR.\n01 R1 USAGE INT.", "CALL \"c_function\" USING 1 \"TEXT\" P1 RETURNING R1."));
    for level in ["MF:COBOL-3.2", "MF:SX-4.0-SP2", "MF:LEVEL-16", "MF:LEVEL-19", "MF"] {
        assert_eq!(objections(&source, level), [""; 0], "{level}");
    }
    let r = parse(&source, "MF");
    assert!(!skipped_statement(r.tree.as_ref().unwrap()), "{}", r.to_xml(false));
    let xml = r.to_xml(false);
    let prototype = &xml[xml.find("<callPrototypeDefinition>").unwrap()..xml.find("</callPrototypeDefinition>").unwrap()];
    assert_eq!(prototype.matches("<recordDescriptionEntry>").count(), 5, "{prototype}");
    assert!(prototype.contains("<procedureDivision>") && prototype.contains("<entryStatement>"), "{prototype}");
}

/// Data of a method without the header of its section is its LOCAL-STORAGE: a method declares local
/// storage and linkage (opmeth of Server Express 4.0 SP2); the method "add" of opclap of the same version
/// has its entry right after METHOD-ID; in managed COBOL it is the local-data-item of method-specification
/// (GUID-2D5E9319, page GUID-09EFFEEC, whose example of 2.1 has it). The run is in the test
/// micro_focus_method_data_without_section_header_opmeth of cobaltite-interp.
#[test]
fn micro_focus_method_data_without_section_header_opmeth() {
    let source = "CLASS-ID. C1 INHERITS FROM B1.\nCLASS-CONTROL.\n    B1 IS CLASS \"base\".\nOBJECT.\n\
                  METHOD-ID. \"add\".\n01 E1 OBJECT REFERENCE.\nLINKAGE SECTION.\n01 L1 OBJECT REFERENCE.\n\
                  PROCEDURE DIVISION USING BY VALUE L1.\nSET E1 TO L1.\nEND METHOD \"add\".\nEND OBJECT.\nEND CLASS C1.\n";
    for level in ["MF:SX-4.0-SP2", "MF:LEVEL-16", "MF:LEVEL-19", "MF"] {
        assert_eq!(objections(source, level), [""; 0], "{level}");
    }
    let xml = parse(source, "MF").to_xml(false);
    // The section begins with the entry, and ends before LINKAGE SECTION.
    let local = &xml[xml.find("<localStorageSection>").unwrap() + "<localStorageSection>".len()..];
    assert!(local.trim_start().starts_with("<recordDescriptionEntry>"), "{xml}");
    assert!(local.find("</localStorageSection>").unwrap() < local.find("<linkageSection>").unwrap(), "{xml}");
    assert!(!xml.contains("<workingStorageSection>"), "{xml}");
}

/// EXIT ITERATOR at level 16: format 7 of EXIT is in the English HRLHLHPDF907 of 2.1 ("EXIT ITERATOR
/// may only be specified in the context of an Iterator"; GUID-08D4E27F on the site of 2.1, ED21, has the
/// bytes of 5.0), and in the iterator of 3.0 (HRLHLHPDFX14). STOP ITERATOR likewise (GUID-BA83AAC3, from 2.1).
#[test]
fn micro_focus_exit_iterator_from_2_1_guid_08d4e27f() {
    for statement in ["EXIT ITERATOR.", "STOP ITERATOR."] {
        let source = format!("CLASS-ID C1.\nITERATOR-ID IT1.\nPROCEDURE DIVISION.\n{statement}\nEND ITERATOR.\nEND CLASS C1.\n");
        for level in ["MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
            assert_eq!(objections(&source, level), [""; 0], "{statement} {level}");
        }
    }
}

/// ENUM-ID with PARTIAL, FINAL, ABSTRACT or CUSTOM-ATTRIBUTE at levels 16 and 17 only: the Japanese
/// HRLHLHPDFX13 of Enterprise Developer 2.1 to 2.2 Update 1 draws lhpdfx15 with them; 2.2 Update 2 on
/// (level 18) draw ENUMID2010IMG without them, as the English 2.1 does. The Japanese pages are the source.
#[test]
fn micro_focus_enum_id_modifiers_of_lhpdfx15_at_16_and_17() {
    for header in ["IS PARTIAL", "FINAL", "IS ABSTRACT", "CUSTOM-ATTRIBUTE IS A1"] {
        let source = format!("ENUM-ID E1 {header}.\n78 RED VALUE 1.\nEND ENUM.\n");
        for level in ["MF:LEVEL-16", "MF:LEVEL-17"] {
            assert_eq!(objections(&source, level), [""; 0], "{header} {level}");
        }
        // From 18 the first word of the modifier is objected to, and nothing else.
        let first = header.split(' ').next().unwrap();
        for level in ["MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
            assert_eq!(objections(&source, level), [first], "{header} {level}");
        }
    }
    for level in ["MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
        assert_eq!(objections("ENUM-ID E1.\n78 RED VALUE 1.\nEND ENUM.\n", level), [""; 0], "{level}");
    }
}

/// DATE-COMPILED in a level 78 constant: first in HRLHLHPDF40R of Visual COBOL 5.0, level 20; the page of
/// 3.0, 4.0 and Enterprise Developer 2.3 Update 2 does not have it, so strict mode reports it before (T0463).
#[test]
fn micro_focus_date_compiled_in_a_constant_from_5_0_hrlhlhpdf40r() {
    let mf = Dialect::from_name("MF").unwrap();
    let before_20: Vec<String> =
        mf.all_versions().filter(|d| d.micro_focus_level().unwrap() < 20).map(|d| d.version.unwrap().to_string()).collect();
    assert!(!before_20.is_empty());
    assert_eq!(versions("MF", "78 K VALUE 7.", "DISPLAY K."), Vec::<String>::new());
    assert_eq!(versions("MF", "78 K VALUE DATE-COMPILED.", "DISPLAY K."), before_20);
    // After an operator too: the versions which object to the expression, and those before 5.0.
    let mut expected = versions("MF", "78 K VALUE 1 + 2.", "DISPLAY K.");
    expected.extend(before_20.iter().filter(|v| !expected.contains(v)).cloned().collect::<Vec<_>>());
    let order: Vec<String> = mf.all_versions().map(|d| d.version.unwrap().to_string()).collect();
    expected.sort_by_key(|v| order.iter().position(|o| o == v));
    assert_eq!(versions("MF", "78 K VALUE 1 + DATE-COMPILED.", "DISPLAY K."), expected);
}

/// Syntax which the pages of Enterprise Developer 2.1 to 2.3 (levels 16 to 18) do not have, and
/// which came with a later version: strict mode reports it before its level (T0103; the specs of the
/// diagrams say `before: flagged` or have a picture of 2.x without it). From 2.3 Update 1: ACCEPT FROM
/// DATE-AND-TIME and DAY-AND-TIME (lrpdf802 of 2.1 to 3.0 has neither, GUID-2C833D31, but the reserved
/// words of 2.3 Update 1 to 3.0 have both, HRLHLHARES01U005). From 4.0: ACCEPT FROM
/// ENVIRONMENT, format 6 (first drawn in 4.0, GUID-8DFE6307), ON EXCEPTION and ON OVERFLOW of CHAIN
/// (lrpdf812 of 2.1 to 3.0, GUID-0A73140E); from level 19, of managed COBOL the
/// contains-expression, the reference modification in square brackets and the property initializers
/// (the page of expressions GUID-CF8F85BD of ED21 to ED23; GUID-8A3CA9A1, GUID-9B718B40,
/// GUID-D98D505C, GUID-0DF76551). From 2.3: = for TO in SET (GUID-EB68BB01 of ED23, TO alone
/// in ED21 to ED22U2), SERIALIZABLE in the class header (GUID-FCE41781 of
/// ED23, not of ED21 to ED22U2), NUMERIC SIGN TRAILING without SEPARATE (GUID-120E9C49 of 2.3) and
/// the number of bytes after BINARY, COMP-4 and COMP-5 (GUID-19C46888 of 2.3); from 4.0 after
/// COMPUTATIONAL too (GUID-2A637728 of 4.0), ADDRESS OF before UP and DOWN (HRLHLHPDFC11IMG of the
/// English 2.1 has pointer names alone) and identifiers among the values of SET CONTENT
/// (GUID-924AD690 of the English 2.1 has literals alone).
#[test]
fn micro_focus_2x_later_syntax_by_level() {
    // The versions from level 16 on, those of the diagrams (tests/diagrams.rs).
    let mf = Dialect::from_name("MF").unwrap();
    let from_16: Vec<String> =
        mf.all_versions().filter(|d| d.micro_focus_level().unwrap() >= 16).map(|d| d.version.unwrap().to_string()).collect();
    // Those before a product: 3.0 and 4.0 share a level, as 2.2 Update 2 to 2.3 Update 2 do.
    let before = |first: &str| -> Vec<String> { from_16[..from_16.iter().position(|v| v == first).unwrap()].to_vec() };
    let versions = |data: &str, statement: &str| -> Vec<String> {
        versions("MF", data, statement).into_iter().filter(|v| from_16.contains(v)).collect()
    };
    let d = "01 A PIC X(30). 01 N PIC X(8). 01 W PIC X(3). 01 K PIC 9(4).";
    for (statement, first) in [
        ("ACCEPT A FROM DATE-AND-TIME.", "VC-2.3-U1"),
        ("ACCEPT A FROM DAY-AND-TIME.", "VC-2.3-U1"),
        ("ACCEPT A FROM ENVIRONMENT N ON EXCEPTION MOVE \"EXC\" TO W END-ACCEPT.", "VC-4.0"),
        ("CHAIN \"P2\" ON EXCEPTION MOVE \"EXC\" TO W END-CHAIN.", "VC-4.0"),
        ("CHAIN \"P2\" ON OVERFLOW MOVE \"OVF\" TO W END-CHAIN.", "VC-4.0"),
        // DBCS and KANJI: from 2.3 Update 1, below (micro_focus_2_3_updates_by_product).
        // JAPANESE is older, of the NCHAR extension from level 10 (additional-topics-49.htm of COBOL 3.2,
        // HRLHLHEDBC0U of the English 2.1): it stays at every level, below.
        // The NOT phrase of READ before the one without NOT, from 3.0 (HRLHLHPDFB02 of Visual COBOL 3.0 with
        // HRLHLHPDFB06IMG, B09 and B10, double bars): AT END and INVALID KEY first in READ of 2.1 to 2.3 Update 2
        // (HRLHLHPDFB03 with lrpdfb06, b09 and b10; HRLHLHPDFB02 of the English 2.1).
        ("READ F NOT AT END MOVE \"N\" TO W AT END MOVE \"E\" TO W END-READ.", "VC-3.0"),
        ("READ F NOT INVALID KEY MOVE \"N\" TO W INVALID KEY MOVE \"E\" TO W END-READ.", "VC-3.0"),
        // POSITION with AT and NUMBER or IS from 4.0: ACCEPT and DISPLAY of 2.1 to 3.0 have COLUMN and COL after AT
        // (HRLHLHPDF804IMG, HRLHLHPDF805IMG, HRLHLHPDF821IMG, HRLHLHPDF822IMG), the RM/COBOL chapter
        // of 2.3 AT POSITION without NUMBER (micro_focus_rm_screen_phrases_from_2_3).
        ("ACCEPT A AT POSITION NUMBER 5.", "VC-4.0"),
        ("ACCEPT A AT LINE 2 POSITION NUMBER 5.", "VC-4.0"),
        ("DISPLAY A AT POSITION IS 5.", "VC-4.0"),
        ("DISPLAY A AT LINE NUMBER 2 POSITION 5.", "VC-4.0"),
    ] {
        assert_eq!(versions(d, statement), before(first), "{statement}");
    }
    // What the pages of 2.1 to 3.0 do have stays at every level.
    for statement in [
        "ACCEPT A FROM DATE YYYYMMDD.",
        "CHAIN \"P2\" USING A.",
        "IF A IS ALPHABETIC CONTINUE END-IF.",
        "IF A IS JAPANESE CONTINUE END-IF.",
        "READ F AT END MOVE \"E\" TO W NOT AT END MOVE \"N\" TO W END-READ.",
        "READ F INVALID KEY MOVE \"E\" TO W NOT INVALID KEY MOVE \"N\" TO W END-READ.",
        "READ F NOT AT END MOVE \"N\" TO W END-READ.",
        "ACCEPT A LINE 2 POSITION 5.",
        "DISPLAY A POSITION 5.",
        // AT is not underlined before LINE and COLUMN (HRLHLHPDF805IMG, HRLHLHPDF822IMG of the English 2.1).
        "ACCEPT A AT LINE NUMBER 2 COLUMN NUMBER 5.",
        "ACCEPT A COLUMN 5.",
        "DISPLAY A COL 5.",
        "DISPLAY A AT 0205.",
        // EQUAL before a boolean expression too (GUID-AC747432 of 2.1 to 12.0).
        "COMPUTE K EQUAL B\"1\".",
        "COMPUTE K = 1 + 2.",
    ] {
        assert_eq!(versions(d, statement), Vec::<String>::new(), "{statement}");
    }
    // INVOKE: OF after ADDRESS and LENGTH and IS after SIZE are underlined in lrpdf922 of 2.1 to
    // 3.0 (HRLHLHPDF922IMG of the English 2.1), not from 4.0.
    let o = "01 A PIC X(30). 01 O OBJECT REFERENCE.";
    for statement in [
        "INVOKE O \"M\" USING ADDRESS A.",
        "INVOKE O \"M\" USING CONTENT LENGTH A.",
        "INVOKE O \"M\" USING VALUE LENGTH A.",
        "INVOKE O \"M\" USING VALUE 2 SIZE 3.",
        "INVOKE O \"M\" RETURNING ADDRESS A.",
    ] {
        assert_eq!(versions(o, statement), before("VC-4.0"), "{statement}");
    }
    for statement in [
        "INVOKE O \"M\" USING ADDRESS OF A.",
        "INVOKE O \"M\" USING CONTENT LENGTH OF A.",
        "INVOKE O \"M\" USING VALUE 2 SIZE IS 3.",
        "INVOKE O \"M\" RETURNING ADDRESS OF A.",
    ] {
        assert_eq!(versions(o, statement), Vec::<String>::new(), "{statement}");
    }
    for level in ["MF:VC-2.3", "MF:LEVEL-16"] {
        assert_ne!(directive_warnings("      $REGION R1\n      $END-REGION", level), 0, "{level}");
    }
    assert_eq!(directive_warnings("      $REGION R1\n      $END-REGION", "MF:LEVEL-19"), 0);
    // Managed COBOL, in a method of a class.
    let method = |data: &str, statement: &str| {
        format!(
            "CLASS-ID C1.\nMETHOD-ID M1.\nLOCAL-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{statement}\n\
             GOBACK.\nEND METHOD.\nEND CLASS C1.\n"
        )
    };
    let at = |source: &str, dialect: &str| objections(source, dialect);
    let locals = "01 S STRING. 01 O TYPE C1. 01 L LIST[STRING].";
    for (statement, level) in [
        ("IF L CONTAINS \"a\" CONTINUE END-IF", 19),
        ("SET S TO S[1:2]", 19),
        ("SET O TO NEW C1(PROPERTY F1 = \"a\")", 19),
        ("SET O TO NEW C1(PROP F1 = \"a\")", 19),
    ] {
        let source = method(locals, statement);
        assert_eq!(at(&source, &format!("MF:LEVEL-{level}")), [""; 0], "{statement}");
        assert_ne!(at(&source, &format!("MF:LEVEL-{}", level - 1)), [""; 0], "{statement}");
        assert_ne!(at(&source, "MF:LEVEL-16"), [""; 0], "{statement}");
    }
    // A subscript in square brackets and a named argument stay at level 16 (GUID-FB81E549; PARAM,
    // Cumulative Changes 12.0, p. 92).
    assert_eq!(at(&method(locals, "SET S TO L[1]"), "MF:LEVEL-16"), [""; 0]);
    // = for TO in SET from 2.3 (GUID-EB68BB01 of ED23; TO alone in ED21 to ED22U2).
    assert_eq!(at(&method(locals, "SET S = \"a\""), "MF:LEVEL-18"), [""; 0]);
    assert_ne!(at(&method(locals, "SET S = \"a\""), "MF:LEVEL-17"), [""; 0]);
    assert_eq!(at(&method(locals, "SET S TO \"a\""), "MF:LEVEL-16"), [""; 0]);
    let serializable = "CLASS-ID C1 SERIALIZABLE.\nMETHOD-ID M1.\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n";
    assert_eq!(at(serializable, "MF:LEVEL-18"), [""; 0]);
    assert_ne!(at(serializable, "MF:LEVEL-17"), [""; 0]);
    // NUMERIC SIGN IS TRAILING without SEPARATE from 2.3: HRLHLHDRMF01U908 of 2.3 draws
    // GUID-120E9C49, where SEPARATE is optional; SPECIAL-NAMES of the English 2.1 (GUID-E680C92B) and
    // HRLHLHDRMF04IMG of 2.1 to 2.2 Update 2 have it required.
    let sign = |clause: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
             SPECIAL-NAMES. {clause}.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        )
    };
    assert_eq!(at(&sign("NUMERIC SIGN IS TRAILING"), "MF:LEVEL-18"), [""; 0]);
    assert_ne!(at(&sign("NUMERIC SIGN IS TRAILING"), "MF:LEVEL-17"), [""; 0]);
    assert_ne!(at(&sign("NUMERIC SIGN TRAILING"), "MF:LEVEL-16"), [""; 0]);
    assert_eq!(at(&sign("NUMERIC SIGN IS TRAILING SEPARATE"), "MF:LEVEL-16"), [""; 0]);
    // The number of bytes after BINARY, COMP-4 and COMP-5 from 2.3 (GUID-19C46888 of the
    // chapter for RM/COBOL of 2.3; GUID-BA7A2ACD of the English 2.1 has none), after COMPUTATIONAL
    // from 4.0 (GUID-2A637728). BIT is in GUID-BA7A2ACD of the English 2.1.
    for (entry, first) in [
        ("01 X1 USAGE BINARY (2).", "VC-2.3"),
        ("01 X1 USAGE COMP-4 (2).", "VC-2.3"),
        ("01 X1 USAGE COMPUTATIONAL-5 (2).", "VC-2.3"),
        ("01 X1 USAGE COMPUTATIONAL (2).", "VC-4.0"),
        ("01 X1 USAGE COMP (2).", "VC-4.0"),
    ] {
        assert_eq!(versions(entry, "DISPLAY X1."), before(first), "{entry}");
    }
    assert_eq!(versions("01 X1 PIC 9(4) USAGE BINARY.", "DISPLAY X1."), Vec::<String>::new());
    // ADDRESS OF before UP and DOWN from 4.0: HRLHLHPDFC11IMG of the English 2.1 has pointer
    // names alone (HRLHLHPDFC03).
    let p = "01 P1 USAGE POINTER. 01 A PIC X(30).";
    assert_eq!(versions(p, "SET ADDRESS OF A UP BY 2."), before("VC-4.0"));
    assert_eq!(versions(p, "SET ADDRESS A DOWN BY 2."), before("VC-4.0"));
    assert_eq!(versions(p, "SET P1 UP BY 2."), Vec::<String>::new());
    // Identifiers among the values of SET CONTENT from 4.0 (GUID-924AD690 of the English 2.1:
    // literals alone).
    let arrays = "01 S STRING. 01 N BINARY-LONG OCCURS ANY.";
    let content = method(arrays, "SET CONTENT OF N TO (1 S)");
    assert_eq!(at(&content, "MF:LEVEL-19"), [""; 0]);
    assert_ne!(at(&content, "MF:LEVEL-18"), [""; 0]);
    assert_eq!(at(&method(arrays, "SET CONTENT OF N TO (1 2)"), "MF:LEVEL-16"), [""; 0]);
    // INVALID KEY, NOT INVALID KEY and the end marker of DELETE after a literal key or a value of a
    // collection from 2.3: GUID-81641E74 of 2.1 to 2.2 Update 2 draws KEY identifier alone
    // (GUID-D45B9275), that of 2.3 the phrases; the key itself from 16 (Cumulative Changes 12.0,
    // p. 101). READ has them at each level: the example of GUID-07B98262 of 2.1 to 2.2 Update 2, read
    // stringDictionary into val key "RUBBISH" invalid key ... not invalid key ... end-read.
    let dl = "01 S STRING. 01 D DICTIONARY[STRING STRING]. 01 L LIST[STRING].";
    for statement in [
        "DELETE D KEY \"K\" NOT INVALID KEY CONTINUE",
        "DELETE L VALUE S END-DELETE",
    ] {
        let source = method(dl, statement);
        assert_eq!(at(&source, "MF:LEVEL-18"), [""; 0], "{statement}");
        assert_ne!(at(&source, "MF:LEVEL-17"), [""; 0], "{statement}");
    }
    for statement in [
        "READ D INTO S KEY \"K\"",
        "READ D INTO S KEY \"K\" INVALID KEY CONTINUE NOT INVALID KEY CONTINUE END-READ",
        "READ D INTO S KEY \"K\" END-READ",
        "DELETE L VALUE S",
    ] {
        assert_eq!(at(&method(dl, statement), "MF:LEVEL-16"), [""; 0], "{statement}");
    }
    // A constant field without a type and without a value from 2.3: GUID-DFCD0020 of 2.1 to
    // 2.2 Update 2 has the type-specifier required (GUID-AD6B1202); format 4 of the English 2.1
    // (HRLHLHPDF310IMG) has VALUE.
    let class = |entry: &str| format!("CLASS-ID. C1.\n{entry}\nEND CLASS C1.\n");
    for entry in ["78 K1 PUBLIC.", "78 K1 STATIC.", "78 K1."] {
        assert_eq!(at(&class(entry), "MF:LEVEL-18"), [""; 0], "{entry}");
        assert_ne!(at(&class(entry), "MF:LEVEL-17"), [""; 0], "{entry}");
    }
    for entry in ["78 K1 BINARY-LONG.", "78 K1 VALUE 1.", "78 K1 BINARY-LONG VALUE 1 PUBLIC."] {
        assert_eq!(at(&class(entry), "MF:LEVEL-16"), [""; 0], "{entry}");
    }
    // An arithmetic expression is no literal, though it starts with one. One value in the parentheses
    // is a list of values as well, not an arithmetic expression in parentheses.
    for values in ["(1 + S 2)", "(2 1 + 2)", "(S)", "(1 + 2)"] {
        let content = method(arrays, &format!("SET CONTENT OF N TO {values}"));
        assert_eq!(at(&content, "MF:LEVEL-19"), [""; 0], "{values}");
        assert_ne!(at(&content, "MF:LEVEL-18"), [""; 0], "{values}");
    }
    for values in ["(1)", "(\"a\")", "((1 2) (3 4))"] {
        assert_eq!(at(&method(arrays, &format!("SET CONTENT OF N TO {values}")), "MF:LEVEL-16"), [""; 0], "{values}");
    }
    // PERFORM USING from 2.2: COBCH1660 of 2.2 (GUID-2AE60433) names "the item specified in
    // the PERFORM USING statement", though the pictures of PERFORM before 2.3 do not draw it (GUID-4FAFD785); no page of 2.1 has it.
    let using = method(locals, "PERFORM USING U AS TYPE C1 = O\nCONTINUE\nEND-PERFORM");
    for level in ["MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18", "MF:LEVEL-19"] {
        assert_eq!(at(&using, level), [""; 0], "{level}");
    }
    assert_ne!(at(&using, "MF:VC-2.1"), [""; 0]);
    // IMPLEMENTS of the OBJECT paragraph ends with a period to 11.0 in the Japanese pages; the English
    // pages of 11.0 and 12.0 draw none (HRLHLHPDZ114IMG), level 24.
    let object = |implements: &str| format!("CLASS-ID. C1.\nOBJECT. IMPLEMENTS I1{implements}\nEND OBJECT.\nEND CLASS C1.\n");
    for level in ["MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18", "MF:LEVEL-19", "MF:LEVEL-20", "MF:LEVEL-22", "MF:LEVEL-23"] {
        assert_ne!(at(&object(""), level), [""; 0], "{level}");
        assert_eq!(at(&object("."), level), [""; 0], "{level}");
    }
    assert_eq!(at(&object(""), "MF"), [""; 0]);
    // A constructor has statements without the header of the procedure division at every level: the
    // example of GUID-AD6B1202 of 2.1 on, though GUID-123C80FB of 2.1 to 2.2 Update 2 draws
    // [ procedure-division ].
    let constructor = |body: &str| format!("CLASS-ID C1.\nMETHOD-ID NEW.\n{body}\nEND METHOD.\nEND CLASS C1.\n");
    let headless = constructor("DISPLAY \"S1\".");
    let example = "CLASS-ID C1.\n01 S STRING STATIC.\nMETHOD-ID NEW STATIC.\nSET S TO \"Hello world\"\nEND METHOD.\nEND CLASS C1.\n";
    for version in &from_16 {
        assert_eq!(at(&headless, &format!("MF:{version}")), [""; 0], "{version}");
        assert_eq!(at(example, &format!("MF:{version}")), [""; 0], "{version}");
    }
    let headed = constructor("PROCEDURE DIVISION.\nDISPLAY \"S1\".");
    assert_eq!(at(&headed, "MF:LEVEL-16"), [""; 0]);
    let other = "CLASS-ID C1.\nMETHOD-ID M1.\nDISPLAY \"S1\".\nEND METHOD.\nEND CLASS C1.\n";
    assert_eq!(at(other, "MF:LEVEL-16"), [""; 0]);
}

/// OPERATOR-ID B-NOT, B-LEFT, B-RIGHT and = EXTENSION at every level from 16: the English HRLHLHPDFX11 of
/// Enterprise Developer 2.1 names OPERATORIDEXT2010IMG, which the site of 2.1 (ED21) serves with the bytes
/// of 3.0; ED21 is evidence of 2.1 (T0486), though the Japanese lhpdfx11.gif of ED21 to ED23 has none of them.
#[test]
fn micro_focus_operators_from_2_1_operatoridext2010img() {
    let has = |source: &str, dialect: &str| objections(source, dialect).is_empty();
    let operator = |name: &str| format!("CLASS-ID C1.\nOPERATOR-ID {name}.\nPROCEDURE DIVISION.\nEND OPERATOR.\nEND CLASS C1.\n");
    for name in ["B-NOT", "B-LEFT", "B-RIGHT", "B-AND", "= EXTENSION"] {
        let source = operator(name);
        for version in ["MF:LEVEL-16", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
            assert!(has(&source, version), "{name} {version}");
        }
    }
}

/// Syntax which came with 2.3, the first of level 18 being 2.2 Update 2: the RM/COBOL chapter of 2.3
/// (GUID-279929B9 for ACCEPT, HRLHLHDRMF07IMG for DISPLAY) has a nonnumeric literal after AT, COLUMN and COL,
/// AT before POSITION and NEXT SENTENCE after ON EXCEPTION; ACCEPT and DISPLAY of 2.1 have COLUMN and COL,
/// identifiers and integers, and an imperative statement (HRLHLHPDF805IMG, HRLHLHPDF822IMG), and the chapter
/// of 2.1 to 2.2 Update 2 POSITION without AT.
#[test]
fn micro_focus_rm_screen_phrases_from_2_3() {
    let has = |source: &str, dialect: &str| objections(source, dialect).is_empty();
    let source = |statement: &str| program("01 A PIC X(30).", statement);
    for statement in [
        "ACCEPT A AT \"0205\".",
        "ACCEPT A COLUMN \"5\".",
        "ACCEPT A ON EXCEPTION NEXT SENTENCE.",
        "ACCEPT A AT POSITION 5.",
        "ACCEPT A AT LINE 2 POSITION 5.",
        "DISPLAY A AT POSITION 5.",
        "DISPLAY A AT LINE 2 POSITION \"5\".",
        "DISPLAY A AT \"0205\".",
        "DISPLAY A COLUMN \"5\".",
        "DISPLAY A COL \"5\".",
    ] {
        for version in ["MF:VC-2.3", "MF:VC-2.3-U1", "MF:LEVEL-18", "MF:LEVEL-19"] {
            assert!(has(&source(statement), version), "{statement} {version}");
        }
        for version in ["MF:LEVEL-16", "MF:VC-2.2", "MF:LEVEL-17", "MF:VC-2.2-U2"] {
            assert!(!has(&source(statement), version), "{statement} {version}");
        }
    }
    // A nonnumeric literal after POSITION is of the chapter of 2.1 too (GUID-279929B9@2.1-2.2U1).
    for statement in ["ACCEPT A POSITION \"5\".", "DISPLAY A POSITION \"5\".", "ACCEPT A ON EXCEPTION CONTINUE END-ACCEPT."] {
        assert!(has(&source(statement), "MF:LEVEL-16"), "{statement}");
    }
}

/// FINAL with STATIC or EXTENSION, and TYPE before the interface of FOR, in the METHOD-ID paragraph, came with
/// 2.3 Update 2: GUID-09EFFEEC draws GUID-E8D2C1D1 there, and in 2.1 to 2.3 Update 1 GUID-8A2449BE, with STATIC,
/// EXTENSION and FINAL as alternatives and, in 2.3, FOR interface-name (HRLHLHPDFX06 too). The order of that
/// picture is not reported: the examples of the same versions leave it (GUID-C9A2889E).
#[test]
fn micro_focus_method_final_with_static_and_for_type_from_2_3_u2() {
    let has = |phrases: &str, dialect: &str| {
        let source = format!("CLASS-ID C1.\nMETHOD-ID M1 {phrases}.\nPROCEDURE DIVISION.\nEND METHOD.\nEND CLASS C1.\n");
        objections(&source, dialect).is_empty()
    };
    for phrases in [
        "STATIC FINAL",
        "FINAL EXTENSION",
        // Other phrases between them.
        "STATIC PUBLIC FINAL",
        "PUBLIC FINAL OVERRIDE IS STATIC",
        "IS FINAL ATTRIBUTE A1 PROTECTED INTERNAL EXTENSION",
        "STATIC USING T FOR I1 FINAL",
        "FOR TYPE I1",
    ] {
        for version in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
            assert!(has(phrases, version), "{phrases} {version}");
        }
        for version in ["MF:LEVEL-16", "MF:LEVEL-17", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1"] {
            assert!(!has(phrases, version), "{phrases} {version}");
        }
    }
    // "method-id Min using T static" (GUID-C9A2889E and GUID-EE7AAA74 of 2.1), "Finalize override protected".
    for phrases in ["USING T STATIC", "STATIC PUBLIC USING T", "OVERRIDE PROTECTED", "ATTRIBUTE A1 PUBLIC", "IS PUBLIC OVERRIDE IS FINAL", "FOR I1"] {
        for version in ["MF:LEVEL-16", "MF:LEVEL-17", "MF:VC-2.3", "MF:LEVEL-18"] {
            assert!(has(phrases, version), "{phrases} {version}");
        }
    }
}

/// Syntax which 2.3 Update 1 or 2 draws and 2.3 does not, though all three, and 2.2 Update 2, are level 18:
/// marks of the grammar name the product (`MF<VC-2.3-U1`), and `MF:LEVEL-18` stands for 2.3 Update 2, the latest.
/// - 78 ... VALUE TRUE and FALSE from 2.3 Update 2: HRLHLHPDF402 of ED23U2 and VC23U2 draws
///   HRLHLHPDF310IMG with the bytes of 3.0, that of ED21 to ED23U1 lrpdf310.gif without them.
/// - The class tests DBCS and KANJI from 2.3 Update 1: HRLHLHDBCS0ZU903 of ED23U1, ED23U2 and VC23U2
///   draws GUID-30277FCB; that of ED21 to ED23 says "DBCS and KANJI class tests are not supported".
/// - $REGION and $END-REGION from 2.3 Update 1, as the Cumulative Changes 12.0 (p. 75) date them, the later
///   manual where the pages are silent: GUID-9D3EA245 (GUID-C858519F) is first in ED23U2 and VC23U2, not
///   in ED21 to ED23U1, whose HRLHLHCOMP0J names $IF, $ELSE, $END and $DISPLAY alone.
/// - EQUALS in COMPUTE from 2.3 Update 2: HRLHLHNOTN of ED23U2 and VC23U2 draws GUID-DAF10DD2, the boolean
///   COMPUTE with EQUAL and EQUALS, as its example of the notation, which HRLHLHNOTN of 2.3 Update 1 does not;
///   HRLHLHPDF816IMG and GUID-AC747432 of 2.1 to 2.3 have = and EQUAL.
/// - NOT before GREATER and LESS THAN OR EQUAL TO, >=, <=, EQUALS and EXCEEDS in a relation condition from
///   2.3 Update 1 (GUID-5654E958 of HRLHLHPDF60C); HRLHLHPDF605IMG and the operators HRLHLHPDF616IMG to
///   HRLHLHPDF623IMG of 2.1 to 2.3 have none.
#[test]
fn micro_focus_2_3_updates_by_product() {
    let has = |source: &str, dialect: &str| objections(source, dialect).is_empty();
    // What strict mode says names the product with which it came.
    let dbcs = program("01 A PIC X(30).", "IF A IS DBCS CONTINUE END-IF.");
    let texts: Vec<String> = parse(&dbcs, "MF:VC-2.3").warnings.iter().map(|w| w.text.clone()).collect();
    assert!(
        texts.iter().any(|t| t.contains("which came with Visual COBOL and Enterprise Developer 2.3 Update 1")),
        "{texts:?}"
    );
    for value in ["TRUE", "FALSE"] {
        let source = program(&format!("78 K1 VALUE {value}."), "STOP RUN.");
        for version in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19"] {
            assert!(has(&source, version), "{value} {version}");
        }
        for version in ["MF:VC-2.3-U1", "MF:VC-2.3", "MF:VC-2.2-U2", "MF:LEVEL-17"] {
            assert!(!has(&source, version), "{value} {version}");
        }
    }
    for class in ["DBCS", "KANJI"] {
        let source = program("01 A PIC X(30).", &format!("IF A IS {class} CONTINUE END-IF."));
        for version in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19"] {
            assert!(has(&source, version), "{class} {version}");
        }
        for version in ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:LEVEL-17", "MF:LEVEL-16"] {
            assert!(!has(&source, version), "{class} {version}");
        }
    }
    // Before a boolean expression from 2.3 Update 2; before an arithmetic one from 5.0 (HRLHLHPDF816IMG).
    let of_5_0 = ["MF:LEVEL-20", "MF"];
    for (statement, with, without) in [
        ("COMPUTE K EQUALS B\"1\".", ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF"].as_slice(), [].as_slice()),
        ("COMPUTE K EQUALS 1 + 2.", &of_5_0, &["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF:VC-4.0"]),
        ("COMPUTE K EQUALS -1.", &of_5_0, &["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF:VC-4.0"]),
        ("COMPUTE K EQUALS (K + 1) * 2.", &of_5_0, &["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF:VC-4.0"]),
        // An item alone is either.
        ("COMPUTE K EQUALS K.", &["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19", "MF"], &[]),
    ] {
        let source = program("01 K PIC 9(4).", statement);
        for version in with {
            assert!(has(&source, version), "{statement} {version}");
        }
        for version in ["MF:VC-2.3-U1", "MF:VC-2.3", "MF:VC-2.2-U2", "MF:LEVEL-17", "MF:LEVEL-16"].iter().chain(without) {
            assert!(!has(&source, version), "{statement} {version}");
        }
    }
    let compare = |condition: &str| program("01 A PIC X. 01 B PIC X. 01 C PIC X.", &format!("IF {condition} CONTINUE END-IF."));
    for condition in [
        "A NOT >= B",
        "A IS NOT <= B",
        "A NOT GREATER THAN OR EQUAL TO B",
        "A IS NOT LESS OR EQUAL B",
        "A NOT EQUALS B",
        "A NOT EXCEEDS B",
        "C = B AND A NOT >= B",
    ] {
        for version in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19"] {
            assert!(has(&compare(condition), version), "{condition} {version}");
        }
        for version in ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:LEVEL-17", "MF:LEVEL-16"] {
            assert!(!has(&compare(condition), version), "{condition} {version}");
        }
    }
    let texts: Vec<String> = parse(&compare("A NOT >= B"), "MF:VC-2.3").warnings.iter().map(|w| w.text.clone()).collect();
    assert!(
        texts.iter().any(|t| t.contains("which came with Visual COBOL and Enterprise Developer 2.3 Update 1")),
        "{texts:?}"
    );
    // NOT after OR is the logical operator of an abbreviated condition (HRLHLHPDF60Q of 2.1: "OR NOT GREATER
    // OR EQUAL c"), NOT before a condition negates it, and NOT before > and = is older. START has its own
    // pictures, HRLHLHPDFC17IMG and HRLHLHPDFC18IMG of 2.1 with NOT.
    for condition in ["A = B OR NOT >= C", "A EQUALS B OR NOT GREATER OR EQUAL C", "NOT A >= B", "A NOT > B", "A NOT = B", "A >= B"] {
        assert!(has(&compare(condition), "MF:LEVEL-16"), "{condition}");
    }
    let start = program("01 A PIC X.", "START F KEY NOT >= K END-START.");
    assert!(has(&start, "MF:LEVEL-16"));
    let region = "      $REGION R1\n      $END-REGION";
    for version in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-19"] {
        assert_eq!(directive_warnings(region, version), 0, "{version}");
    }
    for version in ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:LEVEL-17"] {
        assert_ne!(directive_warnings(region, version), 0, "{version}");
    }
    // The messages, where strict mode reports them.
    let texts = parse(&program("78 K1 VALUE TRUE.", "STOP RUN."), "MF:VC-2.3-U1").warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>();
    assert!(texts.iter().any(|t| t.contains("which came with Visual COBOL and Enterprise Developer 2.3 Update 2")), "{texts:?}");
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
         \x20      WORKING-STORAGE SECTION.\n{region}\n       PROCEDURE DIVISION.\n           CONTINUE.\n"
    );
    let strict = Some(Dialect::from_name("MF:VC-2.3").unwrap());
    let config = ParserConfig { preprocessing: true, strict, dialect: strict, ..Default::default() };
    let texts = CobolParser::new(config).unwrap().parse_string(&source).warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>();
    assert!(texts.iter().any(|t| t.contains("which came with Visual COBOL and Enterprise Developer 2.3 Update 1")), "{texts:?}");
}

/// Syntax which Micro Focus has by the Language Reference of Visual COBOL 8.0
/// (`reference/micro-focus/visual-cobol-8.0-ja`), and which was taken for that of others.
#[test]
fn micro_focus_has_these() {
    let files = "INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
                 SELECT F ASSIGN TO 'X' ORGANIZATION INDEXED RECORD KEY K WITH NO DUPLICATES\n\
                 ALTERNATE RECORD KEY K2 WITH NO DUPLICATES.";
    let fd = "FILE SECTION. FD F. 01 R. 05 K PIC X(5). 05 K2 PIC X(5).";
    // SELECT format 4 (GUID-7691A938): [NO] in a box of MF.
    assert_eq!(micro_focus(files, fd, "CONTINUE."), [""; 0]);
    // ACCEPT format 2 (HRLHLHPDF801).
    let ws = "WORKING-STORAGE SECTION. 01 A PIC X(21). 01 P POINTER.";
    assert_eq!(micro_focus("", ws, "ACCEPT A FROM DATE-AND-TIME. ACCEPT A FROM DAY-AND-TIME."), [""; 0]);
    let accept = "ACCEPT A FROM ESCAPE KEY. ACCEPT A FROM USER NAME. ACCEPT A FROM LINE NUMBER. \
                  ACCEPT A WITH HIGHLIGHT. ACCEPT A WITH LOWLIGHT. DISPLAY A WITH REVERSE-VIDEO.";
    assert_eq!(micro_focus("", ws, accept), [""; 0]);
    // SPECIAL-NAMES (HRLHLHPDF205): clauses with one period at the end.
    let names = "CONFIGURATION SECTION. SPECIAL-NAMES. SWITCH-0 IS S0 ON STATUS IS S0ON DECIMAL-POINT IS COMMA.";
    assert_eq!(micro_focus(names, ws, "CONTINUE."), [""; 0]);
    // JSON GENERATE (GUID-EA039140).
    let json = "WORKING-STORAGE SECTION. 01 A PIC X(80). 01 G. 05 F1 PIC X.";
    assert_eq!(micro_focus("", json, "JSON GENERATE A FROM G CONVERTING F1 TO JSON BOOLEAN USING 'Y'."), [""; 0]);
    // PICTURE (HRLHLHPDF40G) and ALLOCATE (GUID-EE81BF4C), both since Visual COBOL 6.0.
    let before_6 = |data: &str, s: &str| versions("MF", data, s).last().cloned();
    assert_eq!(before_6("01 U PIC U(5) BYTE-LENGTH IS 10.", "CONTINUE."), Some("VC-5.0".to_string()));
    assert_eq!(before_6("01 P POINTER.", "ALLOCATE 10 CHARACTERS LOC 31 RETURNING P."), Some("VC-5.0".to_string()));
    // COPY formats 3 and 4 (HRLHLHCOMP02), "Fujitsu's syntax", without a directive.
    let copies = "WORKING-STORAGE SECTION. 01 G. COPY SOME JOINING X AS PREFIX.\n\
                  01 H. COPY SOME DISJOINING SOME JOINING Y AS PREFIX.";
    assert_eq!(micro_focus("", copies, "CONTINUE."), [""; 0]);
}

/// Compiler directives, and COPY when it is expanded, are parsed on their own,
/// and strict mode sees what they use, too.
#[test]
fn directives_and_copy_statements_are_checked() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
                  \x20      WORKING-STORAGE SECTION.\n       01 G.\n           COPY SOME JOINING X AS PREFIX.\n\
                  \x20      PROCEDURE DIVISION.\n           CONTINUE.\n";
    let check = |dialect: &str| {
        let strict = Some(Dialect::from_name(dialect).unwrap());
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![folder.clone()], strict, dialect: strict, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(source);
        assert!(r.valid, "{:?}", r.errors);
        r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(check("IBM"), ["JOINING"]);
    assert_eq!(check("MF"), [""; 0]);
}

/// Syntax which Micro Focus has only by a directive which its default does not set,
/// or only in the dialect of another compiler (`DIALECT"ACU"`, `"RM"`, `"MS"`): by
/// the Language Reference of Visual COBOL 8.0, not that of `DIALECT"MF"`.
#[test]
fn micro_focus_has_these_only_by_a_directive() {
    let file = |assign: &str| {
        format!("INPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT F ASSIGN TO {assign} ORGANIZATION INDEXED RECORD KEY K.")
    };
    let fd = "FILE SECTION. FD F. 01 R. 05 K PIC X(5).";
    let ws = "WORKING-STORAGE SECTION. 01 A PIC X(8). 01 N PIC 9(4).";
    let cases: [(String, String, &str); 21] = [
        (file("INPUT"), fd.into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 H HANDLE.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 S SIGNED-INT.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 S PIC 9 COMP-N.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 S DOUBLE.".into(), "CONTINUE."),
        ("".into(), ws.into(), "ACCEPT A FROM CENTURY-DATE."),
        ("".into(), ws.into(), "ACCEPT A FROM DATE CENTURY-DATE."),
        ("".into(), ws.into(), "DISPLAY (1, 1) A."),
        ("".into(), ws.into(), "DISPLAY ERASE."),
        (file("'X'"), fd.into(), "OPEN I-O F WITH MASS-UPDATE."),
        ("".into(), ws.into(), "SET ENVIRONMENT 'X' TO A."),
        (file("'X'"), fd.into(), "START F NO LOCK KEY = K."),
        ("".into(), ws.into(), "STOP RUN 'X'."),
        ("".into(), ws.into(), "ACCEPT A FROM TERMINAL-INFO."),
        ("".into(), ws.into(), "ACCEPT A FROM WINDOW HANDLE."),
        ("".into(), ws.into(), "ACCEPT A WITH CONVERT."),
        ("".into(), ws.into(), "ACCEPT A WITH ECHO."),
        ("".into(), ws.into(), "ACCEPT A WITH CURSOR N."),
        ("".into(), ws.into(), "ACCEPT A WITH BEFORE TIME 100."),
        ("".into(), ws.into(), "ACCEPT A WITH HIGH."),
        ("".into(), ws.into(), "DISPLAY A WITH REVERSED."),
    ];
    for (environment, data, statements) in &cases {
        assert_ne!(micro_focus(environment, data, statements), [""; 0], "{statements} in {environment} {data}");
    }
}

/// Directives of other compilers which Micro Focus takes only by its directives
/// PREPROCESS(BASIS), LIBRARIAN and PANVALET.
#[test]
fn micro_focus_has_these_directives_only_by_a_directive() {
    assert_ne!(directive_warnings("-INC SOME", "MF"), 0);
    assert_ne!(directive_warnings("       ++INCLUDE SOME", "MF"), 0);
    // A warning names the whole directive, not its first character.
    assert_eq!(directive_words("-INC SOME", "MF"), ["-INC"]);
    assert_eq!(directive_words("       ++INCLUDE SOME", "MF"), ["++INCLUDE"]);
    // With the directive, at either level, strict mode takes them: -INC with LIBRARIAN (HRLHLHCOMP0H;
    // HRCDRHCDIR8W), ++INCLUDE with PANVALET (HRLHLHCOMP0I; HRCDRHCDIR93), BASIS, DELETE and INSERT with
    // PREPROCESS(BASIS) (HRLHLHCOMP0D to 0F; VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0).
    for (set, line) in [
        ("LIBRARIAN", "-INC SOME"),
        ("LIBRARIAN\"1\"", "-INC SOME"),
        ("PANVALET", "       ++INCLUDE SOME"),
        ("PANVALET\"1\"", "       ++INCLUDE SOME"),
        ("PREPROCESS(BASIS) ENDP", "       BASIS SOME"),
        ("P(BASIS) ENDP", "000100 DELETE 000200, 000300-000400"),
        ("PREPROCESS(BASIS) ENDP", "       INSERT 000200"),
    ] {
        assert_eq!(directive_words(&format!("      $SET {set}\n{line}"), "MF"), [""; 0], "{set}: {line}");
    }
    // DIALECT"MF" sets NOLIBRARIAN (HRCDRHCDIRB7), NOPREPROCESS ends the preprocessor.
    assert_eq!(directive_words("      $SET LIBRARIAN DIALECT\"MF\"\n-INC SOME", "MF"), ["-INC"]);
    assert_ne!(directive_words("      $SET P(BASIS) ENDP NOPREPROCESS\n       BASIS SOME", "MF"), [""; 0]);
    assert_eq!(directive_words("      $SET PANVALET DIALECT\"MF\"\n       ++INCLUDE SOME", "MF"), ["++INCLUDE"]);
    // PREPROCESS (HRCDRHCDIR56) is not in the list of DIALECT"MF" (HRCDRHCDIRB7), so an earlier one stays.
    for dialect in ["MF", "ROCKET"] {
        let set = format!("      $SET P(BASIS) ENDP DIALECT\"{dialect}\"\n       BASIS SOME");
        assert_eq!(directive_words(&set, "MF"), [""; 0], "{dialect}");
    }
}

/// -INC and ++INCLUDE of Micro Focus "include all of the data records of one source file in another
/// source file at compilation time", where they are; "any other text appearing on the line is treated
/// as a comment" (HRLHLHCOMP0G to 0I). LIBRARIAN and PANVALET "1" ignore them without an error, "2", their
/// default level, includes the file (HRCDRHCDIR8W, 93). TRUNCINC cuts the names of ++INCLUDE, by default to
/// 10 characters (HRCDRHCDIRCC); with INC-FORMAT"PC", the default, a period gives the extension, and
/// COPYEXT is not tried (GUID-EDF17D22); PANVALET-INCLUDES-IN-COMMENTS, the default, does ++INCLUDE in a
/// comment line too (GUID-5E14B067), in column 8 as the Language Reference has it.
#[test]
fn micro_focus_library_includes() {
    let dir = std::env::temp_dir().join(format!("cobaltite-library-includes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (file, item) in [("CB1.cpy", "ITEM-CB1"), ("ABCDEFGHIJ.cpy", "ITEM-TEN"), ("CB3.TXT", "ITEM-TXT"), ("CB4.cpy", "ITEM-CB4")] {
        std::fs::write(dir.join(file), format!("       01 {item} PIC X.\n")).unwrap();
    }
    let parse = |set: &str, line: &str| {
        let source = format!(
            "      $SET {set}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n{line}\n       01 AFTER-IT PIC X.\n       PROCEDURE DIVISION.\n           CONTINUE.\n"
        );
        let mf = Some(Dialect::from_name("MF").unwrap());
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![dir.clone()], strict: mf, dialect: mf, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid && r.errors.is_empty(), "{set} {line}: {:?}", r.errors);
        let text = r.tree.as_ref().map(|t| t.all_text()).unwrap_or_default();
        assert!(text.contains("AFTER-IT"), "{set} {line}");
        let items = ["ITEM-CB1", "ITEM-TEN", "ITEM-TXT", "ITEM-CB4"].into_iter().filter(|i| text.contains(i)).collect::<Vec<_>>();
        (items, r.preprocessing_problems)
    };
    let none: Vec<String> = Vec::new();
    assert_eq!(parse("LIBRARIAN", "-INC CB1 THE REST IS A COMMENT"), (vec!["ITEM-CB1"], none.clone()));
    assert_eq!(parse("LIBRARIAN\"2\"", "-INC CB3.TXT"), (vec!["ITEM-TXT"], none.clone()));
    assert_eq!(parse("LIBRARIAN\"1\"", "-INC CB1"), (vec![], none.clone()));
    assert_eq!(parse("PANVALET", "       ++INCLUDE CB1"), (vec!["ITEM-CB1"], none.clone()));
    assert_eq!(parse("PANVALET", "       ++INCLUDE ABCDEFGHIJKLM"), (vec!["ITEM-TEN"], none.clone()));
    assert_eq!(parse("PANVALET\"1\"", "       ++INCLUDE CB1"), (vec![], none.clone()));
    // In a comment line.
    assert_eq!(parse("PANVALET", "      *++INCLUDE CB4"), (vec!["ITEM-CB4"], none.clone()));
    assert_eq!(parse("PANVALET NOPANVALET-INCLUDES-IN-COMMENTS", "      *++INCLUDE CB4"), (vec![], none.clone()));
    assert_eq!(parse("NOPANVALET", "      *++INCLUDE CB4"), (vec![], none.clone()));
    // TRUNCINC"13" keeps the name whole, which is not there; NOTRUNCINC too.
    for set in ["PANVALET TRUNCINC\"13\"", "PANVALET NOTRUNCINC"] {
        let (items, problems) = parse(set, "       ++INCLUDE ABCDEFGHIJKLM");
        assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("Missing copybook ABCDEFGHIJKLM"), "{set}: {problems:?}");
    }
    // What is not done is said: without the directive, with INC-FORMAT"MAINFRAME", and the BASIS mechanism.
    let (items, problems) = parse("NOLIBRARIAN", "-INC CB1");
    assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("only with LIBRARIAN"), "{problems:?}");
    let (items, problems) = parse("LIBRARIAN INC-FORMAT\"MAINFRAME\"", "-INC CB1");
    assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("INC-FORMAT\"MAINFRAME\""), "{problems:?}");
    // DIALECT"MF" sets only the directives of its list (HRCDRHCDIRB7, HRCDRHCDIR0X): NOPANVALET and NOLIBRARIAN,
    // but none of TRUNCINC (HRCDRHCDIRCC), INC-FORMAT (GUID-EDF17D22) and PANVALET-INCLUDES-IN-COMMENTS
    // (GUID-5E14B067), whose earlier settings stay. It sets COPYEXT"cbl,CPY," too, which finds a .cpy only on Windows
    // (HRCDRHCDIR27), so COPYEXT follows it where a file is to be found.
    for dialect in ["DIALECT\"MF\"", "DIALECT\"ROCKET\""] {
        let long = "       ++INCLUDE ABCDEFGHIJKLM";
        assert_eq!(parse(&format!("{dialect} PANVALET COPYEXT\"cpy\""), long), (vec!["ITEM-TEN"], none.clone()));
        let (items, problems) = parse(&format!("TRUNCINC\"13\" {dialect} PANVALET"), long);
        assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("Missing copybook ABCDEFGHIJKLM"), "{problems:?}");
        let (items, problems) = parse(&format!("INC-FORMAT\"MAINFRAME\" {dialect} LIBRARIAN"), "-INC CB1");
        assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("INC-FORMAT\"MAINFRAME\""), "{problems:?}");
        let comment = "      *++INCLUDE CB4";
        assert_eq!(parse(&format!("{dialect} PANVALET COPYEXT\"cpy\""), comment), (vec!["ITEM-CB4"], none.clone()));
        assert_eq!(parse(&format!("NOPANVALET-INCLUDES-IN-COMMENTS {dialect} PANVALET"), comment), (vec![], none.clone()));
        assert_eq!(parse(&format!("PANVALET {dialect}"), comment), (vec![], none.clone()));
    }
    let (_, problems) = parse("P(BASIS) ENDP", "       BASIS CB1");
    assert!(problems.len() == 1 && problems[0].contains("statements of the edit control file"), "{problems:?}");
    // Level 1 ignores the statement, also one in lower case, which upper case only would make no -INC.
    assert_eq!(parse("LIBRARIAN\"1\"", "-inc CB1"), (vec![], none.clone()));
    let (items, problems) = parse("LIBRARIAN", "-inc CB1");
    assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("in upper case"), "{problems:?}");
    // The Language Reference has ++INCLUDE in column 8 (HRLHLHCOMP0I), the page of PANVALET in area A or B
    // (HRCDRHCDIR93): column 8 is taken, another column of a comment line refused.
    let (items, problems) = parse("PANVALET", "      *   ++INCLUDE CB4");
    assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("column 11"), "{problems:?}");
    // TRUNCINC does not tell whether it cuts an extension (HRCDRHCDIRCC).
    let (items, problems) = parse("PANVALET", "       ++INCLUDE ABCDEFGHIJK.cpy");
    assert!(items.is_empty() && problems.len() == 1 && problems[0].contains("whether the extension is cut"), "{problems:?}");
    // PANVALET with LIBRARIAN: a warning that the program is not compatible with the mainframe (HRCDRHCDIR93).
    let (items, problems) = parse("LIBRARIAN PANVALET", "-INC CB1");
    assert!(items == ["ITEM-CB1"] && problems.len() == 1 && problems[0].contains("not compatible with the mainframe"), "{problems:?}");
    std::fs::remove_dir_all(&dir).ok();
}

/// BASIS with a quoted file name, and INSERT after a sequence number in columns 1 to 6, in fixed
/// format: strict mode takes both with PREPROCESS(BASIS) (HRLHLHCOMP0D, HRLHLHCOMP0F;
/// VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0); after a $SET, not on the first line of an edit control file, the
/// preprocessor does not take them and says why (HRLHLHCOMP0C, 0D; tests/basis.rs for the mechanism), naming the statement.
#[test]
fn micro_focus_basis_and_insert_in_fixed_format_hrlhlhcomp0d() {
    for line in ["       BASIS \"CB1.cpy\"", "000100 INSERT 000200", "000100 BASIS \"CB1.cpy\""] {
        assert_eq!(directive_words(&format!("      $SET PREPROCESS(BASIS) ENDP\n{line}"), "MF"), [""; 0], "{line}");
        assert_ne!(directive_words(line, "MF"), [""; 0], "{line}");
        let source = format!(
            "      $SET P(BASIS) ENDP\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n{line}\n       01 AFTER-IT PIC X.\n       PROCEDURE DIVISION.\n           CONTINUE.\n"
        );
        let mf = Some(Dialect::from_name("MF").unwrap());
        let config = ParserConfig { preprocessing: true, strict: mf, dialect: mf, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        let statement = line.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ');
        let problems = &r.preprocessing_problems;
        assert!(
            problems.len() == 1 && problems[0].contains(&format!("not supported: {statement}, as BASIS, INSERT and DELETE are statements of the edit control file")),
            "{line}: {problems:?}"
        );
        assert!(r.tree.as_ref().is_some_and(|t| t.all_text().contains("AFTER-IT")), "{line}");
    }
}

/// The ++INCLUDE pages of Visual COBOL 12.0 still differ: column 8 (HETE0En8QamYlmViTKEfDA), area A or B
/// (J4cMXaAKOg3eOwXUuYa1dg). Column 8 is taken; another column, of a comment line or of program text in
/// area A or B, is refused with both page IDs, not read silently nor left as an unexplained error.
#[test]
fn micro_focus_include_column_of_visual_cobol_12_hete0en8() {
    let dir = std::env::temp_dir().join(format!("cobaltite-include-column-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("CB4.cpy"), "       01 ITEM-CB4 PIC X.\n").unwrap();
    for (line, column, valid) in [
        ("      *    ++INCLUDE CB4", 12, true),
        ("           ++INCLUDE CB4", 12, false),
        ("        ++INCLUDE CB4", 9, false),
        ("000100     ++INCLUDE CB4", 12, false),
    ] {
        let source = format!(
            "      $SET PANVALET\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n{line}\n       01 AFTER-IT PIC X.\n       PROCEDURE DIVISION.\n           CONTINUE.\n"
        );
        let mf = Some(Dialect::from_name("MF").unwrap());
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![dir.clone()], strict: mf, dialect: mf, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        let problems = &r.preprocessing_problems;
        assert!(problems.len() == 1 && problems[0].contains(&format!("++INCLUDE in column {column}")), "{line}: {problems:?}");
        assert!(problems[0].contains("HETE0En8QamYlmViTKEfDA") && problems[0].contains("J4cMXaAKOg3eOwXUuYa1dg"), "{problems:?}");
        assert!(!r.tree.as_ref().is_some_and(|t| t.all_text().contains("ITEM-CB4")), "{line}");
        assert_eq!(r.valid, valid, "{line}: {:?}", r.errors);
    }
    // Without PANVALET nothing is said of the column: the statement is not known then.
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
                  \x20      WORKING-STORAGE SECTION.\n           ++INCLUDE CB4\n       PROCEDURE DIVISION.\n           CONTINUE.\n";
    let mf = Some(Dialect::from_name("MF").unwrap());
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![dir.clone()], strict: mf, dialect: mf, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(source);
    assert!(r.preprocessing_problems.is_empty() && !r.valid, "{:?}", r.preprocessing_problems);
    std::fs::remove_dir_all(&dir).ok();
}

/// ++INCLUDE outside column 8 under PANVALET"1", which ignores the statement "that is, no error message
/// is generated" (J4cMXaAKOg3eOwXUuYa1dg of Visual COBOL 12.0): a comment line stays silent, as either
/// reading ends as nothing; program text is still refused, as the parse stops at it. In free format,
/// of which neither HETE0En8QamYlmViTKEfDA nor J4cMXaAKOg3eOwXUuYa1dg says anything, any column is refused.
#[test]
fn micro_focus_include_level_1_and_free_format_hete0en8() {
    let dir = std::env::temp_dir().join(format!("cobaltite-include-free-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("CB4.cpy"), "       01 ITEM-CB4 PIC X.\n").unwrap();
    let parse = |format: SourceFormat, set: &str, line: &str| {
        // In free format $SET starts the line.
        let indent = if format == SourceFormat::FREE { "" } else { "      " };
        let source = format!(
            "{indent}$SET {set}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
             \x20      WORKING-STORAGE SECTION.\n{line}\n       01 AFTER-IT PIC X.\n       PROCEDURE DIVISION.\n           CONTINUE.\n"
        );
        let mf = Some(Dialect::from_name("MF").unwrap());
        let config =
            ParserConfig { format, preprocessing: true, copybook_paths: vec![dir.clone()], strict: mf, dialect: mf, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(!r.tree.as_ref().is_some_and(|t| t.all_text().contains("ITEM-CB4")), "{set} {line}");
        (r.valid, r.preprocessing_problems)
    };
    assert_eq!(parse(SourceFormat::FIXED, "PANVALET\"1\"", "      *    ++INCLUDE CB4"), (true, vec![]));
    let (valid, problems) = parse(SourceFormat::FIXED, "PANVALET\"1\"", "           ++INCLUDE CB4");
    assert!(!valid && problems.len() == 1 && problems[0].contains("++INCLUDE in column 12"), "{problems:?}");
    let free = "not supported: ++INCLUDE in free format";
    for line in ["       ++INCLUDE CB4", "++INCLUDE CB4", "           ++INCLUDE CB4"] {
        let (_, problems) = parse(SourceFormat::FREE, "PANVALET", line);
        assert!(problems.len() == 1 && problems[0].contains(free), "{line:?}: {problems:?}");
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// How many warnings strict mode gives for a line in the working-storage section of a
/// program in fixed format, with the preprocessor.
fn directive_warnings(line: &str, dialect: &str) -> usize {
    directive_words(line, dialect).len()
}

/// How many warnings strict mode gives for a line before the identification division.
fn card_warnings(line: &str, dialect: &str) -> usize {
    let source = format!("{line}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           CONTINUE.\n");
    let strict = Some(Dialect::from_name(dialect).unwrap());
    let config = ParserConfig { preprocessing: true, strict, dialect: strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    r.warnings.len()
}

/// The words at which strict mode objects in a line as [`directive_warnings`] has it.
fn directive_words(line: &str, dialect: &str) -> Vec<String> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let source = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n\
         \x20      WORKING-STORAGE SECTION.\n{line}\n       PROCEDURE DIVISION.\n           CONTINUE.\n"
    );
    let strict = Some(Dialect::from_name(dialect).unwrap());
    let dialect = strict;
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![folder], strict, dialect, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    r.warnings.iter().map(|w| w.token.as_ref().map_or_else(|| w.to_string(), |t| t.text().to_string())).collect()
}

/// Directives which no page of Visual COBOL 8.0 has: it has $SET and $DISPLAY, and of
/// the ">>" ones only DEFINE, IF, ELSE, END-IF, EVALUATE, WHEN and END-EVALUATE.
#[test]
fn micro_focus_does_not_have_these_directives() {
    for line in [
        "       >>SOURCE FORMAT IS FIXED",
        "       >>TURN EC-ALL CHECKING ON",
        "       >>DISPLAY 'X'",
        "       >>CALLINT DLL",
        "      *CONTROL NOSOURCE",
    ] {
        assert_ne!(directive_warnings(line, "MF"), 0, "{line}");
    }
    // A card stands before the IDENTIFICATION DIVISION (PROCESS(CBL) statement, chapter 113 of the
    // Enterprise COBOL 6.4 Language Reference, p. 686); in a program CBL is a word.
    assert_ne!(card_warnings("       CBL APOST", "MF"), 0);
    assert_eq!(card_warnings("       CBL APOST", "IBM"), 0);
    assert_eq!(directive_warnings("       >>DEFINE X AS 1", "MF"), 0);
    // Since Visual COBOL 9.0, which has the level of 8.0.
    assert_eq!(directive_warnings("       >>JAVA-CALLABLE", "MF"), 0);
    assert_ne!(directive_warnings("       >>JAVA-CALLABLE", "MF:LEVEL-21"), 0);
}

/// Syntax of others which Micro Focus does not have, by the Language Reference of
/// Visual COBOL 8.0: one sample for each place.
#[test]
fn micro_focus_does_not_have_these() {
    let file = "INPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT F ASSIGN TO 'X' ORGANIZATION INDEXED RECORD KEY K.";
    let fd = "FILE SECTION. FD F. 01 R. 05 K PIC X(5).";
    let ws = "WORKING-STORAGE SECTION. 01 A PIC X(8). 01 N PIC 9(4). 01 B PIC 9(4).";
    let names = "CONFIGURATION SECTION. SPECIAL-NAMES.";
    let cases: [(String, String, &str); 35] = [
        (format!("{names} DECIMAL-POINT IS PERIOD."), ws.into(), "CONTINUE."),
        (format!("{names} LOCALE L IS 'ja_JP'."), ws.into(), "CONTINUE."),
        (format!("{names} ALPHABET AL FOR ALPHANUMERIC IS NATIVE."), ws.into(), "CONTINUE."),
        (format!("{names} CLASS CL IS 'A' THRU 'Z' IN AL."), ws.into(), "CONTINUE."),
        ("INPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT F ASSIGN TO 'X' PROCESSING MODE IS SEQUENTIAL.".into(), fd.into(), "CONTINUE."),
        ("INPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT F ASSIGN TO 'X' ACCESS MODE IS MANUAL.".into(), fd.into(), "CONTINUE."),
        (file.into(), "FILE SECTION. FD F RECORD IS R. 01 R. 05 K PIC X(5).".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 A PIC X(5) ALIGNED.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 T TYPEDEF STRONG. 05 F PIC X.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 A FLOAT-DECIMAL-34.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 A CONSTANT AS 5.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 78 K 5.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 A PIC X. 88 C VALUE 'A' OR 'B'.".into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 A PIC 9 OCCURS DYNAMIC CAPACITY IN C.".into(), "CONTINUE."),
        ("".into(), ws.into(), "COMPUTE N = B ^ 2."),
        ("".into(), ws.into(), "COMPUTE N ROUNDED MODE IS NEAREST-EVEN = B / 3."),
        ("".into(), ws.into(), "IF N IS BOOLEAN CONTINUE END-IF."),
        ("".into(), ws.into(), "MOVE FUNCTION CONCATENATE(A A) TO A."),
        ("".into(), ws.into(), "ACCEPT A FROM YYYYMMDD."),
        ("".into(), ws.into(), "DISPLAY A LINE PLUS 1."),
        ("".into(), ws.into(), "CALL 'X' RETURNING OMITTED."),
        ("".into(), ws.into(), "CONTINUE AFTER 1 SECONDS."),
        (file.into(), fd.into(), "DELETE F FILE."),
        (file.into(), fd.into(), "OPEN EXCLUSIVE INPUT F."),
        ("".into(), ws.into(), "PERFORM VARYING N FROM 1 UNTIL N > 3 CONTINUE END-PERFORM."),
        ("".into(), ws.into(), "PERFORM WITH TEST AFTER UNTIL EXIT EXIT PERFORM END-PERFORM."),
        (file.into(), fd.into(), "WRITE FILE F FROM A."),
        (file.into(), fd.into(), "START F FIRST."),
        ("".into(), ws.into(), "STOP RUN WITH ERROR STATUS 1."),
        ("".into(), ws.into(), "UNSTRING 'A,B' DELIMITED BY ',' INTO A N."),
        ("".into(), ws.into(), "SET LOCALE LC-ALL TO 'C'."),
        (format!("{names} SWITCH-0 IS S0 ON STATUS IS S0ON. DECIMAL-POINT IS COMMA."), ws.into(), "CONTINUE."),
        ("INPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT F ASSIGN TO 'X' FOR MULTIPLE REEL.".into(), fd.into(), "CONTINUE."),
        ("".into(), "WORKING-STORAGE SECTION. 01 C1 USAGE CURSOR.".into(), "CONTINUE."),
        ("".into(), ws.into(), "ACCEPT A WITH FORE 2."),
    ];
    for (environment, data, statements) in &cases {
        assert_ne!(micro_focus(environment, data, statements), [""; 0], "{statements} in {environment} {data}");
    }
}

/// JSON NULL of Micro Focus: INDICATING and IGNORING came with 11.0, level 24 ("They now also have NULL
/// support (see the INDICATING and IGNORING phrases, and extension of the CONVERTING phrase.)", What's
/// New of the release notes of Visual COBOL 11.0 for Eclipse); the English pages of JSON GENERATE and
/// JSON PARSE of 11.0 and 12.0 draw them (bo4qNheOXKz7ZQdSPlaI1g, 5REaL_eZtlBY1RU2381z3w of 12.0).
/// Level 23, that of 10.0, reports them.
#[test]
fn json_null_of_micro_focus_from_11_0() {
    let json = "WORKING-STORAGE SECTION. 01 A PIC X(80). 01 G. 05 F1 PIC X.";
    for statement in [
        "JSON GENERATE A FROM G INDICATING F1 IS JSON NULL USING 'Y' IN F1.",
        "JSON GENERATE A FROM G CONVERTING F1 TO JSON NULL USING SPACE.",
        "JSON PARSE A INTO G IGNORING JSON NULL FOR ALL.",
        "JSON PARSE A INTO G CONVERTING F1 FROM JSON NULL USING ZERO.",
    ] {
        let source = format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. {json}\nPROCEDURE DIVISION.\nMAIN.\n{statement}\n");
        assert_eq!(objections(&source, "MF:VC-11.0"), [""; 0], "{statement}");
        assert_eq!(objections(&source, "MF"), [""; 0], "{statement}");
        assert_ne!(objections(&source, "MF:VC-10.0"), [""; 0], "{statement}");
    }
}

/// The screen section of Micro Focus (HRLHLHPDF501): its own clauses, and none of the
/// phrases of ACCEPT and DISPLAY which it does not give to screen items.
#[test]
fn screen_items_of_micro_focus() {
    let screen = |entry: &str| {
        micro_focus("", &format!("WORKING-STORAGE SECTION. 01 A PIC X(5). 01 N PIC 99.\nSCREEN SECTION. 01 S1.\n{entry}"), "DISPLAY S1.")
    };
    let theirs = screen(
        "05 LINE 1 PIC X(5) USING A BEEP GRID LEFTLINE OVERLINE AUTO-SKIP NO-ECHO EMPTY-CHECK\n\
         LENGTH-CHECK ZERO-FILL PROMPT CHARACTER IS '_' SIZE 5.\n\
         05 LINE PLUS 1 COL NUMBER IS + 2 PIC 99 FROM N OCCURS 3 TIMES.\n05 LINE 3 VALUE 'X' ERASE EOL.",
    );
    assert_eq!(theirs, [""; 0]);
    // LINE or COLUMN without a value, the next line or column: ACUCOBOL-GT and Micro Focus, but
    // not GnuCOBOL. It takes no text, so it is reported at the word before it.
    let next = "05 LINE COLUMN VALUE 'X'.";
    assert_eq!(screen(next), [""; 0]);
    let gnucobol = format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION.\nSCREEN SECTION. 01 S1.\n{next}\nPROCEDURE DIVISION.\nDISPLAY S1.\n");
    assert_eq!(objections(&gnucobol, "GC"), ["LINE", "COLUMN"]);
    for entry in [
        "05 GLOBAL LINE 1 VALUE 'X'.",
        "05 LINE 1 VALUE ZERO.",
        "05 LINE MINUS 1 VALUE 'X'.",
        "05 LINE 1 COLUMNS 2 VALUE 'X'.",
        "05 LINE 1 VALUE 'X' ERASE.",
        "05 LINE 1 PIC X TO A BOLD.",
        "05 LINE 1 PIC X TO A OCCURS 3 INDEXED BY IX.",
    ] {
        assert_ne!(screen(entry), [""; 0], "{entry}");
    }
}

/// Managed COBOL of Micro Focus (HRLHLHPDFX03 to X14, HRLHLHPDF60M of Visual COBOL 8.0).
#[test]
fn types_of_micro_focus() {
    let class = |header: &str, body: &str| format!("{header}\n{body}\nEND CLASS C1.\n");
    let method = "METHOD-ID M1.\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD.";
    assert_eq!(objections(&class("CLASS-ID C1 FINAL PUBLIC.", method), "MF"), [""; 0]);
    assert_ne!(objections(&class("CLASS-ID C1 IS SEALED.", method), "MF"), [""; 0]);
    assert_ne!(objections(&class("CLASS-ID C1 OVERLOAD.", method), "MF"), [""; 0]);
    let condition = |not: &str, dialect: &str| {
        let body = format!(
            "METHOD-ID M1.\nDATA DIVISION. WORKING-STORAGE SECTION. 01 O OBJECT REFERENCE.\n\
             PROCEDURE DIVISION.\nIF O IS {not}INSTANCE OF C1 CONTINUE END-IF.\nGOBACK.\nEND METHOD."
        );
        objections(&class("CLASS-ID C1.", &body), dialect)
    };
    assert_eq!(condition("", "MF"), [""; 0]);
    // NOT INSTANCE OF from level 24: the JVM COBOL reference of 12.0 draws it (GUID-F5B0C316).
    assert_eq!(condition("NOT ", "MF"), [""; 0]);
    assert_ne!(condition("NOT ", "MF:LEVEL-22"), [""; 0]);
}

/// Syntax which needs words that only the directives OSVS, DOSVS and VSC2 reserve: Micro
/// Focus has it only with them (HRLHLHNOTN; the words are in HRLHLHARES01U005).
#[test]
fn micro_focus_has_these_with_the_words_of_ibm() {
    let with = |set: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO 'X'.\n\
             DATA DIVISION. FILE SECTION. FD F LABEL RECORDS ARE STANDARD. 01 R PIC X.\nWORKING-STORAGE SECTION. 01 A PIC X(8).\n\
             PROCEDURE DIVISION.\nMAIN.\n{statements}\n"
        );
        objections(&source, "MF")
    };
    let cases = [
        ("IF A = 'X' DISPLAY A OTHERWISE DISPLAY 'N'.", "OTHERWISE"),
        ("CLOSE F WITH DISP.", "DISP"),
        ("EXAMINE A TALLYING ALL 'X'.", "EXAMINE"),
        ("TRANSFORM A FROM 'X' TO 'Y'.", "TRANSFORM"),
        ("DISPLAY A. NOTE THAT THIS, 1 + 2, IS NOT CODE.", "NOTE"),
        ("NOTE ALL OF THIS IS A COMMENT. DISPLAY A.", "NOTE"),
        ("SERVICE RELOAD A.", "SERVICE"),
        ("WRITE R AFTER POSITIONING 1 LINES.", "POSITIONING"),
    ];
    for (statements, word) in cases {
        assert_eq!(with("", statements), [word], "{statements}");
        assert_eq!(with("$SET OSVS\n", statements), [""; 0], "{statements}");
    }
    // POSITIONING only after AFTER and with LINES (HRLHLHPDFC32IMG).
    assert_eq!(with("$SET OSVS\n", "WRITE R AFTER POSITIONING 1."), ["POSITIONING"]);
    assert_eq!(with("$SET OSVS\n", "WRITE R BEFORE POSITIONING 1 LINES."), ["POSITIONING"]);
    // DOSVS does not reserve DISP, VSC2"3" not EXAMINE; VSC2 alone is VSC2"4".
    assert_eq!(with("$SET DOSVS\n", "CLOSE F WITH DISP."), ["DISP"]);
    assert_eq!(with("$SET DOSVS\n", "EXAMINE A TALLYING ALL 'X'."), [""; 0]);
    assert_eq!(with("$SET VSC2\"2\"\n", "EXAMINE A TALLYING ALL 'X'."), [""; 0]);
    // OTHERWISE in IF (GUID-59F456BD) with OSVS, DOSVS and VSC2"1" or "2", which reserve it, and not
    // with VSC2"3".
    let otherwise = "IF A = 'X' DISPLAY A OTHERWISE DISPLAY 'N'.";
    for set in ["$SET DOSVS\n", "$SET VSC2\"1\"\n", "$SET VSC2\"2\"\n"] {
        assert_eq!(with(set, otherwise), [""; 0], "{set}");
    }
    assert_eq!(with("$SET VSC2\"3\"\n", otherwise), ["OTHERWISE"]);
    assert_eq!(with("$SET VSC2\"3\"\n", "EXAMINE A TALLYING ALL 'X'."), ["EXAMINE"]);
    assert_eq!(with("$SET VSC2\n", "SERVICE RELOAD A."), [""; 0]);
    // PASSWORD (HRLHLHPDF209) is reserved by VSC2"3" too.
    let password = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
                    INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO 'X' PASSWORD IS A.\n\
                    DATA DIVISION. FILE SECTION. FD F. 01 R PIC X.\nWORKING-STORAGE SECTION. 01 A PIC X(8).\n";
    assert_eq!(objections(password, "MF"), ["PASSWORD"]);
    assert_eq!(objections(&format!("$SET VSC2\"3\"\n{password}"), "MF"), [""; 0]);
    // OSVS sets NODOSVS, DIALECT"OSVS" sets OSVS and DIALECT"MF" NOOSVS.
    assert_eq!(with("$SET DOSVS OSVS\n", "CLOSE F WITH DISP."), [""; 0]);
    assert_eq!(with("$SET DIALECT\"OSVS\"\n", "CLOSE F WITH DISP."), [""; 0]);
    assert_eq!(with("$SET OSVS DIALECT\"MF\"\n", "CLOSE F WITH DISP."), ["DISP"]);
    // Parentheses can take the place of quotes (HRCDRHCDIR0X); the name of a constant is no directive.
    assert_eq!(with("$SET VSC2(2)\n", "EXAMINE A TALLYING ALL 'X'."), [""; 0]);
    assert_eq!(with("$SET VSC2(3)\n", "EXAMINE A TALLYING ALL 'X'."), ["EXAMINE"]);
    assert_eq!(with("$SET DIALECT(OSVS)\n", "CLOSE F WITH DISP."), [""; 0]);
    assert_eq!(with("$SET CONSTANT OSVS (1)\n", "CLOSE F WITH DISP."), ["DISP"]);
    // Syntax of OS/VS COBOL which needs no word that these directives reserve is there without
    // them: they only reserve words (HRLHLHNOTN). `= TO`, `> THAN`, `< THAN` (HRLHLHPDF60A), a
    // relation in the parentheses of an abbreviated condition (HRLHLHPDF60Q).
    for statements in [
        "IF A = TO 'X' DISPLAY A.",
        "IF A > THAN 'X' DISPLAY A.",
        "IF A < THAN 'X' DISPLAY A.",
        "IF A (= 'X' OR > 'Y') DISPLAY A.",
    ] {
        assert_eq!(with("", statements), [""; 0], "{statements}");
        assert_eq!(with("$SET OSVS\n", statements), [""; 0], "{statements}");
        let others = who("01 A PIC X(8).", statements);
        assert!(others.contains(&"IBM") && !others.contains(&"MF"), "{statements}: {others:?}");
    }
    // Micro Focus marks parentheses after a whole relation OSVS too, but IBM has them as well
    // (Enterprise COBOL 6.4 Language Reference, "Using parentheses" of abbreviated combined
    // relation conditions, rules 1 and 5), so neither objects.
    let after_a_relation = "IF A = 'X' AND (> 'Y' OR < 'Z') DISPLAY A.";
    assert_eq!(with("", after_a_relation), [""; 0]);
    let others = who("01 A PIC X(8).", after_a_relation);
    assert!(!others.contains(&"IBM") && !others.contains(&"MF"), "{others:?}");
    // Headers of sections and paragraphs without their periods (HRLHLHPDF601); DECLARATIVES and
    // END DECLARATIVES keep theirs, which the diagram draws outside any box.
    let periods = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
                   INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO 'X'.\n\
                   DATA DIVISION. FILE SECTION. FD F. 01 R PIC X.\nWORKING-STORAGE SECTION. 01 A PIC X(8).\n\
                   PROCEDURE DIVISION.\nDECLARATIVES.\nDS SECTION\nUSE AFTER ERROR PROCEDURE ON F.\n\
                   END DECLARATIVES.\nS SECTION\nFIRST-ONE\nDISPLAY A.\nSECOND-ONE DISPLAY A.\nSTOP RUN.\n";
    assert_eq!(objections(periods, "MF"), [""; 0]);
    let r = parse(periods, "MF");
    let tree = r.tree.unwrap();
    assert_eq!(count(&tree, "declarativeSection"), 1);
    assert_eq!(count(&tree, "section"), 1);
    assert_eq!(count(&tree, "paragraph"), 2);
    assert!(!objections(periods, "IBM").is_empty());
    // Others which have none of these do not get them. cobc 3.2 has no EXAMINE either.
    assert_eq!(who("01 A PIC X(8).", "EXAMINE A TALLYING ALL 'X'."), ["IBM", "ILE", "MF", "GC", "ACU", "RM", "TANDEM", "ISO"]);
    // Without these directives, the words are names.
    for word in ["NOTE", "OTHERWISE", "EXAMINE", "TRANSFORM", "DISP", "REMARKS"] {
        assert!(is_always_a_name(word, "MF"), "{word}");
    }
}

/// The window syntax of ACUCOBOL-GT, which Micro Focus has with PREPROCESS"window1"
/// (the book BKUIUIWNSY: BKUIUIWNSYS002, BKUIUIWNSY01IMG to 03IMG, BKUIUIWNSYS003F001 to F003 of
/// Visual COBOL 11.0). In fixed format, which the syntax needs (BKUIUIWNSYS004).
#[test]
fn micro_focus_has_the_window_syntax_with_window1() {
    let with = |set: &str, statements: &str| {
        let (valid, warnings) = window1_program(set, statements, SourceFormat::FIXED);
        assert!(valid, "{set}{statements}");
        warnings.into_iter().map(|(t, _)| t).collect::<Vec<_>>()
    };
    let window1 = "$SET PREPROCESS\"window1\" ENDP\n";
    for statements in [
        "DISPLAY WINDOW AT LINE NUMBER 3 AT COLUMN NUMBER 5 SIZE 20\n    LINES 4 ERASE POP-UP AREA IS S.",
        "DISPLAY WINDOW LINE 3 COL 5 BOXED SHADOW REVERSED\n    BOTTOM LEFT TITLE IS 'T' WITH NO SCROLL WITH NO WRAP.",
        "DISPLAY WINDOW FOREGROUND-COLOR IS 7\n    BACKGROUND-COLOUR 1 HIGHLIGHT.",
        "DISPLAY LINE AT LINE 2 AT COL 1 SIZE 10 CENTERED TITLE IS A.",
        "DISPLAY BOX AT LINE N AT COLUMN N SIZE 10 LINES 5\n    TOP RIGHT TITLE IS 'B'.",
        "CLOSE WINDOW S.",
        "ACCEPT A AT 0101 BEFORE TIME 500.",
    ] {
        assert_eq!(with(window1, statements), [""; 0], "{statements}");
        assert_ne!(with("", statements), [""; 0], "{statements}");
    }
    // WITH COLOR needs COLOR given to the preprocessor (BKUIUIWNSYS003F003).
    assert_eq!(with("$SET PREPROCESS(window1) COLOR ENDP\n", "DISPLAY WINDOW WITH COLOR 1031."), [""; 0]);
    // DIALECT"MF" in a later $SET leaves the preprocessor and its COLOR: PREPROCESS (HRCDRHCDIR56) is not in its
    // list (HRCDRHCDIRB7).
    for dialect in ["MF", "ROCKET"] {
        let set = format!("$SET PREPROCESS(window1) COLOR ENDP\n$SET DIALECT\"{dialect}\"\n");
        assert_eq!(with(&set, "DISPLAY WINDOW WITH COLOR 1031."), [""; 0], "{dialect}");
    }
}

/// Lines in fixed format: those which start with `$` or `-` have it in column 7, the others start in
/// column 8.
fn fixed_format(text: &str) -> String {
    text.lines().map(|l| if l.starts_with(['$', '-']) { format!("      {l}\n") } else { format!("       {l}\n") }).collect()
}

/// A program with these directives and statements, parsed in strict mode for Micro Focus: whether it
/// is valid, and the word and text of each warning.
fn window1_program(set: &str, statements: &str, format: SourceFormat) -> (bool, Vec<(String, String)>) {
    let text = format!(
        "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
         01 A PIC X(8). 01 S PIC X(10). 01 N PIC 99.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\n"
    );
    let source = if format == SourceFormat::FIXED { fixed_format(&text) } else { text };
    let strict = Dialect::from_name("MF");
    let config = ParserConfig { format, strict, dialect: strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    let warnings = r.warnings.iter().map(|w| (w.token.as_ref().map(|t| t.text().to_string()).unwrap_or_default(), w.text.clone())).collect();
    (r.valid, warnings)
}

/// "Each of the following statements must appear on a line by itself: DISPLAY WINDOW DISPLAY BOX
/// DISPLAY LINE CLOSE WINDOW EXIT PROGRAM" (BKUIUIWNSYS004 of Visual COBOL 11.0, uiwnsy of Server
/// Express 4.0 SP2). One may take more lines, as the page has literals continued in "any line which
/// includes a windowing statement"; the period ends the sentence and is no other text.
#[test]
fn micro_focus_window1_statements_alone_bkuiuiwnsys004() {
    let window1 = "$SET PREPROCESS\"window1\" ENDP\n";
    let objected = |statements: &str| {
        let (valid, warnings) = window1_program(window1, statements, SourceFormat::FIXED);
        assert!(valid, "{statements}");
        warnings
    };
    for statements in [
        "EXIT PROGRAM.",
        "CLOSE WINDOW S.\nEXIT PROGRAM.",
        "DISPLAY WINDOW LINE 3\n    SIZE 20.\nDISPLAY A AT 0101.",
        "IF N = 1\n    EXIT PROGRAM\nEND-IF.",
        "EXIT PROGRAM. *> the end",
    ] {
        assert_eq!(objected(statements), [], "{statements}");
    }
    for (statements, word, what) in [
        ("DISPLAY A. CLOSE WINDOW S.", "CLOSE", "CLOSE WINDOW"),
        ("CLOSE WINDOW S. DISPLAY A.", "CLOSE", "CLOSE WINDOW"),
        ("IF N = 1 EXIT PROGRAM END-IF.", "EXIT", "EXIT PROGRAM"),
        ("DISPLAY BOX AT LINE 1 SIZE 10\n    LINES 5. DISPLAY A.", "DISPLAY", "DISPLAY BOX"),
        ("DISPLAY LINE SIZE 10 DISPLAY A AT 0101.", "DISPLAY", "DISPLAY LINE"),
        ("DISPLAY A AT 0101 DISPLAY WINDOW SIZE 10.", "DISPLAY", "DISPLAY WINDOW"),
    ] {
        let warnings = objected(statements);
        assert_eq!(warnings.len(), 1, "{statements}: {warnings:?}");
        assert_eq!(warnings[0].0, word, "{statements}");
        assert!(warnings[0].1.contains(&format!("PREPROCESS\"window1\": {what} must be on a line by itself (BKUIUIWNSYS004)")), "{statements}: {warnings:?}");
    }
    // Without the window syntax EXIT PROGRAM can share its line.
    assert_eq!(window1_program("", "DISPLAY A. EXIT PROGRAM.", SourceFormat::FIXED).1, []);
}

/// "Alphanumeric literals must not be continued over the end of any line which includes a windowing
/// statement" (BKUIUIWNSYS004, uiwnsy of Server Express 4.0 SP2).
#[test]
fn micro_focus_window1_no_continued_literals_bkuiuiwnsys004() {
    let window1 = "$SET PREPROCESS\"window1\" ENDP\n";
    let title = format!("DISPLAY WINDOW BOXED TITLE IS 'A TITLE WHICH GOES ON{}\n-    'TO THE NEXT LINE'.", " ".repeat(20));
    let (valid, warnings) = window1_program(window1, &title, SourceFormat::FIXED);
    assert!(valid);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].1.contains("an alphanumeric literal must not be continued over the end of a line with DISPLAY WINDOW (BKUIUIWNSYS004)"), "{warnings:?}");
    // In another statement it can be.
    let display = format!("DISPLAY 'A TEXT WHICH GOES ON{}\n-    'TO THE NEXT LINE'.", " ".repeat(36));
    assert_eq!(window1_program(window1, &display, SourceFormat::FIXED).1, []);
}

/// "The windowing syntax is supported only for fixed format COBOL source" (BKUIUIWNSYS004, uiwnsy of
/// Server Express 4.0 SP2): free and variable format are reported, once, on their first word.
#[test]
fn micro_focus_window1_fixed_format_only_bkuiuiwnsys004() {
    let (valid, warnings) = window1_program("$SET PREPROCESS\"window1\" ENDP\n", "CLOSE WINDOW S.", SourceFormat::FREE);
    assert!(valid);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].0, "IDENTIFICATION");
    assert!(warnings[0].1.contains("the window syntax is supported only in fixed format, not in free format (BKUIUIWNSYS004)"), "{warnings:?}");
    let (valid, warnings) = window1_program("$SET PREPROCESS\"window1\" ENDP SOURCEFORMAT\"VARIABLE\"\n", "CLOSE WINDOW S.", SourceFormat::FIXED);
    assert!(valid);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].1.contains("not in variable format"), "{warnings:?}");
    // Free format without the window syntax is not reported.
    assert_eq!(window1_program("", "DISPLAY A.", SourceFormat::FREE).1, []);
}

/// "Column 73 must not be used within source programs which use windowing syntax, as this column is
/// always treated as being set to a space character" (BKUIUIWNSYS004, uiwnsy of Server Express 4.0
/// SP2), taken as written: any character but a space from column 73 on, sequence numbers too.
#[test]
fn micro_focus_window1_column_73_bkuiuiwnsys004() {
    let window1 = "$SET PREPROCESS\"window1\" ENDP\n";
    // The statement from column 8, so that what follows 65 characters is in column 73.
    let used = format!("{:<65}SEQ001", "CLOSE WINDOW S.");
    let (valid, warnings) = window1_program(window1, &used, SourceFormat::FIXED);
    assert!(valid);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].1.contains("column 73 and what follows must not be used, as column 73 is always taken as a space (BKUIUIWNSYS004)"), "{warnings:?}");
    let after = format!("{:<66}9", "CLOSE WINDOW S.");
    assert_eq!(window1_program(window1, &after, SourceFormat::FIXED).1.len(), 1);
    // Blank from column 73 on, and without the window syntax, nothing is said.
    let blank = format!("{:<65}{:8}", "CLOSE WINDOW S.", "");
    assert_eq!(window1_program(window1, &blank, SourceFormat::FIXED), (true, vec![]));
    assert_eq!(window1_program("", &format!("{:<65}SEQ001", "DISPLAY A."), SourceFormat::FIXED), (true, vec![]));
}

/// The limits are checked when PREPROCESS"window1" held at any point of the directives, also when a
/// later NOPREPROCESS ends it (BKUIUIWNSYS004); EXIT PROGRAM is no window syntax, so it is the only
/// objection here.
#[test]
fn micro_focus_window1_set_at_any_point_bkuiuiwnsys004() {
    let set = "$SET PREPROCESS\"window1\" ENDP\n$SET NOPREPROCESS\n";
    let (valid, warnings) = window1_program(set, "DISPLAY A. EXIT PROGRAM.", SourceFormat::FIXED);
    assert!(valid);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].1.contains("EXIT PROGRAM must be on a line by itself (BKUIUIWNSYS004)"), "{warnings:?}");
    assert_eq!(window1_program("$SET NOPREPROCESS\n", "DISPLAY A. EXIT PROGRAM.", SourceFormat::FIXED), (true, vec![]));
}

/// Without preprocessing COPY and REPLACE stay in the program, and are reported there, once each
/// (BKUIUIWNSYS004).
#[test]
fn micro_focus_window1_replacing_without_preprocessing_bkuiuiwnsys004() {
    let window1 = "$SET PREPROCESS\"window1\" ENDP\n";
    let statements = "CLOSE WINDOW S.\nCOPY SOME REPLACING ==X== BY ==Y==.\nREPLACE ==A== BY ==B==.";
    let (valid, warnings) = window1_program(window1, statements, SourceFormat::FIXED);
    assert!(valid);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings.iter().any(|(word, text)| word == "REPLACING" && text.contains("COPY REPLACING must not be used (BKUIUIWNSYS004)")), "{warnings:?}");
    assert!(warnings.iter().any(|(word, text)| word == "REPLACE" && text.contains("REPLACE must not be used (BKUIUIWNSYS004)")), "{warnings:?}");
    let without = "COPY SOME REPLACING ==X== BY ==Y==.\nREPLACE ==A== BY ==B==.";
    assert_eq!(window1_program("", without, SourceFormat::FIXED), (true, vec![]));
}

/// PREPROCESS"window1" and NOANS85 both from outside the source: reported once, on the first word,
/// as no directive of the source makes it so (BKUIUIWNSYS004).
#[test]
fn micro_focus_window1_ans85_from_outside_bkuiuiwnsys004() {
    let directives = Directives { outside: vec!["PREPROCESS\"window1\" ENDP NOANS85".to_string()], ..Default::default() };
    let strict = Some(Dialect::from_name("MF").unwrap().with_outside(&directives).unwrap());
    let config = ParserConfig { format: SourceFormat::FIXED, strict, dialect: strict, ..Default::default() };
    let text = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 S PIC X(10).\n\
                PROCEDURE DIVISION.\nMAIN.\nCLOSE WINDOW S.\n";
    let r = CobolParser::new(config).unwrap().parse_string(&fixed_format(text));
    assert!(r.valid, "{:?}", r.errors);
    let ans85: Vec<_> = r.warnings.iter().filter(|w| w.text.contains("ANS85 must not be unset, explicitly or implicitly (BKUIUIWNSYS004)")).collect();
    assert_eq!(ans85.len(), 1, "{:?}", r.warnings.iter().map(|w| &w.text).collect::<Vec<_>>());
    assert_eq!(ans85[0].token.as_ref().map(|t| t.text().to_string()).as_deref(), Some("IDENTIFICATION"));
}

/// The checks of the syntax diagrams parse without the checks of the layout (free format, column 73, alone on a
/// line, continued literals; BKUIUIWNSYS004): those of the directives and statements stay.
#[test]
fn micro_focus_window1_without_layout_checks_bkuiuiwnsys004() {
    let strict = Dialect::from_name("MF").map(|d| d.without_layout_checks());
    let config = ParserConfig { format: SourceFormat::FREE, strict, dialect: strict, ..Default::default() };
    let source = "$SET PREPROCESS\"window1\" ENDP\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
                  01 S PIC X(10).\nPROCEDURE DIVISION.\nMAIN.\nDISPLAY S. CLOSE WINDOW S.\nREPLACE ==A== BY ==B==.\n";
    let r = CobolParser::new(config).unwrap().parse_string(source);
    assert!(r.valid, "{:?}", r.errors);
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert!(texts[0].contains("REPLACE must not be used (BKUIUIWNSYS004)"), "{texts:?}");
    // With them, free format and CLOSE WINDOW after DISPLAY are reported too.
    assert_eq!(window1_program("$SET PREPROCESS\"window1\" ENDP\n", "DISPLAY S. CLOSE WINDOW S.", SourceFormat::FREE).1.len(), 2);
}

/// "You should not use COPY REPLACING or REPLACE statements" and "the ANS85 Compiler directive is
/// implied. You must not unset this directive either explicitly or implicitly" (BKUIUIWNSYS004,
/// uiwnsy of Server Express 4.0 SP2). DIALECT"OSVS" sets NOANS85 (HRCDRHCDIRB0 to BC).
#[test]
fn micro_focus_window1_no_replacing_and_ans85_bkuiuiwnsys004() {
    use cobaltite_grammars::dialects::Platform;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let warnings = |set: &str, data: &str, statements: &str| {
        let text = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             {data}\nPROCEDURE DIVISION.\nMAIN.\n{statements}\n"
        );
        // SOME.CPY is in upper case: on Windows the default COPYEXT takes it (HRCDRHCDIR27).
        let strict = Dialect::from_name("MF").map(|d| Dialect { platform: Some(Platform::Windows), ..d });
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![folder.clone()], strict, dialect: strict, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&fixed_format(&text));
        assert!(r.valid, "{:?}", r.errors);
        assert_eq!(r.preprocessing_problems, Vec::<String>::new());
        r.warnings.iter().map(|w| (w.token.as_ref().map(|t| t.text().to_string()).unwrap_or_default(), w.text.clone())).collect::<Vec<_>>()
    };
    let window1 = "$SET PREPROCESS\"window1\" ENDP\n";
    let copy = "01 G. COPY SOME.";
    let replacing = "01 G. COPY SOME REPLACING ==SOME-ITEM== BY ==X-ITEM==.";
    assert_eq!(warnings(window1, copy, "CLOSE WINDOW S."), []);
    assert_eq!(warnings("", replacing, "DISPLAY A."), []);
    let found = warnings(window1, replacing, "CLOSE WINDOW S.");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "REPLACING");
    assert!(found[0].1.contains("COPY REPLACING must not be used (BKUIUIWNSYS004)"), "{found:?}");
    let found = warnings(window1, "01 B PIC X.\nREPLACE ==B== BY ==A==.", "CLOSE WINDOW S.\nREPLACE OFF.");
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|(word, text)| word == "REPLACE" && text.contains("REPLACE must not be used (BKUIUIWNSYS004)")), "{found:?}");
    // NOANS85, explicitly or by DIALECT"OSVS", before or after the preprocessor: on the directive which
    // makes both hold.
    for set in [
        "$SET PREPROCESS\"window1\" ENDP NOANS85\n",
        "$SET NOANS85\n$SET PREPROCESS\"window1\" ENDP\n",
        "$SET DIALECT\"OSVS\"\n$SET PREPROCESS\"window1\" ENDP\n",
    ] {
        let found = warnings(set, copy, "CLOSE WINDOW S.");
        let ans85: Vec<_> = found.iter().filter(|(_, text)| text.contains("ANS85 must not be unset, explicitly or implicitly (BKUIUIWNSYS004)")).collect();
        assert_eq!(ans85.len(), 1, "{set}: {found:?}");
    }
    assert_eq!(warnings("$SET NOANS85\n$SET ANS85\n$SET PREPROCESS\"window1\" ENDP\n", copy, "CLOSE WINDOW S."), []);
    assert_eq!(warnings("$SET NOANS85\n", copy, "DISPLAY A."), []);
}

fn count(tree: &Rc<Tree>, name: &str) -> usize {
    usize::from(tree.name() == Some(name)) + tree.children().iter().map(|c| count(c, name)).sum::<usize>()
}

/// NOTE of OS/VS COBOL (HRLHLHPDFA05): as the first sentence of a paragraph, all of it is a
/// comment, up to what is in area A; elsewhere up to the period.
#[test]
fn notes_of_os_vs_cobol() {
    let source = "      $SET OSVS\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n\
                  \x20      PROCEDURE DIVISION.\n       FIRST-ONE.\n\
                  \x20          NOTE THIS PARAGRAPH IS A COMMENT. IT CAN HAVE\n\
                  \x20          ANYTHING, EVEN MOVE WITHOUT TO. OR IF.\n\
                  \x20      SECOND-ONE.\n\
                  \x20          DISPLAY 'X'. NOTE UP TO THE PERIOD. DISPLAY 'Y'.\n\
                  \x20          STOP RUN.\n";
    let strict = Dialect::from_name("MF");
    let config = ParserConfig { format: SourceFormat::FIXED, strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(source);
    assert!(r.valid, "{:?}", r.errors);
    assert_eq!(r.warnings.len(), 0, "{:?}", r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>());
    let tree = r.tree.unwrap();
    assert_eq!(count(&tree, "paragraph"), 2);
    assert_eq!(count(&tree, "notedParagraph"), 1);
    assert_eq!(count(&tree, "noteStatement"), 1);
    assert_eq!(count(&tree, "displayStatement"), 2);
    assert_eq!(count(&tree, "moveStatement"), 0);
}

/// What NOTE comments out has no literals: a quote in it, as in `DON'T`, starts none, so the
/// note ends at its period all the same (HRLHLHPDFA05), in fixed and free format.
#[test]
fn notes_with_quotes() {
    let fixed = "      $SET OSVS\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n\
                 \x20      PROCEDURE DIVISION.\n       FIRST-ONE.\n\
                 \x20          NOTE IT'S A COMMENT, WITHOUT A PERIOD AT THE END\n\
                 \x20      SECOND-ONE.\n\
                 \x20          DISPLAY 'X Y'. NOTE DON'T. DISPLAY \"IT'S\".\n\
                 \x20          NOTE \"HALF. DISPLAY 'Z'.\n\
                 \x20          STOP RUN.\n";
    let free = "$SET OSVS\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nFIRST-ONE.\n\
                NOTE IT'S A COMMENT.\nDISPLAY 'X Y'. NOTE DON'T. DISPLAY \"IT'S\".\nNOTE \"HALF. DISPLAY 'Z'.\nSTOP RUN.\n";
    for (source, format) in [(fixed, SourceFormat::FIXED), (free, SourceFormat::FREE)] {
        let strict = Dialect::from_name("MF");
        let config = ParserConfig { format, strict, dialect: strict, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(source);
        assert!(r.valid, "{:?}", r.errors);
        assert_eq!(r.warnings.len(), 0, "{:?}", r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>());
        let tree = r.tree.unwrap();
        // In free format there is no area A: NOTE as the first sentence only comments up to the
        // period, and DISPLAY 'X Y' is code.
        assert_eq!(count(&tree, "notedParagraph"), 1, "{source}");
        assert_eq!(count(&tree, "noteStatement"), 2, "{source}");
        assert_eq!(count(&tree, "displayStatement"), 3, "{source}");
        assert_eq!(count(&tree, "stopStatement"), 1, "{source}");
    }
}

/// The text of NOTE is split up before COPY and REPLACE look at it, so a COPY which follows a
/// note with a quote on its line is expanded.
#[test]
fn copy_after_a_note_with_a_quote() {
    use cobaltite_grammars::dialects::Platform;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let source = "      $SET OSVS\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n\
                  \x20      PROCEDURE DIVISION.\n       FIRST-ONE.\n\
                  \x20          DISPLAY 'X'. NOTE DON'T. COPY NOTED.\n\
                  \x20          STOP RUN.\n";
    // NOTED.CPY is in upper case: on Windows the default COPYEXT takes it (HRCDRHCDIR27).
    let strict = Dialect::from_name("MF").map(|d| Dialect { platform: Some(Platform::Windows), ..d });
    let config = ParserConfig { preprocessing: true, copybook_paths: vec![folder], strict, dialect: strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(source);
    assert!(r.valid, "{:?}", r.errors);
    assert_eq!(r.preprocessing_problems, Vec::<String>::new());
    let tree = r.tree.unwrap();
    assert_eq!(count(&tree, "noteStatement"), 1);
    assert_eq!(count(&tree, "displayStatement"), 2);
    assert_eq!(count(&tree, "stopStatement"), 1);
}


/// What DIALECT, MF and ANS85 do to the reserved words of Micro Focus: DIALECT"OSVS" sets NOMF,
/// NOANS85 and OSVS (HRCDRHCDIRBA), DIALECT"DOSVS" NOMF, NOANS85 and DOSVS
/// (GUID-890698BF-7D91-41D2-AFF6-356B10298198), DIALECT"VSC21" and "VSC22" NOMF and NOANS85
/// (HRCDRHCDIRBB), DIALECT"VSC23" and "VSC24" NOMF and ANS85 (HRCDRHCDIRBC). Which words each
/// reserves is in HRLHLHARES01U005; those of the standard of 1974 need no directive.
#[test]
fn micro_focus_without_its_own_words() {
    let with = |set: &str, data: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC X(8). 01 N PIC 9(4).\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    // EVALUATE is a word of Micro Focus and of the standard of 1985, but not of OS/VS COBOL.
    let evaluate = "01 EVALUATE PIC X.";
    assert_eq!(with("", evaluate, ""), ["EVALUATE"]);
    assert_eq!(with("$SET NOMF\n", evaluate, ""), ["EVALUATE"]);
    assert_eq!(with("$SET NOANS85\n", evaluate, ""), ["EVALUATE"]);
    assert_eq!(with("$SET NOMF NOANS85\n", evaluate, ""), [""; 0]);
    // NOMF is NOLANGLEVEL since Visual COBOL 11.0 (HRCDRHCDIR4E).
    assert_eq!(with("$SET NOLANGLEVEL NOANS85\n", evaluate, ""), [""; 0]);
    assert_eq!(with("$SET DIALECT\"OSVS\"\n", evaluate, ""), [""; 0]);
    assert_eq!(with("$SET DIALECT\"VSC22\"\n", evaluate, ""), ["EVALUATE"]);
    assert_eq!(with("$SET DIALECT\"VSC23\"\n", evaluate, ""), ["EVALUATE"]);
    assert_eq!(with("$SET DIALECT\"OSVS\" DIALECT\"MF\"\n", evaluate, ""), ["EVALUATE"]);
    // VSC2"3" sets ANS85 (HRCDRHCDIR76); DIALECT"ANS85" sets NOMF and ANS85 (HRCDRHCDIRB0).
    assert_eq!(with("$SET NOMF NOANS85 VSC2\"3\"\n", evaluate, ""), ["EVALUATE"]);
    assert_eq!(with("$SET NOANS85 DIALECT\"ANS85\"\n", evaluate, ""), ["EVALUATE"]);
    // INVOKE is only one of Micro Focus.
    assert_eq!(with("$SET DIALECT\"ANS85\"\n", "01 INVOKE PIC X.", ""), [""; 0]);
    // Those of OS/VS COBOL stay reserved, those of the standard of 1974 too: the column of
    // DOS/VS COBOL does not have OUTPUT, but that of 1974 does.
    let r = parse(&program("01 NOTE PIC X.", "STOP RUN.").replace("IDENTIFICATION", "$SET DIALECT\"OSVS\"\nIDENTIFICATION").replace("DATA DIVISION", "ENVIRONMENT DIVISION.\nDATA DIVISION"), "MF");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert_eq!(texts, ["NOTE is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24) with NOMF, NOANS85 and OSVS."]);
    assert_eq!(with("$SET DIALECT\"DOSVS\"\n", "01 OUTPUT PIC X.", ""), ["OUTPUT"]);
    // Syntax which needs a word that is no longer reserved is not there.
    let statement = "EVALUATE TRUE WHEN A = 'X' CONTINUE WHEN OTHER DISPLAY A END-EVALUATE.";
    assert_eq!(with("", "", statement), [""; 0]);
    assert_eq!(with("$SET DIALECT\"VSC23\"\n", "", statement), [""; 0]);
    // DIALECT"OSVS" sets FLAG"OSVS" too, and OS/VS COBOL has no EVALUATE.
    assert_eq!(with("$SET DIALECT\"OSVS\"\n", "", statement), ["EVALUATE", "EVALUATE", "TRUE", "CONTINUE", "OTHER", "END-EVALUATE"]);
    let r = parse(&program("", statement).replace("IDENTIFICATION", "$SET DIALECT\"VSC21\"\nIDENTIFICATION"), "MF");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert!(texts.is_empty(), "{texts:?}");
    let r = parse(&program("01 A PIC X.", "INITIALIZE A.").replace("IDENTIFICATION", "$SET NOMF NOANS85\nIDENTIFICATION"), "MF");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert_eq!(texts, ["INITIALIZE is no reserved word of Micro Focus with NOMF and NOANS85, so it cannot be used as one."]);
    // Not in the names of functions, which are not reserved, in what NOTE comments out, or in
    // what EXEC gives to a preprocessor.
    assert_eq!(with("$SET NOMF\n", "", "COMPUTE N = FUNCTION RANGE (1 2)."), [""; 0]);
    assert_eq!(with("$SET DIALECT\"OSVS\"\n", "", "NOTE EVALUATE THIS AS INITIALIZE. DISPLAY A."), [""; 0]);
    assert_eq!(with("$SET DIALECT\"OSVS\"\n", "", "EXEC SQL UPDATE T SET C = 1 END-EXEC."), [""; 0]);
}

/// The words which COBOL370, ENTCOBOL, MVS, OS390, SAA, ISO2002 and BS2000 reserve, by the columns
/// C370, ENT, MVS, OS390, SAA, I2 and BS of the table of reserved words (HRLHLHARES01U005), and
/// what DIALECT sets of them (HRCDRHCDIRB0 to BC).
#[test]
fn micro_focus_with_the_words_of_other_dialects() {
    let name = |set: &str, word: &str| {
        let source = program(&format!("01 {word} PIC X."), "STOP RUN.").replace("IDENTIFICATION", &format!("{set}\nIDENTIFICATION"));
        objections(&source.replace("DATA DIVISION", "ENVIRONMENT DIVISION.\nDATA DIVISION"), "MF")
    };
    for set in ["$SET ENTCOBOL", "$SET MVS", "$SET OS390", "$SET COBOL370", "$SET COBOL370\"1\""] {
        assert_eq!(name("", "INSERT"), [""; 0]);
        assert_eq!(name(set, "INSERT"), ["INSERT"], "{set}");
        assert_eq!(name(&format!("{set} NO{}", &set[5..].split('"').next().unwrap()), "INSERT"), [""; 0], "{set}");
    }
    assert_eq!(name("$SET SAA", "FORMAT"), ["FORMAT"]);
    assert_eq!(name("$SET ISO2002", "ALLOW"), ["ALLOW"]);
    assert_eq!(name("$SET BS2000", "CHECKING"), ["CHECKING"]);
    assert_eq!(name("", "CHECKING"), [""; 0]);
    // DIALECT sets them as its page lists: that of MF does not have NOMVS, that of ENTCOBOL has.
    assert_eq!(name("$SET DIALECT\"ENTCOBOL\"", "INSERT"), ["INSERT"]);
    assert_eq!(name("$SET DIALECT\"COBOL371\"", "INSERT"), ["INSERT"]);
    assert_eq!(name("$SET ENTCOBOL DIALECT\"MF\"", "INSERT"), [""; 0]);
    assert_eq!(name("$SET MVS DIALECT\"MF\"", "INSERT"), ["INSERT"]);
    assert_eq!(name("$SET MVS DIALECT\"ENTCOBOL\" NOENTCOBOL", "INSERT"), [""; 0]);
    assert_eq!(name("$SET DIALECT\"BS2000-OFFLOAD\"", "ALLOW"), ["ALLOW"]);
    assert_eq!(name("$SET DIALECT\"BS2000-OFFLOAD\"", "CHECKING"), ["CHECKING"]);
    // Micro Focus reserves the words of X/Open itself; without MF, XOPEN reserves them at both
    // its levels, as each word of the column XO has both (HRCDRHCDIR7E has the levels 3 and 4). The pages of DIALECT have NOXOPEN.
    assert_eq!(name("$SET NOMF", "CRT"), [""; 0]);
    assert_eq!(name("$SET NOMF XOPEN\"3\"", "CRT"), ["CRT"]);
    assert_eq!(name("$SET NOMF XOPEN", "CRT"), ["CRT"]);
    assert_eq!(name("$SET XOPEN DIALECT\"ANS85\"", "CRT"), [""; 0]);
    // MS without a level is MS"2", and IBM-MS and PC1 are MS"1": ZERO-FILL is of level 2 alone,
    // PROMPT of both. DG, which has no levels (HRCDRHCDIR2O), reserves no words, as the chapter on Data
    // General Interactive COBOL tells (HRLHLHDDGI01 of all versions here, lhddgi01 of Server
    // Express 4.0 SP2), and the key of the table names no directive for
    // its column DG (HRLHLHARES01U005). The pages of DIALECT have NOMS and NODG.
    for word in ["ZERO-FILL", "PROMPT", "XML"] {
        assert_eq!(name("$SET NOMF", word), [""; 0], "{word}");
    }
    assert_eq!(name("$SET NOMF MS", "ZERO-FILL"), ["ZERO-FILL"]);
    assert_eq!(name("$SET NOMF MS\"2\"", "PROMPT"), ["PROMPT"]);
    for set in ["MS\"1\"", "IBM-MS", "PC1"] {
        assert_eq!(name(&format!("$SET NOMF {set}"), "ZERO-FILL"), [""; 0], "{set}");
        assert_eq!(name(&format!("$SET NOMF {set}"), "PROMPT"), ["PROMPT"], "{set}");
    }
    assert_eq!(name("$SET NOMF MS NOPC1", "PROMPT"), [""; 0]);
    for set in ["$SET NOMF DG", "$SET NOMF DG NODG"] {
        assert_eq!(name(set, "XML"), [""; 0], "{set}");
    }
    assert_eq!(name("$SET MS DG DIALECT\"ANS85\"", "ZERO-FILL"), [""; 0]);
    let r = parse(
        &program("01 ALLOW PIC X.", "STOP RUN.").replace("IDENTIFICATION", "$SET DIALECT\"ISO2002\"\nIDENTIFICATION"),
        "MF",
    );
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert_eq!(texts, ["ALLOW is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24) with NOMF, NOANS85 and ISO2002."]);
}

/// MF"n" reserves the words of Micro Focus up to that level: the table gives JSON the level 19
/// and DECLARE 21 (HRLHLHARES01U005). Those of the standards stay.
#[test]
fn levels_of_micro_focus() {
    let with = |set: &str, data: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC X(8).\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let json = "01 JSON PIC X.";
    assert_eq!(with("", json, ""), ["JSON"]);
    assert_eq!(with("$SET MF\"19\"\n", json, ""), ["JSON"]);
    assert_eq!(with("$SET MF\"18\"\n", json, ""), [""; 0]);
    assert_eq!(with("$SET MFLEVEL(18)\n", json, ""), [""; 0]);
    assert_eq!(with("$SET LANGLEVEL\"18\"\n", json, ""), [""; 0]);
    assert_eq!(with("$SET MF\"18\" MF\"22\"\n", json, ""), ["JSON"]);
    // Levels 23 and 24 add CODEPAGE, CONDITION-VALUE and IGNORING in the table of 12.0, not JSON (HRCDRHCDIR4E).
    assert_eq!(with("$SET MF\"18\" MF\"23\"\n", json, ""), ["JSON"]);
    assert_eq!(with("$SET MF\"18\" LANGLEVEL\"24\"\n", json, ""), ["JSON"]);
    assert_eq!(with("$SET MF\"20\"\n", "01 DECLARE PIC X.", ""), [""; 0]);
    assert_eq!(with("$SET MF\"1\"\n", "01 EVALUATE PIC X.", ""), ["EVALUATE"]);
    let r = parse(&program("01 B PIC X.", "INITIALIZE B. JSON GENERATE A FROM B.").replace("IDENTIFICATION", "$SET MF\"18\"\nIDENTIFICATION"), "MF");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert_eq!(texts, ["JSON is no reserved word of Micro Focus with MF\"18\", so it cannot be used as one."]);
}

/// MF-OO: up to Net Express 4.0 the words of object orientation are reserved only with it. The
/// tables of Object COBOL 4.1, Net Express 3.0, 3.1 and 4.0 and Server Express 2.0 and 2.2 SP1
/// mark them "MFOO Word reserved as part of OO syntax when MFOO directive used" (`lrares`); the
/// directive is MF-OO, default NOMF-OO, and "MF-OO sets MF immediately" (cyadir of Object COBOL
/// 4.1). Server Express 4.0 SP2 and Net Express 5.0 give them levels (`lhares01`), as do 2.1 on.
#[test]
fn micro_focus_object_orientation_directive() {
    let with = |dialect: &str, set: &str, data: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             {data}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, dialect)
    };
    let self_item = "01 SELF PIC X.";
    assert_eq!(with("MF:NE-4.0", "", self_item), [""; 0]);
    assert_eq!(with("MF:NE-4.0", "$SET MF-OO\n", self_item), ["SELF"]);
    assert_eq!(with("MF:NE-4.0", "$SET MFOO\n", self_item), ["SELF"]);
    assert_eq!(with("MF:NE-4.0", "$SET MF-OO NOMF-OO\n", self_item), [""; 0]);
    // MF-OO sets MF: after NOMF the words of Micro Focus are back.
    assert_eq!(with("MF:NE-4.0", "$SET NOMF MF-OO\n", self_item), ["SELF"]);
    assert_eq!(with("MF:SX-4.0-SP1", "", self_item), ["SELF"]);
    assert_eq!(with("MF:SX-4.0-SP2", "", self_item), ["SELF"]);
    assert_eq!(with("MF:LEVEL-12", "", self_item), ["SELF"]);
    assert_eq!(with("MF", "", self_item), ["SELF"]);
    // MF without a level is MF"10" in Server Express 1.0 to 2.2 SP1 (cyadir), which does not have the words of level 11; so not
    // after DIALECT"MF", whose list has MF"11", nor in Net Express 3.0, whose book of directives was not found.
    for version in ["MF:SX-2.0", "MF:SX-2.2"] {
        assert_eq!(with(version, "", "01 METHOD PIC X."), ["METHOD"], "{version}");
        for set in ["$SET MF\n", "$SET MFLEVEL\n", "$SET LANGLEVEL\n", "$SET MF\"10\"\n"] {
            assert_eq!(with(version, set, "01 METHOD PIC X."), [""; 0], "{version} {set}");
        }
        assert_eq!(with(version, "$SET MF DIALECT\"MF\"\n", "01 METHOD PIC X."), ["METHOD"], "{version}");
    }
    assert_eq!(with("MF:NE-3.0", "$SET MF\n", "01 METHOD PIC X."), ["METHOD"]);
    // METHOD needs it in Object COBOL 4.1 but not in Net Express 3.0; INVOKE in 3.0 but not in 4.0.
    assert_eq!(with("MF:OC-4.1", "", "01 METHOD PIC X."), [""; 0]);
    assert_eq!(with("MF:OC-4.1", "$SET MF-OO\n", "01 METHOD PIC X."), ["METHOD"]);
    assert_eq!(with("MF:NE-3.0", "", "01 METHOD PIC X."), ["METHOD"]);
    assert_eq!(with("MF:NE-3.0", "", "01 INVOKE PIC X."), [""; 0]);
    assert_eq!(with("MF:NE-3.0", "$SET MF-OO\n", "01 INVOKE PIC X."), ["INVOKE"]);
    assert_eq!(with("MF:NE-4.0", "", "01 INVOKE PIC X."), ["INVOKE"]);
}

/// Micro Focus COBOL 3.2 (`MF:COBOL-3.2`, the compiler of 3.2J), level 10: "The default setting of the MF directive is
/// now MF(10)" ("COMPATIBILITY ISSUES IN RELEASE V3.2", release notes of 3.2, changes.1), and MF(10) is "9 plus
/// additional features in Micro Focus COBOL Version 3.2" (Appendix D of the Language Reference, Issue 14, April 1994,
/// HP's reprint for MPE/iX 5.0, language-reference-81 to -83). Its words are those of Appendix D with what changes.1
/// adds: TYPEDEF at MF(10), which Appendix D marks only as early release (ER), and the fourteen words of MFOO, among
/// them INVOKED (Appendix D: MFER). Not reserved, unlike Object COBOL 4.1: MODIFIED (not in Appendix D); COMP-6 and
/// COMPUTATIONAL-6 (ER; since 3.0 they need the directives COMP-6 and ADDRSV(COMP-6), changes.1 "V3.0"); AS and
/// CLASS-OBJECT, not among the words of MFOO.
#[test]
fn micro_focus_3_2_changes_1_and_mpe_appendix_d() {
    let v32 = Dialect::from_name("MF:COBOL-3.2").unwrap();
    assert_eq!(v32.micro_focus_level(), Some(10));
    assert_eq!(v32.full_title(), "Micro Focus COBOL 3.2 (MFLEVEL 10)");
    // MF:LEVEL-10 stays the latest product of level 10, Object COBOL 4.1.
    assert_eq!(Dialect::from_name("MF:LEVEL-10").unwrap().version, Some("OC-4.1"));
    let reserves = |dialect: &str, word: &str, outside: &[&str]| {
        let directives = Directives { outside: outside.iter().map(|d| d.to_string()).collect(), ..Default::default() };
        Dialect::from_name(dialect).unwrap().with_outside(&directives).unwrap().reserves(word).unwrap()
    };
    for word in ["TYPEDEF", "REPEATED", "OMITTED"] {
        assert!(reserves("MF:COBOL-3.2", word, &[]), "{word}");
    }
    for word in ["MODIFIED", "COMP-6", "COMPUTATIONAL-6"] {
        assert!(!reserves("MF:COBOL-3.2", word, &[]), "{word}");
        assert!(reserves("MF:OC-4.1", word, &[]), "{word}");
    }
    let mfoo = [
        "SELF", "SELFCLASS", "OOSTACKPTR", "SUPER", "FACTORY", "METHOD", "OBJECT", "INHERITING", "OBJECT-STORAGE",
        "PRIVATE", "PUBLIC", "INVOKE", "END-INVOKE", "INVOKED",
    ];
    for word in mfoo {
        assert!(!reserves("MF:COBOL-3.2", word, &[]), "{word}");
        assert!(reserves("MF:COBOL-3.2", word, &["MFOO"]), "{word}");
    }
    for word in ["AS", "CLASS-OBJECT"] {
        assert!(!reserves("MF:COBOL-3.2", word, &["MFOO"]), "{word}");
        assert!(reserves("MF:OC-4.1", word, &["MFOO"]), "{word}");
    }
    // TYPEDEF and REPEATED from MF(10), so not with MF(9), the level before 3.2.
    assert!(!reserves("MF:COBOL-3.2", "TYPEDEF", &["MF\"9\""]));
    assert!(!reserves("MF:COBOL-3.2", "REPEATED", &["MF\"9\""]));
    // COMP-6 with ADDRSV (changes.1, "V3.0").
    assert!(reserves("MF:COBOL-3.2", "COMP-6", &["ADDRSV\"COMP-6\""]));
    // In strict mode.
    let with = |set: &str, data: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             {data}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF:COBOL-3.2")
    };
    assert_eq!(with("", "01 MODIFIED PIC X."), [""; 0]);
    assert_eq!(with("", "01 INVOKED PIC X."), [""; 0]);
    assert_eq!(with("$SET MFOO\n", "01 INVOKED PIC X."), ["INVOKED"]);
    // USAGE COMP-6 needs ADDRSV(COMP-6) in 3.2 ("COMP-6 is now supported ... you need to set the following
    // directives: COMP-6 ADDRSV(COMP-6)", changes.1, V3.0): without it the word is not reserved, so its syntax is
    // not there. Object COBOL 4.1 reserves it at level 10.
    let comp6 = "01 N PIC 9(4) COMP-6.";
    assert_eq!(with("", comp6), ["COMP-6"]);
    assert_eq!(with("", "01 N PIC 9(4) USAGE COMPUTATIONAL-6."), ["COMPUTATIONAL-6"]);
    assert_eq!(with("$SET ADDRSV\"COMP-6\"\n", comp6), [""; 0]);
    let source = |set: &str| {
        format!("{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{comp6}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n")
    };
    assert_eq!(objections(&source(""), "MF:OC-4.1"), [""; 0]);
    let r = parse(&source(""), "MF:COBOL-3.2");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert_eq!(
        texts,
        ["COMP-6 is no reserved word of Micro Focus COBOL 3.2 (MFLEVEL 10), so it cannot be used as one: it is early release, reserved only with ADDRSV."]
    );
}

/// MF"n" chooses the words of the version's own table up to that level (HRCDRHCDIR4E); the
/// table is that of the version, so that the tables of 3.0 on, which date words back to levels
/// whose own products did not reserve them, do so with MF"13" too, and Enterprise Developer
/// 2.3, of level 18, does not. A level above that of the version is refused: no manual says
/// what it does.
#[test]
fn micro_focus_levels_within_a_version() {
    let at = |dialect: &str, level: u32, data: &str| {
        let source = format!(
            "$SET MF\"{level}\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             {data}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        let r = parse(&source, dialect);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>()
    };
    // The levels of the version at which the name is objected to as a reserved word.
    let reserved_at = |dialect: &str, data: &str| {
        let own = Dialect::from_name(dialect).unwrap().micro_focus_level().unwrap();
        (1..=own).filter(|l| at(dialect, *l, data).iter().any(|t| t.contains("reserved"))).collect::<Vec<u32>>()
    };
    let from = |first: u32, last: u32| (first..=last).collect::<Vec<u32>>();
    // The tables of 11.0 and 12.0 give JOINING 13 and GROUP-USAGE 14; 2.3 has neither.
    assert_eq!(reserved_at("MF", "01 JOINING PIC X."), from(13, 24));
    assert_eq!(reserved_at("MF", "01 GROUP-USAGE PIC X."), from(14, 24));
    assert_eq!(reserved_at("MF:VC-2.3", "01 JOINING PIC X."), [0u32; 0]);
    // 2.3 Update 1 and 2 take the table of 3.0 up to 18 (HRLHLHARES01U005 of ED23U1 and VC23U2): JOINING at 13,
    // ATTRIBUTE at 18, no TRANSACTION, and not JSON, which 3.0 reserves at 19.
    for version in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
        assert_eq!(reserved_at(version, "01 JOINING PIC X."), from(13, 18), "{version}");
        assert_eq!(reserved_at(version, "01 ATTRIBUTE PIC X."), [18], "{version}");
        assert_eq!(reserved_at(version, "01 TRANSACTION PIC X."), [0u32; 0], "{version}");
        assert_eq!(reserved_at(version, "01 JSON PIC X."), [0u32; 0], "{version}");
    }
    assert_eq!(reserved_at("MF:VC-2.3", "01 TRANSACTION PIC X."), from(7, 18));
    // BOOL is at 22 in the tables of 10.0 on, CODEPAGE at 23, IGNORING at 24 in those of 11.0 on; the
    // table of 9.0 has neither BOOL nor CODEPAGE.
    assert_eq!(reserved_at("MF:VC-12.0", "01 BOOL PIC X."), from(22, 24));
    assert_eq!(reserved_at("MF:VC-10.0", "01 BOOL PIC X."), from(22, 23));
    assert_eq!(reserved_at("MF:VC-10.0", "01 CODEPAGE PIC X."), [23]);
    assert_eq!(reserved_at("MF:VC-11.0", "01 IGNORING PIC X."), [24]);
    assert_eq!(reserved_at("MF:VC-10.0", "01 IGNORING PIC X."), [0u32; 0]);
    assert_eq!(reserved_at("MF:VC-9.0", "01 BOOL PIC X."), [0u32; 0]);
    // 2.3 reserves OBJECT-REFERENCE from 15, its last level; NAME is context-sensitive there,
    // not in 2.2 Update 1.
    assert_eq!(reserved_at("MF:VC-2.3", "01 OBJECT-REFERENCE PIC X."), from(15, 18));
    assert_eq!(reserved_at("MF:VC-2.2-U1", "01 NAME PIC X."), from(3, 17));
    assert_eq!(reserved_at("MF:VC-2.3", "01 NAME PIC X."), [0u32; 0]);
    // FORMAT (MF7) and the words of screens (MF3) by the tables of the products of level 12.
    assert_eq!(reserved_at("MF:NE-4.0", "01 FORMAT PIC X."), from(7, 12));
    assert_eq!(reserved_at("MF:NE-5.0", "01 FORMAT PIC X."), [0u32; 0]);
    assert_eq!(reserved_at("MF:NE-5.0", "01 AUTO PIC X."), from(3, 12));
    assert_eq!(reserved_at("MF:NE-4.0", "01 AUTO PIC X."), [0u32; 0]);
    // The names of SQL types: MF1 in Net Express 5.0.
    assert_eq!(reserved_at("MF:NE-5.0", "01 BLOB PIC X."), from(1, 12));
    // The words of object orientation: MF11 in Server Express 4.0 SP1, SELF MF10 in 4.0 SP2; NESTED
    // (MF12) from 4.0 SP1 on (lhares01 of the mirrors of 4.0 SP1 and SP2).
    assert_eq!(reserved_at("MF:SX-4.0-SP1", "01 SELF PIC X."), from(11, 12));
    assert_eq!(reserved_at("MF:SX-4.0-SP2", "01 SELF PIC X."), from(10, 12));
    assert_eq!(reserved_at("MF:SX-4.0-SP1", "01 NESTED PIC X."), from(12, 12));
    assert_eq!(reserved_at("MF:NE-4.0", "01 NESTED PIC X."), [0u32; 0]);
    // A level after that of the version: refused, as the command line and the backend parse.
    let refused = |dialect: &str, level: u32| {
        let source = format!("$SET MF\"{level}\"\n{}", program("01 A PIC X.", "STOP RUN."));
        let d = Some(Dialect::from_name(dialect).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict: d, dialect: d, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        r.errors.iter().map(|e| e.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(
        refused("MF:NE-4.0", 19),
        ["not supported: MF\"19\" with Micro Focus Net Express 4.0 (MFLEVEL 12), whose levels go up to 12: its manual does not say what a later level does"]
    );
    assert!(refused("MF:VC-9.0", 23)[0].contains("whose levels go up to 22"));
    assert_eq!(refused("MF:NE-4.0", 12), [""; 0]);
    assert_eq!(refused("MF", 24), [""; 0]);
}

/// SAA reserves the words of the column SAA of the table (HRLHLHARES01U005): FORMAT and
/// TRANSACTION, which Micro Focus does not reserve otherwise, at both levels, and RETURN-CODE,
/// which comes with MF"5", at level 2 only. SAA without a level is SAA"2" (HRCDRHCDIR97).
#[test]
fn words_of_saa() {
    let with = |set: &str, data: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC X(8).\n{data}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let format = "01 FORMAT PIC X.";
    assert_eq!(with("", format), [""; 0]);
    assert_eq!(with("$SET SAA\"1\"\n", format), ["FORMAT"]);
    assert_eq!(with("$SET SAA\n", "01 TRANSACTION PIC X."), ["TRANSACTION"]);
    assert_eq!(with("$SET SAA NOSAA\n", format), [""; 0]);
    assert_eq!(with("$SET SAA DIALECT\"MF\"\n", format), [""; 0]);
    let return_code = "01 RETURN-CODE PIC X.";
    assert_eq!(with("$SET MF\"4\"\n", return_code), [""; 0]);
    assert_eq!(with("$SET MF\"4\" SAA\"1\"\n", return_code), [""; 0]);
    assert_eq!(with("$SET MF\"4\" SAA\n", return_code), ["RETURN-CODE"]);
    let r = parse(&program(format, "STOP RUN.").replace("IDENTIFICATION", "$SET SAA\nIDENTIFICATION"), "MF");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert_eq!(texts, ["FORMAT is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24) with SAA\"2\"."]);
}

/// Directives from outside the source come before its `$SET`, and a file which `USE` names in
/// `$SET` is read in its place (GUID-BC811861, HHBUCHCOMP0A of Visual COBOL 8.0).
#[test]
fn directives_from_outside() {
    let folder = std::env::temp_dir().join(format!("cobaltite-outside-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("old.dir"), "& the words of level 18\nMF\"18\"\n").unwrap();
    let with = |outside: &[&str], set: &str, data: &str| {
        let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
        let directives = Directives::gather(&folder, None, None, &lines).unwrap();
        let strict = Some(Dialect::from_name("MF").unwrap().with_outside(&directives).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, dialect: strict, ..Default::default() };
        let source = format!("{set}{}", program(data, "STOP RUN."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?}", r.errors);
        r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect::<Vec<_>>()
    };
    let json = "01 JSON PIC X.";
    assert_eq!(with(&[], "", json), ["JSON"]);
    assert_eq!(with(&["USE\"old\""], "", json), [""; 0]);
    assert_eq!(with(&[], "$SET USE\"old\"\n", json), [""; 0]);
    // $SET comes after.
    assert_eq!(with(&["MF\"18\""], "$SET MF\"22\"\n", json), ["JSON"]);
    assert_eq!(with(&["NOMF NOANS85"], "", "01 EVALUATE PIC X."), [""; 0]);
    let _ = std::fs::remove_dir_all(&folder);
}

/// With IGNOREEXEC of Micro Focus the EXEC statements of the procedure division are comments
/// (GUID-BD48A3B0), from outside the source or after `$SET`, until NOIGNOREEXEC; those of the
/// data division stay.
#[test]
fn exec_statements_which_are_ignored() {
    fn count(tree: &Rc<Tree>, name: &str) -> usize {
        tree.children().iter().map(|c| usize::from(c.is_node_named(name)) + count(c, name)).sum()
    }
    let execs = |outside: &[&str], source: &str| {
        let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
        let directives = Directives::gather(&std::env::temp_dir(), None, None, &lines).unwrap();
        let dialect = Some(Dialect::from_name("MF").unwrap().with_outside(&directives).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, dialect, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(source);
        assert!(r.valid, "{:?}", r.errors);
        count(r.tree.as_ref().unwrap(), "execSQLStatement")
    };
    let source = |set: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.\nMAIN.\n\
             EXEC SQL COMMIT END-EXEC\nDISPLAY \"A\"\nEXEC SQL ROLLBACK END-EXEC.\nSTOP RUN.\n"
        )
    };
    assert_eq!(execs(&[], &source("")), 3);
    assert_eq!(execs(&[], &source("$SET IGNOREEXEC\n")), 1);
    assert_eq!(execs(&["IGNOREEXEC"], &source("")), 1);
    assert_eq!(execs(&["IGNOREEXEC"], &source("$SET NO-IGNOREEXEC\n")), 3);
    assert_eq!(execs(&[], &source("$SET CONSTANT IGNOREEXEC 1\n")), 3);
}

/// Names of SPECIAL-NAMES and of the screen section which are reserved words.
#[test]
fn reserved_words_as_special_names_and_screen_names() {
    let with = |special: &str, data: &str| {
        let source = format!(
            "$SET OSVS\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION. SPECIAL-NAMES. {special}\nDATA DIVISION. {data}\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        // Also with the dialect, where NOTE starts a comment in the procedure division only.
        let alone = objections(&source, "MF");
        assert_eq!(objections_as_the_dialect(&source, "MF"), alone, "{special} {data}");
        alone
    };
    let none = "WORKING-STORAGE SECTION. 01 A PIC X.";
    for special in [
        "CONSOLE IS NOTE.",
        "SWITCH-1 IS S1 ON STATUS IS NOTE.",
        "CLASS NOTE IS 'A'.",
        "SYMBOLIC CHARACTERS NOTE IS 66.",
        "ALPHABET NOTE IS STANDARD-1.",
    ] {
        assert_eq!(with(special, none), ["NOTE"], "{special}");
    }
    assert_eq!(with("CONSOLE IS CRT.", "SCREEN SECTION. 01 S. 05 NOTE LINE 1 COL 1 PIC X FROM 'A'."), ["NOTE"]);
    assert_eq!(with("CONSOLE IS CRT.", "WORKING-STORAGE SECTION. 01 NOTE PIC X."), ["NOTE"]);
}

/// A mnemonic name which is the name of a device is a name, and so no reserved word: PRINTER is
/// one from MF"3", CONSOLE from MF"1", and with DIALECT"OSVS" CONSOLE is, PRINTER not
/// (HRLHLHPDF205, HRLHLHCLANU005, HRLHLHARES01U005).
#[test]
fn reserved_words_as_mnemonic_names_of_devices() {
    let with = |set: &str, special: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION. SPECIAL-NAMES. {special}\nDATA DIVISION. WORKING-STORAGE SECTION. 01 A PIC X.\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    assert_eq!(with("", "SYSOUT IS PRINTER."), ["PRINTER"]);
    assert_eq!(with("", "SYSIN IS CONSOLE."), ["CONSOLE"]);
    assert_eq!(with("", "SYSOUT PRINTER."), ["PRINTER"]);
    assert_eq!(with("", "SYSLIST PRINTER."), ["PRINTER"]);
    assert_eq!(with("", "SYSOUT IS LISTING CONSOLE IS CRT."), [""; 0]);
    assert_eq!(with("$SET MF\"2\"\n", "SYSOUT IS PRINTER."), [""; 0]);
    assert_eq!(with("$SET DIALECT\"OSVS\"\n", "SYSOUT IS PRINTER."), [""; 0]);
    assert_eq!(with("$SET DIALECT\"OSVS\"\n", "SYSOUT IS CONSOLE."), ["CONSOLE"]);
}

/// FLAG with FLAGAS"S" or "E" makes what OS/VS COBOL, DOS/VS COBOL or VS COBOL II lacks an error, as
/// the boxes of the Language Reference tell (HRLHLHNOTN of Enterprise Developer 11.0); DIALECT"OSVS"
/// sets both (HRCDRHCDIRBA). Without FLAGAS, or with W or I, flags are no errors.
#[test]
fn flags_of_micro_focus() {
    let with = |set: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC 9. 01 B PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let if_end = "IF A = B MOVE A TO B END-IF.";
    assert_eq!(with("", if_end), [""; 0]);
    assert_eq!(with("$SET FLAG\"OSVS\"\n", if_end), [""; 0]);
    assert_eq!(with("$SET FLAG\"OSVS\" FLAGAS\"W\"\n", if_end), [""; 0]);
    assert_eq!(with("$SET FLAG\"OSVS\" FLAGAS\"S\"\n", if_end), ["END-IF"]);
    assert_eq!(with("$SET FLAG\"DOSVS\" FLAGAS\"E\"\n", if_end), ["END-IF"]);
    assert_eq!(with("$SET FLAG\"VSC2\" FLAGAS\"S\"\n", if_end), [""; 0]);
    assert_eq!(with("$SET FLAG\"OSVS\" FLAGAS\"S\" NOFLAG\n", if_end), [""; 0]);
    let evaluate = "EVALUATE A WHEN 1 CONTINUE END-EVALUATE.";
    assert_eq!(with("$SET FLAG\"OSVS\" FLAGAS\"S\"\n", evaluate), ["EVALUATE"]);
    assert_eq!(with("$SET FLAG\"VSC2\" FLAGAS\"S\"\n", evaluate), [""; 0]);
    // VS COBOL II 1.0 has neither ALSO in EVALUATE nor NOT phrases (HRCDRHCDIR76).
    let first = "$SET VSC2\"1\" FLAG\"VSC2\" FLAGAS\"S\"\n";
    assert_eq!(with(first, "EVALUATE A ALSO B WHEN 1 ALSO 2 CONTINUE END-EVALUATE."), ["ALSO", "ALSO"]);
    assert_eq!(with(first, "ADD 1 TO A NOT ON SIZE ERROR CONTINUE END-ADD."), ["NOT"]);
    assert_eq!(with("$SET FLAG\"VSC2\" FLAGAS\"S\"\n", "ADD 1 TO A NOT ON SIZE ERROR CONTINUE END-ADD."), [""; 0]);
    // Micro Focus alone has UNEQUAL, OS/VS COBOL alone ARE, and the standard of 1985 >=.
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    assert_eq!(with(vsc2, "IF A UNEQUAL B STOP RUN."), ["UNEQUAL"]);
    assert_eq!(with(vsc2, "IF A ARE EQUAL TO B STOP RUN."), ["ARE"]);
    assert_eq!(with(osvs, "IF A ARE EQUAL TO B STOP RUN."), [""; 0]);
    assert_eq!(with(osvs, "IF A >= B STOP RUN."), [">"]);
    assert_eq!(with(vsc2, "IF A NOT >= B STOP RUN."), ["NOT"]);
    assert_eq!(with(vsc2, "IF A IS ZEROS STOP RUN."), ["ZEROS"]);
    assert_eq!(with(osvs, "PERFORM WITH TEST AFTER UNTIL A = B ADD 1 TO A END-PERFORM."), ["WITH"]);
    assert_eq!(with(vsc2, "PERFORM UNTIL EXIT ADD 1 TO A END-PERFORM."), ["EXIT"]);
    assert_eq!(with(osvs, "ON 2 DISPLAY A."), [""; 0]);
    assert_eq!(with(vsc2, "ON 2 DISPLAY A."), ["ON"]);
    // BY CONTENT is VS COBOL II, BY VALUE and a literal BY REFERENCE Micro Focus.
    assert_eq!(with(osvs, "CALL \"P\" USING BY CONTENT A."), ["BY"]);
    assert_eq!(with(vsc2, "CALL \"P\" USING BY CONTENT A \"X\"."), [""; 0]);
    assert_eq!(with(vsc2, "CALL \"P\" USING BY VALUE A."), ["BY"]);
    assert_eq!(with(vsc2, "CALL \"P\" USING A \"X\"."), ["\"X\""]);
    // What comes last without DELIMITED, CONVERTING and more phrases are of 1985.
    assert_eq!(with(osvs, "STRING A B DELIMITED SIZE INTO B."), [""; 0]);
    assert_eq!(with(osvs, "STRING A DELIMITED SIZE B INTO B."), ["B"]);
    assert_eq!(with(osvs, "INSPECT A CONVERTING \"1\" TO \"2\"."), ["CONVERTING"]);
    assert_eq!(with(osvs, "INSPECT A TALLYING B FOR ALL \"1\" ALL \"2\"."), ["ALL"]);
    assert_eq!(with(vsc2, "INSPECT A TALLYING B FOR ALL \"1\" ALL \"2\"."), [""; 0]);
    // Micro Focus alone: EXIT PERFORM, SET TO FALSE, COMMIT and partial expressions.
    assert_eq!(with(vsc2, "EXIT PERFORM."), ["PERFORM"]);
    assert_eq!(with(vsc2, "SET A TO FALSE."), ["FALSE"]);
    assert_eq!(with(vsc2, "COMMIT."), ["COMMIT"]);
    assert_eq!(with(vsc2, "EVALUATE A WHEN > 1 CONTINUE END-EVALUATE."), [">"]);
    assert_eq!(with(vsc2, "EVALUATE A WHEN 1 CONTINUE END-EVALUATE."), [""; 0]);
    let r = parse(&program("01 A PIC 9. 01 B PIC 9.", "IF A = B MOVE A TO B END-IF.").replace("IDENTIFICATION", "$SET DIALECT\"OSVS\"\nIDENTIFICATION"), "MF");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert!(texts.iter().any(|t| t == "END-IF: Micro Focus with FLAG\"OSVS\" and FLAGAS\"S\" does not take this if statement, as OSVS does not have it."), "{texts:?}");
}

/// "A nonnumeric literal can be enclosed in parentheses" in a relation condition, boxed OSVS VSC2 and
/// not MF (HRLHLHPDF60A, of every version: docs/dialects/compatibility-notes/README.md, Note 22), on either side, as the rule
/// names none. It needs no word, so it is there without a directive (HRLHLHNOTN); FLAG reports it
/// only for the dialects which have neither icon: ANS85 and ISO2002. COBOL370, OS390 and ENTCOBOL
/// have all that is boxed VSC2 (HRLHLHNOTN), and MF every icon.
#[test]
fn literals_in_parentheses_in_relations() {
    let with = |set: &str, statement: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 X PIC X(4).\nPROCEDURE DIVISION.\nMAIN.\n{statement}\nSTOP RUN.\n"
        );
        let r = parse(&source, "MF");
        assert!(!skipped_statement(r.tree.as_ref().unwrap()), "{set}{statement}");
        objections(&source, "MF")
    };
    for statement in ["IF X = ('A') DISPLAY X.", "IF ('A') = X DISPLAY X.", "IF ('A') NOT = ('B') DISPLAY X."] {
        assert_eq!(with("", statement), [""; 0], "{statement}");
        for flag in ["OSVS", "VSC2", "COBOL370", "OS390", "ENTCOBOL", "MF"] {
            assert_eq!(with(&format!("$SET FLAG\"{flag}\" FLAGAS\"S\"\n"), statement), [""; 0], "{flag}: {statement}");
        }
        for flag in ["ANS85", "ISO2002"] {
            assert!(!with(&format!("$SET FLAG\"{flag}\" FLAGAS\"S\"\n"), statement).is_empty(), "{flag}: {statement}");
        }
    }
    // Two objects in parentheses are an abbreviated combined condition, which all have.
    assert_eq!(with("$SET FLAG\"ANS85\" FLAGAS\"S\"\n", "IF X = ('A' OR 'B') DISPLAY X."), [""; 0]);
}

/// FLAG of the other dialects which have icons on the boxes of the Language Reference (HRLHLHNOTN
/// of Enterprise Developer 11.0): ANS85 has what has the icon ANS85; COBOL370, OS390 and ENTCOBOL
/// have that, VSC2 and their own, each that of the one before it; ISO2002 has ANS85 and ISO2002;
/// MF has all ("solely for your COBOL environment you can use any feature", lrfrnt of Net Express 4.0).
/// The header of the procedure division and FLAG: RETURNING is boxed ENT, VSC2, OSVS and OS390 in
/// format 1 and ISO2002, MF, NET and JVM by its rule (GUID-429DB6B2), so of these only FLAG"ANS85"
/// reports it (the spec GUID-429DB6B2 in tests/diagrams/mf pins the same); GIVING in place of USING has only NET and JVM
/// (GUID-A39F9673), so FLAG of a dialect reports it; FLAG"MF" has every icon of HRLHLHNOTN, NET
/// and JVM too, and takes it.
#[test]
fn flags_of_micro_focus_in_the_header_of_the_procedure_division() {
    let with = |flag: &str, header: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. LINKAGE SECTION.\n\
             01 A PIC 9. 01 B PIC 9.\nPROCEDURE DIVISION {header}.\nMAIN.\nEXIT PROGRAM.\n"
        );
        objections(&source, "MF")
    };
    let all = ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"];
    for flag in all {
        assert_eq!(with(flag, "USING A RETURNING B"), if flag == "ANS85" { vec!["RETURNING"] } else { vec![] }, "{flag}");
        assert_eq!(with(flag, "GIVING A").is_empty(), flag == "MF", "{flag}");
    }
}

#[test]
fn flags_of_micro_focus_by_icons() {
    let with = |flag: &str, statements: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC 9. 01 B PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let all = ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"];
    for flag in all {
        // The standard of 1985 is in all of them.
        assert_eq!(with(flag, "IF A >= B MOVE A TO B END-IF."), [""; 0], "{flag}");
        assert_eq!(with(flag, "EVALUATE A WHEN 1 CONTINUE END-EVALUATE."), [""; 0], "{flag}");
    }
    let flagged = |statements: &str| all.into_iter().filter(|f| !with(f, statements).is_empty()).collect::<Vec<_>>();
    // OS/VS COBOL alone has ARE in a relation.
    assert_eq!(flagged("IF A ARE EQUAL TO B STOP RUN."), ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"]);
    assert_eq!(with("ANS85", "IF A ARE EQUAL TO B STOP RUN."), ["ARE"]);
    // Micro Focus alone has UNEQUAL.
    assert_eq!(flagged("IF A UNEQUAL B STOP RUN."), ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"]);
    // BY VALUE in CALL has COB370, XOPEN and MF.
    assert_eq!(flagged("CALL \"P\" USING BY VALUE A."), ["ANS85", "ISO2002"]);
    // SET TO FALSE has ENT, ISO2002 and MF.
    assert_eq!(flagged("SET A TO FALSE."), ["ANS85", "COBOL370", "OS390"]);
    // EQUAL for = in COMPUTE has OSVS, VSC2 and MF.
    assert_eq!(flagged("COMPUTE A EQUAL B."), ["ANS85", "ISO2002"]);
    // DIALECT"MF" sets NOFLAG and NOFLAGAS (HRCDRHCDIRB7), DIALECT"ANS85" too (HRCDRHCDIRB0); a FLAG after it counts.
    let unequal = |set: &str| {
        let source = format!(
            "$SET {set}\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC 9. 01 B PIC 9.\nPROCEDURE DIVISION.\nMAIN.\nIF A UNEQUAL B STOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let flag = "FLAG\"ANS85\" FLAGAS\"S\"";
    assert_eq!(unequal(flag), ["UNEQUAL"]);
    // DIALECT"ANS85" ends the flags too: the same as without them.
    assert_eq!(unequal(&format!("{flag} DIALECT\"ANS85\"")), unequal("DIALECT\"ANS85\""));
    for dialect in ["MF", "ROCKET"] {
        assert_eq!(unequal(&format!("{flag} DIALECT\"{dialect}\"")), [""; 0], "{dialect}");
        assert_eq!(unequal(&format!("DIALECT\"{dialect}\" {flag}")), ["UNEQUAL"], "{dialect}");
    }
    // Flags are no errors without FLAGAS"S" or "E".
    let source = program("01 A PIC 9. 01 B PIC 9.", "IF A UNEQUAL B STOP RUN.").replace("IDENTIFICATION", "$SET FLAG\"ANS85\" FLAGAS\"W\"\nIDENTIFICATION");
    assert_eq!(objections(&source, "MF"), [""; 0]);
    let r = parse(&program("01 A PIC 9. 01 B PIC 9.", "IF A UNEQUAL B STOP RUN.").replace("IDENTIFICATION", "$SET FLAG\"ISO2002\" FLAGAS\"E\"\nIDENTIFICATION"), "MF");
    let texts: Vec<_> = r.warnings.iter().map(|w| w.text.clone()).collect();
    assert!(texts.iter().any(|t| t.starts_with("UNEQUAL: Micro Focus with FLAG\"ISO2002\" and FLAGAS\"E\" does not take this ") && t.ends_with(", as ISO2002 does not have it.")), "{texts:?}");
}

/// FLAG"ANS74" flags all that is boxed, as what has no box is of the standard of 1974
/// (HRLHLHNOTN); BS2000 and MVS are dialects of FLAG too, but have no icons, so nothing is
/// flagged for them (HRCDRHCDIR39 of Visual COBOL 11.0).
#[test]
fn flags_of_micro_focus_for_the_standard_of_1974() {
    let with = |flag: &str, statements: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
             SOURCE-COMPUTER. X. OBJECT-COMPUTER. X.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC 9. 01 B PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    assert_eq!(with("ANS74", "IF A EQUAL TO B MOVE A TO B."), [""; 0]);
    // The boxes of ANS85 and OSVS, ANS85 and the IBM dialects, which no mark had (GUID-49AC93D0,
    // HRLHLHPDF913IMG).
    assert_eq!(with("ANS74", "IF A EQUAL TO B THEN MOVE A TO B."), ["THEN"]);
    assert_eq!(with("ANS74", "MAIN-2. GO TO."), ["TO"]);
    for flag in ["ANS85", "COBOL370", "ISO2002", "OSVS"] {
        assert_eq!(with(flag, "IF A EQUAL TO B THEN MOVE A TO B. MAIN-2. GO TO."), [""; 0], "{flag}");
    }
    // The configuration section, its paragraphs and their entries left out (GUID-D063F048,
    // HRLHLHPDF203IMG, HRLHLHDEBU01IMG): ANS85 and OSVS.
    let environment = |flag: &str, environment: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n{environment}\n\
             DATA DIVISION. WORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let full = "CONFIGURATION SECTION. SOURCE-COMPUTER. X WITH DEBUGGING MODE. OBJECT-COMPUTER. X.";
    assert_eq!(environment("ANS74", full), [""; 0]);
    assert_eq!(environment("ANS74", ""), ["."]);
    assert_eq!(environment("ANS74", "CONFIGURATION SECTION. OBJECT-COMPUTER. X."), ["."]);
    assert_eq!(environment("ANS74", "CONFIGURATION SECTION. SOURCE-COMPUTER. X."), ["."]);
    assert_eq!(environment("ANS74", "CONFIGURATION SECTION. SOURCE-COMPUTER. OBJECT-COMPUTER."), [".", "."]);
    for flag in ["ANS85", "COBOL370", "ISO2002", "OSVS", "VSC2"] {
        assert_eq!(environment(flag, ""), [""; 0], "{flag}");
        assert_eq!(environment(flag, "CONFIGURATION SECTION. SOURCE-COMPUTER. OBJECT-COMPUTER."), [""; 0], "{flag}");
    }
    assert_eq!(with("ANS74", "EVALUATE A WHEN 1 CONTINUE END-EVALUATE."), ["EVALUATE"]);
    assert_eq!(with("ANS74", "IF A UNEQUAL B STOP RUN."), ["UNEQUAL"]);
    for flag in ["BS2000", "MVS", "bs2000"] {
        assert_eq!(with(flag, "IF A UNEQUAL B STOP RUN."), [""; 0], "{flag}");
    }
}

/// FLAGSTD of Micro Focus with FLAGAS"S" (HRCDRHCDIR3E): the optional modules of the standard of
/// 1985 which the string does not name, their level 2 elements under level 1, its obsolete
/// elements with O, and what is no part of it (Appendix C of ANSI X3.23-1985, and the element
/// tables of its modules).
#[test]
fn flags_of_micro_focus_by_the_standard_of_1985() {
    let with = |levels: &str, computer: &str, procedure: &str| {
        let source = format!(
            "$SET FLAGSTD\"{levels}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
             SOURCE-COMPUTER. X{computer}.\nOBJECT-COMPUTER. X. SPECIAL-NAMES. CONSOLE IS C.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC 9. 01 B PIC 9.\nPROCEDURE DIVISION.\n{procedure}\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    assert_eq!(with("H", "", "START-0. IF A EQUAL TO B THEN MOVE A TO B ELSE GO TO MAIN."), [""; 0]);
    // Statements before the first paragraph are Micro Focus.
    assert_eq!(with("H", "", "MOVE A TO B."), ["MOVE"]);
    // Obsolete elements only with O.
    let alter = "START-1. GO TO MAIN. START-2. ALTER START-1 TO PROCEED TO MAIN.";
    assert_eq!(with("H", "", alter), [""; 0]);
    assert_eq!(with("H O", "", alter), ["ALTER"]);
    assert_eq!(with("H O", "", "START-1. GO TO."), ["TO"]);
    // Debug: WITH DEBUGGING MODE and USE FOR DEBUGGING on procedures are level 1, on identifiers 2.
    let debugging = |on: &str| format!("DECLARATIVES. D SECTION. USE FOR DEBUGGING ON {on}. D-1. EXIT. END DECLARATIVES. M SECTION.");
    assert_eq!(with("H", " WITH DEBUGGING MODE", ""), ["WITH"]);
    assert_eq!(with("H D1", " WITH DEBUGGING MODE", &debugging("ALL PROCEDURES")), [""; 0]);
    assert_eq!(with("H", "", &debugging("ALL PROCEDURES")), ["FOR"]);
    assert_eq!(with("H D1", "", &debugging("ALL REFERENCES OF A")), ["ALL"]);
    assert_eq!(with("H D2", "", &debugging("ALL REFERENCES OF A")), [""; 0]);
    assert_eq!(with("H D2 O", "", &debugging("ALL PROCEDURES")), ["FOR"]);
    // Segmentation: segment numbers are level 1, SEGMENT-LIMIT level 2.
    let segment = "M SECTION 60.";
    assert_eq!(with("H", "", segment), ["60"]);
    assert_eq!(with("H S1", "", segment), [""; 0]);
    // Report Writer.
    assert_eq!(with("H", "", "START-0. INITIATE R."), ["INITIATE"]);
    assert_eq!(with("H R", "", "START-0. INITIATE R."), [""; 0]);
    // Not of the standard: a second program in the source (HRLHLHPDF101).
    let two = "$SET FLAGSTD\"H\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nPROCEDURE DIVISION.\nMAIN. STOP RUN.\nEND PROGRAM P.\n\
               IDENTIFICATION DIVISION. PROGRAM-ID. Q.\nPROCEDURE DIVISION.\nMAIN. STOP RUN.\nEND PROGRAM Q.\n";
    assert_eq!(objections(two, "MF"), ["IDENTIFICATION"]);
    assert_eq!(objections(&two.replace("FLAGAS\"S\"", "FLAGAS\"W\""), "MF"), [""; 0]);
    // The intermediate subset: level 1 of the required modules (1.5.1 of the standard; the tables
    // of the elements of each module). The high subset has all of these.
    let level2 = [
        ("COMPUTE A = B + 1.", vec!["COMPUTE"]),
        ("IF A + 1 > B CONTINUE.", vec!["+"]),
        ("IF A > -1 CONTINUE.", vec![]),
        ("IF A = 1 AND B = 2 CONTINUE.", vec!["AND"]),
        ("IF A = 1 OR 2 CONTINUE.", vec!["OR"]),
        ("IF NOT A = 1 CONTINUE.", vec!["NOT"]),
        ("IF A NOT = 1 CONTINUE.", vec![]),
        ("IF A POSITIVE CONTINUE.", vec!["A"]),
        ("MOVE ALL \"*\" TO A.", vec!["ALL"]),
        ("MOVE A OF B TO B.", vec!["OF"]),
        ("MOVE A(1:1) TO B.", vec!["("]),
        ("MOVE CORRESPONDING A TO B.", vec!["CORRESPONDING"]),
        ("ACCEPT A FROM DATE.", vec!["A"]),
        ("DISPLAY A UPON C.", vec!["UPON"]),
        ("DISPLAY A WITH NO ADVANCING.", vec!["WITH"]),
        ("DIVIDE A INTO B GIVING A REMAINDER B.", vec!["REMAINDER"]),
        ("EVALUATE A WHEN 1 CONTINUE END-EVALUATE.", vec!["EVALUATE"]),
        ("INITIALIZE A.", vec!["INITIALIZE"]),
        ("INSPECT A CONVERTING \"A\" TO \"B\".", vec!["CONVERTING"]),
        ("PERFORM MAIN VARYING A FROM 1 BY 1 UNTIL A > 5.", vec!["VARYING"]),
        ("PERFORM MAIN WITH TEST AFTER UNTIL A > 5.", vec!["WITH"]),
        ("SEARCH A WHEN A = 1 CONTINUE.", vec!["SEARCH"]),
        ("SET C TO TRUE.", vec!["TRUE"]),
        ("STRING A DELIMITED SIZE INTO B.", vec!["STRING"]),
        ("UNSTRING A INTO B.", vec!["UNSTRING"]),
        ("GO TO MAIN-0 IN M.", vec!["IN"]),
        ("CALL A.", vec!["A"]),
        ("CALL \"X\" USING BY CONTENT A.", vec!["BY"]),
        ("CALL \"X\" ON OVERFLOW CONTINUE.", vec!["ON"]),
        ("CANCEL \"X\".", vec!["CANCEL"]),
        ("OPEN EXTEND F.", vec!["EXTEND"]),
        ("CLOSE F WITH LOCK.", vec!["WITH"]),
        ("READ F NEXT.", vec!["NEXT"]),
        ("READ F KEY IS A.", vec!["KEY"]),
        ("START F.", vec!["START"]),
        ("WRITE R AT END-OF-PAGE CONTINUE.", vec!["AT"]),
        ("REPLACE ==A== BY ==B==.", vec!["REPLACE"]),
    ];
    for (procedure, objected) in level2 {
        let procedure = format!("START-0. {procedure}");
        assert_eq!(with("I", "", &procedure), objected, "{procedure}");
        assert_eq!(with("H", "", &procedure), [""; 0], "{procedure}");
    }
    let data = |levels: &str, entries: &str| {
        let source = format!(
            "$SET FLAGSTD\"{levels}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             {entries}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    for (entries, objected) in [
        ("01 A PIC 9. 88 C VALUE 1.", vec!["88"]),
        ("01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.", vec!["1", "DEPENDING"]),
        ("01 A. 02 B PIC 9 OCCURS 5 ASCENDING KEY B INDEXED BY I.", vec!["ASCENDING"]),
        ("01 A PIC 9 EXTERNAL.", vec!["EXTERNAL"]),
        ("01 A PIC 9. 66 B RENAMES A.", vec!["66"]),
    ] {
        assert_eq!(data("I", entries), objected, "{entries}");
        assert_eq!(data("H", entries), [""; 0], "{entries}");
    }
    // DIALECT"MF" sets NOFLAGSTD and NOFLAGAS (HRCDRHCDIRB7), DIALECT"ANS85" FLAGSTD"H C2 D2 S2 R O" and NOFLAGAS
    // (HRCDRHCDIRB0): with FLAGAS"S" after it ALTER is flagged, which is obsolete (O), and with FLAGSTD"H" not.
    let alter_at = |version: &str, set: &str| {
        let source = format!(
            "$SET {set}\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nPROCEDURE DIVISION.\nSTART-1. GO TO MAIN. START-2. ALTER START-1 TO PROCEED TO MAIN.\n\
             MAIN.\nSTOP RUN.\n"
        );
        objections(&source, version)
    };
    let alter = |set: &str| alter_at("MF", set);
    assert_eq!(alter("FLAGSTD\"H O\" FLAGAS\"S\""), ["ALTER"]);
    assert_eq!(alter("FLAGSTD\"H O\" DIALECT\"MF\" FLAGAS\"S\""), [""; 0]);
    assert_eq!(alter("FLAGSTD\"H\" FLAGAS\"S\""), [""; 0]);
    assert_eq!(alter("FLAGSTD\"H\" DIALECT\"ANS85\" FLAGAS\"S\""), ["ALTER"]);
    assert_eq!(alter("FLAGAS\"S\" DIALECT\"ANS85\""), [""; 0]);
    // The lists of the others have NOFLAGSTD too (HRCDRHCDIRB1 to BC), but for those of the mainframe of IBM at level 11
    // (cyadir of Server Express 2.2 SP1), where an earlier one stays.
    for dialect in ["VSC23", "COBOL370", "BS2000", "ISO2002"] {
        for version in ["MF", "MF:LEVEL-12", "MF:LEVEL-16", "MF:LEVEL-11"] {
            let stays = version == "MF:LEVEL-11" && matches!(dialect, "VSC23" | "COBOL370");
            let found = alter_at(version, &format!("FLAGSTD\"H O\" DIALECT\"{dialect}\" NOFLAG FLAGAS\"S\""));
            assert_eq!(found, if stays { vec!["ALTER"] } else { vec![] }, "{dialect} {version}");
        }
    }
    // The minimum subset: level 1 of Nucleus, Sequential I-O and Inter-Program Communication,
    // without Relative and Indexed I-O, Sort-Merge and Source Text Manipulation.
    assert_eq!(with("M", "", "START-0. IF A EQUAL TO B MOVE A TO B ELSE GO TO MAIN."), [""; 0]);
    for (procedure, objected) in [
        ("READ F INVALID KEY CONTINUE.", vec!["INVALID"]),
        ("DELETE F.", vec!["DELETE"]),
        ("SORT S ON ASCENDING KEY A USING F GIVING G.", vec!["SORT"]),
        ("MERGE S ON ASCENDING KEY A USING F G GIVING H.", vec!["MERGE"]),
        ("RELEASE R.", vec!["RELEASE"]),
        ("RETURN S AT END CONTINUE.", vec!["RETURN"]),
        ("COPY X.", vec!["COPY"]),
    ] {
        let procedure = format!("START-0. {procedure}");
        assert_eq!(with("M", "", &procedure), objected, "{procedure}");
        assert_eq!(with("I", "", &procedure), [""; 0], "{procedure}");
    }
    let files = |levels: &str, control: &str| {
        let source = format!(
            "$SET FLAGSTD\"{levels}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION. SOURCE-COMPUTER. X. OBJECT-COMPUTER. X.\nINPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             {control}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    for (control, objected) in [
        ("SELECT F ASSIGN TO \"F\".", vec![]),
        ("SELECT F ASSIGN TO \"F\" ORGANIZATION IS RELATIVE ACCESS MODE IS RANDOM RELATIVE KEY IS K.", vec!["RELATIVE", "RANDOM", "RELATIVE"]),
        ("SELECT F ASSIGN TO \"F\" ORGANIZATION IS INDEXED RECORD KEY IS K.", vec!["INDEXED", "RECORD"]),
    ] {
        assert_eq!(files("M", control), objected, "{control}");
        assert_eq!(files("I", control), [""; 0], "{control}");
    }
}

/// The dialects of FLAG which do not have what a rule in the text of the Language Reference of
/// Enterprise Developer 11.0 with these icons allows: OSVS stands for DOS/VS COBOL too, and ANS85
/// for VS COBOL II (HRLHLHNOTN); the others have the icons of `ICON_DIALECTS`.
fn lacking(icons: &[&str]) -> Vec<&'static str> {
    let has = |any: &[&str]| icons.iter().any(|i| any.contains(i));
    let all: [(&'static str, &[&str]); 8] = [
        ("OSVS", &["OSVS"]),
        ("DOSVS", &["OSVS"]),
        ("VSC2", &["VSC2", "ANS85"]),
        ("ANS85", &["ANS85"]),
        ("COBOL370", &["ANS85", "VSC2", "COB370"]),
        ("OS390", &["ANS85", "VSC2", "COB370", "OS390"]),
        ("ENTCOBOL", &["ANS85", "VSC2", "COB370", "OS390", "ENT"]),
        ("ISO2002", &["ANS85", "ISO2002"]),
    ];
    all.into_iter().filter(|(_, with)| !has(with)).map(|(flag, _)| flag).collect()
}

/// The dialects of FLAG with FLAGAS"S" which object to the program.
fn flagging(source: &str) -> Vec<&'static str> {
    let all = ["OSVS", "DOSVS", "VSC2", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"];
    all.into_iter().filter(|f| !objections(&format!("$SET FLAG\"{f}\" FLAGAS\"S\"\n{source}"), "MF").is_empty()).collect()
}

/// FLAG of the rules in the text of the Language Reference of Enterprise Developer 11.0 which
/// have icons (`tools/mf-manuals/texticon-review.tsv`).
#[test]
fn flags_of_micro_focus_by_the_icons_of_rules() {
    let source = |data: &str, statements: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC 9. 01 B PIC 9. 01 C PIC X(4). 01 G. 05 H PIC X. 05 K PIC X. 01 G2. 05 H PIC X.\n\
             01 T. 05 E PIC 9 OCCURS 3 INDEXED BY I.\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        )
    };
    let none = source("", "MOVE A TO B.");
    assert_eq!(flagging(&none), [""; 0]);
    let cases: &[(&[&str], String)] = &[
        // HRLHLHPDF60A: THEN for THAN; = TO, > THAN and < THAN.
        (&["OSVS", "MF"], source("", "IF A GREATER THEN B STOP RUN.")),
        (&["OSVS"], source("", "IF A > THAN B STOP RUN.")),
        (&["OSVS"], source("", "IF A = TO B STOP RUN.")),
        // HRLHLHPDF90A and HRLHLHPDFC01: NEXT SENTENCE with END-IF and END-SEARCH.
        (&["VSC2", "MF"], source("", "IF A = B NEXT SENTENCE END-IF.")),
        (&["VSC2", "MF"], source("", "SEARCH E WHEN E(I) = 1 NEXT SENTENCE END-SEARCH.")),
        // HRLHLHPDFC07: the receiving item of STRING reference-modified.
        (&["MF", "OS390"], source("", "STRING K DELIMITED SIZE INTO C(1:2).")),
        // HRLHLHPDF60U: CORRESPONDING with reference modification, which ANS85 forbids.
        (&["MF"], source("", "MOVE CORRESPONDING G(1:2) TO G2.")),
        // HRLHLHPDF804: GIVING, in either order, and OMITTED.
        (&["MF"], source("", "CALL \"Q\" GIVING A.")),
        (&["MF"], source("", "CALL \"Q\" GIVING A USING B.")),
        (&["MF", "ENT"], source("", "CALL \"Q\" USING OMITTED.")),
        // HRLHLHCPRO01U: THEN or AND between imperative statements.
        (&["OSVS"], source("", "MOVE A TO B THEN MOVE B TO A.")),
        (&["OSVS"], source("", "MOVE A TO B AND MOVE B TO A.")),
        // HRLHLHPDFC06: statements after STOP RUN.
        (&["OSVS", "VSC2", "MF"], source("", "STOP RUN MOVE A TO B.")),
        // HRLHLHPDF40R: VALUES ARE in format 1.
        (&["OSVS"], source("01 V PIC 9 VALUES ARE 1.", "MOVE A TO B.")),
        // HRLHLHPDF40K: REDEFINES after PICTURE, and a qualified data-name-2.
        (&["MF"], source("01 D PIC 9. 01 D2 PIC 9 REDEFINES D.", "MOVE A TO B.")),
        (&["OSVS"], source("01 Q. 05 Q1 PIC 9. 05 Q2 REDEFINES Q1 OF Q PIC 9.", "MOVE A TO B.")),
        // HRLHLHCLANU01: X, Z and H literals, concatenation.
        (&["VSC2", "MF"], source("", "MOVE X\"41\" TO C.")),
        (&["MF"], source("", "MOVE Z\"AB\" TO C.")),
        (&["MF"], source("", "MOVE H\"41\" TO A.")),
        (&["ISO2002", "MF", "XOPEN"], source("", "MOVE \"A\" & \"B\" TO C.")),
        // HRLHLHPDFX01 and HRLHLHPDFX02: no period after AUTHOR, a literal for the program name.
        (&["OSVS", "VSC2"], source("", "MOVE A TO B.").replace("PROGRAM-ID. P.", "PROGRAM-ID. P.\nAUTHOR ME.")),
        (&["OSVS", "VSC2", "MF"], source("", "MOVE A TO B.").replace("PROGRAM-ID. P.", "PROGRAM-ID. \"P\".")),
    ];
    let with_files = |io: &str, statements: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO \"F\" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY R.\nSELECT L ASSIGN TO \"L\".\n{io}\
             DATA DIVISION. FILE SECTION.\nFD F.\n01 R PIC X.\nFD L.\n01 LR PIC X.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n\
             PROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        )
    };
    // Each with the program without the rule, whose flags it has as well.
    let io = "I-O-CONTROL. SAME AREA FOR F L SAME RECORD AREA FOR F L.\n";
    let more: &[(&[&str], String, String)] = &[
        // HRLHLHPDFC05: THEN for THAN in START.
        (&["MF"], with_files("", "START F KEY GREATER THAN R.").replace("THAN", "THEN"), with_files("", "START F KEY GREATER THAN R.")),
        // HRLHLHPDFC0E: ADVANCING PAGE with END-OF-PAGE, not ANS85; END-OF-PAGE itself is ANS85.
        (&["MF"], with_files("", "WRITE LR AFTER ADVANCING PAGE AT END-OF-PAGE MOVE 1 TO A."), with_files("", "WRITE LR AFTER ADVANCING PAGE.")),
        // HRLHLHPDF20A: a period after each clause of I-O-CONTROL.
        (&["OSVS", "VSC2"], with_files(&io.replacen(" SAME RECORD", ". SAME RECORD", 1), "MOVE 1 TO A."), with_files(io, "MOVE 1 TO A.")),
        // HRLHLHPDF201: the header of the environment division left out, which is then the first.
        (&["MF"], "CONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n".to_string(), String::new()),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(icons, source)| {
            let (got, wanted) = (flagging(source), lacking(icons));
            (got != wanted).then(|| format!("{icons:?}: {got:?}, not {wanted:?}, in {}", source.lines().skip(5).collect::<Vec<_>>().join(" ")))
        })
        .collect();
    let wrong: Vec<String> = wrong
        .into_iter()
        .chain(more.iter().filter_map(|(icons, source, plain)| {
            let base = if plain.is_empty() { Vec::new() } else { flagging(plain) };
            let got = flagging(source);
            let lacks = lacking(icons);
            let wanted: Vec<&str> = ["OSVS", "DOSVS", "VSC2", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"]
                .into_iter()
                .filter(|f| lacks.contains(f) || base.contains(f))
                .collect();
            (got != wanted).then(|| format!("{icons:?}: {got:?}, not {wanted:?}, in {}", source.lines().skip(5).collect::<Vec<_>>().join(" ")))
        }))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// FLAG in the environment division and the file section (HRLHLHPDF205, HRLHLHPDF209 and
/// HRLHLHPDF401 of Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_in_the_environment() {
    let with = |set: &str, names: &str, select: &str, fd: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
             SPECIAL-NAMES.\n{names}.\nINPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT F ASSIGN TO \"F\"{select}.\n\
             DATA DIVISION. FILE SECTION.\nFD F LABEL RECORDS ARE STANDARD{fd}.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let first = "$SET VSC2\"1\" FLAG\"VSC2\" FLAGAS\"S\"\n";
    let names = "DECIMAL-POINT IS COMMA";
    assert_eq!(with(osvs, names, "", ""), [""; 0]);
    assert_eq!(with(osvs, "CLASS DIGIT IS \"0\" THRU \"9\"", "", ""), ["CLASS"]);
    assert_eq!(with(vsc2, "CLASS DIGIT IS \"0\" THRU \"9\"", "", ""), [""; 0]);
    assert_eq!(with(first, "CLASS DIGIT IS \"0\" THRU \"9\"", "", ""), ["CLASS"]);
    assert_eq!(with(vsc2, "CONSOLE IS CRT", "", ""), ["CONSOLE"]);
    assert_eq!(with(vsc2, "ALPHABET X IS EBCDIC", "", ""), [""; 0]);
    assert_eq!(with(vsc2, "ALPHABET X IS ASCII", "", ""), ["ASCII"]);
    // SELECT: RESERVE NO is OS/VS COBOL, ORGANIZATION left out the standard of 1985.
    assert_eq!(with(vsc2, names, " RESERVE NO ALTERNATE AREAS", ""), ["NO", "ALTERNATE"]);
    assert_eq!(with(osvs, names, " RESERVE NO ALTERNATE AREAS", ""), [""; 0]);
    assert_eq!(with(osvs, names, " SEQUENTIAL", ""), ["SEQUENTIAL"]);
    assert_eq!(with(vsc2, names, " SEQUENTIAL", ""), [""; 0]);
    assert_eq!(with(vsc2, names, " LINE SEQUENTIAL", ""), ["LINE", "FD"]);
    assert_eq!(with(vsc2, names, " LOCK MODE IS MANUAL", ""), ["LOCK"]);
    assert_eq!(with(osvs, names, " PADDING CHARACTER IS \"*\"", ""), ["PADDING"]);
    // FD: EXTERNAL is of 1985, VALUE OF FILE-ID Micro Focus.
    assert_eq!(with(osvs, names, "", " IS EXTERNAL"), ["IS"]);
    assert_eq!(with(vsc2, names, "", " IS EXTERNAL"), [""; 0]);
    assert_eq!(with(vsc2, names, "", " VALUE OF FILE-ID \"X\""), ["VALUE"]);
    assert_eq!(with(vsc2, names, "", " RECORDING MODE IS F"), [""; 0]);
    assert_eq!(with(vsc2, names, "", " RECORDING MODE IS FIXED"), ["FIXED"]);
}

/// FLAG in the data division (HRLHLHPDF301, HRLHLHPDF402, HRLHLHPDF40Q and HRLHLHPDF40R of
/// Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_in_the_data_division() {
    let with = |set: &str, data: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION.\n{data}\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let ws = |entries: &str| format!("WORKING-STORAGE SECTION.\n{entries}");
    assert_eq!(with(vsc2, &ws("01 A PIC 9 COMP-3.")), [""; 0]);
    assert_eq!(with(osvs, &ws("01 A PIC 9 PACKED-DECIMAL.")), ["PACKED-DECIMAL"]);
    assert_eq!(with(vsc2, &ws("01 A PIC 9 PACKED-DECIMAL.")), [""; 0]);
    assert_eq!(with(vsc2, &ws("01 A PIC 9 COMP-X.")), ["COMP-X"]);
    assert_eq!(with(osvs, &ws("01 A POINTER.")), ["POINTER"]);
    assert_eq!(with(vsc2, &ws("01 A POINTER.")), [""; 0]);
    assert_eq!(with(osvs, &ws("01 A PIC X IS EXTERNAL.")), ["IS"]);
    assert_eq!(with(vsc2, &ws("01 A PIC X IS EXTERNAL.")), [""; 0]);
    assert_eq!(with(osvs, &ws("01 A PIC X. 01 FILLER REDEFINES A PIC 9.")), ["FILLER"]);
    assert_eq!(with(vsc2, &ws("01 A PIC X. 01 B REDEFINES A PIC 9.")), [""; 0]);
    assert_eq!(with(vsc2, &ws("78 K VALUE 1.")), ["78"]);
    assert_eq!(with(vsc2, &ws("01 A PIC 9. 88 Y VALUE 1 WHEN SET TO FALSE 0.")), ["WHEN"]);
    assert_eq!(with(vsc2, "LOCAL-STORAGE SECTION.\n01 A PIC 9."), ["LOCAL-STORAGE"]);
    assert_eq!(with(vsc2, "SCREEN SECTION.\n01 S.\n 05 LINE 1 COL 1 VALUE \"X\"."), ["SCREEN"]);
}

/// FLAG in the identification division, for functions, identifiers, ACCEPT and DISPLAY
/// (HRLHLHPDF101, HRLHLHPDFX02, HRLHLHCLANU045F002 to F006, HRLHLHPDF801 and HRLHLHPDF80D of
/// Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_in_the_rest() {
    let with = |set: &str, id: &str, statements: &str| {
        let source = format!(
            "{set}{id}\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC X(4). 01 T. 05 E PIC 9 OCCURS 3.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let id = "IDENTIFICATION DIVISION. PROGRAM-ID. P.";
    assert_eq!(with(osvs, id, "MOVE A TO A."), [""; 0]);
    // ID is OS/VS COBOL, VS COBOL II and Micro Focus (HRLHLHPDZ113IMG, GUID-B2F1DD02).
    assert_eq!(with(vsc2, "ID DIVISION. PROGRAM-ID. P.", "MOVE A TO A."), [""; 0]);
    assert_eq!(with(osvs, "ID DIVISION. PROGRAM-ID. P.", "MOVE A TO A."), [""; 0]);
    assert_eq!(with(osvs, "IDENTIFICATION DIVISION. PROGRAM-ID. P IS INITIAL PROGRAM.", "MOVE A TO A."), ["INITIAL"]);
    assert_eq!(with(vsc2, "IDENTIFICATION DIVISION. PROGRAM-ID. P IS RECURSIVE.", "MOVE A TO A."), ["RECURSIVE"]);
    assert_eq!(with(osvs, "IDENTIFICATION DIVISION. PROGRAM-ID. P IS RECURSIVE.", "MOVE A TO A."), [""; 0]);
    // Reference modification, ALL as a subscript and functions are of 1985.
    assert_eq!(with(osvs, id, "MOVE A(1:2) TO A."), ["("]);
    assert_eq!(with(vsc2, id, "MOVE A(1:2) TO A."), [""; 0]);
    assert_eq!(with(osvs, id, "MOVE FUNCTION UPPER-CASE(A) TO A."), ["FUNCTION"]);
    assert_eq!(with(vsc2, id, "MOVE FUNCTION UPPER-CASE(A) TO A."), [""; 0]);
    assert_eq!(with(vsc2, id, "MOVE FUNCTION TRIM(A) TO A."), ["TRIM"]);
    // ACCEPT FROM DAY-OF-WEEK is of 1985, END-ACCEPT and NO ADVANCING too.
    assert_eq!(with(osvs, id, "ACCEPT A FROM DAY-OF-WEEK."), ["DAY-OF-WEEK"]);
    assert_eq!(with(vsc2, id, "ACCEPT A FROM DAY-OF-WEEK."), [""; 0]);
    assert_eq!(with(vsc2, id, "ACCEPT A FROM LINE NUMBER."), ["A"]);
    assert_eq!(with(osvs, id, "DISPLAY A WITH NO ADVANCING."), ["WITH"]);
    assert_eq!(with(vsc2, id, "DISPLAY A WITH NO ADVANCING."), [""; 0]);
    // The phrases of the screen section in DISPLAY and ACCEPT are Micro Focus (HRLHLHPDF501 of
    // Enterprise Developer 11.0).
    assert_eq!(with(osvs, id, "DISPLAY A WITH BEEP."), ["WITH"]);
    assert_eq!(with(vsc2, id, "DISPLAY A BELL."), ["BELL"]);
    assert_eq!(with(osvs, id, "ACCEPT A WITH BEEP."), ["WITH"]);
    // NEXT SENTENCE as a statement of its own is Micro Focus (HRLHLHPDFA04); in IF, ON and
    // SEARCH it is of the standard.
    assert_eq!(with(osvs, id, "NEXT SENTENCE."), ["NEXT"]);
    assert_eq!(with(vsc2, id, "NEXT SENTENCE."), ["NEXT"]);
    assert_eq!(with(osvs, id, "IF A = A NEXT SENTENCE."), [""; 0]);
    assert_eq!(with(vsc2, id, "IF A = A NEXT SENTENCE ELSE NEXT SENTENCE."), [""; 0]);
    assert_eq!(with(osvs, id, "ON 1 NEXT SENTENCE."), [""; 0]);
    assert_eq!(with(vsc2, id, "SEARCH E WHEN E = 1 NEXT SENTENCE END-SEARCH."), [""; 0]);
    // ADDRESS OF before UP or DOWN in SET is Micro Focus (HRLHLHPDFC03).
    assert_eq!(with(osvs, id, "SET ADDRESS OF A UP BY 1."), ["ADDRESS"]);
    assert_eq!(with(vsc2, id, "SET ADDRESS OF A DOWN BY 1."), ["ADDRESS"]);
    assert_eq!(with(osvs, id, "SET A UP BY 1."), [""; 0]);
    assert_eq!(with(osvs, id, "SET A TO ADDRESS OF A."), [""; 0]);
    // JAPANESE is Micro Focus, as DBCS and KANJI are (HRLHLHDBCS0ZU903).
    assert_eq!(with("", id, "IF A IS JAPANESE MOVE A TO A."), [""; 0]);
    assert_eq!(with(osvs, id, "IF A IS JAPANESE MOVE A TO A."), ["JAPANESE"]);
    assert_eq!(with(vsc2, id, "IF A IS JAPANESE MOVE A TO A."), ["JAPANESE"]);
}

/// FLAG on what only the files of a format have, which the grammar does not know
/// (HRLHLHPDF209, HRLHLHPDF401 and HRLHLHRWRI0G of Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_by_file_formats() {
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let with = |set: &str, select: &str, file: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             INPUT-OUTPUT SECTION. FILE-CONTROL. {select}\n\
             DATA DIVISION. FILE SECTION. {file}\n\
             WORKING-STORAGE SECTION. 01 A PIC X.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let seq = "SELECT F ASSIGN TO \"F\" ORGANIZATION IS SEQUENTIAL.";
    let line = "SELECT F ASSIGN TO \"F\" ORGANIZATION IS LINE SEQUENTIAL.";
    let rel = "SELECT F ASSIGN TO \"F\" ORGANIZATION IS RELATIVE.";
    let idx = "SELECT F ASSIGN TO \"F\" ORGANIZATION IS INDEXED.";
    let fd = |clauses: &str| format!("FD F LABEL RECORDS ARE STANDARD{clauses}. 01 R PIC X.");
    // A line sequential file is Micro Focus: its SELECT is flagged at LINE, its FD as a whole.
    assert_eq!(with(osvs, line, &fd("")), ["LINE", "FD"]);
    assert_eq!(with(vsc2, line, &fd("")), ["LINE", "FD"]);
    assert_eq!(with("", line, &fd("")), [""; 0]);
    assert_eq!(with(osvs, seq, &fd("")), [""; 0]);
    // RECORDING MODE: only FIXED and VARIABLE are of relative and indexed files, none of line
    // sequential files.
    assert_eq!(with(osvs, seq, &fd(" RECORDING MODE IS F")), [""; 0]);
    assert_eq!(with(osvs, seq, &fd(" RECORDING MODE IS V")), [""; 0]);
    assert_eq!(with(osvs, line, &fd(" RECORDING MODE IS V")), ["LINE", "FD", "V"]);
    assert_eq!(with(vsc2, rel, &fd(" RECORDING MODE IS U")), ["U"]);
    assert_eq!(with(osvs, idx, &fd(" RECORDING MODE IS S")), ["S"]);
    assert_eq!(with(osvs, rel, &fd(" RECORDING MODE IS FIXED")), ["FIXED"]);
    // A report file: what OS/VS COBOL has and VS COBOL II lacks.
    assert_eq!(with(vsc2, seq, &fd(" REPORT R")), [""; 0]);
    assert_eq!(with(vsc2, seq, &fd(" REPORT R RECORDING MODE IS F")), ["RECORDING"]);
    assert_eq!(with(osvs, seq, &fd(" REPORT R RECORDING MODE IS F")), [""; 0]);
    assert_eq!(with(vsc2, seq, &fd(" REPORT R DATA RECORDS ARE R")), ["DATA"]);
    assert_eq!(with(osvs, seq, &fd(" REPORT R DATA RECORDS ARE R")), [""; 0]);
    // Data names in the LABEL clause of a report file are OS/VS COBOL and Micro Focus.
    let named = "FD F REPORT R LABEL RECORDS ARE R. 01 R PIC X.";
    assert_eq!(with(vsc2, seq, named), ["R"]);
    assert_eq!(with(osvs, seq, named), [""; 0]);
    assert_eq!(with("", seq, named), [""; 0]);
    assert_eq!(with(vsc2, seq, "FD F LABEL RECORDS ARE R. 01 R PIC X."), [""; 0]);
    // A sort file: EXTERNAL or DYNAMIC after ASSIGN TO, and FILE STATUS or SORT STATUS.
    let sd = "SD F. 01 R PIC X.";
    assert_eq!(with(osvs, "SELECT F ASSIGN TO EXTERNAL \"F\".", sd), ["EXTERNAL"]);
    assert_eq!(with(vsc2, "SELECT F ASSIGN TO DYNAMIC \"F\".", sd), ["DYNAMIC"]);
    assert_eq!(with(osvs, "SELECT F ASSIGN TO \"F\" FILE STATUS IS A.", sd), ["FILE"]);
    assert_eq!(with(osvs, "SELECT F ASSIGN TO \"F\" SORT STATUS IS A.", sd), ["SORT"]);
    assert_eq!(with("", "SELECT F ASSIGN TO EXTERNAL \"F\" FILE STATUS IS A.", sd), [""; 0]);
    assert_eq!(with(osvs, "SELECT F ASSIGN TO EXTERNAL \"F\" FILE STATUS IS A.", &fd("")), [""; 0]);
}

/// FLAG on what is left out (HRLHLHPDF101, HRLHLHPDF208, HRLHLHPDF301, HRLHLHPDF401, HRLHLHPDF402 and
/// HRLHLHPDF601 of Enterprise Developer 11.0), and on the levels of VSC2 (HRCDRHCDIR76). What is left
/// out goes by the word before it, or by the one after it at the start.
#[test]
fn flags_of_micro_focus_on_what_is_left_out() {
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let program = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
                   INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO \"F\".\n\
                   DATA DIVISION. FILE SECTION. FD F LABEL RECORDS ARE STANDARD. 01 R PIC X.\n\
                   WORKING-STORAGE SECTION. 01 A. 05 B PIC 9.\n\
                   PROCEDURE DIVISION.\nDECLARATIVES.\nERRORS SECTION. USE AFTER ERROR PROCEDURE ON F.\nEND DECLARATIVES.\n\
                   M SECTION.\nMAIN.\nSTOP RUN.\n";
    let with = |set: &str, from: &str, to: &str| {
        assert!(program.contains(from), "{from}");
        objections(&format!("{set}{}", program.replacen(from, to, 1)), "MF")
    };
    assert_eq!(with(osvs, "", ""), [""; 0]);
    assert_eq!(with(vsc2, "", ""), [""; 0]);
    // Of the standard of 1985: no environment or data division, no LABEL RECORDS, no name.
    assert_eq!(with(osvs, "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO \"F\".\n", ""), ["."]);
    assert_eq!(with(vsc2, "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO \"F\".\n", ""), [""; 0]);
    assert_eq!(with(osvs, " LABEL RECORDS ARE STANDARD", ""), ["F"]);
    assert_eq!(with(vsc2, " LABEL RECORDS ARE STANDARD", ""), [""; 0]);
    assert_eq!(with(osvs, "05 B PIC 9", "05 PIC 9"), ["05"]);
    assert_eq!(with(vsc2, "05 B PIC 9", "05 PIC 9"), [""; 0]);
    // Micro Focus: no header of the identification division, data division, file section or
    // FILE-CONTROL, no PROGRAM-ID.
    assert_eq!(with(vsc2, "IDENTIFICATION DIVISION. ", ""), ["PROGRAM-ID"]);
    assert_eq!(with(vsc2, "IDENTIFICATION DIVISION. PROGRAM-ID. P.\n", ""), ["ENVIRONMENT"]);
    assert_eq!(with(vsc2, "PROGRAM-ID. P.\n", ""), ["."]);
    assert_eq!(with(vsc2, "FILE-CONTROL. ", ""), ["."]);
    assert_eq!(with(vsc2, "DATA DIVISION. ", ""), ["."]);
    assert_eq!(with(vsc2, "FILE SECTION. ", ""), ["."]);
    // No USE in a declarative section: VS COBOL II and Micro Focus by the rule of HRLHLHPDF601.
    assert_eq!(with(vsc2, " USE AFTER ERROR PROCEDURE ON F.", ""), [""; 0]);
    assert_eq!(with(osvs, " USE AFTER ERROR PROCEDURE ON F.", ""), ["."]);
    // VS COBOL II 1.0 has scope terminators only after conditional phrases; 1.0 and 2.0 have
    // no NOT phrases, CLASS nor SYMBOLIC CHARACTERS.
    let first = "$SET VSC2\"1\" FLAG\"VSC2\" FLAGAS\"S\"\n";
    let second = "$SET VSC2\"2\" FLAG\"VSC2\" FLAGAS\"S\"\n";
    let third = "$SET VSC2\"3\" FLAG\"VSC2\" FLAGAS\"S\"\n";
    let add = |set: &str, statement: &str| with(set, "STOP RUN.", &format!("{statement}\nSTOP RUN."));
    assert_eq!(add(first, "ADD 1 TO B END-ADD."), ["END-ADD"]);
    assert_eq!(add(first, "ADD 1 TO B ON SIZE ERROR CONTINUE END-ADD."), [""; 0]);
    assert_eq!(add(first, "READ F END-READ."), ["END-READ"]);
    assert_eq!(add(first, "READ F AT END CONTINUE END-READ."), [""; 0]);
    assert_eq!(add(second, "ADD 1 TO B END-ADD."), [""; 0]);
    assert_eq!(add(second, "ADD 1 TO B NOT ON SIZE ERROR CONTINUE END-ADD."), ["NOT"]);
    assert_eq!(add(third, "ADD 1 TO B NOT ON SIZE ERROR CONTINUE END-ADD."), [""; 0]);
    // IF, EVALUATE, PERFORM and SEARCH have conditions, which are not conditional phrases (lrglos of
    // Net Express 3.1: "conditional expression"), so their scope terminators stay; the IF diagram has
    // END-IF with the icon VSC2 (GUID-49AC93D0).
    assert_eq!(add(first, "IF B = 1 CONTINUE END-IF."), [""; 0]);
    assert_eq!(add(first, "EVALUATE B WHEN 1 CONTINUE END-EVALUATE."), [""; 0]);
    assert_eq!(add(first, "PERFORM UNTIL B = 1 ADD 1 TO B END-PERFORM."), [""; 0]);
    let table = program
        .replacen("05 B PIC 9.", "05 B PIC 9. 01 T. 05 E PIC X OCCURS 2 INDEXED BY I.", 1)
        .replacen("STOP RUN.", "STOP RUN.\nSEARCH E WHEN E(I) = \"A\" CONTINUE END-SEARCH.\nSTOP RUN.", 1);
    assert_eq!(objections(&format!("{first}{table}"), "MF"), [""; 0]);
    // Level 4 is the same as level 3 (cyadir of Object COBOL 4.1 and Server Express 1.0).
    let fourth = "$SET VSC2\"4\" FLAG\"VSC2\" FLAGAS\"S\"\n";
    assert_eq!(add(fourth, "ADD 1 TO B NOT ON SIZE ERROR CONTINUE END-ADD."), [""; 0]);
    let class = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION. SPECIAL-NAMES. CLASS DIGIT IS \"0\" THRU \"9\".\n";
    assert_eq!(with(second, "ENVIRONMENT DIVISION.\n", class), ["CLASS"]);
    assert_eq!(with(third, "ENVIRONMENT DIVISION.\n", class), [""; 0]);
}

/// FLAG on LEADING in REPLACE (HRLHLHCOMP03), relative subscripts (HRLHLHCLANU045F002) and the names
/// of function prototypes (HRLHLHCLANU045F004 of Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_in_replace_subscripts_and_prototypes() {
    let with = |set: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 T. 05 E PIC 9 OCCURS 3 INDEXED BY X.\n01 N PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let dosvs = "$SET FLAG\"DOSVS\" FLAGAS\"E\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    // OS/VS COBOL has only index names in relative subscripts, the standard of 1985 data names too.
    assert_eq!(with(osvs, "MOVE E (X + 1) TO N."), [""; 0]);
    assert_eq!(with(osvs, "MOVE E (N + 1) TO N."), ["N"]);
    assert_eq!(with(dosvs, "MOVE E (N - 1) TO N."), ["N"]);
    assert_eq!(with(vsc2, "MOVE E (N + 1) TO N."), [""; 0]);
    // LEADING and TRAILING are Micro Focus and of the standard of 2002.
    assert_eq!(with(vsc2, "REPLACE ==Z== BY ==N==.\nMOVE 1 TO Z."), [""; 0]);
    assert_eq!(with(vsc2, "REPLACE LEADING ==Z== BY ==N==.\nMOVE 1 TO Z."), ["LEADING"]);
    // A function which is no intrinsic one is a prototype.
    assert_eq!(with(vsc2, "MOVE FUNCTION UPPER-CASE (N) TO N."), [""; 0]);
    assert_eq!(with(vsc2, "MOVE FUNCTION MY-FN (N) TO N."), ["MY-FN"]);
}

/// An arithmetic expression as a subscript is Micro Focus and the standard of 2002
/// (HRLHLHCLANU045F002 of Enterprise Developer 11.0). With FLAG"OSVS", FLAG"DOSVS" and FLAG"VSC2" no
/// function can be defined (HRLHLHPDF101), so what follows a name in parentheses is a subscript.
#[test]
fn flags_of_micro_focus_on_arithmetic_subscripts() {
    let with = |set: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 A PIC X(4). 01 T. 05 E PIC 9 OCCURS 3 INDEXED BY I. 01 J PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let dosvs = "$SET FLAG\"DOSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    for set in [osvs, dosvs, vsc2] {
        assert_eq!(with(set, "MOVE T(I * 2) TO A."), ["T"], "{set}");
        assert_eq!(with(set, "MOVE T(I / 2) TO A."), ["T"], "{set}");
        assert_eq!(with(set, "MOVE T(I ** 2) TO A."), ["T"], "{set}");
        assert_eq!(with(set, "MOVE T((I + 1) * 2) TO A."), ["T"], "{set}");
        assert_eq!(with(set, "MOVE T(I + 1 - 2) TO A."), ["T"], "{set}");
        assert_eq!(with(set, "DISPLAY T(I * 2)."), ["T"], "{set}");
        // What a relative subscript is, or may be.
        assert_eq!(with(set, "MOVE T(I + 1) TO A."), [""; 0], "{set}");
        assert_eq!(with(set, "MOVE T(I + J) TO A."), ["J"], "{set}");
        assert_eq!(with(set, "MOVE T(I) TO A."), [""; 0], "{set}");
        assert_eq!(with(set, "MOVE T(I, J) TO A."), [""; 0], "{set}");
    }
    assert_eq!(with("", "MOVE T(I * 2) TO A."), [""; 0]);
}

/// A header which is left out before a `COPY` is reported if the copybook does not have it either:
/// what is checked is the source with the copybooks in it. Only a copybook which is not found
/// could have it.
#[test]
fn headers_left_out_before_copy() {
    use cobaltite_grammars::dialects::Platform;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let with = |copy: &str| {
        let source = format!(
            "      $SET FLAG\"VSC2\" FLAGAS\"S\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n\
             \x20      COPY {copy}.\n       PROCEDURE DIVISION.\n       MAIN.\n           STOP RUN.\n"
        );
        // The copybooks are in upper case: on Windows the default COPYEXT takes them (HRCDRHCDIR27).
        let strict = Dialect::from_name("MF").map(|d| Dialect { platform: Some(Platform::Windows), ..d });
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![folder.clone()], strict, dialect: strict, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?}", r.errors);
        let words: Vec<String> = r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect();
        (words, r.preprocessing_problems.len())
    };
    assert_eq!(with("DATAHEAD"), (vec![], 0));
    assert_eq!(with("WSONLY"), (vec![".".to_string()], 0));
    assert_eq!(with("NOTTHERE"), (vec![], 1));
}

/// FLAG on a comment entry after the program name (HRLHLHPDFX05IMG of Enterprise Developer
/// 11.0), which is only of format 1, which PROGID-COMMENT makes PROGRAM-ID of in place of format 2,
/// that with AS and the attributes (HRCDRHCDIR94).
#[test]
fn flags_of_micro_focus_on_comment_after_program_name() {
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let dosvs = "$SET FLAG\"DOSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let with = |set: &str, first: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION.\n{first}\nENVIRONMENT DIVISION.\n\
             DATA DIVISION. WORKING-STORAGE SECTION. 01 A PIC X.\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let comment = "$SET PROGID-COMMENT\n";
    assert_eq!(with("", "PROGRAM-ID. P THIS IS A COMMENT."), ["THIS"]);
    assert_eq!(with("", "PROGRAM-ID. P. THIS IS A COMMENT."), ["THIS"]);
    assert_eq!(with("$SET PROGID-COMMENT NOPROGID-COMMENT\n", "PROGRAM-ID. P THIS IS A COMMENT."), ["THIS"]);
    assert_eq!(with(comment, "PROGRAM-ID. P THIS IS A COMMENT."), [""; 0]);
    assert_eq!(with(comment, "PROGRAM-ID. P. THIS IS A COMMENT."), [""; 0]);
    assert_eq!(with("", "PROGRAM-ID. P IS INITIAL."), [""; 0]);
    assert_eq!(with("", "PROGRAM-ID. P AS \"Q\"."), [""; 0]);
    // With PROGID-COMMENT, AS and the attributes are of format 2 only.
    assert_eq!(with(comment, "PROGRAM-ID. P IS INITIAL."), ["IS"]);
    assert_eq!(with(comment, "PROGRAM-ID. P AS \"Q\"."), ["AS"]);
    assert_eq!(with(comment, "PROGRAM-ID. P."), [""; 0]);
    for set in [osvs, dosvs, vsc2] {
        assert_eq!(with(set, "PROGRAM-ID. P THIS IS A COMMENT."), ["THIS"], "{set}");
        assert_eq!(with(set, "PROGRAM-ID. P. THIS IS A COMMENT."), ["THIS"], "{set}");
        assert_eq!(with(set, "PROGRAM-ID. P."), [""; 0], "{set}");
    }
    // The attributes are no comment entry, and neither is a statement after the period.
    assert_eq!(with(osvs, "PROGRAM-ID. P IS INITIAL."), ["INITIAL"]);
    // REPLACE is flagged as itself, boxed ANS85 alone (HRLHLHCOMP03), not as a comment entry.
    assert_eq!(with(osvs, "PROGRAM-ID. P.\nREPLACE OFF."), ["REPLACE"]);
    assert_eq!(with(vsc2, "PROGRAM-ID. P.\nREPLACE OFF."), [""; 0]);
    // Free format has no area A: a division on the same line is no comment entry.
    let one = "IDENTIFICATION DIVISION. PROGRAM-ID. P. DATA DIVISION. WORKING-STORAGE SECTION. 01 A PIC X.\n\
               PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n";
    assert_eq!(objections(one, "MF"), [""; 0]);
    assert_eq!(objections(&format!("{vsc2}{one}"), "MF"), [""; 0]);
    // Area A is columns 8 to 11, so a header in column 11 ends no comment entry, as in NC113M.
    let fixed = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID.\n            P.\n\
                 \x20         ENVIRONMENT DIVISION.\n          DATA DIVISION.\n\
                 \x20         WORKING-STORAGE SECTION.\n          01 A PIC X.\n\
                 \x20         PROCEDURE DIVISION.\n          MAIN.\n              STOP RUN.\n";
    let strict = Dialect::from_name("MF");
    let config = ParserConfig { format: SourceFormat::FIXED, strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(fixed);
    assert!(r.valid, "{:?}", r.errors);
    let tree = r.tree.unwrap();
    assert_eq!(count(&tree, "environmentDivision"), 1);
    assert_eq!(count(&tree, "dataDivision"), 1);
}

/// FLAG on a data name after + or - of an index name in a relative subscript
/// (HRLHLHCLANU045F002 of Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_on_data_names_in_relative_subscripts() {
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let dosvs = "$SET FLAG\"DOSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let with = |set: &str, data: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             DATA DIVISION. WORKING-STORAGE SECTION.\n\
             01 T. 05 E PIC 9 OCCURS 3 INDEXED BY I.\n01 J PIC 9. 01 N PIC 9. {data}\n\
             PROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    for set in [osvs, dosvs, vsc2] {
        assert_eq!(with(set, "", "MOVE T(I + N) TO J."), ["N"], "{set}");
        assert_eq!(with(set, "", "MOVE T(I - N) TO J."), ["N"], "{set}");
        assert_eq!(with(set, "", "MOVE T(I + 1) TO J."), [""; 0], "{set}");
        // A named constant is no data name.
        assert_eq!(with(set, "78 K VALUE 1.", "MOVE T(I + K) TO J."), ["78"], "{set}");
    }
    assert_eq!(with("", "", "MOVE T(I + N) TO J."), [""; 0]);
}

/// FLAG on a split key in READ and START (HRLHLHPDFB10IMG and HRLHLHPDFC18IMG of Enterprise
/// Developer 11.0), and on a procedure pointer as the program of CALL (GUID-53ED6D97).
#[test]
fn flags_of_micro_focus_on_split_keys_and_procedure_pointers() {
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let dosvs = "$SET FLAG\"DOSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let with_split = |set: &str, key: &str, procedure: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO \"F\" ORGANIZATION IS INDEXED{key}.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F LABEL RECORDS ARE STANDARD.\n\
             01 R. 05 A PIC X(5). 05 B PIC X(5).\n\
             PROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let split = " RECORD KEY IS K = A B";
    for set in [osvs, dosvs, vsc2] {
        // The definition of the split key, and its use in READ and START.
        assert_eq!(with_split(set, split, "READ F KEY IS K."), ["K", "K"], "{set}");
        assert_eq!(with_split(set, split, "START F KEY IS = K."), ["K", "K"], "{set}");
        assert_eq!(with_split(set, split, "READ F KEY IS K.\nSTART F KEY IS = K."), ["K", "K", "K"], "{set}");
        // A data name which is not a split key is no flag.
        assert_eq!(with_split(set, split, "READ F KEY IS A.\nSTART F KEY IS = A."), ["K"], "{set}");
    }
    assert_eq!(with_split("", split, "READ F KEY IS K.\nSTART F KEY IS = K."), [""; 0]);
    assert_eq!(with_split(osvs, " RECORD KEY IS A", "READ F KEY IS A.\nSTART F KEY IS = A."), [""; 0]);

    let with_call = |set: &str, statements: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 PP USAGE PROCEDURE-POINTER.\n01 A PIC X.\n\
             PROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    for set in [osvs, dosvs, vsc2] {
        // The usage, and the procedure pointer as the program of CALL.
        assert_eq!(with_call(set, "CALL PP."), ["PROCEDURE-POINTER", "PP"], "{set}");
        assert_eq!(with_call(set, "CALL \"X\"."), ["PROCEDURE-POINTER"], "{set}");
        assert_eq!(with_call(set, "CALL A."), ["PROCEDURE-POINTER"], "{set}");
    }
    assert_eq!(with_call("", "CALL PP."), [""; 0]);
}

/// FLAG on NOT INVALID KEY and END-WRITE of format 3 of WRITE, which VS COBOL II only has in
/// format 4 (HRLHLHPDFC33IMG and HRLHLHPDFC34IMG of Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_on_write_formats() {
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    let with = |set: &str, select: &str, file: &str, procedure: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\n\
             DATA DIVISION.\nFILE SECTION.\n{file}\n\
             WORKING-STORAGE SECTION.\n01 A PIC X.\n\
             PROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let seq = "SELECT F ASSIGN TO \"F\" ORGANIZATION IS SEQUENTIAL.";
    let fd_seq = "FD F LABEL RECORDS ARE STANDARD. 01 REC-A PIC X.";
    let indexed = "SELECT G ASSIGN TO \"G\" ORGANIZATION IS INDEXED RECORD KEY IS K.";
    let fd_indexed = "FD G LABEL RECORDS ARE STANDARD. 01 REC-B PIC X. 01 K PIC X.";
    let write = "WRITE REC-A FROM A NOT INVALID KEY CONTINUE END-WRITE.";
    assert_eq!(with(vsc2, seq, fd_seq, write), ["NOT", "END-WRITE"]);
    assert_eq!(with(osvs, seq, fd_seq, write), ["NOT", "END-WRITE"]);
    assert_eq!(with("", seq, fd_seq, write), [""; 0]);
    // A bare END-WRITE is also of format 1 (HRLHLHPDFC31IMG), which draws it with no box; with
    // INVALID KEY the WRITE is of format 3, which VS COBOL II has (OSVS VSC2 MF before format 3).
    assert_eq!(with(vsc2, seq, fd_seq, "WRITE REC-A FROM A END-WRITE."), [""; 0]);
    assert_eq!(with(vsc2, seq, fd_seq, "WRITE REC-A FROM A INVALID KEY CONTINUE END-WRITE."), ["END-WRITE"]);
    // Format 4 of a relative or indexed file has them in VS COBOL II.
    assert_eq!(with(vsc2, indexed, fd_indexed, "WRITE REC-B FROM A NOT INVALID KEY CONTINUE END-WRITE."), [""; 0]);
}

/// LOCKING in SELECT and OPEN and LOCK and WAIT in START, of Microsoft COBOL V2.0 with MS"2"
/// (HRLHLHDMSO01U913, U914, U916): no dialect of FLAG has them (HRCDRHCDIR39), though the chapter
/// has no icons.
#[test]
fn flags_of_micro_focus_on_microsoft_syntax() {
    let program = |flag: &str, select: &str, procedure: &str| {
        let source = format!(
            "$SET MS\"2\" FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\nOBJECT-COMPUTER. X.\n\
             INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"F\" ORGANIZATION IS RELATIVE \
             ACCESS MODE IS DYNAMIC RELATIVE KEY IS K{select}.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F LABEL RECORDS ARE STANDARD. 01 R PIC X.\n\
             WORKING-STORAGE SECTION.\n01 K PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    for f in ["ANS74", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"] {
        assert_eq!(program(f, " LOCKING IS MANUAL", "OPEN INPUT F."), ["LOCKING"], "{f}");
        assert_eq!(program(f, "", "OPEN LOCKING AUTOMATIC INPUT F."), ["LOCKING"], "{f}");
        assert_eq!(program(f, "", "OPEN INPUT F.\nSTART F LOCK WAIT."), ["LOCK", "WAIT"], "{f}");
    }
    assert_eq!(program("MF", " LOCKING IS MANUAL", "OPEN LOCKING AUTOMATIC INPUT F.\nSTART F LOCK WAIT."), [""; 0]);
}

/// CALL PROGRAM of Data General Interactive COBOL, with DG (HRLHLHDDGI01U914, HRCDRHCDIR2O), and
/// format 4 of VALUE of Siemens BS2000 COBOL, with BS2000, which DIALECT"BS2000" sets
/// (HRLHLHDSNI01U936): Micro Focus has them only with these directives, and FLAG reports them for
/// each dialect with icons, as their chapters have none.
#[test]
fn micro_focus_with_dg_and_bs2000() {
    let program = |directives: &str, data: &str, procedure: &str| {
        let source = format!(
            "$SET {directives} FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\nOBJECT-COMPUTER. X.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n 05 E PIC X OCCURS 4{data}.\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let call = "CALL PROGRAM \"P2\".";
    let values = [" VALUE FROM (2) \"A\" \"B\"", " VALUES ARE \"A\" REPEATED TO END", " VALUE \"A\" VALUE (3) \"B\" REPEATED 2 TIMES", " VALUE \"A\" \"B\""];
    assert_eq!(program("DG", "", call), [""; 0]);
    assert_ne!(program("NODG", "", call), [""; 0]);
    for v in values {
        assert_eq!(program("BS2000", v, ""), [""; 0], "{v}");
        assert_ne!(program("NOBS2000", v, ""), [""; 0], "{v}");
    }
    for f in ["ANS74", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"] {
        assert_ne!(program(&format!("DG FLAG\"{f}\""), "", call), [""; 0], "{f}");
        for v in values {
            assert_ne!(program(&format!("BS2000 FLAG\"{f}\""), v, ""), [""; 0], "{f} {v}");
        }
    }
    // A VALUE of the other formats is not taken as this one.
    assert_eq!(program("BS2000", " VALUE \"A\" \"B\" FROM (1)", ""), program("NOBS2000", " VALUE \"A\" \"B\" FROM (1)", ""));
    assert_eq!(program("BS2000 FLAG\"ANS85\"", " VALUE \"A\"", ""), program("FLAG\"ANS85\"", " VALUE \"A\"", ""));
}

/// The label declaratives, formats 2 and 3 of USE, have the icons OSVS VSC2 (HRLHLHPDFC0C of
/// Enterprise Developer 11.0): FLAG of the dialects without them reports the declarative; format 1,
/// the error declarative, has no box.
#[test]
fn flags_of_micro_focus_on_label_declaratives() {
    let program = |flag: &str, use_: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\nOBJECT-COMPUTER. X.\n\
             INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"F\".\n\
             DATA DIVISION.\nFILE SECTION.\nFD F LABEL RECORDS ARE STANDARD. 01 R PIC X.\n\
             PROCEDURE DIVISION.\nDECLARATIVES.\nD1 SECTION.\n{use_}\nP1.\nDISPLAY \"D\".\nEND DECLARATIVES.\nMAIN SECTION.\nM1.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    for f in ["ANS74", "ANS85", "ISO2002"] {
        assert_ne!(program(f, "USE AFTER STANDARD FILE LABEL PROCEDURE ON F."), [""; 0], "{f}");
        assert_eq!(program(f, "USE AFTER STANDARD ERROR PROCEDURE ON F."), [""; 0], "{f}");
    }
    for f in ["COBOL370", "OS390", "ENTCOBOL", "MF"] {
        assert_eq!(program(f, "USE AFTER STANDARD FILE LABEL PROCEDURE ON F."), [""; 0], "{f}");
    }
}

/// The position specification (HRLHLHDMSO01U908), ERASE in DISPLAY (HRLHLHDMSO01U910) and the
/// operands of EXHIBIT (HRLHLHDMSO01U911) of Microsoft COBOL: Micro Focus has them with the MS
/// directive, and FLAG reports them for each dialect, since the chapter has no icons.
#[test]
fn micro_focus_on_microsoft_screen_syntax() {
    let program = |directives: &str, procedure: &str| {
        let source = format!(
            "$SET {directives} FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\nOBJECT-COMPUTER. X.\nSPECIAL-NAMES. CONSOLE IS CRT.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        );
        let r = parse(&source, "MF");
        (r.valid, r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect::<Vec<_>>())
    };
    // Each: the statement, what Micro Focus without MS reports, and what FLAG reports after CONSOLE
    // of SPECIAL-NAMES (EXHIBIT is reported whole, as the outermost).
    let cases: [(&str, &[&str], &str); 3] = [
        ("DISPLAY (1, 1) A.", &["("], "("),
        ("DISPLAY ERASE.", &["ERASE"], "ERASE"),
        ("EXHIBIT NAMED (LIN + 1, COL) A ERASE UPON CRT.", &["(", "ERASE", "UPON"], "EXHIBIT"),
    ];
    for (s, without, flagged) in cases {
        assert_eq!(program("MS\"2\"", s), (true, vec![]), "{s}");
        assert_eq!(program("", s), (true, without.iter().map(|w| w.to_string()).collect()), "{s}");
        for f in ["ANS74", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"] {
            assert_eq!(program(&format!("MS\"2\" FLAG\"{f}\""), s), (true, vec!["CONSOLE".to_string(), flagged.to_string()]), "{f} {s}");
        }
    }
}

/// What the rest of the program tells, for FLAG of the dialects with icons, by the icons of the box
/// of each in Enterprise Developer 11.0: subscripts (GUID-651DDF89), a split key in READ
/// (HRLHLHPDFB10IMG) and START (HRLHLHPDFC18IMG), a procedure pointer in CALL (GUID-53ED6D97),
/// WRITE format 3 (HRLHLHPDFC33IMG), line sequential and report files (HRLHLHPDF302IMG,
/// HRLHLHRWRI01IMG), RECORDING MODE of an indexed file (HRLHLHPDF407IMG) and sort files
/// (HRLHLHPDF210IMG). What syntax objected to already holds is not said again.
#[test]
fn flags_of_micro_focus_by_icons_from_the_rest_of_the_program() {
    let all = ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"];
    let program = |flag: &str, environment: &str, data: &str, procedure: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n{environment}\n\
             DATA DIVISION.\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let each = |flag: &str, but: &[&str], words: &[&'static str]| -> Vec<&'static str> { if but.contains(&flag) { vec![] } else { words.to_vec() } };
    let table = "WORKING-STORAGE SECTION. 01 A PIC X(4). 01 T. 05 E PIC 9 OCCURS 3 INDEXED BY I. 01 J PIC 9.";
    let pointer = "WORKING-STORAGE SECTION. 01 PP USAGE PROCEDURE-POINTER.";
    let keyed = "WORKING-STORAGE SECTION. 01 A PIC 9. 01 T. 05 E OCCURS 3 ASCENDING KEY IS K INDEXED BY I. 10 K PIC 9.";
    assert_eq!(program("VSC2", "", keyed, "SEARCH ALL E WHEN 1 = K CONTINUE END-SEARCH."), ["1"]);
    assert_eq!(program("OSVS", "", keyed, "SEARCH ALL E WHEN 1 = K DISPLAY A."), [""; 0]);
    let files = |select: &str| format!("INPUT-OUTPUT SECTION. FILE-CONTROL. {select}");
    let fd = |clauses: &str| format!("FILE SECTION. FD F LABEL RECORDS ARE STANDARD{clauses}. 01 REC-A PIC X. 01 K PIC X.\nWORKING-STORAGE SECTION. 01 A PIC X.");
    let seq = files("SELECT F ASSIGN TO \"F\" ORGANIZATION IS SEQUENTIAL.");
    let line = files("SELECT F ASSIGN TO \"F\" ORGANIZATION IS LINE SEQUENTIAL.");
    let indexed = files("SELECT F ASSIGN TO \"F\" ORGANIZATION IS INDEXED RECORD KEY IS K.");
    let split = files("SELECT F ASSIGN TO \"F\" ORGANIZATION IS INDEXED RECORD KEY IS S = K REC-A.");
    let sort = |select: &str| files(&format!("SELECT F ASSIGN TO {select}."));
    let sd = "FILE SECTION. SD F. 01 REC-A PIC X.\nWORKING-STORAGE SECTION. 01 A PIC X.";
    for f in all {
        // An arithmetic expression as a subscript is ISO2002 and MF; a data name after an index name MF.
        assert_eq!(program(f, "", table, "MOVE T(I * 2) TO A."), each(f, &["ISO2002", "MF"], &["T"]), "{f}");
        assert_eq!(program(f, "", table, "MOVE T(I + J) TO A."), each(f, &["MF"], &["J"]), "{f}");
        assert_eq!(program(f, "", table, "MOVE T(I + 1) TO A."), [""; 0], "{f}");
        // A WHEN of SEARCH ALL with the key on the right is OSVS (HRLHLHPDFC06IMG).
        assert_eq!(program(f, "", keyed, "SEARCH ALL E WHEN K = 1 CONTINUE END-SEARCH."), [""; 0], "{f}");
        assert_eq!(program(f, "", keyed, "SEARCH ALL E WHEN 1 = K CONTINUE END-SEARCH."), each(f, &["MF"], &["1"]), "{f}");
        assert_eq!(program(f, "", keyed, "SEARCH ALL E WHEN A = K CONTINUE END-SEARCH."), each(f, &["MF"], &["A"]), "{f}");
        // SET (HRLHLHPDFC03): the words which one format alone has carry its icons. ADDRESS OF,
        // format 3, VSC2 (HRLHLHPDFC10IMG); ENTRY, format 8, MF (HRLHLHPDFC14IMG); =, SIZE and literals,
        // formats 18 and 21, NET JVM (GUID-C49355E8, GUID-CAD90412).
        let ws = "WORKING-STORAGE SECTION. 01 A PIC X.";
        assert_eq!(program(f, "", ws, "SET P TO ADDRESS OF A."), each(f, &["COBOL370", "OS390", "ENTCOBOL", "MF"], &["ADDRESS"]), "{f}");
        assert_eq!(program(f, "", ws, "SET PP TO ENTRY \"X\"."), each(f, &["MF"], &["ENTRY"]), "{f}");
        assert_eq!(program(f, "", ws, "SET A = B."), each(f, &["MF"], &["="]), "{f}");
        assert_eq!(program(f, "", ws, "SET SIZE A TO 3."), each(f, &["MF"], &["SIZE"]), "{f}");
        assert_eq!(program(f, "", ws, "SET A TO \"X\"."), each(f, &["MF"], &["\"X\""]), "{f}");
        // SET of names which only their usages tell (HRLHLHPDFC03): an event pointer, format 10 and 11,
        // MF (HRLHLHPDFC37IMG); a pointer UP BY, format 5, ISO2002 MF (HRLHLHPDFC11IMG); an object
        // reference, format 9, ISO2002 MF (HRLHLHPDFC35IMG); a condition value, format 20, NET JVM
        // (GUID-7E83ECBD). The usages themselves are reported too, by their own boxes.
        let events = "WORKING-STORAGE SECTION. 01 EP1 USAGE EVENT-POINTER. 01 EP2 USAGE EVENT-POINTER.";
        assert_eq!(program(f, "", events, "SET EP1 TO EP2."), each(f, &["MF"], &["EVENT-POINTER", "EVENT-POINTER", "EP1"]), "{f}");
        let pointers = "WORKING-STORAGE SECTION. 01 PTR USAGE POINTER. 01 N PIC 9.";
        let up = program(f, "", pointers, "SET PTR UP BY N.");
        assert_eq!(up.contains(&"PTR".to_string()), !matches!(f, "ISO2002" | "MF"), "{f}: {up:?}");
        let objects = "WORKING-STORAGE SECTION. 01 O1 USAGE OBJECT REFERENCE. 01 O2 USAGE OBJECT REFERENCE.";
        let set = program(f, "", objects, "SET O1 TO O2.");
        assert_eq!(set.contains(&"O1".to_string()), !matches!(f, "ISO2002" | "MF"), "{f}: {set:?}");
        let values = "WORKING-STORAGE SECTION. 01 V1 CONDITION-VALUE. 01 V2 CONDITION-VALUE.";
        let set = program(f, "", values, "SET V1 TO V2.");
        assert_eq!(set.contains(&"V1".to_string()), f != "MF", "{f}: {set:?}");
        // STOP: GIVING and RETURNING are format 2, MF (HRLHLHPDFC20IMG); ITERATOR format 3, NET JVM
        // (GUID-BA83AAC3).
        assert_eq!(program(f, "", ws, "STOP RUN GIVING 1."), each(f, &["MF"], &["GIVING"]), "{f}");
        assert_eq!(program(f, "", ws, "STOP RUN RETURNING A."), each(f, &["MF"], &["RETURNING"]), "{f}");
        assert_eq!(program(f, "", ws, "STOP ITERATOR."), each(f, &["MF"], &["ITERATOR"]), "{f}");
        // A procedure pointer: its usage and CALL are MF and COB370.
        let pointers = each(f, &["COBOL370", "OS390", "ENTCOBOL", "MF"], &["PROCEDURE-POINTER", "PP"]);
        assert_eq!(program(f, "", pointer, "CALL PP."), pointers, "{f}");
        // NOT INVALID KEY and END-WRITE of a sequential file are MF.
        let write = "WRITE REC-A FROM A NOT INVALID KEY CONTINUE END-WRITE.";
        assert_eq!(program(f, &seq, &fd(""), write), each(f, &["MF"], &["NOT", "END-WRITE"]), "{f}");
        assert_eq!(program(f, &indexed, &fd(""), write), [""; 0], "{f}");
        // INVALID KEY of a sequential file is format 3, OSVS VSC2 MF (HRLHLHPDFC0E); a bare
        // END-WRITE is also format 1 (HRLHLHPDFC31IMG), with no box.
        let invalid = "WRITE REC-A FROM A INVALID KEY CONTINUE END-WRITE.";
        let words = if matches!(f, "ANS85" | "ISO2002") { vec!["INVALID", "END-WRITE"] } else { each(f, &["MF"], &["END-WRITE"]) };
        assert_eq!(program(f, &seq, &fd(""), invalid), words, "{f}");
        assert_eq!(program(f, &seq, &fd(""), "WRITE REC-A FROM A END-WRITE."), [""; 0], "{f}");
        // START with one name: of a file if the program has the file (format 1, HRLHLHPDFC17IMG),
        // else of a thread, MF (format 3, HRLHLHPDFC45IMG).
        assert_eq!(program(f, &indexed, &fd(""), "START F."), [""; 0], "{f}");
        assert_eq!(program(f, &indexed, &fd(""), "START A."), each(f, &["MF"], &["A"]), "{f}");
        // A line sequential file is MF and XOPEN.
        assert_eq!(program(f, &line, &fd(""), ""), each(f, &["MF"], &["LINE", "FD"]), "{f}");
        // In a sort file, EXTERNAL after ASSIGN and FILE STATUS are MF.
        assert_eq!(program(f, &sort("EXTERNAL \"F\""), sd, ""), each(f, &["MF"], &["EXTERNAL"]), "{f}");
        assert_eq!(program(f, &sort("\"F\" FILE STATUS IS A"), sd, ""), each(f, &["MF"], &["FILE"]), "{f}");
        // In a report file, RECORDING MODE is OSVS, DATA RECORDS OSVS and MF.
        assert_eq!(program(f, &seq, &fd(" REPORT R RECORDING MODE IS F"), ""), each(f, &["MF"], &["RECORDING"]), "{f}");
        assert_eq!(program(f, &seq, &fd(" REPORT R DATA RECORDS ARE REC-A"), ""), each(f, &["MF"], &["DATA"]), "{f}");
    }
    // RECORDING MODE of an indexed file is MF: ANS85 and ISO2002 object to the clause already.
    let mode = |f: &str| program(f, &indexed, &fd(" RECORDING MODE IS F"), "");
    assert_eq!(all.map(mode), [vec!["RECORDING"], vec!["F"], vec!["F"], vec!["F"], vec!["RECORDING"], vec![]]);
    // A split key is ISO2002 and MF in SELECT and READ, MF alone in START; its `=` is MF alone, as
    // `SOURCE IS` is ISO2002 (GUID-7691A938).
    let keys = |f: &str| program(f, &split, &fd(""), "READ F KEY IS S.\nSTART F KEY IS = S.");
    let three = vec!["S", "S", "S"];
    assert_eq!(all.map(keys), [three.clone(), three.clone(), three.clone(), three, vec!["=", "S"], vec![]]);
}

/// FLAG of the dialects with icons on boxes which needed a part of the grammar of their own: these
/// are OSVS, VSC2 and MF, so ANS85 and ISO2002 report them, and sentences before a paragraph,
/// which are ISO2002 too, only ANS85 (GUID-BAE7479C, HRLHLHPDF40C, GUID-2A637728, HRLHLHPDF912IMG,
/// HRLHLHPDF601, HRLHLHPDF801IMG, HRLHLHPDF80D and HRLHLHCOMP02 of Enterprise Developer 11.0).
#[test]
fn flags_of_micro_focus_by_icons_on_boxes_of_their_own() {
    let all = ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"];
    let program = |flag: &str, environment: &str, data: &str, procedure: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n{environment}\n\
             DATA DIVISION. WORKING-STORAGE SECTION. 01 A PIC X. 01 J PIC 9.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let flagged = |environment: &str, data: &str, procedure: &str| {
        all.into_iter().filter(|f| !program(f, environment, data, &format!("MAIN.\n{procedure}")).is_empty()).collect::<Vec<_>>()
    };
    let ours = ["ANS85", "ISO2002"];
    assert_eq!(flagged("", "01 B PIC 9 BLANK WHEN ZERO.", ""), [""; 0]);
    assert_eq!(flagged("", "01 B PIC 9 BLANK WHEN ZEROS.", ""), ours);
    assert_eq!(program("ANS85", "", "01 B PIC 9 BLANK WHEN ZEROES.", "MAIN."), ["ZEROES"]);
    assert_eq!(flagged("", "01 T. 05 E PIC 9 OCCURS 3 INDEXED BY I.", ""), [""; 0]);
    assert_eq!(flagged("", "01 T. 05 E PIC 9 OCCURS 3 INDEXED BY I INDEXED BY K.", ""), ours);
    assert_eq!(flagged("", "01 T. 05 E PIC 9 OCCURS 1 TO 3 DEPENDING ON J.", ""), [""; 0]);
    assert_eq!(flagged("", "01 T. 05 E PIC 9 OCCURS 3 DEPENDING ON J.", ""), ours);
    assert_eq!(flagged("", "01 B PIC 9 COMP-5.", ""), ours);
    assert_eq!(flagged("", "", "GOBACK."), ours);
    // A function name in place of a mnemonic name.
    assert_eq!(flagged("", "", "ACCEPT A FROM SYSIN."), ours);
    assert_eq!(flagged("CONFIGURATION SECTION. SPECIAL-NAMES. SYSIN IS INP.", "", "ACCEPT A FROM INP."), [""; 0]);
    assert_eq!(flagged("", "", "DISPLAY A UPON SYSOUT."), ours);
    assert_eq!(program("ANS85", "", "", "MAIN.\nDISPLAY A UPON SYSOUT."), ["SYSOUT"]);
    assert_eq!(flagged("CONFIGURATION SECTION. SPECIAL-NAMES. SYSOUT IS OUTP.", "", "DISPLAY A UPON OUTP."), [""; 0]);
    // Sentences before the first paragraph.
    let leading = all.into_iter().filter(|f| !program(f, "", "", "DISPLAY A.").is_empty()).collect::<Vec<_>>();
    assert_eq!(leading, ["ANS85"]);
    // DISPLAY UPON COMMAND-LINE is MF and XOPEN, also for OS/VS COBOL (HRLHLHPDF205, HRLHLHPDF80D).
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. WORKING-STORAGE SECTION. 01 A PIC X.\n\
                PROCEDURE DIVISION.\nMAIN.\nDISPLAY A UPON COMMAND-LINE.\nSTOP RUN.\n";
    assert_eq!(objections(osvs, "MF"), ["COMMAND-LINE"]);
    // ID for IDENTIFICATION has OSVS, VSC2 and MF (HRLHLHPDFX01).
    let id = all
        .into_iter()
        .filter(|f| {
            let source = format!(
                "$SET FLAG\"{f}\" FLAGAS\"S\"\nID DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
                 PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
            );
            !objections(&source, "MF").is_empty()
        })
        .collect::<Vec<_>>();
    assert_eq!(id, ours);
    // COPY with a literal and SUPPRESS.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/copybooks");
    let copied = |flag: &str, copy: &str| {
        let source = format!(
            "      $SET FLAG\"{flag}\" FLAGAS\"S\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n\
             \x20      COPY {copy}.\n       PROCEDURE DIVISION.\n       MAIN.\n           STOP RUN.\n"
        );
        let strict = Dialect::from_name("MF");
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![folder.clone()], strict, dialect: strict, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?}", r.errors);
        r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(copied("ANS85", "DATAHEAD"), [""; 0]);
    assert_eq!(copied("ANS85", "DATAHEAD SUPPRESS"), ["SUPPRESS"]);
    assert_eq!(copied("COBOL370", "DATAHEAD SUPPRESS"), [""; 0]);
    assert_eq!(copied("ANS85", "\"DATAHEAD\""), ["\"DATAHEAD\""]);
}

/// The diagrams of the identification and environment divisions, the compilation group and the
/// compiler-directing statements of Enterprise Developer 11.0, compared with the grammar.
#[test]
fn micro_focus_by_the_diagrams_of_the_units_and_the_environment() {
    let flag = |f: &str, rest: &str| objections(&format!("$SET FLAG\"{f}\" FLAGAS\"S\"\n{rest}"), "MF");
    let one = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\nEND PROGRAM P.\n";
    let two = format!("{one}IDENTIFICATION DIVISION. PROGRAM-ID. Q.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\nEND PROGRAM Q.\n");
    // A second source unit is ISO2002 and MF (HRLHLHPDF101).
    assert_eq!(flag("ANS85", one), [""; 0]);
    assert_eq!(flag("ANS85", &two), ["IDENTIFICATION"]);
    assert_eq!(flag("ISO2002", &two), [""; 0]);
    // A nested program is drawn in the procedure division (HRLHLHPDF101); IBM draws it after the
    // four divisions, each optional (p. 84 of the Enterprise COBOL 6.4 Language Reference).
    let nested = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION. 01 W PIC X.\n\
                  IDENTIFICATION DIVISION. PROGRAM-ID. N.\nEND PROGRAM N.\nEND PROGRAM P.\n";
    assert_eq!(objections(nested, "MF"), ["IDENTIFICATION"]);
    assert_eq!(objections(nested, "IBM"), [""; 0]);
    // A header without its period, as an edit leaves it, after a program without a procedure
    // division: the parse ends (it recursed without end when only DIVISION was looked for).
    let unfinished = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nIDENTIFICATION DIVISION\nPROGRAM-ID. N.\n";
    for dialect in ["IBM", "MF"] {
        parse(unfinished, dialect);
    }
    // The header of the configuration section left out is MF (GUID-D063F048): reported at the word
    // before it.
    let computer = |header: &str| {
        format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n{header}SOURCE-COMPUTER. X.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n")
    };
    assert_eq!(flag("ANS85", &computer("CONFIGURATION SECTION.\n")), [""; 0]);
    assert_eq!(flag("ANS85", &computer("")), ["."]);
    assert_eq!(flag("MF", &computer("")), [""; 0]);
    // The inner boxes of LOCK MODE: ROLLBACK and EXCLUSIVE MF, MULTIPLE ISO2002 (GUID-7691A938).
    let file = |lock: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO \"F\" ORGANIZATION INDEXED RECORD KEY K LOCK MODE IS {lock}.\n\
             DATA DIVISION. FILE SECTION. FD F. 01 R. 05 K PIC X.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        )
    };
    assert_eq!(flag("ISO2002", &file("MANUAL WITH LOCK ON MULTIPLE RECORDS")), [""; 0]);
    assert_eq!(flag("ISO2002", &file("MANUAL WITH ROLLBACK")), ["ROLLBACK"]);
    assert_eq!(flag("ISO2002", &file("EXCLUSIVE")), ["EXCLUSIVE"]);
    // END OPERATOR with the operator (HRLHLHPDF102).
    let operator = "CLASS-ID C.\nOPERATOR-ID + .\nPROCEDURE DIVISION USING BY VALUE A AS C B AS C RETURNING R AS C.\n\
                    END OPERATOR + .\nEND CLASS C.\n";
    assert!(parse(operator, "MF").valid, "{:?}", parse(operator, "MF").errors);
}

/// The diagrams of the data division of Enterprise Developer 11.0, compared with the grammar.
#[test]
fn micro_focus_by_the_diagrams_of_the_data_division() {
    let ws = |entries: &str| micro_focus("", &format!("WORKING-STORAGE SECTION.\n{entries}"), "STOP RUN.");
    // EXTERNAL AS (ISO2002, MF) and BY (MF), HRLHLHPDF316IMG.
    assert_eq!(ws("01 A PIC X EXTERNAL AS \"AX\".\n01 B PIC X IS EXTERNAL BY \"BX\"."), [""; 0]);
    // OCCURS repeated, an array of arrays (HRLHLHPDF333IMG).
    assert_eq!(ws("01 J BINARY-LONG OCCURS 3 OCCURS ANY.\n01 K BINARY-LONG OCCURS ANY ANY OCCURS 2."), [""; 0]);
    // TYPE type-name, a type of .NET or JVM, is only in the managed reference (simple-type-specifier
    // of GUID-40C97453); the COBOL language reference has no TYPE clause: NET JVM for FLAG.
    let typed = |f: &str| {
        objections(
            &format!(
                "$SET FLAG\"{f}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION.\n\
                 WORKING-STORAGE SECTION.\n01 X TYPE T.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
            ),
            "MF",
        )
    };
    for f in ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"] {
        assert_eq!(typed(f), ["TYPE"], "{f}");
    }
    assert_eq!(typed("MF"), [""; 0]);
    // BLOCK CONTAINS needs RECORDS or CHARACTERS (HRLHLHPDF312IMG).
    let file = |block: &str| {
        micro_focus(
            "INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO \"F\".",
            &format!("FILE SECTION. FD F {block}. 01 R PIC X."),
            "STOP RUN.",
        )
    };
    assert_eq!(file("BLOCK CONTAINS 2 RECORDS"), [""; 0]);
    assert_eq!(file("BLOCK CONTAINS 2"), ["2"]);
    // A qualified or subscripted name in LINE, COLUMN and the colours of a screen item
    // (HRLHLHPDF519IMG, HRLHLHPDF508IMG, HRLHLHPDF512IMG, HRLHLHPDF503IMG), and PROMPT with
    // CHARACTER (HRLHLHPDF524IMG).
    let screen = |entry: &str| {
        micro_focus(
            "",
            &format!(
                "WORKING-STORAGE SECTION. 01 G. 05 R PIC 99 OCCURS 3. 05 C PIC 99.\n\
                 SCREEN SECTION. 01 S1.\n{entry}"
            ),
            "DISPLAY S1.",
        )
    };
    assert_eq!(screen("05 LINE R(2) COLUMN C OF G VALUE \"X\" FOREGROUND-COLOR R(1) BACKGROUND-COLOR C OF G."), [""; 0]);
    assert_eq!(screen("05 LINE NUMBER IS PLUS R(1) COL + C IN G VALUE \"X\"."), [""; 0]);
    assert_eq!(screen("05 LINE C VALUE \"X\"."), [""; 0]);
    assert_eq!(screen("05 LINE 1 PIC X TO C PROMPT CHARACTER IS \"_\"."), [""; 0]);
    assert_eq!(screen("05 LINE 1 PIC X TO C PROMPT \"_\"."), ["\"_\""]);
}

/// FLAG by icons on the boxes of DECLARATIVES: sentences and paragraphs outside a section after
/// it (HRLHLHPDF601) and a declarative section without its header (HRLHLHRWRI23).
#[test]
fn flags_of_micro_focus_by_icons_on_declaratives() {
    let all = ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"];
    let flagged = |procedure: &str| {
        all.into_iter()
            .filter(|f| {
                let source = format!(
                    "$SET FLAG\"{f}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
                     PROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
                );
                !objections(&source, "MF").is_empty()
            })
            .collect::<Vec<_>>()
    };
    let declaratives = "DECLARATIVES.\nDECL SECTION.\nUSE AFTER STANDARD ERROR PROCEDURE ON INPUT.\nEND DECLARATIVES.\n";
    assert_eq!(flagged(&format!("{declaratives}M SECTION.\nMAIN.")), [""; 0]);
    assert_eq!(flagged(&format!("{declaratives}MAIN.")), ["ANS85"]);
    assert_eq!(flagged(&format!("{declaratives}M SECTION.\nMAIN.\nDISPLAY \"A\".\nN SECTION.\nNEXT-ONE.")), [""; 0]);
    // Paragraphs before the first section are in the same box, with or without declaratives;
    // paragraphs alone are format 2. The diagram of segmentation (HRLHLHSEGM01IMG) boxes the
    // left-out section header OSVS MF alone, but the general format is followed: not ISO2002.
    assert_eq!(flagged("MAIN.\nDISPLAY \"A\".\nM SECTION.\nNEXT-ONE."), ["ANS85"]);
    assert_eq!(flagged("MAIN.\nDISPLAY \"A\".\nNEXT-ONE."), [""; 0]);
    assert_eq!(flagged("M SECTION.\nMAIN.\nDISPLAY \"A\"."), [""; 0]);
    // A declarative section without its USE sentence, VSC2 and MF by the rule of HRLHLHPDF601.
    let without_use = "DECLARATIVES.\nDECL SECTION.\nDISPLAY \"D\".\nEND DECLARATIVES.\nM SECTION.\nMAIN.";
    assert_eq!(flagged(without_use), ["ANS85", "ISO2002"]);
    let flag = |f: &str| {
        let source = format!("$SET FLAG\"{f}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nPROCEDURE DIVISION.\n{without_use}\nSTOP RUN.\n");
        objections(&source, "MF")
    };
    assert_eq!(flag("VSC2"), [""; 0]);
    assert_ne!(flag("OSVS"), [""; 0]);
    let without_header = "DECLARATIVES.\nUSE AFTER STANDARD ERROR PROCEDURE ON INPUT.\nEND DECLARATIVES.\nM SECTION.\nMAIN.";
    assert_eq!(flagged(without_header), ["ANS85", "ISO2002"]);
    let source = format!("$SET FLAG\"ANS85\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nPROCEDURE DIVISION.\n{without_header}\nSTOP RUN.\n");
    // What is left out is reported at the word before it: the period after DECLARATIVES.
    assert_eq!(objections(&source, "MF"), ["."]);
}

/// The header of the procedure division can be left out (format 2, HRLHLHPDF602IMG of Enterprise
/// Developer 11.0) only if no division comes before it and the division begins with a sentence
/// (HRLHLHPDF601 of 11.0; lrpdf6 of Net Express 4.0): Micro Focus refuses it after another division,
/// or before a paragraph or section header or DECLARATIVES, and FLAG"OSVS", "DOSVS" and "VSC2"
/// report it, as its box has only the icon MF.
#[test]
fn micro_focus_on_omitted_procedure_header() {
    let program = |set: &str, text: &str| parse(&format!("{set}{text}"), "MF");
    let alone = "MOVE \"X\" TO A.\nMAIN.\nSTOP RUN.\n";
    let r = program("", alone);
    assert!(r.valid, "{:?}", r.errors);
    assert!(r.warnings.is_empty());
    assert_eq!(r.tree.map_or(0, |tree| count(&tree, "moveStatement")), 1);
    for f in ["OSVS", "DOSVS", "VSC2"] {
        let r = program(&format!("$SET FLAG\"{f}\" FLAGAS\"S\"\n"), alone);
        assert!(r.valid, "{f}: {:?}", r.errors);
        assert!(!r.warnings.is_empty(), "{f}");
    }
    // Not before a paragraph or section header or DECLARATIVES.
    for text in ["MAIN.\nMOVE \"X\" TO A.\n", "DECLARATIVES.\nD SECTION.\nUSE AFTER ERROR PROCEDURE ON INPUT.\nEND DECLARATIVES.\nMOVE \"X\" TO A.\n", "M SECTION.\nMAIN.\nMOVE \"X\" TO A.\n", "MOVE \"X\" TO A.\nM SECTION.\nMAIN.\nSTOP RUN.\n"] {
        let r = program("", text);
        assert!(!r.valid || r.tree.is_none_or(|tree| count(&tree, "moveStatement") == 0), "{text}");
    }
    // Not after another division, in free or fixed format.
    let after = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nMOVE \"X\" TO A.\nSTOP RUN.\n";
    assert!(!program("", after).valid);
    let fixed = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
                 \x20      01 A PIC X.\n       MAIN.\n           MOVE \"X\" TO A.\n           STOP RUN.\n";
    let config = ParserConfig { format: SourceFormat::FIXED, strict: Dialect::from_name("MF"), ..Default::default() };
    assert!(!CobolParser::new(config).unwrap().parse_string(fixed).valid);
}


/// A segment number is an integer from 0 to 99 (HRLHLHSEGM01S008F001), a literal: a name after a
/// section header is the paragraph after a header without its period, which is OS/VS COBOL
/// (HRLHLHPDF601IMG), not a segment number.
#[test]
fn segment_number_is_a_literal() {
    let program = |flag: &str, procedure: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION.\nSOURCE-COMPUTER. X.\nOBJECT-COMPUTER. X.\nDATA DIVISION.\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    assert_eq!(program("ANS85", "M SECTION 10.\nP1."), [""; 0]);
    assert_ne!(program("ANS85", "M SECTION\nP1."), [""; 0]);
    assert_eq!(program("OSVS", "M SECTION\nP1."), [""; 0]);
}

/// The phrases of INITIALIZE: NonStop has only REPLACING (its manual of 2018), ACUCOBOL-GT
/// also WITH FILLER, but not VALUE or DEFAULT (Reference Manual 8.1.3, 6-232).
#[test]
fn phrases_of_initialize() {
    let data = "01 G PIC X.";
    let phrases = |dialect: &str| -> Vec<bool> {
        ["WITH FILLER", "ALL TO VALUE", "TO DEFAULT", "REPLACING ALPHANUMERIC DATA BY 'A'"]
            .iter()
            .map(|p| !objections(&program(data, &format!("INITIALIZE G {p}.")), dialect).is_empty())
            .collect()
    };
    assert_eq!(phrases("TANDEM"), [true, true, true, false]);
    assert_eq!(phrases("ACU"), [false, true, true, false]);
}

/// The standards have no OCCURS at level 01 or 77 (5.8.3 of ANSI X3.23-1985, 13.16.36.2 of the
/// FCD of 2001, 13.18.37.2 of the CD 1.2 of 2009); other dialects are not checked for it.
#[test]
fn occurs_at_level_01() {
    for dialect in ["ISO:1985", "ISO:2002", "ISO:2014"] {
        assert_eq!(directive_words("       01 T PIC X OCCURS 3.", dialect), ["OCCURS"], "{dialect}");
        assert_eq!(directive_words("       77 T PIC X OCCURS 3.", dialect), ["OCCURS"], "{dialect}");
        assert_eq!(directive_warnings("       01 G.\n         05 T PIC X OCCURS 3.", dialect), 0, "{dialect}");
    }
    assert_eq!(directive_warnings("       01 T PIC X OCCURS 3.", "MF"), 0);
}

/// Debugging lines: `D` since 1985, `>>D` since 2002, neither since 2014, which removed them
/// (Annex D.2 of the CD 1.2 of 2009).
#[test]
fn debugging_lines_of_the_standards() {
    let fixed = "      D01 X PIC X.";
    let floating = "       >>D 01 X PIC X.";
    let warnings = |dialect| [directive_warnings(fixed, dialect), directive_warnings(floating, dialect)];
    assert_eq!(warnings("ISO:1985"), [0, 1]);
    assert_eq!(warnings("ISO:2002"), [0, 0]);
    assert_eq!(warnings("ISO:2014"), [1, 1]);
    assert_eq!(warnings("ISO:2023"), [1, 1]);
    assert_eq!(warnings("IBM"), [0, 0]);
}

/// So in the other dialects: cobc 3.2 refuses `SYSOUT IS COMMAND-LINE` and, with the words of
/// Micro Focus, `SYSOUT IS PRINTER`, and takes `SYSIN IS CONSOLE`; ILE COBOL reserves CONSOLE.
#[test]
fn reserved_words_as_mnemonic_names_of_devices_elsewhere() {
    let with = |dialect: &str, special: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             CONFIGURATION SECTION. SPECIAL-NAMES. {special}\nDATA DIVISION. WORKING-STORAGE SECTION. 01 A PIC X.\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, dialect)
    };
    assert_eq!(with("GC", "SYSOUT IS COMMAND-LINE."), ["COMMAND-LINE"]);
    assert_eq!(with("GC", "SYSOUT IS PRINTER."), [""; 0]);
    assert_eq!(with("GC", "SYSIN IS CONSOLE."), [""; 0]);
    assert_eq!(with("ILE", "SYSIN IS CONSOLE."), ["CONSOLE"]);
    assert_eq!(with("IBM", "SYSIN IS CONSOLE."), [""; 0]);
}

/// NUMVAL-F, TEST-NUMVAL, TEST-NUMVAL-C and TEST-NUMVAL-F have no box on their diagrams, but the
/// line of icons ISO2002, ENT and MF at the top of their pages, as ABS (GUID-5166B535, BDDC067E,
/// 3BEA678D and 65449310 of Enterprise Developer 6.0 to 11.0).
#[test]
fn flags_of_micro_focus_on_numval_functions() {
    let osvs = "$SET FLAG\"OSVS\" FLAGAS\"S\"\n";
    let vsc2 = "$SET FLAG\"VSC2\" FLAGAS\"S\"\n";
    for f in ["NUMVAL-F", "TEST-NUMVAL", "TEST-NUMVAL-C", "TEST-NUMVAL-F"] {
        let source = program("01 A PIC X(5) VALUE '1'. 01 N PIC 9.", &format!("MOVE FUNCTION {f}(A) TO N.\nSTOP RUN."));
        assert_eq!(objections(&source, "MF"), [""; 0], "{f}");
        // OS/VS COBOL has no functions at all, nor a program without its environment division.
        assert_eq!(objections(&format!("{osvs}{source}"), "MF"), [".", "FUNCTION"], "{f}");
        assert_eq!(objections(&format!("{vsc2}{source}"), "MF"), [f], "{f}");
    }
}

/// Batch 4 of the comparison with the diagrams of Enterprise Developer 11.0: the common
/// elements, debugging, object orientation and the report writer.
#[test]
fn micro_focus_by_the_diagrams_of_the_rest() {
    let ws = "WORKING-STORAGE SECTION. 01 G. 05 T PIC 9 OCCURS 9. 01 I PIC 9. 01 A PIC 9. 01 PP USAGE PROCEDURE-POINTER.";
    // An arithmetic subscript after a qualifier (HRLHLHCLANU045F002, HRLHLHCLAN26IMG), and
    // ADDRESS OF PROGRAM (HRLHLHCLAN36IMG).
    let statements = "MOVE T OF G (I * 2) TO A. MOVE T IN G (I, I + 1) TO A. SET PP TO ADDRESS OF PROGRAM \"SUB\".";
    assert_eq!(micro_focus("", ws, statements), [""; 0]);
    let flagged = |statement: &str| {
        ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"]
            .into_iter()
            .filter(|f| {
                let source = format!(
                    "$SET FLAG\"{f}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. {}\n\
                     PROCEDURE DIVISION.\nMAIN.\n{statement}\nSTOP RUN.\n",
                    ws.replace(" 01 PP USAGE PROCEDURE-POINTER.", "")
                );
                !objections(&source, "MF").is_empty()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(flagged("MOVE T OF G (I * 2) TO A."), ["ANS85", "COBOL370", "OS390", "ENTCOBOL"]);
    assert_eq!(flagged("MOVE T OF G (I + 1) TO A."), [""; 0]);
    // A declarative section with a segment number, and USE FOR DEBUGGING needs an operand
    // (HRLHLHDEBU04IMG).
    let debugging = |on: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nPROCEDURE DIVISION.\nDECLARATIVES.\nDECL SECTION 50.\n\
             USE FOR DEBUGGING{on}.\nEND DECLARATIVES.\nM SECTION.\nMAIN.\nSTOP RUN.\n"
        );
        parse(&source, "MF")
    };
    let r = debugging(" ON ALL PROCEDURES");
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    assert!(r.to_xml(false).contains("<debugDeclarative>"));
    assert!(!debugging("").to_xml(false).contains("<debugDeclarative>"));
    // CLASS-OBJECT with the division header (HRLHLHOOXT05IMG).
    let class = "IDENTIFICATION DIVISION. CLASS-ID. C INHERITS B.\nIDENTIFICATION DIVISION. CLASS-OBJECT.\n\
                 PROCEDURE DIVISION.\nEND CLASS-OBJECT.\nEND CLASS C.\n";
    assert_eq!(objections(class, "MF"), [""; 0]);
    // A report group: USAGE can be left out (HRLHLHRWRI21IMG), SIGN needs SEPARATE (HRLHLHRWRI0Y).
    let report = |entry: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO \"F\".\nDATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R.\n\
             WORKING-STORAGE SECTION. 01 A PIC S9.\nREPORT SECTION.\nRD R.\n01 TYPE DETAIL.\n{entry}\n\
             PROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        parse(&source, "MF")
    };
    let r = report("05 LINE 1 COLUMN 1 PIC X DISPLAY SOURCE A. 05 COLUMN 3 PIC S9 SIGN LEADING SEPARATE SOURCE A.");
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    assert!(!report("05 LINE 1 COLUMN 1 PIC S9 SIGN LEADING SOURCE A.").valid);
}

/// Boxes of Enterprise Developer 11.0 read enlarged three times. THREAD-LOCAL of a file is boxed
/// ANS85 in the skeleton of the file description (HRLHLHPDF301IMG) but MF in format 3 and on the
/// page of the clause (HRLHLHPDF303IMG, HRLHLHPDF40O): kept MF. CODE of the report description
/// (HRLHLHRWRI05IMG) matches the grammar. ROUNDED of COMPUTE is boxed MF (HRLHLHPDF816IMG) but is
/// of the standard of 1974: no FLAG reports it. COL of ACCEPT format 4 is boxed MF
/// (HRLHLHPDF804IMG), inside the box of the position, XOPEN MF, which FLAG reports at AT. INVOKE has
/// no exception phrases (HRLHLHPDF922 and its image).
#[test]
fn micro_focus_by_boxes_read_enlarged() {
    let source = |flag: &str, environment: &str, data: &str, procedure: &str| {
        format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n{environment}\n\
             DATA DIVISION.\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        )
    };
    let file = "INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO \"F\".";
    let thread_local = "FILE SECTION. FD F IS THREAD-LOCAL. 01 R PIC X.";
    assert_eq!(objections(&source("MF", file, thread_local, ""), "MF"), [""; 0]);
    let ibm = parse(&source("MF", file, thread_local, "").replace("$SET FLAG\"MF\" FLAGAS\"S\"\n", ""), "IBM");
    assert!(!ibm.valid || !ibm.warnings.is_empty());
    for code in ["CODE \"A\"", "WITH CODE \"A\""] {
        let report = format!("FILE SECTION. FD F REPORT IS R.\nREPORT SECTION.\nRD R {code}.\n01 TYPE DETAIL.\n05 LINE 1 COLUMN 1 PIC X VALUE \"A\".");
        assert_eq!(objections(&source("MF", file, &report, ""), "MF"), [""; 0], "{code}");
    }
    let ws = "WORKING-STORAGE SECTION. 01 N PIC 9V9. 01 A PIC X.";
    for flag in ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF", "VSC2", "OSVS"] {
        assert_eq!(objections(&source(flag, "", ws, "COMPUTE N ROUNDED = 1 / 3."), "MF"), [""; 0], "{flag}");
    }
    let col = objections(&source("VSC2", "", ws, "ACCEPT A AT LINE 1 COL 2."), "MF");
    let column = objections(&source("VSC2", "", ws, "ACCEPT A AT LINE 1 COLUMN 2."), "MF");
    assert_eq!((col, column), (["AT"].map(String::from).to_vec(), ["AT"].map(String::from).to_vec()));
    assert_eq!(objections(&source("MF", "", ws, "ACCEPT A AT LINE 1 COL 2."), "MF"), [""; 0]);
    let invoke = parse(&source("MF", "", &format!("{ws} 01 X OBJECT REFERENCE."), "INVOKE X \"M\" ON EXCEPTION CONTINUE END-INVOKE."), "MF");
    assert!(!invoke.valid || !invoke.warnings.is_empty());
}


/// Batch 3a of the comparison with the diagrams of Enterprise Developer 11.0: the procedure
/// division up to ADD, with the conditions, the functions and the managed statements.
#[test]
fn micro_focus_by_the_diagrams_of_the_procedure_division() {
    let ws = "WORKING-STORAGE SECTION. 01 A PIC X(20). 01 N PIC X(8) VALUE \"HOME\". 01 W PIC X(3).";
    // ACCEPT format 6 (GUID-8DFE6307), and format 3 needs KEY after ESCAPE and has no
    // exception phrases (HRLHLHPDF803IMG).
    let environment = "ACCEPT A FROM ENVIRONMENT N ON EXCEPTION MOVE \"EXC\" TO W NOT ON EXCEPTION MOVE \"OK\" TO W END-ACCEPT.";
    assert_eq!(micro_focus("", ws, environment), [""; 0]);
    assert_eq!(micro_focus("", ws, "ACCEPT A FROM ESCAPE KEY."), [""; 0]);
    // The name of the variable is a data item (the rules of format 6), not a literal.
    assert_eq!(micro_focus("", ws, "ACCEPT A FROM ENVIRONMENT \"HOME\"."), ["\"HOME\""]);
    assert_eq!(micro_focus("", ws, "ACCEPT A FROM ESCAPE."), ["ESCAPE"]);
    assert_eq!(micro_focus("", ws, "ACCEPT A FROM LINE NUMBER ON EXCEPTION MOVE \"EXC\" TO W END-ACCEPT."), ["ON"]);
    // RANDOM without an argument has no parentheses (HRLHLHPDF745IMG).
    assert_eq!(micro_focus("", "WORKING-STORAGE SECTION. 01 R PIC V9(5).", "COMPUTE R = FUNCTION RANDOM."), [""; 0]);
    // FOREVER is of GnuCOBOL: no manual of Micro Focus has it in PERFORM (GUID-77BEC52C).
    assert_eq!(micro_focus("", ws, "PERFORM FOREVER EXIT PERFORM END-PERFORM."), ["FOREVER"]);
    // The functions and the condition of a page with the icon MF alone.
    let flagged = |data: &str, statement: &str| {
        ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"]
            .into_iter()
            .filter(|f| {
                let source = format!(
                    "$SET FLAG\"{f}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION. {data}\n\
                     PROCEDURE DIVISION.\nMAIN.\n{statement}\nSTOP RUN.\n"
                );
                !objections(&source, "MF").is_empty()
            })
            .collect::<Vec<_>>()
    };
    let numbers = "01 X PIC 9V99. 01 Y PIC 9V99.";
    assert_eq!(flagged(numbers, "COMPUTE Y = FUNCTION FRACTION-PART(X)."), ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"]);
    assert_eq!(flagged(numbers, "COMPUTE Y = FUNCTION LENGTH-AN(X)."), ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"]);
}

/// SYNC can do without END-SYNC (GUID-B920BABB).
#[test]
fn sync_without_its_end() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION. 01 L OBJECT REFERENCE.\n\
                  PROCEDURE DIVISION.\nMAIN.\nSYNC ON L DISPLAY \"A\".\nSYNC L DISPLAY \"B\" END-SYNC.\nSTOP RUN.\n";
    let r = parse(source, "MF");
    assert!(r.valid, "{:?}", r.errors);
    assert_eq!(r.to_xml(false).matches("<syncStatement>").count(), 2);
}

/// Batch 3b of the comparison with the diagrams of Enterprise Developer 11.0: the statements
/// from ALTER to XML.
#[test]
fn micro_focus_by_the_diagrams_of_the_statements() {
    let ws = "WORKING-STORAGE SECTION. 01 A PIC X(9). 01 B PIC X(9). 01 C PIC 9.\n\
              01 T. 05 E PIC X OCCURS 9 INDEXED BY I.";
    // CHAIN without BY REFERENCE before OMITTED (GUID-0A73140E), START of a thread without
    // BY, INTO and BY (HRLHLHPDFC45IMG), XML PARSE without a procedure before another statement
    // (HRLHLHPDFC48IMG), EXHIBIT NAMED once for all (HRLHLHPDF12907IMG), EXIT PROGRAM GIVING.
    let statements = "IF C = 1 CHAIN \"X\" USING OMITTED A END-IF. START \"T\" USING CONTENT A RETURNING B.\n\
                      XML PARSE A DISPLAY B. EXHIBIT NAMED A B. EXIT PROGRAM GIVING 1.";
    assert_eq!(micro_focus("", ws, statements), [""; 0]);
    // COMMIT alone (HRLHLHPDF815IMG), GIVING only after EXIT PROGRAM (HRLHLHPDF911IMG).
    assert_eq!(micro_focus("", ws, "COMMIT WORK."), ["WORK"]);
    assert_eq!(micro_focus("", ws, "PERFORM X. STOP RUN. X. EXIT PARAGRAPH GIVING 1."), ["GIVING"]);
    // GO TO with several names needs DEPENDING (HRLHLHPDF913IMG, HRLHLHPDF914IMG).
    assert_eq!(micro_focus("", ws, "GO TO X Y DEPENDING ON C. X. Y."), [""; 0]);
    let source = format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. {ws}\nPROCEDURE DIVISION.\nMAIN.\nGO TO X Y.\nX.\nY.\n");
    let xml = parse(&source, "MF").to_xml(false);
    assert_eq!(xml.matches("<procedureName>").count(), 1, "{xml}");
    let flagged = |data: &str, statement: &str| {
        ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002", "MF"]
            .into_iter()
            .filter(|f| {
                let source = format!(
                    "$SET FLAG\"{f}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. {ws}\n\
                     {data}\n\
                     PROCEDURE DIVISION.\nMAIN.\n{statement}\nSTOP RUN.\n"
                );
                !objections(&source, "MF").is_empty()
            })
            .collect::<Vec<_>>()
    };
    let icons = ["ANS85", "COBOL370", "OS390", "ENTCOBOL", "ISO2002"];
    let conditions = "01 F PIC X. 88 F1 VALUE \"1\" FALSE \"0\". 88 F2 VALUE \"2\" FALSE \"0\".";
    // SEARCH without a statement after WHEN, MF (HRLHLHPDFC05IMG), and the same in SEARCH ALL,
    // VSC2 MF (HRLHLHPDFC06IMG).
    assert_eq!(flagged("", "SEARCH E WHEN E(I) = \"A\" END-SEARCH."), icons);
    assert_eq!(flagged("", "SEARCH E WHEN E(I) = \"A\" CONTINUE END-SEARCH."), [""; 0]);
    // UNSTRING without OR, OSVS MF (unstring-LR_GUID-A38A015F).
    assert_eq!(flagged("", "UNSTRING A DELIMITED \",\" \";\" INTO B."), icons);
    // CALL BY CONTENT: an identifier ANS85, a literal VSC2 MF (GUID-53ED6D97).
    assert_eq!(flagged("", "CALL \"S\" USING BY CONTENT A."), [""; 0]);
    assert_eq!(flagged("", "CALL \"S\" USING BY CONTENT \"X\"."), ["ANS85", "ISO2002"]);
    // END-IF after NEXT SENTENCE, VSC2 MF (GUID-49AC93D0).
    assert_eq!(flagged("", "IF C = 1 NEXT SENTENCE END-IF."), ["ANS85", "ISO2002"]);
    assert_eq!(flagged("", "IF C = 1 CONTINUE END-IF."), [""; 0]);
    // A comparison of pointers, VSC2 MF (HRLHLHPDF60E).
    assert_eq!(flagged("", "IF ADDRESS OF A = ADDRESS OF B CONTINUE END-IF."), ["ANS85", "ISO2002"]);
    // More groups of SET TO TRUE or FALSE, MF JVM NET (GUID-5A2A8882).
    assert_eq!(flagged(conditions, "SET F1 TO FALSE F2 TO TRUE."), icons);
    assert_eq!(flagged(conditions, "SET F1 TO FALSE."), ["ANS85", "COBOL370", "OS390"]);
}

/// What only the diagrams of Enterprise Developer and Visual COBOL 3.0 to 10.0 have (the fifth
/// batch): ADD without TO before GIVING (lrpdf807), CALL of a nested program or a prototype
/// (lrpdf829, ISO2002 MF) and SHARING WITH READ ONLY (lrpdf206 to 209).
#[test]
fn micro_focus_by_the_diagrams_of_3_0() {
    let file = "INPUT-OUTPUT SECTION. FILE-CONTROL.\nSELECT F ASSIGN TO 'X' SHARING WITH READ ONLY.";
    let fd = "FILE SECTION. FD F. 01 R PIC X.";
    let ws = "WORKING-STORAGE SECTION. 01 N PIC 9(4). 01 B PIC 9(4).";
    let at = |level: &str, environment: &str, data: &str, statements: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n{environment}\n\
             DATA DIVISION. {data}\nPROCEDURE DIVISION.\nMAIN.\n{statements}\n"
        );
        objections(&source, level)
    };
    // READ ONLY is of 3.0 alone (lrpdf206 to 209), not of 4.0, though both are level 19.
    assert_eq!(at("MF:VC-3.0", file, fd, "CONTINUE."), [""; 0]);
    assert_ne!(at("MF:VC-4.0", file, fd, "CONTINUE."), [""; 0]);
    assert_ne!(at("MF:LEVEL-20", file, fd, "CONTINUE."), [""; 0]);
    assert_ne!(micro_focus(file, fd, "CONTINUE."), [""; 0]);
    assert_eq!(micro_focus("", ws, "ADD N B GIVING N."), [""; 0]);
    assert!(parse(&program("01 N PIC 9(4). 01 B PIC 9(4).", "ADD N B GIVING N."), "MF").to_xml(false).contains("<giving>"));
    for call in ["CALL NESTED.", "CALL 'X' AS NESTED.", "CALL 'X' AS PROTO1."] {
        assert_eq!(micro_focus("", ws, call), [""; 0], "{call}");
    }
    let with = |flag: &str, statements: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nDATA DIVISION. {ws}\n\
             PROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    assert_eq!(with("ANS85", "CALL NESTED."), ["NESTED"]);
    assert_eq!(with("ISO2002", "CALL NESTED."), [""; 0]);
    assert_eq!(with("ANS85", "ADD N B GIVING N."), [""; 0]);
    // The header of the working-storage section left out where it comes first (GUID-CDE1F36E of
    // 5.0 to 7.0, levels 20 and 21); elsewhere it would hide a wrong entry of the section before.
    // 3.0 and 4.0 (lrcpro03) and 8.0 to 11.0 (HRLHLHPDF330IMG) do not box the header.
    let headless = "01 A PIC X. 01 B PIC 9.\nLINKAGE SECTION. 01 L PIC X.";
    for level in ["MF:LEVEL-20", "MF:LEVEL-21"] {
        assert_eq!(at(level, "", headless, "DISPLAY A B."), [""; 0], "{level}");
    }
    for level in ["MF:LEVEL-19", "MF:LEVEL-22", "MF"] {
        assert_ne!(at(level, "", headless, "DISPLAY A B."), [""; 0], "{level}");
    }
    let headerless = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION.\n01 A PIC X.\nPROCEDURE DIVISION.\nDISPLAY A.\n";
    assert!(parse(headerless, "MF").to_xml(false).contains("<workingStorageSection>"));
    assert_ne!(objections(headerless, "GC"), [""; 0]);
}

/// A method with neither DATA DIVISION nor WORKING-STORAGE SECTION, its entries right after
/// METHOD-ID and other sections after them: the class library of Personal COBOL 1.1 (guibase.cbl,
/// method "ConvertErrorCode", whose constants are copied from ooguierr.cpy), which is Object COBOL
/// 4.x, level 10, although lrcpro03 of Object COBOL 4.1 does not box the header; GUID-CDE1F36E of
/// 5.0 to 7.0 (levels 20 and 21) boxes both headers MF. Other levels report the omission.
#[test]
fn micro_focus_method_without_data_headers() {
    let class = |data: &str| {
        format!(
            "CLASS-ID. C1 INHERITS FROM B.\nCLASS-CONTROL. B IS CLASS \"base\".\nMETHOD-ID. \"M\".\n{data}\n\
             LOCAL-STORAGE SECTION. 78 EOFF VALUE 34.\nLINKAGE SECTION. 01 N PIC 9(4) COMP-5.\n\
             PROCEDURE DIVISION USING N.\nADD E1 EOFF TO N.\nEND METHOD \"M\".\nEND CLASS C1.\n"
        )
    };
    let headless = class("78 E1 VALUE 1. 78 E2 VALUE 2.");
    let tree = parse(&headless, "MF").to_xml(false);
    assert!(tree.contains("<workingStorageSection>") && tree.contains("<localStorageSection>"), "{tree}");
    for level in ["MF:OC-4.1", "MF:LEVEL-10", "MF:LEVEL-20", "MF:LEVEL-21", "MF:LEVEL-19", "MF:LEVEL-22", "MF"] {
        let with_header = objections(&class("WORKING-STORAGE SECTION. 78 E1 VALUE 1. 78 E2 VALUE 2."), level);
        let without = objections(&headless, level);
        if ["MF:OC-4.1", "MF:LEVEL-10", "MF:LEVEL-20", "MF:LEVEL-21"].contains(&level) {
            assert_eq!(without, with_header, "{level}");
        } else {
            assert_ne!(without, with_header, "{level}");
        }
    }
    // A constant can come first, after DATA DIVISION too (GUID-CDE1F36E): 78 is no levelNumber.
    let constant_first = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION.\n78 K VALUE 1.\n01 A PIC X.\n\
                          PROCEDURE DIVISION.\nDISPLAY A K.\n";
    assert!(parse(constant_first, "MF").to_xml(false).contains("<workingStorageSection>"));
    assert_eq!(objections(constant_first, "MF:LEVEL-20"), [""; 0]);
    assert_ne!(objections(constant_first, "MF:LEVEL-19"), [""; 0]);
    // A word which begins 78 is no level 78: `78TH` and `78-80` are one character-string each
    // (ISO 1989:1985 4.2.1; HRLHLHCLANU904, HRLHLHCLANU905), so where neither header is present the
    // omitted header does not begin at them and the method is refused (design/program-structure.md; STR-413).
    for data in ["78TH VALUE 1. 78 E2 VALUE 2.", "78-80 MAIN STREET. 78 E2 VALUE 2."] {
        for level in ["MF:OC-4.1", "MF:LEVEL-10", "MF:LEVEL-20", "MF:LEVEL-21"] {
            let r = parse(&class(data), level);
            assert!(!r.valid, "{level} {data}: {:?}", r.errors);
        }
    }
    // With DATA DIVISION. and no section header the body is looked for at the line: the omitted
    // header of the working-storage section does not take 78TH there either, and the message names
    // the sections of the data division, not an entry under a header it took.
    for level in ["MF:OC-4.1", "MF:LEVEL-10", "MF:LEVEL-20", "MF:LEVEL-21"] {
        let r = parse(&class("DATA DIVISION.\n78TH VALUE 1. 78 E2 VALUE 2."), level);
        assert!(!r.valid, "{level}: {:?}", r.errors);
        assert!(r.errors[0].text.contains("Last successful match: fileSection < body < dataDivision < methodData"), "{level}: {}", r.errors[0].text);
    }
}

/// What 5.0 added, which level 19 (3.0 and 4.0) reports and level 20 takes: `FROM` a literal in
/// `RELEASE` and `REWRITE` (lrpdfb11, lrpdfc40, lrpdfc02, lrpdfc03). `THREAD-LOCAL` in a file description is taken at level 19: lrpdf301 to lrpdf303 do not draw
/// it, but syntax rule 1 of HRLHLHPDF40O of 3.0 and 4.0 allows it there. What it draws is taken
/// at level 19, and so is all of `CLASS-ID` of 5.0, which the class header of the managed COBOL
/// reference of 3.0 has (GUID-44DDA603), although lrpdfx03 does not draw it, and all of
/// `METHOD-ID` of 5.0, which the method header of the managed COBOL reference of 3.0 and 4.0 has
/// (GUID-E8D2C1D1 of Visual COBOL 3.0 and 4.0), although lrpdf109 does not draw it: a level does
/// not tell managed from native code.
#[test]
fn micro_focus_what_5_0_added() {
    let file = |fd: &str, statement: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO 'X'.\nDATA DIVISION. FILE SECTION. FD F{fd}. 01 R PIC X.\nPROCEDURE DIVISION.\nMAIN.\n{statement}\n"
        )
    };
    let class = |header: &str| format!("CLASS-ID C1 {header}.\nEND CLASS C1.\n");
    let method = |header: &str| format!("CLASS-ID. C1.\nMETHOD-ID M1 {header}.\nPROCEDURE DIVISION.\nEND METHOD.\nEND CLASS C1.\n");
    let added = [file("", "REWRITE R FROM \"X\"."), file("", "RELEASE R FROM \"X\".")];
    for source in &added {
        assert_ne!(objections(source, "MF:LEVEL-19"), [""; 0], "{source}");
        assert_eq!(objections(source, "MF:LEVEL-20"), [""; 0], "{source}");
    }
    let mut drawn = vec![file("", "REWRITE R FROM R."), file("", "RELEASE R FROM R."), file(" IS THREAD-LOCAL", "CONTINUE.")];
    for h in ["IS PARTIAL", "IS FINAL IS ABSTRACT", "INHERITS FROM TS1", "USING PAR1", "STATIC", "PUBLIC", "INTERNAL", "PARTIAL", "FINAL", "ATTRIBUTE ATT1", "IMPLEMENTS TS2"] {
        drawn.push(class(h));
    }
    // SYNC, STATIC and EXTENSION go by the lists of changes, from level 16 (micro_focus_managed_by_the_lists_of_changes,
    // micro_focus_managed_by_level).
    for h in [
        "IS PUBLIC", "IS INTERNAL PROTECTED", "OVERRIDE", "REDEFINE", "IS FINAL", "IS ABSTRACT", "CUSTOM-ATTRIBUTE IS CLS1", "FOR IF1",
        "PUBLIC", "INTERNAL PROTECTED", "FINAL", "ABSTRACT", "ATTRIBUTE ATT1", "USING PAR1",
    ] {
        drawn.push(method(h));
    }
    for source in &drawn {
        assert_eq!(objections(source, "MF:LEVEL-19"), [""; 0], "{source}");
    }
}

/// The boxes of FLAG by level, where those of 3.0 to 5.0 differ from those of 6.0 to 11.0: an
/// icon of a mark may name levels (`ICONISO2002>=21`).
#[test]
fn micro_focus_flag_by_the_boxes_of_its_level() {
    let words = |level: &str, flag: &str, file: &str, data: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             INPUT-OUTPUT SECTION. FILE-CONTROL.\n{file}\nDATA DIVISION. FILE SECTION. FD F. 01 R PIC X.\n\
             WORKING-STORAGE SECTION. 01 K PIC 9(4). 01 K2 PIC X.\n{data}\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, level).len()
    };
    // Whether FLAG reports more with the syntax than without it.
    let flagged = |level: &str, flag: &str, (file, data): (&str, &str), (base_file, base_data): (&str, &str)| {
        words(level, flag, file, data) > words(level, flag, base_file, base_data)
    };
    let select = |clauses: &str| format!("SELECT F ASSIGN TO 'X' {clauses}.");
    // LOCK MODE: MF XOPEN in 3.0 to 5.0 (lrpdf206 to 209, HRLHLHPDF206IMG to 209IMG of 4.0 and 5.0);
    // 6.0 to 11.0 add ISO2002 (HRLHLHPDF209).
    let (lock, plain) = (select("LOCK MODE IS MANUAL"), select(""));
    assert!(flagged("MF:LEVEL-20", "ISO2002", (&lock, ""), (&plain, "")));
    assert!(!flagged("MF:LEVEL-21", "ISO2002", (&lock, ""), (&plain, "")));
    // OPTIONAL of a relative or indexed file: ANS85 in 3.0 to 5.0 (lrpdf208, 209), no box after;
    // of a sequential file, no box.
    let relative = select("ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY K");
    let optional = relative.replace("SELECT", "SELECT OPTIONAL");
    assert!(flagged("MF:LEVEL-20", "ANS74", (&optional, ""), (&relative, "")));
    assert!(!flagged("MF:LEVEL-21", "ANS74", (&optional, ""), (&relative, "")));
    let sequential = select("ORGANIZATION SEQUENTIAL");
    assert!(!flagged("MF:LEVEL-20", "ANS74", (&sequential.replace("SELECT", "SELECT OPTIONAL"), ""), (&sequential, "")));
    // INDEXED without ORGANIZATION: ANS85 in 3.0 to 5.0 (lrpdf209), XOPEN in 6.0 to 11.0.
    let (bare, organization) = (select("INDEXED RECORD KEY K2"), select("ORGANIZATION INDEXED RECORD KEY K2"));
    assert!(!flagged("MF:LEVEL-20", "ISO2002", (&bare, ""), (&organization, "")));
    assert!(flagged("MF:LEVEL-21", "ISO2002", (&bare, ""), (&organization, "")));
    // ALTERNATE without RECORD: OSVS VSC2 MF in 3.0 to 5.0 (lrpdf209), plain brackets after.
    let (without, with) = (select("ORGANIZATION INDEXED RECORD KEY K2 ALTERNATE KEY K"), select("ORGANIZATION INDEXED RECORD KEY K2 ALTERNATE RECORD KEY K"));
    assert!(flagged("MF:LEVEL-20", "ANS85", (&without, ""), (&with, "")));
    assert!(!flagged("MF:LEVEL-21", "ANS85", (&without, ""), (&with, "")));
    // WHEN SET TO FALSE: MF in 3.0 and 4.0 (HRLHLHPDF415IMG), ISO2002 added by 5.0, ENT by 6.0
    // (GUID-EF1A710F).
    let (falsity, truth) = ("01 C PIC X. 88 C1 VALUE 'A' WHEN SET TO FALSE 'B'.", "01 C PIC X. 88 C1 VALUE 'A'.");
    assert!(flagged("MF:LEVEL-19", "ISO2002", (&plain, falsity), (&plain, truth)));
    assert!(!flagged("MF:LEVEL-20", "ISO2002", (&plain, falsity), (&plain, truth)));
    assert!(flagged("MF:LEVEL-20", "ENTCOBOL", (&plain, falsity), (&plain, truth)));
    assert!(!flagged("MF:LEVEL-21", "ENTCOBOL", (&plain, falsity), (&plain, truth)));
}

/// The boxes of SET by level: format 4 of 4.0 to 6.0, ISO2002 MF, beside format 3, VSC2, with OF
/// not underlined (HRLHLHPDFC55IMG, HRLHLHPDFC10IMG), and FALSE of format 2, without a box in 4.0
/// and 5.0 (HRLHLHPDFC09IMG) and boxed MF ENT ISO2002 from 6.0 (GUID-5A2A8882).
#[test]
fn micro_focus_flag_of_set_by_level() {
    let words = |level: &str, flag: &str, statement: &str| {
        let source = format!(
            "$SET FLAG\"{flag}\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION.\n\
             WORKING-STORAGE SECTION. 01 P1 USAGE POINTER. 01 P2 USAGE POINTER. 01 C PIC X. 88 C1 VALUE 'A'.\n\
             LINKAGE SECTION. 01 L1 PIC X. 01 L2 PIC X.\nPROCEDURE DIVISION.\nMAIN.\n{statement}\nSTOP RUN.\n"
        );
        objections(&source, level).len()
    };
    let flagged = |level: &str, flag: &str, statement: &str| words(level, flag, statement) > words(level, flag, "CONTINUE.");
    // ADDRESS without OF is of format 4 alone, below level 22.
    for set in ["SET ADDRESS L1 TO ADDRESS L2.", "SET P1 TO ADDRESS L2.", "SET ADDRESS L1 TO NULL.", "SET ADDRESS L1 TO P2."] {
        for level in ["MF:LEVEL-19", "MF:LEVEL-20", "MF:LEVEL-21"] {
            assert!(!flagged(level, "ISO2002", set), "{level} {set}");
            assert!(flagged(level, "COBOL370", set), "{level} {set}");
        }
    }
    // With OF, either format: neither ISO2002 nor VSC2 reports it below level 22; ISO2002 from 22.
    for set in ["SET ADDRESS OF L1 TO ADDRESS OF L2.", "SET P1 TO P2.", "SET ADDRESS OF L1 TO NULL."] {
        assert!(!flagged("MF:LEVEL-21", "ISO2002", set), "{set}");
        assert!(!flagged("MF:LEVEL-21", "COBOL370", set), "{set}");
        assert!(flagged("MF:LEVEL-22", "ISO2002", set), "{set}");
        assert!(!flagged("MF:LEVEL-22", "COBOL370", set), "{set}");
    }
    // FALSE: under the icon ANS85 of the format at levels 19 and 20; MF ENT ISO2002 from 21.
    assert!(!flagged("MF:LEVEL-20", "ANS85", "SET C1 TO FALSE."));
    assert!(flagged("MF:LEVEL-21", "ANS85", "SET C1 TO FALSE."));
    assert!(!flagged("MF:LEVEL-21", "ISO2002", "SET C1 TO FALSE."));
}

/// The headers of classes and methods by level: IS before each of PARTIAL, FINAL and ABSTRACT in
/// CLASS-ID is of 3.0 and 4.0 (lrpdfx03), one IS before them all of 5.0 to 11.0 (CLASSIDID2010IMG),
/// and IS FINAL IS ABSTRACT of object COBOL at every level (HRLHLHOOXT02); CUSTOM-ATTRIBUTE IS in
/// METHOD-ID is of 3.0 and 4.0 (lrpdf109), the attribute clause in its place from 5.0
/// (GUID-AFDE1C5D). USING of CLASS-ID and REDEFINE of METHOD-ID have no box in 3.0 and 4.0, under
/// the icons ISO2002 and MF of their pages, and the box NET JVM from 5.0. FLAG does not report
/// format 21 of SET, a data item of .NET (GUID-CAD90412): only the types of .NET would tell it from
/// format 6.
#[test]
fn micro_focus_class_and_method_headers_by_level() {
    let class = |header: &str| format!("CLASS-ID C1 {header}.\nEND CLASS C1.\n");
    let method = |header: &str| format!("CLASS-ID. C1.\nMETHOD-ID M1 {header}.\nPROCEDURE DIVISION.\nEND METHOD.\nEND CLASS C1.\n");
    for source in [class("IS PARTIAL IS FINAL"), class("IS ABSTRACT IS PARTIAL"), method("CUSTOM-ATTRIBUTE IS CLS1")] {
        assert_eq!(objections(&source, "MF:LEVEL-19"), [""; 0], "{source}");
        assert_ne!(objections(&source, "MF:LEVEL-20"), [""; 0], "{source}");
        assert_ne!(objections(&source, "MF"), [""; 0], "{source}");
    }
    for source in [class("IS FINAL IS ABSTRACT"), class("IS PARTIAL FINAL ABSTRACT"), class("PARTIAL")] {
        assert_eq!(objections(&source, "MF"), [""; 0], "{source}");
    }
    let flagged = |level: &str, source: &str, base: &str| {
        let with = |s: &str| objections(&format!("$SET FLAG\"ISO2002\" FLAGAS\"S\"\n{s}"), level).len();
        with(source) > with(base)
    };
    for (source, base) in [(class("USING PAR1"), class("")), (method("REDEFINE"), method(""))] {
        assert!(!flagged("MF:LEVEL-19", &source, &base), "{source}");
        assert!(flagged("MF:LEVEL-20", &source, &base), "{source}");
    }
    let set = |statement: &str| {
        format!("$SET FLAG\"ANS85\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nPROCEDURE DIVISION.\nMAIN.\n{statement}\nSTOP RUN.\n")
    };
    assert_eq!(objections(&set("SET ID18 TO ID19."), "MF").len(), objections(&set("CONTINUE."), "MF").len());
}

/// The JVM COBOL reference of Visual COBOL 11.0 (GUID-8C5F2B20), and what of it only Enterprise
/// Developer 9.0 has.
#[test]
fn micro_focus_by_the_jvm_cobol_reference() {
    let ok = |source: &str| {
        let r = parse(source, "MF");
        assert!(r.valid, "{source}\n{:?}", r.errors);
        assert_eq!(objections(source, "MF"), [""; 0], "{source}");
    };
    let class = |members: &str| format!("CLASS-ID C1.\n01 F1 STRING.\n{members}\nEND CLASS C1.\n");
    let method = |data: &str, statements: &str| {
        class(&format!("METHOD-ID M1.\nLOCAL-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{statements}\nGOBACK.\nEND METHOD."))
    };
    // An indexer (GUID-3148BD21), and the words PROCEDURE DIVISION in a property (GUID-DC9A6B61).
    ok(&class(
        "01 ARR STRING OCCURS 100.\nINDEXER-ID STRING.\nPROCEDURE DIVISION USING BY VALUE I AS BINARY-LONG.\n\
         GETTER.\nSET PROPERTY-VALUE TO ARR[I]\nSETTER.\nSET ARR[I] TO PROPERTY-VALUE\nEND INDEXER.",
    ));
    ok(&class("PROPERTY-ID P1 BINARY-LONG.\nPROCEDURE DIVISION\nGETTER.\nSET PROPERTY-VALUE TO 1\nEND PROPERTY."));
    // A procedure division of an accessor's own, which no page draws, ends at the next accessor, also after a paragraph or a section.
    for statements in ["GETTER_ONE", "P1.\nCONTINUE.", "S1 SECTION.\nCONTINUE.\nP1.\nCONTINUE."] {
        let statements = statements.replace("GETTER_ONE", "SET PROPERTY-VALUE TO 1.");
        for next in ["SETTER.", "SETTER PRIVATE."] {
            let source = class(&format!("01 N BINARY-LONG.\nPROPERTY-ID P1 BINARY-LONG.\nGETTER.\nPROCEDURE DIVISION.\n{statements}\n{next}\nPROCEDURE DIVISION.\nSET N TO PROPERTY-VALUE.\nEND PROPERTY."));
            ok(&source);
            assert_eq!(count(&parse(&source, "MF").tree.unwrap(), "accessor"), 2, "{source}");
        }
    }
    // Elsewhere GETTER and SETTER are names of paragraphs.
    let r = parse("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nGETTER.\nCONTINUE.\nSETTER.\nGOBACK.\n", "MF");
    assert!(r.valid, "{:?}", r.errors);
    assert_eq!(count(&r.tree.unwrap(), "paragraph"), 2);
    // YIELDING in a signature (GUID-6B8BB4BF); PARAMS in the header (GUID-ED0FD1A6).
    ok(&class("ITERATOR-ID EVENS YIELDING RES AS BINARY-LONG STATIC.\nPROCEDURE DIVISION.\nGOBACK.\nEND ITERATOR."));
    ok(&class("METHOD-ID M2.\nPROCEDURE DIVISION USING PARAMS ARGS AS STRING OCCURS ANY.\nGOBACK.\nEND METHOD."));
    // CONSTRAINTS without IS, with a type specifier (GUID-C9A2889E).
    ok("CLASS-ID C2 USING T.\nCONSTRAINTS.\nCONSTRAIN T IMPLEMENTS TYPE IComparable REFERENCE TYPE.\nEND CLASS C2.\n");
    // A type of attributes (GUID-61E69698), and NAME before a property in an attribute (GUID-88EDFF44).
    ok("ATTRIBUTE-ID AUTHORATTRIBUTE PUBLIC USAGE IS CLASS METHOD MULTIPLE.\n01 AUTHORNAME STRING PROPERTY.\n\
        METHOD-ID NEW (AUTH AS STRING).\nSET AUTHORNAME TO AUTH\nEND METHOD.\nEND ATTRIBUTE.\n");
    ok(&class("01 BOOK STRING ATTRIBUTE AUTHOR(NAME AUTHORNAME = \"B. F.\")."));
    // Constants with a type (GUID-AD6B1202, GUID-F371F594).
    ok(&class("78 K1 BINARY-LONG VALUE 3 STATIC PUBLIC."));
    ok("ENUM-ID E1.\n78 RED BINARY-LONG VALUE 1.\n78 BLUE BINARY-LONG VALUE 2.\nEND ENUM.\n");
    // Expressions (GUID-CF8F85BD).
    let locals = "01 A STRING OCCURS ANY. 01 N BINARY-LONG OCCURS ANY. 01 S STRING. 01 O TYPE C1. 01 D TYPE D1.";
    for statement in [
        "SET A TO TABLE OF (\"a\" \"b\")",
        "SET N TO TABLE OF BINARY-LONG SIZE (3)",
        "SET O TO NEW C1(PROPERTY F1 = \"a\")",
        "INVOKE SELF::M2(PARAMETER X = 1)",
        "SET S TO NAME OF TYPE C1",
        "SET S TO NAME OF TYPE C1::M1",
        "IF S CONTAINS \"a\" CONTINUE END-IF",
        "INVOKE RUN D(1)",
        "INVOKE AWAIT O::M3()",
    ] {
        ok(&method(locals, statement));
    }
    // AUTO after VARYING, which 9.0 draws, is in an example of 10.0 too (GUID-F371F594).
    for dialect in ["MF:VC-9.0", "MF:VC-10.0", "MF:VC-11.0", "MF"] {
        assert_eq!(objections(&method(locals, "PERFORM VARYING AUTO C THROUGH A\nCONTINUE\nEND-PERFORM"), dialect), [""; 0], "{dialect}");
    }
    // What Enterprise Developer 9.0 has, which 10.0 left out and the English pages of 11.0 and 12.0 have
    // again, level 24: the PERFORM of JVM COBOL (GUID-0A827FF0; GUID-4FAFD785, GUID-1C3D56C7) and the
    // parameterized sections (GUID-B01D26E1, GUID-BDFEB990, GUID-507DB86F): reported at level 23 alone.
    let not_10 = |source: &str| {
        for dialect in ["MF:VC-9.0", "MF:LEVEL-22", "MF:VC-11.0", "MF"] {
            let r = parse(source, dialect);
            assert!(r.valid, "{dialect}: {source}\n{:?}", r.errors);
            assert_eq!(objections(source, dialect), [""; 0], "{dialect}: {source}");
            assert!(!r.tree.as_ref().is_some_and(skipped_statement), "{dialect} skips: {source}");
        }
        let r = parse(source, "MF:VC-10.0");
        assert!(r.valid, "MF:VC-10.0: {source}\n{:?}", r.errors);
        assert!(!r.warnings.is_empty() || r.tree.as_ref().is_some_and(skipped_statement), "MF:VC-10.0: {source}");
    };
    for statement in [
        "PERFORM VARYING S THROUGH \"abc\"\nCONTINUE\nEND-PERFORM",
        "PERFORM VARYING I AS BINARY-LONG FROM 1 BY 1 UNTIL EXIT\nEXIT PERFORM\nEND-PERFORM",
        "PERFORM USING X AS STRING = \"a\" Y AS STRING = \"b\"\nCONTINUE\nEND-PERFORM",
        "PERFORM USING AUTO Z = NEW C1()\nCONTINUE\nEND-PERFORM",
        "SET S TO S & \"a\"",
    ] {
        if statement.starts_with("SET") { ok(&method(locals, statement)) } else { not_10(&method(locals, statement)) }
    }
    // A section called as a function, with BY phrases (GUID-507DB86F of Enterprise Developer 9.0);
    // COMPUTE of boolean items (format 2 of HRLHLHPDF809).
    let program = |data: &str, statements: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n\
             MAIN SECTION.\n{statements}\nSTOP RUN.\nADDS SECTION (P1 AS BINARY-LONG, P2 AS BINARY-LONG) RETURNING R AS BINARY-LONG.\n\
             ADD P1 P2 GIVING R.\n"
        )
    };
    not_10(&program("01 N BINARY-LONG.", "COMPUTE N = ADDS(BY VALUE 1 BY VALUE 2)."));
    // A parameterized section which PERFORM gives arguments (format 4 of GUID-FF194F09 of 9.0).
    not_10(&program("01 N BINARY-LONG.", "PERFORM ADDS(1 2) RETURNING N."));
    // The header of the section ADDS is of 9.0 alone, so COMPUTE is tried with 9.0 there.
    let compute = program("01 B1 PIC 1(8). 01 B2 PIC 1(8).", "COMPUTE B1 = B1 B-AND B2.");
    assert!(parse(&compute, "MF:VC-9.0").valid);
    assert_eq!(objections(&compute, "MF:VC-9.0"), [""; 0]);
}

/// The bitwise operators of arithmetic expressions came with Server Express 4.0 SP2, Net Express 5.0 and Server Express 5.0
/// (lhpdf603, HRLHLPDF603S002): the chapters of Net Express 4.0 and Server Express 4.0 SP1 have none. Before level 11 the words
/// are not reserved, and are names of data items.
#[test]
fn micro_focus_bitwise_operators_by_version_hrlhlpdf603s002() {
    let program = |data: &str, statement: &str| format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 N PIC 9(4) COMP-5.\n{data}\nPROCEDURE DIVISION.\n{statement}\nSTOP RUN.\n");
    for expression in ["N B-AND 2", "N B-OR 2", "N B-XOR 2", "N B-EXOR 2", "B-NOT N"] {
        let source = program("", &format!("COMPUTE N = {expression}."));
        for version in ["MF:SX-4.0-SP2", "MF:NE-5.0", "MF:SX-5.0", "MF:VC-2.1", "MF:VC-2.3", "MF:VC-12.0", "MF"] {
            assert_eq!(objections(&source, version), [""; 0], "{version}: {expression}");
        }
        for version in ["MF:SX-2.2", "MF:NE-3.0", "MF:NE-4.0", "MF:SX-4.0-SP1"] {
            assert_ne!(objections(&source, version), [""; 0], "{version}: {expression}");
        }
    }
    // A boolean expression as a condition (HRLHLHPDF903), and one of numbers as the object of EVALUATE.
    let source = program("01 ONE PIC 1 USAGE BIT.", "IF ONE B-AND ONE DISPLAY 'A' END-IF.\nEVALUATE N WHEN N B-AND 1 DISPLAY 'B' END-EVALUATE.");
    for version in ["MF:LEVEL-14", "MF:VC-2.3", "MF"] {
        assert_eq!(objections(&source, version), [""; 0], "{version}");
    }
    assert_ne!(objections(&source, "MF:SX-4.0-SP1"), [""; 0]);
    let names = program(
        "01 B-AND PIC 9. 01 B-NOT PIC 9.",
        "ADD B-AND B-NOT GIVING N. COMPUTE N = B-NOT + B-AND.\nIF B-AND = 1 DISPLAY 'A' END-IF.\n\
         EVALUATE B-AND WHEN 1 DISPLAY 'B' WHEN B-NOT DISPLAY 'C' END-EVALUATE.",
    );
    for version in ["MF:OC-4.1", "MF:LEVEL-9"] {
        assert_eq!(objections_as_the_dialect(&names, version), [""; 0], "{version}");
    }
    // IBM has no such operators: the words are names, also of a class.
    for class in ["B-AND", "B-OR", "B-XOR", "B-EXOR"] {
        let source = format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\nSPECIAL-NAMES. CLASS {class} IS \"A\" THRU \"C\".\n\
             DATA DIVISION. WORKING-STORAGE SECTION.\n01 X PIC X(3).\nPROCEDURE DIVISION.\nIF X {class} DISPLAY 'A' END-IF.\n\
             IF X NOT {class} DISPLAY 'B' END-IF.\n\
             EVALUATE TRUE WHEN X {class} DISPLAY 'C' WHEN X NOT {class} DISPLAY 'D' END-EVALUATE.\nSTOP RUN.\n"
        );
        assert_eq!(objections(&source, "IBM:6.4"), [""; 0], "{class}");
        assert_eq!(parse(&source, "IBM:6.4").to_xml(false).matches("<classCondition>").count(), 4, "{class}");
    }
}

/// A subscript is an arithmetic expression (HRLHLHCLANU045F002), so an operator between two operands makes one subscript of them, and
/// B-NOT with its operand is one. Where the versions have no such operators the words are names, and each is a subscript of its own.
#[test]
fn micro_focus_bitwise_operators_in_subscripts_hrlhlhclanu045f002() {
    let program = |data: &str, name: &str| {
        format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 N PIC 9(4) COMP-5.\n{data}\nPROCEDURE DIVISION.\nDISPLAY {name}.\nSTOP RUN.\n")
    };
    // As the command line and the back ends parse: whether the words are names is asked of the dialect.
    let tree = |source: &str, version: &str| {
        let dialect = Some(Dialect::from_name(version).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict: dialect, dialect, ..Default::default() };
        CobolParser::new(config).unwrap().parse_string(source).to_xml(false)
    };
    for subscript in ["N B-AND 2", "N B-OR 2", "N B-XOR 2", "N B-EXOR 2", "B-NOT N", "1 B-OR N", "N + 1 B-OR 1"] {
        for table in ["E", "E OF T"] {
            let source = program("01 T. 02 E PIC X OCCURS 9.", &format!("{table}({subscript})"));
            for version in ["MF:SX-4.0-SP2", "MF:NE-5.0", "MF:SX-5.0", "MF:VC-2.1", "MF:VC-2.3", "MF:VC-12.0", "MF"] {
                assert_eq!(objections_as_the_dialect(&source, version), [""; 0], "{version}: {table}({subscript})");
                let tree = tree(&source, version);
                assert_eq!((tree.matches("<arithmeticExpression>").count(), tree.matches("<subscript>").count()), (1, 0), "{version}: {table}({subscript})");
            }
        }
    }
    // Others with the operators: cobc 3.2 shows the third element for E(N B-OR 1) with 2 in N, with -std=default (measured).
    for table in ["E", "E OF T"] {
        let source = program("01 T. 02 E PIC X OCCURS 9.", &format!("{table}(N B-OR 1)"));
        for (version, source) in [("GC", source.clone()), ("ISO:2002", source.replace("COMP-5", "BINARY"))] {
            assert_eq!(objections_as_the_dialect(&source, version), [""; 0], "{version}: {table}");
            let tree = tree(&source, version);
            assert_eq!((tree.matches("<arithmeticExpression>").count(), tree.matches("<subscript>").count()), (1, 0), "{version}: {table}");
        }
    }
    let data = "01 B-OR PIC 9. 01 B-NOT PIC 9. 01 T. 02 A OCCURS 9. 03 B OCCURS 9. 04 E PIC X OCCURS 9.";
    for table in ["E", "E OF T"] {
        let source = program(data, &format!("{table}(B-NOT B-OR 1)")).replace("COMP-5", "BINARY");
        for version in ["MF:OC-4.1", "MF:LEVEL-9", "IBM", "ISO:1985"] {
            assert_eq!(objections_as_the_dialect(&source, version), [""; 0], "{version}: {table}");
            let tree = tree(&source, version);
            assert_eq!((tree.matches("<arithmeticExpression>").count(), tree.matches("<subscript>").count()), (0, 3), "{version}: {table}");
        }
    }
}

/// The diagrams of Visual COBOL 11.0 which are not under a heading 一般形式 (the sixth batch).
#[test]
fn micro_focus_by_the_other_diagrams() {
    let class = |header: &str, body: &str| format!("{header}\n{body}\nEND CLASS C1.\n");
    let method = |header: &str| format!("{header}\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD.");
    // SERIALIZABLE (GUID-FCE41781); the signature anywhere in the list of METHOD-ID
    // (GUID-E8D2C1D1); an array type after AS (GUID-C37C8AC1).
    for (header, body) in [
        ("CLASS-ID C1 SERIALIZABLE.", method("METHOD-ID M1.")),
        ("CLASS-ID C1.", method("METHOD-ID M1 STATIC (A AS BINARY-LONG).")),
        ("CLASS-ID C1.", method("METHOD-ID M1 PUBLIC RETURNING R AS BINARY-LONG.")),
        ("CLASS-ID C1.", method("METHOD-ID M1 (A AS STRING OCCURS ANY) RETURNING R AS BINARY-LONG OCCURS 3.")),
        ("CLASS-ID C1.", "METHOD-ID M1 STATIC.\nPROCEDURE DIVISION USING BY VALUE ARGS AS STRING OCCURS ANY.\nGOBACK.\nEND METHOD.".into()),
    ] {
        assert_eq!(objections(&class(header, &body), "MF"), [""; 0], "{header} {body}");
    }
    // Declaratives in the procedure division of an object (HRLHLHPDF615IMG).
    let object = "IDENTIFICATION DIVISION. CLASS-ID. C.\nOBJECT.\nPROCEDURE DIVISION.\nDECLARATIVES.\nDS SECTION.\n\
                  USE AFTER ERROR PROCEDURE ON INPUT.\nEND DECLARATIVES.\nMETHOD-ID. M.\nPROCEDURE DIVISION.\nGOBACK.\n\
                  END METHOD M.\nEND OBJECT.\nEND CLASS C.\n";
    assert_eq!(objections(object, "MF"), [""; 0]);
    assert!(parse(object, "MF").to_xml(false).contains("<declaratives>"));
    // DATE-COMPILED in a constant (HRLHLHPDF40R).
    let constants = "WORKING-STORAGE SECTION. 78 C VALUE DATE-COMPILED. 78 D VALUE 1 + DATE-COMPILED.";
    assert_eq!(micro_focus("", constants, "DISPLAY C D."), [""; 0]);
    let ws = "WORKING-STORAGE SECTION. 01 A PIC X(9). 01 B PIC X(9).";
    // AND between the two values of a JSON boolean can be left out (GUID-003D2E80).
    let json = |and: &str| micro_focus("", ws, &format!("JSON PARSE A INTO B CONVERTING B FROM JSON BOOLEAN USING \"Y\" {and}\"N\" END-JSON."));
    assert_eq!(json(""), json("AND "));
    // EQUALS without TO (HRLHLHPDF621IMG).
    assert_eq!(micro_focus("", ws, "IF A EQUALS B CONTINUE END-IF."), [""; 0]);
    assert_eq!(micro_focus("", ws, "IF A EQUALS TO B CONTINUE END-IF."), ["TO"]);
    // XML GENERATE suppresses only zeros, spaces, low and high values (GUID-846684AB).
    assert_eq!(micro_focus("", ws, "XML GENERATE A FROM B SUPPRESS WHEN SPACES."), [""; 0]);
    assert_eq!(micro_focus("", ws, "XML GENERATE A FROM B SUPPRESS WHEN QUOTE."), ["QUOTE"]);
    // The periods after DECLARATIVES and END DECLARATIVES are required (HRLHLHPDF601IMG); a
    // declarative section header without its period is OSVS and MF.
    let declaratives = |flag: &str, section: &str| {
        format!(
            "{flag}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO \"F\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nPROCEDURE DIVISION.\n\
             DECLARATIVES.\n{section}\nUSE AFTER ERROR PROCEDURE ON F.\nEND DECLARATIVES.\nS SECTION.\nMAIN.\nSTOP RUN.\n"
        )
    };
    assert!(!parse(&declaratives("", "DS SECTION.").replace("DECLARATIVES.\n", "DECLARATIVES\n"), "MF").valid);
    let flag = |f: &str, section: &str| objections(&declaratives(&format!("$SET FLAG\"{f}\" FLAGAS\"S\"\n"), section), "MF");
    assert_eq!(flag("VSC2", "DS SECTION."), [""; 0]);
    assert_eq!(flag("VSC2", "DS SECTION"), ["DS"]);
    assert!(flag("ANS85", "DS SECTION").contains(&"DS".to_string()));
    assert_eq!(flag("OSVS", "DS SECTION"), flag("OSVS", "DS SECTION."));
    // USE needs a file or a mode (HRLHLHPDFC28IMG).
    assert!(!parse(&declaratives("", "DS SECTION.").replace(" ON F.", "."), "MF").to_xml(false).contains("<errorDeclarative>"));
    // The XML syntax is Micro Focus with PREPROCESS(PREXML) (HRLHLHXMLS01, BKDIDIXMLOS002, HRLHLHXMLS16).
    let xml = |flag: &str| {
        let source = format!(
            "{flag}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO \"F\" ORGANIZATION IS XML.\nDATA DIVISION.\nFILE SECTION.\nXD F.\n01 R PIC X COUNT IN C.\n\
             WORKING-STORAGE SECTION.\n01 C PIC 9.\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, "MF")
    };
    let prexml = "$SET PREPROCESS(PREXML) ENDP\n";
    assert_eq!(xml(prexml), [""; 0]);
    assert_eq!(xml(""), ["ORGANIZATION", "XD", "COUNT"]);
    assert_eq!(xml(&format!("{prexml}$SET NOPREPROCESS\n")), ["ORGANIZATION", "XD", "COUNT"]);
    assert!(xml(&format!("{prexml}$SET FLAG\"OSVS\" FLAGAS\"S\"\n")).contains(&"ORGANIZATION".to_string()));
    // COUNT IN after the OCCURS clause of an entry of the XML syntax: the example of BKDIDIXMLES007 of 5.0 to 11.0
    // (dixmle.htm of Server Express 4.0 SP2), `occurs 10 times count in library-book-count`. Without PREXML it is of 9.0 (HRLHLHPDF40F).
    let counted = |flag: &str, dialect: &str| {
        let data = "01 R1.\n05 B1 OCCURS 10 TIMES COUNT IN C1.\n10 F1 PIC X(80).\n01 C1 PIC 99.";
        objections(&format!("{flag}{}", program(data, "CONTINUE.")), dialect)
    };
    for dialect in ["MF:LEVEL-12", "MF:LEVEL-16", "MF:VC-5.0", "MF:VC-8.0", "MF:VC-9.0", "MF"] {
        assert_eq!(counted(prexml, dialect), [""; 0], "{dialect}");
    }
    for dialect in ["MF:VC-5.0", "MF:VC-8.0"] {
        assert_eq!(counted("", dialect), ["COUNT"], "{dialect}");
    }
}

/// The communication module of Micro Focus up to level 12, the syntax of the standard of 1974, and
/// with COMS85 what the standard of 1985 added, which the chapter marks ANS85 (atcomm of Server
/// Express 4.0 SP2). Later levels do not support it (COBCH1895).
#[test]
fn communication_of_micro_focus() {
    let with = |dialect: &str, directives: &str, cds: &str, procedure: &str| {
        let source = format!(
            "{directives}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 X PIC X(8).\n\
             COMMUNICATION SECTION.\n{cds}\nPROCEDURE DIVISION.\nMAIN.\n{procedure}\nSTOP RUN.\n"
        );
        objections(&source, dialect)
    };
    let cds = "CD I FOR INPUT SYMBOLIC QUEUE IS IQ STATUS KEY IS ISTAT MESSAGE COUNT IS ICNT.\nCD O FOR OUTPUT STATUS KEY IS OSTAT.";
    let of_1974 = "ACCEPT I MESSAGE COUNT. RECEIVE I MESSAGE INTO X NO DATA CONTINUE.\n\
                   SEND O FROM X WITH EMI AFTER ADVANCING 1 LINE. ENABLE INPUT I WITH KEY 'K'. DISABLE OUTPUT O KEY 'K'.";
    for level in ["MF:LEVEL-12", "MF:LEVEL-10"] {
        assert_eq!(with(level, "", cds, of_1974), [""; 0], "{level}");
    }
    for level in ["MF:LEVEL-13", "MF"] {
        assert_eq!(with(level, "", cds, "CONTINUE."), ["COMMUNICATION"], "{level}");
    }
    // COMS85 and DIALECT"ANS85", which sets it up to 4.0 (HRCDRHCDIR22, HRCDRHCDIRB0), do not bring it back.
    for level in ["MF:LEVEL-13", "MF:VC-2.3-U2", "MF:LEVEL-19"] {
        for directive in ["$SET COMS85\n", "$SET DIALECT\"ANS85\"\n"] {
            assert_eq!(with(level, directive, cds, "CONTINUE."), ["COMMUNICATION"], "{level} {directive}");
        }
    }
    let both = "CD B FOR I-O STATUS KEY IS BSTAT.";
    for (cds, procedure, objected) in [
        (both, "CONTINUE.", vec!["CD"]),
        (cds, "PURGE O.", vec!["PURGE"]),
        (cds, "RECEIVE I SEGMENT INTO X WITH DATA CONTINUE END-RECEIVE.", vec!["WITH", "END-RECEIVE"]),
        (cds, "SEND O FROM X WITH EMI REPLACING LINE.", vec!["REPLACING"]),
        (cds, "ENABLE I-O TERMINAL I KEY 'K'.", vec!["I-O"]),
    ] {
        assert_eq!(with("MF:LEVEL-12", "", cds, procedure), objected, "{procedure}");
        assert_eq!(with("MF:LEVEL-12", "$SET COMS85\n", cds, procedure), [""; 0], "{procedure}");
        assert_eq!(with("ISO:1985", "", cds, procedure), [""; 0], "{procedure}");
    }
    // DIALECT"ANS85" sets COMS85 (rhcdirb0 of Server Express 4.0; HRCDRHCDIRB0 of 2.1 to 4.0), DIALECT"MF" sets NOCOMS85
    // (rhcdirb7; HRCDRHCDIRB7).
    assert_eq!(with("MF:LEVEL-12", "$SET DIALECT\"ANS85\"\n", cds, "PURGE O."), [""; 0]);
    assert_eq!(with("MF:LEVEL-12", "$SET DIALECT\"ANS85\" DIALECT\"MF\"\n", cds, "PURGE O."), ["PURGE"]);
    // FLAGSTD (HRCDRHCDIR3E) by the table of the Communication module of the standard of 1985.
    let std = |levels: &str, procedure: &str| with("MF:LEVEL-12", &format!("$SET FLAGSTD\"{levels}\" FLAGAS\"S\"\n"), cds, procedure);
    let level1 = "ACCEPT I MESSAGE COUNT. RECEIVE I MESSAGE INTO X NO DATA CONTINUE. SEND O FROM X WITH EMI AFTER ADVANCING 1 LINE.";
    assert_eq!(std("H", "CONTINUE."), ["COMMUNICATION"]);
    assert_eq!(std("H C1", level1), [""; 0]);
    assert_eq!(std("H C1", "RECEIVE I SEGMENT INTO X."), ["SEGMENT"]);
    assert_eq!(std("H C1", "ENABLE INPUT I WITH KEY 'K'."), ["ENABLE"]);
    assert_eq!(std("H C2", "ENABLE INPUT I WITH KEY 'K'."), [""; 0]);
    assert_eq!(std("H C2 O", "ENABLE INPUT I WITH KEY 'K'."), ["WITH"]);
}

/// APPLY of OS/VS COBOL in I-O-CONTROL (HRLHLHPDF211IMG, HRLHLHPDF20A): Micro Focus has each
/// clause only with the directives that reserve its words; TO and ON are not underlined.
#[test]
fn apply_of_os_vs_with_its_directives() {
    let with = |set: &str, apply: &str| {
        let source = format!(
            "{set}IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\n\
             INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO 'X'.\nI-O-CONTROL. {apply}.\n\
             DATA DIVISION. FILE SECTION. FD F LABEL RECORDS ARE STANDARD. 01 R PIC X.\nWORKING-STORAGE SECTION. 01 A PIC X(8).\n"
        );
        objections(&source, "MF")
    };
    let cases = [
        ("APPLY WRITE-ONLY F", "WRITE-ONLY"),
        ("APPLY WRITE-ONLY ON F F", "WRITE-ONLY"),
        ("APPLY CORE-INDEX F", "CORE-INDEX"),
        ("APPLY CORE-INDEX ON F", "CORE-INDEX"),
        ("APPLY RECORD-OVERFLOW F", "RECORD-OVERFLOW"),
        ("APPLY REORG-CRITERIA A F", "REORG-CRITERIA"),
        ("APPLY REORG-CRITERIA TO A ON F", "REORG-CRITERIA"),
    ];
    for (apply, word) in cases {
        assert_eq!(with("", apply), [word], "{apply}");
        assert_eq!(with("$SET OSVS\n", apply), [""; 0], "{apply}");
    }
    // REORG-CRITERIA names one file.
    assert_ne!(with("$SET OSVS\n", "APPLY REORG-CRITERIA A F F"), [""; 0]);
    // DOSVS reserves WRITE-ONLY and CORE-INDEX, but not RECORD-OVERFLOW nor
    // REORG-CRITERIA (HRLHLHARES01U005).
    assert_eq!(with("$SET DOSVS\n", "APPLY CORE-INDEX F"), [""; 0]);
    assert_eq!(with("$SET DOSVS\n", "APPLY RECORD-OVERFLOW F"), ["RECORD-OVERFLOW"]);
    assert_eq!(with("$SET VSC2\"2\"\n", "APPLY WRITE-ONLY F"), [""; 0]);
}

/// PROGRAM and COLLATING are not underlined in OBJECT-COMPUTER (HRLHLHPDF203IMG, page
/// HRLHLHPDF204), so `SEQUENCE IS alphabet-name` alone is the clause, not more of the
/// computer name.
#[test]
fn object_computer_sequence_alone() {
    let source = |clause: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
             OBJECT-COMPUTER. X1 {clause}.\nSPECIAL-NAMES. ALPHABET A1 IS STANDARD-1.\n"
        )
    };
    for clause in ["SEQUENCE A1", "SEQUENCE IS A1", "PROGRAM SEQUENCE A1", "COLLATING SEQUENCE A1"] {
        assert_eq!(objections(&source(clause), "MF"), [""; 0], "{clause}");
    }
}

/// The header of the identification division before FUNCTION-ID is that of the function, not
/// a program of its own without PROGRAM-ID (HRLHLHPDZ118IMG).
#[test]
fn identification_header_of_a_function() {
    let source = "$SET FLAG\"ISO2002\" FLAGAS\"S\"\nIDENTIFICATION DIVISION. FUNCTION-ID. F1. END FUNCTION F1.\n";
    assert_eq!(objections(source, "MF"), [""; 0]);
}

/// The words at which strict mode of Micro Focus objects in a program in free format with these
/// lines in its procedure, preprocessed, with FLAG of this dialect, or without FLAG for `None`.
fn flagged_in_procedure(flag: Option<&str>, lines: &str) -> Vec<String> {
    let set = flag.map_or(String::new(), |f| format!("$SET FLAG\"{f}\" FLAGAS\"S\"\n"));
    let source = format!(
        "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
         SOURCE-COMPUTER. X.\nOBJECT-COMPUTER. X.\nDATA DIVISION.\nPROCEDURE DIVISION.\nPN1.\n{lines}\nSTOP RUN.\n"
    );
    let strict = Some(Dialect::from_name("MF").unwrap());
    let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, strict, dialect: strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(r.valid, "{:?} in {}", r.errors, source);
    // The text of `$DISPLAY` is told among the messages (HRLHLHCOMP0K).
    let flagged = r.warnings.iter().filter(|w| !w.to_string().contains(": $DISPLAY: "));
    flagged.map(|w| w.token.as_ref().map_or(String::new(), |t| t.text().to_string())).collect()
}

/// FLAG reaches the compiler-directing statements, which are read before the program, by the
/// icons of their pages (Enterprise Developer 11.0), as it flags all syntax which the dialect does
/// not have (HRCDRHCDIR39 of Visual COBOL 11.0): EJECT and SKIP1 to SKIP3 OSVS VSC2 MF
/// (HRLHLHCOMP0P, HRLHLHCOMP0Q), TITLE VSC2 MF (HRLHLHCOMP0R), $DISPLAY, $IF, $ELSE and $END MF
/// (HRLHLHCOMP0K to HRLHLHCOMP0N), $REGION MF (GUID-9D3EA245), >>DEFINE, >>IF and >>EVALUATE
/// ISO2002 ENT MF (GUID-1A4F8633, GUID-FA468BC8, GUID-6AF0F900; >>EVALUATE FALSE MF), REPLACE ANS85
/// (HRLHLHCOMP03), READY TRACE and RESET TRACE OSVS VSC2 (HRLHLHDEBU08, HRLHLHDEBU09).
#[test]
fn flag_reaches_the_compiler_directing_statements() {
    let cases: &[(&str, &[&str], &[&str])] = &[
        ("EJECT", &["ANS74", "ANS85", "ISO2002"], &["OSVS", "DOSVS", "VSC2", "COBOL370", "OS390", "ENTCOBOL", "MF"]),
        ("SKIP2", &["ANS74", "ANS85", "ISO2002"], &["OSVS", "VSC2", "COBOL370", "MF"]),
        ("TITLE \"T1\"", &["ANS74", "ANS85", "ISO2002", "OSVS", "DOSVS"], &["VSC2", "COBOL370", "ENTCOBOL", "MF"]),
        ("$DISPLAY T1", &["ANS74", "ANS85", "ISO2002", "OSVS", "VSC2", "ENTCOBOL"], &["MF"]),
        ("$IF K1 DEFINED\nDISPLAY \"T1\"\n$ELSE\nDISPLAY \"T2\"\n$END", &["ANS85", "ISO2002", "VSC2"], &["MF"]),
        ("$REGION R1\nDISPLAY \"T1\"\n$END-REGION", &["ANS85", "ENTCOBOL"], &["MF"]),
        (">>DEFINE CV1 AS 1", &["ANS74", "ANS85", "COBOL370", "OS390", "OSVS", "VSC2"], &["ISO2002", "ENTCOBOL", "MF"]),
        (">>IF CV1 IS DEFINED\nDISPLAY \"T1\"\n>>ELSE\nDISPLAY \"T2\"\n>>END-IF", &["ANS85", "OS390", "VSC2"], &["ISO2002", "ENTCOBOL", "MF"]),
        (">>EVALUATE TRUE\n>>WHEN CV1 IS DEFINED\nDISPLAY \"T1\"\n>>END-EVALUATE", &["ANS85", "COBOL370"], &["ISO2002", "ENTCOBOL", "MF"]),
        // Format 3 has the icon MF alone (GUID-6AF0F900).
        (">>EVALUATE FALSE\n>>WHEN CV1 IS DEFINED\nDISPLAY \"T1\"\n>>END-EVALUATE", &["ANS85", "ISO2002", "ENTCOBOL"], &["MF"]),
        ("READY TRACE.", &["ANS74", "ANS85", "ISO2002"], &["OSVS", "DOSVS", "VSC2", "COBOL370", "OS390", "ENTCOBOL", "MF"]),
        ("RESET TRACE.", &["ANS74", "ANS85", "ISO2002"], &["OSVS", "DOSVS", "VSC2", "COBOL370", "OS390", "ENTCOBOL", "MF"]),
        ("REPLACE ==T1== BY ==T2==.", &["ANS74", "OSVS", "DOSVS"], &["ANS85", "VSC2", "ISO2002", "MF"]),
    ];
    for (lines, flagged, not) in cases {
        assert_eq!(flagged_in_procedure(None, lines), [""; 0], "{lines} without FLAG");
        for flag in *flagged {
            assert_ne!(flagged_in_procedure(Some(flag), lines), [""; 0], "{lines} with FLAG\"{flag}\"");
        }
        for flag in *not {
            assert_eq!(flagged_in_procedure(Some(flag), lines), [""; 0], "{lines} with FLAG\"{flag}\"");
        }
    }
}

/// >>IF, >>ELSE and >>END-IF each fit on their line, and text-1 starts on a new one
/// (GUID-FA468BC8 of Enterprise Developer 11.0), so what follows the condition is no part of it.
#[test]
fn text_after_the_condition_of_if_directive() {
    assert_eq!(flagged_in_procedure(None, ">>IF CV1 IS DEFINED\nDISPLAY \"T1\"\n>>END-IF"), [""; 0]);
    assert_ne!(flagged_in_procedure(None, ">>IF CV1 IS DEFINED DISPLAY \"T1\" >>END-IF"), [""; 0]);
    assert_ne!(flagged_in_procedure(None, ">>IF CV1 IS DEFINED >>END-IF"), [""; 0]);
}

/// `$IF` asks for a constant of `$SET CONSTANT` as for one of level 78: "constant-name-1 はレベル 78 の記述項または CONSTANT
/// コンパイラ指令で定義する" (HRLHLHCOMP0N of Visual COBOL 11.0; the forms of CONSTANT are of HRCDRHCDIR24).
#[test]
fn constants_of_set_in_if_hrlhlhcomp0n() {
    for directive in ["CONSTANT K1 (1)", "CONSTANT KEY (1)", "CONSTANT KEY_1 (1)", "CONSTANT KEY \"1\"", "CONSTANT(KEY (1))", "/CONSTANT KEY(1)"] {
        let name = directive.trim_start_matches("/CONSTANT").trim_start_matches("CONSTANT").trim_start_matches([' ', '(']);
        let name = &name[..name.find([' ', '(']).unwrap()];
        let one = if directive.contains('"') { "\"1\"" } else { "1" };
        let text = format!(
            "$IF {name} DEFINED\nDISPLAY \"D1\"\n$ELSE\nDISPLAY \"D2\"\n$END\n$IF {name} = {one}\nDISPLAY \"V1\"\n$ELSE\nDISPLAY \"V2\"\n$END"
        );
        let config = ParserConfig { format: SourceFormat::FREE, dialect: Dialect::from_name("MF"), ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&format!("$SET {directive}\n{}", program("", &text)));
        assert!(r.valid, "{:?} with {directive}", r.errors);
        let text = r.tree.unwrap().program_text();
        let shown: Vec<_> = ["D1", "D2", "V1", "V2"].into_iter().filter(|w| text.contains(&format!("\"{w}\""))).collect();
        assert_eq!(shown, ["D1", "V1"], "{directive}");
    }
}

/// From 9.0 on the compiler of Micro Focus defines `__unix` or `__windows` for the platform, and
/// `__dotnet`, `__jvm` or `__native` for the code, for conditional compilation (the pages of $IF
/// and $DISPLAY of Visual COBOL and Enterprise Developer 9.0, HRLHLHCOMP0N and HRLHLHCOMP0K;
/// Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0, p. 37). Those of
/// 8.0, also of level 22, do not have them. The platform is that of the rules, `platform`, not the
/// computer which parses; there is no .NET code.
#[test]
fn constants_which_micro_focus_defines() {
    use cobaltite_parser::CodeTarget;
    let source = program(
        "",
        "$IF __native DEFINED\nDISPLAY \"N1\"\n$END\n$IF __jvm DEFINED\nDISPLAY \"J1\"\n$END\n\
         $IF __dotnet DEFINED\nDISPLAY \"D1\"\n$END\n$IF __windows DEFINED\nDISPLAY \"W1\"\n$END\n\
         $IF __unix DEFINED\nDISPLAY \"U1\"\n$END\n$IF __native NOT DEFINED\nDISPLAY \"X1\"\n$END",
    );
    use cobaltite_grammars::dialects::Platform;
    let shown_on = |dialect: &str, target: CodeTarget, platform: Option<Platform>| {
        let dialect_on = Dialect::from_name(dialect).map(|d| Dialect { platform, ..d });
        let config = ParserConfig { format: SourceFormat::FREE, dialect: dialect_on, target, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} with {dialect}", r.errors);
        let text = r.tree.unwrap().program_text();
        ["N1", "J1", "D1", "W1", "U1", "X1"].into_iter().filter(|w| text.contains(&format!("\"{w}\""))).collect::<Vec<_>>()
    };
    let shown = |dialect: &str, target: CodeTarget| shown_on(dialect, target, Some(Platform::Unix));
    // The platform is that of the rules, not the computer which parses.
    for dialect in ["MF", "MF:VC-9.0", "MF:LEVEL-22", "MF:VC-10.0", "MF:VC-11.0"] {
        assert_eq!(shown(dialect, CodeTarget::Native), ["N1", "U1"], "{dialect}");
        assert_eq!(shown(dialect, CodeTarget::Jvm), ["J1", "U1", "X1"], "{dialect}");
        assert_eq!(shown_on(dialect, CodeTarget::Native, Some(Platform::Windows)), ["N1", "W1"], "{dialect}");
        // Not known: both branches are kept, and the semantics refuses them (the test
        // `platform_constants_not_known` of cobaltite-interp).
        assert_eq!(shown_on(dialect, CodeTarget::Native, None), ["N1", "W1", "U1"], "{dialect}");
    }
    for dialect in ["MF:VC-8.0", "MF:LEVEL-21", "MF:LEVEL-12", "IBM", "GC"] {
        assert_eq!(shown(dialect, CodeTarget::Native), ["X1"], "{dialect}");
        assert_eq!(shown_on(dialect, CodeTarget::Native, None), ["X1"], "{dialect}");
    }
    // Names given from outside are defined with them.
    let config = ParserConfig {
        format: SourceFormat::FREE,
        dialect: Dialect::from_name("MF"),
        defines: vec!["__jvm".into()],
        ..Default::default()
    };
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(r.tree.unwrap().program_text().contains("\"J1\""));
    // Without the platform, `--define __windows` tells it: the other is then not defined.
    let config = ParserConfig {
        format: SourceFormat::FREE,
        dialect: Dialect::from_name("MF"),
        defines: vec!["__windows".into()],
        ..Default::default()
    };
    let text = CobolParser::new(config).unwrap().parse_string(&source).tree.unwrap().program_text();
    assert!(text.contains("\"W1\"") && !text.contains("\"U1\""), "{text}");
}

/// A compilation group may have no source unit in ISO2002 and MF: their box is around the outer
/// brackets (GUID-2E962680, page HRLHLHPDF101 of Enterprise Developer 11.0). FLAG of the others
/// reports it, without a word to put it on, also when there are directives alone; so does
/// GnuCOBOL, as cobc 3.2 refuses both ("PROGRAM-ID header missing").
#[test]
fn an_empty_compilation_group() {
    let warnings = |source: &str, dialect: &str| {
        let r = parse(source, dialect);
        assert!(r.valid, "{:?} in {source:?}", r.errors);
        r.warnings.iter().map(|w| (w.token.is_some(), w.text.clone())).collect::<Vec<_>>()
    };
    assert!(warnings("", "MF").is_empty());
    assert!(warnings("\n", "MF").is_empty());
    for flag in ["ISO2002", "MF"] {
        assert!(warnings(&format!("$SET FLAG\"{flag}\" FLAGAS\"S\"\n"), "MF").is_empty(), "{flag}");
    }
    for flag in ["ANS74", "ANS85", "COBOL370", "OS390", "ENTCOBOL", "OSVS", "VSC2"] {
        assert_eq!(warnings(&format!("$SET FLAG\"{flag}\" FLAGAS\"S\"\n"), "MF").len(), 1, "{flag}");
    }
    let empty = warnings("", "GC");
    assert_eq!(empty.len(), 1);
    assert!(!empty[0].0, "{empty:?}");
    assert_eq!(warnings(">>SOURCE FORMAT IS FREE\n", "GC").len(), 1);
}

/// A program of nothing but `END PROGRAM name.` is refused: the drawing leaves out all else
/// (HRLHLHPDZ113IMG), but program-name-1 of END PROGRAM is to be the name which a Program-ID
/// paragraph before it declares (HRLHLHPDF102 of Enterprise Developer 11.0; End Markers in lrpdf1
/// of Net Express 4.0), and there is none.
#[test]
fn a_program_of_its_end_marker_alone() {
    assert!(!parse("END PROGRAM PROG1.\n", "MF").valid);
    assert!(parse("PROGRAM-ID. PROG1. END PROGRAM PROG1.\n", "MF").valid);
}

/// Syntax by the release which brought it, from the lists of changes of each version (Cumulative
/// Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0): reported at the level
/// before it, taken from its own. 9.0 (level 22, p. 37): parameterized sections, PERFORM of them
/// and a section called as a function. 10.0 (level 23, p. 32): FREE ADDRESS OF, which GUID-AA225442
/// of 10.0 and 11.0 still does not draw; ENCODING in JSON GENERATE and JSON PARSE, which
/// GUID-EA039140 and GUID-B0078DBA of 10.0 and 11.0 do not draw; ENTRY-NAME and ENTRY-INTERFACE of
/// FUNCTION-ID, documentary (the syntax is that of pp. 95, 97 and 114 of the Language Reference of
/// IBM Enterprise COBOL 6.4, which no page of Micro Focus draws).
#[test]
fn micro_focus_by_the_list_of_changes() {
    let by_level = |source: &str, level: u32| {
        let before = format!("MF:LEVEL-{}", level - 1);
        let from = format!("MF:LEVEL-{level}");
        assert!(parse(source, &from).valid, "{from}: {source}");
        assert_eq!(objections(source, &from), [""; 0], "{from}: {source}");
        assert_eq!(objections(source, "MF"), [""; 0], "MF: {source}");
        assert_ne!(objections(source, &before), [""; 0], "{before}: {source}");
    };
    let program = |data: &str, statements: &str, sections: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n\
             MAIN SECTION.\n{statements}\nSTOP RUN.\n{sections}"
        )
    };
    // USAGE BIT and GROUP-USAGE: lhpdf40q and lhpdf40v of REUZE Developer 6.0d, whose level is 14; the books of Server Express and
    // Net Express 5.x, of level 12, have neither.
    for data in ["01 A PIC 1(4) USAGE BIT.", "01 A GROUP-USAGE IS BIT. 05 B PIC 1(4).", "01 A GROUP-USAGE NATIONAL. 05 B PIC N(4)."] {
        by_level(&program(data, "CONTINUE.", ""), 14);
    }
    // Cumulative Changes 12.0, p. 37: parameterized sections came with 9.0 (level 22); 10.0 and
    // 11.0 no longer have them (micro_focus_jvm_cobol_of_9_0).
    let adds = "ADDS SECTION (P1 AS BINARY-LONG, P2 AS BINARY-LONG) RETURNING R AS BINARY-LONG.\nADD P1 P2 GIVING R.\n";
    for statement in ["PERFORM ADDS(1 2) RETURNING N.", "COMPUTE N = ADDS(BY VALUE 1 BY VALUE 2)."] {
        let source = program("01 N BINARY-LONG.", statement, adds);
        assert_eq!(objections(&source, "MF:LEVEL-22"), [""; 0], "{source}");
        assert_ne!(objections(&source, "MF:LEVEL-21"), [""; 0], "{source}");
    }
    // Cumulative Changes 12.0, p. 32: what 10.0 (level 23) brought.
    let based = "01 P POINTER.\nLINKAGE SECTION. 01 X PIC X(8).";
    by_level(&program(based, "FREE ADDRESS OF X.", ""), 23);
    by_level(&program(based, "FREE ADDRESS X.", ""), 23);
    assert_eq!(objections(&program(based, "FREE P.", ""), "MF:LEVEL-19"), [""; 0]);
    let json = "01 A PIC X(80). 01 G. 05 F1 PIC X.";
    by_level(&program(json, "JSON GENERATE A FROM G ENCODING 1208.", ""), 23);
    by_level(&program(json, "JSON PARSE A INTO G WITH ENCODING 1208.", ""), 23);
    // The ENCODING phrase as IBM Enterprise COBOL 6.4 has it, FROM CODEPAGE too (pp. 373 and 383 of
    // SC27-8713-03), as p. 32 names it among what 10.0 took for compatibility with IBM 6.4.
    by_level(&program(json, "JSON GENERATE A FROM G ENCODING FROM CODEPAGE.", ""), 23);
    by_level(&program(json, "JSON PARSE A INTO G ENCODING FROM CODEPAGE.", ""), 23);
    // Cumulative Changes 12.0, p. 41: what 8.0 (level 22) brought to JSON GENERATE and JSON PARSE,
    // OMITTED, the WHEN phrases of SUPPRESS and CONVERTING, which GUID-EA039140 and GUID-B0078DBA
    // of 8.0 are the first to draw.
    for statement in [
        "JSON GENERATE A FROM G NAME OF F1 IS OMITTED.",
        "JSON GENERATE A FROM G SUPPRESS EVERY NUMERIC WHEN ZERO.",
        "JSON GENERATE A FROM G SUPPRESS F1 WHEN SPACE OR LOW-VALUE.",
        "JSON GENERATE A FROM G CONVERTING F1 TO JSON BOOLEAN USING 'Y'.",
        "JSON PARSE A INTO G NAME OF F1 IS OMITTED.",
        "JSON PARSE A INTO G CONVERTING F1 FROM JSON BOOLEAN USING 'Y' AND 'N'.",
    ] {
        by_level(&program(json, statement, ""), 22);
    }
    assert_eq!(objections(&program(json, "JSON GENERATE A FROM G NAME OF F1 IS 'f' SUPPRESS F1.", ""), "MF:LEVEL-19"), [""; 0]);
    assert_eq!(objections(&program(json, "JSON PARSE A INTO G NAME OF F1 IS 'f' SUPPRESS F1.", ""), "MF:LEVEL-20"), [""; 0]);
    // Cumulative Changes 12.0, p. 41: the NAME OF expression of JVM COBOL came with 8.0 (level 22),
    // tried there before a name qualified by another, which level 21 reads it as and reports.
    fn has_name_of(tree: &Rc<Tree>) -> bool {
        tree.is_node_named("nameOf") || tree.children().iter().any(has_name_of)
    }
    for value in ["NAME OF TYPE STRING", "NAME OF TYPE C1::M1"] {
        let source = format!("CLASS-ID C1.\nMETHOD-ID M1.\nLOCAL-STORAGE SECTION.\n01 S STRING.\nPROCEDURE DIVISION.\nSET S TO {value}\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n");
        for level in ["MF:LEVEL-22", "MF"] {
            let r = parse(&source, level);
            assert!(r.valid && r.warnings.is_empty() && r.tree.as_ref().is_some_and(has_name_of), "{level}: {value}");
        }
        assert_ne!(objections(&source, "MF:LEVEL-21"), [""; 0], "{value}");
    }
    // Format 5 of qualification, G1::N1 (HRLHLHCLANU045F001 of 9.0; Cumulative Changes 10.0, p. 22): a
    // qualified data name at every level, as only the analysis tells it from the access of a member
    // of an object; it reports it before 9.0 (qualification_with_colons in cobaltite-interp).
    fn has(tree: &Rc<Tree>, name: &str) -> bool {
        tree.is_node_named(name) || tree.children().iter().any(|c| has(c, name))
    }
    let qualified = program("01 G1. 05 N1 PIC X.\n01 S PIC X.", "MOVE G1::N1 TO S.", "");
    for level in ["MF:LEVEL-21", "MF:LEVEL-22", "MF"] {
        assert_eq!(objections(&qualified, level), [""; 0], "{level}");
        let tree = parse(&qualified, level).tree.unwrap();
        assert!(has(&tree, "qualifiedDataName") && !has(&tree, "memberAccess"), "{level}");
    }
    let function = |clauses: &str| {
        format!(
            "IDENTIFICATION DIVISION. FUNCTION-ID. F1 {clauses}.\nDATA DIVISION. LINKAGE SECTION. 01 R PIC X.\n\
             PROCEDURE DIVISION RETURNING R.\nGOBACK.\nEND FUNCTION F1.\n"
        )
    };
    for clauses in ["ENTRY-NAME IS LONGMIXED", "ENTRY-INTERFACE DLL", "ENTRY-INTERFACE IS STATIC ENTRY-NAME COMPAT", "ENTRY-NAME LONGUPPER ENTRY-INTERFACE DYNAMIC"] {
        by_level(&function(clauses), 23);
        assert_eq!(objections(&function(clauses), "IBM:6.4"), [""; 0], "{clauses}");
        assert_ne!(objections(&function(clauses), "IBM:6.3"), [""; 0], "{clauses}");
    }
    assert_eq!(objections(&function(""), "MF:LEVEL-19"), [""; 0]);
    // Cumulative Changes 12.0, p. 84: NAME, TYPE and SUPPRESS of XML GENERATE came with 2.2 Update 2
    // (level 18).
    for statement in ["XML GENERATE A FROM G NAME OF F1 IS 'f'.", "XML GENERATE A FROM G TYPE OF F1 IS ATTRIBUTE.", "XML GENERATE A FROM G SUPPRESS EVERY NONNUMERIC WHEN SPACE."] {
        by_level(&program(json, statement, ""), 18);
    }
    assert_eq!(objections(&program(&format!("{json} 01 N PIC 9(4)."), "XML GENERATE A FROM G COUNT IN N.", ""), "MF:LEVEL-12"), [""; 0]);
    // Intrinsic functions by the release which brought them: 2.2 Update 2 (level 18, p. 84), 6.0
    // (level 21, p. 50), 7.0 (level 21, p. 45) and 8.0 (level 22, p. 41).
    let functions = "01 S PIC X(30). 01 N PIC S9(9) COMP. 01 U PIC N(4).";
    for (statement, level) in [
        ("MOVE FUNCTION ULENGTH(U) TO N.", 18),
        ("MOVE FUNCTION UWIDTH(U 1) TO N.", 18),
        ("MOVE FUNCTION HEX-OF(S) TO S.", 21),
        ("MOVE FUNCTION BIT-OF(S) TO S.", 21),
        ("MOVE FUNCTION NUMVAL-F(S) TO N.", 21),
        ("MOVE FUNCTION TEST-NUMVAL(S) TO N.", 21),
        ("MOVE FUNCTION TRIM(S) TO S.", 21),
        ("MOVE FUNCTION BYTE-LENGTH(S) TO N.", 21),
        ("MOVE FUNCTION TEST-DATE-YYYYMMDD(N) TO N.", 21),
        ("MOVE FUNCTION TEST-DAY-YYYYDDD(N) TO N.", 21),
        ("MOVE FUNCTION FORMATTED-CURRENT-DATE('YYYYMMDD') TO S.", 22),
        ("MOVE FUNCTION SECONDS-PAST-MIDNIGHT TO N.", 22),
        ("MOVE FUNCTION COMBINED-DATETIME(N N) TO S.", 22),
        ("MOVE FUNCTION UUID4 TO S.", 22),
    ] {
        by_level(&program(functions, statement, ""), level);
    }
    // Cumulative Changes 12.0, p. 68: AS IF, a cast which gives null when it fails, came with 3.0
    // (level 19); the text of the cast-expression of GUID-CF8F85BD tells of it, its drawing does not.
    let objects = "01 O1 OBJECT REFERENCE. 01 O2 OBJECT REFERENCE.";
    by_level(&program(objects, "SET O1 TO O2 AS IF C1.", ""), 19);
    assert_eq!(objections(&program(objects, "SET O1 TO O2 AS C1.", ""), "MF:LEVEL-18"), [""; 0]);
    // Cumulative Changes 12.0, p. 57: the conditional compilation of ISO 2002 came with 5.0 (level
    // 20); GUID-2C559AC9 is not in 3.0 and 4.0. Older books have it too, below
    // (micro_focus_conditional_compilation_of_levels_11_and_12_lhcomp04_lhcomp09_lhcomp0b).
    for line in ["       >>DEFINE X AS 1", "       >>DEFINE X AS 1\n       >>IF X = 1\n       >>ELSE\n       >>END-IF", "       >>DEFINE X AS 1\n       >>EVALUATE X\n       >>WHEN 1\n       >>END-EVALUATE"] {
        assert_eq!(directive_warnings(line, "MF:LEVEL-20"), 0, "{line}");
        assert_ne!(directive_warnings(line, "MF:LEVEL-19"), 0, "{line}");
    }
    // Cumulative Changes 12.0, p. 37: JAVA-CALLABLE and JAVA-SHAREABLE came with 9.0 (level 22).
    for line in ["       >>JAVA-CALLABLE", "       >>JAVA-SHAREABLE ON"] {
        assert_eq!(directive_warnings(line, "MF:LEVEL-22"), 0, "{line}");
        assert_ne!(directive_warnings(line, "MF:LEVEL-21"), 0, "{line}");
    }
}

/// The conditional compilation of ISO 2002, but not >>DEFINE, and >>REPOSITORY are in the books of levels 11 and
/// 12 up to Server Express 4.0 SP2: lrcomp.htm of Net Express 3.0 ("The IF directive provides for 1 or 2-way
/// conditional compilation") and 4.0, lhcomp04, lhcomp09 (lhcomp20.gif, lhcomp22.gif) and lhcomp0b (lhcomp21.gif)
/// of Server Express 4.0 SP1. The books of Object COBOL 4.1, Net Express 5.0, Server Express 5.0 and Enterprise
/// Developer 2.1 to 4.0 do not have them. MF:LEVEL-12 is Net Express 5.1 (releases/MF.toml): the level has them.
#[test]
fn micro_focus_conditional_compilation_of_levels_11_and_12_lhcomp04_lhcomp09_lhcomp0b() {
    let with = ["MF:NE-3.0", "MF:NE-3.1", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11", "MF:NE-4.0", "MF:SX-4.0-SP1", "MF:SX-4.0-SP2", "MF:LEVEL-12"];
    let without = ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:NE-5.0", "MF:SX-5.0", "MF:LEVEL-13", "MF:LEVEL-15", "MF:LEVEL-16", "MF:LEVEL-17", "MF:VC-2.2-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:LEVEL-19"];
    let conditional = [
        "       >>IF 1 = 1\n       >>ELSE\n       >>END-IF",
        "       >>EVALUATE 1\n       >>WHEN 1\n       >>WHEN OTHER\n       >>END-EVALUATE",
        "       >>EVALUATE TRUE\n       >>WHEN 1 = 1\n       >>END-EVALUATE",
    ];
    for lines in conditional {
        for version in with {
            assert_eq!(directive_warnings(lines, version), 0, "{lines} {version}");
        }
        for version in without {
            // Each of the directives, not the first alone.
            assert_eq!(directive_warnings(lines, version), lines.lines().count(), "{lines} {version}");
        }
        assert_eq!(directive_warnings(lines, "MF:LEVEL-20"), 0, "{lines}");
    }
    for line in ["       >>REPOSITORY UPDATE ON", "       >>REPOSITORY UPDATE OFF WITH CHECKING"] {
        for version in with {
            assert_eq!(card_warnings(line, version), 0, "{line} {version}");
        }
        for version in without.into_iter().chain(["MF:LEVEL-20", "MF"]) {
            assert_ne!(card_warnings(line, version), 0, "{line} {version}");
        }
    }
    for version in with.into_iter().chain(without) {
        assert_ne!(directive_warnings("       >>DEFINE X AS 1", version), 0, "{version}");
    }
    let message = |version: &str| {
        let source = "       >>IF 1 = 1\n       >>END-IF\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           CONTINUE.\n";
        let strict = Some(Dialect::from_name(version).unwrap());
        let config = ParserConfig { preprocessing: true, strict, dialect: strict, ..Default::default() };
        CobolParser::new(config).unwrap().parse_string(source).warnings[0].text.clone()
    };
    assert!(message("MF:LEVEL-19").contains("which came again with 20"), "{}", message("MF:LEVEL-19"));
    assert!(message("MF:NE-5.0").contains("Net Express 5.0") && message("MF:NE-5.0").contains("which came again with 20"), "{}", message("MF:NE-5.0"));
    assert!(message("MF:LEVEL-10").contains("which came with 11"), "{}", message("MF:LEVEL-10"));
}

/// Two phrases which the pictures of Server Express 4.0 SP1, level 12, draw and those of 3.0 do not: PICTURE SYMBOL
/// of CURRENCY SIGN (lhpdf204; the text of HRLHLHPDF205 of 3.0 describes it) and THREAD-LOCAL in a file
/// description (lhpdf301; HRLHLHPDF40O of 3.0 allows it).
#[test]
fn micro_focus_picture_symbol_and_thread_local_files_lhpdf204_lhpdf301() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\n\
                  SPECIAL-NAMES. CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"E\".\n\
                  INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO \"f\".\n\
                  DATA DIVISION. FILE SECTION. FD F IS THREAD-LOCAL. 01 R PIC X.\n\
                  PROCEDURE DIVISION.\nSTOP RUN.\n";
    for version in ["MF:SX-4.0-SP1", "MF:LEVEL-12", "MF:LEVEL-16", "MF:LEVEL-19", "MF"] {
        assert_eq!(objections(source, version), [""; 0], "{version}");
    }
}

/// What came between the books of levels 11 and 12, by the product whose Language Reference has it first; the books
/// before do not. Net Express 3.0: REPOSITORY (lrpdf2, HRLHLHPDF206), FLOAT-SHORT and FLOAT-LONG (lrclan, 2.6.4.3).
/// Net Express 3.1 and Server Express 2.0: FUNCTION-ID (lrpdfx, 5.8), the functions of REPOSITORY (lrpdf2), threads
/// (lrpdf4, 8.1.1.23, and lrpdfc). Server Express 2.0.11 SP1 and Net Express 4.0: RECURSIVE (lrpdfx), LEADING
/// and TRAILING (lrcomp). Net Express 4.0: NATIONAL and ANY LENGTH (lrpdf4;
/// lrpdf7 of the books before gives functions alone the usage national), FILLER and VALUE of INITIALIZE (lrpdf9), FINAL,
/// OVERRIDE and IMPLEMENTS (lrpdfx), object views (lrclan). Net Express and Server Express 5.0: PARTIAL (lhpdfx03),
/// REDEFINE and the access modifiers (lhpdfx06). What is boxed NET (GUID-2A637728) from Server Express 4.0 SP1 on, whose
/// table of words is the first with a column NET (lhares01), or from the first table which has the word there: ENUM-ID,
/// VALUETYPE-ID, CLASS-ATTRIBUTES and INTERNAL from Server Express 4.0 SP2, OPERATOR-ID, CONSTRAINTS, DECIMAL and EVENT
/// from Net Express and Server Express 5.0; ASSEMBLY-ATTRIBUTES too (lhpdf212 of Net Express 5.0). PROPERTY-ID and
/// ITERATOR-ID, in no table of level 12, from the first with the column. XML GENERATE from Server Express 4.0 SP2 (lhpdfc0g).
/// Net Express 4.0 also: the format of CALL for a prototype and expressions as arguments (lrpdf829), OMITTED and
/// expressions in INVOKE (lrpdf922), VALUE ... FROM (lrpdf420), several classes after INHERITS (lrpdfx). No book of level 12
/// has the phrases ENCODING, RETURNING NATIONAL and VALIDATING of XML PARSE (lhpdfc48), nor SIZE OF, LENGTH OF a number,
/// parentheses ("No parentheses can be used", lhpdf40r), EXCLUSIVE OR and NOT in a level 78 (lhpdf310, lhpdf416).
#[test]
fn micro_focus_syntax_by_the_books_of_levels_11_and_12() {
    const VERSIONS: [&str; 14] = [
        "OC-4.1", "NE-3.0", "NE-3.1", "SX-2.0", "SX-2.2", "LEVEL-11", "NE-4.0", "SX-4.0-SP1", "SX-4.0-SP2", "NE-5.0", "SX-5.0", "NE-5.1", "LEVEL-12", "VC-12.0",
    ];
    let repository = |entry: &str| {
        format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. CONFIGURATION SECTION.\nREPOSITORY. {entry}.\nPROCEDURE DIVISION.\nSTOP RUN.\n")
    };
    let method = |phrase: &str| format!("CLASS-ID C1.\nOBJECT.\nMETHOD-ID M1 {phrase}.\nPROCEDURE DIVISION.\nEXIT METHOD.\nEND METHOD M1.\nEND OBJECT.\nEND CLASS C1.\n");
    let data = |entry: &str| program(entry, "STOP RUN.");
    let statement = |s: &str| program("01 A PIC X.\n01 O OBJECT REFERENCE.", s);
    let since = |v: &str| &VERSIONS[VERSIONS.iter().position(|x| *x == v).unwrap()..];
    let (ne30, ne31, sx20, ne40, sp1, sp2, ne50, later) =
        (since("NE-3.0"), since("NE-3.1"), since("SX-2.0"), since("NE-4.0"), since("SX-4.0-SP1"), since("SX-4.0-SP2"), since("NE-5.0"), since("VC-12.0"));
    for (source, with) in [
        (repository("CLASS C1 AS \"c1\" INTERFACE I1 PROPERTY P1"), ne30),
        (data("01 F FLOAT-SHORT."), ne30),
        (data("01 F FLOAT-LONG."), ne30),
        (repository("FUNCTION ALL INTRINSIC"), ne31),
        ("IDENTIFICATION DIVISION. FUNCTION-ID. F1.\nDATA DIVISION. LINKAGE SECTION. 01 R PIC X.\nPROCEDURE DIVISION RETURNING R.\nEXIT FUNCTION.\nEND FUNCTION F1.\n".into(), ne31),
        ("IDENTIFICATION DIVISION. FUNCTION-ID. F1 IS PROTOTYPE.\nEND FUNCTION F1.\n".into(), ne31),
        (data("01 E EVENT-POINTER."), ne31),
        (data("01 E MONITOR-POINTER."), ne31),
        (data("01 E MUTEX-POINTER."), ne31),
        (data("01 E SEMAPHORE-POINTER."), ne31),
        (data("01 E THREAD-POINTER."), ne31),
        (data("01 E PIC X THREAD-LOCAL."), ne31),
        (statement("WAIT FOR A."), ne31),
        (statement("START \"P1\" IDENTIFIED BY A."), ne31),
        ("IDENTIFICATION DIVISION. PROGRAM-ID. P IS RECURSIVE.\nPROCEDURE DIVISION.\nSTOP RUN.\n".into(), sx20),
        ("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. LINKAGE SECTION. 01 A PIC X.\nPROCEDURE DIVISION USING OPTIONAL A.\nSTOP RUN.\n".into(), ne31),
        (repository("PROGRAM P1"), ne40),
        (repository("DELEGATE D1"), sp1),
        (repository("ENUM E1"), sp1),
        (data("01 V STRING."), sp1),
        (data("01 V DECIMAL."), ne50),
        (data("01 V CHARACTER."), sp1),
        (data("01 V OBJECT."), sp1),
        (data("01 V CONDITION-VALUE."), sp1),
        (data("01 V OBJECT REFERENCE C1 EVENT."), ne50),
        ("CLASS-ID C1.\nSTATIC.\nEND STATIC.\nEND CLASS C1.\n".into(), sp1),
        ("CLASS-ID C1.\nOPERATOR-ID + .\nPROCEDURE DIVISION.\nEND OPERATOR.\nEND CLASS C1.\n".into(), ne50),
        ("ENUM-ID E1.\n78 RED VALUE 1.\nEND ENUM.\n".into(), sp2),
        ("VALUETYPE-ID V1.\nEND VALUETYPE.\n".into(), sp2),
        ("DELEGATE-ID D1.\nPROCEDURE DIVISION.\nEND DELEGATE.\n".into(), sp1),
        ("CLASS-ID C1.\nPROPERTY-ID P1 BINARY-LONG.\nEND PROPERTY.\nEND CLASS C1.\n".into(), sp1),
        ("INTERFACE-ID I1 ATTRIBUTE A1.\nEND INTERFACE I1.\n".into(), sp1),
        (statement("PERFORM VARYING O THROUGH O DISPLAY A END-PERFORM."), sp1),
        (statement("TRY DISPLAY A CATCH O DISPLAY A END-TRY."), sp1),
        (statement("XML PARSE A PROCESSING PROCEDURE MAIN."), ne40),
        (statement("XML GENERATE A FROM O."), sp2),
        (data("01 N USAGE NATIONAL."), ne40),
        ("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. LINKAGE SECTION. 01 A PIC X ANY LENGTH.\nPROCEDURE DIVISION USING A.\nSTOP RUN.\n".into(), ne40),
        (statement("INITIALIZE A WITH FILLER."), ne40),
        (statement("INITIALIZE A ALL TO VALUE."), ne40),
        (statement("INITIALIZE A TO DEFAULT."), ne40),
        (statement("SET O TO O AS UNIVERSAL."), ne40),
        ("CLASS-ID C1 IS FINAL.\nEND CLASS C1.\n".into(), ne40),
        ("CLASS-ID C1.\nFACTORY. IMPLEMENTS I1.\nEND FACTORY.\nEND CLASS C1.\n".into(), ne40),
        ("CLASS-ID C1.\nOBJECT. IMPLEMENTS I1.\nEND OBJECT.\nEND CLASS C1.\n".into(), ne40),
        (method("OVERRIDE"), ne40),
        (method("IS FINAL"), ne40),
        (method("REDEFINE"), ne50),
        (method("IS PUBLIC"), ne50),
        (method("IS INTERNAL"), sp2),
        ("CLASS-ID C1 PARTIAL.\nEND CLASS C1.\n".into(), ne50),
        ("CLASS-ID C1.\nITERATOR-ID I1.\nPROCEDURE DIVISION.\nEND ITERATOR.\nEND CLASS C1.\n".into(), sp1),
        ("CLASS-ID C1.\nCLASS-ATTRIBUTES.\nEND CLASS C1.\n".into(), sp2),
        ("CLASS-ID C1.\nCONSTRAINTS.\nEND CLASS C1.\n".into(), ne50),
        ("CLASS-ID C1.\nASSEMBLY-ATTRIBUTES.\nEND CLASS C1.\n".into(), ne50),
        ("CLASS-ID C1 INHERITS C2.\nEND CLASS C1.\n".into(), ne30),
        ("CLASS-ID C1 INHERITS C2 C3.\nEND CLASS C1.\n".into(), ne40),
        (data("01 T.\n03 E PIC X OCCURS 3 VALUE \"A\" \"B\" FROM (1)."), ne40),
        (program("01 A PIC X.", "CALL \"P1\" USING BY CONTENT A BY VALUE 2."), &VERSIONS[..]),
        (statement("CALL \"P1\" USING BY CONTENT 2 + 3."), ne40),
        (statement("CALL \"P1\" USING BY VALUE 2 + 3."), ne40),
        (statement("CALL \"P1\" AS NESTED."), ne40),
        (statement("CALL A AS PP1."), ne40),
        (statement("INVOKE O \"m\" USING A BY CONTENT A BY VALUE 2."), ne30),
        (statement("INVOKE O \"m\" USING OMITTED."), ne40),
        (statement("INVOKE O \"m\" USING BY CONTENT 2 + 3."), ne40),
        (statement("INVOKE O \"m\" USING BY VALUE 2 + 3."), ne40),
        (statement("XML PARSE A ENCODING 1208 PROCESSING PROCEDURE MAIN."), later),
        (statement("XML PARSE A RETURNING NATIONAL PROCESSING PROCEDURE MAIN."), later),
        (statement("XML PARSE A VALIDATING WITH A PROCESSING PROCEDURE MAIN."), later),
        (data("01 V PIC X.\n78 K1 VALUE LENGTH OF V + 2 * 3 OR 4."), &VERSIONS[..]),
        (data("01 V PIC X.\n78 K1 VALUE SIZE OF V."), later),
        (data("01 V PIC X.\n78 K1 VALUE 2 + SIZE OF V."), later),
        (data("78 K1 VALUE LENGTH OF \"ABC\"."), &VERSIONS[..]),
        (data("78 K1 VALUE 2 + LENGTH OF \"ABC\"."), &VERSIONS[..]),
        (data("78 K1 VALUE LENGTH OF 123."), later),
        (data("78 K1 VALUE (2 + 3)."), later),
        (data("78 K1 VALUE 2 * (3 + 4)."), later),
        (data("78 K1 VALUE 2 EXCLUSIVE OR 3."), later),
        (data("78 K1 VALUE 2 AND NOT 3."), later),
    ] {
        for version in VERSIONS {
            let found = objections(&source, &format!("MF:{version}"));
            assert_eq!(found.is_empty(), with.contains(&version), "{version}: {source}: {found:?}");
        }
    }
    // Subscripts: an arithmetic expression from Server Express 4.0 SP1 (lhclan24), a relative subscript before too, its name
    // qualified or not and a constant for the integer. A name which REPOSITORY has as a function is no table.
    // The word reported is the first of the subscripted item, or the data name which stands for the integer of a relative one.
    let table = "01 T.\n05 E PIC 9 OCCURS 3 INDEXED BY I.\n01 U.\n05 J PIC 9.\n78 K1 VALUE 1.";
    for (subscript, words) in [("(J * 2)", "E"), ("(J + J)", "J"), ("(2 + 1)", "E"), ("(J + 1 - 1)", "E"), (" OF T (J * 2)", "J"), (" OF T (J + J)", "J")] {
        for version in VERSIONS {
            let found = objections(&program(table, &format!("DISPLAY E{subscript}.")), &format!("MF:{version}"));
            assert_eq!(found, if sp1.contains(&version) { vec![] } else { vec![words] }, "{version}: {subscript}");
        }
    }
    for subscript in ["(J)", "(J + 1)", "(I - 1)", "(J OF U + 1)", "(J + K1)", " OF T (J + K1)"] {
        for version in VERSIONS {
            assert_eq!(objections(&program(table, &format!("DISPLAY E{subscript}.")), &format!("MF:{version}")), [""; 0], "{version}: {subscript}");
        }
    }
    let function = repository("FUNCTION F1").replace("STOP RUN", "DISPLAY F1(2 * 3).\nSTOP RUN");
    for version in ne31 {
        assert_eq!(objections(&function, &format!("MF:{version}")), [""; 0], "{version}");
    }
    for version in VERSIONS {
        let found = directive_words("       REPLACE LEADING ==AB== BY ==CD==.", &format!("MF:{version}"));
        assert_eq!(found.is_empty(), sx20.contains(&version), "{version}: {found:?}");
    }
    // The message names the version which brought it; none before had it, so not "came again".
    let message = |version: &str| parse("IDENTIFICATION DIVISION. PROGRAM-ID. P IS RECURSIVE.\nPROCEDURE DIVISION.\nSTOP RUN.\n", version).warnings[0].text.clone();
    assert!(message("MF:NE-3.1").contains("which came with Server Express 2.0"), "{}", message("MF:NE-3.1"));
    for (source, version, first) in [
        (statement("TRY DISPLAY A CATCH O DISPLAY A END-TRY."), "NE-4.0", "Server Express 4.0 SP1"),
        ("DELEGATE-ID D1.\nPROCEDURE DIVISION.\nEND DELEGATE.\n".into(), "NE-4.0", "Server Express 4.0 SP1"),
        ("CLASS-ID C1.\nPROPERTY-ID P1 BINARY-LONG.\nEND PROPERTY.\nEND CLASS C1.\n".into(), "NE-4.0", "Server Express 4.0 SP1"),
        ("ENUM-ID E1.\n78 RED VALUE 1.\nEND ENUM.\n".into(), "NE-4.0", "Server Express 4.0 SP2"),
        ("ENUM-ID E1.\n78 RED VALUE 1.\nEND ENUM.\n".into(), "SX-4.0-SP1", "Server Express 4.0 SP2"),
        ("VALUETYPE-ID V1.\nEND VALUETYPE.\n".into(), "NE-4.0", "Server Express 4.0 SP2"),
        (data("01 V DECIMAL."), "NE-4.0", "Net Express 5.0"),
        (data("01 V DECIMAL."), "SX-4.0-SP2", "Server Express 5.0"),
        (data("78 K1 VALUE (2 + 3)."), "NE-5.1", "20"),
        (statement("CALL \"P1\" AS NESTED."), "SX-2.2", "12"),
        (program(table, "DISPLAY E(J * 2)."), "NE-4.0", "Server Express 4.0 SP1"),
    ] {
        let found = &parse(&source, &format!("MF:{version}")).warnings[0].text;
        assert!(found.contains(&format!("which came with {first}")), "{version}: {found}");
    }
}

/// The value of a level 78 before 5.0 (level 20): "No parentheses can be used", and AND and OR are its only logical operators
/// (HRLHLHPDF40R of 2.1 to 4.0). That of 5.0 has parentheses, EXCLUSIVE OR, NOT, SIZE and the LENGTH of a number.
/// No example of 2.1 to 4.0 and no list of changes has one of these. LENGTH OF an alphanumeric literal is older: the special register "may be followed by an alphanumeric literal" and "can also
/// be used to set the value of a level 78 item" (lrclan of Object COBOL 4.1, HRLHLHCLANU020 of 2.1 and 2.2).
#[test]
fn micro_focus_level_78_expressions_from_5_0_hrlhlhpdf40r() {
    let value = |v: &str| program(&format!("01 V PIC X.\n78 K1 VALUE {v}."), "STOP RUN.");
    let before = ["LEVEL-13", "LEVEL-14", "LEVEL-15", "VC-2.1", "LEVEL-16", "VC-2.2", "LEVEL-17", "VC-2.3", "VC-2.3-U2", "LEVEL-18", "VC-3.0", "VC-4.0", "LEVEL-19"];
    let since = ["VC-5.0", "LEVEL-20", "VC-6.0", "VC-11.0", "VC-12.0"];
    for v in [
        "SIZE OF V",
        "SIZE V",
        "2 + SIZE OF V",
        "SIZE OF \"ABC\"",
        "LENGTH OF 123",
        "2 + LENGTH OF 123",
        "(2 + 3)",
        "2 * (3 + 4)",
        "2 EXCLUSIVE OR 3",
        "2 EXCLUSIVE 3",
        "2 AND NOT 3",
    ] {
        for version in before {
            assert_ne!(objections(&value(v), &format!("MF:{version}")), [""; 0], "{version}: {v}");
        }
        for version in since {
            assert_eq!(objections(&value(v), &format!("MF:{version}")), [""; 0], "{version}: {v}");
        }
    }
    for v in [
        "NEXT",
        "START OF V",
        "LENGTH OF V",
        "LENGTH V",
        "2 + 3 - 1 * 4 / 2",
        "6 AND 3 OR 1",
        "2 + LENGTH OF V",
        "2 + START OF V",
        "LENGTH OF \"ABC\"",
        "LENGTH \"ABC\"",
        "2 + LENGTH OF \"ABC\"",
    ] {
        for version in before.into_iter().chain(since) {
            assert_eq!(objections(&value(v), &format!("MF:{version}")), [""; 0], "{version}: {v}");
        }
    }
}

/// The phrases of XML PARSE which no picture of level 12 has (lhpdfc48): RETURNING NATIONAL is first named for Studio Enterprise
/// Edition 6.0, level 14 (HRLHLHCLANU020), ENCODING and VALIDATING are words added at MFLEVEL"16" ("Upgrading to Visual COBOL"
/// of 2.0, p. 5).
#[test]
fn micro_focus_xml_parse_phrases_by_level_hrlhlhclanu020() {
    for (phrase, from) in [("RETURNING NATIONAL", 14), ("ENCODING 1208", 16), ("WITH ENCODING 1208", 16), ("VALIDATING WITH A", 16)] {
        let source = program("01 A PIC X.", &format!("XML PARSE A {phrase} PROCESSING PROCEDURE MAIN."));
        for level in 12..=20 {
            let texts: Vec<String> = parse(&source, &format!("MF:LEVEL-{level}")).warnings.iter().map(|w| w.text.clone()).collect();
            if level < from {
                assert!(texts.len() == 1 && texts[0].ends_with(&format!("which came with {from}.")), "{level}: {phrase}: {texts:?}");
            } else {
                assert_eq!(texts, [""; 0], "{level}: {phrase}");
            }
        }
    }
}

/// Managed COBOL by level. From level 12: what the reserved words tables of its products (lhares01, a table of words,
/// not a diagram) have with the directive NET, DELEGATE-ID, STATIC and TRY first in that of Server Express 4.0 SP1, ENUM-ID
/// and VALUETYPE-ID in that of 4.0 SP2; no table of level 11 has them. From level 16,
/// by the lists of changes (Cumulative Changes 12.0): SHARING PARENT, EXTENSION, the SYNC
/// statement and CALL ... GIVING before USING (2010 R4, pp. 103 and 104), DECLARE, GETTER, SETTER
/// and INDEXER-ID (2.0, p. 101), ATTACH, DETACH, RUN of a delegate and delegates combined with +
/// and - (HRLHLHCPRO01U944 of the English 2.1; p. 92 has them under 2.2, but says that some of them were in
/// versions before). From level 18: ATTRIBUTE-ID (2.3, p. 81) and VOLATILE (2.3 Update 1, p. 75).
#[test]
fn micro_focus_managed_by_level() {
    let by_level = |source: &str, level: u32| {
        let from = format!("MF:LEVEL-{level}");
        let before = format!("MF:LEVEL-{}", level - 1);
        assert!(parse(source, &from).valid, "{from}: {source}");
        assert_eq!(objections(source, &from), [""; 0], "{from}: {source}");
        assert_ne!(objections(source, &before), [""; 0], "{before}: {source}");
    };
    let method = |locals: &str, statements: &str| {
        format!(
            "CLASS-ID C1.\nMETHOD-ID M1.\nLOCAL-STORAGE SECTION.\n{locals}\nPROCEDURE DIVISION.\n{statements}\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n"
        )
    };
    for source in [
        "ENUM-ID E1.\n78 RED VALUE 1.\nEND ENUM.\n",
        "DELEGATE-ID D1.\nPROCEDURE DIVISION.\nEND DELEGATE.\n",
        "VALUETYPE-ID V1.\nEND VALUETYPE.\n",
        "CLASS-ID C1.\nPROPERTY-ID P1 BINARY-LONG.\nEND PROPERTY.\nEND CLASS C1.\n",
    ] {
        by_level(source, 12);
    }
    // STATIC is a word of level 12 (lhares01), but its CLASS-ID does not have it (lhpdfx03 of Net Express 5.1).
    by_level("CLASS-ID C1 STATIC.\nEND CLASS C1.\n", 13);
    // TRY of level 12 names identifier-1 in each CATCH (lrpdfc0h.gif of Server Express 5.0, lhpdfc0h
    // of Net Express 5.0). From level 16 the English Language Reference of Enterprise Developer 2.1
    // (HRLHLHPDFC0H) lets identifier-1, CATCH and FINALLY be omitted, as the managed COBOL reference
    // of 2.1 (GUID-A29D74AC) draws TRY without CATCH.
    by_level(&program("01 A PIC X.\n01 E1 OBJECT REFERENCE.", "TRY DISPLAY A CATCH E1 DISPLAY 'X' END-TRY."), 12);
    for statements in [
        "TRY DISPLAY A CATCH DISPLAY 'X' END-TRY.",
        "TRY DISPLAY A FINALLY DISPLAY 'X' END-TRY.",
        "TRY DISPLAY A END-TRY.",
    ] {
        by_level(&program("01 A PIC X.", statements), 16);
    }
    for source in [
        "CLASS-ID C1 SHARING PARENT.\nEND CLASS C1.\n".to_string(),
        "CLASS-ID C1.\nPROPERTY-ID P1 BINARY-LONG.\nPROCEDURE DIVISION\nGETTER.\nSET PROPERTY-VALUE TO 1\nEND PROPERTY.\nEND CLASS C1.\n".to_string(),
        method("01 N BINARY-LONG.", "DECLARE K AS BINARY-LONG = 1"),
        method("01 O1 OBJECT REFERENCE.", "SYNC O1\nCONTINUE\nEND-SYNC"),
        program("01 R PIC X.", "CALL 'X' GIVING R USING R."),
    ] {
        by_level(&source, 16);
    }
    by_level("ATTRIBUTE-ID AT1.\nEND ATTRIBUTE.\n", 18);
    // STATIC and EXTENSION in the header of a method, as extension methods have them (2010 R4, p. 104;
    // GUID-77E5950C of 3.0 and 4.0, method-id m [static] [is] extension).
    by_level("CLASS-ID C1 STATIC.\nMETHOD-ID M1 STATIC EXTENSION.\nPROCEDURE DIVISION USING BY VALUE S AS STRING.\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n", 16);
    by_level(&program("01 V PIC X VOLATILE.", "DISPLAY V."), 18);
}

/// What the pictures of the Language References of level 12 do not draw, and those of later versions do,
/// is reported there: CLASS-ID (lhpdfx03), PERFORM of a collection and with an inline declaration
/// (lhpdfb01, lhpdfb18) and SET (lhpdfc03, lhpdfc50) of Net Express 5.1 WrapPack 1 and Server Express 5.1
/// WrapPack 2, and the SELECT of the XML syntax (lhxmls01), whose CHECK VALIDITY came with 5.0 and whose
/// LINE ADVANCING with 5.1: Server Express 4.0 SP2 has neither. What the pictures draw is in
/// tests/diagrams/mf12. Levels 13 to 15 have no picture: there only what has a level of its own is reported,
/// KEY of PERFORM (16), PERFORM USING (2.2) and = of SET (2.3).
#[test]
fn micro_focus_level_12_reports_what_its_pictures_do_not_draw() {
    let class = |clause: &str| format!("CLASS-ID C1 {clause}.\nEND CLASS C1.\n");
    let statement = |s: &str| program("01 A PIC X.\n01 B OBJECT REFERENCE.\n01 N PIC 9.", s);
    // Each with whether levels 13 and 15 take it.
    for (source, before_16) in [
        (class("STATIC"), true),
        (class("PUBLIC"), true),
        (class("IS INTERNAL"), true),
        (class("IMPLEMENTS I1"), true),
        (class("ATTRIBUTE A1"), true),
        (statement("PERFORM VARYING I AS STRING THROUGH B DISPLAY A END-PERFORM."), true),
        (statement("PERFORM VARYING AUTO A THROUGH B DISPLAY A END-PERFORM."), false),
        (statement("PERFORM VARYING A THROUGH \"abc\" DISPLAY A END-PERFORM."), false),
        (statement("PERFORM VARYING KEY A THROUGH B DISPLAY A END-PERFORM."), false),
        (statement("PERFORM VARYING N AS BINARY-LONG FROM 1 BY 1 UNTIL N = 3 DISPLAY A END-PERFORM."), true),
        (statement("PERFORM USING U AS STRING = A DISPLAY A END-PERFORM."), false),
        (statement("PERFORM USING AUTO U = A DISPLAY A END-PERFORM."), false),
        (statement("SET SIZE OF B = 5."), false),
    ] {
        for version in ["MF:NE-5.0", "MF:NE-5.1", "MF:LEVEL-12"] {
            assert_ne!(objections(&source, version), [""; 0], "{version}: {source}");
        }
        for version in ["MF:LEVEL-13", "MF:LEVEL-15"] {
            let found = objections(&source, version);
            assert_eq!(found.is_empty(), before_16, "{version}: {source}: {found:?}");
        }
        // AUTO is of 7.0 (GUID-F371F594), after USING of 9.0, as a literal after THROUGH (GUID-0A827FF0).
        let of_9_0 = source.contains(" AUTO ") || source.contains("THROUGH \"abc\"");
        assert_eq!(objections(&source, "MF:LEVEL-19").is_empty(), !of_9_0, "{source}");
        assert_eq!(objections(&source, "MF:VC-9.0"), [""; 0], "{source}");
    }
    // CUSTOM-ATTRIBUTE after the period of CLASS-ID (lhpdfx03): the picture of 2.1 to 4.0 has none.
    let after = "CLASS-ID. C1.\nCUSTOM-ATTRIBUTE IS A1\nEND CLASS C1.\n";
    assert_eq!(objections(after, "MF:NE-5.1"), [""; 0]);
    assert_ne!(objections(after, "MF:LEVEL-19"), [""; 0]);
    let xml = |clauses: &str, version: &str| {
        let source = format!(
            "$SET PREPROCESS(PREXML) ENDP\nIDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO {clauses} FILE STATUS IS S.\nDATA DIVISION.\nFILE SECTION.\nXD F.\n01 R PIC X.\n\
             WORKING-STORAGE SECTION.\n01 S PIC S9(9).\nPROCEDURE DIVISION.\nMAIN.\nSTOP RUN.\n"
        );
        objections(&source, version).is_empty()
    };
    let versions = ["MF:SX-4.0-SP2", "MF:NE-5.0", "MF:SX-5.0", "MF:NE-5.1", "MF:LEVEL-12", "MF:LEVEL-16", "MF"];
    // The clauses, and the first of the versions which takes them.
    for (clauses, first) in [
        ("'F' ORGANIZATION IS XML", 0),
        ("'F' ORGANIZATION IS XML CHECK VALIDITY ON INPUT", 1),
        ("NOT LINE ADVANCING 'F' ORGANIZATION IS XML", 3),
        ("LINE 'F' ORGANIZATION IS XML", 3),
    ] {
        for (at, version) in versions.iter().enumerate() {
            assert_eq!(xml(clauses, version), at >= first, "{version}: {clauses}");
        }
    }
}

/// DISPLAY SUBWINDOW and WINDOW, format 4 of lhpdf80d of Net Express 5.1 WrapPack 1 (lhpdf830), is not taken:
/// no other edition draws it, the page has no rule for it, and its braces do not close. DISPLAY WINDOW is
/// the window syntax, which needs PREPROCESS"window1" (BKUIUIWNSYS003F003).
#[test]
fn display_subwindow_of_lhpdf830_is_not_taken() {
    let source = |statement: &str| program("01 A PIC X.", statement);
    assert!(!parse(&source("DISPLAY SUBWINDOW LINES 5 SIZE 20."), "MF:NE-5.1").to_xml(false).contains("<displayWindow"));
    assert_ne!(objections(&source("DISPLAY WINDOW LINE 3 COL 5 BOXED."), "MF:NE-5.1"), [""; 0]);
}

/// More of managed and native COBOL by level, from the lists of changes (Cumulative Changes from
/// Server Express to Visual COBOL for Eclipse (UNIX) 12.0, CC; the same of Visual COBOL for Visual
/// Studio 10.0, VS): reported at the level before it, taken from its own. From level 16: the SYNC
/// modifier of a method (2010 R4, CC p. 104, VS p. 95), LIST and DICTIONARY with CREATE, RESET and
/// the KEY and VALUE phrases of READ, WRITE, REWRITE, DELETE and PERFORM VARYING (2.0, CC p. 101),
/// subscripts in square brackets (2.0, CC p. 102), METHOD of a method group (2.1, VS p. 88; on JVM
/// 2.1 Update 1, CC p. 95), PARAM before a named argument and optional parameters (2.2, CC p. 92).
/// From level 17: parameters and RETURNING in the header of a method or a delegate, and CONSTANT
/// on a field (2.2 Update 1, CC pp. 87 and 88). From level 18: TYPE OF type-name[ANY] (2.3, CC p.
/// 81) and generic iterators, and the class conditions DBCS and KANJI (2.3 Update 1, CC pp. 75 and
/// 76; HRLHLHDBCS0ZU903 of ED23U1 draws GUID-30277FCB), which HRLHLHDBCS0ZU903 of Enterprise
/// Developer 2.1 to 2.3 and lhdbcs0z of Net Express 5.0 call "not supported": `MF:LEVEL-18` stands for 2.3
/// Update 2, and 2.3 reports them (micro_focus_2_3_updates_by_product).
#[test]
fn micro_focus_managed_by_the_lists_of_changes() {
    // Reported: an objection of strict mode, or text which no rule took, which is reported as skipped
    // (an empty unknown node, which a data entry has before its period, is none).
    fn skipped(tree: &Rc<Tree>) -> bool {
        (tree.is_node_named("unknown") && !tree.children().is_empty()) || tree.children().iter().any(skipped)
    }
    let by_level = |source: &str, level: u32| {
        let from = format!("MF:LEVEL-{level}");
        let before = format!("MF:LEVEL-{}", level - 1);
        for dialect in [from.as_str(), "MF"] {
            let r = parse(source, dialect);
            assert!(r.valid && !r.tree.as_ref().is_some_and(skipped), "{dialect}: {source}");
            assert_eq!(objections(source, dialect), [""; 0], "{dialect}: {source}");
        }
        let r = parse(source, &before);
        assert!(!r.valid || !r.warnings.is_empty() || r.tree.as_ref().is_some_and(skipped), "{before}: {source}");
    };
    let method = |locals: &str, statements: &str| {
        format!(
            "CLASS-ID C1.\nMETHOD-ID M1.\nLOCAL-STORAGE SECTION.\n{locals}\nPROCEDURE DIVISION.\n{statements}\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n"
        )
    };
    let list = "01 L LIST[STRING].\n01 D DICTIONARY[STRING STRING].\n01 S STRING.";
    for source in [
        "CLASS-ID C1.\nMETHOD-ID M1 SYNC.\nPROCEDURE DIVISION.\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n".to_string(),
        method(list, "CREATE L"),
        method(list, "RESET L"),
        method(list, "READ D INTO S KEY 'K'"),
        method(list, "WRITE D FROM S KEY 'K'"),
        method(list, "REWRITE D FROM S KEY 'K'"),
        method(list, "DELETE D VALUE 'V'"),
        method(list, "PERFORM VARYING KEY K1 AS STRING VALUE V1 AS STRING THROUGH D\nCONTINUE\nEND-PERFORM"),
        method("01 A BINARY-LONG OCCURS 3.\n01 N BINARY-LONG.", "SET N TO A[0]"),
        method("01 D1 TYPE System.Action.", "SET D1 TO METHOD SELF::M2"),
        method("01 O1 OBJECT REFERENCE.\n01 N BINARY-LONG.", "SET N TO O1::M2(1 PARAM P1 = 2)"),
        "CLASS-ID C1.\nMETHOD-ID M1.\nPROCEDURE DIVISION USING BY VALUE P1 AS BINARY-LONG = 5.\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n".to_string(),
    ] {
        by_level(&source, 16);
    }
    for source in [
        "CLASS-ID C1.\nMETHOD-ID M1 (P1 AS BINARY-LONG) RETURNING R AS BINARY-LONG.\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n",
        "DELEGATE-ID D1 (P1 AS STRING).\nEND DELEGATE.\n",
        "CLASS-ID C1.\n01 K BINARY-LONG CONSTANT VALUE 1.\nEND CLASS C1.\n",
    ] {
        by_level(source, 17);
    }
    // TYPE OF, a primary-expression, alone and as the base of a member (GUID-CF8F85BD).
    by_level(&method("01 T TYPE System.Type.", "SET T TO TYPE OF List[ANY]"), 18);
    by_level(&method("01 S STRING.", "DISPLAY TYPE OF Dictionary[ANY ANY]::FullName"), 18);
    by_level("CLASS-ID C1.\nITERATOR-ID I1 YIELDING R AS T USING T.\nGOBACK.\nEND ITERATOR.\nEND CLASS C1.\n", 18);
    // JAPANESE is of the NCHAR extension from level 10 (additional-topics-49.htm of COBOL 3.2, HRLHLHEDBC0U).
    // DBCS and KANJI at 18, which stands for 2.3 Update 2; 2.3 reports them (micro_focus_2_3_updates_by_product).
    for class in ["DBCS", "KANJI"] {
        by_level(&program("01 A PIC X(4).", &format!("IF A IS {class} DISPLAY A END-IF.")), 18);
    }
    // What had these words before is taken at the levels before: a named argument without PARAM, as
    // custom attributes have it, subscripts in parentheses and the header of a procedure division.
    let taken = |source: &str, dialect: &str| {
        let r = parse(source, dialect);
        assert!(r.valid && r.warnings.is_empty() && !r.tree.as_ref().is_some_and(skipped), "{dialect}: {source}");
    };
    taken(&method("01 O1 OBJECT REFERENCE.\n01 N BINARY-LONG.", "SET N TO O1::M2(1)"), "MF:LEVEL-15");
    taken(&method("01 A BINARY-LONG OCCURS 3.\n01 N BINARY-LONG.", "SET N TO A(1)"), "MF:LEVEL-12");
    taken("CLASS-ID C1.\nMETHOD-ID M1.\nPROCEDURE DIVISION USING BY VALUE P1 AS BINARY-LONG RETURNING R AS BINARY-LONG.\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n", "MF:LEVEL-12");
    taken(&method("01 T TYPE System.Type.", "SET T TO TYPE OF List[STRING]"), "MF:LEVEL-17");
    taken(&method("01 T TYPE System.Type.", "SET T TO TYPE OF STRING"), "MF:LEVEL-17");
}

/// Managed COBOL by level, from the drawings of the expressions page (GUID-CF8F85BD) in the older
/// versions of the managed COBOL reference: the recursive unary-expression (image GUID-461206A0)
/// has the same bytes from Enterprise Developer 2.1 (level 16) on, and instance-of-expression of
/// any expression (image GUID-F5B0C316) from Visual COBOL 3.0 (level 19), which the page of
/// Enterprise Developer 2.3 does not have; AWAIT from 5.0 (level 20).
#[test]
fn micro_focus_managed_expressions_by_level() {
    let by_level = |source: &str, level: u32| {
        let from = format!("MF:LEVEL-{level}");
        let before = format!("MF:LEVEL-{}", level - 1);
        for dialect in [from.as_str(), "MF"] {
            assert!(parse(source, dialect).valid, "{dialect}: {source}");
            assert_eq!(objections(source, dialect), [""; 0], "{dialect}: {source}");
        }
        let r = parse(source, &before);
        assert!(!r.valid || !r.warnings.is_empty() || !objections(source, &before).is_empty(), "{before}: {source}");
    };
    let method = |statements: &str| {
        format!(
            "CLASS-ID C1.\nMETHOD-ID M1.\nLOCAL-STORAGE SECTION.\n01 N BINARY-LONG.\nPROCEDURE DIVISION.\n{statements}\nGOBACK.\nEND METHOD.\nEND CLASS C1.\n"
        )
    };
    by_level(&method("SET N TO - - N"), 16);
    by_level(&method("IF N + 1 INSTANCE OF C1 CONTINUE END-IF"), 19);
    // AWAIT, .NET only, came with 5.0 (level 20; Cumulative Changes of Visual COBOL for Visual Studio
    // 10.0, p. 45): the page of 3.0 and 4.0 has neither image (GUID-A3F68AA4, GUID-BC58F069).
    by_level(&method("SET N TO AWAIT N::M2()"), 20);
    by_level(&method("INVOKE AWAIT N::M2()"), 20);
}

/// BASIS, DELETE and INSERT with a sequence number, which "can optionally appear in columns 1
/// through 6, followed by a space" (pp. 685, 697 and 699 of the Enterprise COBOL 6.4 Language
/// Reference): in fixed format that is the sequence area, and the statements are taken. The
/// diagrams test writes free format, where 000100 is a paragraph-name (`known` of lr685a, lr697a
/// and lr699b).
#[test]
fn ibm_sequence_numbers() {
    let strict = Some(Dialect::from_name("IBM").unwrap());
    let config = || ParserConfig { format: SourceFormat::FIXED, strict, dialect: strict, ..Default::default() };
    for statement in ["000100 BASIS CB1", "000100 DELETE 000200", "000100 INSERT 000200"] {
        let source = format!(
            "{statement}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n       PN1.\n           STOP RUN.\n"
        );
        let r = CobolParser::new(config()).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {source}", r.errors);
        assert!(r.warnings.is_empty(), "{:?} in {source}", r.warnings);
    }
}

/// RM/COBOL takes USING and GIVING or RETURNING in either order (`{| |}` of the Procedure Division
/// Header, p. 189 of the RM/COBOL Language Reference Manual). The sentences of the diagram (rm189a)
/// put GIVING, the first of GIVING and RETURNING, before USING; this is RETURNING.
#[test]
fn rm_returning_before_using() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. LINKAGE SECTION.\n01 A PIC X.\n01 B PIC 9.\n\
                  PROCEDURE DIVISION RETURNING B USING A.\nMAIN.\nEXIT PROGRAM.\n";
    assert_eq!(objections_as_the_dialect(source, "RM"), Vec::<String>::new());
}

/// Pro*COBOL by its version (`--sql oracle:8.0.5`): what came later is reported. 8.0.5 has the 23
/// statements of appendix F (Table F-1 on F-2 and F-3 of its guide), Oracle dynamic SQL with
/// `USING DESCRIPTOR BIND-DSC` among them (11-29); 8.1.5 adds CALL, CONTEXT, FREE, the LOB
/// statements and ANSI dynamic SQL (appendix F of its guide, F-1 to F-4), with 8.1.3 RETURNING, `IN
/// SYSDBA MODE` and the LOB pseudotypes, and itself `DO CALL` (9.2 guide, pp. xxxix to xli); 8.1.6
/// ENABLE THREADS (p. xxxviii); 11.1 scrollable cursors and the array syntax of Db2 (11.2 guide,
/// pp. xxvii and xxviii, 5-14, Table 7-3 on 7-19); 12.2 names of 128 bytes (p. xxviii of its guide);
/// 23.6 REQUEST BEGIN and END, 26 SQL-VECTOR (4.1.4 and 5.10 of its guide).
#[test]
fn versions_of_pro_cobol() {
    let seen = |dialect: &str, version: Option<&str>, data: &str, sql: &str| -> Vec<String> {
        // A block of PL/SQL with SQLCHECK=SEMANTICS, which it needs (options_of_pro_cobol_in_strict_mode).
        let semantics: Vec<String> = if sql.starts_with("EXECUTE BEGIN") || sql.starts_with("EXECUTE DECLARE") { vec!["SQLCHECK=SEMANTICS".into()] } else { vec![] };
        let dialect = Dialect::from_name(dialect).unwrap().with_pro_cobol(version).unwrap();
        let strict = Some(dialect.with_pro_cobol_options(&[semantics.as_slice()]).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program(data, &format!("EXEC SQL {sql} END-EXEC."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    let at = |version: &str, data: &str, sql: &str| seen("MF", Some(version), data, sql);
    let none = |version: &str, data: &str, sql: &str| assert_eq!(at(version, data, sql), Vec::<String>::new(), "{version}: {sql}");
    let one = |version: &str, data: &str, sql: &str, what: &str, since: &str| {
        let found = at(version, data, sql);
        let expected = format!("Pro*COBOL {version} does not have {what}, which came with {since} (");
        assert!(found.len() == 1 && found[0].starts_with(&expected), "{version}: {sql}: {found:?}");
    };
    let x = "01 X PIC X(10).";
    let lob = "LOB READ :X FROM :X INTO :X";
    one("8.0.5", x, lob, "the LOB statements", "8.1.5");
    none("8.1.5", x, lob);
    one("1.8", x, "CALL P(:X)", "CALL", "8.1.5");
    one("8.0.5", x, "CONTEXT ALLOCATE :X", "CONTEXT ALLOCATE, FREE and USE", "8.1.5");
    one("8.0.5", x, "FREE :X", "FREE", "8.1.5");
    one("8.0.5", x, "ALLOCATE DESCRIPTOR 'in'", "the descriptors of ANSI dynamic SQL", "8.1.5");
    one("8.0.5", x, "OPEN C USING DESCRIPTOR 'in'", "the descriptors of ANSI dynamic SQL", "8.1.5");
    one("8.0.5", x, "OPEN C USING SQL DESCRIPTOR D", "the descriptors of ANSI dynamic SQL", "8.1.5");
    none("8.0.5", x, "OPEN C USING DESCRIPTOR BIND-DSC");
    none("8.0.5", x, "ALLOCATE :X");
    one("8.0.5", x, "DELETE FROM T RETURNING A INTO :X", "RETURNING", "8.1.5");
    one("8.0.5", x, "CONNECT :X IN SYSDBA MODE", "IN SYSDBA MODE and IN SYSOPER MODE", "8.1.5");
    none("8.0.5", x, "CONNECT :X IDENTIFIED BY :X");
    one("8.0.5", x, "WHENEVER SQLERROR DO CALL 'E'", "WHENEVER ... DO CALL", "8.1.5");
    one("8.0.5", "01 L SQL-BLOB.", "SELECT A INTO :L FROM T", "the LOB pseudotypes", "8.1.5");
    one("8.0.5", "01 L SQL-CONTEXT.", "SELECT A INTO :L FROM T", "SQL-CONTEXT", "8.1.5");
    none("8.0.5", "01 L SQL-CURSOR.", "SELECT A INTO :L FROM T");
    // WITH HOLD: "Starting with Pro*COBOL 8.0" (8-5 of the guide 8.0.5); the Precompilers 1.8 have no
    // HOLD. Of the precompiler, so not needing COMMON_PARSER (14-13 of the guide 11.1).
    one("1.8", x, "DECLARE C CURSOR WITH HOLD FOR SELECT A FROM T", "WITH HOLD of DECLARE CURSOR", "8.0.5");
    none("8.0.5", x, "DECLARE C CURSOR WITH HOLD FOR SELECT A FROM T");
    none("26", x, "DECLARE C CURSOR WITH HOLD FOR SELECT A FROM T");
    one("8.1.5", x, "ENABLE THREADS", "ENABLE THREADS", "8.1.6");
    none("8.1.6", x, "ENABLE THREADS");
    one("10.2", x, "DECLARE C SCROLL CURSOR FOR SELECT A FROM T", "scrollable cursors", "11.1");
    one("10.2", x, "FETCH LAST C INTO :X", "FETCH FIRST, PRIOR, NEXT, LAST, CURRENT, RELATIVE and ABSOLUTE", "11.1");
    one("10.2", x, "INSERT INTO T VALUES (:X) FOR :X ROWS", "the array syntax of Db2", "11.1");
    none("11.1", x, "FETCH LAST C INTO :X");
    none("10.2", x, "FOR :X INSERT INTO T VALUES (:X)");
    one("23", "01 V SQL-VECTOR.", "SELECT A INTO :V FROM T", "SQL-VECTOR", "26");
    none("26", "01 V SQL-VECTOR.", "SELECT A INTO :V FROM T");
    // The joins of SQL99 came with 11.1 ("SQL99 Syntax Support", 2-8 of its guide), not in PL/SQL.
    one("10.2", x, "SELECT A INTO :X FROM T JOIN U ON T.K = U.K", "the joins of SQL99", "11.1");
    one("10.2", x, "DECLARE C CURSOR FOR SELECT A FROM T LEFT OUTER JOIN U ON T.K = U.K", "the joins of SQL99", "11.1");
    // From 11.1 on with COMMON_PARSER=YES: see options_of_pro_cobol_in_strict_mode.
    assert!(at("11.1", x, "SELECT A INTO :X FROM T JOIN U ON T.K = U.K")[0].contains("only with COMMON_PARSER=YES"));
    none("10.2", x, "SELECT A INTO :X FROM T, U WHERE T.K = U.K");
    // BOOLEAN of VAR came with 23 ("New Features in Pro*COBOL Release 23c", 1-2, and 5.4 of its guide).
    one("21", x, "VAR X IS BOOLEAN", "BOOLEAN of VAR", "23");
    none("23", x, "VAR X IS BOOLEAN");
    none("21", x, "VAR X IS CHARF");
    // REQUEST BEGIN and REQUEST END came with 23.6 ("Changes in Pro*COBOL" and 5.10 of the guide 26,
    // Examples 5-2 to 5-7).
    one("23", x, "REQUEST BEGIN", "REQUEST BEGIN and REQUEST END", "26");
    none("26", x, "REQUEST BEGIN");
    none("26", x, "AT :X REQUEST END");
    none("26", x, "AT DB_NAME REQUEST BEGIN");
    // ROLLBACK FORCE and ALTER SESSION SET are of the Precompilers 1.8 Guide (appendix F, "ROLLBACK
    // (Executable Embedded SQL)", and chapter 3, ALTER SESSION SET) and of the Oracle8 SQL Reference 8.0.5.
    none("1.8", x, "ROLLBACK WORK FORCE '1.2.3'");
    none("1.8", x, "ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY'");
    // TRUE and FALSE as values may be names before 23 (docs/using/input/README.md): not reported.
    none("21", x, "SELECT A INTO :X FROM T WHERE B = TRUE");
    // WITH READ ONLY and WITH CHECK OPTION: of a view from 8.0 (CREATE VIEW, 4-364 of the Oracle8 SQL
    // Reference 8.0.5); of the subquery of DELETE, INSERT and UPDATE from 8.1.5 (DELETE,
    // dml_table_expression_clause::=, 7-438 of the Oracle8i SQL Reference 8.1.5).
    one("1.8", x, "CREATE VIEW V AS SELECT A FROM T WITH READ ONLY", "WITH READ ONLY and WITH CHECK OPTION of a view", "8.0.5");
    none("8.0.5", x, "CREATE VIEW V AS SELECT A FROM T WITH CHECK OPTION");
    one("8.0.5", x, "DELETE FROM (SELECT A FROM T WITH READ ONLY)", "WITH READ ONLY and WITH CHECK OPTION of a subquery", "8.1.5");
    one("8.0.5", x, "INSERT INTO U (SELECT A FROM T WITH CHECK OPTION)", "WITH READ ONLY and WITH CHECK OPTION of a subquery", "8.1.5");
    none("8.1.5", x, "DELETE FROM (SELECT A FROM T WITH READ ONLY)");
    // ORGANIZATION HEAP and INDEX of CREATE TABLE from 8.0 (CREATE TABLE, 4-308 of the Oracle8 SQL
    // Reference 8.0.5).
    one("1.8", x, "CREATE TABLE T (K NUMBER) ORGANIZATION INDEX", "ORGANIZATION HEAP and INDEX of CREATE TABLE", "8.0.5");
    one("1.8", x, "CREATE TABLE T (K NUMBER) ORGANIZATION HEAP", "ORGANIZATION HEAP and INDEX of CREATE TABLE", "8.0.5");
    none("8.0.5", x, "CREATE TABLE T (K NUMBER) ORGANIZATION INDEX");
    // CREATE SEQUENCE: 15-97 of the SQL Language Reference 12.1, 15-3 of 12.2 and 18c, page 3 of 19c.
    one("11.2", x, "CREATE SEQUENCE S KEEP", "KEEP, NOKEEP, SESSION and GLOBAL of CREATE SEQUENCE", "12.1");
    none("12.1", x, "CREATE SEQUENCE S NOCACHE");
    one("12.1", x, "CREATE SEQUENCE S SHARING = METADATA", "SHARING of CREATE SEQUENCE", "12.2");
    none("12.2", x, "CREATE SEQUENCE S SHARING = METADATA");
    one("12.2", x, "CREATE SEQUENCE S SCALE", "SCALE, EXTEND and NOSCALE of CREATE SEQUENCE", "18");
    none("18", x, "CREATE SEQUENCE S SCALE EXTEND");
    one("18", x, "CREATE SEQUENCE S SHARD", "SHARD and NOSHARD of CREATE SEQUENCE", "19");
    none("19", x, "CREATE SEQUENCE S SHARD");
    one("18", x, "CREATE SEQUENCE IF NOT EXISTS S", "IF NOT EXISTS of CREATE SEQUENCE", "19");
    none("19", x, "CREATE SEQUENCE IF NOT EXISTS S");
    // The Oracle SQL of the common syntax added 2026-12-21: the first release of the SQL Reference
    // which has each (NULLS FIRST and NULLS LAST are of ORACLE_FORMS, below).
    one("8.1.7", x, "SELECT A INTO :X FROM T FOR UPDATE WAIT 5", "WAIT n in FOR UPDATE", "9.0");
    none("9.0", x, "SELECT A INTO :X FROM T FOR UPDATE WAIT 5");
    one("8.0.5", x, "CREATE MATERIALIZED VIEW MV AS SELECT A FROM T", "MATERIALIZED VIEW", "8.1.5");
    none("8.1.5", x, "CREATE MATERIALIZED VIEW MV AS SELECT A FROM T");
    one("8.0.5", x, "CREATE GLOBAL TEMPORARY TABLE T (A NUMBER)", "GLOBAL TEMPORARY TABLE", "8.1.5");
    none("8.1.5", x, "CREATE GLOBAL TEMPORARY TABLE T (A NUMBER) ON COMMIT PRESERVE ROWS");
    one("8.0.5", x, "CREATE TABLE T (A NUMBER) ON COMMIT DELETE ROWS", "ON COMMIT of a temporary table", "8.1.5");
    one("10.2", x, "CREATE TABLE T (A NUMBER, B NUMBER GENERATED ALWAYS AS (A * 2) VIRTUAL)", "a virtual column, GENERATED ALWAYS AS (...)", "11.1");
    none("11.1", x, "CREATE TABLE T (A NUMBER, B NUMBER GENERATED ALWAYS AS (A * 2) VIRTUAL)");
    one("11.2", x, "CREATE TABLE T (ID NUMBER GENERATED ALWAYS AS IDENTITY)", "GENERATED ... AS IDENTITY", "12.1");
    none("12.1", x, "CREATE TABLE T (ID NUMBER GENERATED ALWAYS AS IDENTITY)");
    one("8.0.5", x, "CREATE TABLE T (A NUMBER) PARTITION BY HASH (A) PARTITIONS 4", "PARTITION BY HASH", "8.1.5");
    none("8.1.5", x, "CREATE TABLE T (A NUMBER) PARTITION BY HASH (A) PARTITIONS 4");
    one("8.1.7", x, "CREATE TABLE T (R VARCHAR2(10)) PARTITION BY LIST (R) (PARTITION P1 VALUES ('A'))", "PARTITION BY LIST", "9.0");
    none("9.0", x, "CREATE TABLE T (R VARCHAR2(10)) PARTITION BY LIST (R) (PARTITION P1 VALUES ('A'))");
    one("8.0.5", x, "CREATE INDEX IX ON T (UPPER(A))", "an index on an expression (a function-based index)", "8.1.5");
    none("8.1.5", x, "CREATE INDEX IX ON T (UPPER(A))");
    // The built-in data types of Oracle in DECLARE TABLE (E.17 of the guide 26: "datatype" is one
    // of the Oracle Database datatypes), by the SQL Reference of the release which first has each.
    // 1.8: CHAR, DATE, LONG, LONG RAW, NUMBER, RAW, ROWID, VARCHAR2 ("Internal Datatypes", chapter
    // 3 of the Precompilers 1.8 Programmer's Guide).
    let table = |columns: &str| format!("DECLARE T TABLE ({columns})");
    none("1.8", x, &table("A CHAR(10) NOT NULL, B VARCHAR2(20), C NUMBER(7,2), D NUMBER, E DATE, F LONG, G LONG RAW, H RAW(16), I ROWID"));
    none("1.8", x, &table("A NUMBER(*,-2), B FLOAT(10), C CHAR"));
    // NCHAR, NVARCHAR2 and the LOBs: 2-8, 2-9, 2-17 and 2-18 of the Oracle8 SQL Reference 8.0.
    one("1.8", x, &table("A NCHAR(10)"), "NCHAR and NVARCHAR2", "8.0.5");
    one("1.8", x, &table("A NVARCHAR2(10)"), "NCHAR and NVARCHAR2", "8.0.5");
    one("1.8", x, &table("A CLOB"), "BLOB, CLOB, NCLOB and BFILE", "8.0.5");
    none("8.0.5", x, &table("A NCHAR(10), B NVARCHAR2(10), C BLOB, D CLOB, E NCLOB, F BFILE"));
    // UROWID: 2-23 of the Oracle8i SQL Reference 8.1.5.
    one("8.0.5", x, &table("A UROWID(100)"), "UROWID", "8.1.5");
    none("8.1.5", x, &table("A UROWID"));
    // MLSLABEL: 2-20 of the Oracle8 SQL Reference 8.0, which is the last to have it.
    none("1.8", x, &table("A MLSLABEL"));
    none("8.0.5", x, &table("A MLSLABEL"));
    let gone = at("8.1.5", x, &table("A MLSLABEL"));
    assert!(gone.len() == 1 && gone[0].starts_with("Pro*COBOL 8.1.5 does not have MLSLABEL, which 8.0.5 was the last to have ("), "{gone:?}");
    // BYTE and CHAR of the size, TIMESTAMP and INTERVAL: 2-3, 2-20 and 2-22 of the Oracle9i SQL
    // Reference 9.0.1.
    one("8.1.7", x, &table("A VARCHAR2(10 CHAR)"), "BYTE and CHAR after the size of a column", "9.0");
    one("8.1.7", x, &table("A TIMESTAMP(6) WITH LOCAL TIME ZONE"), "TIMESTAMP", "9.0");
    one("8.1.7", x, &table("A INTERVAL DAY(2) TO SECOND(6)"), "INTERVAL YEAR TO MONTH and INTERVAL DAY TO SECOND", "9.0");
    none("9.0", x, &table("A VARCHAR2(10 BYTE), B CHAR(1 CHAR), C TIMESTAMP, D TIMESTAMP WITH TIME ZONE, E INTERVAL YEAR TO MONTH"));
    // BINARY_FLOAT and BINARY_DOUBLE: 2-14 of the SQL Reference 10g Release 1.
    one("9.2", x, &table("A BINARY_DOUBLE"), "BINARY_FLOAT and BINARY_DOUBLE", "10.1");
    none("10.1", x, &table("A BINARY_FLOAT, B BINARY_DOUBLE"));
    // JSON: 2-31 of the SQL Language Reference 20c.
    one("19", x, &table("A JSON"), "the JSON data type", "20");
    none("20", x, &table("A JSON"));
    none("26", x, &table("A JSON(OBJECT, SCALAR TIMESTAMP WITH TIME ZONE)"));
    // BOOLEAN and VECTOR: pages 34 and 39 of chapter 2 of the SQL Language Reference 23ai.
    one("21", x, &table("A BOOLEAN"), "the BOOLEAN data type", "23");
    one("21", x, &table("A BOOL"), "the BOOLEAN data type", "23");
    one("21", x, &table("A VECTOR(3, FLOAT32)"), "the VECTOR data type", "23");
    none("23", x, &table("A BOOLEAN, B VECTOR, C VECTOR(*, *), D VECTOR(1024, INT8, SPARSE)"));
    // ROWLABEL, a pseudocolumn of Trusted Oracle (Table 3-2 of the Precompilers 1.8 Programmer's
    // Guide; expr_form_I, 3-79 of the Oracle8 SQL Reference 8.0), which 8.1.5 does not have.
    none("1.8", x, "SELECT ROWLABEL INTO :X FROM T");
    none("8.0.5", x, "SELECT T.ROWLABEL INTO :X FROM T");
    let gone = at("8.1.5", x, "SELECT ROWLABEL INTO :X FROM T");
    assert!(gone.len() == 1 && gone[0].starts_with("Pro*COBOL 8.1.5 does not have the pseudocolumn ROWLABEL, which 8.0.5 was the last to have ("), "{gone:?}");
    // BULK COLLECT is of PL/SQL; the embedded SELECT (E.54), FETCH (E.26) and RETURNING (E.18) of
    // the guide 26 have INTO alone.
    let bulk = "BULK COLLECT is of PL/SQL (\"BULK COLLECT Clause\" of the PL/SQL Language Reference 26)";
    for sql in ["SELECT A BULK COLLECT INTO :X FROM T", "FETCH C BULK COLLECT INTO :X", "DELETE FROM T RETURNING A BULK COLLECT INTO :X"] {
        let found = at("26", x, sql);
        assert!(found.len() == 1 && found[0].starts_with(bulk), "{sql}: {found:?}");
    }
    none("26", x, "SELECT A BULK INTO :X FROM T");
    // What the PL/SQL Language Reference 26 says cannot be in an anonymous block, as that of EXEC SQL
    // EXECUTE is (6.8 and E.23 of the guide 26), in any version; pages of its chapter 14 unless named.
    let block = |declare: &str| format!("EXECUTE DECLARE {declare} BEGIN NULL; END;");
    let refused = |version: &str, declare: &str, what: &str, page: &str| {
        let found = at(version, x, &block(declare));
        let expected = format!("A block of PL/SQL of Pro*COBOL is an anonymous block, and it cannot have {what} (");
        assert!(found.len() == 1 && found[0].starts_with(&expected) && found[0].contains(page), "{version}: {declare}: {found:?}");
    };
    let function = |properties: &str| format!("FUNCTION F RETURN NUMBER {properties} IS BEGIN RETURN 1; END;");
    // "You cannot specify PIPELINED for a nested function or a SQL macro", page 137.
    refused("26", &function("PIPELINED"), "PIPELINED", "page 137)");
    // "... the parallel_enable_clause for a nested function or SQL macro", page 134.
    refused("26", &function("PARALLEL_ENABLE"), "PARALLEL_ENABLE", "page 134)");
    // "RESULT_CACHE is disallowed on function in an anonymous block", page 153; so in any version.
    refused("26", &function("RESULT_CACHE RELIES_ON (T)"), "RESULT_CACHE", "page 153)");
    refused("11.1", &function("RESULT_CACHE"), "RESULT_CACHE", "page 153)");
    // "The properties cannot appear in nested subprograms": "Subprogram Properties", page 3 of
    // chapter 9; page 141 of chapter 14.
    let properties = "ACCESSIBLE BY, DEFAULT COLLATION or AUTHID";
    refused("26", "PROCEDURE P AUTHID DEFINER IS BEGIN NULL; END;", properties, "page 3 of chapter 9; page 141)");
    refused("26", "PROCEDURE P DEFAULT COLLATION USING_NLS_COMP IS BEGIN NULL; END;", properties, "page 141)");
    refused("26", &function("ACCESSIBLE BY (PROCEDURE Q)"), properties, "page 141)");
    // call_spec: "They cannot appear inside PL/SQL blocks", page 26.
    refused("26", "PROCEDURE P AS LANGUAGE C NAME \"p\" LIBRARY L;", "a call specification, LANGUAGE, MLE or EXTERNAL", "page 26)");
    refused("26", "FUNCTION F RETURN NUMBER AS LANGUAGE JAVA NAME 'C.f() return int';", "a call specification, LANGUAGE, MLE or EXTERNAL", "page 26)");
    // DEPRECATE: "may only appear in the declaration sections of a package specification, an object
    // specification, a top level procedure, or a top level function", page 58.
    refused("26", "PRAGMA DEPRECATE (F, 'Use G');", "PRAGMA DEPRECATE", "page 58)");
    // RESTRICT_REFERENCES: "can appear only in a package specification or ADT specification", page 151.
    refused("26", "PRAGMA RESTRICT_REFERENCES (F, WNDS);", "PRAGMA RESTRICT_REFERENCES", "page 151)");
    // SERIALLY_REUSABLE is of the specification and body of a package, page 164.
    refused("26", "PRAGMA SERIALLY_REUSABLE;", "PRAGMA SERIALLY_REUSABLE", "page 164)");
    // SUPPRESSES_WARNING_6009: "applies to standalone subprograms, packaged subprograms and to the
    // methods in an Abstract Data Type definition", page 180.
    refused("26", "PRAGMA SUPPRESSES_WARNING_6009 (F);", "PRAGMA SUPPRESSES_WARNING_6009", "page 180)");
    // AUTONOMOUS_TRANSACTION: a schema-level block or a nested subprogram may be autonomous (page 11),
    // and "A nested PL/SQL block cannot be autonomous" (Example 7-45, page 56 of chapter 7).
    none("26", x, "EXECUTE DECLARE PRAGMA AUTONOMOUS_TRANSACTION; BEGIN NULL; END;");
    none("26", x, "EXECUTE DECLARE PROCEDURE P IS PRAGMA AUTONOMOUS_TRANSACTION; BEGIN NULL; END; BEGIN P; END;");
    let nested = at("26", x, "EXECUTE BEGIN DECLARE PRAGMA AUTONOMOUS_TRANSACTION; BEGIN NULL; END; END;");
    assert!(
        nested.len() == 1 && nested[0].contains("cannot have PRAGMA AUTONOMOUS_TRANSACTION in a block in it (") && nested[0].contains("page 56 of chapter 7"),
        "{nested:?}"
    );
    // No such rule for DETERMINISTIC, UDF, INLINE, COVERAGE and EXCEPTION_INIT.
    none("26", x, &block("E EXCEPTION; PRAGMA EXCEPTION_INIT (E, -60); FUNCTION F RETURN NUMBER DETERMINISTIC IS PRAGMA UDF; BEGIN RETURN 1; END;"));
    none("26", x, "EXECUTE BEGIN PRAGMA INLINE (P, 'YES'); PRAGMA COVERAGE ('NOT_FEASIBLE'); NULL; END;");
    // What came with a release of PL/SQL: reported in the version before, not in its own, with its
    // page; by the "What's New" of each book, the User's Guide and Reference to 10.2 ("UG"), the
    // Language Reference from 11.1 ("LR").
    let came = |before: &str, sql: &str, what: &str, since: &str, page: &str| {
        let found = at(before, x, sql);
        let expected = format!("Pro*COBOL {before} does not have {what}, which came with {since} (");
        assert!(found.len() == 1 && found[0].starts_with(&expected) && found[0].contains(page), "{before}: {sql}: {found:?}");
        none(since, x, sql);
    };
    let v = "DECLARE TYPE N IS TABLE OF NUMBER INDEX BY BINARY_INTEGER; V N;";
    // 8.0, over the PL/SQL 2.3 of 1.8 (appendix A of the UG 8.0): nested tables and VARRAYs (4-5), the
    // LOB types (2-19), NCHAR and NVARCHAR2 (2-17). The tables of 2.3, INDEX BY BINARY_INTEGER, with
    // their attributes ("PL/SQL Tables", chapter 4 of the UG 2.3), are in 1.8.
    came("1.8", "EXECUTE DECLARE TYPE N IS TABLE OF NUMBER; BEGIN NULL; END;", "nested tables and VARRAYs", "8.0.5", "4-5 of");
    came("1.8", "EXECUTE DECLARE TYPE A IS VARRAY(10) OF NUMBER; BEGIN NULL; END;", "nested tables and VARRAYs", "8.0.5", "4-5 of");
    came("1.8", "EXECUTE DECLARE D CLOB; BEGIN NULL; END;", "the LOB types", "8.0.5", "2-19 of");
    came("1.8", "EXECUTE DECLARE F BFILE; BEGIN NULL; END;", "the LOB types", "8.0.5", "2-19 of");
    came("1.8", "EXECUTE DECLARE S NCHAR(10); BEGIN NULL; END;", "NCHAR and NVARCHAR2", "8.0.5", "2-17 of");
    came("1.8", "EXECUTE DECLARE S NVARCHAR2(10); BEGIN NULL; END;", "NCHAR and NVARCHAR2", "8.0.5", "2-17 of");
    none("1.8", x, &format!("EXECUTE {v} BEGIN V(1) := 1; IF V.EXISTS(1) AND V.COUNT > 0 THEN V.DELETE(1); END IF; END;"));
    // 8.1.5: 11-58, 10-5, 4-32, 4-34, 4-36, 5-63 and 5-53 of the UG 8.1.5.
    came("8.0.5", "EXECUTE BEGIN EXECUTE IMMEDIATE 'DELETE FROM T'; END;", "EXECUTE IMMEDIATE", "8.1.5", "11-58 of");
    let cursor = "DECLARE TYPE R IS REF CURSOR; C R;";
    came("8.0.5", &format!("EXECUTE {cursor} BEGIN OPEN C FOR 'SELECT A FROM T'; END;"), "OPEN ... FOR a dynamic string", "8.1.5", "10-5 and 11-119");
    none("8.0.5", x, &format!("EXECUTE {cursor} BEGIN OPEN C FOR SELECT A FROM T; END;"));
    came("8.0.5", &format!("EXECUTE {v} BEGIN FORALL I IN 1..10 DELETE FROM T WHERE A = V(I); END;"), "FORALL", "8.1.5", "4-32 of");
    came("8.0.5", &format!("EXECUTE {v} BEGIN SELECT A BULK COLLECT INTO V FROM T; END;"), "BULK COLLECT", "8.1.5", "4-34 of");
    came("8.0.5", "EXECUTE BEGIN INSERT INTO T VALUES (1) RETURNING A INTO X; END;", "RETURNING", "8.1.5", "xl and xli");
    came("8.0.5", "EXECUTE BEGIN X := SQL%BULK_ROWCOUNT(1); END;", "SQL%BULK_ROWCOUNT", "8.1.5", "4-36 of");
    came("8.0.5", "EXECUTE DECLARE PROCEDURE P (A IN OUT NOCOPY NUMBER) IS BEGIN NULL; END; BEGIN NULL; END;", "NOCOPY", "8.1.5", "5-63 of");
    came("8.0.5", "EXECUTE DECLARE PRAGMA AUTONOMOUS_TRANSACTION; BEGIN NULL; END;", "PRAGMA AUTONOMOUS_TRANSACTION", "8.1.5", "5-53 of");
    // 8.1.6: 11-61 (not in the diagram on 11-58 of 8.1.5), 4-39 and 7-6 of the UG 8.1.6. Of more than
    // one, that which came first after the version.
    let returning = "EXECUTE BEGIN EXECUTE IMMEDIATE 'DELETE FROM T RETURNING A INTO :1' RETURNING INTO X; END;";
    came("8.1.5", returning, "RETURNING INTO of EXECUTE IMMEDIATE", "8.1.6", "11-61 of");
    assert!(at("8.0.5", x, returning)[0].starts_with("Pro*COBOL 8.0.5 does not have EXECUTE IMMEDIATE, which came with 8.1.5 ("));
    came("8.1.5", &format!("EXECUTE {v} CURSOR C IS SELECT A FROM T; BEGIN FETCH C BULK COLLECT INTO V LIMIT 10; END;"), "LIMIT of FETCH", "8.1.6", "4-39 of");
    came("8.1.5", "EXECUTE DECLARE FUNCTION F RETURN NUMBER DETERMINISTIC IS BEGIN RETURN 1; END; BEGIN NULL; END;", "DETERMINISTIC", "8.1.6", "7-6 of");
    // 9.0: the UG 9.0.1, "What's New", pp. xxxi to xxxv.
    came("8.1.7", "EXECUTE BEGIN CASE X WHEN 1 THEN NULL; ELSE NULL; END CASE; END;", "the CASE statement", "9.0", "4-5 and 13-18");
    came("8.1.7", "EXECUTE BEGIN X := CASE WHEN Y > 1 THEN 1 ELSE 2 END; END;", "CASE expressions", "9.0", "2-31 of");
    came("8.1.7", "EXECUTE DECLARE D TIMESTAMP(3) WITH TIME ZONE; BEGIN NULL; END;", "TIMESTAMP and INTERVAL", "9.0", "3-15 of");
    came("8.1.7", "EXECUTE DECLARE D INTERVAL DAY TO SECOND; BEGIN NULL; END;", "TIMESTAMP and INTERVAL", "9.0", "3-15 of");
    came("8.1.7", "EXECUTE BEGIN X := DATE '1998-12-25'; END;", "the literals of dates, timestamps and intervals", "9.0", "2-9 of");
    came("8.1.7", "EXECUTE BEGIN X := EXTRACT(YEAR FROM D); END;", "EXTRACT", "9.0", "3-21 of");
    came("8.1.7", "EXECUTE DECLARE S VARCHAR2(10 CHAR); BEGIN NULL; END;", "CHAR and BYTE after the size", "9.0", "3-5 and 3-9");
    none("8.0.5", x, "EXECUTE DECLARE S VARCHAR2(10); BEGIN NULL; END;");
    came("8.1.7", "EXECUTE BEGIN PIPE ROW (X); END;", "PIPE ROW", "9.0", "8-35 of");
    came("8.1.7", &format!("EXECUTE {v} BEGIN FORALL I IN 1..10 SAVE EXCEPTIONS DELETE FROM T WHERE A = V(I); END;"), "SAVE EXCEPTIONS", "9.0", "5-38 of");
    came("8.1.7", "EXECUTE BEGIN X := SQL%BULK_EXCEPTIONS.COUNT; END;", "SQL%BULK_EXCEPTIONS", "9.0", "5-38 of");
    came("8.1.7", &format!("EXECUTE {v} BEGIN EXECUTE IMMEDIATE 'SELECT A FROM T' BULK COLLECT INTO V; END;"), "BULK COLLECT of EXECUTE IMMEDIATE", "9.0", "11-12 of");
    let merge = "EXECUTE BEGIN MERGE INTO T USING U ON (T.K = U.K) WHEN MATCHED THEN UPDATE SET T.A = U.A; END;";
    came("8.1.7", merge, "MERGE in a block of PL/SQL", "9.0", "13-117 of");
    // 9.2: 5-4 and 5-8, and "What's New", p. xxxi, of the UG 9.2.
    came("9.0", "EXECUTE DECLARE TYPE A IS TABLE OF NUMBER INDEX BY VARCHAR2(64); BEGIN NULL; END;", "INDEX BY PLS_INTEGER and VARCHAR2", "9.2", "5-4 and 5-8");
    none("8.0.5", x, "EXECUTE DECLARE TYPE A IS TABLE OF NUMBER INDEX BY BINARY_INTEGER; BEGIN NULL; END;");
    came("9.0", "EXECUTE BEGIN X := TREAT(Y AS T); END;", "TREAT", "9.2", "p. xxxi");
    // 10.1: 11-8, 3-3 and 5-16 of the UG 10.1.
    came("9.2", &format!("EXECUTE {v} BEGIN FORALL I IN INDICES OF V DELETE FROM T WHERE A = V(I); END;"), "INDICES OF and VALUES OF of FORALL", "10.1", "11-8 of");
    came("9.2", "EXECUTE DECLARE F BINARY_FLOAT; BEGIN NULL; END;", "BINARY_FLOAT and BINARY_DOUBLE", "10.1", "3-3 of");
    came("9.2", "EXECUTE BEGIN X := 2.07F; END;", "the literals of BINARY_FLOAT and BINARY_DOUBLE, as 2.07f", "10.1", "3-3 of");
    none("9.2", x, "EXECUTE BEGIN X := 1.5E-3; END;");
    let sets = "IS EMPTY, IS A SET, MEMBER OF and SUBMULTISET";
    came("9.2", "EXECUTE BEGIN B := V IS A SET; END;", sets, "10.1", "5-16 of");
    came("9.2", "EXECUTE BEGIN B := 4 MEMBER OF V; END;", sets, "10.1", "5-16 of");
    // 11.1: 13-31, 13-73 and 3-3 of the LR 11.1.
    came("10.2", "EXECUTE BEGIN LOOP CONTINUE; END LOOP; END;", "CONTINUE", "11.1", "13-31 of");
    came("10.2", "EXECUTE BEGIN PRAGMA INLINE (P, 'YES'); P; END;", "PRAGMA INLINE", "11.1", "13-73 of");
    came("10.2", "EXECUTE DECLARE N SIMPLE_INTEGER := 0; BEGIN NULL; END;", "SIMPLE_INTEGER, SIMPLE_FLOAT and SIMPLE_DOUBLE", "11.1", "3-3 of");
    // 12.1 and 12.2: 13-115 of the LR 12.1, 13-46 of 12.2.
    came("11.2", "EXECUTE DECLARE FUNCTION F RETURN NUMBER IS PRAGMA UDF; BEGIN RETURN 1; END; BEGIN NULL; END;", "PRAGMA UDF", "12.1", "13-115 of");
    came("12.1", "EXECUTE BEGIN PRAGMA COVERAGE ('NOT_FEASIBLE'); NULL; END;", "PRAGMA COVERAGE", "12.2", "13-46 of");
    // 18: indexed_choice_list, 5-18 of the LR 18; a named argument of a call is older.
    came("12.2", "EXECUTE BEGIN V := N(1 => 'a'); END;", "indexed choices of qualified expressions, as v(1 => x)", "18", "5-18 of");
    none("8.0.5", x, "EXECUTE BEGIN P(A => 1); END;");
    // 20: 1.1.1 and 1.1.2 of the LR 20; its diagrams of iterators are those of 21, line by line.
    let iterators = "the extended iterators of FOR";
    for form in ["I IN 1..10 BY 2", "I IN 1, REPEAT I * 2 WHILE I < 100", "K, V IN PAIRS OF L", "I IN VALUES OF L", "I IN 1..10 WHEN MOD(I, 2) = 0", "I PLS_INTEGER IN 1..3", "I IN 1..3, 5..7", "R IN (EXECUTE IMMEDIATE 'SELECT A FROM T')"] {
        came("19", &format!("EXECUTE BEGIN FOR {form} LOOP NULL; END LOOP; END;"), iterators, "20", "1.1.1 of");
    }
    for form in ["I IN REVERSE 1..10", "R IN (SELECT A FROM T)", "R IN C", "R IN C(1)"] {
        none("8.0.5", x, &format!("EXECUTE BEGIN FOR {form} LOOP NULL; END LOOP; END;"));
    }
    came("19", "EXECUTE BEGIN V := N(FOR I IN 1..3 => I); END;", "iterator choices of qualified expressions", "20", "1.1.2 of");
    // 21: others_choice, 6-18 and 14-144 of the LR 21.
    came("20", "EXECUTE BEGIN V := N(1, OTHERS => 0); END;", "OTHERS => of qualified expressions", "21", "6-18 and 14-144");
    // 23: "Extended CASE Controls", 1-4, and 3-44 of the LR 23.
    let extended = "lists of values and dangling predicates after WHEN";
    came("21", "EXECUTE BEGIN CASE X WHEN 1, 2 THEN NULL; ELSE NULL; END CASE; END;", extended, "23", "1-4, and 3-44");
    came("21", "EXECUTE BEGIN Y := CASE X WHEN > 5 THEN 1 ELSE 0 END; END;", extended, "23", "1-4, and 3-44");
    // The rules of record INSERT and UPDATE: 5-61 and 5-62 of the UG 9.2, 5-13 of 10.1, 2-31 of 10.2, 2-49 of
    // the LR 12.2, 4-15 of 23.
    let records = "INSERT ... VALUES record and UPDATE ... SET ROW = record";
    came("9.0", "EXECUTE BEGIN INSERT INTO T VALUES R; END;", records, "9.2", "5-61 and 5-62");
    came("9.0", "EXECUTE BEGIN UPDATE T SET ROW = R WHERE K = 1; END;", records, "9.2", "5-61 and 5-62");
    came("9.2", "EXECUTE BEGIN A := B MULTISET UNION C; END;", "MULTISET UNION, INTERSECT and EXCEPT", "10.1", "5-13 of");
    let conditional = "conditional compilation, $IF, $ERROR and $$name";
    came("10.1", "EXECUTE BEGIN $IF X $THEN NULL; $END END;", conditional, "10.2", "2-31 of");
    came("10.1", "EXECUTE BEGIN X := $$PLSQL_LINE; END;", conditional, "10.2", "2-31 of");
    came("10.1", "EXECUTE BEGIN $ERROR 'no' $END END;", conditional, "10.2", "2-31 of");
    // On a line of its own, indented. In column 1: dollar_lines_in_blocks_of_pro_cobol of tests/plsql.rs.
    came("10.1", "EXECUTE BEGIN\n   $IF X $THEN NULL;\n   $END\nEND;", conditional, "10.2", "2-31 of");
    came("12.1", "EXECUTE DECLARE S VARCHAR2(N * 2); BEGIN NULL; END;", "static expressions as sizes, as VARCHAR2(n * 2)", "12.2", "2-49");
    came("21", "EXECUTE DECLARE V VECTOR(3, FLOAT32); BEGIN NULL; END;", "the VECTOR data type", "23", "4-15 of");
    came("21", "EXECUTE DECLARE V VECTOR; BEGIN NULL; END;", "the VECTOR data type", "23", "4-15 of");
    // The SQL/JSON functions JSON_VALUE, JSON_QUERY and JSON_EXISTS: 12.1 (json_value::=, 7-162;
    // json_query::=, 7-147; json_exists_condition::=, 6-24 of the SQL Language Reference 12.1), and
    // each clause from the release whose diagram has it. In a block of PL/SQL they are from 12.2
    // ("Support for SQL JSON operators in PL/SQL", p. xxxix of the PL/SQL Language Reference 12.2).
    let jv = |rest: &str| format!("SELECT JSON_VALUE(A, '$.a'{rest}) INTO :X FROM T");
    let jq = |rest: &str| format!("SELECT JSON_QUERY(A, '$.a'{rest}) INTO :X FROM T");
    let je = |rest: &str| format!("SELECT A INTO :X FROM T WHERE JSON_EXISTS(A, '$.a'{rest})");
    // The functions themselves in SQL, of 12.1, are forms of SQL (oracle_sql_of_pro_cobol): JSON_VALUE
    // and JSON_QUERY with a clause, JSON_EXISTS as a condition. In PL/SQL, of 12.2, only with a clause:
    // called with two expressions each may be a function of the user, which may give a BOOLEAN.
    came("12.1", "EXECUTE BEGIN X := JSON_VALUE(A, '$.a' RETURNING NUMBER); END;", "JSON_VALUE", "12.2", "p. xxxix");
    came("12.1", "EXECUTE BEGIN X := JSON_QUERY(A, '$.a' WITH WRAPPER); END;", "JSON_QUERY", "12.2", "p. xxxix");
    came("12.1", "EXECUTE BEGIN IF JSON_EXISTS(A FORMAT JSON, '$.a') THEN NULL; END IF; END;", "JSON_EXISTS", "12.2", "p. xxxix");
    none("12.1", x, "EXECUTE BEGIN X := JSON_VALUE(A, '$.a'); IF JSON_EXISTS(A, '$.a') THEN X := JSON_QUERY(A, '$.a'); END IF; END;");
    none("11.2", x, &jv(""));
    none("11.2", x, &jq(""));
    came("12.1", &jv(" ERROR ON EMPTY"), "ON EMPTY of JSON_VALUE", "12.2", "7-176 of the SQL Language Reference 12.2");
    came("12.1", &jv(" RETURNING DATE"), "the DATE, TIMESTAMP and SDO_GEOMETRY return types of JSON_VALUE", "12.2", "7-176 of the SQL Language Reference 12.2");
    came("12.1", &jv(" RETURNING TIMESTAMP WITH TIME ZONE"), "the DATE, TIMESTAMP and SDO_GEOMETRY return types of JSON_VALUE", "12.2", "7-176 of");
    came("12.1", &jv(" RETURNING SDO_GEOMETRY"), "the DATE, TIMESTAMP and SDO_GEOMETRY return types of JSON_VALUE", "12.2", "7-176 of");
    came("12.1", &jq(" ERROR ON EMPTY"), "ON EMPTY of JSON_QUERY", "12.2", "7-161 of the SQL Language Reference 12.2");
    came("12.1", &jq(" EMPTY ARRAY ON ERROR"), "EMPTY ARRAY and EMPTY OBJECT of JSON_QUERY", "12.2", "7-161 of");
    came("12.1", &je(" PASSING Y AS \"Y\""), "PASSING of JSON_EXISTS", "12.2", "6-33 of the SQL Language Reference 12.2");
    came("12.2", &jv(" RETURNING CLOB"), "the CLOB return type of JSON_VALUE", "18", "7-173 of the SQL Language Reference 18c");
    came("12.2", &jv(" RETURNING VARCHAR2(10 TRUNCATE)"), "TRUNCATE in the size of VARCHAR2", "18", "7-173 of");
    came("12.2", &jq(" RETURNING CLOB"), "the CLOB and BLOB return types of JSON_QUERY", "18", "7-158 of the SQL Language Reference 18c");
    came("18", &jv(" RETURNING T.GEO"), "the return type of an object instance of JSON_VALUE", "19", "180 of the SQL Language Reference 19c");
    came("18", &jv(" IGNORE ON MISMATCH"), "ON MISMATCH of JSON_VALUE", "19", "180 of");
    came("18", &je(" FALSE ON EMPTY"), "ON EMPTY of JSON_EXISTS", "19", "26 of the SQL Language Reference 19c");
    came("19", &jq(" DISALLOW SCALARS"), "ALLOW SCALARS and DISALLOW SCALARS of JSON_QUERY", "20", "7-170 of the SQL Language Reference 20c");
    came("19", &jv(" RETURNING DATE TRUNCATE TIME"), "TRUNCATE TIME and PRESERVE TIME of the DATE return type of JSON_VALUE", "20", "7-193 of the SQL Language Reference 20c");
    came("20", &jv(" RETURNING ALLOW BOOLEAN TO NUMBER"), "ALLOW BOOLEAN TO NUMBER and DISALLOW BOOLEAN TO NUMBER of JSON_VALUE", "21", "7-190 of the SQL Language Reference 21c");
    came("20", &jv(" RETURNING VARCHAR2(10) TRUNCATE"), "TRUNCATE after the size of VARCHAR2", "21", "7-190 of");
    came("19", &jq(" ERROR ON MISMATCH"), "ON MISMATCH of JSON_QUERY", "21", "7-167 of the SQL Language Reference 21c");
    came("20", &jv(" RETURNING BOOLEAN"), "the BOOLEAN return type of JSON_VALUE", "23", "229 of the SQL Language Reference 23ai");
    came("20", &jv(" TYPE ( STRICT )"), "TYPE ( STRICT | LAX )", "23", "229 of");
    came("21", &jq(" KEEP QUOTES"), "( KEEP | OMIT ) QUOTES", "23", "195 of the SQL Language Reference 23ai");
    came("21", &jq(" PASSING Y AS \"Y\""), "PASSING of JSON_QUERY", "23", "195 of");
    came("21", &jq(" RETURNING JSON"), "the JSON and VECTOR return types of JSON_QUERY", "23", "195 of");
    came("21", &jq(" RETURNING VECTOR"), "the JSON and VECTOR return types of JSON_QUERY", "23", "195 of");
    // The other SQL/JSON functions (2026-12-20): each clause from the release whose diagram
    // first has it (sql-img-text-12.1 to 26 of reference/oracle, and the books).
    let sel = |f: &str| format!("SELECT {f} INTO :X FROM T");
    came("12.2", &sel("JSON_ARRAY(A STRICT)"), "STRICT and WITH UNIQUE KEYS of JSON_ARRAY, JSON_ARRAYAGG, JSON_OBJECT and JSON_OBJECTAGG", "18", "7-147, to \"JSON_OBJECTAGG\", 7-156 of the SQL Language Reference 18c");
    came("12.2", &sel("JSON_OBJECT('a' VALUE A WITH UNIQUE KEYS)"), "STRICT and WITH UNIQUE KEYS of JSON_ARRAY, JSON_ARRAYAGG, JSON_OBJECT and JSON_OBJECTAGG", "18", "18c");
    came("12.2", &sel("JSON_OBJECT('a' VALUE A RETURNING CLOB)"), "the CLOB return type of JSON_ARRAY and JSON_OBJECT", "18", "7-147 of the SQL Language Reference 18c");
    none("12.2", x, &sel("JSON_ARRAYAGG(A RETURNING CLOB)"));
    came("12.2", &sel("JSON_ARRAYAGG(A RETURNING BLOB)"), "the BLOB return type of the functions which make JSON", "18", "18c");
    came("19", &sel("JSON_ARRAY(A RETURNING JSON)"), "the JSON return type of the functions which make JSON", "20", "7-154 of the SQL Language Reference 20c");
    came("19", &sel("JSON_ARRAY(A RETURNING VARCHAR2(10) WITH TYPENAME)"), "WITH TYPENAME of the return type", "20", "7-154 of");
    came("18", &sel("JSON_OBJECT(*)"), "*, the columns of a table and key : value in JSON_OBJECT", "19", "page 152 of the SQL Language Reference 19c");
    came("18", &sel("JSON_OBJECT('a' : A)"), "*, the columns of a table and key : value in JSON_OBJECT", "19", "page 152 of");
    came("18", &sel("JSON {'a' : A, 'b' VALUE B}"), "JSON { JSON_OBJECT_content }", "19", "page 152 of the SQL Language Reference 19c");
    none("19", x, &sel("JSON {'a' : A}"));
    came("19", &sel("JSON [A, B NULL ON NULL]"), "JSON [ JSON_ARRAY_content ]", "20", "7-154 of the SQL Language Reference 20c");
    none("20", x, &sel("JSON [A, B]"));
    came("21", &sel("JSON_ARRAY(SELECT A FROM T RETURNING CLOB)"), "a query in JSON_ARRAY", "23", "page 179 of the SQL Language Reference 23ai");
    none("23", x, &sel("JSON_ARRAY(SELECT A FROM T ORDER BY A)"));
    came("21", &sel("JSON_ARRAYAGG(A) FILTER (WHERE B > 0)"), "FILTER (WHERE ...) of JSON_ARRAYAGG and JSON_OBJECTAGG", "23", "page 182");
    came("18", &sel("JSON_DATAGUIDE(A, 1, 2)"), "the format and flag of JSON_DATAGUIDE", "19", "page 149 of the SQL Language Reference 19c");
    came("21", &sel("JSON_SERIALIZE(A ORDERED)"), "ORDERED of JSON_SERIALIZE", "23", "page 203 of the SQL Language Reference 23ai");
    came("21", &sel("JSON_SCALAR(A NULL ON ERROR)"), "ON ERROR and EMPTY STRING ON NULL of JSON_SCALAR", "23", "page 202 of");
    came("19", "UPDATE T SET B = JSON_TRANSFORM(B, SET '$.a' = :X PASSING :X AS \"X\")", "PASSING of JSON_TRANSFORM", "20", "7-190 of the SQL Language Reference 20c");
    came("21", "UPDATE T SET B = JSON_TRANSFORM(B, SET '$.a' = 1 RETURNING VECTOR)", "the BOOLEAN and VECTOR return types of JSON_TRANSFORM", "23", "page 216");
    let jt = |rest: &str| format!("DECLARE C CURSOR FOR SELECT J.A FROM T, JSON_TABLE(T.D{rest} COLUMNS (A NUMBER PATH '$.a')) J");
    came("18", &jt(""), "JSON_TABLE without a path", "19", "page 166 of the SQL Language Reference 19c");
    came("18", &jt(", '$' NULL ON EMPTY"), "ON EMPTY of JSON_TABLE", "19", "page 166 of");
    came("21", &jt(", '$' TYPE (LAX)"), "TYPE ( STRICT | LAX )", "23", "229 of");
    none("12.1", x, &jt(", '$' ERROR ON ERROR"));
    // The columns of JSON_TABLE (JSON_column_definition::= of each release).
    let cols = |c: &str| format!("DECLARE C CURSOR FOR SELECT J.A FROM T, JSON_TABLE(T.D, '$' COLUMNS ({c})) J");
    none("12.1", x, &cols("A NUMBER PATH '$.a' NULL ON ERROR, B VARCHAR2(10) FORMAT JSON WITH WRAPPER PATH '$.b', C NUMBER EXISTS PATH '$.c', D FOR ORDINALITY, NESTED PATH '$.e' COLUMNS (E NUMBER PATH '$.e')"));
    came("12.2", &cols("A PATH '$.a'"), "a column of JSON_TABLE without a type", "18", "7-164 of the SQL Language Reference 18c");
    came("12.2", &cols("A NUMBER PATH '$.a' NULL ON EMPTY"), "TRUNCATE, ON EMPTY and a path of dots in a column of JSON_TABLE", "18", "7-164 of");
    came("12.2", &cols("A VARCHAR2(10) TRUNCATE PATH '$.a'"), "TRUNCATE, ON EMPTY and a path of dots in a column of JSON_TABLE", "18", "7-164 of");
    came("12.2", &cols("A NUMBER PATH B.C"), "TRUNCATE, ON EMPTY and a path of dots in a column of JSON_TABLE", "18", "7-164 of");
    came("12.2", &cols("NESTED '$.e' COLUMNS (E NUMBER PATH '$.e')"), "NESTED without PATH and a path of dots in JSON_TABLE", "18", "7-165 of the SQL Language Reference 18c");
    came("18", &cols("A NUMBER EXISTS PATH '$.a' FALSE ON EMPTY"), "ON EMPTY of an EXISTS column of JSON_TABLE", "19", "page 166 of the SQL Language Reference 19c");
    came("19", &cols("A VARCHAR2(10) FORMAT JSON DISALLOW SCALARS PATH '$.a'"), "ALLOW SCALARS and DISALLOW SCALARS of a column of JSON_TABLE", "20", "7-179 of the SQL Language Reference 20c");
    came("20", &cols("A NUMBER PATH '$.a' ERROR ON MISMATCH"), "ON MISMATCH of a column of JSON_TABLE", "21", "7-176 of the SQL Language Reference 21c");
    // The operations of JSON_TRANSFORM (operation::=, page 177 of 19c, 7-187 of 21c, page 217 of 23ai).
    none("19", x, "UPDATE T SET B = JSON_TRANSFORM(B, REMOVE '$.a', INSERT '$.b' = 1, REPLACE '$.c' = 2, APPEND '$.d' = 3, SET '$.e' = 4, RENAME '$.f' = 'g', KEEP '$.h')");
    came("21", "UPDATE T SET B = JSON_TRANSFORM(B, PREPEND '$.a' = 1)", "the operations ADD_SET, CASE, COPY, INTERSECT, MERGE, MINUS, NESTED PATH, PREPEND, REMOVE_SET, SORT and UNION of JSON_TRANSFORM", "23", "page 217 of the SQL Language Reference 23ai");
    came("21", "UPDATE T SET B = JSON_TRANSFORM(B, SORT '$.a')", "the operations ADD_SET, CASE, COPY, INTERSECT, MERGE, MINUS, NESTED PATH, PREPEND, REMOVE_SET, SORT and UNION of JSON_TRANSFORM", "23", "page 217 of");
    came("20", "SELECT A INTO :X FROM T WHERE B IS JSON DISALLOW SCALARS", "ALLOW SCALARS and DISALLOW SCALARS of IS JSON", "21", "6-26 of the SQL Language Reference 21c");
    came("21", "SELECT A INTO :X FROM T WHERE B IS JSON VALIDATE '{}'", "the modifiers of IS JSON, its arguments in parentheses and VALIDATE", "23", "page 30 of the SQL Language Reference 23ai");
    came("21", "SELECT A INTO :X FROM T WHERE B IS JSON OBJECT", "the modifiers of IS JSON, its arguments in parentheses and VALIDATE", "23", "page 30 of");
    none("12.1", x, "SELECT A INTO :X FROM T WHERE B IS NOT JSON FORMAT JSON STRICT WITH UNIQUE KEYS");
    // In PL/SQL they are SQL operators from 12.2 ("Support for SQL JSON operators in PL/SQL", p. xxxix),
    // or from their own release if later, and only with a clause, as for JSON_VALUE.
    came("12.1", "EXECUTE BEGIN X := JSON_OBJECT('a' VALUE A); END;", "JSON_OBJECT with its clauses", "12.2", "p. xxxix");
    came("12.1", "EXECUTE BEGIN IF B IS JSON THEN NULL; END IF; END;", "IS JSON", "12.2", "p. xxxix");
    came("18", "EXECUTE BEGIN X := JSON_SERIALIZE(A PRETTY); END;", "JSON_SERIALIZE with its clauses", "19", "page 165 of chapter 7");
    none("12.1", x, "EXECUTE BEGIN X := JSON_OBJECT('a', A); X := JSON_ARRAY(A, B); END;");
    // What PL/SQL takes only in its statements of SQL ("SQL Functions in PL/SQL Expressions", 2-46 of
    // the PL/SQL Language Reference 12.2, 2-47 of 18 and 19, 3-47 of 20, 3-46 of 21 to 26).
    let not_in_plsql = |version: &str, sql: &str, what: &str, page: &str| {
        let found = at(version, x, sql);
        let expected = format!("Pro*COBOL {version} takes {what} in a block of PL/SQL only in a statement of SQL, not in an expression of PL/SQL (");
        assert!(found.len() == 1 && found[0].starts_with(&expected) && found[0].contains(page), "{version}: {sql}: {found:?}");
    };
    not_in_plsql("12.2", "EXECUTE BEGIN X := JSON_ARRAYAGG(A ORDER BY A); END;", "JSON_ARRAYAGG", "2-46 of the PL/SQL Language Reference 12.2");
    not_in_plsql("18", "EXECUTE BEGIN X := JSON_OBJECTAGG(KEY 'a' VALUE A); END;", "JSON_OBJECTAGG", "2-47 of the PL/SQL Language Reference 18c");
    not_in_plsql("26", "EXECUTE BEGIN X := JSON_TABLE(D, '$' COLUMNS (A NUMBER PATH '$.a')); END;", "JSON_TABLE", "3-46 of the PL/SQL Language Reference 21c");
    not_in_plsql("20", "EXECUTE BEGIN X := JSON_TRANSFORM(D, SET '$.a' = 1); END;", "JSON_TRANSFORM", "3-47 of the PL/SQL Language Reference 20c");
    not_in_plsql("21", "EXECUTE BEGIN X := JSON_MERGEPATCH(D, P PRETTY); END;", "JSON_MERGEPATCH", "3-46 of");
    // Not in 19, whose list does not have them yet; nor in the statements of SQL of a block.
    none("19", x, "EXECUTE BEGIN X := JSON_TRANSFORM(D, SET '$.a' = 1); X := JSON_MERGEPATCH(D, P PRETTY); END;");
    none("26", x, "EXECUTE BEGIN SELECT JSON_ARRAYAGG(A ORDER BY A) INTO X FROM T; END;");
    // Names of database objects: 30 bytes before 12.2, 128 from it ("Changes in This Release" of
    // the guide 12.2, p. xxviii); host variables and the names of cursors are any length (2-5, 6-22).
    let long = |n: usize| format!("T{}", "X".repeat(n - 1));
    let too_long = |version: &str, sql: &str, longest: usize, has: usize| {
        let found = at(version, x, sql);
        let expected = format!("Pro*COBOL {version} takes names of database objects of up to {longest} bytes, and ");
        assert!(found.len() == 1 && found[0].starts_with(&expected) && found[0].contains(&format!(" has {has} (")), "{version}: {sql}: {found:?}");
    };
    too_long("12.1", &format!("SELECT A INTO :X FROM {}", long(31)), 30, 31);
    none("12.1", x, &format!("SELECT A INTO :X FROM {}", long(30)));
    none("12.2", x, &format!("SELECT A INTO :X FROM {}", long(128)));
    too_long("26", &format!("SELECT A INTO :X FROM {}", long(129)), 128, 129);
    too_long("12.1", &format!("SELECT A INTO :X FROM \"{}\"", long(31)), 30, 31);
    none("12.1", x, &format!("SELECT A INTO :X FROM \"{}\"", long(30)));
    too_long("12.1", &format!("SELECT {} INTO :X FROM T", long(31)), 30, 31);
    too_long("12.1", &format!("UPDATE T SET {} = 1", long(31)), 30, 31);
    let host = format!("01 {} PIC X.", long(40));
    assert_eq!(at("12.1", &host, &format!("SELECT A INTO :{} FROM T", long(40))), Vec::<String>::new());
    none("12.1", x, &format!("DECLARE {} CURSOR FOR SELECT A FROM T", long(40)));
    // The pseudotypes are not COBOL, but of the precompiler: whatever the dialect with it, and
    // reported without it (Table 4-6 on 4-12 of the guide 10.2).
    let blob = "01 L SQL-BLOB.";
    assert_eq!(seen("IBM", Some("26"), blob, "SELECT A INTO :L FROM T"), Vec::<String>::new());
    assert_eq!(seen("IBM", None, blob, "SELECT A INTO :L FROM T"), ["SQL-BLOB: a pseudotype of Pro*COBOL, only with its precompiler (--sql oracle)."]);
    assert_eq!(seen("MF", None, "01 C SQL-CURSOR.", "SELECT A INTO :C FROM T"), ["SQL-CURSOR: a pseudotype of Pro*COBOL, only with its precompiler (--sql oracle)."]);
    // Not in SQL, CALL is of COBOL.
    let strict = Some(Dialect::from_name("MF").unwrap().with_pro_cobol(Some("8.0.5")).unwrap());
    let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(&program(x, "CALL 'P'."));
    assert!(r.valid && r.warnings.is_empty(), "{:?}", r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>());
    assert!(Dialect::from_name("IBM").unwrap().with_pro_cobol(Some("8.2")).unwrap_err().starts_with("Unknown version of Pro*COBOL: 8.2"));
}

/// Pro*COBOL "generates an error when PL/SQL reserved words are used in SQL statements", unless
/// they are in double quotes (SQLCHECK: 14-28 of the Programmer's Guide 10.2, the same in 8.1.5 to
/// 26; 7-35 of 8.0.5 with SQLCHECK=SYNTAX, its default). The words are those of the PL/SQL of the
/// same release (Table D-1 of the PL/SQL Language Reference 11.2 to 26; appendix F of the PL/SQL
/// User's Guide and Reference 9.2), where a name names a database object: not a pseudocolumn of an
/// expression, nor a host variable, whose names "any valid COBOL identifier" can be (2-5), although
/// appendix B says that its keywords cannot be variables: its own programs have HOUR, PRECISION,
/// SCALE and CONTEXT, which that list has (4-17, 11-33, chapter 12), in 8.0.5 to 26.
#[test]
fn reserved_words_of_pro_cobol() {
    let at = |version: &str, data: &str, sql: &str| -> Vec<String> {
        let strict = Some(Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program(data, &format!("EXEC SQL {sql} END-EXEC."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    let x = "01 X PIC X(10).";
    let reserved = |version: &str, sql: &str, word: &str, list: &str| {
        let found = at(version, x, sql);
        let expected = format!("{word}: a reserved word of PL/SQL ({list}), which Pro*COBOL {version} does not take as a name in SQL unless it is in double quotes (");
        assert!(found.len() == 1 && found[0].starts_with(&expected), "{version}: {sql}: {found:?}");
    };
    let none = |version: &str, data: &str, sql: &str| assert_eq!(at(version, data, sql), Vec::<String>::new(), "{version}: {sql}");
    let new = "Table D-1 of the PL/SQL Language Reference 11.2 to 26";
    reserved("26", "INSERT INTO T (MODE) VALUES (:X)", "MODE", new);
    reserved("26", "UPDATE T SET MODE = 1", "MODE", new);
    reserved("26", "SELECT A INTO :X FROM MODE", "MODE", new);
    reserved("26", "SELECT A SIZE INTO :X FROM T", "SIZE", new);
    none("26", x, "INSERT INTO T (\"MODE\") VALUES (:X)");
    none("26", x, "INSERT INTO T (DATE) VALUES (:X)");
    reserved("9.2", "INSERT INTO T (DATE) VALUES (:X)", "DATE", "appendix F of the PL/SQL User's Guide and Reference 9.2 and 10.1");
    // A column of an expression, also with its table.
    reserved("26", "SELECT MODE INTO :X FROM T", "MODE", new);
    reserved("26", "SELECT A INTO :X FROM T WHERE MODE = 1", "MODE", new);
    reserved("26", "SELECT T.MODE INTO :X FROM T", "MODE", new);
    reserved("26", "UPDATE T SET A = SIZE + 1", "SIZE", new);
    none("26", x, "SELECT \"MODE\" INTO :X FROM T");
    // Not the pseudocolumns and functions without arguments which are reserved words (Tables 3-2
    // and 3-3 of the Precompilers 1.8 Programmer's Guide), as of a table for ROWID (expr_form_I, 3-79
    // of the Oracle8 SQL Reference 8.0); nor a host variable, nor in PL/SQL.
    none("9.2", x, "SELECT SYSDATE INTO :X FROM DUAL");
    none("9.2", x, "SELECT USER, UID, ROWNUM, LEVEL, ROWID, T.ROWID, S.T.ROWID INTO :X, :X, :X, :X, :X, :X, :X FROM S.T");
    none("1.8", x, "SELECT A INTO :X FROM T WHERE ROWNUM < 2 AND B < SYSDATE");
    none("9.2", x, "INSERT INTO T VALUES (S.NEXTVAL, S.CURRVAL)");
    // Those of later releases are not reserved, and may name columns (Pseudocolumns, chapter 3 of
    // the SQL Reference 10.1; SYSTIMESTAMP, 6-160 of the SQL Reference 9.0.1).
    none("26", x, "SELECT ORA_ROWSCN, SYSTIMESTAMP INTO :X, :X FROM T");
    none("26", "01 TABAUTH PIC X.", "SELECT A INTO :TABAUTH FROM T");
    // The keywords of appendix B (C before 10.1) which the guides themselves have as host
    // variables: HOUR (4-17), PRECISION and SCALE (Sample Program 10, 11-33), CONTEXT (ORACON,
    // chapter 12; from 8.1.6).
    none("26", "01 HOUR PIC 99.", "SELECT A INTO :HOUR FROM T");
    none("8.0.5", "01 HOUR PIC 99.", "SELECT A INTO :HOUR FROM T");
    none("10.2", "01 PRECISION PIC S9(9) COMP. 01 SCALE PIC S9(9) COMP.", "SELECT A, B INTO :PRECISION, :SCALE FROM T");
    none("8.1.6", "01 CONTEXT SQL-CONTEXT.", "CONTEXT ALLOCATE :CONTEXT");
    // Not in a block of PL/SQL, which with SQLCHECK=SYNTAX, the default, is reported itself.
    let block = at("26", x, "EXECUTE BEGIN UPDATE T SET MODE = 1; END;");
    assert!(block.len() == 1 && block[0].starts_with("A block of PL/SQL needs SQLCHECK=SEMANTICS or FULL"), "{block:?}");
    let old = at("8.0.5", x, "UPDATE T SET MODE = 1");
    assert!(old.len() == 1 && old[0].contains("(with SQLCHECK=SYNTAX, its default: 7-35 of the Programmer's Guide 8.0.5"), "{old:?}");
}

/// The options of Pro*COBOL which strict mode follows, from outside the sources (`precompiler-options`,
/// `--precompiler-option`) and, for SQLCHECK, in the program from where it is on (14-6 of the
/// Programmer's Guide 10.2). SQLCHECK=NONE, which 1.8 and 8.0.5 have, checks no syntax, so no reserved
/// words (`SQLCHECK={SEMANTICS|FULL|SYNTAX|LIMITED|NONE}`, 7-35 of the guide 8.0.5); from 8.1.5 on it
/// is not a value (14-28 of 10.2, the same in 8.1.5, 9.0 and 26); in the program it cannot be higher
/// than from outside (7-35 of 8.0.5; 14-28 of 10.2). COMMON_PARSER came with 11.1, NO by default, and
/// the syntax of SQL99 needs YES (14-13 and "SQL99 Syntax Support", 2-8 of the guide 11.1). Names may be
/// abbreviations (26, 14.3).
#[test]
fn options_of_pro_cobol_in_strict_mode() {
    let at = |version: &str, options: &[&str], statements: &str| -> Result<Vec<String>, String> {
        let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        let dialect = Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap();
        let strict = Some(dialect.with_pro_cobol_options(&[options.as_slice()])?);
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program("01 X PIC X(10).", statements);
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        Ok(r.warnings.iter().map(|w| w.text.clone()).collect())
    };
    let mode = "EXEC SQL UPDATE T SET MODE = 1 END-EXEC.";
    let option = |o: &str| format!("EXEC ORACLE OPTION ({o}) END-EXEC. {mode}");
    let reserved = "MODE: a reserved word of PL/SQL";
    let one = |found: Result<Vec<String>, String>, start: &str| {
        let found = found.unwrap();
        assert!(found.len() == 1 && found[0].starts_with(start), "{start}: {found:?}");
    };
    one(at("8.0.5", &[], mode), reserved);
    assert_eq!(at("8.0.5", &["SQLCHECK=NONE"], mode), Ok(vec![]));
    assert_eq!(at("1.8", &["sqlcheck=none"], mode), Ok(vec![]));
    one(at("8.0.5", &["SQLCHECK=LIMITED"], mode), reserved);
    // With USERID, so that T may be of the data dictionary (sqlcheck_semantics_of_pro_cobol).
    let semantics = at("8.0.5", &["SQLCHECK=FULL", "USERID=SCOTT/TIGER"], mode).unwrap();
    assert!(semantics.len() == 1 && semantics[0].contains("(with SQLCHECK=SEMANTICS: 7-35 of the Programmer's Guide 8.0.5"), "{semantics:?}");
    // In the program, from there on, and no higher than from outside.
    assert_eq!(at("8.0.5", &[], &option("SQLCHECK=NONE")), Ok(vec![]));
    one(at("8.0.5", &[], &format!("{mode} {}", option("SQLCHECK=NONE"))), reserved);
    let higher = at("8.0.5", &["SQLCHECK=NONE"], &option("SQLCHECK=SYNTAX")).unwrap();
    assert!(higher.len() == 1 && higher[0].starts_with("SQLCHECK=SYNTAX in the program cannot be higher than SQLCHECK from outside it"), "{higher:?}");
    // NONE is not of 8.1.5 and later.
    assert!(at("8.1.5", &["SQLCHECK=NONE"], mode).unwrap_err().starts_with("SQLCHECK=NONE is not of Pro*COBOL 8.1.5"));
    let inline = at("10.2", &[], &option("SQLCHECK=NONE")).unwrap();
    assert!(inline.len() == 2 && inline.iter().any(|w| w.starts_with("SQLCHECK=NONE is not of Pro*COBOL 10.2")), "{inline:?}");
    assert!(inline.iter().any(|w| w.starts_with(reserved)), "{inline:?}");
    assert!(at("10.2", &["SQLCHECK=MOST"], mode).unwrap_err().starts_with("SQLCHECK=MOST is not SEMANTICS, FULL, SYNTAX or LIMITED"));
    // COMMON_PARSER, and the joins of SQL99.
    let join = "EXEC SQL SELECT A INTO :X FROM T JOIN U ON T.K = U.K END-EXEC.";
    one(at("26", &[], join), "Pro*COBOL 26 takes the joins of SQL99 only with COMMON_PARSER=YES, whose default is NO (14-13");
    one(at("11.1", &["COMMON_PARSER=NO"], join), "Pro*COBOL 11.1 takes the joins of SQL99 only with COMMON_PARSER=YES");
    assert_eq!(at("11.1", &["COMMON_PARSER=YES"], join), Ok(vec![]));
    assert_eq!(at("26", &["common_parser=yes"], join), Ok(vec![]));
    assert!(at("10.2", &["COMMON_PARSER=YES"], join).unwrap_err().starts_with("Pro*COBOL 10.2 has no option COMMON_PARSER, which came with 11.1"));
    assert!(at("26", &["COMMON_PARSER=MAYBE"], join).unwrap_err().contains("is not YES or NO"));
    // An abbreviation is the option it stands for, outside and inline ("You can abbreviate the names of
    // options unless the abbreviation is ambiguous", Programmer's Guide 26, 14.3; 10.2, 14-3).
    assert_eq!(at("8.0.5", &["SQLC=NONE"], mode), Ok(vec![]));
    assert_eq!(at("8.0.5", &[], &option("SQLC=NONE")), Ok(vec![]));
    assert_eq!(at("26", &["COMMON=YES"], join), Ok(vec![]));
    assert!(at("10.2", &["COMMON=YES"], join).unwrap_err().starts_with("Pro*COBOL 10.2 has no option COMMON_PARSER"));
    // TRUE and 1 are YES, FALSE and 0 are NO ("Some options take Boolean values, which you can represent
    // with the strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0", 26, 14.3).
    assert_eq!(at("26", &["COMMON_PARSER=TRUE"], join), Ok(vec![]));
    assert_eq!(at("11.1", &["COMMON_PARSER=1"], join), Ok(vec![]));
    one(at("26", &["COMMON_PARSER=0"], join), "Pro*COBOL 26 takes the joins of SQL99 only with COMMON_PARSER=YES");
    one(at("26", &["COMMON_PARSER=false"], join), "Pro*COBOL 26 takes the joins of SQL99 only with COMMON_PARSER=YES");
}

/// SQLCHECK of Pro*COBOL in strict mode (Programmer's Guide 19c, 14.7.54, GUID-314BF652; the same in
/// 10.2, 14-28, and 8.0.5, 7-35):
/// - with SYNTAX, the default, "PL/SQL blocks are not allowed", nor with NONE of 1.8 and 8.0.5; "You
///   must specify SQLCHECK=SEMANTICS when precompiling a program with an embedded PL/SQL block" (6.1.4,
///   GUID-10E4FE55); CALL is no block;
/// - with SEMANTICS the names of SELECT, INSERT, UPDATE, DELETE and the query of DECLARE CURSOR are
///   checked against DECLARE TABLE, and without USERID "every table referenced in a data manipulation
///   statement ... must be defined in a DECLARE TABLE statement" (D.3.1.2, GUID-5667B44F); with USERID
///   the data dictionary has the others, which strict mode does not read, and "a DECLARE TABLE
///   definition overrides a data dictionary definition" (D.3, GUID-A93A8256); "only the syntax of
///   remote data manipulation statements (those using the AT db_name clause)" is checked;
/// - MAXLITERAL inline "just once, and the EXEC ORACLE statement must precede the first EXEC SQL
///   statement. Otherwise, Pro*COBOL issues a warning message, ignores the extra or misplaced EXEC
///   ORACLE statement" (14.7.31, GUID-EF5CB1FC).
#[test]
fn sqlcheck_semantics_of_pro_cobol() {
    let at = |options: &[&str], statements: &str| -> Vec<String> {
        let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        let version = if options.iter().any(|o| o.eq_ignore_ascii_case("SQLCHECK=NONE")) { "8.0.5" } else { "26" };
        let dialect = Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap();
        let strict = Some(dialect.with_pro_cobol_options(&[options.as_slice()]).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program("01 X PIC X(10).", statements);
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    let one = |found: Vec<String>, start: &str| assert!(found.len() == 1 && found[0].starts_with(start), "{start}: {found:?}");
    let none = |found: Vec<String>| assert_eq!(found, Vec::<String>::new());
    let sql = |s: &str| format!("EXEC SQL {s} END-EXEC.");
    let semantics = ["SQLCHECK=SEMANTICS"];
    let userid = ["SQLCHECK=FULL", "USERID=SCOTT/TIGER"];

    // Blocks of PL/SQL.
    let block = sql("EXECUTE BEGIN NULL; END;");
    one(at(&[], &block), "A block of PL/SQL needs SQLCHECK=SEMANTICS or FULL: with SQLCHECK=SYNTAX, the default, \"PL/SQL blocks are not allowed\" (Programmer's Guide 19c, 14.7.54, GUID-314BF652, and 6.1.4, GUID-10E4FE55;");
    one(at(&["SQLCHECK=LIMITED"], &block), "A block of PL/SQL needs SQLCHECK=SEMANTICS or FULL");
    one(at(&["SQLCHECK=NONE"], &block), "A block of PL/SQL needs SQLCHECK=SEMANTICS or FULL: with SQLCHECK=NONE,");
    none(at(&semantics, &block));
    none(at(&["SQLCHECK=FULL"], &sql("EXECUTE DECLARE N NUMBER; BEGIN N := 1; END;")));
    none(at(&[], &sql("CALL P(:X)")));
    // Lowered in the program, from there on.
    let lowered = format!("EXEC ORACLE OPTION (SQLCHECK=SYNTAX) END-EXEC. {block}");
    one(at(&semantics, &lowered), "A block of PL/SQL needs SQLCHECK=SEMANTICS or FULL");
    none(at(&semantics, &format!("{block} EXEC ORACLE OPTION (SQLCHECK=SYNTAX) END-EXEC.")));

    // Tables and columns against DECLARE TABLE.
    let emp = sql("DECLARE EMP TABLE (EMPNO NUMBER(4) NOT NULL, ENAME VARCHAR2(10), DEPTNO NUMBER(2))");
    let with = |s: &str| format!("{emp} {}", sql(s));
    none(at(&semantics, &with("SELECT ENAME INTO :X FROM EMP WHERE EMPNO = 1")));
    none(at(&semantics, &with("DELETE FROM EMP WHERE ENAME = 'A'")));
    none(at(&semantics, &with("UPDATE EMP E SET E.ENAME = 'B' WHERE E.DEPTNO = 10")));
    none(at(&semantics, &with("INSERT INTO EMP (EMPNO, ENAME) VALUES (1, :X)")));
    let dept = "DEPT: no DECLARE TABLE declares it, and with SQLCHECK=SEMANTICS and without USERID Pro*COBOL takes the tables of a data manipulation statement from DECLARE TABLE only (Programmer's Guide 19c, 14.7.54, GUID-314BF652; D.3, GUID-A93A8256; D.3.1.2, GUID-5667B44F).";
    one(at(&semantics, &with("SELECT DNAME INTO :X FROM DEPT")), dept);
    one(at(&semantics, &sql("DECLARE C CURSOR FOR SELECT DNAME FROM DEPT")), dept);
    none(at(&userid, &with("SELECT DNAME INTO :X FROM DEPT")));
    // A column which the DECLARE TABLE of its table does not have, also with USERID.
    let job = "JOB: no column of the DECLARE TABLE of EMP, which Pro*COBOL takes with SQLCHECK=SEMANTICS over the data dictionary (";
    one(at(&semantics, &with("SELECT JOB INTO :X FROM EMP")), job);
    one(at(&userid, &with("SELECT ENAME INTO :X FROM EMP WHERE JOB = 'A'")), job);
    one(at(&semantics, &with("UPDATE EMP SET JOB = 'A'")), job);
    one(at(&semantics, &with("INSERT INTO EMP (EMPNO, JOB) VALUES (1, :X)")), job);
    one(at(&semantics, &with("SELECT E.JOB INTO :X FROM EMP E")), "E.JOB: JOB is no column of the DECLARE TABLE of EMP");
    one(at(&semantics, &with("SELECT EMP.JOB INTO :X FROM EMP")), "EMP.JOB: JOB is no column of the DECLARE TABLE of EMP");
    // Unqualified columns only where every table is declared with its columns; the qualified ones of
    // a declared table also beside one of the data dictionary.
    none(at(&userid, &with("SELECT ENAME, DNAME INTO :X, :X FROM EMP, DEPT WHERE EMP.DEPTNO = DEPT.DEPTNO")));
    one(at(&userid, &with("SELECT DNAME INTO :X FROM EMP, DEPT WHERE EMP.LOC = DEPT.LOC")), "EMP.LOC: LOC is no column of the DECLARE TABLE of EMP");
    none(at(&semantics, &with("SELECT ENAME INTO :X FROM (SELECT ENAME FROM EMP)")));
    // What MATCH_RECOGNIZE, PIVOT, UNPIVOT, HIERARCHIES and a list of names give has columns of its own, also qualified by the alias
    // (table_reference::=, query_table_expression::= and row_pattern_clause::= of SELECT, SQL Language Reference 26, chapter 19); the
    // table itself must be declared, and another one beside it is checked.
    let pattern = "MATCH_RECOGNIZE (ORDER BY EMPNO MEASURES COUNT(*) AS N PATTERN (B) DEFINE B AS B.EMPNO > 1) M";
    for query in [
        format!("SELECT M.N INTO :X FROM EMP {pattern}"),
        "SELECT P.A_S INTO :X FROM EMP PIVOT (SUM(EMPNO) AS S FOR DEPTNO IN (10 AS A)) P".to_string(),
        "SELECT U.V INTO :X FROM EMP UNPIVOT (V FOR N IN (EMPNO, DEPTNO)) U".to_string(),
        "SELECT H.HIER_ORDER INTO :X FROM EMP HIERARCHIES (TIME_HIER) H".to_string(),
        "SELECT V.C INTO :X FROM EMP V (A, B, C)".to_string(),
    ] {
        none(at(&semantics, &with(&query)));
    }
    one(at(&semantics, &with(&format!("SELECT M.N, E.JOB INTO :X, :X FROM EMP {pattern}, EMP E"))), "E.JOB: JOB is no column of the DECLARE TABLE of EMP");
    one(at(&semantics, &sql(&format!("SELECT M.N INTO :X FROM EMP {pattern}"))), "EMP: no DECLARE TABLE declares it");
    // A name before a column is that of the nearest query which has it: a subquery can use an alias again ("Using Subqueries",
    // chapter 9 of the SQL Language Reference 19).
    let no_job = "E.JOB: JOB is no column of the DECLARE TABLE of EMP";
    for query in [
        "SELECT E.N INTO :X FROM (SELECT EMPNO N FROM EMP) E WHERE EXISTS (SELECT 1 FROM EMP E WHERE E.EMPNO = 1)",
        "SELECT ENAME INTO :X FROM EMP E WHERE EXISTS (SELECT 1 FROM (SELECT EMPNO N FROM EMP) E WHERE E.N = 1)",
        "SELECT E.ENAME INTO :X FROM EMP E WHERE EXISTS (SELECT 1 FROM DUAL@FAR E WHERE E.JOB = 1)",
        "WITH Q AS (SELECT EMPNO N FROM EMP) SELECT E.ENAME INTO :X FROM EMP E WHERE EXISTS (SELECT 1 FROM Q E WHERE E.N = 1)",
        "UPDATE EMP E SET E.ENAME = (SELECT E.N FROM (SELECT ENAME N FROM EMP) E) WHERE E.EMPNO = 1",
        "DECLARE C CURSOR FOR SELECT E.N FROM (SELECT ENAME N FROM EMP) E UNION SELECT E.ENAME FROM EMP E",
        // A table of a database link without an alias is named by what is before the @.
        "INSERT INTO EMP (ENAME) SELECT EMP.OLDNAME FROM EMP@FAR",
        "INSERT INTO EMP (ENAME) SELECT EMP.OLDNAME FROM SCOTT.EMP@FAR.EXAMPLE.COM",
        "SELECT ENAME INTO :X FROM EMP WHERE EXISTS (SELECT 1 FROM EMP@FAR WHERE EMP.JOB = 1)",
        // The query of an INSERT does not see the table which the INSERT changes.
        "INSERT INTO EMP (ENAME) SELECT EMP.JOB FROM DUAL@FAR",
        // NULL is no column ("Nulls", chapter 2 of the SQL Language Reference 19).
        "SELECT ENAME INTO :X FROM EMP WHERE ENAME IN ('A', NULL)",
        "SELECT NVL(ENAME, NULL) INTO :X FROM EMP WHERE ENAME = NULL",
        "UPDATE EMP SET ENAME = NULL",
    ] {
        none(at(&semantics, &with(query)));
    }
    // But where a column is named, NULL is the reserved word (Table D-1 of the PL/SQL Language Reference 19).
    for query in [
        "INSERT INTO T (NULL) VALUES (1)",
        "INSERT INTO T (A, NULL) VALUES (1, NULL)",
        "CREATE TABLE T (NULL NUMBER)",
        "CREATE TABLE T (A NUMBER NULL, NULL NUMBER)",
        "UPDATE T SET NULL = NULL",
    ] {
        one(at(&[], &sql(query)), "NULL: a reserved word of PL/SQL");
    }
    // The other nodes of the grammar which name a column (COLUMNS_NAMED of pro_cobol.rs).
    for (node, query) in [
        ("columnList", "CREATE TABLE T (A NUMBER, PRIMARY KEY (NULL))"),
        ("columnList", "SELECT A INTO :X FROM T JOIN U USING (NULL)"),
        ("columnList", "SELECT A INTO :X FROM T JOIN U USING (K, NULL)"),
        ("commonTableExpression", "WITH Q (NULL) AS (SELECT A FROM T) SELECT B INTO :X FROM Q"),
        ("viewDefinition", "CREATE VIEW V (NULL) AS SELECT A FROM T"),
        ("updatability", "DECLARE C CURSOR FOR SELECT A FROM T FOR UPDATE OF NULL"),
        ("columnModification", "ALTER TABLE T MODIFY (NULL NUMBER)"),
        ("alterAction", "ALTER TABLE T DROP COLUMN NULL"),
        ("alterAction", "ALTER TABLE T RENAME COLUMN A TO NULL"),
        ("triggerEvent", "CREATE TRIGGER G BEFORE UPDATE OF NULL ON T BEGIN NULL; END;"),
        ("lobStorage", "CREATE TABLE T (L CLOB) LOB (NULL) STORE AS (CHUNK 8192)"),
        ("analyzeFor", "ANALYZE TABLE T COMPUTE STATISTICS FOR COLUMNS NULL"),
        ("privilege", "GRANT UPDATE (NULL) ON T TO U"),
        ("unpivotInValue", "DECLARE C CURSOR FOR SELECT V FROM T UNPIVOT (V FOR N IN (A, NULL))"),
    ] {
        let found = at(&["COMMON_PARSER=YES"], &sql(query));
        assert!(found.len() == 1 && found[0].starts_with("NULL: a reserved word of PL/SQL"), "{node}, {query}: {found:?}");
    }
    for query in [
        "INSERT INTO T (A) VALUES (NULL)",
        "CREATE TABLE T (A NUMBER NULL)",
        "UPDATE T SET A = NULL",
        "ALTER TABLE T MODIFY (A NULL)",
        "ALTER TABLE T MODIFY (A NUMBER NULL)",
    ] {
        none(at(&[], &sql(query)));
    }
    none(at(&["COMMON_PARSER=YES"], &sql("SELECT A INTO :X FROM T JOIN U USING (K, L)")));
    // A scalar subquery in VALUES and CASE are taken with COMMON_PARSER=YES only.
    let common = ["SQLCHECK=SEMANTICS", "COMMON_PARSER=YES"];
    none(at(&common, &with("INSERT INTO EMP (ENAME) VALUES ((SELECT EMP.JOB FROM DUAL@FAR))")));
    none(at(&common, &with("SELECT ENAME INTO :X FROM EMP WHERE CASE WHEN EMPNO = 1 THEN ENAME ELSE NULL END IS NULL")));
    for query in [
        "SELECT E.N INTO :X FROM (SELECT EMPNO N FROM EMP) E WHERE EXISTS (SELECT 1 FROM EMP E WHERE E.JOB = 1)",
        "SELECT E.JOB INTO :X FROM EMP E WHERE EXISTS (SELECT 1 FROM (SELECT EMPNO N FROM EMP) E WHERE E.N = 1)",
        "SELECT E.ENAME INTO :X FROM EMP E WHERE EXISTS (SELECT 1 FROM EMP F WHERE F.EMPNO = E.JOB)",
        "UPDATE EMP E SET E.ENAME = (SELECT F.ENAME FROM EMP F WHERE F.EMPNO = E.JOB)",
        // The other table is remote, but E is not; the query of the INSERT names its own table.
        "SELECT E.ENAME INTO :X FROM EMP E WHERE EXISTS (SELECT 1 FROM EMP@FAR WHERE EMP.EMPNO = E.JOB)",
        "INSERT INTO EMP (ENAME) SELECT E.JOB FROM EMP E",
    ] {
        one(at(&semantics, &with(query)), no_job);
    }
    // The nearest of two tables with the alias.
    let two = format!("{} {}", sql("DECLARE DEPT TABLE (DEPTNO NUMBER(2), LOC VARCHAR2(13))"), with("SELECT E.ENAME INTO :X FROM EMP E WHERE EXISTS (SELECT 1 FROM DEPT E WHERE E.LOC = 'A')"));
    none(at(&semantics, &two));
    one(at(&semantics, &two.replace("E.LOC", "E.ENAME")), "E.ENAME: ENAME is no column of the DECLARE TABLE of DEPT");
    // A name of three parts: schema.table.column, or alias.column.attribute ("Simple Expressions" and "Object Access
    // Expressions", chapter 5 of the SQL Language Reference 19). An alias hides the name of the table.
    for query in [
        "SELECT SCOTT.EMP.ENAME INTO :X FROM SCOTT.EMP WHERE SCOTT.EMP.EMPNO = 1",
        "SELECT SCOTT.EMP.ENAME INTO :X FROM EMP",
        "SELECT HR.EMP.JOB INTO :X FROM SCOTT.EMP",
        "SELECT HR.EMP.JOB INTO :X FROM SCOTT.EMP, HR.EMP@FAR",
        "SELECT SCOTT.EMP.JOB INTO :X FROM SCOTT.EMP E",
        "SELECT E.ENAME.JOB INTO :X FROM EMP E",
        "SELECT E.ENAME.JOB.CITY INTO :X FROM EMP E",
    ] {
        none(at(&semantics, &with(query)));
    }
    for query in ["SELECT E.JOB.CITY INTO :X FROM EMP E", "SELECT E.JOB.CITY.NAME INTO :X FROM EMP E", "SELECT E.JOB COLLATE BINARY_CI INTO :X FROM EMP E"] {
        one(at(&semantics, &with(query)), no_job);
    }
    // An alias before two names wins over a schema, of whichever query around: ENAME is a column of an object type and also a table.
    let objects = |s: &str| format!("{} {}", sql("DECLARE ENAME TABLE (K NUMBER(2))"), with(s));
    for query in [
        "SELECT E.ENAME.CITY INTO :X FROM EMP E, ENAME",
        "SELECT EMP.ENAME.CITY INTO :X FROM EMP, ENAME",
        "SELECT K INTO :X FROM EMP E, ENAME WHERE EXISTS (SELECT 1 FROM ENAME WHERE E.ENAME.CITY = 'A')",
        "SELECT E.ENAME.CITY INTO :X FROM (SELECT ENAME FROM EMP) E, ENAME",
        // The schema of the table has the name of a table too.
        "SELECT EMP.ENAME.CITY INTO :X FROM EMP, EMP.ENAME",
    ] {
        none(at(&semantics, &objects(query)));
    }
    one(at(&semantics, &objects("SELECT E.JOB.CITY INTO :X FROM EMP E, ENAME")), no_job);
    one(at(&semantics, &with("SELECT SCOTT.EMP.JOB INTO :X FROM SCOTT.EMP")), "SCOTT.EMP.JOB: JOB is no column of the DECLARE TABLE of EMP");
    one(at(&semantics, &with("SELECT ENAME INTO :X FROM EMP WHERE JOB COLLATE BINARY_CI LIKE :X")), "JOB: no column of the DECLARE TABLE of EMP");
    // Not columns: the pseudocolumns and functions without arguments, the aliases of the list.
    none(at(&semantics, &with("SELECT ENAME, ROWNUM, SYSTIMESTAMP, ORA_ROWSCN INTO :X, :X, :X, :X FROM EMP")));
    none(at(&semantics, &with("DECLARE C CURSOR FOR SELECT ENAME N FROM EMP ORDER BY N")));
    // In double quotes the case counts.
    let quoted = sql("DECLARE \"Emp\" TABLE (\"Ename\" VARCHAR2(10))");
    none(at(&semantics, &format!("{quoted} {}", sql("SELECT \"Ename\" INTO :X FROM \"Emp\""))));
    one(at(&semantics, &format!("{quoted} {}", sql("SELECT ENAME INTO :X FROM \"Emp\""))), "ENAME: no column of the DECLARE TABLE of Emp");
    // Not checked: AT, a database link, blocks of PL/SQL, SYNTAX, SEMANTICS lowered in the program.
    none(at(&semantics, &sql("AT DB SELECT DNAME INTO :X FROM DEPT")));
    none(at(&semantics, &sql("SELECT DNAME INTO :X FROM DEPT@LINK")));
    none(at(&semantics, &sql("EXECUTE BEGIN SELECT DNAME INTO :X FROM DEPT; END;")));
    none(at(&[], &with("SELECT JOB INTO :X FROM DEPT")));
    none(at(&semantics, &format!("EXEC ORACLE OPTION (SQLCHECK=SYNTAX) END-EXEC. {}", sql("SELECT DNAME INTO :X FROM DEPT"))));

    // MAXLITERAL inline: once, before the first EXEC SQL statement.
    let maxliteral = |n: u32| format!("EXEC ORACLE OPTION (MAXLITERAL={n}) END-EXEC.");
    none(at(&[], &format!("{} {}", maxliteral(132), sql("COMMIT"))));
    let ignored = "MAXLITERAL=100: Pro*COBOL ignores it with a warning, as a program sets MAXLITERAL inline just once, before its first EXEC SQL statement (Programmer's Guide 19c, 14.7.31, GUID-EF5CB1FC).";
    one(at(&[], &format!("{} {}", sql("COMMIT"), maxliteral(100))), ignored);
    one(at(&[], &format!("{} {}", maxliteral(132), maxliteral(100))), ignored);
}

/// In SQL Pro*COBOL takes quotation marks for names, and apostrophes for strings ("Delimiters",
/// 2-10 of the Programmer's Guide 10.2): a name in quotation marks where the grammar has a string,
/// as in the list of a SELECT, is checked for the 30 bytes before 12.2 and the 128 from it, as other
/// names; not a string in apostrophes, nor the subprogram of WHENEVER ... DO CALL (8-13).
#[test]
fn names_in_quotation_marks_of_pro_cobol() {
    let at = |version: &str, sql: &str| -> Vec<String> {
        let strict = Some(Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program("01 X PIC X(40).", &format!("EXEC SQL {sql} END-EXEC."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    let long = "A_COLUMN_WITH_A_NAME_OF_31_BYTE";
    assert_eq!(long.len(), 31);
    let found = at("12.1", &format!("SELECT \"{long}\" INTO :X FROM T"));
    let expected = format!("Pro*COBOL 12.1 takes names of database objects of up to 30 bytes, and {long} has 31 (");
    assert!(found.len() == 1 && found[0].starts_with(&expected), "{found:?}");
    assert_eq!(at("12.2", &format!("SELECT \"{long}\" INTO :X FROM T")), Vec::<String>::new());
    assert_eq!(at("12.1", &format!("SELECT A INTO :X FROM T WHERE B = '{long}'")), Vec::<String>::new());
    assert_eq!(at("12.1", &format!("SELECT \"{}\" INTO :X FROM T", &long[..30])), Vec::<String>::new());
    assert_eq!(at("12.1", &format!("WHENEVER SQLERROR DO CALL \"{long}\"")), Vec::<String>::new());
}

/// The forms of SQL99 in the SQL of the database: each is reported before the release whose SQL
/// Reference first has it, as the SQL of a version of Pro*COBOL is that of the SQL Reference of its
/// release, and from 11.1 on without COMMON_PARSER=YES if it is new in SQL99 (Core SQL:1999 in
/// Tables B-1 and B-2 of the SQL Reference 9.0.1, B-3 to B-7; 14-13 and "SQL99 Syntax Support", 2-8
/// of the Programmer's Guide 11.1). The pages are in the module forms of pro_cobol.
#[test]
fn forms_of_sql99_of_pro_cobol() {
    let mut failures: Vec<String> = Vec::new();
    macro_rules! check {
        ($c:expr, $($m:tt)*) => {
            if !$c {
                failures.push(format!($($m)*));
            }
        };
    }
    let at = |version: &str, options: &[&str], sql: &str| -> Vec<String> {
        let options: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        let dialect = Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap();
        let strict = Some(dialect.with_pro_cobol_options(&[options.as_slice()]).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program("01 X PIC X(10).", &format!("EXEC SQL {sql} END-EXEC."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    // The statement, its feature, the version before the first which has it, that version, and
    // whether it is new in SQL99.
    let forms: &[(&str, &str, &str, &str, bool)] = &[
        ("SELECT TRIM(A) INTO :X FROM T", "E021-09", "8.0.5", "8.1.5", false),
        ("DECLARE C CURSOR FOR SELECT A FROM T EXCEPT SELECT B FROM U", "E071-03, F302", "19", "20", false),
        ("DECLARE C CURSOR FOR SELECT A FROM T INTERSECT ALL SELECT B FROM U", "E071-03, F302", "19", "20", false),
        ("SELECT A INTO :X FROM T WHERE D = DATE '2000-01-01'", "F051", "8.1.7", "9.0", true),
        ("SELECT A INTO :X FROM T WHERE D = TIMESTAMP '2000-01-01 00:00:00'", "F051", "8.1.7", "9.0", true),
        ("SELECT CURRENT_DATE INTO :X FROM DUAL", "F051", "8.1.7", "9.0", true),
        ("SELECT A INTO :X FROM T WHERE D > SYSDATE - INTERVAL '1' DAY", "F052", "8.1.5", "8.1.6", false),
        ("SELECT CAST(A AS VARCHAR2(10)) INTO :X FROM T", "F201", "8.0.5", "8.1.5", true),
        ("INSERT INTO T VALUES (DEFAULT, 1)", "F221", "8.1.7", "9.0", true),
        ("UPDATE T SET A = DEFAULT WHERE B = 1", "F221", "8.1.7", "9.0", true),
        ("SELECT CASE WHEN A > 1 THEN 1 ELSE 0 END INTO :X FROM T", "F261", "8.1.5", "8.1.6", true),
        ("SELECT CASE A WHEN 1 THEN 1 END INTO :X FROM T", "F261", "8.1.7", "9.0", true),
        ("SELECT NULLIF(A, 1) INTO :X FROM T", "F261", "8.1.7", "9.0", false),
        ("SELECT D AT TIME ZONE 'UTC' INTO :X FROM T", "F411", "8.1.7", "9.0", false),
        ("SELECT (SELECT MAX(A) FROM U) INTO :X FROM T", "F471", "8.1.7", "9.0", true),
        ("INSERT INTO T VALUES ((SELECT MAX(A) FROM U), 1)", "F471", "8.1.6", "8.1.7", true),
        (
            "MERGE INTO T USING U ON (T.A = U.A) WHEN MATCHED THEN UPDATE SET B = 1 WHEN NOT MATCHED THEN INSERT (A) VALUES (1)",
            "F312",
            "8.1.7",
            "9.0",
            false,
        ),
        ("MERGE INTO T USING U ON (T.A = U.A) WHEN MATCHED THEN UPDATE SET B = 1", "F312", "9.2", "10.1", false),
        ("SELECT A INTO :X FROM T WHERE B IS TRUE", "F571", "21", "23", false),
        ("SELECT A INTO :X FROM ONLY (V)", "S111", "8.1.7", "9.0", false),
        ("SELECT A INTO :X FROM T WHERE B IS OF (E_T)", "S151", "8.1.7", "9.0", false),
        ("SELECT TREAT(A AS E_T) INTO :X FROM T", "S161", "8.1.7", "9.0", false),
        ("DECLARE C CURSOR FOR WITH Q AS (SELECT A FROM T) SELECT A FROM Q", "T121, T122", "8.1.7", "9.0", false),
        ("DECLARE C CURSOR FOR SELECT A, SUM(B) FROM T GROUP BY ROLLUP (A)", "T431", "8.0.5", "8.1.5", true),
        ("DECLARE C CURSOR FOR SELECT A, SUM(B) FROM T GROUP BY GROUPING SETS ((A), ())", "T431, T432", "8.1.7", "9.0", true),
        ("SELECT RANK() OVER (ORDER BY A) INTO :X FROM T", "T611", "8.1.5", "8.1.6", true),
        ("SELECT CUME_DIST(1) WITHIN GROUP (ORDER BY A) INTO :X FROM T", "T612", "8.1.7", "9.0", true),
        ("SELECT WIDTH_BUCKET(A, 1, 10, 5) INTO :X FROM T", "T612", "8.1.7", "9.0", false),
        ("SELECT A INTO :X FROM T WHERE B = N'X'", "F421", "1.8", "8.0.5", false),
    ];
    for &(sql, id, before, since, sql99) in forms {
        let found = at(before, &[], sql);
        let came = format!("which came with {since}, as the SQL of each version is that of the SQL Reference of its release ({id}: ");
        check!(found.len() == 1 && found[0].starts_with(&format!("Pro*COBOL {before} does not have ")) && found[0].contains(&came), "{sql} at {before}: {found:?}");
        let found = at(since, &[], sql);
        check!(found.is_empty(), "{sql} at {since}: {found:?}");
        let without = at("26", &[], sql);
        if sql99 {
            let only = format!("which SQL99 added ({id}), only with COMMON_PARSER=YES, whose default is NO (14-13");
            check!(without.len() == 1 && without[0].contains(&only), "{sql} at 26: {without:?}");
            let with = at("26", &["COMMON_PARSER=YES"], sql);
            check!(with.is_empty(), "{sql} at 26 with COMMON_PARSER=YES: {with:?}");
        } else {
            check!(without.is_empty(), "{sql} at 26: {without:?}");
        }
    }
    // What no release has.
    for (sql, id) in [
        ("SELECT SUBSTRING(A FROM 1 FOR 2) INTO :X FROM T", "E021-06"),
        ("SELECT POSITION('A' IN B) INTO :X FROM T", "E021-11"),
        ("SELECT A INTO :X FROM T AS Q", "E051-08"),
        ("UPDATE T AS Q SET A = 1", "E051-08"),
        ("SELECT A INTO :X FROM T WHERE B IS DISTINCT FROM C", "T151, T152"),
        ("UPDATE T SET A = 1 WHERE B IS NOT DISTINCT FROM C", "T151, T152"),
        ("DELETE FROM T WHERE B IS DISTINCT FROM C", "T151, T152"),
    ] {
        for version in ["1.8", "11.1", "26"] {
            let options: &[&str] = if version == "1.8" { &[] } else { &["COMMON_PARSER=YES"] };
            let found = at(version, options, sql);
            check!(found.len() == 1 && found[0].starts_with("No SQL Language Reference of Oracle up to 26 has ") && found[0].contains(&format!(" ({id}: ")), "{sql} at {version}: {found:?}");
        }
    }
    // F403, the partitioned outer join ("What's New", p. xxxvi, and 19-4 of the SQL Reference 10.1):
    // a join, which is reported before 11.1, and from it without COMMON_PARSER=YES, so it is not
    // reported again; PARTITION there is not a name, so not a reserved word of PL/SQL.
    for partitioned in [
        "DECLARE C CURSOR FOR SELECT T.A FROM T PARTITION BY (T.B) RIGHT OUTER JOIN U ON (T.K = U.K)",
        "SELECT T.A INTO :X FROM T LEFT OUTER JOIN U PARTITION BY U.B, U.C ON (T.K = U.K)",
    ] {
        for version in ["9.2", "10.1"] {
            let found = at(version, &[], partitioned);
            check!(found.len() == 1 && found[0].contains("the joins of SQL99"), "{partitioned} at {version}: {found:?}");
        }
        let found = at("26", &["COMMON_PARSER=YES"], partitioned);
        check!(found.is_empty(), "{partitioned} at 26: {found:?}");
    }
    // Not that of the analytic functions (8.1.6).
    let found = at("8.1.6", &[], "SELECT SUM(A) OVER (PARTITION BY B) INTO :X FROM T");
    check!(found.is_empty(), "OVER (PARTITION BY) at 8.1.6: {found:?}");
    // Not the forms of SQL92: a subquery after IN or in SET, an alias without AS, UNION, SUBSTR.
    // And what the Oracle8 SQL Reference 8.0 has already: T641, SET (column, ...) = (subquery_2) of
    // UPDATE, 4-543; F591, a subquery "in the FROM clause", 4-532; F281, LIKE of a pattern which is a
    // value, 3-8; T631, IN of an expr_list, 3-91; T441 and T621, ABS, CEIL, EXP, FLOOR, LN, MOD,
    // POWER and SQRT, 3-18 to 3-24; F831, FOR UPDATE with ORDER BY, which "FOR UPDATE Clause", 4-503,
    // does not exclude; F441 and F801, COUNT of an expression and with DISTINCT; F481, IS NULL.
    for sql in [
        "SELECT A INTO :X FROM T Q WHERE B IN (SELECT C FROM U)",
        "UPDATE T SET A = (SELECT MAX(B) FROM U)",
        "DECLARE C CURSOR FOR SELECT A FROM T UNION ALL SELECT B FROM U MINUS SELECT C FROM V",
        "SELECT SUBSTR(A, 1, 2) INTO :X FROM T",
        "UPDATE T SET (A, B) = (SELECT C, D FROM U)",
        "SELECT A INTO :X FROM (SELECT A FROM T) Q",
        "SELECT A INTO :X FROM T WHERE B LIKE C ESCAPE '!'",
        "SELECT A INTO :X FROM T WHERE B IN (1)",
        "SELECT ABS(A) + CEIL(A) + EXP(A) + FLOOR(A) + LN(A) + MOD(A, 2) + POWER(A, 2) + SQRT(A) INTO :X FROM T",
        "DECLARE C CURSOR FOR SELECT A FROM T ORDER BY A FOR UPDATE",
        "SELECT COUNT(A) + COUNT(DISTINCT B) INTO :X FROM T",
        "SELECT A INTO :X FROM T WHERE B IS NULL",
    ] {
        let found = at("1.8", &[], sql);
        check!(found.is_empty(), "{sql}: {found:?}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Oracle's own SQL in the statements of Pro*COBOL: each form is reported before the first release
/// whose SQL Reference has it, as the SQL of a version of Pro*COBOL is that of the SQL Reference of
/// its release. The pages are in the module forms of pro_cobol: "What's New" (to 11.2), "Changes in
/// This Release" (from 12.1) and the syntax diagrams of the statements.
#[test]
fn oracle_sql_of_pro_cobol() {
    let mut failures: Vec<String> = Vec::new();
    let at = |version: &str, sql: &str| -> Vec<String> {
        // From 11.1 on with COMMON_PARSER=YES, so that the forms of SQL99 in these statements are not reported.
        let options: Vec<String> = if ["1.8", "8.0.5", "8.1.5", "8.1.6", "8.1.7", "9.0", "9.2", "10.1", "10.2"].contains(&version) { vec![] } else { vec!["COMMON_PARSER=YES".to_string()] };
        let dialect = Dialect::from_name("MF").unwrap().with_pro_cobol(Some(version)).unwrap();
        let strict = Some(dialect.with_pro_cobol_options(&[options.as_slice()]).unwrap());
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program("01 X PIC X(10).", &format!("EXEC SQL {sql} END-EXEC."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    // The statement, the form, the release before the first which has it, and that release.
    let forms: &[(&str, &str, &str, &str)] = &[
        ("SELECT A INTO :X FROM T SAMPLE (10)", "SAMPLE", "8.0.5", "8.1.5"),
        ("DECLARE C CURSOR FOR SELECT A FROM T START WITH B IS NULL CONNECT BY PRIOR A = B ORDER SIBLINGS BY A", "ORDER SIBLINGS BY", "8.1.7", "9.0"),
        ("INSERT ALL INTO T (A) VALUES (B) INTO U (A) VALUES (B) SELECT B FROM V", "the multitable INSERT", "8.1.7", "9.0"),
        ("SELECT A INTO :X FROM T AS OF SCN :X WHERE B = 1", "the flashback query", "9.0", "9.2"),
        ("SELECT A INTO :X FROM T VERSIONS BETWEEN SCN 1 AND 2", "the versions query", "9.2", "10.1"),
        ("DECLARE C CURSOR FOR SELECT A, S FROM T MODEL DIMENSION BY (A) MEASURES (B S) RULES (S[1] = 0)", "MODEL", "9.2", "10.1"),
        ("DECLARE C CURSOR FOR SELECT A FROM T CONNECT BY NOCYCLE PRIOR A = B", "CONNECT BY NOCYCLE", "9.2", "10.1"),
        ("DECLARE C CURSOR FOR SELECT CONNECT_BY_ROOT A FROM T CONNECT BY PRIOR A = B", "CONNECT_BY_ROOT", "9.2", "10.1"),
        ("INSERT INTO T (A) VALUES (1) LOG ERRORS INTO E ('X') REJECT LIMIT 10", "LOG ERRORS", "10.1", "10.2"),
        ("DECLARE C CURSOR FOR SELECT * FROM T PIVOT (SUM(A) FOR B IN (1, 2))", "PIVOT and UNPIVOT", "10.2", "11.1"),
        ("DECLARE C CURSOR FOR SELECT * FROM T UNPIVOT (A FOR B IN (C, D))", "PIVOT and UNPIVOT", "10.2", "11.1"),
        ("DECLARE C CURSOR FOR SELECT A FROM T FOR UPDATE SKIP LOCKED", "SKIP LOCKED", "10.2", "11.1"),
        ("DECLARE C CURSOR FOR WITH Q (A) AS (SELECT B FROM T) SELECT A FROM Q", "the recursive WITH", "11.1", "11.2"),
        ("DECLARE C CURSOR FOR SELECT A FROM T, LATERAL (SELECT B FROM U WHERE U.K = T.K)", "LATERAL", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT A FROM T CROSS APPLY (SELECT B FROM U WHERE U.K = T.K)", "CROSS APPLY and OUTER APPLY", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT V.B FROM T A OUTER APPLY (SELECT U.B FROM U WHERE U.K = A.K) V", "CROSS APPLY and OUTER APPLY", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT V.B FROM T A CROSS APPLY F(A.K) V", "CROSS APPLY and OUTER APPLY", "11.2", "12.1"),
        ("SELECT A INTO :X FROM T AS OF PERIOD FOR VT DATE '2020-01-01'", "PERIOD FOR in the flashback query", "11.2", "12.1"),
        ("SELECT A INTO :X FROM T PARTITION FOR (1)", "PARTITION FOR and SUBPARTITION FOR", "10.2", "11.1"),
        ("DECLARE C CURSOR FOR SELECT V.A FROM F(1) V", "a table function in FROM without TABLE", "12.2", "18"),
        ("DECLARE C CURSOR FOR SELECT V.A FROM (VALUES (1), (2)) V (A)", "VALUES as a table", "21", "23"),
        ("DECLARE C CURSOR FOR WITH Q AS (VALUES (1), (2)) SELECT * FROM Q", "VALUES as a table", "21", "23"),
        ("DECLARE C CURSOR FOR SELECT A.C FROM T A JOIN TO ONE (U, V)", "JOIN TO ONE", "23", "26"),
        ("DECLARE C CURSOR FOR SELECT A FROM T ORDER BY A FETCH FIRST 5 ROWS ONLY", "OFFSET and FETCH FIRST or NEXT in a query", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT A FROM T ORDER BY A OFFSET 5 ROWS", "OFFSET and FETCH FIRST or NEXT in a query", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT * FROM T MATCH_RECOGNIZE (ORDER BY A PATTERN (X+) DEFINE X AS A > 0)", "MATCH_RECOGNIZE", "11.2", "12.1"),
        ("SELECT A INTO :X FROM T WHERE B IS JSON", "IS JSON", "11.2", "12.1"),
        ("SELECT A INTO :X FROM T WHERE B IS NOT JSON", "IS JSON", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT J.A FROM T, JSON_TABLE(T.D, '$' COLUMNS (A NUMBER PATH '$.a')) J", "JSON_TABLE", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT A, SUM(B) OVER W FROM T WINDOW W AS (ORDER BY A)", "the WINDOW clause", "19", "20"),
        ("DECLARE C CURSOR FOR SELECT * FROM GRAPH_TABLE (G MATCH (P) COLUMNS (P.A AS A))", "GRAPH_TABLE", "21", "23"),
        ("SELECT 1 INTO :X", "SELECT without FROM", "21", "23"),
        ("UPDATE T SET A = U.A FROM U WHERE T.K = U.K", "FROM or USING of UPDATE and DELETE", "21", "23"),
        ("DELETE FROM T FROM U WHERE T.K = U.K", "FROM or USING of UPDATE and DELETE", "21", "23"),
        ("UPDATE T SET A = 1 RETURNING OLD A INTO :X", "OLD and NEW in RETURNING", "21", "23"),
        ("DECLARE C CURSOR FOR SELECT A, COUNT(*) FROM T GROUP BY ALL", "GROUP BY ALL", "21", "23"),
        ("DECLARE C CURSOR FOR SELECT A FROM T QUALIFY B = 1", "QUALIFY", "23", "26"),
        // What has a syntax of its own (2026-12-19).
        ("SELECT A INTO :X FROM T WHERE REGEXP_LIKE(B, '^A')", "REGEXP_LIKE", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE B = 1 AND NOT REGEXP_LIKE(B, '^A', 'i')", "REGEXP_LIKE", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE JSON_EXISTS(B, '$.a')", "JSON_EXISTS", "11.2", "12.1"),
        ("SELECT A INTO :X FROM T WHERE JSON_TEXTCONTAINS(B, '$.a', 'x')", "JSON_TEXTCONTAINS", "11.2", "12.1"),
        ("SELECT A INTO :X FROM T WHERE JSON_EQUAL(B, C)", "JSON_EQUAL", "12.2", "18"),
        ("SELECT LISTAGG(A, ',') WITHIN GROUP (ORDER BY A) INTO :X FROM T", "LISTAGG ... WITHIN GROUP", "11.1", "11.2"),
        ("SELECT LISTAGG(A, ',' ON OVERFLOW TRUNCATE) WITHIN GROUP (ORDER BY A) INTO :X FROM T", "ON OVERFLOW of LISTAGG", "12.1", "12.2"),
        ("SELECT JSON_VALUE(B, '$.a' RETURNING NUMBER) INTO :X FROM T", "JSON_VALUE with its clauses", "11.2", "12.1"),
        ("SELECT JSON_QUERY(B, '$.a' WITH WRAPPER) INTO :X FROM T", "JSON_QUERY with its clauses", "11.2", "12.1"),
        ("SELECT JSON_OBJECT('a' VALUE A) INTO :X FROM T", "JSON_OBJECT with its clauses", "12.1", "12.2"),
        ("SELECT JSON_ARRAYAGG(A ORDER BY A) INTO :X FROM T", "JSON_ARRAYAGG with its clauses", "12.1", "12.2"),
        ("SELECT JSON_SERIALIZE(B RETURNING VARCHAR2 PRETTY) INTO :X FROM T", "JSON_SERIALIZE with its clauses", "18", "19"),
        ("UPDATE T SET B = JSON_TRANSFORM(B, SET '$.a' = 1)", "JSON_TRANSFORM with its clauses", "18", "19"),
        ("SELECT JSON_SCALAR(A NULL ON NULL) INTO :X FROM T", "JSON_SCALAR with its clauses", "19", "20"),
        ("SELECT VECTOR_EMBEDDING(M USING A AS DATA) INTO :X FROM T", "VECTOR_EMBEDDING with USING", "21", "23"),
        ("DECLARE C CURSOR FOR SELECT A FROM T ORDER BY B <-> :X", "the vector distance operators", "21", "23"),
        ("DECLARE C CURSOR FOR SELECT A FROM CONTAINERS(T) WHERE CON_ID = 1", "CONTAINERS", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT A FROM U, CONTAINERS(T)", "CONTAINERS", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT A FROM SHARDS(T)", "SHARDS", "12.2", "18"),
        ("DECLARE C CURSOR FOR SELECT A FROM V HIERARCHIES (D.H)", "HIERARCHIES of an analytic view", "12.1", "12.2"),
        ("DECLARE C CURSOR FOR SELECT A FROM V HIERARCHIES (H) WHERE H.LEVEL_NAME = 'Y'", "HIERARCHIES of an analytic view", "12.1", "12.2"),
        ("DECLARE C CURSOR FOR SELECT A FROM ANALYTIC VIEW (USING V HIERARCHIES (H))", "ANALYTIC VIEW in FROM", "12.2", "18"),
        ("DECLARE C CURSOR FOR SELECT LAG(A) OVER (HIERARCHY H OFFSET 1) FROM V HIERARCHIES (H)", "OVER (HIERARCHY ...) of the analytic views", "12.2", "18"),
        ("SELECT A INTO :X FROM T WHERE TRUE", "TRUE, FALSE, a name or a host variable as a condition", "21", "23"),
        ("SELECT A INTO :X FROM T WHERE B = 1 AND FALSE", "TRUE, FALSE, a name or a host variable as a condition", "21", "23"),
        ("SELECT A INTO :X FROM T WHERE B OR C = 1", "TRUE, FALSE, a name or a host variable as a condition", "21", "23"),
        ("DECLARE C CURSOR FOR SELECT CASE WHEN :X THEN 1 END FROM T", "TRUE, FALSE, a name or a host variable as a condition", "21", "23"),
        // The conditions of chapter 6 and the operator of chapter 4.
        ("SELECT A INTO :X FROM T WHERE B LIKEC 'A%'", "LIKEC, LIKE2 and LIKE4", "8.1.7", "9.0"),
        ("SELECT A INTO :X FROM T WHERE B NOT LIKE2 :X ESCAPE '!'", "LIKEC, LIKE2 and LIKE4", "8.1.7", "9.0"),
        ("DELETE FROM T WHERE A = 1 AND B LIKE4 :X", "LIKEC, LIKE2 and LIKE4", "8.1.7", "9.0"),
        ("SELECT A INTO :X FROM T WHERE :X MEMBER OF B", "MEMBER OF and SUBMULTISET OF", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE B NOT SUBMULTISET C", "MEMBER OF and SUBMULTISET OF", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE B IS NOT A SET", "IS A SET and IS EMPTY", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE B IS EMPTY", "IS A SET and IS EMPTY", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE B IS NAN", "IS NAN and IS INFINITE", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE B IS NOT INFINITE", "IS NAN and IS INFINITE", "9.2", "10.1"),
        ("SELECT A INTO :X FROM T WHERE (A, B) IN (VALUES (1, 2), (3, 4))", "IN with VALUES", "21", "23"),
        ("SELECT A INTO :X FROM T WHERE B COLLATE BINARY_CI LIKE :X", "the COLLATE operator", "12.1", "12.2"),
        ("DECLARE C CURSOR FOR SELECT A FROM T ORDER BY A COLLATE BINARY_CI", "the COLLATE operator", "12.1", "12.2"),
        // The functions with clauses of their own in chapter 7 of the SQL Language Reference 26
        // (2026-12-19), each before the first release whose SQL Reference has it with them.
        ("SELECT TRANSLATE(A USING NCHAR_CS) INTO :X FROM T", "TRANSLATE ... USING", "1.8", "8.0.5"),
        ("SELECT CHR(65 USING NCHAR_CS) INTO :X FROM T", "CHR ... USING NCHAR_CS", "1.8", "8.0.5"),
        ("SELECT EXTRACT(YEAR FROM B) INTO :X FROM T", "EXTRACT (datetime) with its clauses", "8.1.7", "9.0"),
        ("SELECT MIN(A) KEEP (DENSE_RANK FIRST ORDER BY B) INTO :X FROM T", "KEEP (DENSE_RANK FIRST or LAST ...)", "8.1.7", "9.0"),
        ("SELECT XMLAGG(A ORDER BY B) INTO :X FROM T", "XMLAGG with its clauses", "9.0", "9.2"),
        ("SELECT XMLCOLATTVAL(A AS \"x\") INTO :X FROM T", "XMLCOLATTVAL with its clauses", "9.0", "9.2"),
        ("SELECT XMLELEMENT(NAME \"x\", A) INTO :X FROM T", "XMLELEMENT with its clauses", "9.0", "9.2"),
        ("SELECT XMLFOREST(A AS \"x\", B) INTO :X FROM T", "XMLFOREST with its clauses", "9.0", "9.2"),
        ("DECLARE C CURSOR FOR SELECT FIRST_VALUE(A IGNORE NULLS) OVER (ORDER BY B) FROM T", "IGNORE NULLS in FIRST_VALUE and LAST_VALUE", "9.2", "10.1"),
        ("SELECT PREDICTION(M USING *) INTO :X FROM T", "PREDICTION with its clauses", "10.1", "10.2"),
        ("SELECT CLUSTER_ID(M USING A, B) INTO :X FROM T", "CLUSTER_ID with its clauses", "10.1", "10.2"),
        ("SELECT FEATURE_VALUE(M, 1 USING *) INTO :X FROM T", "FEATURE_VALUE with its clauses", "10.1", "10.2"),
        ("SELECT XMLPARSE(DOCUMENT '<a/>') INTO :X FROM T", "XMLPARSE with its clauses", "10.1", "10.2"),
        ("SELECT XMLSERIALIZE(CONTENT A AS CLOB) INTO :X FROM T", "XMLSERIALIZE with its clauses", "10.1", "10.2"),
        ("SELECT XMLQUERY('/a' PASSING A RETURNING CONTENT) INTO :X FROM T", "XMLQUERY with its clauses", "10.1", "10.2"),
        ("DECLARE C CURSOR FOR SELECT X.B FROM T, XMLTABLE('/a' PASSING T.D COLUMNS B NUMBER PATH 'b') X", "XMLTABLE with its clauses", "10.1", "10.2"),
        ("SELECT COLLECT(A ORDER BY B) INTO :X FROM T", "COLLECT with its clauses", "10.2", "11.1"),
        ("SELECT XMLCAST(A AS NUMBER) INTO :X FROM T", "XMLCAST with its clauses", "10.2", "11.1"),
        ("SELECT A INTO :X FROM T WHERE XMLEXISTS('/a' PASSING B)", "XMLEXISTS", "10.2", "11.1"),
        ("SELECT PREDICTION_BOUNDS(M USING *) INTO :X FROM T", "PREDICTION_BOUNDS with its clauses", "10.2", "11.1"),
        ("DECLARE C CURSOR FOR SELECT LAG(A IGNORE NULLS) OVER (ORDER BY B) FROM T", "RESPECT NULLS and IGNORE NULLS", "11.1", "11.2"),
        ("SELECT A INTO :X FROM T ORDER BY A NULLS LAST", "NULLS FIRST and NULLS LAST", "8.1.5", "8.1.6"),
        ("SELECT A INTO :X FROM T ORDER BY A DESC NULLS FIRST", "NULLS FIRST and NULLS LAST", "8.1.5", "8.1.6"),
        ("DECLARE C CURSOR FOR SELECT FIRST_VALUE(A) RESPECT NULLS OVER (ORDER BY B) FROM T", "RESPECT NULLS and IGNORE NULLS", "11.1", "11.2"),
        ("DECLARE C CURSOR FOR SELECT NTH_VALUE(A, 2) FROM LAST OVER (ORDER BY B) FROM T", "RESPECT NULLS and IGNORE NULLS", "11.1", "11.2"),
        ("SELECT CLUSTER_DETAILS(M USING *) INTO :X FROM T", "CLUSTER_DETAILS with its clauses", "11.2", "12.1"),
        ("DECLARE C CURSOR FOR SELECT CLUSTER_ID(INTO 3 USING *) OVER () FROM T", "the analytic syntax of the data mining functions", "11.2", "12.1"),
        ("SELECT TO_NUMBER(A DEFAULT 0 ON CONVERSION ERROR) INTO :X FROM T", "DEFAULT ... ON CONVERSION ERROR", "12.1", "12.2"),
        ("SELECT CAST(A AS DATE, 'YYYYMMDD') INTO :X FROM T", "DEFAULT ... ON CONVERSION ERROR", "12.1", "12.2"),
        ("SELECT VALIDATE_CONVERSION(A AS NUMBER) INTO :X FROM T", "VALIDATE_CONVERSION with its clauses", "12.1", "12.2"),
        ("SELECT APPROX_MEDIAN(A DETERMINISTIC) INTO :X FROM T", "APPROX_MEDIAN with its clauses", "12.1", "12.2"),
        ("SELECT FEATURE_COMPARE(M USING 'a' AND USING 'b') INTO :X FROM T", "FEATURE_COMPARE with its clauses", "12.1", "12.2"),
        ("DECLARE C CURSOR FOR SELECT B, APPROX_RANK(PARTITION BY B ORDER BY APPROX_SUM(A) DESC) FROM T GROUP BY B", "APPROX_RANK with its clauses", "12.2", "18"),
        ("SELECT FROM_VECTOR(V RETURNING CLOB) INTO :X FROM T", "FROM_VECTOR with its clauses", "21", "23"),
        ("SELECT VECTOR_SERIALIZE(V RETURNING CLOB) INTO :X FROM T", "VECTOR_SERIALIZE with its clauses", "21", "23"),
        ("SELECT TIME_BUCKET(D, 'P1Y', E ON OVERFLOW ERROR) INTO :X FROM T", "TIME_BUCKET with its clauses", "21", "23"),
        ("DECLARE C CURSOR FOR SELECT * FROM GRAPHQL('q' PASSING A)", "GRAPHQL with its clauses", "23", "26"),
    ];
    for &(sql, what, before, since) in forms {
        let found = at(before, sql);
        let expected = format!("Pro*COBOL {before} does not have {what}");
        let came = format!(", which came with {since}, as the SQL of each version is that of the SQL Reference of its release (");
        if !(found.len() == 1 && found[0].starts_with(&expected) && found[0].contains(&came)) {
            failures.push(format!("{sql} at {before}: {found:?}"));
        }
        let found = at(since, sql);
        if !found.is_empty() {
            failures.push(format!("{sql} at {since}: {found:?}"));
        }
    }
    // The SQL macros, in the CREATE FUNCTION which a program can embed ("Creating Stored
    // Subprograms", 6-16 of the Programmer's Guide 19): SQL_MACRO (page 154 of chapter 13 of the
    // PL/SQL Language Reference 19), with SCALAR or TABLE (14-166 of 21).
    for (sql, what, before, since) in [
        ("CREATE FUNCTION F RETURN VARCHAR2 SQL_MACRO IS BEGIN RETURN 'SELECT 1 FROM DUAL'; END;", "SQL_MACRO of CREATE FUNCTION", "18", "19"),
        ("CREATE OR REPLACE FUNCTION F RETURN VARCHAR2 SQL_MACRO(SCALAR) IS BEGIN RETURN '1'; END;", "SQL_MACRO (SCALAR) and SQL_MACRO (TABLE)", "20", "21"),
    ] {
        let found = at(before, sql);
        let expected = format!("Pro*COBOL {before} does not have {what}");
        if !(found.len() == 1 && found[0].starts_with(&expected) && found[0].contains(&format!("which came with {since} (\"SQL_MACRO Clause\""))) {
            failures.push(format!("{sql} at {before}: {found:?}"));
        }
        let found = at(since, sql);
        if !found.is_empty() {
            failures.push(format!("{sql} at {since}: {found:?}"));
        }
    }
    // Not these forms: the FETCH of the precompiler, a subquery in DELETE and UPDATE, the QUALIFY
    // function of the analytic views (12.2).
    for sql in [
        "FETCH NEXT C INTO :X",
        "FETCH NEXT ROWSET FROM C FOR 10 ROWS INTO :X",
        "DELETE FROM T WHERE A IN (SELECT B FROM U)",
        "UPDATE T SET A = (SELECT B FROM U) RETURNING A INTO :X",
        "DECLARE C CURSOR FOR SELECT A FROM T WHERE QUALIFY(A, B) = 1",
    ] {
        let found = at("19", sql);
        if !found.is_empty() {
            failures.push(format!("{sql} at 19: {found:?}"));
        }
    }
    // Not reported, as they may be names (2026-12-19): calls with only expressions, which a function of
    // the user has the same (user_defined_function::= and "User-Defined Functions", 6-222 to 6-224 of
    // the SQL Reference 9.2); CONNECT_BY_ISLEAF and CONNECT_BY_ISCYCLE (10.1) and TRUE and FALSE as
    // values (23), which no list of reserved words before has (Appendix C, C-1 to C-4 of the SQL
    // Reference 9.2), so a column or a function without parameters (Name Precedence, 6-224); and a
    // call with a name of its own as a condition, from 23 on, where a function can give a BOOLEAN.
    // The precompiler takes them; the database tells whether the name is there.
    for (version, sql) in [
        ("9.2", "SELECT REGEXP_SUBSTR(A, 'x') INTO :X FROM T WHERE REGEXP_INSTR(A, 'x') > 0"),
        ("9.2", "SELECT REGEXP_LIKE(A, 'x') INTO :X FROM T"),
        ("11.1", "SELECT LISTAGG(A, ',') INTO :X FROM T"),
        ("11.2", "SELECT JSON_VALUE(B, '$.a') INTO :X FROM T"),
        ("12.1", "SELECT JSON_OBJECT('a', A) INTO :X FROM T WHERE JSON_ARRAY(A, B) IS NOT NULL"),
        ("21", "SELECT VECTOR_DISTANCE(A, B, COSINE) INTO :X FROM T"),
        ("9.2", "DECLARE C CURSOR FOR SELECT A, CONNECT_BY_ISLEAF, CONNECT_BY_ISCYCLE FROM T CONNECT BY PRIOR A = B"),
        ("21", "UPDATE T SET A = TRUE WHERE B = FALSE"),
        ("21", "INSERT INTO T (A) VALUES (TRUE)"),
        ("23", "SELECT A INTO :X FROM T WHERE F(A) AND B"),
        ("11.2", "SELECT A INTO :X FROM T WHERE B BETWEEN 1 AND C"),
        ("11.2", "SELECT A INTO :X FROM CONTAINERS WHERE B = CONTAINERS(1)"),
        ("11.2", "DECLARE C CURSOR FOR SELECT A FROM T START WITH B IS NULL CONNECT BY NOCYCLE PRIOR A = B"),
        ("11.2", "DELETE FROM T WHERE CURRENT OF C"),
        // The same functions with only expressions, which a function of the user can be.
        // The words of the conditions and of COLLATE as names, and LIKE, which each release has.
        ("8.0.5", "SELECT LIKEC, LIKE2, MEMBER, SUBMULTISET, NAN, T.COLLATE INTO :X, :X, :X, :X, :X, :X FROM T WHERE LIKE4 = MEMBER AND SUBMULTISET LIKE :X"),
        ("8.0.5", "SELECT A COLLATE INTO :X FROM T WHERE EMPTY IN (1, LIKEC) AND A LIKE LIKEC"),
        ("8.1.7", "SELECT EXTRACT(A, '/a') + TRANSLATE(A, 'a', 'b') + CHR(65) INTO :X FROM T"),
        ("9.0", "SELECT XMLELEMENT(A, B) INTO :X FROM T"),
        ("10.2", "SELECT COLLECT(A) INTO :X FROM T"),
        ("9.0", "DECLARE C CURSOR FOR SELECT FIRST_VALUE(A) OVER (ORDER BY B) FROM T"),
        ("11.1", "DECLARE C CURSOR FOR SELECT FIRST_VALUE(A IGNORE NULLS) OVER (ORDER BY B) FROM T"),
        // A table named FIRST after the call of a function.
        ("11.1", "SELECT MAX(A) INTO :X FROM FIRST"),
        ("12.1", "SELECT CAST(A AS DATE) INTO :X FROM T"),
        // GROUP BY by an alias or a position (23): the syntax of the older releases, a name or a
        // constant, which the database judges; by position only with group_by_position_enabled
        // ("Changes in This Release", p. ii, and "Restrictions on the GROUP BY Clause" of SELECT of the
        // SQL Language Reference 23ai).
        ("8.0.5", "DECLARE C CURSOR FOR SELECT A AS K, COUNT(*) FROM T GROUP BY K"),
        ("8.0.5", "DECLARE C CURSOR FOR SELECT A, COUNT(*) FROM T GROUP BY 1"),
    ] {
        let found = at(version, sql);
        if !found.is_empty() {
            failures.push(format!("{sql} at {version}: {found:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A function call in SQL can name a function of a schema or of a package: `payroll.tax_rate
/// (empno)` and `hr.employees.tax_rate (dependent, empno)@remote` (SQL Language Reference 23ai,
/// ch. 7 "About User-Defined Functions", p. 520). The formatter needs it for
/// `UTL_RAW.CAST_TO_RAW (DBMS_LOB.SUBSTR (C, 100, 1))` of tests/oracle/lobload.cbl.
#[test]
fn qualified_function_calls_in_sql() {
    let dialect = Dialect::from_name("IBM").unwrap().with_pro_cobol(Some(cobaltite_grammars::pro_cobol::LATEST)).unwrap();
    let config = ParserConfig { format: SourceFormat::FREE, dialect: Some(dialect), ..Default::default() };
    let sql = "SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(DBMS_LOB.SUBSTR(C, 100, 1))) INTO :X FROM T";
    let source = program("01 X PIC X(10).\n01 C PIC X(10).", &format!("EXEC SQL {sql} END-EXEC."));
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(r.valid, "{:?}", r.errors);
    fn skipped(tree: &Rc<Tree>) -> bool {
        (tree.is_node_named("unknown") && !tree.children().is_empty()) || tree.children().iter().any(skipped)
    }
    assert!(!r.tree.as_ref().is_some_and(skipped), "{}", r.to_xml(false));
}

/// The list of reserved words of PL/SQL 9.0.1 (appendix F of its User's Guide and Reference,
/// A89856-01) breaks off after TYPE, at "UI", in its HTML, its PDF and the copy of the Wayback
/// Machine; up to there it is that of 9.2 word for word, and the 21 words of 9.2 after TYPE, from
/// UID to ZONE, are in the lists of 8.1.6 and 9.2 both, so they are reserved in 9.0 too.
#[test]
fn reserved_words_of_plsql_9_0_1_after_type() {
    let strict = Some(Dialect::from_name("MF").unwrap().with_pro_cobol(Some("9.0")).unwrap());
    let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
    let source = program("01 X PIC X(10).", "EXEC SQL SELECT A INTO :X FROM ZONE END-EXEC.");
    let r = CobolParser::new(config).unwrap().parse_string(&source);
    let found: Vec<String> = r.warnings.iter().map(|w| w.text.clone()).collect();
    let expected = "ZONE: a reserved word of PL/SQL (appendix F of the PL/SQL User's Guide and Reference 9.0.1)";
    assert!(found.len() == 1 && found[0].starts_with(expected), "{found:?}");
}

/// OpenESQL: its keywords "cannot be used in the program for other purposes" (BKDBDBESQLS010 of
/// Visual COBOL 11.0); the list is that of HRDBRHESQL14, the words OpenESQL recognizes (130) and
/// those which the ODBC specification reserves (239), the same in 6.0, 10.0 and 11.0. With
/// `--strict` and `--sql openesql` they are reported as names in SQL, not as host variables, which
/// the pages themselves give such names (HRDBRHESQL0M, HRDBRHESQL0C, HRDBRHESQL27), nor in double
/// quotes. Other SQL goes to the ODBC driver (HRDBRHESQL0K, HRDBRHESQL11) and is not checked.
#[test]
fn reserved_words_of_open_esql() {
    use cobaltite_grammars::open_esql::{ODBC, OPENESQL};
    assert_eq!((OPENESQL.len(), ODBC.len()), (130, 239), "the two lists of HRDBRHESQL14");
    let at = |open_esql: bool, data: &str, sql: &str| -> Vec<String> {
        let strict = Some(Dialect::from_name("MF").unwrap().with_open_esql(open_esql));
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program(data, &format!("EXEC SQL {sql} END-EXEC."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    let x = "01 X PIC X(10).";
    let pages = "(HRDBRHESQL14 and BKDBDBESQLS010 of Visual COBOL 11.0).";
    let keyword = |sql: &str, word: &str| {
        let expected = format!("{word}: a keyword of OpenESQL, which it does not take as a name in SQL {pages}");
        assert_eq!(at(true, x, sql), [expected], "{sql}");
    };
    let odbc = |sql: &str, word: &str| {
        let expected = format!("{word}: reserved for ODBC function calls by the ODBC specification, so OpenESQL does not take it as a name in SQL {pages}");
        assert_eq!(at(true, x, sql), [expected], "{sql}");
    };
    let none = |data: &str, sql: &str| assert_eq!(at(true, data, sql), Vec::<String>::new(), "{sql}");
    // A cursor, a statement, a table and a column.
    keyword("DECLARE CURSORTYPE CURSOR FOR SELECT A FROM T", "CURSORTYPE");
    keyword("PREPARE QUERY FROM :X", "QUERY");
    keyword("EXECUTE QUERY", "QUERY");
    // The name of DESCRIBE, in both of its formats (HRDBRHESQL0C).
    keyword("DESCRIBE QUERY INTO :X", "QUERY");
    keyword("DESCRIBE SELECT LIST FOR QUERY INTO :X", "QUERY");
    keyword("SELECT A INTO :X FROM FETCHBUFFER", "FETCHBUFFER");
    odbc("SELECT A INTO :X FROM DOMAIN", "DOMAIN");
    odbc("UPDATE T SET ASSERTION = 1", "ASSERTION");
    odbc("INSERT INTO T (ASSERTION) VALUES (:X)", "ASSERTION");
    // In double quotes, and as host variables, as the pages have them.
    none(x, "SELECT A INTO :X FROM \"DOMAIN\"");
    none("01 STATEMENT PIC X(80).", "PREPARE stmt1 FROM :statement");
    none("01 HENV PIC S9(9) COMP-5.", "GET HENV INTO :HENV");
    // Without OpenESQL, nothing.
    assert_eq!(at(false, x, "SELECT A INTO :X FROM DOMAIN"), Vec::<String>::new());
}

/// OpenESQL: with `--strict` and `--sql openesql` what the grammar takes beyond the syntax
/// diagrams of the statements of 埋め込み SQL 文 (HRDBRHESQL25 of Visual COBOL 11.0) is reported,
/// where no other of those pages has it; the samples of each page are in the `flagged:` lines of
/// tests/diagrams/openesql. Here: what is said, and that the SQL which goes to the driver, as
/// CREATE TABLE, is not checked, nor anything without OpenESQL.
#[test]
fn syntax_of_open_esql() {
    let at = |open_esql: bool, sql: &str| -> Vec<String> {
        let strict = Some(Dialect::from_name("MF").unwrap().with_open_esql(open_esql));
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program("01 X PIC X(10).\n01 Y PIC X(10).", &format!("EXEC SQL {sql} END-EXEC."));
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    assert_eq!(at(true, "FETCH ABSOLUTE 2 C1 INTO :X"), ["ABSOLUTE 2: OpenESQL does not take this (HRDBRHESQL0I of Visual COBOL 11.0)."]);
    assert_eq!(at(true, "AT DB1 OPEN C1"), [format!(
        "AT in this statement: OpenESQL does not take this ({} of Visual COBOL 11.0).",
        "HRDBRHESQL05, HRDBRHESQL06, HRDBRHESQL08, HRDBRHESQL0A, HRDBRHESQL0B, HRDBRHESQL0I, HRDBRHESQL0K, \
         HRDBRHESQL0R, HRDBRHESQL0S, HRDBRHESQL0T, HRDBRHESQL10, HRDBRHESQL11, GUID-39A10776-1CF9-498F-8FD0-200901420695, \
         GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0, GUID-AA126AF6-2606-4761-BB75-556E77930D79, \
         GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4 and BKDBDBESQLS027"
    )]);
    // FROM :hvar after INTO :sqlda (HRDBRHESQL0M).
    assert_eq!(at(true, "PREPARE S1 INTO :Y FROM :X"), Vec::<String>::new());
    assert_eq!(at(true, "PREPARE S1 INTO :Y FROM 'SELECT A FROM T'"), ["FROM what is not a host variable: OpenESQL does not take this (HRDBRHESQL0M of Visual COBOL 11.0)."]);
    // What goes to the driver.
    assert_eq!(at(true, "CREATE TABLE T (A CHAR(1))"), Vec::<String>::new());
    assert_eq!(at(true, "DELETE FROM T WHERE A = 1"), Vec::<String>::new());
    // Without OpenESQL.
    assert_eq!(at(false, "FETCH ABSOLUTE 2 C1 INTO :X"), Vec::<String>::new());
}

/// The statements of other precompilers in OpenESQL (open_esql.rs, `elsewhere`): what only the
/// directive PROCOB takes, which needs DBMAN=ADO, for .NET (GUID-3492935C of Enterprise Developer
/// 7.0); ALLOCATE CURSOR and ASSOCIATE LOCATORS, only with DIALECT=MAINFRAME (GUID-9AF327F1,
/// GUID-CD58633C of Enterprise Developer 11.0); what no page has; and DECLARE TABLE and SELECT
/// where the preprocessor does not take them (COBES0115, HRDBRHSQLE0O; COBES0114, HRDBRHSQLE0N).
#[test]
fn other_precompilers_in_open_esql() {
    let at = |open_esql: bool, data: &str, statements: &str| -> Vec<String> {
        let strict = Some(Dialect::from_name("MF").unwrap().with_open_esql(open_esql));
        let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
        let source = program(&format!("01 X PIC X(10).\n01 Y PIC X(10).\n{data}"), statements);
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(r.valid, "{:?} in {}", r.errors, source);
        r.warnings.iter().map(|w| w.text.clone()).collect()
    };
    let one = |sql: &str, starts: &str, page: &str| {
        let said = at(true, "", &format!("EXEC SQL {sql} END-EXEC."));
        assert!(said.len() == 1 && said[0].starts_with(starts) && said[0].contains(page), "{sql}: {said:?}");
        assert_eq!(at(false, "", &format!("EXEC SQL {sql} END-EXEC.")), Vec::<String>::new(), "{sql} without OpenESQL");
    };
    let procob = "GUID-3492935C-7CBE-4055-A831-B2892E9EB056";
    one("VAR X IS STRING(10)", "VAR: OpenESQL takes this only with the directive PROCOB", procob);
    one("EXECUTE BEGIN NULL; END;", "a block of PL/SQL: OpenESQL takes this only with the directive PROCOB", procob);
    one("INSERT INTO T (A) VALUES ('A') RETURNING A INTO :X", "RETURNING: OpenESQL takes this only with the directive PROCOB", procob);
    one("FETCH C1 INTO X", "X, a host variable without its colon", procob);
    one("SELECT A INTO Y FROM T", "Y, a host variable without its colon", procob);
    one("CALL F1 (:X) INTO :Y", "INTO: OpenESQL takes this only with the directive PROCOB", procob);
    one("ALLOCATE C1 CURSOR FOR RESULT SET :X", "ALLOCATE CURSOR (GUID-9AF327F1-C887-4456-A51B-1D8A29DCAB41", "DIALECT=MAINFRAME");
    one("ASSOCIATE LOCATORS (:X) WITH PROCEDURE P1", "ASSOCIATE LOCATORS (GUID-CD58633C-DE16-46AC-8134-CF747A1AC6A0", "DIALECT=MAINFRAME");
    for (sql, what) in [
        ("TYPE X IS VARCHAR(10)", "TYPE"),
        ("ARRAYLEN X (Y)", "ARRAYLEN"),
        ("CONTEXT ALLOCATE :X", "CONTEXT"),
        ("ENABLE THREADS", "ENABLE THREADS"),
        ("ALLOCATE DESCRIPTOR 'D1'", "ALLOCATE DESCRIPTOR"),
        ("DEALLOCATE DESCRIPTOR 'D1'", "DEALLOCATE DESCRIPTOR"),
        ("GET DESCRIPTOR 'D1' :X = COUNT", "GET DESCRIPTOR"),
        ("SET DESCRIPTOR 'D1' COUNT = 1", "SET DESCRIPTOR"),
        ("LOB CLOSE :X", "LOB"),
        ("ALLOCATE :X", "ALLOCATE"),
        ("FREE :X", "FREE"),
    ] {
        one(sql, &format!("{what}: no page of OpenESQL has this statement"), "Enterprise Developer 2.3 to 12.0");
    }
    // WITH RETURN, for SQL CLR stored procedures with DIALECT=MAINFRAME (HRDBRHESQL08 of Enterprise
    // Developer 7.0 to 10.0), and EXEC ADO of ADO.NET (GUID-85E9CEC5 of Enterprise Developer 7.0).
    one("DECLARE C1 CURSOR WITH RETURN FOR SELECT A FROM T", "WITH RETURN: OpenESQL takes this only in a SQL CLR stored procedure", "HRDBRHESQL08 of Enterprise Developer 7.0 to 10.0");
    // The statement prefixes, only with DIALECT of Enterprise Developer (omn1742951800388,
    // pul1742952785439 of Enterprise Developer 12.0), which Visual COBOL 11.0 has not (HRDBRHSQLO03).
    for prefix in ["NOPLAN", "MAINFRAME", "NODIALECT"] {
        one(&format!("[{prefix}] DELETE FROM T WHERE A = 1"), &format!("[{prefix}]: a statement prefix, which OpenESQL takes only with the DIALECT directive"), "HRDBRHSQLO03");
    }
    let said = at(true, "", "EXEC SQL [NOPLAN][MAINFRAME] DELETE FROM T END-EXEC.");
    assert!(said.len() == 2 && said[1].starts_with("[MAINFRAME]: a statement prefix") && said[0].contains("omn1742951800388"), "{said:?}");
    let ado = "EXEC ADO UNBIND CONNECTION END-EXEC.";
    let said = at(true, "", ado);
    assert!(said.len() == 1 && said[0].starts_with("EXEC ADO: the embedded ADO statements are of ADO.NET") && said[0].contains("GUID-85E9CEC5"), "{said:?}");
    assert_eq!(at(false, "", ado), Vec::<String>::new());
    // SQL of the database goes to the driver, whose reference gives it (EXEC SQL 文, GUID-442862E5):
    // LOCK TABLE is in the SQL reference of XDB (HRQRRHSQLX3N), not of OpenESQL.
    assert_eq!(at(true, "", "EXEC SQL LOCK TABLE T IN SHARE MODE END-EXEC."), Vec::<String>::new());
    // DECLARE TABLE in working-storage, as MDCLGEN writes it, and SELECT in the procedure division.
    let table = "EXEC SQL DECLARE T TABLE (A CHAR(1)) END-EXEC.";
    assert_eq!(at(true, table, ""), Vec::<String>::new());
    let said = at(true, "", table);
    assert!(said.len() == 1 && said[0].starts_with("DECLARE TABLE in the procedure division") && said[0].contains("HRDBRHSQLE0O"), "{said:?}");
    assert_eq!(at(true, "", "EXEC SQL SELECT A INTO :Y FROM T END-EXEC."), Vec::<String>::new());
    let said = at(true, "EXEC SQL SELECT A INTO :Y FROM T END-EXEC.", "");
    assert!(said.len() == 1 && said[0].starts_with("SELECT outside the procedure division") && said[0].contains("HRDBRHSQLE0N"), "{said:?}");
    // Several queries in DECLARE CURSOR, each followed by ";", the last one too or not, are of the
    // native OpenESQL as well, not only of SQL CLR (GUID-F76DC9CA-C828-4E5F-AB0D-74D3E6675862, and the
    // text of HRDBRHESQL08, of Visual COBOL 11.0).
    for queries in ["SELECT A FROM T; SELECT B FROM T;", "SELECT A FROM T WHERE A = :X ; SELECT B FROM T FOR READ ONLY"] {
        assert_eq!(at(true, "", &format!("EXEC SQL DECLARE C1 CURSOR FOR {queries} END-EXEC.")), Vec::<String>::new(), "{queries}");
    }
}


/// A program prototype, `PROGRAM-ID. X IS PROTOTYPE.` (HRLHLHPDFX02, format 4): the books of Net Express 3.0 and 3.1 and of Server Express
/// 1.0, 2.0 and 2.2 SP1 do not have it, those from Net Express 4.0 and Server Express 4.0 SP1 on (level 12) do. The call prototype,
/// `IS EXTERNAL`, is in all of them.
#[test]
fn micro_focus_program_prototype_from_level_12_hrlhlhpdfx02() {
    let prototype = |phrase: &str| format!("PROGRAM-ID. PX {phrase}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\nEND PROGRAM PX.\n{}", program("01 A PIC X.", "DISPLAY A."));
    for level in ["MF:NE-3.0", "MF:NE-3.1", "MF:SX-2.0", "MF:SX-2.2"] {
        let r = parse(&prototype("IS PROTOTYPE"), level);
        assert!(!r.valid || !r.warnings.is_empty(), "{level}");
        assert_eq!(objections(&prototype("IS EXTERNAL"), level), [""; 0], "{level}");
    }
    for level in ["MF:NE-4.0", "MF:SX-4.0-SP1", "MF:LEVEL-16", "MF:LEVEL-19", "MF"] {
        for phrase in ["IS PROTOTYPE", "AS 'PY' IS PROTOTYPE", "IS EXTERNAL"] {
            assert_eq!(objections(&prototype(phrase), level), [""; 0], "{level} {phrase}");
        }
    }
}

/// The attribute clause of a parameter or of the returned item without AS (format 3 of the procedure
/// division header): the English pages of 11.0 and 12.0 draw it so (GUID-A39F9673), the pictures of 2.1
/// to 10.0 inside the AS phrase alone (HRLHLHDPF602). It is the clause, not two more parameters, and an
/// item can still have its first word as its name. BY OUTPUT takes an item of the linkage section
/// without AS from 2.1 on (HRLHLHDPF602, syntax rules for format 3).
#[test]
fn micro_focus_attribute_of_a_parameter_without_as_hrlhlhdpf602() {
    fn named(tree: &Rc<Tree>, name: &str) -> usize {
        usize::from(tree.is_node_named(name)) + tree.children().iter().map(|c| named(c, name)).sum::<usize>()
    }
    let source = |header: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P1.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\n01 B PIC X.\n01 CUSTOM-ATTRIBUTE PIC X.\nPROCEDURE DIVISION {header}.\nGOBACK.\n"
        )
    };
    for header in [
        "USING REFERENCE A CUSTOM-ATTRIBUTE IS C1",
        "USING BY VALUE A B CUSTOM-ATTRIBUTE IS C1",
        "USING BY OUTPUT A CUSTOM-ATTRIBUTE IS C1",
        "USING A RETURNING B CUSTOM-ATTRIBUTE IS C1",
        "GIVING B CUSTOM-ATTRIBUTE IS C1",
    ] {
        for level in ["MF:VC-11.0", "MF"] {
            let r = parse(&source(header), level);
            let tree = r.tree.as_ref().unwrap();
            assert!(r.valid && r.warnings.is_empty() && skipped(tree) == 0, "{level}: {header}");
            assert_eq!(named(tree, "attributeClause"), 1, "{level}: {header}");
        }
        for level in ["MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18", "MF:LEVEL-19", "MF:LEVEL-20", "MF:LEVEL-21", "MF:LEVEL-22", "MF:VC-10.0"] {
            let r = parse(&source(header), level);
            assert!(!r.valid || !r.warnings.is_empty() || r.tree.as_ref().is_some_and(|t| skipped(t) > 0), "{level}: {header}");
        }
    }
    for level in ["MF:LEVEL-16", "MF:LEVEL-19", "MF"] {
        let r = parse(&source("USING BY OUTPUT A B"), level);
        let tree = r.tree.as_ref().unwrap();
        assert!(r.valid && r.warnings.is_empty() && skipped(tree) == 0, "{level}");
        assert_eq!((named(tree, "byOutput"), named(tree, "byReference")), (1, 0), "{level}");
        let r = parse(&source("USING A CUSTOM-ATTRIBUTE B"), level);
        assert!(r.valid && r.warnings.is_empty(), "{level}");
        assert_eq!(named(r.tree.as_ref().unwrap(), "attributeClause"), 0, "{level}");
    }
}

/// Native syntax of 5.0 (level 20) and 7.0 (level 21) which the pictures before do not draw: strict mode reports it at
/// each level before, those of level 12 too. From 20: NOT ON SIZE ERROR before ON SIZE ERROR in COMPUTE
/// (HRLHLHPDF816IMG; lrpdf816 of 2.1 to 4.0 has one order), ADDRESS without OF in GOBACK (HRLHLHPDF912IMG; lrpdf912 of
/// 2.1 to 4.0 and lhpdf912 of Net Express 5.1 underline OF), identifier-8 of SUPPRESS without WHEN in XML GENERATE (the
/// rules of HRLHLHPDFC0G from 5.0), STATIC and VOLATILE of a file (HRLHLHPDF301IMG; lrpdf301 has neither), OR after
/// BEFORE and AFTER of INSPECT (HRLHLHPDF90C draws it from 7.0, and one operand in HRLHLHPDF917IMG to 920IMG of 3.0 to
/// 6.0; but 5.0 and 6.0 have the message COBCH0753, "OR phrase in INSPECT BEFORE/AFTER", HRERRHSERRJG).
#[test]
fn micro_focus_syntax_of_levels_20_and_21() {
    let mf = Dialect::from_name("MF").unwrap();
    let name = |d: &Dialect| d.version.unwrap().to_string();
    // The versions of level 16 to `level`; before 16 other marks report some of these statements anyhow.
    let before = |level: u32| -> Vec<String> {
        mf.all_versions().filter(|d| (16..level).contains(&d.micro_focus_level().unwrap())).map(|d| name(&d)).collect()
    };
    let from_16 = before(u32::MAX);
    let data = "01 G. 05 A PIC X(9). 01 X PIC X(99). 01 N PIC 9(4). 01 P POINTER.";
    let reported = |statement: &str| -> Vec<String> {
        versions("MF", data, statement).into_iter().filter(|v| from_16.contains(v)).collect()
    };
    for (statement, level) in [
        ("COMPUTE N = 1 NOT ON SIZE ERROR DISPLAY A ON SIZE ERROR DISPLAY X END-COMPUTE.", 20),
        ("GOBACK GIVING ADDRESS A.", 20),
        ("GOBACK RETURNING ADDRESS A.", 20),
        ("XML GENERATE X FROM G SUPPRESS A.", 20),
        ("INSPECT A TALLYING N FOR CHARACTERS BEFORE \"A\" OR \"B\".", 20),
        ("INSPECT A TALLYING N FOR ALL \"C\" AFTER INITIAL \"A\" OR \"B\" REPLACING ALL \"D\" BY \"E\".", 20),
        ("INSPECT A REPLACING ALL \"C\" BY \"D\" BEFORE X OR \"B\" OR \"E\".", 20),
        ("INSPECT A CONVERTING \"C\" TO \"D\" AFTER \"A\" OR \"B\".", 20),
    ] {
        assert_eq!(reported(statement), before(level), "{statement}");
        assert_ne!(objections(&program(data, statement), "MF:LEVEL-12"), [""; 0], "MF:LEVEL-12: {statement}");
    }
    // What the pictures before have stays at every level.
    for statement in [
        "COMPUTE N = 1 ON SIZE ERROR DISPLAY A NOT ON SIZE ERROR DISPLAY X END-COMPUTE.",
        "COMPUTE N = 1 NOT ON SIZE ERROR DISPLAY A END-COMPUTE.",
        "GOBACK GIVING ADDRESS OF A.",
        "GOBACK GIVING N.",
        "INSPECT A TALLYING N FOR CHARACTERS BEFORE \"A\".",
        "INSPECT A REPLACING ALL \"C\" BY \"D\" AFTER INITIAL X.",
        // CHANGED and NAMED can both be omitted (syntax rules of HRLHLHPDF906, 2.1 to 11.0).
        "EXHIBIT A.",
        // The standard of 1985 (HRLHLHNOTN).
        "ADD 1 N GIVING N.",
        // A function is used in an arithmetic expression (HRLHLHPDF792).
        "COMPUTE N = FUNCTION RANDOM.",
        // A boolean literal is a literal (HRLHLHPDF40G).
        "EVALUATE A WHEN B\"1\" DISPLAY A END-EVALUATE.",
    ] {
        assert_eq!(reported(statement), Vec::<String>::new(), "{statement}");
    }
    // SUPPRESS itself is of 2.2 Update 2 (level 18; Cumulative Changes 12.0, p. 84).
    assert_eq!(reported("XML GENERATE X FROM G SUPPRESS A WHEN SPACE."), before(18));
    // A file description.
    let file = |clause: &str| {
        format!(
            "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL.\n\
             SELECT F ASSIGN TO \"f\".\nDATA DIVISION. FILE SECTION. FD F {clause}. 01 R PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
        )
    };
    for clause in ["STATIC", "VOLATILE", "IS EXTERNAL"] {
        let reported: Vec<String> =
            mf.all_versions().filter(|d| !objections(&file(clause), &d.full_name()).is_empty()).map(|d| name(&d)).filter(|v| from_16.contains(v)).collect();
        assert_eq!(reported, if clause == "IS EXTERNAL" { vec![] } else { before(20) }, "{clause}");
    }
}

/// The words which follow PROPERTY and EVENT of a field in managed COBOL are its phrases, not the name of a
/// type: AS (GUID-AD6B1202 of 2.1 on: `property as "Field1"`), FINAL, OVERRIDE, REDEFINE and FOR (the same
/// page of 2.3 Update 2 on), ABSTRACT (GUID-718D1097 of 12.0). NULLABLE belongs to the type before it
/// (GUID-40C97453 of 6.0 on).
#[test]
fn micro_focus_phrases_of_a_field_are_no_types() {
    let class = |member: &str| format!("CLASS-ID. C1.\n{member}\nEND CLASS C1.\n");
    let counts = |source: &str, dialect: &str, names: &[&str]| -> Vec<usize> {
        let r = parse(source, dialect);
        assert!(r.valid, "{dialect}: {source}\n{:?}", r.errors);
        let tree = r.tree.unwrap();
        assert_eq!(skipped(&tree), 0, "{dialect}: {source}");
        names.iter().map(|n| nodes_named(&tree, n)).collect()
    };
    let clauses = ["propertyClause", "eventClause", "usageClause", "typeNameTypeClause", "nullableType"];
    for phrases in [
        "",
        " AS \"Property1\"",
        " AS \"Property1\" FOR MyInterface1",
        " AS \"Property1\" OVERRIDE",
        " NO SET",
        " WITH NO GET FINAL",
        " FINAL",
        " OVERRIDE",
        " REDEFINE",
        " FOR TYPE MyInterface2",
        " FINAL ABSTRACT",
        " NO SET REDEFINE ABSTRACT",
        " FOR MyInterface1 ABSTRACT",
    ] {
        for rest in ["", " PUBLIC", " VALUE \"P1 in b\"", " ATTRIBUTE XmlAttribute(\"UpperB\")"] {
            let source = class(&format!("01 P1 STRING PROPERTY{phrases}{rest}."));
            assert_eq!(counts(&source, "MF", &clauses), [1, 0, 1, 0, 0], "{source}");
        }
    }
    for phrases in ["", " FOR MyInterface1", " FINAL", " OVERRIDE", " REDEFINE", " OVERRIDE ABSTRACT"] {
        let source = class(&format!("01 ChangeEvent TYPE ChangeDelegate EVENT{phrases} PUBLIC."));
        assert_eq!(counts(&source, "MF", &clauses), [0, 1, 0, 1, 0], "{source}");
    }
    for data in ["01 N BINARY-LONG NULLABLE.", "01 N TYPE T1 NULLABLE.", "01 N BINARY-LONG NULLABLE PROPERTY.", "01 N BINARY-LONG NULLABLE VALUE 1."] {
        let (property, of_type) = (usize::from(data.contains("PROPERTY")), usize::from(data.contains("TYPE")));
        assert_eq!(counts(&class(data), "MF", &clauses), [property, 0, 1 - of_type, of_type, 1], "{data}");
    }
    // In a method: the type of a parameter; before AS the word is the name of the next one, as it is no
    // reserved word before 6.0.
    let method = |parameters: &str| class(&format!("METHOD-ID M1 ({parameters}).\nGOBACK.\nEND METHOD."));
    let of_method = ["formalParameter", "nullableType"];
    assert_eq!(counts(&method("A AS BINARY-LONG NULLABLE B AS STRING"), "MF", &of_method), [2, 1]);
    assert_eq!(counts(&method("A AS BINARY-LONG NULLABLE AS STRING"), "MF:VC-5.0", &of_method), [2, 0]);
}

/// FINAL of the PROPERTY clause is of the standard, and its IS an optional word (13.16.40 PROPERTY clause, p. 337 of the
/// Final Committee Draft of 2001 of ISO/IEC 1989:2002): strict mode does not report it there, with or without IS. The
/// other phrases after PROPERTY are of Micro Focus alone (GUID-AD6B1202).
#[test]
fn iso_property_final() {
    let class = |phrases: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nCLASS-ID. C1.\nIDENTIFICATION DIVISION.\nOBJECT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 P1 PIC X(9) PROPERTY{phrases}.\nEND OBJECT.\nEND CLASS C1.\n"
        )
    };
    for dialect in ["ISO:2002", "ISO:2014", "ISO"] {
        for phrases in ["", " FINAL", " IS FINAL", " WITH NO SET FINAL", " NO GET IS FINAL"] {
            let source = class(phrases);
            let r = parse(&source, dialect);
            assert!(r.valid, "{dialect}: {source}\n{:?}", r.errors);
            assert_eq!(objections(&source, dialect), [""; 0], "{dialect}: {source}");
            assert_eq!(nodes_named(r.tree.as_ref().unwrap(), "propertyClause"), 1, "{dialect}: {source}");
        }
        assert_ne!(objections(&class(" OVERRIDE"), dialect), [""; 0], "{dialect}");
    }
}

/// Micro Focus syntax by the product whose page has it, where the level does not tell (11.0 and 12.0 are level 24,
/// 6.0 and 7.0 level 21, 2.2 Update 2 to 2.3 Update 2 level 18), and managed syntax before the first version which
/// draws it: strict mode reports it at each version from 2.1 on whose pages do not have it.
/// - From 2.3 Update 2: FINAL, OVERRIDE, REDEFINE and FOR of a property or an event (GUID-AD6B1202).
/// - From 4.0: ITERATOR-ID SELF (the example of 4.0 to 11.0 in GUID-A1AEE158).
/// - From 6.0: NULLABLE (GUID-40C97453; reserved from 6.0, HRLHLHARES01U005).
/// - From 7.0: PERFORM VARYING AUTO (the example of 7.0 to 11.0 in GUID-F371F594, that of Visual COBOL 8.0 in
///   GUID-6F526207), AS FIXED LENGTH of CALL (the rules of HRLHLHPDF804).
/// - 9.0, 11.0 and 12.0: AUTO after USING, a literal after THROUGH, more than one item after USING, UNTIL EXIT (GUID-0A827FF0;
///   GUID-4FAFD785, GUID-1C3D56C7).
/// - 9.0 and 12.0: an arithmetic expression after SIZE of TABLE OF (GUID-CF0C407E of GUID-CF8F85BD; GUID-0B8BD1F7 of the
///   others has an integer literal or identifier).
/// - 12.0 alone: ABSTRACT after those phrases of a property (GUID-718D1097), EXTENSION of an iterator (GUID-CCCCC604),
///   TYPE TO (GUID-BAE7479C), NOT INSTANCE OF and NOT CONTAINS (GUID-8A3CA9A1), arguments 2 and 3 of ULENGTH
///   (GUID-089C6A29 of 11.0 draws one), CONSTANT in ENTRY (HRLHLHPDF902IMG), SET
///   LENGTH OF UP BY (HRLHLHPDFC03), COUNT BYTES and COUNT CHARACTERS of JSON GENERATE, and control literals.
#[test]
fn micro_focus_syntax_by_product() {
    let all = ["VC-2.1", "VC-2.2", "VC-2.2-U1", "VC-2.2-U2", "VC-2.3", "VC-2.3-U1", "VC-2.3-U2", "VC-3.0", "VC-4.0", "VC-5.0", "VC-6.0", "VC-7.0", "VC-8.0", "VC-9.0", "VC-10.0", "VC-11.0", "VC-12.0"];
    let from = |first: &str| all[all.iter().position(|v| *v == first).unwrap()..].to_vec();
    let class = |member: &str| format!("CLASS-ID. C1.\n{member}\nEND CLASS C1.\n");
    let statement = |text: &str| program("01 A PIC X(9). 01 N PIC 9(4). 01 G. 05 F PIC X. 01 T USAGE OBJECT.", text);
    let in_method = |text: &str| class(&format!("METHOD-ID M1.\nLOCAL-STORAGE SECTION.\n01 A STRING.\n01 I BINARY-LONG.\n01 L OBJECT.\nPROCEDURE DIVISION.\n{text}\nEND METHOD."));
    let nine = vec!["VC-9.0", "VC-11.0", "VC-12.0"];
    let last = vec!["VC-12.0"];
    for (source, with) in [
        (class("01 P1 STRING PROPERTY OVERRIDE."), from("VC-2.3-U2")),
        (class("01 P1 STRING PROPERTY AS \"Q\" FINAL."), from("VC-2.3-U2")),
        (class("01 P1 STRING PROPERTY FOR I1."), from("VC-2.3-U2")),
        (class("01 E1 TYPE D1 EVENT REDEFINE."), from("VC-2.3-U2")),
        (class("01 P1 STRING PROPERTY OVERRIDE ABSTRACT."), last.clone()),
        (class("01 N BINARY-LONG NULLABLE."), from("VC-6.0")),
        (class("ITERATOR-ID SELF YIELDING R AS STRING.\nGOBACK.\nEND ITERATOR."), from("VC-4.0")),
        (class("ITERATOR-ID I1 YIELDING R AS STRING STATIC EXTENSION.\nGOBACK.\nEND ITERATOR."), last.clone()),
        (in_method("PERFORM VARYING AUTO C THROUGH A\nCONTINUE\nEND-PERFORM."), from("VC-7.0")),
        (in_method("PERFORM USING AUTO X = \"a\"\nCONTINUE\nEND-PERFORM."), nine.clone()),
        (in_method("PERFORM VARYING A THROUGH \"abc\"\nCONTINUE\nEND-PERFORM."), nine.clone()),
        (in_method("PERFORM USING X AS STRING = \"a\" Y AS STRING = \"b\"\nCONTINUE\nEND-PERFORM."), nine.clone()),
        (in_method("PERFORM VARYING I FROM 1 BY 1 UNTIL EXIT\nEXIT PERFORM\nEND-PERFORM."), nine.clone()),
        (in_method("SET L TO TABLE OF BINARY-LONG SIZE (I + 1)."), vec!["VC-9.0", "VC-12.0"]),
        (in_method("IF L IS NOT INSTANCE OF TYPE C1 CONTINUE END-IF."), last.clone()),
        (in_method("IF A NOT CONTAINS \"a\" CONTINUE END-IF."), last.clone()),
        (program("01 T1 IS TYPEDEF PIC X. 01 B TYPE TO T1.", "CONTINUE."), last.clone()),
        (statement("ENTRY \"E\" USING BY REFERENCE A CONSTANT."), last.clone()),
        (statement("CALL \"X\" USING BY REFERENCE A AS FIXED LENGTH 4."), from("VC-7.0")),
        (statement("CALL \"X\" USING BY CONTENT A AS FIXED LENGTH 4."), from("VC-7.0")),
        (statement("SET LENGTH OF A UP BY 1."), last.clone()),
        (statement("SET SIZE OF A DOWN BY N."), last.clone()),
        (statement("JSON GENERATE A FROM G COUNT BYTES IN N."), last.clone()),
        (statement("JSON GENERATE A FROM G COUNT CHARACTERS IN N."), last.clone()),
        (statement("COMPUTE N = FUNCTION ULENGTH(A 1 2)."), last.clone()),
        (statement("MOVE C\"a\\n\" TO A."), last.clone()),
        // Products of one level, where only the newer has the page.
        // Named arguments, optional parameters (Cumulative Changes 12.0, p. 92) and PERFORM USING (COBCH1660,
        // GUID-2AE60433 of 2.2): 2.2, not 2.1.
        (in_method("INVOKE SELF::M2(PARAMETER X = 1)"), from("VC-2.2")),
        (class("METHOD-ID M1.\nPROCEDURE DIVISION USING BY VALUE P AS BINARY-LONG = 1.\nGOBACK.\nEND METHOD."), from("VC-2.2")),
        (in_method("PERFORM USING X AS STRING = \"a\"\nCONTINUE\nEND-PERFORM."), from("VC-2.2")),
        // 2.3, not 2.2 Update 2: SERIALIZABLE (GUID-FCE41781), ATTRIBUTE-ID (Cumulative Changes 12.0, p. 81), a constant without a type and a value
        // (GUID-AD6B1202), = in SET (GUID-EB68BB01), [ANY] (p. 81), the phrases of DELETE after a literal key
        // (GUID-D45B9275) and the number of bytes after BINARY (GUID-19C46888).
        ("CLASS-ID C1 SERIALIZABLE.\nEND CLASS C1.\n".to_string(), from("VC-2.3")),
        ("ATTRIBUTE-ID AT1.\nEND ATTRIBUTE.\n".to_string(), from("VC-2.3")),
        (class("78 K1 PUBLIC."), from("VC-2.3")),
        (in_method("SET A = \"a\"."), from("VC-2.3")),
        (in_method("SET L TO TYPE OF List[ANY]."), from("VC-2.3")),
        (in_method("DELETE L KEY \"K\" NOT INVALID KEY CONTINUE END-DELETE."), from("VC-2.3")),
        (program("01 X1 USAGE BINARY (2).", "CONTINUE."), from("VC-2.3")),
        // 2.3 Update 1, not 2.3: VOLATILE and generic iterators (Cumulative Changes 12.0, p. 75).
        (program("01 V PIC X VOLATILE.", "CONTINUE."), from("VC-2.3-U1")),
        (class("ITERATOR-ID I1 YIELDING R AS T USING T.\nGOBACK.\nEND ITERATOR."), from("VC-2.3-U1")),
        // 4.0, not 3.0: format 6 of ACCEPT, the phrases of CHAIN (HRLHLHPDF806), ADDRESS OF before UP (HRLHLHPDFC11IMG),
        // the number of bytes after COMPUTATIONAL (GUID-2A637728), LENGTH without OF in INVOKE (HRLHLHPDF922IMG) and
        // identifiers among the values of SET CONTENT (GUID-924AD690).
        (statement("ACCEPT A FROM ENVIRONMENT A."), from("VC-4.0")),
        (statement("CHAIN \"P2\" ON EXCEPTION CONTINUE END-CHAIN."), from("VC-4.0")),
        (statement("SET ADDRESS OF G UP BY 2."), from("VC-4.0")),
        (program("01 X1 USAGE COMPUTATIONAL (2).", "CONTINUE."), from("VC-4.0")),
        (statement("INVOKE T \"M\" USING VALUE LENGTH A."), from("VC-4.0")),
        (in_method("SET CONTENT OF L TO (1 A)."), from("VC-4.0")),
        // 7.0, not 6.0: DYNAMIC LENGTH with format 22 of SET (Cumulative Changes 12.0, p. 45; HRLHLHPDFC03) and two functions of
        // dates (p. 45).
        (program("01 D PIC X DYNAMIC LENGTH LIMIT 20.", "CONTINUE."), from("VC-7.0")),
        (statement("SET LENGTH OF A TO 5."), from("VC-7.0")),
        (statement("MOVE FUNCTION TEST-DATE-YYYYMMDD(N) TO N."), from("VC-7.0")),
        (statement("MOVE FUNCTION TEST-DAY-YYYYDDD(N) TO N."), from("VC-7.0")),
        // 9.0, not 8.0: COUNT IN of OCCURS (HRLHLHPDF40F). CONTENT-OF (GUID-1DA1E20E) and parameterized sections
        // (GUID-B01D26E1, GUID-BDFEB990) are not in 10.0 either.
        (program("01 C PIC 9(4). 01 T1. 05 E PIC X OCCURS 5 TIMES COUNT IN C.", "CONTINUE."), from("VC-9.0")),
        (statement("MOVE FUNCTION CONTENT-OF(A) TO A."), nine.clone()),
        (program("01 N BINARY-LONG.", "GOBACK.\nADDS SECTION (P1 AS BINARY-LONG) RETURNING R AS BINARY-LONG.\nMOVE P1 TO R.").replace("MAIN.\n", "MAIN SECTION.\n"), nine.clone()),
        (statement("PERFORM ADDS(1 2) RETURNING N."), nine.clone()),
    ] {
        let clean = |version: &str| {
            let r = parse(&source, &format!("MF:{version}"));
            r.valid && r.warnings.is_empty() && skipped(r.tree.as_ref().unwrap()) == 0
        };
        assert_eq!(all.iter().copied().filter(|v| clean(v)).collect::<Vec<_>>(), with, "{source}");
    }
    // The examples of the pages themselves: GUID-F371F594 of 7.0 to 11.0, whose program leaves out the header of the
    // procedure division (HRLHLHPDF601 has it after PROGRAM-ID), and GUID-6F526207 of Visual COBOL 8.0, which
    // misprints END-PERFORM as "end perform"; and
    // what the rules of HRLHLHPDF804 of 7.0 to 11.0 ask of AS FIXED LENGTH, a dynamic-length elementary item.
    for source in [
        "enum-id E1.\n78 #Zero.\n78 One.\nend enum.\nprogram-id x.\nprocedure division.\n    display type E1::Zero\n    display type E1::One\n    \
         perform varying auto e through type E1::values\n        display e\n    end-perform\nend program x.\n".to_string(),
        "class-id synchronization public.\n01 _items list[string].\nmethod-id addItemsSafe (items as string occurs any).\n    \
         sync on self\n        perform varying auto item thru items\n            write _items from item\n        end-perform\n    \
         end-sync\nend method.\nend class.\n".to_string(),
        program("01 D PIC X DYNAMIC LENGTH LIMIT 20.", "CALL \"X\" USING BY REFERENCE D AS FIXED LENGTH 10."),
    ] {
        for version in ["VC-7.0", "VC-8.0", "VC-10.0", "VC-11.0"] {
            let dialect = format!("MF:{version}");
            let r = parse(&source, &dialect);
            assert!(r.valid, "{version}: {source}\n{:?}", r.errors);
            assert_eq!(objections(&source, &dialect), [""; 0], "{version}: {source}");
            assert_eq!(skipped(r.tree.as_ref().unwrap()), 0, "{version}: {source}");
        }
    }
    // What the same pages have at every version stays.
    for source in [
        class("01 P1 STRING PROPERTY AS \"Q\" NO SET."),
        class("01 E1 TYPE D1 EVENT."),
        // HRLHLHCPRO01U944 of the English 2.1 has them, though the list of changes names them under 2.2 (p. 92).
        // GUID-AD6B1202 of 2.1 on: a constructor without the header of the procedure division.
        class("METHOD-ID NEW.\nDISPLAY \"S1\".\nEND METHOD."),
        in_method("ATTACH METHOD L::M2 TO I."),
        in_method("DETACH METHOD L::M2 FROM I."),
        in_method("INVOKE RUN L(1)."),
        in_method("SET L TO L + METHOD L::M2."),
        in_method("SET L TO TABLE OF BINARY-LONG SIZE (I)."),
    ] {
        for version in all {
            assert_eq!(objections(&source, &format!("MF:{version}")), [""; 0], "{version}: {source}");
        }
    }
}

/// TIMEOUT and TIME-OUT as names of items, where a phrase could begin with them: DISPLAY A TIMEOUT shows two items, and
/// ACCEPT TIMEOUT reads one. They are reserved from level 7 of Micro Focus on (language-reference-83 of COBOL for UNIX
/// 5.0); IBM has neither, and GnuCOBOL reserves TIMEOUT alone.
#[test]
fn time_out_as_a_name_language_reference_83() {
    for (dialect, reserved) in [("MF:LEVEL-6", &[][..]), ("MF:LEVEL-7", &["TIMEOUT", "TIME-OUT"][..]), ("MF", &["TIMEOUT", "TIME-OUT"]), ("IBM", &[]), ("GC", &["TIMEOUT"])] {
        for word in ["TIMEOUT", "TIME-OUT"] {
            let source = program(&format!("01 A PIC X. 01 {word} PIC X."), &format!("DISPLAY A {word}. DISPLAY {word}. ACCEPT {word}. STOP RUN."));
            let d = Dialect::from_name(dialect);
            let config = ParserConfig { format: SourceFormat::FREE, dialect: d, strict: d, ..Default::default() };
            let results = CobolParser::new(config).unwrap().parse_string(&source);
            assert!(results.valid, "{dialect} {word}: {:?}", results.errors);
            let objects = results.warnings.iter().any(|w| w.text.contains(&format!("{word} is a reserved word of ")));
            assert_eq!(objects, reserved.contains(&word), "{dialect} {word}: {:?}", results.warnings);
            if !reserved.contains(&word) {
                assert!(results.warnings.is_empty(), "{dialect} {word}: {:?}", results.warnings);
                // Each of the four is the name, and not a phrase. For cobc 3.2 TIME-OUT is a keyword anywhere in ACCEPT (gnucobol_words.rs).
                assert_eq!(names(&results.tree.unwrap(), word), if dialect == "GC" { 3 } else { 4 }, "{dialect} {word}");
            }
        }
    }
}

/// A comma with a space behind it is a separator and ends a picture (HRLHLHCLANU904; Enterprise COBOL 6.4 Language Reference, pp. 50 and
/// 736); for GnuCOBOL as measured with cobc 3.2 (design/probes/comma-after-picture/cobc-3.2.txt). Before the period of the entry the
/// symbol stays for IBM (p. 794), ISO from 2002 on and Hitachi.
#[test]
fn a_comma_ends_a_picture_hrlhlhclanu904() {
    fn all(tree: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
        for c in tree.children() {
            if c.is_node_named(name) {
                out.push(c.clone());
            }
            all(&c, name, out);
        }
    }
    let text = |n: &Rc<Tree>| n.tokens_after_preprocessing().iter().map(|t| t.text()).collect::<String>().trim().to_string();
    let below = |r: &ParseResults, name: &str| {
        let mut found = Vec::new();
        all(r.tree.as_ref().unwrap(), name, &mut found);
        found.iter().map(text).collect::<Vec<_>>()
    };
    let read = |source: &str, dialect: &str, config: ParserConfig| {
        let d = (!dialect.is_empty()).then(|| Dialect::from_name(dialect).unwrap());
        let results = CobolParser::new(ParserConfig { dialect: d, ..config }).unwrap().parse_string(source);
        assert!(results.valid, "{dialect}: {:?}\n{source}", results.errors);
        results
    };
    let free = || ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let picture = |entry: &str, dialect: &str| below(&read(&program(&format!("01 X PIC {entry}\n01 Y PIC A."), "STOP RUN."), dialect, free()), "pictureString").remove(0);

    let every = ["", "MF", "IBM", "ILE", "GC", "ISO:1985", "ISO:2002", "ISO:2014", "RM", "ACU", "FUJITSU", "HITACHI", "TANDEM"];
    for dialect in every {
        for entry in ["99, VALUE 5.", "99; VALUE 5.", "99;VALUE 5.", "99,\tVALUE 5.", "99,\nVALUE 5.", "99,*> text\nVALUE 5.", "99 , VALUE 5.", "99 VALUE 5.", "99."] {
            assert_eq!(picture(entry, dialect), "99", "{dialect} {entry:?}");
        }
        assert_eq!([picture("99,.", dialect), picture("99..", dialect), picture("9,999.", dialect), picture("99,,.", dialect)], ["99,", "99.", "9,999", "99,,"], "{dialect}");
        // Spaces, the end of a line or a comment before the period of the entry.
        let stays = matches!(dialect, "IBM" | "HITACHI" | "ISO:2002" | "ISO:2014");
        for behind in [" .", "\n.", " *> text\n."] {
            let expected = if stays { ["99,", "99."] } else { ["99", "99"] };
            assert_eq!([picture(&format!("99,{behind}"), dialect), picture(&format!("99.{behind}"), dialect)], expected, "{dialect} {behind:?}");
        }
    }
    for dialect in ["", "MF", "IBM", "TANDEM", "GC"] {
        let of = |others: &'static str, gnucobol: &'static str| if dialect == "GC" { gnucobol } else { others };
        for (entry, expected) in [
            ("9,999,, VALUE ZERO.", of("9,999,", "9,999")),
            ("9,999,,, VALUE ZERO.", of("9,999,,", "9,999,")),
            ("99,; VALUE \"12,\".", of("99,", "99")),
            ("9,999,,; VALUE ZERO.", of("9,999,,", "9,999,")),
            ("99.,; VALUE \"12.\".", of("99.,", "99.")),
        ] {
            assert_eq!(picture(entry, dialect), expected, "{dialect} {entry}");
        }
        // The period behind the picture ends the entry for GnuCOBOL.
        let rest = if dialect == "GC" { "" } else { " VALUE \"12.\"." };
        assert_eq!([picture(&format!("99.;{rest}"), dialect), picture(&format!("99.,{rest}"), dialect)], [of("99.", "99"), of("99.", "99")], "{dialect}");
    }
    for dialect in ["MF", "IBM"] {
        assert_eq!([picture("99\u{3000}VALUE 5.", dialect), picture("99,\u{3000}VALUE 5.", dialect)], ["99", "99"], "{dialect}");
    }
    assert!(picture("99,\u{3000}VALUE 5.", "GC").starts_with("99,\u{3000}"));

    // Fixed format: the comma in column 72.
    let fixed = |lines: &[&str]| {
        let entry = "       01 X PIC";
        let first = format!("{entry}{}9(1),{}", " ".repeat(72 - entry.len() - 5), lines[0]);
        let source = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{first}\n{}\n       PROCEDURE DIVISION.\n           STOP RUN.\n", lines[1]);
        below(&read(&source, "MF", ParserConfig { format: SourceFormat::FIXED, ..Default::default() }), "pictureString").remove(0)
    };
    assert_eq!(fixed(&["", "           VALUE 5."]), "9(1)");
    assert_eq!(fixed(&["XYZ", "           VALUE 5."]), "9(1)");
    assert!(fixed(&["", "      -    999 VALUE \"1,234\"."]).replace(['\n', ' ', '-'], "").ends_with("9(1),999"));

    // The words behind it stay in the clause, and a comma before it is none of it.
    let clause = |entry: &str, dialect: &str| below(&read(&program(entry, "STOP RUN."), dialect, free()), "pictureClause").remove(0);
    assert_eq!(clause("01 X PIC X(5), VARYING.", ""), "PIC X(5), VARYING");
    assert_eq!(clause("01 N PIC IS, 99, VALUE 5.", "MF"), "PIC IS, 99");
    let results = read(&program("01 X PIC L(10), DEPENDING ON N.\n01 N PIC 99.", "STOP RUN."), "GC", free());
    assert_eq!(below(&results, "pictureClause")[0], "PIC L(10), DEPENDING ON N");

    // The other sections, and a call prototype.
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. Q IS EXTERNAL.\nDATA DIVISION. LINKAGE SECTION.\n01 A PIC 9(1), DISPLAY.\nPROCEDURE DIVISION USING A.\nEND PROGRAM Q.\n\
                  IDENTIFICATION DIVISION. PROGRAM-ID. P.\nENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F ASSIGN TO 'f'.\n\
                  DATA DIVISION.\nFILE SECTION. FD F REPORT IS R. FD G. 01 B PIC 9(2), DISPLAY.\nWORKING-STORAGE SECTION. 01 N PIC 99.\nLOCAL-STORAGE SECTION. 01 C PIC 9(3), VALUE 5.\n\
                  LINKAGE SECTION. 01 D PIC 9(4), DISPLAY.\nREPORT SECTION. RD R. 01 L TYPE DE LINE 1. 02 COLUMN 1 PIC Z(5), SOURCE N.\n\
                  SCREEN SECTION. 01 S. 02 LINE 1 COL 1 PIC 9(6), FROM N. 02 LINE 2 COL 1 PIC X(7), USING N, HIGHLIGHT.\nPROCEDURE DIVISION. STOP RUN.\nEND PROGRAM P.\n";
    assert_eq!(below(&read(source, "MF", free()), "pictureString"), ["9(1)", "9(2)", "99", "9(3)", "9(4)", "Z(5)", "9(6)", "X(7)"]);

    // COPY and REPLACE come before it.
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("comma-ends-a-picture-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("ITEM.cpy"), "01 X PIC :P:, :V:.\n").unwrap();
    let preprocessed = || ParserConfig { format: SourceFormat::FREE, preprocessing: true, copybook_paths: vec![folder.clone()], ..Default::default() };
    let copied = program("COPY ITEM REPLACING ==:P:== BY ==99== ==:V:== BY ==VALUE 5==.", "STOP RUN.");
    assert_eq!(below(&read(&copied, "MF", preprocessed()), "pictureString"), ["99"]);
    let replaced = format!("REPLACE ==99== BY ==9(3)==.\n{}", program("01 X PIC 99, VALUE 5.", "STOP RUN."));
    assert_eq!(below(&read(&replaced, "MF", preprocessed()), "pictureString"), ["9(3)"]);
    // A copybook read by itself: its decimal point is not known, but where a picture ends is.
    std::fs::write(folder.join("ALONE.cpy"), "01 X PIC 99,, VALUE 5.\n01 Y PIC 99, .\n").unwrap();
    for (dialect, expected) in [("GC", ["99", "99"]), ("IBM", ["99,", "99,"]), ("MF", ["99,", "99"])] {
        let config = ParserConfig { format: SourceFormat::FREE, dialect: Dialect::from_name(dialect), ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_file(&folder.join("ALONE.cpy")).unwrap();
        assert!(results.valid && below(&results, "pictureString") == expected, "{dialect}: {:?}", results.errors);
    }
    std::fs::remove_dir_all(&folder).unwrap();
}
