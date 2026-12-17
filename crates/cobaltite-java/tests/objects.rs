//! Native OO COBOL of Micro Focus, which has to do the same in Java as in the interpreter.

mod common;

use common::{check_groups_by, translated_together};
use cobaltite_semantics::Dialect;

/// A program of the tests of `cobaltite compile`, in free format, as the tests parse it.
fn fixture(name: &str) -> String {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/{name}.cbl", env!("CARGO_MANIFEST_DIR"));
    let fixed = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    free(&fixed)
}

/// Without the sequence and indicator areas, and with comments as free format has them.
fn free(fixed: &str) -> String {
    let line = |l: &str| match l.get(6..7) {
        Some("*") => format!("*>{}", &l[7..]),
        Some("$") => l[6..].to_string(),
        _ => l.get(7..).unwrap_or_default().to_string(),
    };
    fixed.lines().map(line).collect::<Vec<_>>().join("\n") + "\n"
}

fn check(what: &str, source: String) {
    check_groups_by(what, &[vec![source]], &[], Dialect::MicroFocus);
}

/// Methods by name in any case, also in an item; SELF, SUPER and SELFCLASS; the data of the
/// class object, of each object and of the class; Base and Behavior; and an object which
/// "finalize" destroyed, which ends the run.
#[test]
fn classes_and_objects() {
    check("oo-classes", fixture("oo-classes-mf"));
}

/// Arguments BY VALUE, BY CONTENT and BY REFERENCE, SELF as one, and "doesNotUnderstand".
#[test]
fn arguments() {
    check("oo-arguments", fixture("oo-arguments-mf"));
}

/// The NilObject, which NIL and a null object reference refer to.
#[test]
fn nil() {
    check("oo-nil", fixture("oo-nil-mf"));
}

/// CharacterArray and ByteArray of the class library: the methods which make one (clchar1f,
/// clchar1g, clchar0n, clchar1i, clchar1d), those which give back characters, sizes and indexes
/// (clchar0p, clchar1a, clbyar12, clbyar02), compare (clchar0l, clchar0m) and change one
/// (clchar19, clbyar0b, clchar12, clchar18, clchar0u), "asArrayOfSubStrings", which gives an
/// Array (clbyar1a), and "ofReferences" of ByteArray, which raises an exception (clbyar14).
#[test]
fn characters() {
    check("oo-characters", fixture("oo-characters-mf"));
}

/// The collections of the class library: Dictionary and IdentityDictionary (cldict0u, clidic00),
/// Association and a clone of it (7.3), Bag (clbagg0a, clbagg0b), ValueSet and IdentitySet
/// (clvalu00, cliset00, clvalu05, clvalu0a), Array (clseqn0t) and OrderedCollection "ofValues" of
/// COBOLComp5 and a clone of cobolpicx (18.2.1, clintr0j), and "at" of a key which a Dictionary
/// does not have, which raises an exception (cldict05, 20.2.6).
#[test]
fn collections() {
    check("oo-collections", fixture("oo-collections-mf"));
}

/// "className" (clbase06) and "description" (clbase0j) of Base, "Name" (clbeha0i), "respondsTo"
/// (clbeha0m) and "basicnew" (clbeha05) of Behavior, which give and take CharacterArrays.
#[test]
fn names() {
    check("oo-names", fixture("oo-names-mf"));
}

/// A program with the classes of the class library and the data of the tests of collections of
/// the interpreter, and an Account, as `mf_characters` of those tests has them.
fn library_program(statements: &str) -> String {
    let client = format!(
        "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    \
         CharacterArray IS CLASS \"chararry\"\n    Dictionary IS CLASS \"dictinry\"\n    Association IS CLASS \"associtn\"\n    Bag IS CLASS \"bag\"\n    Array IS CLASS \"array\"\n    OrderedCollection IS CLASS \"ordrdcll\"\n    ValueSet IS CLASS \"valueset\"\n    IdentitySet IS CLASS \"iset\"\n    IdentityDictionary IS CLASS \"idictnry\"\n    ByteArray IS CLASS \"bytearry\"\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolcompx IS CLASS \"compx\"\n    cobolpicx IS CLASS \"picx\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n\
         01 A OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 U OBJECT REFERENCE.\n\
         01 I PIC S9(9) COMP-5 VALUE 6.\n01 L PIC S9(9) COMP-5.\n01 W PIC 9(4) VALUE 6.\n01 X PIC X(10) VALUE \"banana\".\n\
         01 Z.\n  05 FILLER PIC X(5) VALUE \"apple\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n\
         01 G PIC X(10) VALUE ALL \"*\".\n01 H PIC X(3).\n01 C PIC X.\n01 R PIC 99 COMP-5.\n\
         PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM Bank.\n"
    );
    let account = "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\nEND CLASS Account.\n";
    client + account
}

fn check_library(what: &str, statements: &str) {
    check(what, library_program(statements));
}

/// A Dictionary of objects (cldict07, cldict05, cldict06, cldict0j, cldict0i, cldict0q, cldict0z),
/// a class of CLASS-CONTROL as a value (5.1.2), and "at" of a key which it does not have
/// (cldict05).
#[test]
fn dictionary() {
    check_library("oo-dictionary", "INVOKE Dictionary \"ofValues\" USING Association I RETURNING D\n\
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
        SET U TO Association\nINVOKE Dictionary \"ofValues\" USING U I RETURNING D\n\
        INVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE D \"finalize\" RETURNING D\nIF D = NULL DISPLAY \"gone\" END-IF\n\
        INVOKE Dictionary \"ofValues\" USING Association I RETURNING D\nINVOKE D \"removeKey\" USING S");
}

/// A Bag (clbagg01, clbagg02, clbagg07, clbagg09, clbagg0c, clbagg0d, clbagg08), whose "remove"
/// of an element which it does not have is refused (clbagg0c).
#[test]
fn bag() {
    check_library("oo-bag", "INVOKE Bag \"ofReferences\" USING I RETURNING D\n\
        INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nINVOKE D \"add\" USING S\n\
        INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\nMOVE 2 TO L\nINVOKE D \"addwithOccurrences\" USING T L\n\
        INVOKE D \"occurrencesOf\" USING S RETURNING L\nDISPLAY L\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
        MOVE \"cherry\" TO X\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING U\n\
        INVOKE D \"includes\" USING U RETURNING R\nDISPLAY R\nINVOKE D \"includes\" USING T RETURNING R\nDISPLAY R\n\
        INVOKE D \"remove\" USING T\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
        INVOKE D \"isIndexed\" RETURNING R\nDISPLAY R\nINVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\n\
        INVOKE D \"remove\" USING U");
}

/// A ValueSet and an IdentitySet (clvalu00, cliset00, clvalu0b, clvalu02, clvalu05, clvalu0a,
/// clvalu0f, clvalu04, clvalu08), and an IdentityDictionary (clidic00).
#[test]
fn sets() {
    let two = "INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n";
    check_library("oo-sets", "INVOKE ValueSet \"ofReferences\" USING I RETURNING D\n\
        INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\n\
        INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n\
        INVOKE D \"add\" USING S\nINVOKE D \"occurrencesOf\" USING T RETURNING L\nDISPLAY L\n\
        INVOKE D \"includes\" USING T RETURNING R\nDISPLAY R\nINVOKE D \"capacity\" RETURNING L\nDISPLAY L\n\
        INVOKE IdentitySet \"ofReferences\" USING I RETURNING U\nINVOKE U \"add\" USING S\nINVOKE U \"add\" USING T\n\
        INVOKE U \"size\" RETURNING L\nDISPLAY L\nINVOKE U \"copy\" RETURNING A\nINVOKE A \"remove\" USING S\n\
        INVOKE A \"size\" RETURNING L\nDISPLAY L\nINVOKE U \"size\" RETURNING L\nDISPLAY L\n\
        INVOKE U \"minus\" USING A RETURNING A\nINVOKE A \"includes\" USING S RETURNING R\nDISPLAY R\n\
        INVOKE A \"includes\" USING T RETURNING R\nDISPLAY R\n\
        INVOKE D \"remove\" USING T\nINVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE D \"remove\" USING T");
    check_library("oo-sets-concat", &format!("{two}INVOKE ValueSet \"ofReferences\" USING I RETURNING D\nINVOKE D \"add\" USING S\nINVOKE D \"add\" USING T\n\
        INVOKE D \"size\" RETURNING L\nDISPLAY L\nINVOKE IdentitySet \"ofReferences\" USING I RETURNING U\n\
        INVOKE U \"add\" USING S\nINVOKE U \"add\" USING T\nINVOKE D \"concat\" USING U RETURNING A\n\
        INVOKE A \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"grow\"\nINVOKE D \"capacity\" RETURNING L"));
    check_library("oo-identity-dictionary", &format!("{two}INVOKE IdentityDictionary \"ofValues\" USING Association I RETURNING D\n\
        INVOKE D \"atPut\" USING S T\nINVOKE D \"atPut\" USING T S\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
        INVOKE D \"at\" USING T RETURNING U\nINVOKE U \"equal\" USING S RETURNING R\nDISPLAY R\n\
        INVOKE D \"includesKey\" USING S RETURNING R\nDISPLAY R\nINVOKE D \"removeKey\" USING S\n\
        INVOKE D \"includesKey\" USING S RETURNING R\nDISPLAY R\nINVOKE D \"at\" USING S RETURNING U"));
}

/// Collections "ofValues": a Bag of COBOLComp5 (18.2.1, clbagg0b), an Array of a clone of
/// cobolpicx (clintr0j, clseqn0t, 7.2), a Dictionary of a clone of Association (7.3), an
/// OrderedCollection and a ValueSet (clvalu01 of Server Express 1.0), and data of another length,
/// which is refused (clintr0j).
#[test]
fn collections_of_values() {
    let picx3 = "MOVE 3 TO L\nINVOKE cobolpicx \"newClass\" USING L RETURNING T\n";
    check_library("oo-values", &format!("INVOKE Bag \"ofValues\" USING COBOLComp5 I RETURNING D\nMOVE 7 TO L\nINVOKE D \"add\" USING L\nINVOKE D \"add\" USING L\n\
        MOVE 8 TO L\nINVOKE D \"add\" USING L\nMOVE 7 TO L\nINVOKE D \"occurrencesOf\" USING L RETURNING L\nDISPLAY L\n\
        INVOKE D \"size\" RETURNING L\nDISPLAY L\n\
        {picx3}MOVE 2 TO L\nINVOKE Array \"ofValues\" USING T L RETURNING D\n\
        MOVE \"abc\" TO H\nMOVE 1 TO L\nINVOKE D \"atPut\" USING L H\nMOVE \"xyz\" TO H\nMOVE 2 TO L\nINVOKE D \"atPut\" USING L H\n\
        MOVE 1 TO L\nINVOKE D \"at\" USING L RETURNING H\nDISPLAY H\nMOVE \"xyz\" TO H\nINVOKE D \"includes\" USING H RETURNING R\nDISPLAY R\n\
        SET A TO NULL\nINVOKE Association \"newClass\" USING T A RETURNING U\nINVOKE Dictionary \"ofValues\" USING U I RETURNING D\n\
        INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nMOVE \"key\" TO H\nINVOKE D \"atPut\" USING H S\n\
        INVOKE D \"at\" USING H RETURNING A\nINVOKE A \"display\"\nDISPLAY \"|\"\n\
        MOVE \"nop\" TO H\nINVOKE D \"includesKey\" USING H RETURNING R\nDISPLAY R\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
        INVOKE OrderedCollection \"ofValues\" USING COBOLComp5 I RETURNING D\nMOVE 5 TO L\nINVOKE D \"add\" USING L\n\
        MOVE 3 TO L\nINVOKE D \"addFirst\" USING L\nMOVE 1 TO L\nINVOKE D \"at\" USING L RETURNING L\nDISPLAY L\n\
        INVOKE ValueSet \"ofValues\" USING COBOLComp5 I RETURNING U\nINVOKE U \"add\" USING L\nINVOKE U \"add\" USING L\n\
        INVOKE U \"size\" RETURNING L\nDISPLAY L\n\
        INVOKE Bag \"ofValues\" USING COBOLComp5 I RETURNING D\nINVOKE D \"add\" USING H"));
}

/// An Array (clarry00, clarry01, clarry02, clseqn0r, clseqn11, clseqn0g, clarrd01) and an
/// OrderedCollection (clordc00, cldyar00, clordc07, clordc08, cldyar03, cldyar0o, clordc06,
/// cldyar0l, cldyar08), "asSeparateLines" of a CharacterArray (clchar09), and an index out of
/// the bounds of an Array, which raises an exception (clarry01).
#[test]
fn array_and_ordered_collection() {
    let make = "INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\n\
                INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING T\n\
                MOVE \"cherry\" TO X\nINVOKE CharacterArray \"withLengthValue\" USING I X RETURNING U\n";
    check_library("oo-ordered", &format!("{make}INVOKE OrderedCollection \"ofReferences\" USING I RETURNING D\n\
        INVOKE D \"add\" USING S\nINVOKE D \"addFirst\" USING U\nINVOKE D \"addLast\" USING T\n\
        INVOKE D \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"occurrencesOf\" USING T RETURNING L\nDISPLAY L\n\
        MOVE 1 TO L\nINVOKE D \"at\" USING L RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
        INVOKE D \"after\" USING U RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
        INVOKE D \"removeFirst\" USING L\nINVOKE D \"first\" RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
        MOVE 2 TO L\nINVOKE D \"addBeforeIndex\" USING U L\nINVOKE D \"at\" USING L RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
        INVOKE D \"remove\" USING U\nINVOKE D \"includes\" USING U RETURNING R\nDISPLAY R\n\
        INVOKE D \"capacity\" RETURNING L\nDISPLAY L\nINVOKE D \"isEmpty\" RETURNING R\nDISPLAY R\n\
        MOVE X\"610A620A63\" TO X\nMOVE 5 TO L\nINVOKE CharacterArray \"withLengthValue\" USING L X RETURNING S\n\
        INVOKE S \"asSeparateLines\" RETURNING D\nINVOKE D \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"last\" RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
        INVOKE D \"remove\" USING U"));
    check_library("oo-array", &format!("{make}MOVE 2 TO L\nINVOKE Array \"ofReferences\" USING L RETURNING D\n\
        MOVE 1 TO L\nINVOKE D \"atPut\" USING L S\nMOVE 2 TO L\nINVOKE D \"atPut\" USING L U\n\
        INVOKE D \"at\" USING L RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
        INVOKE D \"occurrencesOf\" USING T RETURNING L\nDISPLAY L\nINVOKE D \"size\" RETURNING L\nDISPLAY L\n\
        INVOKE D \"first\" RETURNING A\nINVOKE A \"display\"\nDISPLAY \".\"\n\
        MOVE 3 TO L\nINVOKE D \"at\" USING L RETURNING A"));
    check_library("oo-array-add", &format!("{make}INVOKE Array \"ofReferences\" USING I RETURNING D\nINVOKE D \"add\" USING S"));
}

const ZOO: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ZOO.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS \"animal\"
           Dog IS CLASS \"dog\".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE Animal.
       01 D OBJECT REFERENCE Dog.
       01 K OBJECT REFERENCE Animal.
       01 N PIC 9(4).
       01 H PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           INVOKE Animal \"new\" RETURNING A
           INVOKE Dog \"new\" RETURNING D
           INVOKE A \"speak\"
           INVOKE D \"speak\"
           INVOKE D \"SPEAK\"
           INVOKE D \"legs\" RETURNING N
           DISPLAY N
           INVOKE D \"count\" RETURNING N
           DISPLAY N
           INVOKE Dog \"new\" RETURNING K
           INVOKE K \"count\" RETURNING N
           DISPLAY N
           INVOKE A \"count\" RETURNING N
           DISPLAY N
           INVOKE D \"fly\"
           SET K TO D
           INVOKE K \"legs\" RETURNING N
           DISPLAY N
           INVOKE D \"hash\" RETURNING H
           DISPLAY H
           INVOKE A \"hash\" RETURNING H
           DISPLAY H
           SET K TO A
           IF K = A DISPLAY \"same\" END-IF
           STOP RUN.
       END PROGRAM ZOO.
       CLASS-ID. Animal INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS \"animal\"
           Base IS CLASS \"base\".
       CLASS-OBJECT.
       OBJECT-STORAGE SECTION.
       01 Made PIC 9(4) VALUE 0.
       METHOD-ID. \"new\".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           INVOKE SUPER \"new\" RETURNING L
           ADD 1 TO Made
           EXIT METHOD.
       END METHOD \"new\".
       METHOD-ID. \"made\".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Made TO L
           EXIT METHOD.
       END METHOD \"made\".
       END CLASS-OBJECT.
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Legs PIC 9(4) VALUE 4.
       METHOD-ID. \"speak\".
       PROCEDURE DIVISION.
           DISPLAY \"an animal with \" Legs \" legs\"
           EXIT METHOD.
       END METHOD \"speak\".
       METHOD-ID. \"legs\".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Legs TO L
           EXIT METHOD.
       END METHOD \"legs\".
       METHOD-ID. \"count\".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           INVOKE SELFCLASS \"made\" RETURNING L
           EXIT METHOD.
       END METHOD \"count\".
       METHOD-ID. \"doesNotUnderstand\".
       PROCEDURE DIVISION.
           DISPLAY \"not understood\"
           EXIT METHOD.
       END METHOD \"doesNotUnderstand\".
       END OBJECT.
       END CLASS Animal.
       CLASS-ID. Dog INHERITS FROM Animal.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS \"dog\"
           Animal IS CLASS \"animal\".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Barks PIC 9(4) VALUE 0.
       METHOD-ID. \"speak\".
       PROCEDURE DIVISION.
           ADD 1 TO Barks
           DISPLAY \"woof \" Barks
           INVOKE SUPER \"speak\"
           EXIT METHOD.
       END METHOD \"speak\".
       END OBJECT.
       END CLASS Dog.
";

/// A class which inherits from another: its methods and those of the other, SUPER, the data of
/// each class in each object and in each class object, and "doesNotUnderstand" of the other.
#[test]
fn inheritance() {
    check("oo-inheritance", free(ZOO));
}

fn refused(source: &str) -> Vec<String> {
    match translated_together(&[free(source)], Dialect::MicroFocus) {
        Ok(_) => panic!("translated:\n{source}"),
        Err(e) => e,
    }
}

/// What is not translated yet, or cannot be.
#[test]
fn refusals() {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/oo-extensions-mf.cbl", env!("CARGO_MANIFEST_DIR"));
    let extensions = std::fs::read_to_string(path).unwrap();
    let own_data = extensions.replace(
        "           Extra IS CLASS \"extra\".\n       CLASS-OBJECT.",
        "           Extra IS CLASS \"extra\".\n       WORKING-STORAGE SECTION.\n       01 Mine PIC 9.\n       CLASS-OBJECT.",
    );
    assert_ne!(own_data, extensions);
    let errors = refused(&own_data);
    assert!(errors.iter().any(|e| e.contains("the class WORKING-STORAGE or PROCEDURE DIVISION of the class extension EXTRA")), "{errors:?}");
    let group = shared_data("       01 W.\n         05 W1 PIC 9.", "ADD 1 TO W1");
    let errors = refused(&group);
    assert!(errors.iter().any(|e| e.contains("W, a group in the WORKING-STORAGE of a method, which all its invocations share")), "{errors:?}");
    // Of the class library SortedCollection (clsrtd00), which can sort with a method written in
    // COBOL, is not translated.
    let library = ZOO.replace("INVOKE A \"speak\"", "INVOKE SortedCollection \"ofReferences\" USING H RETURNING A")
        .replace("Dog IS CLASS \"dog\".\n       DATA", "Dog IS CLASS \"dog\"\n           SortedCollection IS CLASS \"srtdclln\".\n       DATA");
    let errors = refused(&library);
    assert!(errors.iter().any(|e| e.contains("INVOKE of srtdclln, a class of the class library")), "{errors:?}");
}

const FACTORIAL: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MATHS.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Calc IS CLASS \"calc\".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 N PIC 9(4) VALUE 6.
       01 R PIC 9(8).
       PROCEDURE DIVISION.
           INVOKE Calc \"new\" RETURNING C
           INVOKE C \"fact\" USING N RETURNING R
           DISPLAY R
           STOP RUN.
       END PROGRAM MATHS.
       CLASS-ID. Calc INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Calc IS CLASS \"calc\"
           Base IS CLASS \"base\".
       OBJECT.
       METHOD-ID. \"fact\".
       LOCAL-STORAGE SECTION.
       01 M PIC 9(4).
       01 S PIC 9(8).
       LINKAGE SECTION.
       01 K PIC 9(4).
       01 L PIC 9(8).
       PROCEDURE DIVISION USING K RETURNING L.
           IF K < 2
               MOVE 1 TO L
           ELSE
               COMPUTE M = K - 1
               INVOKE SELF \"fact\" USING M RETURNING S
               COMPUTE L = K * S
           END-IF
           DISPLAY K \" \" L
           EXIT METHOD.
       END METHOD \"fact\".
       END OBJECT.
       END CLASS Calc.
";

/// A method which invokes itself: each invocation has its own parameters and LOCAL-STORAGE.
#[test]
fn recursion() {
    check("oo-recursion", free(FACTORIAL));
}

/// ZOO with OOCTRL(-W) and the WORKING-STORAGE of the method "legs", which it counts in.
fn shared_data(data: &str, statement: &str) -> String {
    ZOO.replacen("       IDENTIFICATION", "      $SET OOCTRL(-W)\n       IDENTIFICATION", 1)
        .replace(
            "       METHOD-ID. \"legs\".\n       LINKAGE SECTION.",
            &format!("       METHOD-ID. \"legs\".\n       WORKING-STORAGE SECTION.\n{data}\n       LINKAGE SECTION."),
        )
        .replace("           MOVE Legs TO L\n", &format!("           MOVE Legs TO L\n           {statement}\n           DISPLAY \"legs \" W\n"))
}

/// The WORKING-STORAGE of a method keeps its values from one invocation to the next, also on
/// other objects (OOCTRL(-W)).
#[test]
fn working_storage_of_methods() {
    check("oo-method-data", free(&shared_data("       01 W PIC 9(3) VALUE 5.", "ADD 1 TO W")));
}

/// The PROCEDURE DIVISION of a class, once before its first message, that of the class it
/// inherits from first.
#[test]
fn initialization_of_classes() {
    check("oo-initialize", fixture("oo-initialize-mf"));
}

/// A source of the tests of `cobaltite compile` in the folder `with-data`.
fn with_data(name: &str) -> String {
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/with-data/{name}.cbl", env!("CARGO_MANIFEST_DIR"));
    free(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
}

/// A class WITH DATA, whose methods use the data of the class it inherits from, which is in the
/// storage of each object and of the class object.
#[test]
fn with_data_of_parents() {
    let main = fixture("oo-with-data-mf")
        .replace("    CALL \"extra\"\n", "")
        .replace("    INVOKE A \"peek\"\n", "")
        .replace("    Savings IS CLASS \"savings\"\n    Extra IS CLASS \"extra\".", "    Savings IS CLASS \"savings\".");
    assert!(!main.contains("xtra"), "{main}");
    check_groups_by("oo-with-data", &[vec![main, with_data("account"), with_data("savings")]], &[], Dialect::MicroFocus);
}

/// A class extension, whose methods a CALL of it registers, which subclasses of the class it
/// extends inherit, with SUPER of that class; a class which does not inherit them does not
/// understand them.
#[test]
fn class_extensions() {
    check("oo-extensions", fixture("oo-extensions-mf"));
}

/// CALL of a class extension whose name is in an item, and a message to the class extension,
/// which gets none.
#[test]
fn class_extension_by_item() {
    check("oo-extension-item", fixture("oo-extension-item-mf"));
}

/// A method of a class extension invoked before a CALL registered it.
#[test]
fn unregistered_class_extension() {
    check("oo-extension-unregistered", fixture("oo-extension-unregistered-mf"));
}

/// A class extension WITH DATA, whose methods use the data of the class it extends.
#[test]
fn class_extension_with_data() {
    let sources = [fixture("oo-with-data-mf"), with_data("account"), with_data("savings"), with_data("extra")];
    check_groups_by("oo-extension-with-data", &[sources.to_vec()], &[], Dialect::MicroFocus);
}
