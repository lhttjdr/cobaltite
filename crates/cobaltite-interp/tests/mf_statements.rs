//! Statements which programs in the manuals of Micro Focus use: EXHIBIT (HRLHLHPDF906), ASSIGN TO DISK FROM (HRLHLHPDF209), and
//! EXIT PROGRAM and GOBACK RETURNING of a short alphanumeric item (HRLHLHPDF907, HRLHLHEXAM03). The cases are those of
//! design/cases/mf-statements.tsv.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

type Lowered = Result<Vec<cobaltite_ir::Program>, Vec<String>>;

/// The programs of a source in free lines, which are put into the fixed format, with levels of the policy.
fn lowered(source: &str, levels: &str) -> Lowered {
    let text: String = source.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&text);
    assert!(results.valid, "{:?}\n{text}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.unspecified.take(levels).unwrap();
    // The ends of lines and the size of RETURN-CODE with P64 depend on it.
    rules.platform = Some(cobaltite_rules::Platform::Unix);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), byte_order_mark: Some(false), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What the programs show, with the text of the error which ends them at its end.
#[track_caller]
fn shown(programs: Lowered) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

#[track_caller]
fn refused(programs: Lowered, expected: &str) {
    let errors = programs.map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{expected}: {errors:?}");
}

fn program(set: &str, data: &str, procedure: &str) -> String {
    let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
    format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.")
}

const ITEMS: &str = "77 A PIC 9 VALUE 1.\n77 B PIC 9 VALUE 2.\n01 X PIC X(5) VALUE 'abc'.\n01 COBOL-STRUCTURE.\n  05 postaladdress.\n    10 Town PIC X(12) VALUE 'Westminster'.\n\
                     01 G.\n  05 K PIC 9 VALUE 1.\n  05 T PIC 9 OCCURS 3 INDEXED BY IX VALUE 4.\n77 I PIC 9 VALUE 2.\n77 P USAGE POINTER.\n78 N8 VALUE 12.\n78 T8 VALUE 'xy'.\n78 M8 VALUE -3.";

/// EXHIBIT and EXHIBIT NAMED: one line in the order of the statement, one space between, the name with all its groups in upper case,
/// as the picture of urd1742952287901 shows TOWN OF POSTALADDRESS OF COBOL-STRUCTURE. The page: HRLHLHPDF906. MS, by HRLHLHDMSO01U911,
/// has NAMED without the word.
#[test]
fn exhibit_and_exhibit_named_hrlhlhpdf906_urd1742952287901_hrlhlhdmso01u911() {
    for (set, statement, expected) in [
        ("", "EXHIBIT NAMED X", "X = abc  \n"),
        ("", "EXHIBIT NAMED Town OF COBOL-STRUCTURE", "TOWN OF POSTALADDRESS OF COBOL-STRUCTURE = Westminster \n"),
        ("", "EXHIBIT NAMED A B", "A = 1 B = 2\n"),
        ("", "EXHIBIT NAMED A 'x' B", "A = 1 x B = 2\n"),
        ("", "EXHIBIT NAMED X B", "X = abc   B = 2\n"),
        ("", "EXHIBIT A B", "1 2\n"),
        ("", "EXHIBIT T(I) A(1:1)", "4 1\n"),
        ("", "EXHIBIT K 'k'", "1 k\n"),
        ("MS", "EXHIBIT A B", "A = 1 B = 2\n"),
        ("", "EXHIBIT SPACE ZERO QUOTE A", "  0 \" 1\n"),
        ("", "EXHIBIT NAMED N8 T8", "12 xy\n"),
        ("", "IF A = 1 EXHIBIT NAMED A END-IF\nPERFORM 2 TIMES EXHIBIT NAMED B END-PERFORM", "A = 1\nB = 2\nB = 2\n"),
    ] {
        assert_eq!(shown(lowered(&program(set, ITEMS, &format!("    {}", statement.replace('\n', "\n    "))), "refuse")), expected, "{statement}");
    }
}

/// The value is shown as DISPLAY has it (HRLHLHPDF906: the statement "causes a display"), of any type, and of the registers which the page
/// and the tutorial (omh1742952288002) have.
#[test]
fn exhibit_has_the_form_of_display_hrlhlhpdf906_omh1742952288002() {
    let data = "77 C1 PIC S9(9) COMP VALUE 106.\n77 C3 PIC 9(3) COMP-3 VALUE 5.\n77 C5 PIC S9(4) COMP-5 VALUE 7.\n77 D1 PIC S9V9 VALUE 1.5.\n77 E1 PIC ZZ9.\n01 G1.\n  05 FILLER PIC XX VALUE 'ab'.\n  05 FILLER PIC 99 VALUE 7.\n\
                01 R PIC X(9) VALUE '{\"z\":1}'.\n01 Q.\n  05 Q1 PIC 9.";
    let set = "    MOVE 42 TO E1\n    MOVE 5 TO RETURN-CODE";
    for item in ["C1", "C3", "C5", "D1", "E1", "G1", "RETURN-CODE"] {
        let one = |statement: &str| shown(lowered(&program("", data, &format!("{set}\n    {statement}")), "refuse"));
        let value = one(&format!("DISPLAY {item}"));
        assert_eq!(one(&format!("EXHIBIT NAMED {item}")), format!("{item} = {value}"), "{item}");
        assert_eq!(one(&format!("EXHIBIT {item}")), value, "{item}");
    }
    // The names of the text are not those of the item: 106 and 3.
    let parsed = shown(lowered(&program("", data, "    JSON PARSE R INTO Q END-JSON\n    EXHIBIT NAMED JSON-CODE JSON-STATUS"), "refuse"));
    assert_eq!(parsed, "JSON-CODE = +000000106 JSON-STATUS = +000000003\n");
}

/// What the page excludes is refused before anything runs (HRLHLHPDF906), and the positions, ERASE and UPON which MS adds
/// (HRLHLHDMSO01U911) are not there yet.
#[test]
fn exhibit_refused_before_the_run_hrlhlhpdf906_hrlhlhdmso01u911() {
    for (set, statement, expected) in [
        ("", "EXHIBIT ALL 'ab'", "where a literal can be any figurative constant but ALL (HRLHLHPDF906)"),
        ("", "EXHIBIT -1", "-1 in EXHIBIT is not an unsigned integer"),
        ("", "EXHIBIT 1.5", "1.5 in EXHIBIT is not an unsigned integer"),
        ("", "EXHIBIT M8", "M8 in EXHIBIT is not an unsigned integer"),
        ("", "EXHIBIT XML-CODE", "of the special registers only TALLY and RETURN-CODE can be used (HRLHLHPDF906)"),
        ("", "EXHIBIT SORT-RETURN", "of the special registers only TALLY and RETURN-CODE can be used (HRLHLHPDF906)"),
        ("", "EXHIBIT TALLY", "TALLY"),
        ("", "EXHIBIT P", "P is a pointer, which can only be in SET, a condition, CALL or USING"),
        ("", "EXHIBIT IX", "IX"),
        ("", "EXHIBIT H\"41\"", "of a hexadecimal numeric literal, as HRLHLHCLANU014F002 does not tell what is shown"),
        ("MS", "EXHIBIT A UPON CRT", "EXHIBIT with UPON, which the directive MS has (HRLHLHDMSO01U911), not yet"),
        ("MS", "EXHIBIT (1, 1) A", "a position in EXHIBIT, which the directive MS has (HRLHLHDMSO01U911), not yet"),
        ("MS", "EXHIBIT ERASE", "EXHIBIT with ERASE, which the directive MS has (HRLHLHDMSO01U911), not yet"),
    ] {
        refused(lowered(&program(set, ITEMS, &format!("    DISPLAY 'runs'\n    {statement}")), "refuse"), expected);
    }
}

/// URR065: the name of an item in a group which the statement does not qualify; at unguaranteed all its groups. URR066: the name of a
/// subscripted item and of a part of one, which no level accepts (HRLHLHPDF906).
#[test]
fn exhibit_named_of_names_no_page_tells_urr065_urr066_hrlhlhpdf906() {
    let of = |statement: &str, level: &str| lowered(&program("", ITEMS, &format!("    DISPLAY 'runs'\n    {statement}")), level);
    refused(of("EXHIBIT NAMED K", "refuse"), "(URR065 unspecified.run.exhibit-unqualified-name-mf");
    refused(of("EXHIBIT NAMED K", "measured"), "(URR065 ");
    assert_eq!(shown(of("EXHIBIT NAMED K A", "URR065=unguaranteed")), "runs\nK OF G = 1 A = 1\n");
    for level in ["refuse", "measured", "unguaranteed"] {
        for item in ["T(1)", "T(I)", "T OF G(1)", "X(1:2)"] {
            refused(of(&format!("EXHIBIT NAMED {item}"), level), "(URR066 unspecified.run.exhibit-subscripted-name-mf");
        }
    }
}

/// EXHIBIT CHANGED and CHANGED NAMED (HRLHLHPDF906): the first execution shows all, as GC26-3857-3 of IBM has it (p. 403), where an item
/// which has not changed is as many spaces as its columns; with NAMED it is left out, and a line with nothing on it too.
#[test]
fn exhibit_changed_hrlhlhpdf906_gc26_3857_3_p_402() {
    let data = "77 A PIC X(5) VALUE 'one'.\n77 B PIC 9 VALUE 2.\n77 I PIC 9 VALUE 0.\n01 G.\n  05 T PIC 9 OCCURS 3 VALUE 4.";
    let each = |statement: &str, between: &str| shown(lowered(&program("", data, &format!("    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3\n        {statement}\n        DISPLAY '-'\n        {between}\n    END-PERFORM")), "refuse"));
    let b_then_nothing = "IF I = 1 MOVE 3 TO B END-IF";
    assert_eq!(each("EXHIBIT CHANGED NAMED A 'x' B", b_then_nothing), "A = one   x B = 2\n-\nx B = 3\n-\nx\n-\n");
    assert_eq!(each("EXHIBIT CHANGED NAMED A B", b_then_nothing), "A = one   B = 2\n-\nB = 3\n-\n-\n");
    assert_eq!(each("EXHIBIT CHANGED A B", b_then_nothing), "one   2\n-\n      3\n-\n       \n-\n");
    assert_eq!(each("EXHIBIT CHANGED NAMED A A", b_then_nothing), "A = one   A = one  \n-\n-\n-\n");
    // It is the value which counts, not the subscript, nor a change which is taken back.
    assert_eq!(each("EXHIBIT CHANGED T(I)", "CONTINUE"), "4\n-\n \n-\n \n-\n");
    assert_eq!(each("EXHIBIT CHANGED NAMED A", "MOVE 'two' TO A MOVE 'one' TO A"), "A = one  \n-\n-\n-\n");
    // Each statement has its own values.
    assert_eq!(each("EXHIBIT CHANGED NAMED B\n        ADD 1 TO B\n        EXHIBIT CHANGED NAMED B", "SUBTRACT 1 FROM B"), "B = 2\nB = 3\n-\n-\n-\n");
}

/// URR067: EXHIBIT CHANGED which was executed before the CANCEL of its program, or in an INITIAL program before: at the default level the
/// run ends at the statement, at unguaranteed the values are kept (GC26-3857-3, p. 405). Without a CANCEL a called program goes on.
#[test]
fn exhibit_changed_after_cancel_urr067_hrlhlhpdf906() {
    let of = |id: &str, cancel: &str, level: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CALL 'SUB'\n    {cancel}\n    CALL 'SUB'\n    DISPLAY 'end'\n    STOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n77 A PIC 9 VALUE 1.\nPROCEDURE DIVISION.\n    DISPLAY 'sub'\n    EXHIBIT CHANGED NAMED A\n    GOBACK.\nEND PROGRAM SUB."
        );
        shown(lowered(&source, level))
    };
    for (id, cancel) in [("SUB", "CANCEL 'SUB'"), ("SUB IS INITIAL", "CONTINUE")] {
        let ended = of(id, cancel, "refuse");
        assert!(ended.starts_with("sub\nA = 1\nsub\nnot supported: EXHIBIT CHANGED which was executed before its program was canceled") && ended.contains("(URR067 "), "{ended}");
        assert_eq!(of(id, cancel, "URR067=unguaranteed"), "sub\nA = 1\nsub\nend\n", "{id} {cancel}");
    }
    assert_eq!(of("SUB", "CONTINUE", "refuse"), "sub\nA = 1\nsub\nend\n");
}

/// EXHIBIT CHANGED in a recursive program has one set of values for all its calls, as the statement has them (HRLHLHPDF906).
#[test]
fn exhibit_changed_in_a_recursive_program_hrlhlhpdf906() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n77 N PIC 9 VALUE 1.\nPROCEDURE DIVISION.\n    CALL 'SUB' USING N\n    DISPLAY 'end'\n    STOP RUN.\nEND PROGRAM M.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB IS RECURSIVE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n77 A PIC 9 VALUE 7.\nLOCAL-STORAGE SECTION.\n77 LS PIC 9.\nLINKAGE SECTION.\n77 L PIC 9.\nPROCEDURE DIVISION USING L.\n    EXHIBIT CHANGED NAMED A L\n    IF L < 3\n        ADD 1 TO L\n        CALL 'SUB' USING L\n    END-IF\n    GOBACK.\nEND PROGRAM SUB.";
    assert_eq!(shown(lowered(source, "refuse")), "A = 7 L = 1\nL = 2\nL = 3\nend\n");
}

/// The statements of the tutorial on unit tests which name items of groups without them (URR065): refused at the default level, and one line with
/// all the groups at `unguaranteed`.
#[test]
fn exhibit_named_of_several_names_urr065_hrlhlhpdf906() {
    let data = "01 tc-count PIC 99 VALUE 4.\n01 test-data.\n  05 input-date PIC X(6) VALUE '010203'.\n  05 day-name PIC X(3) VALUE 'Mon'.";
    let source = program("", data, "    EXHIBIT NAMED tc-count input-date day-name");
    refused(lowered(&source, "refuse"), "EXHIBIT NAMED input-date, which is in a group and is not qualified");
    assert_eq!(shown(lowered(&source, "unguaranteed")), "TC-COUNT = 04 INPUT-DATE OF TEST-DATA = 010203 DAY-NAME OF TEST-DATA = Mon\n");
}

/// A program with the file DATA-1 (`select` after its name), whose name is an item.
fn with_file(set: &str, select: &str, fd: &str, data: &str, procedure: &str) -> String {
    let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
    format!(
        "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT DATA-1 ASSIGN TO {select}.\nDATA DIVISION.\nFILE SECTION.\n\
         {fd}\n01 R PIC X(4).\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."
    )
}

fn folder(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("cobaltite-mf-statements-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// ASSIGN TO DISK FROM (HRLHLHPDF209): the file has the name which is in the item when it is opened, also with ASSIGN"EXTERNAL" and
/// ASSIGN"DYNAMIC", for each organization, and by an item with a qualifier ("all data-names can be qualified").
#[test]
fn disk_from_takes_the_name_at_open_hrlhlhpdf209() {
    let at = folder("disk-from");
    let name = |n: &str| at.join(n).display().to_string().replace('\\', "/");
    let data = "01 G.\n  05 NAME-1 PIC X(120).\n01 H.\n  05 NAME-2 PIC X(120).\n  05 NAME-3 PIC X(120).\n01 O.\n  05 NAME-2 PIC X(120).\n01 K PIC 9(4).";
    let write = "    OPEN OUTPUT DATA-1\n    MOVE 'AB' TO R\n    MOVE '{other}' TO {item}\n    WRITE R\n    CLOSE DATA-1\n    MOVE '{name}' TO {item}\n    OPEN INPUT DATA-1\n    READ DATA-1\n    DISPLAY R\n    CLOSE DATA-1";
    for (n, (set, item, more)) in [
        ("", "NAME-1", ""),
        ("ASSIGN\"EXTERNAL\"", "NAME-1", ""),
        ("ASSIGN\"DYNAMIC\"", "NAME-1", ""),
        ("", "NAME-2 OF H", ""),
        ("", "NAME-1", " ORGANIZATION LINE SEQUENTIAL"),
        ("", "NAME-1", " ORGANIZATION RELATIVE"),
        ("", "NAME-1", " ORGANIZATION INDEXED RECORD KEY R"),
    ].into_iter().enumerate() {
        let file = name(&format!("f{n}.dat"));
        let long = |t: &str| t.replace("{other}", "elsewhere").replace("{name}", &file).replace("{item}", item);
        // A path is longer than a line in fixed format has room for.
        let procedure = format!("    MOVE '{file}' TO {item}\n{}", long(write)).replace(&format!("'{file}'"), "FILE-X");
        let pieces: String = file.as_bytes().chunks(20).map(|c| format!("\n  05 FILLER PIC X({}) VALUE\n    '{}'.", c.len(), std::str::from_utf8(c).unwrap())).collect();
        let source = with_file(set, &format!("DISK FROM {item}\n   {more}"), "FD DATA-1.", &format!("{data}\n01 FILE-X.{pieces}"), &procedure);
        assert_eq!(shown(lowered(&source, "refuse")), "AB  \n", "{set} {item}{more}");
        assert!(std::path::Path::new(&file).exists(), "{file}");
        assert!(!std::path::Path::new("elsewhere").exists());
    }
    std::fs::remove_dir_all(&at).unwrap();
}

/// While the item is all spaces the file has the name after SELECT (HRLHLHPDF209), here with a group for the item; what the item gets while the
/// file is open does not count, nor for the WRITE and CLOSE, and an item in LINKAGE has its value at OPEN too.
#[test]
fn disk_from_a_blank_item_a_group_and_linkage_hrlhlhpdf209() {
    let id = std::process::id();
    let (select, given) = (format!("MFS{id}"), format!("mfsg{id}"));
    let data = "01 G.\n  05 G1 PIC X(4).\n  05 G2 PIC X(20).";
    let write = format!("    MOVE SPACES TO G\n    OPEN OUTPUT DATA-1\n    MOVE '{given}' TO G\n    MOVE 'AB' TO R\n    WRITE R\n    CLOSE DATA-1\n    OPEN OUTPUT DATA-1\n    MOVE 'CD' TO R\n    WRITE R\n    CLOSE DATA-1");
    let source = with_file("", "DISK FROM G", "FD DATA-1.", data, &write).replace("DATA-1", &select);
    assert_eq!(shown(lowered(&source, "refuse")), "");
    assert_eq!((std::fs::read(&select).unwrap(), std::fs::read(&given).unwrap()), (b"AB  ".to_vec(), b"CD  ".to_vec()));
    std::fs::remove_file(&select).unwrap();
    std::fs::remove_file(&given).unwrap();

    let called = with_file("", "DISK FROM L", "FD DATA-1.", "77 W PIC X.\nLINKAGE SECTION.\n01 L PIC X(20).", "    OPEN OUTPUT DATA-1\n    MOVE 'EF' TO R\n    WRITE R\n    CLOSE DATA-1\n    GOBACK")
        .replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING L.").replace("PROGRAM-ID. T.", "PROGRAM-ID. SUB.").replace("\n    STOP RUN.", ".\nEND PROGRAM SUB.");
    let main = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC X(20) VALUE '{given}'.\nPROCEDURE DIVISION.\n    CALL 'SUB' USING N\n    STOP RUN.\nEND PROGRAM M.\n");
    assert_eq!(shown(lowered(&format!("{main}{called}"), "refuse")), "");
    assert_eq!(std::fs::read(&given).unwrap(), b"EF  ");
    std::fs::remove_file(&given).unwrap();
}

/// An EXTERNAL file of two programs which both have DISK FROM one EXTERNAL item is one file; with other items the second program is
/// refused when it is called, before it uses the file, as the results "are undefined" (HRLHLHPDF209, general rule 19).
#[test]
fn disk_from_of_an_external_file_hrlhlhpdf209() {
    let given = format!("mfse{}", std::process::id());
    let of = |id: &str, item: &str, procedure: &str| {
        with_file("", &format!("DISK FROM {item}"), "FD DATA-1 EXTERNAL.", &format!("01 {item} PIC X(20) EXTERNAL."), procedure)
            .replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {id}.")).replace("\n    STOP RUN.", &format!(".\nEND PROGRAM {id}.\n"))
    };
    let main = of("M", "N", &format!("    MOVE '{given}' TO N\n    OPEN OUTPUT DATA-1\n    CALL 'SUB'\n    CLOSE DATA-1\n    STOP RUN"));
    let sub = |item: &str| of("SUB", item, "    MOVE 'XY' TO R\n    WRITE R\n    GOBACK");
    assert_eq!(shown(lowered(&format!("{main}{}", sub("N")), "refuse")), "");
    assert_eq!(std::fs::read(&given).unwrap(), b"XY  ");
    std::fs::remove_file(&given).unwrap();
    let other = lowered(&format!("{main}{}", sub("OTHER")), "refuse").map(|p| shown(Ok(p))).unwrap_or_else(|e| e.join("\n"));
    assert!(other.contains("what it is assigned to is not the same"), "{other}");
    assert_eq!(std::fs::read(&given).unwrap(), b"");
    std::fs::remove_file(&given).unwrap();
}

/// What DISK FROM cannot have is refused before anything runs (HRLHLHPDF209): an item which is not declared ("must be explicitly
/// declared"), numeric or ambiguous, a sort file, whose format does not have it, and an EXTERNAL file whose item is not EXTERNAL
/// (general rule 19). VALUE OF FILE-ID "cannot be used" with a data-name in ASSIGN (HRLHLHPDF40S).
#[test]
fn disk_from_refused_hrlhlhpdf209_hrlhlhpdf40s() {
    let data = "01 NAME-1 PIC X(20).\n01 N PIC 9(4).\n01 G.\n  05 TWICE PIC X.\n01 H.\n  05 TWICE PIC X.";
    let run = "    DISPLAY 'runs'\n    OPEN INPUT DATA-1\n    CLOSE DATA-1";
    for (select, fd, expected) in [
        ("DISK FROM NOWHERE", "FD DATA-1.", "NOWHERE"),
        ("DISK FROM N", "FD DATA-1.", "a file assigned to N, which is not alphanumeric"),
        ("DISK FROM TWICE", "FD DATA-1.", "TWICE"),
        ("EXTERNAL DISK FROM NAME-1", "FD DATA-1.", "not supported"),
        ("DISK FROM NAME-1", "FD DATA-1 EXTERNAL.", "the file DATA-1 is EXTERNAL, but NAME-1 is not"),
        ("DISK FROM NAME-1", "FD DATA-1 VALUE OF FILE-ID 'x.dat'.", "VALUE OF FILE-ID cannot be used with a data-name in the ASSIGN clause, as DISK FROM has it (HRLHLHPDF40S)"),
    ] {
        refused(lowered(&with_file("", select, fd, data, run), "refuse"), expected);
    }
    let sort = "    DISPLAY 'runs'\n    SORT DATA-1 ASCENDING R INPUT PROCEDURE P OUTPUT PROCEDURE P\n    STOP RUN.\nP SECTION.\n    CONTINUE.\nQ SECTION.";
    refused(lowered(&with_file("", "DISK FROM NAME-1", "SD DATA-1.", data, sort), "refuse"), "DISK FROM is not for a sort file");
}

/// The programs of HRLHLHEXAM03 as they are there.
const EXAMPLE: &str = r#"program-id. startup.
working-storage section.
01 start-point  usage procedure-pointer.
procedure division.
    set start-point to entry "menu"
    call "controller" using start-point
    display "End of run"
    stop run.
entry "illegal"
*> Recursive calls invalid without local-storage section.
    stop run.
end program startup.
program-id. controller.
working-storage section.
01 next-option  pic x.
linkage section.
01 current-proc usage procedure-pointer.
procedure division using current-proc.
    perform until current-proc = NULL
        call current-proc returning next-option
*>       Note program-id must be called before any entry point
        evaluate next-option
         when "a"    set current-proc to entry "sub1"
         when other  set current-proc to NULL
        end-evaluate
    end-perform.
    exit program.
end program controller.
program-id. menu.
working-storage section.
01 exit-option  pic x.
procedure division.
    display "In menu"
    move "a" to exit-option
    exit program returning exit-option.
*>    Note that the maximum size of returned value is 4 bytes
entry "sub1"
    display "In sub1"
    exit program returning 1."#;

/// SET ... TO ENTRY of an entry point of an ENTRY statement: the example as it is, and what the pointer has where the program was not called
/// before, "the address of a COBOL system error procedure" (HRLHLHPDFC03): only a CALL through it ends the run (HRPGRHPROG03).
#[test]
fn procedure_pointers_to_entry_points_hrlhlhpdfc03_hrlhlhexam03_hrpgrhprog03() {
    assert_eq!(shown(lowered(EXAMPLE, "refuse")), "In menu\nIn sub1\nEnd of run\n");
    let of = |procedure: &str| {
        let main = program("", "01 P PROCEDURE-POINTER.\n01 Q PROCEDURE-POINTER.\n01 X PIC X(8) VALUE 'E1'.", procedure);
        let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n    DISPLAY 'S'\n    GOBACK.\nENTRY 'E1'.\n    DISPLAY 'E1'\n    GOBACK.\nEND PROGRAM S.";
        shown(lowered(&format!("{main}\nEND PROGRAM T.\n{sub}"), "refuse"))
    };
    let not = "P is called, but it does not have the address of the entry point E1, which was not available at SET ... TO ENTRY (HRLHLHPDFC03): S itself has to be called before (HRPGRHPROG03)";
    assert_eq!(of("    CALL 'S'\n    SET P TO ENTRY 'E1'\n    CALL P\n    SET Q TO ENTRY X\n    IF P = Q DISPLAY 'same' END-IF"), "S\nE1\nsame\n");
    // Not before the CALL through the pointer, and also after the program was called since.
    assert_eq!(of("    SET P TO ENTRY 'E1'\n    IF P NOT = NULL DISPLAY 'set' END-IF"), "set\n");
    assert_eq!(of("    SET P TO ENTRY 'E1'\n    CALL P"), not);
    assert_eq!(of("    SET P TO ENTRY X\n    CALL 'S'\n    CALL P"), format!("S\n{not}"));
    // CANCEL takes the addresses away, and the program has to be called again.
    assert_eq!(of("    CALL 'S'\n    SET P TO ENTRY 'E1'\n    CANCEL 'S'\n    CALL P"), "S\nP is called, but it does not have the address of a program, or of one which was cancelled");
    assert_eq!(of("    CALL 'S'\n    CANCEL 'S'\n    SET P TO ENTRY 'E1'\n    CALL P"), format!("S\n{not}"));
}

/// A PIC X item, and the integer 1, are taken by a PIC X item, as in HRLHLHEXAM03; here sub1 is a program of its own.
#[test]
fn returning_a_short_item_hrlhlhexam03() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. STARTUP.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 START-POINT USAGE PROCEDURE-POINTER.\nPROCEDURE DIVISION.\n    SET START-POINT TO ENTRY \"menu\"\n    CALL \"controller\" USING START-POINT\n    DISPLAY \"End of run\"\n    STOP RUN.\nEND PROGRAM STARTUP.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. \"controller\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 NEXT-OPTION PIC X.\nLINKAGE SECTION.\n01 CURRENT-PROC USAGE PROCEDURE-POINTER.\nPROCEDURE DIVISION USING CURRENT-PROC.\n    PERFORM UNTIL CURRENT-PROC = NULL\n        CALL CURRENT-PROC RETURNING NEXT-OPTION\n        EVALUATE NEXT-OPTION\n            WHEN \"a\" SET CURRENT-PROC TO ENTRY \"sub1\"\n            WHEN OTHER SET CURRENT-PROC TO NULL\n        END-EVALUATE\n    END-PERFORM.\n    EXIT PROGRAM.\nEND PROGRAM \"controller\".\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. \"menu\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 EXIT-OPTION PIC X.\nPROCEDURE DIVISION.\n    DISPLAY \"In menu\"\n    MOVE \"a\" TO EXIT-OPTION\n    EXIT PROGRAM RETURNING EXIT-OPTION.\nEND PROGRAM \"menu\".\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. \"sub1\".\nPROCEDURE DIVISION.\n    DISPLAY \"In sub1\"\n    EXIT PROGRAM RETURNING 1.\nEND PROGRAM \"sub1\".";
    assert_eq!(shown(lowered(source, "refuse")), "In menu\nIn sub1\nEnd of run\n");
}

/// EXIT PROGRAM and GOBACK RETURNING of an alphanumeric item with "the same number of character positions as is required to hold the return
/// value" (HRLHLHPDF907, HRLHLHPDF908), taken by an item of its type and size (HRLHLHPDF804); an integer is COMP-5 in the area, of which a
/// short item has the first bytes. Other sizes are refused, and RETURN-CODE without RETURNING is the point UCA050.
#[test]
fn returning_short_items_uca050_hrlhlhpdf907_hrlhlhpdf804() {
    let of = |set: &str, taken: &str, call: &str, given: &str, back: &str, level: &str| {
        let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
        let source = format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A {taken}.\nPROCEDURE DIVISION.\n    CALL 'SUB' {call}\n    IF A = LOW-VALUES DISPLAY 'low' END-IF\n    IF A = X'01' DISPLAY 'one' END-IF\n    DISPLAY 'back'\n    DISPLAY A\n    STOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S {given}.\n01 C5 PIC S9(9) COMP-5 VALUE 3.\nPROCEDURE DIVISION.\n    DISPLAY 'sub'\n    {back}.\nEND PROGRAM SUB."
        );
        lowered(&source, level)
    };
    let takes = "RETURNING A";
    // The area has 8 bytes on UNIX, and 4 with NOP64 (HRCDRHCDIR92, HRCDRHCDIR5S).
    let sizes = shown(of("NOP64", "PIC X(3)", takes, "PIC X(2) VALUE 'ab'", "GOBACK RETURNING S", "refuse"));
    assert!(sizes.contains("SUB gives back 4 bytes, but A after RETURNING has 3"), "{sizes}");
    for back in ["EXIT PROGRAM RETURNING S", "GOBACK RETURNING S", "GOBACK GIVING S"] {
        assert_eq!(shown(of("", "PIC X(2)", takes, "PIC X(2) VALUE 'ab'", back, "refuse")), "sub\nback\nab\n", "{back}");
        assert_eq!(shown(of("", "PIC X(3)", takes, "PIC X(3) VALUE 'abc'", back, "refuse")), "sub\nback\nabc\n", "{back}");
        assert_eq!(shown(of("P64", "PIC X(7)", takes, "PIC X(7) VALUE 'abcdefg'", back, "refuse")), "sub\nback\nabcdefg\n", "{back}");
        let sizes = shown(of("", "PIC X(3)", takes, "PIC X(2) VALUE 'ab'", back, "refuse"));
        assert!(sizes.contains("SUB gives back 8 bytes, but A after RETURNING has 3"), "{back}: {sizes}");
        for level in ["refuse", "unguaranteed"] {
            let ended = shown(of("", "PIC X", "", "PIC X(2) VALUE 'ab'", back, level));
            assert!(ended.starts_with("sub\nnot supported: RETURN-CODE after a CALL of SUB without RETURNING, which gives back S with 2 of the 8 bytes") && ended.contains("(UCA050 "), "{back}: {ended}");
        }
    }
    // The lowest byte is the first one.
    assert!(shown(of("", "PIC X", takes, "PIC X", "GOBACK RETURNING 1", "refuse")).starts_with("sub\none\nback\n"));
    assert!(shown(of("", "PIC X", takes, "PIC X", "GOBACK RETURNING 256", "refuse")).starts_with("sub\nlow\nback\n"));
    // A constant stands for its literal (level 78, HRLHLHPDF40R), also a hexadecimal one.
    for value in ["1", "H'01'"] {
        for back in ["EXIT PROGRAM RETURNING ONE", "GOBACK GIVING ONE"] {
            assert!(shown(of("", "PIC X", takes, &format!("PIC X.\n78 ONE VALUE {value}"), back, "refuse")).starts_with("sub\none\nback\n"), "{value} {back}");
        }
    }
    // An item of COMP-5 is no alphanumeric one; the CALL is refused as nothing which SUB gives back fits.
    assert_eq!(shown(of("NOP64", "PIC X", takes, "PIC X", "GOBACK RETURNING C5", "refuse")), "SUB gives back 4 bytes, but A after RETURNING has 1");
    // Where one end of the program fits and another does not, the one which is reached counts.
    let two = shown(of("NOP64", "PIC X(2)", takes, "PIC X(2) VALUE 'ab'", "IF S = 'ab' GOBACK RETURNING C5 END-IF\n    GOBACK RETURNING S", "refuse"));
    assert_eq!(two, "sub\nSUB gives back C5, but A after RETURNING does not have its type and usage");
    let other = shown(of("", "PIC X(3)", takes, "PIC X(2) VALUE 'ab'", "IF S = 'ab' GOBACK RETURNING S END-IF\n    GOBACK RETURNING 1", "refuse"));
    assert_eq!(other, "sub\nSUB gives back S with 2 bytes, but A after RETURNING has 3");
}
