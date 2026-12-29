//! The RELATIVE KEY after READ NEXT or PREVIOUS came to a locked record (9/068): whether it has the number of that record no page tells (HRLHLHPDFB03),
//! the point UFI037. The program goes on, and the first statement which uses the item is refused before it does anything.
//!
//! The programs are run by cases.rs, in the interpreter and in Java, and by apps/cobaltite-cli/tests/compile.rs, compiled. `@/` stands for the folder.

pub struct Case {
    pub name: &'static str,
    /// The first program starts the run.
    pub source: String,
    /// What is displayed by default, before the refusal if there is one.
    pub before: &'static str,
    /// How the refusal starts; empty if nothing is refused.
    pub refusal: String,
    /// What is displayed with UFI037=unguaranteed: the item stays as it was.
    pub all: &'static str,
    /// The description of the input, for a program which needs one.
    #[allow(dead_code)]
    pub input: &'static str,
}

/// The records 01one, 02two and 03six.
const MADE: &str = "OPEN OUTPUT F MOVE 1 TO FN MOVE '01one' TO FR WRITE FR MOVE 2 TO FN MOVE '02two' TO FR WRITE FR MOVE 3 TO FN MOVE '03six' TO FR WRITE FR CLOSE F";

const KEYS: &str = "01 KEYS.\n 02 HEAD PIC 9(4) VALUE 7.\n 02 GN PIC 9(4) VALUE 3.\n 02 BESIDE PIC X(4) VALUE 'besi'.\n";

/// F and G are open I-O on one path, F has locked the record 1, the RELATIVE KEY of G is 3, and READ NEXT of G comes to the record 1. Then `then`.
/// `~` displays the status. H is another file, which is not open.
fn program(then: &str) -> String {
    let procedure = format!("{MADE} OPEN I-O F OPEN I-O G MOVE 1 TO FN READ F READ G NEXT ~ {then}").replace('~', "PERFORM TELL");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
         SELECT F ASSIGN TO '@/there' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY FN LOCK MODE IS AUTOMATIC FILE STATUS S.\n    \
         SELECT G ASSIGN TO '@/there' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY GN LOCK MODE IS MANUAL FILE STATUS S.\n    \
         SELECT H ASSIGN TO '@/other' ORGANIZATION SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\n\
         FD F.\n01 FR PIC X(5).\nFD G.\n01 GR PIC X(5).\nFD H.\n01 HR PIC X(5).\nWORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n01 FN PIC 9(4).\n01 N PIC 9(4).\n\
         01 T-ALL PIC X(9) VALUE 'abcdefghi'.\n01 T-EACH REDEFINES T-ALL.\n 02 TE PIC X OCCURS 9.\n01 W PIC X(5) VALUE 'empty'.\n01 PTR USAGE POINTER.\n\
         01 COPIED.\n 02 CH PIC 9(4).\n 02 CN PIC 9(4).\n 02 CB PIC X(4).\n{KEYS}PROCEDURE DIVISION.\n    {procedure}\n    STOP RUN.\nTELL.\n    \
         EVALUATE TRUE\n        WHEN S1 = '9' AND S2 = X'44' DISPLAY '9/068'\n        WHEN OTHER DISPLAY S\n    END-EVALUATE.\n"
    )
}

/// [`program`] and the programs which it calls: U displays 4 characters, V tells that a number BY VALUE is 3.
fn calling(then: &str) -> String {
    let called = |name: &str, item: &str, by: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P {item}.\nPROCEDURE DIVISION USING {by}P.\n    DISPLAY P\n    GOBACK.\nEND PROGRAM {name}.\n")
    };
    format!("{}END PROGRAM T.\n{}{}", program(then), called("U", "PIC X(4)", ""), called("V", "PIC 9(9) COMP-5", "BY VALUE ").replace("DISPLAY P", "IF P = 3 DISPLAY 'THREE' END-IF"))
}

fn used(item: &str) -> String {
    format!("not supported: {item} is used, but READ NEXT or PREVIOUS of the file G came to a locked record (9/068), and no page tells whether its RELATIVE KEY has the number of that record (UFI037 ")
}

/// The refusal of the READ itself, where the uses of the item are not followed.
fn at_the_read() -> String {
    "not supported: READ NEXT or PREVIOUS of the file G, whose next record another file of the run unit has locked, as its RELATIVE KEY has another number (UFI037 ".to_string()
}

fn refused(name: &'static str, source: String, item: &str, before: &'static str, all: &'static str) -> Case {
    Case { name, source, before, refusal: used(item), all, input: "" }
}

fn goes_on(name: &'static str, source: String, all: &'static str) -> Case {
    Case { name, source, before: all, refusal: String::new(), all, input: "" }
}

/// The READ itself is refused.
fn read(name: &'static str, source: String, all: &'static str) -> Case {
    Case { name, source, before: "", refusal: at_the_read(), all, input: "" }
}

/// The key has the name GNX too, as characters.
fn as_characters(source: String) -> String {
    source.replace(" 02 BESIDE", " 02 GNX REDEFINES GN PIC X(4).\n 02 BESIDE")
}

/// Statements which use the item.
pub fn statements() -> Vec<Case> {
    let gn = |name, then: &str, all| refused(name, program(then), "GN", "9/068", all);
    vec![
        gn("move", "MOVE GN TO N DISPLAY N", "9/068 0003"),
        gn("if", "IF GN = 3 DISPLAY 'EQUAL' END-IF", "9/068 EQUAL"),
        gn("evaluate", "EVALUATE GN WHEN 1 DISPLAY 'ONE' WHEN 3 DISPLAY 'THREE' WHEN OTHER DISPLAY 'OTHER' END-EVALUATE", "9/068 THREE"),
        gn("compute", "COMPUTE N = GN + 1 DISPLAY N", "9/068 0004"),
        gn("add", "ADD 1 TO GN DISPLAY GN", "9/068 0004"),
        gn("display", "DISPLAY 'D' GN", "9/068 D0003"),
        gn("string", "STRING GN DELIMITED BY SIZE 'x' DELIMITED BY SIZE INTO W DISPLAY W", "9/068 0003x"),
        gn("varying", "PERFORM VARYING N FROM 1 BY 1 UNTIL N > GN CONTINUE END-PERFORM DISPLAY N", "9/068 0004"),
        gn("times", "PERFORM GN TIMES DISPLAY 'T' END-PERFORM", "9/068 T T T"),
        gn("subscript", "DISPLAY TE(GN)", "9/068 c"),
        gn("reference-modification", "DISPLAY T-ALL(GN:1)", "9/068 c"),
        gn("function", "COMPUTE N = FUNCTION MAX(GN 2) DISPLAY N", "9/068 0003"),
        // The key is used only if a record was read, after that.
        gn("into-of-another-file", "READ F NEXT INTO TE(GN) DISPLAY T-ALL", "9/068 ab0defghi"),
        goes_on("into-at-the-end", program("READ F NEXT READ F NEXT READ F NEXT INTO TE(GN) ~"), "9/068 10"),
        // A MOVE of the group is a use of the item, but not one which takes only what is before it: "excess characters on the right are truncated".
        refused("group-move", program("MOVE KEYS TO COPIED DISPLAY CB DISPLAY CN"), "KEYS", "9/068", "9/068 besi 0003"),
        goes_on("group-move-before-it", program("MOVE KEYS TO CH DISPLAY CH"), "9/068 0007"),
        refused("group", program("DISPLAY KEYS"), "KEYS", "9/068", "9/068 00070003besi"),
        gn("twice", "READ G NEXT ~ DISPLAY GN", "9/068 9/068 0003").after("9/068 9/068"),
        // STRING leaves what it does not fill, and reads the POINTER, as UNSTRING does.
        refused("string-into", as_characters(program("STRING '12' DELIMITED BY SIZE INTO GNX DISPLAY GN")), "GNX", "9/068", "9/068 1203"),
        gn("string-pointer", "STRING '12' DELIMITED BY SIZE INTO W POINTER GN DISPLAY GN", "9/068 0005"),
        gn("unstring-pointer", "MOVE '12,34' TO W UNSTRING W DELIMITED BY ',' INTO N POINTER GN DISPLAY GN", "9/068 0004"),
        // A statement which puts nothing there leaves the doubt: a size error, and UNSTRING without characters for the item.
        gn("size-error", "COMPUTE GN = 99999 ON SIZE ERROR DISPLAY 'S' END-COMPUTE DISPLAY GN", "9/068 S 0003").after("9/068 S"),
        gn("zero-divide", "MOVE 0 TO N DIVIDE 5 BY N GIVING GN ON SIZE ERROR DISPLAY 'S' END-DIVIDE DISPLAY GN", "9/068 S 0003").after("9/068 S"),
        gn("remainder", "DIVIDE 99999 BY 1 GIVING N REMAINDER GN ON SIZE ERROR DISPLAY 'S' END-DIVIDE DISPLAY GN", "9/068 S 0003").after("9/068 S"),
        gn("unstring-not-filled", "MOVE '12' TO W UNSTRING W(1:2) DELIMITED BY ',' INTO N GN DISPLAY 'U' DISPLAY GN", "9/068 U 0003").after("9/068 U"),
    ]
}

/// Statements for files which use it.
pub fn files() -> Vec<Case> {
    let gn = |name, then: &str, all| refused(name, program(then), "GN", "9/068", all);
    let with_h = |clause: &str, then: &str| program(then).replace("FD H.", &format!("FD H {clause}."));
    let sequential = |then: &str| program(then).replace("ACCESS DYNAMIC RELATIVE KEY GN", "ACCESS SEQUENTIAL RELATIVE KEY GN");
    vec![
        gn("read-by-key", "READ G ~", "9/068 00"),
        gn("start", "START G ~", "9/068 00"),
        gn("rewrite", "MOVE '03new' TO GR REWRITE GR ~", "9/068 00"),
        gn("delete", "DELETE G ~", "9/068 00"),
        gn("write", "MOVE '03new' TO GR WRITE GR ~", "9/068 22"),
        // With sequential access they do not look at the item: there is no record which was read (HRLHLHPDF80B, HRLHLHPDFB07).
        goes_on("sequential", sequential("REWRITE GR ~ DELETE G ~"), "9/068 43 43"),
        gn("advancing", "OPEN OUTPUT H WRITE HR FROM 'x' AFTER ADVANCING GN LINES DISPLAY 'W'", "9/068 W"),
        gn("write-from", "OPEN OUTPUT H WRITE HR FROM GN DISPLAY 'W'", "9/068 W"),
        refused("depending-on", with_h("RECORD IS VARYING IN SIZE FROM 1 TO 5 DEPENDING ON GN", "OPEN OUTPUT H MOVE 'abcde' TO HR WRITE HR DISPLAY 'W'"), "GN", "9/068", "9/068 W"),
        refused("linage", with_h("LINAGE IS GN LINES", "OPEN OUTPUT H DISPLAY 'O'"), "GN", "9/068", "9/068 O"),
        // The name of the file, which is not there.
        refused("assign", as_characters(program("OPEN INPUT H DISPLAY 'O'")).replace("SELECT H ASSIGN TO '@/other'", "SELECT OPTIONAL H ASSIGN TO GNX"), "GNX", "9/068", "9/068 O"),
    ]
}

/// What a CALL passes.
pub fn calls() -> Vec<Case> {
    let binary = |then: &str| calling(then).replace("02 GN PIC 9(4) VALUE 3.", "02 GN PIC 9(9) COMP-5 VALUE 3.").replace("02 CN PIC 9(4).", "02 CN PIC 9(9) COMP-5.");
    let gn = |name, source, all| refused(name, source, "GN", "9/068", all);
    let gives_eight = "IDENTIFICATION DIVISION.\nPROGRAM-ID. R.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9(4).\nPROCEDURE DIVISION RETURNING P.\n    MOVE 8 TO P\n    GOBACK.\nEND PROGRAM R.\n";
    // T is called again after CANCEL. Its item has its VALUE then.
    let main = |cancel: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CALL 'T'\n    {cancel}\n    CALL 'T'\n    STOP RUN.\nEND PROGRAM M.\n")
            + &program("").replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\n    DISPLAY GN\n").replace("STOP RUN", "GOBACK")
            + "END PROGRAM T.\n"
    };
    vec![
        gn("by-reference", calling("CALL 'U' USING GN"), "9/068 0003"),
        gn("by-content", calling("CALL 'U' USING BY CONTENT GN"), "9/068 0003"),
        gn("by-value", binary("CALL 'V' USING BY VALUE GN"), "9/068 THREE"),
        // The program called can reach what comes after its argument in the same record, but not what is before it.
        gn("before-it", calling("CALL 'U' USING HEAD"), "9/068 0007"),
        goes_on("after-it", calling("CALL 'U' USING BESIDE"), "9/068 besi"),
        // RETURNING puts nothing there if the program is not found.
        gn("returning-not-found", program("CALL 'NOPE' RETURNING GN ON EXCEPTION DISPLAY 'E' DISPLAY GN END-CALL"), "9/068 E 0003").after("9/068 E"),
        goes_on("returning", format!("{}END PROGRAM T.\n{gives_eight}", program("CALL 'R' RETURNING GN DISPLAY GN")), "9/068 0008"),
        goes_on("cancel", main("CANCEL 'T'"), "0003 9/068 0003 9/068"),
    ]
}

/// What does not use the item, or puts something into it before.
pub fn without_use() -> Vec<Case> {
    let on = |name, then: &str, all| goes_on(name, program(then), all);
    vec![
        on("never", "DISPLAY 'ON'", "9/068 ON"),
        on("until-free", "READ G NEXT ~ UNLOCK F READ G NEXT ~ DISPLAY GN DISPLAY GR", "9/068 9/068 00 0001 01one"),
        on("into-after-the-number", "UNLOCK F READ G NEXT INTO TE(GN) ~ DISPLAY T-ALL", "9/068 00 0bcdefghi"),
        on("others", "IF BESIDE = 'besi' DISPLAY 'B' END-IF IF S1 = '9' DISPLAY 'S' END-IF DISPLAY HEAD", "9/068 B S 0007"),
        on("moved", "MOVE 2 TO GN READ G ~ DISPLAY GN", "9/068 00 0002"),
        on("computed", "COMPUTE GN = FN + 1 DISPLAY GN", "9/068 0002"),
        on("computed-without-size-error", "COMPUTE GN = FN + 1 ON SIZE ERROR DISPLAY 'S' END-COMPUTE DISPLAY GN", "9/068 0002"),
        on("initialized", "INITIALIZE KEYS DISPLAY GN", "9/068 0000"),
        on("unstring", "MOVE '12,34' TO W UNSTRING W DELIMITED BY ',' INTO N GN DISPLAY GN", "9/068 0034"),
        on("unstring-count", "MOVE '12' TO W UNSTRING W(1:2) DELIMITED BY ',' INTO N COUNT IN GN DISPLAY GN", "9/068 0002"),
        goes_on("unstring-delimiter", as_characters(program("MOVE '12,34' TO W UNSTRING W DELIMITED BY ',' INTO N DELIMITER IN GNX DISPLAY GNX")), "9/068 ,"),
        on("accepted", "ACCEPT GN FROM DAY-OF-WEEK IF GN > 0 DISPLAY 'DAY' END-IF", "9/068 DAY"),
        // WRITE with sequential access gives it the number of the record (HRLHLHPDFC0E).
        goes_on("written", program("CLOSE F G OPEN EXTEND G ~ MOVE '04new' TO GR WRITE GR ~ DISPLAY GN").replace("ACCESS DYNAMIC RELATIVE KEY GN", "ACCESS SEQUENTIAL RELATIVE KEY GN"), "9/068 00 00 0004"),
        // Both answers are the same.
        goes_on("same-number", program("DISPLAY GN").replace("OPEN I-O G", "OPEN I-O G MOVE 1 TO GN"), "9/068 0001"),
    ]
}

/// The READ is refused where the uses of the item are not followed: another program or a pointer can reach it, it is not the same in each call,
/// the record of a file has it, or the program has a statement whose uses are told only when it is executed, although none is reached here.
pub fn not_followed() -> Vec<Case> {
    let unreached = |statement: &str| program(&format!("DISPLAY 'ON' IF HEAD = 0 {statement} END-IF"));
    let in_linkage = "LINKAGE SECTION.\n01 KEYS.\n 02 HEAD PIC 9(4).\n 02 GN PIC 9(4).\n 02 BESIDE PIC X(4).\n";
    let passing = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X(12) VALUE '00070003besi'.\nPROCEDURE DIVISION.\n    CALL 'T' USING K\n    STOP RUN.\nEND PROGRAM M.\n";
    let with_keys = |keys: &str| program("DISPLAY 'ON'").replace(KEYS, keys);
    let external = "01 KEYS EXTERNAL.\n 02 HEAD PIC 9(4).\n 02 GN PIC 9(4).\n 02 BESIDE PIC X(4).\n";
    let keeping = "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PTR USAGE POINTER.\nLINKAGE SECTION.\n01 P PIC X(4).\n\
        PROCEDURE DIVISION USING P.\n    SET PTR TO ADDRESS OF P\n    GOBACK.\nEND PROGRAM A.\n";
    let in_a_record = with_keys(&KEYS.replace(" GN ", " UNUSED ")).replace("01 HR PIC X(5).", "01 HR.\n 02 GN PIC 9(4).\n 02 HX PIC X.").replace("OPEN I-O G", "OPEN I-O G MOVE 3 TO GN");
    vec![
        read("global", with_keys(&KEYS.replace("01 KEYS.", "01 KEYS GLOBAL.")), "9/068 ON"),
        read("external", with_keys(external).replace("OPEN I-O G", "OPEN I-O G MOVE 3 TO GN"), "9/068 ON"),
        read("local-storage", with_keys(&format!("LOCAL-STORAGE SECTION.\n{KEYS}")), "9/068 ON"),
        read("address", program("DISPLAY 'ON' SET PTR TO ADDRESS OF KEYS"), "9/068 ON"),
        read("address-kept", format!("{}END PROGRAM T.\n{keeping}", program("DISPLAY 'ON' CALL 'A' USING GN")), "9/068 ON"),
        read("record", in_a_record, "9/068 ON"),
        read("linkage", passing.to_string() + &with_keys(in_linkage).replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING KEYS.").replace("STOP RUN", "GOBACK") + "END PROGRAM T.\n", "9/068 ON"),
        // The second CALL passes nothing, and U has the item of the first one (HRCDRHCDIR6S).
        read("sticky-linkage", "$SET STICKY-LINKAGE\"2\"\n".to_string() + &calling("CALL 'U'").replace("OPEN I-O G", "OPEN I-O G CALL 'U' USING GN"), "0003 9/068 0003").after("0003"),
        read("invoke", unreached("INVOKE O 'x'").replace("01 PTR ", "01 O OBJECT REFERENCE.\n01 PTR "), "9/068 ON"),
        read("xml-generate", unreached("XML GENERATE T-ALL FROM COPIED"), "9/068 ON"),
        read("json-generate", unreached("JSON GENERATE T-ALL FROM COPIED"), "9/068 ON"),
    ]
}

/// The same, not for Java, which refuses such a program: a statement for the screen, XML PARSE, EXEC CICS, EXEC DLI, and a program which is called again before it
/// came back and has passed the item, whose caller reads it then.
/// Java leaves out USE FOR DEBUGGING, the last one, and has nothing to refuse there.
#[allow(dead_code)]
pub fn not_followed_nor_in_java() -> Vec<Case> {
    let debugging = program("DISPLAY 'ON'")
        .replace("ENVIRONMENT DIVISION.\n", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X WITH DEBUGGING MODE.\n")
        .replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\nDECLARATIVES.\nDBG-S SECTION.\n    USE FOR DEBUGGING ON OTHERS-P.\nDBG-P.\n    DISPLAY 'DBG'.\nEND DECLARATIVES.\nMAIN-S SECTION.\nMAIN-P.\n")
        + "OTHERS-P.\n    CONTINUE.\n";
    let unreached = |statement: &str| program(&format!("DISPLAY 'ON' IF HEAD = 0 {statement} END-IF"));
    let again = calling("DISPLAY 'ON'")
        .replace("PROCEDURE DIVISION.\n", "LOCAL-STORAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION.\n    IF W = 'empty' MOVE 'again' TO W CALL 'U' USING GN STOP RUN END-IF\n")
        .replacen("STOP RUN.", "GOBACK.", 1)
        .replacen("    DISPLAY P\n", "    CALL 'T'\n    DISPLAY P\n", 1);
    vec![
        read("screen", unreached("DISPLAY GN AT 0101"), "9/068 ON"),
        read("xml-parse", unreached("XML PARSE T-ALL PROCESSING PROCEDURE TELL"), "9/068 ON"),
        read("called-again", again, "9/068 ON 0003"),
        read("cics", unreached("EXEC CICS SYNCPOINT END-EXEC"), "9/068 ON").with("format = 1\nother-files = 'environment'\n[cics]\ntransaction = 'ABCD'\n"),
        read("dli", unreached("EXEC DLI TERM END-EXEC"), "9/068 ON").with("format = 1\nother-files = 'environment'\n[ims]\n"),
        read("debugging", debugging, "9/068 ON"),
    ]
}

/// The key as a host variable: an input one is used, an output one gets its number. In the interpreter and in Java they are in sql/cases.rs.
#[allow(dead_code)]
pub fn host_variables() -> Vec<Case> {
    let binary = |then: &str| program(then).replace("02 GN PIC 9(4) VALUE 3.", "02 GN PIC S9(9) COMP VALUE 3.");
    vec![
        refused("sql-input", binary("EXEC SQL INSERT INTO T VALUES (:GN) END-EXEC DISPLAY 'ON'"), "GN", "9/068", "9/068 ON").with("format = 1\nother-files = 'environment'\nother-sql = { sqlcode = 0 }\n"),
        goes_on("sql-output", binary("EXEC SQL SELECT N INTO :GN FROM T END-EXEC IF GN = 5 DISPLAY 'FIVE' END-IF"), "9/068 FIVE")
            .with("format = 1\nother-files = 'environment'\n[[sql]]\nstatement = \"SELECT N ...\"\nrows = [[5]]\n"),
    ]
}

impl Case {
    /// With this displayed before the refusal.
    fn after(self, before: &'static str) -> Case {
        Case { before, ..self }
    }

    #[allow(dead_code)]
    fn with(self, input: &'static str) -> Case {
        Case { input, ..self }
    }
}
