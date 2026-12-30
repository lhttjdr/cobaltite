// JSON and XML of Micro Focus, from the manuals of Visual COBOL. These are the tests of the interpreter
// (`tests/markup.rs` here) and of the translation to Java (`crates/cobaltite-java/tests/markup.rs`): each
// includes this file, with its own `ran`, which every program here is run by.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

struct Lowered {
    source: String,
    model: cobaltite_semantics::Model,
    programs: Vec<cobaltite_ir::Program>,
}

fn lowered_as(source: &str, format: SourceFormat) -> Result<Lowered, Vec<String>> {
    lowered_with(source, format, "refuse")
}

/// With a policy for behaviour no manual settles, as `--unspecified` has it.
fn lowered_with(source: &str, format: SourceFormat, policy: &str) -> Result<Lowered, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take(policy).unwrap();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())?;
    Ok(Lowered { source: source.into(), model, programs })
}

fn lowered(data: &str, procedure: &str) -> Result<Lowered, Vec<String>> {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
    lowered_as(&source, SourceFormat::FREE)
}

/// What the programs show, or how they fail.
fn shown(lowered: Result<Lowered, Vec<String>>) -> String {
    let l = lowered.map_err(|e| e.join("\n")).unwrap();
    let (text, end) = ran(&l.source, &l.model, &l.programs);
    text + &end.err().unwrap_or_default()
}

/// A program in fixed format, after a line with `$SET` if there are `options`.
fn fixed(options: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &str) {
    assert_eq!(shown(lowered(data, procedure)), expected, "{procedure}");
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    let errors = lowered(data, procedure).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// JSON GENERATE and JSON PARSE as IBM has them, with the codes of Micro Focus: 105 for true
/// and false without CONVERTING, and JSON-STATUS 2 for what SUPPRESS leaves out (GUID-199F7690,
/// GUID-77942915 and Appendix E of JSON PARSE, Visual COBOL 11.0). What the manuals do not
/// tell is refused.
#[test]
fn json_of_micro_focus() {
    let data = "01 GRP.\n   05 Ac-No PIC X(6) VALUE \"SX1234\".\n   05 Stuff PIC S99V9 OCCURS 2.\n   \
                05 Amt PIC 9(3) COMP-5 VALUE 42.\n   05 Flag PIC X VALUE \"Y\".\n      88 IS-ON VALUE \"Y\" FALSE \"N\".\n\
                01 D PIC X(200).\n01 I PIC 9(5).\n01 J PIC 9(5).";
    let procedure = "MOVE 7.8 TO Stuff(1)\nMOVE -9 TO Stuff(2)\n\
                     JSON GENERATE D FROM GRP COUNT I\nDISPLAY D(1:I)\n\
                     JSON GENERATE D FROM GRP COUNT I CONVERTING Flag TO JSON BOOLEAN USING IS-ON\nDISPLAY D(1:I)\n\
                     MOVE '{\"grp\":{\"X\":1,\"AC-NO\":\"AB\",\"Flag\":true}}' TO D\n\
                     JSON PARSE D INTO GRP END-JSON\n\
                     MOVE JSON-CODE TO I\nMOVE JSON-STATUS TO J\nDISPLAY I \" \" J \" \" Ac-No\n\
                     MOVE '{\"GRP\":{\"Ac-No\":\"CD\",\"Stuff\":[1.5,2],\"Amt\":7,\"Flag\":false}}' TO D\n\
                     JSON PARSE D INTO GRP SUPPRESS Amt CONVERTING Flag FROM JSON BOOLEAN USING IS-ON END-JSON\n\
                     MOVE JSON-CODE TO I\nMOVE JSON-STATUS TO J\nDISPLAY I \" \" J \" \" Ac-No Flag Amt \" \" Stuff(1) Stuff(2)";
    check(
        data,
        procedure,
        "{\"GRP\":{\"Ac-No\":\"SX1234\",\"Stuff\":[7.8,-9.0],\"Amt\":42,\"Flag\":\"Y\"}}\n\
         {\"GRP\":{\"Ac-No\":\"SX1234\",\"Stuff\":[7.8,-9.0],\"Amt\":42,\"Flag\":true}}\n\
         00105 00002 AB    \n00000 00002 CD    N0042 015+020+\n",
    );
    // Not in the syntax of Micro Focus, or not told by its manuals.
    refused(data, "JSON GENERATE D FROM GRP ENCODING 1208", "JSON GENERATE of Micro Focus has no ENCODING");
    refused(data, "JSON PARSE D INTO GRP ENCODING 1208", "JSON PARSE of Micro Focus has no ENCODING");
    refused("01 G.\n   05 F COMP-2.\n01 D PIC X(99).", "JSON GENERATE D FROM G", "F here, as it is floating point");
    let at_run = |data: &str, procedure: &str, expected: &str| {
        let text = shown(lowered(data, procedure));
        assert!(text.contains(expected), "{procedure}: {text}");
    };
    let table = "01 N PIC 9 VALUE 0.\n01 T.\n   05 A PIC X VALUE \"A\".\n   05 E PIC X OCCURS 0 TO 3 DEPENDING ON N.\n01 D PIC X(99).";
    at_run(table, "XML GENERATE D FROM T", "not supported: E without occurrences");
    at_run(table, "MOVE X\"C3A9\" TO A\nMOVE 1 TO N\nJSON GENERATE D FROM T", "not supported: characters other than ASCII in A");
    // Codes of IBM which Micro Focus does not have.
    for (json, expected) in [("{\"T\":{}} 1", "JSON text with more after it"), ("[1]", "JSON text which is an array"), ("{\"T\":{\"A\":\"x\",\"A\":\"y\"}}", "A twice in an object"), ("{\"T\":{\"A\":1}}", "a number for A, which is not numeric")] {
        at_run(table, &format!("MOVE '{json}' TO D\nJSON PARSE D INTO T"), expected);
    }
    at_run(table, "MOVE '{\"T\":{}}' TO D\nJSON PARSE D INTO T SUPPRESS A", "no name for A, which SUPPRESS has");
    // National items: see "National and DBCS items of Micro Focus" in docs/dialects/compatibility/national-dbcs.md;
    // their byte order, UNICODE"PORTABLE" (HRCDRHCDIR8B, HHNLCHUNIC03), so changes nothing.
    refused("01 N PIC N(2) USAGE NATIONAL.", "DISPLAY N", "the manuals of Micro Focus do not tell how they are displayed");
}

/// `run.json-all-suppressed`: where SUPPRESS leaves nothing of the outermost group, its value is null in 3.0 and an empty object from 4.0 on
/// (GUID-EA039140 of both, bo4qNheOXKz7ZQdSPlaI1g of 12.0); XML GENERATE does not follow the rule (UXJ004).
#[test]
fn json_all_suppressed_guid_ea039140() {
    let data = "01 G.\n   05 A PIC X VALUE \"A\".\n01 D PIC X(99).\n01 I PIC 99.";
    let with = |is_null: bool, statement: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{statement}\n");
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        rules.run.all_suppressed_is_null = Some(is_null);
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let model = cobaltite_semantics::analyze(&parser.parse_string(&source).tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
        let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect());
        shown(programs.map(|programs| Lowered { source, model, programs }))
    };
    let json = "JSON GENERATE D FROM G COUNT I SUPPRESS A\nDISPLAY D(1:I)";
    assert_eq!((with(true, json), with(false, json)), ("{\"G\":null}\n".into(), "{\"G\":{}}\n".into()));
    for is_null in [true, false] {
        assert!(with(is_null, "XML GENERATE D FROM G COUNT I SUPPRESS A").contains("the element G with nothing in it"));
    }
}

/// DPC-IN-DATA (GUID-CBAA6E54 of Visual COBOL 11.0): with DECIMAL-POINT IS COMMA, numbers are
/// written with a comma for the point by XML GENERATE with "XML", the default, by JSON GENERATE with
/// "JSON", by both with "ALL" and by neither with NODPC-IN-DATA.
#[test]
fn decimal_point_in_data() {
    let source = |set: &str| {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        set + &lines(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
             SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 G.\n   05 N PIC S99V9 VALUE -7,8.\n01 D PIC X(99).\n01 I PIC 9(5).\nPROCEDURE DIVISION.\n\
             XML GENERATE D FROM G COUNT I\n    DISPLAY D(1:I)\n\
             JSON GENERATE D FROM G COUNT I\n    DISPLAY D(1:I)\n    STOP RUN.",
        )
    };
    let run = |set: &str| shown(lowered_as(&source(set), SourceFormat::FIXED));
    let (xml_comma, xml_point) = ("<G><N>-7,8</N></G>\n", "<G><N>-7.8</N></G>\n");
    let (json_comma, json_point) = ("{\"G\":{\"N\":-7,8}}\n", "{\"G\":{\"N\":-7.8}}\n");
    assert_eq!(run(""), format!("{xml_comma}{json_point}"));
    assert_eq!(run("DPC-IN-DATA\"XML\""), format!("{xml_comma}{json_point}"));
    assert_eq!(run("DPCINDATA\"JSON\""), format!("{xml_point}{json_comma}"));
    assert_eq!(run("DPCINDATA\"ALL\""), format!("{xml_comma}{json_comma}"));
    assert_eq!(run("NODPCINDATA"), format!("{xml_point}{json_point}"));
}

/// XML GENERATE and XML PARSE as IBM has them with `XMLPARSE(XMLSS)`, which is the default of
/// Micro Focus (GUID-958A71F1, GUID-DC36414C, the table of events in HRLHLHCLANU020, and
/// HRLHLHPDFC0G). What its manuals do not tell is refused.
#[test]
fn xml_of_micro_focus() {
    let data = "01 GRP.\n   05 Ac-No PIC X(6) VALUE \"SX1234\".\n   05 Amt PIC 9(3) COMP-5 VALUE 42.\n\
                01 D PIC X(200).\n01 I PIC 9(5).\n01 J PIC 9(5).";
    check(
        data,
        "XML GENERATE D FROM GRP COUNT I\nDISPLAY D(1:I)\n\
         MOVE LOW-VALUES TO Ac-No\nXML GENERATE D FROM GRP COUNT I\nMOVE XML-CODE TO J\nDISPLAY D(1:I) \" \" J",
        "<GRP><Ac-No>SX1234</Ac-No><Amt>42</Amt></GRP>\n\
         <GRP><hex.Ac-No>000000000000</hex.Ac-No><Amt>42</Amt></GRP> 00000\n",
    );
    check(
        data,
        "M. MOVE '<a x=\"1\">hi<b/></a>' TO D\nXML PARSE D PROCESSING PROCEDURE P\nMOVE XML-CODE TO J\nDISPLAY J\nGOBACK.\n\
         P. DISPLAY FUNCTION TRIM(XML-EVENT) \"|\" XML-TEXT \"|\".",
        "START-OF-DOCUMENT||\nSTART-OF-ELEMENT|a|\nATTRIBUTE-NAME|x|\nATTRIBUTE-CHARACTERS|1|\nCONTENT-CHARACTERS|hi|\n\
         START-OF-ELEMENT|b|\nEND-OF-ELEMENT|b|\nEND-OF-ELEMENT|a|\nEND-OF-DOCUMENT||\n00000\n",
    );
    // Not told by the manuals.
    refused(data, "XML GENERATE D FROM GRP WITH XML-DECLARATION", "not supported: XML-DECLARATION of Micro Focus");
    refused("01 G.\n   05 xml-a PIC X.\n01 D PIC X(99).", "XML GENERATE D FROM G", "not supported: the name xml-a in XML of Micro Focus");
    refused(data, "M. XML PARSE D RETURNING NATIONAL PROCESSING PROCEDURE P GOBACK.\nP. EXIT.", "not supported: RETURNING NATIONAL");
    refused(data, "M. XML PARSE D PROCESSING PROCEDURE P GOBACK.\nP. DISPLAY XML-NTEXT.", "not supported: XML-NTEXT");
    let at_run = |procedure: &str, expected: &str| {
        let text = shown(lowered(data, procedure));
        assert!(text.contains(expected), "{procedure}: {text}");
    };
    at_run("XML GENERATE D FROM GRP WITH ATTRIBUTES", "not supported: the element GRP with nothing in it");
    at_run("MOVE ALL X\"1F\" TO Ac-No\nXML GENERATE D FROM GRP", "not supported: characters in Ac-No which XML cannot have");
    at_run("MOVE X\"C3A9\" TO Ac-No\nXML GENERATE D FROM GRP", "not supported: characters other than ASCII in Ac-No");
    for (document, expected) in [("<a>&amp;</a>", "a document with &"), ("<p:a/>", "for which the manuals of Micro Focus have no code")] {
        at_run(&format!("M. MOVE '{document}' TO D\nXML PARSE D PROCESSING PROCEDURE P GOBACK.\nP. EXIT."), expected);
    }
    // Only the defaults, which the above are.
    let set = |set: &str| lowered_as(&fixed(set, "01 G.\n   05 A PIC X.\n01 D PIC X(99).", "    XML GENERATE D FROM G"), SourceFormat::FIXED).is_ok();
    assert!(set("XMLPARSE\"XMLSS\" PRESERVECASE"));
    assert!(!set("XMLPARSE\"COMPAT\""));
    assert!(set("NOPRESERVECASE"));
}

/// HRCDRHCDIRC9: PRESERVECASE, the default, keeps the case of the data names in what XML GENERATE writes; with
/// NOPRESERVECASE they are upper case, "as COBOL normally does" (and ED 2.1 HRLHLHPDFC0G: mixed case is kept "only if
/// you specify PRESERVECASE"). A name which NAME OF gives stays as written. JSON GENERATE, which the page does not
/// name, and PROPERTY, whose external name it makes upper case, are refused with it (T0205).
#[test]
fn names_upper_case_without_preservecase_hrcdrhcdirc9() {
    let data = "01 Grp.\n   05 Ac-No PIC X VALUE 'x'.\n   05 Cat PIC X VALUE 'k'.\n01 D PIC X(80).";
    let run = |set: &str, procedure: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED));
    let plain = run("", "    XML GENERATE D FROM Grp\n    DISPLAY D");
    assert!(plain.contains("<Grp>") && plain.contains("<Ac-No>x</Ac-No>"), "{plain}");
    let upper = plain.replace("Grp", "GRP").replace("Ac-No", "AC-NO").replace("Cat", "CAT");
    assert_eq!(run("NOPRESERVECASE", "    XML GENERATE D FROM Grp\n    DISPLAY D"), upper);
    assert_eq!(run("PRESERVECASE", "    XML GENERATE D FROM Grp\n    DISPLAY D"), plain);
    let named = run("NOPRESERVECASE", "    XML GENERATE D FROM Grp NAME OF Cat IS 'catOf'\n    DISPLAY D");
    assert!(named.contains("<catOf>k</catOf>") && named.contains("<AC-NO>x</AC-NO>"), "{named}");
    let errors = lowered_as(&fixed("NOPRESERVECASE", data, "    JSON GENERATE D FROM Grp"), SourceFormat::FIXED).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: JSON GENERATE with NOPRESERVECASE")), "{errors:?}");
    assert!(lowered_as(&fixed("", data, "    JSON GENERATE D FROM Grp"), SourceFormat::FIXED).is_ok());
    let errors = lowered_as(&fixed("NOPRESERVECASE", "01 Fred PIC 9 PROPERTY.", "    DISPLAY Fred"), SourceFormat::FIXED).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: PROPERTY with NOPRESERVECASE")), "{errors:?}");
    // AS gives the external name, which the page does not make upper case ("PROPERTY without AS").
    let with_as = fixed("NOPRESERVECASE", "01 Fred PIC 9 VALUE 7 PROPERTY AS 'Fred'.", "    DISPLAY Fred");
    assert_eq!(shown(lowered_as(&with_as, SourceFormat::FIXED)), "7\n");
}

/// A # before a data name is not part of the name in JSON and XML: "a data name of #pid is matched to a JSON name of pid"
/// (AseJ0ppO6JrB4gBS5rE5FA), "the character is omitted from the processed result" (JSON GENERATE,
/// c5hUvFM3~REdTprn24lLIg; XML GENERATE, Su1UnFQnEH6nn8hS27gU_Q), of Visual COBOL 11.0. NAME OF gives the name as it is.
#[test]
fn names_with_a_number_sign_ase_j0ppo6jrb4gbs5re5fa() {
    let data = "01 #Msg.\n   05 #Pid PIC 9(4) VALUE 12.\n   05 G.\n      10 #row PIC 9 OCCURS 2 VALUE 3.\n   05 b PIC X VALUE 'k'.\n01 D PIC X(200).";
    let generate = |verb: &str, phrases: &str| format!("{verb} GENERATE D FROM #Msg {phrases}\nDISPLAY FUNCTION TRIM(D)");
    check(data, &generate("JSON", ""), "{\"Msg\":{\"Pid\":12,\"G\":{\"row\":[3,3]},\"b\":\"k\"}}\n");
    check(data, &generate("XML", ""), "<Msg><Pid>12</Pid><G><row>3</row><row>3</row></G><b>k</b></Msg>\n");
    check(data, &generate("XML", "WITH ATTRIBUTES"), "<Msg Pid=\"12\" b=\"k\"><G><row>3</row><row>3</row></G></Msg>\n");
    check(data, &generate("JSON", "NAME OF #Pid IS '#Pid' SUPPRESS G"), "{\"Msg\":{\"#Pid\":12,\"b\":\"k\"}}\n");
    check("01 #n PIC 9 VALUE 7.\n01 D PIC X(99).", "JSON GENERATE D FROM #n\nDISPLAY FUNCTION TRIM(D)", "{\"n\":7}\n");

    let parse = |json: &str, phrases: &str| {
        format!(
            "MOVE '{json}' TO D\nJSON PARSE D INTO #Msg {phrases}\nMOVE JSON-CODE TO I\nMOVE JSON-STATUS TO J\n\
             DISPLAY I \" \" J \" \" #Pid \" \" #row(1) #row(2) b"
        )
    };
    let data = format!("{data}\n01 I PIC 9(5).\n01 J PIC 9(5).");
    check(&data, &parse("{\"msg\":{\"PID\":1289,\"G\":{\"row\":[1,2]},\"b\":\"x\"}}", ""), "00000 00000 1289 12x\n");
    check(&data, &parse("{\"msg\":{\"#Pid\":1289,\"G\":{\"row\":[1,2]},\"b\":\"x\"}}", "NAME OF #Pid IS '#Pid'"), "00000 00000 1289 12x\n");
    // The name with the # is another one: #Pid stays as it is.
    let other = shown(lowered(&data, &parse("{\"msg\":{\"#pid\":1289,\"G\":{\"row\":[1,2]},\"b\":\"x\"}}", "")));
    assert!(other.contains(" 0012 12x"), "{other}");
}

/// # stands before a data name, and a name needs only one letter anywhere (HRLHLHCLANU005 of Visual COBOL 11.0), so #1st
/// is one. Without the # it is 1st, which gets the _ of a name with a digit first in XML. No page has the example itself.
#[test]
fn names_with_a_digit_after_the_number_sign_hrlhlhclanu005() {
    let data = "01 #2nd-g.\n   05 #1st PIC 9(4) VALUE 12.\n   05 #1-a PIC 9 VALUE 3.\n01 D PIC X(99).\n01 I PIC 9(5).\n01 J PIC 9(5).";
    let trim = "DISPLAY FUNCTION TRIM(D)";
    check(data, &format!("JSON GENERATE D FROM #2nd-g\n{trim}"), "{\"2nd-g\":{\"1st\":12,\"1-a\":3}}\n");
    check(data, &format!("JSON GENERATE D FROM #2nd-g NAME OF #1st IS '#1st'\n{trim}"), "{\"2nd-g\":{\"#1st\":12,\"1-a\":3}}\n");
    check(data, &format!("XML GENERATE D FROM #2nd-g\n{trim}"), "<_2nd-g><_1st>12</_1st><_1-a>3</_1-a></_2nd-g>\n");
    let parse = "MOVE '{\"2nd-g\":{\"1ST\":1289,\"1-a\":4}}' TO D\nJSON PARSE D INTO #2nd-g\nMOVE JSON-CODE TO I\nMOVE JSON-STATUS TO J\n\
                 COMPUTE #1-a = #1-a + 1\nDISPLAY I \" \" J \" \" #1st OF #2nd-g #1-a";
    check(data, parse, "00000 00000 12895\n");
    // Without a letter it is no name.
    refused("01 #12 PIC 9.", "DISPLAY 'x'", "not understood: #12");
}

/// A # which is not at the start (HRLHLHCLANU002: it is not in the character set; HRLHLHCLANU005: what a word is made of): the
/// name is told, once, and nothing which follows from reading it as two names. #move is a name (MAiFIN4xY6iPJGWv~M5oZA).
#[test]
fn number_sign_within_a_name_hrlhlhclanu002() {
    for name in ["a#c", "a-1#c", "1#c", "#a#c", "a#1c"] {
        let data = format!("01 msg.\n   05 {name} PIC 9 VALUE 1.");
        let errors = lowered(&data, &format!("DISPLAY {name}\nMOVE 2 TO {name}\nDISPLAY msg")).map(|_| ()).unwrap_err();
        let upper = name.to_uppercase();
        assert_eq!(errors, [format!("{upper} is no name: a # can only be before a data name, as in #NAME, and is no character of a word (HRLHLHCLANU002, HRLHLHCLANU005)")], "{name}");
    }
    check("01 #move PIC 9 VALUE 1.\n01 #1st PIC 9 VALUE 2.\n01 X PIC X(3) VALUE 'a#c'.", "MOVE #1st TO #move\nDISPLAY #move X", "2a#c\n");
    // Comment entries are no names (HRLHLHPDFX01), after the program name too (HRCDRHCDIR94).
    for entry in ["PROGRAM-ID. T.\nAUTHOR. J#SMITH, TICKET#42.", "PROGRAM-ID. T. a#1 comment."] {
        let source = format!("IDENTIFICATION DIVISION.\n{entry}\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n    GOBACK.\n");
        let source: String = source.lines().map(|l| format!("       {l}\n")).collect();
        assert_eq!(shown(lowered_as(&source, SourceFormat::FIXED)), "A\n", "{entry}");
    }
    // One at the end is told in the same way where the name is described, and is no syntax of a statement.
    let errors = lowered("01 a# PIC 9.", "CONTINUE").map(|_| ()).unwrap_err();
    assert_eq!(errors, ["A# is no name: a # can only be before a data name, as in #NAME, and is no character of a word (HRLHLHCLANU002, HRLHLHCLANU005)"]);
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 a# PIC 9.\nPROCEDURE DIVISION.\nDISPLAY a#\nGOBACK.\n";
    let results = parser.parse_string(source);
    assert!(!results.valid && results.errors.iter().any(|e| e.text.starts_with("Incomplete parse")), "{:?}", results.errors);
}

/// What the omitted # leaves: only the first one goes, a name like another one of the group or starting with xml is refused
/// as without the #, and so is a name which XML cannot have ("literal-6 must be a valid XML local name",
/// Su1UnFQnEH6nn8hS27gU_Q of Visual COBOL 11.0).
#[test]
fn names_left_without_the_number_sign_su1unfqneh6nn8hs27gu_q() {
    let data = |items: &str| format!("01 G.\n{items}01 D PIC X(99).");
    let two = data("   05 ##a PIC 9 VALUE 1.\n");
    check(&two, "JSON GENERATE D FROM G\nDISPLAY FUNCTION TRIM(D)", "{\"G\":{\"#a\":1}}\n");
    refused(&two, "XML GENERATE D FROM G", "not supported: ##A in XML, as #a is not a valid name there");
    check(&two, "XML GENERATE D FROM G NAME OF ##a IS 'a'\nDISPLAY FUNCTION TRIM(D)", "<G><a>1</a></G>\n");
    let same = data("   05 pid PIC 9 VALUE 1.\n   05 #pid PIC 9 VALUE 2.\n");
    for verb in ["JSON GENERATE D FROM G", "JSON PARSE D INTO G", "XML GENERATE D FROM G"] {
        refused(&same, verb, "not supported: two items of G with the name pid");
    }
    check(&same, "JSON GENERATE D FROM G NAME OF #pid IS 'pid2'\nDISPLAY FUNCTION TRIM(D)", "{\"G\":{\"pid\":1,\"pid2\":2}}\n");
    let xml = data("   05 #xml-a PIC 9 VALUE 1.\n");
    refused(&xml, "XML GENERATE D FROM G", "not supported: the name xml-a in XML of Micro Focus");
    check(&xml, "JSON GENERATE D FROM G\nDISPLAY FUNCTION TRIM(D)", "{\"G\":{\"xml-a\":1}}\n");
    // Upper case with NOPRESERVECASE (HRCDRHCDIRC9), and still without the #.
    let upper = fixed("NOPRESERVECASE", "01 #Grp.\n   05 #Ac PIC 9 VALUE 1.\n01 D PIC X(80).", "    XML GENERATE D FROM #Grp\n    DISPLAY FUNCTION TRIM(D)");
    assert_eq!(shown(lowered_as(&upper, SourceFormat::FIXED)), "<GRP><AC>1</AC></GRP>\n");
}

/// The guide on these names, `docs/using/json-names.md`: its program in each language, the lines to keep the #, and the
/// messages it quotes, which are those of the tests before this one (AseJ0ppO6JrB4gBS5rE5FA of Visual COBOL 11.0).
#[test]
fn guide_on_names_with_a_number_sign_ase_j0ppo6jrb4gbs5re5fa() {
    let pages = [
        include_str!("../../../../docs/using/json-names.md"),
        include_str!("../../../../docs/zh/using/json-names.md"),
        include_str!("../../../../docs/ja/using/json-names.md"),
    ]
    .map(|p| p.replace("\r\n", "\n"));
    let blocks = |page: &str| -> Vec<String> { page.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect() };
    let [program, remedy] = &blocks(&pages[0])[..] else { panic!("two examples") };
    assert!(pages.iter().all(|p| blocks(p) == [program.clone(), remedy.clone()]));
    let (json, xml) = ("{\"msg\":{\"pid\":12}}", "<msg><pid>12</pid></msg>");
    assert_eq!(shown(lowered_as(program, SourceFormat::FIXED)), format!("{json}\n{xml}\n1289\n"));
    assert!(pages.iter().all(|p| p.contains(&format!("`{json}`")) && p.contains(&format!("`{xml}`"))));
    // The remedy instead of the statements: written with the #, and read again from what was written.
    let (head, _) = program.split_once("           JSON GENERATE").unwrap();
    let (generate, parse) = remedy.split_once("           JSON PARSE").unwrap();
    let kept = format!("{head}{generate}           DISPLAY FUNCTION TRIM(TEXT-OF)\n           MOVE 0 TO #pid\n           JSON PARSE{parse}           DISPLAY #pid\n           STOP RUN.\n");
    assert_eq!(shown(lowered_as(&kept, SourceFormat::FIXED)), "{\"msg\":{\"#pid\":12}}\n0012\n");
    for message in ["`not supported: two items of … with the name pid`", "`not supported: ##A in XML, as #a is not a valid name there`"] {
        assert!(pages.iter().all(|p| p.contains(message)), "{message}");
    }
}

/// The data of the tests on items after an OCCURS DEPENDING ON: the bytes of G are R.
const BEHIND: &str = "01 N PIC 9 COMP-5 VALUE 2.\n01 M PIC 9 COMP-5 VALUE 1.\n01 G.\n   05 A PIC X.\n   05 T OCCURS 1 TO 3 DEPENDING ON N.\n      10 B PIC X.\n      10 C PIC 9.\n   \
                      05 K PIC X(2).\n   05 S.\n      10 P PIC X OCCURS 1 TO 3 DEPENDING ON M.\n   05 Z PIC 9(2).\n01 R REDEFINES G PIC X(14).\n01 D PIC X(200).\n01 I PIC 9(3).";

/// The codes of JSON PARSE, and the bytes of the group.
const CODES: &str = "MOVE JSON-CODE TO I\nDISPLAY I WITH NO ADVANCING\nMOVE JSON-STATUS TO I\nDISPLAY ' ' I ' ' R";

/// NOODOSLIDE, the default: "the position of the data items following the table is not changed" (HRLHLHPDF40F of
/// Enterprise Developer 2.1), and the tutorial has such a group with several tables (abk1742952287635,
/// cpb1742952288102 of Enterprise Developer 12.0). GENERATE writes the occurrences which there are, then the next item.
#[test]
fn generate_of_items_after_a_table_hrlhlhpdf40f_abk1742952287635() {
    let start = "MOVE 'ab1c2d3KKpqr42' TO R";
    let generate = |verb: &str, from: &str, phrases: &str| format!("{start}\n{verb} GENERATE D FROM {from} COUNT I {phrases}\nDISPLAY D(1:I)");
    let all = "{\"G\":{\"A\":\"a\",\"T\":[{\"B\":\"b\",\"C\":1},{\"B\":\"c\",\"C\":2}],\"K\":\"KK\",\"S\":{\"P\":[\"p\"]},\"Z\":42}}\n";
    check(BEHIND, &generate("JSON", "G", ""), all);
    // The item keeps its place and value when the number changes.
    check(BEHIND, &format!("{start}\nMOVE 3 TO N\nMOVE 'xy' TO K\nMOVE 1 TO N\nJSON GENERATE D FROM G COUNT I\nDISPLAY D(1:I)"), &all.replace(",{\"B\":\"c\",\"C\":2}", "").replace("KK", "xy"));
    check(BEHIND, &generate("JSON", "G", "NAME OF K IS 'key' SUPPRESS C S"), "{\"G\":{\"A\":\"a\",\"T\":[{\"B\":\"b\"},{\"B\":\"c\"}],\"key\":\"KK\",\"Z\":42}}\n");
    check(BEHIND, &generate("JSON", "G", "SUPPRESS T Z WHEN ZERO"), "{\"G\":{\"A\":\"a\",\"K\":\"KK\",\"S\":{\"P\":[\"p\"]},\"Z\":42}}\n");
    // A part of the group.
    check(BEHIND, &generate("JSON", "T(2)", ""), "{\"T\":{\"B\":\"c\",\"C\":2}}\n");
    check(BEHIND, &generate("JSON", "S", ""), "{\"S\":{\"P\":[\"p\"]}}\n");
    check(BEHIND, &generate("JSON", "K", ""), "{\"K\":\"KK\"}\n");
    check(BEHIND, &generate("JSON", "T", "NAME OF T IS OMITTED"), "[{\"B\":\"b\",\"C\":1},{\"B\":\"c\",\"C\":2}]\n");
    // A receiver which is too small (JSON-CODE 1), in an IF.
    let small = "01 E PIC X(9).";
    check(
        &format!("{BEHIND}\n{small}"),
        &format!("{start}\nIF N = 2\nJSON GENERATE E FROM G COUNT I ON EXCEPTION DISPLAY 'short ' E I NOT ON EXCEPTION DISPLAY 'fits' END-JSON\nJSON GENERATE D FROM G ON EXCEPTION DISPLAY 'short' NOT ON EXCEPTION DISPLAY 'fits' END-JSON\nEND-IF"),
        "short {\"G\":{\"A\"009\nfits\n",
    );
    // The same rule places the items for XML (HRLHLHPDFC0G). The table is no attribute, the item after it is one.
    check(BEHIND, &generate("XML", "G", ""), "<G><A>a</A><T><B>b</B><C>1</C></T><T><B>c</B><C>2</C></T><K>KK</K><S><P>p</P></S><Z>42</Z></G>\n");
    let data = "01 N PIC 9 VALUE 2.\n01 G.\n   05 T PIC X OCCURS 1 TO 3 DEPENDING ON N VALUE 't'.\n   05 K PIC X(2) VALUE 'kk'.\n01 D PIC X(99).\n01 E PIC X(9).\n01 I PIC 9(3).";
    check(data, "XML GENERATE D FROM G COUNT I WITH ATTRIBUTES\nDISPLAY D(1:I)", "<G K=\"kk\"><T>t</T><T>t</T></G>\n");
    check(data, "XML GENERATE E FROM G COUNT I\nDISPLAY E I\nMOVE XML-CODE TO I\nDISPLAY I", "<G><T>t</009\n400\n");
}

/// Where the group is, what else is in it, and what tells the number of occurrences (HRLHLHPDF40F of Enterprise
/// Developer 2.1).
#[test]
fn generate_of_items_after_a_table_in_other_groups_hrlhlhpdf40f() {
    let of = |count: &str, items: &str| format!("01 G.\n{items}   05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n   05 K PIC X(2) VALUE 'kk'.\n{count}\n01 D PIC X(99).");
    let generate = "MOVE 2 TO N\nMOVE 'a' TO T(1)\nMOVE 'b' TO T(2)\nJSON GENERATE D FROM G\nDISPLAY FUNCTION TRIM(D)";
    for count in ["PIC S9(4)", "PIC S9(4) COMP-3", "PIC 9(4) COMP-5", "PIC 9(4) COMP-X"] {
        check(&of(&format!("01 N {count}."), ""), generate, "{\"G\":{\"T\":[\"a\",\"b\"],\"K\":\"kk\"}}\n");
    }
    // In the group itself, before the table: written as an item.
    check(&of("", "   05 N PIC 9.\n"), generate, "{\"G\":{\"N\":2,\"T\":[\"a\",\"b\"],\"K\":\"kk\"}}\n");
    // In LOCAL-STORAGE, EXTERNAL, and in LINKAGE with the number there too.
    let shows = "\nJSON GENERATE D FROM G\nDISPLAY FUNCTION TRIM(D)\nGOBACK.\n";
    let group = "   05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n   05 K PIC X(2).\n";
    let head = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n");
    let fill = "PROCEDURE DIVISION.\nMOVE 2 TO N\nMOVE 'a' TO T(1)\nMOVE 'b' TO T(2)\nMOVE 'kk' TO K";
    let local = format!("{}WORKING-STORAGE SECTION.\n01 D PIC X(99).\nLOCAL-STORAGE SECTION.\n01 N PIC 9.\n01 G.\n{group}{fill}{shows}", head("T"));
    let external = format!("{}WORKING-STORAGE SECTION.\n01 D PIC X(99).\n01 N PIC 9.\n01 G EXTERNAL.\n{group}{fill}{shows}", head("T"));
    let linkage = format!(
        "{}WORKING-STORAGE SECTION.\n01 N PIC 9.\n01 G.\n{group}{fill}\nCALL 'I' USING N G\nGOBACK.\n{}WORKING-STORAGE SECTION.\n01 D PIC X(99).\nLINKAGE SECTION.\n01 N PIC 9.\n01 G.\n{group}PROCEDURE DIVISION USING N G.{shows}END PROGRAM I.\nEND PROGRAM T.\n",
        head("T"),
        head("I")
    );
    // The called program gets N and G as they are in T.
    for source in [local, external, linkage.replace("CALL 'I' USING N G", "CALL 'I' USING N R").replacen("   05 K PIC X(2).\n", "   05 K PIC X(2).\n01 R REDEFINES G PIC X(5).\n", 1)] {
        assert_eq!(shown(lowered_as(&source, SourceFormat::FREE)), "{\"G\":{\"T\":[\"a\",\"b\"],\"K\":\"kk\"}}\n", "{source}");
    }
    // Two tables with one number; items which are passed over: FILLER, REDEFINES, and a level 88.
    let more = "01 N PIC 9.\n01 G.\n   05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n   05 FILLER PIC X VALUE 'f'.\n   05 U PIC 9 OCCURS 0 TO 3 DEPENDING ON N VALUE 7.\n   \
                05 K PIC X(2) VALUE 'kk'.\n      88 IS-K VALUE 'kk'.\n   05 L REDEFINES K PIC 9(2).\n   05 W PIC S9(9) COMP SYNC VALUE 5.\n01 D PIC X(99).";
    check(more, generate, "{\"G\":{\"T\":[\"a\",\"b\"],\"U\":[7,7],\"K\":\"kk\",\"W\":5}}\n");
}

/// [] for a table without occurrences: "{"table-name":[]}" (c5hUvFM3~REdTprn24lLIg of Visual COBOL 11.0, general rule 8), as
/// the output of the tutorial, whose table has 1 TO 5 and the number 0 (cpb1742952288102 of Enterprise Developer 12.0).
/// The null of Appendix B (GUID-6466D4E3 of 11.0) for a group with nothing but such tables is not taken, as the tutorial
/// shows `"child":[]` in one. No page tells it for XML (UXJ002).
#[test]
fn table_without_occurrences_c5huvfm3_redtprn24lllig_cpb1742952288102() {
    let start = "MOVE 'ab1c2d3KKpqr42' TO R\nMOVE 0 TO N\nMOVE 0 TO M";
    check(BEHIND, &format!("{start}\nJSON GENERATE D FROM G COUNT I\nDISPLAY D(1:I)"), "{\"G\":{\"A\":\"a\",\"T\":[],\"K\":\"KK\",\"S\":{\"P\":[]},\"Z\":42}}\n");
    check(BEHIND, &format!("{start}\nJSON GENERATE D FROM T COUNT I NAME OF T IS OMITTED\nDISPLAY D(1:I)"), "[]\n");
    let xml = shown(lowered(BEHIND, &format!("{start}\nXML GENERATE D FROM G")));
    assert!(xml.contains("not supported: T without occurrences, as the manuals of Micro Focus do not tell what XML has then (UXJ002 "), "{xml}");
}

/// "The value of the data item referenced by data-name-1 must fall within the range of integer-1 through integer-2"
/// (HRLHLHPDF40F of Enterprise Developer 2.1, general rule 4b). The run ends at the statement, and nothing is written. What a number
/// below integer-1 does is the point URR060, which these statements follow as all others.
#[test]
fn number_of_occurrences_out_of_range_hrlhlhpdf40f() {
    let data = "01 N PIC S9 VALUE 2.\n01 G.\n   05 T PIC X OCCURS 2 TO 4 DEPENDING ON N VALUE 't'.\n   05 K PIC X VALUE 'k'.\n01 D PIC X(40) VALUE 'before'.";
    let generate = |verb: &str, n: i32| format!("MOVE {n} TO N\n{verb} GENERATE D FROM G\nDISPLAY FUNCTION TRIM(D)");
    check(data, &generate("JSON", 2), "{\"G\":{\"T\":[\"t\",\"t\"],\"K\":\"k\"}}\n");
    check(data, &generate("JSON", 4), "{\"G\":{\"T\":[\"t\",\"t\",\"t\",\"t\"],\"K\":\"k\"}}\n");
    let with = |data: &str, procedure: &str, policy: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
        shown(lowered_with(&source, SourceFormat::FREE, policy))
    };
    let parse = |n: i32| format!("MOVE {n} TO N\nMOVE '{{\"G\":{{\"T\":[\"a\"]}}}}' TO D\nJSON PARSE D INTO G\nDISPLAY T(1)");
    for n in [-1, 0, 1, 5] {
        let text = format!("the number of occurrences of T is {n}, and has to be from 2 to 4");
        for procedure in [generate("JSON", n), generate("XML", n), parse(n)] {
            for policy in ["refuse", "measured", "URR060=unguaranteed"] {
                let told = with(data, &procedure, policy);
                match n {
                    // No level accepts what the table does not have.
                    -1 | 5 => assert_eq!(told, text, "{policy}: {procedure}"),
                    _ if policy != "URR060=unguaranteed" => assert!(told.starts_with(&format!("{text} (URR060 ")), "{policy}: {procedure}: {told}"),
                    _ => assert!(!told.contains("the number of occurrences"), "{policy}: {procedure}: {told}"),
                }
            }
        }
    }
    // Where the point is accepted the number counts as it is.
    let accepted = |data: &str, procedure: &str| with(data, procedure, "URR060=unguaranteed");
    assert_eq!(accepted(data, &generate("JSON", 1)), "{\"G\":{\"T\":[\"t\"],\"K\":\"k\"}}\n");
    assert_eq!(accepted(data, &generate("JSON", 0)), "{\"G\":{\"T\":[],\"K\":\"k\"}}\n");
    assert_eq!(accepted(data, &generate("XML", 1)), "<G><T>t</T><K>k</K></G>\n");
    let none = accepted(data, &generate("XML", 0));
    assert!(none.contains("not supported: T without occurrences") && none.contains("(UXJ002 "), "{none}");
    assert_eq!(accepted(data, &parse(1)), "a\n");
    assert_eq!(accepted(data, &parse(0).replace("DISPLAY T(1)", "DISPLAY K")), "k\n");
    // A table at the end of the group: the length of the group needs the number first, and no page tells what a smaller one does (URR060).
    let end = data.replace(".\n   05 K PIC X VALUE 'k'", "");
    for verb in ["JSON", "XML"] {
        let text = shown(lowered(&end, &generate(verb, 1)));
        assert!(text.starts_with("the number of occurrences in G is 1, and has to be from 2 to 4 (URR060 "), "{verb}: {text}");
    }
    assert_eq!(accepted(&end, &generate("JSON", 1)), "{\"G\":{\"T\":[\"t\"]}}\n");
    assert_eq!(accepted(&end, &generate("XML", 1)), "<G><T>t</T></G>\n");
    check(&end, &generate("JSON", 5), "the number of occurrences in G is 5, and has to be from 2 to 4");
    // JSON PARSE looks at the number only where the text has the table, GENERATE always, also of a table with SUPPRESS: the receiver has to
    // have room for what there would be without it.
    check(data, "MOVE 1 TO N\nMOVE '{\"G\":{\"K\":\"x\"}}' TO D\nJSON PARSE D INTO G\nDISPLAY K", "x\n");
    let suppressed = "MOVE 1 TO N\nJSON GENERATE D FROM G SUPPRESS T\nDISPLAY FUNCTION TRIM(D)";
    let text = with(data, suppressed, "refuse");
    assert!(text.starts_with("the number of occurrences of T is 1, and has to be from 2 to 4 (URR060 "), "{text}");
    assert_eq!(accepted(data, suppressed), "{\"G\":{\"K\":\"k\"}}\n");
    // 0 for `1 TO`, but nothing less.
    let one = data.replace("2 TO 4", "1 TO 4");
    check(&one, &generate("JSON", 0), "{\"G\":{\"T\":[],\"K\":\"k\"}}\n");
    check(&one, &generate("JSON", -1), "the number of occurrences of T is -1, and has to be from 0 to 4");
}

/// JSON PARSE fills at most as many occurrences as the number tells, and puts the items after the table in their
/// place behind the room for all occurrences (HRLHLHPDF40F of Enterprise Developer 2.1); JSON-STATUS is 8 for fewer
/// and 16 for more elements, 64 for null in a table, 32 for null, 256 for text which is cut off
/// (Te7r39ko5rMv~XQbY~dwAg, XFDxownIyb4srCaYz71Jpw of Visual COBOL 11.0).
#[test]
fn parse_into_items_after_a_table_hrlhlhpdf40f_te7r39ko5rmv_xqby_dwag() {
    let parse = |json: &str, before: &str, phrases: &str| format!("MOVE ALL '.' TO R\n{before}\nMOVE '{json}' TO D\nJSON PARSE D INTO G {phrases} END-JSON\n{CODES}");
    let t = "\"T\":[{\"B\":\"b\",\"C\":1},{\"B\":\"c\",\"C\":2}]";
    let rest = "\"K\":\"KK\",\"S\":{\"P\":[\"p\"]},\"Z\":42";
    check(BEHIND, &parse(&format!("{{\"G\":{{\"A\":\"a\",{t},{rest}}}}}"), "", ""), "000 000 ab1c2..KKp..42\n");
    // The item after the table is first in the text.
    check(BEHIND, &parse(&format!("{{\"G\":{{{rest},{t},\"A\":\"a\"}}}}"), "", ""), "000 000 ab1c2..KKp..42\n");
    check(BEHIND, &parse(&format!("{{\"G\":{{\"A\":\"a\",{t},{rest}}}}}"), "MOVE 3 TO N", ""), "000 008 ab1c2..KKp..42\n");
    check(BEHIND, &parse(&format!("{{\"G\":{{\"A\":\"a\",{t},{rest}}}}}"), "MOVE 1 TO N", ""), "000 016 ab1....KKp..42\n");
    check(BEHIND, &parse(&format!("{{\"G\":{{\"A\":\"a\",{t},{rest}}}}}"), "MOVE 0 TO N", ""), "000 016 a......KKp..42\n");
    check(BEHIND, &parse(&format!("{{\"G\":{{\"A\":\"a\",\"T\":[],{rest}}}}}"), "", ""), "000 008 a......KKp..42\n");
    check(BEHIND, &parse("{\"G\":{\"A\":\"a\",\"T\":[null,{\"B\":\"c\",\"C\":2}],\"K\":null,\"S\":{\"P\":[\"p\"]},\"Z\":42}}", "", ""), "000 096 a..c2....p..42\n");
    check(BEHIND, &parse(&format!("{{\"G\":{{\"A\":\"a\",{t},{}}}}}", rest.replace("KK", "long")), "", ""), "000 256 ab1c2..lop..42\n");
    // NAME, and SUPPRESS, which leaves the item as it is (JSON-STATUS 2 for its name).
    check(BEHIND, &parse(&format!("{{\"G\":{{\"A\":\"a\",{t},{}}}}}", rest.replace("\"K\"", "\"key\"")), "", "NAME OF K IS 'key' SUPPRESS Z"), "000 002 ab1c2..KKp....\n");
    check(BEHIND, "MOVE ALL '.' TO R\nMOVE '[{\"B\":\"b\",\"C\":1}]' TO D\nJSON PARSE D INTO T NAME OF T IS OMITTED END-JSON\nDISPLAY R", ".b1...........\n");
    // JSON-CODE 104 in the item after the table.
    check(
        BEHIND,
        "MOVE '{\"G\":{\"Z\":\"x\"}}' TO D\nJSON PARSE D INTO G ON EXCEPTION DISPLAY 'wrong' NOT ON EXCEPTION DISPLAY 'right' END-JSON\nMOVE JSON-CODE TO I\nDISPLAY I",
        "wrong\n104\n",
    );
}

/// "identifier-2 … must not" hold the item with the number (rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL 11.0); a group of the
/// same record without it can be parsed. Receiver and group must not overlap (c5hUvFM3~REdTprn24lLIg, syntax rule 8).
#[test]
fn what_parse_and_generate_refuse_ro5pkrtyxxpyrfrc_2cbqw_c5huvfm3_redtprn24lllig() {
    let data = "01 H.\n   05 N PIC 9 VALUE 2.\n   05 G.\n      10 T PIC X OCCURS 1 TO 3 DEPENDING ON N VALUE '.'.\n      10 K PIC X(2) VALUE '..'.\n01 R REDEFINES H PIC X(6).\n01 D PIC X(99).";
    refused(data, "JSON PARSE D INTO H", "N cannot be in what JSON PARSE changes");
    check(data, "MOVE '{\"G\":{\"T\":[\"a\",\"b\"],\"K\":\"kk\"}}' TO D\nJSON PARSE D INTO G\nDISPLAY R", "2ab.kk\n");
    let end = shown(lowered(BEHIND, "MOVE 'ab1c2d3KKpqr42' TO R\nJSON GENERATE K FROM G"));
    assert!(end.contains("overlaps another item of the same statement"), "{end}");
    let end = shown(lowered(BEHIND, "MOVE 'ab1c2d3KKpqr42' TO R\nJSON GENERATE D FROM G COUNT Z"));
    assert!(end.contains("overlaps another item of the same statement"), "{end}");
    // A table with DEPENDING ON in another table needs ODOSLIDE (GUID-C0AA0079 of Visual COBOL 11.0; HRLHLHPDF40F, syntax rule 8b).
    let nested = "01 N PIC 9 VALUE 1.\n01 M PIC 9 VALUE 1.\n01 G.\n   05 T OCCURS 1 TO 3 DEPENDING ON N.\n      10 U PIC X OCCURS 1 TO 2 DEPENDING ON M.\n      10 V PIC X.\n   05 K PIC X.\n01 D PIC X(99).";
    for statement in ["JSON GENERATE D FROM G", "JSON PARSE D INTO G", "XML GENERATE D FROM G", "JSON GENERATE D FROM T(1)"] {
        refused(nested, statement, "as an OCCURS DEPENDING ON is in another table, which needs ODOSLIDE");
    }
    // "Data-name-1 … must not follow an item that contains an OCCURS DEPENDING ON clause" (HRLHLHPDF40F, general rule 3).
    let after = "01 M PIC 9 VALUE 1.\n01 G.\n   05 T PIC X OCCURS 1 TO 3 DEPENDING ON M.\n   05 N PIC 9.\n   05 U PIC X OCCURS 1 TO 3 DEPENDING ON N.\n01 D PIC X(99).";
    refused(after, "JSON GENERATE D FROM G", "N cannot have a number of occurrences, as it is after an OCCURS DEPENDING ON itself");
    // OCCURS UNBOUNDED cannot be in JSON PARSE (rO5PKRtYxXpyRfrc_2cbqw, syntax rule 15; GUID-B0078DBA). GENERATE is in table_cases.
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D PIC X(99).\nLINKAGE SECTION.\n01 N PIC 9.\n01 G.\n   05 T PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N.\nPROCEDURE DIVISION USING N G.\nJSON PARSE D INTO G\nGOBACK.\n";
    let errors = lowered_as(source, SourceFormat::FREE).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("G cannot be in JSON PARSE, as it has OCCURS UNBOUNDED")), "{errors:?}");
    // The record of a file has all occurrences too, whatever their number is (HRLHLHPDF40F), and so its characters are all of them
    // (HRLHLHPDF40I): 5 bytes are written with N = 2.
    let path = std::env::temp_dir().join(format!("cobaltite-json-record-{}.dat", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let file = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'RECORD-FILE'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 G.\n   05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n   05 K PIC X(2).\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 2.\n01 D PIC X(99).\nPROCEDURE DIVISION.\nOPEN OUTPUT F\nMOVE 'ab.kk' TO G\nJSON GENERATE D FROM G\nDISPLAY FUNCTION TRIM(D)\nDISPLAY G\nWRITE G\nCLOSE F\nGOBACK.\n";
    let file = file.replace("RECORD-FILE", &path.display().to_string());
    assert_eq!(shown(lowered_as(&file, SourceFormat::FREE)), "{\"G\":{\"T\":[\"a\",\"b\"],\"K\":\"kk\"}}\nab.kk\n");
    assert_eq!(std::fs::read(&path).unwrap(), b"ab.kk");
    std::fs::remove_file(&path).unwrap();
    // The group in other statements: with NOODOSLIDE it is "considered as always having the maximum number of occurrences,
    // irrespective of the value of data-name-1" (HRLHLHPDF40F); INITIALIZE sets the maximum number (HRLHLHPDF90B of 11.0).
    for (statement, expected) in [("DISPLAY G", "ab1c2d3KKpqr42\n"), ("MOVE G TO D\nDISPLAY D(1:14)", "ab1c2d3KKpqr42\n"), ("INITIALIZE G\nDISPLAY R", "  0 0 0     00\n")] {
        check(BEHIND, &format!("MOVE 'ab1c2d3KKpqr42' TO R\nJSON GENERATE D FROM G\n{statement}"), expected);
    }
}

/// ODOSLIDE: the items after the table are directly behind its occurrences (HRLHLHPDF40F of Enterprise Developer 2.1), so
/// the same text goes to other places. ODOOSVS and DIALECT"ENTCOBOL" set it (HRCDRHCDIR4N, HRCDRHCDIRB5 of Visual COBOL 2.3
/// Update 2). Java refuses such items.
#[test]
fn json_with_odoslide_hrlhlhpdf40f() {
    let data = "01 N PIC 9 VALUE 2.\n01 G.\n   05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n   05 K PIC X(2).\n01 R REDEFINES G PIC X(5).\n01 D PIC X(99).";
    let procedure = "    MOVE '.....' TO R\n    MOVE '{\"G\":{\"T\":[\"a\",\"b\"],\"K\":\"kk\"}}' TO D\n    JSON PARSE D INTO G\n    DISPLAY R\n    MOVE SPACES TO D\n\
                     \x20   JSON GENERATE D FROM G\n    DISPLAY FUNCTION TRIM(D)\n    XML GENERATE D FROM G\n    DISPLAY FUNCTION TRIM(D(1:39))";
    let texts = "{\"G\":{\"T\":[\"a\",\"b\"],\"K\":\"kk\"}}\n<G><T>a</T><T>b</T><K>kk</K></G>\n";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED));
    assert_eq!(run("ODOSLIDE"), format!("abkk.\n{texts}"));
    assert_eq!(run("NOODOSLIDE"), format!("ab.kk\n{texts}"));
    let nested = "01 N PIC 9 VALUE 2.\n01 M PIC 9 VALUE 1.\n01 G.\n   05 T OCCURS 1 TO 3 DEPENDING ON N.\n      10 U PIC X OCCURS 1 TO 2 DEPENDING ON M.\n      10 V PIC X.\n   05 K PIC X.\n01 D PIC X(99).";
    let fill = "    MOVE 'a' TO U(1 1)\n    MOVE 'b' TO V(1)\n    MOVE 'c' TO U(2 1)\n    MOVE 'd' TO V(2)\n    MOVE 'k' TO K\n    JSON GENERATE D FROM G\n    DISPLAY FUNCTION TRIM(D)";
    for (set, code) in [("ODOOSVS", "UDI014"), ("DIALECT\"ENTCOBOL\"", "UDI030")] {
        let errors = lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(code)), "{set}: {errors:?}");
    }
    // The number of occurrences has its range here too (general rule 4b).
    let few = data.replace("VALUE 2", "VALUE 1").replace("1 TO 3", "2 TO 3");
    let generate = "    MOVE 'akk' TO R\n    JSON GENERATE D FROM G\n    DISPLAY FUNCTION TRIM(D)";
    let text = shown(lowered_as(&fixed("ODOSLIDE", &few, generate), SourceFormat::FIXED));
    assert!(text.starts_with("the number of occurrences in G is 1, and has to be from 2 to 3 (URR060 "), "{text}");
    assert_eq!(shown(lowered_as(&fixed("ODOSLIDE", &few.replace("2 TO 3", "1 TO 3"), generate), SourceFormat::FIXED)), "{\"G\":{\"T\":[\"a\"],\"K\":\"kk\"}}\n");
    // No page tells the slack bytes of an item that moves.
    let sync = "01 N PIC 9 VALUE 2.\n01 G.\n   05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n   05 B PIC S9(9) COMP SYNC.\n01 D PIC X(99).";
    let errors = lowered_as(&fixed("ODOSLIDE", sync, "    JSON GENERATE D FROM G"), SourceFormat::FIXED).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("as there are both SYNCHRONIZED and something after an OCCURS DEPENDING ON")), "{errors:?}");
    assert_eq!(shown(lowered_as(&fixed("ODOSLIDE", nested, fill), SourceFormat::FIXED)), "{\"G\":{\"T\":[{\"U\":[\"a\"],\"V\":\"b\"},{\"U\":[\"c\"],\"V\":\"d\"}],\"K\":\"k\"}}\n");
}

/// The JSON PARSE of the tutorial (omh1742952288002 of Enterprise Developer 12.0) with the text of its Appendix B
/// (cpb1742952288102): JSON-STATUS is 1 for _reference, 2 for reference and 8 for the short tables. No page tells the code
/// page of the euro in PIC X(7) (UXJ029): refused by default; with `unguaranteed` it is in the encoding of the source, here the
/// three bytes of UTF-8, so that the text is cut off (256).
#[test]
fn tutorial_on_json_parse_omh1742952288002() {
    let data = "01 COBOL-STRUCTURE.\n   03 firstName PIC X(50).\n   03 lastName PIC X(50).\n   03 age PIC 9(04).\n   03 postalAddress.\n      05 street PIC X(50).\n      05 town PIC X(50).\n      \
                05 county PIC X(50).\n   03 phoneNumber occurs 1 to 5 times\n         depending on num-of-phones.\n      05 typ PIC X(06).\n      05 num PIC 9(09).\n   03 _reference PIC X(12).\n   \
                03 children.\n      05 child PIC X(50) occurs 1 to 5 times\n         depending on num-of-children.\n   03 pets PIC X(10) occurs 1 to 5 times\n         depending on num-of-pets.\n   \
                03 salary PIC X(7).\n01 num-of-phones PIC 9(04) comp-5 value 5.\n01 num-of-children PIC 9(04) comp-5 value 5.\n01 num-of-pets PIC 9(04) comp-5 value 5.\n01 I PIC 9(3).\n\
                01 J.\n   03 PIC X(50) VALUE '{\"COBOL-STRUCTURE\":{\"firstName\":\"Justin\",'.\n   03 PIC X(50) VALUE '\"lastName\":\"Case\",\"age\":24,\"postalAddress\":'.\n   \
                03 PIC X(50) VALUE '{\"street\":\"221B Baker Street\",'.\n   03 PIC X(50) VALUE '\"town\":\"Westminster\",\"county\":\"London\"},'.\n   \
                03 PIC X(50) VALUE '\"phoneNumber\":[{\"typ\":\"Work\",\"num\":972301212},'.\n   03 PIC X(50) VALUE '{\"typ\":\"Home\",\"num\":972243688}],'.\n   \
                03 PIC X(50) VALUE '\"reference\":\"NS9999\",\"children\":{\"child\":[]},'.\n   03 PIC X(50) VALUE '\"pets\":[\"Cat\",\"Dog\",\"Canary\"],'.\n   03 PIC X(50) VALUE '\"salary\":\"€40,000\"}}'.";
    let procedure = "    MOVE SPACES TO salary\n    JSON PARSE J INTO COBOL-STRUCTURE\n    MOVE JSON-CODE TO I\n    DISPLAY I\n    MOVE JSON-STATUS TO I\n    DISPLAY I\n    \
                     DISPLAY firstName(1:7) lastName(1:5) age\n    DISPLAY town\n    DISPLAY num(2) pets(3) salary '|'";
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
    let refused = shown(lowered_as(&source, SourceFormat::FREE));
    assert!(refused.starts_with("not supported: characters other than ASCII for salary in JSON (UXJ029 "), "{refused}");
    let shown_first = format!("Justin Case 0024\n{:<50}\n972243688Canary    ", "Westminster");
    let plain = shown(lowered_as(&source.replace('€', "E"), SourceFormat::FREE));
    assert_eq!(plain, format!("000\n011\n{shown_first}E40,000|\n"));
    let accepted = shown(lowered_with(&source, SourceFormat::FREE, "UXJ029=unguaranteed"));
    assert_eq!(accepted, format!("000\n267\n{shown_first}€40,0|\n"));
}

/// The receiver, the item of COUNT and the text in the room of a table for occurrences which it does not have. Where something is
/// behind the table, "all group items containing the table are considered as always having the maximum number of occurrences"
/// (HRLHLHPDF40F of Enterprise Developer 2.1), so they overlap the group, which is an error (c5hUvFM3~REdTprn24lLIg, syntax rule 8).
/// A group at the end of the record goes to its last occurrence, and what is behind is not in it.
#[test]
fn receiver_in_unused_occurrences_hrlhlhpdf40f() {
    let data = "01 N PIC 9 VALUE 1.\n01 G.\n   05 T PIC X(20) OCCURS 1 TO 4 DEPENDING ON N.\n   05 K PIC X.\n01 R REDEFINES G.\n   05 PIC X(20).\n   05 D PIC X(50).\n   05 C PIC 9(3).\n   05 PIC X(8).\n01 E PIC X(200).";
    let statements = [
        ("JSON GENERATE D FROM G", "D overlaps another item of the same statement"),
        ("XML GENERATE D FROM G", "D overlaps another item of the same statement"),
        ("JSON GENERATE E FROM G COUNT C", "E overlaps another item of the same statement"),
        ("MOVE '{\"G\":{\"K\":\"x\"}}' TO D\nJSON PARSE D INTO G", "D overlaps G"),
    ];
    for (statement, told) in statements {
        for n in [1, 4] {
            check(data, &format!("MOVE SPACES TO R\nMOVE {n} TO N\n{statement}\nDISPLAY 'after'"), told);
        }
    }
    // K behind the group, in its record.
    let behind = data.replace("01 G.\n   05 T", "01 RR.\n   03 G.\n   05 T").replace("05 K PIC X", "03 K PIC X").replace("REDEFINES G", "REDEFINES RR");
    for n in [1, 4] {
        check(&behind, &format!("MOVE SPACES TO R\nMOVE {n} TO N\nJSON GENERATE D FROM G\nDISPLAY 'after'"), statements[0].1);
    }
    let end = data.replace("\n   05 K PIC X.", "").replace("PIC X(8)", "PIC X(7)");
    let start = "MOVE SPACES TO R\nMOVE 'v' TO T(1)";
    check(&end, &format!("{start}\nJSON GENERATE D FROM G\nDISPLAY FUNCTION TRIM(D)"), "{\"G\":{\"T\":[\"v\"]}}\n");
    check(&end, &format!("{start}\nJSON GENERATE E FROM G COUNT C\nDISPLAY C"), "017\n");
    check(&end, &format!("{start}\nMOVE '{{\"G\":{{\"T\":[\"x\"]}}}}' TO D\nJSON PARSE D INTO G\nDISPLAY FUNCTION TRIM(T(1))"), "x\n");
}

/// The guide on the number of occurrences, `docs/using/json-tables.md`, in each language: its program, its message and what it
/// shows with the remedy (HRLHLHPDF40F of Enterprise Developer 2.1, general rule 4b).
#[test]
fn guide_on_the_number_of_occurrences_hrlhlhpdf40f() {
    let pages = [
        include_str!("../../../../docs/using/json-tables.md"),
        include_str!("../../../../docs/zh/using/json-tables.md"),
        include_str!("../../../../docs/ja/using/json-tables.md"),
    ]
    .map(|p| p.replace("\r\n", "\n"));
    let program = |page: &str| page.split("```cobol\n").nth(1).and_then(|b| b.split("```").next()).unwrap().to_string();
    let source = program(&pages[0]);
    assert!(pages.iter().all(|p| program(p) == source && p.contains("`occurs 1 to 5`")));
    let now = shown(lowered_as(&source, SourceFormat::FIXED));
    let told = "the number of occurrences in G is 1, and has to be from 2 to 5";
    assert!(now.starts_with(&format!("{told} (URR060 ")), "{now}");
    let accepted = shown(lowered_with(&source, SourceFormat::FIXED, "URR060=unguaranteed"));
    assert_eq!(accepted, "{\"g\":{\"t\":[\"v\"]}}\n");
    assert!(pages.iter().all(|p| p.contains("`--unspecified URR060=unguaranteed`")));
    let remedied = shown(lowered_as(&source.replace("occurs 2 to 5", "occurs 1 to 5"), SourceFormat::FIXED));
    assert_eq!(remedied, "{\"g\":{\"t\":[\"v\"]}}\n");
    assert!(pages.iter().all(|p| p.contains(&format!("`{told}`")) && p.contains(&format!("`{}`", remedied.trim_end()))));
    // The receiver in the unused room of the table.
    let unused = |page: &str| page.split("```cobol\n").nth(2).and_then(|b| b.split("```").next()).unwrap().to_string();
    let source = unused(&pages[0]);
    let told = "D overlaps another item of the same statement";
    assert!(pages.iter().all(|p| unused(p) == source && p.contains(&format!("`{told}`")) && p.contains("`01 d pic x(40).`")));
    let now = shown(lowered_as(&source, SourceFormat::FIXED));
    assert_eq!(now, told);
    let outside = source.replace("          05 d    pic x(40).\n", "       01 d pic x(40).\n");
    assert_ne!(outside, source);
    let remedied = shown(lowered_as(&outside, SourceFormat::FIXED));
    assert_eq!(remedied, "{\"g\":{\"t\":[\"v\"],\"k\":\"k\"}}\n");
    assert!(pages.iter().all(|p| p.contains(&format!("`{}`", remedied.trim_end()))));
    // The same with the item behind the group.
    let behind = |page: &str| page.split("```cobol\n").nth(3).and_then(|b| b.split("```").next()).unwrap().to_string();
    let source = behind(&pages[0]);
    assert!(pages.iter().all(|p| behind(p) == source));
    assert_eq!(shown(lowered_as(&source, SourceFormat::FIXED)), told);
    let outside = source.replace("          05 d       pic x(40).\n", "       01 d pic x(40).\n");
    assert_ne!(outside, source);
    assert_eq!(shown(lowered_as(&outside, SourceFormat::FIXED)), "{\"g\":{\"t\":[\"v\"]}}\n");
}

/// WITH DETAIL (AseJ0ppO6JrB4gBS5rE5FA, Te7r39ko5rMv~XQbY~dwAg of Visual COBOL 11.0): a message for each reason of JSON-STATUS
/// (XFDxownIyb4srCaYz71Jpw) and JSON-CODE (fuBtLnZ~pzGPW_x~V7aQ5g). Without a reason the statement runs as without the phrase
/// (ap9ZLBEBQgJvQ8RYDXbucA). No page tells where the messages go and how an offset counts (UXJ030): with a reason the run ends
/// at the statement by default; `unguaranteed` writes the sentences of the tables.
#[test]
fn json_parse_with_detail_xfdxowniyb4srcayz71jpw_fubtlnz_pzgpw_x_v7aq5g() {
    let data = "01 G.\n   05 A PIC X(2) VALUE 'o'.\n   05 N PIC 9(2) VALUE 7.\n   05 T PIC X OCCURS 2 VALUE '-'.\n01 D PIC X(99).\n01 I PIC 9(3).";
    let program = |text: &str, phrases: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nMOVE '{text}' TO D\nJSON PARSE D INTO G WITH DETAIL{phrases} END-JSON\n\
             MOVE JSON-CODE TO I\nDISPLAY I\nMOVE JSON-STATUS TO I\nDISPLAY I\nDISPLAY G\nGOBACK.\n"
        )
    };
    let run = |text: &str, phrases: &str, policy: &str| shown(lowered_with(&program(text, phrases), SourceFormat::FREE, policy));
    let plain = r#"{"G":{"A":"x","N":1,"T":["a","b"]}}"#;
    assert_eq!(run(plain, "", "refuse"), "000\n000\nx 01ab\n");
    assert_eq!(run(plain, " ON EXCEPTION DISPLAY 'E' NOT ON EXCEPTION DISPLAY 'N'", "refuse"), "N\n000\n000\nx 01ab\n");
    // The text, JSON-CODE, JSON-STATUS, G after it, and the messages.
    let cases = [
        (r#"{"G":{"B":"x","N":1,"T":["a","b"]}}"#, 0, 3, "o 01ab", "no data item matched JSON name B.|no JSON name matched A."),
        (r#"{"G":{"A":"x","N":1,"T":["a"]}}"#, 0, 8, "x 01a-", "JSON array T at offset 25 had fewer elements than matching table."),
        (r#"{"G":{"A":"x","N":1,"T":["a","b","c"]}}"#, 0, 16, "x 01ab", "JSON array T at offset 25 had more elements than matching table."),
        (r#"{"G":{"A":null,"N":1,"T":["a","b"]}}"#, 0, 32, "o 01ab", "data item matching JSON name A was unmodified because of value null at offset 11."),
        (r#"{"G":{"A":"x","N":1,"T":["a",null]}}"#, 0, 64, "x 01a-", "JSON array T included null at offset 30, corresponding element unmodified."),
        (r#"{"G":{"A":"x","N":123,"T":["a","b"]}}"#, 0, 128, "x 23ab", "SIZE ERROR during assignment to numeric item from JSON name N at offset 19."),
        (r#"{"G":{"A":"xyz","N":1,"T":["a","b"]}}"#, 0, 256, "xy01ab", "truncation during assignment from JSON name A at offset 11."),
        (r#"{"G":{"A":x}}"#, 100, 0, "o 07--", "JSON text invalid at offset 11."),
        (" ", 101, 0, "o 07--", "JSON text zero-length or entirely whitespace."),
        (r#"{"G":{"A":["x"]}}"#, 104, 0, "o 07--", "JSON name/value pair with name A at offset 11 was incompatible with matching data item."),
        (r#"{"G":{"A":true}}"#, 105, 0, "o 07--", "matching JSON name had value true or false at offset 11."),
        (r#"{"H":1}"#, 106, 3, "o 07--", "no data item matched JSON name H.|no JSON name matched G.|no JSON name matched any data item. Target was unmodified."),
    ];
    for (text, code, status, items, messages) in cases {
        let codes = format!("{code:03}\n{status:03}\n{items}\n");
        let line = program(text, "").lines().position(|l| l.starts_with("JSON PARSE")).unwrap() + 1;
        assert_eq!(run(text, "", "UXJ030=unguaranteed"), codes, "{text}");
        assert_eq!(details(), messages.split('|').map(|m| format!("JSON PARSE on line {line}, {m}\n")).collect::<String>(), "{text}");
        let phrase = if code == 0 { "N" } else { "E" };
        assert_eq!(run(text, " ON EXCEPTION DISPLAY 'E' NOT ON EXCEPTION DISPLAY 'N'", "UXJ030=unguaranteed"), format!("{phrase}\n{codes}"), "{text}");
        for phrases in ["", " ON EXCEPTION DISPLAY 'E'"] {
            let refused = run(text, phrases, "refuse");
            let place = format!("not supported: the messages of JSON PARSE WITH DETAIL on line {line}, for JSON-CODE {code} and JSON-STATUS {status} (UXJ030 ");
            assert!(refused.starts_with(&place) && refused.contains("accepts it with unguaranteed") && details().is_empty(), "{refused}");
        }
        // Without the phrase nothing is written.
        let without = program(text, "").replace(" WITH DETAIL", "");
        assert_eq!((shown(lowered_as(&without, SourceFormat::FREE)), details()), (codes, String::new()), "{text}");
    }
}

/// WITH DETAIL, NAME and SUPPRESS in one statement, as in the pages of the statement (f9Gu28s2yme4ufQn9E818A of Visual COBOL 11.0,
/// urd1742952287901 of Enterprise Developer 12.0): the suppressed item keeps its value, and its name counts as one without an item.
#[test]
fn json_parse_with_detail_and_suppress_f9gu28s2yme4ufqn9e818a() {
    let data = "01 G.\n   05 pid PIC 9(4) VALUE 1300.\n   05 A PIC X(2).\n01 D PIC X(99) VALUE '{\"G\":{\"pid\":7,\"b\":\"x\"}}'.\n01 I PIC 9(3).";
    let source = |policy| {
        let procedure = "JSON PARSE D INTO G WITH DETAIL NAME A IS 'b' SUPPRESS pid END-JSON\nMOVE JSON-STATUS TO I\nDISPLAY I\nDISPLAY G";
        shown(lowered_with(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"), SourceFormat::FREE, policy))
    };
    assert_eq!(source("UXJ030=unguaranteed"), "002\n1300x \n");
    assert_eq!(details(), "JSON PARSE on line 11, no data item matched JSON name pid.\n");
    assert!(source("refuse").starts_with("not supported: the messages of JSON PARSE WITH DETAIL on line 11, for JSON-CODE 0 and JSON-STATUS 2 (UXJ030 "));
}

/// The third run of the tutorial (urd1742952287901 of Enterprise Developer 12.0, its program omh1742952288002 and its text
/// cpb1742952288102): NAME for the group and for _reference, SUPPRESS of lastName, names without an item, and tables with
/// more occurrences than the text has elements. The statement works, and lastName keeps its value.
#[test]
fn third_run_of_the_tutorial_on_json_parse_with_detail_urd1742952287901() {
    let data = "01 basic-person-info.\n   03 firstName PIC X(50).\n   03 lastName PIC X(50) VALUE 'before'.\n   03 age PIC 9(04).\n   03 postalAddress.\n      05 town PIC X(50).\n   \
                03 phoneNumber occurs 1 to 5 times\n         depending on num-of-phones.\n      05 typ PIC X(06).\n      05 num PIC 9(09).\n   03 _reference PIC X(12).\n   \
                03 pets PIC X(10) occurs 1 to 5 times\n         depending on num-of-pets.\n01 num-of-phones PIC 9(04) comp-5 value 5.\n01 num-of-pets PIC 9(04) comp-5 value 5.\n01 I PIC 9(3).\n\
                01 J.\n   03 PIC X(50) VALUE '{\"COBOL-STRUCTURE\":{\"firstName\":\"Justin\",'.\n   03 PIC X(50) VALUE '\"lastName\":\"Case\",\"age\":24,\"postalAddress\":'.\n   \
                03 PIC X(50) VALUE '{\"street\":\"221B Baker Street\",'.\n   03 PIC X(50) VALUE '\"town\":\"Westminster\",\"county\":\"London\"},'.\n   \
                03 PIC X(50) VALUE '\"phoneNumber\":[{\"typ\":\"Work\",\"num\":972301212},'.\n   03 PIC X(50) VALUE '{\"typ\":\"Home\",\"num\":972243688}],'.\n   \
                03 PIC X(50) VALUE '\"reference\":\"NS9999\",\"children\":{\"child\":[]},'.\n   03 PIC X(50) VALUE '\"pets\":[\"Cat\",\"Dog\",\"Canary\"],'.\n   03 PIC X(50) VALUE '\"salary\":\"€40,000\"}}'.";
    let procedure = "    JSON PARSE J INTO basic-person-info WITH DETAIL\n        NAME OF basic-person-info IS 'COBOL-STRUCTURE'\n        _reference of basic-person-info IS 'reference'\n        \
                     SUPPRESS lastName of basic-person-info\n        ON EXCEPTION DISPLAY 'exception'\n    END-JSON\n    MOVE JSON-CODE TO I\n    DISPLAY I\n    MOVE JSON-STATUS TO I\n    DISPLAY I\n    \
                     DISPLAY firstName(1:7) lastName(1:7) age\n    DISPLAY town(1:12) num(2) ' ' _reference(1:7) pets(3)";
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n");
    assert_eq!(
        shown(lowered_with(&source, SourceFormat::FREE, "UXJ030=unguaranteed")),
        "000\n010\nJustin before 0024\nWestminster 972243688 NS9999 Canary    \n"
    );
    let line = source.lines().position(|l| l.trim_start().starts_with("JSON PARSE")).unwrap() + 1;
    let messages = [
        "no data item matched JSON name lastName.",
        "no data item matched JSON name street.",
        "no data item matched JSON name county.",
        "JSON array phoneNumber at offset 215 had fewer elements than matching table.",
        "no data item matched JSON name children.",
        "JSON array pets at offset 358 had fewer elements than matching table.",
        "no data item matched JSON name salary.",
    ];
    assert_eq!(details(), messages.map(|m| format!("JSON PARSE on line {line}, {m}\n")).concat());
}
