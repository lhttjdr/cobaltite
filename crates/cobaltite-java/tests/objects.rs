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
/// (clchar19, clbyar0b, clchar12, clchar18, clchar0u), and "ofReferences" of ByteArray, which
/// raises an exception (clbyar14). "asArrayOfSubStrings" (clbyar1a) gives an Array, which Java
/// does not have yet.
#[test]
fn characters() {
    let array = "    INVOKE S \"asArrayOfSubStrings\" RETURNING A\n    INVOKE A \"size\" RETURNING L\n    DISPLAY L\n";
    let source = fixture("oo-characters-mf");
    assert!(source.contains(array));
    check("oo-characters", source.replace(array, ""));
}

/// "className" (clbase06) and "description" (clbase0j) of Base, "Name" (clbeha0i), "respondsTo"
/// (clbeha0m) and "basicnew" (clbeha05) of Behavior, which give and take CharacterArrays.
#[test]
fn names() {
    check("oo-names", fixture("oo-names-mf"));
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
    // Of the class library only CharacterArray and ByteArray are translated: Dictionary (cldict00) is not.
    let library = ZOO.replace("INVOKE A \"speak\"", "INVOKE Dictionary \"new\" RETURNING A")
        .replace("Dog IS CLASS \"dog\".\n       DATA", "Dog IS CLASS \"dog\"\n           Dictionary IS CLASS \"dictinry\".\n       DATA");
    let errors = refused(&library);
    assert!(errors.iter().any(|e| e.contains("INVOKE of dictinry, a class of the class library")), "{errors:?}");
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
