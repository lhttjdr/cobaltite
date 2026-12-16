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
    let errors = refused(&std::fs::read_to_string(path).unwrap());
    assert!(errors.iter().any(|e| e.contains("not supported in Java: the class extension")), "{errors:?}");
    let shared = ZOO.replacen("       IDENTIFICATION", "      $SET OOCTRL(-W)\n       IDENTIFICATION", 1).replace(
        "       METHOD-ID. \"legs\".\n       LINKAGE SECTION.",
        "       METHOD-ID. \"legs\".\n       WORKING-STORAGE SECTION.\n       01 W PIC 9.\n       LINKAGE SECTION.",
    );
    let errors = refused(&shared);
    assert!(errors.iter().any(|e| e.contains("the WORKING-STORAGE of the method \"legs\", which all its invocations share")), "{errors:?}");
    let library = ZOO.replace("INVOKE A \"speak\"", "INVOKE CharacterArray \"new\" RETURNING A")
        .replace("Dog IS CLASS \"dog\".\n       DATA", "Dog IS CLASS \"dog\"\n           CharacterArray IS CLASS \"chararry\".\n       DATA");
    let errors = refused(&library);
    assert!(errors.iter().any(|e| e.contains("INVOKE of chararry, a class of the class library")), "{errors:?}");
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
