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
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Rules::of(Dialect::MicroFocus), ..Options::of(Dialect::MicroFocus) });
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
    refused(data, "JSON PARSE D INTO GRP CONVERTING Ac-No FROM JSON NULL USING SPACE", "is not in the statements for JSON of Micro Focus");
    refused("01 G.\n   05 F COMP-2.\n01 D PIC X(99).", "JSON GENERATE D FROM G", "F here, as it is floating point");
    // The statement has "[]", its Appendix B leaves the table out; 3.0 and 4.0 have null where
    // 5.0 on have "{}".
    let at_run = |data: &str, procedure: &str, expected: &str| {
        let text = shown(lowered(data, procedure));
        assert!(text.contains(expected), "{procedure}: {text}");
    };
    let table = "01 N PIC 9 VALUE 0.\n01 T.\n   05 A PIC X VALUE \"A\".\n   05 E PIC X OCCURS 0 TO 3 DEPENDING ON N.\n01 D PIC X(99).";
    at_run(table, "JSON GENERATE D FROM T", "not supported: E without occurrences");
    at_run(table, "JSON GENERATE D FROM T SUPPRESS A E", "not supported: SUPPRESS which leaves nothing of T");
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
