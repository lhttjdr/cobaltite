//! [MF] The storage around an item which a program gives away can be reached by what gets it (HRLHLHEXAM04), so the remarks on the
//! other items there tell what they do not know: the rows LKP-114 to 199 of design/cases/mf-linkage-parts.tsv for check and lint.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::calls::{link, summarize};
use cobaltite_semantics::*;

/// The remarks DAT001 to DAT003 on the items `names` of the programs of the first file, when the files are analysed together.
fn told_with(options: &dyn Fn() -> Options, names: &[&str], files: &[&str]) -> Vec<String> {
    let of_values = |id: &str| [remarks::NEVER_USED, remarks::USED_BEFORE_SET, remarks::NEVER_SET].contains(&id);
    let models: Vec<Model> = files
        .iter()
        .map(|source| {
            let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
            let results = CobolParser::new(config).unwrap().parse_string(source);
            assert!(results.valid, "{:?}\n{source}", results.errors);
            analyze(&results.tree.unwrap(), options())
        })
        .collect();
    let units: Vec<Vec<_>> = models.iter().map(|m| summarize(m).iter().map(|u| u.at(&|_| ())).collect()).collect();
    let at_once = models[0].programs.iter().flat_map(|p| &p.issues).filter(|i| of_values(i.id)).map(|i| i.text.clone());
    let linked = link(&units).swap_remove(0).into_iter().filter(|f| of_values(f.id)).map(|f| f.text);
    at_once.chain(linked).filter(|t| names.iter().any(|n| t.starts_with(&format!("{n} ")))).collect()
}

fn told(names: &[&str], files: &[&str]) -> Vec<String> {
    told_with(&|| Options::of(Dialect::MicroFocus), names, files)
}

fn program(name: &str, data: &str, using: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{using}.\n{procedure}\nEND PROGRAM {name}.\n")
}

const TYPES: &str = "WORKING-STORAGE SECTION.\n01 TQ TYPEDEF.\n 05 Q PIC X.\n01 TD TYPEDEF.\n 05 Q1 TQ.\n 05 Q2 TQ.\n";
const N: &str = "01 N PIC X(4) COMP-5 VALUE 2.\n";

/// The caller: the items A, B and D of one record.
fn caller(procedure: &str) -> String {
    program("MAIN", &format!("{TYPES}01 R.\n 05 A TQ.\n 05 B PIC X VALUE 'b'.\n 05 D PIC X.\n{N}01 P POINTER.\nLINKAGE SECTION.\n01 L PIC X."), "", procedure)
}

/// The same with the items of the routines.
fn with_q(procedure: &str) -> String {
    let words: String = ["HC", "HO", "BL", "DL", "CC", "RC", "P"].map(|n| format!("01 {n} PIC S9(9) COMP-5 VALUE 2.\n")).concat();
    let areas = "01 S PIC X(9) VALUE 's'.\n01 G PIC X(100) VALUE 'g'.\n01 MD PIC X(364) VALUE 'm'.\n01 GMO PIC X(112) VALUE 'o'.\n01 F PIC X(4) VALUE 'GU'.\n";
    let long = "01 LONG-Q.\n 05 QL PIC X(100) VALUE 'q'.\n 05 QM PIC X(264).\n";
    program("MAIN", &format!("WORKING-STORAGE SECTION.\n01 Q.\n 05 QA PIC X VALUE 'q'.\n 05 QD PIC X.\n{long}{N}{words}{areas}LINKAGE SECTION.\n01 PCB PIC X(40)."), " USING PCB", procedure)
}

/// A program T, or of another name, whose parameters are K and N.
fn called(name: &str, procedure: &str) -> String {
    program(name, "LINKAGE SECTION.\n01 K PIC X.\n01 N PIC X(4) COMP-5.", " USING K N", &format!("{procedure} GOBACK."))
}

/// One which goes beyond its parameter.
fn t() -> String {
    called("T", "DISPLAY K(1:N).")
}

const UNUSED: &str = "D is given a value, but it is never used";

fn unless(remark: &str, words: &str) -> [String; 1] {
    [format!("{remark}, unless it is reached through {words}")]
}

/// Arguments of PERFORM (GUID-B798A606), LKP-114 to 118 and 127, 128: only the statement which gives the storage away is told, as nothing
/// is followed.
#[test]
fn arguments_of_sections_hrlhlhexam04_guid_b798a606() {
    let of = |procedure: &str| told(&["D", "Q1", "Q2"], &[&caller(&format!("M1 SECTION. MOVE 'x' TO D {procedure}")), &t()]);
    let by_p = unless(UNUSED, "A, which P1 gets");
    // LKP-114.
    assert_eq!(of("PERFORM P1(REFERENCE A) STOP RUN. P1 SECTION (REFERENCE H AS TQ). CALL 'T' USING H N."), by_p);
    // LKP-116.
    let again = "P2 SECTION (REFERENCE G AS TQ). CALL 'T' USING G N.";
    assert_eq!(of(&format!("PERFORM P1(REFERENCE A) STOP RUN. P1 SECTION (REFERENCE H AS TQ). PERFORM P2(REFERENCE H). {again}")), by_p);
    assert_eq!(of("PERFORM P1(REFERENCE A) STOP RUN. P1 SECTION (REFERENCE H AS TQ). CALL 'T' USING H N. IF N = 3 PERFORM P1(REFERENCE H)."), by_p);
    // LKP-117: copies.
    for procedure in [
        "PERFORM P1(CONTENT A) STOP RUN. P1 SECTION (REFERENCE H AS TQ). CALL 'T' USING H N.",
        "PERFORM P1(A) STOP RUN. P1 SECTION (H AS TQ). CALL 'T' USING H N.",
        "CALL 'T' USING BY CONTENT A BY REFERENCE N STOP RUN.",
    ] {
        assert_eq!(of(procedure), [UNUSED], "{procedure}");
    }
    // LKP-127: the section gives the address of its parameter to an item of LINKAGE.
    let by_address = "PERFORM P1(REFERENCE A) STOP RUN. P1 SECTION (REFERENCE H AS TQ). SET P TO ADDRESS OF H SET ADDRESS OF L TO P DISPLAY L(1:N).";
    assert_eq!(told(&["D"], &[&caller(&format!("M1 SECTION. MOVE 'x' TO D {by_address}"))]), by_p);
    // LKP-118 and 128: A is a group, whose items the PERFORM uses.
    let group = |procedure: &str| {
        let data = format!("{TYPES}01 R.\n 05 A TD.\n 05 D PIC X.\n{N}");
        told(&["D", "Q", "Q1", "Q2"], &[&program("MAIN", &data, "", &format!("M1 SECTION. MOVE 'x' TO D MOVE 'y' TO Q OF Q2 OF A {procedure}")), &t()])
    };
    assert_eq!(group("PERFORM P1(REFERENCE A) STOP RUN. P1 SECTION (REFERENCE H AS TD). CALL 'T' USING Q1 OF H N."), by_p);
    let two = "PERFORM P2(REFERENCE Q2 OF H) PERFORM P2(REFERENCE Q1 OF H).";
    assert_eq!(group(&format!("PERFORM P1(REFERENCE A) STOP RUN. P1 SECTION (REFERENCE H AS TD). {two} {again}")), by_p);
}

/// LKP-115: the program which gets the argument gives it to a section, and that to a program with a part.
#[test]
fn argument_passed_on_by_a_section_hrlhlhexam04_guid_b798a606() {
    let data = format!("{TYPES}LINKAGE SECTION.\n01 K TQ.\n01 N PIC X(4) COMP-5.");
    let s = program("S", &data, " USING K N", "S1 SECTION. PERFORM P1(REFERENCE K) GOBACK. P1 SECTION (REFERENCE H AS TQ). CALL 'T' USING H N.");
    assert_eq!(told(&["D"], &[&caller("MOVE 'x' TO D CALL 'S' USING A N STOP RUN."), &s, &t()]), unless(UNUSED, "A, which S gets"));
}

/// LKP-119 and 134 (HRLHLHPDF90D): which method an INVOKE gets is not looked up, also where a class of the files has one of that name.
#[test]
fn methods_hrlhlhexam04_hrlhlhpdf90d() {
    let main = |statement: &str| {
        let data = "WORKING-STORAGE SECTION.\n01 R.\n 05 B PIC X VALUE 'b'.\n 05 D PIC X.\n01 M PIC X(8) VALUE 'go'.\n01 OB OBJECT REFERENCE.\n01 N PIC X(4) COMP-5 VALUE 2.";
        let environment = "ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n Thing IS CLASS \"thing\".\nDATA DIVISION.";
        program("MAIN", data, "", &format!("MOVE 'x' TO D {statement} STOP RUN.")).replace("DATA DIVISION.", environment)
    };
    let class = |part: &str| {
        format!(
            "CLASS-ID. Thing.\nOBJECT SECTION.\nCLASS-CONTROL.\n Thing IS CLASS \"thing\".\nCLASS-OBJECT.\nMETHOD-ID. \"go\".\nDATA DIVISION.\nLINKAGE SECTION.\n\
             01 L PIC X.\n01 N PIC X(4) COMP-5.\nPROCEDURE DIVISION USING L N.\nDISPLAY L{part}\nEXIT METHOD.\nEND METHOD \"go\".\nEND CLASS-OBJECT.\nEND CLASS Thing.\n"
        )
    };
    let by_go = unless(UNUSED, "B, which the method \"go\" gets");
    for statement in ["INVOKE Thing \"go\" USING B N", "INVOKE Thing::\"go\"(B N)", "INVOKE OB \"go\" USING B", "INVOKE OB \"go\" RETURNING B"] {
        assert_eq!(told(&["D"], &[&main(statement), &class("(1:N)")]), by_go, "{statement}");
        assert_eq!(told(&["D"], &[&main(statement), &class("")]), by_go, "{statement}");
    }
    // The name of the method is in an item, or no literal (LKP-133).
    for statement in ["INVOKE OB M USING B", "INVOKE OB::go(B)"] {
        assert_eq!(told(&["D"], &[&main(statement)]), unless(UNUSED, "B, which the invoked method gets"), "{statement}");
    }
}

/// LKP-120, 125 and 126 (HRLHLHPDFC03): ADDRESS OF an item, also for a parameter.
#[test]
fn addresses_hrlhlhexam04_hrlhlhpdfc03() {
    let by_address = unless(UNUSED, "the address of B");
    let of = |procedure: &str, files: &[&str]| told(&["D"], &[&[caller(&format!("MOVE 'x' TO D {procedure} STOP RUN.")).as_str()][..], files].concat());
    assert_eq!(of("SET P TO ADDRESS OF B SET ADDRESS OF L TO P DISPLAY L(1:N)", &[]), by_address);
    assert_eq!(of("SET ADDRESS OF L TO ADDRESS OF B CALL 'T' USING L N", &[&t()]), by_address);
    // D is in what is named here.
    assert_eq!(of("SET P TO ADDRESS OF R SET ADDRESS OF L TO P DISPLAY L(1:N)", &[]), [""; 0]);
    let data = format!("WORKING-STORAGE SECTION.\n01 R.\n 05 QA PIC X VALUE 'q'.\n 05 QD PIC X.\nLINKAGE SECTION.\n01 K PIC X.\n01 N PIC X(4) COMP-5.");
    let of_parameter = program("MAIN", &data, " USING K N", "MOVE 'v' TO QD SET ADDRESS OF K TO ADDRESS OF QA DISPLAY K(1:N) GOBACK.");
    assert_eq!(told(&["QD"], &[&of_parameter]), unless("QD is given a value, but it is never used", "the address of QA"));
}

/// LKP-121, 123, 124, 135 and 136: the three remarks, an item before the one which is given away, a program which is not among the files,
/// what else gives storage away, and another dialect.
#[test]
fn remarks_with_what_is_not_known_hrlhlhexam04() {
    let of = |procedure: &str, files: &[&str]| told(&["A", "D"], &[&[caller(procedure).as_str()][..], files].concat());
    let by_t = "B, which T gets";
    assert_eq!(of("MOVE 'x' TO D CALL 'T' USING B N STOP RUN.", &[]), unless(UNUSED, by_t));
    let sets = called("T", "MOVE 'zz' TO K(1:N).");
    assert_eq!(of("CALL 'T' USING B N DISPLAY D STOP RUN.", &[&sets]), unless("D is used, but never given a value", by_t));
    assert_eq!(of("CALL 'T' USING B N DISPLAY D MOVE 'x' TO D STOP RUN.", &[&sets]), unless("D is used before it is given a value", by_t));
    assert_eq!(of("MOVE 'x' TO A CALL 'T' USING B N STOP RUN.", &[&t()]), unless("A is given a value, but it is never used", by_t));
    for statement in ["CALL 'T' RETURNING B", "EXEC CICS LINK PROGRAM('T') COMMAREA(B) END-EXEC", "EXEC CICS XCTL PROGRAM('T') COMMAREA(B) END-EXEC"] {
        assert_eq!(of(&format!("MOVE 'x' TO D {statement} STOP RUN."), &[]), unless(UNUSED, by_t), "{statement}");
    }
    let main = program("MAIN", "WORKING-STORAGE SECTION.\n01 R.\n 05 B PIC X VALUE 'b'.\n 05 D PIC X.", "", "MOVE 'x' TO D CALL 'T' USING B STOP RUN.");
    assert_eq!(told_with(&|| Options::of(Dialect::Ibm), &["D"], &[&main]), [UNUSED]);
}

/// LKP-129: the use of an item in a REDEFINES counts for all which redefine it, so nothing is said of Z.
#[test]
fn item_of_a_redefinition_hrlhlhexam04() {
    let data = format!("WORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X VALUE 'a'.\n 05 B PIC X.\n01 R2 REDEFINES R.\n 05 Y PIC X.\n 05 Z PIC X.\n{N}");
    assert_eq!(told(&["Z"], &[&program("MAIN", &data, "", "MOVE 'x' TO Z CALL 'T' USING A N STOP RUN."), &t()]), [""; 0]);
}

/// LKP-130: a contained program gives away a GLOBAL item.
#[test]
fn global_item_given_by_a_contained_program_hrlhlhexam04() {
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INN.\nPROCEDURE DIVISION.\nCALL 'T' USING A N GOBACK.\nEND PROGRAM INN.\n";
    let data = "WORKING-STORAGE SECTION.\n01 R GLOBAL.\n 05 A PIC X VALUE 'a'.\n 05 D PIC X.\n01 N PIC X(4) COMP-5 VALUE 2 GLOBAL.";
    let main = program("MAIN", data, "", "MOVE 'x' TO D CALL 'INN' STOP RUN.").replace("END PROGRAM MAIN", &format!("{inner}END PROGRAM MAIN"));
    assert_eq!(told(&["D"], &[&main, &t()]), unless(UNUSED, "A, which T gets"));
}

/// LKP-132, 148, 156 and 159: no source can leave an item, by a part in the item, with SSRANGE"2" (HRCDRHCDIR6Q), with two programs of the
/// name, and with a copy for a transaction.
#[test]
fn nothing_leaves_an_item_hrlhlhclanu045f005_hrcdrhcdir6q() {
    let main = caller("MOVE 'x' TO D CALL 'T' USING B N STOP RUN.");
    let within = called("T", "DISPLAY K(1:1).");
    assert_eq!(told(&["D"], &[&main, &within]), [UNUSED]);
    assert_eq!(told(&["D"], &[&main, &format!("$SET SSRANGE\"2\"\n{}", t())]), [UNUSED]);
    assert_eq!(told(&["D"], &[&main, &within, &within]), [UNUSED]);
    for statement in ["START TRANSID('T1') FROM(B)", "RETURN TRANSID('T1') COMMAREA(B)"] {
        assert_eq!(told(&["D"], &[&caller(&format!("MOVE 'x' TO D EXEC CICS {statement} END-EXEC."))]), [UNUSED], "{statement}");
    }
    let own = called("CBL_TOUPPER", "DISPLAY K.");
    assert_eq!(told(&["QD"], &[&with_q("MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA N DISPLAY QA GOBACK."), &own]), ["QD is given a value, but it is never used"]);
}

/// LKP-133: the words for more than one way, in the order of the source.
#[test]
fn more_than_one_way() {
    let of = |procedure: &str| told(&["D"], &[&caller(&format!("MOVE 'x' TO D {procedure} STOP RUN."))]);
    assert_eq!(of("CALL 'T' USING A CALL 'U' USING A CALL 'T' USING A"), unless(UNUSED, "A, which T or U gets"));
    assert_eq!(of("CALL 'T' USING A CALL 'U' USING A CALL 'V' USING A"), unless(UNUSED, "A, which T, U or others gets"));
    assert_eq!(of("CALL 'T' USING A CALL 'U' USING B"), unless(UNUSED, "A, which T gets, or B, which U gets"));
    assert_eq!(of("CALL 'U' USING B A"), unless(UNUSED, "B, which U gets, or A, which U gets"));
    assert_eq!(of("CALL 'T' USING A CALL 'U' USING B SET P TO ADDRESS OF A"), unless(UNUSED, "A, which T gets, or B, which U gets, or in another way"));
    assert_eq!(of("CALL P USING A"), unless(UNUSED, "A, which the called program gets"));
}

/// LKP-137, 138, 140, 141, 143, 144 and 147: what a routine of the library does behind its argument is not known, so it is told. The
/// pages of the others: HRCLRHCALL3F, HRCLRHCALL52, HRCLRHCALL5H, HRCLRHCALL1T, HRCLRHCALL2Q and BKPPPPLIBRS092.
#[test]
fn routines_of_the_library_hrclrhcall53_hrclrhcall3i_hrclrhcall1e() {
    let of = |procedure: &str| told(&["QD"], &[&with_q(&format!("{procedure} GOBACK."))]);
    let (unused, unset) = ("QD is given a value, but it is never used", "QD is used, but never given a value");
    for length in ["N", "2"] {
        assert_eq!(of(&format!("MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA BY VALUE {length} DISPLAY QA")), unless(unused, "QA, which CBL_TOUPPER gets"), "{length}");
    }
    for name in ["CBL_OR", "CBL_AND", "CBL_XOR", "CBL_EQ", "CBL_IMP"] {
        assert_eq!(of(&format!("CALL '{name}' USING S QA BY VALUE N DISPLAY QD")), unless(unset, &format!("QA, which {name} gets")), "{name}");
    }
    for name in ["CBL_NOT", "CBL_TOLOWER"] {
        assert_eq!(of(&format!("CALL '{name}' USING QA BY VALUE N DISPLAY QD")), unless(unset, &format!("QA, which {name} gets")), "{name}");
    }
    assert_eq!(of("MOVE 'v' TO QD CALL 'CBL_GET_OS_INFO' USING QA"), unless(unused, "QA, which CBL_GET_OS_INFO gets"));
    // The CALL of another source is enough.
    let s = program("S", &format!("WORKING-STORAGE SECTION.\n{N}LINKAGE SECTION.\n01 L PIC X."), " USING L", "CALL 'CBL_TOUPPER' USING L BY VALUE N GOBACK.");
    assert_eq!(told(&["D"], &[&caller("MOVE 'x' TO D CALL 'S' USING A STOP RUN."), &s]), unless(UNUSED, "A, which S gets"));
}

/// LKP-145: SQLADR gives out the address of its argument (Pro*COBOL Programmer's Guide 10.2, 11-4).
#[test]
fn sqladr_of_pro_cobol_10_2_page_11_4() {
    let main = with_q("MOVE 'v' TO QD CALL 'SQLADR' USING QA P GOBACK.");
    let options = || Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) };
    assert_eq!(told_with(&options, &["QD"], &[&main]), unless("QD is given a value, but it is never used", "QA, which SQLADR gets"));
}

/// LKP-149 (HRLHLHPDF20A): the records of the files in one SAME RECORD AREA are a storage of their own.
#[test]
fn same_record_area_hrlhlhpdf20a() {
    let files = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F1 ASSIGN 'F1'.\nSELECT F2 ASSIGN 'F2'.\nI-O-CONTROL.\nSAME RECORD AREA FOR F1 F2.\nDATA DIVISION.";
    let data = format!("FILE SECTION.\nFD F1.\n01 R1.\n 05 A PIC X.\n 05 B PIC X.\nFD F2.\n01 R2.\n 05 Y PIC X.\n 05 Z PIC X.\nWORKING-STORAGE SECTION.\n01 R.\n 05 C PIC X.\n 05 D PIC X.\n{N}");
    let main = program("MAIN", &data, "", "MOVE 'x' TO D MOVE 'z' TO Z CALL 'T' USING A N STOP RUN.").replace("DATA DIVISION.", files);
    assert_eq!(told(&["D", "Z"], &[&main, &t()]), [UNUSED]);
}

/// LKP-150 to 155: the table of the routines does not have the MQI (IBM MQ 9.4, q101830_, q097390_), DL/I (SC18-9698-01,
/// pp. 45-48) and OpenTP1 (PCBL0114).
#[test]
fn calls_of_mq_dli_and_opentp1_q101830_q097390_sc18_9698_01_pcbl0114() {
    let unset = |name: &str| format!("{name} is used, but never given a value");
    let of = |names: &[&str], call: &str| told(names, &[&with_q(&format!("{call} GOBACK."))]);
    assert_eq!(of(&["QD"], "CALL 'MQGET' USING HC HO MD GMO BL QA DL CC RC DISPLAY QA QD"), unless(&unset("QD"), "QA, which MQGET gets"));
    // LKP-153: a length within the buffer is not looked at yet.
    for length in ["1", "LENGTH OF QA"] {
        let call = format!("CALL 'MQGET' USING HC HO MD GMO {length} QA DL CC RC DISPLAY QA QD");
        assert_eq!(of(&["QD"], &call), unless(&unset("QD"), "QA, which MQGET gets"), "{length}");
    }
    assert_eq!(of(&["QM"], "CALL 'MQGET' USING HC HO QL GMO BL S DL CC RC DISPLAY QL QM"), unless(&unset("QM"), "QL, which MQGET gets"));
    assert_eq!(of(&["QD"], "CALL 'CBLTDLI' USING F PCB QA DISPLAY QA QD"), unless(&unset("QD"), "QA, which CBLTDLI gets"));
    assert_eq!(of(&["QD"], "CALL 'CBLDCRPC' USING S G QA DISPLAY QA QD"), unless(&unset("QD"), "QA, which CBLDCRPC gets"));
    let s = program("S", "WORKING-STORAGE SECTION.\n01 F PIC X(4) VALUE 'GU'.\nLINKAGE SECTION.\n01 PCB PIC X(40).\n01 L PIC X.", " USING PCB L", "CALL 'CBLTDLI' USING F PCB L GOBACK.");
    assert_eq!(told(&["D"], &[&caller("CALL 'S' USING G-PCB A DISPLAY D STOP RUN.").replace("01 P POINTER.", "01 P POINTER.\n01 G-PCB PIC X(40)."), &s]), unless(&unset("D"), "A, which S gets"));
}

/// LKP-160, 161 and 163 (HRLHLHDPF602): a function of the user gets an item by reference, and a copy of an expression. Which function a
/// name gets is not looked up, so each can leave an item, also one which is not among the files.
#[test]
fn arguments_of_functions_hrlhlhdpf602_hrlhlhexam04() {
    let main = |value: &str| {
        let data = format!("WORKING-STORAGE SECTION.\n01 R.\n 02 A PIC 9 VALUE 1.\n 02 D PIC X.\n{N}01 Z PIC X(2).");
        let text = program("MAIN", &data, "", &format!("MOVE 'x' TO D MOVE {value} TO Z DISPLAY Z STOP RUN."));
        text.replace("DATA DIVISION.", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION F.\nDATA DIVISION.")
    };
    let linkage = "LINKAGE SECTION.\n01 P PIC X.\n01 N PIC X(4) COMP-5.\n01 Q PIC X(2).";
    let f = format!("IDENTIFICATION DIVISION.\nFUNCTION-ID. F.\nDATA DIVISION.\n{linkage}\nPROCEDURE DIVISION USING P N RETURNING Q.\nMOVE P(1:N) TO Q GOBACK.\nEND FUNCTION F.\n");
    let by_f = unless(UNUSED, "A, which F gets");
    for value in ["F(A N)", "FUNCTION F(A N)"] {
        assert_eq!(told(&["D"], &[&format!("{f}{}", main(value))]), by_f, "{value}");
        assert_eq!(told(&["D"], &[&main(value)]), by_f, "{value}");
    }
    assert_eq!(told(&["D"], &[&format!("{f}{}", main("F(A + 1 N)"))]), [UNUSED]);
    // A function without an argument is a reason too, but an intrinsic one is none.
    let given = |value: &str| told(&["D"], &[&main(value).replace("STOP RUN", "CALL 'T' USING A N STOP RUN"), &called("T", "DISPLAY K.")]);
    assert_eq!(given("F"), unless(UNUSED, "A, which T gets"));
    assert_eq!(given("FUNCTION F"), unless(UNUSED, "A, which T gets"));
    assert_eq!(given("FUNCTION MAX(A N)"), [UNUSED]);
}

/// LKP-164 (GUID-B798A606): a section which is used as a function gets copies, and is no reason for the other sources either.
#[test]
fn section_as_a_function_guid_b798a606() {
    let of = |more: &str, files: &[&str]| {
        let data = "WORKING-STORAGE SECTION.\n01 R.\n 02 A BINARY-LONG VALUE 1.\n 02 D PIC X.\n01 W PIC X(4).";
        let procedure = format!("M1 SECTION. MOVE 'x' TO D MOVE P(VALUE A) TO W DISPLAY W {more} STOP RUN. P SECTION (H AS BINARY-LONG) RETURNING V. MOVE H TO V.");
        let main = program("MAIN", data, "", &procedure);
        told(&["D"], &[&[main.as_str()][..], files].concat())
    };
    assert_eq!(of("", &[]), [UNUSED]);
    let within = program("T", "LINKAGE SECTION.\n01 K BINARY-LONG.", " USING K", "DISPLAY K GOBACK.");
    assert_eq!(of("CALL 'T' USING A", &[&within]), [UNUSED]);
}

/// LKP-165 (18.2.2 of opfwin, Server Express 2.0; HRLHLHPDF90D): INVOKE A AS C gives the method the data which it is sent to. INVOKE G AS
/// OBJECT does not give G away, whatever its usage.
#[test]
fn data_of_invoke_as_server_express_2_0_opfwin_18_2_2_hrlhlhpdf90d() {
    let data = "WORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X.\n 05 D PIC X.\n01 Q.\n 05 O OBJECT REFERENCE.\n 05 QD PIC X.\n01 S.\n 05 G PIC X(4).\n 05 GD PIC X.\n01 V PIC X VALUE 'v'.";
    let invokes = "INVOKE A AS C 'setValue' USING V INVOKE O AS OBJECT 'go' INVOKE G AS OBJECT 'go'";
    let text = program("MAIN", data, "", &format!("MOVE 'x' TO D MOVE 'y' TO QD MOVE 'z' TO GD {invokes} STOP RUN."));
    let text = text.replace("DATA DIVISION.", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. C IS CLASS 'c'.\nDATA DIVISION.");
    let of_d = unless(UNUSED, "A, which the method \"setValue\" gets")[0].clone();
    assert_eq!(told(&["D", "QD", "GD"], &[&text]), ["QD is given a value, but it is never used", "GD is given a value, but it is never used", of_d.as_str()]);
}

/// LKP-167 and 178 (HRLHLHPDF60E, HRLHLHCLANU045F004): an address which is only compared is not given away, while the CALL of a program which
/// is not among the files gives A away. In an argument in a condition the address is passed on.
#[test]
fn address_which_is_compared_hrlhlhpdf60e_hrlhlhclanu045f004() {
    let data = format!("{TYPES}01 Q.\n 05 QA PIC X.\n 05 QD PIC X.\n01 R.\n 05 A PIC X.\n 05 D PIC X.\n01 P POINTER.\n01 T1.\n 05 TE PIC X OCCURS 3 INDEXED BY IX.");
    let of = |statement: &str| told(&["D", "QD"], &[&program("MAIN", &data, "", &format!("MOVE 'x' TO D MOVE 'y' TO QD SET P TO NULL SET IX TO 1 CALL 'T' USING A {statement} STOP RUN."))]);
    let unused_qd = "QD is given a value, but it is never used";
    let of_d = unless(UNUSED, "A, which T gets")[0].clone();
    for statement in [
        "IF ADDRESS OF QA = P DISPLAY 'E' END-IF",
        "IF P = ADDRESS OF QA OR NULL DISPLAY 'E' END-IF",
        "PERFORM UNTIL ADDRESS OF QA = NULL DISPLAY 'E' END-PERFORM",
        "EVALUATE ADDRESS OF QA WHEN P DISPLAY 'E' END-EVALUATE",
        "EVALUATE P WHEN ADDRESS OF QA DISPLAY 'E' END-EVALUATE",
        "SEARCH TE WHEN ADDRESS OF QA = P DISPLAY 'E' END-SEARCH",
    ] {
        assert_eq!(of(statement), [unused_qd, of_d.as_str()], "{statement}");
    }
    let f = "IDENTIFICATION DIVISION.\nFUNCTION-ID. F.\nDATA DIVISION.\nLINKAGE SECTION.\n01 K POINTER.\n01 V PIC 9.\nPROCEDURE DIVISION USING K RETURNING V.\nMOVE 1 TO V GOBACK.\nEND FUNCTION F.\n";
    let main = program("MAIN", &data, "", "MOVE 'y' TO QD IF F(ADDRESS OF QA) = 1 DISPLAY 'E' END-IF STOP RUN.");
    let main = main.replace("DATA DIVISION.", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION F.\nDATA DIVISION.");
    assert_eq!(told(&["QD"], &[&format!("{f}{main}")]), unless(unused_qd, "the address of QA"));
}

/// LKP-169: a function in EXEC SQL is one of the database, though its tree has nodes of the same names as that of COBOL.
#[test]
fn functions_of_sql_are_no_user_functions() {
    let sql = "EXEC SQL SELECT NVL(:A,'1') INTO :H FROM T1 END-EXEC";
    let main = |more: &str| {
        let data = "WORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X VALUE 'a'.\n 05 D PIC X.\n01 H PIC X.\n01 Z PIC X VALUE 'z'.";
        let text = program("MAIN", data, "", &format!("MOVE 'x' TO D {sql} DISPLAY H CALL 'S' USING A {more} STOP RUN."));
        text.replace("DATA DIVISION.", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION F.\nDATA DIVISION.")
    };
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&main(""));
    fn functions(node: &cobaltite_core::trees::Tree) -> usize {
        usize::from(node.is_node_named("functionName") && node.ancestor("execSQLStatement").is_some()) + node.children().iter().map(|c| functions(c)).sum::<usize>()
    }
    assert_eq!(functions(&results.tree.unwrap()), 1);
    let s = program("S", "LINKAGE SECTION.\n01 L PIC X.", " USING L", "DISPLAY L GOBACK.");
    let options = || Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) };
    assert_eq!(told_with(&options, &["D"], &[&main(""), &s]), [UNUSED]);
    assert_eq!(told_with(&options, &["D"], &[&main("DISPLAY F(Z)"), &s]), unless(UNUSED, "A, which S gets"));
}

/// LKP-171 (HRLHLHCLANU008): a program in another one is among the files only for a CALL which can name it.
#[test]
fn contained_program_of_another_file_hrlhlhclanu008() {
    let inn = program("INN", "LINKAGE SECTION.\n01 L PIC X.", " USING L", "DISPLAY L GOBACK.");
    let outer = |data: &str, procedure: &str| program("OUTER", data, "", procedure).replace("END PROGRAM OUTER.", &format!("{inn}END PROGRAM OUTER."));
    let main = program("MAIN", "WORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X.\n 05 D PIC X.", "", "MOVE 'x' TO D CALL 'INN' USING A STOP RUN.");
    let whole = outer("WORKING-STORAGE SECTION.\n01 B PIC X VALUE 'b'.", "CALL 'INN' USING B STOP RUN.");
    assert_eq!(told(&["D"], &[&main, &whole]), unless(UNUSED, "A, which INN gets"));
    let own = outer("WORKING-STORAGE SECTION.\n01 Q.\n 05 QA PIC X VALUE 'a'.\n 05 QD PIC X.", "MOVE 'y' TO QD CALL 'INN' USING QA STOP RUN.");
    assert_eq!(told(&["QD"], &[&own]), ["QD is given a value, but it is never used"]);
}

/// LKP-173 (HRLHLHCLANU008): a program with COMMON is found by what is in the same container, directly or not, but by itself and by what it
/// contains only if it is recursive. One which is recursive finds itself without COMMON too.
#[test]
fn scope_of_contained_programs_hrlhlhclanu008() {
    let within = |outer: &str, name: &str, inner: &str| outer.replace(&format!("END PROGRAM {name}."), &format!("{inner}END PROGRAM {name}."));
    let record = "01 IQ.\n 05 IA PIC X.\n 05 ID1 PIC X.\n";
    let with_call = |name: &str, clause: &str, data: &str, using: &str, condition: &str| {
        let own = program(name, data, using, &format!("MOVE 'x' TO ID1 {condition} CALL 'INN' USING IA END-CALL GOBACK."));
        own.replace(&format!("PROGRAM-ID. {name}."), &format!("PROGRAM-ID. {name}{clause}."))
    };
    let caller = |name: &str| with_call(name, "", &format!("WORKING-STORAGE SECTION.\n{record}"), "", "");
    let inn = |clause: &str, storage: &str| {
        let own = program("INN", &format!("{storage}LINKAGE SECTION.\n01 L PIC X."), " USING L", "DISPLAY L GOBACK.");
        own.replace("PROGRAM-ID. INN.", &format!("PROGRAM-ID. INN{clause}."))
    };
    let outer = |inner: &str| within(&program("OUTER", "WORKING-STORAGE SECTION.\n01 B PIC X VALUE 'b'.", "", "CALL 'INN' USING B STOP RUN."), "OUTER", inner);
    let (common, local) = (inn(" IS COMMON PROGRAM", ""), "LOCAL-STORAGE SECTION.\n01 LS PIC X.\n");
    let unused = "ID1 is given a value, but it is never used";
    let of = |source: &str| told(&["ID1"], &[source]);
    assert_eq!(of(&outer(&format!("{common}{}", caller("SIB")))), [unused]);
    let sib = program("SIB", "WORKING-STORAGE SECTION.\n01 C PIC X.", "", "GOBACK.");
    assert_eq!(of(&outer(&format!("{common}{}", within(&sib, "SIB", &caller("DEEP"))))), [unused]);
    assert_eq!(of(&outer(&within(&common, "INN", &caller("DEEP")))), unless(unused, "IA, which INN gets"));
    assert_eq!(of(&outer(&within(&inn(" IS COMMON RECURSIVE PROGRAM", local), "INN", &caller("DEEP")))), [unused]);
    let itself = with_call("INN", " IS RECURSIVE PROGRAM", &format!("LOCAL-STORAGE SECTION.\n{record}LINKAGE SECTION.\n01 L PIC X."), " USING L", "IF L = 'z'");
    assert_eq!(of(&outer(&itself.replace("END-CALL", "END-CALL END-IF"))), [unused]);
}

/// LKP-175 (HRLHLHCLANU008): CICS knows no program which is in another one.
#[test]
fn link_to_a_contained_program_hrlhlhclanu008() {
    let inn = program("INN", "LINKAGE SECTION.\n01 DFHCOMMAREA PIC X.", "", "DISPLAY DFHCOMMAREA GOBACK.");
    for verb in ["LINK", "XCTL"] {
        let statements = format!("MOVE 'x' TO D EXEC CICS {verb} PROGRAM('INN') COMMAREA(A) END-EXEC GOBACK.");
        let outer = program("OUTER", "WORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X.\n 05 D PIC X.", "", &statements);
        assert_eq!(told(&["D"], &[&outer.replace("END PROGRAM OUTER.", &format!("{inn}END PROGRAM OUTER."))]), unless(UNUSED, "A, which INN gets"), "{verb}");
        assert_eq!(told(&["D"], &[&outer, &inn]), [UNUSED], "{verb}");
    }
}

/// LKP-180 (HRLHLHCLANU045F009, HRLHLHPDF402): a method in an expression gets the item and is a reason; the parentheses of CUSTOM-ATTRIBUTE in
/// a data entry are neither.
#[test]
fn method_in_an_expression_hrlhlhclanu045f009_hrlhlhpdf402() {
    let main = program("MAIN", "WORKING-STORAGE SECTION.\n01 Q.\n 05 QA PIC X.\n 05 QD PIC X.\n01 W PIC X.", "", "MOVE 'y' TO QD MOVE Thing::\"go\"(QA) TO W DISPLAY W STOP RUN.");
    let main = main.replace("DATA DIVISION.", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. Thing IS CLASS \"thing\".\nDATA DIVISION.");
    assert_eq!(told(&["QD"], &[&main]), unless("QD is given a value, but it is never used", "QA, which the method \"go\" gets"));
    let data = "WORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X.\n 05 D PIC X.\n01 W PIC X CUSTOM-ATTRIBUTE IS X(\"k\").";
    let main = program("MAIN", data, "", "MOVE 'x' TO D CALL 'S' USING A STOP RUN.");
    let s = program("S", "LINKAGE SECTION.\n01 L PIC X.", " USING L", "DISPLAY L GOBACK.");
    assert_eq!(told(&["D"], &[&main, &s]), [UNUSED]);
}

/// LKP-182 (18.2.2 of opfwin, Server Express 2.0): a line number and a comment line between the item and AS do not count.
#[test]
fn invoke_as_on_two_lines_server_express_2_0_opfwin_18_2_2() {
    let of = |between: &str| {
        let lines = [
            "       IDENTIFICATION DIVISION.", "       PROGRAM-ID. MAIN.", "       ENVIRONMENT DIVISION.", "       CONFIGURATION SECTION.",
            "       CLASS-CONTROL. C IS CLASS 'c'.", "       DATA DIVISION.", "       WORKING-STORAGE SECTION.", "       01 R.",
            "          05 A PIC X.", "          05 D PIC X.", "       01 V PIC X VALUE 'v'.", "       PROCEDURE DIVISION.",
            "           MOVE 'x' TO D", "           INVOKE A",
        ];
        let source = format!("{}\n{between}           STOP RUN.\n", lines.join("\n"));
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let units: Vec<Vec<_>> = vec![summarize(&model).iter().map(|u| u.at(&|_| ())).collect()];
        let linked = link(&units).swap_remove(0).into_iter().map(|f| f.text);
        model.programs[0].issues.iter().map(|i| i.text.clone()).chain(linked).filter(|t| t.starts_with("D ")).collect::<Vec<_>>()
    };
    let by_method = unless(UNUSED, "A, which the method \"setValue\" gets");
    for between in [
        "             AS C 'setValue' USING V\n",
        "001500       AS C 'setValue' USING V\n",
        "      * the class of A\n             AS C 'setValue' USING V\n",
        "001500* the class of A\n001600       AS C 'setValue' USING V\n",
    ] {
        assert_eq!(of(between), by_method, "{between}");
    }
}

/// LKP-184 (18.2.2 of opfwin and clintr0k, Server Express): the method can set the item before AS, and use it.
#[test]
fn item_of_invoke_as_is_set_server_express_clintr0k() {
    let of = |procedure: &str| {
        let main = program("MAIN", "WORKING-STORAGE SECTION.\n01 A PIC X.\n01 V PIC X VALUE 'v'.", "", &format!("{procedure} STOP RUN."));
        told(&["A"], &[&main.replace("DATA DIVISION.", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. C IS CLASS 'c'.\nDATA DIVISION.")])
    };
    assert_eq!(of("INVOKE A AS C 'setValue' USING V DISPLAY A"), [""; 0]);
    assert_eq!(of("MOVE 'x' TO A INVOKE A AS C 'display'"), [""; 0]);
    assert_eq!(of("DISPLAY A"), ["A is used, but never given a value"]);
}

/// LKP-199 (HRLHLHPDF40F, HRLHLHEXAM04): literals within all occurrences which a group with an OCCURS DEPENDING ON can have do not leave it.
#[test]
fn literal_parts_of_a_group_of_variable_length_hrlhlhpdf40f_hrlhlhexam04() {
    let of = |most: &str, part: &str| {
        let t = program("T", &format!("LINKAGE SECTION.\n01 L.\n 03 C PIC 9.\n 03 E PIC X OCCURS 1 TO {most} DEPENDING ON C."), " USING L", &format!("DISPLAY L{part} GOBACK."));
        told(&["D"], &[&caller("MOVE 'x' TO D CALL 'T' USING B STOP RUN."), &t])
    };
    for (most, part) in [("5", "(2:3)"), ("5", "(4:3)"), ("UNBOUNDED", "(5:4)")] {
        assert_eq!(of(most, part), [UNUSED], "{most} {part}");
    }
    for (most, part) in [("5", "(5:3)"), ("5", "(2:C)"), ("UNBOUNDED", "(2:C)")] {
        assert_eq!(of(most, part), unless(UNUSED, "B, which T gets"), "{most} {part}");
    }
    // Of a national group the characters count, which have two bytes: there are 5.
    let national = |part: &str| {
        let data = "WORKING-STORAGE SECTION.\n01 C PIC 9 VALUE 5.\nLINKAGE SECTION.\n01 L GROUP-USAGE NATIONAL.\n 03 E PIC N USAGE NATIONAL OCCURS 1 TO 5 DEPENDING ON C.";
        told(&["D"], &[&caller("MOVE 'x' TO D CALL 'T' USING B STOP RUN."), &program("T", data, " USING L", &format!("DISPLAY L{part} GOBACK."))])
    };
    assert_eq!(national("(3:3)"), [UNUSED]);
    assert_eq!(national("(4:5)"), unless(UNUSED, "B, which T gets"));
}

/// LKP-131, 139, 142 and 146 (HRCLRHCALL53, HRCLRHCALL1E, HRCLRHCALL3K, HRCLRHCALL1I): a routine of the library which stays in its argument
/// gets nothing else: with a number of bytes which is known before the run and not more than the item, or as more is refused.
#[test]
fn routines_which_stay_in_their_argument_hrclrhcall53_hrclrhcall1e_hrclrhcall3k_hrclrhcall1i() {
    let unused = "QD is given a value, but it is never used";
    let data = "WORKING-STORAGE SECTION.\n01 Q.\n 05 QA PIC X VALUE 'q'.\n 05 QD PIC X.\n01 S.\n 05 SA PIC XX VALUE 's'.\n 05 SB PIC X.\n78 ONE VALUE 1.\n01 N PIC X(4) COMP-5 VALUE 2.\n\
                01 H PIC X(4) COMP-5 VALUE 0.\n01 O PIC X(8) COMP-X VALUE 0.\n01 C PIC X(4) COMP-X VALUE 1.\n01 FL PIC X COMP-X VALUE 0.\n01 DETAILS.\n 05 DA PIC X(16).\n 05 DD PIC X.\n01 V.\n 05 C9 PIC 9 VALUE 1.\n 05 E PIC X OCCURS 1 TO 5 DEPENDING ON C9.";
    let of = |names: &[&str], procedure: &str, files: &[&str]| told(names, &[&[program("MAIN", data, "", &format!("{procedure} GOBACK.")).as_str()][..], files].concat());
    // LKP-131: also where another source can leave its item.
    assert_eq!(of(&["QD"], "MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA BY VALUE 1 DISPLAY QA", &[&t()]), [unused]);
    // LKP-139.
    for length in ["LENGTH OF QA", "ONE", "1"] {
        assert_eq!(of(&["QD"], &format!("MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA BY VALUE {length} DISPLAY QA"), &[]), [unused], "{length}");
    }
    assert_eq!(of(&["QD"], "MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA BY VALUE LENGTH OF Q DISPLAY QA", &[]), unless(unused, "QA, which CBL_TOUPPER gets"));
    assert_eq!(of(&["QD"], "MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA BY VALUE LENGTH OF V DISPLAY QA", &[]), unless(unused, "QA, which CBL_TOUPPER gets"));
    // LKP-142: the number is compared with each of the two.
    let (qd, sb) = ("QD is used, but never given a value", "SB is used, but never given a value");
    assert_eq!(of(&["QD", "SB"], "CALL 'CBL_AND' USING SA QA BY VALUE 2 DISPLAY QD SB", &[]), [unless(qd, "QA, which CBL_AND gets")[0].as_str(), sb]);
    // LKP-146.
    assert_eq!(of(&["QD"], "MOVE 'v' TO QD CALL 'CBL_READ_FILE' USING H O C FL QA DISPLAY QA", &[]), [unused]);
    assert_eq!(of(&["DD"], "MOVE 'v' TO DD CALL 'CBL_CHECK_FILE_EXIST' USING S DA DISPLAY DA", &[]), ["DD is given a value, but it is never used"]);
    // A program of the user with the name is called instead of the routine.
    let own = program("CBL_TOUPPER", "LINKAGE SECTION.\n01 K PIC X.\n01 N PIC X(4) COMP-5.", " USING K BY VALUE N", "DISPLAY K(1:N) GOBACK.");
    assert_eq!(of(&["QD"], "MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA BY VALUE 1 DISPLAY QA", &[&own]), unless(unused, "QA, which CBL_TOUPPER gets"));
}

/// LKP-201 (Pro*COBOL Programmer's Guide 10.2, 11-15): SQLNUL stays in its arguments where the run answers it, with Pro*COBOL and three
/// arguments. Without Pro*COBOL the name is that of a program which is not among the files, and with one argument the run refuses the CALL.
#[test]
fn sqlnul_of_pro_cobol_10_2_page_11_15() {
    let data = "WORKING-STORAGE SECTION.\n01 Q.\n 05 QA PIC S9(4) COMP-5 VALUE 1.\n 05 QD PIC X.\n01 TC PIC S9(4) COMP-5.\n01 NS PIC S9(4) COMP-5.";
    let of = |pro_cobol: bool, arguments: &str| {
        let main = program("MAIN", data, "", &format!("MOVE 'v' TO QD CALL 'SQLNUL' USING {arguments} DISPLAY QA GOBACK."));
        told_with(&|| Options { pro_cobol, ..Options::of(Dialect::MicroFocus) }, &["QD"], &[&main])
    };
    let unused = "QD is given a value, but it is never used";
    assert_eq!(of(true, "QA TC NS"), [unused]);
    assert_eq!(of(false, "QA TC NS"), unless(unused, "QA, which SQLNUL gets"));
    assert_eq!(of(true, "QA"), unless(unused, "QA, which SQLNUL gets"));
}

/// LKP-203 (HRCLRHCALL53): with the name of a routine in an item it is not looked at whether the CALL fits its page, so its argument is given
/// away.
#[test]
fn routine_by_a_name_in_an_item_hrclrhcall53() {
    let main = with_q("MOVE 'v' TO QD MOVE 'CBL_TOUPPER' TO NM CALL NM USING QA BY VALUE 1 DISPLAY QA GOBACK.").replace("01 LONG-Q.", "01 NM PIC X(11).\n01 LONG-Q.");
    assert_eq!(told(&["QD"], &[&main]), unless("QD is given a value, but it is never used", "QA, which CBL_TOUPPER gets"));
}

/// LKP-204 (GUID-4F11D926): MFU_ASSERT_FAIL stays in its message where the CALL fits its page: the message by reference, the length BY VALUE.
#[test]
fn mfu_assert_fail_guid_4f11d926() {
    let of = |arguments: &str| told(&["QD"], &[&with_q(&format!("MOVE 'v' TO QD CALL 'MFU_ASSERT_FAIL' USING {arguments} DISPLAY QA GOBACK."))]);
    let unused = "QD is given a value, but it is never used";
    assert_eq!(of("QA BY VALUE N"), [unused]);
    for arguments in ["QA N", "QA"] {
        assert_eq!(of(arguments), unless(unused, "QA, which MFU_ASSERT_FAIL gets"), "{arguments}");
    }
}

/// CALLS-1429 (HRCDRHCDIR1R): with CASE a program "cbl_toupper" is not the one which a CALL of CBL_TOUPPER gets to: the routine stays in its argument, so
/// nothing reaches the item beside it. One with the letters of the CALL gets the storage.
#[test]
fn routine_beside_a_program_in_other_letters_hrcdrhcdir1r() {
    let of = |directive: &str, name: &str| {
        let options = || {
            let directives = std::sync::Arc::new(Directives { outside: vec![directive.into()], ..Default::default() });
            Options { directives, ..Options::of(Dialect::MicroFocus) }
        };
        let main = with_q("MOVE 'v' TO QD CALL 'CBL_TOUPPER' USING QA BY VALUE 1 DISPLAY QA GOBACK.");
        told_with(&options, &["QD"], &[&main, &called(name, "DISPLAY K."), &t()])
    };
    let unused = "QD is given a value, but it is never used";
    // Without quotation marks the name is as written too.
    assert_eq!(of("CASE", "'cbl_toupper'"), [unused]);
    assert_eq!(of("CASE", "cbl_toupper"), [unused]);
    for (directive, name) in [("CASE", "'CBL_TOUPPER'"), ("NOCASE", "'cbl_toupper'")] {
        assert_eq!(of(directive, name), unless(unused, "QA, which CBL_TOUPPER gets"), "{directive} {name}");
    }
}

/// MUF-343, 345, 361 and 362 (HRCDRHCDIR6S, HRLHLHPDFC03; design/mf-user-functions.md): what a program which was called earlier can have kept of a
/// unit and of those around it and in it, by the names of the items; and which functions pass their parameter on. A CALL which Pro*COBOL makes of
/// WHENEVER ... DO CALL is one (Programmer's Guide 10.2, 8-13).
#[test]
fn what_a_family_gives_away() {
    let function = |name: &str, does: &str| {
        format!("IDENTIFICATION DIVISION.\nFUNCTION-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X(4).\n01 PR PIC X(4).\nPROCEDURE DIVISION USING P RETURNING PR.\n{does}\nMOVE 'a' TO PR.\nGOBACK.\nEND FUNCTION {name}.\n")
    };
    let data = "WORKING-STORAGE SECTION.\n01 A.\n 05 A1 PIC X(4).\n01 A2 REDEFINES A PIC X(4).\n01 B PIC X(4).\n01 C PIC X(4).\n01 D PIC X(4).\n01 E PIC X(4).\n01 Z PIC X(4).\n01 PT POINTER.\n01 K OBJECT REFERENCE.\n01 TT.\n 05 T PIC 9 OCCURS 9 INDEXED BY IX IY.";
    let last_indexes = std::cell::RefCell::new(Vec::new());
    // The storages which the family keeps, by the name of their first item, of the outer program and of the one in it.
    let kept = |outer: &str, inner: &str| {
        let main = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY. FUNCTION PASSES FUNCTION KEEPS.\nDATA DIVISION.\n{}\nPROCEDURE DIVISION.\nMAIN-ONE SECTION.\n{outer}\nSTOP RUN.\nBY-REF SECTION (REFERENCE H AS BINARY-LONG).\nCONTINUE.\nBY-VAL SECTION (VALUE V AS BINARY-LONG).\nCONTINUE.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. IN-IT.\nPROCEDURE DIVISION.\n{inner}\nGOBACK.\nEND PROGRAM IN-IT.\nEND PROGRAM MAIN.\n",
            data.replace("PIC X(4).\n01 C", "PIC X(4) GLOBAL.\n01 C")
        );
        let source = format!("{}{}{main}{}", function("PASSES", "CALL 'S' USING P."), function("KEEPS", "CALL 'CBL_TOUPPER' USING P BY VALUE 4."), program("OTHER", data, "", "CALL 'S' USING E.\nGOBACK."));
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = analyze(&results.tree.unwrap(), Options { pro_cobol: source.contains("EXEC SQL"), ..Options::of(Dialect::MicroFocus) });
        let of = |name: &str| model.programs.iter().position(|p| p.name == name).unwrap();
        let parameter = |f: usize| model.programs[f].items.iter().position(|i| i.name.as_deref() == Some("P")).unwrap();
        let [passes, keeps] = ["PASSES", "KEEPS"].map(of);
        assert!(given::passes_on(&model, passes, parameter(passes)) && !given::passes_on(&model, keeps, parameter(keeps)));
        let own = given::kept_in_family(&model, of("MAIN"));
        assert_eq!(own.storages, given::kept_in_family(&model, of("IN-IT")).storages);
        let mut names: Vec<String> = own.storages.iter().map(|&(p, i)| model.programs[p].items[i].name.clone().unwrap()).collect();
        names.sort();
        let mut indexes: Vec<String> = own.indexes.iter().map(|&(p, i)| model.programs[p].indexes[i].name.to_uppercase()).collect();
        indexes.sort();
        last_indexes.replace(indexes);
        (names.join(" "), own.registers.contains("RETURN-CODE"))
    };
    let indexes = |outer: &str| {
        kept(outer, "CONTINUE.");
        last_indexes.take()
    };
    let of = |outer: &str| kept(outer, "CONTINUE.");
    assert_eq!(of("CALL 'S'."), (String::new(), false));
    assert_eq!(of("CALL 'S' USING A2 BY CONTENT B."), ("A".into(), false));
    assert_eq!(of("CALL 'S' USING BY VALUE 1 RETURNING C.\nSET PT TO ADDRESS OF D."), ("C D".into(), false));
    assert_eq!(of("CALL 'CBL_TOUPPER' USING C BY VALUE 4."), (String::new(), false));
    assert_eq!(of("MOVE PASSES (C) TO Z.\nMOVE KEEPS (D) TO Z."), ("C".into(), false));
    assert_eq!(of("CALL 'S' USING RETURN-CODE."), (String::new(), true));
    assert_eq!(of("CALL 'S' USING BY CONTENT RETURN-CODE."), (String::new(), false));
    // Every other way to a register, and beside each what gives it only its value.
    for (given, of_value) in [
        ("CALL 'S' RETURNING RETURN-CODE.", "CALL 'S' USING BY VALUE RETURN-CODE."),
        ("CALL 'S' GIVING RETURN-CODE.", "MOVE RETURN-CODE TO Z."),
        ("PERFORM BY-REF (RETURN-CODE).", "PERFORM BY-VAL (RETURN-CODE)."),
        ("PERFORM BY-REF (REFERENCE RETURN-CODE).", "PERFORM BY-REF (CONTENT RETURN-CODE)."),
        ("INVOKE K 'M' USING RETURN-CODE.", "INVOKE K 'M' USING BY VALUE RETURN-CODE."),
        ("INVOKE K 'M' RETURNING RETURN-CODE.", "INVOKE K 'M' USING BY CONTENT RETURN-CODE."),
        ("EXEC CICS LINK PROGRAM('S') COMMAREA(RETURN-CODE) END-EXEC.", "EXEC CICS START TRANSID('S') FROM(RETURN-CODE) END-EXEC."),
        ("SET PT TO ADDRESS OF RETURN-CODE.", "IF PT = ADDRESS OF RETURN-CODE CONTINUE."),
        ("EXEC SQL WHENEVER SQLERROR DO CALL 'S' USING RETURN-CODE END-EXEC.", "DISPLAY RETURN-CODE."),
    ] {
        assert_eq!((of(given).1, of(of_value).1), (true, false), "{given} / {of_value}");
    }
    // An index is neither an item nor a register: that of its own program, and not another one of the table.
    for (given, is_kept) in [
        ("CALL 'S' USING IX.", true),
        ("CALL 'S' RETURNING IX.", true),
        ("INVOKE K 'M' USING IX.", true),
        ("CALL 'S' USING BY CONTENT IX.", false),
        ("INVOKE K 'M' USING BY VALUE IX.", false),
        ("SET IX TO 1.", false),
    ] {
        assert_eq!(indexes(given), if is_kept { vec!["IX"] } else { vec![] }, "{given}");
        assert_eq!(of(given), (String::new(), false), "{given}");
    }
    assert_eq!(kept("CONTINUE.", "CALL 'S' USING B."), ("B".into(), false));
    assert_eq!(of("EXEC SQL WHENEVER SQLERROR DO CALL 'S' USING C END-EXEC."), ("C".into(), false));
}

/// T1341 row 473 and D4: for check, lint and the graph, `Program::can_leave` of a function asks its parameters which it can
/// leave (a longer redefinition, a free-subscript table, a part beyond one, and `P REDEFINES A`); the look-alikes and the
/// returning item do not; the caller's remarks on B stay for all of them (HRLHLHEXAM04, HRLHLHDPF602, HRCDRHCDIR1I).
#[test]
fn function_leaves_a_parameter() {
    let set = |sets: &str, linkage: &str, header: &str, body: &str, arg: &str, a_pic: &str| {
        format!(
            "{sets}IDENTIFICATION DIVISION.\nFUNCTION-ID. F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 0.\nLINKAGE SECTION.\n{linkage}01 R PIC 9(4).\nPROCEDURE DIVISION {header}.\nF-BEGIN.\n{body}    GOBACK.\nEND FUNCTION F.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION F.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n   05 A PIC {a_pic}.\n   05 B PIC 9 VALUE 7.\n01 Z PIC 9(4) VALUE 0.\nPROCEDURE DIVISION.\nM-BEGIN.\n    MOVE 7 TO B.\n    MOVE F ({arg}) TO Z.\n    DISPLAY Z.\n    STOP RUN.\nEND PROGRAM MAIN.\n"
        )
    };
    let free = "$SET NOBOUND NOBOUNDOPT\n";
    let cases: Vec<(&str, bool, bool, String)> = vec![
        ("longer redefinition", true, false, set("", "01 P PIC X.\n01 V REDEFINES P PIC XX.\n", "USING P RETURNING R", "    MOVE \"z9\" TO V.\n    MOVE 1 TO R.\n", "A", "X")),
        ("unchecked table", true, false, set(free, "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n", "USING P I RETURNING R", "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("part P (1:N)", true, false, set("", "01 P PIC X.\n01 N PIC 9.\n", "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE 1 TO R.\n", "A N", "X")),
        ("P REDEFINES A with part", true, false, set("", "01 A2 PIC X.\n01 P REDEFINES A2 PIC X.\n01 N PIC 9.\n", "USING P N RETURNING R", "    MOVE \"z9\" TO P (1:N).\n    MOVE 1 TO R.\n", "A N", "X")),
        ("same-size redefinition", false, false, set("", "01 P PIC X(4).\n01 V REDEFINES P PIC X(4).\n", "USING P RETURNING R", "    MOVE \"abcd\" TO V.\n    MOVE 1 TO R.\n", "A", "X(4)")),
        ("literal subscript", false, false, set(free, "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n", "USING P I RETURNING R", "    MOVE \"z\" TO C (1).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("BOUND", false, false, set("", "01 P PIC X(3).\n01 V REDEFINES P.\n   05 C PIC X OCCURS 3.\n01 I PIC 9.\n", "USING P I RETURNING R", "    MOVE \"z\" TO C (I).\n    MOVE 1 TO R.\n", "A N", "X(3)")),
        ("part inside the parameter", false, false, set("", "01 P PIC X(3).\n", "USING P RETURNING R", "    MOVE \"z\" TO P (1:1).\n    MOVE 1 TO R.\n", "A", "X(3)")),
        ("unused redefinition", false, false, set("", "01 P PIC X.\n01 V REDEFINES P PIC XX.\n", "USING P RETURNING R", "    MOVE 1 TO R.\n", "A", "X")),
        ("part of the returning item", false, true, set("", "01 P PIC X(4).\n", "USING P RETURNING R", "    MOVE \"z\" TO R (1:5).\n", "A", "X(4)")),
    ];
    for (what, leaves, returning, source) in cases {
        // The caller has an item N for the second parameter, which the program declares where it needs it.
        let source = if source.contains("F (A N)") { source.replace("01 Z PIC 9(4) VALUE 0.\n", "01 N PIC 9 VALUE 2.\n01 Z PIC 9(4) VALUE 0.\n") } else { source };
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let f = model.programs.iter().find(|p| p.name == "F").unwrap();
        let m = model.programs.iter().find(|p| p.name == "MAIN").unwrap();
        assert_eq!((f.can_leave, f.leaves_parameters.is_empty(), f.leaves_returning), (leaves, !leaves, returning), "{what}");
        assert!(m.can_leave, "{what}: the caller refers to a function");
        let words = "B is given a value, but it is never used, unless it is reached through A, which F gets";
        assert_eq!(told(&["B"], &[&source]), [words], "{what}");
    }
}
