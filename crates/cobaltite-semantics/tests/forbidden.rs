//! CONSTANT, REDEFINES, VALUE, EXTERNAL and names of level 78 which the pages of Micro Focus forbid (design/data-descriptions.md). The programs of the
//! rows are in `data_cases.txt` of cobaltite-cli; here is what a row for each cause would only repeat.

use cobaltite_parser::{CobolParser, Dialect as Syntax, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

const IDS: [&str; 5] = [ids::DATA_CONSTANT_ITEM, ids::DATA_LEVEL_78, ids::DATA_REDEFINES, ids::DATA_VALUE_PLACE, ids::DATA_EXTERNAL_PLACE];
const NONE: [&str; 0] = [];

fn model_by(name: &str, dialect: Dialect, source: &str, change: impl Fn(&mut Rules, &mut Options)) -> Model {
    let syntax = Syntax::from_name(name).unwrap();
    let mut rules = (*Rules::of(dialect).with_syntax(&syntax.full_name())).clone();
    let mut options = Options::of(dialect);
    change(&mut rules, &mut options);
    options.rules = rules.into();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: Some(syntax), ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), options)
}

/// What has the IDs of these rules, with `?` before what is not sure.
fn issues(model: &Model) -> Vec<String> {
    let all = model.programs.iter().flat_map(|p| &p.issues).filter(|i| IDS.contains(&i.id));
    all.map(|i| if i.certainty == Certainty::Sure { i.text.clone() } else { format!("?{}", i.text) }).collect()
}

fn told(source: &str) -> Vec<String> {
    issues(&model_by("MF", Dialect::MicroFocus, source, |_, _| {}))
}

fn told_with(source: &str, point: &str) -> Vec<String> {
    issues(&model_by("MF", Dialect::MicroFocus, source, |r, _| r.unspecified.take(&format!("{point}=unguaranteed")).unwrap()))
}

fn told_by_pro_cobol(source: &str) -> Vec<String> {
    issues(&model_by("MF", Dialect::MicroFocus, source, |_, o| o.pro_cobol = true))
}

fn program(data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n")
}

fn working(data: &str, procedure: &str) -> String {
    program(&format!("WORKING-STORAGE SECTION.\n{data}"), procedure)
}

/// A program with an XD of the XML syntax, whose items have no VALUE and no EXTERNAL (BKDIDIXMLES004), which is told where they are built.
fn of_xd(record: &str) -> String {
    let source = format!("$SET PREPROCESS(PREXML) ENDP\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN \"f.xml\" ORGANIZATION IS XML.\nDATA DIVISION.\nFILE SECTION.\nXD F.\n{record}\nPROCEDURE DIVISION.\nSTOP RUN.\n");
    let model = model_by("MF", Dialect::MicroFocus, &source, |_, _| {});
    assert_eq!(model.programs[0].issues.iter().filter(|i| i.id == ids::DATA_XD).count(), 1, "{source}");
    source
}

#[track_caller]
fn nothing(source: &str) {
    assert_eq!(told(source), NONE, "{source}");
}

/// One sure issue, with these words in it.
#[track_caller]
fn one(source: &str, words: &str) {
    let found = told(source);
    assert!(found.len() == 1 && found[0].contains(words) && !found[0].starts_with('?'), "{words}\n{found:?}\n{source}");
}

const K: &str = "01 K CONSTANT PIC 9(3) VALUE 1.\n01 A PIC 9(3) VALUE 1.\n01 B PIC 9(3) VALUE 1.\n01 X PIC X(9) VALUE SPACES.\n01 T.\n 05 E PIC 9 OCCURS 3 INDEXED BY I.\n";

/// "Cannot be used in an operand that the statement could modify" (bfc1742953038379 of Visual COBOL 12.0; GUID-7F6B6B3B): each statement
/// with K as such an operand, and beside it the same statement which only reads K.
#[test]
fn statements_which_could_change_a_constant_guid_7f6b6b3b() {
    const TOLD: &str = "K cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move K to another item and change that";
    for (changes, reads) in [
        ("ACCEPT K", "DISPLAY K"),
        ("ADD 1 TO K", "ADD K TO A"),
        ("ADD A TO B GIVING K", "ADD A K GIVING B"),
        ("COMPUTE K = 1", "COMPUTE A = K"),
        ("DIVIDE 5 BY 2 GIVING A REMAINDER K", "DIVIDE K BY 2 GIVING A REMAINDER B"),
        ("MULTIPLY 2 BY K", "MULTIPLY K BY A"),
        ("INITIALIZE K", "INITIALIZE A REPLACING NUMERIC DATA BY K"),
        ("INSPECT K REPLACING ALL \"1\" BY \"2\"", "INSPECT X REPLACING ALL K BY \"222\""),
        ("INSPECT X TALLYING K FOR ALL \"1\"", "INSPECT K TALLYING A FOR ALL \"1\""),
        ("PERFORM VARYING K FROM 1 BY 1 UNTIL A = 1 CONTINUE END-PERFORM", "PERFORM VARYING A FROM K BY K UNTIL A > K CONTINUE END-PERFORM"),
        ("SEARCH E VARYING K WHEN E(I) = 1 CONTINUE END-SEARCH", "SEARCH E VARYING A WHEN E(I) = K CONTINUE END-SEARCH"),
        ("STRING X DELIMITED BY SIZE INTO K", "STRING K DELIMITED BY SIZE INTO X"),
        ("STRING \"A\" DELIMITED BY SIZE INTO X WITH POINTER K", "STRING X DELIMITED BY K INTO T"),
        ("UNSTRING X INTO K", "UNSTRING K INTO X"),
        ("UNSTRING X INTO A TALLYING IN K", "UNSTRING X DELIMITED BY K INTO A TALLYING IN B"),
        ("UNSTRING X DELIMITED BY \",\" INTO A COUNT IN K", "UNSTRING X DELIMITED BY \",\" INTO A COUNT IN B"),
        ("CALL \"S\" GIVING K", "CALL \"S\" USING BY CONTENT K GIVING A"),
        ("CALL \"S\" RETURNING K", "CALL \"S\" USING K RETURNING A"),
        ("MOVE 1 TO K", "MOVE K TO E(K)"),
    ] {
        assert_eq!(told(&working(K, changes)), [TOLD], "{changes}");
        nothing(&working(K, reads));
    }
    let group = "01 K CONSTANT.\n 05 N PIC 9 VALUE 1.\n01 G.\n 05 N PIC 9 VALUE 2.\n";
    one(&working(group, "MOVE CORRESPONDING G TO K"), "N cannot be given a value, as K, which it is in, is described with CONSTANT");
    nothing(&working(group, "MOVE CORRESPONDING K TO G"));
    let file = |clause: &str, statements: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN TO \"f\"{clause}.\n SELECT S ASSIGN TO \"s\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC 9(3).\nSD S.\n01 SR PIC 9(3).\nWORKING-STORAGE SECTION.\n01 K CONSTANT PIC 9(3) VALUE 1.\n01 A PIC 9(3).\nPROCEDURE DIVISION.\nP1.\n{statements}\nSTOP RUN.\nP2.\nCONTINUE.\n")
    };
    one(&file("", "READ F INTO K"), TOLD);
    one(&file("", "SORT S ON ASCENDING KEY SR INPUT PROCEDURE P2 OUTPUT PROCEDURE P2\nRETURN S INTO K AT END CONTINUE"), TOLD);
    one(&file(" FILE STATUS K", "OPEN INPUT F"), TOLD);
    nothing(&file("", "READ F INTO A\nWRITE R FROM K"));
    let screen = |statement: &str, status: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n CRT STATUS IS {status}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K CONSTANT PIC 9(3) VALUE 1.\n01 A PIC 9(3).\nSCREEN SECTION.\n01 SC.\n 05 LINE 1 COL 1 PIC 9(3) USING K.\nPROCEDURE DIVISION.\n{statement}\nSTOP RUN.\n")
    };
    one(&screen("ACCEPT SC", "A"), TOLD);
    nothing(&screen("DISPLAY SC", "K"));
    one(&screen("ACCEPT A AT 0101", "K"), TOLD);
}

/// What CONSTANT excludes, for the item and for one in it (GUID-7F6B6B3B; pointer types: HRLHLHPDF40Q; tables: bfc1742953038379).
#[test]
fn what_constant_cannot_be_on_guid_7f6b6b3b() {
    let both = |section: &str, clauses: &str, own: &str, below: &str| {
        one(&program(&format!("{section} SECTION.\n01 K CONSTANT {clauses}."), "CONTINUE"), &format!("K cannot have CONSTANT, as {own} ("));
        one(&program(&format!("{section} SECTION.\n01 K CONSTANT.\n 05 A {clauses}."), "CONTINUE"), &format!("K cannot have CONSTANT, as {below} ("));
        // The same without the word is as before.
        nothing(&program(&format!("{section} SECTION.\n01 K {clauses}."), "CONTINUE"));
    };
    for usage in ["COMP-1", "COMP-2", "POINTER", "POINTER-32", "PROCEDURE-POINTER", "FUNCTION-POINTER", "PROGRAM-POINTER", "EVENT-POINTER", "MONITOR-POINTER", "MUTEX-POINTER", "SEMAPHORE-POINTER", "THREAD-POINTER"] {
        for section in ["WORKING-STORAGE", "LINKAGE"] {
            both(section, &format!("USAGE {usage}"), &format!("its USAGE is {usage}"), &format!("the USAGE of A in it is {usage}"));
        }
    }
    both("WORKING-STORAGE", "PIC 1 VALUE B\"1\"", "its picture is that of a boolean item", "the picture of A in it is that of a boolean item");
    both("WORKING-STORAGE", "PIC X EXTERNAL-FORM VALUE \"A\"", "it has EXTERNAL-FORM", "A in it has EXTERNAL-FORM");
    both("WORKING-STORAGE", "PIC X OCCURS 2 INDEXED BY I VALUE \"A\"", "it has the index-name I", "A in it has the index-name I");
    both("WORKING-STORAGE", "PIC X", "it has no VALUE", "A in it has no VALUE");
    // An index data item is no index-name; in Working-Storage it cannot have the VALUE which is asked for.
    nothing(&program("LINKAGE SECTION.\n01 K CONSTANT.\n 05 A USAGE INDEX.", "CONTINUE"));
    one(&working("01 K CONSTANT USAGE INDEX.", "CONTINUE"), "it has no VALUE");
    one(&working("01 K CONSTANT.\n 05 T OCCURS 2.\n  10 T2 PIC X OCCURS 2 VALUE \"B\".", "CONTINUE"), "T2 in it is a table in a table (bfc1742953038379)");
    for (data, words) in [
        ("WORKING-STORAGE SECTION.\n01 G.\n 05 K CONSTANT PIC X VALUE \"A\".", "it is not of level 01"),
        ("WORKING-STORAGE SECTION.\n77 K CONSTANT PIC X VALUE \"A\".", "it is not of level 01"),
        ("LOCAL-STORAGE SECTION.\n01 K CONSTANT PIC X VALUE \"A\".", "it is not in the WORKING-STORAGE or LINKAGE SECTION"),
        ("THREAD-LOCAL-STORAGE SECTION.\n01 K CONSTANT PIC X VALUE \"A\".", "it is in the THREAD-LOCAL-STORAGE SECTION"),
        ("WORKING-STORAGE SECTION.\n01 K CONSTANT PIC X VALUE \"A\" THREAD-LOCAL.", "it has THREAD-LOCAL"),
        ("WORKING-STORAGE SECTION.\n01 A PIC X.\n01 K REDEFINES A CONSTANT PIC X.", "it has REDEFINES"),
    ] {
        one(&program(data, "CONTINUE"), &format!("K cannot have CONSTANT, as {words} (GUID-7F6B6B3B)"));
    }
    one(&working("01 K CONSTANT PIC X VALUE \"A\".\n01 B REDEFINES K PIC X.", "CONTINUE"), "B cannot redefine K, which is described with CONSTANT (GUID-7F6B6B3B)");
    // USAGE of the group is told at the item, and an item of a type can have no VALUE.
    one(&working("01 K CONSTANT USAGE COMP-2.\n 05 A.\n  10 B.", "CONTINUE"), "the USAGE of B in it is COMP-2");
    nothing(&working("01 T TYPEDEF PIC X.\n01 K CONSTANT.\n 05 A USAGE T.", "CONTINUE"));
    // VALUE of a group, of a type, EXTERNAL, and the word in names and comments.
    nothing(&working("01 K CONSTANT VALUE \"AB\".\n 05 A PIC X.\n 05 B PIC X.\n01 L CONSTANT EXTERNAL PIC X.\n01 T TYPEDEF CONSTANT PIC X.\n01 CONSTANT-A PIC X VALUE \"A\".\n78 CONSTANT-B VALUE 1.\n01 N PIC 9 *> CONSTANT\n VALUE CONSTANT-B.", "MOVE 1 TO N\nMOVE \"B\" TO CONSTANT-A"));
}

/// CONSTANT is no reserved word without ISO2002 (HRLHLHARES01U005), and the name comes first in an entry (HRLHLHPDF402): an item can have it.
#[test]
fn an_item_with_the_name_constant_hrlhlhares01u005() {
    for (data, statement) in [("01 CONSTANT.\n 05 A PIC X.", "MOVE \"B\" TO A"), ("01 CONSTANT VALUE \"AB\".\n 05 A PIC X(2).", "MOVE \"CD\" TO A")] {
        nothing(&working(data, statement));
    }
    one(&working("01 CONSTANT CONSTANT PIC X.", "CONTINUE"), "FILLER cannot have CONSTANT, as it has no VALUE");
    for data in ["01 CONSTANT PIC X.", "01 CONSTANT PIC X VALUE \"A\".", "01 G.\n 05 CONSTANT PIC X.", "77 CONSTANT PIC X.", "01 A PIC X.\n01 CONSTANT REDEFINES A PIC X."] {
        nothing(&working(data, "MOVE \"B\" TO CONSTANT\nDISPLAY CONSTANT"));
    }
    // At level 21 on, 05 CONSTANT has no name in the parse, yet is no constant and INITIALIZE WITH FILLER treats it as FILLER.
    nothing(&working("01 G.\n 05 CONSTANT PIC X VALUE \"Q\".", "INITIALIZE G WITH FILLER"));
}

/// "An elementary item with the same attributes as the programmer-defined usage", and for a group type "an identical structure"
/// (HRLHLHPDF40Q; the point UDT075).
#[test]
fn items_which_are_constant_by_their_type_hrlhlhpdf40q() {
    let of = |data: &str, procedure: &str| {
        working(&format!("01 T TYPEDEF CONSTANT PIC X(3).\n01 TT TYPEDEF USAGE T.\n01 GT TYPEDEF CONSTANT.\n 05 TA PIC X(3).\n{data}"), procedure)
    };
    let v = "01 V.\n 05 V1 USAGE T.\n 05 V2 PIC X(2).\n";
    one(&of("01 U USAGE TT.", "MOVE \"A\" TO U"), "U cannot be given a value, as its type T is described with CONSTANT (HRLHLHPDF40Q)");
    one(&of(v, "MOVE \"A\" TO V"), "V cannot be given a value, as V1 in it, whose type T is described with CONSTANT, would change (HRLHLHPDF40Q): leave CONSTANT out of the type, or change the other items of V");
    one(&of(&format!("{v}66 W RENAMES V1 THRU V2."), "MOVE \"A\" TO W"), "W cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change (HRLHLHPDF40Q): leave CONSTANT out of the type, or change items beside V1");
    one(&of("01 G.\n 05 V OCCURS 2.\n  10 V1 USAGE T.", "MOVE \"A\" TO V(2)"), "V1 in it, whose type T");
    // The copy of an item in a type.
    one(&of("01 O TYPEDEF.\n 05 OA USAGE T.\n01 P USAGE O.", "MOVE \"A\" TO OA OF P"), "OA cannot be given a value, as its type T");
    for (data, procedure, words) in [
        ("01 U USAGE GT.", "MOVE \"A\" TO TA OF U", "TA is given a value, and it is in an item of the group type GT, which is described with CONSTANT (HRLHLHPDF40Q)"),
        ("01 U USAGE GT.", "MOVE \"A\" TO U", "U is given a value, and it is an item of the group type GT,"),
        ("01 V.\n 05 U USAGE GT.", "MOVE \"A\" TO V", "V is given a value, and U, which would change, is an item of the group type GT,"),
        ("01 U USAGE GT.\n01 V REDEFINES U PIC X(3).", "MOVE \"A\" TO V", "V is given a value, and U, which would change, is an item of the group type GT,"),
    ] {
        let source = of(data, procedure);
        one(&source, words);
        assert!(told(&source)[0].contains("(UDT075 "), "{source}");
        assert_eq!(told_with(&source, "UDT075"), NONE, "{source}");
    }
    // What does not change V1, or is not known to.
    let g = "01 G.\n 05 V2 PIC X(2).\n";
    for (data, procedure) in [
        (v.to_string(), "MOVE \"A\" TO V(1:2)"),
        (v.to_string(), "MOVE \"A\" TO V2"),
        (v.to_string(), "MOVE V TO V2\nDISPLAY V V1"),
        (format!("{v}{g}"), "MOVE CORRESPONDING G TO V"),
        ("01 V.\n 05 FILLER USAGE T.\n 05 V2 PIC X(2).".to_string(), "INITIALIZE V"),
        ("01 V.\n 05 FILLER USAGE GT.\n 05 V2 PIC X(2).".to_string(), "MOVE \"A\" TO V2"),
        ("01 V.\n 05 V1 USAGE T.\n 05 V2 PIC 9(2).".to_string(), "INITIALIZE V REPLACING NUMERIC DATA BY 0"),
    ] {
        nothing(&of(&data, procedure));
    }
    // INITIALIZE leaves out what cannot be a receiving operand of a MOVE (HRLHLHPDF90B), but not what lies on it.
    for statement in ["INITIALIZE V", "INITIALIZE V REPLACING ALPHANUMERIC DATA BY \"Z\"", "INITIALIZE V ALL TO VALUE THEN TO DEFAULT", "INITIALIZE V WITH FILLER"] {
        nothing(&of(v, statement));
    }
    let shared = "01 V.\n 05 V0 PIC X(3).\n 05 V1 REDEFINES V0 USAGE T.\n 05 V2 PIC X(2).\n";
    one(&of(shared, "INITIALIZE V"), "V0 cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change");
    one(&of(shared, "INITIALIZE V REPLACING ALPHANUMERIC DATA BY \"Z\""), "V0 cannot be given a value, as V1, which shares its storage");
    // Only the group has a VALUE.
    nothing(&of("01 V VALUE \"ABCDE\".\n 05 V1 USAGE T.\n 05 V2 PIC X(2).", "INITIALIZE V ALL TO VALUE"));
    nothing(&of(v, "INITIALIZE V2"));
    one(&of("01 U USAGE T.", "INITIALIZE U"), "U cannot be given a value, as its type T");
    one(&of("01 V.\n 05 U USAGE GT.\n 05 V2 PIC X.", "INITIALIZE V"), "V is given a value, and U, which would change,");
}

/// The page of CONSTANT names operands of statements, and neither files nor the record which READ fills (bfc1742953038379): only a
/// statement which names the record is refused.
#[test]
fn a_record_with_a_constant_by_its_type_bfc1742953038379() {
    let of = |statements: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN TO \"f\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T TYPEDEF CONSTANT PIC X(3).\n01 W PIC X(5).\nFILE SECTION.\nFD F.\n01 R.\n 05 V1 USAGE T.\n 05 V2 PIC X(2).\nPROCEDURE DIVISION.\n{statements}\nSTOP RUN.\n")
    };
    for statements in ["OPEN INPUT F\nREAD F\nCLOSE F", "READ F INTO W", "WRITE R", "REWRITE R", "MOVE \"A\" TO V2\nWRITE R"] {
        nothing(&of(statements));
    }
    // A record which FILE STATUS names is written as its item (ours), also by the OPEN of another file.
    let status = of("OPEN INPUT E").replace(" SELECT F ASSIGN TO \"f\".\n", " SELECT F ASSIGN TO \"f\".\n SELECT E ASSIGN TO \"e\" FILE STATUS IS S1.\n").replace("WORKING-STORAGE SECTION.\n", "WORKING-STORAGE SECTION.\n01 T2 TYPEDEF CONSTANT PIC XX.\n").replace("FD F.\n", "FD E.\n01 E1 PIC X.\nFD F.\n01 S1 USAGE T2.\n");
    one(&status, "S1 cannot be given a value, as its type T2");
    // SQLCODE is written at its own name as well, but by no statement of the file.
    let code = of("EXEC SQL COMMIT END-EXEC").replace("01 R.\n", "01 SQLCODE USAGE T3.\n01 R.\n").replace("WORKING-STORAGE SECTION.\n", "WORKING-STORAGE SECTION.\n01 T3 TYPEDEF CONSTANT PIC S9(9) COMP-5.\n");
    let found = told_by_pro_cobol(&code);
    assert!(found.len() == 1 && found[0].starts_with("SQLCODE cannot be given a value"), "{found:?}");
    // Another record of the file is no redefinition by its description.
    nothing(&of("MOVE W TO R").replace(" 05 V2 PIC X(2).\n", " 05 V2 PIC X(2).\n01 R2 PIC X(5).\n").replace("MOVE W TO R\n", "MOVE W TO R2\n"));
    one(&of("MOVE W TO R").replace(" 05 V2 PIC X(2).\n", " 05 V2 PIC X(2).\n01 R2 REDEFINES R PIC X(5).\n").replace("MOVE W TO R\n", "MOVE W TO R2\n"), "R2 cannot be given a value, as V1, which shares its storage");
    for statements in ["WRITE R FROM W", "MOVE W TO R"] {
        one(&of(statements), "R cannot be given a value, as V1 in it");
    }
}

/// Each place where `uses` does not tell what a statement does, with an issue where it is refused and none where it runs
/// (rxe1765796229471, HRLHLHPDF902, bfc1742953038379, COBCH1966).
#[test]
fn places_where_uses_does_not_tell() {
    let data = "WORKING-STORAGE SECTION.\n01 K CONSTANT PIC 9(3) VALUE 1.\n01 A PIC 9(3).\n01 P POINTER.\nLINKAGE SECTION.\n01 L CONSTANT PIC 9(3).\n01 M1 PIC 9(3).";
    let header = |using: &str, statements: &str| program(data, statements).replace("PROCEDURE DIVISION.", &format!("PROCEDURE DIVISION {using}."));
    const VALUE: &str = "K cannot be given a value";
    one(&header("USING K", "CONTINUE"), VALUE);
    one(&header("USING BY REFERENCE L K", "CONTINUE"), VALUE);
    // Of the File Section as well, where only a type can bring the clause.
    let file = |header: &str, statements: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN TO \"f\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T TYPEDEF CONSTANT PIC X(3).\nFILE SECTION.\nFD F.\n01 R USAGE T.\nPROCEDURE DIVISION{header}.\n{statements}\nSTOP RUN.\n");
    one(&file(" USING R", "CONTINUE"), "R cannot be given a value, as its type T is described with CONSTANT");
    one(&file("", "GOBACK\nENTRY \"E\" USING R"), "R cannot be given a value, as its type T is described with CONSTANT");
    nothing(&file("", "DISPLAY R"));
    for using in ["USING L", "USING M1 RETURNING L"] {
        nothing(&header(using, "CONTINUE"));
    }
    one(&header("", "GOBACK\nENTRY \"E\" USING K"), VALUE);
    one(&header("", "SET ADDRESS OF M1 TO ADDRESS OF K"), "the address of K cannot be given to M1, as K is described with CONSTANT and could be changed through M1 (COBCH1966): move K to another item and take the address of that");
    for statements in ["GOBACK\nENTRY \"E\" USING L", "CALL \"S\" USING K", "CALL \"S\" USING BY REFERENCE K", "SET P TO ADDRESS OF K", "IF ADDRESS OF K = P CONTINUE END-IF", "SET ADDRESS OF M1 TO ADDRESS OF A", "SET ADDRESS OF M1 TO P"] {
        nothing(&header("", statements));
    }
    // UDT073, asked for the receiver.
    for (statements, words) in [
        ("SET ADDRESS OF L TO P", "the address of L is set, and L is described with CONSTANT (bfc1742953038379): leave CONSTANT out of L"),
        ("SET ADDRESS OF L TO ADDRESS OF A", "the address of L is set"),
        ("SET ADDRESS OF L TO ADDRESS OF K", "the address of L is set"),
        ("CALL \"CBL_ALLOC_MEM\" USING ADDRESS OF L BY VALUE 4 0", "the address of L is set"),
        ("EXEC CICS GETMAIN SET(ADDRESS OF L) FLENGTH(A) END-EXEC", "the address of L is set"),
        ("EXEC CICS ADDRESS CWA(ADDRESS OF L) END-EXEC", "the address of L is set"),
        ("EXEC CICS READ FILE(\"F\") SET(ADDRESS OF L) RIDFLD(A) END-EXEC", "the address of L is set"),
        ("EXEC CICS RECEIVE SET(ADDRESS OF L) LENGTH(A) END-EXEC", "the address of L is set"),
    ] {
        let source = header("", statements);
        one(&source, words);
        assert!(told(&source)[0].contains("(UDT073 "), "{statements}");
        assert_eq!(told_with(&source, "UDT073"), NONE, "{statements}");
    }
    // A constant as a subscript is read; what another statement sets, and an item of a group type with CONSTANT, are no such receivers.
    let more = |statements: &str| header("", statements).replace("01 P POINTER.\n", "01 P POINTER.\n01 GT TYPEDEF CONSTANT.\n 05 GA PIC 9(3).\n01 TB.\n 05 TE PIC 9(3) OCCURS 3.\n").replace("01 M1 PIC 9(3).", "01 M1 PIC 9(3).\n01 M2 USAGE GT.");
    for statements in ["SET ADDRESS OF M1 TO ADDRESS OF TE(K)", "SET ADDRESS OF M2 TO ADDRESS OF K"] {
        nothing(&more(statements));
    }
    assert_eq!(told_with(&more("SET ADDRESS OF M1 TO P\nSET ADDRESS OF L TO ADDRESS OF K"), "UDT073"), NONE);
    // The item has the name of a program (HRLHLHCLANU045F012); a routine which ends an address, or gives the one of another item.
    for statements in ["SET P TO ADDRESS OF PROGRAM L", "SET ADDRESS OF M1 TO ADDRESS OF PROGRAM K", "SET ADDRESS OF PROGRAM K TO NULL", "SET ADDRESS OF PROGRAM L TO NULL", "CALL \"CBL_FREE_MEM\" USING BY VALUE ADDRESS OF L", "CALL \"CBL_ALLOC_MEM\" USING ADDRESS OF M1 BY VALUE 4 0", "CALL \"S\" USING ADDRESS OF L"] {
        nothing(&header("", statements));
    }
    // The method, and the function of the user, tell what they do with it.
    let object = format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n CLASS OB AS \"ob\".\nDATA DIVISION.\n{data}");
    for statement in ["INVOKE K AS OB \"size\" RETURNING A", "INVOKE OB \"m\" USING K"] {
        nothing(&header("", statement).replace(&format!("DATA DIVISION.\n{data}"), &object));
    }
    one(&header("", "INVOKE OB \"m\" RETURNING K").replace(&format!("DATA DIVISION.\n{data}"), &object), VALUE);
    for statements in ["EXEC CICS GETMAIN SET(P) FLENGTH(A) END-EXEC", "EXEC CICS LINK PROGRAM(\"X\") COMMAREA(K) END-EXEC"] {
        nothing(&header("", statements));
    }
    // Pro*COBOL: a target in a block of PL/SQL, and an argument whose direction only the database knows.
    let sql = |statement: &str| told_by_pro_cobol(&working("01 K CONSTANT PIC S9(4) COMP-5 VALUE 1.\n01 N PIC S9(4) COMP-5.", statement));
    for statement in ["EXEC SQL EXECUTE BEGIN :K := 1; END; END-EXEC", "EXEC SQL SELECT 1 INTO :K FROM DUAL END-EXEC"] {
        let found = sql(statement);
        assert!(found.len() == 1 && found[0].starts_with(VALUE), "{statement}: {found:?}");
    }
    for statement in ["EXEC SQL EXECUTE BEGIN :N := :K; END; END-EXEC", "EXEC SQL EXECUTE BEGIN P(:K); END; END-EXEC", "EXEC SQL SELECT 1 INTO :N FROM DUAL WHERE 1 = :K END-EXEC"] {
        assert_eq!(sql(statement), NONE, "{statement}");
    }
}

/// A missing copybook can have what is asked for: nothing is sure in its program, and no point is asked. In another separate program it
/// changes nothing (HRLHLHPDF40K, HRLHLHPDF40R, GUID-7F6B6B3B).
#[test]
fn beside_a_gap_nothing_is_sure() {
    const GAP: &str = "COPY \"missing.cpy\".\n";
    for (data, procedure) in [
        ("01 G.\n 05 A PIC X.\n 05 B PIC X.\n 05 C REDEFINES A PIC X.\n", "CONTINUE"),
        ("01 G.\n 05 A PIC X.\n78 L VALUE LENGTH OF G.\n", "CONTINUE"),
        ("01 N PIC 9 VALUE K.\n78 K VALUE 1.\n", "CONTINUE"),
        ("01 N PIC X(K).\n78 K VALUE 1.\n", "CONTINUE"),
        ("01 K CONSTANT PIC X.\n", "CONTINUE"),
        ("01 K CONSTANT PIC X VALUE \"A\".\n", "MOVE \"B\" TO K"),
        ("01 T TYPEDEF CONSTANT.\n 05 TA PIC X.\n01 U USAGE T.\n", "MOVE \"B\" TO U"),
        ("LINKAGE SECTION.\n01 A PIC X.\n01 B PIC X.\n01 C REDEFINES A PIC X.\n", "CONTINUE"),
        ("01 A PIC X.\n01 B REDEFINES A PIC X VALUE \"B\".\n", "CONTINUE"),
        ("01 G VALUE \"A\".\n 05 A PIC X VALUE \"B\".\n", "CONTINUE"),
        ("01 E EXTERNAL PIC X VALUE \"B\".\n", "CONTINUE"),
        ("77 E EXTERNAL PIC X.\n", "CONTINUE"),
    ] {
        let source = working(data, procedure);
        let sure = told(&source);
        assert!(sure.len() == 1 && !sure[0].starts_with('?'), "{sure:?}\n{data}");
        let beside = told(&working(&format!("{GAP}{data}"), procedure));
        assert!(beside.len() == 1 && beside[0].starts_with('?') && !beside[0].contains("(UDT0"), "{beside:?}\n{data}");
        let other = format!("{source}END PROGRAM M.\n{}END PROGRAM N.\n", working(GAP, "CONTINUE").replace("PROGRAM-ID. M.", "PROGRAM-ID. N."));
        assert_eq!(told(&other), sure, "{data}");
    }
    // The gap is in the program of the item, or in the contained one which changes it, or uses its own constant too early.
    for (outer, inner, data, statement, words) in [
        (GAP, "", "01 A PIC X.\n", "MOVE \"B\" TO K", "?K cannot be given a value"),
        ("", GAP, "01 A PIC X.\n", "MOVE \"B\" TO K", "?K cannot be given a value"),
        (GAP, "", "01 A PIC X(J).\n78 J VALUE 1.\n", "CONTINUE", "?J is used before it has been described"),
        ("", "", "01 A PIC X(J).\n78 J VALUE 1.\n", "CONTINUE", "J is used before it has been described"),
    ] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{outer}01 K CONSTANT GLOBAL PIC X VALUE \"A\".\nPROCEDURE DIVISION.\nSTOP RUN.\n\
             PROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{inner}{data}PROCEDURE DIVISION.\n{statement}.\nEND PROGRAM N.\nEND PROGRAM M.\n"
        );
        let found = told(&source);
        assert!(found.len() == 1 && found[0].starts_with(words), "{found:?}\n{source}");
    }
}

/// Entries between REDEFINES and its object (HRLHLHPDF40K).
#[test]
fn entries_which_define_new_character_positions_hrlhlhpdf40k() {
    for data in [
        // A type; a redefinition with redefinitions in it, a level 66, a level 78 and a level 88.
        "01 A PIC X(2).\n01 T TYPEDEF PIC X.\n01 C REDEFINES A PIC X(2).",
        "01 A.\n 05 A1 PIC X(2).\n66 A6 RENAMES A1.\n78 A7 VALUE 1.\n01 B REDEFINES A.\n 05 B1 PIC X.\n 05 B2 REDEFINES B1 PIC X.\n 88 B8 VALUE \"A\".\n01 C REDEFINES A PIC X(2).",
        // The object is the nearest one of the name, also when a text is there twice.
        "01 G1.\n 05 A PIC X.\n01 G2.\n 05 B PIC X.\n 05 A PIC X.\n 05 C REDEFINES A PIC X.",
        "01 A PIC X.\n01 C REDEFINES A PIC X.\n01 A PIC X.\n01 C REDEFINES A PIC X.",
    ] {
        nothing(&working(data, "CONTINUE"));
        nothing(&program(&format!("LOCAL-STORAGE SECTION.\n{data}"), "CONTINUE"));
    }
    for section in ["WORKING-STORAGE", "LOCAL-STORAGE"] {
        one(&program(&format!("{section} SECTION.\n01 A PIC X.\n01 B PIC X.\n01 C REDEFINES A PIC X."), "CONTINUE"), "C cannot redefine A, as B, which is between the two, has storage of its own (HRLHLHPDF40K): put C right behind A");
    }
    one(&working("01 A PIC X.\n01 PIC X.\n01 C REDEFINES A PIC X.", "CONTINUE"), "as FILLER, which is between the two");
    let linkage = program("LINKAGE SECTION.\n01 A PIC X.\n01 B PIC X.\n01 C REDEFINES A PIC X.", "CONTINUE");
    one(&linkage, "not supported: C redefines A, and the record B of the LINKAGE SECTION is between the two (HRLHLHPDF40K): put C right behind A (UDT074 ");
    assert_eq!(told_with(&linkage, "UDT074"), NONE);
    // Below level 01 the rule is sure in LINKAGE as well.
    one(&program("LINKAGE SECTION.\n01 G.\n 05 A PIC X.\n 05 B PIC X.\n 05 C REDEFINES A PIC X.", "CONTINUE"), "C cannot redefine A, as B, which is between the two, has storage of its own");
    // A level 66 in the group, the records of one file, those behind a CD, and one of another section between.
    nothing(&working("01 G.\n 05 A PIC X.\n66 R RENAMES A.\n 05 C REDEFINES A PIC X.", "CONTINUE"));
    nothing("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN TO \"f\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R1 PIC X.\n01 R2 PIC X.\n01 R3 REDEFINES R1 PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n");
    nothing(&program("COMMUNICATION SECTION.\nCD CI FOR INPUT.\n01 A PIC X(87).\n01 B PIC X(87).\n01 C REDEFINES A PIC X(87).", "CONTINUE"));
    nothing(&program("WORKING-STORAGE SECTION.\n01 A PIC X.\nLINKAGE SECTION.\n01 L PIC X.\nTHREAD-LOCAL-STORAGE SECTION.\n01 C REDEFINES A PIC X.", "CONTINUE"));
    // The data of a class have clauses of their own.
    nothing("CLASS-ID. C1.\nOBJECT SECTION.\nCLASS-CONTROL.\n C1 IS CLASS \"c1\".\nOBJECT-STORAGE SECTION.\n01 A PIC X.\n01 B PIC X.\n01 D REDEFINES A PIC X.\nEND CLASS C1.\n");
    // Pro*COBOL: what it makes of VARYING is in the item.
    assert_eq!(told_by_pro_cobol(&working("01 V PIC X(10) VARYING.\n01 W REDEFINES V PIC X(12).", "CONTINUE")), NONE);
}

/// "The appearance of another data item with the same or lower level number" completes a group (HRLHLHPDF40R).
#[test]
fn groups_which_a_level_78_measures_hrlhlhpdf40r() {
    const G: &str = "WORKING-STORAGE SECTION.\n01 G.\n 05 A PIC X(2).\n 05 H.\n  10 B PIC X.\n";
    for (behind, name) in [("77 N PIC X.\n", "G"), ("01 N PIC X.\n", "G"), (" 05 N PIC X.\n", "H"), ("LINKAGE SECTION.\n01 N PIC X.\n", "G"), ("", "A"), ("", "A OF G"), ("", "B")] {
        for word in ["LENGTH OF", "LENGTH", "SIZE OF"] {
            nothing(&program(&format!("{G}{behind}78 L VALUE {word} {name}."), "CONTINUE"));
        }
    }
    for (behind, name) in [("", "G"), ("", "H"), ("", "H OF G"), ("66 R RENAMES A.\n", "G"), ("78 K VALUE 1.\n", "G"), (" 88 C VALUE \"A\".\n", "G"), (" 05 N PIC X.\n", "G")] {
        one(&program(&format!("{G}{behind}78 L VALUE LENGTH OF {name}."), "CONTINUE"), &format!("L has LENGTH OF {name}, a group which is not complete there (HRLHLHPDF40R)"));
    }
    nothing(&program(&format!("{G}78 L VALUE START OF G."), "CONTINUE"));
    let behind = G.replace("SECTION.\n", "SECTION.\n78 L VALUE START OF A.\n");
    one(&program(&behind, "CONTINUE"), "L has START OF A, which is described only after it (HRLHLHPDF40R): put the level 78 behind A");
    // The record of another file completes that of the first.
    let files = |last: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN TO \"f\".\n SELECT E ASSIGN TO \"e\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 Q PIC X.\nFD E.\n01 R.\n 05 RA PIC X.\nWORKING-STORAGE SECTION.\n78 L VALUE LENGTH OF {last}.\nPROCEDURE DIVISION.\nSTOP RUN.\n");
    nothing(&files("Q"));
    one(&files("R"), "L has LENGTH OF R, a group which is not complete there");
    // A name which looks like the word, and a literal which looks like a name.
    nothing(&working("78 LENGTH-X VALUE 2.\n78 J VALUE LENGTH-X + 1.\n78 I VALUE LENGTH OF \"G\".\n01 G.\n 05 A PIC X.", "CONTINUE"));
}

/// A constant cannot be used before its definition, nor referred to forward (HRLHLHCLANU014F005).
#[test]
fn names_before_their_entries_hrlhlhclanu014f005() {
    const TOLD: &str = "K is used before it has been described (HRLHLHCLANU014F005): ";
    for data in [
        "01 V PIC 9.\n 88 C VALUE 1 THRU K.",
        "01 V PIC 9.\n 88 C VALUE 1 WHEN SET TO FALSE K.",
        "01 V PIC 9 VALUE K.",
        "01 V PIC X(K).",
        "01 V PIC 9(2)V9(K).",
        "01 V.\n 05 E PIC X OCCURS K.",
        "01 N PIC 9.\n01 V.\n 05 E PIC X OCCURS 1 TO K DEPENDING ON N.",
        "78 J VALUE K + 1.",
        "78 J VALUE 1 + (K * 2).",
    ] {
        let entry = "78 K VALUE 3.";
        one(&working(&format!("{data}\n{entry}"), "CONTINUE"), &format!("{TOLD}put its level 78 entry before this one, or write its value here"));
        nothing(&working(&format!("{entry}\n{data}"), "CONTINUE"));
    }
    // A comma is a separator (HRLHLHCLANU904), also behind the picture and before a clause.
    one(&working("01 N PIC X(K), VALUE \"abc\".\n78 K VALUE 3.", "CONTINUE"), &format!("{TOLD}put its"));
    one(&working("01 S PIC X(8), VALUE \"S\", CONSTANT.", "MOVE \"T\" TO S"), "S cannot be given a value, as it is described with CONSTANT");
    one(&working("78 K VALUE K + 1.", "CONTINUE"), &format!("{TOLD}write a value which does not need K"));
    // Described twice, once before; a name in a literal; a picture whose symbol is the name.
    nothing(&working("78 K VALUE 1.\n01 V PIC X(K).\n78 J VALUE K + 1.", "CONTINUE"));
    nothing(&working("01 V PIC X(3) VALUE \"K\".\n78 J VALUE \"A K B\".\n78 K VALUE 1.", "DISPLAY K"));
    nothing(&working("01 V PIC B(3)9.\n78 B VALUE 1.", "DISPLAY B"));
    // Of the directive, and of the program around.
    nothing(&format!("$SET CONSTANT K(4)\n{}", working("01 V PIC X(K).\n01 N PIC 9 VALUE K.", "CONTINUE")));
    nothing(&format!("$SET CONSTANT K(4)\n{}", working("01 V PIC X(K).\n78 K VALUE 5.", "CONTINUE")));
    let contained = |inner: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n78 K GLOBAL VALUE 2.\nPROCEDURE DIVISION.\nSTOP RUN.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{inner}\nPROCEDURE DIVISION.\nEXIT PROGRAM.\nEND PROGRAM N.\nEND PROGRAM M.\n");
    nothing(&contained("01 V PIC X(K).\n01 N PIC 9 VALUE K."));
    nothing(&contained("78 J VALUE K + 1.\n01 V PIC X(J)."));
    // One of the program around which is not GLOBAL is none for this program.
    one(&contained("01 V PIC X(K).\n78 K VALUE 5.").replace("78 K GLOBAL", "78 K"), &format!("{TOLD}put its"));
    // A constant in ASSIGN has its own refusal (HRLHLHPDF209).
    nothing("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN TO K.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n78 K VALUE \"f\".\nPROCEDURE DIVISION.\nSTOP RUN.\n");
    // Its own entry behind the use, and one of the program around: a point of the registry, the same at each place.
    for data in ["01 V PIC X(K).", "01 V PIC 9 VALUE K.", "01 V.\n 05 E PIC X OCCURS K.", "01 V PIC 9.\n 88 C VALUE K.", "78 J VALUE K + 1."] {
        let source = contained(&format!("{data}\n78 K VALUE 5."));
        one(&source, "not supported: K is used before its level 78 entry, and a program around has a constant K too (HRLHLHCLANU014F005, HRLHLHCLANU909): put its level 78 entry before this one, or write its value here, or give the later one another name (UDT077 ");
        assert_eq!(told_with(&source, "UDT077"), NONE, "{data}");
        nothing(&contained(&format!("78 K VALUE 5.\n{data}")));
        nothing(&contained(&format!("{data}\n78 K9 VALUE 5.")));
    }
}

/// What to do is by the place of the name (HRLHLHCLANU014F005).
#[test]
fn the_words_for_a_constant_before_its_entry() {
    let source = |reserve: &str, contains: &str, item: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN TO \"f\" RESERVE {reserve} AREAS.\nDATA DIVISION.\nFILE SECTION.\nFD F RECORD CONTAINS {contains} CHARACTERS.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 V PIC 9 VALUE {item}.\n78 K VALUE 3.\nPROCEDURE DIVISION.\nSTOP RUN.\n");
    one(&source("K", "3", "3"), "write its value here, as no level 78 entry can stand before the ENVIRONMENT DIVISION");
    one(&source("3", "K", "3"), "write its value here, or put its level 78 entry in a WORKING-STORAGE SECTION before the FILE SECTION");
    one(&source("3", "3", "K"), "put its level 78 entry before this one, or write its value here");
    one(&working("78 K VALUE K.", "CONTINUE"), "write a value which does not need K");
}

/// VALUE at or below an entry with REDEFINES (HRLHLHPDF40K, HRLHLHPDF40R): each form of the clause and place of the entry, and what to do.
#[test]
fn a_value_in_a_redefinition_hrlhlhpdf40k_hrlhlhpdf40r() {
    const B: &str = "B cannot have VALUE, as it redefines A (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out";
    const A: &str = "01 A PIC X(4).\n";
    const TO_A: &str = ", and give it to A";
    const MOVE: &str = ", and give the value with a statement, such as MOVE";
    for (entry, what) in [
        ("01 B REDEFINES A PIC X(4) VALUE \"ABCD\".", TO_A),
        ("01 B REDEFINES A PIC X(4) VALUE IS SPACES.", TO_A),
        ("01 B REDEFINES A PIC X(4) VALUE ALL \"*\".", TO_A),
        ("01 B REDEFINES A VALUE \"ABCD\".", TO_A),
        ("01 B PIC X(4) REDEFINES A VALUE \"ABCD\".", TO_A),
        ("01 B REDEFINES A PIC X(4) VALUES ARE \"ABCD\".", TO_A),
        ("01 B REDEFINES A VALUE \"ABCD\".\n 05 PIC XX.\n 05 PIC XX.", TO_A),
        // Other bytes, or another kind of item.
        ("01 B REDEFINES A PIC X(3) VALUE \"ABC\".", MOVE),
        ("01 B REDEFINES A PIC X(5) VALUE \"ABCDE\".", MOVE),
        ("01 B REDEFINES A COMP-1 VALUE ZERO.", MOVE),
        ("01 B REDEFINES A PIC 9(8) COMP VALUE ZERO.", MOVE),
        ("01 B REDEFINES A PIC S9(7) COMP-3 VALUE 1.", MOVE),
        ("78 K VALUE 5.\n01 B REDEFINES A PIC 9 VALUE K.", MOVE),
        ("01 B REDEFINES A PIC 9(4) VALUE 1.\n 88 ONE VALUE 1.", MOVE),
        ("01 B REDEFINES A PIC X OCCURS 4 VALUE \"*\".", MOVE),
    ] {
        assert_eq!(told(&working(&format!("{A}{entry}"), "CONTINUE")), [format!("{B}{what}")], "{entry}");
    }
    one(&working("01 A PIC X(4).\n01 REDEFINES A.\n 05 PIC XX VALUE \"BB\".", "CONTINUE"), "leave VALUE out, give the item a name, and the value with a statement, such as MOVE");
    one(&working("77 A PIC X.\n77 B REDEFINES A PIC X VALUE \"B\".", "CONTINUE"), B);
    one(&program("THREAD-LOCAL-STORAGE SECTION.\n01 A PIC X.\n01 B REDEFINES A PIC X VALUE \"B\".", "CONTINUE"), B);
    // A string which Pro*COBOL makes a group of: told once, at its entry.
    let varying = told_by_pro_cobol(&working("01 A PIC X(9).\n01 B REDEFINES A.\n 05 V PIC X(5) VARYING VALUE \"V\".", "CONTINUE"));
    assert!(varying.len() == 1 && varying[0].starts_with("V cannot have VALUE, as B, which it is in, redefines A ("), "{varying:?}");
    // What to do, by the item which has the storage first.
    for (first, what) in [
        ("01 A.\n 05 A1 PIC XX.\n 05 A2 PIC XX.", TO_A),
        ("01 A.\n 05 A1 PIC XX VALUE \"A1\".\n 05 A2 PIC XX VALUE \"A2\".", ", as the storage has the first value of A"),
        ("01 A VALUE \"A\".\n 05 A1 PIC X(4).", ", as the storage has the first value of A"),
        ("01 A.\n 05 A1 PIC XX.\n 05 A2 PIC XX VALUE \"A2\".", MOVE),
        ("01 A.\n 05 A1 PIC XX.\n 05 A2 PIC 9(4) COMP.", MOVE),
        ("01 A.\n 05 A1 PIC X(4) JUSTIFIED.", ", and give it to A1"),
        ("01 A.\n 05 A1 OCCURS 2.\n  10 A2 PIC X VALUE \"*\".\n  10 A3 PIC X.", MOVE),
        ("01 A PIC 9(4).", MOVE),
        ("01 T TYPEDEF PIC X(4).\n01 A USAGE T.", MOVE),
    ] {
        let source = working(&format!("{first}\n01 B REDEFINES A PIC X(4) VALUE \"ABCD\"."), "CONTINUE");
        assert_eq!(told(&source), [format!("{B}{what}")], "{first}");
    }
    // Items of one description, and those which only look so.
    for (first, second, what) in [
        ("PIC 9(4) COMP", "PIC 9(4) COMP VALUE 1", TO_A),
        ("PIC 9999", "PIC 9(4) VALUE 1", TO_A),
        ("COMP-1", "COMP-1 VALUE ZERO", TO_A),
        ("POINTER", "POINTER VALUE NULL", TO_A),
        ("PIC X(8)", "POINTER VALUE NULL", ", and give the value with a statement, such as SET"),
        ("PIC 9(4) COMP", "PIC S9(4) COMP VALUE 1", MOVE),
        ("PIC 99V99", "PIC 9(4) VALUE 1", MOVE),
        ("PIC 9(4) COMP", "PIC 9(4) COMP-5 VALUE 1", MOVE),
        ("PIC S9(3) SIGN LEADING SEPARATE", "PIC S9(3) SIGN TRAILING SEPARATE VALUE 1", MOVE),
    ] {
        assert_eq!(told(&working(&format!("01 A {first}.\n01 B REDEFINES A {second}."), "CONTINUE")), [format!("{B}{what}")], "{first} {second}");
    }
    // Within a table: one item for each occurrence.
    one(&working("01 T.\n 05 E OCCURS 3.\n  10 A PIC XX.\n  10 B REDEFINES A PIC XX VALUE \"BB\".", "CONTINUE"), "leave VALUE out, and give it to A");
    // Each VALUE once, by the nearest redefinition around it.
    let two = working("01 A PIC X(4).\n01 B REDEFINES A.\n 05 C PIC XX VALUE \"CC\".\n 05 D REDEFINES C PIC XX VALUE \"DD\".", "CONTINUE");
    assert_eq!(
        told(&two),
        [
            "C cannot have VALUE, as B, which it is in, redefines A (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out, and give the value with a statement, such as MOVE",
            "D cannot have VALUE, as it redefines C (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out, and give the value with a statement, such as MOVE",
        ]
    );
    // What the types refuse is not told twice: VALUE in a type, and beside one.
    for (data, id) in [
        ("01 T TYPEDEF.\n 05 A PIC X.\n 05 B REDEFINES A PIC X VALUE \"B\".\n01 I USAGE T.", ids::TYPES_VALUE_IN_TYPE),
        ("01 T TYPEDEF PIC X.\n01 A PIC X.\n01 B REDEFINES A USAGE T VALUE \"B\".", ids::TYPES_REFUSED),
    ] {
        let model = model_by("MF", Dialect::MicroFocus, &working(data, "CONTINUE"), |_, _| {});
        let sure: Vec<_> = model.programs[0].issues.iter().filter(|i| i.certainty == Certainty::Sure).map(|i| i.id).collect();
        assert_eq!(sure, [id], "{data}");
    }
    nothing(&of_xd("01 R.\n 05 A PIC X.\n 05 B REDEFINES A PIC X VALUE 'a'."));
    // The record behind a CD lies on its area without the clause.
    nothing(&program("COMMUNICATION SECTION.\nCD CI FOR INPUT.\n01 A PIC X(87) VALUE \"A\".", "CONTINUE"));
    // No VALUE of a redefinition: condition-names, constants, and entries behind it.
    for data in [
        "01 A PIC X.\n01 B REDEFINES A PIC 9.\n 88 ONE VALUE 1.\n 88 MORE VALUES 2 THRU 5 7.",
        "01 A PIC X.\n01 B REDEFINES A.\n 05 C PIC 9.\n 78 K VALUE 1.\n01 D PIC X VALUE \"D\".",
        "01 G.\n 05 A.\n  10 A1 PIC X VALUE \"1\".\n 05 B REDEFINES A PIC X.\n 05 C PIC X VALUE \"C\".",
        "01 A VALUE \"AB\".\n 05 A1 PIC X.\n 05 A2 PIC X.\n01 B REDEFINES A PIC XX.\n77 C PIC X VALUE \"C\".",
    ] {
        nothing(&working(data, "CONTINUE"));
    }
    nothing(&program("WORKING-STORAGE SECTION.\n01 A PIC X.\n01 B REDEFINES A PIC X.\nLOCAL-STORAGE SECTION.\n01 C PIC X VALUE \"C\".", "CONTINUE"));
}

/// VALUE in a group with VALUE (HRLHLHPDF40R): "cannot be specified at subordinate levels within this group".
#[test]
fn a_value_in_a_group_with_value_hrlhlhpdf40r() {
    let what = |group: &str| format!("which it is in, has one (HRLHLHPDF40R): leave VALUE out, or leave it out of {group} and give the other items in {group} a VALUE of their own");
    for (data, group) in [
        ("01 G VALUE \"AB\".\n 05 A PIC XX VALUE \"CD\".", "G"),
        ("01 G VALUE SPACES.\n 05 A PIC 9 COMP VALUE 0.", "G"),
        ("01 G VALUE \"AB\".\n 05 H.\n  10 A PIC XX VALUE \"CD\".", "G"),
        ("01 R.\n 05 G OCCURS 3 VALUE \"AB\".\n  10 A PIC XX VALUE \"CD\".", "G"),
        ("01 G VALUE \"ABAB\".\n 05 A PIC XX OCCURS 2 VALUE \"CD\" FROM (2).", "G"),
        ("01 G GROUP-USAGE NATIONAL VALUE N\"AB\".\n 05 A PIC N(2) VALUE N\"CD\".", "G"),
    ] {
        one(&working(data, "CONTINUE"), &format!("A cannot have VALUE, as {group}, {}", what(group)));
    }
    one(&program("LINKAGE SECTION.\n01 G VALUE \"AB\".\n 05 A PIC XX VALUE \"CD\".", "CONTINUE"), "A cannot have VALUE, as G, which it is in, has one (");
    one(&program("LOCAL-STORAGE SECTION.\n01 G VALUE \"AB\".\n 05 A PIC XX VALUE \"CD\".", "CONTINUE"), "A cannot have VALUE, as G, which it is in, has one (");
    one(&working("01 T TYPEDEF PIC XX VALUE \"CD\".\n01 G VALUE \"AB\".\n 05 A USAGE T.", "CONTINUE"), "A cannot have VALUE, as G, which it is in, has one (HRLHLHPDF40R): leave VALUE out of its type, or leave it out of G");
    // The nearest group is named, and each VALUE is told once: also where it is in a redefinition too.
    let nested = working("01 G VALUE \"AB\".\n 05 H VALUE \"CD\".\n  10 A PIC XX VALUE \"EF\".", "CONTINUE");
    assert_eq!(told(&nested), [format!("H cannot have VALUE, as G, {}", what("G")), format!("A cannot have VALUE, as H, {}", what("H").replace("out of H", "out of H and G").replace("items in H", "items in G"))]);
    let redefined = working("01 X PIC XX.\n01 G REDEFINES X VALUE \"AB\".\n 05 A PIC XX VALUE \"CD\".", "CONTINUE");
    let found = told(&redefined);
    assert!(found.len() == 2 && found.iter().all(|t| t.contains("redefines X (HRLHLHPDF40K")), "{found:?}");
    // The first item of a redefinition in such a group can have no VALUE: the storage has that of the group.
    one(&working("01 G VALUE \"AB\".\n 05 A PIC XX.\n 05 B REDEFINES A PIC XX VALUE \"CD\".", "CONTINUE"), "leave VALUE out, as the storage has the first value of G");
    // Condition-names, a constant, items beside and behind the group, and a string of Pro*COBOL, whose parts are in it.
    for data in [
        "01 G VALUE \"AB\".\n 88 G1 VALUE \"AB\".\n 05 A PIC XX.\n  88 A1 VALUE \"AB\".\n 78 K VALUE 1.",
        "01 R.\n 05 G VALUE \"AB\".\n  10 A PIC XX.\n 05 B PIC X VALUE \"B\".\n01 C PIC X VALUE \"C\".",
        "01 R.\n 05 B PIC X VALUE \"B\".\n 05 G VALUE \"AB\".\n  10 A PIC XX.\n77 C PIC X VALUE \"C\".",
    ] {
        nothing(&working(data, "CONTINUE"));
    }
    assert_eq!(told_by_pro_cobol(&working("01 V PIC X(5) VARYING VALUE \"V\".", "CONTINUE")), NONE);
}

/// VALUE in an EXTERNAL record (HRLHLHPDF409), and in the records of an EXTERNAL file, which are subordinate to its FD (HRLHLHPDF40D).
#[test]
fn a_value_in_an_external_record_hrlhlhpdf409() {
    const WHAT: &str = "is EXTERNAL (HRLHLHPDF409): leave VALUE out, and give the value with a statement, such as MOVE";
    for (data, name, whose) in [
        ("01 E EXTERNAL PIC X VALUE \"A\".", "E", "it"),
        ("01 E PIC X VALUE \"A\" IS EXTERNAL AS \"name\".", "E", "it"),
        ("01 E EXTERNAL VALUE \"A\".\n 05 A PIC X.", "E", "it"),
        ("01 E EXTERNAL.\n 05 A PIC X VALUE \"A\".", "A", "E, which it is in,"),
        ("01 E EXTERNAL.\n 05 G.\n  10 A PIC X OCCURS 3 VALUE \"A\".", "A", "E, which it is in,"),
    ] {
        one(&working(data, "CONTINUE"), &format!("{name} cannot have VALUE, as {whose} {WHAT}"));
    }
    one(&working("01 T TYPEDEF PIC X VALUE \"A\".\n01 E EXTERNAL USAGE T.", "CONTINUE"), "E cannot have VALUE, as it is EXTERNAL (HRLHLHPDF409): leave VALUE out of its type");
    // With a VALUE around it too, the record is named, and each is told once.
    let both = told(&working("01 E EXTERNAL VALUE \"A\".\n 05 A PIC X VALUE \"A\".", "CONTINUE"));
    assert!(both.len() == 2 && both.iter().all(|t| t.contains("EXTERNAL (HRLHLHPDF409)")), "{both:?}");
    let file = |external: &str, records: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN \"f\".\n SELECT G ASSIGN \"g\".\nDATA DIVISION.\nFILE SECTION.\nFD F{external}.\n{records}\nFD G.\n01 S PIC X VALUE \"S\".\nWORKING-STORAGE SECTION.\n01 W PIC X VALUE \"W\".\nPROCEDURE DIVISION.\nSTOP RUN.\n")
    };
    const RECORDS: &str = "01 R1 PIC X.\n01 R2.\n 05 A PIC X VALUE \"A\".";
    one(&file(" IS EXTERNAL", RECORDS), "A cannot have VALUE, as its file F is EXTERNAL (HRLHLHPDF409, HRLHLHPDF40D): leave VALUE out, and give the value with a statement");
    nothing(&file("", RECORDS));
    nothing(&file(" IS EXTERNAL", "01 R1 PIC X.\n 88 Y VALUE \"Y\"."));
    // The redefinition of an EXTERNAL record can have none, and neither can the record.
    one(&working("01 E EXTERNAL PIC X.\n01 B REDEFINES E PIC 9 VALUE 1.", "CONTINUE"), "redefines E (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out, and give the value with a statement");
    // Condition-names (HRLHLHPDF409), items behind the record, and another program with the record.
    one(&working("01 P EXTERNAL POINTER VALUE NULL.", "CONTINUE"), "leave VALUE out, and give the value with a statement, such as SET");
    nothing(&working("01 E EXTERNAL.\n 88 E1 VALUE \"A\".\n 05 A PIC X.\n  88 A1 VALUE \"A\".\n01 B PIC X VALUE \"B\".\n77 C PIC X VALUE \"C\".", "CONTINUE"));
}

/// Where EXTERNAL cannot be (HRLHLHPDF402, HRLHLHPDF409, HRLHLHPDF306), and what to do.
#[test]
fn an_external_clause_out_of_its_place_hrlhlhpdf402() {
    for (data, message) in [
        ("01 G.\n 05 E EXTERNAL PIC X.", "E cannot be EXTERNAL, as it is of level 05 and not 01 (HRLHLHPDF402): describe it at level 01, or leave EXTERNAL out"),
        ("77 E PIC X EXTERNAL.", "E cannot be EXTERNAL, as it is of level 77 and not 01 (HRLHLHPDF402): describe it at level 01, or leave EXTERNAL out"),
        ("01 E EXTERNAL.\n 05 A PIC X EXTERNAL.", "A cannot be EXTERNAL, as it is of level 05 and not 01 (HRLHLHPDF402): describe it at level 01, or leave EXTERNAL out"),
        ("01 EXTERNAL PIC X.", "FILLER cannot be EXTERNAL, as it has no name (HRLHLHPDF402): describe it with a name, or leave EXTERNAL out"),
        ("01 FILLER EXTERNAL AS \"name\" PIC X.", "FILLER cannot be EXTERNAL, as it has no name (HRLHLHPDF402): describe it with a name, or leave EXTERNAL out"),
        ("01 A PIC X.\n01 E REDEFINES A EXTERNAL PIC X.", "E cannot be EXTERNAL, as it redefines A (HRLHLHPDF402): leave EXTERNAL out, and give it to A if the storage has to be external"),
        ("01 A PIC X EXTERNAL.\n01 E REDEFINES A EXTERNAL PIC X.", "E cannot be EXTERNAL, as it redefines A (HRLHLHPDF402): leave EXTERNAL out, as A has it for the same storage"),
        ("01 E EXTERNAL THREAD-LOCAL PIC X.", "E cannot be EXTERNAL, as it has THREAD-LOCAL (HRLHLHPDF402): leave out one of the two clauses"),
        // Two faults: what to do has both, or the one is told which nothing else corrects.
        ("01 G.\n 05 EXTERNAL PIC X.", "FILLER cannot be EXTERNAL, as it is of level 05 and not 01 (HRLHLHPDF402): describe it at level 01 with a name, or leave EXTERNAL out"),
        ("77 E EXTERNAL THREAD-LOCAL PIC X.", "E cannot be EXTERNAL, as it is of level 77 and not 01 (HRLHLHPDF402): describe it at level 01 without THREAD-LOCAL, or leave EXTERNAL out"),
        ("LINKAGE SECTION.\n77 E EXTERNAL PIC X.", "E cannot be EXTERNAL, as it is not in the WORKING-STORAGE SECTION (HRLHLHPDF402, HRLHLHPDF409): describe it there at level 01, or leave EXTERNAL out"),
        ("LINKAGE SECTION.\n01 A PIC X.\n01 E REDEFINES A EXTERNAL PIC X.", "E cannot be EXTERNAL, as it redefines A (HRLHLHPDF402): leave EXTERNAL out"),
        ("01 A PIC X.\n01 REDEFINES A EXTERNAL PIC X.", "FILLER cannot be EXTERNAL, as it redefines A (HRLHLHPDF402): leave EXTERNAL out, and give it to A if the storage has to be external"),
        ("01 G.\n 05 A PIC X.\n 05 E REDEFINES A EXTERNAL PIC X.", "E cannot be EXTERNAL, as it redefines A (HRLHLHPDF402): leave EXTERNAL out"),
        ("01 A PIC X VALUE \"A\".\n01 E REDEFINES A EXTERNAL PIC X.", "E cannot be EXTERNAL, as it redefines A (HRLHLHPDF402): leave EXTERNAL out"),
        ("01 A PIC X.\n01 B REDEFINES A PIC X.\n01 E REDEFINES B EXTERNAL PIC X.", "E cannot be EXTERNAL, as it redefines B (HRLHLHPDF402): leave EXTERNAL out, and give it to A if the storage has to be external"),
        ("LOCAL-STORAGE SECTION.\n01 E EXTERNAL PIC X.", "E cannot be EXTERNAL, as it is in the LOCAL-STORAGE SECTION (HRLHLHPDF306, HRLHLHPDF402): describe it in the WORKING-STORAGE SECTION, or leave EXTERNAL out"),
        ("LINKAGE SECTION.\n01 E EXTERNAL PIC X.", "E cannot be EXTERNAL, as it is not in the WORKING-STORAGE SECTION (HRLHLHPDF402, HRLHLHPDF409): describe it there, or leave EXTERNAL out"),
    ] {
        assert_eq!(told(&working(data, "CONTINUE")), [message], "{data}");
    }
    let file = |kind: &str, records: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n SELECT F ASSIGN \"f\".\nDATA DIVISION.\nFILE SECTION.\n{kind} F.\n{records}\nPROCEDURE DIVISION.\nSTOP RUN.\n")
    };
    one(&file("FD", "01 R EXTERNAL PIC X."), "R cannot be EXTERNAL, as it is a record of the file F (HRLHLHPDF402, HRLHLHPDF409): give EXTERNAL to the FD, or leave it out");
    one(&file("FD", "01 R.\n 05 A EXTERNAL PIC X."), "A cannot be EXTERNAL, as it is in a record of the file F (HRLHLHPDF402, HRLHLHPDF409): give EXTERNAL to the FD, or leave it out");
    one(&file("FD", "01 R EXTERNAL PIC X.\n01 S PIC X VALUE \"S\"."), "R cannot be EXTERNAL, as it is a record of the file F (HRLHLHPDF402, HRLHLHPDF409): leave EXTERNAL out");
    one(&file("SD", "01 R EXTERNAL PIC X."), "R cannot be EXTERNAL, as it is a record of the file F (HRLHLHPDF402, HRLHLHPDF409): leave EXTERNAL out");
    // Told where the item is built, and not again.
    nothing(&working("01 T TYPEDEF EXTERNAL PIC X.", "CONTINUE"));
    nothing(&of_xd("01 R.\n 05 A PIC X EXTERNAL."));
    nothing(&program("THREAD-LOCAL-STORAGE SECTION.\n01 E EXTERNAL PIC X.", "CONTINUE"));
    // At level 01 of Working-Storage, with each form of the clause, with a type, OCCURS below it, a redefinition of it, and in a contained program.
    for data in [
        "01 E EXTERNAL PIC X.",
        "01 E PIC X IS EXTERNAL BY \"name\".",
        "01 E EXTERNAL.\n 05 A PIC X OCCURS 3.\n 05 FILLER PIC X.\n01 F REDEFINES E PIC X.",
        "01 T TYPEDEF PIC X.\n01 E EXTERNAL USAGE T.",
        "01 E EXTERNAL GLOBAL PIC X.\n01 V THREAD-LOCAL PIC X.",
    ] {
        nothing(&working(data, "CONTINUE"));
        let inner = working(data, "CONTINUE").replace("PROGRAM-ID. M.", "PROGRAM-ID. N.");
        nothing(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nSTOP RUN.\n{inner}END PROGRAM N.\nEND PROGRAM M.\n"));
    }
    nothing(&file("FD", "01 R PIC X.").replace("FD F.", "FD F EXTERNAL."));
}

/// The copybooks which Cobaltite has, with their VALUEs, and SQLWARNA, which redefines, in the SQLCA of OpenESQL.
#[test]
fn records_of_the_precompilers_have_their_values() {
    for (name, text) in [
        ("DFHAID", include_str!("../../cobaltite-copybooks/builtin/cics/DFHAID.cpy")),
        ("SQLCA", include_str!("../../cobaltite-copybooks/builtin/openesql/SQLCA.cpy")),
        ("SQLCA of Oracle", include_str!("../../cobaltite-copybooks/builtin/oracle/SQLCA.cpy")),
        ("ORACA", include_str!("../../cobaltite-copybooks/builtin/oracle/ORACA.cpy")),
    ] {
        // The lines of the copybook without the area of the sequence number and with comments in free format.
        let lines: Vec<String> = text.lines().filter(|l| !matches!(l.as_bytes().get(6), Some(b'*' | b'/'))).map(|l| l.get(6..).unwrap_or("").to_string()).collect();
        let model = model_by("MF", Dialect::MicroFocus, &working(&lines.join("\n"), "CONTINUE"), |_, _| {});
        assert!(model.programs[0].items.len() > 3, "{name}");
        assert_eq!(model.programs[0].items.iter().any(|i| i.redefines.is_some()), name == "SQLCA", "{name}");
        assert_eq!(issues(&model), NONE, "{name}");
    }
}

/// The rules are of Micro Focus alone.
#[test]
fn other_dialects_are_as_before() {
    let redefines = working("01 G.\n 05 A PIC XX.\n 05 C PIC X.\n 05 B REDEFINES A PIC XX.\n01 X PIC X.\n01 Y PIC X.\n01 Z REDEFINES X PIC X.", "CONTINUE");
    let level_78 = working("01 G.\n 05 A PIC XX.\n78 L VALUE LENGTH OF G.\n01 N PIC 9 VALUE K.\n78 K VALUE 1.", "CONTINUE");
    let value = working("01 A PIC XX.\n01 B REDEFINES A PIC XX VALUE \"BB\".\n01 G VALUE \"CC\".\n 05 D PIC XX VALUE \"DD\".\n01 E EXTERNAL PIC X VALUE \"E\".\n77 F EXTERNAL PIC X.", "CONTINUE");
    for (name, dialect) in [("IBM", Dialect::Ibm), ("GC", Dialect::GnuCobol), ("ISO:1985", Dialect::Iso1985), ("RM", Dialect::Rm), ("FUJITSU", Dialect::Fujitsu)] {
        for source in [&redefines, &value] {
            assert_eq!(issues(&model_by(name, dialect, source, |_, _| {})), NONE, "{name}");
        }
    }
    assert_eq!(issues(&model_by("GC", Dialect::GnuCobol, &level_78, |_, _| {})), NONE);
    nothing(&format!("$SET DIALECT\"ACU\"\n{redefines}"));
    nothing(&format!("$SET DIALECT\"ACU\"\n{value}"));
}
