//! Samples from the issues reported for the Java project
//! (<https://sourceforge.net/p/koopa/issues/>), by number.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use koopa_core::grammar::Grammars;
use koopa_core::trees::Tree;
use koopa_parser::{CobolParser, ParseResults, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Rc<Grammars> = Rc::new(koopa_grammars::build_grammars().0);
}

fn parse(source: &str, config: ParserConfig) -> ParseResults {
    GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source))
}

fn free(source: &str) -> ParseResults {
    parse(source, ParserConfig { format: SourceFormat::FREE, ..Default::default() })
}

/// Text which was skipped, as it did not fit the grammar.
fn skipped(tree: &Rc<Tree>, out: &mut Vec<String>) {
    if (tree.is_water() || tree.is_node_named("unknown") || tree.is_node_named("water"))
        && !tree.parent().is_some_and(|p| p.is_node_named("displayObject"))
        && !tree.program_text().trim().is_empty() {
        out.push(tree.program_text().trim().to_string());
        return;
    }
    if tree.is_node_named("execSQLStatement") {
        return; // Not all of SQL is supported.
    }
    for c in tree.children() {
        skipped(&c, out);
    }
}

/// What is wrong with the results, if anything.
fn complaints(r: &ParseResults) -> Vec<String> {
    let mut out: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    if !r.valid {
        out.push("not valid".into());
    }
    if let Some(t) = &r.tree {
        let mut s = Vec::new();
        skipped(t, &mut s);
        out.extend(s.iter().map(|s| format!("skipped: {s}")));
    }
    out
}

fn data(entries: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{entries}\nPROCEDURE DIVISION.\nP.\n    STOP RUN.\n")
}

fn code(statements: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    {statements}\n    .\nQ.\n    STOP RUN.\n")
}

/// Checks that each sample gets parsed completely.
fn all_fine(samples: impl IntoIterator<Item = (u32, String)>) {
    let mut bad = Vec::new();
    for (issue, source) in samples {
        let c = complaints(&free(&source));
        if !c.is_empty() {
            bad.push(format!("#{issue}: {source}\n    {}", c.join("\n    ")));
        }
    }
    assert!(bad.is_empty(), "{} samples failed\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn data_descriptions() {
    all_fine(
        [
            (14, "01 filler pic x(01).\n 88 weirdo value '1', 'A' 'U',."),
            (12, "78 CRLF value x'0D0A'.\n01 a pic x(30) value \"Resident Address\" & CRLF."),
            (22, "01 a usage binary-char.\n01 b usage binary-short unsigned.\n01 c usage binary-long.\n01 d usage binary-double.\n01 e usage float-short.\n01 f usage float-long.\n01 g usage float-extended.\n01 h usage program-pointer.\n01 i usage signed-int.\n01 j usage unsigned-long.\n01 k pic x comp-x.\n01 l usage binary-c-long.\n01 m usage signed-short."),
            (22, "01 c constant as 5.\n01 t pic x occurs c times."),
            (22, "01 d pic x dynamic length."),
            (22, "01 d pic x dynamic length limit is 100."),
            (24, "01 var-4-1 pic x(01).\n 88 4-1 value '1'."),
            (37, "01 a pic x any length.\n01 b pic n(4).\n01 c pic 1(4)."),
            (47, "77 c pic x values 'A'.\n77 d pic x values are 'B'."),
            (53, "01 a PIC Z.ZZZ.ZZ9,99.\n01 b PIC zzz.zzz.zz9,99.\n01 c PIC ---.---.--9.\n01 d PIC 99999999.999.\n01 e PIC ZZZZZ9.99999.\n01 f                 PIC Z99.99."),
            (2, "77 OPTIONS PIC S9(9) BINARY."),
        ]
        .map(|(n, s)| (n, data(s))),
    );
}

#[test]
fn statements() {
    all_fine(
        [
            (2, "MOVE OPTIONS TO A MOVE A TO OPTIONS"),
            (1, "EXEC SQL SELECT MAXVALUE, START INTO :A FROM SYSIBM.SYSSEQUENCES WHERE NAME = :B END-EXEC"),
            (10, "WRITE myrec FROM something BEFORE num-item END-WRITE"),
            (10, "WRITE myrec FROM something AFTER 3 END-WRITE"),
            (12, "call staticWINAPI RegisterEventSource using by value 0 size 4 by reference EVENT-NAME & x\"00\" returning ws-event-handle end-call"),
            (13, "CALL 'sub' USING '123' OMITTED, OMITTED, '456' END-CALL"),
            (15, "EVALUATE TRUE WHEN 1 NOT >= 2 continue END-EVALUATE"),
            (15, "IF 1 NOT <= 2 CONTINUE END-IF IF 1 <> 2 CONTINUE END-IF"),
            (22, "READ f INTO a RETRY 3 TIMES WITH LOCK END-READ"),
            (22, "READ f RETRY FOR 5 SECONDS END-READ"),
            (22, "WRITE r RETRY FOREVER END-WRITE"),
            (22, "REWRITE r RETRY 2 TIMES WITH LOCK"),
            (22, "DELETE f RETRY 3 TIMES"),
            (22, "OPEN INPUT RETRY 3 TIMES f g OUTPUT h WITH LOCK"),
            (22, "OPEN INPUT SHARING WITH ALL OTHER RETRY FOREVER f"),
            (23, "READ f WITH LOCK READ f WITH NO LOCK WRITE r WITH LOCK REWRITE r WITH NO LOCK"),
            (23, "READ f ADVANCING ON LOCK"),
            (26, "WRITE EX-REC FROM 'TEST'END-WRITE CLOSE EXPORT"),
            (31, "IF CLA-ACCT = ('Z' OR 'A' OR 'B' OR 'C') CONTINUE END-IF"),
            (52, "XML GENERATE FWP05-DES-DATOS FROM mensaje COUNT IN W-CONTADOR WITH ENCODING W-ENCODING WITH XML-DECLARATION"),
            (57, "SET INXEX2 DOWN BY IDEN-1"),
            (60, "SET SW-1 TO ON"),
        ]
        .map(|(n, s)| (n, code(s))),
    );
}

/// The ACCEPT and DISPLAY statements of Micro Focus and ACUCOBOL-GT.
#[test]
fn accept_and_display() {
    let samples = [
        "ACCEPT a FROM ESCAPE KEY END-ACCEPT",
        "ACCEPT a AT 1234 END-ACCEPT",
        "ACCEPT a AT LINE 5 COLUMN 10 WITH HIGHLIGHT PROMPT AUTO",
        "ACCEPT a AT LINE NUMBER l COL NUMBER c WITH NO ECHO ON EXCEPTION k CONTINUE END-ACCEPT",
        "ACCEPT (5, 10) a WITH PROMPT",
        "ACCEPT a LINE 5 POSITION 10 PROMPT \"_\" ECHO",
        "ACCEPT a LINE 5 SIZE 10 CONVERT TAB BEEP BOLD UNDERLINED REVERSED BLINKING",
        "ACCEPT a LINE 1 COL 2 NO BEEP",
        "DISPLAY COLOR", // Used as a name.
        "DISPLAY a COLOR c",
        "ACCEPT a FROM CRT",
        "ACCEPT a WITH FOREGROUND-COLOR 2 BACKGROUND-COLOR 3",
        "ACCEPT a WITH FOREGROUND-COLOUR IS 2 SECURE",
        "ACCEPT a WITH UPDATE",
        "ACCEPT a WITH TIMEOUT 10",
        "ACCEPT a BEFORE TIME 100",
        "ACCEPT a CONTROL c-string",
        "ACCEPT a COLOR 5 ERASE EOL",
        "ACCEPT a WITH ZERO-FILL",
        "ACCEPT a WITH LEFT-JUSTIFY SPACE-FILL TRAILING-SIGN",
        "ACCEPT a FROM DATE YYYYMMDD",
        "ACCEPT a FROM DAY-OF-WEEK",
        "ACCEPT a FROM COMMAND-LINE",
        "ACCEPT a FROM ENVIRONMENT \"PATH\" ON EXCEPTION CONTINUE END-ACCEPT",
        "ACCEPT a FROM ENVIRONMENT-VALUE",
        "ACCEPT a FROM TERMINAL-INFO",
        "ACCEPT a FROM SYSTEM-INFO",
        "ACCEPT a FROM INPUT STATUS",
        "ACCEPT a FROM EXCEPTION STATUS",
        "ACCEPT a FROM LINE NUMBER",
        "ACCEPT a FROM USER NAME",
        "ACCEPT a FROM STANDARD OBJECT \"Application\"",
        "ACCEPT a FROM SCREEN LINE 1 COLUMN 1 SIZE 10",
        "ACCEPT a FROM WINDOW HANDLE",
        "ACCEPT OMITTED",
        "ACCEPT screen-1",
        "DISPLAY a AT 1234",
        "DISPLAY a AT LINE 5 COLUMN 10 WITH HIGHLIGHT",
        "DISPLAY a UPON CRT",
        "DISPLAY a b UPON CONSOLE WITH NO ADVANCING",
        "DISPLAY (1, 1) a",
        "DISPLAY (1, 1) ERASE",
        "DISPLAY a LINE 5 POSITION 10 ERASE",
        "DISPLAY a LINE 5 COLUMN 10 SIZE 20 BOLD REVERSE",
        "DISPLAY a AT 0101 WITH BLANK SCREEN",
        "DISPLAY a WITH FOREGROUND-COLOR 3 BACKGROUND-COLOR 1 BLINK",
        "DISPLAY 'x' WITH BELL",
        "DISPLAY SPACES UPON CRT",
        "DISPLAY a UPON ENVIRONMENT-NAME",
        "DISPLAY 'x' UPON ARGUMENT-NUMBER",
        "DISPLAY a UPON CRT-UNDER",
        "DISPLAY a UPON SYSERR",
        "DISPLAY OMITTED LINE 5 BLANK LINE",
        "DISPLAY OMITTED ERASE EOS",
        "DISPLAY LINE 3 COLUMN 4 'x'",
        "DISPLAY 'x' LOW",
        "DISPLAY 'x' HIGH BLINK BEEP",
        "DISPLAY a CONVERT",
        "DISPLAY a CONTROL c",
        "DISPLAY a WITH SIZE 10",
        "DISPLAY a MODE IS BLOCK",
        "DISPLAY WINDOW ERASE",
        "DISPLAY WINDOW LINE 5 COLUMN 5 LINES 10 SIZE 40 BOXED SHADOW TITLE \"x\" POP-UP AREA IS w",
        "DISPLAY BOX LINE 5 POSITION 5 LINES 10 SIZE 20",
        "DISPLAY LINE SIZE 80 LINE 3",
        "DISPLAY MESSAGE BOX \"Hello\" TITLE IS \"T\" TYPE IS 2 ICON IS 1 DEFAULT 2 GIVING r",
        "DISPLAY MESSAGE \"Hello\"",
        "DISPLAY STANDARD WINDOW LINES 25 SIZE 80 TITLE \"x\" HANDLE h",
        "DISPLAY INITIAL WINDOW LINES 25 SIZE 80",
        "DISPLAY INDEPENDENT WINDOW SCREEN LINE 5 HANDLE h",
        "DISPLAY FLOATING WINDOW LINES 25 SIZE 80 HANDLE h",
        "DISPLAY TOOL-BAR LINES 2 HANDLE h",
        "DISPLAY SCREEN SIZE 80",
    ];
    all_fine(samples.map(|s| (29, code(s))));
}

#[test]
fn program_structure() {
    all_fine([
        (25, "PROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    STOP RUN.\n".to_string()),
        (9, "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDECLARATIVES.\nDEC SECTION.\n  USE AFTER STANDARD ERROR PROCEDURE ON some-file.\n  move \"decl-cont\" to some-var\n  continue.\nEND DECLARATIVES.\nM SECTION.\nP.\n    STOP RUN.\n".to_string()),
        (30, "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n0020-0008.\n    PERFORM 0020-0008.\n    STOP RUN.\n".to_string()),
        (51, "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nA.\n  PERFORM COMMIT THRU COMMIT-EXIT PERFORM ROLLBACK THRU ROLLBACK-EXIT.\nCOMMIT.\n  EXEC SQL COMMIT END-EXEC.\nCOMMIT-EXIT.\n  EXIT.\nROLLBACK.\n  EXEC SQL ROLLBACK END-EXEC.\nROLLBACK-EXIT.\n  EXIT.\n".to_string()),
        (28, data("01 indexing-record.\n 05 splitkey pic x.").replace("STOP RUN.", "MOVE splitkey of indexing-record (1:1) TO splitkey IN indexing-record.")),
        (11, "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n>>D DISPLAY 'x'\n  >>d DISPLAY 'x'\n    STOP RUN.\n".to_string()),
        (11, ">>SOURCE FORMAT IS FREE\n>>D display 'x'\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP.\n    STOP RUN.\n".to_string()),
    ]);
}

/// The period at the end of the last sentence of a paragraph is required by
/// the standard, but compilers just warn if it is missing.
#[test]
fn issue_49_period_before_a_paragraph() {
    let r = free("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION USING SPL-COMMAREA.\n    EXEC SQL INCLUDE ABCDEFGH END-EXEC\n\n100-PROCESS.\n    CONTINUE\n100-EXIT.\n    EXIT.\n");
    assert_eq!(complaints(&r), Vec::<String>::new());
    let text = r.to_xml(false);
    assert_eq!(text.matches("<paragraphName>").count(), 2, "{text}");
}

#[test]
fn issue_7_comment_between_continued_lines() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n       P.\n           MOVE 'before                                                 \n      *\n      -    'after' TO some-var.\n           STOP RUN.\n";
    assert_eq!(complaints(&parse(source, ParserConfig::default())), Vec::<String>::new());
}

// -- copybooks ---------------------------------------------------------------

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let dir = std::env::temp_dir().join(format!("koopa-issues-{}-{}", name, std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (file, text) in files {
            std::fs::write(dir.join(file), text).unwrap();
        }
        Folder(dir)
    }

    fn parse(&self, source: &str) -> ParseResults {
        let config = ParserConfig {
            format: SourceFormat::FREE,
            preprocessing: true,
            copybook_paths: vec![self.path().to_path_buf()],
            ..Default::default()
        };
        parse(source, config)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn entries(r: &ParseResults) -> Vec<String> {
    fn walk(t: &Rc<Tree>, out: &mut Vec<String>) {
        if t.is_node_named("dataDescriptionEntry") {
            out.push(t.program_text().split_whitespace().collect::<Vec<_>>().join(" "));
        }
        t.children().iter().for_each(|c| walk(c, out));
    }
    let mut out = Vec::new();
    walk(r.tree.as_ref().unwrap(), &mut out);
    out
}

#[test]
fn issue_66_and_54_replacing() {
    let dir = Folder::new(
        "replacing",
        &[
            ("LEAD.CPY", "    05  WS-STACK-POINTER                  PIC 9(4).\n    05  X-WS-1 PIC X.\n"),
            ("TAGGED.CPY", "01 :L:-REC.\n   05 :L:-IMP PIC Z.ZZZ.ZZ9,99.\n   05 A-:L: PIC X(5).\n   05 :L:-B PIC X(5), VALUE 'a'.\n"),
            ("WORDS.CPY", "01 A-1 PIC X(1).\n01 FOO PIC 9(1)."),
        ],
    );
    let check = |copy: &str, want: &[&str]| {
        let r = dir.parse(&data(copy));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{copy}");
        assert_eq!(r.preprocessing_problems, Vec::<String>::new(), "{copy}");
        assert_eq!(entries(&r), want, "{copy}");
    };
    check(
        "01 G.\nCOPY LEAD REPLACING LEADING ==WS== BY ==LS==.",
        &["01 G.", "05 LS-STACK-POINTER PIC 9(4).", "05 X-WS-1 PIC X."],
    );
    check(
        "01 G.\nCOPY LEAD REPLACING LEADING ==WS-== BY ====.",
        &["01 G.", "05 STACK-POINTER PIC 9(4).", "05 X-WS-1 PIC X."],
    );
    check(
        "01 G.\nCOPY LEAD REPLACING TRAILING ==-POINTER== BY ==-PTR== ==9(4)== BY ==X(4)==.",
        &["01 G.", "05 WS-STACK-PTR PIC X(4).", "05 X-WS-1 PIC X."],
    );
    check(
        "COPY TAGGED REPLACING == :L: == BY == SDH2F ==.",
        &["01 SDH2F-REC.", "05 SDH2F-IMP PIC Z.ZZZ.ZZ9,99.", "05 A-SDH2F PIC X(5).", "05 SDH2F-B PIC X(5), VALUE 'a'."],
    );
    check("COPY WORDS REPLACING 1 BY 2 ==FOO PIC 9(1)== BY ==BAR==.", &["01 A-1 PIC X(2).", "01 BAR."]);
}

#[test]
fn issue_55_exec_sql_include() {
    let dir = Folder::new("sql", &[("TAB.CPY", "01 TAB-REC PIC X.\n")]);
    let r = dir.parse(&data("EXEC SQL INCLUDE TAB END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(entries(&r), ["01 TAB-REC PIC X."]);
}

#[test]
fn statements_which_can_not_be_handled_are_kept() {
    let dir = Folder::new("kept", &[("FOUND.CPY", "01 FOUND PIC X.\n")]);
    let r = dir.parse(&data("COPY MISSING. COPY FOUND."));
    assert_eq!(entries(&r), ["01 FOUND PIC X."]);
    assert_eq!(r.preprocessing_problems.len(), 1);
    assert!(r.tree.unwrap().program_text().contains("MISSING"));
}
