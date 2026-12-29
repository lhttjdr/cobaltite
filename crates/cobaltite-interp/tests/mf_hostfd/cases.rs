//! HOSTFD of Micro Focus: the record area of a file is there only while the file is open (HRCDRHCDIR8S). Not for
//! EXTERNAL and SORT files, nor for files of SAME RECORD AREA. Access before OPEN or after CLOSE "may" give COBRT203 or
//! COBRT114 (HRERRHRERR4D, 2B), which name a record area which is not there only among their possible causes; no page
//! tells that the error always comes, nor what the area holds after OPEN. Both are points: UFI039 and UFI040, refused
//! by default, `unguaranteed` uses the area as without HOSTFD.
//!
//! The same programs run here in the interpreter, and translated to Java in crates/cobaltite-java/tests/mf_hostfd.rs:
//! `ran_in` of the file which has this one as a module runs them.

use super::{ran_in, Ran};

/// A folder of its own for each.
fn folder() -> std::path::PathBuf {
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-hostfd-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A run of these sources, which are compiled on their own, in a folder of its own.
fn ran_as(sources: &[String], syntax: &str, levels: &[&str]) -> Ran {
    let dir = folder();
    let ran = ran_in(&dir, sources, syntax, levels);
    let _ = std::fs::remove_dir_all(&dir);
    ran
}

fn ran_by(source: &str, levels: &[&str]) -> Ran {
    ran_as(&[source.to_string()], "MF:VC-2.3-U2", levels)
}

const HOSTFD: &str = "$SET HOSTFD";
const ALL: [&str; 3] = ["UFI039=unguaranteed", "UFI040=unguaranteed", "UFI041=unguaranteed"];

/// A program with the sequential file F of the record FR, 05 FA PIC X(3) and 05 FB PIC X(3), and FILE STATUS S.
fn file_program(head: &str, data: &str, procedure: &str) -> String {
    format!(
        "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    )
}

fn ufi039(for_place: &str) -> String {
    format!("not supported: {for_place} is used, but the file F is not open (HOSTFD, HRCDRHCDIR8S) (UFI039 ")
}

fn ufi040(for_place: &str) -> String {
    format!("not supported: {for_place} is used, but nothing has filled it since the file F was opened (HOSTFD, HRCDRHCDIR8S) (UFI040 ")
}

/// What a lowering refusal says, for a program which is refused when lowered.
fn refused_lowering(source: &str, levels: &[&str]) -> String {
    let r = ran_by(source, levels);
    r.ended.unwrap_or_else(|| panic!("ended well: {}\n{source}", r.out))
}

/// With the three points unguaranteed the lowering takes the program; what comes after is no refusal of HOSTFD.
fn accepted_at_lowering(r: &Ran, source: &str) {
    assert!(r.ended.as_deref().is_none_or(|t| !t.contains("HOSTFD") && !t.contains("UFI039") && !t.contains("UFI040")), "{:?}\n{source}", r.ended);
}

/// HRCDRHCDIR8S: the items which the SELECT and FD clauses name in a record area which is there only while its file
/// is open are refused at lowering unless the three points are unguaranteed: the RELATIVE KEY, the item of RECORD DEPENDING
/// ON, the item which ASSIGN names, and the items of LINAGE (also inside an expression).
#[test]
fn items_of_select_and_fd_hrcdrhcdir8s() {
    let levels: [&[&str]; 4] = [&[], &["UFI039=unguaranteed"], &["UFI040=unguaranteed"], &["UFI039=unguaranteed", "UFI040=unguaranteed"]];
    for (what, program, phrase) in [
        (
            "RELATIVE KEY",
            format!(
                "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO '@/f.dat' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY FB FILE STATUS S.\n\
                 DATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR.\n 05 FB PIC 9(4).\n 05 FA PIC X(2).\nWORKING-STORAGE SECTION.\n\
                 01 S PIC XX.\nPROCEDURE DIVISION.\nOPEN OUTPUT F CLOSE F STOP RUN.\n"
            ),
            "not supported: the RELATIVE KEY FB, which is in the record area of F, there only while F is open (HOSTFD, HRCDRHCDIR8S)",
        ),
        (
            "RECORD DEPENDING ON",
            format!(
                "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
                 FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON FA.\n01 FR.\n 05 FA PIC 9(3).\n 05 FB PIC X(3).\n\
                 WORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
            ),
            "not supported: the item of RECORD DEPENDING ON FA, which is in the record area of F, there only while F is open (HOSTFD, HRCDRHCDIR8S)",
        ),
        (
            "ASSIGN item",
            format!(
                "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO DYNAMIC FB ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
                 01 FR.\n 05 FB PIC X(12).\n 05 FA PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
            ),
            "not supported: the item which ASSIGN names FB, which is in the record area of F, there only while F is open (HOSTFD, HRCDRHCDIR8S)",
        ),
        (
            "LINAGE in an expression",
            format!(
                "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
                 FD F LINAGE IS FB LINES.\n01 FR.\n 05 FA PIC X(3).\n 05 FB PIC 9(3).\nWORKING-STORAGE SECTION.\n\
                 01 S PIC XX.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
            ),
            "not supported: the item of LINAGE FB, which is in the record area of F, there only while F is open (HOSTFD, HRCDRHCDIR8S)",
        ),
    ] {
        for level in levels {
            let text = refused_lowering(&program, level);
            assert!(text.contains(phrase), "{what} {level:?}: {text}");
        }
        accepted_at_lowering(&ran_by(&program, &ALL), &program);
    }
}

/// HRCDRHCDIR8S: files of SORT are not affected: their record area is there always, as without HOSTFD.
#[test]
fn sort_file_is_not_affected_hrcdrhcdir8s() {
    let sort = format!(
        "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT W ASSIGN TO '@/w.dat'.\nDATA DIVISION.\nFILE SECTION.\nSD W.\n01 WR PIC X(3).\nWORKING-STORAGE SECTION.\n\
         01 S PIC XX.\nPROCEDURE DIVISION.\nMOVE 'abc' TO WR DISPLAY '[' WR ']' STOP RUN.\n"
    );
    let r = ran_by(&sort, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[abc]"), "{:?}", r.ended);
}

/// HRCDRHCDIR8S: with NOHOSTFD the record area is there always, as without the directive.
#[test]
fn nohostfd_runtime_hrcdrhcdir8s() {
    for head in ["$SET NOHOSTFD", "$SET HOSTFD NOHOSTFD"] {
        let source = file_program(head, "", "MOVE 'XYZ' TO FR OPEN OUTPUT F DISPLAY '[' FB ']' CLOSE F");
        let r = ran_by(&source, &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[   ]"), "{head}: {:?}", r.ended);
    }
}

/// HRCDRHCDIR8S: with HOSTFD the record area is there only while the file is open. Used before OPEN or after CLOSE it is
/// UFI039: refused by default, `unguaranteed` uses it as without HOSTFD. The other point, UFI040, is default then.
#[test]
fn area_outside_open_is_ufi039_hrcdrhcdir8s() {
    let before = file_program(HOSTFD, "", "MOVE 'abc' TO FR OPEN OUTPUT F CLOSE F");
    let r = ran_by(&before, &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi039("FR")) && r.out.is_empty(), "{text}: {}", r.out);
    assert_eq!(r.noticed, Vec::<String>::new());
    let r = ran_by(&before, &["UFI039=unguaranteed"]);
    assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed), (None, "", vec!["UFI039".to_string()]), "{:?}", r.ended);
    // After CLOSE the area is not there again.
    let after = file_program(HOSTFD, "", "OPEN OUTPUT F MOVE 'abc' TO FR WRITE FR CLOSE F MOVE 'xyz' TO FR");
    let r = ran_by(&after, &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi039("FR")) && r.out.is_empty(), "{text}: {}", r.out);
    let r = ran_by(&after, &["UFI039=unguaranteed"]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, ""), "{:?}", r.ended);
}

/// HRCDRHCDIR8S: after a successful OPEN nothing has filled the record area, which is UFI040: refused by default,
/// `unguaranteed` uses the bytes as they are, as without HOSTFD. A READ of a record as long as the area fills it; after a
/// second OPEN nothing has filled it again.
#[test]
fn area_after_open_is_ufi040_hrcdrhcdir8s() {
    let source = file_program(HOSTFD, "", "OPEN OUTPUT F DISPLAY '[' FB ']' CLOSE F");
    let r = ran_by(&source, &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi040("FB")) && r.out.is_empty(), "{text}: {}", r.out);
    let second = file_program(HOSTFD, "", "OPEN OUTPUT F MOVE 'abc' TO FR CLOSE F OPEN INPUT F DISPLAY '[' FB ']' CLOSE F");
    let r = ran_by(&second, &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi040("FB")) && r.out.is_empty(), "{text}: {}", r.out);
    let r = ran_by(&second, &["UFI040=unguaranteed"]);
    assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed), (None, "[   ]", vec!["UFI040".to_string()]), "{:?}", r.ended);
    // A READ defines the whole area again.
    let read = file_program(HOSTFD, "", "OPEN OUTPUT F MOVE 'one' TO FR WRITE FR CLOSE F OPEN INPUT F READ F DISPLAY '[' FR ']' CLOSE F");
    let r = ran_by(&read, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[one   ]"), "{:?}", r.ended);
    // `unguaranteed` takes the area as without HOSTFD: what was in it stays.
    let old = file_program(HOSTFD, "", "MOVE 'XYZ' TO FR OPEN OUTPUT F DISPLAY '[' FB ']' CLOSE F");
    let r = ran_by(&old, &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[   ]"), "{:?}", r.ended);
    // With UFI039 unguaranteed only, UFI040 still refuses.
    let r = ran_by(&old, &["UFI039=unguaranteed"]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi040("FB")) && r.out.is_empty(), "{text}: {}", r.out);
}

/// HRLHLHPDFB02 of Enterprise Developer 2.1, HRLHLHPDFB03 of Visual COBOL 2.3 Update 2: the items beyond the range of the
/// record which READ gave are undefined, the point UFI041 with HOSTFD (HRCDRHCDIR8S): refused by default where they are
/// used, spaces with a warning at `unguaranteed`. What the record has, and what the program fills, is used as any other;
/// the next READ of a whole record fills the area; READ INTO moves only the record; lines are followed by spaces.
#[test]
fn rest_after_a_shorter_record_is_ufi041_hrlhlhpdfb02_hrlhlhpdfb03() {
    let program = |organization: &str, procedure: &str| {
        format!(
            "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/f.dat' ORGANIZATION {organization} FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F RECORD VARYING FROM 3 TO 6.\n01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\n01 GR PIC X(3).\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 W PIC X(6) VALUE ALL '*'.\nPROCEDURE DIVISION.\n\
             OPEN OUTPUT F MOVE 'one' TO GR WRITE GR MOVE 'twotwo' TO FR WRITE FR CLOSE F OPEN INPUT F READ F\n{procedure}\n CLOSE F STOP RUN.\n"
        )
    };
    let place = |item: &str| format!("not supported: {item} is used, but READ left it undefined, as the record of F was shorter (HOSTFD, HRLHLHPDFB02) (UFI041 ");
    for (procedure, item, accepted) in [
        ("DISPLAY '[' FB ']'", "FB", "[   ]"),
        ("DISPLAY '[' FR ']'", "FR", "[one   ]"),
        ("IF FB = SPACES DISPLAY 'spaces'", "FB", "spaces"),
    ] {
        for level in [&[] as &[&str], &["UFI041=measured"], &["UFI039=unguaranteed", "UFI040=unguaranteed"]] {
            let r = ran_by(&program("SEQUENTIAL", procedure), level);
            let text = r.ended.unwrap_or_else(|| panic!("{procedure} {level:?} ended well: {}", r.out));
            assert!(text.starts_with(&place(item)) && r.out.is_empty(), "{procedure} {level:?}: {text}: {}", r.out);
        }
        let r = ran_by(&program("SEQUENTIAL", procedure), &["UFI041=unguaranteed"]);
        assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed), (None, accepted, vec!["UFI041".to_string()]), "{procedure}: {:?}", r.ended);
        // Without HOSTFD, the default: spaces, and no message.
        let r = ran_by(&program("SEQUENTIAL", procedure).replace(HOSTFD, "$SET NOHOSTFD"), &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed), (None, accepted, vec![]), "{procedure}: {:?}", r.ended);
    }
    for (organization, procedure, shown) in [
        ("SEQUENTIAL", "DISPLAY '[' FA ']'", "[one]"),
        ("SEQUENTIAL", "MOVE 'xyz' TO FB DISPLAY '[' FR ']'", "[onexyz]"),
        ("SEQUENTIAL", "READ F DISPLAY '[' FR ']'", "[twotwo]"),
        ("LINE SEQUENTIAL", "DISPLAY '[' FR ']'", "[one   ]"),
    ] {
        let r = ran_by(&program(organization, procedure), &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, shown), "{organization} {procedure}: {:?}", r.ended);
    }
    let into = program("SEQUENTIAL", "DISPLAY '[' W ']'").replace("OPEN INPUT F READ F\n", "OPEN INPUT F READ F INTO W\n");
    let r = ran_by(&into, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[one   ]"), "{:?}", r.ended);
    // RECORD VARYING DEPENDING ON L: L has the length of the record, and FR(1:L) is the record alone.
    let depending = |procedure: &str| {
        program("SEQUENTIAL", procedure)
            .replace("FROM 3 TO 6.", "FROM 3 TO 6 DEPENDING ON L.")
            .replace("01 S PIC XX.", "01 S PIC XX.\n01 L PIC 9(4) COMP-5.")
            .replace("MOVE 'one' TO GR WRITE GR", "MOVE 3 TO L MOVE 'one' TO GR WRITE GR MOVE 6 TO L")
    };
    let r = ran_by(&depending("DISPLAY '[' FR(1:L) ']' MOVE FR(1:L) TO W DISPLAY '[' W ']'"), &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[one] [one   ]"), "{:?}", r.ended);
    let r = ran_by(&depending("DISPLAY '[' FR(1:L) ']' DISPLAY '[' FR ']'"), &[]);
    assert!(r.ended.as_deref().is_some_and(|t| t.starts_with(&place("FR"))) && r.out == "[one]", "{:?} {}", r.ended, r.out);
    // MOVE of the record takes the marks along, and the end is where the copy is looked at; in a program with a STRING anywhere the MOVE is
    // the look already.
    for (moves, item, out) in [
        ("MOVE FR TO W DISPLAY 'moved' DISPLAY '[' W ']'", "W", "moved"),
        ("MOVE FR TO W DISPLAY 'moved' DISPLAY '[' W ']' STRING 'a' DELIMITED BY SIZE INTO S", "FR", ""),
    ] {
        let r = ran_by(&program("SEQUENTIAL", moves), &[]);
        assert!(r.ended.as_deref().is_some_and(|t| t.contains(&format!("{item} is used, but READ left it undefined"))) && r.out == out, "{moves}: {:?} {}", r.ended, r.out);
        let r = ran_by(&program("SEQUENTIAL", moves), &["UFI041=unguaranteed"]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "moved [one   ]"), "{moves}: {:?}", r.ended);
    }
}

/// HRCDRHCDIR8S: UFI040 also for what a statement reads whose changes are not followed: the names and values of ACCEPT and
/// DISPLAY for the environment and the command line (HRLHLHPDF801, HRLHLHPDF80D), the name of CANCEL, a table which SORT sorts
/// and a pointer which SET moves. What such a statement only fills is not used.
#[test]
fn what_other_statements_read_is_ufi040_hrcdrhcdir8s() {
    // Java refuses the statements for the command line and the values of the environment, whatever is in the item.
    let not_in_java = |text: &str| text.starts_with("not supported in Java: the arguments, the command line and the values of environment variables");
    for (statement, name) in [
        ("DISPLAY FA UPON ENVIRONMENT-NAME", "FA"),
        ("DISPLAY 'COBALTITE_HOSTFD' UPON ENVIRONMENT-NAME DISPLAY FA UPON ENVIRONMENT-VALUE", "FA"),
        ("DISPLAY FA UPON COMMAND-LINE", "FA"),
        ("ACCEPT W FROM ENVIRONMENT FA", "FA"),
        ("CANCEL FA", "FA"),
    ] {
        let source = file_program(HOSTFD, "01 W PIC X(3).", &format!("OPEN OUTPUT F {statement} DISPLAY 'on' CLOSE F"));
        for level in [&[] as &[&str], &["UFI039=unguaranteed"]] {
            let r = ran_by(&source, level);
            let text = r.ended.unwrap_or_else(|| panic!("{statement} ended well: {}", r.out));
            assert!((text.starts_with(&ufi040(name)) || not_in_java(&text)) && r.out.is_empty(), "{statement} {level:?}: {text}: {}", r.out);
        }
        let filled = source.replace("OPEN OUTPUT F", "OPEN OUTPUT F MOVE 'XQZ' TO FA");
        let r = ran_by(&filled, &[]);
        assert!(r.ended.as_deref().is_some_and(not_in_java) || (r.ended.is_none() && r.out == "on"), "{statement}: {:?} {}", r.ended, r.out);
    }
    let r = ran_by(&file_program(HOSTFD, "", "OPEN OUTPUT F DISPLAY FA UPON ENVIRONMENT-NAME DISPLAY 'on' CLOSE F"), &["UFI040=unguaranteed"]);
    assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed), (None, "on", vec!["UFI040".to_string()]), "{:?}", r.ended);
    // What is only filled.
    // ACCEPT FROM ARGUMENT-VALUE without an argument fills nothing (ON EXCEPTION, HRLHLHPDF801): what was not filled stays so.
    let next = "OPEN OUTPUT F ACCEPT FA FROM ARGUMENT-VALUE ON EXCEPTION DISPLAY 'none' END-ACCEPT";
    let r = ran_by(&file_program(HOSTFD, "", &format!("{next} DISPLAY FA CLOSE F")), &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!((text.starts_with(&ufi040("FA")) && r.out == "none") || (not_in_java(&text) && r.out.is_empty()), "{text}: {}", r.out);
    let r = ran_by(&file_program(HOSTFD, "", &format!("{next} MOVE 'XYZ' TO FA DISPLAY FA CLOSE F")), &[]);
    assert!(r.ended.as_deref().is_some_and(not_in_java) || (r.ended.is_none() && r.out == "none XYZ"), "{:?} {}", r.ended, r.out);
    let r = ran_by(&file_program(HOSTFD, "", "DISPLAY 'one' UPON COMMAND-LINE OPEN OUTPUT F ACCEPT FA FROM COMMAND-LINE DISPLAY FA CLOSE F"), &[]);
    assert!(r.ended.as_deref().is_some_and(not_in_java) || (r.ended.is_none() && r.out == "one"), "{:?} {}", r.ended, r.out);

    let of_record = |statement: &str| {
        file_program(HOSTFD, "01 A PIC X.", &format!("OPEN OUTPUT F {statement} DISPLAY 'on' CLOSE F")).replace(" 05 FB PIC X(3).\n", " 05 FT PIC X OCCURS 3.\n 05 FP POINTER.\n")
    };
    // Java has no SORT of a table, whatever is in it.
    let no_table_sort = |text: &str| text.starts_with("not supported in Java: SORT FT");
    for (statement, name, filling) in [("SORT FT ASCENDING KEY FT", "FT", "MOVE 'cbacba' TO FR"), ("SET FP UP BY 1", "FP", "SET FP TO NULL")] {
        let r = ran_by(&of_record(statement), &[]);
        let text = r.ended.unwrap_or_else(|| panic!("{statement} ended well: {}", r.out));
        assert!((text.starts_with(&ufi040(name)) || no_table_sort(&text)) && r.out.is_empty(), "{statement}: {text}: {}", r.out);
        let r = ran_by(&of_record(&format!("{filling} {statement}")), &[]);
        assert!(r.ended.as_deref().is_none_or(|t| !t.contains("UFI040")), "{statement}: {:?}", r.ended);
    }
}

/// HRCDRHCDIR8S: UFI040 also for what ALLOCATE and FREE read: the size, the text of INITIALIZED TO and the subscript of
/// RETURNING, and the pointer of FREE. The pointer of RETURNING is only filled.
#[test]
fn what_allocate_and_free_read_is_ufi040_hrcdrhcdir8s() {
    let of_record = |statement: &str| {
        file_program(HOSTFD, "01 P POINTER.\n01 T.\n 05 TP POINTER OCCURS 3.", &format!("OPEN OUTPUT F {statement} DISPLAY 'on' CLOSE F")).replace(" 05 FB PIC X(3).\n", " 05 FN PIC 9.\n 05 FP POINTER.\n")
    };
    for (statement, name, filling) in [
        ("ALLOCATE FN CHARACTERS RETURNING P", "FN", "MOVE 2 TO FN"),
        ("ALLOCATE 3 CHARACTERS INITIALIZED TO FA RETURNING P", "FA", "MOVE 'abc' TO FA"),
        ("ALLOCATE 3 CHARACTERS RETURNING TP(FN)", "FN", "MOVE 2 TO FN"),
        ("FREE FP", "FP", "ALLOCATE 3 CHARACTERS RETURNING FP"),
    ] {
        for level in [&[] as &[&str], &["UFI039=unguaranteed"]] {
            let r = ran_by(&of_record(statement), level);
            let text = r.ended.unwrap_or_else(|| panic!("{statement} ended well: {}", r.out));
            assert!(text.starts_with(&ufi040(name)) && r.out.is_empty(), "{statement} {level:?}: {text}: {}", r.out);
        }
        let r = ran_by(&of_record(&format!("{filling} {statement}")), &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "on"), "{statement}");
    }
}

/// HRCDRHCDIR8S: UFI040 also for what SET takes for others: the name after ENTRY, an object reference and, where both
/// points let the program be lowered, a pointer. The items which SET fills are not used, and are filled then.
#[test]
fn what_set_reads_is_ufi040_hrcdrhcdir8s() {
    let of_record = |statement: &str| {
        let data = "01 PP PROCEDURE-POINTER.\n01 P POINTER.\n01 O OBJECT REFERENCE.";
        file_program(HOSTFD, data, &format!("OPEN OUTPUT F {statement} DISPLAY 'on' CLOSE F")).replace(" 05 FB PIC X(3).\n", " 05 FP POINTER.\n 05 FO OBJECT REFERENCE.\n")
    };
    for (statement, name, filling) in [("SET PP TO ENTRY FA", "FA", "MOVE 'T' TO FA"), ("SET O TO FO", "FO", "SET FO TO NULL")] {
        for level in [&[] as &[&str], &["UFI039=unguaranteed"]] {
            let r = ran_by(&of_record(statement), level);
            let text = r.ended.unwrap_or_else(|| panic!("{statement} ended well: {}", r.out));
            assert!(text.starts_with(&ufi040(name)) && r.out.is_empty(), "{statement} {level:?}: {text}: {}", r.out);
        }
        let r = ran_by(&of_record(&format!("{filling} {statement}")), &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "on"), "{statement}");
    }
    let r = ran_by(&of_record("SET P TO FP"), &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed), (None, "on", vec!["UFI040".to_string()]));
    let r = ran_by(&of_record("SET FP TO NULL SET P TO FP"), &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str(), r.noticed), (None, "on", Vec::<String>::new()));
}

/// HRCDRHCDIR8S: HOSTFD has no effect on EXTERNAL files nor on files of SAME RECORD AREA: their record areas are there
/// always, and access outside OPEN is as without HOSTFD.
#[test]
fn external_and_same_record_area_are_not_affected_hrcdrhcdir8s() {
    let external = format!(
        "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/ext.dat' ORGANIZATION SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F IS EXTERNAL.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\nPROCEDURE DIVISION.\n\
         MOVE 'XYZ' TO FR OPEN OUTPUT F DISPLAY '[' FB ']' CLOSE F STOP RUN.\nEND PROGRAM T.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/ext.dat' ORGANIZATION SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F IS EXTERNAL.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\nPROCEDURE DIVISION.\n GOBACK.\nEND PROGRAM S.\n"
    );
    let r = ran_as(&[external], "MF:VC-2.3-U2", &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[   ]"), "{:?}", r.ended);
    let shared = format!(
        "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\n\
         SELECT G ASSIGN TO '@/g.dat' ORGANIZATION SEQUENTIAL.\nI-O-CONTROL.\n SAME RECORD AREA FOR F G.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X(3).\nFD G.\n01 GR PIC X(3).\nWORKING-STORAGE SECTION.\n\
         01 S PIC XX.\nPROCEDURE DIVISION.\nMOVE 'abc' TO FR OPEN OUTPUT F DISPLAY '[' GR ']' CLOSE F STOP RUN.\n"
    );
    let r = ran_as(&[shared], "MF:VC-2.3-U2", &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[abc]"), "{:?}", r.ended);
}

/// HRCDRHCDIR8S: READ, WRITE and the other statements for a file which is not open keep their status 47, 48 or 49:
/// they are not UFI039.
#[test]
fn statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s() {
    let source = file_program(HOSTFD, "", "WRITE FR DISPLAY '[' S ']' READ F DISPLAY '[' S ']'");
    let r = ran_by(&source, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[48] [47]"), "{:?}", r.ended);
    // The implicit MOVE of WRITE FROM and the implicit FILL of FDCLEAR are not uses of the record area of the file.
    let from = file_program(HOSTFD, "01 W PIC X(3) VALUE 'abc'.", "OPEN OUTPUT F CLOSE F WRITE FR FROM W DISPLAY '[' S ']'");
    let r = ran_by(&from, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[48]"), "{:?}", r.ended);
    let clear = file_program("$SET HOSTFD FDCLEAR", "", "OPEN OUTPUT F MOVE 'abc' TO FR WRITE FR CLOSE F WRITE FR DISPLAY '[' S ']'");
    let r = ran_by(&clear, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[48]"), "{:?}", r.ended);
}

/// HRCDRHCDIR8S: INITIALIZE fills the items of the record area which it names, but not FILLER: those stay bytes which
/// nothing has filled since OPEN, which is UFI040.
#[test]
fn initialize_leaves_filler_undefined_hrcdrhcdir8s() {
    let program = |procedure: &str| {
        format!(
            "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
             01 FR.\n 05 FA PIC X(3).\n 05 FILLER PIC X(3).\n 05 FC PIC X(2).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
             PROCEDURE DIVISION.\n{procedure}\n STOP RUN.\n"
        )
    };
    let unfilled = program("OPEN OUTPUT F INITIALIZE FR DISPLAY '[' FR ']' CLOSE F");
    let r = ran_by(&unfilled, &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi040("FR")) && r.out.is_empty(), "{text}: {}", r.out);
    let filled = program("MOVE 'abcdefgh' TO FR OPEN OUTPUT F INITIALIZE FR DISPLAY '[' FR ']' CLOSE F");
    let r = ran_by(&filled, &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "[   def  ]"), "{:?}", r.ended);
}

/// HRCDRHCDIR8S: what reaches the record area of a file with HOSTFD in ways which are not followed is refused before
/// anything runs, unless the three points are `unguaranteed`: ADDRESS OF an item in it, UNSTRING into one, CALL of one BY
/// REFERENCE, statements for the screen, EXEC CICS, EXEC DLI, INVOKE and XML or JSON with one, a GLOBAL file used by a
/// program contained in its own, items of SELECT and DECLARE CURSOR in it.
#[test]
fn hostfd_refuses_what_is_not_followed_hrcdrhcdir8s() {
    let levels: [&[&str]; 4] = [&[], &["UFI039=unguaranteed"], &["UFI040=unguaranteed"], &["UFI039=unguaranteed", "UFI040=unguaranteed"]];
    // ADDRESS OF an item in the record area.
    let address = file_program(HOSTFD, "01 P POINTER.", "OPEN OUTPUT F SET P TO ADDRESS OF FA DISPLAY 'ok' CLOSE F");
    for level in levels {
        let text = refused_lowering(&address, level);
        assert!(
            text.contains("not supported: ADDRESS OF FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    let r = ran_by(&address, &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "ok"), "{:?}", r.ended);

    // UNSTRING into an item in it.
    let unstring = file_program(HOSTFD, "01 W PIC X(3) VALUE 'abc'.", "OPEN OUTPUT F UNSTRING W DELIMITED BY ',' INTO FA CLOSE F");
    for level in levels {
        let text = refused_lowering(&unstring, level);
        assert!(text.contains("not supported: UNSTRING into FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"), "{level:?}: {text}");
    }
    let r = ran_by(&unstring, &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, ""), "{:?}", r.ended);

    // CALL which passes an item in it BY REFERENCE.
    let callee = "IDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(3).\nPROCEDURE DIVISION USING A.\n GOBACK.\nEND PROGRAM U.\n";
    let call = file_program(HOSTFD, "", "OPEN OUTPUT F CALL 'U' USING FA DISPLAY 'ok' CLOSE F").replace("    STOP RUN.\n", "    STOP RUN.\nEND PROGRAM T.\n") + callee;
    for level in levels {
        let text = refused_lowering(&call, level);
        assert!(
            text.contains("not supported: FA is passed BY REFERENCE, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    let r = ran_by(&call, &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "ok"), "{:?}", r.ended);

    // A statement for the screen with an item in it.
    let screen = file_program(HOSTFD, "", "OPEN OUTPUT F DISPLAY FA AT 0101 CLOSE F");
    for level in levels {
        let text = refused_lowering(&screen, level);
        assert!(
            text.contains("not supported: a statement for the screen with FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    accepted_at_lowering(&ran_by(&screen, &ALL), &screen);
    // EXEC CICS with an item in it.
    let cics = file_program(HOSTFD, "", "OPEN OUTPUT F EXEC CICS RETURN COMMAREA(FA) END-EXEC CLOSE F");
    for level in levels {
        let text = refused_lowering(&cics, level);
        assert!(
            text.contains("not supported: an EXEC CICS command with FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    accepted_at_lowering(&ran_by(&cics, &ALL), &cics);
    // EXEC DLI with an item in it.
    let dli = file_program(HOSTFD, "01 AREA PIC X(10).", "OPEN OUTPUT F EXEC DLI GU USING PCB(2) SEGMENT(CUST) INTO(FA) END-EXEC CLOSE F");
    for level in levels {
        let text = refused_lowering(&dli, level);
        assert!(
            text.contains("not supported: an EXEC DLI command with FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    accepted_at_lowering(&ran_by(&dli, &ALL), &dli);
    // INVOKE with an item in it.
    let invoke = file_program(HOSTFD, "01 O OBJECT REFERENCE.", "OPEN OUTPUT F INVOKE O \"m\" USING FA CLOSE F");
    for level in levels {
        let text = refused_lowering(&invoke, level);
        assert!(text.contains("not supported: INVOKE with FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"), "{level:?}: {text}");
    }
    accepted_at_lowering(&ran_by(&invoke, &ALL), &invoke);

    // A condition with ADDRESS OF an item in the record area.
    let condition = file_program(HOSTFD, "01 P POINTER.", "IF ADDRESS OF FA = P DISPLAY 'same' END-IF");
    for level in levels {
        let text = refused_lowering(&condition, level);
        assert!(
            text.contains("not supported: ADDRESS OF FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    accepted_at_lowering(&ran_by(&condition, &ALL), &condition);

    // UNSTRING into an item in it, and into its DELIMITER IN or COUNT IN item.
    let unstring_in = format!(
        "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\n 05 FD-COUNT PIC 9.\n 05 FD-DELIM PIC X.\nWORKING-STORAGE SECTION.\n\
         01 S PIC XX.\n01 W PIC X(6) VALUE 'a,b'. \nPROCEDURE DIVISION.\n\
         OPEN OUTPUT F UNSTRING W DELIMITED BY ',' INTO FA DELIMITER IN FD-DELIM COUNT IN FD-COUNT CLOSE F STOP RUN.\n"
    );
    for level in levels {
        let text = refused_lowering(&unstring_in, level);
        assert!(text.contains("not supported: UNSTRING into FA, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"), "{level:?}: {text}");
    }
    let unstring_delim_in = format!(
        "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\n 05 FD-DELIM PIC X.\n 05 FD-COUNT PIC 9.\nWORKING-STORAGE SECTION.\n\
         01 S PIC XX.\n01 W PIC X(6) VALUE 'a,b'. \n01 T PIC X(3).\n 01 D PIC 9.\nPROCEDURE DIVISION.\n\
         OPEN OUTPUT F UNSTRING W DELIMITED BY ',' INTO T DELIMITER IN FD-DELIM COUNT IN D CLOSE F STOP RUN.\n"
    );
    for level in levels {
        let text = refused_lowering(&unstring_delim_in, level);
        assert!(text.contains("not supported: UNSTRING into FD-DELIM, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"), "{level:?}: {text}");
    }
    let unstring_count_in = format!(
        "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\n 05 FD-COUNT PIC 9.\nWORKING-STORAGE SECTION.\n\
         01 S PIC XX.\n01 W PIC X(6) VALUE 'a,b'. \n01 T PIC X(3).\n01 D PIC X.\nPROCEDURE DIVISION.\n\
         OPEN OUTPUT F UNSTRING W DELIMITED BY ',' INTO T DELIMITER IN D COUNT IN FD-COUNT CLOSE F STOP RUN.\n"
    );
    for level in levels {
        let text = refused_lowering(&unstring_count_in, level);
        assert!(text.contains("not supported: UNSTRING into FD-COUNT, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"), "{level:?}: {text}");
    }

    // GOBACK GIVING of an item in the record area: UFI039 when closed, UFI040 when nothing has filled it.
    // The item has the 4 bytes of the system area with NOP64, on each platform (HRCDRHCDIR92).
    let four = format!("{HOSTFD} NOP64");
    let giving = format!(
        "{four}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC S9(9) COMP-5.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n\
         GOBACK GIVING FB.\nEND PROGRAM T.\n"
    );
    let r = ran_by(&giving, &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi039("FB")), "{text}");
    let open_giving = format!(
        "{four}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR.\n 05 FA PIC X(3).\n 05 FB PIC S9(9) COMP-5.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n\
         OPEN OUTPUT F GOBACK GIVING FB.\nEND PROGRAM T.\n"
    );
    let r = ran_by(&open_giving, &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(&ufi040("FB")), "{text}");
    // EXIT PROGRAM GIVING does the same in a program which was called. In the one which runs first it goes on with
    // the next statement (HRLHLHPDF907, format 4) and reads nothing, so no point is asked there.
    for item in ["FB", "FB OF FR"] {
        for (source, before) in [(&giving, ""), (&open_giving, "OPEN OUTPUT F ")] {
            let exits = source.replace("GOBACK GIVING FB.", &format!("EXIT PROGRAM GIVING {item} DISPLAY 'ON' STOP RUN."));
            let r = ran_by(&exits, &[]);
            assert_eq!((r.ended.as_deref(), r.out.trim()), (None, "ON"), "{before}{item}: {:?}", r.ended);
            let called = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nCALL 'U' DISPLAY 'BACK' STOP RUN.\nEND PROGRAM T.\n{}",
                exits.replacen(&format!("{four}\n"), "", 1).replace("PROGRAM-ID. T.", "PROGRAM-ID. U.").replace("END PROGRAM T.", "END PROGRAM U.")
            );
            let r = ran_by(&format!("{four}\n{called}"), &[]);
            let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
            let expected = if before.is_empty() { ufi039("FB") } else { ufi040("FB") };
            assert!(text.starts_with(&expected), "{before}{item}: {text}");
            assert_eq!(r.out.trim(), "", "{before}{item}");
        }
    }
    // A part of the item is in the record area as well.
    for (source, code) in [(&giving, ufi039("FB")), (&open_giving, ufi040("FB"))] {
        let called = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nCALL 'U' DISPLAY 'BACK' STOP RUN.\nEND PROGRAM T.\n{}",
            source.replacen(&format!("{four}\n"), "", 1).replace("FB PIC S9(9) COMP-5", "FB PIC X(4)").replace("GOBACK GIVING FB.", "EXIT PROGRAM GIVING FB(1:4).").replace("PROGRAM-ID. T.", "PROGRAM-ID. U.").replace("END PROGRAM T.", "END PROGRAM U.")
        );
        let r = ran_by(&format!("{four}\n{called}"), &[]);
        let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
        assert!(text.starts_with(&code), "{text}");
        // STOP RUN always reads its item, before the implicit CLOSE (HRLHLHPDFC06).
        let stops = source.replace("GOBACK GIVING", "STOP RUN GIVING");
        let r = ran_by(&stops, &[]);
        let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
        assert!(text.starts_with(&code), "{text}");
    }
    // XML GENERATE with an item in it.
    let markup = file_program(HOSTFD, "01 D PIC X(20).", "OPEN OUTPUT F XML GENERATE D FROM FR CLOSE F");
    for level in levels {
        let text = refused_lowering(&markup, level);
        assert!(
            text.contains("not supported: an XML or JSON statement with FR, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    let markup_ran = file_program(HOSTFD, "01 D PIC X(20).", "MOVE 'abc' TO FR OPEN OUTPUT F XML GENERATE D FROM FR CLOSE F");
    let r = ran_by(&markup_ran, &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, ""), "{:?}", r.ended);

    // A GLOBAL file of the program around this one, used in a program inside it: by a field, a condition-name
    // of one, the record or the file.
    for (statement, out) in [("MOVE 'abc' TO FA", ""), ("MOVE 'x' TO FB IF XB DISPLAY 'x' END-IF", "x"), ("IF XB DISPLAY 'x' END-IF", ""), ("MOVE 'abc' TO FR", ""), ("WRITE FR FROM 'abc'", "")] {
        let global = format!(
            "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F GLOBAL.\n\
             01 FR.\n 05 FA PIC X(3).\n 05 FB PIC X(3).\n  88 XB VALUE 'x'.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F CALL 'U' CLOSE F STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nPROCEDURE DIVISION.\n{statement} GOBACK.\nEND PROGRAM U.\nEND PROGRAM T.\n"
        );
        for level in levels {
            let text = refused_lowering(&global, level);
            assert!(
                text.contains("not supported: the GLOBAL file F of T, whose record area is there only while it is open (HOSTFD, HRCDRHCDIR8S), used in the program U inside it"),
                "{statement} {level:?}: {text}"
            );
        }
        let r = ran_by(&global, &ALL);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, out), "{statement}: {:?}", r.ended);
    }

    // A field of the second record of the file, one which REDEFINES another, and a program two levels inside.
    let nested = |statement: &str| {
        format!(
            "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F GLOBAL.\n\
             01 FR.\n 05 FA PIC X(3).\n 05 FN REDEFINES FA PIC 9(3).\n01 FR2.\n 05 FC PIC X(2).\n 05 FD-N PIC 9.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F CALL 'U' CLOSE F STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nPROCEDURE DIVISION.\nCALL 'V' GOBACK.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. V.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9(3).\n\
             PROCEDURE DIVISION.\n{statement} GOBACK.\nEND PROGRAM V.\nEND PROGRAM U.\nEND PROGRAM T.\n"
        )
    };
    for (statement, out) in [("MOVE 'ab' TO FC DISPLAY FC", "ab"), ("MOVE 12 TO FN DISPLAY FN", "012"), ("MOVE 'abc' TO FR2 DISPLAY FA", "abc")] {
        for level in levels {
            let text = refused_lowering(&nested(statement), level);
            assert!(
                text.contains("not supported: the GLOBAL file F of T, whose record area is there only while it is open (HOSTFD, HRCDRHCDIR8S), used in the program V inside it"),
                "{statement} {level:?}: {text}"
            );
        }
        let r = ran_by(&nested(statement), &ALL);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, out), "{statement}: {:?}", r.ended);
    }
    // The length of an item is known without the record area, but not that of a part whose length is in it.
    for statement in ["MOVE LENGTH OF FA TO N DISPLAY N", "MOVE LENGTH OF FR TO N DISPLAY N", "MOVE FUNCTION LENGTH(FA) TO N DISPLAY N"] {
        let r = ran_by(&nested(statement), &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "003"), "{statement}: {:?}", r.ended);
    }
    let text = refused_lowering(&nested("MOVE FUNCTION LENGTH(FA(1:FD-N)) TO N"), &[]);
    assert!(text.contains("the GLOBAL file F of T"), "{text}");
    // Nor that of a group whose number of occurrences is in it.
    let varying = nested("MOVE LENGTH OF FR2 TO N").replace(" 05 FC PIC X(2).\n 05 FD-N PIC 9.\n", " 05 FD-N PIC 9.\n 05 FT PIC X OCCURS 1 TO 3 DEPENDING ON FD-N.\n");
    let text = refused_lowering(&varying, &[]);
    assert!(text.contains("the GLOBAL file F of T"), "{text}");

    // An item of SELECT in the record area: FILE STATUS there.
    let status = format!(
        "{HOSTFD}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR.\n 05 S PIC XX.\n 05 FILLER PIC X(4).\nPROCEDURE DIVISION.\nOPEN OUTPUT F CLOSE F STOP RUN.\n"
    );
    for level in levels {
        let text = refused_lowering(&status, level);
        assert!(text.contains("not supported: the FILE STATUS item S, which is in the record area of F, there only while F is open (HOSTFD, HRCDRHCDIR8S)"), "{level:?}: {text}");
    }
    let r = ran_by(&status, &ALL);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, ""), "{:?}", r.ended);

    // A host variable of DECLARE CURSOR in it.
    let cursor = file_program(HOSTFD, "", "EXEC SQL DECLARE C1 CURSOR FOR SELECT COL FROM TBL WHERE COL = :FA END-EXEC. OPEN OUTPUT F CLOSE F");
    for level in levels {
        let text = refused_lowering(&cursor, level);
        assert!(
            text.contains("not supported: the host variable FA of the cursor C1, whose record area is there only while the file F is open (HOSTFD, HRCDRHCDIR8S)"),
            "{level:?}: {text}"
        );
    }
    // Both points unguaranteed: the lowering takes it.
    let r = ran_by(&cursor, &ALL);
    assert!(r.ended.as_deref().is_none_or(|t| !t.contains("HOSTFD") && !t.contains("UFI039") && !t.contains("UFI040")), "{:?}", r.ended);

    // The levels alone do not matter when the record area is not reached by what is refused.
    let safe = file_program(HOSTFD, "01 P POINTER.", "SET P TO ADDRESS OF S DISPLAY 'ok'");
    let r = ran_by(&safe, &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "ok"), "{:?}", r.ended);
}
