//! Where programs do something else by the rules of GnuCOBOL than by those of
//! IBM. All of it is what cobc 3.2 makes of them with its default
//! configuration.

use cobaltite_interp::{run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::Dialect;

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options::of(dialect));
    cobaltite_ir::lower(&model, cobaltite_ir::Options { rules: cobaltite_semantics::Rules::of(dialect), utf8: true }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What it displays, and then what is wrong, if anything.
fn outcome(source: &str, dialect: Dialect, mut input: &[u8]) -> String {
    let mut out = Vec::new();
    let world = World { input: &mut input, out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now };
    let programs = lowered(source, dialect).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let result = run_in(&programs, world);
    let mut text = String::from_utf8(out).unwrap();
    if let Err(e) = result {
        match e {
            Failure::Program { text: wrong, .. } => text += &wrong,
            other => panic!("{other}"),
        }
    }
    text
}

fn source(data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    )
}

#[track_caller]
fn check(data: &str, procedure: &str, gnucobol: &str, ibm: &str) {
    let text = source(data, procedure);
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), gnucobol, "{procedure}");
    assert_eq!(outcome(&text, Dialect::Ibm, b""), ibm, "{procedure}");
}

#[test]
fn intermediate_results() {
    let data = "01 N PIC 9(3)V99 VALUE 0.\n01 A PIC 9(18) VALUE 999999999999999999.\n01 Z PIC 9 VALUE 0.\n01 R PIC 9 VALUE 3.";
    check(data, "COMPUTE N = 10 / 4 * 4 DISPLAY N.", "010.00\n", "010.00\n");
    check(data, "COMPUTE N = 1 / 3 * 3 DISPLAY N COMPUTE N ROUNDED = 1 / 3 * 3 DISPLAY N.", "000.99\n001.00\n", "000.99\n001.00\n");
    check(data, "COMPUTE N = 1 / 3 * 1000 DISPLAY N.", "333.33\n", "330.00\n");
    check(data, "COMPUTE N = A * A / A / A ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY N.", "001.00\n", "SE\n000.00\n");
    check(data, "IF 1 / 3 * 3 = 1 DISPLAY 'Y' ELSE DISPLAY 'N'.", "N\n", "N\n");
    // Without ON SIZE ERROR.
    check(data, "COMPUTE N = 1 / Z DISPLAY N.", "000.00\n", "division by zero");
    // The quotient is too large.
    check(data, "DIVIDE 23 BY 2 GIVING Z REMAINDER R ON SIZE ERROR DISPLAY 'SE' END-DIVIDE DISPLAY Z R.", "SE\n01\n", "SE\n03\n");
}

#[test]
fn data_without_values() {
    let data = "01 G.\n 02 A PIC X(2).\n 02 T OCCURS 2.\n  03 B PIC S9(2) COMP-3.\n  03 C PIC 9.\n 02 FILLER PIC ZZ9.\n 02 D PIC X/X.\n\
                 02 V PIC X(2) VALUE 'v'.\n01 H VALUE 'h'.\n 02 H1 PIC 9(2).\n01 X PIC X(2).\n01 Y REDEFINES X PIC 9(2).";
    let zeros = "\0\0\0\0\0\0\0\0\0\0\0\0\0\0v ";
    check(data, "DISPLAY G DISPLAY H '[' X ']'.", "  \0\x0C0\0\x0C0  0 / v \nh [  ]\n", &format!("{zeros}\nh [\0\0]\n"));
}

#[test]
fn integers() {
    let data = "01 X PIC X(12).\n01 N PIC 9(2).\n01 A PIC S9(2)V9 COMP-5 VALUE -1.5.\n01 I INDEX.\n01 L PIC 9(38) VALUE 1.";
    let text = source(data, "DISPLAY RETURN-CODE ' ' I ' ' A ' ' L DISPLAY LENGTH OF X FUNCTION LENGTH(X) MOVE LENGTH OF X TO X DISPLAY X.");
    let one = format!("{}1", "0".repeat(37));
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), format!("+000000000 +000000000 -00015 {one}\n1212\n12          \n"));
    let data = "01 X PIC X(12).\n01 N PIC 9(2).";
    check(data, "DISPLAY LENGTH OF X COMPUTE N = LENGTH OF X + 1 DISPLAY N.", "12\n13\n", "000000012\n13\n");
}

/// The whole of a group is changed by MOVE and INITIALIZE only.
#[test]
fn groups_with_their_own_count() {
    let data = "01 U.\n 02 N PIC 9.\n 02 F PIC X(2) OCCURS 1 TO 4 DEPENDING ON N.";
    let fill = |statement: &str| format!("MOVE '4xxyyzzww' TO U MOVE 1 TO N {statement} MOVE 4 TO N DISPLAY U.");
    check(data, &fill("MOVE '2ab' TO U"), "4ab      \n", "4ab      \n");
    check(data, &fill("STRING '3abcdefgh' DELIMITED BY SIZE INTO U"), "4abyyzzww\n", "4abcdefgh\n");
}

#[test]
fn inspecting_one_phrase_after_the_other() {
    let data = "01 X PIC X(8) VALUE 'AABABBAA'.\n01 A PIC 9 VALUE 0.\n01 B PIC 9 VALUE 0.";
    check(data, "INSPECT X TALLYING A FOR ALL 'BA' B FOR ALL 'AB' DISPLAY A B.", "20\n", "12\n");
    check(data, "INSPECT X REPLACING ALL 'BB' BY 'xy' ALL 'AB' BY 'pq' DISPLAY X.", "ApqAxyAA\n", "ApqpqBAA\n");
    check(data, "INSPECT X REPLACING FIRST 'BB' BY 'xy' LEADING 'A' BY 'p' CHARACTERS BY '.'  DISPLAY X.", "pp..xy..\n", "pp..xy..\n");
}

#[test]
fn accepting_numbers() {
    let data = "01 N PIC 9(3).\n01 S PIC S9(3)V9.\n01 P PIC S9(5) COMP-3.\n01 E PIC ZZ9.9.\n01 X PIC X(3).";
    let text = source(data, "ACCEPT N DISPLAY N ACCEPT S DISPLAY S ACCEPT P DISPLAY P ACCEPT E DISPLAY E ACCEPT X DISPLAY '[' X ']' ACCEPT N DISPLAY N.");
    let lines = b"1234\n-12.34\n 1,234.5 \n-7\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, lines), "123\n-012.0\n+01234\n  7.0\n[   ]\n000\n");
    let wrong = "N cannot get \"1x\", which is not a number";
    assert_eq!(outcome(&source(data, "ACCEPT N."), Dialect::GnuCobol, b"1x\n"), wrong);
}

#[test]
fn calls() {
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n\
        CALL 'sub' ON EXCEPTION DISPLAY 'none' NOT ON EXCEPTION DISPLAY 'fine' END-CALL\n\
        CALL 'Sub' ON EXCEPTION DISPLAY 'none' NOT ON EXCEPTION DISPLAY 'fine' END-CALL GOBACK.\nEND PROGRAM T.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. Sub.\nPROCEDURE DIVISION.\nDISPLAY 'in Sub'.\nEND PROGRAM Sub.\n";
    // The phrase belongs to the DISPLAY, or to the CALL.
    assert_eq!(outcome(two, Dialect::GnuCobol, b""), "none\nfine\nin Sub\n");
    assert_eq!(outcome(two, Dialect::Ibm, b""), "in Sub\nfine\nin Sub\nfine\n");
}

/// Relative files keep all of the area, and so do the records for SORT.
#[test]
fn areas_of_relative_files_and_sort() {
    let file = std::env::temp_dir().join(format!("cobaltite-gnucobol-{}-r", std::process::id()));
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT R ASSIGN TO '{}' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N STATUS S.\nSELECT W ASSIGN TO 'w'.\n\
        DATA DIVISION.\nFILE SECTION.\nFD R.\n01 R1 PIC X(2).\n01 R2 PIC X(4).\n\
        SD W.\n01 W1 PIC X(2).\n01 W2 PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 9.\n\
        PROCEDURE DIVISION.\nMAIN SECTION.\nOPEN OUTPUT R MOVE 1 TO N MOVE 'qqqq' TO R2 MOVE 'aa' TO R1 WRITE R1 CLOSE R\n\
        OPEN I-O R MOVE 'wwww' TO R2 READ R DISPLAY R2 MOVE 'cccc' TO R2 REWRITE R2 DISPLAY S MOVE 'wwww' TO R2\n\
        READ R DISPLAY R2 CLOSE R\n\
        SORT W ASCENDING W1 INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP STOP RUN.\n\
        INP SECTION. MOVE 'pppp' TO W2 MOVE 'bb' TO W1 RELEASE W1.\n\
        OUTP SECTION. MOVE SPACES TO W2 RETURN W AT END DISPLAY 'no' END-RETURN DISPLAY W2\n\
        RETURN W AT END DISPLAY 'end' END-RETURN RETURN W AT END DISPLAY 'end' END-RETURN.\n",
        file.display()
    );
    let shown = outcome(&text, Dialect::GnuCobol, b"");
    let bytes = std::fs::read(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert_eq!(bytes, b"\x02\0\0\0\0\0\0\0cccc");
    assert_eq!(shown, "aaqq\n00\ncccc\nbbpp\nend\nend\n");
}

/// After CLOSE the declarative for the mode is still for the file. For IBM
/// there is none, so the program ends with an error.
#[test]
fn declaratives_of_closed_files() {
    let file = std::env::temp_dir().join(format!("cobaltite-gnucobol-{}-d", std::process::id()));
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT A ASSIGN TO '{}'.\nDATA DIVISION.\nFILE SECTION.\nFD A.\n01 AR PIC X(4).\nPROCEDURE DIVISION.\n\
        DECLARATIVES.\nDI SECTION. USE AFTER ERROR PROCEDURE ON INPUT. DISPLAY 'INPUT'.\n\
        DO1 SECTION. USE AFTER ERROR PROCEDURE ON OUTPUT. DISPLAY 'OUTPUT'.\nEND DECLARATIVES.\nMAIN SECTION.\n\
        OPEN OUTPUT A OPEN INPUT A WRITE AR FROM 'a' DISPLAY 'ON' CLOSE A CLOSE A.",
        file.display()
    );
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), "OUTPUT\nON\nOUTPUT\n");
    assert_eq!(outcome(&text, Dialect::Ibm, b""), format!("OUTPUT\nON\nclosing A ({}) failed with the status 42", file.display()));
    std::fs::remove_file(&file).unwrap();
}

/// SORT leaves out files which it cannot open. For IBM that is an error.
#[test]
fn sorting_without_files() {
    let file = std::env::temp_dir().join(format!("cobaltite-gnucobol-{}-s", std::process::id()));
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT A ASSIGN TO '{0}'.\nSELECT B ASSIGN TO '{0}.none' STATUS S.\nSELECT C ASSIGN TO '{0}.none/c'.\nSELECT W ASSIGN TO 'w'.\n\
        DATA DIVISION.\nFILE SECTION.\nFD A.\n01 AR PIC X.\nFD B.\n01 BR PIC X.\nFD C.\n01 CR PIC X.\nSD W.\n01 WR PIC X.\n\
        WORKING-STORAGE SECTION.\n01 S PIC XX VALUE '--'.\n01 U. 02 T PIC X OCCURS 2 VALUE 'a'.\n\
        PROCEDURE DIVISION.\nMAIN SECTION.\n\
        OPEN OUTPUT A WRITE AR FROM 'b' WRITE AR FROM 'a' CLOSE A MOVE 5 TO SORT-RETURN SORT T ASCENDING DISPLAY SORT-RETURN\n\
        SORT W ASCENDING WR USING A OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN\n\
        SORT W ASCENDING WR USING B A OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN S\n\
        SORT W ASCENDING WR USING A GIVING C A DISPLAY SORT-RETURN\n\
        SORT W ASCENDING WR INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN STOP RUN.\n\
        INP SECTION. MOVE 16 TO SORT-RETURN RELEASE WR FROM 'x' RELEASE WR FROM 'y'.\n\
        OUTP SECTION. PERFORM 2 TIMES RETURN W AT END CONTINUE NOT AT END DISPLAY WR END-RETURN END-PERFORM DISPLAY SORT-RETURN.\n",
        file.display()
    );
    let expected = "+000000005\na\nb\n+000000000\n+000000000\na\nb\n+000000016\n+000000016--\n+000000016\nx\ny\n+000000016\n+000000016\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), expected);
    assert_eq!(std::fs::read(&file).unwrap(), b"ab");
    let expected = "+0005\na\nb\n+0005\n+0000\nopening B for SORT failed with the status 35";
    assert_eq!(outcome(&text, Dialect::Ibm, b""), expected);
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-gnucobol-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = |name: &str| format!("{}/{name}", folder.display()).replace('\\', "/");
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT A ASSIGN TO PLACE STATUS S.\nSELECT B ASSIGN TO '{}' STATUS S.\nSELECT C ASSIGN TO '{}' STATUS S.\n\
        SELECT D ASSIGN TO '{}' STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
        FD A RECORD VARYING FROM 2 TO 4 DEPENDING ON L.\n01 AR PIC X(4).\nFD B.\n01 BR PIC X(3).\nFD C.\n01 CR PIC X(2).\n\
        FD D RECORD VARYING FROM 1 TO 2.\n01 DR PIC X(2).\n\
        WORKING-STORAGE SECTION.\n01 S PIC XX. 01 L PIC 9. 01 PLACE PIC X(200) VALUE '{}'.\nPROCEDURE DIVISION.\n\
        OPEN OUTPUT A MOVE 'abcd' TO AR MOVE 3 TO L WRITE AR MOVE 9 TO L WRITE AR MOVE 1 TO L WRITE AR DISPLAY S CLOSE A\n\
        OPEN INPUT A MOVE 'zzzz' TO AR READ A DISPLAY AR L READ A DISPLAY AR L CLOSE A\n\
        OPEN INPUT D DISPLAY S\n\
        OPEN OUTPUT C WRITE CR FROM 'aa' WRITE CR FROM 'bb' AFTER 1 WRITE CR FROM 'cc' CLOSE C\n\
        MOVE 'zzz' TO BR OPEN INPUT B READ B READ B READ B DISPLAY S BR.\n",
        path("c"), path("c"), path("a"), path("a")
    );
    let shown = outcome(&text, Dialect::GnuCobol, b"");
    let bytes = |name: &str| std::fs::read(folder.join(name)).unwrap();
    let (a, c) = (bytes("a"), bytes("c"));
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(a, b"\0\x03\0\0abc\0\x04\0\0abcd");
    assert_eq!(c, b"aa\nbbcc\n");
    // "aa\n", "bbc", and "c\n" with what was in its place before.
    assert_eq!(shown, "44\nabcz3\nabcd4\n39\n00c\nc\n");
}
