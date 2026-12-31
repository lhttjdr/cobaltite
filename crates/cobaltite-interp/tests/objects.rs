//! Object-oriented COBOL of IBM: classes written in COBOL, methods, INVOKE and object references.
//! What is expected is what the Enterprise COBOL Language Reference and Programming Guide tell.
//! Each class is a source of its own, as IBM has it, and the program which uses them comes first.

use cobaltite_interp::{run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Rules};

fn lowered(sources: &[&str], dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, String> {
    lowered_at(sources, dialect, None)
}

/// The same at a version of the dialect, as `MF:LEVEL-11`.
fn lowered_at(sources: &[&str], dialect: Dialect, syntax: Option<&str>) -> Result<Vec<cobaltite_ir::Program>, String> {
    let rules = syntax.map_or_else(|| Rules::of(dialect), |s| Rules::of(dialect).with_syntax(s));
    lowered_by(sources, dialect, rules)
}

/// The same with these rules.
fn lowered_by(sources: &[&str], dialect: Dialect, rules: std::sync::Arc<Rules>) -> Result<Vec<cobaltite_ir::Program>, String> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let (mut all, mut trees) = (Vec::new(), Vec::new());
    for source in sources {
        let results = PARSER.with(|p| p.parse_string(source));
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let options = cobaltite_semantics::Options { rules: rules.clone(), ..cobaltite_semantics::Options::of(dialect) };
        let tree = results.tree.unwrap();
        cobaltite_semantics::inherited::inherit_data(&trees, &tree)?;
        trees.push(tree.clone());
        let model = cobaltite_semantics::analyze(&tree, options);
        let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false });
        all.push(lowered.map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"))?);
    }
    let faults = cobaltite_ir::check_classes(&all);
    if faults.of_run().next().is_some() {
        return Err(faults.of_run().map(|(_, e)| e.text.clone()).collect::<Vec<_>>().join("\n"));
    }
    Ok(cobaltite_ir::join(all))
}

/// What it displays, and then what is wrong, if anything.
#[track_caller]
fn outcome(sources: &[&str]) -> String {
    outcome_in(sources, Dialect::Ibm)
}

#[track_caller]
fn outcome_in(sources: &[&str], dialect: Dialect) -> String {
    outcome_typed(sources, dialect, None, "")
}

#[track_caller]
fn outcome_at(sources: &[&str], dialect: Dialect, syntax: Option<&str>) -> String {
    outcome_typed(sources, dialect, syntax, "")
}

/// As `outcome_at`, with what is typed.
#[track_caller]
fn outcome_typed(sources: &[&str], dialect: Dialect, syntax: Option<&str>, input: &str) -> String {
    let programs = lowered_at(sources, dialect, syntax).unwrap_or_else(|e| panic!("{e}\n{}", sources.join("\n")));
    outcome_of(&programs, input)
}

/// What these display of Micro Focus with the rules of MF and those of the TOML `run`.
#[track_caller]
fn outcome_with_run(sources: &[&str], run: &str) -> String {
    let file = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("run-{}-{:?}.toml", std::process::id(), std::thread::current().id()));
    std::fs::write(&file, format!("format = 1\nname = 'with-run'\nextends = ['MF']\n[run]\n{run}\n")).unwrap();
    let rules = Rules::load(&[file.display().to_string()], std::path::Path::new("")).unwrap();
    let programs = lowered_by(sources, Dialect::MicroFocus, rules.into()).unwrap_or_else(|e| panic!("{e}\n{}", sources.join("\n")));
    outcome_of(&programs, "")
}

#[track_caller]
fn outcome_of(programs: &[cobaltite_ir::Program], input: &str) -> String {
    let mut out = Vec::new();
    let world = World { input: &mut input.as_bytes(), out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let result = run_in(programs, world);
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

/// [MF] The text of a place of the class library which no manual settles, with what the registry of
/// such points adds under the default policy (docs/unspecified-behaviour.md, `unspecified/objects.toml`):
/// refused, with the code of the point, which no level accepts.
fn unsettled(code: &str, place: &str) -> &'static str {
    match cobaltite_rules::unspecified::registry().decide(code, &Default::default()) {
        cobaltite_rules::unspecified::Decision::Refuse(r) => r.with(place).leak(),
        other => panic!("{code} is accepted: {other:?}"),
    }
}

/// [MF] That a run reached the place of the point `code`: it ends with the text of the place, which
/// starts with `place`, and what the registry adds for the code under the default policy.
#[track_caller]
fn reached(got: &str, code: &str, place: &str) {
    let cobaltite_rules::unspecified::Decision::Refuse(r) = cobaltite_rules::unspecified::registry().decide(code, &Default::default()) else { panic!("{code} is accepted") };
    let added = format!(" ({})", r.text);
    assert!(got.contains(place) && got.ends_with(&added), "{code}: {got}");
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
    // Enterprise COBOL 6.4 Language Reference, p. 364.
    refused(&[&program("INVOKE A 'm' RETURNING N(1:2)")], Dialect::Ibm, "a part of N cannot be after RETURNING: identifier-4 \"Must not be reference-modified\" (Enterprise COBOL 6.4 Language Reference, p. 364)");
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
    // Micro Focus has its own classes, named in CLASS-CONTROL.
    refused(&[&one(&method("m", "", "", "CONTINUE."))], Dialect::MicroFocus, "BASE is not a class in the CLASS-CONTROL paragraph");
}

/// [MF] A program of native OO COBOL of Micro Focus, which names the classes it uses in
/// CLASS-CONTROL ("OO Programming with Object COBOL" of Server Express 2.0, 11.2).
fn mf_client(data: &str, statements: &str) -> String {
    format!(
        "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
    )
}

fn mf_method(name: &str, data: &str, header: &str, statements: &str) -> String {
    format!("METHOD-ID. \"{name}\".\n{data}\nPROCEDURE DIVISION{header}.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n")
}

/// [MF] A class with its CLASS-OBJECT and OBJECT paragraphs, which inherits from Base unless
/// `head` says otherwise.
fn mf_class(head: &str, shared: &str, class_object: &str, object: &str) -> String {
    format!(
        "CLASS-ID. {head}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         WORKING-STORAGE SECTION.\n{shared}\nCLASS-OBJECT.\n{class_object}\nEND CLASS-OBJECT.\nOBJECT.\n{object}\nEND OBJECT.\nEND CLASS Account.\n"
    )
}

fn mf_account() -> String {
    let class_object = [
        "OBJECT-STORAGE SECTION.\n01 Made PIC 9(4) VALUE 0.\n".to_string(),
        mf_method("new", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " RETURNING L", "INVOKE SUPER \"new\" RETURNING L\nADD 1 TO Made"),
        mf_method("made", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "MOVE Made TO L"),
    ];
    let object = [
        "OBJECT-STORAGE SECTION.\n01 Balance PIC S9(7)V99 VALUE 0.\n".to_string(),
        mf_method("deposit", "LINKAGE SECTION.\n01 L PIC S9(7)V99.", " USING L", "ADD L TO Balance\nADD 1 TO Calls"),
        mf_method("balance", "LINKAGE SECTION.\n01 L PIC S9(7)V99.", " RETURNING L", "MOVE Balance TO L"),
        mf_method("twice", "LINKAGE SECTION.\n01 L PIC S9(7)V99.", " USING L", "INVOKE SELF \"deposit\" USING L\nINVOKE self \"Deposit\" USING L"),
        mf_method("made", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "INVOKE SELFCLASS \"made\" RETURNING L"),
        mf_method("calls", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "MOVE Calls TO L"),
    ];
    mf_class("Account INHERITS FROM Base", "01 Calls PIC 9(4) VALUE 0.", &class_object.concat(), &object.concat())
}

const MF_DATA: &str = "01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n\
                       01 N PIC S9(7)V99 VALUE 10.\n01 E PIC -9(7).99.\n01 M PIC 9(4).\n01 Same PIC 99 COMP-5.";

#[track_caller]
fn mf_check(statements: &str, expected: &str) {
    let sources = [mf_client(MF_DATA, statements), mf_account()];
    let sources: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
    assert_eq!(outcome_in(&sources, Dialect::MicroFocus), expected, "{}", sources.join("\n"));
}

#[test]
fn micro_focus_classes() {
    // Methods by name, in any case; SELF, SUPER and SELFCLASS; the data of the class object, of
    // each object, and the WORKING-STORAGE which all share (11.4.1, 11.5.2, 11.6).
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"NEW\" RETURNING B\n\
                      INVOKE A \"deposit\" USING N\nINVOKE B \"twice\" USING BY REFERENCE N\n\
                      INVOKE A \"balance\" RETURNING E\n";
    mf_check(statements, "balance gives back L, which is not described as E");
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"NEW\" RETURNING B\n\
                      INVOKE A \"deposit\" USING N\nINVOKE B \"twice\" USING BY REFERENCE N\n\
                      INVOKE A \"balance\" RETURNING N\nMOVE N TO E\nDISPLAY E\n\
                      INVOKE B \"balance\" RETURNING N\nMOVE N TO E\nDISPLAY E\n\
                      INVOKE A \"made\" RETURNING M\nDISPLAY M\nINVOKE Account \"made\" RETURNING M\nDISPLAY M\n\
                      INVOKE B \"calls\" RETURNING M\nDISPLAY M";
    mf_check(statements, " 0000010.00\n 0000020.00\n0002\n0002\n0003\n");
}

/// [MF] IS ABSTRACT: "The ABSTRACT clause indicates that class-name-1 is an abstract class. You
/// cannot create an instance of an abstract class" (17.2 Class Definition of lrooxt in Object
/// COBOL 4.1, the same in Net Express 3.0 to 4.0 and Server Express 2.0 and 2.2 SP1). As the class
/// library, it raises the exception 23, "Did not create instance" (behavior.cbl, oocobol.err of
/// Personal COBOL 1.1).
#[test]
fn micro_focus_abstract_class() {
    let class = |abstract_: bool| {
        format!(
            "CLASS-ID. Account {}INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
             OBJECT.\nOBJECT-STORAGE SECTION.\n01 Own PIC 9(4) VALUE 0.\n{}END OBJECT.\nEND CLASS Account.\n",
            if abstract_ { "IS ABSTRACT " } else { "" },
            mf_method("fine", "", "", "CONTINUE"),
        )
    };
    let client = |control: &str, statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n{control}\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 A OBJECT REFERENCE.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let account = "    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".";
    let create = client(account, "INVOKE Account \"new\" RETURNING A\nDISPLAY \"made\"");
    assert_eq!(outcome_in(&[&create, &class(false)], Dialect::MicroFocus), "made\n");
    assert_eq!(
        outcome_in(&[&create, &class(true)], Dialect::MicroFocus),
        "\"new\" of the abstract class account, as \"You cannot create an instance of an abstract class\" (17.2 Class Definition of lrooxt in Object COBOL 4.1), so it raises an exception, which ends the run as no exception handler is registered"
    );
    // A class which inherits from the abstract class can have instances.
    let child = "CLASS-ID. Savings INHERITS FROM Account.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Savings IS CLASS \"savings\"\n    Account IS CLASS \"account\".\nOBJECT.\nEND OBJECT.\nEND CLASS Savings.\n";
    let child_client = client("    Savings IS CLASS \"savings\"\n    Account IS CLASS \"account\".", "INVOKE Savings \"new\" RETURNING A\nDISPLAY \"made\"");
    assert_eq!(outcome_in(&[&child_client, child, &class(true)], Dialect::MicroFocus), "made\n");
}

/// [MF] INVOKE ... AS OBJECT (HRLHLHPDF922IMG): the data item holds an object reference, and the
/// method is invoked on the object it refers to. The class library of Personal COBOL 1.1 uses it
/// for the elements of collections "ofReferences", which have no template: associtn.cbl
/// ("invoke instancedata(i : kSize) as object \"display\""), dictinry.cbl and collectn.cbl.
#[test]
fn micro_focus_invoke_as_object() {
    let data = "01 A OBJECT REFERENCE.\n01 G REDEFINES A PIC X(4).\n01 M PIC 9(4).";
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"new\" RETURNING A\n\
                      INVOKE G AS OBJECT \"made\" RETURNING M\nDISPLAY M\n\
                      INVOKE A AS OBJECT \"made\" RETURNING M\nDISPLAY M";
    assert_eq!(mf_run(data, statements, &mf_account()), "0002\n0002\n");
}

/// [MF] The class body of OOCTRL(-N), format 2 of 17.4 "Class-body" (lrooxt of Object COBOL 4.1, the
/// same in Net Express 3.0 to 4.0 and Server Express 2.0 and 2.2 SP1), as the class library of
/// Personal COBOL 1.1 has it: the class data in the Object-Storage Section of the class body, and
/// the class methods after it, before the OBJECT paragraph. "Method-1 is a class method"; data of
/// the Object-Storage Section "may be referenced from class methods", and that of the
/// Working-Storage Section "from instance methods and class methods" (17.4).
#[test]
fn micro_focus_class_body_of_ooctrl_minus_n() {
    let class = |set: &str, body: &str| {
        format!(
            "{set}CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
             WORKING-STORAGE SECTION.\n01 Shared PIC 9(4) VALUE 0.\n{body}\
             OBJECT.\nOBJECT-STORAGE SECTION.\n01 Own PIC 9(4) VALUE 0.\n{}{}END OBJECT.\nEND CLASS Account.\n",
            mf_method("bump", "", "", "ADD 1 TO Own\nADD 1 TO Shared"),
            mf_method("own", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "MOVE Own TO L"),
        )
    };
    let format_two = [
        "OBJECT-STORAGE SECTION.\n01 Made PIC 9(4) VALUE 0.\n".to_string(),
        mf_method("new", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " RETURNING L", "INVOKE SUPER \"new\" RETURNING L\nADD 1 TO Made"),
        mf_method("made", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "MOVE Made TO L"),
        mf_method("shared", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "MOVE Shared TO L"),
    ]
    .concat();
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"new\" RETURNING B\n\
                      INVOKE A \"bump\"\nINVOKE B \"bump\"\nINVOKE B \"bump\"\n\
                      INVOKE Account \"made\" RETURNING M\nDISPLAY M\nINVOKE Account \"shared\" RETURNING M\nDISPLAY M\n\
                      INVOKE A \"own\" RETURNING M\nDISPLAY M\nINVOKE B \"own\" RETURNING M\nDISPLAY M";
    assert_eq!(mf_run(MF_DATA, statements, &class("", &format_two)), "0002\n0003\n0001\n0002\n");
    assert_eq!(mf_run(MF_DATA, statements, &class("$SET OOCTRL(-N)\n", &format_two)), "0002\n0003\n0001\n0002\n");
    let mf = Dialect::MicroFocus;
    let client = mf_client(MF_DATA, statements);
    refused(&[&client, &class("$SET OOCTRL(+N)\n", &format_two)], mf, "with OOCTRL(+N) the class data and class methods are in a CLASS-OBJECT paragraph, not in the class body (17.4 of lrooxt in Object COBOL 4.1, format 1)");
    let format_one = format!("CLASS-OBJECT.\n{format_two}END CLASS-OBJECT.\n");
    assert_eq!(mf_run(MF_DATA, statements, &class("$SET OOCTRL(+N)\n", &format_one)), "0002\n0003\n0001\n0002\n");
    refused(&[&client, &class("$SET OOCTRL(-N)\n", &format_one)], mf, "with OOCTRL(-N) the class data and class methods are in the class body, not in a CLASS-OBJECT paragraph (17.4 of lrooxt in Object COBOL 4.1, format 2)");
}

#[test]
fn micro_focus_base_and_behavior() {
    // "copy" is shallow, "equal" is whether it is the same object, "class" the class object,
    // and "finalize" destroys the object and gives back null (clbase of the class library).
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE A \"deposit\" USING N\n\
                      INVOKE A \"copy\" RETURNING C\nINVOKE C \"deposit\" USING N\n\
                      INVOKE A \"balance\" RETURNING N\nMOVE N TO E\nDISPLAY E\n\
                      INVOKE C \"balance\" RETURNING N\nMOVE N TO E\nDISPLAY E\n\
                      INVOKE A \"equal\" USING C RETURNING Same\nDISPLAY Same\n\
                      INVOKE A \"equal\" USING A RETURNING Same\nDISPLAY Same\n\
                      INVOKE A \"class\" RETURNING C\nINVOKE C \"made\" RETURNING M\nDISPLAY M\n\
                      SET B TO A\nINVOKE A \"finalize\" RETURNING A\nIF A = NULL DISPLAY \"null\" END-IF\n\
                      INVOKE B \"balance\" RETURNING N";
    mf_check(
        statements,
        " 0000010.00\n 0000020.00\n000\n001\n0001\nnull\na method is invoked on B, which refers to an object which \"finalize\" destroyed",
    );
    mf_check("INVOKE Account \"new\" RETURNING A\nINVOKE A \"withdraw\" USING N", "an object of account does not understand \"withdraw\", so Base stops the run");
    mf_check("INVOKE Account \"withdraw\" USING N", "the class object of account does not understand \"withdraw\", so Base stops the run");
    mf_check("INVOKE Account \"new\" RETURNING A\nINVOKE A \"new\" RETURNING B", "an object of account does not understand \"new\", so Base stops the run");
    mf_check("INVOKE Account \"new\" RETURNING A\nINVOKE A \"hash\" RETURNING M", "the method \"hash\" gives back PIC S9(9) COMP-5, but M is not described so");
    mf_check(
        "INVOKE Account \"new\" RETURNING A\nINVOKE A \"isClass\" RETURNING Same\nDISPLAY Same\nINVOKE Account \"IsClass\" RETURNING Same\nDISPLAY Same\n\
         INVOKE Account \"initializeClass\"\nINVOKE A \"initializeClass\"",
        "000\n001\nan object of account does not understand \"initializeClass\", so Base stops the run",
    );
    mf_check(
        "INVOKE Account \"allInstances\" RETURNING A",
        unsettled("UOO047", "not supported: the method \"allInstances\" of Behavior of the class library, as the page does not tell in which order the collection has them (clbeha01, clbeha02, clbeha03, clbeha0g)"),
    );
    // "basicnew" and "Name" of Behavior (clbeha05, clbeha0i of the copy of Server Express 4.0 SP2).
    mf_check("INVOKE Account \"basicNew\" RETURNING A\nINVOKE A \"deposit\" USING N\nINVOKE A \"balance\" RETURNING N\nMOVE N TO E\nDISPLAY E\nINVOKE Account \"Name\" RETURNING B\nINVOKE B \"display\"", " 0000010.00\naccount");
    mf_check("INVOKE Account \"className\" RETURNING B", unsettled("UOO131", "not supported: the method \"className\" of Base of the class library, for a class object, as Base gives the name of the class of the receiver (the source of Base in Personal COBOL for Windows 1.1), which for a class object no page tells"));
    mf_check("INVOKE A \"balance\" RETURNING N", "the NilObject, which a null object reference refers to, does not understand \"balance\", so Base stops the run");
    mf_check("INVOKE NIL \"isClass\" RETURNING N", unsettled("UOO060", "not supported: \"isClass\" to the NilObject, which a null object reference refers to, as the class library reference does not tell what it does with methods of Base and Behavior"));
    mf_check("INVOKE A \"storingObjects\" RETURNING N", unsettled("UOO059", "not supported: \"storingObjects\" of the NilObject, as its page (clnill0b) does not tell what it gives back"));
    // "Return NULL" (clnill03, clnill04, clnill07 of the copy of Server Express 4.0 SP2), and "new"
    // raises an exception (clnill09).
    mf_check(
        "INVOKE Account \"new\" RETURNING B\nSET C TO B\nINVOKE NIL \"copy\" RETURNING B\nINVOKE A \"deepCopy\" RETURNING C\nIF B = NULL AND C = NULL DISPLAY \"null\" END-IF\n\
         INVOKE Account \"new\" RETURNING B\nINVOKE NIL \"finalize\" RETURNING B\nIF B = NULL DISPLAY \"finalized\" END-IF\nINVOKE NIL \"new\" RETURNING B",
        "null\nfinalized\n\"new\" of the NilObject, as \"there can be no instances of NULL\" (clnill09), so it raises an exception, which ends the run as no exception handler is registered",
    );
}

/// [MF] The methods of Base and Behavior whose pages tell all they do (oo-base-methods-mf, which
/// native code and Java run too), and why the others are refused, each with its page.
#[test]
fn micro_focus_other_methods_of_base_and_behavior() {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/oo-base-methods-mf.cbl", env!("CARGO_MANIFEST_DIR"));
    let fixed = std::fs::read_to_string(path).unwrap();
    // In free format: without the sequence area and the comments.
    let free: String = fixed.lines().map(|l| l.get(6..).unwrap_or("")).filter(|l| !l.starts_with('*')).map(|l| format!("{l}\n")).collect();
    let expected = "isWindow 000\nisSequenced 000\nisMenu of the class 000\nisComp5 000\nisMetaClass 000\nisMetaClass of the class 001\n\
                    doIdleProcessing 001\nspecies is the class 001\na dog is an animal 001\nan animal is a dog 000\na dog is a dog 001\n\
                    Dog is a subclass of Animal 001\nand an immediate one 001\nAnimal is a subclass of Dog 000\nDog is a subclass of Dog 000\n";
    assert_eq!(outcome_in(&[&free], Dialect::MicroFocus), expected);
    // "Return the superclass of this class" (clbeha0o): Base is not a class written in COBOL here.
    mf_check("INVOKE Account \"superclass\" RETURNING A", "not supported: \"superclass\" of account, which inherits from Base, which is not a class written in COBOL");
    mf_check("INVOKE Account \"new\" RETURNING A\nINVOKE A \"isTypeOf\" USING A RETURNING Same", "not supported: \"isTypeOf\" with A, which is not the class object of a class written in COBOL");
    mf_check("INVOKE Account \"new\" RETURNING A\nINVOKE A \"superclass\" RETURNING B", "an object of account does not understand \"superclass\", so Base stops the run");
    mf_check(
        "INVOKE Account \"new\" RETURNING A\nINVOKE A \"addSpy\" USING A B",
        unsettled("UOO040", "not supported: the method \"addSpy\" of Base of the class library, as the page does not tell what a spy gets when the component sends a signal (clbase01, clbase02, clbase1s, clbase1t)"),
    );
}

/// [MF] A program of `apps/cobaltite-cli/tests/compile` in fixed format, in free format: without the
/// sequence area and the comments.
fn free_fixture(name: &str) -> String {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/{name}.cbl", env!("CARGO_MANIFEST_DIR"));
    let fixed = std::fs::read_to_string(path).unwrap();
    fixed.lines().map(|l| l.get(6..).unwrap_or("")).filter(|l| !l.starts_with('*')).map(|l| format!("{l}\n")).collect()
}

/// [MF] The methods of Base and Behavior which the source of the class library in Personal COBOL
/// for Windows 1.1 ("Copyright (c) Micro Focus Ltd 1991, 1996") settles where the pages of Server
/// Express 4.0 SP2 fall short (oo-base-source-mf, which native code and Java run too), and what
/// stays refused.
#[test]
fn micro_focus_methods_of_base_from_its_source() {
    // "size" moves `78 objectReferenceSize value 4` (clbase20), "sizeInBytes" invokes "size"
    // (clbase21); "containsCharacters" and "containsDBCSCharacters" answer false (clbase0c,
    // clbase08); "displayRecursion" displays "...recursive reference to ", the description and
    // "..." (clbase0n); "Description" of Behavior is "the class " and the name; "implements" looks
    // in the method dictionary of the class itself without case (clbeha0b); "malloc" asks
    // CBL_ALLOC_MEM for one byte for zero (clbase1m), "dealloc" frees (clbase0f);
    // "CompatibilityError" raises the exception 10 (clbase09).
    let expected = "size 0000000004\nsizeInBytes of the class 0000000004\ncontainsCharacters 000\ncontainsDBCSCharacters 000\n\
                    ...recursive reference to an instance of the class dog...|\nthe class dog|\nthe class dog|\n\
                    a dog implements bark 001\nand BARK 001\na dog implements eat 000\nan animal implements eat 001\n\
                    a dog implements make 000\nallotted\none byte for none\nerror 0000000010\nreturned\n";
    assert_eq!(outcome_in(&[&free_fixture("oo-base-source-mf")], Dialect::MicroFocus), expected);
    // "This memory must have been allocated using malloc method" (clbase0f).
    let data = format!("{MF_DATA}\n01 P POINTER.");
    assert_eq!(
        mf_run(&data, "INVOKE Account \"new\" RETURNING A\nINVOKE A \"dealloc\" USING P", &mf_account()),
        "\"dealloc\" with P, which does not have the address of memory which \"malloc\" gave: \"This memory must have been allocated using malloc method\" (clbase0f)"
    );
    // They call CBL_ALLOC_MEM and CBL_FREE_MEM (base.cbl), so each frees what the other one gave (HRCLRHCALL27).
    let data = format!("{MF_DATA}\n01 P POINTER.\n01 Q POINTER.\n01 S PIC 9(9) COMP-5 VALUE 8.");
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE A \"malloc\" USING S RETURNING P\nCALL \"CBL_FREE_MEM\" USING BY VALUE P\n\
                      IF RETURN-CODE = 0 DISPLAY \"freed\" END-IF\nCALL \"CBL_ALLOC_MEM\" USING Q BY VALUE 8 0\nINVOKE A \"dealloc\" USING Q\nDISPLAY \"both\"";
    assert_eq!(mf_run(&data, statements, &mf_account()), "freed\nboth\n");
    // Without an exception handler, as "raiseException": the system exception handler of the class
    // library (exptnmgr.cbl of Personal COBOL for Windows 1.1) with the text of error 10.
    mf_check(
        "INVOKE Account \"new\" RETURNING A\nINVOKE A \"CompatibilityError\" RETURNING B",
        " \nException: 10 not trapped by an instance of the class account.\nDescription: \"Collections are incompatible\" \nHit enter to terminate program.\nthere is nothing more to ACCEPT, which the system exception handler of the class library does after \"Hit enter to terminate program.\"",
    );
    mf_check(
        "INVOKE Account \"new\" RETURNING A\nINVOKE A \"isDBCSEnvironment\" RETURNING Same",
        "not supported: the method \"isDBCSEnvironment\" of Base of the class library, as whether the run is in a DBCS environment is the system's, which Base asks CBL_GET_OS_INFO (clbase14, base.cbl of Personal COBOL for Windows 1.1): set run.dbcs-environment to true or false in the rules",
    );
}

/// [MF] The component framework of Base (chapter 21 of "OO Programming with Object COBOL";
/// "isInputSignal", clbase17, "isOutputSignal", clbase1d, and "makeComponent", clbase1l;
/// opfwcm; oo-components-mf, which native code and Java run too), and what of it is refused.
#[test]
fn micro_focus_components() {
    let expected = "flipped is an output signal 001\nA recognizes data 000\nB recognizes data 001\n\
                    flipping\nlamp B is on\nlamp A is on\nflipped\nlamp B got lamp A\ndone\n";
    assert_eq!(outcome_in(&[&free_fixture("oo-components-mf")], Dialect::MicroFocus), expected);
    // Null-terminated names in the items X and Y, Z literals (lhclan of Server Express 5.1).
    let data = format!("{MF_DATA}\n01 X PIC X(2) VALUE z\"x\".\n01 Y PIC X(2) VALUE z\"y\".");
    let check = |statements: &str, expected: &str| assert_eq!(mf_run(&data, statements, &mf_account()), expected, "{statements}");
    // "Before you can define output signals for an object, you must make it into a component"
    // (21.2.1).
    check(
        "INVOKE Account \"new\" RETURNING A\nINVOKE A \"defineOutSignal\" USING X",
        "\"defineOutSignal\" defines the signal x of an object, but it is not a component: \"makeComponent\" makes an object into one first (21.2.1, clbase0i, clbase0a)",
    );
    // "Duplicate signal definition is ignored" after "duplicatesOK" (clbase0s); otherwise no page
    // tells what happens (clbase0r).
    let twice = "INVOKE Account \"new\" RETURNING A\nINVOKE A \"makeComponent\"\nINVOKE A \"defineOutSignal\" USING X\nINVOKE A \"defineOutSignal\" USING X";
    check(twice, "not supported: the signal x defined again without \"duplicatesOK\", as no page tells whether that is ignored or raises an exception, nor which (clbase0r, clbase0s)");
    let twice = twice.replace("\"makeComponent\"", "\"makeComponent\"\nINVOKE A \"duplicatesOK\"");
    check(&format!("{twice}\nINVOKE A \"isOutputSignal\" USING X RETURNING Same\nDISPLAY Same"), "001\n");
    check(
        "INVOKE Account \"new\" RETURNING A\nINVOKE A \"makeComponent\"\nINVOKE A \"signal\" USING Y",
        "not supported: the signal y, which the component did not define with \"defineOutSignal\", as \"A component must define a name for all the signals it will generate\" (21.2.1) and no page tells what happens otherwise",
    );
    check(
        "INVOKE Account \"new\" RETURNING A\nINVOKE A \"getSignalHandlers\" USING X RETURNING B",
        unsettled("UOO041", "not supported: the method \"getSignalHandlers\" of Base of the class library, as the page does not tell which objects the handlers are which it gives back (clbase0v)"),
    );
}

/// [MF] The methods of Base and Behavior page by page which no other test names: what each gives,
/// or why it is not executed (`not_executed` of cobaltite-runtime). "isInputSignal" (clbase17),
/// "isOutputSignal" (clbase1d) and "makeComponent" (clbase1l) are in `micro_focus_components`.
#[test]
fn micro_focus_base_and_behavior_page_by_page() {
    let data = format!("{MF_DATA}\n01 X PIC X(2) VALUE z\"x\".\n01 K PIC S9(9) COMP-5.\n01 K2 PIC S9(9) COMP-5.");
    let new = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"new\" RETURNING B\n";
    let base = |m: &str, why: &str| format!("not supported: the method {m:?} of Base of the class library, as {why}");
    let behavior = |m: &str, why: &str| format!("not supported: the method {m:?} of Behavior of the class library, as {why}");
    let deep = "the page tells of \"the elements in it\" and not what it does with an object of a class written in COBOL and the objects which it refers to (clbase0g, clbase0h, clbase0q, clbase1q)";
    let events = "the events are those of the classes of the GUI class library (P2CEVENT.CPY, clbase0l, clbase0o, clbase1y, clbase23, clbase24), which are not executed";
    let trace = "the page does not tell what the trace of the run-time system writes, nor where (clbase0w, clbase1z)";
    let files = "the page does not tell what it gives for a file which no class of the run has, nor whether it loads one (clbeha0a, clbeha0h)";
    // "Return False" of the methods which tell what kind of object of the GUI class library or of
    // the collections the receiver is (clbase0z to clbase1w).
    let answers_false = [
        ("clbase0z", "isBitmap"), ("clbase11", "isColor"), ("clbase13", "isCompX"), ("clbase15", "isDesktop"), ("clbase16", "isIcon"),
        ("clbase18", "isMenu"), ("clbase19", "isMenubar"), ("clbase1a", "isMenuParent"), ("clbase1e", "isPopUp"), ("clbase1f", "isPrinter"),
        ("clbase1g", "isProcessItem"), ("clbase1h", "isSequenced"), ("clbase1i", "isSubMenu"), ("clbase1w", "isDBCSCharacterArray"),
    ];
    let mut cases: Vec<(&str, String, String)> = vec![
        ("clbase05", "INVOKE A \"class\" RETURNING C\nINVOKE C \"new\" RETURNING C\nINVOKE Account \"made\" RETURNING M\nDISPLAY M".into(), "0003\n".into()),
        ("clbase0e", "INVOKE A \"copyContents\" USING B RETURNING Same".into(), unsettled("UOO045", &base("copyContents", "the page does not tell when it fails, only that it \"May return false if the objects are of different sizes\" (clbase0e)")).to_string()),
        ("clbase0g", "INVOKE A \"deepCopy\" RETURNING C".into(), unsettled("UOO132", &base("deepCopy", deep)).to_string()),
        ("clbase0h", "INVOKE A \"deepfinalize\" RETURNING C".into(), unsettled("UOO132", &base("deepfinalize", deep)).to_string()),
        ("clbase0k", "INVOKE A \"disconnectSignal\" USING X".into(), unsettled("UOO042", &base("disconnectSignal", "the page does not tell whether it disconnects every socket of the component which recognizes the signal (clbase0k)")).to_string()),
        ("clbase0l", "INVOKE A \"dispatchEvent\" USING B".into(), base("dispatchEvent", events)),
        ("clbase0m", "INVOKE A \"display\"\nDISPLAY \"|\"".into(), "an instance of the class account|\n".into()),
        ("clbase0o", "INVOKE A \"doEvent\" USING B".into(), base("doEvent", events)),
        ("clbase0q", "MOVE 2 TO K\nINVOKE A \"deepFinalizeWithDepth\" USING K RETURNING C".into(), unsettled("UOO132", &base("deepfinalizeWithDepth", deep)).to_string()),
        ("clbase0t", "INVOKE A \"equal\" USING B RETURNING Same\nDISPLAY Same\nINVOKE A \"equal\" USING A RETURNING Same\nDISPLAY Same".into(), "000\n001\n".into()),
        ("clbase0w", "INVOKE A \"getTraceLevel\" RETURNING K".into(), unsettled("UOO046", &base("getTraceLevel", trace)).to_string()),
        ("clbase0x", "INVOKE A \"hash\" RETURNING K\nINVOKE A \"hash\" RETURNING K2\nIF K = K2 DISPLAY \"same\" END-IF".into(), "same\n".into()),
        // A class method of Base (clbase07), which an instance does not understand.
        ("clbase0y", "INVOKE Account \"initializeclass\"\nDISPLAY \"class\"\nINVOKE A \"initializeclass\"".into(), "class\nan object of account does not understand \"initializeclass\", so Base stops the run".into()),
        ("clbase10", "INVOKE A \"isClass\" RETURNING Same\nDISPLAY Same\nINVOKE Account \"isClass\" RETURNING Same\nDISPLAY Same".into(), "000\n001\n".into()),
        ("clbase1c", "INVOKE A \"isMetaClass\" RETURNING Same\nDISPLAY Same\nINVOKE Account \"isMetaClass\" RETURNING Same\nDISPLAY Same".into(), "000\n001\n".into()),
        // With no texts, as "raiseException": the system exception handler of the class library.
        (
            "clbase1n",
            "MOVE 10 TO K\nSET C TO NULL\nINVOKE A \"raiseExceptionWithTextCollection\" USING K C RETURNING B".into(),
            " \nException: 10 not trapped by an instance of the class account.\nDescription: \"Collections are incompatible\" \nHit enter to terminate program.\n\
             there is nothing more to ACCEPT, which the system exception handler of the class library does after \"Hit enter to terminate program.\"".into(),
        ),
        ("clbase1q", "INVOKE A \"reallydeepfinalize\" RETURNING C".into(), unsettled("UOO132", &base("reallydeepfinalize", deep)).to_string()),
        ("clbase1u", "INVOKE A \"registerBaseMessageFile\" USING X".into(), base("registerBaseMessageFile", "the message file handler which it gives back is of a class which is not executed (clbase1u)")),
        ("clbase1v", "INVOKE A \"removeSignalDependant\" USING X".into(), unsettled("UOO043", &base("removeSignalDependant", "the page does not tell what the signal dependency list is (clbase1v)")).to_string()),
        ("clbase1y", "INVOKE A \"setEvent\" USING B".into(), base("setEvent", events)),
        ("clbase1z", "MOVE 1 TO K\nINVOKE A \"setTraceLevel\" USING K".into(), unsettled("UOO046", &base("setTraceLevel", trace)).to_string()),
        ("clbase23", "INVOKE A \"translateEvent\" USING B".into(), base("translateEvent", events)),
        ("clbase24", "INVOKE A \"translateEventToSignal\" USING B".into(), base("translateEventToSignal", events)),
        ("clbeha07", "INVOKE Account \"description\" RETURNING C\nINVOKE C \"display\"\nDISPLAY \"|\"".into(), "the class account|\n".into()),
        ("clbeha08", "INVOKE Account \"getFileName\" RETURNING C".into(), unsettled("UOO048", &behavior("getFileName", "the page does not tell of which class the object is which it gives back (clbeha08)")).to_string()),
        ("clbeha09", "INVOKE Account \"GetNumberOfObjects\" RETURNING K".into(), unsettled("UOO049", &behavior("GetNumberOfObjects", "the page does not tell which objects count, such as those which the class library makes for itself and the class objects (clbeha09)")).to_string()),
        ("clbeha0a", "INVOKE Account \"handlefromfilename\" USING X RETURNING C".into(), unsettled("UOO050", &behavior("handlefromfilename", files)).to_string()),
        ("clbeha0c", "INVOKE Account \"initializeclass\"\nDISPLAY \"done\"".into(), "done\n".into()),
        ("clbeha0d", "INVOKE Account \"isClass\" RETURNING Same\nDISPLAY Same".into(), "001\n".into()),
        ("clbeha0h", "INVOKE Account \"handlefromfilenameAndClassName\" USING X X RETURNING C".into(), unsettled("UOO050", &behavior("handlefromfilenameAndClassName", files)).to_string()),
        ("clbeha0j", "INVOKE Account \"new\" RETURNING C\nINVOKE Account \"made\" RETURNING M\nDISPLAY M".into(), "0003\n".into()),
        ("clbeha0k", "MOVE 2 TO K\nINVOKE Account \"newIndexedInstance\" USING K RETURNING C".into(), unsettled("UOO051", &behavior("newIndexedInstance", "the page does not tell how a class written in COBOL reaches the indexed part of its instances (clbeha0k)")).to_string()),
    ];
    for (page, m) in answers_false {
        cases.push((page, format!("INVOKE A {m:?} RETURNING Same\nDISPLAY Same"), "000\n".into()));
    }
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(page, statements, expected)| {
            let got = mf_run(&data, &format!("{new}{statements}"), &mf_account());
            (&got != expected).then(|| format!("{page}: {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn micro_focus_refused() {
    let program = |s: &str| mf_client(MF_DATA, s);
    let mf = Dialect::MicroFocus;
    refused(&[&program("INVOKE Other \"new\" RETURNING A")], mf, "OTHER is not a class in the CLASS-CONTROL paragraph");
    refused(&[&program("INVOKE SELF \"new\" RETURNING A")], mf, "SELF is only in an instance method");
    refused(&[&program("SET NIL TO A")], mf, "NIL cannot be changed");
    refused(&[&program("INVOKE A \"x\" ON EXCEPTION DISPLAY \"no\" END-INVOKE")], mf, "not supported: ON EXCEPTION of INVOKE");
    refused(&[&program("INITIALIZE A REPLACING OBJECT-REFERENCE BY N")], mf, "N is not an object reference, which REPLACING OBJECT-REFERENCE needs");
    let one = |head: &str, class_object: &str| mf_class(head, "", class_object, "");
    // That of Base, which has its own, is in micro_focus_with_data_of_base_pcw.
    refused(&[&one("Account INHERITS FROM Account WITH DATA", "")], mf, "not supported: WITH DATA of ACCOUNT with ACCOUNT, whose source does not come before it");
    refused(&[&one("Account INHERITS FROM Base", &mf_method("m", "", "", "INVOKE SELFCLASS \"x\""))], mf, "not supported: SELFCLASS in a class method");
}

/// [MF] The access modifiers, FINAL, OVERRIDE, SYNC, and STATIC in the CLASS-OBJECT paragraph change nothing in a correct program
/// (HRLHLHPDFX06): they tell who may invoke or override a method, and a method is found by its name from the class of the
/// object on. The method which overrides is executed, also from a method of the superclass, and SUPER has the one overridden.
#[test]
fn micro_focus_method_modifiers_which_change_nothing_hrlhlhpdfx06() {
    let expected = "count 2\npublic\nprivate\ninternal\nprotected\nboth\nfinal\nsavings\naccount\n";
    assert_eq!(outcome_in(&[&free_fixture("oo-method-modifiers-mf")], Dialect::MicroFocus), expected);
}

/// [MF] `C::N` and `N OF C` in a method of the class C are its STATIC item (HRLHLHCPRO01U992), of which there is one for all
/// invocations, or its constant of level 78, "always implicitly static" (GUID-AD6B1202): `type-specifier::member-name`
/// (GUID-CF8F85BD). The item of the method with the same name is another one.
#[test]
fn micro_focus_static_item_by_its_class_guid_cf8f85bd() {
    let source = free_fixture("oo-static-item-mf");
    let expected = "local 9, of the class 1\nwith OF 2\nlevel 78 5\nlocal 9, of the class 2\nwith OF 3\nlevel 78 5\n";
    assert_eq!(outcome_in(&[&source], Dialect::MicroFocus), expected);
    let changed = source.replace("MOVE BANK::N TO K", "MOVE TYPE BANK::N TO K");
    assert_ne!(changed, source);
    assert_eq!(outcome_in(&[&changed], Dialect::MicroFocus), expected);
    // After the name of a class a literal is only shown for a method (docs/evidence/README.md).
    for form in ["BANK::\"N\"", "TYPE BANK::\"N\""] {
        refused(&[&source.replace("MOVE BANK::N TO K", &format!("MOVE {form} TO K"))], Dialect::MicroFocus, &format!("not supported: {form}"));
    }
    // C has to be in the CLASS-CONTROL paragraph also in the class itself.
    let undeclared = source.replace("     BANK IS CLASS \"bank\"\n", "");
    assert_ne!(undeclared, source);
    refused(&[&undeclared], Dialect::MicroFocus, "BANK is not a class in the CLASS-CONTROL paragraph");
    let table = source.replace("78 M VALUE 5.", "01 G STATIC.\n03 T PIC 9 OCCURS 3 VALUE 7.\n78 M VALUE 5.").replace("MOVE BANK::N TO K", "MOVE BANK::T(2) TO K");
    let expected = "local 9, of the class 7\nwith OF 2\nlevel 78 5\nlocal 9, of the class 7\nwith OF 3\nlevel 78 5\n";
    assert_eq!(outcome_in(&[&table], Dialect::MicroFocus), expected);
    // Forms which no page has after the name of a class (docs/evidence/README.md): GUID-CF8F85BD has `[offset:length]` alone, and a
    // condition-name after `::` is only shown with the name of its item (OwYk6qVkCsqGtjdp2nZbLA of Visual COBOL 12.0).
    let condition = source.replace("01 N PIC 9 VALUE 1 STATIC.", "01 N PIC 9 VALUE 1 STATIC.\n88 C1 VALUE 1.");
    assert_ne!(condition, source);
    for (from, told) in [
        ("MOVE BANK::N(1:1) TO K", "not supported: a reference modifier after N with SELF or the name of a class"),
        ("MOVE N OF BANK (1:1) TO K", "not supported: a reference modifier after N with SELF or the name of a class"),
        ("IF BANK::C1 DISPLAY 1 END-IF", "not supported: the condition-name C1 after SELF or the name of a class"),
        ("IF C1 OF BANK DISPLAY 1 END-IF", "not supported: the condition-name C1 after SELF or the name of a class"),
        ("SET BANK::C1 TO TRUE", "not supported: the condition-name C1 after SELF or the name of a class"),
    ] {
        refused(&[&condition.replace("MOVE BANK::N TO K", from)], Dialect::MicroFocus, told);
    }
    // The same without the name of the class.
    let plain = condition.replace("MOVE BANK::N TO K", "MOVE 0 TO K IF C1 MOVE 1 TO K END-IF");
    assert_eq!(outcome_in(&[&plain], Dialect::MicroFocus), "local 9, of the class 1\nwith OF 2\nlevel 78 5\nlocal 9, of the class 0\nwith OF 3\nlevel 78 5\n");
}

/// [MF] The STATIC item by TYPE and the name of the class and with a subscript, which the page has for items defined with
/// OCCURS (GUID-CF8F85BD, HRLHLHCPRO01U992), and the items of the object by SELF, also as a literal, where the method has items
/// of the same names (GUID-C5989ABA). A subscript in square brackets, which counts from 0 (GUID-FB81E549), a property, and the
/// forms which no page has after SELF or the name of a class (docs/evidence/README.md) are refused.
#[test]
fn micro_focus_static_item_by_type_and_with_subscripts_guid_cf8f85bd() {
    let mf = Dialect::MicroFocus;
    let source = free_fixture("oo-type-static-mf");
    let expected = "type 1 local 9\ncondition\ntwo\ncomputed 8\nelement 4 56\nall 0456\ngroup 37\npart bcd\n\
                    object 22 method 98\nas a literal 2\nobject 34 method 98\nas a literal 3\nthree\nobject 22 method 98\nas a literal 2\n";
    assert_eq!(outcome_in(&[&source], mf), expected);
    for (from, to, told) in [
        ("MOVE BANK::T(I) TO K", "MOVE BANK::T[1] TO K", "not supported: BANK::T[1]"),
        ("MOVE BANK::T(I) TO K", "MOVE SELF::Z TO K", "not supported: SELF::Z"),
        ("S(2:3)", "TYPE BANK::S(2:3)", "not supported: a reference modifier after S with SELF or the name of a class"),
        ("IF C1 DISPLAY \"condition\"", "IF TYPE BANK::C1 DISPLAY \"condition\"", "not supported: the condition-name C1 after SELF or the name of a class"),
        ("SELF::N SELF::T(2)", "SELF::N(1:1) SELF::T(2)", "not supported: a reference modifier after N with SELF or the name of a class"),
        ("IF C1 DISPLAY \"three\"", "IF SELF::C1 DISPLAY \"three\"", "not supported: the condition-name C1 after SELF or the name of a class"),
        ("MOVE BANK::T(I) TO K", "MOVE TYPE BANK::\"rate\" TO K", "not supported: TYPE BANK::\"rate\""),
    ] {
        assert_eq!(source.matches(from).count(), 1, "{from}");
        refused(&[&source.replace(from, to)], mf, told);
    }
}

/// [MF] The STATIC item of another class of the source, PUBLIC (GUID-1DFADC8F), is not executed yet: refused before anything
/// runs, in a program and in a class.
#[test]
fn micro_focus_static_item_of_another_class_refused_guid_1dfadc8f() {
    for form in ["D::N", "N OF D", "TYPE D::N"] {
        let source = format!(
            "CLASS-ID. D INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    D IS CLASS \"d\"\n    Base IS CLASS \"base\".\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9 VALUE 1 STATIC PUBLIC.\nEND CLASS D.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. MAINP.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\n\
             CLASS-CONTROL.\n    D IS CLASS \"d\".\nPROCEDURE DIVISION.\n    DISPLAY {form}\n    STOP RUN.\nEND PROGRAM MAINP.\n"
        );
        refused(&[&source], Dialect::MicroFocus, "not supported: N, which belongs to another program");
        // Without a word it is PRIVATE.
        let told = if form == "TYPE D::N" { "not supported: TYPE D::N" } else { "not supported: N here" };
        for private in ["STATIC", "STATIC PRIVATE"] {
            refused(&[&source.replace("STATIC PUBLIC", private)], Dialect::MicroFocus, told);
        }
    }
}

/// [MF] `C::N` where the class has a method N in its CLASS-OBJECT paragraph (HRLHLHPDFX06) is not its STATIC item N, also in a
/// method of the OBJECT paragraph; which of the two it is is not guessed. The data of the CLASS-OBJECT paragraph, of which a
/// class which inherits has its own, is not named by the class either: without its name it is that of the class which got the message.
#[test]
fn micro_focus_static_item_which_is_not_the_one_of_the_class_guid_cf8f85bd() {
    let mf = Dialect::MicroFocus;
    let source = |storage: &str, class_data: &str, class_method: &str, value: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAINP.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    BANK IS CLASS \"bank\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    DISPLAY \"begin\"\n\
             \x20   INVOKE BANK \"new\" RETURNING A\n    INVOKE A \"show\"\n    INVOKE BANK \"rate\"\n    STOP RUN.\nEND PROGRAM MAINP.\n\
             CLASS-ID. BANK INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    BANK IS CLASS \"bank\"\n    Base IS CLASS \"base\".\n\
             {storage}CLASS-OBJECT.\n{class_data}METHOD-ID. \"rate\".\nLOCAL-STORAGE SECTION.\n01 K PIC 9.\nPROCEDURE DIVISION.\n    {class_method}\n\
             \x20   DISPLAY \"rate \" K\n    EXIT METHOD.\nEND METHOD \"rate\".\nEND CLASS-OBJECT.\nOBJECT.\nMETHOD-ID. \"show\".\nLOCAL-STORAGE SECTION.\n\
             01 K PIC 9.\nPROCEDURE DIVISION.\n    MOVE {value} TO K\n    DISPLAY \"show \" K\n    EXIT METHOD.\nEND METHOD \"show\".\nEND OBJECT.\nEND CLASS BANK.\n"
        )
    };
    let storage = "WORKING-STORAGE SECTION.\n01 RATE PIC 9 VALUE 3 STATIC.\n01 N PIC 9 VALUE 4 STATIC.\n";
    let six = "MOVE 6 TO K";
    assert_eq!(outcome_in(&[&source(storage, "", six, "BANK::N")], mf), "begin\nshow 4\nrate 6\n");
    assert_eq!(outcome_in(&[&source(storage, "", six, "RATE")], mf), "begin\nshow 3\nrate 6\n");
    refused(&[&source(storage, "", six, "BANK::RATE")], mf, "not supported: RATE here");
    refused(&[&source(storage, "", six, "RATE OF BANK")], mf, "not supported: RATE here");
    let class_data = "OBJECT-STORAGE SECTION.\n01 C PIC 9 VALUE 7.\n";
    assert_eq!(outcome_in(&[&source("", class_data, "MOVE C TO K", "1")], mf), "begin\nshow 1\nrate 7\n");
    for form in ["BANK::C", "C OF BANK"] {
        refused(&[&source("", class_data, &format!("MOVE {form} TO K"), "1")], mf, "not supported: C by the name of its class");
    }
    // STATIC in the OBJECT paragraph.
    let of_object = source("", "", six, "BANK::O").replace("OBJECT.\nMETHOD-ID.", "OBJECT.\nOBJECT-STORAGE SECTION.\n01 O PIC 9 VALUE 7 STATIC.\nMETHOD-ID.");
    assert!(of_object.contains("01 O PIC 9"));
    refused(&[&of_object], mf, "not supported: O by the name of its class");
}

/// [MF] The point UDT065: STATIC on an item of which each object (HRLHLHPDF305) or each call (HRLHLHPDF306, HRLHLHPDFX02) has a copy
/// of its own. No page has the word there. Refused before anything runs by default and with `measured`; with `unguaranteed` the
/// copies stay. The items of the class and of a program without INITIAL are one anyway and are not asked for.
#[test]
fn micro_focus_static_on_items_with_copies_udt065_hrlhlhpdf305_hrlhlhpdf306_hrlhlhpdfx02() {
    let source: String = free_fixture("oo-static-copies-mf").lines().map(|l| format!("{}\n", l.strip_prefix(' ').unwrap_or(l))).collect();
    let shows = "object 2 method 2 class 2\nobject 3 method 2 class 3\nobject 2 method 2 class 4\nlocal 2\nlocal 2\ninitial 2\ninitial 2\none 2\none 3\n";
    let at = |source: &str, level: Option<&str>| {
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        level.iter().for_each(|l| rules.unspecified.take(l).unwrap());
        lowered_by(&[source], Dialect::MicroFocus, rules.into())
    };
    let told = |level: Option<&str>, source: &str, expected: &[String]| {
        let wrong = at(source, level).err().unwrap_or_else(|| panic!("{level:?} accepts it: {source}"));
        assert!(expected.iter().all(|text| wrong.contains(text)) && wrong.matches("(UDT065 ").count() == expected.len(), "{level:?}: {wrong}\n{source}");
    };
    let of = |name: &str, place: &str| format!("not supported: STATIC of {name} in {place}: no page tells whether there is then one item for all (UDT065 ");
    let object = |name: &str| of(name, "the OBJECT paragraph, where each object has a copy of its own (HRLHLHPDF305)");
    let local = |name: &str| of(name, "local storage, of which each call has a copy of its own (HRLHLHPDF306)");
    let initial = |name: &str| of(name, "a program with INITIAL, whose items each call finds in their initial state (HRLHLHPDFX02)");
    for level in [None, Some("UDT065=measured")] {
        told(level, &source, &[object("N"), local("K"), local("L"), initial("I")]);
    }
    assert_eq!(outcome_of(&at(&source, Some("UDT065=unguaranteed")).unwrap(), ""), shows);
    // Without the word nothing is asked, and the copies are the same.
    let plain = ["N", "K", "L", "I"].iter().fold(source, |s, name| {
        let with = format!("01 {name} PIC 9 VALUE 1 STATIC.");
        assert!(s.contains(&with));
        s.replace(&with, &with.replace(" STATIC", ""))
    });
    assert_eq!(outcome_of(&at(&plain, None).unwrap(), ""), shows);

    // The other forms of an item of the object, also one which nothing uses.
    let item = "01 N PIC 9 VALUE 1.";
    assert!(plain.contains(item));
    for (name, with) in [
        ("G", "01 G STATIC.\n   05 N PIC 9 VALUE 1."),
        ("N OF G", "01 G.\n   05 N PIC 9 VALUE 1 STATIC."),
        ("N", "77 N PIC 9 VALUE 1 STATIC."),
        ("N", "01 N PIC 9 VALUE 1 STATIC.\n   88 BIG VALUE 9."),
        ("X", "01 N PIC 9 VALUE 1.\n01 X PIC 9 STATIC."),
    ] {
        told(None, &plain.replace(item, with), &[object(name)]);
    }
    // A class which inherits it.
    let heir = "CLASS-ID. SAVE INHERITS FROM BANK.\nOBJECT SECTION.\nCLASS-CONTROL.\n    SAVE IS CLASS \"save\"\n    BANK IS CLASS \"bank\".\nOBJECT.\nEND OBJECT.\nEND CLASS SAVE.\n";
    told(None, &(plain.replace(item, "01 N PIC 9 VALUE 1 STATIC.") + heir), &[object("N")]);
    // The WORKING-STORAGE of an object and of a method: object and local storage with OOCTRL(+W), one item with OOCTRL(-W).
    let (stored, kept) = ("OBJECT-STORAGE SECTION.\n01 N PIC 9 VALUE 1.", "LOCAL-STORAGE SECTION.\n01 K PIC 9 VALUE 1.");
    assert!(plain.contains(stored) && plain.contains(kept));
    let working = plain.replace(stored, "WORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 1 STATIC.").replace(kept, "WORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 1 STATIC.");
    told(None, &format!("$SET OOCTRL(+W)\n{working}"), &[object("N"), local("K")]);
    let got = outcome_of(&at(&format!("$SET OOCTRL(-W)\n{working}"), None).unwrap(), "");
    assert!(got.starts_with("object 2 method 2 class 2\nobject 3 method 3 class 3\nobject 4 method 4 class 4\n"), "{got}");
    // A program contained in one with INITIAL is in its initial state too.
    let contained = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER IS INITIAL.\nPROCEDURE DIVISION.\n    CALL \"INNER\"\n    STOP RUN.\n\
                     IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC 9 VALUE 1 STATIC.\n\
                     PROCEDURE DIVISION.\n    DISPLAY Q\n    EXIT PROGRAM.\nEND PROGRAM INNER.\nEND PROGRAM OUTER.\n";
    told(None, contained, &[initial("Q")]);
    assert_eq!(outcome_of(&at(&contained.replace(" IS INITIAL", ""), None).unwrap(), ""), "1\n");
    // The user guide has the message and the setting.
    for page in [include_str!("../../../docs/using/methods.md"), include_str!("../../../docs/zh/using/methods.md"), include_str!("../../../docs/ja/using/methods.md")] {
        assert!(page.contains("no page tells whether there is then one item for all") && page.contains("UDT065=unguaranteed"));
    }
}

/// [MF] ABSTRACT methods, with an empty PROCEDURE DIVISION or none, which classes between and below override, in any case of
/// the name; SYNC; GET PROPERTY and SET PROPERTY, whose methods are named "GET" and "SET" and the name of the property in upper
/// case (general rule 1); and methods whose own names are "static", SYNC and GET, which are no phrases (HRLHLHPDFX06).
#[test]
fn micro_focus_abstract_methods_and_properties_hrlhlhpdfx06() {
    let expected = "side 07\nshape\narea of 07\ncorners\nnamed static\nnamed SYNC\nnamed GET\n";
    assert_eq!(outcome_in(&[&free_fixture("oo-method-abstract-mf")], Dialect::MicroFocus), expected);
}

/// [MF] An ABSTRACT method "must be overridden in every derived class that is not itself ABSTRACT", its class has ABSTRACT too,
/// and it is not in the CLASS-OBJECT paragraph (HRLHLHPDFX06): refused before anything runs. A class extension overrides
/// nothing.
#[test]
fn micro_focus_abstract_methods_refused_hrlhlhpdfx06() {
    let mf = Dialect::MicroFocus;
    let shared = free_fixture("oo-method-abstract-mf");
    let changed = |from: &str, to: &str| {
        assert_eq!(shared.matches(from).count(), 1, "{from}");
        shared.replace(from, to)
    };
    let inherited = "the class SQUARE has no method \"area\", while that of SHAPE, which it inherits, is ABSTRACT and \"must be overridden in every derived class that is not itself ABSTRACT\" (HRLHLHPDFX06)";
    let without = changed("METHOD-ID. \"AREA\" OVERRIDE.", "METHOD-ID. \"surface\".").replace("END METHOD \"AREA\".", "END METHOD.");
    refused_ignoring_case(&[&without], inherited);
    let extension = "CLASS-ID. More EXTEND Square.\nOBJECT SECTION.\nCLASS-CONTROL.\n    More IS CLASS \"more\"\n    Square IS CLASS \"square\".\n\
                     OBJECT.\nMETHOD-ID. \"area\".\nPROCEDURE DIVISION.\n    EXIT METHOD.\nEND METHOD \"area\".\nEND OBJECT.\nEND CLASS More.\n";
    refused_ignoring_case(&[&without, extension], inherited);
    // An ABSTRACT method of a class extension, with a PROCEDURE DIVISION or without, also where the class has one of the name.
    for method in ["METHOD-ID. \"more\" ABSTRACT.\nEND METHOD \"more\".\n", "METHOD-ID. \"area\" IS ABSTRACT.\nPROCEDURE DIVISION.\nEND METHOD \"area\".\n"] {
        let (head, _) = extension.split_once("METHOD-ID.").unwrap();
        let extension = format!("{head}{method}END OBJECT.\nEND CLASS More.\n");
        let name = method.split('"').nth(1).unwrap();
        refused_ignoring_case(&[&shared, &extension], &format!("not supported: ABSTRACT of the method \"{name}\" in the class extension MORE, "));
    }
    // The user guide has these messages, and that check does not tell them.
    for page in [include_str!("../../../docs/using/methods.md"), include_str!("../../../docs/zh/using/methods.md"), include_str!("../../../docs/ja/using/methods.md")] {
        for message in ["`the class … has no method …, while that of …, which it inherits, is ABSTRACT …`", "`the class … has the ABSTRACT method … and is not ABSTRACT itself …`", "`not supported: ABSTRACT of the method … in the class extension …`", "`check`"] {
            assert!(page.contains(message), "{message}");
        }
    }
    // The class between is no longer ABSTRACT, and has none for "area" either.
    let between = changed("CLASS-ID. Polygon IS ABSTRACT", "CLASS-ID. Polygon");
    refused_ignoring_case(&[&between], "the class POLYGON has no method \"area\", while that of SHAPE");
    // Those of the classes in sources of their own, in any order.
    let (client, classes) = shared.split_once("CLASS-ID. Shape").unwrap();
    let (shape, rest) = classes.split_once("CLASS-ID. Polygon").unwrap();
    let (polygon, square) = rest.split_once("CLASS-ID. Square").unwrap();
    let [shape, polygon, square] = [format!("CLASS-ID. Shape{shape}"), format!("CLASS-ID. Polygon{polygon}"), format!("CLASS-ID. Square{square}")];
    assert!(outcome_in(&[client, &square, &polygon, &shape], mf).starts_with("side 07\n"));
    let square = square.replace("\"AREA\"", "\"surface\"");
    refused_ignoring_case(&[client, &square, &polygon, &shape], inherited);
    // A superclass which is not among the sources is not checked.
    assert!(lowered(&[client, &square, &polygon], mf).is_ok());
    let own = changed("CLASS-ID. Shape IS ABSTRACT", "CLASS-ID. Shape");
    refused_ignoring_case(&[&own], "the class SHAPE has the ABSTRACT method \"area\" and is not ABSTRACT itself, while \"the ABSTRACT phrase must also be specified in the CLASS-ID paragraph of the containing class\" (HRLHLHPDFX06)");
    let class = mf_class("Account IS ABSTRACT INHERITS FROM Base", "", &mf_method("m", "", "", "CONTINUE").replace("METHOD-ID. \"m\".", "METHOD-ID. \"m\" ABSTRACT."), "");
    refused(&[&mf_client(MF_DATA, "DISPLAY \"runs\""), &class], mf, "ABSTRACT of a method in the CLASS-OBJECT paragraph, while it \"must not be specified in a static method\" (HRLHLHPDFX06)");
    // Any other method needs its PROCEDURE DIVISION.
    refused_ignoring_case(&[&changed("METHOD-ID. \"area\" IS ABSTRACT.", "METHOD-ID. \"area\".")], "has no PROCEDURE DIVISION");
}

/// [MF] That these are refused with a message which has `expected`, in any case, as the words of the source keep theirs.
#[track_caller]
fn refused_ignoring_case(sources: &[&str], expected: &str) {
    let wrong = lowered(sources, Dialect::MicroFocus).err().unwrap_or_else(|| panic!("accepted: {}", sources.join("\n")));
    assert!(wrong.to_uppercase().contains(&expected.to_uppercase()), "{wrong}\n{}", sources.join("\n"));
}

/// [MF] The headers of the methods with GET PROPERTY and SET PROPERTY (HRLHLHPDFX06): one gives the value back and takes
/// nothing, the other takes it and gives nothing back.
#[test]
fn micro_focus_property_methods_refused_hrlhlhpdfx06() {
    let start = mf_client(MF_DATA, "DISPLAY \"runs\"");
    let data = "LINKAGE SECTION.\n01 L PIC 9.\n01 K PIC 9.";
    for (phrase, header, expected) in [
        ("GET PROPERTY Size1", "", "a method with GET PROPERTY has no USING and has RETURNING"),
        ("GET PROPERTY Size1", " USING L RETURNING K", "a method with GET PROPERTY has no USING and has RETURNING"),
        ("SET PROPERTY Size1", "", "a method with SET PROPERTY has one parameter after USING and no RETURNING"),
        ("SET PROPERTY Size1", " USING L K", "a method with SET PROPERTY has one parameter after USING and no RETURNING"),
        ("SET PROPERTY Size1", " USING L RETURNING K", "a method with SET PROPERTY has one parameter after USING and no RETURNING"),
        ("GET PROPERTY Size1 AS \"size\"", " RETURNING L", "not supported: METHOD-ID"),
    ] {
        let method = mf_method("m", data, header, "CONTINUE").replace("METHOD-ID. \"m\".", &format!("METHOD-ID. {phrase}.")).replace("END METHOD \"m\".", "END METHOD.");
        refused(&[&start, &mf_class("Account INHERITS FROM Base", "", "", &method)], Dialect::MicroFocus, expected);
    }
}

/// [MF] The point UDT058: a method with the name of a PRIVATE one of a class above, in any case (HRLHLHPDFX06). Refused before
/// anything runs by default and with `measured`; with `unguaranteed` the one of the class of the object is executed, with a
/// notice.
#[test]
fn micro_focus_private_method_of_the_same_name_udt058_hrlhlhpdfx06() {
    let source = free_fixture("oo-method-private-mf");
    let at = |source: &str, level: Option<&str>| {
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        level.iter().for_each(|l| rules.unspecified.take(l).unwrap());
        lowered_by(&[source], Dialect::MicroFocus, rules.into())
    };
    for level in [None, Some("UDT058=measured")] {
        let wrong = at(&source, level).err().unwrap_or_else(|| panic!("{level:?} accepts it"));
        assert!(wrong.contains("has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there (HRLHLHPDFX06) (UDT058 "), "{level:?}: {wrong}");
        // OVERRIDE does not tell it either.
        let wrong = at(&source.replace("METHOD-ID. \"Own\".", "METHOD-ID. \"Own\" OVERRIDE."), level).err().unwrap();
        assert!(wrong.contains("(UDT058 "), "{level:?}: {wrong}");
    }
    // The user guide has the message and the setting.
    for page in [include_str!("../../../docs/using/methods.md"), include_str!("../../../docs/zh/using/methods.md"), include_str!("../../../docs/ja/using/methods.md")] {
        assert!(page.contains("has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there") && page.contains("--unspecified UDT058=unguaranteed"));
    }
    let programs = at(&source, Some("UDT058=unguaranteed")).unwrap();
    assert_eq!(outcome_of(&programs, ""), "started\nown of account\nown of savings\n");
    // Neither another name nor one which is not PRIVATE asks for the point.
    for (from, to) in [("METHOD-ID. \"Own\".", "METHOD-ID. \"other\"."), ("METHOD-ID. \"own\" IS PRIVATE.", "METHOD-ID. \"own\" IS PROTECTED.")] {
        assert!(source.contains(from));
        assert!(at(&source.replace(from, to).replace("END METHOD \"Own\".", "END METHOD."), None).is_ok(), "{to}");
    }
}

/// [MF] Why SYNC of a method changes nothing: a program has one thread. START of a thread (HRLHLHPDFC05) is refused before
/// anything runs, and CBL_THREAD_CREATE (HRCLRHCALL4I) is a routine of the library which is not there, so that the run ends at its CALL; ThreadedCallback is in the tests of its pages. The SYNC statement
/// is refused.
#[test]
fn micro_focus_starts_no_threads_hrlhlhpdfc05() {
    let mf = Dialect::MicroFocus;
    let class = mf_class("Account INHERITS FROM Base", "", "", &mf_method("m", "", "", "CONTINUE"));
    refused(&[&mf_client(MF_DATA, "DISPLAY \"runs\"\nSTART \"WORKER\""), &class], mf, "not supported: START");
    refused(&[&mf_client(MF_DATA, "SYNC ON A\n    DISPLAY \"runs\"\nEND-SYNC"), &class], mf, "not supported: SYNC");
    let outcome = outcome_in(&[&mf_client(MF_DATA, "CALL \"CBL_THREAD_CREATE\" USING M"), &class], mf);
    assert!(outcome.starts_with("not supported: CALL \"CBL_THREAD_CREATE\", a routine of the Micro Focus library (HRCLRHCALL4I,"), "{outcome}");
}

/// The phrases of METHOD-ID which are refused, each with the first words of its message.
const MF_METHOD_PHRASES: [(&str, &str); 7] = [
    ("\"m\" STATIC", "not supported: STATIC of a method in the OBJECT paragraph"),
    ("\"m\" EXTENSION", "not supported: EXTENSION of a method"),
    ("\"m\" STATIC EXTENSION", "not supported: STATIC of a method in the OBJECT paragraph"),
    ("\"m\" REDEFINE", "not supported: REDEFINE of a method"),
    ("\"m\" ASYNC", "not supported: ASYNC of a method"),
    ("\"m\" ASYNC-VALUE", "not supported: ASYNC-VALUE of a method"),
    ("\"m\" PUBLIC ASYNC-VOID", "not supported: ASYNC-VOID of a method"),
];

/// [MF] The phrases of METHOD-ID which change what a method does, or how it is found, are refused before anything runs, with
/// the name of the phrase and the page (HRLHLHPDFX06; ASYNC, L~sgAzfTLui2B4yRxcgBDA of Visual COBOL 12.0). The user guide has each message.
#[test]
fn micro_focus_method_modifiers_refused_hrlhlhpdfx06() {
    let pages = [include_str!("../../../docs/using/methods.md"), include_str!("../../../docs/zh/using/methods.md"), include_str!("../../../docs/ja/using/methods.md")];
    let start = mf_client(MF_DATA, "DISPLAY \"runs\"");
    for (phrase, expected) in MF_METHOD_PHRASES {
        let method = format!("METHOD-ID. {phrase}.\nPROCEDURE DIVISION.\n    DISPLAY \"in the method\"\n    EXIT METHOD.\nEND METHOD.\n");
        let class = mf_class("Account INHERITS FROM Base", "", "", &method);
        refused(&[&start, &class], Dialect::MicroFocus, expected);
        let page = if phrase.contains("ASYNC") { "(L~sgAzfTLui2B4yRxcgBDA of Visual COBOL 12.0)" } else { "(HRLHLHPDFX06)" };
        refused(&[&start, &class], Dialect::MicroFocus, page);
        assert!(pages.iter().all(|p| p.contains(&expected.replace("not supported: ", "`not supported: "))), "{expected}");
    }
    // A phrase which the grammar takes in any of these headers, but which the page of METHOD-ID does not have.
    let method = mf_method("m", "", "", "CONTINUE").replace("METHOD-ID. \"m\".", "METHOD-ID. \"m\" PARTIAL.");
    refused(&[&start, &mf_class("Account INHERITS FROM Base", "", "", &method)], Dialect::MicroFocus, "not supported: PARTIAL in METHOD-ID");
    // In the CLASS-OBJECT paragraph STATIC says what the method is anyway; EXTENSION stays refused.
    let class = |phrase: &str| mf_class("Account INHERITS FROM Base", "", &mf_method("m", "", "", "DISPLAY \"in the method\"").replace("METHOD-ID. \"m\".", &format!("METHOD-ID. \"m\" {phrase}.")), "");
    let client = mf_client(MF_DATA, "INVOKE Account \"m\"");
    assert_eq!(outcome_in(&[&client, &class("STATIC")], Dialect::MicroFocus), "in the method\n");
    refused(&[&client, &class("EXTENSION")], Dialect::MicroFocus, "not supported: EXTENSION of a method");
    refused(&[&client, &class("STATIC EXTENSION")], Dialect::MicroFocus, "not supported: EXTENSION of a method");
}

/// The examples of docs/using/methods.md, the same in the three languages: the class with STATIC in the OBJECT paragraph is
/// refused, and the one with the method in the CLASS-OBJECT paragraph runs (HRLHLHPDFX06). So for the class with an operator and
/// the one without it (HRLHLHPDFX11).
#[test]
fn example_of_the_user_guide_on_methods_hrlhlhpdfx06() {
    let examples = |page: &str| -> Vec<String> {
        let page = page.replace("\r\n", "\n");
        page.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect()
    };
    let english = examples(include_str!("../../../docs/using/methods.md"));
    assert_eq!(english, examples(include_str!("../../../docs/zh/using/methods.md")));
    assert_eq!(english, examples(include_str!("../../../docs/ja/using/methods.md")));
    let [before, after, of_class, with_operator, without_operator] = english.as_slice() else { panic!("{english:?}") };
    let client = mf_client(MF_DATA, "INVOKE Account \"rate\" RETURNING M\nDISPLAY M");
    // A STATIC item and a constant named by the class (HRLHLHCLANU911, GUID-CF8F85BD).
    assert_eq!(outcome_in(&[&client, of_class], Dialect::MicroFocus), "0035\n");
    refused(&[&client, before], Dialect::MicroFocus, "not supported: STATIC of a method in the OBJECT paragraph");
    assert_eq!(outcome_in(&[&client, after], Dialect::MicroFocus), "0003\n");
    let sum = |result: &str| mf_client("01 M PIC 9(4) VALUE 20.\n01 K PIC 9(4) VALUE 15.\n01 R PIC 9(4).", &format!("INVOKE Account \"sum\" USING M K RETURNING {result}\nDISPLAY {result}"));
    let client = sum("R");
    refused(&[&client, with_operator], Dialect::MicroFocus, "not supported: OPERATOR-ID +, as only managed COBOL has operators");
    assert_eq!(outcome_in(&[&client, without_operator], Dialect::MicroFocus), "0035\n");
    // One item for a parameter and the result: "The results are unpredictable if you send a message and use the same variable
    // for sending a parameter and returning a result" (opusob of Server Express 2.0 and 4.0 SP2).
    let client = sum("M");
    reached(&outcome_in(&[&client, without_operator], Dialect::MicroFocus), "URR061", "ADD with A and C, which share storage");
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("URR061=unguaranteed").unwrap();
    assert_eq!(outcome_of(&lowered_by(&[&client, without_operator], Dialect::MicroFocus, rules.into()).unwrap(), ""), "0035\n");
}

/// [MF] What a program displays with this class.
fn mf_run(data: &str, statements: &str, class: &str) -> String {
    outcome_in(&[&mf_client(data, statements), class], Dialect::MicroFocus)
}

#[test]
fn micro_focus_arguments_nil_and_initialize() {
    // BY VALUE and BY CONTENT are for any object reference for Micro Focus, unlike ISO2002, and so
    // is the name of the method in an item (13.1.13 of lrpdf9); SELF can be an argument.
    let object = [
        mf_method("add", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " USING BY VALUE L", "ADD L TO Total"),
        mf_method("spoil", "LINKAGE SECTION.\n01 L PIC X(3).", " USING L", "MOVE \"bad\" TO L"),
        mf_method("total", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " RETURNING L", "MOVE Total TO L"),
        mf_method("same", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.\n01 R PIC X COMP-5.", " USING L RETURNING R", "INVOKE L \"equal\" USING SELF RETURNING R"),
        mf_method("doesNotUnderstand", "", "", "DISPLAY \"not understood\""),
    ];
    let class = mf_class("Account INHERITS FROM Base", "", "", &format!("OBJECT-STORAGE SECTION.\n01 Total PIC S9(9) COMP-5 VALUE 0.\n{}", object.concat()));
    let data = "01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 V PIC S9(9) COMP-5 VALUE 5.\n01 T PIC S9(9) COMP-5.\n\
                01 X PIC X(3) VALUE \"ok\".\n01 M PIC X(10) VALUE \"total\".\n01 R PIC X COMP-5.\n\
                01 G.\n  05 GR OBJECT REFERENCE.\n  05 GX PIC X(2) VALUE \"gx\".";
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE A \"add\" USING BY VALUE V\nINVOKE A \"add\" USING BY VALUE V\nINVOKE A M RETURNING T\nDISPLAY T\n\
                      INVOKE A \"spoil\" USING BY CONTENT X\nDISPLAY X\nINVOKE A \"spoil\" USING X\nDISPLAY X\n\
                      INVOKE A \"same\" USING A RETURNING R\nDISPLAY R\n\
                      INVOKE A \"what\"\nINVOKE A \"what\" USING X\n\
                      SET B TO NIL\nIF B = NIL DISPLAY \"nil\" END-IF\nINVOKE A \"equal\" USING NIL RETURNING R\nDISPLAY R\n\
                      INITIALIZE G REPLACING OBJECT-REFERENCE BY A\nIF GR = A DISPLAY GX END-IF\n\
                      INITIALIZE G\nIF GR = NULL DISPLAY \"[\" GX \"]\" END-IF\n\
                      SET B TO A\nINITIALIZE B\nIF B = NULL DISPLAY \"initialized\" END-IF\n\
                      INVOKE NIL \"equal\" USING B RETURNING R\nDISPLAY R\nINVOKE NIL \"Equal\" USING A RETURNING R\nDISPLAY R\n\
                      SET B TO A\nINVOKE NIL \"shallowCopy\" RETURNING B\nIF B = NULL DISPLAY \"copy\" END-IF\nINVOKE NIL \"display\"";
    assert_eq!(
        mf_run(data, statements, &class),
        "+0000000010\nok \nbad\n001\nnot understood\nnot understood\nnil\n000\ngx\n[  ]\ninitialized\n\
         001\n000\ncopy\nnil"
    );
    // What "doesNotUnderstand" gets, the manual does not tell.
    assert_eq!(
        mf_run(data, "INVOKE Account \"new\" RETURNING A\nINVOKE A \"what\" RETURNING T", &class),
        unsettled("UOO003", "not supported: \"what\", which an object of account does not understand, with T after RETURNING, as the manual does not tell what it gets after \"doesNotUnderstand\"")
    );
}

/// [MF] INITIALIZE of an object reference up to level 11, where lrpdf9 names index and pointer items as not affected and not
/// object references: UDI072, for the item and a group with it; accepted it stays. REPLACING of another category does not come to it.
#[test]
fn micro_focus_initialize_objects_up_to_level_11_udi072_lrpdf9() {
    let class = mf_class("Account INHERITS FROM Base", "", "", "");
    let data = "01 A OBJECT REFERENCE.\n01 G.\n  05 GR OBJECT REFERENCE.\n  05 GX PIC X(2) VALUE \"gx\".";
    let program = |statement: &str| mf_client(data, &format!("INVOKE Account \"new\" RETURNING A\nSET GR TO A\n{statement}\nIF GR = A DISPLAY \"kept \" GX END-IF"));
    let by = |statement: &str, syntax: &str, level: &str| {
        let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
        rules.unspecified.take(level).unwrap();
        lowered_by(&[&program(statement), &class], Dialect::MicroFocus, rules.into())
    };
    for syntax in ["MF:SX-2.2", "MF:NE-3.0", "MF:OC-4.1"] {
        for (statement, item, accepted) in [("INITIALIZE A", "A", "kept gx\n"), ("INITIALIZE G", "G", "kept   \n")] {
            for level in ["refuse", "measured"] {
                let wrong = by(statement, syntax, level).err().unwrap_or_else(|| panic!("{syntax} accepts {statement}"));
                let expected = format!("not supported: INITIALIZE of {item}, which is or has an object reference, as the books up to level 11 do not tell whether it sets it (lrpdf9) (UDI072 unspecified.directives.initialize-objects-up-to-level-11, unknown: ");
                assert!(wrong.contains(&expected), "{syntax} {level}: {wrong}");
            }
            assert_eq!(outcome_of(&by(statement, syntax, "UDI072=unguaranteed").unwrap(), ""), accepted, "{syntax} {statement}");
        }
        assert_eq!(outcome_of(&by("INITIALIZE G REPLACING ALPHANUMERIC BY \"yy\"", syntax, "refuse").unwrap(), ""), "kept yy\n", "{syntax}");
    }
}

#[test]
fn micro_focus_what_was_not_understood() {
    // "whatdidntIUnderstand" of Base: "Return the message this object did not understand. This
    // should only be called for a user defined exception handler for the doesnotunderstand message
    // otherwise, you may get unpredictable results" (clbase25 of Server Express 2.0 and 4.0 SP2).
    let object = [
        "OBJECT-STORAGE SECTION.\n01 Other OBJECT REFERENCE.\n".to_string(),
        mf_method("set", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "SET Other TO L"),
        // That of another object, which runs within it, does not change what it gets.
        mf_method(
            "doesNotUnderstand",
            "LOCAL-STORAGE SECTION.\n01 S OBJECT REFERENCE.",
            "",
            "IF Other NOT = NULL INVOKE Other \"sing\" END-IF\nINVOKE SELF \"whatdidntIUnderstand\" RETURNING S\nINVOKE S \"display\"\nDISPLAY \" not understood\"",
        ),
        mf_method("ask", "LOCAL-STORAGE SECTION.\n01 S OBJECT REFERENCE.", "", "INVOKE SELF \"whatdidntIUnderstand\" RETURNING S"),
    ];
    let class = mf_class("Account INHERITS FROM Base", "", "", &object.concat());
    let data = "01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 M PIC X(10).";
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"new\" RETURNING B\nINVOKE A \"fly\"\nMOVE \"swim\" TO M\nINVOKE A M\nINVOKE A \"set\" USING B\nINVOKE A \"hop\"";
    assert_eq!(mf_run(data, statements, &class), "fly not understood\nswim not understood\nsing not understood\nhop not understood\n");
    // +F folds the name of a method in a literal to lower case (optrbl of Server Express 4.0 SP2);
    // whether it folds that in an item, no page tells.
    assert_eq!(
        mf_run(data, "INVOKE Account \"new\" RETURNING A\nMOVE \"Swim\" TO M\nINVOKE A M", &class),
        unsettled("UOO133", "not supported: \"whatdidntIUnderstand\" for \"Swim\", which has upper case letters: OOCTRL(+F) folds the name of a method in a literal to lower case, but no page tells whether it folds that in an item")
    );
    assert_eq!(
        mf_run(data, "INVOKE Account \"new\" RETURNING A\nINVOKE A \"ask\"", &class),
        unsettled("UOO052", "\"whatdidntIUnderstand\" of Base is for the method \"doesNotUnderstand\" which Base sent a message to, while it runs, as otherwise \"you may get unpredictable results\" (clbase25)")
    );
    // So the message is not what it gets, and with parameters or RETURNING no page tells what it gets.
    let taking = mf_method("doesNotUnderstand", "LINKAGE SECTION.\n01 L PIC X(10).", " USING L", "DISPLAY L");
    let taking = mf_class("Account INHERITS FROM Base", "", "", &taking);
    assert_eq!(
        mf_run(data, "INVOKE Account \"new\" RETURNING A\nINVOKE A \"fly\"", &taking),
        unsettled("UOO002", "not supported: \"doesNotUnderstand\" of account with parameters or RETURNING, as the manual does not tell what it gets")
    );
}

#[test]
fn micro_focus_class_without_base() {
    // "The "new" method for creating new instances is part of the metaclass, Behavior, and is
    // always available, but you will have to implement your own method for destroying unwanted
    // instances" (11.3).
    let class_object = mf_method("new", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " RETURNING L", "INVOKE SUPER \"new\" RETURNING L");
    let object = mf_method("hello", "", "", "DISPLAY \"hello\"");
    let class = mf_class("Account", "", &class_object, &object);
    let program = mf_client(MF_DATA, "INVOKE Account \"new\" RETURNING A\nINVOKE A \"hello\"\nINVOKE A \"finalize\" RETURNING A");
    assert_eq!(
        outcome_in(&[&program, &class], Dialect::MicroFocus),
        "hello\nnot supported: \"finalize\" to an object of account, which has no method of this name and does not inherit from Base"
    );
}

/// [MF] What a program displays which also has CharacterArray of the class library.
fn mf_characters(statements: &str) -> String {
    mf_characters_by(statements, None)
}

/// [MF] As `mf_characters`, with run.dbcs-environment false: the single-byte way of chararry.cbl
/// where it asks dbcsEnvironmentStatus (see `micro_focus_character_array_by_the_dbcs_environment`).
fn mf_characters_sbcs(statements: &str) -> String {
    mf_characters_by(statements, Some("dbcs-environment = false"))
}

fn mf_characters_by(statements: &str, run: Option<&str>) -> String {
    let client = format!(
        "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    \
         CharacterArray IS CLASS \"chararry\"\n    Dictionary IS CLASS \"dictinry\"\n    Association IS CLASS \"associtn\"\n    Bag IS CLASS \"bag\"\n    Array IS CLASS \"array\"\n    OrderedCollection IS CLASS \"ordrdcll\"\n    ValueSet IS CLASS \"valueset\"\n    IdentitySet IS CLASS \"iset\"\n    IdentityDictionary IS CLASS \"idictnry\"\n    ByteArray IS CLASS \"bytearry\"\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolcompx IS CLASS \"compx\"\n    cobolpicx IS CLASS \"picx\"\n    Filename IS CLASS \"filename\"\n    Event IS CLASS \"event\"\n    MessageFileHandler IS CLASS \"msgfh\"\n    DBCSCharacterArray IS CLASS \"dbcsarry\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n\
         01 A OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 U OBJECT REFERENCE.\n\
         01 I PIC S9(9) COMP-5 VALUE 6.\n01 L PIC S9(9) COMP-5.\n01 W PIC 9(4) VALUE 6.\n01 X PIC X(10) VALUE \"banana\".\n\
         01 Z.\n  05 FILLER PIC X(5) VALUE \"apple\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n\
         01 G PIC X(10) VALUE ALL \"*\".\n01 H PIC X(3).\n01 C PIC X.\n01 R PIC 99 COMP-5.\n01 K PIC 9(9) COMP-5.\n\
         01 FP PIC X(20) VALUE \"c:\\dos\\fred.txt\".\n01 FN PIC X(24) VALUE ALL \"*\".\n01 FM.\n  05 FILLER PIC X(10) VALUE \"Cargo.toml\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n\
         01 FQ.\n  05 FILLER PIC X(11) VALUE \"c:\\windows\\\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n01 FB.\n  05 FILLER PIC X(6) VALUE \"alfred\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n\
         01 FE.\n  05 FILLER PIC X(3) VALUE \"bak\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n01 FS.\n  05 FILLER PIC X(3) VALUE \"src\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n\
         PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
    );
    match run {
        Some(run) => outcome_with_run(&[&client, &mf_account()], run),
        None => outcome_in(&[&client, &mf_account()], Dialect::MicroFocus),
    }
}

#[test]
fn micro_focus_character_array() {
    // "withLengthValue" (clchar1f), "withValue" of a string which ends with a null (clchar1g),
    // "display" without ending the line (clchar0k, 17.4.1), "getValue", "sizeInBytes", "equal",
    // "setValue"; "className", "description" and "display" of Base (17.4.1); "respondsTo" of
    // Behavior (clbeha0m): "deposit", a method only of the instances, gives 0, as the page has
    // "this class responds", though the source of Behavior in Personal COBOL for Windows 1.1 sends
    // "implements", which asks about the instances; "new" of the class object and "isClass" of Base
    // give 1.
    let statements = "INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nINVOKE S \"display\"\nDISPLAY \"|\"\n\
                      INVOKE S \"getValue\" RETURNING G\nDISPLAY G\nINVOKE S \"sizeInBytes\" RETURNING L\nDISPLAY L\n\
                      INVOKE CharacterArray \"withValue\" USING Z RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                      INVOKE CharacterArray \"WithLengthValue\" USING I X RETURNING U\nINVOKE S \"equal\" USING U RETURNING R\nDISPLAY R\n\
                      MOVE \"cherry\" TO X\nINVOKE U \"setValue\" USING X\nINVOKE S \"equal\" USING U RETURNING R\nDISPLAY R\n\
                      INVOKE Account \"new\" RETURNING A\nINVOKE A \"className\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                      INVOKE A \"description\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\nINVOKE A \"display\"\nDISPLAY \"|\"\n\
                      MOVE \"deposit\" TO X\nMOVE 7 TO L\nINVOKE CharacterArray \"withLengthValue\" USING L X RETURNING T\n\
                      INVOKE Account \"respondsTo\" USING T RETURNING R\nDISPLAY R\n\
                      MOVE \"NEW\" TO X\nMOVE 3 TO L\nINVOKE CharacterArray \"withLengthValue\" USING L X RETURNING T\n\
                      INVOKE Account \"respondsTo\" USING T RETURNING R\nDISPLAY R\n\
                      MOVE \"isClass\" TO X\nMOVE 7 TO L\nINVOKE CharacterArray \"withLengthValue\" USING L X RETURNING T\n\
                      INVOKE Account \"respondsTo\" USING T RETURNING R\nDISPLAY R\n\
                      MOVE \"what\" TO X\nMOVE 4 TO L\nINVOKE CharacterArray \"withLengthValue\" USING L X RETURNING T\n\
                      INVOKE Account \"respondsTo\" USING T RETURNING R\nDISPLAY R\n\
                      INVOKE T \"finalize\" RETURNING T\nIF T = NULL DISPLAY \"gone\" END-IF";
    assert_eq!(
        mf_characters_sbcs(statements),
        "banana|\nbanana****\n+0000000006\napple|\n001\n000\naccount|\nan instance of the class account|\nan instance of the class account|\n\
         000\n001\n001\n000\ngone\n"
    );
    let new = "INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\n";
    let refused = [
        (format!("{new}INVOKE S \"getValue\" RETURNING H"), "\"getValue\" puts 6 characters into H, which has 3, so it would write over what is after it"),
        ("INVOKE CharacterArray \"withValue\" USING X RETURNING S".to_string(), "the method \"withValue\" takes a string which ends with a null, but X has none"),
        ("INVOKE CharacterArray \"withLengthValue\" USING W X RETURNING S".to_string(), "the method \"withLengthValue\" takes a size in PIC S9(9) COMP-5, but W is not described so"),
        ("INVOKE CharacterArray \"new\" USING W RETURNING S".to_string(), "the method \"new\" takes a size in PIC S9(9) COMP-5, but W is not described so"),
        (format!("{new}INVOKE S \"hash\" RETURNING L"), unsettled("UOO064", "not supported: \"hash\" of a CharacterArray whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then")),
        (format!("{new}INVOKE S \"setValue\" USING H"), "not supported: \"setValue\" reads 6 characters from H, which has 3: what is after it is not read"),
        ("MOVE 11 TO I\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S".to_string(),
         "not supported: \"withLengthValue\" with 11 bytes of X, which has 10: what is after it is not read"),
        ("INVOKE Account \"new\" RETURNING A\nINVOKE Account \"respondsTo\" USING A RETURNING R".to_string(),
         "not supported: \"respondsTo\" with A, which does not refer to a CharacterArray"),
    ];
    for (statements, expected) in refused {
        assert_eq!(mf_characters(&statements), expected, "{statements}");
    }
}

#[test]
fn micro_focus_dictionary_and_class_names() {
    // A Dictionary "ofValues" with Association as its template, for keys and data which are
    // objects (cldict0u, 7.3); the class names of CLASS-CONTROL as values (5.1.2); "equal" of
    // CharacterArrays of other lengths.
    let statements = "INVOKE Dictionary \"ofValues\" USING Association I RETURNING D\n\
                      INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nINVOKE Account \"new\" RETURNING A\n\
                      INVOKE D \"atPut\" USING S A\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
                      INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n\
                      INVOKE D \"at\" USING T RETURNING U\nIF U = A DISPLAY \"found\" END-IF\n\
                      INVOKE D \"includesKey\" USING T RETURNING R\nDISPLAY R\n\
                      MOVE \"cherry\" TO X\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n\
                      INVOKE D \"atOrNil\" USING T RETURNING U\nIF U = NULL DISPLAY \"nil\" END-IF\n\
                      INVOKE D \"includes\" USING A RETURNING R\nDISPLAY R\n\
                      INVOKE D \"atPut\" USING T A\nINVOKE D \"occurrencesOf\" USING A RETURNING L\nDISPLAY L\n\
                      INVOKE D \"removeKey\" USING S\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
                      INVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\n\
                      INVOKE CharacterArray \"withValue\" USING Z RETURNING U\nINVOKE S \"equal\" USING U RETURNING R\nDISPLAY R\n\
                      SET U TO Account\nINVOKE U \"new\" RETURNING A\nINVOKE A \"isClass\" RETURNING R\nDISPLAY R\n\
                      SET U TO Association\nINVOKE Dictionary \"ofValues\" USING U I RETURNING D\n\
                      INVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE D \"at\" USING T RETURNING U";
    assert_eq!(
        mf_characters_sbcs(statements),
        "+0000000001\nfound\n001\nnil\n001\n+0000000002\n+0000000001\n000\n000\n000\n001\n\
         the Dictionary has no key T for \"at\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    let new = "INVOKE Dictionary \"ofValues\" USING Association I RETURNING D\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\n\
               INVOKE Account \"new\" RETURNING A\n";
    let refused = [
        (format!("{new}INVOKE D \"atPut\" USING S A\nINVOKE D \"atPut\" USING A S"),
         unsettled("UOO075", "not supported: \"atPut\" of a collection, which compares a CharacterArray with an object of another class, as the class library reference does not tell what \"equal\" of CharacterArray does then")),
        (format!("{new}INVOKE Dictionary \"ofValues\" USING A I RETURNING D"),
         "not supported: \"ofValues\" of Dictionary with A as the template: only the class Association and its clones are executed"),
        (format!("{new}INVOKE D \"removeKey\" USING S"),
         "the Dictionary has no key S for \"removeKey\", so it raises an exception, which ends the run as no exception handler is registered"),
        (format!("{new}INVOKE Association \"newClass\" USING A A RETURNING U"),
         "the method \"newClass\" takes an intrinsic class, a clone of one or null, but A is not one"),
    ];
    for (statements, expected) in refused {
        assert_eq!(mf_characters(&statements), expected, "{statements}");
    }
}

#[test]
fn micro_focus_bag() {
    // A Bag "ofReferences" (clbagg0a), which counts elements of the same value (clbagg00).
    let statements = "INVOKE Bag \"ofReferences\" USING I RETURNING D\n\
                      INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nINVOKE D \"add\" USING S\n\
                      INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\nMOVE 2 TO L\nINVOKE D \"addwithOccurrences\" USING T L\n\
                      INVOKE D \"occurrencesOf\" USING S RETURNING L\nDISPLAY L\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
                      MOVE \"cherry\" TO X\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING U\n\
                      INVOKE D \"includes\" USING U RETURNING R\nDISPLAY R\nINVOKE D \"includes\" USING T RETURNING R\nDISPLAY R\n\
                      INVOKE D \"remove\" USING T\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
                      INVOKE D \"isIndexed\" RETURNING R\nDISPLAY R\nINVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\n\
                      INVOKE D \"remove\" USING U";
    assert_eq!(
        mf_characters(statements),
        unsettled("UOO080", "+0000000003\n+0000000003\n000\n001\n+0000000002\n000\n000\n\
         not supported: \"remove\" of a Bag which does not have U, as the class library reference does not tell what it does then")
    );
    assert_eq!(
        mf_characters("INVOKE Bag \"ofReferences\" USING I RETURNING D\nINVOKE D \"add\" USING NIL"),
        "not supported: \"add\" of a Bag with NIL, which is null"
    );
    assert_eq!(
        mf_characters("INVOKE Bag \"ofValues\" USING A I RETURNING D"),
        "not supported: \"ofValues\" of Bag with A as the template: only an intrinsic class or a clone of one which \"newClass\" made is executed"
    );
}

#[test]
fn micro_focus_sets_and_identity_dictionary() {
    // A ValueSet compares its elements by "equal", an IdentitySet by object reference
    // (clvalu00, cliset00): "occurrencesOf" is one or zero (clvalu0b); "includes" (clvalu09 of
    // 1.0); "Return the number of elements stored" (clvalu0h); "copy" is shallow (clvalu05), its
    // elements "are not copied" (clcoll0d), so "remove" finds S in it by object reference;
    // "minus" keeps the elements which are not in the other (clvalu0a).
    let statements = "INVOKE ValueSet \"ofReferences\" USING I RETURNING D\n\
                      INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\n\
                      INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n\
                      INVOKE D \"add\" USING S\nINVOKE D \"occurrencesOf\" USING T RETURNING L\nDISPLAY L\n\
                      INVOKE D \"includes\" USING T RETURNING R\nDISPLAY R\nINVOKE D \"capacity\" RETURNING L\nDISPLAY L\n\
                      INVOKE IdentitySet \"ofReferences\" USING I RETURNING U\nINVOKE U \"add\" USING S\nINVOKE U \"add\" USING T\n\
                      INVOKE U \"size\" RETURNING L\nDISPLAY L\nINVOKE U \"copy\" RETURNING A\nINVOKE A \"remove\" USING S\n\
                      INVOKE A \"size\" RETURNING L\nDISPLAY L\nINVOKE U \"size\" RETURNING L\nDISPLAY L\n\
                      INVOKE U \"minus\" USING A RETURNING A\nINVOKE A \"includes\" USING S RETURNING R\nDISPLAY R\n\
                      INVOKE A \"includes\" USING T RETURNING R\nDISPLAY R\n\
                      INVOKE D \"remove\" USING T\nINVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE D \"remove\" USING T";
    assert_eq!(
        mf_characters(statements),
        "+0000000001\n001\n+0000000006\n+0000000002\n+0000000001\n+0000000002\n001\n000\n001\n\
         a ValueSet does not have T for \"remove\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    let two = "INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n";
    // "If you attempt to add a duplicate element, it is ignored" (clvalu01 of Server Express
    // 1.0), as by "concat" of an IdentitySet with two elements which are equal by value.
    let statements = "INVOKE ValueSet \"ofReferences\" USING I RETURNING D\nINVOKE D \"add\" USING S\nINVOKE D \"add\" USING T\n\
                      INVOKE D \"size\" RETURNING L\nDISPLAY L\nINVOKE IdentitySet \"ofReferences\" USING I RETURNING U\n\
                      INVOKE U \"add\" USING S\nINVOKE U \"add\" USING T\nINVOKE D \"concat\" USING U RETURNING A\n\
                      INVOKE A \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(mf_characters(&format!("{two}{statements}")), "+0000000001\n+0000000001\n");
    // "grow" (clvalu08) makes it larger, to (capacity + 5) * 2 places (valueset.cbl): 6 to 22.
    assert_eq!(
        mf_characters("INVOKE ValueSet \"ofReferences\" USING I RETURNING D\nINVOKE D \"grow\"\nINVOKE D \"capacity\" RETURNING L\nDISPLAY L"),
        "+0000000022\n"
    );
    // An IdentityDictionary finds a key "only if the dictionary contained the same object
    // reference" (clidic00).
    let statements = "INVOKE IdentityDictionary \"ofValues\" USING Association I RETURNING D\n\
                      INVOKE D \"atPut\" USING S T\nINVOKE D \"atPut\" USING T S\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
                      INVOKE D \"at\" USING T RETURNING U\nINVOKE U \"equal\" USING S RETURNING R\nDISPLAY R\n\
                      INVOKE D \"includesKey\" USING S RETURNING R\nDISPLAY R\nINVOKE D \"removeKey\" USING S\n\
                      INVOKE D \"includesKey\" USING S RETURNING R\nDISPLAY R\nINVOKE D \"at\" USING S RETURNING U";
    assert_eq!(
        mf_characters(&format!("{two}{statements}")),
        "+0000000002\n001\n001\n000\n\
         the IdentityDictionary has no key S for \"at\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    assert_eq!(
        mf_characters(&format!("{two}INVOKE IdentityDictionary \"ofValues\" USING Association I RETURNING D\nINVOKE D \"atPut\" USING S S\nINVOKE D \"includes\" USING T RETURNING R\nDISPLAY R")),
        "001\n"
    );
}

/// [MF] The rule run.dbcs-environment and CharacterArray: chararry.cbl of Personal COBOL for
/// Windows 1.1 does otherwise "if not isSBCSEnv". It gives the whole work to DBCSCharacterArray in
/// "withValue", "withSpaceTerminator" and "withSpaceOrNullTerminator" (clchar1g, clchar1j, clchar1i;
/// lines 130, 157 and 185). It asks DBCSCharacterArray "isDBCSStringByteLengthValue" in
/// "withByteLengthValue" (clchar1h; line 85), "charLengthInBytes" in "atPut" (clchar0b; line 773),
/// and "isDBCSStringLengthValue" in "setValue" (clchar19; line 487). "withLengthValue" (clchar1f;
/// line 64) sends "setValue", and so do "concat" (clchar0f; line 574), "asLowercase" and
/// "asUppercase" (clchar06, clchar0a; lines 658, 746), "asSeparateLines" (clchar09; lines 694 and
/// 714), "trimBlanks" (clchar1c; line 849), "description" (clchar0j; line 1077) and
/// "equalsIgnoreCasebyLengthValue" (clchar17; line 438). "moveValue" (clchar12) asks the argument
/// "containsDBCSCharacters" (line 1014), which of a CharacterArray is that of Base, false (base.cbl,
/// line 1049), as in a single-byte environment, so it is executed with each value. With false, the
/// single-byte way; with true, refused; without the rule, executed where the bytes have none of
/// x"80" or more and the method does not give the whole work to DBCSCharacterArray.
#[test]
fn micro_focus_character_array_by_the_dbcs_environment() {
    let refused_true = |m: &str, source: &str, asks: &str| {
        format!(
            "not supported: \"{m}\" of CharacterArray in a double-byte environment, as run.dbcs-environment is true: there {source} of Personal COBOL for Windows 1.1 asks {asks:?} of DBCSCharacterArray, as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale (cyaenv), which no page of the class library names"
        )
    };
    let refused_unset = |m: &str, source: &str, asks: &str| {
        format!(
            "not supported: \"{m}\" of CharacterArray with a byte of x\"80\" or more, as in a double-byte environment {source} of Personal COBOL for Windows 1.1 asks {asks:?} of DBCSCharacterArray, by which such a byte may begin a double-byte character, and whether the run is in one is the system's (clbase14): set run.dbcs-environment to true or false in the rules"
        )
    };
    let set = "\"setValue\" of chararry.cbl";
    let by_set = |m: &str| refused_true(m, set, "isDBCSStringLengthValue");
    // "fromBuffer", which only the copy of Server Express 4.0 SP2 has (clchar0n), does not branch.
    let made = "INVOKE CharacterArray \"fromBuffer\" USING I X RETURNING S\n";
    let high = "MOVE X\"82\" TO X(1:1)\nMOVE X\"82\" TO C\n";
    let shown = "INVOKE T \"display\"\nDISPLAY \"|\"";
    // (statements, with false and without the rule, with true)
    let ascii: Vec<(String, &str, String)> = vec![
        ("INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n".to_string() + shown, "banana|\n", by_set("withLengthValue")),
        (
            "INVOKE CharacterArray \"withByteLengthValue\" USING I X RETURNING T\n".to_string() + shown,
            "banana|\n",
            refused_true("withByteLengthValue", "\"withByteLengthValue\" of chararry.cbl", "isDBCSStringByteLengthValue"),
        ),
        (format!("{made}MOVE 1 TO L\nMOVE \"N\" TO C\nINVOKE S \"atPut\" USING L C\nINVOKE S \"display\"\nDISPLAY \"|\""), "Nanana|\n", refused_true("atPut", "\"atPut\" of chararry.cbl", "charLengthInBytes")),
        (format!("{made}MOVE \"cherry\" TO X\nINVOKE S \"setValue\" USING X\nINVOKE S \"display\"\nDISPLAY \"|\""), "cherry|\n", by_set("setValue")),
        (format!("{made}INVOKE S \"concat\" USING S RETURNING T\n{shown}"), "bananabanana|\n", by_set("concat")),
        (format!("{made}INVOKE S \"asUppercase\" RETURNING T\n{shown}"), "BANANA|\n", by_set("asUppercase")),
        (format!("{made}INVOKE S \"asLowercase\" RETURNING T\n{shown}"), "banana|\n", by_set("asLowercase")),
        (format!("{made}INVOKE S \"trimBlanks\" RETURNING T\n{shown}"), "banana|\n", by_set("trimBlanks")),
        (format!("{made}INVOKE S \"description\" RETURNING T\n{shown}"), "\"banana\"|\n", by_set("description")),
        (format!("{made}INVOKE S \"asSeparateLines\" RETURNING D\nINVOKE D \"size\" RETURNING L\nDISPLAY L"), "+0000000001\n", by_set("asSeparateLines")),
        (format!("{made}INVOKE S \"equalsIgnoreCasebyLengthValue\" USING I X RETURNING R\nDISPLAY R"), "001\n", by_set("equalsIgnoreCasebyLengthValue")),
    ];
    for (statements, single, double) in ascii {
        assert_eq!(mf_characters_by(&statements, Some("dbcs-environment = false")), single, "false: {statements}");
        assert_eq!(mf_characters(&statements), single, "unset: {statements}");
        assert_eq!(mf_characters_by(&statements, Some("dbcs-environment = true")), double, "true: {statements}");
    }
    // With a byte of x"80" or more.
    let high_cases: Vec<(String, String)> = vec![
        (format!("{high}INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\nDISPLAY \"done\""), refused_unset("withLengthValue", set, "isDBCSStringLengthValue")),
        (
            format!("{high}INVOKE CharacterArray \"withByteLengthValue\" USING I X RETURNING T\nDISPLAY \"done\""),
            refused_unset("withByteLengthValue", "\"withByteLengthValue\" of chararry.cbl", "isDBCSStringByteLengthValue"),
        ),
        (format!("{made}{high}MOVE 1 TO L\nINVOKE S \"atPut\" USING L C\nDISPLAY \"done\""), refused_unset("atPut", "\"atPut\" of chararry.cbl", "charLengthInBytes")),
        (format!("{made}{high}INVOKE S \"setValue\" USING X\nDISPLAY \"done\""), refused_unset("setValue", set, "isDBCSStringLengthValue")),
    ];
    for (statements, unset) in high_cases {
        assert_eq!(mf_characters_by(&statements, Some("dbcs-environment = false")), "done\n", "false: {statements}");
        assert_eq!(mf_characters(&statements), unset, "unset: {statements}");
    }
    // The whole work to DBCSCharacterArray: refused without the rule too.
    for (m, line, single) in [("withValue", 130, "apple|\n"), ("withSpaceTerminator", 157, "pear|\n"), ("withSpaceOrNullTerminator", 185, "apple|\n")] {
        let statements = format!("INVOKE CharacterArray \"{m}\" USING Z RETURNING T\n{shown}");
        let asks = format!("chararry.cbl of Personal COBOL for Windows 1.1 gives the whole work to DBCSCharacterArray by \"{m}\" (line {line})");
        let statements = if m == "withSpaceTerminator" { format!("MOVE \"pear tree\" TO X\n{}", statements.replace("USING Z", "USING X")) } else { statements };
        assert_eq!(mf_characters_by(&statements, Some("dbcs-environment = false")), single, "false: {m}");
        assert_eq!(
            mf_characters(&statements),
            format!("not supported: \"{m}\" of CharacterArray, as in a double-byte environment {asks}, which no page tells the result of, and whether the run is in one is the system's (clbase14): set run.dbcs-environment to true or false in the rules"),
            "unset: {m}"
        );
        assert_eq!(
            mf_characters_by(&statements, Some("dbcs-environment = true")),
            format!("not supported: \"{m}\" of CharacterArray in a double-byte environment, as run.dbcs-environment is true: there {asks}, as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale (cyaenv), which no page of the class library names"),
            "true: {m}"
        );
    }
    // What does not branch: "moveValue", "withAll" (clchar1d), which sends "basicCopy", and "copy"
    // of Base (clbase0d), which "Copy" of chararry.cbl sends too (line 927).
    let statements = format!(
        "{made}INVOKE CharacterArray \"new\" USING I RETURNING T\nINVOKE T \"moveValue\" USING S\n{shown}\n\
         INVOKE CharacterArray \"withAll\" USING S RETURNING T\n{shown}\nINVOKE S \"copy\" RETURNING T\n{shown}"
    );
    for run in [Some("dbcs-environment = false"), None, Some("dbcs-environment = true")] {
        assert_eq!(mf_characters_by(&statements, run), "banana|\nbanana|\nbanana|\n", "{run:?}");
    }
}

#[test]
fn micro_focus_byte_array_and_strings() {
    // ByteArray (clbyar00) and CharacterArray have the same methods of strings: "trimBlanks"
    // (clbyar1b), "asUppercase" (clbyar0a), "asArrayOfSubStrings" (clbyar1a), "concat"
    // (clbyar0e), "indexOfSubCollection" (clbyar12), "copyFromTo" (clbyar0h), "atPut" (clbyar0b),
    // "at" (clarry01), "getValue" (clbyar0o), "reverse" (clseqn0x) and "asCOMP5" (clbyar02).
    let statements = "MOVE \" a bc d\" TO X\nMOVE 10 TO L\nINVOKE ByteArray \"withLengthValue\" USING L X RETURNING S\n\
                      INVOKE S \"trimBlanks\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                      INVOKE T \"asUppercase\" RETURNING U\nINVOKE U \"display\"\nDISPLAY \"|\"\n\
                      INVOKE S \"asArrayOfSubStrings\" RETURNING A\nINVOKE A \"size\" RETURNING L\nDISPLAY L\n\
                      INVOKE T \"concat\" USING U RETURNING D\nINVOKE D \"display\"\nDISPLAY \"|\"\n\
                      INVOKE D \"indexOfSubCollection\" USING U I RETURNING L\nDISPLAY L\n\
                      MOVE 2 TO L\nMOVE 4 TO I\nINVOKE D \"copyFromTo\" USING L I RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                      MOVE 1 TO L\nMOVE \"z\" TO C\nINVOKE U \"atPut\" USING L C\nMOVE SPACE TO C\nINVOKE U \"at\" USING L RETURNING C\nDISPLAY C\n\
                      INVOKE U \"getValue\" RETURNING G\nDISPLAY G\nINVOKE U \"reverse\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                      MOVE \"0042\" TO X\nMOVE 4 TO L\nINVOKE ByteArray \"withLengthValue\" USING L X RETURNING S\n\
                      INVOKE S \"asCOMP5\" RETURNING L\nDISPLAY L\nINVOKE ByteArray \"ofReferences\" USING I RETURNING D";
    assert_eq!(
        mf_characters(statements),
        "a bc d|\nA BC D|\n+0000000003\na bc dA BC D|\n+0000000007\n bc|\nz\nz BC D****\nD CB z|\n+0000000042\n\
         \"ofReferences\" is not a valid message for ByteArray, so it raises an exception, which ends the run as no exception handler is registered"
    );
    // "fromBuffer" to the last character which is not a space or a null (clchar0n),
    // "withSpaceOrNullTerminator" (clchar1i), "withAll" (clchar1d), "equalsIgnoreCase"
    // (clchar0m), "moveValue" with spaces or cut (clchar12), "resetValue" (clchar18), "growTo"
    // to fewer characters (clchar0u) and "asInternalFilename" (clchar05).
    let statements = "MOVE 10 TO L\nINVOKE CharacterArray \"fromBuffer\" USING L X RETURNING S\nINVOKE S \"sizeInBytes\" RETURNING L\nDISPLAY L\n\
                      INVOKE CharacterArray \"withSpaceOrNullTerminator\" USING Z RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                      INVOKE CharacterArray \"withAll\" USING T RETURNING U\nINVOKE U \"equalsIgnoreCase\" USING T RETURNING R\nDISPLAY R\n\
                      MOVE \"APPLE\" TO X\nMOVE 5 TO L\nINVOKE CharacterArray \"withLengthValue\" USING L X RETURNING D\n\
                      INVOKE D \"equalsIgnoreCase\" USING T RETURNING R\nDISPLAY R\nINVOKE D \"equal\" USING T RETURNING R\nDISPLAY R\n\
                      INVOKE D \"moveValue\" USING S\nINVOKE D \"display\"\nDISPLAY \"|\"\n\
                      INVOKE D \"resetValue\" USING S\nINVOKE D \"sizeInBytes\" RETURNING L\nDISPLAY L\n\
                      MOVE 3 TO L\nINVOKE S \"growTo\" USING L\nINVOKE S \"display\"\nDISPLAY \"|\"\n\
                      MOVE '\"a.b\"' TO X\nMOVE 5 TO L\nINVOKE CharacterArray \"withLengthValue\" USING L X RETURNING S\n\
                      INVOKE S \"asInternalFilename\" RETURNING S\nINVOKE S \"display\"\nDISPLAY \"|\"\n\
                      INVOKE ByteArray \"withLengthValue\" USING L X RETURNING U\nINVOKE T \"equal\" USING U RETURNING R";
    assert_eq!(
        mf_characters_sbcs(statements),
        "+0000000006\napple|\n001\n001\n000\nbanan|\n+0000000006\nban|\na.b|\n\
         not supported: \"equal\" with U, which does not refer to a CharacterArray"
    );
    // Of ByteArray the same, by the pages of the copy of Server Express 4.0 SP2: "fromBuffer"
    // (clbyar0m) and "withSpaceOrNullTerminator" (clbyar1h).
    let statements = "MOVE 10 TO L\nINVOKE ByteArray \"fromBuffer\" USING L X RETURNING S\nINVOKE S \"sizeInBytes\" RETURNING L\nDISPLAY L\n\
                      INVOKE ByteArray \"withSpaceOrNullTerminator\" USING Z RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"";
    assert_eq!(mf_characters(statements), "+0000000006\napple|\n");
    assert_eq!(
        mf_characters("INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nINVOKE S \"lessThan\" USING S RETURNING R\nDISPLAY R"),
        "000\n"
    );
}

#[test]
fn micro_focus_character_array_of_undefined_contents() {
    // "new" and "withLength": "Returns a new CharacterArray instance of length lnkSize. The
    // contents are undefined" (clchar14, clchar1e; clbyar13, clbyar1d of the copy of Server
    // Express 4.0 SP2): its size, and "setValue" (clchar19) and "moveValue" (clchar12), which
    // give it characters, are executed; what reads the contents before is not.
    let statements = "INVOKE CharacterArray \"new\" USING I RETURNING S\nINVOKE S \"size\" RETURNING L\nDISPLAY L\n\
                      INVOKE S \"setValue\" USING X\nINVOKE S \"display\"\nDISPLAY \"|\"\n\
                      INVOKE CharacterArray \"withLength\" USING I RETURNING T\nINVOKE T \"moveValue\" USING S\nINVOKE T \"equal\" USING S RETURNING R\nDISPLAY R\n\
                      INVOKE ByteArray \"withLength\" USING I RETURNING U\nINVOKE U \"sizeInBytes\" RETURNING L\nDISPLAY L\nINVOKE U \"display\"";
    assert_eq!(
        mf_characters(statements),
        unsettled("UOO036", "+0000000006\nbanana|\n001\n+0000000006\n\
         not supported: the method \"display\" of a ByteArray whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e): \"setValue\", \"moveValue\" or \"resetValue\" gives it characters")
    );
    let statements = "INVOKE CharacterArray \"new\" USING I RETURNING S\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\nINVOKE T \"concat\" USING S RETURNING U";
    assert_eq!(
        mf_characters(statements),
        unsettled("UOO036", "not supported: \"concat\" with S, a CharacterArray whose contents are undefined, as \"new\" or \"withLength\" made it (clchar14, clchar1e)")
    );
}

#[test]
fn micro_focus_filename() {
    // Filename (clflnm00 of the copy of Server Express 4.0 SP2): "withBufferLengthValue", which
    // trims the spaces at the end (clflnm14), "size" of the name (clflnm0y), "setPathZ",
    // "setBasenameZ" and "setExtensionZ" as their examples have them (clflnm0x, clflnm0t,
    // clflnm0v), "getValue" (clflnm0l), "copy" and "equal" (clflnm09, clflnm0a),
    // "asExternalFilename", a CharacterArray in quotation marks (clflnm02), "withValue"
    // (clflnm13), "exists", "IsDirectory" and "sizeOfFile" (clflnm0c, clflnm0n, clflnm10), of the
    // files of the package, where cargo runs the test, and "equalsIgnoreCase" (clflnm0b).
    let statements = "MOVE 20 TO L\nINVOKE Filename \"withBufferLengthValue\" USING L FP RETURNING S\nINVOKE S \"size\" RETURNING K\nDISPLAY K\n\
                      INVOKE S \"setPathZ\" USING FQ\nINVOKE S \"setBasenameZ\" USING FB\nINVOKE S \"setExtensionZ\" USING FE\n\
                      INVOKE S \"getValue\" RETURNING FN\nDISPLAY FN\nINVOKE S \"copy\" RETURNING T\nINVOKE T \"equal\" USING S RETURNING R\nDISPLAY R\n\
                      INVOKE S \"asExternalFilename\" RETURNING U\nINVOKE U \"display\"\nDISPLAY \"|\"\n\
                      INVOKE Filename \"withValue\" USING FM RETURNING T\nINVOKE T \"exists\" RETURNING R\nDISPLAY R\nINVOKE T \"IsDirectory\" RETURNING R\nDISPLAY R\n\
                      INVOKE Filename \"withValue\" USING FS RETURNING U\nINVOKE U \"IsDirectory\" RETURNING R\nDISPLAY R\n\
                      INVOKE Filename \"withValue\" USING Z RETURNING U\nINVOKE U \"exists\" RETURNING R\nDISPLAY R\nINVOKE U \"sizeOfFile\" RETURNING K\nDISPLAY K\n\
                      INVOKE U \"equalsIgnoreCase\" USING S RETURNING R\nDISPLAY R\nINVOKE T \"setBasenameZ\" USING FB";
    assert_eq!(
        mf_characters(statements),
        "0000000015\nc:\\windows\\alfred.bak***\n001\n\"c:\\windows\\alfred.bak\"|\n001\n000\n001\n000\n0000000000\n000\n\
         not supported: \"setBasenameZ\" of a Filename without \"\\\" or with \"/\", as the class library reference shows only names such as c:\\dos\\fred.txt"
    );
    // What the pages do not tell: the class of what "basename" gives back (clflnm05), the files
    // of a directory (clflnm10).
    assert_eq!(
        mf_characters("INVOKE Filename \"withValue\" USING FS RETURNING U\nINVOKE U \"sizeOfFile\" RETURNING K"),
        unsettled("UOO127", "not supported: \"sizeOfFile\" of a Filename which names a directory, or a file of more than 999999999 bytes, as the class library reference does not tell what it gives back then (clflnm10)")
    );
    assert_eq!(
        mf_characters("MOVE 20 TO L\nINVOKE Filename \"withLengthValue\" USING L FP RETURNING U\nINVOKE U \"basename\" RETURNING T"),
        unsettled("UOO128", "not supported: \"basename\" of Filename, as the class library reference does not tell the class of the object which it gives back (clflnm05, clflnm0e, clflnm0r, clflnm0f), a CharacterArray or a Filename, of which a path is one too, and there is no source of Filename: \"getValue\" is executed")
    );
}

/// [MF] The last pages of CharacterArray and Filename which no test named (oo-text-pages-mf, which
/// native code and Java run too): of CharacterArray "asCharacterArray" (clchar01), "getValueZ" and
/// "asParameter" (clchar0r, clchar07), "getValueWithSize" (clchar0q), "copyFromTo" (clchar0i),
/// "asCOMP5" (clchar02), "concatZ" (clchar0g), "containsCharacters" (clchar0h),
/// "indexOfSubCollection" (clchar13), "asArrayOfSubStrings" (clchar1b) and "ofReferences", which
/// raises an exception (clchar15); of Filename "sizeInBytes" (clflnm0z), "containsCharacters"
/// (clflnm08), "asParameter" (clflnm04) and "finalize" (clflnm0g). And the methods of Filename which
/// are refused, each for what its page tells or does not.
#[test]
fn micro_focus_text_pages() {
    assert_eq!(
        outcome_in(&[&free_fixture("oo-text-pages-mf")], Dialect::MicroFocus),
        "ab cd 42|\nab cd 42|null\nab cd 42|null\nab|\n42|\n+0000000042\nab cd 42ef|\n001\n+0000000004\n+0000000003\n42|\n0000000012\n001\nc:\\dos\\a.txt|null\nnull\n\
         \"ofReferences\" is not a valid message for CharacterArray, so it raises an exception, which ends the run as no exception handler is registered"
    );
    let made = "MOVE 20 TO L\nINVOKE Filename \"withLengthValue\" USING L FP RETURNING U\n";
    let hidden = |m: &str| unsettled("UOO129", &format!("not supported: \"{m}\" of Filename, as the class library reference does not tell which files of the system are hidden, read-only or system files (clflnm0o, clflnm0p, clflnm0q)")).to_string();
    let wildcards = |m: &str| unsettled("UOO124", &format!("not supported: \"{m}\" of Filename, as the class library reference does not tell which wildcards there are, nor in which order it gives the files (clflnm0d, clflnm0h)")).to_string();
    let refusals = [
        (format!("{made}INVOKE U \"AppendDir\" USING FQ"), "not supported: \"AppendDir\" of Filename, whose example puts c:\\windows\\tmp where c:\\dos was (clflnm01)".to_string()),
        (format!("{made}INVOKE U \"asInternalFilename\" RETURNING T"), "not supported: \"asInternalFilename\" of Filename, whose page tells only \"Return the internal filename\" (clflnm03)".to_string()),
        (format!("{made}INVOKE U \"containsDBCSCharacters\" RETURNING R"), "not supported: \"containsDBCSCharacters\" of Filename, whose page tells what \"containsCharacters\" does (clflnm07)".to_string()),
        ("INVOKE Filename \"expandWildcards\" USING FM RETURNING T".to_string(), wildcards("expandWildcards")),
        ("INVOKE Filename \"findFirst\" USING FM RETURNING T".to_string(), wildcards("findFirst")),
        (format!("{made}INVOKE U \"findNext\" RETURNING T"), "not supported: \"findNext\" of Filename, as \"findFirst\" is not executed (clflnm0i)".to_string()),
        (format!("{made}INVOKE U \"fullfilename\" RETURNING T"), "not supported: \"fullfilename\" of Filename, whose page tells what \"basename\" gives back (clflnm0j)".to_string()),
        (format!("{made}INVOKE U \"getAddress\" RETURNING T"), "not supported: \"getAddress\" of Filename, whose page gives back the address in an OBJECT (clflnm0k)".to_string()),
        (format!("{made}INVOKE U \"IsHidden\" RETURNING R"), hidden("IsHidden")),
        (format!("{made}INVOKE U \"IsReadOnly\" RETURNING R"), hidden("IsReadOnly")),
        (format!("{made}INVOKE U \"IsSystemFile\" RETURNING R"), hidden("IsSystemFile")),
    ];
    for (statements, why) in refusals {
        assert_eq!(mf_characters(&statements), why, "{statements}");
    }
}

#[test]
fn micro_focus_event() {
    // event (clevnt00 of the copy of Server Express 4.0 SP2): "withObjectEventId", which will
    // "Create a new event object for lnkObject and lnkEventId" (clevnt05), "getId" (clevnt02),
    // "getObject", "the object that received the event" (clevnt03), "setId" (clevnt04), with a
    // null object too, and "finalize" of Base (clbase0u).
    let statements = "INVOKE Account \"new\" RETURNING A\nMOVE 7 TO K\nINVOKE Event \"withObjectEventId\" USING A K RETURNING S\n\
                      INVOKE S \"getId\" RETURNING K\nDISPLAY K\nINVOKE S \"getObject\" RETURNING T\nIF T = A DISPLAY \"same\" END-IF\n\
                      MOVE 12 TO K\nINVOKE S \"setId\" USING K\nMOVE 0 TO K\nINVOKE S \"getId\" RETURNING K\nDISPLAY K\n\
                      INVOKE Event \"withObjectEventId\" USING D K RETURNING U\nINVOKE U \"getObject\" RETURNING T\nIF T = NULL DISPLAY \"null\" END-IF\n\
                      INVOKE S \"finalize\" RETURNING S\nIF S = NULL DISPLAY \"gone\" END-IF";
    assert_eq!(mf_characters(statements), "0000000007\nsame\n0000000012\nnull\ngone\n");
    // What the pages do not tell: the object and id of an event which "new" of Base makes; and
    // the id is PIC 9(9) COMP-5 (clevnt04).
    assert_eq!(
        mf_characters("INVOKE Event \"new\" RETURNING S"),
        "not supported: \"new\" of event, as the class library reference tells which object and id an event has only when \"withObjectEventId\" makes it (clevnt05)"
    );
    assert_eq!(
        mf_characters("INVOKE Event \"withObjectEventId\" USING D L RETURNING S"),
        "the method \"withObjectEventId\" takes the id of an event in PIC 9(9) COMP-5, but L is not described so"
    );
    assert_eq!(
        mf_characters("INVOKE Event \"withObjectEventId\" USING D K RETURNING S\nINVOKE S \"deepCopy\" RETURNING T"),
        "not supported: the method \"deepCopy\" of an event of the class library"
    );
}

#[test]
fn micro_focus_message_file_handler() {
    // MessageFileHandler (clmsgf00 of the copy of Server Express 4.0 SP2), whose "getMessage" reads
    // National Language files (clmsgf04), whose format .lng no page describes (opfwex), and whose
    // other methods only hold names, given back in objects of a class no page tells (clmsgf03,
    // clmsgf05).
    assert_eq!(
        mf_characters("INVOKE MessageFileHandler \"registerMessageFileZ\" USING Z Z RETURNING S"),
        "not supported: \"registerMessageFileZ\" of MessageFileHandler, which \"will register National Language files, allowing messages to be retrieved from them\" (clmsgf00): \"getMessage\" reads them in the format .lng, which no page describes (clmsgf04; opfwex tells only that mfmsg makes one of a file .err), and without it a MessageFileHandler only holds names, which \"getLanguageLibrary\" and \"getLanguageFilename\" give back in objects of a class which no page tells (clmsgf03, clmsgf05)"
    );
}

/// [MF] The method pages of DBCSCharacterArray (cldbar00 of the copy of Server Express 4.0 SP2).
const DBCS_ARRAY_PAGES: &[(&str, &str)] = &[
    ("cldbar01", "add"), ("cldbar02", "asArray"), ("cldbar03", "asBag"), ("cldbar04", "asCOMP5"),
    ("cldbar05", "asCOMP5Object"), ("cldbar06", "asHEX"), ("cldbar07", "asIdentitySet"), ("cldbar08", "asInternalFilename"),
    ("cldbar09", "asLowercase"), ("cldbar0a", "asParameter"), ("cldbar0b", "asPicX"), ("cldbar0c", "asSeparateLines"),
    ("cldbar0d", "asSortedCollection"), ("cldbar0e", "asUppercase"), ("cldbar0f", "asValueSet"), ("cldbar0g", "at"),
    ("cldbar0h", "atAllPut"), ("cldbar0i", "atAndByteLength"), ("cldbar0j", "atPut"), ("cldbar0k", "capacity"),
    ("cldbar0l", "charLengthInBytes"), ("cldbar0n", "containsDBCSCharacters"), ("cldbar0o", "collect"), ("cldbar0p", "compareTo"),
    ("cldbar0q", "concat"), ("cldbar0r", "concatZ"), ("cldbar0s", "containsCharacters"), ("cldbar0t", "copy"),
    ("cldbar0u", "copyEmpty"), ("cldbar0v", "copyEmptyWithSize"), ("cldbar0w", "copyFromTo"), ("cldbar0x", "copyReplace"),
    ("cldbar0y", "copyReplaceAll"), ("cldbar0z", "copyWith"), ("cldbar10", "copyWithOut"), ("cldbar11", "deepCopy"),
    ("cldbar12", "deepfinalize"), ("cldbar13", "description"), ("cldbar14", "detect"), ("cldbar15", "display"),
    ("cldbar16", "do"), ("cldbar17", "doWithOutCopy"), ("cldbar18", "equal"), ("cldbar19", "equalbyLengthValue"),
    ("cldbar1a", "equalsIgnoreCase"), ("cldbar1b", "findFirst"), ("cldbar1c", "findLast"), ("cldbar1d", "first"),
    ("cldbar1e", "firstIndexOf"), ("cldbar1f", "fromBuffer"), ("cldbar1g", "firstIndexOfIdentity"), ("cldbar1h", "getAddress"),
    ("cldbar1i", "getValue"), ("cldbar1j", "getValueWithSize"), ("cldbar1k", "getValueZ"), ("cldbar1l", "greaterThan"),
    ("cldbar1m", "greaterThanOrEqual"), ("cldbar1n", "grow"), ("cldbar1o", "growTo"), ("cldbar1p", "GreaterThanbyLengthValue"),
    ("cldbar1q", "getStorageRequirements"), ("cldbar1r", "getValueWithSizeAtPosition"), ("cldbar1s", "hash"), ("cldbar1t", "includes"),
    ("cldbar1u", "indexOf"), ("cldbar1v", "insertAllAfter"), ("cldbar1w", "isCompatible"), ("cldbar1x", "isEmpty"),
    ("cldbar1y", "isIndexed"), ("cldbar1z", "keysAndDatado"), ("cldbar20", "last"), ("cldbar21", "lastIndexOf"),
    ("cldbar22", "lessThan"), ("cldbar23", "lessThanOrEqual"), ("cldbar24", "lessThanbyLengthValue"), ("cldbar25", "isDBCSStringByteLengthValue"),
    ("cldbar26", "moveValue"), ("cldbar27", "indexOfSubCollection"), ("cldbar28", "new"), ("cldbar29", "occurrencesOf"),
    ("cldbar2a", "ofReferences"), ("cldbar2b", "ofValues"), ("cldbar2c", "equalsIgnoreCasebyLengthValue"), ("cldbar2d", "quitIteration"),
    ("cldbar2e", "reject"), ("cldbar2f", "remove"), ("cldbar2g", "replaceAll"), ("cldbar2h", "resetValue"),
    ("cldbar2i", "reverse"), ("cldbar2j", "reverseDo"), ("cldbar2k", "replaceSubCollection"), ("cldbar2l", "isDBCSCharacterArray"),
    ("cldbar2m", "isDBCSStringLengthValue"), ("cldbar2n", "asDefaultSortedCollection"), ("cldbar2o", "select"), ("cldbar2p", "setValue"),
    ("cldbar2q", "size"), ("cldbar2r", "sizeInBytes"), ("cldbar2s", "asOrderedCollection"), ("cldbar2t", "asArrayOfSubStrings"),
    ("cldbar2u", "asSortedCollectionWithSort"), ("cldbar2v", "stringLengthInBytes"), ("cldbar2w", "stringLengthInChars"), ("cldbar2x", "trimBlanks"),
    ("cldbar2y", "withAll"), ("cldbar2z", "withDo"), ("cldbar30", "withLength"), ("cldbar31", "withLengthValue"),
    ("cldbar32", "withValue"), ("cldbar33", "withByteLengthValue"), ("cldbar34", "withSpaceOrNullTerminator"), ("cldbar35", "withSpaceTerminator"),
    ("cldbar36", "getDBCSClass"), ("cldbar37", "getDBCSClass"), ("cldbar38", "getSBCSClass"), ("cldbar39", "getSBCSClass"),
    ("cldbar3a", "asDBKatakana"), ("cldbar3b", "asDoubleByte"), ("cldbar3c", "asHiragana"), ("cldbar3d", "asSBKatakana"),
    ("cldbar3e", "asSingleByte"), ("cldbar3f", "AsUnicode"), ("cldbar3g", "fromResource"), ("cldbar3h", "initializeClassExtension"),
    ("cldbar3i", "ToOEM"), ("cldbar3j", "ToOEMInLine"),
];

/// [MF] The method pages of dbcspicx (cldbpi00).
const DBCS_PICX_PAGES: &[(&str, &str)] = &[
    ("cldbpi01", "asSeparateLines"), ("cldbpi02", "at"), ("cldbpi03", "atPut"), ("cldbpi04", "baseClass"),
    ("cldbpi06", "containsDBCSCharacters"), ("cldbpi07", "compareTo"), ("cldbpi08", "concat"), ("cldbpi09", "hash"),
    ("cldbpi0a", "indexOfString"), ("cldbpi0b", "setValue"), ("cldbpi0c", "size"), ("cldbpi0d", "size"),
    ("cldbpi0e", "sizeInBytes"), ("cldbpi0f", "trimBlanks"),
];

/// [MF] The method pages of MessageFileHandler (clmsgf00).
const MESSAGE_FILE_PAGES: &[(&str, &str)] = &[
    ("clmsgf02", "finalize"), ("clmsgf03", "getLanguageLibrary"), ("clmsgf04", "getMessage"), ("clmsgf05", "getLanguageFilename"),
    ("clmsgf06", "registermessagefile"), ("clmsgf07", "registerMessageFileZ"), ("clmsgf08", "setLanguageLibrary"), ("clmsgf09", "setLanguageFilename"),
    ("clmsgf0a", "setLanguageFilenameZ"), ("clmsgf0b", "setLanguageLibraryZ"),
];

/// [MF] A program which sends `method` to the class `class` of the class library.
fn refused_class_client(class: &str, file: &str, method: &str) -> String {
    format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {class} IS CLASS \"{file}\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 S OBJECT REFERENCE.\nPROCEDURE DIVISION.\nINVOKE {class} \"{method}\" RETURNING S\n    STOP RUN.\n"
    )
}

/// [MF] The classes which are refused whole, page by page: DBCSCharacterArray by each value of the
/// rule run.dbcs-environment, "It is illegal to create instances of DBCSCharacterArray in a
/// single-byte environment" (cldbar00), and in a double-byte one which bytes make a character
/// (cldbar0l, cldbar0i) is that of the code set of the locale (cyaenv, cyswit, lhedbc01, gsfeat),
/// which no page names, nor do the pages of Server Express 2.2, 5.0 and 5.1, and Personal COBOL for
/// Windows 1.1 has no source of it; dbcspicx, whose "size" is "the length in characters" (cldbpi0c)
/// for the same reason; MessageFileHandler, whose "getMessage" reads files .lng (clmsgf04), which
/// no page describes. Each of their method pages is sent to the class, as there is no instance.
#[test]
fn micro_focus_classes_refused_page_by_page() {
    for &(page, method) in DBCS_ARRAY_PAGES {
        let client = refused_class_client("DBCSCharacterArray", "dbcsarry", method);
        assert_eq!(
            outcome_in(&[&client], Dialect::MicroFocus),
            format!("not supported: {method:?} of DBCSCharacterArray: \"It is illegal to create instances of DBCSCharacterArray in a single-byte environment\" (cldbar00), and whether the run is in a double-byte environment is the system's (clbase14): set run.dbcs-environment to true or false in the rules"),
            "{page}"
        );
        assert_eq!(
            outcome_with_run(&[&client], "dbcs-environment = false"),
            format!("not supported: {method:?} of DBCSCharacterArray in a single-byte environment, as run.dbcs-environment is false: \"It is illegal to create instances of DBCSCharacterArray in a single-byte environment\" (cldbar00), and no page tells what it does then"),
            "{page}"
        );
        assert_eq!(
            outcome_with_run(&[&client], "dbcs-environment = true"),
            format!("not supported: {method:?} of DBCSCharacterArray, as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale, the codepage of LANG (cyaenv), such as Shift-JIS or EUC in Japanese (cyswit, lhedbc01), which no page of the class library names, and the class library of Personal COBOL for Windows 1.1 has no source of DBCSCharacterArray"),
            "{page}"
        );
    }
    for &(page, method) in DBCS_PICX_PAGES {
        let client = refused_class_client("dbcspicx", "dbcspicx", method);
        assert_eq!(
            outcome_in(&[&client], Dialect::MicroFocus),
            "not supported: dbcspicx, whose \"size\" is \"the length in characters\" (cldbpi0c), as which bytes are double-byte characters depends on a double-byte environment, and no page tells what makes a run one (clbase14, lhdbcs01, lhedbc01)",
            "{page}"
        );
    }
    for &(page, method) in MESSAGE_FILE_PAGES {
        let client = refused_class_client("MessageFileHandler", "msgfh", method);
        assert_eq!(
            outcome_in(&[&client], Dialect::MicroFocus),
            format!("not supported: {method:?} of MessageFileHandler, which \"will register National Language files, allowing messages to be retrieved from them\" (clmsgf00): \"getMessage\" reads them in the format .lng, which no page describes (clmsgf04; opfwex tells only that mfmsg makes one of a file .err), and without it a MessageFileHandler only holds names, which \"getLanguageLibrary\" and \"getLanguageFilename\" give back in objects of a class which no page tells (clmsgf03, clmsgf05)"),
            "{page}"
        );
    }
}


#[test]
fn micro_focus_dbcs_character_array() {
    // "It is illegal to create instances of DBCSCharacterArray in a single-byte environment"
    // (cldbar00 of the copy of Server Express 4.0 SP2). Whether the run is in a double-byte
    // environment is the system's: "isDBCSEnvironment" of base.cbl of Personal COBOL 1.1 asks
    // CBL_GET_OS_INFO; MF-run sets no run.dbcs-environment.
    assert_eq!(
        mf_characters("INVOKE DBCSCharacterArray \"withLengthValue\" USING I X RETURNING S"),
        "not supported: \"withLengthValue\" of DBCSCharacterArray: \"It is illegal to create instances of DBCSCharacterArray in a single-byte environment\" (cldbar00), and whether the run is in a double-byte environment is the system's (clbase14): set run.dbcs-environment to true or false in the rules"
    );
}

/// [MF] A program with an object O of a class written in COBOL, and DBCSCharacterArray.
fn dbcs_environment(statements: &str) -> [String; 2] {
    let all = [("Doer", "doer"), ("Base", "base")];
    let doer = mf_class_of("Doer INHERITS FROM Base", "Doer", &all, "", "");
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Doer IS CLASS \"doer\"\n    DBCSCharacterArray IS CLASS \"dbcsarry\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 R PIC 99 COMP-5.\n01 I PIC S9(9) COMP-5 VALUE 6.\n01 X PIC X(6) VALUE \"banana\".\n\
         PROCEDURE DIVISION.\nINVOKE Doer \"new\" RETURNING O\n{statements}\n    STOP RUN.\n"
    );
    [client, doer]
}

/// [MF] The rule run.dbcs-environment: "isDBCSEnvironment" of Base "Answer true if we are in a DBCS
/// environment otherwise return false" (clbase14), which base.cbl of Personal COBOL 1.1 asks
/// CBL_GET_OS_INFO; "It is illegal to create instances of DBCSCharacterArray in a single-byte
/// environment" (cldbar00), and in a double-byte one a character has one byte or two (cldbar0l,
/// cldbar0i) by the code set of the locale, the codepage of LANG (cyaenv): Shift-JIS or EUC in
/// Japanese (cyswit, lhedbc01), which no page of the class library names.
#[test]
fn micro_focus_dbcs_environment() {
    let asked = "INVOKE O \"isDBCSEnvironment\" RETURNING R\nDISPLAY R\nINVOKE Doer \"isDBCSEnvironment\" RETURNING R\nDISPLAY R";
    let made = "INVOKE DBCSCharacterArray \"withLengthValue\" USING I X RETURNING S";
    let [client, doer] = dbcs_environment(asked);
    assert_eq!(outcome_with_run(&[&client, &doer], "dbcs-environment = true"), "001\n001\n");
    assert_eq!(outcome_with_run(&[&client, &doer], "dbcs-environment = false"), "000\n000\n");
    assert_eq!(
        outcome_in(&[&client, &doer], Dialect::MicroFocus),
        "not supported: the method \"isDBCSEnvironment\" of Base of the class library, as whether the run is in a DBCS environment is the system's, which Base asks CBL_GET_OS_INFO (clbase14, base.cbl of Personal COBOL for Windows 1.1): set run.dbcs-environment to true or false in the rules"
    );
    let [client, doer] = dbcs_environment(made);
    assert_eq!(
        outcome_with_run(&[&client, &doer], "dbcs-environment = false"),
        "not supported: \"withLengthValue\" of DBCSCharacterArray in a single-byte environment, as run.dbcs-environment is false: \"It is illegal to create instances of DBCSCharacterArray in a single-byte environment\" (cldbar00), and no page tells what it does then"
    );
    assert_eq!(
        outcome_with_run(&[&client, &doer], "dbcs-environment = true"),
        "not supported: \"withLengthValue\" of DBCSCharacterArray, as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale, the codepage of LANG (cyaenv), such as Shift-JIS or EUC in Japanese (cyswit, lhedbc01), which no page of the class library names, and the class library of Personal COBOL for Windows 1.1 has no source of DBCSCharacterArray"
    );
}

/// [MF] A program of cobolpicx data and collections of them, for the rule run.dbcs-environment.
fn picx_dbcs_client(statements: &str) -> String {
    format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    cobolpicx IS CLASS \"picx\"\n    COBOLComp5 IS CLASS \"comp5\"\n    \
         Dictionary IS CLASS \"dictinry\"\n    Association IS CLASS \"associtn\"\n    OrderedCollection IS CLASS \"ordrdcll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 C OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 U OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n\
         01 P PIC X(6) VALUE \"banana\".\n01 Q PIC X(6) VALUE \"cherry\".\n01 J PIC X(6) VALUE X\"82A0616E616E\".\n01 E PIC X VALUE X\"82\".\n\
         01 H PIC X(3) VALUE \"key\".\n01 H8 PIC X(3) VALUE X\"82A061\".\n01 V PIC X(4) COMP-5 VALUE 7.\n01 N3 PIC S9(9) COMP-5 VALUE 3.\n\
         01 N6 PIC S9(9) COMP-5 VALUE 6.\n01 I PIC S9(9) COMP-5 VALUE 8.\n01 R PIC 99 COMP-5.\n01 B PIC 99 COMP-X.\n01 D3 PIC 999.\n\
         PROCEDURE DIVISION.\nINVOKE cobolpicx \"newClass\" USING N6 RETURNING C\n{statements}\n    STOP RUN.\n"
    )
}

/// [MF] The rule run.dbcs-environment and cobolpicx: picx.cbl of Personal COBOL for Windows 1.1
/// does otherwise "if not isSBCSEnv", where it asks DBCSCharacterArray: "StringLengthInBytes" of
/// the value of "equalbyLengthValue", "lessThanByLengthValue", "greaterThanByLengthValue" and
/// "greaterThanOrEqualByLengthValue" (clpicx0h, clpicx0l, clpicx0k; picx.cbl, lines 123, 192, 268
/// and 304), which "lessThan" and the others of intrnsic.cbl send (clintr0c); "charLengthInBytes"
/// of the character of "atPut" (clpicx07; line 451); and "isDBCSStringLengthValue" of the value of
/// "setValue" (line 859), which "withValue" sends (clintr0q, intrnsic.cbl), as the methods which make
/// new data do (clpicx02, clpicx05, clpicx0b; lines 353, 544, 712, 755), and "asPicX" of numbers
/// (clcmp505; comp5.cbl, line 326). "asCharacterArray" makes a CharacterArray by "withLengthValue"
/// (clcmp501; comp5.cbl, line 368), whose "setValue" asks the same (chararry.cbl, line 487). A
/// Dictionary compares keys of a template by its "equalbyLengthValue" (cldict0r; dictinry.cbl,
/// line 954), and a collection "ofValues" other data as they are (collectn.cbl, line 269). With
/// false, the single-byte way; with true, refused; without the rule, executed where the bytes read
/// have none of x"80" or more, as those are single-byte in every code set (cyswit, lhedbc01, gsfeat).
#[test]
fn micro_focus_cobolpicx_by_the_dbcs_environment() {
    let picx = "picx.cbl";
    let set = "\"setValue\" of picx.cbl";
    let refused_true = |what: &str, source: &str, asks: &str| {
        format!(
            "not supported: {what} in a double-byte environment, as run.dbcs-environment is true: there {source} of Personal COBOL for Windows 1.1 asks {asks:?} of DBCSCharacterArray, as which bytes make a double-byte character (cldbar0l, cldbar0i) depends on the code set of the locale (cyaenv), which no page of the class library names"
        )
    };
    let refused_unset = |what: &str, source: &str, asks: &str| {
        format!(
            "not supported: {what} with a byte of x\"80\" or more, as in a double-byte environment {source} of Personal COBOL for Windows 1.1 asks {asks:?} of DBCSCharacterArray, by which such a byte may begin a double-byte character, and whether the run is in one is the system's (clbase14): set run.dbcs-environment to true or false in the rules"
        )
    };
    let compared = "INVOKE P AS C \"equalbyLengthValue\" USING N6 Q RETURNING B\nMOVE B TO D3\nDISPLAY D3";
    let compared8 = "INVOKE P AS C \"equalbyLengthValue\" USING N6 J RETURNING B\nMOVE B TO D3\nDISPLAY D3";
    let by_object = "INVOKE C \"new\" RETURNING O\nINVOKE P AS C \"lessThan\" USING O RETURNING R\nDISPLAY R";
    let made8 = "INVOKE C \"withValue\" USING J RETURNING O\nDISPLAY \"done\"";
    let put = "INVOKE P AS C \"atPut\" USING N3 \"N\"\nDISPLAY P";
    let put8 = "INVOKE P AS C \"atPut\" USING N3 E\nDISPLAY \"done\"";
    let set8 = "INVOKE P AS C \"setValue\" USING J\nDISPLAY \"done\"";
    let upper = "INVOKE C \"new\" RETURNING O\nINVOKE O \"asUppercase\" RETURNING A\nDISPLAY \"done\"";
    let number = "INVOKE V AS COBOLComp5 \"asPicX\" RETURNING O\nINVOKE O \"display\"\nINVOKE V AS COBOLComp5 \"asCharacterArray\" RETURNING O\nINVOKE O \"display\"\nDISPLAY \".\"";
    // Of four places, where the hashes of "key" and x"82A061" (clpicx0i, picx.cbl) start at the
    // same one, so that "findKey" compares them (dictinry.cbl).
    let keys = "MOVE 3 TO I\nINVOKE cobolpicx \"newClass\" USING I RETURNING T\nSET A TO NULL\nINVOKE Association \"newClass\" USING T A RETURNING U\n\
                MOVE 4 TO I\nINVOKE Dictionary \"ofValues\" USING U I RETURNING D\nINVOKE C \"new\" RETURNING O\nINVOKE D \"atPut\" USING H O\n\
                INVOKE D \"includesKey\" USING H8 RETURNING R\nDISPLAY R";
    let values = "MOVE 3 TO I\nINVOKE cobolpicx \"newClass\" USING I RETURNING T\nMOVE 8 TO I\nINVOKE OrderedCollection \"ofValues\" USING T I RETURNING D\n\
                  INVOKE D \"add\" USING H8\nINVOKE D \"includes\" USING H8 RETURNING R\nDISPLAY R";
    let dictionary = "\"includesKey\" of a collection, which compares cobolpicx data by \"equalbyLengthValue\",";
    // (statements, with false, without the rule, with true)
    let cases: Vec<(&str, String, String, String)> = vec![
        (compared, "000\n".into(), "000\n".into(), refused_true("\"equalbyLengthValue\" of cobolpicx", picx, "StringLengthInBytes")),
        (compared8, "000\n".into(), refused_unset("\"equalbyLengthValue\" of cobolpicx", picx, "StringLengthInBytes"), refused_true("\"equalbyLengthValue\" of cobolpicx", picx, "StringLengthInBytes")),
        (by_object, "000\n".into(), "000\n".into(), refused_true("\"lessThan\" of cobolpicx", picx, "StringLengthInBytes")),
        (made8, "done\n".into(), refused_unset("\"withValue\" of cobolpicx", set, "isDBCSStringLengthValue"), refused_true("\"withValue\" of cobolpicx", set, "isDBCSStringLengthValue")),
        (put, "baNana\n".into(), "baNana\n".into(), refused_true("\"atPut\" of cobolpicx", picx, "charLengthInBytes")),
        (put8, "done\n".into(), refused_unset("\"atPut\" of cobolpicx", picx, "charLengthInBytes"), refused_true("\"atPut\" of cobolpicx", picx, "charLengthInBytes")),
        (set8, "done\n".into(), refused_unset("\"setValue\" of cobolpicx", set, "isDBCSStringLengthValue"), refused_true("\"setValue\" of cobolpicx", set, "isDBCSStringLengthValue")),
        (upper, "done\n".into(), "done\n".into(), refused_true("\"asUppercase\" of cobolpicx", set, "isDBCSStringLengthValue")),
        (number, "77.\n".into(), "77.\n".into(), refused_true("\"asPicX\" of COBOLComp5", set, "isDBCSStringLengthValue")),
        (keys, "000\n".into(), refused_unset(dictionary, picx, "StringLengthInBytes"), refused_true(dictionary, picx, "StringLengthInBytes")),
        (values, "001\n".into(), "001\n".into(), "001\n".into()),
    ];
    for (statements, single, unset, double) in cases {
        let client = picx_dbcs_client(statements);
        assert_eq!(outcome_with_run(&[&client], "dbcs-environment = false"), single, "false: {statements}");
        assert_eq!(outcome_in(&[&client], Dialect::MicroFocus), unset, "unset: {statements}");
        assert_eq!(outcome_with_run(&[&client], "dbcs-environment = true"), double, "true: {statements}");
    }
    // "asCharacterArray" of a number with true, after "asPicX" with false.
    let client = picx_dbcs_client("INVOKE V AS COBOLComp5 \"asCharacterArray\" RETURNING O\nINVOKE O \"display\"");
    assert_eq!(
        outcome_with_run(&[&client], "dbcs-environment = true"),
        refused_true("\"asCharacterArray\" of COBOLComp5", "\"setValue\" of chararry.cbl", "isDBCSStringLengthValue")
    );
}

#[test]
fn micro_focus_collections_of_values() {
    // A Bag "ofValues" of COBOLComp5, which stores data four bytes long (18.2.1, clbagg0b),
    // counted by value.
    let statements = "INVOKE Bag \"ofValues\" USING COBOLComp5 I RETURNING D\nMOVE 7 TO L\nINVOKE D \"add\" USING L\nINVOKE D \"add\" USING L\n\
                      MOVE 8 TO L\nINVOKE D \"add\" USING L\nMOVE 7 TO L\nINVOKE D \"occurrencesOf\" USING L RETURNING L\nDISPLAY L\n\
                      INVOKE D \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(mf_characters(statements), "+0000000002\n+0000000003\n");
    // An Array "ofValues" of a clone of cobolpicx for three bytes (clintr0j, clseqn0t): "Because
    // a data item is returned, we can show it using the display verb" (7.2).
    let picx3 = "MOVE 3 TO L\nINVOKE cobolpicx \"newClass\" USING L RETURNING T\n";
    let statements = "MOVE 2 TO L\nINVOKE Array \"ofValues\" USING T L RETURNING D\n\
                      MOVE \"abc\" TO H\nMOVE 1 TO L\nINVOKE D \"atPut\" USING L H\nMOVE \"xyz\" TO H\nMOVE 2 TO L\nINVOKE D \"atPut\" USING L H\n\
                      MOVE 1 TO L\nINVOKE D \"at\" USING L RETURNING H\nDISPLAY H\nMOVE \"xyz\" TO H\nINVOKE D \"includes\" USING H RETURNING R\nDISPLAY R";
    assert_eq!(mf_characters(&format!("{picx3}{statements}")), "abc\n001\n");
    // A Dictionary of a clone of Association, with keys of the clone of cobolpicx and data which
    // are objects, as null tells (7.3).
    let statements = "SET A TO NULL\nINVOKE Association \"newClass\" USING T A RETURNING U\nINVOKE Dictionary \"ofValues\" USING U I RETURNING D\n\
                      INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nMOVE \"key\" TO H\nINVOKE D \"atPut\" USING H S\n\
                      INVOKE D \"at\" USING H RETURNING A\nINVOKE A \"display\"\nDISPLAY \"|\"\n\
                      MOVE \"nop\" TO H\nINVOKE D \"includesKey\" USING H RETURNING R\nDISPLAY R\nINVOKE D \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(mf_characters(&format!("{picx3}{statements}")), "banana|\n000\n+0000000001\n");
    // An OrderedCollection and a ValueSet "ofValues" (clseqn0t, clvalu0d), which ignores data equal
    // to one there (clvalu01 of Server Express 1.0).
    let statements = "INVOKE OrderedCollection \"ofValues\" USING COBOLComp5 I RETURNING D\nMOVE 5 TO L\nINVOKE D \"add\" USING L\n\
                      MOVE 3 TO L\nINVOKE D \"addFirst\" USING L\nMOVE 1 TO L\nINVOKE D \"at\" USING L RETURNING L\nDISPLAY L\n\
                      INVOKE ValueSet \"ofValues\" USING COBOLComp5 I RETURNING U\nINVOKE U \"add\" USING L\nINVOKE U \"add\" USING L\n\
                      INVOKE U \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(mf_characters(statements), "+0000000003\n+0000000001\n");
    assert_eq!(
        mf_characters("INVOKE Bag \"ofValues\" USING COBOLComp5 I RETURNING D\nINVOKE D \"add\" USING H"),
        "\"add\" of a Bag of values of 4 bytes with H, which has 3: \"only data of the same length can be stored in collections\" (clintr0j)"
    );
    assert_eq!(
        mf_characters("INVOKE IdentitySet \"ofValues\" USING COBOLComp5 I RETURNING D"),
        unsettled("UOO029", "not supported: an IdentitySet \"ofValues\", whose elements have no object references to compare, as the class library reference does not tell how it compares them")
    );
    assert_eq!(
        mf_characters("MOVE 9 TO L\nINVOKE cobolcompx \"newClass\" USING L RETURNING T"),
        unsettled("UOO115", "not supported: \"newClass\" of cobolcompx for data of 9 bytes, as it stores data of 1 to 8 bytes, or of a size which the class library reference does not tell")
    );
}

#[test]
fn micro_focus_working_storage_of_objects() {
    // OOCTRL(+W): "the Working-Storage Section is treated as the Object-Storage Section" (lrooxt
    // of Server Express 2.0, HRLHLHOOXT01, HRCDRHCDIR4U), each object with its own copy.
    let object = [
        "WORKING-STORAGE SECTION.\n01 Hits PIC 9 VALUE 0.\n".to_string(),
        mf_method("hit", "", "", "ADD 1 TO Hits"),
        mf_method("hits", "LINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", "MOVE Hits TO L"),
    ];
    let class_object = ["WORKING-STORAGE SECTION.\n01 Made PIC 9 VALUE 0.\n".to_string(), mf_method("made", "LINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", "ADD 1 TO Made\nMOVE Made TO L")];
    let class = mf_class("Account INHERITS FROM Base", "", &class_object.concat(), &object.concat());
    let data = "01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 H PIC 9.";
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"new\" RETURNING B\n\
                      INVOKE A \"hit\"\nINVOKE A \"hit\"\nINVOKE B \"hit\"\n\
                      INVOKE A \"hits\" RETURNING H\nDISPLAY H\nINVOKE B \"hits\" RETURNING H\nDISPLAY H\n\
                      INVOKE Account \"made\" RETURNING H\nINVOKE Account \"made\" RETURNING H\nDISPLAY H";
    assert_eq!(mf_run(data, statements, &format!("$SET OOCTRL(+W)\n{class}")), "2\n1\n2\n");
    // Which one is the default, the manuals do not agree: +W on the page of the directive of
    // Visual COBOL, -W in the references of native OO COBOL and the directives of Server Express.
    let client = mf_client(data, "");
    let mf = Dialect::MicroFocus;
    refused(&[&client, &class], mf, "not supported: the WORKING-STORAGE of an object or class object without OOCTRL(+W)");
    // Up to level 11 all pages give -W: cyadir of Server Express 1.0 to 2.2 SP1, lrooxt of Object
    // COBOL 4.1, Net Express 3.0 and 3.1 and Server Express 2.0 and 2.2 SP1. From level 12 on those
    // of one version disagree (optrbl and cyadir of Server Express 4.0 SP2, HRCDRHCDIR4U and
    // HRLHLHOOXT01 of Visual COBOL 8.0 and 11.0).
    let sources = [mf_client(data, statements), class.clone()];
    let sources: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
    assert_eq!(outcome_at(&sources, mf, Some("MF:LEVEL-11")), "3\n3\n2\n");
    assert_eq!(outcome_at(&sources, mf, Some("MF:SX-2.0")), "3\n3\n2\n");
    let wrong = lowered_at(&sources, mf, Some("MF:LEVEL-12")).err().unwrap_or_default();
    assert!(wrong.contains("without OOCTRL(+W) or (-W), as from level 12 on the pages of one version disagree on the default"), "{wrong}");
    // With -W "the Compiler interprets the Working Storage Section in a factory (class object) or
    // instance object source element as a Working-Storage Section .. The scope of the
    // Working-Storage Section is restricted to the factory (class object) or instance object in
    // which the section appears" (opmfdi of Server Express 4.0 SP2): one copy, which A and B share.
    assert_eq!(mf_run(data, statements, &format!("$SET OOCTRL(-W)\n{class}")), "3\n3\n2\n");
    // "You can code an Object-Storage Section too" (opmfdi), of which each object has its own copy.
    let both = [
        "WORKING-STORAGE SECTION.\n01 Hits PIC 9 VALUE 0.\nOBJECT-STORAGE SECTION.\n01 Mine PIC 9 VALUE 0.\n".to_string(),
        mf_method("hit", "", "", "ADD 1 TO Hits\nADD 1 TO Mine\nDISPLAY Hits \" \" Mine"),
    ];
    let both = mf_class("Account INHERITS FROM Base", "", "", &both.concat());
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE Account \"new\" RETURNING B\nINVOKE A \"hit\"\nINVOKE A \"hit\"\nINVOKE B \"hit\"";
    assert_eq!(mf_run(data, statements, &format!("$SET OOCTRL(-W)\n{both}")), "1 1\n2 2\n3 1\n");
    // With +W "a .. Object-Storage Section .. must not be specified" (cyadir of Server Express 2.0,
    // HRCDRHCDIR4U of Visual COBOL 11.0).
    refused(&[&client, &format!("$SET OOCTRL(+W)\n{both}")], mf, "so an OBJECT-STORAGE SECTION must not be given too");
    // That of a method keeps its values with -W (HRLHLHOOXT07); with +W it is "Working-Storage to
    // mean Local-Storage in methods" (cyadir of Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2; those
    // of Visual COBOL do not tell of it), so each call starts from its VALUE.
    let counting = mf_method("count", "WORKING-STORAGE SECTION.\n01 Calls PIC 9 VALUE 0.\nLINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", "ADD 1 TO Calls\nMOVE Calls TO L");
    let counter = mf_class("Account INHERITS FROM Base", "", "", &counting);
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE A \"count\" RETURNING H\nINVOKE A \"count\" RETURNING H\nDISPLAY H";
    assert_eq!(mf_run(data, statements, &format!("$SET OOCTRL(-W)\n{counter}")), "2\n");
    refused(&[&client, &counter], mf, "not supported: the WORKING-STORAGE of a method without OOCTRL(-W)");
    assert_eq!(mf_run(data, statements, &format!("$SET OOCTRL(+W)\n{counter}")), "1\n");
    let sources = [mf_client(data, statements), counter.clone()];
    let sources: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
    assert_eq!(outcome_at(&sources, mf, Some("MF:LEVEL-11")), "2\n");
    // "When Working-Storage is used to mean Local-Storage .. a Local-Storage Section .. must not be
    // specified" (cyadir of Server Express 2.0).
    let both = mf_method("count", "WORKING-STORAGE SECTION.\n01 Calls PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 Here PIC 9.\nLINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", "ADD 1 TO Calls\nMOVE Calls TO L");
    let both = mf_class("Account INHERITS FROM Base", "", "", &both);
    refused(&[&client, &format!("$SET OOCTRL(+W)\n{both}")], mf, "so a LOCAL-STORAGE SECTION must not be given too");
}

/// [MF] Data of a method without the header of its section is its local storage: "A method can also
/// have data of its own; you can declare the following types of storage section in a method: Local
/// storage .. Linkage" (opmeth of Server Express 4.0 SP2), and the method "add" of opclap (Server
/// Express 4.0 SP2) has `01 newEntry` right after METHOD-ID, before its LINKAGE SECTION, as setValue
/// of chararry.cbl of the class library of Personal COBOL 1.1 (1996) has; in managed COBOL it is the
/// local-data-item of method-specification (GUID-2D5E9319, page GUID-09EFFEEC, from 2.1). Each call
/// starts from the VALUE, as with LOCAL-STORAGE SECTION, and without OOCTRL.
#[test]
fn micro_focus_method_data_without_section_header_opmeth() {
    let data = "01 A OBJECT REFERENCE.\n01 H PIC 9.";
    let statements = "INVOKE Account \"new\" RETURNING A\nINVOKE A \"count\" RETURNING H\nINVOKE A \"count\" RETURNING H\nDISPLAY H";
    let mf = Dialect::MicroFocus;
    for section in ["", "LOCAL-STORAGE SECTION.\n"] {
        let counting = mf_method("count", &format!("{section}01 Calls PIC 9 VALUE 0.\nLINKAGE SECTION.\n01 L PIC 9."), " RETURNING L", "ADD 1 TO Calls\nMOVE Calls TO L");
        let counter = mf_class("Account INHERITS FROM Base", "", "", &counting);
        let sources = [mf_client(data, statements), counter.clone()];
        let sources: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
        for level in [None, Some("MF:SX-2.0"), Some("MF:SX-4.0-SP2"), Some("MF:LEVEL-16")] {
            assert_eq!(outcome_at(&sources, mf, level), "1\n", "{section:?} {level:?}");
        }
    }
}

#[test]
fn micro_focus_parameter_types() {
    // OOCTRL(+P) makes the types of parameters known for COM, and "the number of parameters in
    // any method called or declared is limited to 31, plus an optional return value" (optrbl of
    // Server Express 4.0 SP2, HRCDRHCDIR4U of Visual COBOL 8.0 and 11.0). The default is -P.
    let names = |n: usize| (1..=n).map(|i| format!("P{i}")).collect::<Vec<_>>().join(" ");
    let items = |n: usize| (1..=n).map(|i| format!("01 P{i} PIC 9 VALUE {}.\n", i % 10)).collect::<String>();
    let class = |n: usize| {
        let linkage = format!("LINKAGE SECTION.\n{}", (1..=n).map(|i| format!("01 P{i} PIC 9.\n")).collect::<String>());
        let method = mf_method("take", &linkage, &format!(" USING {}", names(n)), &format!("DISPLAY P1 P{n}"));
        mf_class("Account INHERITS FROM Base", "", "", &method)
    };
    let data = |n: usize| format!("01 A OBJECT REFERENCE.\n{}", items(n));
    let statements = |n: usize| format!("INVOKE Account \"new\" RETURNING A\nINVOKE A \"take\" USING {}", names(n));
    assert_eq!(mf_run(&data(31), &statements(31), &format!("$SET OOCTRL(+P)\n{}", class(31))), "11\n");
    assert_eq!(mf_run(&data(32), &statements(32), &class(32)), "12\n");
    let mf = Dialect::MicroFocus;
    let expected = "32 parameters, but OOCTRL(+P) allows 31 at most";
    refused(&[&mf_client(&data(32), &statements(32)), &format!("$SET OOCTRL(+P)\n{}", class(32))], mf, expected);
    refused(&[&format!("$SET OOCTRL(+P)\n{}", mf_client(&data(32), &statements(32))), &class(32)], mf, expected);
    // -P after +P lifts it.
    assert_eq!(mf_run(&data(32), &statements(32), &format!("$SET OOCTRL(+P)\n$SET OOCTRL(-P)\n{}", class(32))), "12\n");
}

/// [MF] A class which inherits from another, with the files of these classes in CLASS-CONTROL.
fn mf_class_of(head: &str, word: &str, controls: &[(&str, &str)], class_object: &str, object: &str) -> String {
    let controls: Vec<String> = controls.iter().map(|(c, f)| format!("    {c} IS CLASS \"{f}\"")).collect();
    format!(
        "CLASS-ID. {head}.\nOBJECT SECTION.\nCLASS-CONTROL.\n{}.\n\
         CLASS-OBJECT.\n{class_object}\nEND CLASS-OBJECT.\nOBJECT.\n{object}\nEND OBJECT.\nEND CLASS {word}.\n",
        controls.join("\n")
    )
}

#[test]
fn micro_focus_invoke_as() {
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolcompx IS CLASS \"compx\"\n    \
             cobolpicx IS CLASS \"picx\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C OBJECT REFERENCE.\n01 V PIC X(4) COMP-5 VALUE 7.\n\
             01 K PIC X(4) COMP-X VALUE 5.\n01 W PIC X(2) COMP-5.\n01 P PIC X(6) VALUE \"banana\".\n01 Q PIC X(6) VALUE \"cherry\".\n01 X PIC X(2).\n\
             01 N PIC S9(9) COMP-5 VALUE 6.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let run = |statements: &str| outcome_in(&[&client(statements)], Dialect::MicroFocus);
    // "You can send a message to COBOL intrinsic data by using INVOKE...AS"; it "uses the data item
    // as an instance of the cloned class" (opfwin): "size" and "sizeInBytes" (clintr0l,
    // clintr0n), "isComp5" and "isCompX" (clcmp50a, clcmpx09), "display" of cobolpicx (clpicx0f)
    // and "setValue", which reads "the current size of the Intrinsic" (clintr0k), of an intrinsic
    // class and of a clone of one which "newClass" made (clintr0j).
    let used = "INVOKE V AS COBOLComp5 \"size\" RETURNING L\nDISPLAY L\nINVOKE V AS COBOLComp5 \"isComp5\" RETURNING R\nDISPLAY R\n\
                INVOKE K AS cobolcompx \"isCompX\" RETURNING R\nDISPLAY R\nINVOKE cobolpicx \"newClass\" USING N RETURNING C\n\
                INVOKE P AS C \"display\"\nDISPLAY \".\"\nINVOKE P AS C \"setValue\" USING Q\nDISPLAY P\nINVOKE P AS C \"sizeInBytes\" RETURNING L\nDISPLAY L";
    assert_eq!(run(used), "+0000000004\n001\n001\nbanana.\ncherry\n+0000000006\n");
    // What the pages do not tell.
    assert_eq!(
        run("INVOKE W AS COBOLComp5 \"size\" RETURNING L"),
        unsettled("UOO118", "not supported: INVOKE W AS a class of data of 4 bytes, as W has 2 and the manual does not tell which bytes the instance has then")
    );
    // "Convert this comp-5 to a characterArray representation in HEX" (clcmp504) does not tell
    // the case, the width or the order of the digits, and the source of 1996 has no such method.
    assert_eq!(
        run("INVOKE V AS COBOLComp5 \"asHEX\" RETURNING C"),
        "not supported: the method \"asHEX\" of intrinsic data, which INVOKE ... AS sends a message to, of COBOLComp5"
    );
    assert_eq!(run("INVOKE V AS C \"size\" RETURNING L"), "INVOKE ... AS takes an intrinsic class or a clone of one, but C is not one");
    // The object views other than AS OBJECT (see micro_focus_invoke_as_object), which no page of
    // Object COBOL tells.
    refused(&[&client("INVOKE C AS UNIVERSAL \"size\" RETURNING L")], Dialect::MicroFocus, "not supported: INVOKE C AS UNIVERSAL, of which the manual of Object COBOL tells nothing");
    assert_eq!(
        run("INVOKE cobolpicx \"newClass\" USING N RETURNING C\nINVOKE P AS C \"setValue\" USING X"),
        "\"setValue\" reads 6 bytes, the size of the intrinsic, but X has 2, so it would read past its end"
    );
}

/// [MF] Instances of the intrinsic classes, which "new" and "withValue" make (clintr0i, clintr0q),
/// and "withLength" and "withLengthValue" of cobolpicx (clpicx0p, clpicx0q), and the methods which
/// take or give back one, by the pages of Server Express 4.0 SP2 and, where they are silent, the
/// source of the class library of Personal COBOL for Windows 1.1 (1996: intrnsic.cbl, comp5.cbl,
/// compx.cbl, picx.cbl).
#[test]
fn micro_focus_intrinsic_instances() {
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolcompx IS CLASS \"compx\"\n    \
             cobolpicx IS CLASS \"picx\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n\
             01 B2 OBJECT REFERENCE.\n01 C2 OBJECT REFERENCE.\n01 E2 OBJECT REFERENCE.\n01 S2 OBJECT REFERENCE.\n01 V PIC X(4) COMP-5 VALUE 7.\n\
             01 M PIC X(4) COMP-5 VALUE 9.\n01 G PIC X(4) COMP-5.\n01 P PIC X(6) VALUE \"banana\".\n01 Q PIC X(6) VALUE \"cherry\".\n01 Y PIC X(6) VALUE \"BANANA\".\n\
             01 T PIC X(6) VALUE \" ab   \".\n01 NA PIC X(2) VALUE \"na\".\n01 U8 PIC X(8).\n01 E PIC X.\n\
             01 LN.\n    03 PIC XX VALUE \"ab\".\n    03 PIC X VALUE X\"0A\".\n    03 PIC XXX VALUE \"cde\".\n    03 PIC XX VALUE X\"0A0A\".\n    03 PIC X VALUE \"f\".\n\
             01 N0 PIC S9(9) COMP-5 VALUE 0.\n01 N2 PIC S9(9) COMP-5 VALUE 2.\n01 N3 PIC S9(9) COMP-5 VALUE 3.\n01 N4 PIC S9(9) COMP-5 VALUE 4.\n\
             01 N6 PIC S9(9) COMP-5 VALUE 6.\n01 N7 PIC S9(9) COMP-5 VALUE 7.\n01 N9 PIC S9(9) COMP-5 VALUE 9.\n01 L PIC S9(9) COMP-5.\n01 W PIC 9(9) COMP-5.\n\
             01 R PIC 99 COMP-5.\n01 B PIC 99 COMP-X.\n01 D PIC 999.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        );
        outcome_in(&[&client], Dialect::MicroFocus)
    };
    // Numbers: the comparisons with another instance (clintr0c, clintr03, clintr08), "getValue"
    // and "setValue" (clintr06, clintr0k), "hash" (clcmp509), "asCompX", a new instance of the same
    // value (clcmp503), "asCOMP5", the instance itself, or with INVOKE ... AS a new one (clcmp502),
    // and "asPicX" (clcmp505); "finalize" of Base (clbase0u).
    let numbers = "INVOKE COBOLComp5 \"withValue\" USING V RETURNING O\nINVOKE COBOLComp5 \"withValue\" USING M RETURNING A\n\
                   INVOKE O \"lessThan\" USING A RETURNING R\nDISPLAY R\nINVOKE O \"equal\" USING A RETURNING R\nDISPLAY R\n\
                   INVOKE A \"greaterThanOrEqual\" USING O RETURNING R\nDISPLAY R\nINVOKE O \"getValue\" RETURNING G\nDISPLAY G\n\
                   INVOKE O \"setValue\" USING M\nINVOKE O \"equal\" USING A RETURNING R\nDISPLAY R\nINVOKE O \"hash\" RETURNING L\nDISPLAY L\n\
                   INVOKE O \"asCompX\" RETURNING C2\nINVOKE C2 \"isCompX\" RETURNING R\nDISPLAY R\nINVOKE C2 \"asCharacterArray\" RETURNING E2\n\
                   INVOKE E2 \"display\"\nINVOKE O \"asCOMP5\" RETURNING E2\nIF E2 = O DISPLAY \"self\" END-IF\nINVOKE O \"asPicX\" RETURNING S2\n\
                   INVOKE S2 \"display\"\nDISPLAY \".\"\nINVOKE V AS COBOLComp5 \"asCOMP5\" RETURNING E2\nIF E2 NOT = O INVOKE E2 \"getValue\" RETURNING G END-IF\n\
                   DISPLAY G\nINVOKE O \"finalize\" RETURNING O\nIF O = NULL DISPLAY \"gone\" END-IF";
    assert_eq!(run(numbers), "001\n000\n001\n0000000007\n001\n+0000000009\n001\n9self\n9.\n0000000007\ngone\n");
    // Characters: "compareTo" (clpicx0a), "equalsIgnoreCase" (clpicx0g), "indexOfString"
    // (clpicx0j), "concat", which with INVOKE ... AS gives back data (clpicx0b), "asUppercase" and
    // "trimBlanks" of an instance, which give back instances (clpicx05, clpicx0o), "withLength" of
    // low-values (clpicx0p), "new" (clintr0i), "atPut" (clpicx07), and "asSeparateLines"
    // (clpicx04).
    let characters = "INVOKE cobolpicx \"withLengthValue\" USING N6 P RETURNING O\nINVOKE cobolpicx \"withLengthValue\" USING N6 Q RETURNING A\n\
                      INVOKE O \"compareTo\" USING A RETURNING L\nDISPLAY L\nINVOKE A \"compareTo\" USING O RETURNING L\nDISPLAY L\n\
                      INVOKE cobolpicx \"withLengthValue\" USING N6 Y RETURNING B2\nINVOKE O \"equalsIgnoreCase\" USING B2 RETURNING B\nMOVE B TO D\nDISPLAY D\n\
                      INVOKE cobolpicx \"withLengthValue\" USING N2 NA RETURNING S2\nINVOKE O \"indexOfString\" USING S2 N3 RETURNING W\nDISPLAY W\n\
                      INVOKE O \"indexOfString\" USING S2 N4 RETURNING W\nDISPLAY W\nINVOKE O \"indexOfString\" USING S2 N6 RETURNING W\nDISPLAY W\n\
                      INVOKE O \"concat\" USING S2 RETURNING C2\nINVOKE C2 \"size\" RETURNING L\nDISPLAY L\nINVOKE C2 \"display\"\nDISPLAY \".\"\n\
                      INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE P AS C \"concat\" USING S2 RETURNING U8\nDISPLAY U8\n\
                      INVOKE O \"asUppercase\" RETURNING C2\nINVOKE C2 \"display\"\nDISPLAY \".\"\nINVOKE cobolpicx \"withLengthValue\" USING N6 T RETURNING C2\n\
                      INVOKE C2 \"trimBlanks\" RETURNING E2\nINVOKE E2 \"size\" RETURNING L\nDISPLAY L\nINVOKE E2 \"display\"\nDISPLAY \".\"\n\
                      INVOKE cobolpicx \"withLength\" USING N3 RETURNING C2\nINVOKE C2 \"at\" USING N2 RETURNING E\nIF E = LOW-VALUE DISPLAY \"low\" END-IF\n\
                      INVOKE cobolpicx \"new\" RETURNING C2\nINVOKE C2 \"size\" RETURNING L\nDISPLAY L\nINVOKE O \"atPut\" USING N3 \"N\"\nINVOKE O \"display\"\n\
                      DISPLAY \".\"\nINVOKE cobolpicx \"withLengthValue\" USING N9 LN RETURNING C2\nINVOKE C2 \"asSeparateLines\" RETURNING A\n\
                      INVOKE A \"size\" RETURNING L\nDISPLAY L\nINVOKE A \"at\" USING N2 RETURNING E2\nINVOKE E2 \"display\"\nDISPLAY \".\"";
    assert_eq!(
        run(characters),
        "-0000000001\n+0000000001\n001\n0000000003\n0000000005\n0000000000\n+0000000008\nbananana.\nbananana\nBANANA.\n+0000000002\nab.\nlow\n+0000000001\nbaNana.\n+0000000003\ncde.\n"
    );
    // "description" of cobolpicx: that of a CharacterArray of its characters (clpicx0e, picx.cbl),
    // which are between quotation marks (chararry.cbl).
    let picx = "INVOKE cobolpicx \"withLengthValue\" USING N6 P RETURNING O\n";
    assert_eq!(run(&format!("{picx}INVOKE O \"description\" RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"")), "\"banana\".\n");
    // What neither the pages nor the source tell.
    assert_eq!(
        run("INVOKE COBOLComp5 \"new\" RETURNING O\nINVOKE O \"asHEX\" RETURNING A"),
        "not supported: the method \"asHEX\" of an instance of COBOLComp5 of the class library"
    );
    assert_eq!(
        run(&format!("{picx}INVOKE O \"lessThan\" USING C RETURNING R")),
        "not supported: \"lessThan\" with C, which does not refer to an instance of an intrinsic class, as only the size and the value of one are known to it"
    );
    assert_eq!(
        run(&format!("{picx}INVOKE O \"indexOfString\" USING O N7 RETURNING W")),
        "N7 is 7, which is outside the bounds of the cobolpicx data, 1 to 6, for \"indexOfString\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    assert_eq!(
        run("INVOKE cobolpicx \"withLength\" USING N0 RETURNING O"),
        "not supported: \"withLength\" of cobolpicx for data of 0 bytes, as \"newClass\", which it sends, makes a clone for 1 byte or more"
    );
    reached(&run(&format!("{picx}INVOKE O \"getAddress\" RETURNING A")), "UOO120", "not supported: \"getAddress\" of cobolpicx (clintr05)");
}

/// [MF] SignedCobolComp5, which "stores a signed COBOL pic x(n) comp-5" (clscm500), a subclass of
/// COBOLComp5 with "lessThanbyLengthValue" and "GreaterThanbyLengthValue" of its own (clscm506,
/// clscm505), and dbcspicx, which is refused.
#[test]
fn micro_focus_signed_comp5() {
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    COBOLComp5 IS CLASS \"comp5\"\n    SignedCobolComp5 IS CLASS \"scomp5\"\n    \
             SortedCollection IS CLASS \"srtdclln\"\n    dbcspicx IS CLASS \"dbcspicx\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\n\
             01 A OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n01 NEG PIC S9(9) COMP-5 VALUE -2.\n01 POS PIC S9(9) COMP-5 VALUE 3.\n01 M1 PIC S9(4) COMP-5 VALUE -1.\n\
             01 N2 PIC S9(9) COMP-5 VALUE 2.\n01 N3 PIC S9(9) COMP-5 VALUE 3.\n01 N4 PIC S9(9) COMP-5 VALUE 4.\n01 L PIC S9(9) COMP-5.\n01 W PIC 9(9) COMP-5.\n\
             01 R PIC 99 COMP-5.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        );
        outcome_in(&[&client], Dialect::MicroFocus)
    };
    // With a sign, where COBOLComp5 has none (comp5.cbl); "equalbyLengthValue" of COBOLComp5
    // (clscm5zz), for data of one length; "asCharacterArray" (clscm501) and "hash" (clcmp509);
    // "asCOMP5" gives an instance of SignedCobolComp5 (clcmp502); the class methods "maximumSize"
    // and "isComp5" (clscm504); instances and their comparisons (clintr0q, clintr0c); and a
    // SortedCollection of values in order with the sign.
    let signed = "INVOKE NEG AS SignedCobolComp5 \"lessThanbyLengthValue\" USING N4 POS RETURNING R\nDISPLAY R\n\
                  INVOKE NEG AS SignedCobolComp5 \"GreaterThanbyLengthValue\" USING N4 POS RETURNING R\nDISPLAY R\n\
                  INVOKE NEG AS COBOLComp5 \"lessThanbyLengthValue\" USING N4 POS RETURNING R\nDISPLAY R\n\
                  INVOKE NEG AS SignedCobolComp5 \"lessThanbyLengthValue\" USING N2 M1 RETURNING R\nDISPLAY R\n\
                  INVOKE NEG AS SignedCobolComp5 \"equalbyLengthValue\" USING N4 NEG RETURNING R\nDISPLAY R\n\
                  INVOKE POS AS SignedCobolComp5 \"asCharacterArray\" RETURNING O\nINVOKE O \"display\"\nDISPLAY \".\"\n\
                  INVOKE POS AS SignedCobolComp5 \"hash\" RETURNING L\nDISPLAY L\nINVOKE POS AS SignedCobolComp5 \"asCOMP5\" RETURNING O\n\
                  INVOKE O \"GreaterThanbyLengthValue\" USING N4 NEG RETURNING R\nDISPLAY R\nINVOKE SignedCobolComp5 \"maximumSize\" RETURNING W\nDISPLAY W\n\
                  INVOKE SignedCobolComp5 \"isComp5\" RETURNING R\nDISPLAY R\nINVOKE SignedCobolComp5 \"withValue\" USING NEG RETURNING O\n\
                  INVOKE SignedCobolComp5 \"withValue\" USING POS RETURNING A\nINVOKE O \"lessThan\" USING A RETURNING R\nDISPLAY R\n\
                  INVOKE SortedCollection \"ofValues\" USING SignedCobolComp5 N3 RETURNING D\nINVOKE D \"add\" USING POS\nINVOKE D \"add\" USING NEG\n\
                  INVOKE D \"first\" RETURNING L\nDISPLAY L";
    assert_eq!(run(signed), "001\n000\n000\n001\n001\n3.\n+0000000003\n001\n0000000008\n001\n001\n-0000000002\n");
    // What the pages do not tell.
    assert_eq!(
        run("INVOKE NEG AS SignedCobolComp5 \"equalbyLengthValue\" USING N2 M1 RETURNING R"),
        "not supported: \"equalbyLengthValue\" of SignedCobolComp5 data of 4 bytes with 2 bytes where one is negative, as the class compares for \"less than\" with a sign (clscm506) and for \"equal\" by the method of COBOLComp5, without one (clscm5zz, comp5.cbl)"
    );
    assert_eq!(
        run("INVOKE NEG AS SignedCobolComp5 \"asCharacterArray\" RETURNING O"),
        "not supported: \"asCharacterArray\" of negative SignedCobolComp5 data, as the pages tell \"no leading zeroes\" (clscm501, clscm502) but not how the sign shows"
    );
    assert_eq!(
        run("INVOKE NEG AS SignedCobolComp5 \"asCompX\" RETURNING O"),
        "not supported: \"asCompX\" of negative SignedCobolComp5 data, as cobolcompx holds numbers without a sign, and no page tells what \"the same value\" (clcmp503) is then"
    );
    assert_eq!(
        run("INVOKE dbcspicx \"new\" RETURNING O"),
        "not supported: dbcspicx, whose \"size\" is \"the length in characters\" (cldbpi0c), as which bytes are double-byte characters depends on a double-byte environment, and no page tells what makes a run one (clbase14, lhdbcs01, lhedbc01)"
    );
}

/// [MF] ThreadedCallback: "The ThreadedCallback instance starts a new thread for each "invoke"
/// message you send it" (clmclb02), and threads are not executed.
#[test]
fn micro_focus_threaded_callback() {
    let client = "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    ThreadedCallback IS CLASS \"mcallbck\".\n\
                  DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C OBJECT REFERENCE.\n01 M PIC X(5) VALUE \"greet\".\nPROCEDURE DIVISION.\n\
                  DISPLAY \"before\"\n    INVOKE ThreadedCallback \"new\" USING C M RETURNING C\n    STOP RUN.\n";
    assert_eq!(
        outcome_in(&[client], Dialect::MicroFocus),
        "before\nnot supported: ThreadedCallback, which \"starts a new thread for each \"invoke\" message\" (clmclb02), as threads are not executed"
    );
}

/// [MF] Dependent, "an abstract class" whose superclass is Base: "To use the dependency mechanism,
/// subclass Dependent" (cldepn00). What the pages do not tell, the source of Dependent of Personal
/// COBOL for Windows 1.1 (dependnt.cbl, 1996) does: "addDependent" (cldepn01) adds the dependent
/// and sends it "addAssociate", a method of Dependent; "changed" and "deleted" (cldepn02,
/// cldepn04) send the message with their parameter to each dependent, whose own "changed" is
/// Dependent's unless its class has one; "removeDependent" and "removeDependencies" (cldepn07,
/// cldepn06); and "finalize" removes the links of the object.
#[test]
fn micro_focus_dependent() {
    let all = [("Account", "account"), ("Clerk", "clerk"), ("Plain", "plain"), ("Dependent", "dependnt"), ("Base", "base")];
    let greet = mf_method("greet", "", "", "DISPLAY \"hello\"");
    let account = mf_class_of("Account INHERITS FROM Dependent", "Account", &all, "", &greet);
    let changed = mf_method("changed", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "DISPLAY \"own\"\nINVOKE L \"greet\"");
    let deleted = mf_method("deleted", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "DISPLAY \"gone\"");
    let clerk = mf_class_of("Clerk INHERITS FROM Dependent", "Clerk", &all, "", &format!("{changed}{deleted}"));
    let plain = mf_class_of("Plain INHERITS FROM Base", "Plain", &all, "", "");
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Clerk IS CLASS \"clerk\"\n    \
             Plain IS CLASS \"plain\"\n    CharacterArray IS CLASS \"chararry\"\n    \
             OrderedCollection IS CLASS \"ordrdcll\"\n    Filename IS CLASS \"filename\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n\
             01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 F OBJECT REFERENCE.\n01 FN PIC X(6) VALUE \"a.txt\".\n01 N PIC S9(9) COMP-5 VALUE 6.\n\
             01 X PIC X(6) VALUE \"banana\".\nPROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING A\n    INVOKE Account \"new\" RETURNING B\n\
             INVOKE Clerk \"new\" RETURNING C\n    INVOKE Plain \"new\" RETURNING P\n{statements}\n    STOP RUN.\nEND PROGRAM Shop.\n"
        );
        outcome_in(&[&client, &account, &clerk, &plain], Dialect::MicroFocus)
    };
    // "becomes" of an object with dependents: whether they go with it, the page does not tell
    // (clbase04; UOO056).
    reached(&run("INVOKE A \"addDependent\" USING C\nINVOKE B \"becomes\" USING A"), "UOO056", "not supported: \"becomes\" of an object which has dependents");
    // Its own methods, those of Base, and a method of its own of the name of one of Dependent.
    assert_eq!(run("INVOKE A \"greet\"\nINVOKE A \"display\"\nDISPLAY \".\"\nINVOKE C \"changed\" USING A"), "hello\nan instance of the class account.\nown\nhello\n");
    // The dependent gets the message with the parameter; one without a "changed" of its own sends
    // it on to its dependents; without dependents nothing happens.
    assert_eq!(
        run("INVOKE A \"changed\" USING A\nINVOKE A \"addDependent\" USING B\nINVOKE B \"addDependent\" USING C\nINVOKE A \"changed\" USING A\n\
             INVOKE A \"deleted\" USING P\nINVOKE B \"removeDependent\" USING C\nINVOKE A \"changed\" USING A\nDISPLAY \"none\""),
        "own\nhello\ngone\nnone\n"
    );
    assert_eq!(
        run("INVOKE A \"addDependent\" USING C\nINVOKE A \"addDependent\" USING C\nINVOKE A \"removeDependencies\"\nINVOKE A \"changed\" USING A\n\
             INVOKE A \"addDependent\" USING C\nINVOKE C \"finalize\" RETURNING C\nINVOKE A \"changed\" USING A\nDISPLAY \"none\""),
        "none\n"
    );
    // What neither the pages nor the source tell.
    assert_eq!(
        run("INVOKE A \"addDependent\" USING B\nINVOKE A \"addDependent\" USING C\nINVOKE A \"changed\" USING A"),
        "not supported: \"changed\" of an object with 2 dependents, as it goes to them in the order of an IdentitySet (dependnt.cbl of Personal COBOL 1.1), which no page tells"
    );
    assert_eq!(
        run("INVOKE A \"getDependents\" RETURNING B"),
        "not supported: \"getDependents\" of Dependent, which returns \"a list of dependents\" (cldepn05), as no page tells of which class the list is and dependnt.cbl of Personal COBOL 1.1 has no such method"
    );
    assert_eq!(
        run("INVOKE A \"addDependent\" USING B\nINVOKE B \"addDependent\" USING A\nINVOKE A \"changed\" USING A"),
        "not supported: \"changed\", which comes back to an object which sent it on to its dependents and would go round forever"
    );
    assert_eq!(
        run("INVOKE A \"addDependent\" USING C\nINVOKE A \"changed\""),
        "not supported: \"changed\" without its parameter, which the dependents then get as a null object reference (dependnt.cbl of Personal COBOL 1.1), as no item here holds it"
    );
    // What the source tells of other objects: "addAssociate" is a method of Dependent.
    assert_eq!(
        run("INVOKE A \"addDependent\" USING P"),
        "an object of plain does not understand \"addAssociate\", which \"addDependent\" sends to the dependent (dependnt.cbl of Personal COBOL 1.1), so Base stops the run"
    );
    // Of the class library, a CharacterArray, which is an Array, a Collection and so a Dependent
    // (clchar00, clarry00, clcoll00), and an OrderedCollection: a dependent of them, and one of
    // an object written in COBOL, which gets "changed" (cldepn02) and sends it on; and
    // "removeDependent" (cldepn07), "removeDependencies" (cldepn06) and "finalize".
    let s = "INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE OrderedCollection \"ofReferences\" USING N RETURNING O\n";
    assert_eq!(
        run(&format!(
            "{s}INVOKE S \"addDependent\" USING C\nINVOKE S \"changed\" USING A\nINVOKE A \"addDependent\" USING O\nINVOKE O \"addDependent\" USING C\n\
             INVOKE A \"changed\" USING A\nINVOKE O \"removeDependent\" USING C\nINVOKE A \"changed\" USING A\nINVOKE S \"removeDependencies\"\n\
             INVOKE S \"changed\" USING A\nINVOKE O \"addDependent\" USING C\nINVOKE O \"finalize\" RETURNING O\nINVOKE A \"changed\" USING A\n\
             INVOKE C \"finalize\" RETURNING C\nINVOKE S \"addDependent\" USING B\nINVOKE S \"size\" RETURNING N\nDISPLAY N"
        )),
        "own\nhello\nown\nhello\n+0000000006\n"
    );
    // A Filename, whose superclass is Base (clflnm00), is no Dependent.
    assert_eq!(
        run("INVOKE Filename \"withLengthValue\" USING N FN RETURNING F\nINVOKE A \"addDependent\" USING F"),
        "an object of filename does not understand \"addAssociate\", which \"addDependent\" sends to the dependent (dependnt.cbl of Personal COBOL 1.1), so Base stops the run"
    );
    // The methods which copy the object, "copy" of Base (clbase0d), "asArray" (clcoll03), which
    // sends "withAll" with it, and so "do", which sequence.cbl copies; those which copy an
    // argument, "addAll" (clcoll02) by "do" (collectn.cbl); and
    // "deepCopy" (clcoll0g) of a collection with one in it.
    let copied = |what: &str, how: &str| {
        format!(
            "not supported: {what}, which has dependents or is one, as {how}, and a shallow copy (clbase03) has the same lists of dependents and associates, which the \"finalize\" of the copy empties and destroys (dependnt.cbl of Personal COBOL 1.1), which no page tells of"
        )
    };
    let outcomes: Vec<String> = [
        "INVOKE S \"copy\" RETURNING P",
        "INVOKE S \"asArray\" RETURNING P",
        "INVOKE O \"addAll\" USING S",
        "INVOKE A \"addDependent\" USING S\nINVOKE O \"add\" USING S\nINVOKE O \"deepCopy\" RETURNING P",
    ]
    .iter()
    .map(|statement| run(&format!("{s}INVOKE S \"addDependent\" USING C\n{statement}")))
    .collect();
    assert_eq!(
        outcomes,
        [
            copied("\"copy\" of a CharacterArray", "base.cbl of Personal COBOL 1.1 copies it"),
            copied("\"asArray\" of a CharacterArray", "collectn.cbl of Personal COBOL 1.1 copies it"),
            copied("\"addAll\" of S, a CharacterArray", "\"addAll\" sends it \"do\", which copies it (collectn.cbl of Personal COBOL 1.1)"),
            copied(
                "\"deepCopy\" of an OrderedCollection with a CharacterArray",
                "\"deepCopy\" sends it \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1)"
            ),
        ]
    );
    // A Callback, which is an entryCallback and so a Dependent (clentr00), as the fixture which
    // compiled code and Java run too has it.
    assert_eq!(
        outcome_in(&[&free_fixture("oo-dependent-library-mf")], Dialect::MicroFocus),
        format!("own\nhello\nown\nhello\nnone\n{}", copied("\"copy\" of a CharacterArray", "base.cbl of Personal COBOL 1.1 copies it"))
    );
    // "The notification scheme only works for instances and not classes" (cldepn00).
    assert_eq!(run("INVOKE Account \"changed\" USING A"), "the class object of account does not understand \"changed\", so Base stops the run");
}

/// [MF] "becomes" of Base: "Change references to this object to point to lnkObject and vice versa.
/// Care should be taken when invoking this method. It is not advised to send this message to a
/// class or to send a class as a parameter" (clbase04).
#[test]
fn micro_focus_becomes() {
    let all = [("Account", "account"), ("Clerk", "clerk"), ("Base", "base")];
    let object = [
        "OBJECT-STORAGE SECTION.\n01 Nm PIC X(5).\n".to_string(),
        mf_method("name", "LINKAGE SECTION.\n01 L PIC X(5).", " USING L", "MOVE L TO Nm"),
        mf_method("show", "", "", "DISPLAY Nm"),
        mf_method("swap", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "INVOKE SELF \"becomes\" USING L"),
    ];
    let account = mf_class_of("Account INHERITS FROM Base", "Account", &all, "", &object.concat());
    let clerk = mf_class_of("Clerk INHERITS FROM Base", "Clerk", &all, "", &mf_method("show", "", "", "DISPLAY \"clerk\""));
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Clerk IS CLASS \"clerk\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 K OBJECT REFERENCE.\n\
             01 N OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING A\n    INVOKE Account \"new\" RETURNING B\n\
             INVOKE Clerk \"new\" RETURNING K\n    INVOKE A \"name\" USING \"alpha\"\n    INVOKE B \"name\" USING \"beta \"\n    SET C TO A\n\
             {statements}\n    STOP RUN.\nEND PROGRAM Shop.\n"
        );
        outcome_in(&[&client, &account, &clerk], Dialect::MicroFocus)
    };
    // Each reference to one refers to the other then, with its data and its class.
    assert_eq!(
        run("INVOKE A \"becomes\" USING B\nINVOKE A \"show\"\nINVOKE B \"show\"\nINVOKE C \"show\"\nINVOKE C \"becomes\" USING K\nINVOKE A \"show\"\nINVOKE K \"show\""),
        "beta \nalpha\nbeta \nclerk\nbeta \n"
    );
    // What the page does not tell.
    assert_eq!(run("INVOKE A \"becomes\" USING N"), unsettled("UOO053", "not supported: \"becomes\" with N, which is null, as the page does not tell whether references to the object become null (clbase04)"));
    assert_eq!(
        run("INVOKE A \"becomes\" USING Account"),
        unsettled("UOO054", "not supported: \"becomes\" of a class object or with one, as \"It is not advised to send this message to a class or to send a class as a parameter\" (clbase04) and the page does not tell what it does then")
    );
    assert_eq!(
        run("INVOKE A \"setDelegate\" USING K\nINVOKE B \"becomes\" USING A"),
        unsettled("UOO055", "not supported: \"becomes\" of an object which has a delegate or with one, as the page does not tell whether the delegate goes with the object (clbase04)")
    );
    assert_eq!(
        run("INVOKE A \"swap\" USING B"),
        unsettled("UOO058", "not supported: \"becomes\" while a method of one of the objects is executing, as the page does not tell what its SELF and its data are then (clbase04)")
    );
    assert_eq!(run("INVOKE A \"finalize\" RETURNING N\nINVOKE B \"becomes\" USING C"), "\"becomes\" with C, which refers to an object which \"finalize\" destroyed");
}

/// The methods of the intrinsic classes for intrinsic data (INVOKE ... AS) and for the classes,
/// by the pages of Server Express 4.0 SP2 and, where they are silent, the source of the class
/// library of Personal COBOL for Windows 1.1 (1996: intrnsic.cbl, comp5.cbl, compx.cbl, picx.cbl);
/// CobolPicX32 and PicXToObject (clpi3200, clpixt00).
#[test]
fn micro_focus_intrinsic_methods() {
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolcompx IS CLASS \"compx\"\n    \
             cobolpicx IS CLASS \"picx\"\n    CobolPicX32 IS CLASS \"picx32\"\n    PicXToObject IS CLASS \"picxtoob\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 C OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 V PIC X(4) COMP-5 VALUE 7.\n01 M PIC X(4) COMP-5 VALUE 9.\n\
             01 K PIC X(4) COMP-X VALUE 5.\n01 J PIC X(2) COMP-X VALUE 5.\n01 G PIC X(4) COMP-5.\n01 P PIC X(6) VALUE \"banana\".\n01 Q PIC X(6) VALUE \"cherry\".\n\
             01 T PIC X(6) VALUE \" ab   \".\n01 S PIC X(6) VALUE SPACES.\n01 H PIC X(2) VALUE \"ab\".\n01 U PIC X(6).\n01 E PIC X.\n01 Y PIC X(6) VALUE \"BANANA\".\n\
             01 Z PIC X(32) VALUE \"thirty-two\".\n01 Z2 PIC X(32).\n01 N2 PIC S9(9) COMP-5 VALUE 2.\n01 N3 PIC S9(9) COMP-5 VALUE 3.\n01 N4 PIC S9(9) COMP-5 VALUE 4.\n\
             01 N6 PIC S9(9) COMP-5 VALUE 6.\n01 N9 PIC S9(9) COMP-5 VALUE 9.\n01 L PIC S9(9) COMP-5.\n01 W PIC 9(9) COMP-5.\n01 R PIC 99 COMP-5.\n\
             01 B PIC 99 COMP-X.\n01 D PIC 999.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let run = |statements: &str| outcome_in(&[&client(statements)], Dialect::MicroFocus);
    // "...byLengthValue": numbers without a sign, as comp5.cbl and compx.cbl compare them, of
    // either length (clcmp50b, clcmp508, clcmpx07); characters as COBOL compares them, with spaces
    // after the shorter (clpicx0k, clpicx0h, picx.cbl); "or equal" by "less than" and then "equal"
    // (clintr0f, clintr0g, intrnsic.cbl).
    let compared = "INVOKE V AS COBOLComp5 \"lessThanbyLengthValue\" USING N4 M RETURNING R\nDISPLAY R\n\
                    INVOKE V AS COBOLComp5 \"GreaterThanbyLengthValue\" USING N4 M RETURNING R\nDISPLAY R\n\
                    INVOKE K AS cobolcompx \"equalbyLengthValue\" USING N2 J RETURNING B\nMOVE B TO D\nDISPLAY D\n\
                    INVOKE K AS cobolcompx \"lessThanOrEqualByLengthValue\" USING N2 J RETURNING B\nMOVE B TO D\nDISPLAY D\n\
                    INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\n\
                    INVOKE P AS C \"lessThanbyLengthValue\" USING N6 Q RETURNING B\nMOVE B TO D\nDISPLAY D\n\
                    INVOKE P AS C \"GreaterThanbyLengthValue\" USING N3 Q RETURNING B\nMOVE B TO D\nDISPLAY D\n\
                    INVOKE P AS C \"greaterThanOrEqualByLengthValue\" USING N3 P RETURNING B\nMOVE B TO D\nDISPLAY D\n\
                    INVOKE P AS C \"equalsIgnoreCasebyLengthValue\" USING N6 Y RETURNING B\nMOVE B TO D\nDISPLAY D\n\
                    INVOKE P AS C \"equalsIgnoreCasebyLengthValue\" USING N3 Y RETURNING B\nMOVE B TO D\nDISPLAY D";
    assert_eq!(run(compared), "001\n000\n001\n001\n001\n000\n001\n001\n000\n");
    // "hash" (clcmp509, clcmpx08, clpicx0i) by the sources: the number, and for characters 47
    // times what it has so far and each one, from the last which is not a space back to the first.
    let hashes = "INVOKE V AS COBOLComp5 \"hash\" RETURNING L\nDISPLAY L\nINVOKE K AS cobolcompx \"hash\" RETURNING L\nDISPLAY L\n\
                  INVOKE cobolpicx \"newClass\" USING N2 RETURNING C\nINVOKE H AS C \"hash\" RETURNING L\nDISPLAY L";
    assert_eq!(run(hashes), "+0000000007\n+0000000005\n+0000004703\n");
    // "at" and "atPut" (clpicx06, clpicx07); with INVOKE ... AS "a static will be returned"
    // (clpicx02, clpicx05, clpicx0o, clpicx03), as long as the data.
    let characters = "INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE P AS C \"at\" USING N2 RETURNING E\nDISPLAY E\n\
                      INVOKE P AS C \"atPut\" USING N3 \"N\"\nDISPLAY P\nINVOKE P AS C \"asUppercase\" RETURNING U\nDISPLAY U\n\
                      INVOKE Y AS C \"asLowercase\" RETURNING U\nDISPLAY U\nINVOKE T AS C \"trimBlanks\" RETURNING U\nDISPLAY \"[\" U \"]\"\n\
                      INVOKE Q AS C \"asPicX\" RETURNING U\nDISPLAY U";
    assert_eq!(run(characters), "a\nbaNana\nBANANA\nbanana\n[ab    ]\ncherry\n");
    // "asCharacterArray" and "description" of numbers, "with no leading zeroes" (clcmp501,
    // clcmpx01, clintr02), and of characters (clpicx01); "getValue" (clintr06); truth values of
    // the instance (clintr0b, clintr0a, clpicx0c, clbase12).
    let more = "INVOKE V AS COBOLComp5 \"asCharacterArray\" RETURNING O\nINVOKE O \"display\"\nINVOKE K AS cobolcompx \"description\" RETURNING O\n\
                INVOKE O \"display\"\nINVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE P AS C \"asCharacterArray\" RETURNING O\nINVOKE O \"display\"\n\
                DISPLAY \".\"\nINVOKE M AS COBOLComp5 \"getValue\" RETURNING G\nDISPLAY G\nINVOKE V AS COBOLComp5 \"isIndexed\" RETURNING R\nDISPLAY R\n\
                INVOKE V AS COBOLComp5 \"isComponent\" RETURNING R\nDISPLAY R\nINVOKE P AS C \"containsCharacters\" RETURNING R\nDISPLAY R\n\
                INVOKE P AS C \"isComp5\" RETURNING R\nDISPLAY R";
    assert_eq!(run(more), "75banana.\n0000000009\n001\n000\n001\n000\n");
    // Messages to the classes (clintr01, clcmp507, clpicx09): "maximumSize" of the numbers, 8
    // (18.3.1, comp5.cbl); "size", "storingObjects", "isComp5", "containsCharacters" and
    // "baseClass". CobolPicX32 is cobolpicx for 32 characters, and PicXToObject an Association of
    // a key of CobolPicX32 and an object.
    let classes = "INVOKE COBOLComp5 \"maximumSize\" RETURNING W\nDISPLAY W\nINVOKE cobolpicx \"newClass\" USING N6 RETURNING C\n\
                   INVOKE C \"size\" RETURNING L\nDISPLAY L\nINVOKE C \"storingObjects\" RETURNING R\nDISPLAY R\nINVOKE COBOLComp5 \"isComp5\" RETURNING R\n\
                   DISPLAY R\nINVOKE cobolpicx \"containsCharacters\" RETURNING R\nDISPLAY R\nINVOKE C \"baseClass\" RETURNING O\nINVOKE O \"size\" RETURNING L\n\
                   DISPLAY L\nINVOKE CobolPicX32 \"sizeInBytes\" RETURNING L\nDISPLAY L\nINVOKE Z AS CobolPicX32 \"display\"\nDISPLAY \".\"\n\
                   INVOKE PicXToObject \"keyData\" USING Z C RETURNING A\nINVOKE A \"getkey\" RETURNING Z2\nDISPLAY Z2";
    assert_eq!(run(classes), "0000000008\n+0000000006\n000\n001\n001\n+0000000001\n+0000000032\nthirty-two                      .\nthirty-two                      \n");
    // What neither the pages nor the source tell.
    assert_eq!(
        run("INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE Q AS C \"hash\" RETURNING L"),
        unsettled("UOO064", "not supported: \"hash\" of cobolpicx data whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then")
    );
    assert_eq!(
        run("INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE S AS C \"trimBlanks\" RETURNING U"),
        "not supported: \"trimBlanks\" of cobolpicx data of spaces only, of which the source of the class library would take a part of no length"
    );
    assert_eq!(
        run("INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE P AS C \"getValue\" RETURNING U"),
        "not supported: \"getValue\" of data of 6 bytes, as its page gives back PIC 9(9) COMP-5, four bytes, and the source of 1996 the bytes of the data"
    );
    assert_eq!(
        run("INVOKE V AS COBOLComp5 \"lessThanbyLengthValue\" USING N9 Z RETURNING R"),
        "not supported: \"lessThanbyLengthValue\" of COBOLComp5 with the length 9, as the data it compares with has 1 to 8 bytes"
    );
    assert_eq!(
        run("INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE P AS C \"at\" USING N9 RETURNING E"),
        "N9 is 9, which is outside the bounds of the cobolpicx data, 1 to 6, for \"at\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    // That of cobolpicx is that of intrinsic, "the maximum possible size of instances", in PIC
    // S9(9) COMP-5 (clintr0h): maxnumberbytes of intrnsic.cbl, h"0FFFFFFF" in base.cbl (line 34)
    // of Personal COBOL for Windows 1.1, as picx.cbl does not override it.
    assert_eq!(run("INVOKE cobolpicx \"maximumSize\" RETURNING L\nDISPLAY L"), "+0268435455\n");
}

/// [MF] The methods of intrinsic, COBOLComp5, SignedCobolComp5, cobolcompx and cobolpicx page by
/// page which no other test names. Those of intrinsic for "byLengthValue" "should be implemented
/// by a subclass" (clintr04, clintr09, clintr0e), as the numbers and cobolpicx do.
#[test]
fn micro_focus_intrinsic_classes_page_by_page() {
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolcompx IS CLASS \"compx\"\n    \
             cobolpicx IS CLASS \"picx\"\n    SignedCobolComp5 IS CLASS \"scomp5\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 C OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 V PIC X(4) COMP-5 VALUE 7.\n01 M PIC X(4) COMP-5 VALUE 9.\n\
             01 K PIC X(4) COMP-X VALUE 5.\n01 J PIC X(2) COMP-X VALUE 9.\n01 P PIC X(6) VALUE \"banana\".\n01 Q PIC X(6) VALUE \"cherry\".\n01 Y PIC X(6) VALUE \"BANANA\".\n\
             01 N2 PIC S9(9) COMP-5 VALUE 2.\n01 N4 PIC S9(9) COMP-5 VALUE 4.\n01 N6 PIC S9(9) COMP-5 VALUE 6.\n01 L PIC S9(9) COMP-5.\n01 W PIC 9(9) COMP-5.\n\
             01 R PIC 99 COMP-5.\n01 B PIC 99 COMP-X.\n01 D PIC 999.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let cases: &[(&str, &str, &str)] = &[
        ("clintr04", "INVOKE V AS COBOLComp5 \"equalbyLengthValue\" USING N4 M RETURNING R\nDISPLAY R", "000\n"),
        ("clintr09", "INVOKE M AS COBOLComp5 \"GreaterThanbyLengthValue\" USING N4 V RETURNING R\nDISPLAY R", "001\n"),
        ("clintr0e", "INVOKE V AS COBOLComp5 \"lessThanbyLengthValue\" USING N4 M RETURNING R\nDISPLAY R", "001\n"),
        (
            "clintr07, clintr0d",
            "INVOKE COBOLComp5 \"withValue\" USING V RETURNING O\nINVOKE COBOLComp5 \"withValue\" USING M RETURNING A\n\
             INVOKE A \"greaterThan\" USING O RETURNING R\nDISPLAY R\nINVOKE O \"lessThanOrEqual\" USING A RETURNING R\nDISPLAY R\n\
             INVOKE A \"lessThanOrEqual\" USING O RETURNING R\nDISPLAY R",
            "001\n001\n000\n",
        ),
        (
            "clintr0m, clintr0o, clintr0p, clcmp50d",
            "INVOKE COBOLComp5 \"newClass\" USING N2 RETURNING C\nINVOKE C \"size\" RETURNING L\nDISPLAY L\n\
             INVOKE C \"sizeInBytes\" RETURNING L\nDISPLAY L\nINVOKE C \"storingObjects\" RETURNING R\nDISPLAY R",
            "+0000000002\n+0000000002\n000\n",
        ),
        (
            "clcmp506, clcmp50c",
            "INVOKE COBOLComp5 \"newClass\" USING N2 RETURNING C\nINVOKE C \"baseClass\" RETURNING O\nINVOKE O \"size\" RETURNING L\nDISPLAY L\n\
             INVOKE C \"maximumSize\" RETURNING W\nDISPLAY W",
            "+0000000004\n0000000008\n",
        ),
        ("clscm503", "INVOKE SignedCobolComp5 \"newClass\" USING N2 RETURNING C\nINVOKE C \"baseClass\" RETURNING O\nINVOKE O \"size\" RETURNING L\nDISPLAY L", "+0000000004\n"),
        (
            "clcmpx02, clcmpx03, clcmpx04",
            "INVOKE K AS cobolcompx \"asCOMP5\" RETURNING O\nINVOKE O \"isComp5\" RETURNING R\nDISPLAY R\n\
             INVOKE K AS cobolcompx \"asCompX\" RETURNING O\nINVOKE O \"isCompX\" RETURNING R\nDISPLAY R\n\
             INVOKE K AS cobolcompx \"asPicX\" RETURNING O\nINVOKE O \"display\"\nDISPLAY \".\"",
            "001\n001\n5.\n",
        ),
        (
            "clcmpx05, clcmpx0b, clcmpx0c",
            "INVOKE cobolcompx \"newClass\" USING N2 RETURNING C\nINVOKE C \"size\" RETURNING L\nDISPLAY L\n\
             INVOKE C \"baseClass\" RETURNING O\nINVOKE O \"size\" RETURNING L\nDISPLAY L\nINVOKE cobolcompx \"maximumSize\" RETURNING W\nDISPLAY W",
            "+0000000002\n+0000000004\n0000000008\n",
        ),
        (
            "clcmpx0a",
            "INVOKE K AS cobolcompx \"lessThanbyLengthValue\" USING N2 J RETURNING B\nMOVE B TO D\nDISPLAY D",
            "001\n",
        ),
        (
            "clpicx08, clpicx0d, clpicx0m, clpicx0n",
            "INVOKE cobolpicx \"newClass\" USING N6 RETURNING C\nINVOKE C \"baseClass\" RETURNING O\nINVOKE O \"size\" RETURNING L\nDISPLAY L\n\
             INVOKE P AS C \"containsCharacters\" RETURNING R\nDISPLAY R\nINVOKE P AS C \"equalsIgnoreCasebyLengthValue\" USING N6 Y RETURNING B\n\
             MOVE B TO D\nDISPLAY D\nINVOKE P AS C \"setValue\" USING Q\nDISPLAY P",
            "+0000000001\n001\n001\ncherry\n",
        ),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(pages, statements, expected)| {
            let got = outcome_in(&[&client(statements)], Dialect::MicroFocus);
            (got != *expected).then(|| format!("{pages}: {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn micro_focus_delegation() {
    let account = mf_class_of("Account INHERITS FROM Base", "Account", &[("Account", "account"), ("Base", "base")], "", "");
    let twice = mf_method("twice", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.\n01 R PIC S9(9) COMP-5.", " USING BY VALUE L RETURNING R", "COMPUTE R = 2 * L");
    let not_understood = mf_method("doesNotUnderstand", "", "", "DISPLAY \"clerk\"");
    let clerk = mf_class_of("Clerk INHERITS FROM Base", "Clerk", &[("Clerk", "clerk"), ("Base", "base")], "", &format!("{twice}{not_understood}"));
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Clerk IS CLASS \"clerk\"\n    \
             CharacterArray IS CLASS \"chararry\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n\
             01 C OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 V PIC S9(9) COMP-5 VALUE 21.\n01 T PIC S9(9) COMP-5.\n01 N PIC S9(9) COMP-5 VALUE 6.\n\
             01 X PIC X(6) VALUE \"banana\".\n01 Y PIC X(6).\nPROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING A\n    INVOKE Clerk \"new\" RETURNING C\n\
             {statements}\n    STOP RUN.\nEND PROGRAM Shop.\n"
        );
        outcome_in(&[&client, &account, &clerk], Dialect::MicroFocus)
    };
    // "Specify an object (aDelegate) that acts as the delegate for this object if the message is
    // not understood" (clbase1x): it gets the parameters and gives back what RETURNING gets, as
    // DelegateManager determines "whether a message should be forwarded on (delegated to) another
    // object, when the original receiver has not understood the message" (cldelg00), an object
    // written in COBOL or of the class library; "Remove any delegate for this object" (clbase1r).
    let used = "INVOKE A \"setDelegate\" USING C\nINVOKE A \"twice\" USING BY VALUE V RETURNING T\nDISPLAY T\n\
                INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE A \"setDelegate\" USING S\n\
                INVOKE A \"getValue\" RETURNING Y\nDISPLAY Y\nINVOKE A \"display\"\nDISPLAY \".\"\nINVOKE A \"removeDelegate\"\nINVOKE A \"twice\"";
    assert_eq!(run(used), "+0000000042\nbanana\nan instance of the class account.\nan object of account does not understand \"twice\", so Base stops the run");
    // The "doesNotUnderstand" of the delegate's class gets what it does not understand.
    assert_eq!(run("INVOKE A \"setDelegate\" USING C\nINVOKE A \"nothing\"\nDISPLAY \"on\""), "clerk\non\n");
    // What the pages do not tell.
    assert_eq!(
        run("INVOKE A \"setDelegate\" USING B"),
        unsettled("UOO005", "not supported: \"setDelegate\" with B, which is null, as the page does not tell whether it removes the delegate or makes the NilObject one")
    );
    assert_eq!(
        run("INVOKE C \"setDelegate\" USING A\nINVOKE C \"nothing\""),
        "not supported: \"nothing\" to an object of clerk, which has a delegate and a method \"doesNotUnderstand\" of its own, as no page tells which of them gets the message"
    );
    assert_eq!(
        run("INVOKE Account \"new\" RETURNING B\nINVOKE A \"setDelegate\" USING B\nINVOKE B \"setDelegate\" USING A\nINVOKE A \"nothing\""),
        "not supported: \"nothing\", which the delegate of an object of account does not understand, comes back to an object which delegated it, as no page tells what it does then"
    );
    assert_eq!(
        run("INVOKE A \"setDelegate\" USING C\nINVOKE A \"copy\" RETURNING B"),
        "not supported: \"copy\" of an object which has a delegate, as no page tells whether the copy has it too"
    );
}

#[test]
fn micro_focus_class_extensions() {
    // "The methods specified in extension-name-1 are inherited by all subclasses, existing and
    // new, of class-name-1", once "a COBOL call statement to extension-name-1" registered them
    // (17.3). SUPER in them is that of the class they extend.
    let all = [("Account", "account"), ("Savings", "savings"), ("Gold", "gold"), ("Extra", "extra"), ("Other", "other"), ("Base", "base")];
    let savings = mf_class_of("Savings INHERITS FROM Account", "Savings", &all, "", "");
    let gold = mf_class_of("Gold INHERITS FROM Savings", "Gold", &all, "", "");
    let methods = [
        mf_method("double", "LINKAGE SECTION.\n01 L PIC S9(7)V99.", " USING L", "INVOKE SELF \"deposit\" USING L\nINVOKE SELF \"deposit\" USING L"),
        mf_method("more", "LINKAGE SECTION.\n01 L PIC S9(7)V99.", " USING L", "INVOKE SUPER \"deposit\" USING L"),
    ];
    let label = mf_method("label", "LINKAGE SECTION.\n01 L PIC 99 COMP-5.", " RETURNING L", "INVOKE SELF \"isClass\" RETURNING L");
    let extra = mf_class_of("Extra EXTEND Savings", "Extra", &all, &label, &methods.concat());
    let controls: String = all.iter().map(|(c, f)| format!("\n    {c} IS CLASS \"{f}\"")).collect();
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n{MF_DATA}\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let mf = Dialect::MicroFocus;
    let run = |statements: &str, extensions: &[&str]| {
        let mut sources = vec![client(statements), mf_account(), savings.clone(), gold.clone()];
        sources.extend(extensions.iter().map(|e| e.to_string()));
        let sources: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
        outcome_in(&sources, mf)
    };
    let statements = "CALL \"extra\"\nINVOKE Gold \"new\" RETURNING A\nINVOKE A \"double\" USING N\nINVOKE A \"more\" USING N\n\
                      INVOKE A \"balance\" RETURNING N\nMOVE N TO E\nDISPLAY E\n\
                      INVOKE Gold \"label\" RETURNING Same\nDISPLAY Same\n\
                      INVOKE Account \"new\" RETURNING B\nINVOKE B \"double\" USING N";
    assert_eq!(run(statements, &[&extra]), " 0000030.00\n001\nan object of account does not understand \"double\", so Base stops the run");
    let statements = "INVOKE Gold \"new\" RETURNING A\nINVOKE A \"double\" USING N";
    assert_eq!(run(statements, &[&extra]), "\"double\" is a method of the class extension extra, which no CALL registered before it was invoked (17.3)");
    assert_eq!(run("CALL \"extra\"\nINVOKE Extra \"new\" RETURNING A", &[&extra]), "\"new\" is sent to the class extension extra, which gets no messages: its methods are those of savings (17.3)");
    assert_eq!(run("CALL \"extra\" USING N", &[&extra]), "not supported: CALL of the class extension extra with USING or RETURNING, as the manual tells only that the CALL registers its methods");
    let other = mf_class_of("Other EXTEND Savings", "Other", &all, "", &methods[0]);
    let statements = "CALL \"extra\"\nCALL \"other\"\nINVOKE Gold \"new\" RETURNING A\nINVOKE A \"double\" USING N";
    assert_eq!(run(statements, &[&extra, &other]), unsettled("UOO004", "not supported: \"double\" to savings, which it has more than once with its class extensions, as the manual does not tell which is executed"));
    let program = client("");
    let itself = mf_class_of("Savings EXTEND Savings", "Savings", &all, "", "");
    refused(&[&program, &itself], mf, "the class extension SAVINGS has a name of its own, not that of the class it extends (17.3)");
    let with_data = mf_class_of("Extra EXTEND Savings WITH DATA", "Extra", &all, "", "");
    refused(&[&program, &with_data], mf, "not supported: WITH DATA of EXTRA with SAVINGS, whose source does not come before it");
    let storing = mf_class_of("Extra EXTEND Savings", "Extra", &all, "", "WORKING-STORAGE SECTION.\n01 Kept PIC 9.\n");
    // "The only other sections that may be specified in the Data Division of a Class Extension are
    // the Working-Storage Section and the Linkage Section" (17.3), and "the extension class cannot
    // declare new class or instance data of its own, although it can declare its own working
    // storage" (opmfdi of Server Express 4.0 SP2): with +W that of an object would be object storage.
    refused(&[&program, &format!("$SET OOCTRL(+W)\n{storing}")], mf, "is its Object-Storage Section, which that of a class extension has empty (17.3)");
    // Its own, and with -W those of its paragraphs, one copy of each.
    let factory = format!("WORKING-STORAGE SECTION.\n01 Asked PIC 9 VALUE 0.\n{}", mf_method("count", "", "", "ADD 1 TO Calls\nADD 1 TO Asked\nDISPLAY Calls \" \" Asked"));
    let object = format!("WORKING-STORAGE SECTION.\n01 Seen PIC 9 VALUE 0.\n{}", mf_method("touch", "", "", "ADD 1 TO Calls\nADD 1 TO Seen\nDISPLAY Calls \" \" Seen"));
    let keeping = mf_class_of("Extra EXTEND Savings", "Extra", &all, &factory, &object).replacen("CLASS-OBJECT.\n", "WORKING-STORAGE SECTION.\n01 Calls PIC 9 VALUE 0.\nCLASS-OBJECT.\n", 1);
    let statements = "CALL \"extra\"\nINVOKE Gold \"new\" RETURNING A\nINVOKE Gold \"new\" RETURNING B\nINVOKE A \"touch\"\nINVOKE B \"touch\"\nINVOKE Gold \"count\"";
    assert_eq!(run(statements, &[&format!("$SET OOCTRL(-W)\n{keeping}")]), "1 1\n2 2\n3 1\n");
}

/// [MF] The instance-of condition (HRLHLHPDF60M): an instance of the class or of a subclass (general rule 1), with ONLY
/// not of a subclass (rule 3), with FACTORY the class object of the class (rules 2 and 4). A null reference, and NIL,
/// refer to the NilObject (10.6.1 of "OO Programming with Object COBOL"), of the class "nil", which inherits from Base
/// (nil.cbl of Personal COBOL for Windows 1.1). What the page does not tell is refused where it is evaluated.
#[test]
fn micro_focus_instance_of_hrlhlhpdf60m() {
    let all = [("Account", "account"), ("Savings", "savings"), ("Gold", "gold"), ("Extra", "extra"), ("Base", "base"), ("NilObject", "nil"), ("CharacterArray", "chararry"), ("Collection", "collectn"), ("cobolpicx", "picx"), ("IntrinsicData", "intrnsic"), ("CobolPicX32", "picx32"), ("PicXToObject", "picxtoob"), ("CobolComp5Association", "compasoc")];
    let kind = mf_method("kind", "", "", "IF SELF IS INSTANCE OF Gold DISPLAY \"gold\" ELSE DISPLAY \"not gold\" END-IF");
    // The omitted-argument condition in a method, whose trailing argument the INVOKE left out (HRLHLHPDF60L, general rule 1b).
    let given = mf_method(
        "given",
        "LINKAGE SECTION.\n01 X PIC 9.\n01 Y PIC 9.",
        " USING X Y",
        "IF X IS OMITTED DISPLAY \"X-O\" ELSE DISPLAY \"X-P\" END-IF\nIF Y IS OMITTED DISPLAY \"Y-O\" ELSE DISPLAY \"Y-P\" END-IF",
    );
    let savings = mf_class_of("Savings INHERITS FROM Account", "Savings", &all, "", &format!("{kind}{given}"));
    let gold = mf_class_of("Gold INHERITS FROM Savings", "Gold", &all, "", "");
    let extra = mf_class_of("Extra EXTEND Savings", "Extra", &all, "", "");
    let controls: String = all.iter().map(|(c, f)| format!("\n    {c} IS CLASS \"{f}\"")).collect();
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 A OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 G OBJECT REFERENCE.\n01 K OBJECT REFERENCE.\n01 Z OBJECT REFERENCE.\n\
             01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 N PIC 9.\n01 F PIC S9(9) COMP-5 VALUE 3.\nPROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING A\n\
             INVOKE Savings \"new\" RETURNING S\n    INVOKE Gold \"new\" RETURNING G\n    INVOKE S \"class\" RETURNING K\n{statements}\n    STOP RUN.\n"
        );
        let sources = [client, mf_account(), savings.clone(), gold.clone(), extra.clone()];
        let sources: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
        outcome_in(&sources, Dialect::MicroFocus)
    };
    let cases = [
        ("A IS INSTANCE OF Account", 'Y'),
        ("A IS INSTANCE OF Savings", 'N'),
        ("G IS INSTANCE OF Account", 'Y'),
        ("G IS INSTANCE OF Savings ONLY", 'N'),
        ("G IS INSTANCE OF Gold ONLY", 'Y'),
        ("A IS INSTANCE OF Base", 'Y'),
        ("A IS INSTANCE OF Base ONLY", 'N'),
        ("A IS INSTANCE OF FACTORY OF Account", 'N'),
        ("K IS INSTANCE OF FACTORY OF Savings", 'Y'),
        ("K IS INSTANCE OF FACTORY OF Savings ONLY", 'Y'),
        ("K IS INSTANCE OF FACTORY OF Gold", 'N'),
        ("K IS INSTANCE OF FACTORY OF Account ONLY", 'N'),
        ("Z IS INSTANCE OF Account", 'N'),
        ("Z IS INSTANCE OF NilObject", 'Y'),
        ("Z IS INSTANCE OF Base", 'Y'),
        ("Z IS INSTANCE OF Base ONLY", 'N'),
        ("Z IS INSTANCE OF FACTORY OF NilObject", 'N'),
        ("NIL IS INSTANCE OF NilObject ONLY", 'Y'),
        ("A IS NOT INSTANCE OF Savings", 'Y'),
        ("A IS INSTANCE OF Account AND NOT G IS INSTANCE OF Account", 'N'),
    ];
    let statements: String = cases
        .iter()
        .map(|(c, _)| format!("    IF {c} DISPLAY \"Y\" WITH NO ADVANCING ELSE DISPLAY \"N\" WITH NO ADVANCING END-IF\n"))
        .collect();
    let expected: String = cases.iter().map(|(_, e)| *e).collect();
    assert_eq!(run(&format!("{statements}    DISPLAY \".\"\n    INVOKE S \"kind\"\n    INVOKE G \"kind\"\n    INVOKE S \"given\" USING N")), format!("{expected}.\nnot gold\ngold\nX-P\nY-O\n"));
    let refused = |condition: &str, expected: &str| {
        let got = run(&format!("    IF {condition} DISPLAY \"Y\" END-IF"));
        assert_eq!(got, expected, "{condition}");
    };
    // A class object without FACTORY: its metaclass is Behavior, which inherits from Base; the page tells only of instances.
    for class in ["Base", "Savings", "Account"] {
        refused(
            &format!("K IS INSTANCE OF {class}"),
            &format!(
                "not supported: K IS INSTANCE OF {}, as K refers to the class object of savings, whose metaclass is Behavior, which inherits from \
                 Base, and without FACTORY the page tells only of instances (HRLHLHPDF60M)",
                class.to_lowercase()
            ),
        );
    }
    refused(
        "K IS INSTANCE OF FACTORY OF Account",
        "not supported: K IS INSTANCE OF account, as K refers to the class object of savings, a subclass of account, and without ONLY the page \
         tells only of the factory of the class itself (HRLHLHPDF60M)",
    );
    refused(
        "A IS INSTANCE OF Extra",
        "not supported: A IS INSTANCE OF extra, as the file names a class extension, which adds methods to another class and has no objects of \
         its own (HRLHLHPDF60M)",
    );
    // Objects of the class library: B a CharacterArray, which "Name" gives back (clbeha0i) and which is a Collection (clchar00,
    // clarry00), Z its class object, C a clone of cobolpicx and N its data, which are of Intrinsic (clpicx00).
    let library = "    INVOKE Account \"Name\" RETURNING B\n    SET Z TO CharacterArray\n    INVOKE cobolpicx \"newClass\" USING F RETURNING C\n    INVOKE C \"new\" RETURNING K\n";
    for (condition, expected) in [
        ("B IS INSTANCE OF Account", "N"),
        ("B IS INSTANCE OF CharacterArray ONLY", "Y"),
        ("B IS INSTANCE OF Collection", "Y"),
        ("B IS INSTANCE OF Collection ONLY", "N"),
        ("B IS INSTANCE OF Base", "Y"),
        ("B IS INSTANCE OF FACTORY OF CharacterArray", "N"),
        ("Z IS INSTANCE OF FACTORY OF CharacterArray", "Y"),
        ("Z IS INSTANCE OF FACTORY OF CharacterArray ONLY", "Y"),
        ("Z IS INSTANCE OF FACTORY OF Collection ONLY", "N"),
        ("Z IS INSTANCE OF FACTORY OF Account", "N"),
        ("K IS INSTANCE OF IntrinsicData", "Y"),
        ("K IS INSTANCE OF Collection", "N"),
        ("C IS INSTANCE OF FACTORY OF Account", "N"),
    ] {
        assert_eq!(run(&format!("{library}    IF {condition} DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF")), format!("{expected}\n"), "{condition}");
    }
    for (condition, why) in [
        ("Z IS INSTANCE OF Base", "Z IS INSTANCE OF base, as Z refers to the class object of chararry, whose metaclass is Behavior, which inherits from Base, and without FACTORY the page tells only of instances"),
        ("Z IS INSTANCE OF FACTORY OF Collection", "Z IS INSTANCE OF collectn, as Z refers to the class object of chararry, a subclass of collectn, and without ONLY the page tells only of the factory of the class itself"),
        ("K IS INSTANCE OF cobolpicx ONLY", "K IS INSTANCE OF picx, as K refers to an object of picx, which can be of a clone, and no page tells whether a clone is the class itself"),
        ("C IS INSTANCE OF FACTORY OF cobolpicx", "C IS INSTANCE OF picx, as C refers to an object of picx, which can be of a clone, and no page tells whether a clone is the class itself"),
    ] {
        assert_eq!(run(&format!("{library}    IF {condition} DISPLAY \"Y\" END-IF")), format!("not supported: {why} (HRLHLHPDF60M)"), "{condition}");
    }
    // CobolPicX32 (clpi3200), PicXToObject (clpixt00) and CobolComp5Association (clcmpa00) are clones themselves: their class objects are
    // known by their templates, and are none of the other two or of cobolpicx, whose data have one character.
    let clones = [("CobolPicX32", "picx32", "picx"), ("PicXToObject", "picxtoob", "associtn"), ("CobolComp5Association", "compasoc", "associtn")];
    for (class, file, own) in clones {
        for only in ["", " ONLY"] {
            assert_eq!(
                run(&format!("    SET C TO {class}\n    IF C IS INSTANCE OF FACTORY OF {class}{only} DISPLAY \"Y\" END-IF")),
                format!("not supported: C IS INSTANCE OF {file}, as C refers to an object of {own}, which can be of a clone, and no page tells whether a clone is the class itself (HRLHLHPDF60M)"),
                "{class}{only}"
            );
            for other in ["cobolpicx", "CobolPicX32", "PicXToObject", "CobolComp5Association"].iter().filter(|o| **o != class) {
                assert_eq!(run(&format!("    SET C TO {other}\n    IF C IS INSTANCE OF FACTORY OF {class}{only} DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF")), "N\n", "{other} {class}{only}");
            }
        }
    }
    assert_eq!(
        run("    SET C TO A\n    INVOKE A \"finalize\" RETURNING A\n    IF C IS INSTANCE OF Account DISPLAY \"Y\" END-IF"),
        "C IS INSTANCE OF account: C refers to an object which \"finalize\" destroyed"
    );
    // Refused before anything runs (syntax rules 1 to 3).
    let mf = Dialect::MicroFocus;
    let program = |data: &str, statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\nDATA DIVISION.\n\
             WORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 N PIC 9.\n{data}PROCEDURE DIVISION.\n    DISPLAY \"STARTED\"\n{statements}\n    STOP RUN.\n"
        )
    };
    let condition = |c: &str| program("", &format!("    IF {c} DISPLAY \"Y\" END-IF"));
    refused_at(&condition("N IS INSTANCE OF Account"), mf, "N is not an object reference, which the subject of the instance-of condition N IS INSTANCE OF ACCOUNT has to be (HRLHLHPDF60M, syntax rule 1)");
    refused_at(&condition("A IS INSTANCE OF Savings"), mf, "SAVINGS is not a class in the CLASS-CONTROL paragraph");
    refused_at(
        &condition("A IS INSTANCE OF Account[]"),
        mf,
        "an instance-of-expression of managed COBOL (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16), as its type is not the name of a class, and Cobaltite does not execute managed COBOL",
    );
    refused_at(
        &condition("N + 1 IS INSTANCE OF Account"),
        mf,
        "an instance-of-expression of managed COBOL (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16), as its subject is an expression, and Cobaltite does not execute managed COBOL",
    );
    let interface = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    INTERFACE Printable AS \"printable\".\n\
                     DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    DISPLAY 'STARTED'\n\
                     IF A IS INSTANCE OF Printable DISPLAY 'Y' END-IF\n    STOP RUN.\n";
    refused_at(&interface, mf, "not supported: the instance-of condition A IS INSTANCE OF PRINTABLE with the interface PRINTABLE (HRLHLHPDF60M, interface-name-1), as Cobaltite does not execute interfaces");
    // Before level 12 of Micro Focus: the condition came with Net Express 4.0 and Server Express 4.0 (lhpdf60m of Server
    // Express 4.0 SP1; no page of Net Express 3.1 or Server Express 2.2 SP1 tells of it).
    for (syntax, level) in [("MF:NE-3.1", 11), ("MF:LEVEL-11", 11), ("MF:OC-4.1", 10)] {
        let wrong = lowered_at(&[condition("A IS INSTANCE OF Account").as_str()], mf, Some(syntax)).map(|_| ()).unwrap_err();
        let expected = format!(
            "not supported: the instance-of condition A IS INSTANCE OF ACCOUNT at level {level} of Micro Focus, as it came with Net Express \
             4.0 and Server Express 4.0 (level 12): the Language Reference of Net Express 3.1 and Server Express 2.2 SP1 does not have it (lrpdf6)"
        );
        assert!(wrong.contains(&expected), "{syntax}: {wrong}");
    }
    assert!(lowered_at(&[condition("A IS INSTANCE OF Account").as_str()], mf, Some("MF:NE-4.0")).is_ok());
    // With the classes of Java the page does not apply.
    let file = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("java-objects-{}.toml", std::process::id()));
    std::fs::write(&file, "format = 1\nname = 'java-objects'\nextends = ['MF']\n[run]\nobjects = 'java'\n").unwrap();
    let rules = Rules::load(&[file.display().to_string()], std::path::Path::new("")).unwrap();
    let wrong = lowered_by(&[condition("A IS INSTANCE OF Account").as_str()], mf, rules.into()).unwrap_err();
    let java = "not supported: the instance-of condition A IS INSTANCE OF ACCOUNT with the classes of Java (run.objects = \"java\"), as HRLHLHPDF60M tells it for those of Micro Focus";
    assert!(wrong.contains(java), "{wrong}");
}

/// That these sources are refused before anything runs, with this text.
#[track_caller]
fn refused_at(source: &str, dialect: Dialect, expected: &str) {
    let wrong = lowered(&[source], dialect).err().unwrap_or_else(|| panic!("{dialect:?} accepts it: {source}"));
    assert!(wrong.contains(expected), "{dialect:?}: {wrong}\n{source}");
}

#[test]
fn micro_focus_array_and_ordered_collection() {
    // An Array "ofReferences" of two elements, at indices 1 and 2 (clarry00, clarry01, clarry02).
    let make = "INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\n\
                INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n\
                MOVE \"cherry\" TO X\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING U\n";
    let statements = format!(
        "{make}MOVE 2 TO L\nINVOKE Array \"ofReferences\" USING L RETURNING D\n\
         MOVE 1 TO L\nINVOKE D \"atPut\" USING L S\nMOVE 2 TO L\nINVOKE D \"atPut\" USING L U\n\
         INVOKE D \"at\" USING L RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
         INVOKE D \"occurrencesOf\" USING T RETURNING L\nDISPLAY L\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
         INVOKE D \"first\" RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
         MOVE 3 TO L\nINVOKE D \"at\" USING L RETURNING A"
    );
    assert_eq!(
        mf_characters(&statements),
        "cherry.\n+0000000001\n+0000000002\nbanana.\n\
         L is 3, which is outside the bounds of the Array, 1 to 2, for \"at\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    let statements = format!("{make}INVOKE Array \"ofReferences\" USING I RETURNING D\nINVOKE D \"add\" USING S");
    assert_eq!(mf_characters(&statements), "elements cannot be added to an Array with \"add\", so it raises an exception, which ends the run as no exception handler is registered");
    let statements = format!("{make}INVOKE Array \"ofReferences\" USING I RETURNING D\nINVOKE D \"occurrencesOf\" USING S RETURNING L");
    assert_eq!(mf_characters(&statements), unsettled("UOO026", "not supported: \"occurrencesOf\" of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds"));
    // An OrderedCollection, in the order of "add", "addFirst", "addLast" and the others
    // (clordc00, cldyar00): "Add anElement to this Collection" (cldyar01), "at" (cldyar04) and
    // "Return the number of elements within this Collection" (cldyar0u).
    let statements = format!(
        "{make}INVOKE OrderedCollection \"ofReferences\" USING I RETURNING D\n\
         INVOKE D \"add\" USING S\nINVOKE D \"addFirst\" USING U\nINVOKE D \"addLast\" USING T\n\
         INVOKE D \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"occurrencesOf\" USING T RETURNING L\nDISPLAY L\n\
         MOVE 1 TO L\nINVOKE D \"at\" USING L RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
         INVOKE D \"after\" USING U RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
         INVOKE D \"removeFirst\" USING L\nINVOKE D \"first\" RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
         MOVE 2 TO L\nINVOKE D \"addBeforeIndex\" USING U L\nINVOKE D \"at\" USING L RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
         INVOKE D \"remove\" USING U\nINVOKE D \"includes\" USING U RETURNING R\nDISPLAY R\n\
         INVOKE D \"capacity\" RETURNING L\nDISPLAY L\nINVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\n\
         INVOKE D \"remove\" USING U"
    );
    assert_eq!(
        mf_characters(&statements),
        "+0000000003\n+0000000002\ncherry.\nbanana.\nbanana.\ncherry.\n000\n+0000000006\n000\n\
         the OrderedCollection does not contain U for \"remove\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    // "you can't use "atPut" until you have added elements" (7.1); "Raise an an exception if
    // anIndex is out of bounds" (cldyar06).
    let statements = format!("{make}INVOKE OrderedCollection \"ofReferences\" USING I RETURNING D\nMOVE 1 TO L\nINVOKE D \"atPut\" USING L S");
    assert_eq!(
        mf_characters(&statements),
        "L is 1, which is out of the bounds of the OrderedCollection, 1 to 0, for \"atPut\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    let statements = format!("{make}INVOKE OrderedCollection \"ofReferences\" USING I RETURNING D\nINVOKE D \"first\" RETURNING A");
    assert_eq!(mf_characters(&statements), unsettled("UOO101", "not supported: \"first\" of an OrderedCollection which is empty, as the class library reference does not tell what it does then"));
    // A collection in a collection would be compared by its own "equal" (clseqn0d).
    let statements = format!("{make}INVOKE OrderedCollection \"ofReferences\" USING I RETURNING D\nINVOKE Bag \"ofReferences\" USING I RETURNING A\nINVOKE D \"add\" USING A\nINVOKE D \"includes\" USING A RETURNING R");
    assert_eq!(mf_characters(&statements), "not supported: \"includes\" of a collection with an element which is a collection, whose \"equal\" is not executed from another collection");
}

/// [MF] What a program displays which has the sequenced collections of the class library, and
/// Bag, CharacterArray and COBOLComp5.
fn mf_sequences(statements: &str) -> String {
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    CharacterArray IS CLASS \"chararry\"\n    Array IS CLASS \"array\"\n    \
         OrderedCollection IS CLASS \"ordrdcll\"\n    SortedCollection IS CLASS \"srtdclln\"\n    Bag IS CLASS \"bag\"\n    COBOLComp5 IS CLASS \"comp5\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
         01 E PIC S9(9) COMP-5.\n01 F PIC S9(9) COMP-5.\n01 G PIC S9(9) COMP-5.\n01 N PIC S9(9) COMP-5 VALUE 4.\n01 K PIC S9(9) COMP-5.\n\
         01 R PIC 99 COMP-5.\n01 X PIC X(6) VALUE \"banana\".\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
    );
    outcome_in(&[&client], Dialect::MicroFocus)
}

/// [MF] Statements which make `var` a collection of `class` "ofValues" of COBOLComp5 with these
/// elements, and which display the elements of one.
fn values_of(var: &str, class: &str, keys: &[i32]) -> String {
    let adds: String = keys.iter().map(|k| format!("MOVE {k} TO E\nINVOKE {var} \"add\" USING E\n")).collect();
    format!("INVOKE {class} \"ofValues\" USING COBOLComp5 N RETURNING {var}\n{adds}")
}

fn shown(var: &str) -> String {
    format!("INVOKE {var} \"size\" RETURNING G\nPERFORM VARYING K FROM 1 BY 1 UNTIL K > G\n    INVOKE {var} \"at\" USING K RETURNING E\n    DISPLAY E\nEND-PERFORM\n")
}

#[test]
fn micro_focus_sequenced_collections() {
    let index = |method: &str, e: i32, from: i32, to: i32| format!("MOVE {e} TO E\nMOVE {from} TO F\nMOVE {to} TO G\nINVOKE D \"{method}\" USING E F G RETURNING K\nDISPLAY K\n");
    // "Return the index of the first occurrence of anElement between the index positions fromIndex
    // and toIndex. If anElement does not occur between these indices, then return zero"
    // (clseqn0h), of the last (clseqn0p); "Return true if anElement is at index position anIndex.
    // Test is by value" (cldyar0i); "Replace all the occurrences of anElement between the indices
    // fromIndex and toIndex with anElement2" (clseqn0w); "the index position of the first
    // occurrence of aCollection ... starting the search at anIndex" (clseqn0q); "Prefix the
    // contents of this OrderedCollection with the contents of aCollection" (clordc03); "Append the
    // contents of the subcollection indicated by the collection aCollection and the indices
    // fromIndex and toIndex" (clordc0b); "Place anElement at every indexable position" (clseqn01).
    let statements = format!(
        "{}{}{}{}MOVE 7 TO E\nMOVE 2 TO F\nINVOKE D \"isat\" USING E F RETURNING R\nDISPLAY R\n\
         MOVE 5 TO E\nMOVE 6 TO K\nMOVE 2 TO F\nMOVE 5 TO G\nINVOKE D \"replaceAll\" USING E K F G\n\
         {}MOVE 1 TO F\nINVOKE D \"indexOfSubCollection\" USING B F RETURNING K\nDISPLAY K\n\
         INVOKE D \"addAllFirst\" USING B\nMOVE 2 TO F\nMOVE 2 TO G\nINVOKE D \"addSubCollectionLast\" USING B F G\n{}\
         MOVE 1 TO E\nINVOKE B \"atAllPut\" USING E\n{}",
        values_of("D", "OrderedCollection", &[5, 7, 5, 9, 5]),
        index("firstIndexOf", 5, 2, 5),
        index("lastIndexOf", 5, 1, 4),
        index("firstIndexOf", 8, 1, 5),
        values_of("B", "OrderedCollection", &[6, 9]),
        shown("D"),
        shown("B"),
    );
    let all = ["+0000000003", "+0000000003", "+0000000000", "001", "+0000000003", "+0000000006", "+0000000009", "+0000000005", "+0000000007", "+0000000006", "+0000000009", "+0000000006", "+0000000009", "+0000000001", "+0000000001"];
    assert_eq!(mf_sequences(&statements), all.join("\n") + "\n");
    // Of an Array of objects, by identity (clseqn0i, clseqn0m) and by "equal" of CharacterArray.
    let statements = "MOVE 6 TO F\nINVOKE CharacterArray \"withLengthValue\" USING F X RETURNING S\nINVOKE CharacterArray \"withLengthValue\" USING F X RETURNING T\n\
                      MOVE 3 TO F\nINVOKE Array \"ofReferences\" USING F RETURNING D\n\
                      MOVE 1 TO F\nINVOKE D \"atPut\" USING F S\nMOVE 2 TO F\nINVOKE D \"atPut\" USING F T\nMOVE 3 TO F\nINVOKE D \"atPut\" USING F S\n\
                      MOVE 1 TO F\nMOVE 3 TO G\nINVOKE D \"firstIndexOfIdentity\" USING T F G RETURNING K\nDISPLAY K\n\
                      INVOKE D \"firstIndexOf\" USING T F G RETURNING K\nDISPLAY K\nINVOKE D \"lastIndexOf\" USING T F G RETURNING K\nDISPLAY K\n\
                      MOVE 3 TO F\nINVOKE D \"isatIdentity\" USING S F RETURNING R\nDISPLAY R\n\
                      INVOKE D \"atAllPut\" USING T\nINVOKE D \"isatIdentity\" USING S F RETURNING R\nDISPLAY R";
    assert_eq!(mf_sequences(statements), "+0000000002\n+0000000001\n+0000000003\n001\n000\n");
    // A SortedCollection, whose order they keep.
    let statements = format!("{}{}", values_of("D", "SortedCollection", &[3, 1, 2]), index("firstIndexOf", 2, 1, 3));
    assert_eq!(mf_sequences(&statements), "+0000000002\n");
    let refusals = [
        (index("firstIndexOf", 5, 0, 2), unsettled("UOO084", "not supported: \"firstIndexOf\" from 0 to 2 of the OrderedCollection, which has 2 elements, as its page does not tell what it does then")),
        (
            index("firstIndexOfIdentity", 5, 1, 2),
            unsettled("UOO029", "not supported: \"firstIndexOfIdentity\" of an OrderedCollection \"ofValues\", whose elements have no object references to compare, as the class library reference does not tell how it compares them"),
        ),
        (
            "INVOKE Bag \"ofValues\" USING COBOLComp5 N RETURNING B\nMOVE 1 TO F\nMOVE 1 TO G\nINVOKE D \"addSubCollectionFirst\" USING B F G".to_string(),
            "B is not a kind of SequencedCollection, for \"addSubCollectionFirst\", so it raises an exception, which ends the run as no exception handler is registered",
        ),
        // "Append the contents of aCollection" (clordc04): of a Bag, in which order, no page tells.
        (
            "INVOKE Bag \"ofValues\" USING COBOLComp5 N RETURNING B\nINVOKE D \"addAllLast\" USING B".to_string(),
            unsettled("UOO087", "not supported: \"addAllLast\" of an OrderedCollection with B, which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come"),
        ),
        (
            "INVOKE OrderedCollection \"ofReferences\" USING N RETURNING B\nINVOKE D \"addAllLast\" USING B".to_string(),
            "\"addAllLast\" of an OrderedCollection with B: \"You can't mix objects and intrinsics inside a single collection\" (7.2)",
        ),
        ("MOVE 3 TO F\nINVOKE D \"isat\" USING E F RETURNING R".to_string(), unsettled("UOO086", "not supported: \"isat\" with F, which is 3, out of the bounds of the OrderedCollection, as its page does not tell what it does then")),
        (
            "INVOKE OrderedCollection \"ofValues\" USING COBOLComp5 N RETURNING B\nMOVE 1 TO F\nINVOKE D \"indexOfSubCollection\" USING B F RETURNING K".to_string(),
            unsettled("UOO088", "not supported: \"indexOfSubCollection\" of an OrderedCollection with B, which is empty, as its page does not tell what it gives back then"),
        ),
    ];
    for (statements, expected) in refusals {
        assert_eq!(mf_sequences(&format!("{}{statements}", values_of("D", "OrderedCollection", &[5, 7]))), expected, "{statements}");
    }
    let array = "MOVE 1 TO F\nINVOKE Array \"ofReferences\" USING F RETURNING D\nINVOKE D \"isat\" USING S F RETURNING R";
    assert_eq!(mf_sequences(array), "not supported: the method \"isat\" of an Array of the class library");
}

/// [MF] "removeFirstandFinalize" and "removeLastandFinalize" of DynamicArrayedCollection: "Remove
/// and destroy the first aNumber of elements. Raise an exception if there are fewer than aNumber of
/// elements" (cldyar0r), "the last" (cldyar0s), which the pages do not tell more of. As
/// dynarray.cbl of Personal COBOL for Windows 1.1 (1996) does, each element of a collection of
/// objects gets "finalize", from the first or from the last, a method written in COBOL or that of
/// Base (oo-finalize-mf, which native code and Java run too), and those of a collection "ofValues"
/// none.
#[test]
fn micro_focus_remove_and_finalize() {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/oo-finalize-mf.cbl", env!("CARGO_MANIFEST_DIR"));
    let fixed = std::fs::read_to_string(path).unwrap();
    let free: String = fixed.lines().map(|l| l.get(6..).unwrap_or("")).filter(|l| !l.starts_with('*')).map(|l| format!("{l}\n")).collect();
    let refused = "not supported: \"add\" of a collection while it sends \"finalize\" to the elements which \"removeFirstandFinalize\" or \"removeLastandFinalize\" removes, as here it removed them all at first, but dynarray.cbl of Personal COBOL 1.1 removes each after its \"finalize\"";
    let before = "finalize alpha\nfinalize beta \n+0000000003\nfinalize delta\nfinalize gamma\n+0000000001\nfinalize omega\n";
    assert_eq!(outcome_in(&[&free], Dialect::MicroFocus), format!("{before}{refused}"));
    // Thing, which has no method "finalize" of its own, gets that of Base, which destroys it.
    let omega = free.find("\"omega\"").unwrap();
    let tail = free[..free[..omega].rfind("INVOKE Item").unwrap()].rfind('\n').unwrap() + 1;
    let gone = format!("{}MOVE 1 TO K\nINVOKE D \"removeFirstandFinalize\" USING K\nINVOKE D \"size\" RETURNING S\nDISPLAY S\nINVOKE T \"show\"\nSTOP RUN.\n{}", &free[..tail], &free[free.find("END PROGRAM").unwrap()..]);
    assert_eq!(outcome_in(&[&gone], Dialect::MicroFocus), "finalize alpha\nfinalize beta \n+0000000003\nfinalize delta\nfinalize gamma\n+0000000001\n+0000000000\na method is invoked on T, which refers to an object which \"finalize\" destroyed");
    // "ofValues": no element is an object, and none gets "finalize".
    let values = format!("{}MOVE 2 TO F\nINVOKE D \"removeFirstandFinalize\" USING F\n{}", values_of("D", "OrderedCollection", &[5, 7, 9]), shown("D"));
    assert_eq!(mf_sequences(&values), "+0000000009\n");
    let values = format!("{}MOVE 2 TO F\nINVOKE D \"removeLastandFinalize\" USING F\n{}", values_of("D", "SortedCollection", &[9, 5, 7]), shown("D"));
    assert_eq!(mf_sequences(&values), "+0000000005\n");
    let refusals = [
        (
            format!("{}MOVE 3 TO F\nINVOKE D \"removeFirstandFinalize\" USING F", values_of("D", "OrderedCollection", &[5, 7])),
            "\"removeFirstandFinalize\" of 3 elements of an OrderedCollection which has 2, so it raises an exception, which ends the run as no exception handler is registered",
        ),
        (
            format!("{}INVOKE D \"addNoSort\" USING E\nMOVE 1 TO F\nINVOKE D \"removeLastandFinalize\" USING F", values_of("D", "SortedCollection", &[5])),
            unsettled("UOO001", "\"removeLastandFinalize\" of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)"),
        ),
        (
            format!("{}MOVE 1 TO F\nINVOKE D \"removeFirstandFinalize\" USING F RETURNING S", values_of("D", "OrderedCollection", &[5])),
            "the method \"removeFirstandFinalize\" gives nothing back, but INVOKE has S after RETURNING",
        ),
    ];
    for (statements, expected) in refusals {
        assert_eq!(mf_sequences(&statements), expected, "{statements}");
    }
}

/// [MF] Statements which make `var` an Array "ofValues" of COBOLComp5 with these elements.
fn array_of(var: &str, keys: &[i32]) -> String {
    let puts: String = keys.iter().enumerate().map(|(i, k)| format!("MOVE {} TO K\nMOVE {k} TO E\nINVOKE {var} \"atPut\" USING K E\n", i + 1)).collect();
    format!("MOVE {} TO F\nINVOKE Array \"ofValues\" USING COBOLComp5 F RETURNING {var}\n{puts}", keys.len())
}

/// What `shown` displays of these elements.
fn displayed(keys: &[i32]) -> String {
    keys.iter().map(|k| format!("{k:+011}\n")).collect()
}

#[test]
fn micro_focus_copies_of_sequenced_collections() {
    let raises = ", so it raises an exception, which ends the run as no exception handler is registered";
    // "Returns a new Sequenced collection which is a subset of this SequencedCollection determined
    // by the indices fromIndex and toIndex" (clseqn05, cldyar0c); "with the elements between
    // fromIndex and toIndex replaced by the contents of a collection" (clseqn06, cldyar0d);
    // "Replaces all the occurrences of aCollection ... with aCollection2" (clseqn07, cldyar0e);
    // "with the additional element anElement" (clseqn08, cldyar0f); "without the elements that
    // are equal to anElement" (clseqn09, cldyar0g); "in reverse order" (clseqn0x, cldyar0q);
    // "with the elements of aCollection inserted after the index position anIndex" (clseqn0l,
    // clordc0c); "the elements of this collection concatenated with the elements of aCollection"
    // (clseqn04).
    let ordered = values_of("D", "OrderedCollection", &[5, 7, 5, 9, 5]);
    let cases = [
        ("MOVE 2 TO F\nMOVE 4 TO G\nINVOKE D \"copyFromTo\" USING F G RETURNING S".to_string(), vec![7, 5, 9]),
        (format!("{}MOVE 2 TO F\nMOVE 3 TO G\nINVOKE D \"copyReplace\" USING F G B RETURNING S", values_of("B", "OrderedCollection", &[1, 2])), vec![5, 1, 2, 9, 5]),
        (format!("{}{}INVOKE D \"copyReplaceAll\" USING B T RETURNING S", values_of("B", "OrderedCollection", &[5, 9]), array_of("T", &[8])), vec![5, 7, 8, 5]),
        ("MOVE 4 TO E\nINVOKE D \"copyWith\" USING E RETURNING S".to_string(), vec![5, 7, 5, 9, 5, 4]),
        ("MOVE 5 TO E\nINVOKE D \"copyWithOut\" USING E RETURNING S".to_string(), vec![7, 9]),
        ("INVOKE D \"reverse\" RETURNING S".to_string(), vec![5, 9, 5, 7, 5]),
        (format!("{}MOVE 1 TO F\nINVOKE D \"insertAllAfter\" USING F B RETURNING S", array_of("B", &[1, 2])), vec![5, 1, 2, 7, 5, 9, 5]),
        (format!("{}INVOKE D \"concat\" USING B RETURNING S", values_of("B", "OrderedCollection", &[1])), vec![5, 7, 5, 9, 5, 1]),
        // "Replace the contents of this collection between the indices toIndex and fromIndex with
        // the contents of aCollection starting at fromSource" (clseqn0z).
        (format!("{}MOVE 1 TO F\nMOVE 2 TO G\nMOVE 2 TO K\nINVOKE D \"replaceSubCollection\" USING F G B K\nSET S TO D", array_of("B", &[1, 2, 3])), vec![2, 3, 5, 9, 5]),
    ];
    for (statements, keys) in cases {
        let all = format!("{ordered}{statements}\n{}", shown("S"));
        assert_eq!(mf_sequences(&all), displayed(&keys), "{statements}");
    }
    // The new collection is an OrderedCollection: "add" puts an element at its end; of the same
    // capacity as the size of this one, "Returns a new collection of the same species and size"
    // (clcoll0e); "However create it with a different size" (clcoll0f).
    let grown = format!("{ordered}INVOKE D \"reverse\" RETURNING S\nMOVE 1 TO E\nINVOKE S \"add\" USING E\n{}", shown("S"));
    assert_eq!(mf_sequences(&grown), displayed(&[5, 9, 5, 7, 5, 1]));
    let empty = format!("{ordered}INVOKE D \"copyEmpty\" RETURNING S\nINVOKE S \"capacity\" RETURNING K\nDISPLAY K\nINVOKE S \"size\" RETURNING K\nDISPLAY K\nMOVE 3 TO F\nINVOKE D \"copyEmptyWithSize\" USING F RETURNING S\nINVOKE S \"capacity\" RETURNING K\nDISPLAY K");
    assert_eq!(mf_sequences(&empty), displayed(&[5, 0, 3]));
    // Of an Array, an Array, whose occurrences are looked for after the last one (sequence.cbl of
    // Personal COBOL 1.1).
    let array = array_of("D", &[5, 5, 5, 7]);
    let cases = [
        (format!("{}{}INVOKE D \"copyReplaceAll\" USING B T RETURNING S", array_of("B", &[5, 5]), array_of("T", &[1])), vec![1, 5, 7]),
        ("MOVE 3 TO E\nINVOKE D \"copyWith\" USING E RETURNING S".to_string(), vec![5, 5, 5, 7, 3]),
        ("INVOKE D \"reverse\" RETURNING S".to_string(), vec![7, 5, 5, 5]),
        ("MOVE 2 TO F\nINVOKE D \"copyEmptyWithSize\" USING F RETURNING S\nMOVE 1 TO F\nMOVE 2 TO G\nMOVE 3 TO K\nINVOKE S \"replaceSubCollection\" USING F G D K".to_string(), vec![5, 7]),
        // That of the species of aCollection, to which it sends "insertAllAfter" (sequence.cbl).
        (format!("{}INVOKE D \"concat\" USING B RETURNING S\nMOVE 2 TO E\nINVOKE S \"add\" USING E", values_of("B", "OrderedCollection", &[1])), vec![5, 5, 5, 7, 1, 2]),
    ];
    for (statements, keys) in cases {
        let all = format!("{array}{statements}\n{}", shown("S"));
        assert_eq!(mf_sequences(&all), displayed(&keys), "{statements}");
    }
    // Of a SortedCollection, an OrderedCollection: "Return OrderedCollection as the species of
    // SortedCollections" (clsrtd0d).
    let sorted = format!("{}MOVE 1 TO F\nMOVE 2 TO G\nINVOKE D \"copyFromTo\" USING F G RETURNING S\nMOVE 1 TO E\nINVOKE S \"add\" USING E\n{}", values_of("D", "SortedCollection", &[9, 5, 7]), shown("S"));
    assert_eq!(mf_sequences(&sorted), displayed(&[5, 7, 1]));
    // "copyWith" of a SortedCollection, a copy, which is a SortedCollection with the same sort
    // method, to which the element is added as "add" adds it (dynarray.cbl and srtdclln.cbl of
    // Personal COBOL 1.1); the collection itself stays as it is.
    let with = format!(
        "{}MOVE 6 TO E\nINVOKE D \"copyWith\" USING E RETURNING S\nMOVE 1 TO E\nINVOKE S \"add\" USING E\n{}{}",
        values_of("D", "SortedCollection", &[9, 5, 7]),
        shown("S"),
        shown("D")
    );
    assert_eq!(mf_sequences(&with), displayed(&[1, 5, 6, 7, 9, 5, 7, 9]));
    let refusals = [
        // "Raise an exception as SortedCollections should not implement this method": "atPut"
        // (clsrtd05), which "replaceSubCollection" sends, and "insertAllAfter" (clsrtd08), which
        // "concat" sends.
        (
            format!("{}{}MOVE 1 TO F\nINVOKE D \"replaceSubCollection\" USING F F B F", values_of("D", "SortedCollection", &[5]), array_of("B", &[1])),
            format!("SortedCollections should not implement \"atPut\", which \"replaceSubCollection\" sends{raises}"),
        ),
        (
            format!("{}{}INVOKE D \"concat\" USING B RETURNING S", array_of("D", &[5]), values_of("B", "SortedCollection", &[1])),
            format!("SortedCollections should not implement \"insertAllAfter\", which \"concat\" sends to the collection which it is given{raises}"),
        ),
        (
            format!("{}MOVE 1 TO F\nMOVE 3 TO G\nMOVE 3 TO K\nINVOKE D \"replaceSubCollection\" USING F G D K", array_of("D", &[5, 7, 9, 4])),
            format!("Size of the replacement collection does not match size indicated by indices, for \"replaceSubCollection\" of 3 elements from 3 of D, which has 4{raises}"),
        ),
        (
            format!("{}{}INVOKE D \"copyReplaceAll\" USING B B RETURNING S", values_of("D", "OrderedCollection", &[5, 5, 5]), values_of("B", "OrderedCollection", &[5, 5])),
            unsettled("UOO093", "not supported: \"copyReplaceAll\" of an OrderedCollection in which occurrences of B overlap, as its page does not tell which it replaces (cldyar0e)").to_string(),
        ),
        (
            format!("{}INVOKE OrderedCollection \"ofValues\" USING COBOLComp5 N RETURNING B\nINVOKE D \"copyReplaceAll\" USING B B RETURNING S", values_of("D", "OrderedCollection", &[5])),
            unsettled("UOO088", "not supported: \"copyReplaceAll\" of an OrderedCollection with B, which is empty, as its page does not tell what it replaces then").to_string(),
        ),
        (
            format!("{}MOVE 3 TO F\nINVOKE D \"insertAllAfter\" USING F D RETURNING S", values_of("D", "OrderedCollection", &[5])),
            unsettled("UOO086", "not supported: \"insertAllAfter\" after F, which is 3, out of the bounds of the OrderedCollection, as its page does not tell what it does then").to_string(),
        ),
        (
            format!("{}INVOKE Bag \"ofValues\" USING COBOLComp5 N RETURNING B\nINVOKE D \"concat\" USING B RETURNING S", values_of("D", "OrderedCollection", &[5])),
            unsettled("UOO087", "not supported: \"concat\" of an OrderedCollection with B, which is not an Array, OrderedCollection or SortedCollection, as its page does not tell in which order the elements of another collection come").to_string(),
        ),
        (
            "MOVE 2 TO F\nINVOKE Array \"ofValues\" USING COBOLComp5 F RETURNING D\nINVOKE D \"reverse\" RETURNING S".to_string(),
            unsettled("UOO026", "not supported: \"reverse\" of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds").to_string(),
        ),
    ];
    for (statements, expected) in refusals {
        assert_eq!(mf_sequences(&statements), expected, "{statements}");
    }
}

/// [MF] `mf_sequences` with U in PIC 9(9) COMP-5, Y in PIC 9 COMP-5, W in PIC X(5), L of 5 and
/// cobolpicx.
fn mf_collections(statements: &str) -> String {
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    CharacterArray IS CLASS \"chararry\"\n    Array IS CLASS \"array\"\n    \
         OrderedCollection IS CLASS \"ordrdcll\"\n    SortedCollection IS CLASS \"srtdclln\"\n    Bag IS CLASS \"bag\"\n    ValueSet IS CLASS \"valueset\"\n    \
         COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n\
         01 E PIC S9(9) COMP-5.\n01 F PIC S9(9) COMP-5.\n01 G PIC S9(9) COMP-5.\n01 N PIC S9(9) COMP-5 VALUE 4.\n01 K PIC S9(9) COMP-5.\n\
         01 U PIC 9(9) COMP-5.\n01 Y PIC 9 COMP-5.\n01 R PIC 99 COMP-5.\n01 W PIC X(5).\n01 L PIC S9(9) COMP-5 VALUE 5.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
    );
    outcome_in(&[&client], Dialect::MicroFocus)
}

#[test]
fn micro_focus_conversions_of_collections() {
    let raises = ", so it raises an exception, which ends the run as no exception handler is registered";
    let ordered = values_of("D", "OrderedCollection", &[5, 7, 5, 9]);
    // "Returns an instance of Bag", "of ValueSet with the same elements as this collection"
    // (clcoll04, clcoll08); "Returns a copy of this collection stored as anArray" (clcoll03);
    // "Returns an instance of OrderedCollection with the same elements" (clcoll12); "Returns the
    // first Index of lnkElement" (clcoll0q); "Return the total number of elements capable of being
    // stored" (clcoll09), of an Array and a Bag their size (collectn.cbl of Personal COBOL 1.1);
    // "Return a copy of this bag" (clbagg04).
    let cases = [
        ("INVOKE D \"asBag\" RETURNING B\nMOVE 5 TO E\nINVOKE B \"occurrencesOf\" USING E RETURNING K\nDISPLAY K\nINVOKE B \"capacity\" RETURNING K\nDISPLAY K\nINVOKE B \"copy\" RETURNING S\nINVOKE S \"size\" RETURNING K\nDISPLAY K".to_string(), "+0000000002\n+0000000004\n+0000000004\n".to_string()),
        ("INVOKE D \"asValueSet\" RETURNING B\nINVOKE B \"size\" RETURNING K\nDISPLAY K\nINVOKE B \"isIndexed\" RETURNING Y\nDISPLAY Y".to_string(), "+0000000003\n01\n".to_string()),
        (format!("INVOKE D \"asArray\" RETURNING S\nINVOKE S \"capacity\" RETURNING K\nDISPLAY K\n{}", shown("S")), "+0000000004\n".to_string() + &displayed(&[5, 7, 5, 9])),
        (format!("INVOKE D \"asArray\" RETURNING T\nINVOKE T \"asOrderedCollection\" RETURNING S\nMOVE 1 TO E\nINVOKE S \"add\" USING E\n{}", shown("S")), displayed(&[5, 7, 5, 9, 1])),
        ("MOVE 9 TO E\nINVOKE D \"indexOf\" USING E RETURNING U\nDISPLAY U\nMOVE 8 TO E\nINVOKE D \"indexOf\" USING E RETURNING U\nDISPLAY U".to_string(), "0000000004\n0000000000\n".to_string()),
        // "Return true (1) if this object is an indexed instance" (clcoll0t), "if this collection
        // and aCollection are compatible" (clcoll0r): of the same template (collectn.cbl).
        ("INVOKE D \"isIndexed\" RETURNING Y\nDISPLAY Y\nINVOKE Bag \"ofValues\" USING COBOLComp5 N RETURNING B\nINVOKE D \"isCompatible\" USING B RETURNING R\nDISPLAY R\nINVOKE Bag \"ofReferences\" USING N RETURNING B\nINVOKE D \"isCompatible\" USING B RETURNING R\nDISPLAY R".to_string(), "01\n001\n000\n".to_string()),
        // "If aCollection is compatible with this collection then add all the elements"
        // (clcoll02), "remove all the elements" (clcoll0y); "Append the contents" (cldyar02).
        (format!("{}{}INVOKE D \"addAll\" USING T\nINVOKE D \"removeAll\" USING B\n{}", array_of("T", &[5, 1]), array_of("B", &[5, 5, 5]), shown("D")), displayed(&[7, 9, 1])),
        (format!("{}INVOKE D \"asBag\" RETURNING B\nINVOKE B \"addAll\" USING T\nINVOKE B \"removeAll\" USING D\nINVOKE B \"size\" RETURNING K\nDISPLAY K\nINVOKE D \"asValueSet\" RETURNING S\nINVOKE S \"addAll\" USING T\nINVOKE S \"size\" RETURNING K\nDISPLAY K", array_of("T", &[5, 1])), "+0000000002\n+0000000004\n".to_string()),
        ("MOVE 2 TO F\nINVOKE D \"atNoGC\" USING F RETURNING E\nDISPLAY E".to_string(), "+0000000007\n".to_string()),
    ];
    for (statements, expected) in cases {
        assert_eq!(mf_collections(&format!("{ordered}{statements}")), expected, "{statements}");
    }
    // Of a SortedCollection, the same.
    let sorted = format!("{}INVOKE D \"asArray\" RETURNING S\n{}", values_of("D", "SortedCollection", &[9, 5, 7]), shown("S"));
    assert_eq!(mf_collections(&sorted), displayed(&[5, 7, 9]));
    // "Cause this Sequenced collection to become larger" (clseqn0j): to twice ten more than its
    // size (sequence.cbl of Personal COBOL 1.1).
    let grown = format!("{}INVOKE D \"grow\"\nINVOKE D \"capacity\" RETURNING K\nDISPLAY K\nMOVE 26 TO K\nINVOKE D \"atPut\" USING K E\nINVOKE D \"at\" USING K RETURNING E\nDISPLAY E", array_of("D", &[5, 7, 3]));
    assert_eq!(mf_collections(&grown), "+0000000026\n+0000000003\n");
    // "Display the contents of this collection on the screen" (clcoll0i), as collectn.cbl does;
    // "Convert this collection of CharacterArrays to a single CharacterArray separated by
    // lnkString" (clcoll06), "by the linefeed character" (clcoll0z); "Returns true (1) if this
    // type of collection contains characters" (clcoll0c), which collectn.cbl asks the template.
    let words = "INVOKE OrderedCollection \"ofReferences\" USING N RETURNING D\nMOVE \"alpha\" TO W\nINVOKE CharacterArray \"withLengthValue\" USING L W RETURNING C\nINVOKE D \"add\" USING C\nMOVE \"beta\" TO W\nINVOKE CharacterArray \"withLengthValue\" USING L W RETURNING C\nINVOKE D \"add\" USING C\nMOVE 1 TO F\nMOVE \"-\" TO W\nINVOKE CharacterArray \"withLengthValue\" USING F W RETURNING T\n";
    assert_eq!(mf_collections(&format!("{words}INVOKE D \"display\"\nDISPLAY \"|\"")), "(alpha beta  )|\n");
    assert_eq!(mf_collections(&format!("{words}INVOKE D \"AsSeparatedString\" USING T RETURNING S\nINVOKE S \"display\"\nINVOKE D \"As0ASeparatedString\" RETURNING S\nINVOKE S \"display\"")), "alpha-beta alpha\nbeta ");
    let picx = "MOVE 1 TO F\nINVOKE cobolpicx \"newClass\" USING L RETURNING C\nINVOKE OrderedCollection \"ofValues\" USING C N RETURNING D\nMOVE \"pear\" TO W\nINVOKE D \"add\" USING W\nINVOKE D \"containsCharacters\" RETURNING R\nDISPLAY R\nINVOKE D \"display\"";
    assert_eq!(mf_collections(picx), "001\n(pear  )");
    let refusals = [
        (format!("{ordered}INVOKE D \"asIdentitySet\" RETURNING S"), unsettled("UOO029", "not supported: \"asIdentitySet\" of an OrderedCollection \"ofValues\", as an IdentitySet of intrinsic data has no object references to compare, and the class library reference does not tell how it compares them").to_string()),
        (format!("{ordered}INVOKE D \"asBag\" RETURNING B\nINVOKE B \"asArray\" RETURNING S"), "not supported: \"asArray\" of a Bag, which \"stores non-ordered elements\" (clbagg00, clvalu00), as no page tells in which order it gives them".to_string()),
        (format!("{ordered}INVOKE D \"asBag\" RETURNING B\nINVOKE D \"addAll\" USING B"), "not supported: \"addAll\" of an OrderedCollection with B, which is not an Array, OrderedCollection or SortedCollection, as no page tells in which order it gives its elements".to_string()),
        (format!("{ordered}INVOKE D \"asArray\" RETURNING S\nINVOKE S \"addAll\" USING D"), format!("elements cannot be added to an Array with \"add\", which \"addAll\" sends{raises}")),
        (format!("{ordered}INVOKE D \"asArray\" RETURNING S\nINVOKE S \"removeAll\" USING D"), format!("elements cannot be removed from Sequenced collections, with \"remove\", which \"removeAll\" sends{raises}")),
        (format!("{ordered}INVOKE D \"asArray\" RETURNING S\nINVOKE S \"remove\" USING E"), format!("elements cannot be removed from Sequenced collections, with \"remove\"{raises}")),
        (format!("{ordered}{}INVOKE D \"removeAll\" USING T", array_of("T", &[8])), format!("the OrderedCollection does not have an element of T for \"remove\", which \"removeAll\" sends{raises}")),
        (format!("{ordered}INVOKE D \"containsCharacters\" RETURNING R"), "not supported: \"containsCharacters\" of an OrderedCollection \"ofValues\" of COBOLComp5, which collectn.cbl of Personal COBOL 1.1 asks the template, and no page tells what COBOLComp5 gives back".to_string()),
        (format!("{ordered}INVOKE D \"asBag\" RETURNING B\nINVOKE B \"indexOf\" USING E RETURNING U"), "not supported: \"indexOf\" of a Bag, which has no index positions, and does not understand \"firstIndexOf\", which collectn.cbl of Personal COBOL 1.1 sends".to_string()),
        (format!("{ordered}INVOKE D \"display\""), "not supported: \"display\" of an OrderedCollection with an element which is not a CharacterArray, a ByteArray or cobolpicx data, which display themselves (clchar0k, clbyar0j, clpicx0f)".to_string()),
        (format!("{ordered}INVOKE D \"As0ASeparatedString\" RETURNING S"), "not supported: \"As0ASeparatedString\" of an OrderedCollection with an element which is not a CharacterArray: \"Each element must be an instance of CharacterArray\" (clcoll0z)".to_string()),
    ];
    for (statements, expected) in refusals {
        assert_eq!(mf_collections(&statements), expected, "{statements}");
    }
}

/// [MF] "atAllPut", "replaceAll" and "finalize" of a SortedCollection (clsrtd04, clsrtd09,
/// clsrtd07), which "Destroys the collection" (clcoll0n), and RecursiveSet, "a private class"
/// (clrcrs00), to which collectn.cbl sends "includes", "add" and "remove" in "display" (clrcrs02,
/// clrcrs07, clrcrs09), refused as a class, here with "includes". The own "add", "remove" and
/// "doWithOutCopy" of Collection, which "Raise an exception as this should be implemented by a
/// subclass" (clcoll01, clcoll0x) or "in a subclass of Collection" (clcoll0l), no collection here
/// gets: each has its own.
#[test]
fn micro_focus_sorted_and_private_collections() {
    let sorted = values_of("D", "SortedCollection", &[9, 5, 7]);
    let all = format!("{sorted}MOVE 4 TO E\nINVOKE D \"atAllPut\" USING E\n{}INVOKE D \"finalize\" RETURNING S\nINVOKE D \"size\" RETURNING K", shown("D"));
    assert_eq!(mf_collections(&all), format!("{}a method is invoked on D, which refers to an object which \"finalize\" destroyed", displayed(&[4, 4, 4])));
    let replaced = format!("{sorted}MOVE 1 TO F\nMOVE 2 TO G\nINVOKE D \"replaceAll\" USING E K F G");
    assert_eq!(
        mf_collections(&replaced),
        unsettled("UOO110", "not supported: \"replaceAll\" of a SortedCollection, \"Replace all the occurrences of anElement between the indices fromIndex and toIndex with anElement2\" (clsrtd09), as the page does not tell whether it puts anElement2 where the sort method puts it")
    );
    // Every method page of RecursiveSet, each method on two pages (clrcrs00).
    let pages = [
        ("clrcrs01", "add", "USING O"), ("clrcrs02", "add", "USING O"), ("clrcrs04", "getSet", "RETURNING O"), ("clrcrs05", "getSet", "RETURNING O"),
        ("clrcrs06", "includes", "USING O RETURNING R"), ("clrcrs07", "includes", "USING O RETURNING R"), ("clrcrs08", "remove", "USING O"), ("clrcrs09", "remove", "USING O"),
    ];
    for (page, method, rest) in pages {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    RecursiveSet IS CLASS \"recurset\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R PIC 99 COMP-5.\nPROCEDURE DIVISION.\n\
             DISPLAY \"before\"\n    INVOKE RecursiveSet \"{method}\" {rest}\n    STOP RUN.\n"
        );
        assert_eq!(
            outcome_in(&[&client], Dialect::MicroFocus),
            "before\nnot supported: RecursiveSet, \"a private class which is used by the class library to prevent recursive display of collections\" (clrcrs00), as here \"display\" of a collection displays only CharacterArrays, ByteArrays and cobolpicx data, which hold no collection, and \"getSet\" gives back a set of a class which no page tells (clrcrs05)",
            "{page}"
        );
    }
}

/// [MF] The methods of ByteArray page by page which no other test names, by the pages of the copy
/// of Server Express 4.0 SP2, as for CharacterArray: there is no source of ByteArray.
#[test]
fn micro_focus_byte_array_page_by_page() {
    let b = |to: &str, text: &str| made(to, "ByteArray", text);
    let zero = |text: &str| format!("MOVE \"{text}\" TO X\nMOVE LOW-VALUE TO X({}:1)\n", text.len() + 1);
    let cases: Vec<(&str, String, String)> = vec![
        // "Return a copy of this object" (clbyar01).
        ("clbyar01", format!("{}INVOKE S \"asByteArray\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\nINVOKE T \"equal\" USING S RETURNING R\nDISPLAY R\nIF T NOT = S DISPLAY \"copy\" END-IF", b("S", "ab")), "ab|\n001\ncopy\n".into()),
        // "returns the value as a PIC S9(9) COMP-5, in an instance of COBOLComp5" (clbyar03).
        ("clbyar03", format!("{}INVOKE S \"asCOMP5Object\" RETURNING V\nINVOKE V \"getValue\" RETURNING K\nDISPLAY K", b("S", "42")), "0000000042\n".into()),
        // "stripping any enclosing quotes from the value" (clbyar05).
        ("clbyar05", "MOVE '\"a.b\"' TO X\nMOVE 5 TO N\nINVOKE ByteArray \"withLengthValue\" USING N X RETURNING S\nINVOKE S \"asInternalFilename\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"".into(), "a.b|\n".into()),
        // "folded to lower-case" (clbyar06).
        ("clbyar06", format!("{}INVOKE S \"asLowercase\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"", b("S", "AbC")), "abc|\n".into()),
        // "as a null-terminated string" (clbyar07, clbyar0q).
        ("clbyar07", format!("{}INVOKE S \"asParameter\" RETURNING G\nDISPLAY G(1:2)\nIF G(3:1) = LOW-VALUE DISPLAY \"null\" END-IF", b("S", "ab")), "ab\nnull\n".into()),
        ("clbyar0q", format!("{}INVOKE S \"getValueZ\" RETURNING G\nDISPLAY G(1:2)\nIF G(3:1) = LOW-VALUE DISPLAY \"null\" END-IF", b("S", "ab")), "ab\nnull\n".into()),
        // "an instance of COBOLPicx which has the same value" (clbyar08).
        ("clbyar08", format!("{}INVOKE S \"asPicX\" RETURNING U\nINVOKE U \"size\" RETURNING L\nDISPLAY L\nINVOKE U \"display\"\nDISPLAY \".\"", b("S", "kiwi")), "+0000000004\nkiwi.\n".into()),
        // "with the null-terminated string in lnkString concatenated" (clbyar0f).
        ("clbyar0f", format!("{}{}INVOKE S \"concatZ\" USING X RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"", b("S", "ab"), zero("cd")), "abcd|\n".into()),
        // "true if this type of collection contains characters" (clbyar0g).
        ("clbyar0g", format!("{}INVOKE S \"containsCharacters\" RETURNING R\nDISPLAY R", b("S", "ab")), "001\n".into()),
        // "equal" (clbyar0k) and "equalsIgnoreCase" (clbyar0l).
        ("clbyar0k", format!("{}{}INVOKE S \"equal\" USING T RETURNING R\nDISPLAY R", b("S", "ab"), b("T", "ac")), "000\n".into()),
        ("clbyar0l", format!("{}{}INVOKE S \"equalsIgnoreCase\" USING T RETURNING R\nDISPLAY R", b("S", "ab"), b("T", "AB")), "001\n".into()),
        (
            "clbyar0n",
            format!("{}INVOKE S \"getAddress\" RETURNING P", b("S", "ab")),
            "not supported: \"getAddress\" of a ByteArray, which gives \"the address of the value in this instance\" (clbyar0n), as the characters of objects of the class library are not in storage of the run which a pointer addresses".into(),
        ),
        // "the first lnksize bytes of this instance" (clbyar0p).
        ("clbyar0p", format!("{}MOVE 2 TO K\nMOVE \"***\" TO G\nINVOKE S \"getValueWithSize\" USING K RETURNING G\nDISPLAY G", b("S", "abc")), "ab*\n".into()),
        // The comparisons (clbyar0r, clbyar0s, clbyar0z), and with "the first compareLength bytes
        // of compareValue" (clbyar0u, clbyar10, clbyar16).
        (
            "clbyar0r, clbyar0s, clbyar0z",
            format!(
                "{}{}INVOKE T \"greaterThan\" USING S RETURNING R\nDISPLAY R\nINVOKE S \"greaterThanOrEqual\" USING S RETURNING R\nDISPLAY R\n\
                 INVOKE T \"lessThanOrEqual\" USING S RETURNING R\nDISPLAY R",
                b("S", "ab"),
                b("T", "abd")
            ),
            "001\n001\n000\n".into(),
        ),
        (
            "clbyar0u, clbyar10, clbyar16",
            format!(
                "{}MOVE \"abc\" TO X\nMOVE 2 TO K\nINVOKE S \"GreaterThanbyLengthValue\" USING K X RETURNING R\nDISPLAY R\n\
                 INVOKE S \"lessThanbyLengthValue\" USING K X RETURNING R\nDISPLAY R\n{}MOVE \"abc\" TO X\n\
                 INVOKE T \"equalsIgnoreCasebyLengthValue\" USING K X RETURNING R\nDISPLAY R",
                b("S", "b"),
                b("T", "AB")
            ),
            "001\n000\n001\n".into(),
        ),
        // "If it is shorter, then the remaining space in this instance is space filled" (clbyar11);
        // "This method also resets the size of this instance" (clbyar17).
        (
            "clbyar11, clbyar17",
            format!(
                "{}{}INVOKE T \"moveValue\" USING S\nINVOKE T \"display\"\nDISPLAY \"|\"\n{}INVOKE U \"moveValue\" USING S\nINVOKE U \"display\"\nDISPLAY \"|\"\n\
                 INVOKE T \"resetValue\" USING S\nINVOKE T \"sizeInBytes\" RETURNING L\nDISPLAY L",
                b("S", "banana"),
                b("T", "APPLE"),
                b("U", "PEARTREE")
            ),
            "banan|\nbanana  |\n+0000000006\n".into(),
        ),
        // "reads the same number of bytes from lnkstring as the current size" (clbyar18).
        ("clbyar18", format!("{}MOVE \"xyzw\" TO X\nINVOKE S \"setValue\" USING X\nINVOKE S \"display\"\nDISPLAY \"|\"", b("S", "abc")), "xyz|\n".into()),
        // "the number of bytes required for this instance" (clbyar19).
        ("clbyar19", format!("{}INVOKE S \"sizeInBytes\" RETURNING L\nDISPLAY L", b("S", "abc")), "+0000000003\n".into()),
        // "larger or smaller according to the requiredSize parameter" (clbyar0t).
        (
            "clbyar0t",
            format!("{}MOVE 4 TO N\nINVOKE S \"growTo\" USING N\nINVOKE S \"sizeInBytes\" RETURNING L\nDISPLAY L\nMOVE 1 TO N\nINVOKE S \"growTo\" USING N\nINVOKE S \"display\"\nDISPLAY \"|\"", b("S", "ab")),
            "+0000000004\na|\n".into(),
        ),
        // "the same size and value as ByteArray instance lnkObject" (clbyar1c).
        ("clbyar1c", format!("{}INVOKE ByteArray \"withAll\" USING S RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"", b("S", "ab ")), "ab |\n".into()),
        // "of length lnkSize and value lnkValue" (clbyar1e, clbyar1g); "the value of
        // null-terminated string lnkString" (clbyar1f).
        (
            "clbyar1e, clbyar1g, clbyar1f",
            format!(
                "MOVE \"abcdef\" TO X\nMOVE 3 TO N\nINVOKE ByteArray \"withLengthValue\" USING N X RETURNING S\nINVOKE S \"display\"\nDISPLAY \"|\"\n\
                 INVOKE ByteArray \"withByteLengthValue\" USING N X RETURNING S\nINVOKE S \"display\"\nDISPLAY \"|\"\n{}\
                 INVOKE ByteArray \"withValue\" USING X RETURNING S\nINVOKE S \"display\"\nDISPLAY \"|\"",
                zero("pear")
            ),
            "abc|\nabc|\npear|\n".into(),
        ),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(pages, statements, expected)| {
            let got = mf_strings(statements);
            (&got != expected).then(|| format!("{pages}: {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn micro_focus_hexadecimal_contents() {
    let run = |class: &str, text: &str, statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    CharacterArray IS CLASS \"chararry\"\n    ByteArray IS CLASS \"bytearry\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n\
             01 N PIC S9(9) COMP-5 VALUE {}.\n01 X PIC X(9) VALUE \"{text}\".\n01 H PIC 9(9) COMP-5.\n01 R PIC 99 COMP-5.\n\
             PROCEDURE DIVISION.\n    INVOKE {class} \"withLengthValue\" USING N X RETURNING S\n{statements}\n    STOP RUN.\n",
            text.len()
        );
        outcome_in(&[&client], Dialect::MicroFocus)
    };
    // "Assumes contents of this instance are hexadecimal numbers and returns as a PIC 9(9)
    // COMP-5" (clchar04, clbyar04).
    let hex = "INVOKE S \"asHEX\" RETURNING H\nDISPLAY H";
    assert_eq!(run("CharacterArray", "1fA0", hex), "0000008096\n");
    assert_eq!(run("ByteArray", "FFFFFFFF", hex), "4294967295\n");
    let refused = unsettled("UOO066", "not supported: \"asHEX\" of a CharacterArray which does not hold one to eight hexadecimal digits, as its page does not tell what it gives back then");
    assert_eq!(run("CharacterArray", "12 4", hex), refused);
    assert_eq!(run("CharacterArray", "123456789", hex), refused);
    assert_eq!(run("CharacterArray", "1f", "INVOKE S \"asHEX\" RETURNING N"), "the method \"asHEX\" gives back PIC 9(9) COMP-5, but N is not described so");
    // "Returns true (1) if this collection and aCollection are compatible" (clchar0y, clbyar0x).
    let compatible = "INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING T\nINVOKE S \"isCompatible\" USING T RETURNING R\nDISPLAY R";
    assert_eq!(run("CharacterArray", "ab", compatible), "001\n");
    assert_eq!(
        run("ByteArray", "ab", compatible),
        unsettled("UOO067", "not supported: \"isCompatible\" of a ByteArray with T, which is not a ByteArray, as the pages do not tell which collections are compatible")
    );
    // "Return 2 if lnkChar is a Double-Byte character, 1 if lnkChar is a Single-Byte character"
    // (clchar0c).
    assert_eq!(
        run("CharacterArray", "ab", "INVOKE S \"charLengthInBytes\" USING X RETURNING H"),
        "not supported: \"charLengthInBytes\" of CharacterArray, as which characters are double-byte depends on a code page, which no page names (clchar0c)"
    );
}

/// [MF] A program with CharacterArray, ByteArray, cobolpicx, COBOLComp5 and Filename, and what it
/// displays.
fn mf_strings(statements: &str) -> String {
    mf_strings_by(statements, None)
}

/// [MF] As `mf_strings`, with run.dbcs-environment false.
fn mf_strings_sbcs(statements: &str) -> String {
    mf_strings_by(statements, Some("dbcs-environment = false"))
}

fn mf_strings_by(statements: &str, run: Option<&str>) -> String {
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    CharacterArray IS CLASS \"chararry\"\n    ByteArray IS CLASS \"bytearry\"\n    \
         cobolpicx IS CLASS \"picx\"\n    COBOLComp5 IS CLASS \"comp5\"\n    Filename IS CLASS \"filename\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 U OBJECT REFERENCE.\n01 V OBJECT REFERENCE.\n\
         01 N PIC S9(9) COMP-5.\n01 X PIC X(12).\n01 Y PIC X(24).\n01 L PIC S9(9) COMP-5.\n01 H PIC S9(9) COMP-5.\n01 K PIC 9(9) COMP-5.\n\
         01 R PIC 99 COMP-5.\n01 C PIC X.\n01 P POINTER.\n01 G PIC X(3).\n\
         PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
    );
    match run {
        Some(run) => outcome_with_run(&[&client], run),
        None => outcome_in(&[&client], Dialect::MicroFocus),
    }
}

/// [MF] INVOKE statements which make `to` an instance of `class` of these characters.
fn made(to: &str, class: &str, text: &str) -> String {
    format!("MOVE {} TO N\nMOVE \"{text}\" TO X\nINVOKE {class} \"withLengthValue\" USING N X RETURNING {to}\n", text.len())
}

#[test]
fn micro_focus_character_array_by_its_source() {
    // What the pages of CharacterArray do not tell, as chararry.cbl of Personal COBOL for Windows
    // 1.1 (1996) does it: "compareTo", "lessThan", "greaterThan", "lessThanOrEqual" and
    // "greaterThanOrEqual" (clchar0e, clchar0z, clchar0s, clchar10, clchar0t) compare as
    // alphanumeric items, the shorter with spaces after it, and so does "equal" (clchar0l);
    // "equalsIgnoreCase" in upper case (clchar0m); "GreaterThanbyLengthValue",
    // "lessThanbyLengthValue" and "equalsIgnoreCasebyLengthValue" with the first compareLength
    // bytes (clchar0v, clchar11, clchar17).
    let compare = format!(
        "{}{}{}INVOKE S \"compareTo\" USING T RETURNING L\nDISPLAY L\nINVOKE T \"compareTo\" USING S RETURNING L\nDISPLAY L\n\
         INVOKE S \"compareTo\" USING U RETURNING L\nDISPLAY L\nINVOKE S \"lessThan\" USING T RETURNING R\nDISPLAY R\n\
         INVOKE S \"greaterThan\" USING T RETURNING R\nDISPLAY R\nINVOKE S \"lessThanOrEqual\" USING U RETURNING R\nDISPLAY R\n\
         INVOKE S \"greaterThanOrEqual\" USING U RETURNING R\nDISPLAY R\nINVOKE S \"equal\" USING U RETURNING R\nDISPLAY R\n\
         {}INVOKE S \"equalsIgnoreCase\" USING V RETURNING R\nDISPLAY R\n\
         MOVE \"apricot\" TO Y\nMOVE 2 TO N\nINVOKE S \"GreaterThanbyLengthValue\" USING N Y RETURNING R\nDISPLAY R\n\
         MOVE 3 TO N\nINVOKE S \"lessThanbyLengthValue\" USING N Y RETURNING R\nDISPLAY R\n\
         MOVE \"APPLEX\" TO Y\nMOVE 5 TO N\nINVOKE S \"equalsIgnoreCasebyLengthValue\" USING N Y RETURNING R\nDISPLAY R",
        made("S", "CharacterArray", "apple"),
        made("T", "CharacterArray", "banana"),
        made("U", "CharacterArray", "apple  "),
        made("V", "CharacterArray", "APPLE ")
    );
    assert_eq!(mf_strings(&compare), "-0000000001\n+0000000001\n+0000000000\n001\n000\n001\n001\n001\n001\n001\n001\n001\n");
    // "hash" (clchar0x), from the last character which is not a space back to the first, 47 times
    // what it has so far and the character; "description" (clchar0j), its characters between
    // quotation marks; "isCompatible" (clchar0y), true whatever the collection;
    // "withSpaceTerminator" (clchar1j) to the first space; "ofValues" (clchar16), as "new" makes
    // it; "growTo" (clchar0u) of SequencedCollection, with low-values, giving back the receiver.
    let more = format!(
        "{}INVOKE S \"hash\" RETURNING H\nDISPLAY H\nINVOKE S \"description\" RETURNING T\nINVOKE T \"display\"\nDISPLAY \".\"\n\
         {}INVOKE S \"isCompatible\" USING U RETURNING R\nDISPLAY R\n\
         MOVE \"pear tree\" TO X\nINVOKE CharacterArray \"withSpaceTerminator\" USING X RETURNING T\nINVOKE T \"display\"\nDISPLAY \".\"\n\
         MOVE 5 TO N\nINVOKE CharacterArray \"ofValues\" USING V N RETURNING T\nINVOKE T \"size\" RETURNING L\nDISPLAY L\n\
         MOVE 6 TO N\nINVOKE S \"growTo\" USING N RETURNING T\nIF T = S DISPLAY \"self\" END-IF\nINVOKE S \"at\" USING N RETURNING C\n\
         IF C = LOW-VALUE DISPLAY \"low\" END-IF\nINVOKE S \"size\" RETURNING L\nDISPLAY L\nMOVE 1 TO N\nINVOKE S \"growTo\" USING N\nINVOKE S \"display\"\nDISPLAY \".\"",
        made("S", "CharacterArray", "ab  "),
        made("U", "ByteArray", "x")
    );
    assert_eq!(mf_strings_sbcs(&more), "+0000004703\n\"ab  \".\n001\npear.\n+0000000005\nself\nlow\n+0000000006\na.\n");
    // "asSeparateLines" (clchar09, clbyar09) makes no line of no length, as chararry.cbl and
    // picx.cbl do: none before the first linefeed, between two, or after the last.
    let lines = "MOVE ALL X\"0A\" TO X\nMOVE \"ab\" TO X(2:2)\nMOVE \"c\" TO X(5:1)\nMOVE 6 TO N\n\
                 INVOKE ByteArray \"withLengthValue\" USING N X RETURNING S\nINVOKE S \"asSeparateLines\" RETURNING T\n\
                 INVOKE T \"size\" RETURNING L\nDISPLAY L\nMOVE 2 TO N\nINVOKE T \"at\" USING N RETURNING U\nINVOKE U \"display\"\nDISPLAY \".\"";
    assert_eq!(mf_strings(lines), "+0000000002\nc.\n");
    // "asPicX" (clchar08), an instance of a clone of cobolpicx for its length; "asCOMP5Object"
    // (clchar03), one of COBOLComp5; "concat" with an instance of cobolpicx (clchar0f); and a
    // comparison with one.
    let objects = format!(
        "{}INVOKE S \"asPicX\" RETURNING U\nINVOKE U \"size\" RETURNING L\nDISPLAY L\nINVOKE U \"display\"\nDISPLAY \".\"\n\
         INVOKE S \"concat\" USING U RETURNING T\nINVOKE T \"display\"\nDISPLAY \".\"\n\
         INVOKE S \"compareTo\" USING U RETURNING L\nDISPLAY L\n{}INVOKE T \"asCOMP5Object\" RETURNING V\nINVOKE V \"getValue\" RETURNING K\nDISPLAY K",
        made("S", "CharacterArray", "kiwi"),
        made("T", "ByteArray", "42")
    );
    assert_eq!(mf_strings(&objects), "+0000000004\nkiwi.\nkiwikiwi.\n+0000000000\n0000000042\n");
    // ByteArray, of which there is no source, where picx.cbl, of cobolpicx, which "provides the
    // same functionality as ByteArray" (clbyar00), does the same: the comparisons (clbyar0d, clbyar0y) and
    // "hash" (clbyar0w).
    let bytes = format!(
        "{}{}{}INVOKE S \"compareTo\" USING T RETURNING L\nDISPLAY L\nINVOKE S \"hash\" RETURNING H\nDISPLAY H\n\
         INVOKE S \"equal\" USING U RETURNING R\nDISPLAY R\nINVOKE S \"lessThan\" USING T RETURNING R\nDISPLAY R",
        made("S", "ByteArray", "ab"),
        made("T", "ByteArray", "abd"),
        made("U", "ByteArray", "ab ")
    );
    assert_eq!(mf_strings(&bytes), "-0000000001\n+0000004703\n001\n001\n");
    let refused = [
        (format!("{}INVOKE S \"hash\" RETURNING H", made("S", "CharacterArray", "abcdefgh")),
         unsettled("UOO064", "not supported: \"hash\" of a CharacterArray whose hash has more than nine digits on the way, as the source of the class library does not tell what it is then")),
        (format!("{}INVOKE S \"description\" RETURNING T", made("S", "ByteArray", "ab")),
         unsettled("UOO065", "not supported: \"description\" of a ByteArray, as its page does not tell it (clbyar0i), and no source of ByteArray does: chararry.cbl gives a string of the class of the receiver, picx.cbl a CharacterArray")),
        (format!("{}{}INVOKE S \"equalsIgnoreCase\" USING T RETURNING R", made("S", "ByteArray", "ab"), made("T", "ByteArray", "AB ")),
         "not supported: \"equalsIgnoreCase\" of ByteArrays of 2 and 3 bytes which differ only by spaces at the end, as chararry.cbl gives true then and picx.cbl, of cobolpicx, which \"provides the same functionality as ByteArray\" (clbyar00), false"),
        ("MOVE \"pear tree\" TO X\nINVOKE ByteArray \"withSpaceTerminator\" USING X RETURNING T".to_string(),
         "not supported: \"withSpaceTerminator\" of ByteArray, whose name tells of a space at the end, but whose page tells of a null-terminated string (clbyar1i), and no source of ByteArray tells which"),
        ("MOVE 5 TO N\nINVOKE ByteArray \"ofValues\" USING V N RETURNING T".to_string(),
         "not supported: \"ofValues\" of ByteArray, as its page tells only that the template is not used (clbyar15), not what it makes, and no source of ByteArray tells it"),
        (format!("{}INVOKE S \"getAddress\" RETURNING P", made("S", "CharacterArray", "ab")),
         "not supported: \"getAddress\" of a CharacterArray, which gives \"the address of the value in this instance\" (clchar0o), as the characters of objects of the class library are not in storage of the run which a pointer addresses"),
        (format!("{}MOVE 1 TO N\nINVOKE S \"getValueWithSizeAtPosition\" USING N N RETURNING G", made("S", "ByteArray", "ab")),
         unsettled("UOO068", "not supported: \"getValueWithSizeAtPosition\" of a ByteArray, as its page does not tell whether the position lnkOffset counts from 0 or from 1 (clbyar0v), the same in Server Express 2.0, and chararry.cbl of Personal COBOL for Windows 1.1 has no such method")),
        ("MOVE 0 TO N\nINVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE S \"asPicX\" RETURNING U".to_string(),
         "not supported: \"asPicX\" of a CharacterArray of no characters, as \"newClass\" of cobolpicx, which it sends, makes a clone for 1 byte or more"),
        (format!("{}INVOKE S \"asCOMP5Object\" RETURNING U", made("S", "CharacterArray", "4x")),
         unsettled("UOO039", "not supported: \"asCOMP5Object\" of a CharacterArray which is not only digits of a number up to 999999999, as the class library reference does not tell what it does then")),
        (format!("{}{}INVOKE S \"lessThan\" USING T RETURNING R", made("S", "CharacterArray", "ab"), "INVOKE Filename \"withLengthValue\" USING N X RETURNING T\n"),
         "not supported: \"lessThan\" with T, which does not refer to a CharacterArray, a ByteArray or an instance of cobolpicx"),
    ];
    for (statements, expected) in refused {
        assert_eq!(mf_strings(&statements), expected, "{statements}");
    }
}

#[test]
fn micro_focus_character_array_refusals() {
    // The methods which only the copy of Server Express 4.0 SP2 has: of double-byte environments
    // (clchar1k to clchar1s), Unicode (clchar1t), the OEM character set (clchar1w, clchar1x),
    // resources (clchar1u), and "initializeClassExtension", whose page holds the texts of other
    // methods (clchar1v).
    let s = made("S", "CharacterArray", "ab");
    let dbcs = |m: &str, pages: &str| format!("not supported: \"{m}\" of CharacterArray, a method of double-byte environments ({pages}), as no page tells what makes a run one (cldbar00, clbase14, lhdbcs01, lhedbc01)");
    let refused = [
        (format!("{s}INVOKE S \"asDBKatakana\" RETURNING T"), dbcs("asDBKatakana", "clchar1o")),
        (format!("{s}INVOKE S \"asHiragana\" RETURNING T"), dbcs("asHiragana", "clchar1q")),
        (format!("{s}INVOKE S \"asSingleByte\" RETURNING T"), dbcs("asSingleByte", "clchar1s")),
        (format!("{s}INVOKE S \"asDoubleByte\" RETURNING T"), dbcs("asDoubleByte", "clchar1p")),
        (format!("{s}INVOKE S \"asSBKatakana\" RETURNING T"), dbcs("asSBKatakana", "clchar1r")),
        ("INVOKE CharacterArray \"getDBCSClass\" RETURNING T".to_string(), dbcs("getDBCSClass", "clchar1k, clchar1l")),
        (format!("{s}INVOKE S \"getSBCSClass\" RETURNING T"), dbcs("getSBCSClass", "clchar1m, clchar1n")),
        (format!("{s}INVOKE S \"AsUnicode\" RETURNING T"), "not supported: \"AsUnicode\" of CharacterArray, which \"Returns a unicode string\" (clchar1t), as no page tells its encoding nor its class".to_string()),
        (format!("{s}INVOKE S \"ToOEMInLine\""), "not supported: the methods \"ToOEM\" and \"ToOEMInLine\" of CharacterArray, which translate into \"the OEM-defined character set\" (clchar1w, clchar1x), as no page tells which one that is".to_string()),
        ("MOVE 1 TO K\nINVOKE CharacterArray \"fromResource\" USING S K RETURNING T".to_string(), "not supported: \"fromResource\" of CharacterArray, which loads a string \"from a resource\" of a module (clchar1u), as no page tells what a resource is on this system".to_string()),
        ("INVOKE CharacterArray \"initializeClassExtension\" RETURNING R".to_string(), "not supported: \"initializeClassExtension\" of CharacterArray, whose page holds the texts of other methods (clchar1v)".to_string()),
        ("MOVE \"a\" TO C\nINVOKE CharacterArray \"charLengthInBytes\" USING C RETURNING K".to_string(), "not supported: \"charLengthInBytes\" of CharacterArray, as which characters are double-byte depends on a code page, which no page names (clchar0c)".to_string()),
    ];
    for (statements, expected) in refused {
        assert_eq!(mf_strings(&statements), expected, "{statements}");
    }
}

#[test]
fn micro_focus_filename_set_by_objects() {
    // "setPath", "setBasename" and "setExtension" (clflnm0w, clflnm0s, clflnm0u) as their examples
    // have them, with a CharacterArray, which "withName" takes as a name (clflnm12).
    let statements = format!(
        "MOVE 15 TO N\nMOVE \"c:\\dos\\fred.txt\" TO Y\nINVOKE Filename \"withLengthValue\" USING N Y RETURNING S\n{}INVOKE S \"setPath\" USING T\n{}INVOKE S \"setBasename\" USING T\n\
         {}INVOKE S \"setExtension\" USING T\nMOVE SPACES TO Y\nINVOKE S \"getValue\" RETURNING Y\nDISPLAY Y\nINVOKE S \"setPath\" USING S",
        made("T", "CharacterArray", "c:\\windows\\"),
        made("T", "CharacterArray", "alfred"),
        made("T", "CharacterArray", "bak")
    );
    assert_eq!(mf_strings(&statements), "c:\\windows\\alfred.bak   \nnot supported: \"setPath\" with S, which does not refer to a CharacterArray");
}

#[test]
fn micro_focus_association_instances() {
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Association IS CLASS \"associtn\"\n    CharacterArray IS CLASS \"chararry\"\n    \
             COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
             01 N PIC S9(9) COMP-5 VALUE 3.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.\n01 W PIC 9(9) COMP-5.\n01 R PIC 99 COMP-5.\n01 X PIC X(6) VALUE \"banana\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        );
        outcome_in(&[&client], Dialect::MicroFocus)
    };
    // A clone with a key of three characters and data of COBOLComp5 (18.2.1, 7.3), which "newClass"
    // makes, "a new clone of the class Association" (classn0p): "Return a new
    // instance of Association with the key set to aKey and the data set to aDatum" (classn0l), "the
    // key" and "the data for this association" (classn0e, classn0b, classn0q), "the number of bytes
    // required to store" them (classn0m, classn0c), "the type" (classn0n, classn0d), "Association
    // as the base class for all clones" (classn02), "whether this static structure contains
    // objects" (classn0t), and the data "set to low values" by "key" (classn0k).
    let clone = "INVOKE cobolpicx \"newClass\" USING N RETURNING T\nSET S TO COBOLComp5\nINVOKE Association \"newClass\" USING T S RETURNING C\n\
                 MOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\n\
                 MOVE SPACES TO K\nINVOKE A \"getkey\" RETURNING K\nDISPLAY K\nMOVE 0 TO V\nINVOKE A \"getData\" RETURNING V\nDISPLAY V\n\
                 MOVE 7 TO V\nINVOKE A \"setData\" USING V\nMOVE 0 TO V\nINVOKE A \"getData\" RETURNING V\nDISPLAY V\n\
                 INVOKE A \"keySize\" RETURNING W\nDISPLAY W\nINVOKE C \"getDataSize\" RETURNING W\nDISPLAY W\n\
                 INVOKE A \"keyType\" RETURNING P\nIF P = T DISPLAY \"clone\" END-IF\nINVOKE C \"getDataTemplate\" RETURNING P\nIF P = S DISPLAY \"comp5\" END-IF\n\
                 INVOKE C \"baseClass\" RETURNING P\nSET S TO Association\nIF P = S DISPLAY \"base\" END-IF\n\
                 INVOKE C \"storingObjects\" RETURNING R\nDISPLAY R\nINVOKE C \"key\" USING K RETURNING A\nINVOKE A \"getData\" RETURNING V\nDISPLAY V";
    assert_eq!(run(clone), "abc\n+0000000042\n+0000000007\n0000000003\n0000000004\nclone\ncomp5\nbase\n000\n+0000000000\n");
    // Association itself, whose key and data are objects: "NULL" data of "key".
    let objects = "INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE Association \"key\" USING S RETURNING A\n\
                   INVOKE A \"getData\" RETURNING P\nIF P = NULL DISPLAY \"null\" END-IF\nINVOKE A \"getkey\" RETURNING P\nINVOKE P \"display\"\nDISPLAY \".\"\n\
                   INVOKE A \"setData\" USING A\nINVOKE A \"getData\" RETURNING P\nIF P = A DISPLAY \"self\" END-IF\n\
                   INVOKE Association \"storingObjects\" RETURNING R\nDISPLAY R";
    assert_eq!(run(objects), "null\nban.\nself\n001\n");
    assert_eq!(
        run("INVOKE Association \"getkeySize\" RETURNING W"),
        unsettled("UOO116", "not supported: \"getkeySize\" of an Association whose key is an object, as its page does not tell what it gives back then")
    );
    assert_eq!(
        run("INVOKE Association \"key\" USING A RETURNING A\nINVOKE A \"deepCopy\" RETURNING A"),
        "not supported: \"deepCopy\" of an Association, whose page tells \"Return the type of data being stored in this association\" (classn06), the text of another method, in Server Express 2.0, 4.0 SP2, 5.0 and 5.1 alike, and of which Personal COBOL 1.1 has no method in associtn.cbl, intrnsic.cbl or base.cbl"
    );
    let long = "INVOKE cobolpicx \"newClass\" USING N RETURNING T\nINVOKE Association \"newClass\" USING T S RETURNING C\nINVOKE C \"key\" USING X RETURNING A";
    assert_eq!(run(long), "\"key\" of an Association of values of 3 bytes with X, which has 6: \"only data of the same length can be stored in collections\" (clintr0j)");
}

#[test]
fn micro_focus_dictionary_of_associations() {
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Association IS CLASS \"associtn\"\n    Dictionary IS CLASS \"dictinry\"\n    \
             IdentityDictionary IS CLASS \"idictnry\"\n    CharacterArray IS CLASS \"chararry\"\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n\
             01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
             01 N PIC S9(9) COMP-5 VALUE 3.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n01 X PIC X(6) VALUE \"banana\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        );
        outcome_in(&[&client], Dialect::MicroFocus)
    };
    // "Return a new instance of Dictionary capable of holding a number of associations indicated
    // by lnkSize. The class of Associations to be stored is indicated by assocTemplate. This new
    // dictionary will actually store instances of assocTemplate" (cldict0r), "only the object
    // handles to the associations" (opfwcl): a key of three characters and data of COBOLComp5.
    let make = "INVOKE cobolpicx \"newClass\" USING N RETURNING T\nSET S TO COBOLComp5\nINVOKE Association \"newClass\" USING T S RETURNING C\n\
                INVOKE Dictionary \"ofAssociations\" USING C N RETURNING D\nMOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\n\
                INVOKE D \"add\" USING A\n";
    // "If the dictionary already contains this association then it is not added" (cldict01); the
    // data which "setData" of the association stores (classn0q) is what "at" gives back
    // (cldict05); "Store lnkData at aKey" in it, or "If this dictionary does not contain aKey
    // then it creates a new entry" (cldict07); "Returns the association at aKey" (cldict02);
    // "includesAssociation" (cldict0p), "removeAssociation" (cldict0y), "includesKey"
    // (cldict0j), "removeKey" (cldict0z), "size" and "isEmpty" (clbagg0d, clcoll0s).
    let used = format!(
        "{make}INVOKE D \"add\" USING A\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
         MOVE 7 TO V\nINVOKE A \"setData\" USING V\nMOVE 0 TO V\nINVOKE D \"at\" USING K RETURNING V\nDISPLAY V\n\
         MOVE 9 TO V\nINVOKE D \"atPut\" USING K V\nMOVE 0 TO V\nINVOKE A \"getData\" RETURNING V\nDISPLAY V\n\
         MOVE \"xyz\" TO K\nMOVE 5 TO V\nINVOKE D \"atPut\" USING K V\nINVOKE D \"associationAt\" USING K RETURNING B\n\
         MOVE SPACES TO K\nINVOKE B \"getkey\" RETURNING K\nDISPLAY K\n\
         INVOKE D \"includesAssociation\" USING A RETURNING R\nDISPLAY R\nINVOKE D \"removeAssociation\" USING A\n\
         INVOKE D \"includesAssociation\" USING A RETURNING R\nDISPLAY R\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
         MOVE \"abc\" TO K\nINVOKE D \"includesKey\" USING K RETURNING R\nDISPLAY R\n\
         MOVE \"xyz\" TO K\nINVOKE D \"removeKey\" USING K\nINVOKE D \"isEmpty\" RETURNING R\nDISPLAY R"
    );
    assert_eq!(run(&used), "+0000000001\n+0000000007\n+0000000009\nxyz\n001\n000\n+0000000001\n000\n001\n");
    // An IdentityDictionary "ofAssociations" of Association, whose keys and data are objects,
    // finds "the same object reference as myKey" (clidic00).
    let identity = "INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE CharacterArray \"withLengthValue\" USING N X RETURNING T\n\
                    INVOKE IdentityDictionary \"ofAssociations\" USING Association N RETURNING D\nINVOKE Association \"key\" USING S RETURNING A\n\
                    INVOKE D \"add\" USING A\nINVOKE D \"includesKey\" USING T RETURNING R\nDISPLAY R\nINVOKE D \"includesKey\" USING S RETURNING R\nDISPLAY R\n\
                    INVOKE D \"at\" USING S RETURNING P\nIF P = NULL DISPLAY \"null\" END-IF\nINVOKE D \"atPut\" USING S T\nINVOKE A \"getData\" RETURNING P\n\
                    IF P = T DISPLAY \"data\" END-IF";
    assert_eq!(run(identity), "000\n001\nnull\ndata\n");
    // What the pages do not tell.
    assert_eq!(
        run(&format!("{make}INVOKE Association \"key\" USING D RETURNING B\nINVOKE D \"add\" USING B")),
        unsettled("UOO077", "not supported: \"add\" of a Dictionary \"ofAssociations\" with B, which is not an instance of the Association template of the Dictionary, as the pages do not tell what it does then")
    );
    assert_eq!(
        run(&format!("{make}MOVE \"xyz\" TO K\nINVOKE D \"associationAt\" USING K RETURNING B")),
        "the Dictionary has no key K for \"associationAt\", so it raises an exception, which ends the run as no exception handler is registered"
    );
}

/// A program with the classes of the Dictionary family, then `statements`: T is a clone of cobolpicx
/// of three characters, S the class COBOLComp5, C a clone of Association of them, and D a Dictionary
/// "ofValues" of C with the keys "abc" and "xyz" of 42 and "pqr" of 7.
fn dictionaries(statements: &str) -> String {
    format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Association IS CLASS \"associtn\"\n    Dictionary IS CLASS \"dictinry\"\n    \
         IdentityDictionary IS CLASS \"idictnry\"\n    CharacterArray IS CLASS \"chararry\"\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\"\n    \
         SystemDictionary IS CLASS \"systemd\"\n    SymbolTable IS CLASS \"symbtab\"\n    CobolComp5Association IS CLASS \"compasoc\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n\
         01 E OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
         01 N PIC S9(9) COMP-5 VALUE 3.\n01 I PIC S9(9) COMP-5 VALUE 1.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n\
         01 W PIC 9(9) COMP-5 VALUE 1.\n01 X PIC X(6) VALUE \"banana\".\n01 Y PIC X(32).\n01 Z PIC X(33).\n01 G.\n    03 GK PIC X(3).\n    03 GV PIC S9(9) COMP-5.\n\
         PROCEDURE DIVISION.\n    INVOKE cobolpicx \"newClass\" USING N RETURNING T\n    SET S TO COBOLComp5\n    INVOKE Association \"newClass\" USING T S RETURNING C\n    \
         INVOKE Dictionary \"ofValues\" USING C N RETURNING D\n    MOVE \"abc\" TO K\n    MOVE 42 TO V\n    INVOKE D \"atPut\" USING K V\n    \
         MOVE \"xyz\" TO K\n    INVOKE D \"atPut\" USING K V\n    MOVE \"pqr\" TO K\n    MOVE 7 TO V\n    INVOKE D \"atPut\" USING K V\n{statements}\n    STOP RUN.\n"
    )
}

#[test]
fn micro_focus_dictionary_family() {
    let run = |statements: &str| outcome_in(&[&dictionaries(statements)], Dialect::MicroFocus);
    // "Return the number of times lnkData occurs within this dictionary" (cldict0q), "Returns true
    // (1) if this Dictionary contains anElement" (cldict0i); "Return the key at the first
    // occurrence of lnkData" (cldict0k); "If this dictionary does not contain aKey then NULL is
    // returned" (cldict06), low-values of intrinsic data (dictinry.cbl of Personal COBOL 1.1);
    // "Return a ValueSet of the keys" (cldict0l); "Returns a shallow copy" (cldict0a, cldict08),
    // "deepCopy" of key, data pairs a shallow copy (cldict0d); "copyEmptyWithSize" (cldict0b);
    // "grow" (cldict14).
    let values = "INVOKE D \"occurrencesOf\" USING V RETURNING L\nDISPLAY L\nMOVE 42 TO V\nINVOKE D \"occurrencesOf\" USING V RETURNING L\nDISPLAY L\n\
                  INVOKE D \"includes\" USING V RETURNING R\nDISPLAY R\nMOVE 7 TO V\nMOVE SPACES TO K\nINVOKE D \"keyAtData\" USING V RETURNING K\nDISPLAY K\n\
                  MOVE \"nop\" TO K\nINVOKE D \"atOrNil\" USING K RETURNING V\nDISPLAY V\n\
                  INVOKE D \"keys\" RETURNING E\nINVOKE E \"size\" RETURNING L\nDISPLAY L\nMOVE \"xyz\" TO K\nINVOKE E \"includes\" USING K RETURNING R\nDISPLAY R\n\
                  INVOKE D \"copy\" RETURNING E\nINVOKE E \"removeKey\" USING K\nINVOKE E \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
                  INVOKE D \"basicCopy\" RETURNING E\nINVOKE E \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"deepCopy\" RETURNING E\nINVOKE E \"at\" USING K RETURNING V\nDISPLAY V\n\
                  INVOKE D \"copyEmptyWithSize\" USING N RETURNING E\nINVOKE E \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE E \"atPut\" USING K V\nINVOKE E \"size\" RETURNING L\nDISPLAY L\n\
                  INVOKE D \"grow\"\nINVOKE D \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(run(values), "+0000000001\n+0000000002\n001\npqr\n+0000000000\n+0000000003\n001\n+0000000002\n+0000000003\n+0000000003\n+0000000042\n001\n+0000000001\n+0000000003\n");
    // "ofValuesAuto" "creates the association template for you" (cldict0v); an IdentityDictionary
    // compares keys which are intrinsic data by their bytes (idictnry.cbl), and its data by
    // "equal" (dictinry.cbl), as idictnry.cbl does not change "includes"; "keyAtDataByIdentity" of
    // an object finds the key of the same object reference (cldict0o).
    let auto = "INVOKE IdentityDictionary \"ofValuesAuto\" USING T S N RETURNING E\nMOVE \"abc\" TO K\nMOVE 1 TO V\nINVOKE E \"atPut\" USING K V\nMOVE 2 TO V\n\
                INVOKE E \"atPut\" USING K V\nINVOKE E \"size\" RETURNING L\nDISPLAY L\nINVOKE E \"at\" USING K RETURNING V\nDISPLAY V\n\
                INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING A\nINVOKE CharacterArray \"withLengthValue\" USING N X RETURNING B\n\
                INVOKE IdentityDictionary \"ofValues\" USING Association N RETURNING E\nINVOKE E \"atPut\" USING A A\nINVOKE E \"includes\" USING B RETURNING R\nDISPLAY R\n\
                INVOKE E \"includesKey\" USING B RETURNING R\nDISPLAY R\nINVOKE E \"keyAtDataByIdentity\" USING A RETURNING P\nIF P = A DISPLAY \"same\" END-IF";
    assert_eq!(run(auto), "+0000000001\n+0000000002\n001\n000\nsame\n");
    // "ofAssociations": another association with the key of one which it holds is not added, is
    // included and removes that one, as dictinry.cbl looks for an association by "equal", which
    // compares the keys (intrnsic.cbl, associtn.cbl) (cldict01, cldict0p, cldict0y);
    // "associations" and "data" of one entry (cldict03, cldict0c); "deepCopy" copies of the
    // associations (cldict0d, collectn.cbl); "removeAllAssociations" (cldict10);
    // "ofAssociationsAuto" (cldict0s); "deepFinalizeWithDepth" (cldict0g).
    let associations = "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING D\nMOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\n\
                        INVOKE D \"add\" USING A\nMOVE 5 TO V\nINVOKE C \"keyData\" USING K V RETURNING B\nINVOKE D \"add\" USING B\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
                        INVOKE D \"at\" USING K RETURNING V\nDISPLAY V\nINVOKE D \"includesAssociation\" USING B RETURNING R\nDISPLAY R\n\
                        INVOKE D \"includes\" USING V RETURNING R\nDISPLAY R\nINVOKE D \"associations\" RETURNING O\nINVOKE O \"at\" USING I RETURNING P\nIF P = A DISPLAY \"held\" END-IF\n\
                        INVOKE D \"data\" RETURNING O\nINVOKE O \"at\" USING I RETURNING V\nDISPLAY V\n\
                        INVOKE D \"deepCopy\" RETURNING E\nINVOKE E \"associationAt\" USING K RETURNING P\nIF P NOT = A DISPLAY \"copied\" END-IF\n\
                        INVOKE D \"copy\" RETURNING E\nINVOKE E \"associationAt\" USING K RETURNING P\nIF P = A DISPLAY \"shared\" END-IF\n\
                        INVOKE Dictionary \"ofAssociationsAuto\" USING T S N RETURNING E\nINVOKE E \"add\" USING B\nINVOKE D \"removeAllAssociations\" USING E\n\
                        INVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE E \"add\" USING A\nINVOKE E \"removeAssociation\" USING B\nINVOKE E \"size\" RETURNING L\nDISPLAY L\n\
                        INVOKE E \"add\" USING A\nINVOKE E \"deepFinalizeWithDepth\" USING W RETURNING P\nIF P = NULL DISPLAY \"gone\" END-IF";
    assert_eq!(run(associations), "+0000000001\n+0000000042\n001\n001\nheld\n+0000000042\ncopied\nshared\n001\n+0000000000\ngone\n");
    // "finalize": "Destroy this dictionary. If this dictionary was created via ofAssocaitions then
    // all the associations are destroyed first" (cldict0h); of one "ofValues" the data stay, "but
    // not the objects stored within the collection" (clcoll0n).
    let finalized = "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nMOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\n\
                     INVOKE E \"add\" USING A\nINVOKE Dictionary \"ofValues\" USING Association N RETURNING O\nINVOKE O \"atPut\" USING D D\n\
                     INVOKE O \"finalize\" RETURNING O\nINVOKE D \"size\" RETURNING L\nDISPLAY L\nINVOKE E \"finalize\" RETURNING E\nIF E = NULL DISPLAY \"null\" END-IF\n\
                     INVOKE A \"getData\" RETURNING V";
    assert_eq!(run(finalized), "+0000000003\nnull\na method is invoked on A, which refers to an object which \"finalize\" destroyed");
    // The SystemDictionary "Enables you to store objects associated with 32 character keys"
    // (clsyst00): "at", "atPut", "atz", "atzPut", "removeKey" and "removeKeyz" (clsyst01, clsyst02,
    // clsyst03, clsyst04, clsyst07, clsyst08), of which systemd.cbl fills a null-terminated key
    // with spaces. A SymbolTable: "new" (clsymb04), "atPut" and "atOrNil" (clsymb02, clsymb01).
    let names = "MOVE \"alpha\" TO Y\nINVOKE SystemDictionary \"atPut\" USING Y D\nINVOKE SystemDictionary \"at\" USING Y RETURNING P\nIF P = D DISPLAY \"at\" END-IF\n\
                 MOVE \"alpha\" TO Z\nMOVE X\"00\" TO Z(6:1)\nINVOKE SystemDictionary \"atz\" USING Z RETURNING P\nIF P = D DISPLAY \"atz\" END-IF\n\
                 MOVE \"beta\" TO Z\nMOVE X\"00\" TO Z(5:1)\nINVOKE SystemDictionary \"atzPut\" USING Z C\nMOVE \"beta\" TO Y\nINVOKE SystemDictionary \"at\" USING Y RETURNING P\n\
                 IF P = C DISPLAY \"atzPut\" END-IF\nINVOKE SystemDictionary \"removeKey\" USING Y\nINVOKE SystemDictionary \"removeKey\" USING Y\n\
                 INVOKE SystemDictionary \"at\" USING Y RETURNING P\nIF P = NULL DISPLAY \"removeKey\" END-IF\nMOVE \"alpha\" TO Z\nMOVE X\"00\" TO Z(6:1)\n\
                 INVOKE SystemDictionary \"removeKeyz\" USING Z\nINVOKE SystemDictionary \"atz\" USING Z RETURNING P\nIF P = NULL DISPLAY \"removeKeyz\" END-IF\n\
                 INVOKE SymbolTable \"new\" RETURNING E\nMOVE LOW-VALUES TO Y\nMOVE \"abc\" TO Y(1:3)\nINVOKE E \"atPut\" USING Y D\nMOVE \"abcdef\" TO Y\nMOVE X\"00\" TO Y(4:1)\n\
                 INVOKE E \"atOrNil\" USING Y RETURNING P\nIF P = D DISPLAY \"symbol\" END-IF\nMOVE X\"00\" TO Y(3:1)\nINVOKE E \"atOrNil\" USING Y RETURNING P\n\
                 IF P = NULL DISPLAY \"none\" END-IF\nINVOKE E \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(run(names), "at\natz\natzPut\nremoveKey\nremoveKeyz\nsymbol\nnone\n+0000000001\n");
    // CobolComp5Association "maps pic x(4) comp-5 items to object references" (clcmpa00).
    let comp5 = "MOVE 9 TO V\nINVOKE CobolComp5Association \"key\" USING V RETURNING A\nMOVE 0 TO V\nINVOKE A \"getkey\" RETURNING V\nDISPLAY V\n\
                 INVOKE A \"getData\" RETURNING P\nIF P = NULL DISPLAY \"null\" END-IF\nINVOKE Dictionary \"ofAssociations\" USING CobolComp5Association N RETURNING E\n\
                 INVOKE E \"add\" USING A\nMOVE 9 TO V\nINVOKE E \"associationAt\" USING V RETURNING P\nIF P = A DISPLAY \"found\" END-IF";
    assert_eq!(run(comp5), "+0000000009\nnull\nfound\n");
    // Association: "hash" of the key (classn0j, associtn.cbl, picx.cbl); "equalbyLengthValue",
    // "lessThanbyLengthValue", "GreaterThanbyLengthValue" of the key (classn0a, classn0o,
    // classn0i); "getValue" and "setValue" of the bytes of the key and the data (classn0h,
    // classn0s, intrnsic.cbl); "displayKey" and "displayData" (classn08, classn07);
    // "asCharacterArray" (classn01); "deepFinalizeWithDepth" (classn09).
    let association = "MOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\nINVOKE A \"hash\" RETURNING L\nDISPLAY L\nMOVE 3 TO W\n\
                       INVOKE A \"equalbyLengthValue\" USING W K RETURNING R\nDISPLAY R\nMOVE \"abd\" TO K\nINVOKE A \"lessThanbyLengthValue\" USING W K RETURNING R\nDISPLAY R\n\
                       INVOKE A \"GreaterThanbyLengthValue\" USING W K RETURNING R\nDISPLAY R\nINVOKE A \"getValue\" RETURNING G\nDISPLAY GK \" \" GV\n\
                       MOVE \"xyz\" TO GK\nMOVE 5 TO GV\nINVOKE A \"setValue\" USING G\nINVOKE A \"getkey\" RETURNING K\nINVOKE A \"getData\" RETURNING V\nDISPLAY K \" \" V\n\
                       INVOKE A \"displayKey\"\nDISPLAY \"|\"\nINVOKE Association \"key\" USING D RETURNING B\nINVOKE B \"displayData\"\nDISPLAY \"|\"\n\
                       INVOKE Association \"newClass\" USING S S RETURNING E\nMOVE 12 TO L\nMOVE 5 TO V\nINVOKE E \"keyData\" USING L V RETURNING B\n\
                       INVOKE B \"asCharacterArray\" RETURNING P\nINVOKE P \"display\"\nDISPLAY \"|\"\n\
                       INVOKE Association \"keyData\" USING A D RETURNING B\nMOVE 1 TO W\nINVOKE B \"deepFinalizeWithDepth\" USING W RETURNING P\nIF P = NULL DISPLAY \"gone\" END-IF";
    assert_eq!(run(association), "+0000223394\n001\n001\n000\nabc +0000000042\nxyz +0000000005\nxyz|\nnil|\n(12->5)|\ngone\n");
    // What the pages and the source leave open, refused, and what raises an exception.
    let refusals = [
        ("MOVE 42 TO V\nINVOKE D \"keyAtData\" USING V RETURNING K", "not supported: \"keyAtData\" of a Dictionary which holds V more than once, as which is the first occurrence depends on the order of its entries, which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00), and their keys are never the same"),
        ("MOVE 9 TO V\nINVOKE D \"keyAtData\" USING V RETURNING K", "the Dictionary does not contain V for \"keyAtData\", so it raises an exception, which ends the run as no exception handler is registered"),
        ("INVOKE D \"keyAtDataByIdentity\" USING V RETURNING K", unsettled("UOO029", "not supported: \"keyAtDataByIdentity\" of a Dictionary whose data are intrinsic data, which have no object references to compare, as its page does not tell how it compares them")),
        ("INVOKE D \"remove\" USING V", "Dictionary should not implement \"remove\", so it raises an exception, which ends the run as no exception handler is registered"),
        // "ofReferences" (cldict0t) and "withAll" (cldict13) send "shouldNotImplement" (dictinry.cbl).
        ("INVOKE Dictionary \"ofReferences\" USING N RETURNING E", "Dictionary should not implement \"ofReferences\", so it raises an exception, which ends the run as no exception handler is registered"),
        ("INVOKE IdentityDictionary \"withAll\" USING D RETURNING E", "IdentityDictionary should not implement \"withAll\", so it raises an exception, which ends the run as no exception handler is registered"),
        ("INVOKE D \"data\" RETURNING E", "not supported: \"data\" of a Dictionary of more than one entry whose data are not all the same, as the order of the elements of the OrderedCollection would be that of the entries, which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)"),
        ("INVOKE D \"associations\" RETURNING E", "not supported: \"associations\" of a Dictionary of more than one entry, as the order of the elements of the OrderedCollection would be that of the entries, which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)"),
        ("MOVE 0 TO W\nINVOKE D \"deepFinalizeWithDepth\" USING W RETURNING P", "not supported: \"deepFinalizeWithDepth\" of a depth of 0, as the page tells what depths 1 and 2 do (clcoll0m)"),
        ("INVOKE D \"removeAllAssociations\" USING D", "not supported: \"removeAllAssociations\" of a dictionary with itself, as dictinry.cbl goes through the dictionary while it removes its associations, by an order of its entries which no page tells"),
        ("INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nINVOKE E \"removeAllAssociations\" USING D", "the collections of \"removeAllAssociations\" are incompatible, so it raises an exception, which ends the run as no exception handler is registered"),
        ("INVOKE Dictionary \"ofValues\" USING C N RETURNING E\nINVOKE E \"removeAllAssociations\" USING D", "not supported: \"removeAllAssociations\" of a dictionary \"ofValues\" with another one \"ofValues\", as whether they are compatible depends on whether they were made with the same class of Association, which is not kept"),
        ("INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nMOVE \"abc\" TO K\nINVOKE C \"key\" USING K RETURNING A\nINVOKE E \"removeAssociation\" USING A", "the Dictionary does not hold an association of the key of A for \"removeAssociation\", so it raises an exception, which ends the run as no exception handler is registered"),
        // "Should not create instances" (clsyst06).
        ("INVOKE SystemDictionary \"new\" RETURNING E", "the SystemDictionary should not implement \"new\", so it raises an exception, which ends the run as no exception handler is registered"),
        ("MOVE \"MFCLtest\" TO Y\nINVOKE SystemDictionary \"at\" USING Y RETURNING P", "not supported: \"at\" of the SystemDictionary with a key which begins with \"MFCL\", as \"all class library keys are prefixed by the letters \"MFCL\"\" (clsyst00), and the class library keeps none of its own here"),
        ("INVOKE SystemDictionary \"at\" USING K RETURNING P", "the method \"at\" of the SystemDictionary takes a key of 32 characters, but K has 3, so it would read what is after it"),
        ("MOVE ALL \"a\" TO Z\nINVOKE SystemDictionary \"atz\" USING Z RETURNING P", "not supported: \"atz\" of the SystemDictionary with Z, which has no null in its first 33 characters, as a key \"can be a maximum of 32 bytes excluding the null character\" (clsyst03)"),
        ("MOVE X\"00\" TO Z\nINVOKE SystemDictionary \"atz\" USING Z RETURNING P", unsettled("UOO078", "not supported: \"atz\" of the SystemDictionary with Z, whose key is empty, as systemd.cbl of Personal COBOL 1.1 then moves a reference modification of length zero, which is undefined")),
        ("INVOKE SymbolTable \"new\" RETURNING E\nMOVE \"abc\" TO Y\nINVOKE E \"atPut\" USING Y D", unsettled("UOO079", "not supported: \"atPut\" of a SymbolTable with Y, whose key ends with a space, as the pages do not tell whether it is the same key as that without the spaces (clsymb01, clsymb02)")),
        ("INVOKE SymbolTable \"new\" RETURNING E\nINVOKE E \"at\" USING Y RETURNING P", "not supported: the method \"at\" of a SymbolTable, as its pages tell only of \"atPut\" and \"atOrNil\" of its keys, null-terminated strings (clsymb01, clsymb02), and not what its other methods do with them, in Server Express 2.0, 4.0 SP2 and 5.1 alike, of whose file symbtab.cbl Personal COBOL 1.1 has no source"),
        ("INVOKE SymbolTable \"ofValues\" USING C N RETURNING E", "not supported: the method \"ofValues\" of the class SymbolTable, as its pages tell only of \"new\" (clsymb04), and not what keys and data a SymbolTable which \"ofValues\" makes holds, in Server Express 2.0, 4.0 SP2 and 5.1 alike, of whose file symbtab.cbl Personal COBOL 1.1 has no source"),
        ("MOVE \"abc\" TO K\nINVOKE C \"key\" USING K RETURNING A\nMOVE 2 TO W\nINVOKE A \"equalbyLengthValue\" USING W K RETURNING R", "not supported: \"equalbyLengthValue\" of an Association whose key has 3 bytes with the length 2, as associtn.cbl compares the size of the key, and the page tells of aLength"),
        ("INVOKE C \"key\" USING K RETURNING A\nINVOKE A \"asCharacterArray\" RETURNING P", "not supported: \"asCharacterArray\" of an Association of a key of cobolpicx and data of COBOLComp5, as associtn.cbl of Personal COBOL 1.1 describes the data as data of the template of the key, and the \"description\" of cobolpicx no page tells (clpicx0e)"),
        ("INVOKE Association \"key\" USING D RETURNING A\nINVOKE A \"hash\" RETURNING L", "not supported: \"hash\" of an Association whose key is an object, which is the hash of the key: that of Base is \"based on object handles\" (clvalu00), and that of a CharacterArray no page tells"),
        ("INVOKE Association \"key\" USING D RETURNING A\nINVOKE A \"getValue\" RETURNING G", "not supported: \"getValue\" of an Association whose key or data is an object, whose bytes are an object handle, which no page tells"),
        ("INVOKE C \"key\" USING K RETURNING A\nINVOKE A \"deepCopy\" RETURNING P", "not supported: \"deepCopy\" of an Association, whose page tells \"Return the type of data being stored in this association\" (classn06), the text of another method, in Server Express 2.0, 4.0 SP2, 5.0 and 5.1 alike, and of which Personal COBOL 1.1 has no method in associtn.cbl, intrnsic.cbl or base.cbl"),
    ];
    for (statements, expected) in refusals {
        assert_eq!(run(statements), expected, "{statements}");
    }
}

#[test]
fn micro_focus_class_initialization() {
    // "Class initialization code is executed when the class is loaded by the RTS; it is only
    // ever executed once", by the time "it receives its first message" (11.4.2): that of the
    // class it inherits from first.
    let started = mf_method("started", "LINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", "MOVE Started TO L");
    let shared = "01 Started PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n    ADD 1 TO Started\n    DISPLAY \"account\"\n    EXIT PROGRAM.";
    let account = mf_class("Account INHERITS FROM Base", shared, &started, "");
    let all = [("Account", "account"), ("Savings", "savings"), ("Base", "base")];
    let controls: String = all.iter().map(|(c, f)| format!("\n    {c} IS CLASS \"{f}\"")).collect();
    let savings = format!(
        "CLASS-ID. Savings INHERITS FROM Account.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}.\n\
         PROCEDURE DIVISION.\n    DISPLAY \"savings\"\n    EXIT PROGRAM.\n\
         CLASS-OBJECT.\nEND CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS Savings.\n"
    );
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 H PIC 9.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let mf = Dialect::MicroFocus;
    let statements = "DISPLAY \"go\"\nINVOKE Account \"started\" RETURNING H\nDISPLAY H\n\
                      INVOKE Account \"new\" RETURNING A\nINVOKE Account \"started\" RETURNING H\nDISPLAY H";
    assert_eq!(outcome_in(&[&client(statements), &account], mf), "go\naccount\n1\n1\n");
    let statements = "INVOKE Savings \"new\" RETURNING A\nINVOKE Savings \"started\" RETURNING H\nDISPLAY H\nINVOKE Account \"started\" RETURNING H\nDISPLAY H";
    assert_eq!(outcome_in(&[&client(statements), &account, &savings], mf), "account\nsavings\n1\n1\n");
    let extension = format!(
        "CLASS-ID. Extra EXTEND Account.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}\n    Extra IS CLASS \"extra\".\n\
         PROCEDURE DIVISION.\n    EXIT PROGRAM.\nCLASS-OBJECT.\nEND CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS Extra.\n"
    );
    refused(&[&client(""), &extension], mf, unsettled("UOO012", "not supported: the PROCEDURE DIVISION of a class extension, as the manual does not tell when it is executed: a class \"is guaranteed to be loaded and initialized by the time it receives its first message\" (opclap), and an extension gets none"));
}

/// [MF] The PROCEDURE DIVISION of a class sets the data of its class object: "You can use it for initializing class object data"
/// (11.4.2), and that of an intrinsic class sets "data item STORAGEREQUIREMENTS", which Intrinsic declares (18.3.1). SELF is
/// the class object. A class has "its own unique copy of the data declared in its superclasses" (11.4.1), which the code of the
/// superclass does not set.
#[test]
fn micro_focus_class_initialization_sets_class_data_11_4_2() {
    let mf = Dialect::MicroFocus;
    let sources = ["oo-initialize-data-mf", "with-data/sized", "with-data/picked"].map(free_fixture);
    let shown = "go\nin it 0003 040 y\nmade 0003\nagain 0003\nbody 0007\npicked 0032\nplain 0009\nsized 0001\n";
    assert_eq!(outcome_in(&sources.each_ref().map(|s| s.as_str()), mf), shown);

    let client = "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\nDATA DIVISION.\n\
                  WORKING-STORAGE SECTION.\n01 N PIC 9.\nPROCEDURE DIVISION.\n    INVOKE Account \"get\" RETURNING N\n    DISPLAY N\n    STOP RUN.\n";
    let class = |own: &str, statements: &str, got: &str| {
        let shared = format!("01 Item PIC 9 VALUE 1.\n{own}PROCEDURE DIVISION.\n    {statements}\n    EXIT PROGRAM.");
        let class_object = format!("OBJECT-STORAGE SECTION.\n01 Item PIC 9 VALUE 2.\n{}", mf_method("get", "LINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", &format!("MOVE {got} TO L")));
        mf_class("Account INHERITS FROM Base", &shared, &class_object, "OBJECT-STORAGE SECTION.\n01 Balance PIC 9 VALUE 3.")
    };
    // An item of the class goes before one of the class object with the same name, as the statements are of the class (2.2.3 of
    // lrclan, HRLHLHCLANU007), also where they use the class object otherwise; a class method takes that of the class object.
    let both = |statements: &str, got: &str| class("", statements, got).replace("01 Item PIC 9 VALUE 2.", "01 Item PIC 9 VALUE 2.\n01 Made PIC 9 VALUE 0.");
    assert_eq!(outcome_in(&[client, &class("", "ADD 5 TO Item", "Item")], mf), "2\n");
    assert_eq!(outcome_in(&[client, &both("ADD 5 TO Item", "Item")], mf), "2\n");
    assert_eq!(outcome_in(&[client, &both("ADD 5 TO Item MOVE Item TO Made", "Made")], mf), "6\n");
    let local = "LOCAL-STORAGE SECTION.\n01 Own PIC 9 VALUE 4.\n";
    let made = |statements: &str, got: &str| class(local, statements, got).replace("01 Item PIC 9 VALUE 2.", "01 Item PIC 9 VALUE 2.\n01 Made PIC 9 VALUE 0.");
    assert_eq!(outcome_in(&[client, &made("MOVE Own TO Made", "Made")], mf), "4\n");
    // The data of an object is only for its methods.
    refused(&[client, &class("", "MOVE Balance TO Item", "Item")], mf, "BALANCE is not defined");
    refused(&[client, &class("", "EXIT METHOD", "Item")], mf, "not supported: EXIT METHOD");
}

/// [MF] The Local-Storage Section of a class. Format 1 of the class body, with CLASS-OBJECT: "Data items declared in the Data
/// Division may be referenced from instance methods and class methods", and "remain in their last used state between method
/// invocations". Format 2, without it: they "may be referenced only from the statements in the Procedure Division of this class,
/// not from any methods" (17.4 of lrooxt, HRLHLHOOXT04).
#[test]
fn micro_focus_local_storage_of_a_class_by_format_17_4_hrlhlhooxt04() {
    let mf = Dialect::MicroFocus;
    let client = "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\nDATA DIVISION.\n\
                  WORKING-STORAGE SECTION.\n01 N PIC 9.\n01 A OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    INVOKE Account \"get\" RETURNING N\n    DISPLAY N\n\
                  \x20   INVOKE Account \"new\" RETURNING A\n    INVOKE A \"own\" RETURNING N\n    DISPLAY N\n    INVOKE Account \"get\" RETURNING N\n    DISPLAY N\n    STOP RUN.\n";
    let gives = |name: &str, item: &str| mf_method(name, "LINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", &format!("ADD 1 TO {item}\nMOVE {item} TO L"));
    let head = "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\nDATA DIVISION.\n\
                WORKING-STORAGE SECTION.\n01 V PIC 9 VALUE 0.\n";
    let own = "LOCAL-STORAGE SECTION.\n01 Own PIC 9 VALUE 4.\n";
    let made = "OBJECT-STORAGE SECTION.\n01 Made PIC 9 VALUE 0.\n";
    let class = |format: usize, statements: &str, by_class: &str, by_object: &str| {
        let division = format!("PROCEDURE DIVISION.\n    {statements}\n    EXIT PROGRAM.\n");
        let (get, object) = (gives("get", by_class), format!("OBJECT.\n{}END OBJECT.\nEND CLASS Account.\n", gives("own", by_object)));
        match format {
            1 => format!("{head}{own}{division}CLASS-OBJECT.\n{made}{get}END CLASS-OBJECT.\n{object}"),
            _ => format!("{head}{own}{made}{division}{get}{object}"),
        }
    };
    // Also where the statements use the class object, and so are a unit of it.
    for statements in ["ADD 1 TO Own", "ADD 1 TO Own MOVE 9 TO Made"] {
        assert_eq!(outcome_in(&[client, &class(1, statements, "Own", "Own")], mf), "6\n7\n8\n", "{statements}");
        refused(&[client, &class(2, statements, "Own", "V")], mf, "OWN is not defined");
        refused(&[client, &class(2, statements, "V", "Own")], mf, "OWN is not defined");
    }
    assert_eq!(outcome_in(&[client, &class(2, "ADD 1 TO Own MOVE Own TO Made MOVE Own TO V", "Made", "V")], mf), "6\n6\n7\n");
}

#[test]
fn micro_focus_with_data() {
    // "WITH DATA, enables a class to access its superclass' data directly", whose definitions the
    // Checker puts "at the start of the Object-Storage Sections for class and instance data"
    // (11.3.2.1), so "the data item that gets updated is instanceItemA held in instance object
    // B1's storage" (11.3.2.2).
    let all = [("Account", "account"), ("Savings", "savings"), ("Extra", "extra"), ("Base", "base")];
    let account_with = |head: &str| {
        let object = [
            "OBJECT-STORAGE SECTION.\n01 Item PIC X(5) VALUE \"start\".\n".to_string(),
            mf_method("setItem", "LINKAGE SECTION.\n01 L PIC X(5).", " USING L", "MOVE L TO Item"),
            mf_method("item", "LINKAGE SECTION.\n01 L PIC X(5).", " RETURNING L", "MOVE Item TO L"),
        ];
        mf_class_of(head, "Account", &all, "OBJECT-STORAGE SECTION.\n01 Made PIC 9 VALUE 3.\n", &object.concat())
    };
    let account = account_with("Account DATA IS PROTECTED INHERITS FROM Base");
    let object = [
        "OBJECT-STORAGE SECTION.\n01 Own PIC 9 VALUE 7.\n".to_string(),
        mf_method("show", "", "", "DISPLAY Item Own"),
        mf_method("touch", "", "", "MOVE \"abcde\" TO Item"),
    ];
    let made = mf_method("made", "LINKAGE SECTION.\n01 L PIC 9.", " RETURNING L", "MOVE Made TO L");
    let savings = mf_class_of("Savings INHERITS FROM Account WITH DATA", "Savings", &all, &made, &object.concat());
    let extra = mf_class_of("Extra EXTEND Account WITH DATA", "Extra", &all, "", &mf_method("peek", "", "", "DISPLAY \"peek \" Item"));
    let controls: String = all.iter().map(|(c, f)| format!("\n    {c} IS CLASS \"{f}\"")).collect();
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 H PIC 9.\n01 X PIC X(5) VALUE \"hello\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let mf = Dialect::MicroFocus;
    let statements = "CALL \"extra\"\nINVOKE Savings \"new\" RETURNING A\nINVOKE A \"show\"\nINVOKE A \"setItem\" USING X\nINVOKE A \"show\"\n\
                      INVOKE A \"touch\"\nINVOKE A \"item\" RETURNING X\nDISPLAY X\nINVOKE A \"peek\"\n\
                      INVOKE Savings \"made\" RETURNING H\nDISPLAY H";
    assert_eq!(outcome_in(&[&client(statements), &account, &savings, &extra], mf), "start7\nhello7\nabcde\npeek abcde\n3\n");
    // "DATA IS PRIVATE cannot be specified explicitly or implicitly" (HRLHLHOOXT02); the class
    // it inherits from is compiled first (15.2.1).
    let private = account_with("Account INHERITS FROM Base");
    refused(&[&client(""), &private, &savings], mf, "SAVINGS inherits WITH DATA from ACCOUNT, whose data is private");
    refused(&[&client(""), &savings, &account], mf, "not supported: WITH DATA of SAVINGS with ACCOUNT, whose source does not come before it");
    let crowded = mf_class_of("Extra EXTEND Account WITH DATA", "Extra", &all, "", "OBJECT-STORAGE SECTION.\n01 Mine PIC 9.\n");
    refused(&[&client(""), &account, &crowded], mf, "the class extension EXTRA has data in the Object-Storage Section of its OBJECT paragraph");
}

/// The names of the classes are user-defined words, with digits, hyphens, underscores and either case (HRLHLHOOXT02): the class
/// gets the data of the one which the whole name tells, not of one whose name begins the same.
#[test]
fn micro_focus_with_data_and_the_names_of_the_classes() {
    let mf = Dialect::MicroFocus;
    let names = [("DFL512", "DFL512", "DFL504"), ("A1B2", "A1B2", "A1C2"), ("Acc-1", "Acc-1", "Acc-2"), ("Acc_1", "Acc_1", "Acc_2"), ("acc-1b", "ACC-1B", "Acc-2b"), ("9Acc", "9Acc", "9Bcc"), ("Data-1", "Data-1", "With-1"), ("Extend-1", "Extend-1", "Inherits-1")];
    for (parent, written, child) in names {
        let data = |value: u8| format!("OBJECT-STORAGE SECTION.\n01 N PIC 9 VALUE {value}.\n");
        let longer = format!("{parent}0");
        let all = [("Base", "base"), (&longer[..], "longer"), (parent, "parent")];
        let of_parent = mf_class_of(&format!("{parent} DATA IS PROTECTED INHERITS FROM Base"), parent, &all, "", &data(7));
        let of_longer = mf_class_of(&format!("{longer} DATA IS PROTECTED INHERITS FROM Base"), &longer, &all, "", &data(1));
        let all = [(child, "child"), (&longer[..], "longer"), (written, "parent")];
        let of_child = mf_class_of(&format!("{child} INHERITS FROM {written} WITH DATA"), child, &all, "", &mf_method("show", "", "", "DISPLAY N"));
        let client = format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {child} IS CLASS \"child\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
             INVOKE {child} \"new\" RETURNING A\nINVOKE A \"show\"\n    STOP RUN.\n"
        );
        assert_eq!(outcome_in(&[&client, &of_longer, &of_parent, &of_child], mf), "7\n", "{parent} {child}");
        refused(&[&client, &of_child, &of_parent], mf, &format!("not supported: WITH DATA of {} with {}, whose source does not come before it", child.to_uppercase(), parent.to_uppercase()));
    }
}

/// The example of docs/using/with-data.md, the same in the three languages: the data is that of ACC2, not of ACC1, which
/// CLASS-CONTROL has before it (HRLHLHOOXT02).
#[test]
fn example_of_the_user_guide_on_with_data_hrlhlhooxt02() {
    let examples = |page: &str| -> Vec<String> {
        let page = page.replace("\r\n", "\n");
        page.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect()
    };
    let english = examples(include_str!("../../../docs/using/with-data.md"));
    assert_eq!(english, examples(include_str!("../../../docs/zh/using/with-data.md")));
    assert_eq!(english, examples(include_str!("../../../docs/ja/using/with-data.md")));
    let [first, second, child] = english.as_slice() else { panic!("{english:?}") };
    let client = "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    SAV3 IS CLASS \"sav\".\n\
                  DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
                  INVOKE SAV3 \"new\" RETURNING A\nINVOKE A \"show\"\n    STOP RUN.\n";
    assert_eq!(outcome_in(&[client, first, second, child], Dialect::MicroFocus), "2\n");
}

#[test]
fn micro_focus_constants_of_the_class_object() {
    // "A constant-name may be used wherever a literal appears in a format .. or in a PICTURE
    // character-string", "only .. after it has been described" (Constant-names, GUID-286A88B5 of
    // Visual COBOL 11.0); "your COBOL system replaces each reference to a constant-name by its
    // value" (8.1.1, Format 4, of lrpdf4 of Object COBOL 4.1), so it is no data, which "may only be
    // accessed in class methods" (17.9.1 of lrooxt of Object COBOL 4.1). One of the
    // Object-Storage Section of the class object is used after it
    // by the class methods, the instance data and the instance methods: so the class library of
    // Personal COBOL 1.1 (1996) has maxNumberBytes and objectReferenceSize in base.cbl, used in
    // the instance methods of base.cbl and in the classes which inherit from it WITH DATA
    // (chararry.cbl, associtn.cbl), whose Checker puts the definitions of the class object data
    // "at the start of the Object-Storage Sections for class and instance data" (opmfdi of
    // Server Express 4.0 SP2). The class body here is written as in base.cbl, whose maxNumberBytes
    // is H"0FFFFFFF", a hexadecimal numeric literal (HRLHLHCLANU014F002), and bag.cbl has VALUE
    // objectReferenceSize.
    let all = [("Account", "account"), ("Savings", "savings"), ("Plain", "plain"), ("Base", "base")];
    let controls: String = all.iter().map(|(c, f)| format!("\n    {c} IS CLASS \"{f}\"")).collect();
    let account = format!(
        "CLASS-ID. Account DATA IS PROTECTED INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}.\n\
         OBJECT-STORAGE SECTION.\n78 Width VALUE 5.\n78 Most VALUE H\"0FFFFFFF\".\n{}OBJECT.\nOBJECT-STORAGE SECTION.\n01 Item PIC X(Width) VALUE \"hello\".\n{}END OBJECT.\nEND CLASS Account.\n",
        mf_method("word", "LOCAL-STORAGE SECTION.\n01 W PIC X(Width) VALUE \"abcde\".\n01 S PIC 9 VALUE Width.", "", "DISPLAY W S"),
        mf_method("show", "LOCAL-STORAGE SECTION.\n01 Here PIC X(Width) VALUE ALL \"*\".", "", "DISPLAY Item Here"),
    );
    let class_object = mf_method("count", "LOCAL-STORAGE SECTION.\n01 T PIC 9(Width) VALUE 42.", "", "DISPLAY T");
    let object = format!(
        "OBJECT-STORAGE SECTION.\n01 Own PIC X(Width) VALUE \"own12\".\n{}",
        mf_method("show2", "LINKAGE SECTION.\n01 N PIC 9.\n01 L.\n  03 C PIC X OCCURS 1 TO Most DEPENDING ON N.", " USING N L", "DISPLAY Own \" \" L")
    );
    let savings = mf_class_of("Savings INHERITS FROM Account WITH DATA", "Savings", &all, &class_object, &object);
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.{controls}.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 N PIC 9 VALUE 3.\n01 X PIC X(9) VALUE \"xyzuvw\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let mf = Dialect::MicroFocus;
    let statements = "INVOKE Account \"word\"\nINVOKE Savings \"count\"\nINVOKE Savings \"new\" RETURNING A\nINVOKE A \"show\"\nINVOKE A \"show2\" USING N X";
    assert_eq!(outcome_in(&[&client(statements), &account, &savings], mf), "abcde5\n00042\nhello*****\nown12 xyz\n");
    // Without WITH DATA the subclass has not got them.
    let plain = mf_class_of("Plain INHERITS FROM Account", "Plain", &all, "", &mf_method("show3", "", "", "DISPLAY Width"));
    refused(&[&client(""), &account, &plain], mf, "WIDTH is not defined");
}

/// [MF] WITH DATA from Base of the class library, whose source is not in the run, which has Base of
/// its own: the Checker inserts the class and instance data of the class it inherits from (11.3.2.1
/// of "OO Programming with Object COBOL" of Server Express 2.0), and those of Base are only
/// `78 maxnumberbytes value h"0FFFFFFF"` and `78 objectReferenceSize value 4` in the Object-Storage
/// Section of the class body of base.cbl of Personal COBOL for Windows 1.1 (its OBJECT paragraph has
/// none). A class which inherits WITH DATA from such a class has them too, as dependnt.cbl,
/// callback.cbl and exptnmgr.cbl of the class library do.
#[test]
fn micro_focus_with_data_of_base_pcw() {
    let all = [("Account", "account"), ("Savings", "savings"), ("Base", "base")];
    let sizes = || mf_method("sizes", "LINKAGE SECTION.\n01 L PIC 9(9).", " RETURNING L", "COMPUTE L = objectReferenceSize + LENGTH OF W\nDISPLAY L\nMOVE maxNumberBytes TO L");
    let object = format!("OBJECT-STORAGE SECTION.\n01 W PIC X(objectReferenceSize).\n{}", sizes());
    let account = mf_class_of("Account DATA IS PROTECTED INHERITS FROM Base WITH DATA", "Account", &all, "", &object);
    let most = mf_method("most", "LINKAGE SECTION.\n01 L PIC 9(9).", " RETURNING L", "COMPUTE L = maxNumberBytes - objectReferenceSize");
    let savings = mf_class_of("Savings DATA IS PROTECTED INHERITS FROM Account WITH DATA", "Savings", &all, "", &most);
    let client = |class: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {class} IS CLASS \"{}\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 M PIC 9(9).\n\
             PROCEDURE DIVISION.\nINVOKE {class} \"new\" RETURNING A\nINVOKE A \"sizes\" RETURNING M\nDISPLAY M\n{}\n    STOP RUN.\n",
            class.to_lowercase(),
            if class == "Savings" { "INVOKE A \"most\" RETURNING M\nDISPLAY M" } else { "" }
        )
    };
    let mf = Dialect::MicroFocus;
    assert_eq!(outcome_in(&[&client("Account"), &account], mf), "000000008\n268435455\n");
    assert_eq!(outcome_in(&[&client("Savings"), &account, &savings], mf), "000000008\n268435455\n268435451\n");
    // Without WITH DATA there are none.
    let plain = mf_class_of("Account INHERITS FROM Base", "Account", &all, "", &sizes());
    refused(&[&client("Account"), &plain], mf, "OBJECTREFERENCESIZE is not defined");
}

/// [MF] "asOrderedCollection" of an IdentitySet, which "stores non-ordered elements" (cliset00,
/// clvalu00), is refused for the order which no page tells, but with one element or none there is
/// no order to choose: so dependnt.cbl of Personal COBOL for Windows 1.1 asks it of its dependents
/// in "changed" (clcoll12). Its "size" goes into a PIC X(4) COMP-5 there, which has the same
/// bytes as the PIC S9(9) COMP-5 of the method for a number not below zero, as the item after
/// RETURNING is where the method puts it (HRLHLHOOXT07).
#[test]
fn micro_focus_unordered_with_one_element_pcw() {
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    IdentitySet IS CLASS \"iset\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n\
             01 K PIC X(4) COMP-5 VALUE 5.\n01 D PIC 9.\nPROCEDURE DIVISION.\n\
             INVOKE IdentitySet \"ofReferences\" USING K RETURNING S\nINVOKE IdentitySet \"ofReferences\" USING K RETURNING A\n{statements}\n    STOP RUN.\n"
        )
    };
    let mf = Dialect::MicroFocus;
    let one = "INVOKE S \"asOrderedCollection\" RETURNING C\nINVOKE C \"size\" RETURNING K\nMOVE K TO D\nDISPLAY D\n\
               INVOKE S \"add\" USING A\nINVOKE S \"asOrderedCollection\" RETURNING C\nINVOKE C \"size\" RETURNING K\nMOVE K TO D\nDISPLAY D\n\
               INVOKE C \"at\" USING K RETURNING B\nIF B = A DISPLAY \"same\" END-IF\n\
               INVOKE S \"add\" USING S\nINVOKE S \"asOrderedCollection\" RETURNING C";
    assert_eq!(
        outcome_in(&[&client(one)], mf),
        "0\n1\nsame\nnot supported: \"asOrderedCollection\" of an IdentitySet, which \"stores non-ordered elements\" (clbagg00, clvalu00), as no page tells in which order it gives them"
    );
}

/// [MF] The same of a Bag, a ValueSet and an IdentitySet (clbagg00, clvalu00, cliset00), with
/// "asArray" (clcoll03) too, and below zero into the item without a sign, refused: there its bytes
/// would be another number, which no page tells (oo-unordered-one-mf, which native code and Java
/// run too).
#[test]
fn micro_focus_unordered_with_one_element_or_none_pcw() {
    let shown = "bag none 0000\nvalueset none 0000\nbag one 0001\nbag same\nvalueset one 0001\nvalueset same\nidentityset one 0001\n";
    let refused = "not supported: the method \"compareTo\" gives back -1 in PIC S9(9) COMP-5, which K, a binary item without a sign, would hold as another number";
    assert_eq!(outcome_in(&[&free_fixture("oo-unordered-one-mf")], Dialect::MicroFocus), format!("{shown}{refused}"));
}

/// [MF] Dependent of the class library is executed from its pages (cldepn00), unless its source is
/// in the run, as dependnt.cbl of Personal COBOL for Windows 1.1: then a class which inherits from it
/// gets the methods of that source, as from any class of the run ("Dependent is class
/// \"dependnt\"").
#[test]
fn micro_focus_dependent_of_the_run_pcw() {
    let all = [("Model", "model"), ("Dependent", "dependnt"), ("Base", "base")];
    let dependent = mf_class_of("Dependent DATA IS PROTECTED INHERITS FROM Base", "Dependent", &all, "", &mf_method("changed", "LINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "DISPLAY \"its own\""));
    let model = mf_class_of("Model INHERITS FROM Dependent", "Model", &all, "", "");
    let client = "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Model IS CLASS \"model\".\n\
                  DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 M OBJECT REFERENCE.\n\
                  PROCEDURE DIVISION.\nINVOKE Model \"new\" RETURNING M\nINVOKE M \"changed\" USING M\nDISPLAY \"end\"\n    STOP RUN.\n";
    let mf = Dialect::MicroFocus;
    assert_eq!(outcome_in(&[client, &dependent, &model], mf), "its own\nend\n");
    // Without it, that of the class library, which tells the dependents, of which there are none.
    assert_eq!(outcome_in(&[client, &model], mf), "end\n");
}

#[test]
fn micro_focus_callbacks() {
    // A Callback stores the receiver, the message and the addresses of the parameters of "new",
    // which come before those of "invoke" (clcalb05, clcalb06); an entryCallback calls an
    // entry-point (clentr08, clentr09).
    let all = [("Greeter", "greeter"), ("Base", "base")];
    let object = [
        mf_method(
            "pair",
            "LINKAGE SECTION.\n01 P OBJECT REFERENCE.\n01 Q OBJECT REFERENCE.\n01 R OBJECT REFERENCE.",
            " USING P Q RETURNING R",
            "IF P = Q DISPLAY \"same\" ELSE DISPLAY \"other\" END-IF\nSET R TO Q",
        ),
        mf_method("check", "LOCAL-STORAGE SECTION.\n01 F PIC 99 COMP-5.\nLINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "INVOKE L \"active\" RETURNING F\nDISPLAY F"),
    ];
    let greeter = mf_class_of("Greeter INHERITS FROM Base", "Greeter", &all, "", &object.concat());
    let show = "PROGRAM-ID. show.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 OBJECT REFERENCE.\n01 L2 OBJECT REFERENCE.\n\
                PROCEDURE DIVISION USING L1 L2.\n    IF L1 = L2 DISPLAY \"show same\" ELSE DISPLAY \"show other\" END-IF\n    GOBACK.\n";
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"greeter\"\n    \
             Callback IS CLASS \"callback\"\n    entryCallback IS CLASS \"entrycll\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 Q OBJECT REFERENCE.\n\
             01 C OBJECT REFERENCE.\n01 E OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\n01 F PIC 99 COMP-5.\n01 M PIC X(81).\n\
             01 N PIC 9(9) COMP-5.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        );
        outcome_in(&[&client, &greeter, show], Dialect::MicroFocus)
    };
    let statements = "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"pair\" P RETURNING C\nSET P TO G\n\
                      INVOKE C \"invoke\" USING G RETURNING R\nIF R = G DISPLAY \"back\" END-IF\n\
                      INVOKE C \"invoke\" USING Q RETURNING R\nIF R = NULL DISPLAY \"null\" END-IF\n\
                      INVOKE C \"getMessage\" RETURNING M\nDISPLAY \"[\" M(1:6) \"]\"\n\
                      INVOKE C \"getReceiver\" RETURNING R\nIF R = G DISPLAY \"receiver\" END-IF\n\
                      MOVE 1 TO N\nINVOKE C \"getParameter\" USING N RETURNING R\nIF R = G DISPLAY \"parameter\" END-IF\n\
                      INVOKE Callback \"new\" USING G \"PAIR\" RETURNING Q\nINVOKE C \"equal\" USING Q RETURNING F\nDISPLAY F\n\
                      INVOKE C \"active\" RETURNING F\nDISPLAY F\n\
                      INVOKE Callback \"new\" USING G \"check\" RETURNING Q\nINVOKE Q \"invoke\" USING Q\n\
                      INVOKE entryCallback \"new\" USING \"show\" P RETURNING E\nINVOKE E \"invoke\" USING G\nINVOKE E \"invoke\" USING E\n\
                      INVOKE C \"finalize\" RETURNING C\nIF C = NULL DISPLAY \"gone\" END-IF\n\
                      INVOKE E \"invoke\" USING G G G G";
    assert_eq!(
        run(statements),
        "same\nback\nother\nnull\n[pair  ]\nreceiver\nparameter\n001\n000\n001\nshow same\nshow other\ngone\n\
         not supported: \"invoke\" of an entryCallback with 4 parameters, as its page says that more than three raise an exception, but lists nine (clentr08)"
    );
    let ten = "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"pair\" RETURNING C\nINVOKE C \"invoke\" USING G G G G G G G G G G RETURNING R";
    assert_eq!(run(ten), "\"invoke\" of Callback gets 10 parameters, more than nine, so it raises an exception, which ends the run as no exception handler is registered");
    let seven = "INVOKE entryCallback \"new\" USING \"show\" P P P P P P P RETURNING E";
    assert_eq!(run(seven), "\"new\" of entryCallback gets 7 parameters after the name, more than six, so it raises an exception, which ends the run as no exception handler is registered");
    assert_eq!(
        run("INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"hello\" RETURNING C\nINVOKE C \"invoke\""),
        "not supported: \"invoke\" of a Callback with \"hello\", which an object of greeter has no method of its own for: only methods written in COBOL are executed from a Callback"
    );
    assert_eq!(
        run("INVOKE Callback \"new\" USING P \"pair\" RETURNING C"),
        "not supported: a Callback whose receiver P is null, the NilObject, whose methods are not written in COBOL"
    );
    assert_eq!(
        run("INVOKE entryCallback \"new\" USING \"abcdefghijklmnopqrstuvwxyz12345\" RETURNING E"),
        unsettled("UOO007", "not supported: a name of 31 characters for entryCallback, as \"the maximum message length is 30 characters\" and the pages do not tell what happens to a longer one")
    );
    // What the pages do not tell: "getParameter" beyond those of "new" (clentr07), "equal" of
    // entry-points whose names differ only by case (clentr04), and with a Callback (clentr04).
    reached(&run("INVOKE entryCallback \"new\" USING \"show\" RETURNING E\nMOVE 2 TO N\nINVOKE E \"getParameter\" USING N RETURNING R"), "UOO008", "not supported: \"getParameter\" 2 of ");
    reached(&run("INVOKE entryCallback \"new\" USING \"show\" RETURNING E\nINVOKE entryCallback \"new\" USING \"SHOW\" RETURNING Q\nINVOKE E \"equal\" USING Q RETURNING F"), "UOO009", "not supported: \"equal\" of entryCallbacks");
    reached(
        &run("INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"pair\" RETURNING C\nINVOKE entryCallback \"new\" USING \"show\" RETURNING E\nINVOKE E \"equal\" USING C RETURNING F"),
        "UOO010",
        "not supported: \"equal\" of an entryCallback with a Callback",
    );
    assert_eq!(run("INVOKE entryCallback \"new\" USING \"none\" RETURNING E\nINVOKE E \"invoke\""), "not supported: \"invoke\" of an entryCallback for \"none\", which is not a program of this run");
    // Page by page: of Callback "equal" (clcalb02), "finalize" (clcalb03) and "getReceiver"
    // (clcalb04) above; of entryCallback "active", false outside the program (clentr01), "equal"
    // for the same entry-point (clentr04), "finalize" (clentr05), "getMessage" (clentr06) and
    // "getParameter" (clentr07).
    let entry = "INVOKE Greeter \"new\" RETURNING G\nINVOKE entryCallback \"new\" USING \"show\" G RETURNING E\n\
                 INVOKE E \"active\" RETURNING F\nDISPLAY F\nINVOKE entryCallback \"new\" USING \"show\" RETURNING Q\n\
                 INVOKE E \"equal\" USING Q RETURNING F\nDISPLAY F\nINVOKE E \"getMessage\" RETURNING M\nDISPLAY \"[\" M(1:6) \"]\"\n\
                 MOVE 1 TO N\nINVOKE E \"getParameter\" USING N RETURNING R\nIF R = G DISPLAY \"parameter\" END-IF\n\
                 INVOKE E \"finalize\" RETURNING E\nIF E = NULL DISPLAY \"gone\" END-IF";
    assert_eq!(run(entry), "000\n001\n[show  ]\nparameter\ngone\n");
    assert_eq!(
        run("INVOKE entryCallback \"new\" USING \"show\" RETURNING E\nINVOKE E \"description\" RETURNING M"),
        "not supported: \"description\" of entryCallback, as its page tells only that it gives back \"a description for this instance\" in PIC X(81) (clentr03), not what the description is, and Personal COBOL for Windows 1.1 has no entryCallback"
    );
    assert_eq!(
        run("INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"pair\" RETURNING C\nINVOKE C \"prepareToBeSaved\""),
        "not supported: \"prepareToBeSaved\" of Callback, as its page tells only \"Reset the cache. Not valid on a second run\" (clcalb07), not which cache, nor what a second run is, and callback.cbl of Personal COBOL for Windows 1.1 does not have it"
    );
}

#[test]
fn micro_focus_exception_manager() {
    // "register" of the ExceptionManager stores a Callback for an object or a class object,
    // which the exception handler of "raiseException" is then (clexpt06, 20.2.2, 20.2.3).
    let all = [("Greeter", "greeter"), ("Base", "base")];
    let number = "LOCAL-STORAGE SECTION.\n01 Num PIC X(4) COMP-5.\nLINKAGE SECTION.\n01 R OBJECT REFERENCE.\n01 T OBJECT REFERENCE.";
    let object = [
        mf_method("fail", number, " RETURNING R", "MOVE 7 TO Num\nINVOKE SELF \"raiseException\" USING Num RETURNING R\nDISPLAY \"after\""),
        mf_method("failText", number, " USING T RETURNING R", "MOVE 8 TO Num\nINVOKE SELF \"raiseExceptionWithTextCollection\" USING Num T RETURNING R"),
        mf_method(
            "onError",
            "LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 N PIC X(4) COMP-5.\n01 R OBJECT REFERENCE.",
            " USING O N RETURNING R",
            "DISPLAY \"error \" N\nSET R TO O",
        ),
        mf_method(
            "onText",
            "LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 N PIC X(4) COMP-5.\n01 T OBJECT REFERENCE.\n01 R OBJECT REFERENCE.",
            " USING O N T RETURNING R",
            "DISPLAY \"text \" N\nIF T = NULL DISPLAY \"no text\" END-IF\nSET R TO NULL",
        ),
    ];
    let greeter = mf_class_of("Greeter INHERITS FROM Base", "Greeter", &all, "", &object.concat());
    let typed = |statements: &str, input: &str| {
        let client = format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"greeter\"\n    \
             Callback IS CLASS \"callback\"\n    entryCallback IS CLASS \"entrycll\"\n    CharacterArray IS CLASS \"chararry\"\n    \
             ExceptionManager IS CLASS \"exptnmgr\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 Q OBJECT REFERENCE.\n\
             01 C OBJECT REFERENCE.\n01 E OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 F PIC 99 COMP-5.\n\
             01 L PIC S9(9) COMP-5.\n01 N PIC S9(9) COMP-5.\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        );
        outcome_typed(&[&client, &greeter], Dialect::MicroFocus, None, input)
    };
    let run = |statements: &str| typed(statements, "");
    let statements = "INVOKE Greeter \"new\" RETURNING G\nINVOKE Greeter \"new\" RETURNING P\n\
                      INVOKE Callback \"new\" USING G \"onError\" RETURNING C\nINVOKE ExceptionManager \"register\" USING G C\n\
                      INVOKE G \"fail\" RETURNING R\nIF R = G DISPLAY \"returned\" END-IF\n\
                      INVOKE Callback \"new\" USING G \"onText\" RETURNING E\nSET Q TO Greeter\nINVOKE ExceptionManager \"register\" USING Q E\n\
                      SET R TO G\nINVOKE P \"failText\" USING T RETURNING R\nIF R = NULL DISPLAY \"null\" END-IF\n\
                      INVOKE ExceptionManager \"cancel\" USING G RETURNING F\nDISPLAY F\nINVOKE ExceptionManager \"cancel\" USING G RETURNING F\nDISPLAY F\n\
                      INVOKE ExceptionManager \"cancel\" USING Q RETURNING F\nINVOKE G \"fail\" RETURNING R";
    // "cancel" gives back whether there was a handler to cancel (clexpt01). Without a handler, the
    // system exception handler of the class library (see `micro_focus_system_handler`).
    assert_eq!(
        typed(statements, "\n"),
        "error 0000000007\nafter\nreturned\ntext 0000000008\nno text\nnull\n001\n000\n \n\
         Exception: 7 not trapped by an instance of the class greeter.\nDescription: \"This message should be implemented by my subclass\" \n\
         Hit enter to terminate program.\n"
    );
    let twice = "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"onError\" RETURNING C\n\
                 INVOKE ExceptionManager \"register\" USING G C\nINVOKE ExceptionManager \"register\" USING G C";
    assert_eq!(run(twice), unsettled("UOO011", "not supported: \"register\" of an object of greeter again, which has an exception handler, as the pages do not tell whether the new one replaces it"));
    // "becomes" with an object for which a handler is registered (clbase04, clexpt06).
    let becomes = "INVOKE Greeter \"new\" RETURNING G\nINVOKE Greeter \"new\" RETURNING P\nINVOKE Callback \"new\" USING G \"onError\" RETURNING C\n\
                   INVOKE ExceptionManager \"register\" USING G C\nINVOKE P \"becomes\" USING G";
    reached(&run(becomes), "UOO057", "not supported: \"becomes\" of an object for which the ExceptionManager registered a handler");
    let library = "SET G TO CharacterArray\nINVOKE ExceptionManager \"register\" USING G C";
    assert_eq!(run(library), "not supported: an exception handler for G, an object of the class library, whose exceptions have numbers in its message file, which no page gives");
    // "errorMessage": the messages of the class library, word for word those of oocobol.err of
    // Personal COBOL for Windows 1.1, as "If the number is less than 10,000 then this is a Micro
    // Focus predefined exception, so it looks in the file OOCOBOL.LNG" (clexpt03); one which the
    // file does not have gives no characters, as its exptnmgr.cbl does. "queryMessageFile": "If the
    // file has not been registered, zero is returned" (clexpt05), and "registermessagefile" is not
    // executed.
    let messages = "MOVE 18 TO N\nINVOKE ExceptionManager \"errorMessage\" USING N RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                    MOVE 8 TO N\nINVOKE ExceptionManager \"errorMessage\" USING N RETURNING T\nINVOKE T \"display\"\nDISPLAY \"|\"\n\
                    MOVE 93 TO N\nINVOKE ExceptionManager \"errorMessage\" USING N RETURNING T\nINVOKE T \"size\" RETURNING L\nDISPLAY L\n\
                    INVOKE ExceptionManager \"queryMessageFile\" USING \"mylibf\" \"err-file\" RETURNING L\nDISPLAY L";
    assert_eq!(
        run(messages),
        "Cannot create instances of NIL|\nExpecting a Callback as parameter to \"register\" in ExceptionHandler|\n+0000000000\n+0000000000\n"
    );
    assert_eq!(
        run("MOVE 10000 TO N\nINVOKE ExceptionManager \"errorMessage\" USING N RETURNING T"),
        unsettled("UOO130", "not supported: \"errorMessage\" of the exception 10000, whose message is not one of the class library: those from 10,000 on are in USERDF.LBR\\USER.LNG or in files which \"registermessagefile\" registers, or come from \"registermessagestring\", which are not executed, and the pages do not tell of numbers below zero (clexpt03)")
    );
    assert_eq!(
        run("INVOKE ExceptionManager \"registerMessageString\" USING T RETURNING L"),
        "not supported: the method \"registerMessageString\" of the ExceptionManager of the class library, as no page tells which exception number it gives back (clexpt08), and the class library of Personal COBOL for Windows 1.1 does not have it"
    );
    assert_eq!(
        run("INVOKE ExceptionManager \"registermessagefile\" USING \"mylibf\" N N RETURNING L"),
        "not supported: the method \"registermessagefile\" of the ExceptionManager of the class library, as no page tells how a message file is read, nor which offset it gives back (clexpt07), and the class library of Personal COBOL for Windows 1.1 does not have it"
    );
}

#[test]
fn micro_focus_system_handler() {
    // "getSystemHandler": "Return the system handler" (clexpt04); "setSystemHandler": "Overrides
    // the system handler and returns the previous system handler" (clexpt09). Until a program
    // sets another, it is a Callback of "DefaultHandler" of the ExceptionManager, which the
    // ExceptionManager also calls when the system handler is null or "active" (exptnmgr.cbl of
    // the class library of Personal COBOL for Windows 1.1, older than Server Express 4.0 SP2).
    // That "displays the error number and message, then terminates the application" (20.2.2):
    // what it displays, that it waits for a line, and that it ends with STOP RUN, are as
    // "defaultHandler" of base.cbl of Personal COBOL for Windows 1.1 has them.
    let all = [("Greeter", "greeter"), ("Base", "base")];
    let number = "LOCAL-STORAGE SECTION.\n01 Num PIC X(4) COMP-5.\nLINKAGE SECTION.\n01 R OBJECT REFERENCE.";
    let handler = "LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 N PIC X(4) COMP-5.\n01 R OBJECT REFERENCE.";
    let object = [
        mf_method("fail", number, " RETURNING R", "MOVE 7 TO Num\nINVOKE SELF \"raiseException\" USING Num RETURNING R"),
        mf_method("failWith", "LINKAGE SECTION.\n01 Num PIC X(4) COMP-5.\n01 R OBJECT REFERENCE.", " USING Num RETURNING R", "INVOKE SELF \"raiseException\" USING Num RETURNING R"),
        mf_method("onError", handler, " USING O N RETURNING R", "DISPLAY \"error \" N\nSET R TO O"),
        mf_method("onAgain", handler, " USING O N RETURNING R", "DISPLAY \"again \" N\nINVOKE O \"fail\" RETURNING R"),
    ];
    let greeter = mf_class_of("Greeter INHERITS FROM Base", "Greeter", &all, "", &object.concat());
    let tellers = [("Teller", "teller"), ("Base", "base")];
    let own = [
        mf_method("fail", number, " RETURNING R", "MOVE 7 TO Num\nINVOKE SELF \"raiseException\" USING Num RETURNING R"),
        mf_method("description", "LINKAGE SECTION.\n01 R OBJECT REFERENCE.", " RETURNING R", "SET R TO NULL"),
    ];
    let teller = mf_class_of("Teller INHERITS FROM Base", "Teller", &tellers, "", &own.concat());
    let run = |statements: &str, input: &str| {
        let client = format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"greeter\"\n    Teller IS CLASS \"teller\"\n    \
             Callback IS CLASS \"callback\"\n    ExceptionManager IS CLASS \"exptnmgr\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n\
             01 O OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\n01 F PIC 99 COMP-5.\n01 M PIC X(81).\n01 N PIC X(4) COMP-5.\n\
             PROCEDURE DIVISION.\nINVOKE Greeter \"new\" RETURNING G\n{statements}\n    STOP RUN.\n"
        );
        outcome_typed(&[&client, &greeter, &teller], Dialect::MicroFocus, None, input)
    };
    let shown = |number: u32, message: &str| {
        let description = if message.is_empty() { String::new() } else { format!("Description: \"{message}\"") };
        format!(" \nException: {number} not trapped by an instance of the class greeter.\n{description} \nHit enter to terminate program.\n")
    };
    let statements = "INVOKE ExceptionManager \"getSystemHandler\" RETURNING D\nINVOKE D \"getMessage\" RETURNING M\nDISPLAY \"[\" M(1:15) \"]\"\n\
                      INVOKE D \"active\" RETURNING F\nDISPLAY F\n\
                      INVOKE ExceptionManager \"getSystemHandler\" RETURNING O\nIF O = D DISPLAY \"same\" END-IF\n\
                      INVOKE Callback \"new\" USING G \"onError\" RETURNING C\n\
                      INVOKE ExceptionManager \"setSystemHandler\" USING C RETURNING O\nIF O = D DISPLAY \"old\" END-IF\n\
                      INVOKE G \"fail\" RETURNING R\nIF R = G DISPLAY \"returned\" END-IF\n\
                      INVOKE ExceptionManager \"setSystemHandler\" USING D RETURNING O\nIF O = C DISPLAY \"mine\" END-IF\n\
                      MOVE 23 TO N\nINVOKE G \"failWith\" USING N RETURNING R\nDISPLAY \"not here\"";
    assert_eq!(
        run(statements, "\n"),
        "[DefaultHandler ]\n000\nsame\nold\nerror 0000000007\nreturned\nmine\n \nException: 23 not trapped instance not created \nHit enter to terminate program.\n"
    );
    // Null: the backup system handler, of the class library.
    let null = "SET O TO NULL\nINVOKE ExceptionManager \"setSystemHandler\" USING O RETURNING R\nINVOKE G \"fail\" RETURNING R";
    assert_eq!(run(null, "y\n"), shown(7, "This message should be implemented by my subclass"));
    // "active": the handler raises an exception again.
    let again = "INVOKE Callback \"new\" USING G \"onAgain\" RETURNING C\nINVOKE ExceptionManager \"setSystemHandler\" USING C RETURNING R\nINVOKE G \"fail\" RETURNING R";
    assert_eq!(run(again, "\n"), format!("again 0000000007\n{}", shown(7, "This message should be implemented by my subclass")));
    // "invoke" of its Callback, and a number whose message is empty.
    let invoked = "INVOKE ExceptionManager \"getSystemHandler\" RETURNING D\nMOVE 3 TO N\nINVOKE D \"invoke\" USING G N";
    assert_eq!(run(invoked, "\n"), shown(3, "Subscript out of range"));
    let empty = "MOVE 93 TO N\nINVOKE G \"failWith\" USING N RETURNING R";
    assert_eq!(run(empty, "\n"), shown(93, ""));
    assert_eq!(
        run("INVOKE G \"fail\" RETURNING R", ""),
        format!("{}there is nothing more to ACCEPT, which the system exception handler of the class library does after \"Hit enter to terminate program.\"", shown(7, "This message should be implemented by my subclass"))
    );
    // What is not executed.
    assert_eq!(
        run("MOVE 24 TO N\nINVOKE G \"failWith\" USING N RETURNING R", "\n"),
        "not supported: the exception 24 for the system exception handler of the class library, which displays then the items \"adisplaymessage\" and \"anerrormessage\", which base.cbl of Personal COBOL for Windows 1.1 does not describe"
    );
    assert_eq!(
        run("MOVE 10000 TO N\nINVOKE G \"failWith\" USING N RETURNING R", "\n"),
        "not supported: the exception 10000 for the system exception handler of the class library, which displays the message which \"errorMessage\" gives for it, which is not executed for it (clexpt03)"
    );
    assert_eq!(
        run("INVOKE Teller \"new\" RETURNING O\nINVOKE O \"fail\" RETURNING R", "\n"),
        "not supported: the exception 7 of an object of teller for the system exception handler of the class library, which displays the \"description\" of it (base.cbl of Personal COBOL for Windows 1.1), which has a method of its own for it, which is not executed from there"
    );
    assert_eq!(
        run("INVOKE ExceptionManager \"getSystemHandler\" RETURNING D\nSET O TO Greeter\nMOVE 3 TO N\nINVOKE D \"invoke\" USING O N", "\n"),
        "not supported: the exception 3 of the class object of greeter for the system exception handler of the class library, which displays the \"description\" of it (base.cbl of Personal COBOL for Windows 1.1), whose \"description\" no page tells"
    );
    assert_eq!(
        run("SET O TO Greeter\nINVOKE ExceptionManager \"setSystemHandler\" USING O RETURNING R\nINVOKE G \"fail\" RETURNING R", "\n"),
        "not supported: the exception 7 of an object of greeter, whose system exception handler is no Callback, to which the ExceptionManager sends \"invoke\""
    );
    // An exception of the class library goes to the system handler which the program set.
    let library = "INVOKE Callback \"new\" USING G \"onError\" RETURNING C\nINVOKE ExceptionManager \"setSystemHandler\" USING C RETURNING R\n\
                   INVOKE C \"invoke\" USING G G G G G G G G G G";
    assert_eq!(
        run(library, "\n"),
        "not supported: \"invoke\" of Callback gets 10 parameters, more than nine, so it raises an exception, which goes to the system exception handler which the program set, with a number of the class library which no page gives"
    );
}

#[test]
fn micro_focus_sorted_collection() {
    // "The default sort method of a SortedCollection instance sends the "lessThanOrEqual"
    // message" to its elements of objects, and the method of "setSortMethod" gets two elements
    // and gives back 1 if the first comes first, 0 if not, in PIC X COMP-5 (opfwcl, rhclex05).
    // "add": "The position where this is stored depends on anElement's relation to the other
    // elements and the sort method" (clsrtd01).
    let all = [("Item", "item"), ("Sorter", "sorter"), ("Base", "base")];
    let item = [
        "OBJECT-STORAGE SECTION.\n01 Key PIC 9(4) VALUE 0.\n".to_string(),
        mf_method("setKey", "LINKAGE SECTION.\n01 L PIC 9(4).", " USING L", "MOVE L TO Key"),
        mf_method("key", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "MOVE Key TO L"),
        mf_method("show", "", "", "DISPLAY Key"),
        mf_method(
            "lessThanOrEqual",
            "LOCAL-STORAGE SECTION.\n01 K PIC 9(4).\nLINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R PIC X COMP-5.",
            " USING O RETURNING R",
            "INVOKE O \"key\" RETURNING K\nIF Key <= K MOVE 1 TO R ELSE MOVE 0 TO R END-IF",
        ),
    ];
    let item = mf_class_of("Item INHERITS FROM Base", "Item", &all, "", &item.concat());
    let down = mf_method(
        "down",
        "LOCAL-STORAGE SECTION.\n01 K1 PIC 9(4).\n01 K2 PIC 9(4).\nLINKAGE SECTION.\n01 E1 OBJECT REFERENCE.\n01 E2 OBJECT REFERENCE.\n01 R PIC X COMP-5.",
        " USING E1 E2 RETURNING R",
        "INVOKE E1 \"key\" RETURNING K1\nINVOKE E2 \"key\" RETURNING K2\nIF K1 > K2 MOVE 1 TO R ELSE MOVE 0 TO R END-IF",
    );
    let sorter = mf_class_of("Sorter INHERITS FROM Base", "Sorter", &all, "", &down);
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Item IS CLASS \"item\"\n    Sorter IS CLASS \"sorter\"\n    \
             SortedCollection IS CLASS \"srtdclln\"\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n\
             01 I PIC S9(9) COMP-5 VALUE 4.\n01 L PIC S9(9) COMP-5.\n01 N PIC S9(9) COMP-5.\n01 K PIC 9(4).\n01 C PIC X.\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        );
        outcome_in(&[&client, &item, &sorter], Dialect::MicroFocus)
    };
    let add = |how: &str, keys: &[u32]| -> String { keys.iter().map(|k| format!("INVOKE Item \"new\" RETURNING A\nMOVE {k} TO K\nINVOKE A \"setKey\" USING K\nINVOKE D \"{how}\" USING A\n")).collect() };
    let show = "INVOKE D \"size\" RETURNING N\nPERFORM VARYING L FROM 1 BY 1 UNTIL L > N\n    INVOKE D \"at\" USING L RETURNING A\n    INVOKE A \"show\"\nEND-PERFORM";
    let make = "INVOKE SortedCollection \"ofReferences\" USING I RETURNING D\n";
    let by_down = "INVOKE Sorter \"new\" RETURNING S\nINVOKE D \"setSortMethod\" USING S \"down\"\n";
    assert_eq!(run(&format!("{make}{}{show}", add("add", &[30, 10, 40, 20, 50]))), "0010\n0020\n0030\n0040\n0050\n");
    assert_eq!(run(&format!("{make}{by_down}{}{show}", add("add", &[30, 10, 40, 20]))), "0040\n0030\n0020\n0010\n");
    // "copyWith" (clseqn08, cldyar0f): "copy" and "add" to the copy (dynarray.cbl), which sorts by
    // the method of "setSortMethod" of the collection; the collection keeps its 3 elements.
    let copy_with = "INVOKE Item \"new\" RETURNING A\nMOVE 20 TO K\nINVOKE A \"setKey\" USING K\nINVOKE D \"copyWith\" USING A RETURNING S\n\
                     INVOKE D \"size\" RETURNING N\nDISPLAY N\nSET D TO S\n";
    assert_eq!(run(&format!("{make}{by_down}{}{copy_with}{show}", add("add", &[30, 10, 40]))), "+0000000003\n0040\n0030\n0020\n0010\n");
    // "addNoSort", then "reSort" (clsrtd03, clsrtd0a); "remove" and "first" as of an
    // OrderedCollection.
    let statements = format!("{make}{}INVOKE D \"reSort\"\nINVOKE D \"remove\" USING A\nINVOKE D \"first\" RETURNING A\nINVOKE A \"show\"\n{show}", add("addNoSort", &[30, 10, 20]));
    assert_eq!(run(&statements), "0010\n0010\n0030\n");
    // Intrinsic data in ascending order.
    let statements = "INVOKE SortedCollection \"ofValues\" USING COBOLComp5 I RETURNING D\n\
                      MOVE 500 TO L\nINVOKE D \"add\" USING L\nMOVE 3 TO L\nINVOKE D \"add\" USING L\nMOVE 9 TO L\nINVOKE D \"add\" USING L\n\
                      PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3\n    INVOKE D \"at\" USING N RETURNING L\n    DISPLAY L\nEND-PERFORM";
    assert_eq!(run(statements), "+0000000003\n+0000000009\n+0000000500\n");
    // "Raise an exception as SortedCollections should not implement this method" (clsrtd05).
    assert_eq!(
        run(&format!("{make}{}INVOKE D \"atPut\" USING L A", add("add", &[1]))),
        "SortedCollections should not implement \"atPut\", so it raises an exception, which ends the run as no exception handler is registered"
    );
    assert_eq!(
        run(&format!("{make}{}INVOKE D \"size\" RETURNING N", add("addNoSort", &[1]))),
        unsettled("UOO001", "\"size\" of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)")
    );
    // "withAllandSortMethod" (clsrtd0e) of a collection of values, as for "setSortMethod".
    assert_eq!(
        run("INVOKE SortedCollection \"ofValues\" USING COBOLComp5 I RETURNING D\nINVOKE Sorter \"new\" RETURNING S\nINVOKE SortedCollection \"withAllandSortMethod\" USING D S \"down\" RETURNING A"),
        "not supported: \"withAllandSortMethod\" of a collection \"ofValues\", as the sort method gets object references (opfwcl, rhclex05) and no page tells what it gets for intrinsic data"
    );
}

/// [MF] SortedCollection where the pages are silent, by srtdclln.cbl of Personal COBOL for Windows
/// 1.1 (oo-sorted-mf, which native code and Java run too): "add" (clsrtd01) puts an element after
/// those which come before it ("indexForInserting"), so after equal ones by "lessThanOrEqual" and
/// before them by "down"; "reSort" (clsrtd0a), "addAll" (clsrtd02) and "setSortMethod" (clsrtd0c)
/// sort all by its quicksort ("sort"), which swaps two equal elements at the end; "withAll" of
/// SortedCollection, OrderedCollection, Array, Bag and ValueSet (clcoll14, clarrd03; collectn.cbl,
/// arrayed.cbl) and "withAllandSortMethod" (clsrtd0e); data of cobolpicx by
/// "lessThanOrEqualbyLengthValue" ("defaultSortMethod") and CharacterArrays by "lessThanOrEqual"
/// (clchar10, chararry.cbl).
#[test]
fn micro_focus_sorted_collection_by_its_source() {
    let lines = |all: &[&str]| -> String { all.iter().map(|k| format!("{k}\n")).collect() };
    let expected = lines(&["0010", "0020", "0030", "0040", "0050", "0040", "0030", "0020", "0010", "+0000000004", "0040", "0030", "0025", "0020", "0010"])
        + &lines(&["0010", "0010", "0030", "+0000000003", "+0000000009", "+0000000500"])
        + &lines(&["0010a", "0010c", "0020b", "-", "0010b", "0010a", "-", "0010b", "0020c", "0020a", "-", "0030d", "0020d", "0010d", "-"])
        + &lines(&["0010z", "0010x", "0020w", "0030y", "-", "0030y", "0020w", "0010z", "-", "0010z", "0020w", "0030y", "-", "0010z", "0020w", "0030y", "-", "0030y", "0010z", "0020w", "-"])
        + &lines(&["+0000000003", "+0000000002", "a", "b", "b", "apple|", "fig  |", "pear |"]);
    assert_eq!(outcome_in(&[&free_fixture("oo-sorted-mf")], Dialect::MicroFocus), expected);
}

/// [MF] What a program displays with the class Doer, whose methods the Callbacks of the iterator
/// methods point to: "To use any of the iterator methods you need to provide a Callback object.
/// The Callback is passed each element of the collection as a parameter in turn" (opfwcl). M is
/// a Callback for "show", "big", "huge", "double", "pair" and "both", Q one for "stop" and "grow",
/// which also get the collection D, which "new" of Callback stored (clcalb05).
fn mf_iterating(statements: &str) -> String {
    let all = [("Doer", "doer"), ("Base", "base")];
    let number = "LINKAGE SECTION.\n01 V PIC S9(9) COMP-5.\n01 R PIC X COMP-5.";
    let object = [
        mf_method("show", "LINKAGE SECTION.\n01 V PIC S9(9) COMP-5.", " USING V", "DISPLAY V"),
        mf_method("big", number, " USING V RETURNING R", "IF V > 5 MOVE 1 TO R ELSE MOVE 0 TO R END-IF"),
        mf_method("huge", number, " USING V RETURNING R", "IF V > 100 MOVE 1 TO R ELSE MOVE 0 TO R END-IF"),
        mf_method("odd", number, " USING V RETURNING R", "MOVE 2 TO R"),
        mf_method("double", "LINKAGE SECTION.\n01 V PIC S9(9) COMP-5.\n01 W PIC S9(9) COMP-5.", " USING V RETURNING W", "COMPUTE W = V * 2"),
        mf_method("pair", "LINKAGE SECTION.\n01 I PIC S9(9) COMP-5.\n01 V PIC S9(9) COMP-5.", " USING I V", "DISPLAY I \" \" V"),
        mf_method("both", "LINKAGE SECTION.\n01 X OBJECT REFERENCE.\n01 Y OBJECT REFERENCE.", " USING X Y", "INVOKE X \"display\"\nDISPLAY \"-\" WITH NO ADVANCING\nINVOKE Y \"display\"\nDISPLAY \".\""),
        mf_method("stop", "LINKAGE SECTION.\n01 C OBJECT REFERENCE.\n01 V PIC S9(9) COMP-5.", " USING C V", "DISPLAY V\nIF V = 7 INVOKE C \"quitIteration\" END-IF"),
        mf_method("grow", "LINKAGE SECTION.\n01 C OBJECT REFERENCE.\n01 V PIC S9(9) COMP-5.", " USING C V", "INVOKE C \"add\" USING V"),
    ];
    let doer = mf_class_of("Doer INHERITS FROM Base", "Doer", &all, "", &object.concat());
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Doer IS CLASS \"doer\"\n    Callback IS CLASS \"callback\"\n    \
         CharacterArray IS CLASS \"chararry\"\n    Array IS CLASS \"array\"\n    OrderedCollection IS CLASS \"ordrdcll\"\n    \
         SortedCollection IS CLASS \"srtdclln\"\n    Bag IS CLASS \"bag\"\n    ValueSet IS CLASS \"valueset\"\n    COBOLComp5 IS CLASS \"comp5\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
         01 M OBJECT REFERENCE.\n01 Q OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 X OBJECT REFERENCE.\n\
         01 E PIC S9(9) COMP-5.\n01 G PIC S9(9) COMP-5.\n01 N PIC S9(9) COMP-5 VALUE 4.\n01 K PIC S9(9) COMP-5.\n01 W PIC X(5).\n01 L PIC S9(9) COMP-5 VALUE 5.\n\
         PROCEDURE DIVISION.\nINVOKE Doer \"new\" RETURNING O\n{statements}\n    STOP RUN.\n"
    );
    outcome_in(&[&client, &doer], Dialect::MicroFocus)
}

#[test]
fn micro_focus_iterators_of_collections() {
    let raises = ", so it raises an exception, which ends the run as no exception handler is registered";
    let ordered = values_of("D", "OrderedCollection", &[5, 7, 5, 9]);
    let callback = |m: &str| format!("INVOKE Callback \"new\" USING O \"{m}\" RETURNING M\n");
    let with_d = |m: &str| format!("INVOKE Callback \"new\" USING O \"{m}\" D RETURNING Q\n");
    let pairs = |keys: &[i32]| -> String { keys.iter().enumerate().map(|(i, k)| format!("{:+011} {k:+011}\n", i + 1)).collect() };
    let cases = [
        // "Sends aMessage for every data item within the collection in turn, passing that data
        // item as a parameter" (clcoll0k, clseqn0b); "doWithOutCopy" (clseqn0c); "The elements
        // are passed as parameters in reverse order to that of the "do" method" (clseqn0y).
        (format!("{}INVOKE D \"do\" USING M\nINVOKE D \"doWithOutCopy\" USING M\nINVOKE D \"reverseDo\" USING M", callback("show")), displayed(&[5, 7, 5, 9, 5, 7, 5, 9, 9, 5, 7, 5])),
        // "The second parameter is the element itself. The first parameter is a pic s9(9) comp-5
        // item representing its position within the collection" (clseqn0n).
        (format!("{}INVOKE D \"keysAndDatado\" USING M", callback("pair")), pairs(&[5, 7, 5, 9])),
        // "If the Callback returns True (that is 1), then the element is placed in the new
        // collection" (clcoll11, clseqn10, cldyar0t); "If the Callback returns false (0)"
        // (clcoll0w, clseqn0u, cldyar0k); "Each element returned by the Callback is placed in
        // the new collection" (clcoll0b, clseqn03, cldyar0b).
        (format!("{}INVOKE D \"select\" USING M RETURNING S\n{}INVOKE D \"reject\" USING M RETURNING S\n{}", callback("big"), shown("S"), shown("S")), displayed(&[7, 9, 5, 5])),
        (format!("{}INVOKE D \"collect\" USING M RETURNING S\n{}", callback("double"), shown("S")), displayed(&[10, 14, 10, 18])),
        // "the element that caused this is returned in lnkElement" (clcoll0h); "the index of the
        // element that caused this is returned in anindex"; "If no element causes lnkMessage to
        // return true then zero is returned" (clseqn0e, clseqn0f).
        (format!("{}INVOKE D \"detect\" USING M RETURNING E\nDISPLAY E\nINVOKE D \"findFirst\" USING M RETURNING K\nDISPLAY K\nINVOKE D \"findLast\" USING M RETURNING K\nDISPLAY K", callback("big")), displayed(&[7, 2, 4])),
        (format!("{}INVOKE D \"findFirst\" USING M RETURNING K\nDISPLAY K", callback("huge")), displayed(&[0])),
        // "Remove all the elements that cause the message aMessage to evaluate to true" (cldyar0m).
        (format!("{}INVOKE D \"removeAllSuchThat\" USING M\n{}", callback("big"), shown("D")), displayed(&[5, 5])),
        // "Quits the lowest level of iteration over this collection" (clcoll0v); without one it
        // does nothing (collectn.cbl of Personal COBOL 1.1).
        (format!("INVOKE D \"quitIteration\"\n{}INVOKE D \"do\" USING Q", with_d("stop")), displayed(&[5, 7])),
        // "do" passes the elements of a copy (sequence.cbl of Personal COBOL 1.1), so the method
        // can add to the collection.
        (format!("{}INVOKE D \"do\" USING Q\nINVOKE D \"size\" RETURNING K\nDISPLAY K", with_d("grow")), displayed(&[8])),
        // Of an Array, "select" makes one of the size of the elements found, "collect" one of the
        // same size (sequence.cbl).
        (format!("INVOKE D \"asArray\" RETURNING T\n{}INVOKE T \"select\" USING M RETURNING S\n{}INVOKE S \"capacity\" RETURNING K\nDISPLAY K", callback("big"), shown("S")), displayed(&[7, 9, 2])),
        // Of a SortedCollection, the new collection is an OrderedCollection, "the species of
        // SortedCollections" (clsrtd0d).
        (format!("{}{}INVOKE B \"collect\" USING M RETURNING S\nMOVE 1 TO E\nINVOKE S \"addFirst\" USING E\n{}", values_of("B", "SortedCollection", &[7, 5]), callback("double"), shown("S")), displayed(&[1, 10, 14])),
        // "Send the message aMessage passing each element of the bag to the CallBack in turn"
        // (clbagg05); "reverseDo" of a ValueSet "Behaves exactly as the method "do"" (clvalu0g),
        // "do" (clvalu06), "doWithOutCopy" (clvalu07).
        (format!("{}{}INVOKE B \"doWithOutCopy\" USING M\nINVOKE B \"do\" USING M\n{}INVOKE S \"reverseDo\" USING M\nINVOKE S \"doWithOutCopy\" USING M\n{}INVOKE S \"reject\" USING M RETURNING T\nINVOKE T \"size\" RETURNING K\nDISPLAY K", values_of("B", "Bag", &[5, 5]), callback("show"), values_of("S", "ValueSet", &[3]), callback("huge")), displayed(&[5, 5, 5, 5, 3, 3, 1])),
    ];
    for (statements, expected) in &cases {
        assert_eq!(mf_iterating(&format!("{ordered}{statements}")), *expected, "{statements}");
    }
    // "Each time the callback is invoked, the first parameter will be the element from this
    // collection, and the second parameter will be the corresponding element from the other
    // collection acollection" (clseqn12).
    let words = |var: &str, all: &[&str]| -> String {
        let adds: String = all.iter().map(|w| format!("MOVE \"{w}\" TO W\nINVOKE CharacterArray \"withLengthValue\" USING L W RETURNING X\nINVOKE {var} \"add\" USING X\n")).collect();
        format!("INVOKE OrderedCollection \"ofReferences\" USING N RETURNING {var}\n{adds}")
    };
    let statements = format!("{}{}{}INVOKE D \"withDo\" USING B M", words("D", &["apple", "pear"]), words("B", &["green", "brown"]), callback("both"));
    assert_eq!(mf_iterating(&statements), "apple-green.\npear -brown.\n");
    let refusals = [
        (format!("{}INVOKE D \"detect\" USING M RETURNING E", callback("huge")), format!("The element searched for does not exist, for \"detect\" of an OrderedCollection, as \"huge\" gave back 1 for none of its elements{raises}")),
        (format!("{}INVOKE D \"doWithOutCopy\" USING Q", with_d("grow")), "not supported: \"doWithOutCopy\" of a collection which the method \"grow\" changed, as it reads the collection itself at each element (sequence.cbl, dynarray.cbl, valueset.cbl of Personal COBOL 1.1) and no page tells which elements it passes then".to_string()),
        (format!("{}INVOKE D \"select\" USING M RETURNING S", callback("show")), "the method \"show\" of an object of doer gives nothing back, but \"select\" takes 1 or 0 in a pic x comp-5 (clcoll11, clcoll0w, clcoll0h, clseqn0e, cldyar0m)".to_string()),
        (format!("{}INVOKE D \"select\" USING M RETURNING S", callback("odd")), "the method \"odd\" gave back 2 to \"select\", which takes 1 or 0 in a pic x comp-5 (clcoll11, clcoll0w, clcoll0h, clseqn0e, cldyar0m)".to_string()),
        (format!("{}INVOKE D \"do\" USING M", callback("big")), "not supported: the method \"big\" of an object of doer gives back R, but the method of \"do\" gives nothing back in its interface (opfwcl), and no page tells what is done with it".to_string()),
        (format!("{}INVOKE D \"do\" USING M", callback("pair")), "the Callback passes 1 parameters to \"pair\" for \"do\", 0 which \"new\" stored and 1 of \"do\", but the method of an object of doer has 2 (clcalb05, opfwcl)".to_string()),
        // "If acollection is of different size to this collection then raise an exception"
        // (clseqn12): "Collections are of differing sizes" (oocobol.err).
        (format!("{}{}INVOKE D \"withDo\" USING B M", values_of("B", "OrderedCollection", &[1]), callback("both")), format!("Collections are of differing sizes, for \"withDo\" of an OrderedCollection of 4 elements with B, which has 1{raises}")),
        (format!("{}INVOKE D \"withDo\" USING D M", callback("both")), unsettled("UOO033", "not supported: \"withDo\" with collections \"ofValues\", as sequence.cbl of Personal COBOL 1.1 passes the data of the other collection with the length of the elements of this one, which the pages do not tell of").to_string()),
        (format!("{}{}INVOKE B \"do\" USING M", values_of("B", "Bag", &[5, 7]), callback("show")), "not supported: \"do\" of a Bag with elements which are not equal, as it \"stores non-ordered elements\" (clbagg00, clvalu00) and no page tells in which order it passes them".to_string()),
        (format!("{}INVOKE B \"reverseDo\" USING M", values_of("B", "Bag", &[5])), "not supported: the method \"reverseDo\" of a Bag, which its class does not have: of the iterator methods it has those of Collection (clcoll00) and of its own class".to_string()),
        (format!("INVOKE Array \"ofValues\" USING COBOLComp5 L RETURNING T\n{}INVOKE T \"do\" USING M", callback("show")), unsettled("UOO026", "not supported: \"do\" of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds").to_string()),
        ("SET B TO D\nINVOKE D \"do\" USING B".to_string(), "not supported: \"do\" with B, which is not a Callback, as its pages tell only of \"a Callback pointing to a method\" (clcoll0k, opfwcl)".to_string()),
    ];
    for (statements, expected) in &refusals {
        assert_eq!(mf_iterating(&format!("{ordered}{statements}")), *expected, "{statements}");
    }
}

/// [MF] Methods of the collections, each with its page (oo-collection-pages-mf, which native code
/// and Java run too), and what of them is refused.
#[test]
fn micro_focus_collection_pages() {
    let shown = displayed(&[5, 8, 7, 6, 9, 6, 7, 5, 8, 6]) + "001\n" + &displayed(&[1, 0, 4]) + "001\n000\n" + &displayed(&[2, 2, 3, 1, 4, 5, 9, 1, 0, 0]);
    let expected = shown + "null\na method is invoked on U, which refers to an object which \"finalize\" destroyed";
    assert_eq!(outcome_in(&[&free_fixture("oo-collection-pages-mf")], Dialect::MicroFocus), expected);
    let ordered = values_of("D", "OrderedCollection", &[5, 7]);
    let refusals = [
        // "Remove the element at index position anIndex" (cldyar0n), which does not tell what it
        // does with an index out of bounds.
        (format!("{ordered}MOVE 3 TO F\nINVOKE D \"removeAtIndex\" USING F RETURNING E"), unsettled("UOO086", "not supported: \"removeAtIndex\" of F, which is 3, out of the bounds of the OrderedCollection, as the class library reference does not tell what it does then").to_string()),
        // "Cause this Sequenced collection to become larger or smaller" (clseqn0k), which does not
        // tell what it gives back.
        (format!("{ordered}INVOKE D \"asArray\" RETURNING T\nINVOKE T \"growTo\" USING N RETURNING K"), unsettled("UOO105", "not supported: \"growTo\" with K after RETURNING, as the class library reference does not tell what it gives back").to_string()),
        (format!("{}INVOKE D \"setSortEntry\" USING W", values_of("D", "SortedCollection", &[5])), "not supported: \"setSortEntry\" of a SortedCollection, as its page tells of the parameter lnkReceiver, which it does not have, and not how the entry-point is called (clsrtd0b)".to_string()),
        // "privatenew" (clvalu0e) with a length of an element other than "ofValues" and
        // "ofReferences" send (valueset.cbl).
        ("INVOKE ValueSet \"privatenew\" USING N COBOLComp5 L RETURNING D".to_string(), "not supported: \"privatenew\" of ValueSet with lnkstride 5, not 4, the length of the data of the template, as no page and no source tells what it holds then (clvalu0e, valueset.cbl)".to_string()),
    ];
    for (statements, expected) in &refusals {
        assert_eq!(mf_collections(statements), *expected, "{statements}");
    }
}

/// [MF] What a program displays with the class Doer, whose methods the Callback M points to: C is
/// a clone of Association of keys of three characters and data of COBOLComp5, D a Dictionary
/// "ofValues" of C with the key "abc" of 42, and A an association of C of "abc" and 42.
fn dictionary_iterating(statements: &str) -> String {
    let all = [("Doer", "doer"), ("Base", "base")];
    let object = [
        mf_method("show", "LINKAGE SECTION.\n01 V PIC S9(9) COMP-5.", " USING V", "DISPLAY V"),
        mf_method("name", "LINKAGE SECTION.\n01 K PIC X(3).", " USING K", "DISPLAY K"),
        mf_method("pair", "LINKAGE SECTION.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.", " USING K V", "DISPLAY K \" \" V"),
        mf_method("big", "LINKAGE SECTION.\n01 V PIC S9(9) COMP-5.\n01 R PIC X COMP-5.", " USING V RETURNING R", "IF V > 5 MOVE 1 TO R ELSE MOVE 0 TO R END-IF"),
        mf_method("held", "LOCAL-STORAGE SECTION.\n01 K PIC X(3).\nLINKAGE SECTION.\n01 A OBJECT REFERENCE.", " USING A", "INVOKE A \"getkey\" RETURNING K\nDISPLAY K"),
    ];
    let doer = mf_class_of("Doer INHERITS FROM Base", "Doer", &all, "", &object.concat());
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Doer IS CLASS \"doer\"\n    Callback IS CLASS \"callback\"\n    \
         Association IS CLASS \"associtn\"\n    Dictionary IS CLASS \"dictinry\"\n    IdentityDictionary IS CLASS \"idictnry\"\n    \
         COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n01 E OBJECT REFERENCE.\n\
         01 F OBJECT REFERENCE.\n01 M OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
         01 N PIC S9(9) COMP-5 VALUE 3.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n\
         PROCEDURE DIVISION.\nINVOKE Doer \"new\" RETURNING O\nINVOKE cobolpicx \"newClass\" USING N RETURNING T\nSET S TO COBOLComp5\n\
         INVOKE Association \"newClass\" USING T S RETURNING C\nINVOKE Dictionary \"ofValues\" USING C N RETURNING D\n\
         MOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE D \"atPut\" USING K V\nINVOKE C \"keyData\" USING K V RETURNING A\n{statements}\n    STOP RUN.\n"
    );
    outcome_in(&[&client, &doer], Dialect::MicroFocus)
}

#[test]
fn micro_focus_iterators_of_dictionaries() {
    let callback = |m: &str| format!("INVOKE Callback \"new\" USING O \"{m}\" RETURNING M\n");
    let associations = "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nINVOKE E \"add\" USING A\n";
    let cases = [
        // "Sends aMessage for every data item within the dictionary in turn, passing that data
        // item as a parameter" (cldict0e, cldict0f), of the data which "atPut" stored (cldict07);
        // "Sends aMessage for every key within the dictionary" (cldict0n); "passing the key and
        // the data" (cldict0m), the key first (dictinry.cbl of Personal COBOL 1.1).
        (format!("{}INVOKE D \"do\" USING M\nINVOKE D \"doWithOutCopy\" USING M\n{}INVOKE D \"keysdo\" USING M\n{}INVOKE D \"keysAndDatado\" USING M", callback("show"), callback("name"), callback("pair")), "+0000000042\n+0000000042\nabc\nabc +0000000042\n".to_string()),
        // "If the Callback returns True (that is 1), then the entry is placed in the new
        // dictionary" (cldict11); "If the Callback returns false (0)" (cldict0w): a dictionary
        // of the same kind, made by "copyEmpty" (dictinry.cbl).
        (format!("{}INVOKE D \"select\" USING M RETURNING F\nINVOKE F \"size\" RETURNING L\nDISPLAY L\nINVOKE F \"at\" USING K RETURNING V\nDISPLAY V\n\
                  INVOKE D \"reject\" USING M RETURNING F\nINVOKE F \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE F \"atPut\" USING K V\nINVOKE F \"size\" RETURNING L\nDISPLAY L", callback("big")), "+0000000001\n+0000000042\n001\n+0000000001\n".to_string()),
        // Of an empty dictionary the method is not sent.
        (format!("{}INVOKE D \"removeKey\" USING K\nINVOKE D \"do\" USING M\nINVOKE D \"keysAndDatado\" USING M\nDISPLAY \"none\"", callback("show")), "none\n".to_string()),
        // "Sends aMessage for each association within the dictionary in turn" (cldict04,
        // cldict12), of a dictionary "ofAssociations", which holds the associations (opfwcl);
        // "do" passes the data of them; "select" keeps them in the new dictionary (dictinry.cbl).
        (format!("{associations}{}INVOKE E \"associationsDo\" USING M\nINVOKE E \"associationsDoWithOutCopy\" USING M\n{}INVOKE E \"do\" USING M\n\
                  {}INVOKE E \"select\" USING M RETURNING F\nINVOKE F \"includesAssociation\" USING A RETURNING R\nDISPLAY R\nINVOKE F \"associationAt\" USING K RETURNING P\nIF P = A DISPLAY \"same\" END-IF", callback("held"), callback("show"), callback("big")), "abc\nabc\n+0000000042\n001\nsame\n".to_string()),
        // Of two entries of the same data no order can be seen in what "do", "doWithOutCopy",
        // "select" and "reject" which keep both or none, and "data" give (see oo-dictionary-order-mf).
        (format!("MOVE \"xyz\" TO K\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"do\" USING M\nINVOKE D \"doWithOutCopy\" USING M\n\
                  {}INVOKE D \"select\" USING M RETURNING F\nINVOKE F \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"reject\" USING M RETURNING F\nINVOKE F \"isEmpty\" RETURNING R\nDISPLAY R\n\
                  INVOKE D \"data\" RETURNING F\nINVOKE F \"size\" RETURNING L\nDISPLAY L", callback("show"), callback("big")), "+0000000042\n+0000000042\n+0000000042\n+0000000042\n+0000000002\n001\n+0000000002\n".to_string()),
    ];
    for (statements, expected) in &cases {
        assert_eq!(dictionary_iterating(statements), *expected, "{statements}");
    }
    let refusals = [
        // Of more than one entry, the order of the entries, which no page tells, could be seen.
        (format!("MOVE \"xyz\" TO K\nMOVE 7 TO V\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"do\" USING M", callback("show")), "not supported: \"do\" of a Dictionary of more than one entry whose data are not all the same, as it passes them in the order of the entries, which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)"),
        (format!("MOVE \"xyz\" TO K\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"keysdo\" USING M", callback("name")), "not supported: \"keysdo\" of a Dictionary of more than one entry, as it passes them in the order of the entries, which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)"),
        (format!("MOVE \"xyz\" TO K\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"keysAndDatado\" USING M", callback("pair")), "not supported: \"keysAndDatado\" of a Dictionary of more than one entry, as it passes them in the order of the entries, which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)"),
        (format!("{associations}MOVE \"xyz\" TO K\nINVOKE C \"keyData\" USING K V RETURNING A\nINVOKE E \"add\" USING A\n{}INVOKE E \"associationsDo\" USING M", callback("held")), "not supported: \"associationsDo\" of a Dictionary of more than one entry, as it passes them in the order of the entries, which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)"),
        (format!("{}INVOKE D \"associationsDo\" USING M", callback("held")), "not supported: \"associationsDo\" of a Dictionary \"ofValues\", which holds no instances of Association: its page passes \"each association\" (cldict04, cldict12), but dictinry.cbl of Personal COBOL 1.1 passes the key and the data as the dictionary stores them"),
        (format!("{}INVOKE D \"reverseDo\" USING M", callback("show")), "not supported: the method \"reverseDo\" of a Dictionary, which inherits it from ValueSet (cldict00), as dictinry.cbl of Personal COBOL 1.1 does not have it and that of ValueSet would pass an entry as the dictionary stores it, which no page tells of"),
        (format!("INVOKE IdentityDictionary \"ofValues\" USING C N RETURNING E\n{}INVOKE E \"collect\" USING M RETURNING F", callback("big")), "not supported: the method \"collect\" of an IdentityDictionary, which inherits it from ValueSet (cldict00), as dictinry.cbl of Personal COBOL 1.1 does not have it and that of ValueSet would pass an entry as the dictionary stores it, which no page tells of"),
        // A key of three characters to a method which takes four bytes.
        (format!("{}INVOKE D \"keysdo\" USING M", callback("show")), "V goes up to byte 4, but the program was called with something of 3 bytes"),
    ];
    for (statements, expected) in &refusals {
        assert_eq!(dictionary_iterating(statements), *expected, "{statements}");
    }
}

/// [MF] What depends on the order of the entries of a Dictionary, which no page tells (cldict00,
/// clvalu00; checked: Server Express 2.0, 4.0 SP2, 5.0 and 5.1, opfwcl and opcolu), executed where
/// it cannot be seen: "display" (clcoll0i) and "displayKeysAndData" (clcoll0j) of one entry, and of
/// two entries of the same data "do", "doWithOutCopy" (cldict0e, cldict0f), "select" and "reject"
/// which keep both or none (cldict11, cldict0w), "data" (cldict0c) and "display"
/// (oo-dictionary-order-mf, which native code and Java run too). And where it could be seen,
/// refused: other data, the keys, "select" which keeps one of two, "keyAtData" (cldict0k) of data
/// held twice, and "display" of what does not display itself.
#[test]
fn micro_focus_order_of_dictionaries() {
    let fixture = free_fixture("oo-dictionary-order-mf");
    let start = "(one )|\n(abc->one )|\n";
    let passed = format!("{start}one\none\none\none\n");
    assert_eq!(outcome_in(&[&fixture], Dialect::MicroFocus), format!("{passed}+0000000002\n001\n+0000000002\none\n(one one )|\n"));
    let unseen = "which no page tells, as a Dictionary is a ValueSet, which \"stores non-ordered elements\" (cldict00, clvalu00)";
    let second = "     MOVE \"xyz\" TO K\n";
    let data = "     INVOKE D \"data\" RETURNING E\n";
    let cases = [
        (
            fixture.replace(second, &format!("{second}     MOVE \"two\" TO V\n")),
            format!("{start}not supported: \"do\" of a Dictionary of more than one entry whose data are not all the same, as it passes them in the order of the entries, {unseen}"),
        ),
        (
            fixture.replace(second, &format!("{second}     MOVE \"two\" TO V\n     INVOKE D \"atPut\" USING K V\n     INVOKE D \"display\"\n")),
            format!("{start}not supported: \"display\" of a Dictionary of entries which do not all show the same, as it shows them in the order of the entries, {unseen}"),
        ),
        (
            fixture.replace(data, "     INVOKE D \"displayKeysAndData\"\n"),
            format!("{passed}+0000000002\n001\nnot supported: \"displayKeysAndData\" of a Dictionary of entries which do not all show the same, as it shows them in the order of the entries, {unseen}"),
        ),
        (
            fixture.replace("USING O \"yes\"", "USING O \"once\""),
            format!("{passed}not supported: \"select\" of a Dictionary of more than one entry whose method \"once\" gave back 1 for some of them but not for all, as which entries the new dictionary holds depends on the order in which it passed them, {unseen}"),
        ),
        (
            fixture.replace(data, "     INVOKE D \"keyAtData\" USING V RETURNING K\n"),
            format!("{passed}+0000000002\n001\nnot supported: \"keyAtData\" of a Dictionary which holds V more than once, as which is the first occurrence depends on the order of its entries, {unseen}, and their keys are never the same"),
        ),
        (
            fixture.replace("     INVOKE D \"atPut\" USING K V\n     INVOKE D \"display\"\n", "     INVOKE Dictionary \"ofValues\" USING Association N RETURNING E\n     INVOKE E \"atPut\" USING O O\n     INVOKE E \"display\"\n"),
            "not supported: \"display\" of a Dictionary with a key or data which is not a CharacterArray, a ByteArray, cobolpicx data or null, which display themselves (clchar0k, clbyar0j, clpicx0f, clnill05)".to_string(),
        ),
    ];
    for (source, expected) in &cases {
        assert_ne!(source, &fixture);
        assert_eq!(outcome_in(&[source], Dialect::MicroFocus), *expected, "{source}");
    }
}

/// [MF] Items of the OBJECT-STORAGE of SELF passed to a method of another object of the same
/// class: "The values of the parameters referenced in the USING phrase of the INVOKE statement are
/// made available to the invoked method at the time the INVOKE statement is executed", BY
/// REFERENCE when no phrase is given (HRLHLHPDF90D), so the method gets the items of SELF, and
/// BY REFERENCE changes them. oo-object-storage-arguments-mf, which native code and Java run too.
#[test]
fn micro_focus_object_storage_passed_to_another_object() {
    let fixture = free_fixture("oo-object-storage-arguments-mf");
    assert_eq!(outcome_in(&[&fixture], Dialect::MicroFocus), "0011 0021\n0011 0021\n0021 0000\n");
}

/// [MF] "deepCopy" (clcoll0g, clseqn0a, cldyar0h) of a collection whose elements are written in
/// COBOL, which sends "copy" to each (collectn.cbl, sequence.cbl and dynarray.cbl of Personal
/// COBOL 1.1): the "copy" of the class of the element, or "copy" of Base, "a shallow copy of the
/// receiver" (clbase0d), of one without it; of a ValueSet "add" gets the copies
/// (oo-deep-copy-mf, which native code and Java run too). And what is refused: a "copy" which
/// gives back null, which the collection would hold, a class object, and an object with a
/// delegate, of which no page tells whether the copy of Base has it too.
#[test]
fn micro_focus_deep_copy_of_objects_written_in_cobol() {
    let fixture = free_fixture("oo-deep-copy-mf");
    assert_eq!(outcome_in(&[&fixture], Dialect::MicroFocus), "copy 0010\ncopy 0030\n0010\n0020\n0030\nother\n0020\n0025\ncopy 0040\n+0000000001\n");
    let sent = "which it sends \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1)";
    let plain = "     MOVE 20 TO K\n     INVOKE Plain \"new\" RETURNING A\n     INVOKE A \"setKey\" USING K\n";
    let cases = [
        (
            fixture.replace("     INVOKE Item \"new\" RETURNING R\n     INVOKE R \"setKey\" USING Key\n", "     SET R TO NULL\n"),
            "copy 0010\nnot supported: \"deepCopy\" of an OrderedCollection, to which \"copy\" of an object of item gives back null, which it adds to the copy (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1), as a collection holds no null element".to_string(),
        ),
        (
            fixture.replace(plain, "     INVOKE Plain \"new\" RETURNING A\n     INVOKE A \"class\" RETURNING A\n"),
            format!("copy 0010\nnot supported: \"deepCopy\" of an OrderedCollection with a class object, {sent}, as no page tells what \"copy\" of a class object makes"),
        ),
        (
            fixture.replace(plain, &format!("{plain}     INVOKE Plain \"new\" RETURNING B\n     INVOKE A \"setDelegate\" USING B\n")),
            format!("copy 0010\nnot supported: \"deepCopy\" of an OrderedCollection with an object which has a delegate, {sent}, as no page tells whether the copy has it too"),
        ),
    ];
    for (source, expected) in &cases {
        assert_ne!(source, &fixture);
        assert_eq!(&outcome_in(&[source], Dialect::MicroFocus), expected);
    }
}

/// [MF] "asSortedCollection" (clcoll07), "asDefaultSortedCollection" (clcoll10) and
/// "asSortedCollectionWithSort" (clcoll13), by the sort methods of a SortedCollection; "deepCopy"
/// (clcoll0g, clseqn0a, cldyar0h), which copies CharacterArrays, Bags, ValueSets, IdentitySets
/// and Filenames, and of a SortedCollection makes an OrderedCollection (clsrtd0d);
/// "deepFinalizeWithDepth" (clcoll0m, clbagg0e), which sends "finalize" to the elements and then
/// to the collection, within lnkDepth levels (oo-collection-deep-mf, which native code and Java
/// run too), with "copy" and "basicCopy" of a CharacterArray, "Copy" of chararry.cbl of Personal
/// COBOL 1.1, which invokes "basicCopy" of Base (clbase0d, clbase03); and what of them is
/// refused, with "displayKeysAndData" (clcoll0j) and "copy" of a ByteArray, of which there is no
/// source.
#[test]
fn micro_focus_whole_collections() {
    let keys = |all: &[&str]| -> String { all.iter().map(|k| format!("{k}\n")).collect() };
    let expected = keys(&["0010", "0020", "0030", "0010", "0015", "0020", "0030", "0040", "0030", "0010"])
        + &displayed(&[2, 6, 8])
        + "(apple mango ).\nfresh\n001\nfresh\nmango.\n(apple pear fig ).\n(kiwi apple pear fig ).\n"
        + "finalize 0001\nnull\n0002\nfinalize 0003\nfinalize 0004\nfinalize 0005\nnull\n"
        + "a method is invoked on C, which refers to an object which \"finalize\" destroyed";
    assert_eq!(outcome_in(&[&free_fixture("oo-collection-deep-mf")], Dialect::MicroFocus), expected);
    let ordered = values_of("D", "OrderedCollection", &[5, 7]);
    let sorted = values_of("D", "SortedCollection", &[5]);
    let apple = "MOVE \"apple\" TO W\nINVOKE CharacterArray \"withLengthValue\" USING L W RETURNING T\n";
    let refusals = [
        // "Display the keys and the values of this collection on the screen" (clcoll0j), each
        // index by "display" of COBOLComp5, which no page tells.
        (format!("{ordered}INVOKE D \"displayKeysAndData\""), "not supported: \"displayKeysAndData\" of an OrderedCollection, as Collection displays each index with \"display\" of COBOLComp5 (collectn.cbl of Personal COBOL 1.1), which comp5.cbl does not have, so that of Base would display data, which no page tells".to_string()),
        // "deepCopy" sends "copy" to an Array (clcoll0g).
        ("INVOKE OrderedCollection \"ofReferences\" USING N RETURNING D\nINVOKE Array \"ofValues\" USING COBOLComp5 N RETURNING T\nINVOKE D \"add\" USING T\nINVOKE D \"deepCopy\" RETURNING S".to_string(), "not supported: \"deepCopy\" of an OrderedCollection with an Array, which it sends \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1), as of the class library it copies only CharacterArrays, Bags, ValueSets, IdentitySets and Filenames, whose \"copy\" the class library has".to_string()),
        // "of the same species" (cldyar0h, clsrtd0d), or a "copy" (dynarray.cbl).
        (format!("{sorted}INVOKE D \"deepCopy\" RETURNING S"), "not supported: \"deepCopy\" of a SortedCollection \"ofValues\", as its page tells of a new collection of the same species, an OrderedCollection (cldyar0h, clsrtd0d), but dynarray.cbl of Personal COBOL 1.1 gives back a \"copy\" of it, a SortedCollection".to_string()),
        (format!("{sorted}MOVE 3 TO E\nINVOKE D \"addNoSort\" USING E\nINVOKE D \"deepCopy\" RETURNING S"), unsettled("UOO001", "\"deepCopy\" of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)").to_string()),
        // "going down lnkDepth levels" (clcoll0m), of a Bag "up to a depth lnkDepth" (clbagg0e).
        (format!("{ordered}MOVE 0 TO U\nINVOKE D \"deepFinalizeWithDepth\" USING U RETURNING S"), "not supported: \"deepFinalizeWithDepth\" with lnkDepth 0, as its page tells what 1 and 2 do, going down lnkDepth levels (clcoll0m)".to_string()),
        (format!("INVOKE Bag \"ofReferences\" USING N RETURNING B\n{apple}INVOKE B \"add\" USING T\nINVOKE B \"add\" USING T\nMOVE 1 TO U\nINVOKE B \"deepFinalizeWithDepth\" USING U RETURNING S"), "not supported: \"deepFinalizeWithDepth\" of a Bag, which would send \"finalize\" twice to a CharacterArray, which it holds more than once, as its page tells that it destroys the elements and not that it destroys one again (clcoll0m)".to_string()),
        // The sort method gets object references (opfwcl, rhclex05).
        (format!("{ordered}INVOKE D \"asSortedCollectionWithSort\" USING D W RETURNING S"), "not supported: \"asSortedCollectionWithSort\" of an OrderedCollection \"ofValues\", as the sort method gets object references (opfwcl, rhclex05) and no page tells what it gets for intrinsic data".to_string()),
        ("INVOKE Array \"ofValues\" USING COBOLComp5 N RETURNING T\nINVOKE T \"asSortedCollection\" RETURNING S".to_string(), unsettled("UOO026", "not supported: \"asSortedCollection\" of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds").to_string()),
    ];
    for (statements, expected) in &refusals {
        assert_eq!(mf_collections(statements), *expected, "{statements}");
    }
    // ByteArray, of which Personal COBOL 1.1 has no source, may have a "copy" of its own.
    let bytes = "MOVE \"ab\" TO X\nMOVE 2 TO L\nINVOKE ByteArray \"withLengthValue\" USING L X RETURNING S\nINVOKE S \"copy\" RETURNING T";
    assert_eq!(mf_strings(bytes), "not supported: the method \"copy\" of a ByteArray of the class library");
}

/// [MF] A program with Dictionary and keys of the class Account written in COBOL, with an "id" and
/// what `methods` gives it of "hash" and "equal": K1 of the id 1, K3 another object of the id 1,
/// K4 of the id 17 and K2 of the id 4, and N of 3.
fn keyed(methods: &str, statements: &str) -> String {
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Association IS CLASS \"associtn\"\n    \
         Dictionary IS CLASS \"dictinry\"\n    IdentityDictionary IS CLASS \"idictnry\"\n    CharacterArray IS CLASS \"chararry\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n01 E OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n\
         01 K1 OBJECT REFERENCE.\n01 K2 OBJECT REFERENCE.\n01 K3 OBJECT REFERENCE.\n01 K4 OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n\
         01 N PIC S9(9) COMP-5 VALUE 3.\n01 V PIC S9(9) COMP-5.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n01 X PIC X(3) VALUE \"abc\".\n\
         PROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING K1\n    MOVE 1 TO V\n    INVOKE K1 \"setId\" USING V\n    \
         INVOKE Account \"new\" RETURNING K3\n    INVOKE K3 \"setId\" USING V\n    INVOKE Account \"new\" RETURNING K4\n    MOVE 17 TO V\n    \
         INVOKE K4 \"setId\" USING V\n    INVOKE Account \"new\" RETURNING K2\n    MOVE 4 TO V\n    INVOKE K2 \"setId\" USING V\n{statements}\n    STOP RUN.\n"
    );
    let object = format!(
        "OBJECT-STORAGE SECTION.\n01 Num PIC S9(9) COMP-5 VALUE 0.\n01 Shown PIC 99.\n01 Other PIC 99.\n{}{}{methods}",
        mf_method("setId", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " USING L", "MOVE L TO Num"),
        mf_method("id", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " RETURNING L", "MOVE Num TO L")
    );
    outcome_in(&[&client, &mf_class("Account INHERITS FROM Base", "", "", &object)], Dialect::MicroFocus)
}

/// [MF] "hash" of Account, which gives its id back, and "equal", which compares the ids, and
/// display what they are sent.
fn hash_and_equal() -> String {
    let hash = mf_method("hash", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " RETURNING L", "MOVE Num TO Shown\nDISPLAY \"hash \" Shown\nMOVE Num TO L");
    let equal = mf_method(
        "equal",
        "LOCAL-STORAGE SECTION.\n01 T PIC S9(9) COMP-5.\nLINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R PIC X COMP-5.",
        " USING O RETURNING R",
        "INVOKE O \"id\" RETURNING T\nMOVE Num TO Shown\nMOVE T TO Other\nDISPLAY \"equal \" Shown \" \" Other\nIF T = Num MOVE 1 TO R ELSE MOVE 0 TO R END-IF",
    );
    hash + &equal
}

#[test]
fn micro_focus_dictionary_keys_with_equal_and_hash() {
    // Keys of a Dictionary with an "equal" and a "hash" written in COBOL, which the class library
    // sends as dictinry.cbl and valueset.cbl of Personal COBOL for Windows 1.1 do, where the pages
    // do not tell: "findKey" sends "hash" to the key (clbase0x), starts at its remainder by the
    // capacity, of lnkSize (cldict0u), and sends "equal" (clbase0t) to the key in each place with
    // the key, until one says true or a place is empty; "atPut" (cldict07) grows the dictionary
    // first when seven tenths of the capacity is not more than its size, to (3 + 5) * 2 places,
    // and adds the entries again in the order of their places, "equalbyLengthValue" of Association
    // sending "equal" to the key which it adds; "at" (cldict05), "includesKey" (cldict0j), and
    // "removeKey" (cldict0z), whose "fixCollisionsFrom" puts K4 in the place of K1.
    let values = "INVOKE Dictionary \"ofValues\" USING Association N RETURNING D\n\
                  INVOKE D \"atPut\" USING K1 K1\nINVOKE D \"atPut\" USING K4 K4\nINVOKE D \"atPut\" USING K2 K2\n\
                  INVOKE D \"at\" USING K3 RETURNING P\nIF P = K1 DISPLAY \"K1\" END-IF\nINVOKE D \"removeKey\" USING K1\n\
                  INVOKE D \"includesKey\" USING K4 RETURNING R\nDISPLAY R\nINVOKE D \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(
        keyed(&hash_and_equal(), values),
        "hash 01\nhash 17\nhash 01\nhash 17\nequal 17 01\nhash 04\nhash 01\nequal 01 01\nK1\nhash 01\nequal 01 01\nhash 17\nhash 17\nequal 17 17\n001\n+0000000002\n"
    );
    // Of one "ofAssociations" (cldict0r), "add" (cldict01) of an association looks for it as for
    // its key, and "grow" (cldict14) sends "equal" of the association in the place, and so of its
    // key (associtn.cbl, intrnsic.cbl), with the one which it adds; "includesAssociation"
    // (cldict0p), "associationAt" (cldict02) and "removeAssociation" (cldict0y).
    let associations = "INVOKE Dictionary \"ofAssociations\" USING Association N RETURNING D\n\
                        INVOKE Association \"key\" USING K1 RETURNING A\nINVOKE D \"add\" USING A\n\
                        INVOKE Association \"key\" USING K4 RETURNING B\nINVOKE D \"add\" USING B\nINVOKE D \"grow\"\n\
                        INVOKE D \"includesAssociation\" USING A RETURNING R\nDISPLAY R\n\
                        INVOKE D \"associationAt\" USING K3 RETURNING P\nIF P = A DISPLAY \"A\" END-IF\nINVOKE D \"removeAssociation\" USING B\n\
                        INVOKE D \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(
        keyed(&hash_and_equal(), associations),
        "hash 01\nhash 17\nhash 01\nhash 17\nequal 01 17\nhash 01\nequal 01 01\n001\nhash 01\nequal 01 01\nA\nhash 17\nequal 01 17\nequal 17 17\n+0000000001\n"
    );
    // An IdentityDictionary sends neither: it compares the object references (clidic00;
    // idictnry.cbl).
    let identity = "INVOKE IdentityDictionary \"ofValues\" USING Association N RETURNING D\nINVOKE D \"atPut\" USING K1 K1\n\
                    INVOKE D \"includesKey\" USING K3 RETURNING R\nDISPLAY R";
    assert_eq!(keyed(&hash_and_equal(), identity), "000\n");
    // What the pages do not tell.
    let only_equal = mf_method("equal", "LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R PIC X COMP-5.", " USING O RETURNING R", "MOVE 1 TO R");
    assert_eq!(
        keyed(&only_equal, "INVOKE Dictionary \"ofValues\" USING Association N RETURNING D\nINVOKE D \"atPut\" USING K1 K1"),
        "not supported: \"atPut\" of a Dictionary with an object of account, which has an \"equal\" of its own but not a \"hash\": that of Base is the object handle (base.cbl), and so which keys \"findKey\" sends \"equal\" to depends on places which no page tells"
    );
    let negative = "INVOKE Dictionary \"ofValues\" USING Association N RETURNING D\nMOVE -1 TO V\nINVOKE K1 \"setId\" USING V\nINVOKE D \"atPut\" USING K1 K1";
    assert_eq!(
        keyed(&hash_and_equal(), negative),
        "hash 01\nnot supported: \"hash\" of an object of account gave back -1 to a Dictionary, whose remainder by the capacity, plus 1, is the place where dictinry.cbl looks, which is then not in the table, as no page tells what it does then"
    );
    let two = mf_method("equal", "LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R PIC X COMP-5.", " USING O RETURNING R", "MOVE 2 TO R");
    let hash = mf_method("hash", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " RETURNING L", "MOVE Num TO L");
    assert_eq!(
        keyed(&(hash.clone() + &two), "INVOKE Dictionary \"ofValues\" USING Association N RETURNING D\nINVOKE D \"atPut\" USING K1 K1\nINVOKE D \"includesKey\" USING K3 RETURNING R"),
        "not supported: \"equal\" gave back 2 to a Dictionary, which takes 1 or 0 in PIC X COMP-5, as no page tells what it does with another value"
    );
    let mixed = "INVOKE Dictionary \"ofValues\" USING Association N RETURNING D\nINVOKE D \"atPut\" USING K1 K1\n\
                 INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE D \"atPut\" USING S S";
    assert_eq!(
        keyed(&hash_and_equal(), mixed),
        "hash 01\nnot supported: \"atPut\" of a Dictionary with an object of chararry, which has no \"hash\" written in COBOL, where it holds a key of account, which has an \"equal\" of its own: which keys \"findKey\" sends \"equal\" to depends on the place where it starts, of a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells"
    );
    // "setkey" (classn0r) of an association which it holds leaves it in its place, where "findKey"
    // finds it by the new key only if it starts there or before it (associtn.cbl): K2 of the id 4
    // starts where K1 is.
    let set = "INVOKE Dictionary \"ofAssociations\" USING Association N RETURNING D\nINVOKE Association \"key\" USING K1 RETURNING A\nINVOKE D \"add\" USING A\n\
               INVOKE A \"setkey\" USING K2\nINVOKE D \"includesKey\" USING K2 RETURNING R\nDISPLAY R";
    assert_eq!(keyed(&hash_and_equal(), set), "hash 01\nhash 04\nequal 04 04\n001\n");
    let unknown = "INVOKE Dictionary \"ofAssociations\" USING Association N RETURNING D\nINVOKE Association \"key\" USING K1 RETURNING A\nINVOKE D \"add\" USING A\n\
                   INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE A \"setkey\" USING S";
    assert_eq!(
        keyed(&hash_and_equal(), unknown),
        unsettled("UOO031", "hash 01\nnot supported: \"setkey\" of an Association which a Dictionary \"ofAssociations\" holds with a new key whose \"hash\" is not known, by which \"findKey\" would look for it, as that of Base is the object handle, which no page tells")
    );
    let plain = "INVOKE Dictionary \"ofAssociations\" USING Association N RETURNING D\nINVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\n\
                 INVOKE Association \"key\" USING S RETURNING A\nINVOKE D \"add\" USING A\nINVOKE A \"setkey\" USING K1";
    assert_eq!(
        keyed(&hash_and_equal(), plain),
        unsettled("UOO030", "not supported: \"setkey\" of an Association which a Dictionary \"ofAssociations\" holds, which then finds it by its new key in the place of the old one, which is not known, as the dictionary holds keys of a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells")
    );
    let identity = "INVOKE IdentityDictionary \"ofAssociations\" USING Association N RETURNING D\nINVOKE Association \"key\" USING K1 RETURNING A\nINVOKE D \"add\" USING A\n\
                    INVOKE A \"setkey\" USING K2";
    assert_eq!(
        keyed(&hash_and_equal(), identity),
        "not supported: \"setkey\" of an Association which an IdentityDictionary \"ofAssociations\" holds, which then finds it by its new key in the place of the old one, of a hash which idictnry.cbl makes of the object handle or of the bytes of the key, for which the places are not kept"
    );
    let wrong_hash = mf_method("hash", "LINKAGE SECTION.\n01 L PIC X(4).", " RETURNING L", "MOVE \"abcd\" TO L");
    assert_eq!(
        keyed(&wrong_hash, "INVOKE Dictionary \"ofValues\" USING Association N RETURNING D\nINVOKE D \"atPut\" USING K1 K1"),
        "\"hash\" of an object of account gives back L, but a Dictionary takes a number in PIC S9(9) COMP-5"
    );
}

#[test]
fn micro_focus_association_new_key_in_a_dictionary() {
    // "setkey" and "setValue" (classn0r, classn0s) of an association which a Dictionary
    // "ofAssociations" (cldict0r) holds move the new key into it (associtn.cbl), which stays in its
    // place: "findKey" finds it by its new key only if it starts there or before it, by the
    // "hash" of cobolpicx (clpicx0i; see `hash_of`), of "abc" and "zzz" in the last of three
    // places, of "xyz" in the second, which is empty (cldict0j, cldict05).
    let set = "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nMOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\n\
               INVOKE E \"add\" USING A\nMOVE \"xyz\" TO K\nINVOKE A \"setkey\" USING K\nINVOKE E \"includesKey\" USING K RETURNING R\nDISPLAY R\n\
               MOVE \"zzz\" TO K\nINVOKE A \"setkey\" USING K\nINVOKE E \"includesKey\" USING K RETURNING R\nDISPLAY R\n\
               MOVE \"pqr\" TO GK\nMOVE 7 TO GV\nINVOKE A \"setValue\" USING G\nMOVE \"pqr\" TO K\nINVOKE E \"at\" USING K RETURNING V\nDISPLAY V";
    assert_eq!(outcome_in(&[&dictionaries(set)], Dialect::MicroFocus), "000\n001\n+0000000007\n");
    let identity = "INVOKE IdentityDictionary \"ofAssociations\" USING C N RETURNING E\nMOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\n\
                    INVOKE E \"add\" USING A\nMOVE \"pqr\" TO GK\nMOVE 7 TO GV\nINVOKE A \"setValue\" USING G";
    assert_eq!(
        outcome_in(&[&dictionaries(identity)], Dialect::MicroFocus),
        "not supported: \"setValue\" of an Association which an IdentityDictionary \"ofAssociations\" holds, which then finds it by its new key in the place of the old one, of a hash which idictnry.cbl makes of the object handle or of the bytes of the key, for which the places are not kept"
    );
}

/// [MF] A program with collections of instances of Account, as of `keyed`: K1 of the id 1, K3
/// another object of the id 1, K4 of the id 17 and K2 of the id 4, and N of 3; Account has the
/// methods "hash" and "equal" of `hash_and_equal`.
fn held(statements: &str) -> String {
    held_with(&hash_and_equal(), statements)
}

/// [MF] `held` with these methods of Account instead of "hash" and "equal".
fn held_with(methods: &str, statements: &str) -> String {
    let client = format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Association IS CLASS \"associtn\"\n    \
         OrderedCollection IS CLASS \"ordrdcll\"\n    Array IS CLASS \"array\"\n    Bag IS CLASS \"bag\"\n    ValueSet IS CLASS \"valueset\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n\
         01 K1 OBJECT REFERENCE.\n01 K2 OBJECT REFERENCE.\n01 K3 OBJECT REFERENCE.\n01 K4 OBJECT REFERENCE.\n\
         01 N PIC S9(9) COMP-5 VALUE 3.\n01 V PIC S9(9) COMP-5.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n01 W PIC 99.\n\
         PROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING K1\n    MOVE 1 TO V\n    INVOKE K1 \"setId\" USING V\n    \
         INVOKE Account \"new\" RETURNING K3\n    INVOKE K3 \"setId\" USING V\n    INVOKE Account \"new\" RETURNING K4\n    MOVE 17 TO V\n    \
         INVOKE K4 \"setId\" USING V\n    INVOKE Account \"new\" RETURNING K2\n    MOVE 4 TO V\n    INVOKE K2 \"setId\" USING V\n{statements}\n    STOP RUN.\n"
    );
    let object = format!(
        "OBJECT-STORAGE SECTION.\n01 Num PIC S9(9) COMP-5 VALUE 0.\n01 Shown PIC 99.\n01 Other PIC 99.\n{}{}{}",
        mf_method("setId", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " USING L", "MOVE L TO Num"),
        mf_method("id", "LINKAGE SECTION.\n01 L PIC S9(9) COMP-5.", " RETURNING L", "MOVE Num TO L"),
        methods
    );
    outcome_in(&[&client, &mf_class("Account INHERITS FROM Base", "", "", &object)], Dialect::MicroFocus)
}

#[test]
fn micro_focus_collections_send_equal() {
    // A collection "sends one object the "equal" message, passing it the other as a parameter"
    // (OO Programming with Object COBOL, 7.1), "equal" of the class of the object if it has one
    // (clbase0t), as "isat" of collectn.cbl and dynarray.cbl of Personal COBOL for Windows 1.1
    // does: "invoke anelement2 as object "equal" using anelement", to the element which it holds,
    // with the one which it is given. "hash" (clbase0x) is not sent: these do not hash. Each
    // method sends it as many times, and in the order, of its source: "includes" (clcoll0p) from
    // the first until one is true (collectn.cbl); "occurrencesOf" (clseqn0r) to each, by
    // "firstIndexOf" after each one found (sequence.cbl); "lastIndexOf" (clseqn0p) from the last
    // backwards until one is true; "remove" (cldyar0l) by "firstIndexOf" from the first.
    let ordered = "INVOKE OrderedCollection \"ofReferences\" USING N RETURNING S\n\
                   INVOKE S \"add\" USING K4\nINVOKE S \"add\" USING K1\nINVOKE S \"add\" USING K2\n\
                   INVOKE S \"includes\" USING K3 RETURNING R\nDISPLAY R\n\
                   INVOKE S \"occurrencesOf\" USING K3 RETURNING V\nMOVE V TO W\nDISPLAY W\n\
                   MOVE 1 TO V\nMOVE 3 TO L\nINVOKE S \"lastIndexOf\" USING K3 V L RETURNING V\nMOVE V TO W\nDISPLAY W\n\
                   INVOKE S \"remove\" USING K3\nINVOKE S \"size\" RETURNING V\nMOVE V TO W\nDISPLAY W\n\
                   INVOKE S \"includes\" USING K3 RETURNING R\nDISPLAY R";
    assert_eq!(
        held(ordered),
        "equal 17 01\nequal 01 01\n001\n\
         equal 17 01\nequal 01 01\nequal 04 01\n01\n\
         equal 04 01\nequal 01 01\n02\n\
         equal 17 01\nequal 01 01\n02\n\
         equal 17 01\nequal 04 01\n000\n"
    );
    // An Array the same, by "isat" of collectn.cbl and "includes" of sequence.cbl, which it
    // inherits (clarry00).
    let array = "INVOKE Array \"ofReferences\" USING N RETURNING S\n\
                 MOVE 1 TO V\nINVOKE S \"atPut\" USING V K2\nMOVE 2 TO V\nINVOKE S \"atPut\" USING V K3\nMOVE 3 TO V\nINVOKE S \"atPut\" USING V K4\n\
                 INVOKE S \"includes\" USING K1 RETURNING R\nDISPLAY R";
    assert_eq!(held(array), "equal 04 01\nequal 01 01\n001\n");
    // An Association whose key is an object sends it "equal" with the other (associtn.cbl).
    let association = "INVOKE Association \"key\" USING K1 RETURNING A\nMOVE 4 TO V\n\
                       INVOKE A \"equalbyLengthValue\" USING V K3 RETURNING R\nDISPLAY R";
    assert_eq!(held(association), "equal 01 01\n001\n");
    // A ValueSet "tests for duplicates by sending elements the "equal" message" (clvalu00), as
    // "findElement" of valueset.cbl: "hash" (clbase0x) to the element looked for, whose remainder
    // by the capacity, plus 1, is the place where it starts, then "equal" (clbase0t) to the
    // elements in the places which it probes, until one says true or a place is empty; "add"
    // grows it first when seven tenths of the capacity is not more than its size, to
    // (capacity + 5) * 2 places, adding its elements again in the order of their places; "remove"
    // clears the place and "fixCollisionsFrom" puts the elements after it in their places again.
    // Of 3 places: K4 (17) is at place 3 and K1 (1) at place 2; adding K3 grows it to 16 places,
    // where K1 is at 2, K4 starts at 2 and goes on to 3, and K3 is K1; K2 (4) is at 5.
    let set = "INVOKE ValueSet \"ofReferences\" USING N RETURNING S\n\
               INVOKE S \"add\" USING K4\nINVOKE S \"add\" USING K1\nINVOKE S \"add\" USING K3\n\
               INVOKE S \"includes\" USING K3 RETURNING R\nDISPLAY R\nINVOKE S \"size\" RETURNING L\nDISPLAY L\n\
               INVOKE S \"add\" USING K2\nINVOKE S \"remove\" USING K3\n\
               INVOKE S \"includes\" USING K1 RETURNING R\nDISPLAY R\nINVOKE S \"size\" RETURNING L\nDISPLAY L\n\
               INVOKE S \"includes\" USING K2 RETURNING R\nDISPLAY R";
    assert_eq!(
        held(set),
        "hash 17\nhash 01\nhash 01\nhash 17\nequal 01 17\nhash 01\nequal 01 01\n\
         hash 01\nequal 01 01\n001\n+0000000002\nhash 04\n\
         hash 01\nequal 01 01\nhash 17\n\
         hash 01\nequal 17 01\n000\n+0000000002\nhash 04\nequal 04 04\n001\n"
    );
    // A Bag keeps its elements in a Dictionary of the elements and their counts (bag.cbl): "add"
    // asks "includesKey" and, of a new element, adds it, which looks for it again; "occurrencesOf"
    // asks "includesKey" and then "at", which looks for it again; "remove" asks "includesKey",
    // "associationAt" and, of the last one, "removeAssociation".
    let bag = "INVOKE Bag \"ofReferences\" USING N RETURNING S\n\
               INVOKE S \"add\" USING K4\nINVOKE S \"add\" USING K1\n\
               INVOKE S \"add\" USING K3\nINVOKE S \"occurrencesOf\" USING K3 RETURNING L\nDISPLAY L\n\
               INVOKE S \"size\" RETURNING L\nDISPLAY L\nINVOKE S \"remove\" USING K3\n\
               INVOKE S \"includes\" USING K3 RETURNING R\nDISPLAY R\nINVOKE S \"size\" RETURNING L\nDISPLAY L\n\
               INVOKE S \"add\" USING K2\nINVOKE S \"size\" RETURNING L\nDISPLAY L\n\
               INVOKE S \"remove\" USING K3\nINVOKE S \"includes\" USING K3 RETURNING R\nDISPLAY R\n\
               INVOKE S \"size\" RETURNING L\nDISPLAY L";
    assert_eq!(
        held(bag),
        "hash 17\nhash 17\nhash 01\nhash 01\n\
         hash 01\nequal 01 01\nhash 01\nequal 01 01\n\
         hash 01\nequal 01 01\nhash 01\nequal 01 01\n+0000000002\n+0000000003\n\
         hash 01\nequal 01 01\nhash 01\nequal 01 01\n\
         hash 01\nequal 01 01\n001\n+0000000002\n\
         hash 04\nequal 01 04\nequal 17 04\nhash 01\nhash 17\nequal 01 17\nhash 04\n+0000000003\n\
         hash 01\nequal 01 01\nhash 01\nequal 01 01\nhash 01\nequal 01 01\nhash 17\n\
         hash 01\nequal 17 01\n000\n+0000000002\n"
    );
    // An element with an "equal" of its own but no "hash" has the "hash" of Base, the object
    // handle (base.cbl), by which the places of its "findElement" are not known: not executed.
    let only_equal = mf_method("equal", "LINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R PIC X COMP-5.", " USING O RETURNING R", "MOVE 1 TO R");
    assert_eq!(
        held_with(&only_equal, "INVOKE ValueSet \"ofReferences\" USING N RETURNING S\nINVOKE S \"add\" USING K1"),
        "not supported: \"add\" of a ValueSet with an object of account, which has an \"equal\" of its own but not a \"hash\": that of Base is the object handle (base.cbl), and so which keys \"findKey\" sends \"equal\" to depends on places which no page tells"
    );
}

/// INVOKE uses its arguments: "Arguments specified in an INVOKE statement must be passed BY VALUE"
/// ("BY VALUE phrase", p. 363 of the Language Reference of 6.4), so passing bytes which a shorter
/// record left undefined ("READ statement notes") is the error, as with CALL. The method changes
/// none of the caller's storage, so the marks stay after it.
#[test]
fn undefined_bytes_passed_by_invoke() {
    let folder = std::env::temp_dir().join(format!("cobaltite-objects-{}-undefined", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let client = |statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"Client\" RECURSIVE.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\nCLASS Account IS \"Account\".\n\
             INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '{}/f' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F RECORD VARYING FROM 1 TO 8 DEPENDING ON L.\n01 R.\n 05 R1 PIC X(4).\n 05 RN PIC S9(9) BINARY.\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n01 A USAGE OBJECT REFERENCE Account.\nPROCEDURE DIVISION.\n\
             OPEN OUTPUT F MOVE 'ABCD' TO R1 MOVE 4 TO L WRITE R CLOSE F OPEN INPUT F READ F\n\
             INVOKE Account \"createAccount\" USING BY VALUE 1 RETURNING A\n{statements}\n    STOP RUN.\nEND PROGRAM \"Client\".\n",
            folder.display()
        )
    };
    let undefined = cobaltite_ir::undefined::message("RN", "F");
    check(&[&client("INVOKE A \"credit\" USING BY VALUE RN\nDISPLAY 'NO'"), &account()], &undefined);
    check(
        &[&client("INVOKE A \"print\"\nDISPLAY R1 '|'\nDISPLAY RN"), &account()],
        &format!("Account 000001 balance        0\nABCD|\n{undefined}"),
    );
    std::fs::remove_dir_all(&folder).unwrap();
}

/// [MF] The points of the class library which no manual settles (`unspecified/objects.toml`, codes
/// UOO; docs/unspecified-behaviour.md): each but UOO134, the copy of an object with an open file (FILES-1548, 1549), is of Micro
/// Focus, records no value, and is refused at every level, with its search record, which names the pages of the class library reference of
/// Server Express 2.0 and 4.0 SP2 that are silent or call the result undefined (as clsrtd03,
/// clchar14, clbase04, clbase25, clflnm0d).
#[test]
fn micro_focus_class_library_points_are_refused_at_every_level() {
    use cobaltite_rules::unspecified::{registry, Decision, Level, Policy};
    let points: Vec<_> = registry().points().filter(|p| p.code.starts_with("UOO") && p.code != "UOO134").collect();
    assert_eq!(points.len(), 84);
    let of_copy = |level| matches!(registry().decide("UOO134", &Policy::all(level)), Decision::Accept { value: "closed", .. });
    assert_eq!(Level::ALL.map(of_copy), [false, false, true]);
    for p in points {
        assert_eq!(p.scope, "MF", "{}", p.code);
        assert!(p.values.is_empty() && p.measured.is_empty() && p.unguaranteed.is_none(), "{}: the class library executes no value", p.code);
        for level in Level::ALL {
            let Decision::Refuse(r) = registry().decide(&p.code, &Policy::all(level)) else { panic!("{} is accepted at {level}", p.code) };
            assert!(r.levels.is_empty() && r.text.contains(&p.searched) && r.text.ends_with("; no level accepts it"), "{}", r.text);
            assert!(r.text.starts_with(&format!("{} {}, {}: ", p.code, p.name, p.class)), "{}", r.text);
        }
    }
}

/// [MF] The class library asks the registry with the policy of the run unit, that of its first
/// program, as the characters of the run are: at each level the point is refused, and the text tells
/// why ("className" of a class object, UOO131: no page tells it, clbase07 and base.cbl of Personal
/// COBOL for Windows 1.1). The text of the place stays first; what the registry adds is in brackets.
#[test]
fn micro_focus_class_library_points_by_the_policy() {
    use cobaltite_rules::unspecified::{registry, Level, Policy};
    let sources = [mf_client(MF_DATA, "INVOKE Account \"className\" RETURNING B"), mf_account()];
    let sources: Vec<&str> = sources.iter().map(String::as_str).collect();
    let point = registry().point("UOO131").unwrap();
    let place = "not supported: the method \"className\" of Base of the class library, for a class object";
    for (level, why) in [
        (Level::Refuse, String::new()),
        (Level::Measured, "; measured was asked, but no source may be measured for MF".to_string()),
        (Level::Unguaranteed, "; unguaranteed was asked, but no choice is recorded".to_string()),
    ] {
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        rules.unspecified = Policy::all(level);
        let programs = lowered_by(&sources, Dialect::MicroFocus, std::sync::Arc::new(rules)).unwrap();
        let text = outcome_of(&programs, "");
        let added = format!(
            " (UOO131 unspecified.objects.class-name-of-class-object, unknown: className of a class object is not settled by the manuals (searched: {}){why}; no level accepts it)",
            point.searched
        );
        assert!(text.starts_with(place) && text.ends_with(&added), "{level}: {text}");
    }
}

/// [MF] The points of CharacterArray, ByteArray and Filename which no other test reaches, each at
/// its place: folding a byte which is not of ASCII (clbyar0a; UOO037), "asInternalFilename" with
/// one quote (clbyar05; UOO038), "getValueWithSize" beyond the characters (clchar0q; UOO069), "at"
/// into an item of more than one byte (clarry01; UOO070), "indexOfSubCollection" from 0
/// (clchar13; UOO071), "copyFromTo" from 2 to 1 (clchar0i; UOO072), "equal" of Filenames which
/// differ by spaces at the end (clflnm0a; UOO073), "exists" of a name the system tells nothing of
/// (clflnm0c; UOO125) and "setBasenameZ" with a point (clflnm0t; UOO126).
#[test]
fn micro_focus_text_points_at_their_places() {
    let c = |to: &str, text: &str| made(to, "CharacterArray", text);
    let cases: Vec<(&str, String, &str)> = vec![
        ("UOO037", "MOVE \"a\" TO X\nMOVE HIGH-VALUE TO X(2:1)\nMOVE 2 TO N\nINVOKE ByteArray \"withLengthValue\" USING N X RETURNING S\nINVOKE S \"asUppercase\" RETURNING T".into(), "not supported: \"asUppercase\" of "),
        ("UOO038", "MOVE '\"ab' TO X\nMOVE 3 TO N\nINVOKE ByteArray \"withLengthValue\" USING N X RETURNING S\nINVOKE S \"asInternalFilename\" RETURNING T".into(), "not supported: \"asInternalFilename\" of "),
        ("UOO069", format!("{}MOVE 5 TO K\nINVOKE S \"getValueWithSize\" USING K RETURNING G", c("S", "abc")), "not supported: \"getValueWithSize\" of 5 bytes of "),
        ("UOO070", format!("{}MOVE 1 TO N\nINVOKE S \"at\" USING N RETURNING G", c("S", "abc")), "not supported: \"at\" of "),
        ("UOO071", format!("{}{}MOVE 0 TO L\nINVOKE S \"indexOfSubCollection\" USING T L RETURNING H", c("S", "abc"), c("T", "b")), "not supported: \"indexOfSubCollection\" of "),
        ("UOO072", format!("{}MOVE 2 TO L\nMOVE 1 TO H\nINVOKE S \"copyFromTo\" USING L H RETURNING T", c("S", "abc")), "not supported: \"copyFromTo\" of "),
        (
            "UOO073",
            "MOVE \"ab\" TO X\nMOVE 2 TO N\nINVOKE Filename \"withLengthValue\" USING N X RETURNING S\nMOVE 3 TO N\nINVOKE Filename \"withLengthValue\" USING N X RETURNING T\nINVOKE S \"equal\" USING T RETURNING R".into(),
            "not supported: \"equal\" of Filenames of 2 and 3 characters",
        ),
        // Below a file on UNIX; a name which Windows does not have.
        ("UOO125", format!("MOVE \"Cargo.toml{}x\" TO X\nMOVE 12 TO N\nINVOKE Filename \"withLengthValue\" USING N X RETURNING S\nINVOKE S \"exists\" RETURNING R", if cfg!(windows) { '|' } else { '/' }), "not supported: \"exists\" of a Filename whose file"),
        (
            "UOO126",
            "MOVE \"c:\\dos\\fred.txt\" TO Y\nMOVE 15 TO N\nINVOKE Filename \"withLengthValue\" USING N Y RETURNING S\nMOVE \"a.b\" TO X\nMOVE LOW-VALUE TO X(4:1)\nINVOKE S \"setBasenameZ\" USING X".into(),
            "not supported: \"setBasenameZ\" with a part",
        ),
    ];
    for (code, statements, place) in cases {
        reached(&mf_strings(&statements), code, place);
    }
}

/// [MF] The points of the collections which no other test reaches, each at its place: "concat" with
/// a collection of other intrinsic data (clcoll00, clseqn00; UOO083), "isCompatible" with a CharacterArray
/// (clcoll0r; UOO099), "capacity" and "clear" after it grew (cldyar08, cldyar09; UOO108), "withAll"
/// of a CharacterArray (clcoll07, clcoll10, clcoll13; UOO028), and "minus" of an IdentitySet with a ValueSet (clvalu0a;
/// UOO114).
#[test]
fn micro_focus_collection_points_at_their_places() {
    let one = values_of("D", "OrderedCollection", &[5]);
    let grown = values_of("D", "OrderedCollection", &[1, 2, 3, 4, 5]);
    let text = "MOVE \"ab\" TO W\nINVOKE CharacterArray \"withLengthValue\" USING L W RETURNING T\n";
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "UOO083",
            format!("{one}MOVE 3 TO F\nINVOKE cobolpicx \"newClass\" USING F RETURNING C\nINVOKE OrderedCollection \"ofValues\" USING C N RETURNING B\nINVOKE D \"concat\" USING B RETURNING S"),
            "not supported: \"concat\" of ",
        ),
        ("UOO099", format!("{one}{text}INVOKE D \"isCompatible\" USING T RETURNING R"), "not supported: \"isCompatible\" of "),
        ("UOO108", format!("{grown}INVOKE D \"capacity\" RETURNING K"), "not supported: \"capacity\" of "),
        ("UOO108", format!("{grown}INVOKE D \"clear\""), "not supported: \"clear\" of "),
        ("UOO028", format!("{text}INVOKE Bag \"withAll\" USING T RETURNING S"), "not supported: \"withAll\" of "),
    ];
    for (code, statements, place) in cases {
        reached(&mf_collections(&statements), code, place);
    }
    let minus = "INVOKE ValueSet \"ofReferences\" USING I RETURNING D\nINVOKE IdentitySet \"ofReferences\" USING I RETURNING U\nINVOKE U \"minus\" USING D RETURNING A";
    reached(&mf_characters(minus), "UOO114", "not supported: \"minus\" of ");
}

/// [MF] "className", "description" and "display" of an object whose class has another name in
/// CLASS-ID than its file (clbase06, clbase0j, 17.4.1, 11.2): which the class library takes, the
/// manual does not tell (UOO006).
#[test]
fn micro_focus_class_name_and_file_name_differ() {
    let greeter = mf_class_of("Greeter INHERITS FROM Base", "Greeter", &[("Greeter", "grt"), ("Base", "base")], "", "");
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"grt\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\n\
             PROCEDURE DIVISION.\n    INVOKE Greeter \"new\" RETURNING G\n{statements}\n    STOP RUN.\n"
        )
    };
    for statements in ["INVOKE G \"className\" RETURNING R", "INVOKE G \"description\" RETURNING R", "INVOKE G \"display\""] {
        let got = outcome_in(&[&client(statements), &greeter], Dialect::MicroFocus);
        reached(&got, "UOO006", "not supported: ");
        assert!(got.contains("whose file is \"grt\""), "{got}");
    }
}

/// [MF] "duplicatesNotOK" of Base, whose page does not tell which exception it raises (clbase0r;
/// UOO044).
#[test]
fn micro_focus_duplicates_not_ok_at_its_place() {
    let sources = [mf_client(MF_DATA, "INVOKE Account \"new\" RETURNING A\nINVOKE A \"duplicatesNotOK\""), mf_account()];
    let sources: Vec<&str> = sources.iter().map(String::as_str).collect();
    reached(&outcome_in(&sources, Dialect::MicroFocus), "UOO044", "not supported: the method \"duplicatesNotOK\" of ");
}

/// [MF] An object which RETURNING of an INVOKE or a CALL gives a reference for objects of a class has to be of that class, or
/// of one which inherits from it, as with SET (OBJECT REFERENCE, HRLHLHPDF620S008): else the run ends there, before the
/// statements of NOT ON EXCEPTION. NULL and an object of a class which inherits from it are taken, and a class of the class
/// library, which is not among the sources, is not checked.
#[test]
fn micro_focus_returned_object_is_of_the_class_of_the_reference_hrlhlhpdf620s008() {
    let animal = mf_class_of("Animal INHERITS FROM Base", "Animal", &[("Animal", "animal"), ("Base", "base")], "", "");
    let dog = mf_class_of("Dog INHERITS FROM Animal", "Dog", &[("Dog", "dog"), ("Animal", "animal")], "", "");
    let classes = "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Dog IS CLASS \"dog\"\n    entryCallback IS CLASS \"entrycll\".\n";
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Zoo.\n{classes}DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE Animal.\n01 D OBJECT REFERENCE Dog.\n\
             01 E OBJECT REFERENCE entryCallback.\n01 U OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    DISPLAY \"start\"\n    {statements}\n    STOP RUN.\n"
        )
    };
    let maker = |name: &str, statement: &str| {
        format!("PROGRAM-ID. {name}.\n{classes}DATA DIVISION.\nLINKAGE SECTION.\n01 L OBJECT REFERENCE.\nPROCEDURE DIVISION RETURNING L.\n    {statement}\n    GOBACK.\n")
    };
    let makers = [maker("MAKEA", "INVOKE Animal \"new\" RETURNING L"), maker("MAKED", "INVOKE Dog \"new\" RETURNING L"), maker("MAKEN", "SET L TO NULL")];
    let run = |statements: &str| {
        let client = client(statements);
        outcome_in(&[&client, &makers[0], &makers[1], &makers[2], &animal, &dog], Dialect::MicroFocus)
    };
    let after = "NOT ON EXCEPTION DISPLAY \"not on\" END-CALL";
    for statements in [
        "INVOKE Animal \"new\" RETURNING D DISPLAY \"no\"".to_string(),
        "CALL \"MAKEA\" RETURNING D DISPLAY \"no\"".to_string(),
        format!("CALL \"MAKEA\" RETURNING D ON EXCEPTION DISPLAY \"no\" {after} DISPLAY \"no\""),
    ] {
        let got = run(&statements);
        assert!(got.to_uppercase().ends_with("START\nD CANNOT REFER TO AN OBJECT OF ANIMAL, WHICH IS NOT DOG AND DOES NOT INHERIT FROM IT"), "{statements}: {got}");
    }
    for (statements, expected) in [
        ("INVOKE Dog \"new\" RETURNING A IF A NOT = NULL DISPLAY \"a\" END-IF".to_string(), "start\na\n"),
        ("CALL \"MAKED\" RETURNING A IF A NOT = NULL DISPLAY \"a\" END-IF".to_string(), "start\na\n"),
        (format!("CALL \"MAKED\" RETURNING D {after} IF D NOT = NULL DISPLAY \"d\" END-IF"), "start\nnot on\nd\n"),
        ("CALL \"MAKEN\" RETURNING D IF D = NULL DISPLAY \"null\" END-IF".to_string(), "start\nnull\n"),
        ("CALL \"MAKEA\" RETURNING U IF U NOT = NULL DISPLAY \"u\" END-IF".to_string(), "start\nu\n"),
        ("INVOKE entryCallback \"new\" USING \"MAKEN\" RETURNING E IF E NOT = NULL DISPLAY \"e\" END-IF".to_string(), "start\ne\n"),
    ] {
        assert_eq!(run(&statements), expected, "{statements}");
    }
}

/// [MF] SET into a reference for objects of a class of the class library, which can refer to one of that class and of those which
/// inherit from it (OBJECT REFERENCE without FACTORY, HRLHLHPDF40Q), by "Superclass" on the page of each class: CharacterArray is an Array
/// (clchar00), Array a Collection (clarry00, clarrd00, clseqn00), Collection a Dependent (clcoll00), OrderedCollection a Collection
/// (clordc00, cldyar00), cobolpicx an Intrinsic (clpicx00). CobolPicX32 is cobolpicx of 32 characters (clpi3200) and PicXToObject an
/// Association with such a key and an object (clpixt00). A class object is one of Behavior (clbeha00), also that of a class
/// written in COBOL, which inherits from Base or Dependent; only a reference with FACTORY takes the class object of its own
/// class (HRLHLHPDF40Q, HRLHLHPDFC03).
#[test]
fn micro_focus_set_of_library_objects_hrlhlhpdf40q_hrlhlhpdfc03_clbeha00_clcoll00_clpi3200_clpixt00() {
    let classes = [
        ("Base", "base"), ("Behavior", "behavior"), ("Dependent", "dependnt"), ("IntrinsicData", "intrnsic"), ("Collection", "collectn"), ("Array", "array"),
        ("CharacterArray", "chararry"), ("OrderedCollection", "ordrdcll"), ("Association", "associtn"), ("cobolpicx", "picx"), ("CobolPicX32", "picx32"),
        ("PicXToObject", "picxtoob"), ("CobolComp5Association", "compasoc"), ("Account", "account"), ("Model", "model"), ("Alone", "alone"),
    ];
    let controls: Vec<String> = classes.iter().map(|(c, f)| format!("    {c} IS CLASS \"{f}\"")).collect();
    let types = [
        ("BS", "Base"), ("BE", "Behavior"), ("DP", "Dependent"), ("IT", "IntrinsicData"), ("CO", "Collection"), ("AR", "Array"), ("CA", "CharacterArray"),
        ("OC", "OrderedCollection"), ("AN", "Association"), ("PX", "cobolpicx"), ("P32", "CobolPicX32"), ("PO", "PicXToObject"), ("C5", "CobolComp5Association"), ("AC", "Account"), ("MO", "Model"), ("AL", "Alone"),
    ];
    let references: String = types.iter().map(|(name, class)| format!("01 {name} OBJECT REFERENCE {class}.\n")).collect();
    let account = mf_class_of("Account INHERITS FROM Base", "Account", &[("Account", "account"), ("Base", "base")], "", "");
    let model = mf_class_of("Model INHERITS FROM Dependent", "Model", &[("Model", "model"), ("Dependent", "dependnt")], "", "");
    // The root of a hierarchy of its own: not of Base, but its class object is of Behavior (11.3).
    let alone = mf_class_of("Alone", "Alone", &[("Alone", "alone")], "", "");
    let run = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n{}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{references}01 U OBJECT REFERENCE.\n\
             01 V PIC X(4) COMP-5 VALUE 9.\n\
             01 N PIC S9(9) COMP-5 VALUE 6.\n01 X PIC X(6) VALUE \"banana\".\n01 Z PIC X(32) VALUE \"key\".\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n",
            controls.join("\n")
        );
        outcome_in(&[&client, &account, &model, &alone], Dialect::MicroFocus)
    };
    let characters = "INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING CA";
    let ordered = "INVOKE OrderedCollection \"ofReferences\" USING N RETURNING OC";
    let six = "INVOKE cobolpicx \"newClass\" USING N RETURNING U\nINVOKE U \"new\" RETURNING PX";
    let of_32 = "MOVE 32 TO N\nINVOKE cobolpicx \"newClass\" USING N RETURNING U\nINVOKE U \"new\" RETURNING PX";
    let pair = format!("{characters}\nINVOKE PicXToObject \"keyData\" USING Z CA RETURNING PO");
    let comp5_pair = format!("{characters}\nINVOKE CobolComp5Association \"keyData\" USING V CA RETURNING C5");
    let alone_new = "INVOKE Alone \"new\" RETURNING AL";
    let account_new = "INVOKE Account \"new\" RETURNING AC";
    let model_new = "INVOKE Model \"new\" RETURNING MO";
    let of_library = "INVOKE cobolpicx \"newClass\" USING N RETURNING BE";
    let of_account = format!("{account_new}\nINVOKE AC \"class\" RETURNING U\nINVOKE AC \"class\" RETURNING BE");
    let taken: [(&str, &str, &[&str]); 10] = [
        (&comp5_pair, "C5", &["AN", "IT", "BS"]),
        (characters, "CA", &["AR", "CO", "DP", "BS"]),
        (ordered, "OC", &["CO", "DP", "BS"]),
        (six, "PX", &["IT", "BS"]),
        (of_32, "PX", &["P32"]),
        (&pair, "PO", &["AN", "IT", "BS"]),
        (account_new, "AC", &["BS"]),
        (model_new, "MO", &["DP", "BS"]),
        (of_library, "BE", &["BS"]),
        (&of_account, "BE", &["BS"]),
    ];
    for (made, from, to) in taken {
        for to in to {
            assert_eq!(run(&format!("{made}\nSET {to} TO {from}\nIF {to} = {from} DISPLAY \"set\" END-IF")), "set\n", "{to} TO {from}");
        }
    }
    let not = |to: &str, own: &str, class: &str| format!("{to} cannot refer to an object of {own}, which is not {class} and does not inherit from it");
    let class_object = |to: &str, own: &str, class: &str| {
        format!("{to} cannot refer to the class object of {own}, which is an object of Behavior (clbeha00), not of {class} or of a class which inherits from it")
    };
    let refused: [(&str, &str, String); 13] = [
        (&comp5_pair, "SET AN TO C5\nSET PO TO AN", not("PO", "associtn", "picxtoob")),
        (&pair, "SET AN TO PO\nSET C5 TO AN", not("C5", "associtn", "compasoc")),
        (alone_new, "SET BS TO AL", not("BS", "alone", "base")),
        (characters, "SET OC TO CA", not("OC", "chararry", "ordrdcll")),
        (characters, "SET BE TO CA", not("BE", "chararry", "behavior")),
        (characters, "SET AC TO CA", not("AC", "chararry", "account")),
        (ordered, "SET AR TO OC", not("AR", "ordrdcll", "array")),
        (six, "SET P32 TO PX", not("P32", "picx", "picx32")),
        (account_new, "SET DP TO AC", not("DP", "account", "dependnt")),
        (model_new, "SET CO TO MO", not("CO", "model", "collectn")),
        (of_library, "SET CA TO BE", class_object("CA", "picx", "chararry")),
        (of_library, "SET PX TO BE", class_object("PX", "picx", "picx")),
        (&of_account, "SET AC TO BE", class_object("AC", "account", "account")),
    ];
    for (made, statement, expected) in refused {
        assert_eq!(run(&format!("{made}\nDISPLAY \"made\"\n{statement}\nDISPLAY \"no\"")), format!("made\n{expected}"), "{statement}");
    }
}

/// [MF] The program or method changes the subscript of the item after RETURNING: the object is checked in the occurrence
/// which the CALL or INVOKE had, as that is the item of RETURNING of the program (HRLHLHDPF602), and not where the subscript
/// is now, out of the table or at another object (OBJECT REFERENCE, HRLHLHPDF620S008).
#[test]
fn micro_focus_returned_object_is_checked_where_the_call_put_it_hrlhlhpdf620s008_hrlhlhdpf602() {
    let controls = [("Animal", "animal"), ("Dog", "dog"), ("Base", "base")];
    let animal = mf_class_of("Animal INHERITS FROM Base", "Animal", &controls, "", "");
    let dog = mf_class_of("Dog INHERITS FROM Animal", "Dog", &controls, "", "");
    let linkage = "LINKAGE SECTION.\n01 N PIC 9(4).\n01 L OBJECT REFERENCE.";
    let kennel = |class: &str, next: &str| {
        let method = mf_method("next", linkage, " USING N RETURNING L", &format!("INVOKE {class} \"new\" RETURNING L\nMOVE {next} TO N"));
        let controls = [&controls[..], &[("Kennel", "kennel")]].concat();
        mf_class_of("Kennel INHERITS FROM Base", "Kennel", &controls, "", &method)
    };
    let head = "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Kennel IS CLASS \"kennel\"\n    Animal IS CLASS \"animal\"\n    Dog IS CLASS \"dog\".\nDATA DIVISION.\n";
    let program = |class: &str, next: &str| {
        format!("PROGRAM-ID. NEXT1.\n{head}{linkage}\nPROCEDURE DIVISION USING N RETURNING L.\n    INVOKE {class} \"new\" RETURNING L\n    MOVE {next} TO N\n    GOBACK.\n")
    };
    let client = |statement: &str| {
        format!(
            "PROGRAM-ID. Zoo.\n{head}WORKING-STORAGE SECTION.\n01 K OBJECT REFERENCE.\n01 G.\n  05 TAB OCCURS 3.\n    10 T OBJECT REFERENCE Dog.\n01 I PIC 9(4) VALUE 2.\n\
             PROCEDURE DIVISION.\n    INVOKE Kennel \"new\" RETURNING K\n    {statement}\n    DISPLAY I\n    IF T(1) = NULL AND T(2) NOT = NULL DISPLAY \"second\" END-IF\n    STOP RUN.\n"
        )
    };
    let wrong = "T CANNOT REFER TO AN OBJECT OF ANIMAL, WHICH IS NOT DOG AND DOES NOT INHERIT FROM IT";
    for statement in ["CALL \"NEXT1\" USING I RETURNING T(I)", "INVOKE K \"next\" USING I RETURNING T(I)"] {
        for (class, next, expected) in [("Dog", "4", "0004\nsecond\n"), ("Dog", "0", "0000\nsecond\n"), ("Dog", "1", "0001\nsecond\n"), ("Animal", "1", wrong), ("Animal", "4", wrong)] {
            let sources = [client(statement), program(class, next), kennel(class, next), animal.clone(), dog.clone()];
            let got = outcome_in(&sources.iter().map(String::as_str).collect::<Vec<_>>(), Dialect::MicroFocus);
            match class {
                "Dog" => assert_eq!(got, expected, "{statement} {next}"),
                _ => assert!(got.to_uppercase().ends_with(expected), "{statement} {next}: {got}"),
            }
        }
    }
}
