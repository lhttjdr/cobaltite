//! Native OO COBOL of Micro Focus, which has to do the same in Java as in the interpreter.

mod common;

use common::{check_groups_by, check_groups_with, java_failures, translated_together};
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

/// `check` of a program of the tests of `cobaltite compile`, with its rules, `rules/<name>.toml`, as
/// those tests give them, if it has some.
fn check_fixture(what: &str, name: &str) {
    check_with_rules_of(what, name, fixture(name));
}

/// The same of `source`, which was made from that program.
fn check_with_rules_of(what: &str, name: &str, source: String) {
    let rules = format!("{}/../../apps/cobaltite-cli/tests/compile/rules/{name}.toml", env!("CARGO_MANIFEST_DIR"));
    match std::path::Path::new(&rules).exists() {
        true => {
            let rules = cobaltite_semantics::Rules::load(&[rules], std::path::Path::new("")).unwrap();
            common::with_rules(rules, || check(what, source))
        }
        false => check(what, source),
    }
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
    check_fixture("oo-characters", "oo-characters-mf");
}

/// Filename of the class library: the methods which make one (clflnm13, clflnm11), ask the system
/// about its file (clflnm0c, clflnm0n, clflnm10), set its path, basename and extension (clflnm0x,
/// clflnm0t, clflnm0v) and give its name (clflnm0m, clflnm0y, clflnm02); and a CharacterArray
/// which "new" made (clchar14).
#[test]
fn filename() {
    // The file which it writes is in the folder of the test, and the item has its path and the X'00' after it.
    let source = fixture("oo-filename-mf")
        .replacen("ASSIGN TO \"made.txt\"", "ASSIGN TO \"@/made.txt\"", 1)
        .replacen("    05 FILLER PIC X(8) VALUE \"made.txt\".\n", "    05 FILLER PIC X(400) VALUE Z\"@/made.txt\".\n", 1);
    assert_eq!(source.matches("@/made.txt").count(), 2, "{source}");
    // With its rules: UNIX, as it writes a line sequential file (BKFHFHORGSS005).
    check_with_rules_of("oo-filename", "oo-filename-mf", source);
}

/// The last pages of CharacterArray and Filename which no test named, as in the interpreter
/// (`micro_focus_text_pages`): clchar01, clchar0r, clchar07, clchar0q, clchar0i, clchar02, clchar0g,
/// clchar0h, clchar13, clchar1b, clchar15; clflnm0z, clflnm08, clflnm04, clflnm0g; and the methods
/// of Filename which are refused (clflnm01, clflnm03, clflnm07, clflnm0d, clflnm0h, clflnm0i,
/// clflnm0j, clflnm0k, clflnm0o, clflnm0p, clflnm0q).
#[test]
fn text_pages() {
    check("oo-text-pages", fixture("oo-text-pages-mf"));
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Filename IS CLASS \"filename\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 U OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 R PIC 99 COMP-5.\n01 L PIC S9(9) COMP-5 VALUE 15.\n01 FP PIC X(15) VALUE \"c:\\dos\\fred.txt\".\n\
             01 FQ.\n  05 FILLER PIC X(11) VALUE \"c:\\windows\\\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n\
             PROCEDURE DIVISION.\nINVOKE Filename \"withLengthValue\" USING L FP RETURNING U\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let runs = [
        "INVOKE U \"AppendDir\" USING FQ",
        "INVOKE U \"asInternalFilename\" RETURNING T",
        "INVOKE U \"containsDBCSCharacters\" RETURNING R",
        "INVOKE Filename \"expandWildcards\" USING FQ RETURNING T",
        "INVOKE Filename \"findFirst\" USING FQ RETURNING T",
        "INVOKE U \"findNext\" RETURNING T",
        "INVOKE U \"fullfilename\" RETURNING T",
        "INVOKE U \"getAddress\" RETURNING T",
        "INVOKE U \"IsHidden\" RETURNING R",
        "INVOKE U \"IsReadOnly\" RETURNING R",
        "INVOKE U \"IsSystemFile\" RETURNING R",
    ];
    check_runs("oo-filename-refused", client, &[], &runs);
}

/// event of the class library: "withObjectEventId" (clevnt05), "getId", "getObject" and "setId"
/// (clevnt02, clevnt03, clevnt04), with an object and with null; and "new", which the pages leave
/// open.
#[test]
fn event() {
    check("oo-event", fixture("oo-event-mf"));
}

/// "errorMessage" of the ExceptionManager, with the messages of oocobol.err of Personal COBOL for
/// Windows 1.1 (clexpt03), and "querymessagefile" of a file which was not registered (clexpt05).
#[test]
fn exception_messages() {
    check("oo-messages", fixture("oo-messages-mf"));
}

/// "getSystemHandler" and "setSystemHandler" of the ExceptionManager (clexpt04, clexpt09), and
/// the system exception handler of the class library, as exptnmgr.cbl and base.cbl of Personal
/// COBOL for Windows 1.1 have it: it displays the exception, waits for a line and ends the run.
#[test]
fn system_handler() {
    check_groups_with("oo-system-handler", &[vec![fixture("oo-system-handler-mf")]], &[], Dialect::MicroFocus, "\n");
}

/// The status of a run which ends in a method is the RETURN-CODE there (HRLHLHPDFC06), not that of the first program: by STOP RUN,
/// and by the system exception handler, which "terminates the application" (20.2.2) for the method or program which called
/// the class library. calls-331 to calls-333 and calls-350 of design/cases/calls.tsv.
#[test]
fn status_of_a_run_which_ends_in_a_method_hrlhlhpdfc06() {
    let in_method = fixture("oo-system-handler-status-mf");
    let stop = in_method.replace("INVOKE SELF \"raiseException\" USING Num RETURNING R", "SET R TO SELF STOP RUN");
    // The first program names no RETURN-CODE.
    let unnamed = stop.replacen("MOVE 9 TO RETURN-CODE", "", 1);
    assert_ne!(unnamed, stop);
    let in_program = in_method.replace("INVOKE G \"fail\"", "INVOKE G \"raiseException\"");
    for (what, program, code) in [("oo-status-stop", stop, 5), ("oo-status-unnamed", unnamed, 5), ("oo-status-handler", in_method, 5), ("oo-status-program", in_program, 9)] {
        let group = vec![vec![program]];
        check_groups_with(what, &group, &[], Dialect::MicroFocus, "\n");
        let shown = common::java_shown(what, &group, Dialect::MicroFocus).remove(0);
        assert!(shown.ends_with(&format!("ENDED WITH {code}")) && !shown.contains("not here"), "{what}: {shown}");
    }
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

/// Callback and entryCallback of the class library, which store a receiver, a message and the
/// addresses of the parameters of "new", which come before those of "invoke" (clcalb05, clcalb06),
/// and call an entry-point (clentr08, clentr09); "register" of the ExceptionManager, whose
/// Callback for an object or a class object handles "raiseException" (clexpt06, 20.2.2, 20.2.3).
#[test]
fn callbacks() {
    check_groups_with("oo-callbacks", &[vec![fixture("oo-callbacks-mf")]], &[], Dialect::MicroFocus, "\n");
}

/// SortedCollection of the class library, by "lessThanOrEqual" of its elements and by a method of
/// "setSortMethod" which gives back 1 or 0 in PIC X COMP-5 (opfwcl, rhclex05), "addNoSort" and
/// "reSort" (clsrtd03, clsrtd0a), and intrinsic data in ascending order.
#[test]
fn sorted_collection() {
    check("oo-sorted", fixture("oo-sorted-mf"));
    check("oo-dictkeys", fixture("oo-dictkeys-mf"));
}

/// A collection "sends one object the "equal" message, passing it the other as a parameter" (OO
/// Programming with Object COBOL 7.1), "equal" (clbase0t) and "hash" (clbase0x) written in COBOL,
/// as collectn.cbl, sequence.cbl, dynarray.cbl, valueset.cbl and bag.cbl of Personal COBOL 1.1 send
/// them: an OrderedCollection, an Array, an Association, a ValueSet and a Bag.
#[test]
fn collections_send_equal() {
    check("oo-collection-equal", fixture("oo-collection-equal-mf"));
}

/// The methods of the sequenced collections which look for elements: "firstIndexOf",
/// "lastIndexOf" (clseqn0h, clseqn0p), "isat" (cldyar0i), "firstIndexOfIdentity", "isatIdentity"
/// (clseqn0i, clseqn0m) and "indexOfSubCollection" (clseqn0q); "replaceAll" (clseqn0w),
/// "addAllFirst" (clordc03), "addSubCollectionLast" (clordc0b) and "atAllPut" (clseqn01); and
/// "addSubCollectionFirst" with a Bag, which raises an exception (clordc0a).
#[test]
fn sequenced_collections() {
    check("oo-sequences", fixture("oo-sequences-mf"));
}

/// What the pages of the sequenced collections do not tell, refused as in the interpreter:
/// indices in the other order (clseqn0h), identity of elements "ofValues" (clseqn0i), an empty
/// subcollection (clseqn0q).
#[test]
fn sequenced_collections_refused() {
    let make = "INVOKE CharacterArray \"withLengthValue\" USING I X RETURNING S\nMOVE 2 TO L\n";
    check_library("oo-sequences-range", &format!("{make}INVOKE OrderedCollection \"ofReferences\" USING I RETURNING D\n\
        INVOKE D \"add\" USING S\nINVOKE D \"add\" USING S\nMOVE 1 TO I\nINVOKE D \"firstIndexOf\" USING S L I RETURNING L"));
    check_library("oo-sequences-identity", &format!("{make}INVOKE Array \"ofValues\" USING COBOLComp5 L RETURNING D\n\
        INVOKE D \"atAllPut\" USING I\nINVOKE D \"firstIndexOfIdentity\" USING I L L RETURNING L"));
    check_library("oo-sequences-empty", &format!("{make}INVOKE OrderedCollection \"ofReferences\" USING I RETURNING D\n\
        INVOKE OrderedCollection \"ofReferences\" USING I RETURNING T\nINVOKE D \"add\" USING S\nMOVE 1 TO L\n\
        INVOKE D \"indexOfSubCollection\" USING T L RETURNING L"));
}

/// "removeFirstandFinalize" and "removeLastandFinalize" (cldyar0r, cldyar0s), which send
/// "finalize" to the elements of a collection of objects, as dynarray.cbl of Personal COBOL 1.1
/// does: a method written in COBOL, or that of Base, and refuse a message to the collection from
/// such a method.
#[test]
fn remove_and_finalize() {
    check("oo-finalize", fixture("oo-finalize-mf"));
}

/// The methods of Array, OrderedCollection and SortedCollection which make a new collection of their
/// species (clseqn04 to clseqn09, clseqn0l, clseqn0x, cldyar0c to cldyar0g, cldyar0q, clordc0c,
/// clcoll0e, clcoll0f), and "replaceSubCollection" (clseqn0z).
#[test]
fn copies_of_sequenced_collections() {
    check("oo-copies", fixture("oo-copies-mf"));
}

/// The methods of Collection which the collections inherit (clcoll02 to clcoll0y, clcoll12),
/// "copy" of a Bag (clbagg04), "atNoGC" (cldyar05) and "grow" of an Array (clseqn0j).
#[test]
fn conversions_of_collections() {
    check("oo-conversions", fixture("oo-conversions-mf"));
}

/// The iterator methods of the collections, which pass each element to the method of a Callback
/// (opfwcl; clcoll0k, clcoll0b, clcoll0h, clcoll0v, clcoll0w, clcoll11, clseqn03, clseqn0b,
/// clseqn0c, clseqn0e, clseqn0f, clseqn0n, clseqn0u, clseqn0y, clseqn10, clseqn12, cldyar0b,
/// cldyar0k, cldyar0m, cldyar0t, clbagg05, clvalu06, clvalu07, clvalu0g).
#[test]
fn iterators_of_collections() {
    check("oo-iterators", fixture("oo-iterators-mf"));
}

/// Methods of the collections, each with its page (clordc01, clordc02, clordc05, cldyar07, cldyar09,
/// cldyar0j, cldyar0n, cldyar0p, clcoll0p, clcoll0u, clseqn0k, clsrtd02, clcoll05, clcoll0o,
/// clbagg06).
#[test]
fn collection_pages() {
    check("oo-collection-pages", fixture("oo-collection-pages-mf"));
}

/// "asSortedCollection", "asDefaultSortedCollection" and "asSortedCollectionWithSort" (clcoll07, clcoll10, clcoll13),
/// "deepCopy" (clcoll0g, cldyar0h, clsrtd0d) and "deepFinalizeWithDepth" (clcoll0m).
#[test]
fn whole_collections() {
    check("oo-collection-deep", fixture("oo-collection-deep-mf"));
}

/// Items of the OBJECT-STORAGE of SELF passed to a method of another object of the same class
/// (HRLHLHPDF90D), as `micro_focus_object_storage_passed_to_another_object` of the interpreter.
#[test]
fn object_storage_passed_to_another_object() {
    check("oo-object-storage-arguments", fixture("oo-object-storage-arguments-mf"));
}

/// "deepCopy" (clcoll0g, clseqn0a, cldyar0h) of elements written in COBOL, which it sends "copy"
/// (collectn.cbl, sequence.cbl and dynarray.cbl): their own, or "copy" of Base (clbase0d); and a
/// "copy" which gives back null, a class object and an object with a delegate, which fail, as in
/// `micro_focus_deep_copy_of_objects_written_in_cobol` of the interpreter.
#[test]
fn deep_copy_of_objects_written_in_cobol() {
    let source = fixture("oo-deep-copy-mf");
    check("oo-deep-copy", source.clone());
    let plain = "    MOVE 20 TO K\n    INVOKE Plain \"new\" RETURNING A\n    INVOKE A \"setKey\" USING K\n";
    let changed = [
        source.replace("    INVOKE Item \"new\" RETURNING R\n    INVOKE R \"setKey\" USING Key\n", "    SET R TO NULL\n"),
        source.replace(plain, "    INVOKE Plain \"new\" RETURNING A\n    INVOKE A \"class\" RETURNING A\n"),
        source.replace(plain, &format!("{plain}    INVOKE Plain \"new\" RETURNING B\n    INVOKE A \"setDelegate\" USING B\n")),
    ];
    for (n, s) in changed.into_iter().enumerate() {
        assert_ne!(s, source);
        check(&format!("oo-deep-copy-refused{n}"), s);
    }
}

/// A method of the class library which gives back a number to an item of OBJECT-STORAGE of an
/// object or of its class object, alone or in a group, or of WORKING-STORAGE or LOCAL-STORAGE of
/// a method: the object or class object which has the item has the area which the class library
/// puts it into.
#[test]
fn returning_to_data_of_objects() {
    check("oo-returning-storage", fixture("oo-returning-storage-mf"));
    // WORKING-STORAGE of a method with OOCTRL(-W), which all its invocations share (cyadir): a
    // static Cobol.Area, which the class library puts bytes into.
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/oo-returning-storage-mf.cbl", env!("CARGO_MANIFEST_DIR"));
    let fixed = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    let shared = format!("      $SET OOCTRL(-W)\n{fixed}")
        .replace("       LOCAL-STORAGE SECTION.\n", "       WORKING-STORAGE SECTION.\n       01 Ws PIC S9(9) COMP-5.\n       LOCAL-STORAGE SECTION.\n")
        .replace("           INVOKE L \"size\" RETURNING Ls\n", "           INVOKE L \"size\" RETURNING Ls\n           INVOKE L \"size\" RETURNING Ws\n")
        .replace("           DISPLAY Gn \" \" Gt\n", "           DISPLAY Gn \" \" Gt \" \" Ws\n");
    assert!(shared.contains("RETURNING Ws") && shared.contains("Gt \" \" Ws"));
    check("oo-returning-shared", free(&shared));
}

/// The item of RETURNING of a method is the storage of the one of the INVOKE (HRLHLHDPF602, HRLHLHPDF307), which Java copies
/// before and after it: an edited item, one which the method does not set, one it reads first, and one in OBJECT-STORAGE.
#[test]
fn returning_of_methods_is_the_item_of_invoke_hrlhlhdpf602_hrlhlhpdf907() {
    check("returning-storage-invoke", fixture("returning-storage-invoke-mf"));
}

/// [MF] A part of an item after RETURNING of INVOKE (HRLHLHCLANU045F005, HRLHLHPDF90D), of a method written in COBOL and of "getValue" of
/// CharacterArray (clchar0p): only it is set, and it counts as before the INVOKE (ANSI X3.23-1985, 4.3.8, page IV-18).
#[test]
fn part_of_the_item_after_returning_of_invoke_hrlhlhpdf90d() {
    check("invoke-returning-part", fixture("invoke-returning-part-mf"));
    for (name, text) in [
        ("invoke-returning-part-far-mf", "T(8:4) is not within its 10 characters"),
        ("invoke-returning-part-size-mf", "fill gives back L, which is not described as T"),
        ("invoke-returning-part-short-mf", "puts 6 characters into T, which has 4"),
        ("invoke-returning-part-number-mf", "the method \"size\" gives back PIC S9(9) COMP-5, but T is not described so"),
        ("invoke-returning-part-object-mf", "the method \"asUppercase\" gives back an object reference, but T is not one"),
    ] {
        assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), "A\nFAILED", "{name}");
        check(name, fixture(name));
        let failures = java_failures(name, &[vec![fixture(name)]], Dialect::MicroFocus);
        assert!(failures.contains(text), "{name}: {failures}");
    }
}

/// [MF] The item after RETURNING of INVOKE is found once, before the INVOKE (ANSI X3.23-1985, 4.3.8, page IV-18): "hash" in COBOL, which the
/// class library asks, and the initialization of a class do not move it, nor what a method inside gives back.
#[test]
fn item_after_returning_of_invoke_is_found_once_ansi_1985_iv_18() {
    for name in ["invoke-returning-asked-mf", "invoke-returning-subscript-mf"] {
        let path = format!("{}/../../apps/cobaltite-cli/tests/compile/{name}.shows", env!("CARGO_MANIFEST_DIR"));
        let shown = std::fs::read_to_string(path).unwrap();
        let expected: String = shown.lines().filter(|l| !l.starts_with("exit") && !l.starts_with('!')).map(|l| format!("{l}\n")).collect();
        assert_eq!(common::interpreted_by(&[fixture(name)], Dialect::MicroFocus), expected, "{name}");
        check(name, fixture(name));
    }
}

/// [MF] An error of an INVOKE which goes on after the initialization of a class or a method in COBOL which the class library called has the
/// position of the INVOKE, in Java as in the interpreter, and not that of the end of the method.
#[test]
fn position_of_an_invoke_which_goes_on_after_a_method_opfwcl() {
    for (name, line) in [("init", 15), ("sort", 24), ("finalize", 25), ("signal", 31)] {
        let name = format!("invoke-again-position-{name}-mf");
        let at = format!("{}:{line}:5: ", common::source_name(0));
        let interpreted = common::interpreted_failure(&[fixture(&name)], Dialect::MicroFocus);
        assert!(interpreted.starts_with(&at), "{name}: {interpreted}");
        let failures = java_failures(&name, &[vec![fixture(&name)]], Dialect::MicroFocus).replace("\r\n", "\n");
        assert!(failures.contains(&format!("{interpreted}\n")), "{name}: {interpreted}, but Java tells {failures}");
    }
}

/// The same item after USING and RETURNING of an INVOKE (HRLHLHDPF602): one storage in Java too, but not for object
/// references, which are copied where the method uses the parameter only before it sets what it returns, and else refused.
#[test]
fn the_same_item_after_using_and_returning_of_invoke_hrlhlhdpf602() {
    let source = |own: &str| {
        let method = |name: &str, item: &str, procedure: &str| {
            format!("METHOD-ID. \"{name}\".\nLINKAGE SECTION.\n01 P {item}.\n01 L {item}.\nPROCEDURE DIVISION USING P RETURNING L.\n    {procedure}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n")
        };
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. RIMAIN.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Twin IS CLASS \"twin\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 O OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 N PIC 9(3) VALUE 5.\nPROCEDURE DIVISION.\n    INVOKE Twin \"new\" RETURNING O\n\
             INVOKE O \"both\" USING N RETURNING N\n    DISPLAY N\n    SET A TO NULL\n    INVOKE O \"own\" USING A RETURNING A\n    IF A = O DISPLAY \"own\" END-IF\n    STOP RUN.\nEND PROGRAM RIMAIN.\n\
             CLASS-ID. Twin INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Twin IS CLASS \"twin\"\n    Base IS CLASS \"base\".\nOBJECT.\n{}{}END OBJECT.\nEND CLASS Twin.\n",
            method("both", "PIC 9(3)", "MOVE 7 TO L\n    DISPLAY P\n    ADD 1 TO P\n    DISPLAY L"),
            method("own", "OBJECT REFERENCE", own),
        )
    };
    let before = source("IF P = NULL DISPLAY \"null\" END-IF\n    SET L TO SELF");
    assert_eq!(common::interpreted_by(&[before.clone()], Dialect::MicroFocus), "007\n008\n008\nnull\nown\n");
    check("returning-invoke-using", before);
    // The target of an INVOKE is read before what the INVOKE returns is set: the way to walk a list.
    let walked = source("INVOKE P \"yourself\" RETURNING L").replace("SET A TO NULL", "SET A TO O").replace(
        "END OBJECT.\n",
        "METHOD-ID. \"yourself\".\nLINKAGE SECTION.\n01 L OBJECT REFERENCE.\nPROCEDURE DIVISION RETURNING L.\n    SET L TO SELF\n    EXIT METHOD.\nEND METHOD \"yourself\".\nEND OBJECT.\n",
    );
    assert_eq!(common::interpreted_by(&[walked.clone()], Dialect::MicroFocus), "007\n008\n008\nown\n");
    check("returning-invoke-target", walked);
    let after = source("SET L TO SELF\n    IF P = NULL DISPLAY \"null\" END-IF");
    let errors = common::translated_together(&[after], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    let refused = "with A after USING BY REFERENCE and A after RETURNING, which are the same storage (HRLHLHDPF602), and which Java copies here";
    assert!(errors.iter().any(|e| e.contains("CALL or INVOKE of ") && e.contains(refused)), "{errors:?}");
}

/// Instances of Association and of its clones: "key" and "keyData" (classn0k, classn0l), "getkey"
/// and "getData" (classn0e, classn0b), "setkey" and "setData" (classn0r, classn0q), and the sizes
/// and templates of the parts (classn0c, classn0f, classn04, classn0m, classn0d, classn0g,
/// classn05, classn0n, classn02, classn0t).
#[test]
fn association_instances() {
    check("oo-associations", fixture("oo-associations-mf"));
}

/// A Dictionary "ofAssociations", which stores instances of Association (cldict0r, opfwcl):
/// "add" (cldict01), "at" (cldict05), "atPut" (cldict07), "associationAt" (cldict02),
/// "includesAssociation" (cldict0p), "removeAssociation" (cldict0y), "includesKey" (cldict0j),
/// "removeKey" (cldict0z), "size", "isEmpty", and "at" of a key which it does not have, which
/// raises an exception (cldict05).
#[test]
fn dictionary_of_associations() {
    check("oo-dictassoc", fixture("oo-dictassoc-mf"));
}

/// The Dictionary family of the class library: a Dictionary "ofValues" ("occurrencesOf",
/// "includes", "keyAtData", "atOrNil", "keys", "copy", "basicCopy", "deepCopy",
/// "copyEmptyWithSize", "grow": cldict0q, cldict0i, cldict0k, cldict06, cldict0l, cldict0a,
/// cldict08, cldict0d, cldict0b, cldict14), an IdentityDictionary of "ofValuesAuto" (cldict0v), a
/// Dictionary "ofAssociations" (cldict01, cldict0p, cldict0y, cldict03, cldict0c, cldict10,
/// cldict0s, cldict0g), the SystemDictionary (clsyst01 to clsyst08), a SymbolTable (clsymb01,
/// clsymb02, clsymb04), CobolComp5Association (clcmpa00), the methods of an Association (classn0j,
/// classn0a, classn0o, classn0i, classn0h, classn0s, classn08, classn07, classn01), and "remove",
/// which raises an exception (cldict0x).
#[test]
fn dictionary_family() {
    check("oo-dictionaries", fixture("oo-dictionaries-mf"));
}

/// The program of `dictionary_family` up to its Dictionary "ofValues" D, of a clone C of
/// Association of keys of three characters and data of COBOLComp5, then `statements`.
fn dictionaries(statements: &str) -> String {
    let all = fixture("oo-dictionaries-mf");
    let start = all.find("    MOVE 42 TO V\n    INVOKE D \"occurrencesOf\"").expect("the start of the statements");
    format!("{}{statements}\n    STOP RUN.\n", &all[..start])
}

/// What the pages of the Dictionary family and the source of Personal COBOL 1.1 leave open, refused
/// as in the interpreter, and what raises an exception.
#[test]
fn dictionary_family_as_in_the_interpreter() {
    let groups = [
        "MOVE 42 TO V\nINVOKE D \"keyAtData\" USING V RETURNING K",
        "MOVE 9 TO V\nINVOKE D \"keyAtData\" USING V RETURNING K",
        "INVOKE D \"keyAtDataByIdentity\" USING V RETURNING K",
        "INVOKE Dictionary \"ofReferences\" USING N RETURNING E",
        "INVOKE D \"data\" RETURNING E",
        "INVOKE D \"do\" USING E",
        "MOVE 0 TO W\nINVOKE D \"deepFinalizeWithDepth\" USING W RETURNING P",
        "INVOKE D \"removeAllAssociations\" USING D",
        "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nINVOKE E \"removeAllAssociations\" USING D",
        "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nMOVE \"abc\" TO K\nINVOKE C \"key\" USING K RETURNING A\nINVOKE E \"removeAssociation\" USING A",
        "INVOKE SystemDictionary \"new\" RETURNING E",
        "MOVE \"MFCLtest\" TO Y\nINVOKE SystemDictionary \"at\" USING Y RETURNING P",
        "INVOKE SystemDictionary \"at\" USING K RETURNING P",
        "MOVE ALL \"a\" TO Z\nINVOKE SystemDictionary \"atz\" USING Z RETURNING P",
        "INVOKE SymbolTable \"new\" RETURNING E\nMOVE \"abc\" TO Y\nINVOKE E \"atPut\" USING Y D",
        "INVOKE SymbolTable \"new\" RETURNING E\nINVOKE E \"at\" USING Y RETURNING P",
        "MOVE \"abc\" TO K\nINVOKE C \"key\" USING K RETURNING A\nMOVE 2 TO W\nINVOKE A \"equalbyLengthValue\" USING W K RETURNING R",
        "INVOKE C \"key\" USING K RETURNING A\nINVOKE A \"asCharacterArray\" RETURNING P",
        "INVOKE Association \"key\" USING D RETURNING A\nINVOKE A \"hash\" RETURNING L",
        "INVOKE C \"key\" USING K RETURNING A\nINVOKE A \"deepCopy\" RETURNING P",
        // "finalize" of a dictionary "ofAssociations" destroys the associations first (cldict0h).
        "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nMOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE C \"keyData\" USING K V RETURNING A\n\
         INVOKE E \"add\" USING A\nINVOKE Dictionary \"ofValues\" USING Association N RETURNING O\nINVOKE O \"atPut\" USING D D\n\
         INVOKE O \"finalize\" RETURNING O\nINVOKE D \"size\" RETURNING L\nDISPLAY L\nINVOKE E \"finalize\" RETURNING E\nIF E = NULL DISPLAY \"null\" END-IF\n\
         INVOKE A \"getData\" RETURNING V",
    ];
    for (n, g) in groups.into_iter().enumerate() {
        check(&format!("oo-dictionaries-{n}"), dictionaries(g));
    }
}

/// A program with a clone of Association of a key of three characters and data of COBOLComp5,
/// a Dictionary "ofAssociations" of it, D, and an association in it, A, then `statements`.
fn associations(statements: &str) -> String {
    format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Association IS CLASS \"associtn\"\n    Dictionary IS CLASS \"dictinry\"\n    \
         IdentityDictionary IS CLASS \"idictnry\"\n    CharacterArray IS CLASS \"chararry\"\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n\
         01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
         01 N PIC S9(9) COMP-5 VALUE 3.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n01 X PIC X(6) VALUE \"banana\".\n\
         PROCEDURE DIVISION.\n    INVOKE cobolpicx \"newClass\" USING N RETURNING T\n    SET S TO COBOLComp5\n    INVOKE Association \"newClass\" USING T S RETURNING C\n    \
         INVOKE Dictionary \"ofAssociations\" USING C N RETURNING D\n    MOVE \"abc\" TO K\n    MOVE 42 TO V\n    INVOKE C \"keyData\" USING K V RETURNING A\n    \
         INVOKE D \"add\" USING A\n{statements}\n    STOP RUN.\n"
    )
}

/// An IdentityDictionary "ofAssociations", which finds "the same object reference as myKey"
/// (clidic00), and as in the interpreter: another association with the key of one which it holds,
/// which is not added and is included (cldict01, cldict0p, dictinry.cbl of Personal COBOL 1.1),
/// "removeAssociation" of it (cldict0y), "includes" of the data (cldict0i), and refused "setkey" of
/// one which it holds and an instance of another template (cldict0r).
#[test]
fn dictionary_of_associations_as_in_the_interpreter() {
    let other = "MOVE 1 TO V\nINVOKE C \"keyData\" USING K V RETURNING B\n";
    let groups = [
        associations(
            "INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\nINVOKE CharacterArray \"withLengthValue\" USING N X RETURNING T\n\
             INVOKE IdentityDictionary \"ofAssociations\" USING Association N RETURNING D\nINVOKE Association \"key\" USING S RETURNING A\n\
             INVOKE D \"add\" USING A\nINVOKE D \"includesKey\" USING T RETURNING R\nDISPLAY R\nINVOKE D \"includesKey\" USING S RETURNING R\nDISPLAY R\n\
             INVOKE D \"at\" USING S RETURNING P\nIF P = NULL DISPLAY \"null\" END-IF\nINVOKE D \"atPut\" USING S T\nINVOKE A \"getData\" RETURNING P\n\
             IF P = T DISPLAY \"data\" END-IF",
        ),
        associations(&format!("{other}INVOKE D \"add\" USING B")),
        associations(&format!("{other}INVOKE D \"includesAssociation\" USING B RETURNING R")),
        associations(&format!("{other}INVOKE D \"removeAssociation\" USING B")),
        associations("MOVE \"xyz\" TO K\nINVOKE A \"setkey\" USING K"),
        associations("INVOKE Association \"key\" USING D RETURNING B\nINVOKE D \"add\" USING B"),
        associations("INVOKE D \"includes\" USING V RETURNING R"),
        associations("MOVE \"xyz\" TO K\nINVOKE D \"associationAt\" USING K RETURNING B"),
    ];
    for (n, g) in groups.into_iter().enumerate() {
        check(&format!("oo-dictassoc-{n}"), g);
    }
}

/// INVOKE ... AS, which "uses the data item as an instance of the cloned class" (opfwin): "size",
/// "sizeInBytes", "isComp5", "isCompX", "display" and "setValue" (clintr0l, clintr0n, clcmp50a,
/// clcmpx09, clpicx0f, clintr0k), and "hash", which is not executed.
#[test]
fn invoke_as() {
    check("oo-invoke-as", fixture("oo-invoke-as-mf"));
}

/// Classes which inherit from Dependent, whose superclass is Base (cldepn00), and its methods as
/// dependnt.cbl of Personal COBOL 1.1 has them: "changed" goes to the dependent with its parameter.
#[test]
fn dependent() {
    check("oo-dependent", fixture("oo-dependent-mf"));
}

/// The source of Dependent in the run, as dependnt.cbl of Personal COBOL 1.1, is the class of the
/// file "dependnt" (cldepn00), as `micro_focus_dependent_of_the_run_pcw` of the interpreter.
#[test]
fn dependent_of_the_run_pcw() {
    let source = |name: &str| {
        let path = format!("{}/../../apps/cobaltite-cli/tests/compile/dependent-source/{name}.cbl", env!("CARGO_MANIFEST_DIR"));
        free(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
    };
    let group = vec![fixture("oo-dependent-source-mf"), source("dependnt"), source("model")];
    check_groups_by("oo-dependent-source", &[group], &[], Dialect::MicroFocus);
}

/// "asArray" and "asOrderedCollection" (clcoll03, clcoll12) of a Bag, a ValueSet and an
/// IdentitySet with one element or none, and "size" and "compareTo" into a binary item without a
/// sign (HRLHLHOOXT07), as `micro_focus_unordered_with_one_element_or_none_pcw` of the interpreter.
#[test]
fn unordered_with_one_element_or_none_pcw() {
    check("oo-unordered-one", fixture("oo-unordered-one-mf"));
}

/// Dependents of objects of the class library which inherit from Dependent: a CharacterArray and
/// an OrderedCollection, which are Collections (clcoll00), and a Callback, an entryCallback
/// (clentr00); "addDependent" (cldepn01), "changed" (cldepn02), "removeDependent" (cldepn07); and
/// "copy" (clbase0d) of one with dependents, which is refused.
#[test]
fn dependent_library() {
    check("oo-dependent-library", fixture("oo-dependent-library-mf"));
    // As `micro_focus_dependent` of the interpreter: "removeDependencies" (cldepn06), "finalize",
    // a Filename, whose superclass is Base (clflnm00), and "asArray" (clcoll03), "addAll"
    // (clcoll02) and "deepCopy" (clcoll0g), which copy one with dependents.
    let class = |name: &str, file: &str, method: &str| {
        format!(
            "CLASS-ID. {name} INHERITS FROM Dependent.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {name} IS CLASS \"{file}\"\n    Dependent IS CLASS \"dependnt\".\n\
             OBJECT.\n{method}END OBJECT.\nEND CLASS {name}.\n"
        )
    };
    let others = [
        class("Account", "account", "METHOD-ID. \"greet\".\nPROCEDURE DIVISION.\n    DISPLAY \"hello\"\n    EXIT METHOD.\nEND METHOD \"greet\".\n"),
        class(
            "Clerk",
            "clerk",
            "METHOD-ID. \"changed\".\nLINKAGE SECTION.\n01 L OBJECT REFERENCE.\nPROCEDURE DIVISION USING L.\n    DISPLAY \"own\"\n    INVOKE L \"greet\"\n    \
             EXIT METHOD.\nEND METHOD \"changed\".\n",
        ),
    ];
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Clerk IS CLASS \"clerk\"\n    \
             CharacterArray IS CLASS \"chararry\"\n    OrderedCollection IS CLASS \"ordrdcll\"\n    Filename IS CLASS \"filename\".\nDATA DIVISION.\n\
             WORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 F OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n\
             01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 FN PIC X(6) VALUE \"a.txt\".\n01 N PIC S9(9) COMP-5 VALUE 6.\n01 X PIC X(6) VALUE \"banana\".\n\
             PROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING A\n    INVOKE Account \"new\" RETURNING B\n    INVOKE Clerk \"new\" RETURNING C\n\
             INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING S\n    INVOKE OrderedCollection \"ofReferences\" USING N RETURNING O\n\
             {statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let runs = [
        "INVOKE S \"addDependent\" USING C\nINVOKE S \"removeDependencies\"\nINVOKE S \"changed\" USING A\nINVOKE A \"addDependent\" USING O\n\
         INVOKE O \"addDependent\" USING C\nINVOKE O \"finalize\" RETURNING O\nINVOKE A \"changed\" USING A\nINVOKE C \"finalize\" RETURNING C\n\
         INVOKE S \"addDependent\" USING B\nINVOKE S \"size\" RETURNING N\nDISPLAY N",
        "INVOKE Filename \"withLengthValue\" USING N FN RETURNING F\nINVOKE A \"addDependent\" USING F",
        "INVOKE S \"addDependent\" USING C\nINVOKE S \"asArray\" RETURNING P",
        "INVOKE S \"addDependent\" USING C\nINVOKE O \"addAll\" USING S",
        "INVOKE S \"addDependent\" USING C\nINVOKE A \"addDependent\" USING S\nINVOKE O \"add\" USING S\nINVOKE O \"deepCopy\" RETURNING P",
    ];
    check_runs("oo-dependent-library-runs", client, &others, &runs);
}

/// "becomes" of Base, "Change references to this object to point to lnkObject and vice versa"
/// (clbase04).
#[test]
fn becomes() {
    check("oo-becomes", fixture("oo-becomes-mf"));
}

/// ThreadedCallback, which "starts a new thread for each "invoke" message" (clmclb02).
#[test]
fn threaded_callback_refused() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           ThreadedCallback IS CLASS \"mcallbck\".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 M PIC X(5) VALUE \"greet\".
       PROCEDURE DIVISION.
           INVOKE ThreadedCallback \"new\" USING C M RETURNING C
           STOP RUN.
";
    let errors = refused(source);
    let why = "not supported: ThreadedCallback, which \"starts a new thread for each \"invoke\" message\" (clmclb02), as threads are not executed";
    assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
}

/// RecursiveSet, "a private class which is used by the class library to prevent recursive display
/// of collections" (clrcrs00), to which collectn.cbl sends "includes", "add" and "remove" in
/// "display" (clrcrs02, clrcrs07, clrcrs09): refused as a class, here with "includes".
#[test]
fn recursive_set_refused() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           RecursiveSet IS CLASS \"recurset\".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE RecursiveSet \"includes\" USING O RETURNING R
           STOP RUN.
";
    let why = "not supported: RecursiveSet, \"a private class which is used by the class library to prevent recursive display of collections\" (clrcrs00)";
    // Each of its methods, whose pages are there twice, for the class (clrcrs03) and for its
    // instances (clrcrszz).
    for (page, statement) in [
        ("clrcrs06, clrcrs07", "INVOKE RecursiveSet \"includes\" USING O RETURNING R"),
        ("clrcrs01, clrcrs02", "INVOKE RecursiveSet \"add\" USING O"),
        ("clrcrs04, clrcrs05", "INVOKE RecursiveSet \"getSet\" RETURNING O"),
        ("clrcrs08, clrcrs09", "INVOKE RecursiveSet \"remove\" USING O"),
    ] {
        let errors = refused(&source.replace("INVOKE RecursiveSet \"includes\" USING O RETURNING R", statement));
        assert!(errors.iter().any(|e| e.contains(why)), "{page}: {errors:?}");
    }
}

/// Methods of the intrinsic classes with INVOKE ... AS (clintr00, clcmp500, clcmpx00, clpicx00,
/// clpi3200, clpixt00), and where the pages are silent the class-library source of Personal COBOL
/// for Windows 1.1 (intrnsic.cbl, comp5.cbl, compx.cbl, picx.cbl).
#[test]
fn intrinsic_methods() {
    check("oo-intrinsic", fixture("oo-intrinsic-mf"));
}

/// Instances of the intrinsic classes, which "new", "withValue", "withLength" and "withLengthValue"
/// make (clintr0i, clintr0q, clpicx0p, clpicx0q), and the methods which take or give back one.
#[test]
fn intrinsic_objects() {
    check("oo-intrinsic-objects", fixture("oo-intrinsic-objects-mf"));
}

/// SignedCobolComp5, which "stores a signed COBOL pic x(n) comp-5" (clscm500), with the comparisons
/// of its own with a sign (clscm506, clscm505), and in a SortedCollection of values.
#[test]
fn signed_comp5() {
    check("oo-signed-comp5", fixture("oo-signed-comp5-mf"));
}

/// "setDelegate" of Base, whose delegate "acts as the delegate for this object if the message is not
/// understood" (clbase1x, cldelg00), and "removeDelegate" (clbase1r).
#[test]
fn delegation() {
    check("oo-delegate", fixture("oo-delegate-mf"));
}

/// The programs of `micro_focus_delegation` of the tests of the interpreter: a delegate of a class
/// with "doesNotUnderstand", and what the pages do not tell, refused as there.
#[test]
fn delegation_as_in_the_interpreter() {
    let class = |head: &str, word: &str, file: &str, object: &str| {
        format!("CLASS-ID. {head}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {word} IS CLASS \"{file}\"\n    Base IS CLASS \"base\".\nOBJECT.\n{object}\nEND OBJECT.\nEND CLASS {word}.\n")
    };
    let not_understood = "METHOD-ID. \"doesNotUnderstand\".\nPROCEDURE DIVISION.\n    DISPLAY \"clerk\"\n    EXIT METHOD.\nEND METHOD \"doesNotUnderstand\".\n";
    let account = class("Account INHERITS FROM Base", "Account", "account", "");
    let clerk = class("Clerk INHERITS FROM Base", "Clerk", "clerk", not_understood);
    let program = |statements: &str| {
        let client = format!(
            "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Clerk IS CLASS \"clerk\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n\
             PROCEDURE DIVISION.\n    INVOKE Account \"new\" RETURNING A\n    INVOKE Clerk \"new\" RETURNING C\n{statements}\n    STOP RUN.\nEND PROGRAM Shop.\n"
        );
        vec![client, account.clone(), clerk.clone()]
    };
    let groups = [
        program("INVOKE A \"setDelegate\" USING C\nINVOKE A \"nothing\"\nDISPLAY \"on\"\nINVOKE A \"display\"\nDISPLAY \".\""),
        program("INVOKE A \"setDelegate\" USING B"),
        program("INVOKE C \"setDelegate\" USING A\nINVOKE C \"nothing\""),
        program("INVOKE Account \"new\" RETURNING B\nINVOKE A \"setDelegate\" USING B\nINVOKE B \"setDelegate\" USING A\nINVOKE A \"nothing\""),
        program("INVOKE A \"setDelegate\" USING C\nINVOKE A \"copy\" RETURNING B"),
        program("INVOKE A \"setDelegate\" USING C\nINVOKE A \"removeDelegate\"\nINVOKE A \"nothing\""),
    ];
    for (n, g) in groups.into_iter().enumerate() {
        check_groups_by(&format!("oo-delegation-{n}"), &[g], &[], Dialect::MicroFocus);
    }
}

/// A CharacterArray or ByteArray of `text`, and `statements`.
fn hexadecimal(class: &str, text: &str, statements: &str) -> String {
    format!(
        "PROGRAM-ID. Shop.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    CharacterArray IS CLASS \"chararry\"\n    ByteArray IS CLASS \"bytearry\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
         01 N PIC S9(9) COMP-5 VALUE {}.\n01 X PIC X(9) VALUE \"{text}\".\n01 H PIC 9(9) COMP-5.\n01 R PIC 99 COMP-5.\n\
         PROCEDURE DIVISION.\n    INVOKE {class} \"withLengthValue\" USING N X RETURNING S\n{statements}\n    STOP RUN.\n",
        text.len()
    )
}

/// "asHEX" (clchar04, clbyar04), which gives back PIC 9(9) COMP-5, up to 4294967295, and
/// "isCompatible" (clchar0y, clbyar0x), and what their pages and that of "charLengthInBytes"
/// (clchar0c) do not tell, refused as in the interpreter.
#[test]
fn hexadecimal_contents() {
    let hex = "INVOKE S \"asHEX\" RETURNING H\nDISPLAY H";
    let compatible = "INVOKE CharacterArray \"withLengthValue\" USING N X RETURNING T\nINVOKE S \"isCompatible\" USING T RETURNING R\nDISPLAY R";
    let groups = [
        hexadecimal("CharacterArray", "1fA0", hex),
        hexadecimal("ByteArray", "FFFFFFFF", hex),
        hexadecimal("CharacterArray", "12 4", hex),
        hexadecimal("CharacterArray", "123456789", hex),
        hexadecimal("CharacterArray", "1f", "INVOKE S \"asHEX\" RETURNING N"),
        hexadecimal("CharacterArray", "ab", compatible),
        hexadecimal("ByteArray", "ab", compatible),
        hexadecimal("CharacterArray", "ab", "INVOKE S \"charLengthInBytes\" USING X RETURNING H"),
    ];
    for (n, g) in groups.into_iter().enumerate() {
        check(&format!("oo-hexadecimal-{n}"), g);
    }
}

/// What the pages of CharacterArray do not tell, as chararry.cbl of Personal COBOL for Windows 1.1
/// does it: the comparisons (clchar0e, clchar0z, clchar0t, clchar0l, clchar11, clchar17), "hash"
/// (clchar0x), "description" (clchar0j), "isCompatible" (clchar0y), "withSpaceTerminator"
/// (clchar1j), "ofValues" (clchar16), "growTo" (clchar0u), "asPicX", "asCOMP5Object" and "concat"
/// with cobolpicx (clchar08, clchar03, clchar0f), ByteArray where picx.cbl agrees (clbyar00), and
/// "setPath" of Filename with a CharacterArray (clflnm0w); and what is refused, as in the
/// interpreter.
#[test]
fn character_array_by_its_source() {
    check_fixture("oo-chararray-source", "oo-chararray-source-mf");
    let groups = [
        hexadecimal("CharacterArray", "abcdefgh", "INVOKE S \"hash\" RETURNING H"),
        hexadecimal("ByteArray", "ab", "INVOKE S \"description\" RETURNING T"),
        hexadecimal("ByteArray", "ab", "MOVE 3 TO N\nMOVE \"AB\" TO X\nINVOKE ByteArray \"withLengthValue\" USING N X RETURNING T\nINVOKE S \"equalsIgnoreCase\" USING T RETURNING R"),
        hexadecimal("ByteArray", "a b", "INVOKE ByteArray \"withSpaceTerminator\" USING X RETURNING T"),
        hexadecimal("ByteArray", "ab", "INVOKE ByteArray \"ofValues\" USING T N RETURNING T"),
        hexadecimal("CharacterArray", "ab", "INVOKE S \"getAddress\" RETURNING T"),
        hexadecimal("CharacterArray", "ab", "INVOKE S \"asHiragana\" RETURNING T"),
        hexadecimal("CharacterArray", "ab", "INVOKE CharacterArray \"getDBCSClass\" RETURNING T"),
        hexadecimal("CharacterArray", "ab", "INVOKE S \"AsUnicode\" RETURNING T"),
        hexadecimal("CharacterArray", "ab", "INVOKE S \"ToOEM\" RETURNING T"),
        hexadecimal("CharacterArray", "ab", "INVOKE CharacterArray \"fromResource\" USING T H RETURNING T"),
        hexadecimal("CharacterArray", "ab", "INVOKE CharacterArray \"initializeClassExtension\" RETURNING R"),
        hexadecimal("CharacterArray", "4x", "INVOKE S \"asCOMP5Object\" RETURNING T"),
        hexadecimal(
            "ByteArray",
            "ab",
            "MOVE ALL X\"0A\" TO X\nMOVE \"ab\" TO X(2:2)\nMOVE \"c\" TO X(5:1)\nMOVE 6 TO N\nINVOKE ByteArray \"withLengthValue\" USING N X RETURNING S\n\
             INVOKE S \"asSeparateLines\" RETURNING T\nMOVE 2 TO N\nINVOKE T \"at\" USING N RETURNING S\nINVOKE S \"display\"",
        ),
    ];
    for (n, g) in groups.into_iter().enumerate() {
        check(&format!("oo-chararray-refused-{n}"), g);
    }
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
/// a class of CLASS-CONTROL as a value (5.1.2), "finalize", which "Destroys the collection"
/// (clcoll0n), and "at" of a key which it does not have (cldict05).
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
/// clvalu0f, clvalu04, clvalu08, clvalu09 of 1.0, clvalu0h), whose "copy" does not copy the
/// elements (clcoll0d), and an IdentityDictionary (clidic00).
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
/// cldyar0l, cldyar08, cldyar01, cldyar04, cldyar0u), "asSeparateLines" of a CharacterArray
/// (clchar09), which gives an OrderedCollection, and its "last" (clseqn0o), and an index out of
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

/// The object which RETURNING of an INVOKE gives a reference for objects of a class has to be of that class, or of one which
/// inherits from it, as with SET (OBJECT REFERENCE, HRLHLHPDF620S008): Java ends there as the interpreter, whose text is
/// checked in tests/objects.rs of cobaltite-interp. ZOO itself puts a Dog into K, a reference for Animal.
#[test]
fn returned_object_of_another_class_hrlhlhpdf620s008() {
    let wrong = "DISPLAY \"start\"\n           INVOKE Animal \"new\" RETURNING D\n           DISPLAY \"not here\"";
    let source = ZOO.replacen("INVOKE Dog \"new\" RETURNING D", wrong, 1);
    assert!(source.contains(wrong));
    check("oo-returned-object-of-another-class", free(&source));
}

/// SET into references for objects of classes of the class library (HRLHLHPDF620S008), by the "Superclass" of the pages and
/// Behavior for class objects (clbeha00): Java takes and refuses what the interpreter does, whose values are checked in
/// tests/objects.rs of cobaltite-interp.
#[test]
fn set_of_library_objects_hrlhlhpdf620s008_clbeha00() {
    let source = fixture("set-library-object-mf");
    check("oo-set-library-object", source.clone());
    let last = "SET ORD TO CHARS";
    for (n, other) in ["SET CLS TO CHARS", "SET CHARS TO CLS", "SET ARR TO ORD"].iter().enumerate() {
        assert!(source.contains(last));
        check(&format!("oo-set-library-object-{n}"), source.replace(last, other));
    }
}

/// The method changes the subscript of the item after RETURNING, to one out of the table and to another occurrence: the
/// object is checked in the occurrence which the INVOKE had (OBJECT REFERENCE, HRLHLHPDF620S008; the item of RETURNING is
/// the one of the INVOKE, HRLHLHDPF602), in Java as in the interpreter.
#[test]
fn returned_object_is_checked_where_the_invoke_put_it_hrlhlhpdf620s008_hrlhlhdpf602() {
    check("oo-returned-object-settled", fixture("returned-object-settled-invoke-mf"));
}

fn refused(source: &str) -> Vec<String> {
    match translated_together(&[free(source)], Dialect::MicroFocus) {
        Ok(_) => panic!("translated:\n{source}"),
        Err(e) => e,
    }
}

/// The access modifiers, FINAL, OVERRIDE, and STATIC in the CLASS-OBJECT paragraph, which change nothing in a correct program
/// (HRLHLHPDFX06).
#[test]
fn method_modifiers_which_change_nothing_hrlhlhpdfx06() {
    check("oo-method-modifiers", fixture("oo-method-modifiers-mf"));
}

/// ABSTRACT methods, with an empty PROCEDURE DIVISION or none, SYNC, GET PROPERTY and SET PROPERTY, and methods named "static",
/// SYNC and GET (HRLHLHPDFX06).
#[test]
fn abstract_methods_and_properties_hrlhlhpdfx06() {
    check("oo-method-abstract", fixture("oo-method-abstract-mf"));
}

/// A STATIC item and a constant of level 78 named by their class in its methods (GUID-CF8F85BD, HRLHLHCPRO01U992, GUID-AD6B1202).
#[test]
fn static_item_by_its_class_guid_cf8f85bd() {
    check("oo-static-item", fixture("oo-static-item-mf"));
}

/// The STATIC item by TYPE and the name of the class and with a subscript (GUID-CF8F85BD), and the items of the object by SELF,
/// also as a literal (GUID-C5989ABA).
#[test]
fn static_item_by_type_and_with_subscripts_guid_cf8f85bd() {
    check("oo-type-static", fixture("oo-type-static-mf"));
}

/// The STATIC item of another class of the source is refused, as `run` refuses it (GUID-1DFADC8F).
#[test]
fn static_item_of_another_class_refused_guid_1dfadc8f() {
    let source = "CLASS-ID. D INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    D IS CLASS \"d\"\n    Base IS CLASS \"base\".\nWORKING-STORAGE SECTION.\n\
                  01 N PIC 9 VALUE 1 STATIC PUBLIC.\nEND CLASS D.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. MAINP.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\n\
                  CLASS-CONTROL.\n    D IS CLASS \"d\".\nPROCEDURE DIVISION.\n    DISPLAY D::N\n    STOP RUN.\nEND PROGRAM MAINP.\n";
    let errors = translated_together(&[source.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(format!("{errors:?}").contains("not supported: N, which belongs to another program"), "{errors:?}");
}

/// The point UDT058, a method with the name of a PRIVATE one of the superclass (HRLHLHPDFX06): not translated by default, and
/// with `unguaranteed` as the interpreter executes it.
#[test]
fn private_method_of_the_same_name_udt058_hrlhlhpdfx06() {
    let source = fixture("oo-method-private-mf");
    let errors = translated_together(std::slice::from_ref(&source), Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(matches!(errors.as_slice(), [one] if one.contains("has a PRIVATE method of this name") && one.contains("(UDT058 ")), "{errors:?}");
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UDT058=unguaranteed").unwrap();
    common::with_rules(rules, || check("oo-method-private", source));
}

/// The point UDT065, STATIC on an item of which each object (HRLHLHPDF305) or each call (HRLHLHPDF306, HRLHLHPDFX02) has a copy: not
/// translated by default, and with `unguaranteed` as the interpreter executes it.
#[test]
fn static_on_items_with_copies_udt065_hrlhlhpdf305_hrlhlhpdf306_hrlhlhpdfx02() {
    let source = fixture("oo-static-copies-mf");
    let errors = translated_together(std::slice::from_ref(&source), Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.len() == 4 && errors.iter().all(|e| e.contains("not supported: STATIC of ") && e.contains("(UDT065 ")), "{errors:?}");
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take("UDT065=unguaranteed").unwrap();
    common::with_rules(rules, || check("oo-static-copies", source));
}

/// The phrases of METHOD-ID which `run` refuses are not translated either (HRLHLHPDFX06; ASYNC, L~sgAzfTLui2B4yRxcgBDA of Visual COBOL 12.0).
#[test]
fn method_modifiers_refused_hrlhlhpdfx06() {
    let shared = std::fs::read_to_string(format!("{}/../../apps/cobaltite-cli/tests/compile/oo-method-modifiers-mf.cbl", env!("CARGO_MANIFEST_DIR"))).unwrap().replace("\r\n", "\n");
    for (phrase, expected) in [
        ("\"both\" STATIC", "not supported: STATIC of a method in the OBJECT paragraph"),
        ("\"both\" EXTENSION", "not supported: EXTENSION of a method"),
        ("\"both\" IS ABSTRACT", "has the ABSTRACT method \"both\" and is not ABSTRACT itself"),
        ("\"both\" REDEFINE", "not supported: REDEFINE of a method"),
        ("\"both\" ASYNC", "not supported: ASYNC of a method"),
        ("\"both\" ASYNC-VALUE", "not supported: ASYNC-VALUE of a method"),
        ("\"both\" ASYNC-VOID", "not supported: ASYNC-VOID of a method"),
        ("GET PROPERTY both", "a method with GET PROPERTY has no USING and has RETURNING"),
        ("SET PROPERTY both", "a method with SET PROPERTY has one parameter after USING and no RETURNING"),
    ] {
        let source = shared.replace("METHOD-ID. \"both\" PROTECTED INTERNAL.", &format!("METHOD-ID. {phrase}."));
        assert_ne!(source, shared);
        let errors = refused(&source);
        assert!(errors.iter().any(|e| e.contains(expected)), "{phrase}: {errors:?}");
    }
    // An ABSTRACT method of a class extension.
    let extension = "CLASS-ID. More EXTEND Square.\nOBJECT SECTION.\nCLASS-CONTROL.\n    More IS CLASS \"more\"\n    Square IS CLASS \"square\".\n\
                     OBJECT.\nMETHOD-ID. \"more\" ABSTRACT.\nEND METHOD \"more\".\nEND OBJECT.\nEND CLASS More.\n";
    let errors = translated_together(&[fixture("oo-method-abstract-mf"), extension.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: ABSTRACT of the method \"more\" in the class extension ")), "{errors:?}");
    // A class which is not ABSTRACT without a method of its own for an inherited ABSTRACT one.
    let source = fixture("oo-method-abstract-mf").replace("METHOD-ID. \"AREA\" OVERRIDE.", "METHOD-ID. \"surface\".").replace("END METHOD \"AREA\".", "END METHOD.");
    let errors = translated_together(&[source], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("has no method \"area\"") && e.contains("\"must be overridden in every derived class that is not itself ABSTRACT\" (HRLHLHPDFX06)")), "{errors:?}");
}

/// A group in the WORKING-STORAGE of a method, which all its invocations share, or of an object
/// or class object with OOCTRL(-W), which all its objects share: a static field of its class.
#[test]
fn shared_groups() {
    check("oo-method-group", free(&shared_data("       01 W.\n         05 W1 PIC 9 VALUE 5.", "ADD 1 TO W1")));
    let path = format!("{}/../../apps/cobaltite-cli/tests/compile/oo-shared-data-mf.cbl", env!("CARGO_MANIFEST_DIR"));
    let shared = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let group = shared.replace("       01 Hits PIC 9 VALUE 0.\n", "       01 Hits.\n         05 H1 PIC 9 VALUE 0.\n").replace("ADD 1 TO Hits", "ADD 1 TO H1");
    assert_ne!(group, shared);
    check("oo-object-group", free(&group));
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

/// The WORKING-STORAGE of a class extension, and with OOCTRL(-W) that of its CLASS-OBJECT and OBJECT
/// paragraphs (17.3, opmfdi of Server Express 4.0 SP2).
#[test]
fn working_storage_of_extensions() {
    check("oo-extension-data", fixture("oo-extension-data-mf"));
}

/// The component framework of Base (chapter 21 of "OO Programming with Object COBOL", opfwcm).
#[test]
fn components() {
    check("oo-components", fixture("oo-components-mf"));
}

/// The methods of Base and Behavior whose pages tell all they do (clbase, clbeha).
#[test]
fn other_methods_of_base_and_behavior() {
    check("oo-base-methods", fixture("oo-base-methods-mf"));
}

/// The methods of Base and Behavior which the source of the class library in Personal COBOL for Windows 1.1
/// settles: "size" (clbase20), "containsCharacters" (clbase0c), "displayRecursion" (clbase0n), "description" of a
/// class object (clbase0j), "implements" (clbeha0b), "malloc" (clbase1m), "dealloc" (clbase0f) and
/// "CompatibilityError" (clbase09).
#[test]
fn methods_of_base_from_its_source() {
    check("oo-base-source", fixture("oo-base-source-mf"));
}

/// "whatdidntIUnderstand" of Base in a "doesNotUnderstand" which Base sent the message (clbase25).
#[test]
fn what_was_not_understood() {
    check("oo-not-understood", fixture("oo-not-understood-mf"));
}

/// The WORKING-STORAGE of an object or class object with OOCTRL(-W), which all its objects share,
/// beside the Object-Storage Section of each (opmfdi of Server Express 4.0 SP2).
#[test]
fn working_storage_of_objects() {
    check("oo-shared-data", fixture("oo-shared-data-mf"));
}

/// With OOCTRL(+W) the WORKING-STORAGE of an object is its Object-Storage Section and that of a
/// method its Local-Storage Section (cyadir of Server Express 1.0 to 4.0 SP2).
#[test]
fn working_storage_with_plus_w() {
    check("oo-local-data", fixture("oo-local-data-mf"));
}

/// The PROCEDURE DIVISION of a class, once before its first message, that of the class it
/// inherits from first.
#[test]
fn initialization_of_classes() {
    check("oo-initialize", fixture("oo-initialize-mf"));
}

/// It sets the data of its class object, its own (11.4.2) and what it inherits WITH DATA (18.3.1), and SELF is the class object.
#[test]
fn initialization_of_class_data_11_4_2() {
    check_groups_by("oo-initialize-data", &[vec![fixture("oo-initialize-data-mf"), with_data("sized"), with_data("picked")]], &[], Dialect::MicroFocus);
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

/// A method of the OBJECT paragraph of a class, in free format.
fn mf_method(name: &str, data: &str, header: &str, statements: &str) -> String {
    format!("METHOD-ID. \"{name}\".\n{data}\nPROCEDURE DIVISION{header}.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n")
}

/// A class which inherits from Base, with these methods of its objects.
fn mf_class(name: &str, file: &str, storage: &str, methods: &[String]) -> String {
    format!(
        "CLASS-ID. {name} INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {name} IS CLASS \"{file}\"\n    Base IS CLASS \"base\".\n\
         OBJECT.\n{storage}{}END OBJECT.\nEND CLASS {name}.\n",
        methods.concat()
    )
}

/// Runs, each in a program of its own, compared with the interpreter: what each displays, and
/// that it fails where that does.
fn check_runs(what: &str, client: impl Fn(&str, &str) -> String, others: &[String], runs: &[&str]) {
    let groups: Vec<Vec<String>> = runs
        .iter()
        .enumerate()
        .map(|(n, statements)| std::iter::once(client(&format!("Run{n}"), statements)).chain(others.iter().cloned()).collect())
        .collect();
    check_groups_by(what, &groups, &[], Dialect::MicroFocus);
}

/// INVOKE finds its arguments as a CALL does (HRLHLHPDF804), also what the method does not use: a subscript out of range (ANSI X3.23-1985
/// 4.3.8, page IV-18) ends the run before the method is entered.
#[test]
fn argument_of_invoke_out_of_range_which_the_method_does_not_use_hrlhlhpdf804() {
    let taker = mf_class("Taker", "taker", "", &[mf_method("take", "LINKAGE SECTION.\n01 P PIC X(4).", " USING P", "DISPLAY \"TAKEN\"")]);
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Taker IS CLASS \"taker\".\nDATA DIVISION.\n\
             WORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\n01 T.\n    05 E PIC X(4) OCCURS 3 VALUE \"abcd\".\n01 I PIC 9 VALUE 2.\n\
             PROCEDURE DIVISION.\n    INVOKE Taker \"new\" RETURNING O\n    {statements}\n    MOVE 4 TO I\n    {statements}\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let runs = ["INVOKE O \"take\" USING E(I)", "INVOKE O \"take\" USING BY CONTENT E(I)"];
    for statements in runs {
        let shown = common::interpreted_by(&[client("Run", statements), taker.clone()], Dialect::MicroFocus);
        assert!(shown.matches("TAKEN").count() == 1 && shown.contains("FAILED") && !shown.contains("AFTER"), "{statements}: {shown}");
    }
    check_runs("oo-argument-range", client, &[taker], &runs);
}

/// A Callback stores the receiver, the message and the addresses of the parameters of "new",
/// which come before those of "invoke" (clcalb05, clcalb06); an entryCallback calls an entry-point
/// (clentr08, clentr09), with at most three parameters, and "new" with at most six after the name;
/// "invoke" of a Callback with more than nine parameters raises an exception. Those which the
/// interpreter does not execute fail.
#[test]
fn callbacks_as_in_the_interpreter() {
    let greeter = mf_class(
        "Greeter",
        "greeter",
        "",
        &[
            mf_method(
                "pair",
                "LINKAGE SECTION.\n01 P OBJECT REFERENCE.\n01 Q OBJECT REFERENCE.\n01 R OBJECT REFERENCE.",
                " USING P Q RETURNING R",
                "IF P = Q DISPLAY \"same\" ELSE DISPLAY \"other\" END-IF\nSET R TO Q",
            ),
            mf_method("check", "LOCAL-STORAGE SECTION.\n01 F PIC 99 COMP-5.\nLINKAGE SECTION.\n01 L OBJECT REFERENCE.", " USING L", "INVOKE L \"active\" RETURNING F\nDISPLAY F"),
        ],
    );
    let show = "PROGRAM-ID. show.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 OBJECT REFERENCE.\n01 L2 OBJECT REFERENCE.\n\
                PROCEDURE DIVISION USING L1 L2.\n    IF L1 = L2 DISPLAY \"show same\" ELSE DISPLAY \"show other\" END-IF\n    GOBACK.\nEND PROGRAM show.\n";
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"greeter\"\n    \
             Callback IS CLASS \"callback\"\n    entryCallback IS CLASS \"entrycll\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 Q OBJECT REFERENCE.\n\
             01 C OBJECT REFERENCE.\n01 E OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\n01 F PIC 99 COMP-5.\n01 M PIC X(81).\n\
             01 N PIC 9(9) COMP-5.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let all = "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"pair\" P RETURNING C\nSET P TO G\n\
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
    let runs = [
        all,
        "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"pair\" RETURNING C\nINVOKE C \"invoke\" USING G G G G G G G G G G RETURNING R",
        "INVOKE entryCallback \"new\" USING \"show\" P P P P P P P RETURNING E",
        "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"hello\" RETURNING C\nINVOKE C \"invoke\"",
        "INVOKE Callback \"new\" USING P \"pair\" RETURNING C",
        "INVOKE entryCallback \"new\" USING \"abcdefghijklmnopqrstuvwxyz12345\" RETURNING E",
        "INVOKE entryCallback \"new\" USING \"none\" RETURNING E\nINVOKE E \"invoke\"",
        "INVOKE entryCallback \"new\" USING \"show\" RETURNING E\nINVOKE E \"description\" RETURNING M",
        // clentr01, clentr04, clentr05, clentr06, clentr07; clcalb07.
        "INVOKE Greeter \"new\" RETURNING G\nINVOKE entryCallback \"new\" USING \"show\" G RETURNING E\n\
         INVOKE E \"active\" RETURNING F\nDISPLAY F\nINVOKE entryCallback \"new\" USING \"show\" RETURNING Q\n\
         INVOKE E \"equal\" USING Q RETURNING F\nDISPLAY F\nINVOKE E \"getMessage\" RETURNING M\nDISPLAY \"[\" M(1:6) \"]\"\n\
         MOVE 1 TO N\nINVOKE E \"getParameter\" USING N RETURNING R\nIF R = G DISPLAY \"parameter\" END-IF\n\
         INVOKE E \"finalize\" RETURNING E\nIF E = NULL DISPLAY \"gone\" END-IF",
        "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"pair\" RETURNING C\nINVOKE C \"prepareToBeSaved\"",
    ];
    check_runs("oo-callbacks-interp", client, &[greeter, show.to_string()], &runs);
}

/// "register" of the ExceptionManager stores a Callback for an object or a class object, which
/// the exception handler of "raiseException" is then (clexpt06, 20.2.2, 20.2.3), and "cancel"
/// takes it away; without one, the run ends. Those which the interpreter does not execute fail.
#[test]
fn exception_manager_as_in_the_interpreter() {
    let number = "LOCAL-STORAGE SECTION.\n01 Num PIC X(4) COMP-5.\nLINKAGE SECTION.\n01 R OBJECT REFERENCE.\n01 T OBJECT REFERENCE.";
    let greeter = mf_class(
        "Greeter",
        "greeter",
        "",
        &[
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
        ],
    );
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Greeter IS CLASS \"greeter\"\n    \
             Callback IS CLASS \"callback\"\n    CharacterArray IS CLASS \"chararry\"\n    ExceptionManager IS CLASS \"exptnmgr\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 Q OBJECT REFERENCE.\n\
             01 C OBJECT REFERENCE.\n01 E OBJECT REFERENCE.\n01 R OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 F PIC 99 COMP-5.\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let all = "INVOKE Greeter \"new\" RETURNING G\nINVOKE Greeter \"new\" RETURNING P\n\
               INVOKE Callback \"new\" USING G \"onError\" RETURNING C\nINVOKE ExceptionManager \"register\" USING G C\n\
               INVOKE G \"fail\" RETURNING R\nIF R = G DISPLAY \"returned\" END-IF\n\
               INVOKE Callback \"new\" USING G \"onText\" RETURNING E\nSET Q TO Greeter\nINVOKE ExceptionManager \"register\" USING Q E\n\
               SET R TO G\nINVOKE P \"failText\" USING T RETURNING R\nIF R = NULL DISPLAY \"null\" END-IF\n\
               INVOKE ExceptionManager \"cancel\" USING G RETURNING F\nDISPLAY F\nINVOKE ExceptionManager \"cancel\" USING G RETURNING F\nDISPLAY F\n\
               INVOKE ExceptionManager \"cancel\" USING Q RETURNING F\nINVOKE G \"fail\" RETURNING R";
    let runs = [
        all,
        "INVOKE Greeter \"new\" RETURNING G\nINVOKE Callback \"new\" USING G \"onError\" RETURNING C\n\
         INVOKE ExceptionManager \"register\" USING G C\nINVOKE ExceptionManager \"register\" USING G C",
        "SET G TO CharacterArray\nINVOKE ExceptionManager \"register\" USING G C",
        "INVOKE ExceptionManager \"queryMessageFile\" USING \"mylibf\" \"err-file\" RETURNING F",
    ];
    check_runs("oo-exceptions-interp", client, &[greeter], &runs);
}

/// SortedCollection: "The default sort method of a SortedCollection instance sends the
/// "lessThanOrEqual" message" to its elements of objects, and the method of "setSortMethod" gets
/// two elements and gives back 1 if the first comes first, 0 if not, in PIC X COMP-5 (opfwcl,
/// rhclex05), by which "add" stores each element (clsrtd01); "addNoSort", then "reSort" (clsrtd03,
/// clsrtd0a); intrinsic data in ascending order. Equal elements, of which no page tells which comes
/// first, characters, "atPut", which SortedCollections should not implement (clsrtd05), any method
/// between "addNoSort" and "reSort" (clsrtd03),
/// and "setSortMethod" of one with elements (clsrtd0c) fail.
#[test]
fn sorted_collection_as_in_the_interpreter() {
    let item = mf_class(
        "Item",
        "item",
        "OBJECT-STORAGE SECTION.\n01 Key PIC 9(4) VALUE 0.\n",
        &[
            mf_method("setKey", "LINKAGE SECTION.\n01 L PIC 9(4).", " USING L", "MOVE L TO Key"),
            mf_method("key", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "MOVE Key TO L"),
            mf_method("show", "", "", "DISPLAY Key"),
            mf_method(
                "lessThanOrEqual",
                "LOCAL-STORAGE SECTION.\n01 K PIC 9(4).\nLINKAGE SECTION.\n01 O OBJECT REFERENCE.\n01 R PIC X COMP-5.",
                " USING O RETURNING R",
                "INVOKE O \"key\" RETURNING K\nIF Key <= K MOVE 1 TO R ELSE MOVE 0 TO R END-IF",
            ),
        ],
    );
    let sorter = mf_class(
        "Sorter",
        "sorter",
        "",
        &[mf_method(
            "down",
            "LOCAL-STORAGE SECTION.\n01 K1 PIC 9(4).\n01 K2 PIC 9(4).\nLINKAGE SECTION.\n01 E1 OBJECT REFERENCE.\n01 E2 OBJECT REFERENCE.\n01 R PIC X COMP-5.",
            " USING E1 E2 RETURNING R",
            "INVOKE E1 \"key\" RETURNING K1\nINVOKE E2 \"key\" RETURNING K2\nIF K1 > K2 MOVE 1 TO R ELSE MOVE 0 TO R END-IF",
        )],
    );
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Item IS CLASS \"item\"\n    Sorter IS CLASS \"sorter\"\n    \
             SortedCollection IS CLASS \"srtdclln\"\n    COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n\
             01 I PIC S9(9) COMP-5 VALUE 4.\n01 L PIC S9(9) COMP-5.\n01 N PIC S9(9) COMP-5.\n01 K PIC 9(4).\n01 C PIC X.\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let add = |how: &str, keys: &[u32]| -> String { keys.iter().map(|k| format!("INVOKE Item \"new\" RETURNING A\nMOVE {k} TO K\nINVOKE A \"setKey\" USING K\nINVOKE D \"{how}\" USING A\n")).collect() };
    let show = "INVOKE D \"size\" RETURNING N\nPERFORM VARYING L FROM 1 BY 1 UNTIL L > N\n    INVOKE D \"at\" USING L RETURNING A\n    INVOKE A \"show\"\nEND-PERFORM";
    let make = "INVOKE SortedCollection \"ofReferences\" USING I RETURNING D\n";
    let by_down = "INVOKE Sorter \"new\" RETURNING S\nINVOKE D \"setSortMethod\" USING S \"down\"\n";
    let runs = [
        format!("{make}{}{show}", add("add", &[30, 10, 40, 20, 50])),
        format!("{make}{by_down}{}{show}", add("add", &[30, 10, 40, 20])),
        // "copyWith" (clseqn08, cldyar0f): "copy" and "add" to the copy by the sort method (dynarray.cbl).
        format!(
            "{make}{by_down}{}INVOKE Item \"new\" RETURNING A\nMOVE 20 TO K\nINVOKE A \"setKey\" USING K\nINVOKE D \"copyWith\" USING A RETURNING S\n\
             INVOKE D \"size\" RETURNING N\nDISPLAY N\nSET D TO S\n{show}",
            add("add", &[30, 10, 40])
        ),
        format!("{make}{}INVOKE D \"reSort\"\nINVOKE D \"remove\" USING A\nINVOKE D \"first\" RETURNING A\nINVOKE A \"show\"\n{show}", add("addNoSort", &[30, 10, 20])),
        format!("{make}{}", add("add", &[10, 20, 10])),
        format!("{make}{by_down}{}", add("add", &[10, 10])),
        "INVOKE SortedCollection \"ofValues\" USING COBOLComp5 I RETURNING D\n\
         MOVE 500 TO L\nINVOKE D \"add\" USING L\nMOVE 3 TO L\nINVOKE D \"add\" USING L\nMOVE 9 TO L\nINVOKE D \"add\" USING L\n\
         PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3\n    INVOKE D \"at\" USING N RETURNING L\n    DISPLAY L\nEND-PERFORM"
            .to_string(),
        "MOVE 1 TO L\nINVOKE SortedCollection \"ofValues\" USING cobolpicx L RETURNING D\nMOVE \"b\" TO C\nINVOKE D \"add\" USING C\nINVOKE D \"add\" USING C".to_string(),
        format!("{make}{}INVOKE D \"atPut\" USING L A", add("add", &[1])),
        format!("{make}{}INVOKE D \"size\" RETURNING N", add("addNoSort", &[1])),
        format!("{make}{}{by_down}", add("add", &[1])),
    ];
    let runs: Vec<&str> = runs.iter().map(String::as_str).collect();
    check_runs("oo-sorted-interp", client, &[item, sorter], &runs);
}

/// What "invoke" of a Callback gives back is in Java only an object reference: the method, whose
/// RETURNING would be the item after RETURNING of the INVOKE (clcalb05), is not called.
#[test]
fn callbacks_give_back_objects_in_java() {
    let counter = mf_class("Counter", "counter", "", &[mf_method("count", "LINKAGE SECTION.\n01 L PIC 9(4).", " RETURNING L", "DISPLAY \"counted\"\nMOVE 7 TO L")]);
    let client = "PROGRAM-ID. Tally.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Counter IS CLASS \"counter\"\n    \
                  Callback IS CLASS \"callback\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n\
                  01 N PIC 9(4).\nPROCEDURE DIVISION.\n    INVOKE Counter \"new\" RETURNING G\n    INVOKE Callback \"new\" USING G \"count\" RETURNING C\n    \
                  INVOKE C \"invoke\" RETURNING N\n    DISPLAY N\n    STOP RUN.\nEND PROGRAM Tally.\n";
    let failures = java_failures("oo-callback-number", &[vec![client.to_string(), counter]], Dialect::MicroFocus);
    assert!(failures.contains("not supported in Java: N after RETURNING of \"invoke\" of Callback, which is not an object reference"), "{failures}");
}

/// The iterators of a Dictionary of one entry or none, which pass its data, key, both, or
/// association (cldict04, cldict0e, cldict0f, cldict0m, cldict0n, cldict0w, cldict11, cldict12;
/// dictinry.cbl of Personal COBOL 1.1), and those which are refused, as in the interpreter.
#[test]
fn iterators_of_dictionaries_as_in_the_interpreter() {
    let doer = mf_class(
        "Doer",
        "doer",
        "",
        &[
            mf_method("show", "LINKAGE SECTION.\n01 V PIC S9(9) COMP-5.", " USING V", "DISPLAY V"),
            mf_method("name", "LINKAGE SECTION.\n01 K PIC X(3).", " USING K", "DISPLAY K"),
            mf_method("pair", "LINKAGE SECTION.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.", " USING K V", "DISPLAY K \" \" V"),
            mf_method("big", "LINKAGE SECTION.\n01 V PIC S9(9) COMP-5.\n01 R PIC X COMP-5.", " USING V RETURNING R", "IF V > 5 MOVE 1 TO R ELSE MOVE 0 TO R END-IF"),
            mf_method("held", "LOCAL-STORAGE SECTION.\n01 K PIC X(3).\nLINKAGE SECTION.\n01 A OBJECT REFERENCE.", " USING A", "INVOKE A \"getkey\" RETURNING K\nDISPLAY K"),
        ],
    );
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Doer IS CLASS \"doer\"\n    Callback IS CLASS \"callback\"\n    \
             Association IS CLASS \"associtn\"\n    Dictionary IS CLASS \"dictinry\"\n    IdentityDictionary IS CLASS \"idictnry\"\n    \
             COBOLComp5 IS CLASS \"comp5\"\n    cobolpicx IS CLASS \"picx\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n01 E OBJECT REFERENCE.\n\
             01 F OBJECT REFERENCE.\n01 M OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 P OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n\
             01 N PIC S9(9) COMP-5 VALUE 3.\n01 K PIC X(3).\n01 V PIC S9(9) COMP-5.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n\
             PROCEDURE DIVISION.\nINVOKE Doer \"new\" RETURNING O\nINVOKE cobolpicx \"newClass\" USING N RETURNING T\nSET S TO COBOLComp5\n\
             INVOKE Association \"newClass\" USING T S RETURNING C\nINVOKE Dictionary \"ofValues\" USING C N RETURNING D\n\
             MOVE \"abc\" TO K\nMOVE 42 TO V\nINVOKE D \"atPut\" USING K V\nINVOKE C \"keyData\" USING K V RETURNING A\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let callback = |m: &str| format!("INVOKE Callback \"new\" USING O \"{m}\" RETURNING M\n");
    let associations = "INVOKE Dictionary \"ofAssociations\" USING C N RETURNING E\nINVOKE E \"add\" USING A\n";
    let runs = [
        format!("{}INVOKE D \"do\" USING M\nINVOKE D \"doWithOutCopy\" USING M\n{}INVOKE D \"keysdo\" USING M\n{}INVOKE D \"keysAndDatado\" USING M", callback("show"), callback("name"), callback("pair")),
        format!("{}INVOKE D \"select\" USING M RETURNING F\nINVOKE F \"size\" RETURNING L\nDISPLAY L\nINVOKE F \"at\" USING K RETURNING V\nDISPLAY V\n\
                 INVOKE D \"reject\" USING M RETURNING F\nINVOKE F \"isEmpty\" RETURNING R\nDISPLAY R\nINVOKE F \"atPut\" USING K V\nINVOKE F \"size\" RETURNING L\nDISPLAY L", callback("big")),
        format!("{}INVOKE D \"removeKey\" USING K\nINVOKE D \"do\" USING M\nINVOKE D \"keysAndDatado\" USING M\nDISPLAY \"none\"", callback("show")),
        format!("{associations}{}INVOKE E \"associationsDo\" USING M\nINVOKE E \"associationsDoWithOutCopy\" USING M\n{}INVOKE E \"do\" USING M\n\
                 {}INVOKE E \"select\" USING M RETURNING F\nINVOKE F \"includesAssociation\" USING A RETURNING R\nDISPLAY R\nINVOKE F \"associationAt\" USING K RETURNING P\nIF P = A DISPLAY \"same\" END-IF", callback("held"), callback("show"), callback("big")),
        format!("MOVE \"xyz\" TO K\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"do\" USING M", callback("show")),
        format!("MOVE \"xyz\" TO K\nMOVE 7 TO V\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"do\" USING M", callback("show")),
        format!("MOVE \"xyz\" TO K\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"keysdo\" USING M", callback("name")),
        format!("MOVE \"xyz\" TO K\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"keysAndDatado\" USING M", callback("pair")),
        format!("{associations}MOVE \"xyz\" TO K\nINVOKE C \"keyData\" USING K V RETURNING A\nINVOKE E \"add\" USING A\n{}INVOKE E \"associationsDo\" USING M", callback("held")),
        format!("MOVE \"xyz\" TO K\nINVOKE D \"atPut\" USING K V\n{}INVOKE D \"do\" USING M\nINVOKE D \"doWithOutCopy\" USING M\n\
                 {}INVOKE D \"select\" USING M RETURNING F\nINVOKE F \"size\" RETURNING L\nDISPLAY L\nINVOKE D \"reject\" USING M RETURNING F\nINVOKE F \"isEmpty\" RETURNING R\nDISPLAY R\n\
                 INVOKE D \"data\" RETURNING F\nINVOKE F \"size\" RETURNING L\nDISPLAY L", callback("show"), callback("big")),
        format!("{}INVOKE D \"associationsDo\" USING M", callback("held")),
        format!("{}INVOKE D \"reverseDo\" USING M", callback("show")),
        format!("INVOKE IdentityDictionary \"ofValues\" USING C N RETURNING E\n{}INVOKE E \"collect\" USING M RETURNING F", callback("big")),
        format!("{}INVOKE D \"keysdo\" USING M", callback("show")),
    ];
    let runs: Vec<&str> = runs.iter().map(String::as_str).collect();
    check_runs("oo-dictionary-iterators", client, &[doer], &runs);
}

/// What depends on the order of the entries of a Dictionary, executed where it cannot be seen and
/// refused where it could be, as `micro_focus_order_of_dictionaries` of the interpreter.
#[test]
fn order_of_dictionaries() {
    let source = fixture("oo-dictionary-order-mf");
    check("oo-dictionary-order", source.clone());
    let second = "    MOVE \"xyz\" TO K\n";
    let data = "    INVOKE D \"data\" RETURNING E\n";
    let changed = [
        source.replace(second, &format!("{second}    MOVE \"two\" TO V\n")),
        source.replace(second, &format!("{second}    MOVE \"two\" TO V\n    INVOKE D \"atPut\" USING K V\n    INVOKE D \"display\"\n")),
        source.replace(data, "    INVOKE D \"displayKeysAndData\"\n"),
        source.replace("USING O \"yes\"", "USING O \"once\""),
        source.replace(data, "    INVOKE D \"keyAtData\" USING V RETURNING K\n"),
        source.replace("    INVOKE D \"atPut\" USING K V\n    INVOKE D \"display\"\n", "    INVOKE Dictionary \"ofValues\" USING Association N RETURNING E\n    INVOKE E \"atPut\" USING O O\n    INVOKE E \"display\"\n"),
    ];
    for (n, s) in changed.into_iter().enumerate() {
        assert_ne!(s, source);
        check(&format!("oo-dictionary-order-refused{n}"), s);
    }
}

/// Rules of Micro Focus with those of the TOML `run`.
fn mf_with_run(run: &str) -> cobaltite_semantics::Rules {
    let file = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("run-{}-{:?}.toml", std::process::id(), std::thread::current().id()));
    std::fs::write(&file, format!("format = 1\nname = 'with-run'\nextends = ['MF']\n[run]\n{run}\n")).unwrap();
    cobaltite_semantics::Rules::load(&[file.display().to_string()], std::path::Path::new("")).unwrap()
}

/// The rule run.dbcs-environment: "isDBCSEnvironment" of Base (clbase14) answers it, as base.cbl
/// of Personal COBOL 1.1 asks CBL_GET_OS_INFO, and without it fails, as in the interpreter;
/// DBCSCharacterArray is refused by each value (cldbar00, cldbar0l, cyaenv).
#[test]
fn dbcs_environment_as_in_the_interpreter() {
    let doer = mf_class("Doer", "doer", "", &[]);
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Doer IS CLASS \"doer\"\n    DBCSCharacterArray IS CLASS \"dbcsarry\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE.\n01 S OBJECT REFERENCE.\n01 R PIC 99 COMP-5.\n01 I PIC S9(9) COMP-5 VALUE 6.\n01 X PIC X(6) VALUE \"banana\".\n\
             PROCEDURE DIVISION.\nINVOKE Doer \"new\" RETURNING O\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let asked = ["INVOKE O \"isDBCSEnvironment\" RETURNING R\nDISPLAY R\nINVOKE Doer \"isDBCSEnvironment\" RETURNING R\nDISPLAY R"];
    for value in ["true", "false"] {
        common::with_rules(mf_with_run(&format!("dbcs-environment = {value}")), || check_runs(&format!("oo-dbcs-{value}"), client, std::slice::from_ref(&doer), &asked));
    }
    check_runs("oo-dbcs-unset", client, std::slice::from_ref(&doer), &asked);
    let failures = java_failures("oo-dbcs-unset-why", &[vec![client("Why", asked[0]), doer.clone()]], Dialect::MicroFocus);
    assert!(failures.contains("set run.dbcs-environment to true or false in the rules"), "{failures}");
    let made = client("Made", "INVOKE DBCSCharacterArray \"withLengthValue\" USING I X RETURNING S");
    for value in [None, Some(false), Some(true)] {
        let refused = || translated_together(&[made.clone(), doer.clone()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
        let errors = match value {
            Some(v) => common::with_rules(mf_with_run(&format!("dbcs-environment = {v}")), refused),
            None => refused(),
        };
        let expected = cobaltite_runtime::objects::dbcs_array_refused("withLengthValue", value);
        assert!(errors.contains(&expected), "{value:?}: {errors:?}");
    }
}

/// The rule run.dbcs-environment and cobolpicx, as in the interpreter: where picx.cbl of Personal
/// COBOL for Windows 1.1 asks DBCSCharacterArray "if not isSBCSEnv" (lines 123, 451, 859), and a
/// Dictionary by "equalbyLengthValue" of the template of its keys (dictinry.cbl, line 954), with
/// false, true and without the rule; a collection "ofValues" compares other data as they are
/// (collectn.cbl, line 269). Data of x"80" or more, which without the rule are refused there, are
/// taken by Java as the bytes which they are.
#[test]
fn cobolpicx_by_the_dbcs_environment_as_in_the_interpreter() {
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    cobolpicx IS CLASS \"picx\"\n    COBOLComp5 IS CLASS \"comp5\"\n    \
             Dictionary IS CLASS \"dictinry\"\n    Association IS CLASS \"associtn\"\n    OrderedCollection IS CLASS \"ordrdcll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 C OBJECT REFERENCE.\n01 O OBJECT REFERENCE.\n01 A OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 U OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n\
             01 P PIC X(6) VALUE \"banana\".\n01 Q PIC X(6) VALUE \"cherry\".\n01 H PIC X(3) VALUE \"key\".\n01 V PIC X(4) COMP-5 VALUE 7.\n\
             01 N3 PIC S9(9) COMP-5 VALUE 3.\n01 N6 PIC S9(9) COMP-5 VALUE 6.\n01 I PIC S9(9) COMP-5 VALUE 8.\n01 R PIC 99 COMP-5.\n01 B PIC 99 COMP-X.\n01 D3 PIC 999.\n\
             PROCEDURE DIVISION.\nINVOKE cobolpicx \"newClass\" USING N6 RETURNING C\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let keys = "MOVE 3 TO I\nINVOKE cobolpicx \"newClass\" USING I RETURNING T\nSET A TO NULL\nINVOKE Association \"newClass\" USING T A RETURNING U\n\
                MOVE 8 TO I\nINVOKE Dictionary \"ofValues\" USING U I RETURNING D\nINVOKE C \"new\" RETURNING O\nINVOKE D \"atPut\" USING H O\n\
                INVOKE D \"includesKey\" USING H RETURNING R\nDISPLAY R";
    let runs = [
        "INVOKE P AS C \"equalbyLengthValue\" USING N6 Q RETURNING B\nMOVE B TO D3\nDISPLAY D3",
        "INVOKE C \"new\" RETURNING O\nINVOKE P AS C \"lessThan\" USING O RETURNING R\nDISPLAY R",
        "INVOKE C \"withValue\" USING Q RETURNING O\nINVOKE O \"display\"\nDISPLAY \".\"",
        "INVOKE P AS C \"atPut\" USING N3 \"N\"\nDISPLAY P",
        "INVOKE P AS C \"setValue\" USING Q\nDISPLAY P",
        "INVOKE C \"new\" RETURNING O\nINVOKE O \"asUppercase\" RETURNING A\nDISPLAY \"done\"",
        "INVOKE V AS COBOLComp5 \"asPicX\" RETURNING O\nINVOKE O \"display\"\nINVOKE V AS COBOLComp5 \"asCharacterArray\" RETURNING O\nINVOKE O \"display\"\nDISPLAY \".\"",
        keys,
        "MOVE 3 TO I\nINVOKE cobolpicx \"newClass\" USING I RETURNING T\nMOVE 8 TO I\nINVOKE OrderedCollection \"ofValues\" USING T I RETURNING D\n\
         INVOKE D \"add\" USING H\nINVOKE D \"includes\" USING H RETURNING R\nDISPLAY R",
    ];
    for value in ["true", "false"] {
        common::with_rules(mf_with_run(&format!("dbcs-environment = {value}")), || check_runs(&format!("oo-picx-dbcs-{value}"), client, &[], &runs));
    }
    check_runs("oo-picx-dbcs-unset", client, &[], &runs);
    let failures = common::with_rules(mf_with_run("dbcs-environment = true"), || java_failures("oo-picx-dbcs-true-why", &[vec![client("Why", keys)]], Dialect::MicroFocus));
    assert!(failures.contains("compares cobolpicx data by \"equalbyLengthValue\", in a double-byte environment, as run.dbcs-environment is true"), "{failures}");
}

/// The rule run.dbcs-environment and CharacterArray, as in the interpreter: where chararry.cbl of
/// Personal COBOL for Windows 1.1 asks DBCSCharacterArray "if not isSBCSEnv", "withByteLengthValue"
/// (clchar1h; line 85), "atPut" (clchar0b; line 773) and "setValue" (clchar19; line 487), which
/// "withLengthValue", "concat", "asUppercase", "asLowercase", "asSeparateLines", "trimBlanks",
/// "description" and "equalsIgnoreCasebyLengthValue" send (clchar1f, clchar0f, clchar0a, clchar06,
/// clchar09, clchar1c, clchar0j, clchar17); where it gives DBCSCharacterArray the whole work,
/// "withValue", "withSpaceTerminator" and "withSpaceOrNullTerminator" (clchar1g, clchar1j,
/// clchar1i; lines 130, 157, 185); and "moveValue" (clchar12), "withAll" (clchar1d) and "copy" of
/// Base (clbase0d), which do not branch; with false, true and without the rule. Data of x"80" or
/// more Java does not take.
#[test]
fn character_array_by_the_dbcs_environment_as_in_the_interpreter() {
    let client = |name: &str, statements: &str| {
        format!(
            "PROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    CharacterArray IS CLASS \"chararry\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 S OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 D OBJECT REFERENCE.\n01 X PIC X(10) VALUE \"pear tree\".\n01 P PIC X(6) VALUE \"banana\".\n\
             01 Z.\n  05 FILLER PIC X(5) VALUE \"apple\".\n  05 FILLER PIC X VALUE LOW-VALUE.\n01 C PIC X VALUE \"N\".\n\
             01 N1 PIC S9(9) COMP-5 VALUE 1.\n01 N6 PIC S9(9) COMP-5 VALUE 6.\n01 L PIC S9(9) COMP-5.\n01 R PIC 99 COMP-5.\n\
             PROCEDURE DIVISION.\nINVOKE CharacterArray \"fromBuffer\" USING N6 P RETURNING S\n{statements}\n    STOP RUN.\nEND PROGRAM {name}.\n"
        )
    };
    let shown = "INVOKE T \"display\"\nDISPLAY \"|\"";
    let runs: Vec<String> = vec![
        format!("INVOKE CharacterArray \"withLengthValue\" USING N6 P RETURNING T\n{shown}"),
        format!("INVOKE CharacterArray \"withByteLengthValue\" USING N6 P RETURNING T\n{shown}"),
        "INVOKE S \"atPut\" USING N1 C\nINVOKE S \"display\"\nDISPLAY \"|\"".to_string(),
        "INVOKE S \"setValue\" USING X\nINVOKE S \"display\"\nDISPLAY \"|\"".to_string(),
        format!("INVOKE S \"concat\" USING S RETURNING T\n{shown}"),
        format!("INVOKE S \"asUppercase\" RETURNING T\n{shown}"),
        format!("INVOKE S \"asLowercase\" RETURNING T\n{shown}"),
        format!("INVOKE S \"trimBlanks\" RETURNING T\n{shown}"),
        format!("INVOKE S \"description\" RETURNING T\n{shown}"),
        "INVOKE S \"asSeparateLines\" RETURNING D\nINVOKE D \"size\" RETURNING L\nDISPLAY L".to_string(),
        "INVOKE S \"equalsIgnoreCasebyLengthValue\" USING N6 P RETURNING R\nDISPLAY R".to_string(),
        format!("INVOKE CharacterArray \"withValue\" USING Z RETURNING T\n{shown}"),
        format!("INVOKE CharacterArray \"withSpaceTerminator\" USING X RETURNING T\n{shown}"),
        format!("INVOKE CharacterArray \"withSpaceOrNullTerminator\" USING Z RETURNING T\n{shown}"),
        format!(
            "INVOKE CharacterArray \"new\" USING N6 RETURNING T\nINVOKE T \"moveValue\" USING S\n{shown}\nINVOKE CharacterArray \"withAll\" USING S RETURNING T\n{shown}\n\
             INVOKE S \"copy\" RETURNING T\n{shown}"
        ),
    ];
    let runs: Vec<&str> = runs.iter().map(String::as_str).collect();
    for value in ["true", "false"] {
        common::with_rules(mf_with_run(&format!("dbcs-environment = {value}")), || check_runs(&format!("oo-chararray-dbcs-{value}"), client, &[], &runs));
    }
    check_runs("oo-chararray-dbcs-unset", client, &[], &runs);
    let failures = java_failures("oo-chararray-dbcs-unset-why", &[vec![client("Why", runs[11])]], Dialect::MicroFocus);
    assert!(failures.contains("gives the whole work to DBCSCharacterArray by \"withValue\" (line 130)"), "{failures}");
}

/// The instance-of condition (HRLHLHPDF60M), which the interpreter executes, is not translated to Java yet: it is refused
/// with its page.
#[test]
fn instance_of_is_not_translated_hrlhlhpdf60m() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Base IS CLASS \"base\".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       PROCEDURE DIVISION.
           IF O IS INSTANCE OF Base DISPLAY \"Y\" END-IF
           STOP RUN.
";
    let errors = refused(source);
    assert!(errors.iter().any(|e| e.contains("not supported in Java: the instance-of condition (HRLHLHPDF60M)")), "{errors:?}");
}

/// A table with OCCURS UNBOUNDED (HRLHLHPDF40F), which the interpreter executes, is not translated in a method, nor a group with one
/// as an argument of INVOKE: INVOKE passes a copy, which needs a size.
#[test]
fn unbounded_tables_in_methods_and_invoke_are_refused_hrlhlhpdf40f() {
    let table = "       LINKAGE SECTION.
       01 L.
         03 N PIC 9.
         03 E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N.
";
    let method = format!(
        "       CLASS-ID. Shop INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Shop IS CLASS \"shop\"
           Base IS CLASS \"base\".
       OBJECT.
       METHOD-ID. \"show\".
{table}       PROCEDURE DIVISION USING L.
           DISPLAY E(1)
           EXIT METHOD.
       END METHOD \"show\".
       END OBJECT.
       END CLASS Shop.
"
    );
    let invoke = format!(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Base IS CLASS \"base\".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 R PIC X(6) VALUE \"3ABCDE\".
{table}       PROCEDURE DIVISION.
           SET ADDRESS OF L TO ADDRESS OF R
           INVOKE Base \"new\" RETURNING O
           INVOKE O \"show\" USING L
           STOP RUN.
"
    );
    let both = format!("{}       END PROGRAM SHOW.\n{method}", invoke.replace("Base", "Shop").replace("\"base\"", "\"shop\"").replace("PROGRAM-ID. SHOP.", "PROGRAM-ID. SHOW."));
    assert_eq!(common::interpreted_by(&[free(&both)], Dialect::MicroFocus), "A\n", "{both}");
    for source in [method, invoke] {
        let errors = refused(&source);
        let expected = "not supported in Java: OCCURS UNBOUNDED in a method, or in a group which INVOKE passes; run and compile have it";
        assert!(errors.iter().any(|e| e == expected), "{errors:?}\n{source}");
    }
}

/// The arguments of INVOKE BY REFERENCE are the storage of the parameters (HRLHLHPDF90D), also where the method or the caller sees
/// them by another name: one item passed twice, an EXTERNAL item, and data of the object given to another method of it.
/// calls-430 to calls-432 of design/cases/calls.tsv.
#[test]
fn arguments_of_invoke_are_one_storage_hrlhlhpdf90d() {
    let twice = r#"$set ooctrl(-w)
identification division.
program-id. M.
environment division.
object section.
class-control.
    C is class "C" Base is class "base".
data division.
working-storage section.
01 x pic x value "a".
procedure division.
invoke C "both" using x x display x goback.
end program M.
class-id. C inherits from Base.
object section.
class-control.
    C is class "C" Base is class "base".
class-object.
method-id. "both".
linkage section.
01 a pic x.
01 b pic x.
procedure division using a b.
move "Z" to a display b exit method.
end method "both".
end class-object.
end class C.
"#;
    let external = r#"$set ooctrl(-w)
identification division.
program-id. M.
environment division.
object section.
class-control.
    C is class "C" Base is class "base".
data division.
working-storage section.
01 x pic x value "a".
01 e pic x external.
procedure division.
move "a" to e invoke C "ext" using e display e goback.
end program M.
class-id. C inherits from Base.
object section.
class-control.
    C is class "C" Base is class "base".
class-object.
method-id. "ext".
working-storage section.
01 e pic x external.
linkage section.
01 a pic x.
procedure division using a.
move "Z" to a display e exit method.
end method "ext".
end class-object.
end class C.
"#;
    let data = r#"$set ooctrl(-w)
identification division.
program-id. M.
environment division.
object section.
class-control.
    C is class "C" Base is class "base".
data division.
procedure division.
invoke C "one" goback.
end program M.
class-id. C inherits from Base.
object section.
class-control.
    C is class "C" Base is class "base".
class-object.
object-storage section.
01 d pic x value "a".
method-id. "one".
procedure division.
invoke self "two" using d display d exit method.
end method "one".
method-id. "two".
linkage section.
01 a pic x.
procedure division using a.
move "Z" to d display a move "Y" to a display d exit method.
end method "two".
end class-object.
end class C.
"#;
    for (what, program, expected) in [("oo-argument-twice", twice, "Z\nZ\n"), ("oo-argument-external", external, "Z\nZ\n"), ("oo-argument-data", data, "Z\nY\nY\n")] {
        let group = vec![vec![program.to_string()]];
        check_groups_with(what, &group, &[], Dialect::MicroFocus, "\n");
        assert_eq!(common::java_shown(what, &group, Dialect::MicroFocus), [expected], "{what}");
    }
}

/// A program which is not RECURSIVE is not called again before it came back, also not by a method which it invokes: the run
/// ends there, as in the interpreter (CALL, HRLHLHPDF804). calls-472.
#[test]
fn a_program_called_again_through_a_method_hrlhlhpdf804() {
    let source = r#"$set ooctrl(-w)
identification division.
program-id. M.
procedure division.
call "P" display "after" stop run.
end program M.
identification division.
program-id. P.
environment division.
object section.
class-control.
    C is class "C".
data division.
working-storage section.
01 k pic 9 value 0.
procedure division.
if k = 1 display "again" goback end-if
move 1 to k invoke C "one" display "p" goback.
end program P.
class-id. C inherits from Base.
object section.
class-control.
    C is class "C" Base is class "base".
class-object.
method-id. "one".
procedure division.
display "in one" call "P" exit method.
end method "one".
end class-object.
end class C.
"#;
    let words = "P is called again before it came back, but it is not RECURSIVE";
    let ran = common::interpreted_by(&[source.to_string()], Dialect::MicroFocus);
    assert_eq!(ran, "in one\nFAILED");
    let failures = common::java_failures("oo-called-again", &[vec![source.to_string()]], Dialect::MicroFocus);
    assert!(failures.contains(words), "{failures}");
    // Twice in turn, and not while it is running.
    check_groups_with("oo-called-in-turn", &[vec![source.replace("invoke C \"one\"", "display \"no\"").replace("call \"P\" display", "call \"P\" call \"P\" display")]], &[], Dialect::MicroFocus, "\n");
}

/// [MF] An entryCallback (clentr08) for a program which is running, or for one which calls or cancels it: the run ends there as in
/// the interpreter, also if it is the first program (CALL, HRLHLHPDF804). calls-499, calls-500, calls-501, calls-503.
#[test]
fn a_program_entered_again_by_the_class_library_hrlhlhpdf804_clentr08() {
    let program = |main: &str, entered: &str, more: &str| {
        format!(
            "$set ooctrl(-w)\n{main}identification division.\nprogram-id. P.\nenvironment division.\nobject section.\nclass-control.\n    \
             entryCallback is class \"entrycll\".\ndata division.\nworking-storage section.\n01 k pic 9 value 0.\n01 e object reference.\n\
             procedure division.\nif k = 1 display \"again\" goback end-if\nmove 1 to k\ninvoke entryCallback \"new\" using \"{entered}\" returning e\n\
             invoke e \"invoke\" display \"p\" goback.\nend program P.\n{more}"
        )
    };
    let main = "identification division.\nprogram-id. M.\nprocedure division.\ncall \"P\" display \"after\" stop run.\nend program M.\n";
    let q = |does: &str| format!("identification division.\nprogram-id. Q.\nprocedure division.\ndisplay \"q\" {does} goback.\nend program Q.\n");
    let again = "P is called again before it came back, but it is not RECURSIVE";
    for (what, source, shown, words) in [
        ("oo-entered-again", program(main, "P", ""), "FAILED", again),
        ("oo-entered-calls", program(main, "Q", &q("call \"P\"")), "q\nFAILED", again),
        ("oo-entered-cancels", program(main, "Q", &q("cancel \"P\"")), "q\nFAILED", "P is cancelled before it came back"),
        ("oo-entered-first", program("", "P", ""), "FAILED", again),
    ] {
        let sources = [source];
        assert_eq!(common::interpreted_by(&sources, Dialect::MicroFocus), shown, "{what}");
        let failure = common::interpreted_failure(&sources, Dialect::MicroFocus);
        assert!(failure.contains(words), "{what}: {failure}");
        let (out, failures) = common::java_ran(what, &sources, Dialect::MicroFocus);
        assert_eq!(out, shown, "{what}");
        assert!(failures.contains(words), "{what}: {failures}");
    }
    // One which is not running is called, twice in turn.
    let twice = program(main, "Q", &q("")).replace("call \"P\" display", "call \"P\" cancel \"P\" call \"P\" display");
    check_groups_with("oo-entered-in-turn", &[vec![twice.clone()]], &[], Dialect::MicroFocus, "\n");
    assert_eq!(common::java_shown("oo-entered-in-turn", &[vec![twice]], Dialect::MicroFocus), ["q\np\nq\np\nafter\n"]);
}

/// [MF] A program with LOCAL-STORAGE is RECURSIVE: an entryCallback for it while it is running has that and the parameters of its own,
/// and what it sets of its argument comes back (clentr08, HRLHLHPDF804). calls-502.
#[test]
fn a_recursive_program_entered_by_the_class_library_has_a_frame_of_its_own_hrlhlhpdf804_clentr08() {
    let source = r#"$set ooctrl(-w)
identification division.
program-id. M.
data division.
working-storage section.
01 x object reference.
procedure division.
call "P" using x
if x = null display "after null" else display "after set" end-if
stop run.
end program M.
identification division.
program-id. P.
environment division.
object section.
class-control.
    entryCallback is class "entrycll".
data division.
working-storage section.
01 k pic 9 value 0.
01 e object reference.
01 f object reference.
local-storage section.
01 l pic 9 value 5.
linkage section.
01 a object reference.
procedure division using a.
add 1 to k
if a = null display k " " l " null" else display k " " l " set" end-if
if k > 1 set a to null move 9 to l goback end-if
move 7 to l
invoke entryCallback "new" using "P" returning e
set f to e
invoke e "invoke" using f
if a = null display k " " l " null" else display k " " l " set" end-if
if f = null display "f null" else display "f set" end-if
goback.
end program P.
"#;
    let group = [vec![source.to_string()]];
    check_groups_with("oo-entered-recursive", &group, &[], Dialect::MicroFocus, "\n");
    assert_eq!(common::java_shown("oo-entered-recursive", &group, Dialect::MicroFocus), ["1 5 null\n2 5 set\n2 7 null\nf null\nafter null\n"]);
}

/// An object reference is no storage which Java can share: where the program or method can tell, a CALL is refused, and an INVOKE, or
/// a CALL of a name in an item, when it is made, as what is called is only known then. calls-433, calls-434, calls-446, calls-447, calls-463.
#[test]
fn object_references_given_twice_are_refused_hrlhlhpdf804() {
    let call = r#"identification division.
program-id. M.
data division.
working-storage section.
01 x object reference.
01 y pic x.
procedure division.
call "S" using x x goback.
end program M.
identification division.
program-id. S.
data division.
linkage section.
01 a object reference.
01 b object reference.
procedure division using a b.
set a to null if b = null display "null" end-if goback.
end program S.
"#;
    let errors = translated_together(&[call.to_string()], Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("CALL: S gets X, an object reference which something else there is too, and Java copies it")), "{errors:?}");
    // By a name in an item the run ends when the program is called. calls-463.
    let by_item = call.replace("01 y pic x.", "01 y pic x value \"S\".").replace("call \"S\"", "call y");
    assert_eq!(common::interpreted_by(&[by_item.clone()], Dialect::MicroFocus), "null\n");
    let failures = common::java_failures("oo-reference-by-item", &[vec![by_item]], Dialect::MicroFocus);
    assert!(failures.contains("not supported in Java: CALL: S gets X, an object reference which something else there is too, and Java copies it"), "{failures}");
    let invoke = r#"identification division.
program-id. M.
environment division.
object section.
class-control.
    K is class "k"
    Base is class "base".
data division.
working-storage section.
01 o object reference.
01 x object reference.
procedure division.
invoke K "new" returning o
set x to K
invoke o "two" using x x
stop run.
end program M.
class-id. K inherits from Base.
object section.
class-control.
    K is class "k"
    Base is class "base".
object.
method-id. "two".
linkage section.
01 a object reference.
01 b object reference.
procedure division using a b.
set a to null
if b = null display "same" else display "copy" end-if
exit method.
end method "two".
end object.
end class K.
"#;
    let failures = common::java_failures("oo-reference-twice", &[vec![invoke.to_string()]], Dialect::MicroFocus);
    assert!(failures.contains("gets X, an object reference which something else there is too, and Java copies it"), "{failures}");
    // A method which another one invokes changes the object reference by its name; and RETURN-CODE, which is no item, twice.
    // calls-446 and calls-447.
    let further = r#"$set ooctrl(-w)
identification division.
program-id. M.
environment division.
object section.
class-control.
    C is class "C" Base is class "base".
data division.
procedure division.
invoke C "one" goback.
end program M.
class-id. C inherits from Base.
object section.
class-control.
    C is class "C" Base is class "base".
class-object.
object-storage section.
01 d object reference.
method-id. "one".
procedure division.
set d to C invoke self "two" using d exit method.
end method "one".
method-id. "two".
linkage section.
01 a object reference.
procedure division using a.
invoke self "three" if a = null display "null" else display "kept" end-if exit method.
end method "two".
method-id. "three".
procedure division.
set d to null exit method.
end method "three".
end class-object.
end class C.
"#;
    let code = r#"$set ooctrl(-w) NOP64
identification division.
program-id. M.
environment division.
object section.
class-control.
    C is class "C".
data division.
procedure division.
move 3 to return-code invoke C "two" using return-code return-code goback.
end program M.
class-id. C inherits from Base.
object section.
class-control.
    C is class "C" Base is class "base".
class-object.
method-id. "two".
linkage section.
01 a pic s9(9) comp.
01 b pic s9(9) comp.
procedure division using a b.
move 5 to a display b exit method.
end method "two".
end class-object.
end class C.
"#;
    for (source, shown, words) in [
        (further, "null\n", "gets D, an object reference which something else there is too, and Java copies it"),
        (code, "+000000005\nENDED WITH 5", "gets RETURN-CODE BY REFERENCE twice, and Java copies it"),
    ] {
        assert_eq!(common::interpreted_by(&[source.to_string()], Dialect::MicroFocus), shown);
        let failures = common::java_failures("oo-given-further", &[vec![source.to_string()]], Dialect::MicroFocus);
        assert!(failures.contains("not supported in Java: INVOKE: ") && failures.contains(words), "{failures}");
    }
    // Two references which are not the same item.
    let two = invoke.replace("using x x", "using x o").replace("set x to K", "move 1 to return-code move 0 to return-code");
    check_groups_with("oo-reference-two", &[vec![two]], &[], Dialect::MicroFocus, "\n");
}

/// A method which the class library calls and which never sets its item of RETURNING leaves the one of INVOKE as it is (HRLHLHDPF602),
/// which Java does not do yet: the run ends there. calls-435.
#[test]
fn returning_never_set_for_the_class_library_hrlhlhdpf602() {
    let program = r#"identification division.
program-id. M.
environment division.
object section.
class-control.
    K is class "k" Base is class "base" Callback is class "callback".
data division.
working-storage section.
01 g object reference.
01 c object reference.
01 r object reference.
procedure division.
invoke K "new" returning g
set r to g
invoke Callback "new" using g "mute" returning c
invoke c "invoke" returning r
if r = null display "null" else display "kept" end-if
stop run.
end program M.
class-id. K inherits from Base.
object section.
class-control.
    K is class "k" Base is class "base".
object.
method-id. "mute".
linkage section.
01 a object reference.
procedure division returning a.
display "mute" exit method.
end method "mute".
end object.
end class K.
"#;
    assert_eq!(common::interpreted_by(&[program.to_string()], Dialect::MicroFocus), "mute\nkept\n");
    let failures = common::java_failures("oo-returning-unset", &[vec![program.to_string()]], Dialect::MicroFocus);
    assert!(failures.contains("not supported in Java: mute gives A back to the class library, but never sets it"), "{failures}");
}
