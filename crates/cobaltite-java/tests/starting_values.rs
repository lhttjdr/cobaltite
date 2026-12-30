//! What items without a VALUE have at first: the bytes of the interpreter. By the rules of
//! IBM those are low-values, which a number only has in a `Cobol.Area`, and only if it can be
//! used before it is set.

mod common;

use common::{check_groups, check_groups_by, java_shown, source, translated_together, with_files, with_rules};
use cobaltite_semantics::Dialect;

const DATA: &str = "01 EARLY PIC 9(3).
01 EARLY-PACKED PIC S9(5) COMP-3.
01 COUNTER PIC 9(3).
01 TOTAL PIC S9(5) COMP-3.
01 BINARY-ONE PIC 9(4) COMP.
01 TEXT-ONE PIC X(4).
01 GROUPED.
 05 G-NUMBER PIC 9(2).
 05 G-TEXT PIC X(2).
01 LATER PIC 9(2).
01 N PIC 9 VALUE 0.";

const PROCEDURE: &str = "DISPLAY TEXT-ONE '|' BINARY-ONE '|' GROUPED '|' EARLY '|' EARLY-PACKED.
    MOVE 0 TO COUNTER. PERFORM 3 TIMES ADD 1 TO COUNTER END-PERFORM. DISPLAY COUNTER.
    COMPUTE TOTAL = COUNTER * 2. DISPLAY TOTAL.
    IF N = 1 MOVE 1 TO LATER END-IF. DISPLAY LATER.
    ADD 1 TO EARLY. DISPLAY EARLY. STOP RUN.";

#[test]
fn as_in_the_interpreter() {
    let file = with_files(
        "BEFOREREAD",
        "SELECT F ASSIGN TO '@/in.txt' ORGANIZATION LINE SEQUENTIAL.",
        "FD F.\n01 R.\n 05 R-KEY PIC X(3).\n 05 R-NUMBER PIC 9(3).",
        "01 W PIC X.",
        "OPEN INPUT F. DISPLAY R-KEY '|' R-NUMBER. READ F. DISPLAY R-KEY '|' R-NUMBER. CLOSE F. STOP RUN.",
    );
    check_groups("starting", &[vec![source("STARTING", DATA, PROCEDURE)], vec![file.clone()]], &[("in.txt", b"ABC123\n")]);
    check_groups_by("starting-gc", &[vec![file.replace("BEFOREREAD", "BEFOREGC")]], &[("in.txt", b"ABC123\n")], Dialect::GnuCobol);
}

#[test]
fn only_numbers_used_before_they_are_set_are_areas() {
    let java = &translated_together(&[source("STARTING", DATA, PROCEDURE)], Dialect::Ibm).unwrap()[0].source;
    // Set on each path before it is used.
    for field in ["int counter", "int total"] {
        assert!(java.contains(field), "{field}\n\n{java}");
    }
    for area in ["earlyArea", "earlyPackedArea", "laterArea"] {
        assert!(java.contains(area), "{area}\n\n{java}");
    }
    assert!(!java.contains("counterArea") && !java.contains("totalArea"), "{java}");
    assert!(java.contains("it can be used before it is set on some path"), "{java}");
    // Zeros are a number.
    assert!(!java.contains("binaryOneArea"), "{java}");
    assert!(java.contains("\"\\000\\000\\000\\000\""), "{java}");
}

/// A paragraph which is performed at the start, before anything is set, and again later.
const PERFORMED: &str = "01 AFTER-SHOW PIC 9(3).
01 READ-IN-SHOW PIC 9(3).
01 GROUPED.
 05 G-NUMBER PIC 9(2).
 05 G-TEXT PIC X.
01 MINUS PIC S9 VALUE -2.";

const PERFORMING: &str = "PERFORM SHOW. MOVE 1 TO AFTER-SHOW. MOVE 2 TO READ-IN-SHOW. PERFORM SHOW.
    DISPLAY AFTER-SHOW. ADD 1 TO AFTER-SHOW. PERFORM SHOW. DISPLAY AFTER-SHOW.
    MOVE 5 TO G-NUMBER. MOVE MINUS TO GROUPED. DISPLAY G-NUMBER '|' G-TEXT. STOP RUN.
SHOW.
    DISPLAY 'SHOWN ' READ-IN-SHOW.";

/// A `VALUE` of a group which is a number, or whose first item has characters, needs no area, whatever redefines it. Another one does, also
/// where the program names neither description (HRLHLHPDF40R; Enterprise COBOL 6.4 Language Reference, p. 246).
#[test]
fn only_a_value_which_is_no_number_needs_an_area_hrlhlhpdf40r() {
    let data = "01 G1 VALUE 'abcd'.\n 05 TEXT-ONE PIC X(4).\n 05 R1 REDEFINES TEXT-ONE PIC 9(4).
01 G2 VALUE '0012'.\n 05 NUMBER-ONE PIC S9(4).\n 05 R2 REDEFINES NUMBER-ONE PIC X(4).
01 G3 VALUE 'abcd'.\n 05 LETTERS PIC S9(4).\n 05 R3 REDEFINES LETTERS PIC X(4).";
    let program = source("GROUPVALUES", data, "INITIALIZE G1. DISPLAY G1 G2 G3. STOP RUN.");
    for dialect in [Dialect::Ibm, Dialect::MicroFocus, Dialect::GnuCobol] {
        let java = &translated_together(&[program.clone()], dialect).unwrap()[0].source;
        assert!(java.contains("lettersArea") && !java.contains("textOneArea") && !java.contains("numberOneArea"), "{dialect:?}\n{java}");
    }
}

/// Behind the first description of a storage are the bytes of the interpreter: in the record area of a file whose first record is the
/// shorter one, which a WRITE gives to the file, and there not after spaces were moved to it. Behind a record of data, apart from the
/// bytes of a VALUE, is the byte of `run.data-without-value`: spaces for Micro Focus, RM/COBOL and GnuCOBOL with GC+MF, GC+ACU or
/// GC+RM, the byte of DEFAULTBYTE (HRCDRHCDIR2L: 64 is the space of EBCDIC), and X"00" for IBM and GnuCOBOL. `run` and compiled
/// programs have X"00" there for Micro Focus, not yet corrected (SHS-150).
#[test]
fn behind_the_first_description_hrcdrhcdir2l() {
    let file = |name: &str, first: &str| {
        let records = "FD F.\n01 R PIC X(4).\n01 LONGER PIC X(8).";
        with_files(name, &format!("SELECT F ASSIGN TO '@/{name}.txt'."), records, "01 W PIC X.", &format!("OPEN OUTPUT F. {first} MOVE 'AA' TO R. WRITE LONGER. CLOSE F. STOP RUN."))
    };
    let files = [vec![file("LONGERREC", "")], vec![file("LONGERSPACES", "MOVE SPACES TO LONGER.")]];
    check_groups("behind-in-files", &files, &[]);
    check_groups_by("behind-in-files-mf", &files, &[], Dialect::MicroFocus);
    let record = |name: &str, level: &str| {
        let data = format!("{level} A PIC X(4) VALUE 'abcd'.\n{level} R REDEFINES A PIC X(6).");
        let procedure = "IF R = 'abcd' DISPLAY 'SPACES' \
            ELSE IF R(5:2) = X\"4040\" DISPLAY '4040' \
            ELSE IF R(5:2) = X\"4141\" DISPLAY '4141' \
            ELSE IF R(5:2) = X\"0000\" DISPLAY 'ZERO' \
            ELSE DISPLAY 'OTHER' END-IF END-IF END-IF END-IF. DISPLAY A. STOP RUN.";
        source(name, &data, procedure)
    };
    check_groups_by("behind-low-values", &[vec![format!("$SET DEFAULTBYTE\"0\"\n{}", record("LOWBEHIND", "01"))]], &[], Dialect::MicroFocus);
    let byte64 = format!("$SET DEFAULTBYTE\"64\"\n{}", record("BYTE64", "01"));
    let byte65 = format!("$SET DEFAULTBYTE\"65\"\n{}", record("BYTE65", "01"));
    assert_eq!(java_shown("behind-byte", &[vec![byte64], vec![byte65]], Dialect::MicroFocus), ["4040\nabcd\n", "4141\nabcd\n"]);
    let groups = [vec![record("SPACESONE", "01")], vec![record("SPACESSEVEN", "77")]];
    assert_eq!(java_shown("behind-spaces", &groups, Dialect::MicroFocus), ["SPACES\nabcd\n", "SPACES\nabcd\n"]);
    // GC+MF has spaces for data without a VALUE, as RM/COBOL, GC+ACU and GC+RM do.
    let gc_mf = || cobaltite_semantics::Rules::load(&["GC".to_string(), "GC+MF".to_string()], std::path::Path::new("")).unwrap();
    assert_eq!(with_rules(gc_mf(), || java_shown("behind-gc-mf", &[vec![record("GCSPACES", "01")]], Dialect::GnuCobol)), ["SPACES\nabcd\n"]);
    // The bytes which another description has from its VALUE stay.
    let valued = source(
        "VALUEDBEHIND",
        "01 A PIC X(4) VALUE 'abcd'.\n01 R REDEFINES A.\n 05 R1 PIC X(4).\n 05 R2 PIC X(2) VALUE 'zz'.",
        "IF R2 = 'zz' DISPLAY 'zz' END-IF. IF R2 = SPACES DISPLAY 'spaces' END-IF. IF R2 = LOW-VALUES DISPLAY 'low' END-IF. DISPLAY A. STOP RUN.",
    );
    // Under Micro Focus a VALUE in a redefinition is refused, so GC+MF is the dialect of this case.
    with_rules(gc_mf(), || check_groups_by("behind-valued-gc-mf", &[vec![valued]], &[], Dialect::GnuCobol));
    // A VALUE of another record stops no byte here.
    let other = source(
        "OTHERVALUE",
        "01 A PIC X(4) VALUE 'abcd'.\n01 R REDEFINES A PIC X(6).\n01 OTHER PIC X(6) VALUE 'zzzzzz'.",
        "IF R = 'abcd' DISPLAY 'SPACES' ELSE DISPLAY 'OTHER' END-IF. DISPLAY A. STOP RUN.",
    );
    assert_eq!(java_shown("behind-other-value", &[vec![other]], Dialect::MicroFocus), ["SPACES\nabcd\n"]);
    // A table whose VALUE ... FROM ... TO gives its bytes keeps them where a rule file allows it for IBM (types.table-values).
    let folder = std::env::temp_dir().join(format!("cobaltite-t1257-rule-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("ibm-table-values.toml");
    std::fs::write(&path, "format = 1\nname = 'ibm-table-values'\nextends = ['IBM']\n[types]\ntable-values = true\n").unwrap();
    let rules = cobaltite_semantics::Rules::load(&[path.to_string_lossy().into_owned()], std::path::Path::new("")).unwrap();
    let program = source(
        "VALUEFROM",
        "01 A PIC X(4) VALUE 'abcd'.\n01 R REDEFINES A.\n 05 R1 PIC X(4).\n 05 T PIC X OCCURS 2 VALUE 'z' FROM (1) TO (2).",
        "DISPLAY R. STOP RUN.",
    );
    with_rules(rules, || check_groups_by("behind-value-from", &[vec![program]], &[], Dialect::Ibm));
    let _ = std::fs::remove_dir_all(&folder);
}

/// Under NOBOUND and NOBOUNDOPT a subscript can reach behind the table: the record is one which a subscript reaches, so the storage
/// stays behind the first description (X"00" where run has it), not the byte of the rule (HRCDRHCDIR2L).
#[test]
fn behind_a_record_which_a_subscript_reaches_hrcdrhcdir2l() {
    let data = "01 G.\n 05 E PIC X OCCURS 2.\n01 R REDEFINES G PIC X(6).\n01 I PIC 9 VALUE 3.";
    let program = format!(
        "$SET NOBOUND NOBOUNDOPT\n{}",
        source(
            "NOBOUNDBEHIND",
            data,
            "IF R(3:2) = LOW-VALUES DISPLAY 'ZERO' ELSE DISPLAY 'OTHER' END-IF. IF I = 0 DISPLAY E(I) END-IF. STOP RUN.",
        )
    );
    check_groups_by("behind-nobound", &[vec![program]], &[], Dialect::MicroFocus);
}

/// Where the start of the record is not known (a parameter of the first program), spaces stay behind the first description, even where
/// DEFAULTBYTE gives another byte; run refuses a program called without its parameter, so the Java text is pinned (HRCDRHCDIR2L).
#[test]
fn behind_a_parameter_of_the_first_program_stays_spaces_hrcdrhcdir2l() {
    let program = "$SET DEFAULTBYTE\"64\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. PARAMBEHIND.\nDATA DIVISION.\nLINKAGE SECTION.\n\
        01 L PIC X(4).\n01 R REDEFINES L PIC X(6).\nPROCEDURE DIVISION USING L.\n\
        IF R(5:2) = SPACES DISPLAY 'SPACES' END-IF. DISPLAY L '|' R. GOBACK.\n"
        .to_string();
    let java = &translated_together(&[program], Dialect::MicroFocus).unwrap()[0].source;
    assert!(java.contains("new Cobol.Area(6") && !java.contains("@@"), "{java}");
}

/// A number which has a zero with a minus sign from the `VALUE` of its group is in an area where the rules keep that sign, for Micro Focus
/// (HRLHLHDPF60RS005), also if only one occurrence has it. It is a field with a positive zero, and in the dialects which drop the sign.
#[test]
fn a_zero_with_a_minus_sign_needs_an_area_hrlhlhdpf60rs005() {
    for (value, dialect, is_area) in [
        ("0012000p", Dialect::MicroFocus, true),
        ("00120000", Dialect::MicroFocus, false),
        ("0012000p", Dialect::Ibm, false),
        ("0012000p", Dialect::GnuCobol, false),
    ] {
        let data = format!("01 G VALUE '{value}'.\n 05 AMOUNT PIC S9(4) OCCURS 2.\n01 B PIC S9(6).");
        let program = source("MINUSZERO", &data, "MOVE AMOUNT(1) TO B. MOVE AMOUNT(2) TO B. IF B = 0 DISPLAY 'ZERO' END-IF. STOP RUN.");
        let java = &translated_together(&[program], dialect).unwrap()[0].source;
        assert_eq!(java.contains("amountArea"), is_area, "{value} {dialect:?}\n{java}");
    }
}

#[test]
fn after_a_perform_only_what_may_be_unset_before_it() {
    check_groups("performed", &[vec![source("PERFORMED", PERFORMED, PERFORMING)]], &[]);
    let java = &translated_together(&[source("PERFORMED", PERFORMED, PERFORMING)], Dialect::Ibm).unwrap()[0].source;
    // SHOW does not use it, so the PERFORM at the start does not matter after it is set.
    assert!(java.contains("int afterShow") && !java.contains("afterShowArea"), "{java}");
    // SHOW uses it before it is set.
    assert!(java.contains("readInShowArea"), "{java}");
}

/// Numbers which are only used by their values: what the interpreter reads from their bytes
/// at the start, low-values for IBM, is 0 for binary ones, so they are fields with it. Zoned ones
/// are no numbers then (run.invalid-zoned).
const BY_VALUE: &str = "01 COUNTED PIC 9(3) COMP.
01 TABLE-ONE.
 05 ELEMENT PIC 9(2) COMP OCCURS 3.
01 COMPARED PIC 9(3).
01 SHOWN PIC 9(3) VALUE 0.
01 I PIC 9 VALUE 1.";

const BY_VALUE_USED: &str = "ADD 1 TO COUNTED. IF COUNTED > 0 MOVE COUNTED TO SHOWN END-IF. DISPLAY SHOWN.
    ADD 5 TO ELEMENT (2). COMPUTE SHOWN = ELEMENT (I) + ELEMENT (2) + COUNTED. DISPLAY SHOWN.
    IF COMPARED = SPACES DISPLAY 'SPACES' ELSE DISPLAY 'NOT SPACES' END-IF. STOP RUN.";

#[test]
fn numbers_used_by_their_values_are_fields() {
    let packed = source("PACKED", "01 P PIC S9(3) COMP-3.\n01 SHOWN PIC S9(3) VALUE 0.", "COMPUTE SHOWN = P + 1. DISPLAY SHOWN. STOP RUN.");
    let zoned = source("ZONEDLOW", "01 Z PIC 9(3).\n01 SHOWN PIC 9(3) VALUE 0.", "COMPUTE SHOWN = Z + 1. DISPLAY SHOWN. STOP RUN.");
    check_groups("by-value", &[vec![source("BYVALUE", BY_VALUE, BY_VALUE_USED)], vec![packed.clone()], vec![zoned.clone()]], &[]);
    let java = &translated_together(&[source("BYVALUE", BY_VALUE, BY_VALUE_USED)], Dialect::Ibm).unwrap()[0].source;
    assert!(java.contains("int counted") && !java.contains("countedArea"), "{java}");
    assert!(!java.contains("elementArea") && !java.contains("tableOneArea"), "{java}");
    // A comparison with SPACES looks at its characters.
    assert!(java.contains("comparedArea"), "{java}");
    // All zeros are not a packed number: it stays in an area, and the program fails where it
    // is read, as in the interpreter.
    let java = &translated_together(&[packed], Dialect::Ibm).unwrap()[0].source;
    assert!(java.contains("pArea"), "{java}");
    // So are low-values in a zoned number.
    let java = &translated_together(&[zoned], Dialect::Ibm).unwrap()[0].source;
    assert!(java.contains("zArea"), "{java}");
}

/// A program which starts anew has the same values again: after CANCEL, and when it is INITIAL.
#[test]
fn by_value_again_after_cancel() {
    let sub = |name: &str, initial: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}{initial}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 COUNTED PIC 9(3) COMP.\n01 SHOWN PIC 9(3) VALUE 0.\nPROCEDURE DIVISION.\n\
             ADD 1 TO COUNTED. MOVE COUNTED TO SHOWN. DISPLAY '{name} ' SHOWN. GOBACK.\n"
        )
    };
    let main = source("AGAIN", "01 W PIC X.", "CALL 'COUNTER'. CALL 'COUNTER'. CANCEL 'COUNTER'. CALL 'COUNTER'.
        CALL 'FRESH'. CALL 'FRESH'. STOP RUN.");
    let all = vec![main, sub("COUNTER", ""), sub("FRESH", " IS INITIAL")];
    check_groups("by-value-again", &[all.clone()], &[]);
    let java = translated_together(&all, Dialect::Ibm).unwrap();
    for class in java.iter().filter(|c| c.source.contains("counted")) {
        assert!(class.source.contains("int counted") && !class.source.contains("countedArea"), "{}", class.source);
    }
}

/// Each occurrence of a small table is followed alone, if its subscripts are numbers.
const TABLES: &str = "01 FULL-TABLE.
 05 FULL-ELEMENT PIC 9(2) OCCURS 2.
01 HALF-TABLE.
 05 HALF-ELEMENT PIC 9(2) OCCURS 2.
01 VARIED-TABLE.
 05 VARIED-ELEMENT PIC 9(2) OCCURS 2.
01 LOOP-TABLE.
 05 LOOP-ELEMENT PIC 9(2) OCCURS 2.
01 I PIC 9 VALUE 2.";

const TABLES_USED: &str = "MOVE 1 TO FULL-ELEMENT (1). MOVE 2 TO FULL-ELEMENT (2). DISPLAY FULL-ELEMENT (2) FULL-ELEMENT (1).
    MOVE 3 TO HALF-ELEMENT (1). DISPLAY HALF-ELEMENT (1) '|' HALF-ELEMENT (2).
    MOVE 4 TO VARIED-ELEMENT (1). DISPLAY VARIED-ELEMENT (I).
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 MOVE I TO LOOP-ELEMENT (I) END-PERFORM. DISPLAY LOOP-ELEMENT (1).
    STOP RUN.";

#[test]
fn occurrences_of_small_tables() {
    check_groups("tables", &[vec![source("TABLES", TABLES, TABLES_USED)]], &[]);
    let java = &translated_together(&[source("TABLES", TABLES, TABLES_USED)], Dialect::Ibm).unwrap()[0].source;
    // Both are set by subscripts which are numbers before they are used.
    assert!(!java.contains("fullTableArea") && !java.contains("fullElementArea"), "{java}");
    // The second one is used before it is set.
    assert!(java.contains("halfTableArea") || java.contains("halfElementArea"), "{java}");
    // A subscript which is not a number uses both, and one is not set.
    assert!(java.contains("variedTableArea") || java.contains("variedElementArea"), "{java}");
    // A loop sets none of them as far as the analysis knows (T0030).
    assert!(java.contains("loopTableArea") || java.contains("loopElementArea"), "{java}");
}
