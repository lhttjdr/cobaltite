// JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE. These are the tests of the interpreter
// (`tests/markup.rs` here) and of the translation to Java (`crates/cobaltite-java/tests/markup.rs`):
// each includes this file, with its own `ran`, which every program here is run by.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::Dialect;

/// The model of a source, or why it is no program.
fn model_of(source: &str, dialect: Dialect) -> Result<cobaltite_semantics::Model, String> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    if !results.valid {
        return Err(format!("syntax: {:?}", results.errors.first()));
    }
    let rules = cobaltite_semantics::Rules::of(dialect);
    let options = cobaltite_semantics::Options { rules: rules.clone(), ..cobaltite_semantics::Options::of(dialect) };
    Ok(cobaltite_semantics::analyze(&results.tree.unwrap(), options))
}

fn lowered_from(model: &cobaltite_semantics::Model) -> Result<Vec<cobaltite_ir::Program>, String> {
    cobaltite_ir::lower(model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e[0].text.clone())
}

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, String> {
    lowered_from(&model_of(source, dialect)?)
}

/// What it displays, and then what is wrong, if anything.
fn shown(source: &str, dialect: Dialect) -> Result<String, String> {
    let model = model_of(source, dialect)?;
    let programs = lowered_from(&model)?;
    let (text, end) = ran(source, &model, &programs);
    Ok(text + &end.err().unwrap_or_default())
}

fn program(data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

#[track_caller]
fn ibm(data: &str, procedure: &str, expected: &str) {
    let text = shown(&program(data, procedure), Dialect::Ibm).unwrap_or_else(|e| panic!("{e}\n{data}\n{procedure}"));
    let text: Vec<_> = text.lines().map(str::trim_end).collect();
    assert_eq!(text.join("\n"), expected, "{procedure}");
}

/// What is told at compile time.
#[track_caller]
fn refused(dialect: Dialect, data: &str, procedure: &str, why: &str) {
    match lowered(&program(data, procedure), dialect) {
        Ok(_) => panic!("is accepted: {procedure}"),
        Err(e) => assert!(e.contains(why), "{e}\n{procedure}"),
    }
}

/// All statements of `cobc.txt`.
#[test]
fn as_cobc() {
    let mut wrong = Vec::new();
    let text = include_str!("cobc.txt").replace('\r', "");
    let cases: Vec<&str> = text.split("=== ").skip(1).collect();
    assert!(cases.len() >= 173, "only {} statements", cases.len());
    for case in cases {
        let (head, rest) = case.split_once('\n').unwrap();
        let (name, width) = head.split_once(' ').unwrap();
        let (environment, rest) = rest.split_once("--- data\n").unwrap();
        let (data, rest) = rest.split_once("--- before\n").unwrap();
        let (before, rest) = rest.split_once("--- ").unwrap();
        let (kind, rest) = rest.split_once(" generate\n").unwrap();
        let (statement, expected) = rest.split_once("\n--- ").unwrap();
        let source = format!(
            "identification division.\nprogram-id. p.\n{environment}data division.\nworking-storage section.\n{data}procedure division.\n{before}\
             move 77 to {kind}-code.\n{kind} generate {statement}\non exception display 'exc ' {kind}-code end-display\n\
             not on exception display 'ok ' {kind}-code end-display end-{kind}.\ndisplay n out(1:{width}) '|'.\nstop run.\n"
        );
        let text = match (shown(&source, Dialect::GnuCobol), expected.strip_prefix("shows\n")) {
            (Err(_), None) => continue,
            (Ok(text), Some(expected)) => {
                let end = text.strip_suffix("|\n").unwrap_or(&text).trim_end_matches(' ');
                if format!("{end}|\n") == expected {
                    continue;
                }
                text
            }
            (Ok(text), None) => text,
            (Err(e), Some(_)) => e,
        };
        wrong.push(format!("{name}: {statement}\n{text}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const GRP: &str = "01 GRP.\n 05 Ac-No PIC AA9999 value 'SX1234'.\n 05 MORE.\n 10 Stuff PIC S99V9 OCCURS 2.\n 05 SSN PIC 999/99/9999 value SPACE.\n\
                   01 d PIC X(250).\n01 i PIC 9(5).\n";
const STUFF: &str = "MOVE 7.8 TO Stuff(1) MOVE -9 TO Stuff(2)";

#[test]
fn json_generate() {
    let show = "DISPLAY d(1:i)";
    ibm(GRP, &format!("{STUFF} JSON GENERATE d FROM GRP COUNT i {show}."), r#"{"GRP":{"Ac-No":"SX1234","MORE":{"Stuff":[7.8,-9.0]},"SSN":" "}}"#);
    ibm(
        GRP,
        &format!("{STUFF} JSON GENERATE d FROM GRP COUNT i NAME OF Stuff IS 'Value' SUPPRESS SSN {show}."),
        r#"{"GRP":{"Ac-No":"SX1234","MORE":{"Value":[7.8,-9.0]}}}"#,
    );
    // d has to be large enough without SUPPRESS (Language Reference of Enterprise COBOL 6.4, p. 376); what is no number there does not matter.
    ibm(GRP, &format!("{STUFF} JSON GENERATE d FROM GRP COUNT i SUPPRESS Ac-No MORE SSN {show}."), r#"{"GRP":{}}"#);
    // What SUPPRESS leaves out without WHEN is not used, so it need not be a number, also not for the room "before any suppression".
    ibm(GRP, &format!("MOVE SPACE TO MORE JSON GENERATE d FROM GRP COUNT i SUPPRESS MORE SSN {show}."), r#"{"GRP":{"Ac-No":"SX1234"}}"#);
    // Too small: 1, and as much as there is room for.
    let small = "01 s PIC X(9).\n01 i PIC 9(5).\n01 A.\n 02 B PIC X(9) VALUE 'x'.";
    ibm(
        small,
        "JSON GENERATE s FROM A COUNT i ON EXCEPTION DISPLAY 'no ' JSON-CODE NOT ON EXCEPTION DISPLAY 'yes' END-JSON DISPLAY s '|' i.",
        "no 000000001\n{\"A\":{\"B\"|00009",
    );
}

#[test]
fn json_null_and_boolean() {
    let data = "01 d PIC X(250).\n01 i PIC 9(5).\n01 A.\n 02 B-data PIC X(10).\n 02 B-ind PIC X.\n 02 OK PIC X.\n 88 IS-OK VALUE 'T' FALSE 'F'.";
    ibm(data, "MOVE SPACE TO A JSON GENERATE d FROM A COUNT i CONVERTING B-data TO JSON NULL USING SPACE SUPPRESS B-ind OK DISPLAY d(1:i).", r#"{"A":{"B-data":null}}"#);
    ibm(data, "MOVE 'Y' TO B-ind JSON GENERATE d FROM A COUNT i INDICATING B-data IS JSON NULL USING 'Y' IN B-ind SUPPRESS OK DISPLAY d(1:i).", r#"{"A":{"B-data":null}}"#);
    ibm(
        data,
        "MOVE 'T' TO OK JSON GENERATE d FROM A COUNT i CONVERTING OK TO JSON BOOLEAN USING IS-OK SUPPRESS B-data B-ind DISPLAY d(1:i)\n\
         MOVE 'x' TO OK JSON GENERATE d FROM A COUNT i CONVERTING OK TO JSON BOOLEAN USING IS-OK SUPPRESS B-data B-ind DISPLAY d(1:i).",
        "{\"A\":{\"OK\":true}}\n{\"A\":{\"OK\":false}}",
    );
    ibm(
        data,
        "MOVE ALL 'z' TO A MOVE '{\"A\":{\"B-data\":null}}' TO d JSON PARSE d INTO A INDICATING B-data IS JSON NULL USING 'Y' AND 'N' IN B-ind DISPLAY B-data B-ind.",
        "zzzzzzzzzzY",
    );
    ibm(
        data,
        "MOVE ALL 'z' TO A MOVE '{\"A\":{\"B-data\":null,\"OK\":false}}' TO d\n\
         JSON PARSE d INTO A CONVERTING B-data FROM JSON NULL USING SPACE ALSO OK FROM JSON BOOLEAN USING IS-OK DISPLAY '|' B-data '|' OK.",
        "|          |F",
    );
}

const ACT: &str = "1 ACT.\n 2 TOP OCCURS 3.\n 3 B1 OCCURS 2.\n 4 C1.\n 5 M1 PIC 9.\n 5 D1 OCCURS 2.\n 6 N1 PIC 9.\n1 d PIC X(100).\n1 i PIC 9(5).";
const ANONYMOUS: &str = r#"[{"C1":{"M1":1,"D1":[{"N1":3},{"N1":4}]}},{"C1":{"M1":2,"D1":[{"N1":5},{"N1":6}]}}]"#;

#[test]
fn json_anonymous_arrays() {
    let parse = format!("MOVE ZEROS TO ACT MOVE '{ANONYMOUS}' TO d JSON PARSE d INTO B1(2) NAME B1 IS OMITTED END-JSON DISPLAY ACT");
    ibm(ACT, &format!("{parse}."), "000000134256000000");
    ibm(ACT, &format!("{parse} JSON GENERATE d FROM B1(2) COUNT i NAME B1 IS OMITTED DISPLAY d(1:i)."), &format!("000000134256000000\n{ANONYMOUS}"));
}

#[test]
fn json_parse() {
    let data = format!("{GRP}01 t PIC X(250).");
    let text = r#"{"GRP":{"Ac-No":"SX1234","MORE":{"Stuff":[7.8,-9.0]},"SSN":"987654321"}}"#;
    ibm(&data, &format!("MOVE SPACES TO GRP MOVE '{text}' TO t JSON PARSE t INTO GRP DISPLAY GRP ' ' JSON-CODE ' ' JSON-STATUS."), "SX123407809p987/65/4321 000000000 000000000");
    ibm(
        "1 mydata PIC 999.\n1 t PIC X(20) VALUE '{\"abc+\":100}'.",
        "JSON PARSE t INTO mydata NAME OF mydata IS 'abc+' END-JSON DISPLAY mydata.",
        "100",
    );
    // An item with SUPPRESS keeps its value, and a table the occurrences which are not there.
    let table = "1 n PIC 9.\n1 some-data.\n 2 msg OCCURS 0 TO 5 DEPENDING ON n.\n 4 uid PIC 9999.\n 4 txt PIC X(5).\n1 t PIC X(200).";
    ibm(
        table,
        "MOVE 4 TO n MOVE 1 TO uid(4) MOVE 'old' TO txt(4)\n\
         MOVE '{\"some-data\":{\"msg\":[{\"uid\":10,\"txt\":\"Hello\"},{\"uid\":11,\"txt\":\"World\"},{\"uid\":12,\"txt\":\"!\"}]}}' TO t\n\
         JSON PARSE t INTO some-data DISPLAY some-data ' ' JSON-STATUS.",
        "0010Hello0011World0012!    0001old   000000008",
    );
    ibm(
        "1 msg.\n 4 uid PIC 9999.\n 4 txt PIC X(5).\n1 t PIC X(60) VALUE '{\"msg\":{\"uid\":10,\"txt\":\"Hello\"}}'.",
        "MOVE 2 TO uid JSON PARSE t INTO msg SUPPRESS uid END-JSON DISPLAY msg.",
        "0002Hello",
    );
}

/// The conditions which the Programming Guide lists, and their numbers.
#[test]
fn json_parse_codes() {
    let code = |text: &str, expected: &str| {
        let data = "1 A.\n 2 B PIC X(3).\n 2 C PIC 9(2)V9.\n 2 D PIC 9 OCCURS 2.\n1 t PIC X(80).";
        let procedure = format!(
            "MOVE '---01100' TO A MOVE '{text}' TO t JSON PARSE t INTO A ON EXCEPTION DISPLAY 'E' WITH NO ADVANCING\n\
             NOT ON EXCEPTION DISPLAY 'N' WITH NO ADVANCING END-JSON DISPLAY JSON-CODE '/' JSON-STATUS ' ' A."
        );
        ibm(data, &procedure, expected);
    };
    let nine = |n: u32| format!("{n:09}");
    let line = |sign: &str, code: u32, status: u32, a: &str| format!("{sign}{}/{} {a}", nine(code), nine(status));
    code(r#"{"A":{"B":"x","C":1.5,"D":[1,2]}}"#, &line("N", 0, 0, "x  01512"));
    code(r#"{"A":{"b":"x","D":[1,2]}}"#, &line("N", 0, 1, "x  01112"));
    code(r#"{"A":{"B":"x","C":1.5,"D":[1,2],"E":1}}"#, &line("N", 0, 2, "x  01512"));
    code(r#"{"A":{"B":"x","B":"x","C":1.5,"D":[1,2]}}"#, &line("N", 0, 4, "x  01512"));
    code(r#"{"A":{"B":"x","C":1.5,"D":[1]}}"#, &line("N", 0, 8, "x  01510"));
    code(r#"{"A":{"B":"x","C":1.5,"D":[1,2,3]}}"#, &line("N", 0, 16, "x  01512"));
    code(r#"{"A":{"B":null,"C":1.5,"D":[1,2]}}"#, &line("N", 0, 32, "---01512"));
    code(r#"{"A":{"B":"x","C":1.5,"D":[1,null]}}"#, &line("N", 0, 64, "x  01510"));
    code(r#"{"A":{"B":"x","C":123.5,"D":[1,2]}}"#, &line("N", 0, 128, "x  23512"));
    code(r#"{"A":{"B":"wxyz","C":1.5,"D":[1,2]}}"#, &line("N", 0, 256, "wxy01512"));
    code(r#"{"A":{"B":"x""#, &line("E", 100, 0, "---01100"));
    code(" ", &line("E", 101, 0, "---01100"));
    code(r#"{"A":{"B":"x"}} x"#, &line("E", 102, 0, "---01100"));
    code(r#"{"A":{"B":"x","B":"y"}}"#, &line("E", 103, 0, "x  01100"));
    code(r#"{"A":{"B":1.5}}"#, &line("E", 104, 0, "---01100"));
    code(r#"{"X":{"B":"x"}}"#, &line("E", 106, 3, "---01100"));
    code(r#"{"A":{"B":true}}"#, &line("E", 107, 0, "---01100"));
    code(r#"[1]"#, &line("E", 108, 0, "---01100"));
}

#[test]
fn xml_generate() {
    let data = "01 doc PIC X(512).\n01 n PIC 9(9) BINARY.\n01 G.\n 05 A PIC X(3) VALUE 'aaa'.\n 05 B.\n 10 C PIC X(3) VALUE 'ccc'.\n 10 D PIC X(3) VALUE 'ddd'.\n 05 E PIC X(3) VALUE 'eee'.";
    ibm(data, "XML GENERATE doc FROM G COUNT n DISPLAY doc(1:n).", "<G><A>aaa</A><B><C>ccc</C><D>ddd</D></B><E>eee</E></G>");
    ibm(data, "XML GENERATE doc FROM G COUNT n WITH ATTRIBUTES DISPLAY doc(1:n).", r#"<G A="aaa" E="eee"><B C="ccc" D="ddd"></B></G>"#);
    let greeting = "01 doc PIC X(512).\n01 n PIC 999.\n01 Greeting.\n 05 msg PIC X(80) VALUE 'Hello, world!'.\n01 NS PIC X(20) VALUE 'http://example'.\n01 NP PIC X(5) VALUE 'pre'.";
    ibm(
        greeting,
        "XML GENERATE doc FROM Greeting COUNT n WITH ENCODING 1208 WITH XML-DECLARATION DISPLAY doc(1:n).",
        r#"<?xml version="1.0" encoding="UTF-8"?><Greeting><msg>Hello, world!</msg></Greeting>"#,
    );
    ibm(greeting, "XML GENERATE doc FROM Greeting COUNT n NAMESPACE IS NS DISPLAY doc(1:n).", r#"<Greeting xmlns="http://example"><msg>Hello, world!</msg></Greeting>"#);
    ibm(
        greeting,
        "XML GENERATE doc FROM Greeting COUNT n NAMESPACE IS NS NAMESPACE-PREFIX IS NP DISPLAY doc(1:n).",
        r#"<pre:Greeting xmlns:pre="http://example"><pre:msg>Hello, world!</pre:msg></pre:Greeting>"#,
    );
    let invalid = "MOVE '1:' TO NP XML GENERATE doc FROM Greeting NAMESPACE IS NS NAMESPACE-PREFIX IS NP ON EXCEPTION DISPLAY 'no ' XML-CODE.";
    ibm(greeting, invalid, "no 000000419");
    let msg = "01 Msg.\n 02 Msg-Severity PIC 9 VALUE 1.\n 02 Msg-Date PIC 9999/99/99 VALUE '2012/04/12'.\n 02 Msg-Text PIC X(50) VALUE 'Sell everything!'.\n01 Doc PIC X(500).\n01 n PIC 999.";
    ibm(
        msg,
        "XML GENERATE Doc FROM Msg COUNT n WITH ATTRIBUTES NAME OF Msg IS 'Message' Msg-Severity IS 'Severity' Msg-Date IS 'Date' Msg-Text IS 'Text' DISPLAY Doc(1:n).",
        r#"<Message Severity="1" Date="2012/04/12" Text="Sell everything!"></Message>"#,
    );
    ibm(
        msg,
        "XML GENERATE Doc FROM Msg COUNT n WITH ATTRIBUTES TYPE OF Msg-Severity IS ATTRIBUTE Msg-Date IS ATTRIBUTE Msg-Text IS ELEMENT DISPLAY Doc(1:n).",
        r#"<Msg Msg-Severity="1" Msg-Date="2012/04/12"><Msg-Text>Sell everything!</Msg-Text></Msg>"#,
    );
    ibm(msg, "XML GENERATE Doc FROM Msg COUNT n TYPE OF Msg-Severity IS CONTENT Msg-Date IS CONTENT SUPPRESS Msg-Text DISPLAY Doc(1:n).", "<Msg>12012/04/12</Msg>");
    let suppressed = "01 G.\n 02 SensitiveInfo.\n 03 SSN PIC X(11) VALUE '123-45-6789'.\n 02 Aarray VALUE SPACES.\n 03 A PIC AAA OCCURS 5.\n 02 Barray VALUE SPACES.\n 03 B PIC XXX OCCURS 5.\n\
                      02 Carray VALUE ZEROS.\n 03 C PIC 999 OCCURS 5.\n01 Doc PIC X(500).\n01 n PIC 999.";
    ibm(
        suppressed,
        "MOVE 'abc' TO A(1) MOVE 123 TO C(3) XML GENERATE Doc FROM G COUNT n SUPPRESS SensitiveInfo EVERY NONNUMERIC ELEMENT WHEN SPACE EVERY NUMERIC ELEMENT WHEN ZERO\n\
         END-XML DISPLAY Doc(1:n).",
        "<G><Aarray><A>abc</A></Aarray><Carray><C>123</C></Carray></G>",
    );
}

/// What a processing procedure sees.
#[test]
fn xml_parse() {
    let data = "1 Doc PIC X(70) VALUE '<?xml version=\"1.0\"?><msg type=\"short\">Hello, World!</msg>'.";
    ibm(
        data,
        "M. XML PARSE Doc PROCESSING PROCEDURE P ON EXCEPTION DISPLAY 'no' NOT ON EXCEPTION DISPLAY 'ok ' XML-CODE END-XML GOBACK.\nP. DISPLAY XML-EVENT XML-TEXT.",
        "START-OF-DOCUMENT\nVERSION-INFORMATION           1.0\nSTART-OF-ELEMENT              msg\nATTRIBUTE-NAME                type\n\
         ATTRIBUTE-CHARACTERS          short\nCONTENT-CHARACTERS            Hello, World!\nEND-OF-ELEMENT                msg\nEND-OF-DOCUMENT\nok 000000000",
    );
    // -1 is an exception which the program makes.
    ibm(
        data,
        "M. XML PARSE Doc PROCESSING PROCEDURE P THRU Q ON EXCEPTION DISPLAY 'no ' XML-CODE NOT ON EXCEPTION DISPLAY 'ok' END-XML GOBACK.\n\
         P. IF XML-EVENT NOT = 'START-OF-ELEMENT' GO TO Q. DISPLAY XML-TEXT MOVE -1 TO XML-CODE.\nQ. EXIT.",
        "msg\nno 00000000J",
    );
    ibm(data, "M. XML PARSE Doc PROCESSING PROCEDURE P GOBACK.\nP. MOVE 5 TO XML-CODE.", "the processing procedure of XML PARSE has put 5 into XML-CODE for START-OF-DOCUMENT");
    // An end tag which is not for the last start tag.
    ibm(
        "1 Doc PIC X(20) VALUE '<a><b></a>'.",
        "M. XML PARSE Doc PROCESSING PROCEDURE P ON EXCEPTION DISPLAY 'no ' XML-CODE END-XML GOBACK.\nP. IF XML-EVENT = 'EXCEPTION' DISPLAY XML-CODE MOVE 0 TO XML-CODE.",
        "000798773\nno 000798773",
    );
    let wrong = shown(&program("1 Doc PIC X(20) VALUE '<a b></a>'.", "M. XML PARSE Doc PROCESSING PROCEDURE P GOBACK.\nP. CONTINUE."), Dialect::Ibm).unwrap();
    assert!(wrong.contains("it is not known which code"), "{wrong}");
}

/// A document in parts, as the example XMLSAMPL has it.
#[test]
fn xml_segments() {
    let data = "1 Doc.\n 2 PIC X(20) VALUE '<a><b>one</b><c>two '.\n 2 PIC X(20) VALUE 'three</c></a>'.\n1 REDEFINES Doc.\n 2 seg PIC X(20) OCCURS 2.\n1 i PIC 9 VALUE 1.";
    ibm(
        data,
        "M. XML PARSE seg(i) PROCESSING PROCEDURE P GOBACK.\nP. DISPLAY XML-EVENT(1:18) XML-INFORMATION XML-TEXT '|'\n\
         IF XML-EVENT = 'END-OF-INPUT' AND i = 1 ADD 1 TO i MOVE 1 TO XML-CODE.",
        "START-OF-DOCUMENT 000000000|\nSTART-OF-ELEMENT  000000000a|\nSTART-OF-ELEMENT  000000000b|\nCONTENT-CHARACTERS000000001one|\nEND-OF-ELEMENT    000000000b|\n\
         START-OF-ELEMENT  000000000c|\nCONTENT-CHARACTERS000000002two |\nEND-OF-INPUT      000000000|\nCONTENT-CHARACTERS000000001three|\nEND-OF-ELEMENT    000000000c|\n\
         END-OF-ELEMENT    000000000a|\nEND-OF-DOCUMENT   000000000|",
    );
}

/// The example XMLup of the Programming Guide.
#[test]
fn xml_undeclared_prefixes() {
    let data = "1 d.\n 2 PIC X(40) VALUE '<pfx0:root xmlns:pfx1=\"http://whatever\">'.\n 2 PIC X(19) VALUE '<pfx1:localElName1>'.\n 2 PIC X(20) VALUE '<pfx2:localElName2/>'.\n\
                2 PIC X(40) VALUE '<pfx3:localElName3 pfx4:localAtName4=\"\">'.\n 2 PIC X(2) VALUE 'c1'.\n 2 PIC X(41) VALUE '<pfx5:localElName5 pfx6:localAtName6=\"\"/>'.\n\
                2 PIC X(24) VALUE 'c2</pfx3:localElName3>c3'.\n 2 PIC X(32) VALUE '</pfx1:localElName1></pfx0:root>'.\n1 c PIC 9(6).";
    ibm(
        data,
        "main. XML PARSE d PROCESSING PROCEDURE h DISPLAY XML-CODE GOBACK.\nh. MOVE XML-CODE TO c DISPLAY XML-EVENT(1:21) c '|' XML-TEXT '|' XML-NAMESPACE-PREFIX '|' XML-NAMESPACE '|'\n\
         IF XML-EVENT = 'EXCEPTION' AND XML-CODE = 264192 OR 264193 MOVE 0 TO XML-CODE END-IF.",
        "START-OF-DOCUMENT    000000||||\n\
         EXCEPTION            264193|pfx0:root|||\n\
         START-OF-ELEMENT     000000|root|pfx0||\n\
         NAMESPACE-DECLARATION000000||pfx1|http://whatever|\n\
         START-OF-ELEMENT     000000|localElName1|pfx1|http://whatever|\n\
         EXCEPTION            264193|pfx2:localElName2|||\n\
         START-OF-ELEMENT     000000|localElName2|pfx2||\n\
         END-OF-ELEMENT       000000|localElName2|pfx2||\n\
         EXCEPTION            264193|pfx3:localElName3|||\n\
         START-OF-ELEMENT     000000|localElName3|pfx3||\n\
         EXCEPTION            264192|pfx4:localAtName4|||\n\
         ATTRIBUTE-NAME       000000|localAtName4|pfx4||\n\
         ATTRIBUTE-CHARACTERS 000000||||\n\
         CONTENT-CHARACTERS   000000|c1|||\n\
         EXCEPTION            264193|pfx5:localElName5|||\n\
         START-OF-ELEMENT     000000|localElName5|pfx5||\n\
         EXCEPTION            264192|pfx6:localAtName6|||\n\
         ATTRIBUTE-NAME       000000|localAtName6|pfx6||\n\
         ATTRIBUTE-CHARACTERS 000000||||\n\
         END-OF-ELEMENT       000000|localElName5|pfx5||\n\
         CONTENT-CHARACTERS   000000|c2|||\n\
         END-OF-ELEMENT       000000|localElName3|pfx3||\n\
         CONTENT-CHARACTERS   000000|c3|||\n\
         END-OF-ELEMENT       000000|localElName1|pfx1|http://whatever|\n\
         END-OF-ELEMENT       000000|root|pfx0||\n\
         END-OF-DOCUMENT      000000||||\n\
         000000000",
    );
}

#[test]
fn refusals() {
    let data = "01 G.\n 02 A PIC X.\n 02 B PIC 9.\n 02 N PIC 9(5) COMP-3.\n01 d PIC X(80).\n01 T.\n 02 E PIC X OCCURS 2.";
    refused(Dialect::GnuCobol, data, "JSON PARSE d INTO G.", "not supported");
    refused(Dialect::GnuCobol, data, "M. XML PARSE d PROCESSING PROCEDURE P.\nP. CONTINUE.", "not supported");
    refused(Dialect::GnuCobol, data, "XML GENERATE d FROM G TYPE OF A IS ATTRIBUTE SUPPRESS B WHEN ZERO.", "does not come to an end");
    refused(Dialect::GnuCobol, data, "XML GENERATE d FROM T.", "does not take tables into account");
    refused(Dialect::GnuCobol, data, "XML GENERATE d FROM G WITH ATTRIBUTES.", "writes its bytes as they are");
    refused(Dialect::Ibm, data, "XML GENERATE d FROM G WITH ENCODING 1140.", "only 1208 is");
    refused(Dialect::Ibm, data, "JSON PARSE d INTO G WITH DETAIL.", "WITH DETAIL");
    // The schema of VALIDATING is an Optimized Schema Representation (OSR), made by xsdosrg of z/OS XML System
    // Services (pp. 634-636 of the Programming Guide 6.4, SC27-8714-03); SA38-0681-40 maps only the control area
    // which holds its address (p. 210), not the OSR, so it cannot be read here (lr132a/b, p. 132 of SC27-8713-03).
    refused(Dialect::Ibm, data, "M. XML PARSE d VALIDATING WITH d PROCESSING PROCEDURE P.\nP. CONTINUE.", "not supported: VALIDATING in XML PARSE");
}

/// What is after a table with OCCURS DEPENDING ON is nearer if it has fewer
/// occurrences, also in other tables.
#[test]
fn after_variable_tables() {
    let data = "01 N PIC 9.\n01 M PIC 9.\n01 R.\n 05 BEFORE PIC 9 OCCURS 0 TO 4 DEPENDING ON M.\n 05 G.\n 10 T OCCURS 0 TO 3 DEPENDING ON N.\n 15 A PIC X(2).\n 10 B PIC X(3).\n 10 I PIC X.\n\
                01 V REDEFINES R PIC X(14).\n01 d PIC X(200).\n01 c PIC 9(4).";
    let fill = "MOVE 4 TO M MOVE 3 TO N MOVE '9aabbxyzY-----' TO V MOVE 1 TO M MOVE 2 TO N";
    ibm(
        data,
        &format!(
            "{fill} JSON GENERATE d FROM G COUNT c INDICATING B IS JSON NULL USING 'N' IN I DISPLAY d(1:c)\n\
             JSON GENERATE d FROM G COUNT c INDICATING B IS JSON NULL USING 'Y' IN I DISPLAY d(1:c) XML GENERATE d FROM R COUNT c DISPLAY d(1:c)."
        ),
        "{\"G\":{\"T\":[{\"A\":\"aa\"},{\"A\":\"bb\"}],\"B\":\"xyz\"}}\n{\"G\":{\"T\":[{\"A\":\"aa\"},{\"A\":\"bb\"}],\"B\":null}}\n\
         <R><BEFORE>9</BEFORE><G><T><A>aa</A></T><T><A>bb</A></T><B>xyz</B><I>Y</I></G></R>",
    );
    ibm(
        data,
        &format!("{fill} MOVE '{{\"G\":{{\"T\":[{{\"A\":\"1\"}},{{\"A\":\"22\"}},{{\"A\":\"33\"}}],\"B\":\"new\",\"I\":\"i\"}}}}' TO d JSON PARSE d INTO G DISPLAY V ' ' JSON-CODE ' ' JSON-STATUS."),
        "91 22newi----- 000000000 000000016",
    );
    // A table in a table. The occurrences are nearer to each other.
    let nested = "01 N PIC 9.\n01 R.\n 05 O OCCURS 2.\n 10 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 10 E PIC 9.\n 05 Z PIC X.\n01 V REDEFINES R PIC X(9).\n01 d PIC X(99).\n01 c PIC 99.";
    ibm(
        nested,
        "MOVE 3 TO N MOVE 'a1b2z----' TO V MOVE 1 TO N JSON GENERATE d FROM R COUNT c DISPLAY d(1:c) JSON GENERATE d FROM O(2) COUNT c DISPLAY d(1:c)\n\
         MOVE '{\"R\":{\"O\":[{\"T\":[\"x\"],\"E\":7},{\"T\":[\"y\"],\"E\":8}],\"Z\":\"q\"}}' TO d JSON PARSE d INTO R DISPLAY V JSON-STATUS.",
        "{\"R\":{\"O\":[{\"T\":[\"a\"],\"E\":1},{\"T\":[\"b\"],\"E\":2}],\"Z\":\"z\"}}\n{\"O\":{\"T\":[\"b\"],\"E\":2}}\nx7y8q----000000000",
    );
    // The place of what is changed would change.
    let inside = "01 R.\n 05 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 05 G.\n 10 N PIC 9.\n01 d PIC X(99).";
    refused(Dialect::Ibm, inside, "JSON PARSE d INTO G.", "N cannot have a number of occurrences");
}

const WIDE: &str = "01 G.\n 05 T PIC N(4).\n 05 J PIC N(4) JUSTIFIED.\n 05 M PIC S9(3)V9 USAGE NATIONAL SIGN TRAILING SEPARATE.\n 05 E PIC NN/N.\n 05 P GROUP-USAGE NATIONAL.\n 10 Q PIC N(2).\n\
                    01 w PIC N(200).\n01 d PIC X(200).\n01 c PIC 9(4).\n01 Z PIC S9(3)V9 SIGN TRAILING SEPARATE.";

#[test]
fn national_items() {
    let fill = "MOVE N'aé' TO T MOVE N'b' TO J MOVE -12.5 TO M MOVE N'xyz' TO E MOVE SPACES TO P";
    let json = r#"{"G":{"T":"aé","J":"b","M":-12.5,"E":"xy/z","P":{"Q":" "}}}"#;
    // COUNT is in bytes for UTF-8, where é has two, and in positions for national receivers.
    ibm(WIDE, &format!("{fill} JSON GENERATE d FROM G COUNT c DISPLAY c d(1:c)."), &format!("0060{json}"));
    ibm(WIDE, &format!("{fill} JSON GENERATE w FROM G COUNT c WITH ENCODING 1200 DISPLAY c FUNCTION DISPLAY-OF(w(1:c))."), &format!("0059{json}"));
    let xml = "<G><T>aé</T><J>b</J><M>-12.5</M><E>xy/z</E><P><Q> </Q></P></G>";
    ibm(WIDE, &format!("{fill} XML GENERATE d FROM G COUNT c WITH ENCODING 1208 DISPLAY d(1:c)."), xml);
    ibm(
        WIDE,
        &format!("{fill} XML GENERATE w FROM G COUNT c WITH XML-DECLARATION NAMESPACE N'u:x' NAMESPACE-PREFIX N'p' SUPPRESS T J M P DISPLAY FUNCTION DISPLAY-OF(w(1:c))."),
        r#"<?xml version="1.0" encoding="UTF-16"?><p:G xmlns:p="u:x"><p:E>xy/z</p:E></p:G>"#,
    );
    refused(Dialect::Ibm, WIDE, "XML GENERATE d FROM G.", "ENCODING 1208");
    refused(Dialect::Ibm, WIDE, "XML GENERATE w FROM G WITH ENCODING 1208.", "has to be 1200");
    refused(Dialect::Ibm, WIDE, "JSON GENERATE d FROM P NAME OF Q IS N'x'.", "ENCODING 1208");
    // Beyond U+FFFF there are references in XML, but not in JSON.
    let clef = "01 G.\n 05 T PIC N(2).\n01 d PIC X(99).\n01 c PIC 99.";
    ibm(
        clef,
        "MOVE NX'D834DD1E' TO T XML GENERATE d FROM G COUNT c WITH ENCODING 1208 DISPLAY d(1:c) JSON GENERATE d FROM G COUNT c DISPLAY d(1:c).",
        "<G><T>&#x1D11E;</T></G>\n{\"G\":{\"T\":\"\u{1D11E}\"}}",
    );
    // Too small: as many positions as there are.
    ibm("01 G.\n 05 T PIC N.\n01 w PIC N(5).\n01 c PIC 99.", "MOVE N'a' TO T JSON GENERATE w FROM G COUNT c DISPLAY FUNCTION DISPLAY-OF(w) c JSON-CODE.", "{\"G\":05000000001");
    ibm(
        WIDE,
        "MOVE SPACES TO T MOVE LOW-VALUES TO J MOVE 0 TO M MOVE N'xyz' TO E MOVE N'k' TO Q JSON GENERATE d FROM G COUNT c SUPPRESS WHEN SPACE LOW-VALUE ZERO DISPLAY d(1:c).",
        r#"{"G":{"E":"xy/z","P":{"Q":"k"}}}"#,
    );
    refused(Dialect::Ibm, "01 G.\n 05 T PIC G(2) USAGE DISPLAY-1.\n01 d PIC X(99).", "JSON GENERATE d FROM G.", "DBCS");
}

#[test]
fn national_json_parse() {
    let show = "MOVE M TO Z DISPLAY FUNCTION DISPLAY-OF(T) '|' FUNCTION DISPLAY-OF(J) '|' Z '|' FUNCTION DISPLAY-OF(E) '|' FUNCTION DISPLAY-OF(Q) '|' JSON-STATUS";
    let text = r#"{"G":{"T":"aé€","J":"b","M":-12.5,"E":"xyz","P":{"Q":17}}}"#;
    let expected = "aé€ |   b|0125-|xy/z|17|000000000";
    ibm(WIDE, &format!("MOVE '{text}' TO d JSON PARSE d INTO G {show}."), expected);
    ibm(WIDE, &format!("MOVE N'{text}' TO w JSON PARSE w INTO G WITH ENCODING 1200 {show}."), expected);
    ibm(
        WIDE,
        "MOVE '{\"G\":{\"T\":\"abcde\",\"J\":null}}' TO d JSON PARSE d INTO G CONVERTING J FROM JSON NULL USING ZERO DISPLAY FUNCTION DISPLAY-OF(T) FUNCTION DISPLAY-OF(J) JSON-STATUS.",
        "abcd0000000000257",
    );
}

#[test]
fn national_xml_parse() {
    let handler = "P. DISPLAY XML-EVENT(1:21) FUNCTION LENGTH(XML-NTEXT) ' ' FUNCTION LENGTH(XML-TEXT) ' ' WITH NO ADVANCING\n\
                   IF FUNCTION LENGTH(XML-NTEXT) > 0 DISPLAY FUNCTION DISPLAY-OF(XML-NTEXT) WITH NO ADVANCING END-IF\n\
                   IF FUNCTION LENGTH(XML-NNAMESPACE) > 0 DISPLAY ' ' FUNCTION DISPLAY-OF(XML-NNAMESPACE) WITH NO ADVANCING END-IF\n\
                   IF FUNCTION LENGTH(XML-NNAMESPACE-PREFIX) > 0 DISPLAY ' ' FUNCTION DISPLAY-OF(XML-NNAMESPACE-PREFIX) WITH NO ADVANCING END-IF DISPLAY '|'.";
    let handler = handler.replace("FUNCTION LENGTH(XML-NTEXT) ' ' FUNCTION LENGTH(XML-TEXT) ' '", "");
    let document = "<p:a xmlns:p=\"u:x\">é&#x1D11E;</p:a>";
    let expected = "START-OF-DOCUMENT    |\nSTART-OF-ELEMENT     a u:x p|\nNAMESPACE-DECLARATION u:x p|\nCONTENT-CHARACTERS   é\u{1D11E}|\nEND-OF-ELEMENT       a u:x p|\nEND-OF-DOCUMENT      |";
    ibm(&format!("1 D PIC N(60) VALUE N'{document}'."), &format!("M. XML PARSE D PROCESSING PROCEDURE P GOBACK.\n{handler}"), expected);
    ibm(
        &format!("1 D PIC X(60) VALUE '{document}'."),
        &format!("M. XML PARSE D WITH ENCODING 1208 RETURNING NATIONAL PROCESSING PROCEDURE P GOBACK.\n{handler}"),
        expected,
    );
    ibm(
        "1 E PIC N(10) VALUE N'<a>xyz</a>'.\n1 K PIC 9.\n1 L PIC 9.",
        "M. XML PARSE E PROCESSING PROCEDURE P GOBACK.\nP. IF XML-EVENT = 'CONTENT-CHARACTERS' COMPUTE K = FUNCTION LENGTH(XML-NTEXT) COMPUTE L = FUNCTION LENGTH(XML-TEXT) DISPLAY K L.",
        "30",
    );
    // LENGTH OF counts bytes, and FUNCTION LENGTH national characters.
    let lengths = "IF XML-EVENT = 'CONTENT-CHARACTERS' OR 'START-OF-ELEMENT' COMPUTE K = LENGTH OF XML-NTEXT COMPUTE L = LENGTH OF XML-TEXT\n\
                   COMPUTE M = FUNCTION LENGTH(XML-NTEXT) COMPUTE O = LENGTH OF XML-NNAMESPACE COMPUTE Q = LENGTH OF XML-NNAMESPACE-PREFIX\n\
                   COMPUTE R = LENGTH OF XML-NAMESPACE COMPUTE S = LENGTH OF XML-NAMESPACE-PREFIX DISPLAY K L M ' ' O Q R S.";
    let data = "1 K PIC 9.\n1 L PIC 9.\n1 M PIC 9.\n1 O PIC 9.\n1 Q PIC 9.\n1 R PIC 9.\n1 S PIC 9.";
    ibm(
        &format!("1 E PIC N(30) VALUE N'<p:a xmlns:p=\"u:x\">xyz</p:a>'.\n{data}"),
        &format!("M. XML PARSE E PROCESSING PROCEDURE P GOBACK.\nP. {lengths}"),
        "201 6200\n603 0000",
    );
    ibm(
        &format!("1 E PIC X(30) VALUE '<p:a xmlns:p=\"u:x\">xyz</p:a>'.\n{data}"),
        &format!("M. XML PARSE E PROCESSING PROCEDURE P GOBACK.\nP. {lengths}"),
        "010 0031\n030 0000",
    );
}

#[test]
fn every_content() {
    let data = "01 G.\n 05 A PIC 9 VALUE 0.\n 05 B PIC 9 VALUE 0.\n 05 C PIC X VALUE 'c'.\n01 d PIC X(99).\n01 n PIC 99.";
    ibm(data, "XML GENERATE d FROM G COUNT n TYPE OF A IS CONTENT C IS CONTENT SUPPRESS EVERY CONTENT WHEN ZERO DISPLAY d(1:n).", "<G><B>0</B>c</G>");
    ibm(data, "XML GENERATE d FROM G COUNT n TYPE OF A IS CONTENT C IS CONTENT SUPPRESS EVERY NUMERIC CONTENT WHEN ZERO DISPLAY d(1:n).", "<G><B>0</B>c</G>");
}

/// cobc does without the last period before another section or division.
#[test]
fn last_period() {
    let source = |data: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nDISPLAY G.\n");
    for data in ["01 G.\n 05 A PIC 9 VALUE 1.\n 05 B PIC V99 VALUE .5", "01 G PIC 9(3) VALUE 150\nLOCAL-STORAGE SECTION.\n01 L PIC X", "01 G PIC 9(3) VALUE 150.\n 88 C VALUE 1"] {
        assert_eq!(shown(&source(data), Dialect::GnuCobol).unwrap(), "150\n", "{data}");
    }
    assert!(lowered(&source("01 G.\n 05 A PIC 9\n 05 B PIC X VALUE 'a'."), Dialect::GnuCobol).is_err());
}

/// Pointers cannot be there, unless something else redefines them.
#[test]
fn pointers() {
    let data = "01 G. 02 A PIC X VALUE 'a'. 02 P USAGE POINTER. 01 J PIC X(40) VALUE SPACES.";
    refused(Dialect::Ibm, data, "JSON GENERATE J FROM G.", "P is a pointer, which cannot be in XML or JSON");
    refused(Dialect::Ibm, data, "XML GENERATE J FROM G.", "P is a pointer, which cannot be in XML or JSON");
    let redefined = "01 G. 02 A PIC X VALUE 'a'. 02 N PIC S9(9) COMP-5 VALUE 0. 02 P REDEFINES N USAGE POINTER. 01 J PIC X(40) VALUE SPACES.";
    ibm(redefined, "JSON GENERATE J FROM G DISPLAY J.", "{\"G\":{\"A\":\"a\",\"N\":0}}");
}

/// DISPLAY shows LENGTH OF them as that of any other item.
#[test]
fn displayed_lengths() {
    let procedure = "M. XML PARSE E PROCESSING PROCEDURE P GOBACK.\nP. IF XML-EVENT = 'CONTENT-CHARACTERS' DISPLAY LENGTH OF XML-NTEXT ' ' LENGTH OF XML-TEXT.";
    ibm("1 E PIC N(10) VALUE N'<a>xyz</a>'.", procedure, "000000006 000000000");
    ibm("1 E PIC X(10) VALUE '<a>xyz</a>'.", procedure, "000000000 000000003");
    ibm("1 G.\n 2 N PIC 9 VALUE 3.\n 2 T PIC XX OCCURS 1 TO 5 DEPENDING ON N.", "DISPLAY LENGTH OF G.", "000000007");
}

/// A table which SUPPRESS names is left out also when it has no occurrences.
#[test]
fn suppressed_tables_without_occurrences() {
    let data = "01 N PIC 9 VALUE 0.\n01 T.\n 02 A PIC X VALUE 'A'.\n 02 E PIC X OCCURS 0 TO 3 DEPENDING ON N.\n01 d PIC X(99).\n01 i PIC 99.";
    ibm(data, "JSON GENERATE d FROM T COUNT i SUPPRESS E DISPLAY d(1:i).", r#"{"T":{"A":"A"}}"#);
    ibm(data, "JSON GENERATE d FROM T COUNT i DISPLAY d(1:i).", r#"{"T":{"A":"A","E":[]}}"#);
}
