//! Object-oriented COBOL of IBM: classes written in COBOL, methods, INVOKE and object references.
//! What is expected is what the Enterprise COBOL Language Reference and Programming Guide tell.
//! Each class is a source of its own, as IBM has it, and the program which uses them comes first.

use cobaltite_interp::{run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Rules};

fn lowered(sources: &[&str], dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, String> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let mut all = Vec::new();
    for source in sources {
        let results = PARSER.with(|p| p.parse_string(source));
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let rules = Rules::of(dialect);
        let options = cobaltite_semantics::Options { rules: rules.clone(), ..cobaltite_semantics::Options::of(dialect) };
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
        let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true });
        all.push(lowered.map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"))?);
    }
    Ok(cobaltite_ir::join(all))
}

/// What it displays, and then what is wrong, if anything.
#[track_caller]
fn outcome(sources: &[&str]) -> String {
    let mut out = Vec::new();
    let programs = lowered(sources, Dialect::Ibm).unwrap_or_else(|e| panic!("{e}\n{}", sources.join("\n")));
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let result = run_in(&programs, world);
    let mut text = String::from_utf8(out).unwrap();
    match result {
        Err(Failure::Program { text: wrong, .. }) => text += &wrong,
        Err(other) => panic!("{other}"),
        Ok(_) => {}
    }
    text
}

#[track_caller]
fn check(sources: &[&str], expected: &str) {
    assert_eq!(outcome(sources), expected, "{}", sources.join("\n"));
}

#[track_caller]
fn refused(sources: &[&str], dialect: Dialect, expected: &str) {
    let wrong = lowered(sources, dialect).err().unwrap_or_else(|| panic!("{dialect:?} accepts it: {}", sources.join("\n")));
    assert!(wrong.contains(expected), "{dialect:?}: {wrong}\n{}", sources.join("\n"));
}

/// A program which uses the classes, with these items in its WORKING-STORAGE.
fn client(classes: &str, data: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"Client\" RECURSIVE.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
         REPOSITORY.\n{classes}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n\
         END PROGRAM \"Client\".\n"
    )
}

/// A class with its factory and object definitions.
fn class(head: &str, repository: &str, factory: &str, object: &str) -> String {
    let mut out = format!(
        "IDENTIFICATION DIVISION.\nCLASS-ID. {head}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n{repository}.\n"
    );
    if !factory.is_empty() {
        out += &format!("IDENTIFICATION DIVISION.\nFACTORY.\n{factory}\nEND FACTORY.\n");
    }
    if !object.is_empty() {
        out += &format!("IDENTIFICATION DIVISION.\nOBJECT.\n{object}\nEND OBJECT.\n");
    }
    let name = head.split_whitespace().next().unwrap();
    out + &format!("END CLASS {name}.\n")
}

fn method(name: &str, data: &str, header: &str, statements: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nMETHOD-ID. \"{name}\".\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{header}.\n{statements}\nEND METHOD \"{name}\".\n")
}

/// Accounts, as in the Programming Guide: a factory method which makes them, and the data of
/// each one.
fn account() -> String {
    let factory = format!(
        "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Counted PIC 9(6) VALUE ZERO.\nPROCEDURE DIVISION.\n{}{}",
        method(
            "createAccount",
            "LINKAGE SECTION.\n01 Num PIC S9(6) BINARY.\n01 Made USAGE OBJECT REFERENCE Account.",
            " USING BY VALUE Num RETURNING Made",
            "INVOKE Account NEW RETURNING Made\nINVOKE Made \"init\" USING BY VALUE Num\nADD 1 TO Counted."
        ),
        method("count", "LINKAGE SECTION.\n01 N PIC S9(9) BINARY.", " RETURNING N", "MOVE Counted TO N.")
    );
    let object = format!(
        "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Number1 PIC 9(6).\n01 Balance PIC S9(9) VALUE ZERO.\nPROCEDURE DIVISION.\n{}{}{}{}",
        method("init", "LINKAGE SECTION.\n01 Num PIC S9(9) BINARY.", " USING BY VALUE Num", "MOVE Num TO Number1."),
        method("credit", "LINKAGE SECTION.\n01 Amount PIC S9(9) BINARY.", " USING BY VALUE Amount", "ADD Amount TO Balance."),
        method("getBalance", "LINKAGE SECTION.\n01 B PIC S9(9) BINARY.", " RETURNING B", "MOVE Balance TO B."),
        method(
            "print",
            "LOCAL-STORAGE SECTION.\n01 Shown PIC -(8)9.",
            "",
            "MOVE Balance TO Shown\nDISPLAY \"Account \" Number1 \" balance\" Shown."
        ),
    );
    class("Account INHERITS Base", "CLASS Base IS \"java.lang.Object\"\nCLASS Account IS \"Account\"", &factory, &object)
}

#[test]
fn factory_and_object_data() {
    let data = "01 A USAGE OBJECT REFERENCE Account.\n01 B USAGE OBJECT REFERENCE Account.\n01 N PIC S9(9) BINARY.\n01 Shown PIC -(8)9.";
    let statements = "INVOKE Account \"createAccount\" USING BY VALUE 123456 RETURNING A
        INVOKE Account \"createAccount\" USING BY VALUE 2 RETURNING B
        INVOKE A \"credit\" USING BY VALUE 500
        INVOKE B \"credit\" USING BY VALUE -7
        INVOKE A \"credit\" USING BY VALUE 25
        INVOKE A \"print\"
        INVOKE B \"print\"
        INVOKE A \"getBalance\" RETURNING N MOVE N TO Shown DISPLAY Shown
        INVOKE Account \"count\" RETURNING N MOVE N TO Shown DISPLAY Shown";
    check(
        &[&client("CLASS Account IS \"Account\"", data, statements), &account()],
        "Account 123456 balance      525\nAccount 000002 balance       -7\n      525\n        2\n",
    );
}

#[test]
fn object_references() {
    let data = "01 A USAGE OBJECT REFERENCE Account.\n01 B USAGE OBJECT REFERENCE Account.\n01 G.\n05 C USAGE OBJECT REFERENCE Account VALUE NULL.\n05 X PIC X.";
    let statements = "IF A = NULL AND C = NULLS DISPLAY 'NONE' END-IF
        INVOKE Account NEW RETURNING A
        INVOKE Account NEW RETURNING B
        IF A NOT = B DISPLAY 'TWO' END-IF
        SET C TO A
        IF C = A AND A = C DISPLAY 'SAME' END-IF
        SET A TO NULL
        IF A = NULL AND C NOT EQUAL TO NULL DISPLAY 'ONE' END-IF
        INITIALIZE G
        IF C NOT = NULL DISPLAY 'KEPT' END-IF";
    check(&[&client("CLASS Account IS \"Account\"", data, statements), &account()], "NONE\nTWO\nSAME\nONE\nKEPT\n");
    let statements = "INVOKE A \"print\"";
    check(&[&client("CLASS Account IS \"Account\"", data, statements), &account()], "a method is invoked on A, which refers to no object");
}

/// A subclass has its own data, overrides a method, and invokes that of its superclass.
fn checking() -> String {
    let factory = format!(
        "PROCEDURE DIVISION.\n{}{}",
        method(
            "create",
            "LINKAGE SECTION.\n01 Num PIC S9(6) BINARY.\n01 Made USAGE OBJECT REFERENCE Checking.",
            " USING BY VALUE Num RETURNING Made",
            "INVOKE Checking NEW RETURNING Made\nINVOKE Made \"init\" USING BY VALUE Num."
        ),
        method(
            "create",
            "LINKAGE SECTION.\n01 Num PIC S9(6) BINARY.\n01 Initial PIC S9(9) BINARY.\n01 Made USAGE OBJECT REFERENCE Checking.",
            " USING BY VALUE Num Initial RETURNING Made",
            "INVOKE Checking NEW RETURNING Made\nINVOKE Made \"init\" USING BY VALUE Num\nINVOKE Made \"credit\" USING BY VALUE Initial."
        ),
    );
    let object = format!(
        "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Balance PIC S9(9) BINARY VALUE 1.\nPROCEDURE DIVISION.\n{}{}",
        method(
            "debit",
            "LINKAGE SECTION.\n01 Amount PIC S9(9) BINARY.",
            " USING BY VALUE Amount",
            "ADD Balance TO Amount\nINVOKE SUPER \"credit\" USING BY VALUE Amount\nINVOKE SELF \"credit\" USING BY VALUE Balance."
        ),
        method("print", "LOCAL-STORAGE SECTION.\n01 Fee PIC Z9.", "", "INVOKE SUPER \"print\"\nMOVE Balance TO Fee\nDISPLAY \"Fee \" Fee."),
    );
    class("Checking INHERITS Account", "CLASS Account IS \"Account\"\nCLASS Checking", &factory, &object)
}

#[test]
fn inheritance() {
    let data = "01 A USAGE OBJECT REFERENCE Account.\n01 C USAGE OBJECT REFERENCE Checking.";
    let statements = "INVOKE Checking \"create\" USING BY VALUE 7 RETURNING C
        INVOKE C \"credit\" USING BY VALUE 10
        INVOKE C \"debit\" USING BY VALUE 4
        INVOKE C \"print\"
        INVOKE Checking \"create\" USING BY VALUE 8 300 RETURNING C
        SET A TO C
        INVOKE A \"print\"
        INVOKE Checking \"createAccount\" USING BY VALUE 9 RETURNING A
        INVOKE A \"print\"";
    // The factory method of Account makes an Account, also when it is invoked for Checking.
    check(
        &[&client("CLASS Account IS \"Account\"\nCLASS Checking IS \"CHECKING\"", data, statements), &account(), &checking()],
        "Account 000007 balance       16\nFee  1\nAccount 000008 balance      300\nFee  1\nAccount 000009 balance        0\n",
    );
    let statements = "INVOKE Account NEW RETURNING A\nSET C TO A";
    check(
        &[&client("CLASS Account IS \"Account\"\nCLASS Checking IS \"CHECKING\"", data, statements), &account(), &checking()],
        "C cannot refer to an object of Account, which is not CHECKING and does not inherit from it",
    );
    let statements = "INVOKE Account NEW RETURNING C";
    check(
        &[&client("CLASS Account IS \"Account\"\nCLASS Checking IS \"CHECKING\"", data, statements), &account(), &checking()],
        "C cannot refer to an object of Account, which is not CHECKING and does not inherit from it",
    );
}

#[test]
fn overloading() {
    let object = format!(
        "PROCEDURE DIVISION.\n{}{}{}{}",
        method("show", "LINKAGE SECTION.\n01 S PIC S9(4) COMP-5.", " USING BY VALUE S", "DISPLAY 'short'."),
        method("show", "LINKAGE SECTION.\n01 I PIC S9(9) BINARY.", " USING BY VALUE I", "DISPLAY 'int'."),
        method("show", "LINKAGE SECTION.\n01 I PIC S9(9) BINARY.\n01 C PIC X.", " USING BY VALUE I C", "DISPLAY 'int and byte ' C."),
        method("show", "LINKAGE SECTION.\n01 D COMP-2.", " USING BY VALUE D", "DISPLAY 'double'."),
    );
    let data = "01 O USAGE OBJECT REFERENCE Shows.\n01 S PIC S9(2) BINARY VALUE 3.\n01 L PIC S9(12) BINARY.";
    let statements = "INVOKE Shows NEW RETURNING O
        INVOKE O \"show\" USING BY VALUE S
        INVOKE O \"show\" USING BY VALUE 5
        INVOKE O \"show\" USING BY VALUE ZERO 'Y'
        INVOKE O \"show\" USING BY VALUE 1.5E0
        INVOKE O \"show\" USING BY VALUE L
            ON EXCEPTION DISPLAY 'no long'
            NOT ON EXCEPTION DISPLAY 'long'
        END-INVOKE
        INVOKE O \"Show\" USING BY VALUE 5 ON EXCEPTION DISPLAY 'case' END-INVOKE
        INVOKE O \"show\" USING BY VALUE L";
    check(
        &[&client("CLASS Shows", data, statements), &class("Shows INHERITS Base", "CLASS Base IS \"java.lang.Object\"", "", &object)],
        "short\nint\nint and byte Y\ndouble\nno long\ncase\nan object of SHOWS has no method \"show\" with the parameters (long)",
    );
}

#[test]
fn recursion() {
    let object = format!(
        "PROCEDURE DIVISION.\n{}",
        method(
            "factorial",
            "WORKING-STORAGE SECTION.\n01 Calls PIC 99 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 M PIC S9(9) BINARY.\nLINKAGE SECTION.\n01 N PIC S9(9) BINARY.\n01 R PIC S9(9) BINARY.",
            " USING BY VALUE N RETURNING R",
            "ADD 1 TO Calls
             IF N <= 1
                 MOVE 1 TO R
             ELSE
                 COMPUTE M = N - 1
                 INVOKE SELF \"factorial\" USING BY VALUE M RETURNING R
                 COMPUTE R = R * N
             END-IF
             IF N = 5 DISPLAY 'calls ' Calls END-IF."
        ),
    );
    let data = "01 O USAGE OBJECT REFERENCE Maths.\n01 R PIC S9(9) BINARY.\n01 Shown PIC Z(8)9.";
    let statements = "INVOKE Maths NEW RETURNING O
        INVOKE O \"factorial\" USING BY VALUE 5 RETURNING R
        MOVE R TO Shown DISPLAY Shown";
    check(
        &[&client("CLASS Maths", data, statements), &class("Maths INHERITS Base", "CLASS Base IS \"java.lang.Object\"", "", &object)],
        "calls 05\n      120\n",
    );
    // A program with RECURSIVE.
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. COUNTDOWN RECURSIVE.\nDATA DIVISION.\n\
        LOCAL-STORAGE SECTION.\n01 M PIC 9.\nLINKAGE SECTION.\n01 N PIC 9.\nPROCEDURE DIVISION USING N.\n\
        MOVE N TO M\nIF N > 0 SUBTRACT 1 FROM N CALL 'COUNTDOWN' USING N END-IF\nDISPLAY M.\n";
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 3.\n\
        PROCEDURE DIVISION.\nCALL 'COUNTDOWN' USING N\nSTOP RUN.\n";
    check(&[main, program], "0\n1\n2\n3\n");
    // Each call has its own LOCAL-STORAGE, also what the program which called it has of that.
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. COUNTDOWN RECURSIVE.\nDATA DIVISION.\n\
        LOCAL-STORAGE SECTION.\n01 M PIC 9 VALUE 0.\nLINKAGE SECTION.\n01 N PIC 9.\nPROCEDURE DIVISION USING N.\n\
        IF N > 0 COMPUTE M = N - 1 CALL 'COUNTDOWN' USING M END-IF\nDISPLAY N M.\n";
    check(&[main, program], "00\n10\n21\n32\n");
    // And its own copies for the programs it calls.
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. FACT RECURSIVE.\nDATA DIVISION.\n\
        LOCAL-STORAGE SECTION.\n01 M PIC S9(9) BINARY.\nLINKAGE SECTION.\n01 N PIC S9(9) BINARY.\n01 R PIC S9(9) BINARY.\n\
        PROCEDURE DIVISION USING BY VALUE N RETURNING R.\n\
        IF N <= 1 MOVE 1 TO R ELSE COMPUTE M = N - 1 CALL 'FACT' USING BY VALUE M RETURNING R COMPUTE R = R * N END-IF\nGOBACK.\n";
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC S9(9) BINARY.\n01 S PIC Z(8)9.\n\
        PROCEDURE DIVISION.\nCALL 'FACT' USING BY VALUE 5 RETURNING R\nMOVE R TO S DISPLAY S\nSTOP RUN.\n";
    check(&[main, program], "      120\n");
}

#[test]
fn names_of_methods_in_items() {
    let object = format!("PROCEDURE DIVISION.\n{}", method("hello", "", "", "DISPLAY 'hello'."));
    let data = "01 O USAGE OBJECT REFERENCE.\n01 G USAGE OBJECT REFERENCE Greeter.\n01 M PIC X(10) VALUE 'hello'.\n01 B PIC X.\n88 B-FALSE VALUE X'00'.\n88 B-TRUE VALUE X'01' THRU X'FF'.\n\
        01 J USAGE OBJECT REFERENCE JavaObject.\n01 K USAGE OBJECT REFERENCE JavaObject.";
    let statements = "INVOKE Greeter NEW RETURNING G
        SET O TO G
        INVOKE O M
        SET J TO G
        INVOKE Base NEW RETURNING K
        INVOKE J \"equals\" USING BY VALUE K RETURNING B
        IF B-FALSE DISPLAY 'other' END-IF
        SET K TO J
        INVOKE J \"equals\" USING BY VALUE K RETURNING B
        IF B-TRUE DISPLAY 'equal' END-IF
        INVOKE J \"hashCode\" RETURNING B";
    check(
        &[
            &client("CLASS Greeter\nCLASS Base IS \"java.lang.Object\"\nCLASS JavaObject IS \"java.lang.Object\"", data, statements),
            &class("Greeter INHERITS Base", "CLASS Base IS \"java.lang.Object\"", "", &object),
        ],
        "hello\nother\nequal\nan object of GREETER has no method \"hashCode\" with the parameters ()",
    );
}

#[test]
fn java_classes_are_not_executed() {
    let data = "01 S USAGE OBJECT REFERENCE JString.";
    let statements = "INVOKE JString NEW RETURNING S";
    check(&[&client("CLASS JString IS \"java.lang.String\"", data, statements)], "there is no class java.lang.String in this run: classes of Java are not executed");
    let object = format!("PROCEDURE DIVISION.\n{}", method("hello", "", "", "DISPLAY 'hello'."));
    let data = "01 O USAGE OBJECT REFERENCE Mine.";
    let statements = "INVOKE Mine NEW RETURNING O";
    check(
        &[&client("CLASS Mine", data, statements), &class("Mine INHERITS JThread", "CLASS JThread IS \"java.lang.Thread\"", "", &object)],
        "the class MINE inherits from java.lang.Thread, which is not a class of this run: classes of Java are not executed",
    );
    refused(&[&client("CLASS A IS \"jobjectArray:java.lang.String\"", "01 S USAGE OBJECT REFERENCE A.", "SET S TO NULL")], Dialect::Ibm, "Java classes are not executed");
    refused(&[&client("CLASS A", "", "DISPLAY JNIENVPTR")], Dialect::Ibm, "not supported: JNIENVPTR");
}

#[test]
fn what_is_refused() {
    let object = |m: &str| format!("PROCEDURE DIVISION.\n{m}");
    let base = "CLASS Base IS \"java.lang.Object\"";
    let one = |m: &str| class("One INHERITS Base", base, "", &object(m));
    refused(&[&one(&method("m", "LINKAGE SECTION.\n01 P PIC 9(4) BINARY.", " USING BY VALUE P", "CONTINUE."))], Dialect::Ibm, "P is not of a type which Java has");
    refused(&[&one(&method("m", "LINKAGE SECTION.\n01 P PIC S9(4) BINARY.", " USING P", "CONTINUE."))], Dialect::Ibm, "has to be BY VALUE");
    refused(&[&one(&method("m", "LINKAGE SECTION.\n01 P USAGE OBJECT REFERENCE.", " USING BY VALUE P", "CONTINUE."))], Dialect::Ibm, "universal object reference");
    refused(&[&one(&method("m", "", "", "EXIT PROGRAM."))], Dialect::Ibm, "EXIT METHOD or GOBACK");
    refused(&[&class("One", base, "", &object(&method("m", "", "", "CONTINUE.")))], Dialect::Ibm, "has to inherit from one class");
    refused(&[&class("One INHERITS Other", base, "", &object(&method("m", "", "", "CONTINUE.")))], Dialect::Ibm, "OTHER is not a class in the REPOSITORY paragraph");
    let data = "01 A USAGE OBJECT REFERENCE One.\n01 U USAGE OBJECT REFERENCE.\n01 N PIC 9(4).";
    let program = |s: &str| client("CLASS One", data, s);
    refused(&[&program("INVOKE One NEW USING BY VALUE 1 RETURNING A")], Dialect::Ibm, "NEW with USING");
    refused(&[&program("INVOKE One NEW")], Dialect::Ibm, "NEW needs RETURNING");
    refused(&[&program("INVOKE A NEW RETURNING A")], Dialect::Ibm, "NEW is only for a class");
    refused(&[&program("INVOKE A 'm' USING BY REFERENCE N")], Dialect::Ibm, "BY VALUE");
    refused(&[&program("INVOKE A 'm' USING BY VALUE N")], Dialect::Ibm, "N is not of a type which Java has");
    refused(&[&program("INVOKE A 'm' USING BY VALUE U")], Dialect::Ibm, "universal object reference");
    refused(&[&program("INVOKE A 'm' RETURNING U")], Dialect::Ibm, "which only NEW can give");
    refused(&[&program("INVOKE A 'm' USING BY VALUE 'AB'")], Dialect::Ibm, "not a literal which Java has a type for");
    refused(&[&program("INVOKE A N")], Dialect::Ibm, "universal object reference");
    refused(&[&program("MOVE A TO U")], Dialect::Ibm, "set with SET");
    refused(&[&program("INITIALIZE A")], Dialect::Ibm, "INITIALIZE cannot be used for A");
    refused(&[&program("DISPLAY A")], Dialect::Ibm, "A is an object reference, which DISPLAY cannot show");
    refused(&[&program("SET A TO U")], Dialect::Ibm, "only be set into another one");
    refused(&[&program("SET A TO N")], Dialect::Ibm, "N is not an object reference, NULL or SELF");
    refused(&[&program("SET A TO SELF")], Dialect::Ibm, "SELF is only in an instance method");
    refused(&[&program("IF A > U DISPLAY 'X' END-IF")], Dialect::Ibm, "only be equal or not");
    refused(&[&program("IF A = N DISPLAY 'X' END-IF")], Dialect::Ibm, "can only be compared with another one");
    // Micro Focus has its own classes, which are not looked up yet.
    refused(&[&one(&method("m", "", "", "CONTINUE."))], Dialect::MicroFocus, "there is no rule for run.objects");
}
