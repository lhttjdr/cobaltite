// Behaviour no manual settles in XML and JSON. These are the tests of the interpreter
// (`tests/unspecified_markup.rs` here) and of the translation to Java
// (`crates/cobaltite-java/tests/markup.rs`): each includes this file, with its own `ran`, which
// every program here is run by.

use std::collections::BTreeSet;

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::unspecified::{registry, Level, Policy};
use cobaltite_semantics::{Dialect, Options, Rules};

/// A program in fixed format, without STOP RUN, with `$SET` before it if `set` is not empty, and `special` in its
/// SPECIAL-NAMES if that is not empty.
fn program(set: &str, special: &str, data: &str, procedure: &str) -> String {
    let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
    let environment = match special {
        "" => String::new(),
        s => format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. {s}.\n"),
    };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    // Statements in area B, paragraphs (`M.`) in area A.
    let is_paragraph = |l: &str| l.as_bytes().get(1) == Some(&b'.');
    let procedure: String = procedure.lines().map(|l| if is_paragraph(l) { format!("{l}\n") } else { format!("    {}\n", l.trim_start()) }).collect();
    set + &lines(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{environment}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}"
    ))
}

/// What becomes of the program under `policy`: the errors of lowering, or what it shows and the
/// failure it ends with.
fn outcome(dialect: Dialect, source: &str, policy: &Policy) -> String {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(dialect)).clone();
    rules.unspecified = policy.clone();
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(dialect) });
    let programs = match cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }) {
        Ok(programs) => programs,
        Err(errors) => return errors.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"),
    };
    let (text, end) = ran(source, &model, &programs);
    text + &end.err().unwrap_or_default()
}

/// A case of a point: its code, the dialect, `$SET`, SPECIAL-NAMES, the data, the procedure, and what
/// the program does there, as the refusal tells it.
struct Case {
    code: &'static str,
    dialect: Dialect,
    set: &'static str,
    special: &'static str,
    data: &'static str,
    procedure: &'static str,
    place: &'static str,
}

const MF: Dialect = Dialect::MicroFocus;
const IBM: Dialect = Dialect::Ibm;

const GRP: &str = "01 GRP.\n   05 Ac-No PIC X(6) VALUE 'SX1234'.\n01 D PIC X(200).";
const TABLE: &str = "01 N PIC 9 VALUE 0.\n01 T.\n   05 A PIC X VALUE 'A'.\n   05 E PIC X OCCURS 0 TO 3 DEPENDING ON N.\n01 D PIC X(99).";
const ONE: &str = "01 T.\n   05 A PIC X VALUE 'A'.\n01 D PIC X(99).";
const TWO: &str = "01 G.\n   05 A PIC X VALUE 'a'.\n   05 B PIC X VALUE 'b'.\n01 D PIC X(99).";
const FILLER: &str = "01 G.\n   05 FILLER.\n      10 A PIC X VALUE 'a'.\n   05 B PIC X VALUE 'b'.\n01 D PIC X(99).";
const INDEX: &str = "01 G.\n   05 A PIC X VALUE 'a'.\n   05 X USAGE INDEX.\n01 D PIC X(99).";
const UNUSED: &str = "01 N PIC 9 VALUE 1.\n01 G.\n   05 T PIC X(20) OCCURS 1 TO 4 DEPENDING ON N.\n   05 K PIC X.\n01 R REDEFINES G.\n   05 PIC X(20).\n   05 D PIC X(60).";
/// The code of the point which has a value for `unguaranteed`, and a case of it.
const ENCODING: &str = "UXJ029";
/// Another one: `json_parse_with_detail_xfdxowniyb4srcayz71jpw_fubtlnz_pzgpw_x_v7aq5g` of micro_focus.rs has its cases.
const DETAIL: &str = "UXJ030";
/// Those of INDICATING, each for Micro Focus and for IBM: json_null.rs has their cases.
const INDICATING: [&str; 8] = ["UXJ032", "UXJ033", "UXJ034", "UXJ035", "UXJ039", "UXJ040", "UXJ041", "UXJ042"];
const FLAG: &str = "01 G.\n   05 A PIC X.\n   05 N PIC X.\n01 T.\n   05 E PIC X OCCURS 2.\n01 D PIC X(99).";

/// rO5PKRtYxXpyRfrc_2cbqw, Te7r39ko5rMv~XQbY~dwAg: the text is UTF-8, and no page tells the code page of the item.
fn encoding_case() -> Case {
    case(ENCODING, MF, ONE, "MOVE X\"7B2254223A7B2241223A22C3A9227D7D\" TO D\nJSON PARSE D INTO T\nDISPLAY 'after'", "characters other than ASCII for A in JSON")
}

const NOT_WELL_FORMED: &str = "01 D PIC X(20) VALUE '<a b></a>'.";

fn case(code: &'static str, dialect: Dialect, data: &'static str, procedure: &'static str, place: &'static str) -> Case {
    Case { code, dialect, set: "", special: "", data, procedure, place }
}

/// One case for each point of the area, with the pages its entry names.
fn cases() -> Vec<Case> {
    vec![
        // GUID-958A71F1, HRLHLHPDFC0F, HRLHLHCLANU020 of Visual COBOL; docs/evidence/micro-focus.md, the four open points of XML.
        case("UXJ001", MF, GRP, "M. MOVE '<a>&amp;</a>' TO D\nXML PARSE D PROCESSING PROCEDURE P\nGOBACK.\nP. EXIT.", "a document with &"),
        // HRLHLHPDFC0G; JSON GENERATE has [] (c5hUvFM3~REdTprn24lLIg of Visual COBOL 11.0).
        case("UXJ002", MF, TABLE, "XML GENERATE D FROM T", "E without occurrences"),
        // HRLHLHPDFC0G of Visual COBOL and lhpdfc0g.htm of Net Express 5.0.
        case("UXJ003", MF, GRP, "MOVE ALL X\"1F\" TO Ac-No\nXML GENERATE D FROM GRP", "characters in Ac-No which XML cannot have"),
        // HRLHLHPDFC0G; KB 33370 (rocket-community-407.html).
        case("UXJ004", MF, GRP, "XML GENERATE D FROM GRP WITH ATTRIBUTES", "the element GRP with nothing in it"),
        // XML PARSE exceptions of the Programming Guide of Enterprise COBOL 6.4.
        case("UXJ005", IBM, NOT_WELL_FORMED, "M. XML PARSE D PROCESSING PROCEDURE P\nGOBACK.\nP. CONTINUE.", "it is not known which code XML-CODE has then"),
        // JSON PARSE, JSON-CODE and JSON-STATUS of the Language Reference of Enterprise COBOL 6.4.
        case("UXJ006", IBM, "01 T.\n   05 A PIC X.\n01 D PIC X(20) VALUE '1'.", "JSON PARSE D INTO T", "JSON text which is neither an object nor an array"),
        // HRLHLHPDFC0G.
        case("UXJ008", MF, GRP, "XML GENERATE D FROM GRP WITH XML-DECLARATION", "XML-DECLARATION of Micro Focus for a receiver which is not national"),
        // XML GENERATE, NAMESPACE phrase, of the Language Reference of Enterprise COBOL 6.4.
        case("UXJ009", IBM, GRP, "XML GENERATE D FROM GRP WITH ATTRIBUTES\n    NAMESPACE 'urn:x'", "NAMESPACE and attributes of the first element"),
        // XML GENERATE of the Language Reference of Enterprise COBOL 6.4, which does not name DECIMAL-POINT IS COMMA.
        Case {
            special: "DECIMAL-POINT IS COMMA",
            ..case("UXJ010", IBM, "01 G.\n   05 N PIC S99V9 VALUE -7,8.\n01 D PIC X(99).", "XML GENERATE D FROM G", "numbers with decimals in XML with DECIMAL-POINT IS COMMA")
        },
        // JSON PARSE, SUPPRESS phrase, and JSON-STATUS of the Language Reference of Enterprise COBOL 6.4.
        case("UXJ011", IBM, TWO, "JSON PARSE D INTO G SUPPRESS A END-JSON\nDISPLAY JSON-STATUS", "SUPPRESS and JSON-STATUS"),
        // XML GENERATE of the Language Reference of Enterprise COBOL 6.4: elementary FILLER items only.
        case("UXJ012", IBM, FILLER, "XML GENERATE D FROM G", "a group without a name"),
        // HRLHLHPDFC0G: only names which start with a digit are told.
        case("UXJ013", MF, "01 G.\n   05 xml-a PIC X.\n01 D PIC X(99).", "XML GENERATE D FROM G", "the name xml-a in XML of Micro Focus"),
        // XML GENERATE, SUPPRESS phrase, of the Language Reference of Enterprise COBOL 6.4.
        case("UXJ014", IBM, INDEX, "XML GENERATE D FROM G\n    SUPPRESS EVERY NUMERIC WHEN ZERO", "as it is not known whether an index counts as numeric"),
        // JSON GENERATE, SUPPRESS phrase, of the Language Reference of Enterprise COBOL 6.4.
        case("UXJ015", IBM, TWO, "JSON GENERATE D FROM G\n    SUPPRESS A WHEN SPACE\n    EVERY NONNUMERIC WHEN LOW-VALUE", "A in SUPPRESS more than once"),
        // Appendix C of JSON GENERATE (GUID-EA039140), HRLHLHPDFC0G.
        case("UXJ016", MF, "01 G.\n   05 F COMP-2.\n01 D PIC X(99).", "JSON GENERATE D FROM G", "F here, as it is floating point"),
        // HRLHLHPDFC0G.
        case("UXJ017", MF, GRP, "XML GENERATE D FROM GRP WITH ATTRIBUTES\n    NAMESPACE 'urn:x'", "NAMESPACE and attributes of the first element"),
        // HRLHLHPDFC0G, GUID-EA039140, GUID-B0078DBA.
        case("UXJ018", MF, FILLER, "XML GENERATE D FROM G", "a group without a name"),
        // HRLHLHPDFC0G, GUID-EA039140.
        case("UXJ019", MF, INDEX, "XML GENERATE D FROM G\n    SUPPRESS EVERY NUMERIC WHEN ZERO", "as it is not known whether an index counts as numeric"),
        // GUID-EA039140.
        case("UXJ020", MF, TWO, "JSON GENERATE D FROM G\n    SUPPRESS A WHEN SPACE\n    EVERY NONNUMERIC WHEN LOW-VALUE", "A in SUPPRESS more than once"),
        // HRCDRHCDIRC9: NOPRESERVECASE upper-cases the names of XML GENERATE only.
        Case { set: "NOPRESERVECASE", ..case("UXJ021", MF, TWO, "JSON GENERATE D FROM G", "JSON GENERATE with NOPRESERVECASE") },
        // HRLHLHPDFC0G, GUID-EA039140, GUID-B0078DBA: no code page of the program.
        case("UXJ022", MF, TWO, "XML GENERATE D FROM G NAME OF A IS '\u{e9}'", "a name with characters other than ASCII"),
        // HRLHLHAXME01: the return codes of XMLSS.
        case("UXJ023", MF, NOT_WELL_FORMED, "M. XML PARSE D PROCESSING PROCEDURE P\nGOBACK.\nP. EXIT.", "it is not known which code XML-CODE has then"),
        // GUID-B0078DBA with Appendix E, GUID-199F7690, GUID-77942915: no code 103.
        case("UXJ024", MF, ONE, "MOVE '{\"T\":{\"A\":\"x\",\"A\":\"y\"}}' TO D\nJSON PARSE D INTO T", "A twice in an object"),
        // GUID-EA039140, HRLHLHPDFC0G: no code page of alphanumeric items.
        case("UXJ025", MF, GRP, "MOVE X\"C3A9\" TO Ac-No\nXML GENERATE D FROM GRP", "characters other than ASCII in Ac-No"),
        // GUID-B0078DBA, GUID-199F7690, GUID-77942915: no code 102.
        case("UXJ027", MF, ONE, "MOVE '{\"T\":{}} 1' TO D\nJSON PARSE D INTO T", "JSON text with more after it"),
        // HRLHLHAXME01, GUID-DC36414C: XMLSS has no warnings.
        case("UXJ028", MF, GRP, "M. MOVE '<p:a/>' TO D\nXML PARSE D PROCESSING PROCEDURE P\nGOBACK.\nP. EXIT.", "for which the manuals of Micro Focus have no code"),
        // HRLHLHPDF40F of Enterprise Developer 2.1: two rules for the length of the group.
        case("UXJ031", MF, UNUSED, "JSON GENERATE D FROM G", "D in the room of G for occurrences which its table does not have now"),
        // rO5PKRtYxXpyRfrc_2cbqw; JSON PARSE of the Language Reference of Enterprise COBOL 6.4 (more cases in json_null.rs).
        case("UXJ036", MF, FLAG, "JSON PARSE D INTO G CONVERTING A NULL SPACE\n    ALSO A NULL ZERO", "CONVERTING A from NULL with two values"),
        case("UXJ037", IBM, FLAG, "JSON PARSE D INTO G CONVERTING A NULL SPACE\n    ALSO A NULL ZERO", "CONVERTING A from NULL with two values"),
        // c5hUvFM3~REdTprn24lLIg, ap9ZLBEBQgJvQ8RYDXbucA: ALL only for an array without a name.
        case("UXJ038", MF, FLAG, "JSON GENERATE D FROM E(ALL)", "E(ALL) without NAME OF E IS OMITTED"),
    ]
}

fn policy(argument: &str) -> Policy {
    let mut p = Policy::default();
    p.take(argument).unwrap();
    p
}

/// Every point of the area is refused at every level, by default too, with its code, its name, what was
/// searched, and what the place does; and the levels which were asked for say why they do not accept it.
#[test]
fn markup_points_are_refused_at_every_level() {
    for c in cases() {
        let point = registry().point(c.code).unwrap_or_else(|| panic!("{} is not in the registry", c.code));
        let source = program(c.set, c.special, c.data, c.procedure);
        let head = format!("({} {}, unknown: ", point.code, point.name);
        let cases = [
            (Policy::default(), String::new()),
            (policy("refuse"), String::new()),
            (policy("measured"), format!("measured was asked, but no source may be measured for {}", point.scope)),
            (policy(&format!("{}=unguaranteed", c.code)), "unguaranteed was asked, but no choice is recorded".to_string()),
            (policy("UXJ=unguaranteed"), "unguaranteed was asked, but no choice is recorded".to_string()),
        ];
        for (policy, why) in cases {
            let text = outcome(c.dialect, &source, &policy);
            assert!(text.contains("not supported: ") && text.contains(c.place), "{}: {text}", c.code);
            assert!(text.contains(&head) && text.contains(&point.searched), "{}: {text}", c.code);
            assert!(text.contains(&why) && text.contains("; no level accepts it)"), "{} with {policy:?}: {text}", c.code);
        }
    }
}

/// JSON PARSE of Micro Focus of characters other than ASCII into an alphanumeric item (rO5PKRtYxXpyRfrc_2cbqw of Visual
/// COBOL 11.0: the text is UTF-8): refused by default and at `measured`; `unguaranteed` puts them in the encoding of the
/// source, here UTF-8, whose two bytes for é do not fit PIC X, and warns.
#[test]
fn characters_of_json_parse_uxj029_ro5pkrtyxxpyrfrc_2cbqw() {
    let c = encoding_case();
    let point = registry().point(c.code).unwrap();
    let source = program(c.set, c.special, c.data, c.procedure);
    for (level, why) in [("refuse", ""), ("measured", "measured was asked, but no source may be measured for MF")] {
        let text = outcome(c.dialect, &source, &policy(level));
        assert!(text.starts_with(&format!("not supported: {} (UXJ029 {}, unknown: ", c.place, point.name)), "{text}");
        assert!(text.contains(&point.searched) && text.contains(why) && text.contains("accepts it with unguaranteed"), "{text}");
    }
    let accepts = program(c.set, c.special, "01 T.\n   05 A PIC X(3).\n01 D PIC X(99).\n01 I PIC 9(3).", &format!("{}\nMOVE JSON-STATUS TO I\nDISPLAY A '|' I", c.procedure));
    assert_eq!(outcome(c.dialect, &accepts, &policy("UXJ029=unguaranteed")), "after\n\u{e9} |000\n");
    let short = program(c.set, c.special, &format!("{}\n01 I PIC 9(3).", c.data), &format!("{}\nMOVE JSON-STATUS TO I\nDISPLAY I", c.procedure));
    assert_eq!(outcome(c.dialect, &short, &policy("UXJ029=unguaranteed")), "after\n256\n");
}

/// The cases are those of the registry: one for each point of the area, and only UXJ029, UXJ030 and those of INDICATING
/// offer a level but `refuse`, as the others have no value which the statements could take.
#[test]
fn markup_cases_cover_the_area() {
    let area: BTreeSet<&str> = registry().points().filter(|p| p.code.starts_with("UXJ")).map(|p| p.code.as_str()).collect();
    let cased: BTreeSet<&str> = cases().iter().map(|c| c.code).collect();
    assert_eq!(area, cased.into_iter().chain([ENCODING, DETAIL]).chain(INDICATING).collect());
    for p in registry().points().filter(|p| p.code.starts_with("UXJ") && ![ENCODING, DETAIL].contains(&p.code.as_str()) && !INDICATING.contains(&p.code.as_str())) {
        assert!(p.values.is_empty() && p.levels().is_empty(), "{}", p.code);
        assert_eq!(registry().decide(&p.code, &Policy::all(Level::Unguaranteed)), registry().decide(&p.code, &policy(&format!("{}=unguaranteed", p.code))));
    }
    // Those which went away are not used again.
    assert!(registry().retired.contains_key("UXJ007") && registry().retired.contains_key("UXJ026"));
}

/// What XML PARSE refuses in a document is refused before the processing procedure runs for its first
/// event, although the parsers of IBM and Micro Focus tell the events before the place (T0378): the
/// events are read up to the end of the segment first. The procedure shows each event, so nothing of
/// it may be shown; `before` comes from the statement before XML PARSE, and `after` may not come.
/// - UXJ005: the XML PARSE exceptions of the Programming Guide of Enterprise COBOL 6.4 give the codes
///   of an end tag which does not match and of prefixes which are not declared only.
/// - UXJ023, UXJ028: HRLHLHAXME01 (the return codes of XMLSS) and HRLHLHPDFC0F of Visual COBOL.
/// - Each at the default level and at `unguaranteed`, which has no choice for them either.
#[test]
fn xml_parse_refuses_before_the_first_event() {
    let shows = "M. DISPLAY 'before'\nXML PARSE D PROCESSING PROCEDURE P\nDISPLAY 'after'\nGOBACK.\nP. DISPLAY 'event ' XML-EVENT.";
    let stops = "M. DISPLAY 'before'\nXML PARSE D PROCESSING PROCEDURE P\nDISPLAY 'after'\nGOBACK.\nP. DISPLAY 'event ' XML-EVENT\nMOVE -1 TO XML-CODE.";
    let late = "01 D PIC X(40) VALUE '<a><b>x</b><c d></c></a>'.";
    let prefix = "01 D PIC X(40) VALUE '<a><b>x</b><p:c/></a>'.";
    let cases = [
        ("UXJ005", IBM, late, shows, "in which a value is missing"),
        ("UXJ023", MF, late, shows, "it is not known which code XML-CODE has then"),
        ("UXJ028", MF, prefix, shows, "for which the manuals of Micro Focus have no code"),
        // The procedure would end the statement at the first event, with -1 (Programming Guide of
        // Enterprise COBOL 6.4, XML-CODE); the document is refused all the same, as the events are read first.
        ("UXJ005", IBM, late, stops, "it is not known which code XML-CODE has then"),
    ];
    for (code, dialect, data, procedure, place) in cases {
        let source = program("", "", data, procedure);
        for policy in [Policy::default(), policy("UXJ=unguaranteed")] {
            let text = outcome(dialect, &source, &policy);
            assert!(text.starts_with("before\n") && !text.contains("event") && !text.contains("after"), "{code} with {policy:?}: {text}");
            assert!(text.contains(&format!("({code} ")) && text.contains(place), "{code} with {policy:?}: {text}");
        }
    }
}

/// The same for what XML PARSE does not support in a document: a document type declaration with
/// declarations in it, after START-OF-DOCUMENT and VERSION-INFORMATION, and a namespace longer than
/// XML-NAMESPACE, which has 32768 characters at most.
#[test]
fn xml_parse_refuses_unsupported_before_the_first_event() {
    let shows = "DISPLAY 'event ' XML-EVENT.";
    let cases = [
        (
            "01 D.\n   05 PIC X(21) VALUE '<?xml version=\"1.0\"?>'.\n   05 PIC X(39) VALUE '<!DOCTYPE a [<!ENTITY x \"y\">]><a/>'.",
            "M. DISPLAY 'before'\nXML PARSE D PROCESSING PROCEDURE P\nDISPLAY 'after'\nGOBACK.\nP. ",
            "not supported: a document type declaration with declarations in it, in XML PARSE",
        ),
        (
            "01 D PIC X(40000).",
            "M. DISPLAY 'before'\nMOVE ALL 'x' TO D\nMOVE '<a xmlns=\"urn:' TO D(1:14)\nMOVE '\"/>' TO D(33001:3)\nMOVE SPACES TO D(33004:)\n\
             XML PARSE D PROCESSING PROCEDURE P\nDISPLAY 'after'\nGOBACK.\nP. ",
            "characters in XML-NAMESPACE",
        ),
    ];
    for (data, procedure, place) in cases {
        let source = program("", "", data, &format!("{procedure}{shows}"));
        for dialect in [IBM, MF] {
            let text = outcome(dialect, &source, &Policy::default());
            assert!(text.starts_with("before\n") && !text.contains("event") && !text.contains("after"), "{dialect:?}: {text}");
            assert!(text.contains(place), "{dialect:?}: {text}");
        }
    }
}

/// What follows END-OF-INPUT depends on the processing procedure: the next segment which it gives is read
/// when it has given it, so the events of the first segment are told, and the second is refused before
/// any of its events (the segments of the example XMLSAMPL of Enterprise COBOL 6.4, UXJ005).
#[test]
fn xml_parse_refuses_a_segment_before_its_first_event() {
    let data = "1 Doc.\n 2 PIC X(20) VALUE '<a><b>one</b>'.\n 2 PIC X(20) VALUE '<c d></c></a>'.\n1 REDEFINES Doc.\n 2 seg PIC X(20) OCCURS 2.\n1 i PIC 9 VALUE 1.";
    let procedure = "M. XML PARSE seg(i) PROCESSING PROCEDURE P\nDISPLAY 'after'\nGOBACK.\nP. DISPLAY 'event ' XML-EVENT(1:18) i\n\
                     IF XML-EVENT = 'END-OF-INPUT' AND i = 1\nADD 1 TO i\nMOVE 1 TO XML-CODE.";
    let source = program("", "", data, procedure);
    for policy in [Policy::default(), policy("UXJ=unguaranteed")] {
        let text = outcome(IBM, &source, &policy);
        assert!(text.contains("event END-OF-INPUT      1") && !text.lines().any(|l| l.starts_with("event ") && l.ends_with('2')) && !text.contains("after"), "{policy:?}: {text}");
        assert!(text.contains("(UXJ005 ") && text.contains("a value is missing"), "{policy:?}: {text}");
    }
}
