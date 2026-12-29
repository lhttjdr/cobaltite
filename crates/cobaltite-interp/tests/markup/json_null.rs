// null in JSON GENERATE and JSON PARSE of Micro Focus and IBM (INDICATING, IGNORING, CONVERTING ... NULL), and the subscript
// ALL of Micro Focus. These are the tests of the interpreter (`tests/markup.rs` here) and of the translation to Java
// (`crates/cobaltite-java/tests/markup.rs`): each includes this file, with its own `ran`, which every program here is run by.
//
// c5hUvFM3~REdTprn24lLIg is JSON GENERATE of Visual COBOL 11.0, rO5PKRtYxXpyRfrc_2cbqw its JSON PARSE, XFDxownIyb4srCaYz71Jpw
// its codes of JSON-STATUS; "IBM" is the Language Reference of Enterprise COBOL 6.4, SC27-8713-03, p. 374-391.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::unspecified::registry;
use cobaltite_semantics::{Dialect, Options, Rules};

const MF: Dialect = Dialect::MicroFocus;
const IBM: Dialect = Dialect::Ibm;
const BOTH: [Dialect; 2] = [MF, IBM];

/// What the source shows and how it fails, or why it is not run.
fn outcome_of(dialect: Dialect, source: &str, format: SourceFormat, policy: &str) -> Result<String, String> {
    let results = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(dialect)).clone();
    rules.unspecified.take(policy).unwrap();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(dialect) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"))?;
    let (text, end) = ran(source, &model, &programs);
    Ok(text + &end.err().unwrap_or_default())
}

/// The text of a JSON statement, the length of what it writes, and a number to show.
const OTHERS: &str = "01 D PIC X(200).\n01 I PIC 9(3).\n01 J PIC 9(3).";

fn outcome(dialect: Dialect, data: &str, procedure: &str, policy: &str) -> Result<String, String> {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n{OTHERS}\nPROCEDURE DIVISION.\n{procedure}\n");
    outcome_of(dialect, &source, SourceFormat::FREE, policy)
}

#[track_caller]
fn shows(dialects: &[Dialect], data: &str, procedure: &str, expected: &str) {
    for &d in dialects {
        assert_eq!(outcome(d, data, procedure, "refuse"), Ok(format!("{expected}\n")), "{d:?}: {data}\n{procedure}");
    }
}

/// `before`, and then the text which JSON GENERATE writes of G with `phrases`.
#[track_caller]
fn generates(dialects: &[Dialect], data: &str, before: &str, phrases: &str, expected: &str) {
    shows(dialects, data, &format!("{before}\nJSON GENERATE D FROM G COUNT I {phrases} END-JSON\nDISPLAY D(1:I)"), expected);
}

/// What `show` displays after JSON PARSE of `text` into G, all of whose bytes are `-` before.
fn parsing(text: &str, phrases: &str, show: &str) -> String {
    format!("MOVE ALL '-' TO G\nMOVE '{text}' TO D\nJSON PARSE D INTO G {phrases} END-JSON\nDISPLAY {show}")
}

#[track_caller]
fn parses(dialects: &[Dialect], data: &str, text: &str, phrases: &str, show: &str, expected: &str) {
    shows(dialects, data, &parsing(text, phrases, show), expected);
}

/// It is refused before anything runs.
#[track_caller]
fn is_refused(dialects: &[Dialect], data: &str, statement: &str, why: &str) {
    for &d in dialects {
        match outcome(d, data, &format!("DISPLAY 'before'\n{statement}"), "refuse") {
            Ok(text) => panic!("{d:?} runs {statement}\n{data}\n{text}"),
            Err(e) => assert!(e.contains(why), "{d:?}: {e}\n{data}\n{statement}"),
        }
    }
}

const ITEMS: &str = "01 G.\n 05 A PIC X(3) VALUE 'a'.\n 05 N PIC X VALUE 'N'.\n  88 N-NULL VALUE 'Y' FALSE 'N'.\n 05 M PIC X VALUE 'N'.\n  88 M-NULL VALUE 'Y' FALSE 'N'.\n 05 B PIC X VALUE 'b'.";
/// ITEMS with N as the only indicator.
const ONE: &str = "01 G.\n 05 A PIC X(3) VALUE 'a'.\n 05 N PIC X VALUE 'N'.\n  88 N-NULL VALUE 'Y' FALSE 'N'.\n 05 B PIC X VALUE 'b'.";
const TABLE: &str = "01 G.\n 05 T OCCURS 2.\n  10 A PIC X(3).\n  10 N PIC X.";
const TABLES: &str = "01 G.\n 05 A PIC X(3) OCCURS 2.\n 05 N PIC X OCCURS 2.";

// -- the examples --------------------------------------------------------------

/// The three examples of JdHdBvKlJsXwZL1TP2SDCw (Visual COBOL 11.0). The second one is printed with braces which are no JSON,
/// `{"GRP1":{"DATA-1":null},{"DATA-2":" "}}`: here with those of the group.
#[test]
fn examples_of_json_generate_jdhdbvkljsxwzl1tp2sdcw() {
    let conditions = "01 GRP1.\n 03 GRPA.\n  05 ELEM1 PIC X(6) VALUE 'hello1'.\n  05 ELEM2 PIC X(6) VALUE 'hello2'.\n 03 GRPB.\n  05 ELEM3 PIC X(6) VALUE 'hello3'.\n  05 ELEM4 PIC X(6) VALUE 'hello4'.\n \
                      03 INDICATOR1 PIC X VALUE 'T'.\n  88 88NULL VALUE 'T' WHEN SET TO FALSE 'F'.\n 03 INDICATOR2 PIC X VALUE 'F'.\n  88 88NULL2 VALUE 'T' WHEN SET TO FALSE 'F'.";
    shows(
        &BOTH,
        conditions,
        "JSON GENERATE D FROM GRP1 COUNT I INDICATING ELEM1 IS JSON NULL USING 88NULL ALSO ELEM2 IS JSON NULL USING 88NULL2 END-JSON\nDISPLAY D(1:I)",
        r#"{"GRP1":{"GRPA":{"ELEM1":null,"ELEM2":"hello2"},"GRPB":{"ELEM3":"hello3","ELEM4":"hello4"}}}"#,
    );
    shows(
        &BOTH,
        "01 GRP1.\n 03 NULL-INDICATOR PIC X.\n 03 DATA-1 PIC X(50) VALUE SPACE.\n 03 DATA-2 PIC X(50) VALUE SPACE.",
        "MOVE \"Y\" TO NULL-INDICATOR\nJSON GENERATE D FROM GRP1 COUNT I INDICATING DATA-1 IS JSON NULL USING \"Y\" IN NULL-INDICATOR ALSO DATA-2 IS JSON NULL USING \"Z\" IN NULL-INDICATOR END-JSON\nDISPLAY D(1:I)",
        r#"{"GRP1":{"DATA-1":null,"DATA-2":" "}}"#,
    );
    shows(
        &BOTH,
        "01 GRP1.\n 03 DATA-1 PIC X(50) VALUE 'not null'.\n 03 DATA-2 PIC X(50) VALUE ALL SPACES.\n 03 DATA-3 PIC 9(4) VALUE 0.",
        "JSON GENERATE D FROM GRP1 COUNT I CONVERTING DATA-2 TO JSON NULL USING SPACES ALSO DATA-3 TO JSON NULL USING ZEROES END-JSON\nDISPLAY D(1:I)",
        r#"{"GRP1":{"DATA-1":"not null","DATA-2":null,"DATA-3":null}}"#,
    );
}

/// The two examples of 2MMdzBA9ZEfmKR0qZPvdww (Visual COBOL 11.0). The item with INDICATING keeps what it has: "B-data was not
/// populated" (Programming Guide of Enterprise COBOL 6.4, p. 614-615).
#[test]
fn examples_of_json_parse_2mmdzba9zefmkr0qzpvdww() {
    shows(
        &BOTH,
        "01 GROUP1.\n 03 ITEMA-IS-NULL PIC X.\n 03 ITEMA PIC X(5) VALUE 'old'.",
        "MOVE '{ \"group1\" : { \"itema\" : null } }' TO D\nJSON PARSE D INTO GROUP1 INDICATING ITEMA IS JSON NULL USING 'Y' AND 'N' IN ITEMA-IS-NULL END-JSON\nDISPLAY 'ITEMA-IS-NULL: ' ITEMA-IS-NULL ' ' ITEMA '|'",
        "ITEMA-IS-NULL: Y old  |",
    );
    shows(
        &BOTH,
        "01 GRP1.\n 03 ITEMA PIC 9999.\n 03 ITEMB PIC X(10).",
        "MOVE '{ \"grp1\" : { \"itema\" : null, \"itemb\" : null } }' TO D\nMOVE ALL \"A\" TO GRP1\nJSON PARSE D INTO GRP1 CONVERTING ITEMA FROM NULL USING ZEROS ALSO ITEMB FROM NULL USING SPACE END-JSON\n\
         DISPLAY \"ITEMA: \" ITEMA\nDISPLAY \"ITEMB: '\" ITEMB \"'\"",
        "ITEMA: 0000\nITEMB: '          '",
    );
}

// -- JSON GENERATE -------------------------------------------------------------

/// INDICATING (c5hUvFM3~REdTprn24lLIg): the forms, the values of the condition, and what the indicator can be.
#[test]
fn generate_with_indicating_c5huvfm3_redtprn24lllig() {
    let null = r#"{"G":{"A":null,"B":"b"}}"#;
    generates(&BOTH, ONE, "MOVE 'Y' TO N", "INDICATING A OF G NULL 'Y' IN N OF G", null);
    generates(&BOTH, ONE, "MOVE 'Y' TO N", "INDICATING A NULL N-NULL OF N", null);
    generates(&BOTH, ONE, "", "INDICATING A IS JSON NULL USING N-NULL", r#"{"G":{"A":"a","B":"b"}}"#);
    // Each value of the condition.
    let several = "01 G.\n 05 A PIC X VALUE 'a'.\n 05 N PIC X.\n  88 N-NULL VALUE 'A' 'C' THRU 'E'.";
    for (value, a) in [("A", "null"), ("B", "\"a\""), ("C", "null"), ("D", "null"), ("E", "null"), ("F", "\"a\"")] {
        generates(&BOTH, several, &format!("MOVE '{value}' TO N"), "INDICATING A NULL N-NULL", &format!("{{\"G\":{{\"A\":{a}}}}}"));
    }
    generates(&BOTH, ONE, "MOVE LOW-VALUE TO N", "INDICATING A NULL X\"00\" IN N", null);
    generates(&BOTH, ONE, "MOVE SPACE TO N", "INDICATING A NULL SPACE IN N", null);
    // With REDEFINES, which itself is not in the text.
    let redefined = "01 G.\n 05 A PIC X VALUE 'a'.\n 05 N PIC X VALUE 'Y'.\n 05 M REDEFINES N PIC X.\n 05 R REDEFINES N.\n  10 L PIC X.";
    for by in ["M", "L"] {
        generates(&BOTH, redefined, "", &format!("INDICATING A NULL 'Y' IN {by}"), r#"{"G":{"A":null,"N":"Y"}}"#);
    }
    // Nothing is left of its group; an item without a name.
    generates(&BOTH, "01 G.\n 05 A PIC X.\n 05 H.\n  10 N PIC X VALUE 'Y'.", "", "INDICATING A NULL 'Y' IN N", r#"{"G":{"A":null}}"#);
    generates(&BOTH, "01 G.\n 05 A PIC X.\n 05 FILLER PIC X VALUE 'Y'.\n  88 F-NULL VALUE 'Y'.", "", "INDICATING A NULL F-NULL", r#"{"G":{"A":null}}"#);
}

/// Item and indicator in tables (IBM, p. 374, examples 2 and 3), and a group with an indicator.
#[test]
fn generate_with_indicating_in_tables_and_groups_c5huvfm3_redtprn24lllig() {
    let first = "MOVE 'VAL1' TO A(1) MOVE 'VAL' TO A(2) MOVE 'Y' TO N(1) MOVE 'N' TO N(2)";
    generates(&BOTH, TABLE, first, "INDICATING A NULL 'Y' IN N", r#"{"G":{"T":[{"A":null},{"A":"VAL"}]}}"#);
    generates(&BOTH, TABLES, first, "INDICATING A NULL 'Y' IN N", r#"{"G":{"A":[null,"VAL"]}}"#);
    // The occurrences themselves.
    generates(&BOTH, TABLE, "MOVE 'x' TO A(1) MOVE 'y' TO A(2) MOVE 'N' TO N(1) MOVE 'Y' TO N(2)", "INDICATING T NULL 'Y' IN N", r#"{"G":{"T":[{"A":"x"},null]}}"#);
    let variable = "01 C PIC 9 VALUE 2.\n01 G.\n 05 T OCCURS 1 TO 3 DEPENDING ON C.\n  10 A PIC X(3).\n  10 N PIC X.";
    generates(&BOTH, variable, first, "INDICATING A NULL 'Y' IN N", r#"{"G":{"T":[{"A":null},{"A":"VAL"}]}}"#);
    let inside = "01 G.\n 05 H.\n  10 N PIC X VALUE 'Y'.\n  10 A PIC X VALUE 'a'.\n 05 M PIC X VALUE 'Y'.\n 05 B PIC X VALUE 'b'.";
    generates(&BOTH, inside, "", "INDICATING H NULL 'Y' IN N SUPPRESS M", r#"{"G":{"H":null,"B":"b"}}"#);
    generates(&BOTH, inside, "", "INDICATING H NULL 'Y' IN M SUPPRESS N", r#"{"G":{"H":null,"B":"b"}}"#);
}

/// Two phrases for one item: null if one of them says so; SUPPRESS comes first, and NAME is for the item as always
/// (c5hUvFM3~REdTprn24lLIg).
#[test]
fn generate_with_more_than_one_phrase_c5huvfm3_redtprn24lllig() {
    let null = r#"{"G":{"A":null,"B":"b"}}"#;
    let none = r#"{"G":{"A":"a","B":"b"}}"#;
    let twice = "INDICATING A NULL N-NULL ALSO A NULL M-NULL";
    generates(&BOTH, ITEMS, "MOVE 'Y' TO N", twice, null);
    generates(&BOTH, ITEMS, "MOVE 'Y' TO M", twice, null);
    generates(&BOTH, ITEMS, "", twice, none);
    generates(&BOTH, ONE, "MOVE 'Y' TO N", "INDICATING A NULL N-NULL ALSO A NULL N-NULL", null);
    let converted = "INDICATING A NULL N-NULL CONVERTING A NULL SPACE";
    generates(&BOTH, ONE, "MOVE 'Y' TO N", converted, null);
    generates(&BOTH, ONE, "MOVE SPACE TO A", converted, null);
    generates(&BOTH, ONE, "", converted, none);
    generates(&BOTH, ONE, "MOVE 'Y' TO N", "INDICATING A NULL N-NULL SUPPRESS A", r#"{"G":{"B":"b"}}"#);
    for phrase in ["SUPPRESS A WHEN SPACE", "SUPPRESS WHEN SPACE"] {
        generates(&BOTH, ONE, "MOVE 'Y' TO N MOVE SPACE TO A", &format!("INDICATING A NULL N-NULL {phrase}"), r#"{"G":{"B":"b"}}"#);
        generates(&BOTH, ONE, "MOVE 'Y' TO N", &format!("INDICATING A NULL N-NULL {phrase}"), null);
    }
    generates(&BOTH, ONE, "MOVE 'Y' TO N", "NAME A 'x' INDICATING A NULL N-NULL", r#"{"G":{"x":null,"B":"b"}}"#);
    generates(&BOTH, ONE, "MOVE 'Y' TO N", "SUPPRESS B CONVERTING A NULL SPACE INDICATING A NULL N-NULL NAME A 'x'", r#"{"G":{"x":null}}"#);
}

/// CONVERTING to NULL (c5hUvFM3~REdTprn24lLIg): the constant is compared with the item.
#[test]
fn generate_with_converting_to_null_c5huvfm3_redtprn24lllig() {
    let data = "01 G.\n 05 A PIC X(3) VALUE 'a'.\n 05 B PIC X VALUE 'b'.";
    let null = r#"{"G":{"A":null,"B":"b"}}"#;
    generates(&BOTH, data, "MOVE SPACE TO A", "CONVERTING A OF G NULL SPACE", null);
    generates(&BOTH, data, "MOVE LOW-VALUE TO A", "CONVERTING A TO NULL USING LOW-VALUES", null);
    generates(&BOTH, data, "MOVE HIGH-VALUE TO A", "CONVERTING A TO JSON NULL HIGH-VALUE", null);
    generates(&BOTH, data, "MOVE '000' TO A", "CONVERTING A NULL ZERO", null);
    generates(&BOTH, data, "", "CONVERTING A NULL SPACE", r#"{"G":{"A":"a","B":"b"}}"#);
    // Two constants, one of them twice; also to BOOLEAN.
    for value in ["SPACE", "LOW-VALUE"] {
        generates(&BOTH, data, &format!("MOVE {value} TO A"), "CONVERTING A NULL SPACE ALSO A NULL LOW-VALUE ALSO A NULL SPACE", null);
    }
    for (value, b) in [("SPACE", "null"), ("'T'", "true"), ("'x'", "false")] {
        generates(&BOTH, "01 G.\n 05 B PIC X.", &format!("MOVE {value} TO B"), "CONVERTING B TO JSON BOOLEAN USING 'T' ALSO B TO JSON NULL USING SPACE", &format!("{{\"G\":{{\"B\":{b}}}}}"));
    }
    // A table, a group and all of G.
    generates(&BOTH, "01 G.\n 05 A PIC X OCCURS 2.", "MOVE ' x' TO G", "CONVERTING A NULL SPACE", r#"{"G":{"A":[null,"x"]}}"#);
    generates(&BOTH, "01 G.\n 05 H.\n  10 A PIC X.\n  10 B PIC X.\n 05 C PIC X VALUE 'c'.", "MOVE SPACE TO H", "CONVERTING H NULL SPACE", r#"{"G":{"H":null,"C":"c"}}"#);
    generates(&BOTH, data, "MOVE SPACE TO G", "CONVERTING G NULL SPACE", r#"{"G":null}"#);
    generates(&BOTH, "01 G PIC X(3).", "MOVE SPACE TO G", "CONVERTING G NULL SPACE", r#"{"G":null}"#);
    // Numbers: by their value, or as characters.
    let of = |picture: &str| format!("01 G.\n 05 A PIC {picture}.\n 05 B PIC X VALUE 'b'.");
    for picture in ["S9(3) COMP-3", "S9V9", "S99", "9(3) COMP-5", "9(3)"] {
        generates(&BOTH, &of(picture), "MOVE 0 TO A", "CONVERTING A NULL ZERO", null);
        generates(&BOTH, &of(picture), "MOVE 7 TO A", "CONVERTING A NULL ZERO SUPPRESS A", r#"{"G":{"B":"b"}}"#);
    }
    generates(&BOTH, &of("ZZ9"), "MOVE SPACE TO G MOVE 'b' TO B", "CONVERTING A NULL SPACE", null);
    generates(&BOTH, &of("9(2)"), "MOVE LOW-VALUE TO G MOVE 'b' TO B", "CONVERTING A NULL LOW-VALUE", null);
    generates(&[IBM], &of("N(2) USAGE NATIONAL"), "MOVE SPACE TO A", "CONVERTING A NULL SPACE", null);
}

/// A condition-name of an item in a table has subscripts as that item (IBM Enterprise COBOL 6.4 Language Reference, SC27-8713-03, p. 71),
/// in USING of BOOLEAN and in INDICATING; the phrase is for each occurrence, whatever they are.
#[test]
fn condition_names_with_subscripts_sc27_8713_p_71() {
    let flags = "01 G.\n 05 T OCCURS 2.\n  10 F PIC X.\n   88 F-YES VALUE 'T' FALSE 'F'.\n01 K PIC 9 VALUE 2.";
    for by in ["F-YES", "F-YES(1)", "F-YES(K)"] {
        generates(&BOTH, flags, "MOVE 'TF' TO G", &format!("CONVERTING F TO JSON BOOLEAN USING {by}"), r#"{"G":{"T":[{"F":true},{"F":false}]}}"#);
        let one = format!("MOVE 'FT' TO G\nJSON GENERATE D FROM T(K) COUNT I CONVERTING F TO JSON BOOLEAN USING {by} END-JSON\nDISPLAY D(1:I)");
        shows(&BOTH, flags, &one, r#"{"T":{"F":true}}"#);
        parses(&BOTH, flags, r#"{"G":{"T":[{"F":true},{"F":false}]}}"#, &format!("CONVERTING F FROM JSON BOOLEAN USING {by}"), "G", "TF");
    }
    let nulls = "01 G.\n 05 T OCCURS 2.\n  10 A PIC X.\n  10 N PIC X.\n   88 N-NULL VALUE 'Y' FALSE 'N'.\n01 K PIC 9 VALUE 2.";
    for by in ["N-NULL", "N-NULL(1)", "N-NULL(K)"] {
        generates(&BOTH, nulls, "MOVE 'aNbY' TO G", &format!("INDICATING A NULL {by}"), r#"{"G":{"T":[{"A":"a"},{"A":null}]}}"#);
        parses(&BOTH, nulls, r#"{"G":{"T":[{"A":null},{"A":"x"}]}}"#, &format!("INDICATING A NULL {by}"), "G", "-YxN");
    }
}

/// The receiver is too small for null, and COUNT (c5hUvFM3~REdTprn24lLIg: JSON-CODE 1).
#[test]
fn generate_of_null_which_does_not_fit_c5huvfm3_redtprn24lllig() {
    let data = "01 G.\n 05 A PIC X VALUE SPACE.\n01 S PIC X(10).";
    shows(
        &BOTH,
        data,
        "JSON GENERATE S FROM G COUNT I CONVERTING A NULL SPACE ON EXCEPTION DISPLAY 'no' END-JSON\nMOVE JSON-CODE TO J\nDISPLAY J ' ' I ' ' S",
        "no\n001 010 {\"G\":{\"A\":",
    );
}

/// What the rules of c5hUvFM3~REdTprn24lLIg do not allow. The item in a table and its indicator not, and one item for both, are
/// refused for JSON GENERATE as for JSON PARSE, for which IBM has the rule (p. 387).
#[test]
fn generate_with_wrong_phrases_c5huvfm3_redtprn24lllig() {
    let data = "01 G.\n 05 A PIC X.\n  88 A-NULL VALUE 'Y'.\n 05 X2 PIC XX.\n 05 N9 PIC 9.\n 05 H.\n  10 N PIC X.\n  88 N-NULL VALUE 'Y'.\n 05 P PIC S9(3) COMP-3.\n 05 V PIC S9V9.\n01 W PIC X.\n01 TB.\n 05 T OCCURS 2.\n  10 TA PIC X.\n  10 TN PIC X.\n   88 TN-NULL VALUE 'Y'.\n 05 S PIC X.";
    let cases = [
        ("G INDICATING A NULL 'Y' IN X2", "X2 has to have PICTURE X"),
        ("G INDICATING A NULL 'Y' IN N9", "N9 has to have PICTURE X"),
        ("G INDICATING A NULL 'Y' IN H", "H has to have PICTURE X"),
        ("G INDICATING A NULL 'Y' IN W", "W is not an item of G"),
        ("G INDICATING A NULL A-NULL", "A cannot tell whether A is null: it is the same item"),
        ("G INDICATING G NULL 'Y' IN N", "G is all there is"),
        ("G INDICATING W NULL 'Y' IN N", "W is not an item of G"),
        ("G INDICATING A NULL 'YY' IN N", "this has to be one character"),
        ("G INDICATING A NULL N", ""),
        ("G INDICATING A(1:1) NULL 'Y' IN N", "is not an item of G"),
        ("G INDICATING A NULL 'Y' IN N(1:1)", "cannot tell whether an item of G is null"),
        ("TB INDICATING TA NULL 'Y' IN S", "it is not in as many tables"),
        ("TB INDICATING S NULL 'Y' IN TN", "it is not in as many tables"),
        ("TB INDICATING TA(1) NULL 'Y' IN TN", "is not an item of TB"),
        ("TB INDICATING TA NULL 'Y' IN TN(1)", "cannot tell whether an item of TB is null"),
        ("TB INDICATING TA NULL TN-NULL(1)(1:1)", "is a condition-name, which cannot have reference modification"),
        ("TB CONVERTING TA(1) NULL SPACE", "is not an item of TB"),
        ("G CONVERTING A(1:1) NULL SPACE", "is not an item of G"),
        ("G CONVERTING P NULL LOW-VALUE", "P cannot be compared with this"),
        ("G CONVERTING V NULL SPACE", "V cannot be compared with this"),
        ("G CONVERTING A NULL QUOTE", "QUOTE cannot be here"),
        ("G CONVERTING A NULL 'x'", "cannot be here"),
        ("G CONVERTING A NULL N", ""),
    ];
    for (rest, why) in cases {
        is_refused(&BOTH, data, &format!("JSON GENERATE D FROM {rest}"), why);
    }
}

// -- JSON PARSE ----------------------------------------------------------------

/// INDICATING (rO5PKRtYxXpyRfrc_2cbqw): the value for null, or the other one; the item keeps what it has for null.
#[test]
fn parse_with_indicating_ro5pkrtyxxpyrfrc_2cbqw() {
    let literal = "INDICATING A IS JSON NULL USING 'Y' AND 'N' IN N";
    parses(&BOTH, ONE, r#"{"G":{"A":null,"B":"b"}}"#, literal, "G", "---Yb");
    parses(&BOTH, ONE, r#"{"G":{"A":"x","B":"b"}}"#, literal, "G", "x  Nb");
    parses(&BOTH, ONE, r#"{"G":{"A":"","B":"b"}}"#, literal, "G", "   Nb");
    parses(&BOTH, ONE, r#"{"G":{"A":null,"B":"b"}}"#, "INDICATING A OF G NULL 'Y' AND 'N' IN N OF G", "G", "---Yb");
    // Conditions: the first value of each, or FALSE.
    parses(&BOTH, ONE, r#"{"G":{"A":null,"B":"b"}}"#, "INDICATING A NULL N-NULL", "G", "---Yb");
    parses(&BOTH, ONE, r#"{"G":{"A":"x","B":"b"}}"#, "INDICATING A NULL N-NULL", "G", "x  Nb");
    let two = "01 G.\n 05 A PIC X.\n 05 N PIC X.\n  88 IS-NULL VALUE 'C' 'D' THRU 'F'.\n  88 NOT-NULL VALUE 'P' THRU 'R' 'Z'.";
    let conditions = "INDICATING A NULL IS-NULL AND NOT-NULL";
    parses(&BOTH, two, r#"{"G":{"A":null}}"#, conditions, "G", "-C");
    parses(&BOTH, two, r#"{"G":{"A":"x"}}"#, conditions, "G", "xP");
    // Each its own; both indicators of one item; the same phrase twice.
    let each = "INDICATING A NULL N-NULL ALSO B NULL M-NULL";
    parses(&BOTH, ITEMS, r#"{"G":{"A":null,"B":"b"}}"#, each, "G", "---YNb");
    parses(&BOTH, ITEMS, r#"{"G":{"A":"x","B":null}}"#, each, "G", "x  NY-");
    parses(&BOTH, ITEMS, r#"{"G":{"A":null,"B":"b"}}"#, "INDICATING A NULL N-NULL ALSO A NULL M-NULL", "G", "---YYb");
    parses(&BOTH, ONE, r#"{"G":{"A":null,"B":"b"}}"#, "INDICATING A NULL N-NULL ALSO A NULL N-NULL", "G", "---Yb");
    // Another order of the phrases, with NAME.
    let ordered = "CONVERTING B NULL SPACE INDICATING A NULL N-NULL NAME A 'x'";
    parses(&BOTH, ONE, r#"{"G":{"x":null,"B":null}}"#, ordered, "G '|'", "---Y |");
}

/// Tables, groups, and an indicator outside the group: only the item itself has to be in it (rO5PKRtYxXpyRfrc_2cbqw).
#[test]
fn parse_with_indicating_in_tables_and_groups_ro5pkrtyxxpyrfrc_2cbqw() {
    let phrase = "INDICATING A NULL 'Y' AND 'N' IN N";
    parses(&BOTH, TABLE, r#"{"G":{"T":[{"A":null},{"A":"x"}]}}"#, phrase, "G", "---Yx  N");
    parses(&BOTH, TABLES, r#"{"G":{"A":[null,"x"]}}"#, phrase, "G", "---x  YN");
    parses(&BOTH, TABLE, r#"{"G":{"T":[{"A":"x"},null]}}"#, "INDICATING T NULL 'Y' AND 'N' IN N", "G", "x  N---Y");
    let variable = "01 C PIC 9 VALUE 2.\n01 G.\n 05 T OCCURS 1 TO 3 DEPENDING ON C.\n  10 A PIC X.\n  10 N PIC X.";
    parses(&BOTH, variable, r#"{"G":{"T":[{"A":null},{"A":"x"}]}}"#, phrase, "G", "-YxN");
    let group = "01 G.\n 05 H.\n  10 N PIC X.\n  10 A PIC X.";
    parses(&BOTH, group, r#"{"G":{"H":null}}"#, "INDICATING H NULL 'Y' AND 'N' IN N", "G", "Y-");
    parses(&BOTH, group, r#"{"G":{"H":{"A":"x"}}}"#, "INDICATING H NULL 'Y' AND 'N' IN N", "G", "Nx");
    // Outside.
    let outside = "01 G.\n 05 A PIC X.\n01 W.\n 05 PIC X VALUE '<'.\n 05 N PIC X VALUE '-'.\n  88 N-NULL VALUE 'Y' FALSE 'N'.\n 05 PIC X VALUE '>'.";
    parses(&BOTH, outside, r#"{"G":{"A":null}}"#, phrase, "G W", "-<Y>");
    parses(&BOTH, outside, r#"{"G":{"A":"x"}}"#, "INDICATING A NULL N-NULL", "G W", "x<N>");
    let tables = "01 G.\n 05 A PIC X OCCURS 2.\n01 W VALUE '<-<-'.\n 05 S OCCURS 2.\n  10 PIC X.\n  10 N PIC X.";
    parses(&BOTH, tables, r#"{"G":{"A":["x",null]}}"#, phrase, "G W", "x-<N<Y");
}

/// "If no null value is found literal-3 is used" (rO5PKRtYxXpyRfrc_2cbqw; IBM, p. 386-387): so also where the text has no name
/// for the item, or none or null for the group which it is in. JSON-STATUS tells what is missing (XFDxownIyb4srCaYz71Jpw: 1),
/// and 32 for the group.
#[test]
fn parse_without_a_name_for_an_item_with_indicating_ro5pkrtyxxpyrfrc_2cbqw() {
    let status = "\nMOVE JSON-STATUS TO J DISPLAY J";
    let phrase = "INDICATING A NULL 'Y' AND 'N' IN N";
    shows(&BOTH, ONE, &(parsing(r#"{"G":{"B":"b"}}"#, phrase, "G") + status), "---Nb\n001");
    let group = "01 G.\n 05 H.\n  10 A PIC X.\n  10 N PIC X.\n 05 B PIC X.";
    shows(&BOTH, group, &(parsing(r#"{"G":{"B":"b"}}"#, phrase, "G") + status), "-Nb\n001");
    shows(&BOTH, group, &(parsing(r#"{"G":{"H":null,"B":"b"}}"#, phrase, "G") + status), "-Nb\n032");
    // Each occurrence of a table.
    shows(&BOTH, "01 G.\n 05 A PIC X OCCURS 2.\n 05 N PIC X OCCURS 2.\n 05 B PIC X.", &(parsing(r#"{"G":{"B":"b"}}"#, phrase, "G") + status), "--NNb\n001");
}

/// CONVERTING from NULL (rO5PKRtYxXpyRfrc_2cbqw): the constant is moved to the item. JSON-STATUS does not have 32, which is an
/// item "unmodified because of value null" (XFDxownIyb4srCaYz71Jpw).
#[test]
fn parse_with_converting_from_null_ro5pkrtyxxpyrfrc_2cbqw() {
    let data = "01 G.\n 05 A PIC X(3).\n 05 B PIC X.";
    let null = r#"{"G":{"A":null,"B":"b"}}"#;
    parses(&BOTH, data, null, "CONVERTING A OF G FROM JSON NULL USING SPACE", "G", "   b");
    parses(&BOTH, data, null, "CONVERTING A NULL ZERO", "G", "000b");
    parses(&BOTH, data, r#"{"G":{"A":"x","B":"b"}}"#, "CONVERTING A NULL ZERO", "G", "x  b");
    for value in ["LOW-VALUE", "HIGH-VALUES"] {
        shows(&BOTH, data, &(parsing(null, &format!("CONVERTING A NULL {value}"), "B") + &format!("\nIF A = {value} DISPLAY 'yes'")), "b\nyes");
    }
    // A group, the occurrence with null, and all of G.
    parses(&BOTH, "01 G.\n 05 H.\n  10 A PIC X.\n  10 B PIC X.\n 05 C PIC X.", r#"{"G":{"H":null,"C":"c"}}"#, "CONVERTING H NULL SPACE", "G", "  c");
    parses(&BOTH, "01 G.\n 05 A PIC X OCCURS 2.", r#"{"G":{"A":[null,"x"]}}"#, "CONVERTING A NULL ZERO", "G", "0x");
    parses(&BOTH, data, r#"{"G":null}"#, "CONVERTING G NULL ZERO", "G", "0000");
    // Numbers.
    let numbers = "01 G.\n 05 P PIC S9(3) COMP-3.\n 05 C PIC 9(3) COMP-5.\n 05 S PIC S99.\n 05 E PIC ZZ9.";
    let shown = "\nMOVE P TO I DISPLAY I\nMOVE C TO I DISPLAY I\nIF S = 0 DISPLAY 'zero'\nDISPLAY E '|'";
    shows(
        &BOTH,
        numbers,
        &(format!("MOVE '{}' TO D\nJSON PARSE D INTO G CONVERTING P NULL ZERO ALSO C NULL ZERO ALSO S NULL ZERO ALSO E NULL ZERO END-JSON", r#"{"G":{"P":null,"C":null,"S":null,"E":null}}"#) + shown),
        "000\n000\nzero\n  0|",
    );
    // Also from BOOLEAN; with INDICATING; and JSON-STATUS.
    let flags = "01 G.\n 05 F PIC X.\n  88 ON-F VALUE 'T' FALSE 'F'.";
    for (value, f) in [("null", "0"), ("true", "T"), ("false", "F")] {
        parses(&BOTH, flags, &format!("{{\"G\":{{\"F\":{value}}}}}"), "CONVERTING F FROM JSON BOOLEAN USING ON-F ALSO F FROM JSON NULL USING ZERO", "G", f);
    }
    let both = parsing(null, "CONVERTING A NULL ZERO INDICATING A NULL 'Y' AND 'N' IN N", "G") + "\nMOVE JSON-STATUS TO J DISPLAY J";
    shows(&BOTH, ONE, &both, "000Yb\n000");
}

/// IGNORING (rO5PKRtYxXpyRfrc_2cbqw): the item is unmodified without 32 in JSON-STATUS; ALL is not for the items of the other
/// phrases; "effects are cumulative".
#[test]
fn parse_with_ignoring_ro5pkrtyxxpyrfrc_2cbqw() {
    let data = "01 G.\n 05 A PIC X.\n 05 H.\n  10 B PIC X.\n 05 T PIC X OCCURS 2.";
    let status = "\nMOVE JSON-STATUS TO J MOVE JSON-CODE TO I DISPLAY J ' ' I";
    let nulls = r#"{"G":{"A":null,"H":null,"T":[null,"x"]}}"#;
    let ignored = |text: &str, phrases: &str, expected: &str| shows(&BOTH, data, &(parsing(text, phrases, "G") + status), expected);
    ignored(nulls, "IGNORING JSON NULL FOR ALL", "---x\n000 000");
    ignored(nulls, "IGNORING NULL FOR ALL ALSO NULL FOR A", "---x\n000 000");
    ignored(nulls, "IGNORING NULL FOR ALL ALSO NULL FOR ALL", "---x\n000 000");
    ignored(r#"{"G":null}"#, "IGNORING NULL FOR ALL", "----\n000 000");
    ignored(r#"{"G":null}"#, "IGNORING NULL FOR G", "----\n000 000");
    // Only those which are named.
    ignored(nulls, "IGNORING NULL FOR A OF G ALSO JSON NULL FOR H ALSO NULL FOR A", "---x\n064 000");
    ignored(nulls, "IGNORING NULL FOR A ALSO NULL FOR T", "---x\n032 000");
    ignored(r#"{"G":{"A":"a","H":{"B":null},"T":["x","y"]}}"#, "IGNORING NULL FOR H", "a-xy\n032 000");
    ignored(nulls, "", "---x\n096 000");
    // null in place of a whole array.
    ignored(r#"{"G":{"A":"a","H":{"B":"b"},"T":null}}"#, "IGNORING NULL FOR T", "ab--\n000 000");
    // The other phrases count all the same.
    let others = "IGNORING NULL FOR ALL INDICATING A NULL 'Y' AND 'N' IN N CONVERTING B NULL ZERO";
    parses(&BOTH, "01 G.\n 05 A PIC X.\n 05 N PIC X.\n 05 B PIC X.\n 05 C PIC X.", r#"{"G":{"A":null,"B":null,"C":null}}"#, others, "G", "-Y0-");
}

/// WITH DETAIL (rO5PKRtYxXpyRfrc_2cbqw) has no message for a null which IGNORING or CONVERTING took.
#[test]
fn parse_with_detail_and_ignoring_ro5pkrtyxxpyrfrc_2cbqw() {
    let text = r#"{"G":{"A":null,"B":"b"}}"#;
    for phrase in ["IGNORING NULL FOR A", "CONVERTING A NULL SPACE"] {
        let source = parsing(text, &format!("WITH DETAIL {phrase}"), "B");
        assert_eq!(outcome(MF, "01 G.\n 05 A PIC X.\n 05 B PIC X.", &source, "refuse"), Ok("b\n".into()));
        assert_eq!(details(), "");
    }
}

/// An error after an indicator was set (fuBtLnZ~pzGPW_x~V7aQ5g of Visual COBOL 11.0: 104): what was done before it stays.
#[test]
fn parse_which_fails_after_an_indicator_was_set_fubtlnz_pzgpw_x_v7aq5g() {
    let source = "MOVE ALL '-' TO G\nMOVE '{\"G\":{\"A\":null,\"B\":[1]}}' TO D\nJSON PARSE D INTO G INDICATING A NULL 'Y' AND 'N' IN N ON EXCEPTION DISPLAY 'no' END-JSON\nMOVE JSON-CODE TO J\nDISPLAY J ' ' G";
    shows(&BOTH, ONE, source, "no\n104 ---Y-");
}

/// null in place of the array of a table with INDICATING or CONVERTING: no page has it, as without them (UXJ024, UXJ006).
#[test]
fn parse_of_null_in_place_of_an_array_uxj024_uxj006() {
    for phrase in ["INDICATING A NULL 'Y' AND 'N' IN N", "CONVERTING A NULL SPACE", ""] {
        for (d, code) in [(MF, "UXJ024"), (IBM, "UXJ006")] {
            for policy in ["refuse", "UXJ=unguaranteed"] {
                let text = outcome(d, TABLES, &format!("DISPLAY 'before'\n{}", parsing(r#"{"G":{"A":null}}"#, phrase, "'after'")), policy).unwrap();
                assert!(text.starts_with("before\nnot supported: a value for the table A which is not an array") && text.contains(&format!("({code} ")), "{text}");
            }
        }
    }
}

/// What the rules of rO5PKRtYxXpyRfrc_2cbqw do not allow.
#[test]
fn parse_with_wrong_phrases_ro5pkrtyxxpyrfrc_2cbqw() {
    let data = "01 G.\n 05 A PIC X.\n 05 X2 PIC XX.\n 05 N PIC X.\n  88 N-NULL VALUE 'Y'.\n 05 M PIC X.\n  88 M-NULL VALUE 'Y'.\n 05 P PIC S9(3) COMP-3.\n 05 L PIC A(3).\n 05 N4 PIC 9(4).\n01 W PIC X.\n\
                01 TB.\n 05 T OCCURS 2.\n  10 TA PIC X.\n  10 TN PIC X.\n   88 TN-NULL VALUE 'Y' FALSE 'N'.\n 05 S PIC X.\n01 TC.\n 05 C PIC X OCCURS 3.";
    let both = [
        ("G INDICATING A NULL N-NULL", "this needs a value for false"),
        ("G INDICATING A NULL N-NULL AND M-NULL", "these are not for the same item"),
        ("G INDICATING A NULL 'Y' AND 'N' IN X2", "X2 has to have PICTURE X"),
        ("G INDICATING A NULL 'YY' AND 'N' IN N", "this has to be one character"),
        ("G INDICATING G NULL 'Y' AND 'N' IN W", "G is all there is"),
        ("G INDICATING W NULL 'Y' AND 'N' IN N", "W is not an item of G"),
        ("G INDICATING A NULL 'Y' AND 'N' IN A", "A cannot tell whether A is null: it is the same item"),
        ("G INDICATING A(1:1) NULL 'Y' AND 'N' IN N", "is not an item of G"),
        ("G INDICATING A NULL 'Y' AND 'N' IN N(1:1)", "cannot tell whether an item of G is null"),
        ("TB INDICATING TA NULL 'Y' AND 'N' IN S", "it is not in as many tables"),
        ("TB INDICATING S NULL 'Y' AND 'N' IN TN", "it is not in as many tables"),
        ("TC INDICATING C NULL 'Y' AND 'N' IN TN", "it is not in as many tables, with as many occurrences"),
        ("TB INDICATING TA(1) NULL 'Y' AND 'N' IN TN", "is not an item of TB"),
        ("TB INDICATING TA NULL TN-NULL(1)(1:1)", "is a condition-name, which cannot have reference modification"),
        ("TB CONVERTING TA(1) NULL SPACE", "is not an item of TB"),
        ("G CONVERTING A(1:1) NULL SPACE", "is not an item of G"),
        ("G CONVERTING P NULL SPACE", "P is a number, which cannot receive this constant"),
        ("G CONVERTING N4 NULL SPACE", "N4 is a number, which cannot receive this constant"),
        ("G CONVERTING L NULL ZERO", "L is alphabetic, which cannot receive ZERO"),
        ("G CONVERTING A NULL QUOTE", "QUOTE cannot be here"),
        ("G CONVERTING A NULL 'x'", "cannot be here"),
        ("G IGNORING NULL FOR W", "W is not an item of G"),
        ("TB IGNORING NULL FOR TA(1)", "is not an item of TB"),
        ("G IGNORING NULL FOR A(1:1)", "is not an item of G"),
        ("G IGNORING NULL FOR A INDICATING A NULL 'Y' AND 'N' IN N", "A cannot have IGNORING and another phrase for its value"),
        ("G IGNORING NULL FOR A CONVERTING A NULL SPACE", "A cannot have IGNORING and another phrase for its value"),
    ];
    for (rest, why) in both {
        is_refused(&BOTH, data, &format!("JSON PARSE D INTO {rest}"), why);
    }
    // [MF] identifier-10 is only drawn as optional: its rule asks for it with literals.
    is_refused(&[MF], data, "JSON PARSE D INTO G INDICATING A NULL 'Y' AND 'N'", "literals here need IN with the item which has them");
    // [MF] IGNORING is not with CONVERTING at all; IBM has only its form for null (p. 386).
    let boolean = "IGNORING NULL FOR A CONVERTING A FROM JSON BOOLEAN USING 'T' AND 'F'";
    is_refused(&[MF], data, &format!("JSON PARSE D INTO G {boolean}"), "A cannot have IGNORING and another phrase for its value");
    parses(&[IBM], "01 G.\n 05 A PIC X.", r#"{"G":{"A":null}}"#, boolean, "G", "-");
}

// -- the subscript ALL ---------------------------------------------------------

/// The example of ap9ZLBEBQgJvQ8RYDXbucA (Visual COBOL 11.0): `b1(all)` with OMITTED is `b1`. Only the last subscript can be ALL
/// (c5hUvFM3~REdTprn24lLIg, rO5PKRtYxXpyRfrc_2cbqw).
#[test]
fn subscript_all_of_json_ap9zlbebqgjvq8rydxbuca() {
    let act = "01 act.\n 02 b1 occurs 2.\n  04 c1 pic 9.";
    for (table, dialects) in [("b1", &BOTH[..]), ("b1(all)", &[MF][..])] {
        let source = format!("move spaces to d move '12' to act\njson generate d from {table} count i name b1 omitted\ndisplay d(1:i)\nmove '00' to act\njson parse d into {table} name b1 omitted\ndisplay act");
        shows(dialects, act, &source, "[{\"c1\":1},{\"c1\":2}]\n12");
    }
    let nested = "01 G.\n 05 R OCCURS 2.\n  10 C PIC 9 OCCURS 2.";
    for table in ["C(2)", "C(2 ALL)"] {
        let source = format!("MOVE '1234' TO G\nJSON GENERATE D FROM {table} COUNT I NAME C OMITTED\nDISPLAY D(1:I)\nMOVE '[8,9]' TO D\nJSON PARSE D INTO {table} NAME C OMITTED\nDISPLAY G");
        shows(&[MF], nested, &source, "[3,4]\n1289");
    }
    for table in ["C(ALL 2)", "C(ALL ALL)", "G(ALL)"] {
        let root = &table[..1];
        for statement in [format!("JSON GENERATE D FROM {table} NAME {root} OMITTED"), format!("JSON PARSE D INTO {table} NAME {root} OMITTED")] {
            is_refused(&[MF], nested, &statement, "");
        }
    }
    let one = "01 G.\n 05 A PIC X OCCURS 2.\n 05 N PIC X OCCURS 2.";
    for phrase in ["NAME A(ALL) 'x'", "SUPPRESS A(ALL)", "INDICATING A(ALL) NULL 'Y' IN N"] {
        is_refused(&[MF], one, &format!("JSON GENERATE D FROM G {phrase}"), "is not an item of G");
    }
    is_refused(&[IBM], act, "JSON GENERATE D FROM b1(ALL) NAME b1 OMITTED", "ALL");
    is_refused(&[IBM], act, "JSON PARSE D INTO b1(ALL) NAME b1 OMITTED", "ALL");
    is_refused(&[MF], act, "XML GENERATE D FROM b1(ALL)", "ALL");
    // It is an extension of the dialect of Micro Focus.
    for statement in ["JSON GENERATE D FROM b1(ALL) NAME b1 OMITTED", "JSON PARSE D INTO b1(ALL) NAME b1 OMITTED"] {
        let source = format!(
            "      $SET DIALECT\"ENTCOBOL\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 act.\n           02 b1 occurs 2.\n               04 c1 pic 9 value 1.\n       01 D PIC X(99).\n       PROCEDURE DIVISION.\n           {statement}\n           GOBACK.\n"
        );
        let refusal = outcome_of(MF, &source, SourceFormat::FIXED, "refuse").unwrap_err();
        assert!(refusal.contains("ALL"), "{refusal}");
        assert_eq!(outcome_of(MF, &source.replace("      $SET DIALECT\"ENTCOBOL\"\n", "").replace("JSON PARSE", "MOVE '[]' TO D\n           JSON PARSE"), SourceFormat::FIXED, "refuse"), Ok(String::new()));
    }
}

// -- behaviour no manual settles -----------------------------------------------

/// A point with a value for `unguaranteed`: refused with the place and the code by default and at `measured`, after `before`.
#[track_caller]
fn is_a_point(code: &str, dialect: Dialect, data: &str, procedure: &str, before: &str, place: &str, accepted: &str) {
    let point = registry().point(code).unwrap_or_else(|| panic!("{code} is not in the registry"));
    for policy in ["refuse", "measured"] {
        let text = outcome(dialect, data, procedure, policy).unwrap_or_else(|e| e);
        assert!(text.starts_with(&format!("{before}not supported: ")) && text.contains(place), "{code}: {text}");
        assert!(text.contains(&format!("({code} {}, unknown: ", point.name)) && text.contains(&point.searched) && text.contains("accepts it with unguaranteed"), "{code}: {text}");
    }
    assert_eq!(outcome(dialect, data, procedure, &format!("{code}=unguaranteed")), Ok(accepted.into()), "{code}");
}

/// JSON-STATUS after a null for an item with INDICATING (UXJ032, UXJ033): the statement runs, and the program ends where it reads
/// the register. `unguaranteed`: 32, in a table 64, as for each item "unmodified because of value null" (XFDxownIyb4srCaYz71Jpw).
#[test]
fn json_status_after_an_indicated_null_uxj032_uxj033_xfdxowniyb4srcayz71jpw() {
    let place = "JSON-STATUS after a JSON PARSE with a null for an item which has INDICATING";
    let phrase = "INDICATING A NULL 'Y' AND 'N' IN N";
    let null = r#"{"G":{"A":null,"B":"b"}}"#;
    for (code, d) in [("UXJ032", MF), ("UXJ033", IBM)] {
        let read = "\nMOVE JSON-STATUS TO J\nDISPLAY J";
        is_a_point(code, d, ONE, &(parsing(null, phrase, "G") + read), "---Yb\n", place, "---Yb\n032\n");
        is_a_point(code, d, ONE, &(parsing(null, phrase, "G") + "\nIF JSON-STATUS = 32 DISPLAY 'yes'"), "---Yb\n", place, "---Yb\nyes\n");
        is_a_point(code, d, TABLES, &(parsing(r#"{"G":{"A":[null,"x"]}}"#, phrase, "G") + read), "---x  YN\n", place, "---x  YN\n064\n");
        // IGNORING ALL is not for this item.
        is_a_point(code, d, ONE, &(parsing(null, &format!("IGNORING NULL FOR ALL {phrase}"), "G") + read), "---Yb\n", place, "---Yb\n032\n");
        // Not after a JSON PARSE without such a null, also when an earlier one had it.
        let next = "\nMOVE '{\"G\":{\"A\":\"x\",\"B\":\"c\"}}' TO D\nJSON PARSE D INTO G INDICATING A NULL 'Y' AND 'N' IN N END-JSON\nMOVE JSON-STATUS TO J\nDISPLAY G J";
        shows(&[d], ONE, &(parsing(null, phrase, "G") + next), "---Yb\nx  Nc000");
        // With another program which reads it, at the statement.
        let nested = |policy| {
            let source = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{ONE}\n{OTHERS}\nPROCEDURE DIVISION.\nDISPLAY 'before'\n{}\nCALL 'U'\nGOBACK.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(3).\nPROCEDURE DIVISION.\nMOVE JSON-STATUS TO K\nDISPLAY K\nGOBACK.\nEND PROGRAM U.\nEND PROGRAM T.\n",
                parsing(null, phrase, "G")
            );
            outcome_of(d, &source, SourceFormat::FREE, policy)
        };
        let text = nested("refuse").unwrap();
        assert!(text.starts_with("before\nnot supported: a null for A, which has INDICATING, where JSON-STATUS") && text.contains(&format!("({code} ")), "{text}");
        assert_eq!(nested(&format!("{code}=unguaranteed")), Ok("before\n---Yb\n032\n".into()));
    }
    // WITH DETAIL has to tell of it or not, at the statement.
    let detail = format!("DISPLAY 'before'\n{}", parsing(null, &format!("WITH DETAIL {phrase}"), "G"));
    let text = outcome(MF, ONE, &detail, "refuse").unwrap();
    assert!(text.starts_with("before\nnot supported: a null for A, which has INDICATING, where JSON-STATUS or a message of WITH DETAIL depends on it (UXJ032 "), "{text}");
    assert_eq!(outcome(MF, ONE, &detail, "UXJ=unguaranteed"), Ok("before\n---Yb\n".into()));
    assert!(details().ends_with(", data item matching JSON name A was unmodified because of value null at offset 11.\n"), "{}", details());
}

/// An array with fewer values than the table has occurrences, with INDICATING (UXJ034, UXJ035; IBM Programming Guide of 6.4,
/// p. 612: the other occurrences "are not assigned"). `unguaranteed`: no null was found for them.
#[test]
fn short_array_with_indicating_uxj034_uxj035() {
    let phrase = "INDICATING A NULL 'Y' AND 'N' IN N";
    for (code, d) in [("UXJ034", MF), ("UXJ035", IBM)] {
        let place = |table: &str| format!("an array for {table} with fewer values than the table has occurrences, for which there is INDICATING");
        is_a_point(code, d, TABLES, &parsing(r#"{"G":{"A":["x"]}}"#, phrase, "G"), "", &place("A"), "x  ---NN\n");
        is_a_point(code, d, TABLE, &parsing(r#"{"G":{"T":[{"A":null}]}}"#, phrase, "G"), "", &place("T"), "---Y---N\n");
    }
}

/// Phrases of JSON PARSE against each other (UXJ036, UXJ037): refused before anything runs, at every level.
#[test]
fn phrases_of_json_parse_against_each_other_uxj036_uxj037() {
    let cases = [
        ("INDICATING A NULL N-NULL ALSO B NULL N-NULL", "N as what tells whether B is null, and also for A"),
        ("INDICATING A NULL 'Y' AND 'N' IN N ALSO A NULL 'Z' AND 'N' IN N", "N as what tells whether A is null, and also for A"),
        ("INDICATING A NULL N-NULL SUPPRESS A", "SUPPRESS of A and INDICATING of A"),
        ("CONVERTING A NULL SPACE ALSO A NULL ZERO", "CONVERTING A from NULL with two values"),
    ];
    for (code, d) in [("UXJ036", MF), ("UXJ037", IBM)] {
        for policy in ["refuse", "measured", "UXJ=unguaranteed"] {
            for (phrase, place) in cases {
                let text = outcome(d, ONE, &format!("DISPLAY 'before'\nJSON PARSE D INTO G {phrase}"), policy).unwrap_err();
                assert!(text.contains(place) && text.contains(&format!("({code} ")) && text.contains("no level accepts it"), "{policy}: {text}");
            }
        }
    }
}

/// `(ALL)` without NAME ... OMITTED (UXJ038): refused before anything runs, at every level.
#[test]
fn subscript_all_with_a_name_uxj038() {
    for statement in ["JSON GENERATE D FROM A(ALL)", "JSON PARSE D INTO A(ALL)", "JSON GENERATE D FROM A(ALL) NAME A 'x'"] {
        for policy in ["refuse", "measured", "UXJ=unguaranteed"] {
            let text = outcome(MF, TABLES, &format!("DISPLAY 'before'\n{statement}"), policy).unwrap_err();
            assert!(text.contains("A(ALL) without NAME OF A IS OMITTED (UXJ038 ") && text.contains("no level accepts it"), "{policy}: {text}");
        }
    }
}

/// NAME and SUPPRESS of the indicator (UXJ039, UXJ040): it is "otherwise ignored" (rO5PKRtYxXpyRfrc_2cbqw; IBM, p. 374), and no
/// page tells whether they are an error. `unguaranteed`: they change nothing.
#[test]
fn name_or_suppress_of_the_indicator_uxj039_uxj040() {
    let place = "NAME or SUPPRESS of N, which tells whether A is null";
    for (code, d) in [("UXJ039", MF), ("UXJ040", IBM)] {
        for phrase in ["NAME N 'x'", "SUPPRESS N"] {
            let generate = format!("MOVE 'Y' TO N\nJSON GENERATE D FROM G COUNT I INDICATING A NULL 'Y' IN N {phrase} END-JSON\nDISPLAY D(1:I)");
            is_a_point(code, d, ONE, &generate, "", place, "{\"G\":{\"A\":null,\"B\":\"b\"}}\n");
            let parse = parsing(r#"{"G":{"A":null,"B":"b"}}"#, &format!("INDICATING A NULL 'Y' AND 'N' IN N {phrase}"), "G");
            is_a_point(code, d, ONE, &parse, "", place, "---Yb\n");
        }
    }
}

/// The text has the name of the indicator (UXJ041, UXJ042), which it "should not" (rO5PKRtYxXpyRfrc_2cbqw) and "shall not" have
/// (IBM, p. 387). `unguaranteed`: a name without an item, JSON-STATUS 2.
#[test]
fn name_of_the_indicator_in_the_text_uxj041_uxj042() {
    for (code, d) in [("UXJ041", MF), ("UXJ042", IBM)] {
        let source = parsing(r#"{"G":{"A":"x","n":"q","B":"b"}}"#, "INDICATING A NULL 'Y' AND 'N' IN N", "G") + "\nMOVE JSON-STATUS TO J\nDISPLAY J";
        is_a_point(code, d, ONE, &source, "", "n in the text, which is the name of an item which tells whether another one is null", "x  Nb\n002\n");
    }
    // The # of Micro Focus is not in the name (AseJ0ppO6JrB4gBS5rE5FA of Visual COBOL 11.0).
    let source = parsing(r##"{"G":{"A":"x","n":"q"}}"##, "INDICATING A NULL 'Y' AND 'N' IN #N", "G");
    is_a_point("UXJ041", MF, "01 G.\n 05 A PIC X.\n 05 #N PIC X.", &source, "", "n in the text, which is the name of an item which tells whether another one is null", "xN\n");
}

/// The guide `docs/using/json-null.md`, in each language: its program, its message, and what it shows with each remedy
/// (rO5PKRtYxXpyRfrc_2cbqw; UXJ032, UXJ033).
#[test]
fn guide_on_null_in_json_ro5pkrtyxxpyrfrc_2cbqw() {
    let pages = [
        include_str!("../../../../docs/using/json-null.md"),
        include_str!("../../../../docs/zh/using/json-null.md"),
        include_str!("../../../../docs/ja/using/json-null.md"),
    ]
    .map(|p| p.replace("\r\n", "\n"));
    let program = |page: &str| page.split("```cobol\n").nth(1).and_then(|b| b.split("```").next()).unwrap().to_string();
    let source = program(&pages[0]);
    let (old, new) = ("if json-status = 0 display \"all there\" end-if", "if a-null = \"N\" display \"all there\" end-if");
    let told = "not supported: JSON-STATUS after a JSON PARSE with a null for an item which has INDICATING";
    for page in &pages {
        assert!(program(page) == source && source.contains(old) && page.contains(&format!("`{new}`")) && page.contains(&format!("`{told}`")) && page.contains("`oldY`"));
        assert!(page.contains("`--unspecified UXJ=unguaranteed`") && page.contains("`--unspecified UXJ033=unguaranteed`"));
    }
    for (d, code) in [(MF, "UXJ032"), (IBM, "UXJ033")] {
        let now = outcome_of(d, &source, SourceFormat::FIXED, "refuse").unwrap();
        assert!(now.starts_with(&format!("{told} ({code} ")), "{now}");
        assert_eq!(outcome_of(d, &source, SourceFormat::FIXED, "UXJ=unguaranteed"), Ok("oldY\n".into()));
        assert_eq!(outcome_of(d, &source.replace(old, new), SourceFormat::FIXED, "refuse"), Ok("oldY\n".into()));
    }
}
