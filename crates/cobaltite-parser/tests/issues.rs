//! Samples from the issues reported for the Java project
//! (<https://sourceforge.net/p/koopa/issues/>), by number.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, Directives, ParseResults, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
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
        // Not `DISPLAY INDEPENDENT WINDOW SCREEN LINE 5 HANDLE h`: it parsed only with SCREEN taken as
        // a data item. SCREEN LINE goes with SCREEN COLUMN (syntax rule 20, p. 6-187 of the
        // ACUCOBOL-GT 8.1.3 Reference Manual), and format 12 (p. 6-183) is a gap of the grammar
        // (the known lines of diagrams/acucobol/acu6-183a.ebnf).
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

/// A USE which no rule takes, in DECLARATIVES: the parse ends, with the error. The section without
/// its header (`%at USE`) took nothing then, and `(declarativeSection)*` repeated it without end,
/// in every dialect. It was found with USE ... OBJECT of ACUCOBOL-GT (format 2, p. 6-374), which
/// the rules now take, and with INPUT and OUTPUT both, which RM/COBOL has (USE Statement, p. 198
/// of its Language Reference Manual); here reserved words in place of the file. Each parse has a time
/// limit, so that a parse without end fails the test.
#[test]
fn declaratives_with_a_use_which_does_not_parse() {
    for using in ["USE EXCEPTION SECTION.", "USE AFTER EXCEPTION PROCEDURE ON PROGRAM."] {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nDECLARATIVES.\nS1 SECTION.\n{using}\nEND DECLARATIVES.\n");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = free(&source);
            let _ = tx.send((r.valid, complaints(&r)));
        });
        let (valid, said) = match rx.recv_timeout(std::time::Duration::from_secs(60)) {
            Ok(r) => r,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => panic!("`{using}`: no end of the parse in 60 s"),
            Err(e) => panic!("`{using}`: the parse panicked ({e})"),
        };
        assert!(!valid, "`{using}`: {said:?}");
    }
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
        let dir = std::env::temp_dir().join(format!("cobaltite-issues-{}-{}", name, std::process::id()));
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

#[test]
fn recursive_copybooks_do_not_expand_forever() {
    let folder = Folder::new(
        "recursive",
        &[
            ("A.cpy", "01 X PIC X.\nCOPY B.\n"),
            ("B.cpy", "01 Y PIC X.\nCOPY a.\n"),
            ("S.cpy", "01 Z PIC X.\nEXEC SQL INCLUDE S END-EXEC.\n"),
        ],
    );
    let data = |text: &str| folder.parse(&format!("ID DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{text}\n"));
    // The same one again, but not within itself, is fine.
    for text in ["COPY A.\nCOPY A.", "EXEC SQL INCLUDE S END-EXEC."] {
        let r = data(text);
        assert!(!r.preprocessing_problems.is_empty(), "{text}");
        assert!(r.preprocessing_problems.iter().all(|p| p.starts_with("Recursive")), "{:?}", r.preprocessing_problems);
    }
}

/// Micro Focus and GnuCOBOL: the name of a file without quotes. With `BOOK.cbl` next to it
/// it has to be the one which is named, and not what is found for `BOOK`.
#[test]
fn names_of_copybooks_with_dots() {
    let folder = Folder::new("dots", &[("BOOK.cpy", "01 A PIC X.\n"), ("BOOK.cbl", "01 B PIC X.\n"), ("BOOK.v2.cpy", "01 C PIC X.\n"), ("BOOK.ID", "01 F PIC X.\n")]);
    for (copy, item) in [
        ("COPY BOOK.cpy.", 'A'),
        ("copy\n    BOOK.cpy.", 'A'),
        ("COPY BOOK.cbl.", 'B'),
        ("COPY BOOK.v2.cpy.", 'C'),
        ("COPY \"BOOK.cpy\".", 'A'),
        ("COPY BOOK.cpy REPLACING A BY E.", 'E'),
        ("COPY BOOK.cpy. COPY BOOK.cbl.", 'B'),
        // Extensions which are keywords.
        ("COPY BOOK.ID.", 'F'),
        ("COPY BOOK.ID. COPY BOOK.cbl.", 'B'),
    ] {
        let r = folder.parse(&format!(
            "ID DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{copy}\n01 D PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
        ));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{copy}");
        assert!(r.preprocessing_problems.is_empty(), "{copy}: {:?}", r.preprocessing_problems);
        assert!(entries(&r).iter().any(|e| e.contains(item)), "{copy}: {:?}", entries(&r));
        assert!(entries(&r).iter().any(|e| e.contains('D')), "{copy}: {:?}", entries(&r));
    }
}

/// Those of the NIST suite have clauses with a period after them.
#[test]
fn copybooks_with_clauses_of_paragraphs() {
    for text in ["DECIMAL-POINT IS COMMA.", "SW-1 IS S ON STATUS IS S-ON OFF STATUS IS S-OFF.", "SAME RECORD AREA FOR F, G."] {
        let dir = Folder::new("clauses", &[("CLAUSES.CPY", text)]);
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let parser = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap());
        let r = parser.parse_file(&dir.path().join("CLAUSES.CPY")).unwrap();
        assert_eq!(complaints(&r), Vec::<String>::new(), "{text}");
    }
}

/// ISO: the format set in a copybook ends with it.
#[test]
fn formats_of_copybooks_end_with_them() {
    let folder = Folder::new(
        "formats",
        &[
            ("FIXED.cpy", "       >>SOURCE FIXED\n       01 A PIC X.                                                      JUNK\n"),
            ("OUTER.cpy", "01 B PIC X.\nCOPY FIXED.\n01 C PIC X.\n"),
        ],
    );
    for copies in ["COPY FIXED.", "COPY OUTER.", "COPY OUTER.\nCOPY FIXED."] {
        let r = folder.parse(&format!(
            "ID DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{copies}\n01 D PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
        ));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{copies}");
        assert!(entries(&r).iter().any(|e| e.contains('D')), "{copies}: {:?}", entries(&r));
    }
}

/// Micro Focus: the format set in a copybook ends with it only with LOCALSOURCEFORMAT, which ACU
/// and DIALECT"ACU" set, and whose default is NOLOCALSOURCEFORMAT (GUID-7E443122).
#[test]
fn formats_of_copybooks_of_micro_focus() {
    let folder = Folder::new("mf-formats", &[("FREE.cpy", "      $SET SOURCEFORMAT\"FREE\"\n01 A PIC X.\n")]);
    let mf = cobaltite_parser::Dialect::from_name("MF");
    let parse_with = |before: &str, dialect| {
        let source = format!(
            "{before}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       \
             COPY FREE.\n01 D PIC X.\nPROCEDURE DIVISION.\nSTOP RUN.\n"
        );
        let config = ParserConfig {
            format: SourceFormat::FIXED,
            preprocessing: true,
            copybook_paths: vec![folder.path().to_path_buf()],
            dialect,
            ..Default::default()
        };
        let r = parse(&source, config);
        complaints(&r).is_empty() && entries(&r).iter().any(|e| e.contains('D'))
    };
    // Free format after the copybook.
    assert!(parse_with("", mf));
    assert!(parse_with("      $SET LOCALSOURCEFORMAT\n      $SET NOLOCALSOURCEFORMAT\n", mf));
    // Fixed format again.
    for before in ["      $SET LOCALSOURCEFORMAT\n", "      $SET LOCAL-SOURCEFORMAT\n", "      $SET DIALECT\"ACU\"\n", "      $SET ACU\n"] {
        assert!(!parse_with(before, mf), "{before}");
    }
    assert!(!parse_with("", None));
}

/// GnuCOBOL: a literal which is part of a word.
#[test]
fn literals_within_words_are_replaced() {
    let folder = Folder::new("before-names", &[("A.cpy", "01 WS-'XX' PIC X VALUE X\"41\".\n01 'XX'-WS PIC X.\n01 'yy-'WS PIC X.\n01 'YY-'WS-2 PIC X.\n")]);
    let r = folder.parse(
        "ID DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY A REPLACING 'XX' BY IN 'yy-' BY Z-.\nPROCEDURE DIVISION.\nSTOP RUN.\n",
    );
    assert_eq!(complaints(&r), Vec::<String>::new());
    let found = entries(&r).join(" ");
    for name in ["WS-IN", "IN-WS", "Z-WS", "Z-WS-2"] {
        assert!(found.contains(name), "{name}: {found}");
    }
}

/// A placeholder with only digits in parentheses after a hyphen, in a name which starts with one in colons (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68: the
/// hyphen belongs to the word which REPLACING makes; HRLHLHCOMP02 of Visual COBOL 11.0 has both kinds of placeholders).
#[test]
fn a_placeholder_of_digits_after_a_hyphen_hrlhlhcomp02() {
    let folder = Folder::new("digits-after-hyphen", &[("A.cpy", "01 :TAG:-X-(01)-Y PIC X.\n")]);
    let r = folder.parse(
        "ID DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY A REPLACING ==:TAG:== BY ==P== ==(01)== BY ==Q==.\nPROCEDURE DIVISION.\nSTOP RUN.\n",
    );
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(entries(&r), ["01 P-X-Q-Y PIC X."]);
}

/// `A-(B)-D` is a word with a placeholder only where COPY REPLACING or REPLACE has still to fill it in (HRLHLHCOMP02 and HRLHLHCOMP03 of Visual COBOL
/// 11.0): in a copybook by itself, and in a program with REPLACE which is not preprocessed. Else both hyphens are minus signs, as a word does not end
/// with one (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68). A parse again after a change tells the two apart as well.
#[test]
fn a_placeholder_in_parentheses_or_a_difference_hrlhlhcomp02() {
    let folder = Folder::new("placeholder-or-difference", &[("ONLY.cpy", "MOVE A-(B)-D TO C.\n")]);
    let program = |before: &str| format!("ID DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n{before}COMPUTE C = A-(B)-D.\nSTOP RUN.\n");
    let with = |preprocessing: bool| ParserConfig { format: SourceFormat::FREE, preprocessing, copybook_paths: vec![folder.path().to_path_buf()], ..Default::default() };
    let is_word = |r: &ParseResults| {
        assert_eq!(complaints(r), Vec::<String>::new());
        nodes(r, "identifier").iter().any(|n| n == "A-(B)-D")
    };
    let replace = "REPLACE ==Q== BY ==R==.\n";
    assert!(!is_word(&parse(&program(""), with(false))));
    assert!(!is_word(&parse(&program(""), with(true))));
    assert!(!is_word(&parse(&program(replace), with(true))));
    assert!(is_word(&parse(&program(replace), with(false))));
    // In EXEC SQL the word is no statement REPLACE: the function (SQL Language Reference 19, "REPLACE") and CREATE OR REPLACE.
    let in_sql = [
        "EXEC SQL SELECT REPLACE(A, 'x', 'y') INTO :C FROM T END-EXEC.\n",
        "EXEC SQL CREATE OR REPLACE PACKAGE P AS\n  FUNCTION TWICE(N NUMBER) RETURN NUMBER;\nEND P;\nEND-EXEC.\n",
    ];
    for sql in in_sql {
        assert!(!is_word(&parse(&program(sql), with(false))), "{sql}");
        assert!(is_word(&parse(&program(&format!("{sql}{replace}")), with(false))), "{sql}");
    }
    let copybook = GRAMMARS.with(|g| CobolParser::with_grammars(with(false), g.clone()).unwrap().parse_file(folder.path().join("ONLY.cpy")).unwrap());
    assert!(is_word(&copybook));

    let parser = GRAMMARS.with(|g| CobolParser::with_grammars(with(false), g.clone()).unwrap());
    let mut kept = cobaltite_parser::KeptParse::default();
    for before in ["", replace, ""] {
        assert_eq!(is_word(&parser.parse_again(None, &program(before), &mut kept)), !before.is_empty(), "{before}");
    }
}

/// The words which COPY REPLACING and REPLACE compare keep a hyphen at their end, as with cobc 3.2: `==WS-==` matches in `WS-(TAG)-X`, and `==A==`
/// does not match in `A-(B)`, as a hyphen is no separator there (HRLHLHCOMP02 and HRLHLHCOMP03 of Visual COBOL 11.0).
#[test]
fn replacing_compares_words_with_their_last_hyphen_hrlhlhcomp02() {
    let folder = Folder::new("last-hyphen", &[("NAMES.cpy", "01 WS-(TAG)-X PIC X.\n"), ("SUM.cpy", "COMPUTE C = A-(B).\n")]);
    let program = |data: &str, code: &str| format!("ID DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{code}\nSTOP RUN.\n");
    let of = |data: &str, code: &str| {
        let r = folder.parse(&program(data, code));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{data} {code}");
        r
    };
    let by = "==WS-== BY ==AB-== ==(TAG)== BY ==Q==.";
    assert_eq!(entries(&of(&format!("COPY NAMES REPLACING {by}"), "")), ["01 AB-Q-X PIC X."]);
    assert_eq!(entries(&of(&format!("REPLACE {by}\n01 WS-(TAG)-X PIC X."), "")), ["01 AB-Q-X PIC X."]);
    for code in ["COPY SUM REPLACING ==A== BY ==Z==.", "REPLACE ==A== BY ==Z==.\nCOMPUTE C = A-(B)."] {
        let names = nodes(&of("", code), "identifier");
        assert!(names.iter().any(|n| n == "A") && !names.iter().any(|n| n == "Z"), "{code}: {names:?}");
    }
}

/// The example of docs/using/input/README.md, "Placeholders which nothing filled in" (HRLHLHCOMP02 of Visual COBOL 11.0), in the guide of each
/// language; the copybook by itself is read as well.
#[test]
fn the_placeholder_of_the_user_guide_hrlhlhcomp02() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for guide in ["using/input/README.md", "zh/using/input/README.md", "ja/using/input/README.md"] {
        let text = std::fs::read_to_string(docs.join(guide)).unwrap();
        let part = text.split("<a id=\"placeholders\"></a>").nth(1).and_then(|t| t.split("<a id=").next()).unwrap();
        let copy = part.split("```cobol").nth(1).and_then(|t| t.split("```").next()).unwrap().trim();
        let entry = part.split('`').find(|t| t.starts_with("01 ")).unwrap();
        let folder = Folder::new("placeholder-guide", &[("REC.cpy", &format!("{entry}\n"))]);
        let r = folder.parse(&data(copy));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{guide}");
        assert_eq!(entries(&r), ["01 WS-A-X PIC X."], "{guide}");
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let alone = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(folder.path().join("REC.cpy")).unwrap());
        assert_eq!(complaints(&alone), Vec::<String>::new(), "{guide}");
        let advice = "(TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in, and nothing filled it in: check a source which others copy through a program which copies it";
        assert_eq!(cobaltite_core::placeholders::advice("(TAG)"), advice);
        assert!(part.contains(advice), "{guide}");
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

/// Micro Focus: the part of a name which REPLACING changes is enclosed in colons in the library
/// text (partial word replacement, HRLHLHCOMP02 of Visual COBOL 11.0, "The COPY Statement", and
/// "COPY (partial word replacement)", HRLHLHEXAM07). So a placeholder is a part of a word in a
/// paragraph name too, as `:TAG:-SQL-ERROR-00.`, and alone it stands for text which REPLACING puts
/// there, as `:CLAUSES:`.
#[test]
fn placeholder_paragraph_names() {
    let folder = Folder::new(
        "placeholder-paragraph",
        &[
            ("ERR00.CPY", "       :TAG:-SQL-ERROR-00.\n           DISPLAY 'X'.\n"),
            ("BODY.CPY", "       :CLAUSES:\n"),
        ],
    );
    for name in ["ERR00.CPY", "BODY.CPY"] {
        let config = ParserConfig { format: SourceFormat::FIXED, preprocessing: true, copybook_paths: vec![folder.path().to_path_buf()], ..Default::default() };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(folder.path().join(name)).unwrap());
        assert!(r.valid, "{name}: {:?}", r.errors);
        assert_eq!(r.preprocessing_problems, Vec::<String>::new(), "{name}");
        assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{name}: {:?}", nodes(&r, "unknown"));
    }
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n       :TAG:-FOO.\n           DISPLAY 'X'.\n";
    let r = parse(program, ParserConfig { format: SourceFormat::FIXED, ..Default::default() });
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "paragraphName"), [":TAG:-FOO"]);
}

const FEEDBACK: &str = "       01  (AX1090)-REC.\n           05  DZACAG1-(AX1090)-PGM  PIC X(8) VALUE 'DZACAG1'.\n           05  DZACAG1-AX1090-PGM    PIC X.\n";

/// Micro Focus, by "COPY (partial word replacement)" (HRLHLHEXAM07), the COPY statement (HRLHLHCOMP02:
/// a part of a name between parentheses or colons can be changed by REPLACING) and "Separators" in
/// its Language Reference (Visual COBOL 11.0):
/// parentheses and colons are separators, so `(TAG)` in `(TAG)-WEEK` is three text-words which
/// pseudo-text can match; a hyphen is not one, so `TAG-WEEK` is a single word, which `==TAG==`
/// does not match, and `LEADING ==TAG==` does.
#[test]
fn micro_focus_replaces_parts_of_words_between_separators() {
    use cobaltite_grammars::dialects::Platform;
    // The copybooks are in upper case, ".CPY": on Windows, where names match without case, the
    // default COPYEXT there takes them (HRCDRHCDIR27).
    let mf = Dialect { platform: Some(Platform::Windows), ..cobaltite_parser::Dialect::from_name("MF").unwrap() };
    let book = "01 (TAG).\n   05 (TAG)-WEEK PIC S99.\n   05 (TAG)-HOURS PIC S9(3) OCCURS 1 TO 52 TIMES DEPENDING ON (TAG)-WEEK OF (TAG).\n";
    let plain = "01 TAG.\n   05 TAG-WEEK PIC S99.\n   05 AB1234-NAME PIC X.\n";
    let dir = Folder::new("mf-partial", &[("PAYROLL.CPY", book), ("PLAIN.CPY", plain), ("CODED.CPY", "01 (AB1234)-NAME PIC X.\n01 X-(AB1234) PIC X.\n"), ("FEEDBACK.CPY", FEEDBACK)]);
    let check = |copy: &str, want: &[&str]| {
        let config = ParserConfig {
            format: SourceFormat::FREE,
            preprocessing: true,
            copybook_paths: vec![dir.path().to_path_buf()],
            dialect: Some(mf),
            ..Default::default()
        };
        let r = parse(&data(copy), config);
        assert_eq!(complaints(&r), Vec::<String>::new(), "{copy}");
        assert_eq!(r.preprocessing_problems, Vec::<String>::new(), "{copy}");
        assert_eq!(entries(&r), want, "{copy}");
    };
    let payroll = ["01 PAYROLL.", "05 PAYROLL-WEEK PIC S99.", "05 PAYROLL-HOURS PIC S9(3) OCCURS 1 TO 52 TIMES DEPENDING ON PAYROLL-WEEK OF PAYROLL."];
    check("COPY PAYROLL REPLACING ==(TAG)== BY ==PAYROLL==.", &payroll);
    check("COPY PLAIN REPLACING ==TAG== BY ==PAYROLL== ==AB1234== BY ==X== ==NAME== BY ==Y==.", &["01 PAYROLL.", "05 TAG-WEEK PIC S99.", "05 AB1234-NAME PIC X."]);
    check("COPY PLAIN REPLACING LEADING ==TAG== BY ==PAYROLL==.", &["01 PAYROLL.", "05 PAYROLL-WEEK PIC S99.", "05 AB1234-NAME PIC X."]);
    check("COPY CODED REPLACING ==(AB1234)== BY ==WS==.", &["01 WS-NAME PIC X.", "01 X-WS PIC X."]);
    // From a program in use: the part in the middle of a name, and a name with a digit before its
    // hyphen, which stays as it is.
    let feedback = ["01 YMOTO-REC.", "05 DZACAG1-YMOTO-PGM PIC X(8) VALUE 'DZACAG1'.", "05 DZACAG1-AX1090-PGM PIC X."];
    check("COPY FEEDBACK REPLACING ==(AX1090)== BY ==YMOTO==.", &feedback);
    // The same in fixed format, where the name gets longer.
    let config = ParserConfig {
        preprocessing: true,
        copybook_paths: vec![dir.path().to_path_buf()],
        dialect: Some(mf),
        ..Default::default()
    };
    let fixed = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY FEEDBACK REPLACING ==(AX1090)== BY ==YMOTO==.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let r = parse(fixed, config);
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(r.preprocessing_problems, Vec::<String>::new());
    assert_eq!(entries(&r), feedback);
}

/// A word continued after its hyphen (fixed form) is one text-word for REPLACING and REPLACE (T0480):
/// a hyphen is not a separator and a continued word joins its parts (ISO/IEC 1989:2002 8.3.1.1 and
/// 6.2.4, Micro Focus "COPY statement" HRLHLHCOMP02 and "COPY (partial word replacement)" HRLHLHEXAM07).
/// Since the tokenizer gives a hyphen before the end of a line its own token, pseudo-text matching
/// steps over the skipped end of line and indicator area: `==CONT-INUED==` matches the whole word,
/// `==CONT==` does not, and `LEADING ==CONT==` changes its first part.
#[test]
fn a_word_continued_after_its_hyphen_is_one_text_word_for_replacing() {
    use cobaltite_grammars::dialects::Platform;
    let mf = Dialect { platform: Some(Platform::Windows), ..cobaltite_parser::Dialect::from_name("MF").unwrap() };
    let book = "           05 CONT-\n      -    INUED PIC X.\n";
    let dir = Folder::new("continued-hyphen", &[("CONT.CPY", book)]);
    let program = |copy: &str, entries: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       {copy}\n\
             {entries}       01 G.\n       COPY CONT.\n       PROCEDURE DIVISION.\n           STOP RUN.\n"
        )
    };
    let check = |source: String, want: &[&str]| {
        let config = ParserConfig {
            format: SourceFormat::FIXED,
            preprocessing: true,
            copybook_paths: vec![dir.path().to_path_buf()],
            dialect: Some(mf),
            ..Default::default()
        };
        let r = parse(&source, config);
        assert_eq!(complaints(&r), Vec::<String>::new(), "{source}");
        assert_eq!(r.preprocessing_problems, Vec::<String>::new(), "{source}");
        let found: Vec<String> = entries(&r).iter().map(|e| e.split_whitespace().collect()).collect();
        assert_eq!(found, want, "{source}");
    };
    let copied = |replacing: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 G.\n\
             \x20      COPY CONT {replacing}.\n       PROCEDURE DIVISION.\n           STOP RUN.\n"
        )
    };
    // COPY REPLACING, the copybook in fixed form.
    check(copied("REPLACING ==CONT-INUED== BY ==Y=="), &["01G.", "05YPICX."]);
    check(copied("REPLACING ==CONT== BY ==X=="), &["01G.", "05CONT-INUEDPICX."]);
    check(copied("REPLACING ==INUED== BY ==X=="), &["01G.", "05CONT-INUEDPICX."]);
    check(copied("REPLACING LEADING ==CONT== BY ==X=="), &["01G.", "05X-INUEDPICX."]);
    check(copied("REPLACING TRAILING ==INUED== BY ==X=="), &["01G.", "05CONT-XPICX."]);
    // REPLACE, the word continued in the program itself.
    let replaced = |replace: &str| program(replace, "       01 H.\n           05 CONT-\n      -    INUED PIC X.\n");
    check(replaced("REPLACE ==CONT-INUED== BY ==Y==."), &["01H.", "05YPICX.", "01G.", "05YPICX."]);
    check(replaced("REPLACE ==CONT== BY ==X==."), &["01H.", "05CONT-INUEDPICX.", "01G.", "05CONT-INUEDPICX."]);
    check(replaced("REPLACE LEADING ==CONT== BY ==X==."), &["01H.", "05X-INUEDPICX.", "01G.", "05X-INUEDPICX."]);
}

/// IBM, by the COPY statement of the Enterprise COBOL 6.4 Language Reference (SC27-8713-03)
/// pp. 693-694: a dummy operand in colons, `:TAG:`, lets REPLACING change a part of a word, and
/// "parenthesis can also be used as delimiters, as in (TAG)" (Example 3). So `(TAG)-ERR-NO` with
/// `REPLACING ==(TAG)== BY ==X==` is `X-ERR-NO`, under the IBM dialect as under Micro Focus.
#[test]
fn ibm_replaces_parts_of_words_in_parentheses_lr_6_4_p_694() {
    let ibm = cobaltite_parser::Dialect::from_name("IBM").unwrap();
    let book = "       01 (TAG)-ERR-NO PIC 9(4).\n       01 (TAG)-ERR-MSG PIC X(30).\n";
    let colons = "       01 :TAG:.\n          02 :TAG:-WEEK PIC S99.\n          02 :TAG:-HOURS PIC S999 OCCURS 1 TO 52 TIMES\n             DEPENDING ON :TAG:-WEEK OF :TAG:.\n";
    let dir = Folder::new("ibm-partial", &[("ERRS.CPY", book), ("PAYLIB.CPY", colons)]);
    let check = |copy: &str, want: &[&str]| {
        let config = ParserConfig {
            format: SourceFormat::FREE,
            preprocessing: true,
            copybook_paths: vec![dir.path().to_path_buf()],
            dialect: Some(ibm),
            ..Default::default()
        };
        let r = parse(&data(copy), config);
        assert_eq!(complaints(&r), Vec::<String>::new(), "{copy}");
        assert_eq!(r.preprocessing_problems, Vec::<String>::new(), "{copy}");
        assert_eq!(entries(&r), want, "{copy}");
    };
    check("COPY ERRS REPLACING ==(TAG)== BY ==X==.", &["01 X-ERR-NO PIC 9(4).", "01 X-ERR-MSG PIC X(30)."]);
    // Example 3 of p. 694, with colons.
    check(
        "COPY PAYLIB REPLACING ==:TAG:== BY ==PAYROLL==.",
        &["01 PAYROLL.", "02 PAYROLL-WEEK PIC S99.", "02 PAYROLL-HOURS PIC S999 OCCURS 1 TO 52 TIMES DEPENDING ON PAYROLL-WEEK OF PAYROLL."],
    );
}

/// The order of the extensions of a copybook named without one, in the preprocessing. Micro
/// Focus tries those of COPYEXT in turn (HRCDRHCDIR27 of Visual COBOL 11.0): by default
/// "cbl,CPY" on Windows and ",cbl,cpy" on UNIX, the platform of the rules; if that is not known,
/// both have to give the same file. COPYEXT can be set from outside, by `$SET`, and by DIALECT,
/// "cbl,CPY," for MF (HRCDRHCDIRB7). The INCLUDE of OpenESQL "is the same as the COBOL COPY"
/// (HRDBRHESQL0J); Pro*COBOL tries its default extension first, "usually COB" (2.3.3.1
/// "Filename Extensions" of its guide, 12.2 and 23).
#[test]
fn extensions_of_copybooks_in_order() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("copyext", &[
        ("BOTH.cpy", "       01 BOTH-CPY PIC X.\n"),
        ("BOTH.cbl", "       01 BOTH-CBL PIC X.\n"),
        ("BARE", "       01 BARE-NONE PIC X.\n"),
        ("BARE.cpy", "       01 BARE-CPY PIC X.\n"),
        ("INC.cbl", "       01 INC-CBL PIC X.\n"),
        ("INC.cob", "       01 INC-COB PIC X.\n"),
        ("ONLY.cob", "       01 ONLY-COB PIC X.\n"),
    ]);
    let mf = cobaltite_parser::Dialect::from_name("MF").unwrap();
    let on = |platform: Option<Platform>| Dialect { platform, ..mf };
    let run = |dialect: Dialect, set: &str, statement: &str| {
        let config = ParserConfig {
            preprocessing: true,
            copybook_paths: vec![dir.path().to_path_buf()],
            dialect: Some(dialect),
            ..Default::default()
        };
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let r = parse(&format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n"), config);
        (entries(&r), r.preprocessing_problems)
    };
    let found = |dialect: Dialect, set: &str, statement: &str| {
        let (entries, problems) = run(dialect, set, statement);
        assert_eq!(problems, Vec::<String>::new(), "{statement}");
        entries
    };
    let windows = on(Some(Platform::Windows));
    let unix = on(Some(Platform::Unix));
    assert_eq!(found(windows, "", "COPY BOTH."), ["01 BOTH-CBL PIC X."]);
    assert_eq!(found(windows, "", "COPY BARE."), ["01 BARE-CPY PIC X."]);
    assert_eq!(found(unix, "", "COPY BARE."), ["01 BARE-NONE PIC X."]);
    // On UNIX the names match in their case, the extensions too: the default COPYEXT of UNIX is
    // ",cbl,cpy", so a COPYEXT of "CPY" does not take BOTH.cpy, which "cpy" does. That is why
    // COPYEXT needs "both upper and lower case extensions" for programs from the mainframe
    // "(UNIX only)" (HRCDRHCDIR27).
    assert_eq!(found(unix, "COPYEXT\"cpy\"", "COPY BOTH."), ["01 BOTH-CPY PIC X."]);
    assert_eq!(found(unix, "COPYEXT\"CPY,cpy\"", "COPY BOTH."), ["01 BOTH-CPY PIC X."]);
    let (_, problems) = run(unix, "COPYEXT\"CPY\"", "COPY BOTH.");
    assert!(problems.iter().any(|p| p.contains("Missing copybook BOTH")), "{problems:?}");
    // A name with an extension is that of its file.
    assert_eq!(found(windows, "", "COPY 'BOTH.cpy'."), ["01 BOTH-CPY PIC X."]);
    // Only the extensions of COPYEXT.
    let (_, problems) = run(windows, "", "COPY ONLY.");
    assert!(problems.iter().any(|p| p.contains("Missing copybook ONLY")), "{problems:?}");
    assert_eq!(found(windows, "COPYEXT\"cob\"", "COPY ONLY."), ["01 ONLY-COB PIC X."]);
    // The platform is not known: it matters for BARE, not for BOTH. COPYEXT or DIALECT tells.
    let unknown = on(None);
    assert_eq!(found(unknown, "", "COPY BOTH."), ["01 BOTH-CBL PIC X."]);
    let (_, problems) = run(unknown, "", "COPY BARE.");
    assert!(problems.iter().any(|p| p.starts_with("COPY BARE: the platform is not known")), "{problems:?}");
    // DIALECT"MF" sets COPYEXT"cbl,CPY,": on Windows BARE.cpy, on UNIX BARE.
    assert_eq!(found(windows, "DIALECT\"MF\"", "COPY BARE."), ["01 BARE-CPY PIC X."]);
    let (_, problems) = run(unknown, "DIALECT\"MF\"", "COPY BARE.");
    assert!(problems.iter().any(|p| p.starts_with("COPY BARE: the platform is not known")), "{problems:?}");
    let outside = Directives { outside: vec!["COPYEXT\"\"".to_string()], ..Default::default() };
    assert_eq!(found(unknown.with_outside(&outside).unwrap(), "", "COPY BARE."), ["01 BARE-NONE PIC X."]);
    // EXEC SQL INCLUDE: OpenESQL as COPY, Pro*COBOL .cob first, others as before.
    assert_eq!(found(windows.with_open_esql(true), "", "EXEC SQL INCLUDE BARE END-EXEC."), ["01 BARE-CPY PIC X."]);
    assert_eq!(found(windows, "", "EXEC SQL INCLUDE BARE END-EXEC."), ["01 BARE-NONE PIC X."]);
    let gc = cobaltite_parser::Dialect::from_name("GC").unwrap();
    assert_eq!(found(gc, "", "EXEC SQL INCLUDE INC END-EXEC."), ["01 INC-CBL PIC X."]);
    let pro_cobol = gc.with_pro_cobol(Some(cobaltite_grammars::pro_cobol::LATEST)).unwrap();
    assert_eq!(found(pro_cobol, "", "EXEC SQL INCLUDE INC END-EXEC."), ["01 INC-COB PIC X."]);
    // Other dialects as before.
    assert_eq!(found(gc, "", "COPY BOTH."), ["01 BOTH-CPY PIC X."]);
}

/// Micro Focus looks for a copybook which a copybook copies where it looks for the others: in the
/// folder of the main source program, then in the copybook paths, not in the folder of the
/// copybook which copies it ("Copybook search order", HHBUCHCOMP0D of Visual COBOL 11.0; 6.6.1
/// "Search order" of the Compiler chapter, cycomp of Server Express 4.0 SP2: "the folder of the
/// main source program being compiled").
#[test]
fn nested_copybooks_from_the_folder_of_the_main_source() {
    let dir = Folder::new("nested", &[
        ("MAIN.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY OUTER.\n       PROCEDURE DIVISION.\n           STOP RUN.\n"),
        ("INNER.cpy", "       01 MAIN-INNER PIC X.\n"),
    ]);
    let sub = dir.path().join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("OUTER.cpy"), "       01 OUTER PIC X.\n           COPY INNER.\n").unwrap();
    std::fs::write(sub.join("INNER.cpy"), "       01 SUB-INNER PIC X.\n").unwrap();
    let mf = cobaltite_parser::Dialect::from_name("MF").unwrap();
    let config = ParserConfig {
        preprocessing: true,
        copybook_paths: vec![sub.clone()],
        dialect: Some(Dialect { platform: Some(cobaltite_grammars::dialects::Platform::Windows), ..mf }),
        ..Default::default()
    };
    let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(dir.path().join("MAIN.cbl")).unwrap());
    assert_eq!(r.preprocessing_problems, Vec::<String>::new());
    assert_eq!(entries(&r), ["01 OUTER PIC X.", "01 MAIN-INNER PIC X."]);
}

/// From a chosen current folder of the compiler, which has a copybook of the same name as that
/// of the folder of the program. IBM under z/OS UNIX looks in the current folder first, then in
/// those of -I and SYSLIB ("Copy member search order" of Enterprise COBOL 6.1 and 6.2;
/// Programming Guide of 4.2, SC23-8529-01, pp. 283, 288 and 364). GnuCOBOL too: so cobc 3.2.0 did on
/// 2026-12-19, run as `cobc -E -I lib main/T.cbl` from the folder above main, on Linux and on
/// Windows, though its guides say "the folder in which the program being compiled resides" (10.1.4
/// "Locating Copybooks" of its Programmer's Guide, 3.1). Micro Focus in that of the main source (HHBUCHCOMP0D), but with
/// COPYSEARCH"RM-EXPANDED" in the current folder, and with "RM" only there (GUID-FBE3DF53).
/// EXEC SQL INCLUDE of Pro*COBOL "searches first in the current directory" (the INCLUDE
/// option of its guide, 8.0.5 to 26); COPY stays that of the compiler.
#[test]
fn copybooks_from_the_current_folder_of_the_compiler() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("working", &[]);
    let (main, work, lib) = (dir.path().join("main"), dir.path().join("work"), dir.path().join("lib"));
    for (folder, files) in [
        (&main, &[("X.cpy", "       01 MAIN-X PIC X.\n"), ("Y.cpy", "       01 MAIN-Y PIC X.\n")][..]),
        (&work, &[("X.cpy", "       01 WORK-X PIC X.\n")]),
        (&lib, &[("L.cpy", "       01 LIB-L PIC X.\n")]),
    ] {
        std::fs::create_dir_all(folder).unwrap();
        for (name, text) in files {
            std::fs::write(folder.join(name), text).unwrap();
        }
    }
    let run = |dialect: Dialect, set: &str, statement: &str| {
        let program = main.join("MAIN.cbl");
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        std::fs::write(&program, format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            copybook_paths: vec![lib.clone()],
            working_folder: Some(work.clone()),
            dialect: Some(dialect),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let found = |dialect: Dialect, set: &str, statement: &str| {
        let (entries, problems) = run(dialect, set, statement);
        assert_eq!(problems, Vec::<String>::new(), "{statement}");
        entries
    };
    let ibm = cobaltite_parser::Dialect::from_name("IBM").unwrap();
    let gc = cobaltite_parser::Dialect::from_name("GC").unwrap();
    let mf = Dialect { platform: Some(Platform::Windows), ..cobaltite_parser::Dialect::from_name("MF").unwrap() };
    assert_eq!(found(ibm, "", "COPY X."), ["01 WORK-X PIC X."]);
    assert_eq!(found(ibm, "", "COPY L."), ["01 LIB-L PIC X."]);
    assert_eq!(found(gc, "", "COPY X."), ["01 WORK-X PIC X."]);
    assert_eq!(found(mf, "", "COPY X."), ["01 MAIN-X PIC X."]);
    assert_eq!(found(mf, "COPYSEARCH\"MF\"", "COPY X."), ["01 MAIN-X PIC X."]);
    assert_eq!(found(mf, "COPYSEARCH\"RM-EXPANDED\"", "COPY X."), ["01 WORK-X PIC X."]);
    assert_eq!(found(mf, "COPYSEARCH\"RM-EXPANDED\"", "COPY L."), ["01 LIB-L PIC X."]);
    assert_eq!(found(mf, "COPYSEARCH\"RM\"", "COPY X."), ["01 WORK-X PIC X."]);
    let (_, problems) = run(mf, "COPYSEARCH\"RM\"", "COPY L.");
    assert!(problems.iter().any(|p| p.starts_with("COPY L: not supported: with COPYSEARCH\"RM\"") && p.contains("GUID-FBE3DF53")), "{problems:?}");
    // DIALECT"MF" sets only the directives of its list (HRCDRHCDIRB7, HRCDRHCDIR0X), and COPYSEARCH is not in
    // it, so an earlier one stays, that of DIALECT"RM" too (GUID-FBE3DF53). Without one it is "MF".
    for name in ["MF", "ROCKET"] {
        let dialect = format!("DIALECT\"{name}\"");
        assert_eq!(found(mf, &dialect, "COPY X."), ["01 MAIN-X PIC X."]);
        assert_eq!(found(mf, &format!("COPYSEARCH\"RM-EXPANDED\" {dialect}"), "COPY X."), ["01 WORK-X PIC X."]);
        assert_eq!(found(mf, &format!("{dialect} COPYSEARCH\"RM-EXPANDED\""), "COPY X."), ["01 WORK-X PIC X."]);
        assert_eq!(found(mf, &format!("DIALECT\"RM\" {dialect}"), "COPY X."), ["01 WORK-X PIC X."]);
        let outside = Directives { outside: vec!["COPYSEARCH\"RM-EXPANDED\"".to_string()], ..Default::default() };
        assert_eq!(found(mf.with_outside(&outside).unwrap(), &dialect, "COPY X."), ["01 WORK-X PIC X."]);
    }
    // OpenESQL as COPY.
    assert_eq!(found(mf.with_open_esql(true), "COPYSEARCH\"RM-EXPANDED\"", "EXEC SQL INCLUDE X END-EXEC."), ["01 WORK-X PIC X."]);
    let pro_cobol = gc.with_pro_cobol(Some(cobaltite_grammars::pro_cobol::LATEST)).unwrap();
    assert_eq!(found(pro_cobol, "", "EXEC SQL INCLUDE X END-EXEC."), ["01 WORK-X PIC X."]);
    // COPY stays that of the compiler: GnuCOBOL looks in the current folder too, Micro Focus not.
    assert_eq!(found(pro_cobol, "", "COPY X."), ["01 WORK-X PIC X."]);
    let mf_pro_cobol = mf.with_pro_cobol(Some(cobaltite_grammars::pro_cobol::LATEST)).unwrap();
    assert_eq!(found(mf_pro_cobol, "", "EXEC SQL INCLUDE X END-EXEC."), ["01 WORK-X PIC X."]);
    assert_eq!(found(mf_pro_cobol, "", "COPY X."), ["01 MAIN-X PIC X."]);
    assert_eq!(found(gc, "", "EXEC SQL INCLUDE X END-EXEC."), ["01 MAIN-X PIC X."]);

    // Missing where only the folder of the program has it: the message tells the folders which
    // were looked in, why the file next to the program is not taken, and how to get it.
    let (_, problems) = run(ibm, "", "COPY Y.");
    let [problem] = &problems[..] else { panic!("{problems:?}") };
    let looked = format!("Missing copybook Y; looked in {}, {}.", work.display(), lib.display());
    assert!(problem.starts_with(&looked), "{problem}");
    for part in [
        &format!("{} is next to the program, but is not taken, as IBM looks in the current folder", main.join("Y.cpy").display()),
        "rlcdscopc",
        "SC23-8529-01, p. 283",
        &format!("run Cobaltite from {}, add {} to the copybook paths, or choose a dialect which looks in the folder of the program", main.display(), main.display()),
    ] {
        assert!(problem.contains(part), "{part} in {problem}");
    }
    let (_, problems) = run(pro_cobol, "", "EXEC SQL INCLUDE Y END-EXEC.");
    assert!(problems.iter().any(|p| p.starts_with("Missing SQL include file Y; looked in") && p.contains("the INCLUDE option of its guide")), "{problems:?}");
    let (_, problems) = run(mf, "COPYSEARCH\"RM\"", "COPY Y.");
    assert!(problems.iter().any(|p| p.starts_with(&format!("Missing copybook Y; looked in {}.", work.display())) && p.contains("GUID-FBE3DF53")), "{problems:?}");
    let (_, problems) = run(gc, "", "COPY Y.");
    assert!(problems.iter().any(|p| p.starts_with(&looked) && p.contains("cobc 3.2 looks in the current folder")), "{problems:?}");
    // Not where the dialect looks next to the program anyway.
    assert_eq!(found(mf, "", "COPY Y."), ["01 MAIN-Y PIC X."]);
}

/// GnuCOBOL tries the name as it is, then the extensions of `-ext` (those which the project
/// sets), then ".CPY", ".CBL", ".COB", ".cpy", ".cbl", ".cob", all of them in one folder before
/// the next, and no other extension. So cobc 3.2.0 did on 2026-12-19, run as `cobc -E [-ext inc]
/// -I ../lib T.cbl` in the folder of T.cbl, with copybooks there and in ../lib, on Windows and
/// on Linux, for each case below. Its guides give the same extensions in the same order, but the
/// name as it is last, and say of `-ext` only "Add default file extension" (7.1.8 "Locating
/// Copybooks at Compilation Time" of the OpenCOBOL 1.1 Programmers Guide; 10.1.4 "Locating
/// Copybooks" of the GnuCOBOL Programmer's Guide, 3.1; 2.1.8 of the GnuCOBOL 3.2 manual); what
/// cobc 3.2 does wins.
#[test]
fn gnucobol_copybook_extensions() {
    let dir = Folder::new("gnucobol-extensions", &[]);
    let (main, lib) = (dir.path().join("main"), dir.path().join("lib"));
    for (folder, files) in [
        (&main, &[("A.cob", "MAIN-A-COB"), ("A.cbl", "MAIN-A-CBL"), ("B", "MAIN-B"), ("D", "MAIN-D"), ("D.cpy", "MAIN-D-CPY"), ("E.inc", "MAIN-E-INC"), ("E.cpy", "MAIN-E-CPY"), ("P.inc", "MAIN-P-INC"), ("V.copy", "MAIN-V-COPY")][..]),
        (&lib, &[("B.cpy", "LIB-B-CPY"), ("P.cpy", "LIB-P-CPY")]),
    ] {
        std::fs::create_dir_all(folder).unwrap();
        for (name, item) in files {
            std::fs::write(folder.join(name), format!("       01 {item} PIC X.\n")).unwrap();
        }
    }
    let run = |name: &str, ext: &[&str]| {
        let program = main.join("MAIN.cbl");
        std::fs::write(&program, format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY {name}.\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            copybook_paths: vec![lib.clone()],
            working_folder: Some(main.clone()),
            copy_extensions_first: ext.iter().map(|e| e.to_string()).collect(),
            dialect: Some(cobaltite_parser::Dialect::from_name("GC").unwrap()),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    // .CBL before .COB.
    assert_eq!(run("A", &[]), one("MAIN-A-CBL"));
    // The name as it is first, also before .CPY in the same folder.
    assert_eq!(run("D", &[]), one("MAIN-D"));
    // One folder before the next: none in that of the program before .cpy in -I.
    assert_eq!(run("B", &[]), one("MAIN-B"));
    // -ext before .CPY, and in each folder.
    assert_eq!(run("E", &[]), one("MAIN-E-CPY"));
    assert_eq!(run("E", &["inc"]), one("MAIN-E-INC"));
    assert_eq!(run("P", &[]), one("LIB-P-CPY"));
    assert_eq!(run("P", &["inc"]), one("MAIN-P-INC"));
    // No other extension, unless it is set.
    assert_eq!(run("V", &[]), (Vec::<String>::new(), vec!["Missing copybook V".to_string()]));
    assert_eq!(run("V", &["copy"]), one("MAIN-V-COPY"));
}

/// GnuCOBOL compares the names of copybooks with those of files by the platform of the rules,
/// not the computer the tests run on: in their case on UNIX, as cobc 3.2.0 did on Linux on
/// 2026-12-19 (`cobc -E T.cbl` with X.cpy, y.cpy, Z.CPY and z.cpy in its folder: COPY x and
/// COPY Y were not found, COPY z took z.cpy); without case on Windows, whose file system
/// matches so. Where the platform is not known, both have to give the same file. No two files
/// here differ only in case, so that this holds on any file system.
#[test]
fn gnucobol_copybook_names_by_platform() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("gnucobol-case", &[]);
    let (main, lib) = (dir.path().join("main"), dir.path().join("lib"));
    for (folder, files) in [
        (&main, &[("X.cpy", "MAIN-X"), ("y.cpy", "MAIN-Y"), ("w.CPY", "MAIN-W"), ("v.cpy", "MAIN-V"), ("U.cpy", "MAIN-U")][..]),
        (&lib, &[("V.cpy", "LIB-V")]),
    ] {
        std::fs::create_dir_all(folder).unwrap();
        for (name, item) in files {
            std::fs::write(folder.join(name), format!("       01 {item} PIC X.\n")).unwrap();
        }
    }
    let run = |platform: Option<Platform>, statement: &str| {
        let program = main.join("MAIN.cbl");
        std::fs::write(&program, format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            copybook_paths: vec![lib.clone()],
            working_folder: Some(main.clone()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name("GC").unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let missing = |platform: Option<Platform>, statement: &str| {
        let (entries, problems) = run(platform, statement);
        assert_eq!(entries, Vec::<String>::new(), "{statement}");
        assert!(problems.iter().any(|p| p.starts_with("Missing copybook")), "{statement}: {problems:?}");
    };
    let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
    // UNIX: the whole name in its case, the extension too.
    assert_eq!(run(unix, "COPY X."), one("MAIN-X"));
    missing(unix, "COPY x.");
    missing(unix, "COPY Y.");
    missing(unix, "COPY W.");
    missing(unix, "COPY \"X.CPY\".");
    assert_eq!(run(unix, "COPY \"y.cpy\"."), one("MAIN-Y"));
    // The next folder has it in that case.
    assert_eq!(run(unix, "COPY V."), one("LIB-V"));
    // Windows: without case.
    assert_eq!(run(windows, "COPY x."), one("MAIN-X"));
    assert_eq!(run(windows, "COPY Y."), one("MAIN-Y"));
    assert_eq!(run(windows, "COPY W."), one("MAIN-W"));
    assert_eq!(run(windows, "COPY \"X.CPY\"."), one("MAIN-X"));
    assert_eq!(run(windows, "COPY V."), one("MAIN-V"));
    // Not known: the same file either way, else an error which names both.
    assert_eq!(run(None, "COPY U."), one("MAIN-U"));
    let (_, problems) = run(None, "COPY V.");
    let expected = format!(
        "COPY V: the platform is not known (platform in the rules), and the compiler takes {} on Windows, where names match without case, and {} on UNIX, where they match in their case",
        main.join("v.cpy").display(),
        lib.join("V.cpy").display()
    );
    assert!(problems.contains(&expected), "{problems:?}");
    let (_, problems) = run(None, "COPY Y.");
    assert!(problems.iter().any(|p| p.starts_with("COPY Y: the platform is not known") && p.contains("none on UNIX")), "{problems:?}");
}

/// Micro Focus compares the names of copybooks with those of files by the platform of the rules:
/// in their case on UNIX, where COPYEXT tells to set "both upper and lower case extensions" for
/// programs from the mainframe "(UNIX only)" (HRCDRHCDIR27 of Visual COBOL 11.0), and without
/// case on Windows. Where the platform is not known, both have to give the same file. Not the
/// computer the tests run on. No two files here differ only in case, so that this holds on any
/// file system.
#[test]
fn micro_focus_copybook_names_by_platform() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("micro-focus-case", &[]);
    let (main, lib) = (dir.path().join("main"), dir.path().join("lib"));
    for (folder, files) in [
        (&main, &[("X.cpy", "MAIN-X"), ("y.cpy", "MAIN-Y"), ("W.CPY", "MAIN-W"), ("v.cpy", "MAIN-V"), ("U.cpy", "MAIN-U")][..]),
        (&lib, &[("V.cpy", "LIB-V")]),
    ] {
        std::fs::create_dir_all(folder).unwrap();
        for (name, item) in files {
            std::fs::write(folder.join(name), format!("       01 {item} PIC X.\n")).unwrap();
        }
    }
    let run = |platform: Option<Platform>, set: &str, statement: &str| {
        let program = main.join("MAIN.cbl");
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        std::fs::write(&program, format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            copybook_paths: vec![lib.clone()],
            working_folder: Some(main.clone()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name("MF").unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let missing = |platform: Option<Platform>, set: &str, statement: &str| {
        let (entries, problems) = run(platform, set, statement);
        assert_eq!(entries, Vec::<String>::new(), "{statement}");
        assert!(problems.iter().any(|p| p.starts_with("Missing copybook")), "{statement}: {problems:?}");
    };
    let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
    // UNIX: the whole name in its case, the extensions too: by default ",cbl,cpy". A word is in upper case
    // (HRLHLHCOMP02), a literal as written.
    assert_eq!(run(unix, "", "COPY X."), one("MAIN-X"));
    assert_eq!(run(unix, "", "COPY x."), one("MAIN-X"));
    missing(unix, "", "COPY \"x\".");
    missing(unix, "", "COPY Y.");
    missing(unix, "", "COPY W.");
    assert_eq!(run(unix, "COPYEXT\"cpy,CPY\"", "COPY W."), one("MAIN-W"));
    assert_eq!(run(unix, "", "COPY \"y.cpy\"."), one("MAIN-Y"));
    missing(unix, "", "COPY \"Y.CPY\".");
    // The next folder has it in that case.
    assert_eq!(run(unix, "", "COPY V."), one("LIB-V"));
    // Windows: without case.
    assert_eq!(run(windows, "", "COPY x."), one("MAIN-X"));
    assert_eq!(run(windows, "", "COPY Y."), one("MAIN-Y"));
    assert_eq!(run(windows, "", "COPY W."), one("MAIN-W"));
    assert_eq!(run(windows, "", "COPY \"X.CPY\"."), one("MAIN-X"));
    assert_eq!(run(windows, "", "COPY V."), one("MAIN-V"));
    // Not known: the same file either way, else an error which names both.
    assert_eq!(run(None, "", "COPY U."), one("MAIN-U"));
    let (_, problems) = run(None, "", "COPY V.");
    let expected = format!(
        "COPY V: the platform is not known (platform in the rules), and Micro Focus takes {} on Windows, where names match without case, and {} on UNIX, where they match in their case (HRCDRHCDIR27)",
        main.join("v.cpy").display(),
        lib.join("V.cpy").display()
    );
    assert!(problems.contains(&expected), "{problems:?}");
    let (_, problems) = run(None, "", "COPY Y.");
    assert!(problems.iter().any(|p| p.starts_with("COPY Y: the platform is not known") && p.contains("none on UNIX")), "{problems:?}");
}

/// FOLD-COPY-NAME of Micro Focus (HRCDRHCDIR3G of Visual COBOL 11.0; cyadir of Server Express
/// 4.0 SP2) converts the names of copybooks, and of their libraries, to upper or lower case
/// before it looks for them, whether they are words or literals; its default is
/// NOFOLD-COPY-NAME, and FOLDCOPYNAME without the hyphens is recognized too. The DIALECT sets of
/// the mainframe dialects have FOLDCOPYNAME"UPPER" (HRCDRHCDIRB0 and on); DIALECT"MF" sets
/// NOFOLDCOPYNAME (HRCDRHCDIRB7). On UNIX the names then match in their case, which is why
/// COPYEXT is set to "CPY,cpy" here.
#[test]
fn micro_focus_fold_copy_name() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("micro-focus-fold", &[]);
    let main = dir.path().join("main");
    for (folder, files) in [
        (&main.join("SUB"), &[("BOOK.CPY", "IN-SUB")][..]),
        (&main, &[("MIXED.CPY", "UPPER-MIXED"), ("other.cpy", "LOWER-OTHER")]),
    ] {
        std::fs::create_dir_all(folder).unwrap();
        for (name, item) in files {
            std::fs::write(folder.join(name), format!("       01 {item} PIC X.\n")).unwrap();
        }
    }
    let mf = cobaltite_parser::Dialect::from_name("MF").unwrap();
    let osvs = Directives { outside: vec!["DIALECT\"OSVS\"".to_string()], ..Default::default() };
    let run = |dialect: Dialect, set: &str, statement: &str| {
        let program = main.join("MAIN.cbl");
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        std::fs::write(&program, format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            working_folder: Some(main.clone()),
            dialect: Some(dialect),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let missing = |dialect: Dialect, set: &str, statement: &str| {
        let (entries, problems) = run(dialect, set, statement);
        assert_eq!(entries, Vec::<String>::new(), "{statement}: {problems:?}");
        problems
    };
    let unix = Dialect { platform: Some(Platform::Unix), ..mf };
    let copyext = "COPYEXT\"CPY,cpy\"";
    // Without FOLD-COPY-NAME a literal is looked for as written, in its case on UNIX (words: see
    // `micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02`).
    missing(unix, copyext, "COPY \"mixed\".");
    missing(unix, copyext, "COPY BOOK OF \"sub\".");
    // UPPER and LOWER, words and literals, the library name too.
    assert_eq!(run(unix, &format!("{copyext} FOLDCOPYNAME\"UPPER\""), "COPY mixed."), one("UPPER-MIXED"));
    assert_eq!(run(unix, &format!("{copyext} FOLD-COPY-NAME\"UPPER\""), "COPY \"mixed\"."), one("UPPER-MIXED"));
    assert_eq!(run(unix, &format!("{copyext} FOLD-COPY-NAME\"LOWER\""), "COPY OTHER."), one("LOWER-OTHER"));
    assert_eq!(run(unix, &format!("{copyext} FOLDCOPYNAME\"UPPER\""), "COPY BOOK OF \"sub\"."), one("IN-SUB"));
    // No longer folded after NOFOLDCOPYNAME, and not after DIALECT"MF" which sets it.
    let problems = missing(unix, &format!("{copyext} FOLDCOPYNAME\"UPPER\" NOFOLDCOPYNAME"), "COPY \"mixed\".");
    assert!(problems.iter().any(|p| p.starts_with("Missing copybook \"mixed\"")), "{problems:?}");
    let problems = missing(unix, &format!("{copyext} DIALECT\"MF\""), "COPY \"mixed\".");
    assert!(problems.iter().any(|p| p.starts_with("Missing copybook \"mixed\"")), "{problems:?}");
    // The DIALECT sets of the mainframe dialects have FOLDCOPYNAME"UPPER", in the source and from
    // outside it.
    assert_eq!(run(unix, &format!("{copyext} DIALECT\"OSVS\""), "COPY \"mixed\"."), one("UPPER-MIXED"));
    assert_eq!(run(unix.with_outside(&osvs).unwrap(), copyext, "COPY \"mixed\"."), one("UPPER-MIXED"));
    // The lists of DIALECT"ACU" (GUID-04C1CFF2) and DIALECT"RM" (GUID-FFB75D4D) name no FOLDCOPYNAME, so
    // what was set before stays, in the source and from outside it, and nothing is folded where
    // nothing was set (T0606). DIALECT"RM" sets COPYEXT, so that comes after it here.
    let upper = Directives { outside: vec!["FOLDCOPYNAME\"UPPER\"".to_string()], ..Default::default() };
    let folded = unix.with_outside(&upper).unwrap();
    for dialect in ["ACU", "RM"] {
        let set = format!("DIALECT\"{dialect}\" {copyext}");
        assert_eq!(run(unix, &format!("FOLDCOPYNAME\"UPPER\" {set}"), "COPY \"mixed\"."), one("UPPER-MIXED"), "{dialect}");
        assert_eq!(run(unix, &format!("FOLD-COPY-NAME\"LOWER\" {set}"), "COPY OTHER."), one("LOWER-OTHER"), "{dialect}");
        assert_eq!(run(folded, &set, "COPY \"mixed\"."), one("UPPER-MIXED"), "{dialect}");
        missing(unix, &set, "COPY \"mixed\".");
        missing(folded, &format!("NOFOLDCOPYNAME {set}"), "COPY \"mixed\".");
    }
    // Two DIALECTs in a row: the second leaves what the first set, UPPER of OSVS and none of MF.
    assert_eq!(run(unix, &format!("DIALECT\"OSVS\" DIALECT\"ACU\" {copyext}"), "COPY \"mixed\"."), one("UPPER-MIXED"));
    missing(folded, &format!("DIALECT\"MF\" DIALECT\"RM\" {copyext}"), "COPY \"mixed\".");
    // The lists which name it take the place of what was set before: NOFOLDCOPYNAME of DIALECT"MF"
    // (HRCDRHCDIRB7), FOLDCOPYNAME"UPPER" of DIALECT"OSVS".
    missing(unix, &format!("FOLDCOPYNAME\"UPPER\" DIALECT\"MF\" {copyext}"), "COPY \"mixed\".");
    assert_eq!(run(unix, &format!("FOLDCOPYNAME\"LOWER\" DIALECT\"OSVS\" {copyext}"), "COPY \"mixed\"."), one("UPPER-MIXED"));
    // On Windows the names match without case, so folding changes nothing there.
    let windows = Dialect { platform: Some(Platform::Windows), ..mf };
    assert_eq!(run(windows, "", "COPY mixed."), one("UPPER-MIXED"));
    assert_eq!(run(windows, "FOLDCOPYNAME\"LOWER\"", "COPY OTHER."), one("LOWER-OTHER"));
}

/// The library of `COPY X OF LIB`, and the folders in the name of a copybook, are compared by the platform of the rules as
/// the name is, on a file system with case and on one without, for the three dialects which have a platform:
/// - GnuCOBOL: the library is a folder, whose name has its case on UNIX as those of files (cobc 3.2.0, see
///   `gnucobol_copybook_names_by_platform`).
/// - Micro Focus: FOLD-COPY-NAME, which converts names to one case, is for library-names too (HRCDRHCDIR3G of Visual COBOL
///   11.0), so without it a literal has to be the same where the file system has case. A word is converted to upper case
///   (HRLHLHCOMP02), so `sub` names the folder SUB on each platform.
/// - IBM: the literal "is treated as the actual path", and "UNIX is case sensitive" (p. 440 of the Programming Guide of
///   Enterprise COBOL 6.4).
///
/// Where the platform is not known, both have to give the same file.
#[test]
fn libraries_of_copybooks_by_platform_hrlhlhcomp02_hrcdrhcdir3g() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("library-case", &[]);
    let main = dir.path().join("main");
    std::fs::create_dir_all(main.join("SUB").join("low")).unwrap();
    std::fs::write(main.join("SUB").join("BOOK.cpy"), "       01 IN-SUB PIC X.\n").unwrap();
    std::fs::write(main.join("SUB").join("low").join("BOOK.cpy"), "       01 IN-LOW PIC X.\n").unwrap();
    let run = |name: &str, platform: Option<Platform>, statement: &str| {
        let program = main.join("MAIN.cbl");
        std::fs::write(&program, format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            working_folder: Some(main.clone()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name(name).unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
    // As it is on the disk, and in other letters. A word is a variable with IBM, so a literal there; Micro Focus
    // takes the text-name with its extension, and without one tries those of COPYEXT.
    let in_sub = [("COPY BOOK OF \"SUB\".", "IN-SUB"), ("COPY BOOK OF \"SUB/low\".", "IN-LOW")];
    let in_other_letters = [("COPY BOOK OF \"sub\".", "IN-SUB"), ("COPY BOOK OF \"SUB/LOW\".", "IN-LOW")];
    let words = [("COPY BOOK OF SUB.", "IN-SUB")];
    let words_in_other_letters = [("COPY BOOK OF sub.", "IN-SUB")];
    let with_extension = ([("COPY \"SUB/BOOK.cpy\".", "IN-SUB")], [("COPY \"sub/BOOK.cpy\".", "IN-SUB")]);
    let without = ([("COPY \"SUB/BOOK\".", "IN-SUB")], [("COPY \"sub/BOOK\".", "IN-SUB")]);
    for name in ["GC", "MF", "IBM"] {
        let tried = |names: &[(&'static str, &'static str)]| if name == "MF" { names.to_vec() } else { Vec::new() };
        let names = [with_extension.0.to_vec(), tried(&without.0)].concat();
        let names_in_other_letters = [with_extension.1.to_vec(), tried(&without.1)].concat();
        let has_words = name != "IBM";
        for &(statement, item) in in_sub.iter().chain(&names).chain(words.iter().filter(|_| has_words)) {
            for platform in [unix, windows, None] {
                assert_eq!(run(name, platform, statement), one(item), "{name} {platform:?} {statement}");
            }
        }
        for &(statement, item) in words_in_other_letters.iter().filter(|_| name == "MF") {
            for platform in [unix, windows, None] {
                assert_eq!(run(name, platform, statement), one(item), "{name} {platform:?} {statement}");
            }
        }
        for &(statement, item) in in_other_letters.iter().chain(&names_in_other_letters).chain(words_in_other_letters.iter().filter(|_| name == "GC")) {
            let none = if name != "MF" && statement.contains(" OF ") { "none in the library on UNIX" } else { "none on UNIX" };
            assert_eq!(run(name, windows, statement), one(item), "{name} {statement}");
            let (found, problems) = run(name, unix, statement);
            assert!(found.is_empty() && problems.iter().any(|p| p.starts_with("Missing copybook")), "{name} {statement}: {found:?} {problems:?}");
            let (found, problems) = run(name, None, statement);
            assert!(found.is_empty() && problems.iter().any(|p| p.contains("the platform is not known") && p.contains(none)), "{name} {statement}: {found:?} {problems:?}");
        }
    }
}

/// A copybook of Micro Focus whose name has a folder ("Copybook search order", HHBUCHCOMP0D of Visual COBOL 2.3 to
/// 11.0 and Enterprise Developer 2.1 to 11.0, in Japanese; "Search Sequence" of the Compiler chapter, cycomp, of Object COBOL
/// 4.1 and Server Express 1.0 to 5.0). With COBCPY and by version: `micro_focus_names_with_folders_and_cobcpy_hhbuchcomp0d`.
/// - With an extension it is that file; without one those of COPYEXT are tried. The period of a folder is no extension.
/// - It is looked for only in that folder, relative to the current one of the compiler or to that of the main source program, which
///   stands for the library where there is none; not in the copybook paths or COBCPY.
/// - Windows takes `/` and `\` between folders, UNIX `/`.
#[test]
fn micro_focus_copybook_names_with_folders_hhbuchcomp0d() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("micro-focus-folders", &[]);
    let (main, lib, work) = (dir.path().join("main"), dir.path().join("lib"), dir.path().join("work"));
    for (file, item) in [
        (main.join("SUB/BOOK.cpy"), "IN-SUB"),
        (main.join("SUB/OTHER.inc"), "WITH-INC"),
        (main.join("v1.2/BOOK.cpy"), "IN-V1"),
        (main.join("LIB/SUB/BOOK.cpy"), "IN-LIB"),
        (main.join("SUB/BOTH.cpy"), "MAIN-BOTH"),
        (work.join("SUB/BOTH.cpy"), "WORK-BOTH"),
        (work.join("SUB/HERE.cpy"), "WORK-HERE"),
        (lib.join("SUB/PATHS.cpy"), "LIB-PATHS"),
        (lib.join("LIB/PLAIN.cpy"), "LIB-PLAIN"),
        (dir.path().join("next/BOOK.cpy"), "IN-NEXT"),
    ] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, format!("       01 {item} PIC X.\n")).unwrap();
    }
    let run_from = |working: &Path, platform: Option<Platform>, set: &str, statement: &str| {
        let program = main.join("MAIN.cbl");
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        std::fs::write(&program, format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            copybook_paths: vec![lib.clone()],
            working_folder: Some(working.to_path_buf()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name("MF").unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let run = |platform: Option<Platform>, set: &str, statement: &str| run_from(&main, platform, set, statement);
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let refused = |(found, problems): (Vec<String>, Vec<String>), parts: &[&str]| {
        assert!(found.is_empty() && problems.len() == 1 && parts.iter().all(|p| problems[0].contains(p)), "{parts:?}: {found:?} {problems:?}");
    };
    let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
    for platform in [unix, windows, None] {
        for (statement, item) in [
            ("COPY \"SUB/BOOK.cpy\".", "IN-SUB"),
            ("COPY 'SUB/BOOK.cpy'.", "IN-SUB"),
            ("COPY \"SUB/BOOK\".", "IN-SUB"),
            ("COPY \"./SUB/BOOK.cpy\".", "IN-SUB"),
            ("COPY \"SUB/OTHER.inc\".", "WITH-INC"),
            ("COPY \"v1.2/BOOK\".", "IN-V1"),
            ("COPY \"v1.2/BOOK.cpy\".", "IN-V1"),
            ("COPY \"../next/BOOK\".", "IN-NEXT"),
            ("COPY \"../next/BOOK.cpy\".", "IN-NEXT"),
            ("COPY \"SUB/BOOK.cpy\" OF LIB.", "IN-LIB"),
            ("COPY \"SUB/BOOK\" OF \"LIB\".", "IN-LIB"),
            ("COPY BOOK OF \"LIB/SUB\".", "IN-LIB"),
            // A name without a folder: its library is a folder under the copybook paths too.
            ("COPY PLAIN OF LIB.", "LIB-PLAIN"),
        ] {
            assert_eq!(run(platform, "", statement), one(item), "{platform:?} {statement}");
        }
        // COPYEXT for a name without an extension; one with an extension is only that file.
        refused(run(platform, "", "COPY \"SUB/OTHER\"."), &["Missing copybook"]);
        assert_eq!(run(platform, "COPYEXT\"inc\"", "COPY \"SUB/OTHER\"."), one("WITH-INC"), "{platform:?}");
        refused(run(platform, "", "COPY \"SUB/BOOK.cbl\"."), &["Missing copybook"]);
        // Without the library a folder under a copybook path is not looked in.
        refused(run(platform, "", "COPY PLAIN."), &["Missing copybook PLAIN"]);
        // Only in a copybook path.
        for statement in ["COPY \"SUB/PATHS.cpy\".", "COPY \"SUB/PATHS\"."] {
            refused(run(platform, "", statement), &["PATHS.cpy is there, which is not taken", "HHBUCHCOMP0D"]);
        }
        // The current folder of the compiler is not that of the program: either, unless they have different files.
        assert_eq!(run_from(&work, platform, "", "COPY \"SUB/HERE.cpy\"."), one("WORK-HERE"), "{platform:?}");
        assert_eq!(run_from(&work, platform, "", "COPY \"SUB/BOOK.cpy\"."), one("IN-SUB"), "{platform:?}");
        refused(run_from(&work, platform, "", "COPY \"SUB/BOTH.cpy\"."), &["not supported:", "are both candidates", "6.6 of the Compiler chapter"]);
        // COPYSEARCH"RM": only the current one (GUID-FBE3DF53).
        assert_eq!(run_from(&work, platform, "COPYSEARCH\"RM\"", "COPY \"SUB/BOTH.cpy\"."), one("WORK-BOTH"), "{platform:?}");
        refused(run_from(&work, platform, "COPYSEARCH\"RM\"", "COPY \"SUB/BOOK.cpy\"."), &["Missing copybook"]);
    }
    // `\` parts folders on Windows only.
    for (statement, item) in [("COPY \"SUB\\BOOK.cpy\".", "IN-SUB"), ("COPY \"SUB\\BOOK\".", "IN-SUB"), ("COPY \"SUB\\BOOK.cpy\" OF LIB.", "IN-LIB"), ("COPY BOOK OF \"LIB\\SUB\".", "IN-LIB")] {
        assert_eq!(run(windows, "", statement), one(item), "{statement}");
        refused(run(unix, "", statement), &["Missing copybook"]);
        refused(run(None, "", statement), &["the platform is not known", "none on UNIX"]);
    }
    // In other letters: on Windows alone.
    assert_eq!(run(windows, "", "COPY \"sub/book.CPY\"."), one("IN-SUB"));
    refused(run(unix, "", "COPY \"SUB/book.cpy\"."), &["Missing copybook"]);
    refused(run(unix, "", "COPY \"sub/BOOK.cpy\"."), &["Missing copybook"]);
}

/// Whether COBCPY counts for a name with a folder of Micro Focus depends on the version:
/// - COBOL for UNIX (HP MPE/iX 5.0), "Copy Path-name" (system-reference-1-45): the compiler looks in the folders of COBCPY if the
///   file is not in "a path-name incorporated in the file-name". So before Object COBOL 4.1. The copybook paths count as for a
///   name without a folder: where they and COBCPY have different files, it is refused.
/// - Object COBOL 4.1 on: "it only looks for the file in the directory specified in the COPY filename", and COBCPY has no effect
///   on such names (cycomp: 5.6.1 and 5.6.2 of Object COBOL 4.1 and Server Express 1.0, 6.6.1 and 6.6.2 of Server Express 2.0 to
///   4.0 SP2, the same titles in 5.0); HHBUCHCOMP0D of 2.1 to 11.0.
#[test]
fn micro_focus_names_with_folders_and_cobcpy_hhbuchcomp0d() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("micro-focus-folders-cobcpy", &[]);
    let (main, lib, cobcpy) = (dir.path().join("main"), dir.path().join("lib"), dir.path().join("cobcpy"));
    for (file, item) in [
        (main.join("SUB/OWN.cpy"), "MAIN-OWN"),
        (cobcpy.join("SUB/OWN.cpy"), "COBCPY-OWN"),
        (cobcpy.join("SUB/BOOK.cpy"), "COBCPY-BOOK"),
        (lib.join("SUB/PATHS.cpy"), "LIB-PATHS"),
        (lib.join("SUB/TWO.cpy"), "LIB-TWO"),
        (cobcpy.join("SUB/TWO.cpy"), "COBCPY-TWO"),
        (cobcpy.join("PLAIN.cpy"), "COBCPY-PLAIN"),
    ] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, format!("       01 {item} PIC X.\n")).unwrap();
    }
    let run = |version: &str, platform: Option<Platform>, statement: &str| {
        let program = main.join("MAIN.cbl");
        std::fs::write(&program, format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            copybook_paths: vec![lib.clone()],
            cobcpy: vec![cobcpy.clone()],
            working_folder: Some(main.clone()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name(version).unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let refused = |(found, problems): (Vec<String>, Vec<String>), parts: &[&str]| {
        assert!(found.is_empty() && problems.len() == 1 && parts.iter().all(|p| problems[0].contains(p)), "{parts:?}: {found:?} {problems:?}");
    };
    for platform in [Some(Platform::Unix), Some(Platform::Windows), None] {
        for version in ["MF:COBOL-3.2", "MF:LEVEL-9"] {
            assert_eq!(run(version, platform, "COPY \"SUB/OWN\"."), one("MAIN-OWN"), "{version} {platform:?}");
            assert_eq!(run(version, platform, "COPY \"SUB/BOOK\"."), one("COBCPY-BOOK"), "{version} {platform:?}");
            assert_eq!(run(version, platform, "COPY \"SUB/BOOK.cpy\"."), one("COBCPY-BOOK"), "{version} {platform:?}");
            assert_eq!(run(version, platform, "COPY \"SUB/PATHS.cpy\"."), one("LIB-PATHS"), "{version} {platform:?}");
            refused(run(version, platform, "COPY \"SUB/TWO.cpy\"."), &["not supported:", "where the copybook paths come against COBCPY is not known"]);
            refused(run(version, platform, "COPY \"SUB/NONE.cpy\"."), &["Missing copybook"]);
        }
        // The levels 10 and 11 stand for the last products which have them; no version is the latest.
        for version in ["MF:OC-4.1", "MF:LEVEL-10", "MF:NE-3.0", "MF:SX-2.0", "MF:SX-2.2", "MF:SX-4.0-SP1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-5.1", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-11.0", "MF"] {
            assert_eq!(run(version, platform, "COPY \"SUB/OWN\"."), one("MAIN-OWN"), "{version} {platform:?}");
            for statement in ["COPY \"SUB/BOOK\".", "COPY \"SUB/BOOK.cpy\"."] {
                refused(run(version, platform, statement), &["BOOK.cpy is there, which is not taken", "not in the copybook paths or COBCPY", "HHBUCHCOMP0D", "\"Search Sequence\" in cycomp"]);
            }
            refused(run(version, platform, "COPY \"SUB/PATHS.cpy\"."), &["PATHS.cpy is there, which is not taken"]);
            // COBCPY does count for a name without a folder.
            assert_eq!(run(version, platform, "COPY \"PLAIN\"."), one("COBCPY-PLAIN"), "{version} {platform:?}");
        }
    }
}

/// GnuCOBOL looks outside a library which is not there, with a warning (cobc 3.2, see `Dialect::ignores_missing_libraries`).
/// So where the folder is SUB and a copybook of the name is also outside it, `COPY BOOK OF sub` takes that one on UNIX and the
/// one of SUB on Windows; where the platform is not known, it is an error, which does not say that UNIX takes none.
#[test]
fn gnucobol_library_in_other_letters_with_a_copybook_outside_it() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("gnucobol-library-outside", &[]);
    let main = dir.path().join("main");
    std::fs::create_dir_all(main.join("SUB")).unwrap();
    std::fs::write(main.join("SUB").join("BOOK.cpy"), "       01 IN-SUB PIC X.\n").unwrap();
    std::fs::write(main.join("BOOK.cpy"), "       01 OUTSIDE PIC X.\n").unwrap();
    let run = |platform: Option<Platform>| {
        let program = main.join("MAIN.cbl");
        std::fs::write(&program, "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           COPY BOOK OF sub.\n       PROCEDURE DIVISION.\n           STOP RUN.\n").unwrap();
        let config = ParserConfig {
            preprocessing: true,
            working_folder: Some(main.clone()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name("GC").unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    assert_eq!(run(Some(Platform::Windows)), (vec!["01 IN-SUB PIC X.".to_string()], Vec::new()));
    let warning = "Copybook BOOK not found in library sub, which is ignored".to_string();
    assert_eq!(run(Some(Platform::Unix)), (vec!["01 OUTSIDE PIC X.".to_string()], vec![warning]));
    let (found, problems) = run(None);
    assert_eq!(found, Vec::<String>::new());
    assert!(
        problems.len() == 1 && problems[0].starts_with("COPY BOOK: the platform is not known") && problems[0].contains("BOOK.cpy on Windows") && problems[0].contains("none in the library on UNIX"),
        "{problems:?}"
    );
}

/// COPY of Micro Focus converts names without quotation marks to upper case while NOFOLDCOPYNAME, the default, is set: "If
/// NOFOLDCOPYNAME is set, text-names and unquoted external-file-name-literals are converted to upper case" (the COPY statement of
/// Visual COBOL 11.0, TpnkpPCPA~mDtzhrYBCfDQ, and 12.0, EQdIwdp45SJqz9zXHCnhnw; "always" in HRLHLHCOMP02 of 7.0 and before),
/// "and quoted literal copy names are left unchanged" (NOFOLDCOPYNAME on the page of FOLD-COPY-NAME of Visual COBOL 9.0,
/// blf1743706002736, 10.0, zbf1743378393214, 11.0 and 12.0, kig1742953131879), and "library-name-literals not inside quotation marks are always converted to upper case". A literal stays as written.
/// FOLD-COPY-NAME takes words and literals to its case (HRCDRHCDIR3G). On UNIX that decides which file is found; the message for a
/// missing one tells what was looked for.
#[test]
fn micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("micro-focus-words", &[]);
    let main = dir.path().join("main");
    for (file, item) in [("BOOK.cpy", "UPPER-BOOK"), ("low.cpy", "LOWER-LOW"), ("LIB/M.cpy", "UPPER-LIB"), ("small/M.cpy", "LOWER-LIB"), ("small/deep.cpy", "LOWER-DEEP")] {
        let file = main.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, format!("       01 {item} PIC X.\n")).unwrap();
    }
    let run = |platform: Option<Platform>, set: &str, statement: &str| {
        let program = main.join("MAIN.cbl");
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        std::fs::write(&program, format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            working_folder: Some(main.clone()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name("MF").unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
    // Words name what is in upper case, with and without a platform.
    for platform in [unix, windows, None] {
        assert_eq!(run(platform, "", "COPY book."), one("UPPER-BOOK"), "{platform:?}");
        assert_eq!(run(platform, "", "COPY Book."), one("UPPER-BOOK"), "{platform:?}");
        assert_eq!(run(platform, "", "COPY m OF lib."), one("UPPER-LIB"), "{platform:?}");
        // Literals as written.
        assert_eq!(run(platform, "", "COPY \"low\"."), one("LOWER-LOW"), "{platform:?}");
        assert_eq!(run(platform, "", "COPY \"low.cpy\"."), one("LOWER-LOW"), "{platform:?}");
        assert_eq!(run(platform, "", "COPY m OF \"small\"."), one("LOWER-LIB"), "{platform:?}");
    }
    // A word does not name a file or a folder in lower case, where names match in their case.
    let tells = "as names without quotation marks are converted to upper case with NOFOLDCOPYNAME, the default (HRLHLHCOMP02). For files in lower case set FOLDCOPYNAME\"LOWER\"; or write the name in quotation marks, in the letters of the file";
    for (statement, missing, looked_for) in [("COPY low.", "Missing copybook low;", "looked for as LOW,"), ("COPY M OF small.", "Missing copybook M in small;", "looked for as M in SMALL,")] {
        let (found, problems) = run(unix, "", statement);
        assert!(found.is_empty() && problems.len() == 1 && problems[0].starts_with(missing) && problems[0].contains(looked_for) && problems[0].contains(tells), "{statement}: {found:?} {problems:?}");
        let (found, problems) = run(None, "", statement);
        assert!(found.is_empty() && problems.len() == 1 && problems[0].contains("none on UNIX") && problems[0].contains(looked_for) && problems[0].contains(tells), "{statement}: {found:?} {problems:?}");
    }
    assert_eq!(run(windows, "", "COPY low."), one("LOWER-LOW"));
    // Nothing of it for a literal, nor with the directive, which takes words to its own case.
    let (_, problems) = run(unix, "", "COPY \"LOW\".");
    assert_eq!(problems, ["Missing copybook \"LOW\""]);
    for platform in [unix, None] {
        assert_eq!(run(platform, "FOLDCOPYNAME\"LOWER\"", "COPY LOW."), one("LOWER-LOW"), "{platform:?}");
        assert_eq!(run(platform, "FOLDCOPYNAME(LOWER)", "COPY LOW."), one("LOWER-LOW"), "{platform:?}");
        // The folder and the extension of a literal too.
        assert_eq!(run(platform, "FOLDCOPYNAME\"LOWER\"", "COPY \"SMALL/Deep.CPY\"."), one("LOWER-DEEP"), "{platform:?}");
    }
    let (_, problems) = run(unix, "FOLDCOPYNAME\"UPPER\"", "COPY low.");
    assert_eq!(problems, ["Missing copybook low"]);
    // DIALECT"MF" sets COPYEXT"cbl,CPY," (HRCDRHCDIRB7), without the .cpy of low.cpy, and the message says so. A name with an
    // extension is tried with none of them.
    let after_dialect = "DIALECT\"MF\" FOLDCOPYNAME\"LOWER\"";
    let tried = "; tried with the extensions of COPYEXT\"cbl,CPY,\", which DIALECT can set too";
    assert_eq!(run(unix, after_dialect, "COPY LOW.").1, [format!("Missing copybook LOW{tried}")]);
    assert_eq!(run(unix, after_dialect, "COPY NONE OF LIB.").1, [format!("Missing copybook NONE in LIB{tried}")]);
    assert_eq!(run(unix, after_dialect, "COPY \"none.cpy\".").1, ["Missing copybook \"none.cpy\""]);
    assert_eq!(run(unix, &format!("{after_dialect} COPYEXT\"cpy\""), "COPY LOW."), one("LOWER-LOW"));
}

/// The names of copybooks of IBM in the z/OS UNIX shell (the COPY statement under "Compiling in
/// the z/OS UNIX shell", p. 440 of the Programming Guide of Enterprise COBOL 6.4):
/// - "User-defined words are folded to uppercase. Literals are not folded. Because UNIX is case
///   sensitive, if your file-name is lowercase or mixed case, you must specify it as a literal."
/// - A literal "is used directly: as a file-name, a relative path name, or an absolute path name".
/// - A word is "searched for under the following names, in this order": text-name.cpy, .CPY,
///   .cbl, .CBL, .cob, .COB, then text-name, and no other; all of them in one folder before the
///   next ("Copy member search order" of the Language Reference of 6.4: "When the compiler
///   searches for a copy member in a z/OS UNIX directory ... with the following extensions").
///
/// Names are compared by the platform of the rules, not the computer the tests run on: in their
/// case on UNIX, without case on Windows; where the platform is not known, both have to give the
/// same file. No two files here differ only in case, so that this holds on any file system. (A
/// word which names an environment variable: see `ibm_copybook_named_by_the_environment` of the
/// command line.)
#[test]
fn ibm_copybook_names() {
    use cobaltite_grammars::dialects::Platform;
    let dir = Folder::new("ibm-names", &[]);
    let (main, lib) = (dir.path().join("main"), dir.path().join("lib"));
    for (folder, files) in [
        (
            &main,
            &[
                ("B.CPY", "B-CPY-UP"), ("B.cbl", "B-CBL"),
                ("C.cbl", "C-CBL"), ("C", "C-NONE"),
                ("D.COB", "D-COB-UP"), ("D", "D-NONE"),
                ("E.CBL", "E-CBL-UP"), ("E.cob", "E-COB"),
                ("F", "MAIN-F"),
                ("G.cpy", "G-CPY"),
                ("m.cpy", "LOWER-M"),
                ("I.copy", "I-COPY"),
                ("sub/H.cpy", "SUB-H"),
            ][..],
        ),
        (&lib, &[("F.cpy", "LIB-F"), ("L.cpy", "LIB-L")]),
    ] {
        for (name, item) in files {
            let file = folder.join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, format!("       01 {item} PIC X.\n")).unwrap();
        }
    }
    let run = |platform: Option<Platform>, statement: &str| {
        let program = main.join("MAIN.cbl");
        std::fs::write(&program, format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           {statement}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
        let config = ParserConfig {
            preprocessing: true,
            // Free format: an absolute path in fixed format would run past column 72 when the
            // folder of the tests has a long process number.
            format: SourceFormat::FREE,
            copybook_paths: vec![lib.clone()],
            working_folder: Some(main.clone()),
            dialect: Some(Dialect { platform, ..cobaltite_parser::Dialect::from_name("IBM").unwrap() }),
            ..Default::default()
        };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&program).unwrap());
        (entries(&r), r.preprocessing_problems)
    };
    let one = |item: &str| (vec![format!("01 {item} PIC X.")], Vec::<String>::new());
    let missing = |platform: Option<Platform>, statement: &str| {
        let (entries, problems) = run(platform, statement);
        assert_eq!(entries, Vec::<String>::new(), "{statement}");
        assert!(problems.iter().any(|p| p.starts_with("Missing copybook")), "{statement}: {problems:?}");
    };
    for platform in [Some(Platform::Unix), Some(Platform::Windows), None] {
        // In the order of the page: .CPY before .cbl, .cbl before the name itself, .COB before it,
        // .CBL before .cob.
        assert_eq!(run(platform, "COPY B."), one("B-CPY-UP"), "{platform:?}");
        assert_eq!(run(platform, "COPY C."), one("C-CBL"), "{platform:?}");
        assert_eq!(run(platform, "COPY D."), one("D-COB-UP"), "{platform:?}");
        assert_eq!(run(platform, "COPY E."), one("E-CBL-UP"), "{platform:?}");
        // One folder before the next: the name itself in the current folder before F.cpy in -I.
        assert_eq!(run(platform, "COPY F."), one("MAIN-F"), "{platform:?}");
        assert_eq!(run(platform, "COPY L."), one("LIB-L"), "{platform:?}");
        // A word is folded to upper case.
        assert_eq!(run(platform, "COPY g."), one("G-CPY"), "{platform:?}");
        // No other extension, though .copy is one of the copybooks of the project.
        missing(platform, "COPY I.");
        // A literal as it is, with no extension; a path from the folder.
        assert_eq!(run(platform, "COPY \"G.cpy\"."), one("G-CPY"), "{platform:?}");
        missing(platform, "COPY \"G\".");
        assert_eq!(run(platform, "COPY \"sub/H.cpy\"."), one("SUB-H"), "{platform:?}");
        // A literal in lower case is how a file in lower case is named.
        assert_eq!(run(platform, "COPY \"m.cpy\"."), one("LOWER-M"), "{platform:?}");
    }
    // A word in lower case is folded, so on UNIX it does not name m.cpy; on Windows it does.
    missing(Some(Platform::Unix), "COPY m.");
    assert_eq!(run(Some(Platform::Windows), "COPY m."), one("LOWER-M"));
    let (_, problems) = run(None, "COPY m.");
    assert!(problems.iter().any(|p| p.starts_with("COPY m: the platform is not known") && p.contains("none on UNIX")), "{problems:?}");
    // An absolute path.
    let absolute = format!("COPY \"{}\".", main.join("sub").join("H.cpy").display());
    assert_eq!(run(Some(Platform::Windows), &absolute), one("SUB-H"));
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

// -- <https://github.com/krisds/koopa/issues> ----------------------------------

/// The statements of a program in fixed format, after preprocessing.
fn statements_after(folder: &Folder, dialect: &str, procedure: &str) -> Vec<String> {
    let config = ParserConfig {
        preprocessing: true,
        copybook_paths: vec![folder.path().to_path_buf()],
        dialect: cobaltite_parser::Dialect::from_name(dialect),
        ..Default::default()
    };
    let r = parse(&format!("       ID DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{procedure}"), config);
    assert_eq!(complaints(&r), Vec::<String>::new(), "{procedure}");
    let is_text = |t: &&cobaltite_core::TokenRef| {
        t.has_tag(cobaltite_core::Tag::PROGRAM_TEXT_AREA)
            && !t.has_any_tag(&[cobaltite_core::Tag::COMMENT, cobaltite_core::Tag::SKIPPED])
    };
    let mut found = Vec::new();
    fn walk(t: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
        if t.is_node_named("statement") {
            out.push(t.clone());
        }
        t.children().iter().for_each(|c| walk(c, out));
    }
    walk(r.tree.as_ref().unwrap(), &mut found);
    let text = |t: &Rc<Tree>| t.tokens_after_preprocessing().iter().filter(is_text).map(|t| t.text()).collect::<String>();
    found.iter().map(|t| text(t).split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()).collect()
}

/// The name of the copybook, and what is to be replaced, can be on the next line.
/// As cobc 3.2 does it: a continued word is replaced as a whole, or not at all.
#[test]
fn words_continued_on_the_next_line_are_replaced_as_one() {
    let text = "           ADD 001\n      -        005 TO AB\n      -    CD.\n           DISPLAY \"x\n      -    \"y\".\n";
    let folder = Folder::new("continued", &[("A.cpy", text)]);
    for (phrases, number, name) in [
        ("==001== BY ==3== ==005== BY ==7==\n           ==AB== BY ==X== ==CD== BY ==Y==", "001005", "ABCD"),
        ("==001005== BY ==42== ==ABCD== BY ==XY==", "42", "XY"),
        ("LEADING ==ABC== BY ==X-== TRAILING ==5== BY ==6==", "001006", "X-D"),
    ] {
        let expected = [format!("ADD {number} TO {name}"), "DISPLAY \"xy\"".to_string()];
        let copy = format!("           COPY\n           A REPLACING\n           {phrases}.\n");
        assert_eq!(statements_after(&folder, "IBM", &copy), expected);
        let replace = format!("           REPLACE\n           {phrases}.\n{text}");
        assert_eq!(statements_after(&folder, "GC", &replace), expected);
    }
}

/// The words of debugging lines count by the manual of IBM, and not for cobc 3.2.
#[test]
fn replacing_in_debugging_lines() {
    let text = "           DISPLAY \"1\".\n      D    THIS IS GARBAGE.\n           DISPLAY \"2\".\n";
    let folder = Folder::new("debugging", &[("A.cpy", text)]);
    let after = |dialect: &str, phrases: &str| {
        let copy = format!("           COPY A REPLACING\n           {phrases}.\n");
        let found = statements_after(&folder, dialect, &copy).join(" ");
        let replace = format!("           REPLACE\n           {phrases}.\n{text}");
        assert_eq!(statements_after(&folder, dialect, &replace).join(" "), found);
        found
    };
    let (both, over, without) = ("DISPLAY \"1\" DISPLAY \"2\"", "DISPLAY 3", "DISPLAY 4");
    let counts = "==\"1\". THIS IS GARBAGE. DISPLAY \"2\"== BY ==3==";
    let ignored = "==\"1\". DISPLAY \"2\"== BY ==4==";
    assert_eq!((after("IBM", counts), after("GC", counts)), (over.into(), both.into()));
    assert_eq!((after("IBM", ignored), after("GC", ignored)), (both.into(), without.into()));
    // What is put in stays on the debugging line if the first word is on one.
    assert_eq!(after("IBM", "==GARBAGE. DISPLAY \"2\"== BY ==5. DISPLAY 6=="), "DISPLAY \"1\"");
    // Only a part of the line is replaced, and the rest is still a comment.
    assert_eq!(after("IBM", "==\"1\". THIS== BY ==7.=="), "DISPLAY 7 DISPLAY \"2\"");
    // The text to look for can have a debugging line as well.
    let line = "==\"1\".\n      D    THIS IS GARBAGE.\n           DISPLAY== BY ==8 ==";
    assert_eq!(after("IBM", line), "DISPLAY 8 \"2\"");
}

fn fixed(source: &str) -> ParseResults {
    parse(source, ParserConfig::default())
}

/// The text of all nodes with this name.
fn nodes(r: &ParseResults, name: &str) -> Vec<String> {
    fn walk(t: &Rc<Tree>, name: &str, out: &mut Vec<String>) {
        if t.is_node_named(name) {
            out.push(t.all_text().split_whitespace().collect::<Vec<_>>().join(" "));
        }
        t.children().iter().for_each(|c| walk(c, name, out));
    }
    let mut out = Vec::new();
    walk(r.tree.as_ref().unwrap_or_else(|| panic!("no tree: {:?}", r.errors)), name, &mut out);
    out
}

#[test]
fn github_statements() {
    all_fine(
        [
            (5, "EVALUATE CODE-1 WHEN 999 WHEN OTHER DISPLAY \"ERROR\" END-EVALUATE"),
            (15, "XML GENERATE X910-I-DATA FROM W-K-GET-ANROP COUNT IN X910-I-LEN WITH ATTRIBUTES NAME W-K-GET-ANROP IS 'ns_GET' TYPE W-K-JSON-PATH IS ELEMENT SUPPRESS WHEN LOW-VALUES END-XML"),
            (15, "XML GENERATE a FROM b COUNT IN c WITH XML-DECLARATION WITH ATTRIBUTES NAMESPACE IS 'x' NAMESPACE-PREFIX IS 'p' NAME OF d IS 'D' e IS 'E' TYPE OF d IS ATTRIBUTE e IS CONTENT SUPPRESS d WHEN ZERO OR SPACES EVERY NUMERIC ATTRIBUTE WHEN ZERO ON EXCEPTION CONTINUE NOT ON EXCEPTION CONTINUE END-XML"),
            (15, "COMPUTE TEST0 = FUNCTION MIN(VVV(I,J), VVV(I))"),
            (15, "COMPUTE TEST0 = FUNCTION MAX(VVV(I, J) VVV(I + 1, 2), X(1:2), Y(I, J)(1:2))"),
            (24, "STOP RUN RETURN-CODE"),
            (35, "IF A-I-NDG = SPACES AND A-P-BANCA = ZERO OR A-COMPL = SPACES CONTINUE END-IF"),
            (35, "IF A-COMPL = SPACES OR A-I-NDG = SPACES AND A-P-BANCA = ZERO CONTINUE END-IF"),
            (37, "DISPLAY \"literal\" LINE 01 COL 06 LOW ident LINE 01 COL 15 HIGH"),
            (38, "ACCEPT ident WITH NO ADVANCING"),
            (40, "GO Q"),
            (42, "ACCEPT ident AT LINE 19 AT COL 24"),
            (61, "IF V-ARIABLE EQUAL NULL-IND THEN DISPLAY GOOD ELSE DISPLAY BAD END-IF"),
            (61, "IF V-ARIABLE EQUAL ALL NULL-IND THEN DISPLAY GOOD ELSE DISPLAY BAD END-IF"),
        ]
        .map(|(n, s)| (n, code(s))),
    );
}

#[test]
fn github_8_using_a_copybook() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION USING\n    COPY AFU001.\nP.\n    STOP RUN.\n";
    let r = free(source);
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "paragraph").len(), 1);
    // The copybook holds the names, and maybe also the period.
    for (names, source) in [("A-1 B-1.\n", source.to_string()), ("A-1 B-1\n", source.replace("AFU001.", "AFU001. ."))] {
        let dir = Folder::new("using", &[("AFU001.CPY", names)]);
        let r = dir.parse(&source);
        assert_eq!(complaints(&r), Vec::<String>::new(), "{names}");
        assert_eq!(nodes(&r, "copyStatement"), ["COPY AFU001."]);
        assert_eq!(nodes(&r, "using").len(), 1);
    }
}

/// Where tokens came from, and which copybooks are missing.
#[test]
fn github_27_copy_statements_are_in_the_tree() {
    let dir = Folder::new("origin", &[("FOUND.CPY", "01 FOUND PIC X.\n")]);
    let r = dir.parse(&data("COPY FOUND. COPY MISSING."));
    assert_eq!(nodes(&r, "copyStatement"), ["COPY FOUND.", "COPY MISSING."]);
    assert_eq!(r.preprocessing_problems.len(), 1);
    assert!(r.preprocessing_problems[0].contains("MISSING"));
    let found = r.tree.unwrap().tokens().into_iter().find(|t| t.text() == "FOUND" && t.is_replacement()).unwrap();
    assert!(found.start().resource_name().unwrap().ends_with("FOUND.CPY"));
    assert_eq!(found.replaced().unwrap().start.linenumber, 5);
}

/// A full-width space takes two columns, and may straddle the areas: the line is read all the same.
/// Across the end of column 7 there is a warning, and a program with it is not executed, as no manual
/// tells in which area the compiler takes such a character (HRLHLHDBCS01S015 of Micro Focus; IBM
/// SC27-8713-03, p. 58; `ProgramArea::problems`).
#[test]
fn github_30_full_width_characters() {
    for (line, across) in [("\u{3000}    *", false), ("      \u{3000}", true), ("\u{3000}", false), ("\u{3000}\u{3000}\u{3000}\u{3000}CONTINUE", true)] {
        let r = fixed(&format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. S.\n       PROCEDURE DIVISION.\n       MAIN.\n           DISPLAY \"日本語\".\n{line}\n           STOP RUN.\n"));
        let warnings: Vec<String> = r.warnings.iter().map(|m| m.to_string()).collect();
        let others: Vec<String> = complaints(&r).into_iter().filter(|c| !warnings.contains(c)).collect();
        assert_eq!(others, Vec::<String>::new(), "{line:?}");
        match across {
            true => assert!(
                warnings.len() == 1 && warnings[0].contains("line 6: not supported: U+3000 in columns 7 to 8, as Cobaltite counts them by its own convention, two for a character of full width, across the end of column 7"),
                "{line:?}: {warnings:?}"
            ),
            false => assert_eq!(warnings, Vec::<String>::new(), "{line:?}"),
        }
    }
    // MF, IBM and GC count bytes of UTF-8 (docs/evidence/README.md, utf8-source-columns; Visual COBOL 12.0
    // qEqyn_rdUHZxTI1S~ofKyA, IBM SC28-3117-01, p. 648, cobc 3.2 measured): U+3000 has three, so the
    // first in columns 1 to 3 is in the sequence area, and four of them reach column 12, the third across
    // the end of column 7. `*` after one and three spaces is in column 7, a comment.
    for name in ["MF", "IBM", "GC"] {
        let dialect = cobaltite_parser::Dialect::from_name(name).unwrap();
        for (line, across) in [("\u{3000}   *", None), ("      \u{3000}", Some("7 to 9")), ("\u{3000}", None), ("\u{3000}\u{3000}\u{3000}\u{3000}CONTINUE", Some("7 to 9"))] {
            let source = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. S.\n       PROCEDURE DIVISION.\n       MAIN.\n           DISPLAY \"日本語\".\n{line}\n           STOP RUN.\n");
            let r = parse(&source, ParserConfig { dialect: Some(dialect), ..ParserConfig::default() });
            let warnings: Vec<String> = r.warnings.iter().map(|m| m.to_string()).collect();
            let others: Vec<String> = complaints(&r).into_iter().filter(|c| !warnings.contains(c)).collect();
            assert_eq!(others, Vec::<String>::new(), "{name} {line:?}");
            match across {
                Some(columns) => assert!(
                    warnings.len() == 1 && warnings[0].contains(&format!("line 6: not supported: U+3000 in columns {columns}, counted in bytes of UTF-8, across the end of column 7")),
                    "{name} {line:?}: {warnings:?}"
                ),
                None => assert_eq!(warnings, Vec::<String>::new(), "{name} {line:?}"),
            }
        }
    }
}

#[test]
fn github_47_inline_comment_after_a_directive() {
    let r = fixed("        IDENTIFICATION DIVISION.\n        PROGRAM-ID. DEBUG-TEST-7.\n        PROCEDURE DIVISION.\n        MAIN-LOGIC.\n            PERFORM SOME-PARAGRAPH. *> Some comment\n            RESET TRACE. *> Another comment\n            PERFORM SOME-PARAGRAPH.\n            STOP RUN.\n        SOME-PARAGRAPH.\n            DISPLAY 'HELLO'.\n");
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "directive"), ["RESET TRACE."]);
    let tokens = r.tree.unwrap().tokens();
    let comment = tokens.iter().find(|t| t.text().contains("Another")).unwrap();
    assert!(comment.has_tag(cobaltite_core::data::Tag::COMMENT));
}

#[test]
fn github_61_symbolic_characters() {
    let r = free("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    SYMBOLIC CHARACTERS NULL-IND IS 1 A-1 B-1 ARE 2 3.\nPROCEDURE DIVISION.\nP.\n    MOVE ALL NULL-IND TO X.\n    STOP RUN.\n");
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "symbolicCharacter"), ["NULL-IND", "A-1", "B-1", "NULL-IND"]);
}

#[test]
fn github_82_declare_cursor() {
    let r = free(&code("EXEC SQL DECLARE C1 CURSOR FOR SELECT COL1, COL2 FROM T1 WHERE X = 1 END-EXEC"));
    assert_eq!(nodes(&r, "cursorName"), ["C1"]);
    assert_eq!(nodes(&r, "selectStatement"), ["SELECT COL1, COL2 FROM T1 WHERE X = 1"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty));
}

/// DELETE with a name for its table: "The alias assigned to the table. Aliases are generally
/// used in DELETE statements with correlated queries", E.18 "DELETE (Executable Embedded SQL)"
/// of the Pro*COBOL guide (12.2, 23; also 10.2); t_alias of DELETE in the SQL Language Reference
/// of Oracle, a correlation name for Db2.
#[test]
fn delete_with_a_name_for_the_table() {
    let r = free(&code("EXEC SQL DELETE FROM T1 A WHERE A.C = :X END-EXEC. EXEC SQL DELETE FROM T2 AS B END-EXEC.
        EXEC SQL DELETE FROM T3 WHERE C = 1 END-EXEC. EXEC SQL DELETE FROM T4 WITH UR END-EXEC"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "correlationName"), ["A", "B"]);
    assert_eq!(nodes(&r, "where"), ["WHERE A.C = :X", "WHERE C = 1"]);
    assert_eq!(nodes(&r, "targetTable"), ["T1", "T2", "T3", "T4"]);
}

/// Comments of SQL, and the optimizer hints of Oracle among them, which are comments by
/// "Comments" in its SQL Language Reference: the grammar does not see them. A hint is "a C-style
/// Comment immediately after the verb in a SELECT, UPDATE, or DELETE statement", C.5.1.1 "Giving
/// Hints" of the Pro*COBOL guide (12.2, 23; "Giving Hints", p. C-4 of 10.2).
#[test]
fn hints_in_sql() {
    let sql = [
        "SELECT /*+ INDEX(T1 I1) */ A INTO :X FROM T1 WHERE B IN (SELECT /*+ FULL(T2) */ B FROM T2)",
        "INSERT /*+ APPEND */ INTO T1 SELECT /*+ PARALLEL(T2, 4) */ * FROM T2 UNION ALL SELECT /*+ FIRST_ROWS */ * FROM T3",
        "UPDATE /*+ INDEX(T1) */ T1 SET A = 1 /* not a hint */ WHERE B = :X",
        "DELETE /*+ FULL(A) */ FROM T1 A WHERE A.C = :X",
    ];
    let program = sql.iter().map(|s| format!("EXEC SQL {s} END-EXEC")).collect::<Vec<_>>().join(". ");
    // Without the comments.
    fn walk(t: &Rc<Tree>, name: &str, out: &mut Vec<String>) {
        if t.is_node_named(name) {
            out.push(t.program_text().split_whitespace().collect::<Vec<_>>().join(" "));
        }
        t.children().iter().for_each(|c| walk(c, name, out));
    }
    let program_text = |r: &ParseResults, name: &str| {
        let mut all = Vec::new();
        walk(r.tree.as_ref().unwrap(), name, &mut all);
        all
    };
    let folder = Folder::new("hints", &[]);
    for r in [free(&code(&program)), folder.parse(&code(&program))] {
        assert_eq!(complaints(&r), Vec::<String>::new());
        assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
        assert_eq!(program_text(&r, "selectStatement")[0], "SELECT A INTO :X FROM T1 WHERE B IN (SELECT B FROM T2)");
        assert_eq!(program_text(&r, "deleteStatement"), ["DELETE FROM T1 A WHERE A.C = :X"]);
        let tokens = r.tree.unwrap().tokens();
        let hint = tokens.iter().find(|t| t.text() == "APPEND").unwrap();
        assert!(hint.has_tag(cobaltite_core::data::Tag::COMMENT));
    }
    // Only in SQL: a COBOL program has no such comments.
    let r = free(&code("COMPUTE A = B / C * D"));
    assert!(r.tree.unwrap().tokens().iter().all(|t| !t.has_tag(cobaltite_core::data::Tag::COMMENT)));
}

/// The four styles of comments in SQL statements, from 2.2.6 "Comments" of the Pro*COBOL guide
/// (12.2, 23; "Comments" in chapter 2 of 10.2), with its own example: COBOL comment lines, "*>",
/// ANSI SQL-style comments from "--" up to the end of the line, and C-style comments. A hint can
/// be such a comment too, "--+" ("Comments" and "Hints" in the SQL Language Reference of Oracle).
/// After END-EXEC, "--" is COBOL again: "END-EXEC. -- illegal Comment" in the guide.
#[test]
fn ansi_comments_in_sql() {
    let r = fixed("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. COMMENTS.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  DEPT-NUMBER        PIC 9(4).\n       01  EMP-NAME           PIC X(10).\n       01  SALARY             PIC 9(7).\n       PROCEDURE DIVISION.\n           MOVE 12 TO DEPT-NUMBER. *> This is the software development group.\n           EXEC SQL SELECT ENAME, SAL\n      * assign column values to output host variables\n                INTO :EMP-NAME, :SALARY -- output host variables\n           /* column values assigned to output host variables */\n                FROM EMP\n                WHERE DEPTNO = :DEPT-NUMBER\n           END-EXEC.\n           EXEC SQL SELECT --+ FIRST_ROWS\n                ENAME INTO :EMP-NAME FROM EMP WHERE JOB = 'A--B' --+ not a hint\n           END-EXEC.\n           EXEC SQL DELETE --+ FULL(E) more remarks */ /*\n                FROM EMP E WHERE E.DEPTNO = :DEPT-NUMBER END-EXEC.\n           GOBACK.\n");
    assert_eq!(complaints(&r), Vec::<String>::new());
    let mut texts = Vec::new();
    fn walk(t: &Rc<Tree>, out: &mut Vec<String>) {
        if t.is_node_named("selectStatement") || t.is_node_named("deleteStatement") {
            out.push(t.program_text().split_whitespace().collect::<Vec<_>>().join(" "));
        }
        t.children().iter().for_each(|c| walk(c, out));
    }
    walk(r.tree.as_ref().unwrap(), &mut texts);
    assert_eq!(texts, [
        "SELECT ENAME, SAL INTO :EMP-NAME, :SALARY FROM EMP WHERE DEPTNO = :DEPT-NUMBER",
        "SELECT ENAME INTO :EMP-NAME FROM EMP WHERE JOB = 'A--B'",
        "DELETE FROM EMP E WHERE E.DEPTNO = :DEPT-NUMBER",
    ]);
    let tokens = r.tree.unwrap().tokens();
    for hint in ["FIRST_ROWS", "FULL", "output"] {
        assert!(tokens.iter().filter(|t| t.text() == hint).all(|t| t.has_tag(cobaltite_core::data::Tag::COMMENT)), "{hint}");
    }
    // After END-EXEC it is COBOL, where "--" is no comment.
    let r = free(&code("EXEC SQL COMMIT END-EXEC. -- illegal Comment"));
    assert!(r.tree.unwrap().tokens().iter().filter(|t| t.text() == "illegal").all(|t| !t.has_tag(cobaltite_core::data::Tag::COMMENT)));
}

/// Upstream's `EmbeddedSqlBalancerRegressionTest`.
#[test]
fn embedded_select_with_a_subquery() {
    let r = fixed("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. BALREG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-DUMMY           PIC X.\n       PROCEDURE DIVISION.\n       P0001.\n           EXEC SQL\n               SELECT A INTO :C FROM T\n                WHERE X NOT IN\n                      (\n                        SELECT Y FROM T2\n                      )\n                ORDER BY A\n           END-EXEC\n           CONTINUE.\n           GOBACK.\n");
    assert!(r.valid);
    let water: Vec<_> = r.tree.unwrap().tokens().into_iter().filter(|t| t.has_tag(cobaltite_core::data::Tag::WATER)).collect();
    assert!(water.is_empty(), "{water:?}");
}

/// Directives with a sequence number, and with text in columns 73 to 80.
#[test]
fn github_85_directives_and_program_areas() {
    let eject = format!("{:<72}00101700\n", "001317     EJECT");
    let cbl = format!("{:<72}00000010\n", "CBL NOADV XREF MAP OFFSET OPTIMIZE");
    let id = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. EX1.\n";
    let code = "       PROCEDURE DIVISION.\n           GOBACK.\n";
    let samples = [
        (format!("{id}       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       77  WS-FLAG            PIC X.\n{eject}{code}"), "EJECT"),
        (format!("{id}       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n{eject}       DATA DIVISION.\n{code}"), "EJECT"),
        (format!("{cbl}{id}{code}"), "CBL NOADV XREF MAP OFFSET OPTIMIZE"),
    ];
    for (source, directive) in samples {
        let r = fixed(&source);
        assert_eq!(complaints(&r), Vec::<String>::new(), "{source}");
        assert_eq!(nodes(&r, "directive"), [directive]);
        // Nothing gets lost, and nothing turns into program text.
        assert_eq!(r.tree.as_ref().unwrap().all_text().trim_end(), source.trim_end());
        assert!(!r.tree.unwrap().program_text().contains("0010"), "{source}");
    }
}

/// COPY with DISJOINING and JOINING, of Fujitsu: for parts of words up to a hyphen.
#[test]
fn copy_joining() {
    let book = "01 XXX-REC.\n 02 XXX-YY PIC X.\n 02 XXXA PIC X.\n 02 YY-XXX PIC X.\n 02 OLD-Z PIC X.\n";
    let dir = Folder::new("joining", &[("CPS.CPY", book)]);
    let names = |copy: &str| {
        let r = dir.parse(&data(copy));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{copy}");
        entries(&r).iter().map(|e| e.split([' ', '.']).nth(1).unwrap().to_string()).collect::<Vec<_>>()
    };
    // The whole group repeats, and AS may be left out (COPY, format 2, p. 430 of NetCOBOL V12.2).
    let prefix = names("COPY CPS DISJOINING XXX JOINING NEW AS PREFIX DISJOINING OLD JOINING NEW PREFIX.");
    assert_eq!(prefix, ["NEW-REC", "NEW-YY", "XXXA", "YY-XXX", "NEW-Z"]);
    let suffix = names("COPY CPS DISJOINING XXX JOINING NEW AS SUFFIX.");
    assert_eq!(suffix, ["XXX-REC", "XXX-YY", "XXXA", "YY-NEW", "OLD-Z"]);
}

/// What GnuCOBOL makes of LEADING and TRAILING in words with numbers, and with
/// something else than pseudo-text.
#[test]
fn parts_of_words() {
    let dir = Folder::new("parts", &[("PARTS.CPY", "01 TAG-A1 PIC X.\n01 TAG-A-12-END PIC X.\n01 TAG-A2-3-END PIC X.\n")]);
    let check = |phrases: &str, want: [&str; 3]| {
        let r = dir.parse(&data(&format!("COPY PARTS REPLACING {phrases}.")));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{phrases}");
        assert_eq!(entries(&r), want.map(|n| format!("01 {n} PIC X.")), "{phrases}");
    };
    check("TRAILING ==-END== BY ==-E==", ["TAG-A1", "TAG-A-12-E", "TAG-A2-3-E"]);
    check("TRAILING '-END' BY SPACE", ["TAG-A1", "TAG-A-12", "TAG-A2-3"]);
    check("LEADING 'TAG-' BY 'X-'", ["X-A1", "X-A-12-END", "X-A2-3-END"]);
    check("LEADING \"TAG-\" BY SPACES", ["A1", "A-12-END", "A2-3-END"]);
    // No word is left without anything.
    check("LEADING 'TAG-A1' BY SPACE", ["TAG-A1", "TAG-A-12-END", "TAG-A2-3-END"]);
}

/// A literal of which the last continuation has nothing but a quote, and which
/// is not continued after that.
#[test]
fn continuations_without_text() {
    for next in ["", "           STOP RUN.\n", "      -    STOP RUN.\n"] {
        for more in 1..4 {
            let source = format!(
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n       P.\n           DISPLAY 'A\n{}{next}",
                "      -    '\n".repeat(more)
            );
            let r = parse(&source, ParserConfig { format: SourceFormat::FIXED, ..Default::default() });
            let tree = r.tree.unwrap_or_else(|| panic!("no tree for {source}"));
            assert_eq!(next.is_empty(), !tree.program_text().contains("RUN"), "{source}\n{}", tree.program_text());
        }
    }
}

/// Statements which a call prototype defines with INVOKED AS (Micro Focus), as the
/// vocabulary of Dialog System does. No page defines INVOKED in a call prototype
/// (HRLHLHOOXT08, HRLHLHPDF604IMG): it is the point UCA017, which is decided where the
/// program is analysed (crates/cobaltite-semantics/tests/invoked.rs), so that it is
/// parsed alike at every level and the programs which use the statements can be read.
#[test]
fn defined_statements() {
    let prototype = |statement: &str| {
        format!(
            "PROGRAM-ID. PROTO IS EXTERNAL.\nLINKAGE SECTION.\n01 A PIC 9(8) COMP-X.\n01 B PIC X(255).\nPROCEDURE DIVISION USING A B DELIMITED\n    INVOKED AS =={statement}==.\nEND PROGRAM PROTO.\n"
        )
    };
    let body = |s: &str| code(s).replace("PROCEDURE DIVISION.", "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC 9(8) COMP-X.\n01 Y PIC X.\nPROCEDURE DIVISION.");
    let uses = "MOVE 1 TO X\n    SHOW-BOX X Y\n    show-box X \"text\" IF X = 1 SHOW-BOX X Y END-IF\n    MOVE X TO Y SHOW-BOX X Y";
    let source = prototype("SHOW-BOX <a> <b> ") + &body(uses);
    let r = free(&source);
    assert_eq!(complaints(&r), Vec::<String>::new());
    let xml = r.to_xml(false);
    assert_eq!(xml.matches("<definedStatement>").count(), 4, "{xml}");

    let r = free(&source.replace("INVOKED AS", "INVOKE AS"));
    assert_eq!(complaints(&r), Vec::<String>::new());

    // AS can be left out, and more follow OR; FUNCTION defines no statement (HRLHLHOOXT08IMG).
    let r = free(&source.replace("INVOKED AS ==SHOW-BOX <a> <b> ==", "INVOKED ==SHOW-BOX <a> <b> == OR FUNCTION ==BOX-OF <a>=="));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(r.to_xml(false).matches("<definedStatement>").count(), 4);

    // Nobody defined it, and it is a name as any other.
    assert!(!free(&code("SHOW-BOX X Y")).valid);
    let name = data("01 SHOW-BOX PIC X.").replace("STOP RUN", "MOVE SPACE TO SHOW-BOX STOP RUN");
    assert_eq!(complaints(&free(&name)), Vec::<String>::new());
}

/// Syntax of Micro Focus which programs use.
#[test]
fn micro_focus() {
    for statements in [
        "CALL \"X\" USING BY VALUE 5 SIZE 4",
        "SET A TO TYPE System.DateTime::Parse(B)",
        "IF A = 1 MOVE 1 TO B ELSE END-IF",
        "EVALUATE A WHEN 1 MOVE 1 TO B WHEN OTHER END-EVALUATE",
        "IF A = 1 EVALUATE A WHEN 1 MOVE 1 TO B WHEN OTHER ELSE MOVE 2 TO B END-IF",
        "SET A TO NEW System.Drawing.Size(1, 2)",
        "TRY MOVE 1 TO A DISPLAY A CATCH E DISPLAY \"X\" FINALLY DISPLAY \"Y\" END-TRY",
        "START F KEY IS LESS THEN K INVALID KEY DISPLAY \"X\" END-START",
        "IF A IS GREATER THEN B DISPLAY \"X\" END-IF",
        "DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7",
        "DISPLAY A WITH BACKGROUND-COLOR BLUE FOREGROUND-COLOR GREY HIGHLIGHT",
        "ACCEPT A AT LINE LIN COLUMN COL",
        "DISPLAY A AT COLUMN COL LINE LIN WITH HIGHLIGHT",
    ] {
        assert_eq!(complaints(&free(&code(statements))), Vec::<String>::new(), "{statements}");
    }
    // Without a number, it is the next line or column. And a period is missing.
    let screen = "01 S.\n03 LINE 2 COLUMN FOREGROUND-COLOR 7 VALUE \"A\".\n03 LINE COLUMN 5 VALUE \"B\".\n03 COLUMN PLUS 2 VALUE \"C\" LINE.\n03 COLUMN 9 HIGHLIGHT VALUE \"D\"\n03 COLUMN 10 VALUE \"E\"\n03 LINE 9 VALUE \"F\".\n";
    let screen = data("01 A PIC X.").replace("PROCEDURE DIVISION", &format!("SCREEN SECTION.\n{screen}PROCEDURE DIVISION"));
    let r = free(&screen);
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(r.to_xml(false).matches("<screenDescriptionEntry>").count(), 7);
    // As copybooks of the types of Windows are.
    let types = "PROGRAM-ID. \"c_typedefs\" IS EXTERNAL.\n77 INT PIC S9(9) COMP-5 IS TYPEDEF.\n77 HANDLE PIC 9(9) COMP-5.\nEND PROGRAM \"c_typedefs\".\n";
    assert_eq!(complaints(&free(&(types.to_string() + &code("DISPLAY \"X\"")))), Vec::<String>::new());
    let method = "CLASS-ID. C.\nOBJECT.\nPROCEDURE DIVISION.\nMETHOD-ID. M.\n01 A PIC X.\nLINKAGE SECTION.\n01 B PIC X.\nPROCEDURE DIVISION USING B.\n    MOVE B TO A.\nEND METHOD M.\nEND OBJECT.\nEND CLASS C.\n";
    assert_eq!(complaints(&free(method)), Vec::<String>::new());
    let class = "CLASS-ID. C INHERITS FROM BASE.\nCLASS-CONTROL.\n    COLOR IS CLASS \"color\".\nCLASS-OBJECT.\nOBJECT-STORAGE SECTION.\n01 A PIC X.\nEND CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS C.\n";
    let r = free(class);
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert!(r.to_xml(false).contains("<classObjectDefinition>"));
}

/// A concatenation expression of managed COBOL (GUID-CF8F85BD and GUID-03C3FE69 of Visual COBOL 8.0).
#[test]
fn concatenation_of_micro_focus() {
    let count = |statements: &str| {
        let r = free(&code(statements));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{statements}");
        let x = r.to_xml(false);
        // A statement which is not understood is only words.
        assert!(!x.contains("<verb>"), "{statements}\n{x}");
        x.matches("<concatenation>").count()
    };
    assert_eq!(count("DISPLAY C(I) & \": \""), 1);
    assert_eq!(count("DISPLAY \"A\" & B(1) & C OF D \"E\" F & G(1)"), 2);
    assert_eq!(count("SET A TO A(1:5) & \"-\" & A(7:)"), 1);
    assert_eq!(count("SET A TO \"Micro Focus \" & TYPE COBOLString::Split(B, 13, 7) & \"ly\""), 1);
    assert_eq!(count("DECLARE S AS STRING = A::B & \"!\""), 1);
    // Literals, of which all but the first can be constants, stay literals; a name first is not one.
    assert_eq!(count("DISPLAY \"A\" & \"B\" \"D\" & K"), 0);
    assert_eq!(count("DISPLAY K & \"C\""), 1);
    // A number too, which is not a string (GUID-03C3FE69).
    assert_eq!(count("SET A TO 23 & \" is a number\""), 0);
    assert_eq!(count("DISPLAY 23 & \" is a number\" & A"), 0);
}

/// It can be on several lines, with comments between them and numbers around them.
#[test]
fn exec_sql_include_on_several_lines() {
    let dir = Folder::new("sql-lines", &[("TAB.CPY", "       01 TAB-REC PIC X.\n")]);
    let program = |include: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{include}       PROCEDURE DIVISION.\n           STOP RUN.\n");
    let parsed = |include: &str| {
        let config = ParserConfig { preprocessing: true, copybook_paths: vec![dir.path().to_path_buf()], ..Default::default() };
        parse(&program(include), config)
    };
    for include in [
        "           EXEC SQL\n             INCLUDE TAB\n           END-EXEC.\n",
        // The period is not needed.
        "           EXEC SQL INCLUDE TAB END-EXEC\n",
        "           EXEC\n      * About it\n\n             SQL\n             INCLUDE\n             TAB\n           END-EXEC.\n",
        "000100     EXEC SQL                                                        SOMETEXT\n000200       INCLUDE TAB                                                   SOMETEXT\n000300     END-EXEC.                                                       SOMETEXT\n",
    ] {
        let r = parsed(include);
        assert_eq!(complaints(&r), Vec::<String>::new(), "{include}");
        assert_eq!(entries(&r), ["01 TAB-REC PIC X."], "{include}");
    }
    // Others stay as they are, also at the end of the source.
    let r = parsed("           EXEC SQL\n             BEGIN DECLARE SECTION\n           END-EXEC.\n       01 X PIC X.\n");
    assert_eq!((complaints(&r), entries(&r)), (Vec::new(), vec!["01 X PIC X.".to_string()]));
}

/// cobc 3.2 takes a copybook from elsewhere when the library does not have it, with a
/// warning; also when there is a folder of the library.
#[test]
fn copybooks_which_are_not_in_their_library() {
    let dir = Folder::new("library", &[("BOOK.cpy", "01 A PIC X.\n")]);
    std::fs::create_dir_all(dir.path().join("SUB")).unwrap();
    let source = data("COPY BOOK IN SUB. COPY BOOK OF NONE.");
    let config = |dialect: Option<&str>| ParserConfig {
        format: SourceFormat::FREE,
        preprocessing: true,
        copybook_paths: vec![dir.path().to_path_buf()],
        dialect: dialect.and_then(cobaltite_parser::Dialect::from_name),
        ..Default::default()
    };
    let r = parse(&source, config(Some("GC")));
    assert_eq!(r.preprocessing_problems, ["Copybook BOOK not found in library SUB, which is ignored", "Copybook BOOK not found in library NONE, which is ignored"]);
    assert_eq!(entries(&r).iter().filter(|e| e.contains('A')).count(), 2, "{:?}", entries(&r));
    let r = parse(&source, config(None));
    assert_eq!(r.preprocessing_problems.len(), 2);
    assert!(r.preprocessing_problems.iter().all(|p| p.starts_with("Missing copybook BOOK")), "{:?}", r.preprocessing_problems);
    // IBM in the z/OS UNIX shell: the library is an environment variable, and "If the
    // environment variable is not set, an error occurs" (p. 440 of the Programming Guide of
    // Enterprise COBOL 6.4); SUB and NONE are not set here.
    let r = parse(&source, config(Some("IBM")));
    assert_eq!(r.preprocessing_problems.len(), 2);
    for (problem, library) in r.preprocessing_problems.iter().zip(["SUB", "NONE"]) {
        assert!(problem.starts_with(&format!("COPY BOOK, library {library}: the environment variable {library}")) && problem.contains("p. 440"), "{problem}");
    }
    // Not found anywhere.
    let r = parse(&data("COPY OTHER IN SUB."), config(Some("GC")));
    assert_eq!(r.preprocessing_problems, ["Missing copybook OTHER in SUB"]);
}

/// Pro*COBOL: AT and a database before a statement, DECLARE DATABASE and DECLARE STATEMENT
/// (G 3-4 to 3-6, E-12, E-19, E-20); also AT, ALTER AUTHORIZATION and IN SYSDBA MODE of CONNECT.
#[test]
fn databases_of_pro_cobol() {
    let r = free(&code("EXEC SQL DECLARE REMOTE DATABASE END-EXEC. EXEC SQL AT REMOTE DECLARE S1 STATEMENT END-EXEC.
        EXEC SQL AT :DB-NAME DELETE FROM T1 WHERE C = :X END-EXEC. EXEC SQL AT REMOTE DECLARE C1 CURSOR FOR SELECT A FROM T2 END-EXEC.
        EXEC SQL AT REMOTE COMMIT RELEASE END-EXEC. EXEC SQL AT :DB-NAME EXECUTE IMMEDIATE :Q END-EXEC.
        EXEC SQL CONNECT :U IDENTIFIED BY :P AT :DB-NAME USING :S END-EXEC.
        EXEC SQL CONNECT :U IDENTIFIED BY :P ALTER AUTHORIZATION :NEW END-EXEC. EXEC SQL CONNECT :U IN SYSDBA MODE END-EXEC"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "atDatabase"), ["AT REMOTE", "AT :DB-NAME", "AT REMOTE", "AT REMOTE", "AT :DB-NAME", "AT :DB-NAME"]);
    assert_eq!(nodes(&r, "databaseName"), ["REMOTE", "REMOTE", "REMOTE", "REMOTE"]);
    assert_eq!(nodes(&r, "declareStatementStatement"), ["DECLARE S1 STATEMENT"]);
    assert_eq!(nodes(&r, "cursorName"), ["C1"]);
    assert_eq!(nodes(&r, "targetTable"), ["T1"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: a block of PL/SQL, which is not the EXECUTE of a statement named BEGIN; its
/// statements of SQL end at their semicolons (G E-28, chapter 6).
#[test]
fn blocks_of_pl_sql() {
    let r = free(&code("EXEC SQL EXECUTE BEGIN UPDATE EMP SET SAL = :SAL WHERE EMPNO = :EMPNO; END; END-EXEC.
        EXEC SQL EXECUTE DECLARE N NUMBER; BEGIN SELECT ENAME, JOB INTO :EMP-NAME:IND-NAME, :JOB FROM EMP WHERE EMPNO = :EMPNO;
        IF :EMP-NAME:IND-NAME IS NULL THEN RAISE NAME_MISSING; END IF; FOR R IN (SELECT A FROM T2) LOOP N := N + 1; END LOOP; END; END-EXEC.
        EXEC SQL EXECUTE S1 USING :X END-EXEC"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "plsqlBlockStatement").len(), 2);
    assert_eq!(nodes(&r, "plsqlSql"), ["UPDATE EMP SET SAL = :SAL WHERE EMPNO = :EMPNO", "SELECT ENAME, JOB INTO :EMP-NAME:IND-NAME, :JOB FROM EMP WHERE EMPNO = :EMPNO", "SELECT A FROM T2"]);
    assert_eq!(nodes(&r, "executeStatement"), ["EXECUTE S1 USING :X"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
    assert_eq!(nodes(&r, "plsqlBlock").len(), 2);
    assert_eq!(nodes(&r, "plsqlIf"), ["IF :EMP-NAME:IND-NAME IS NULL THEN RAISE NAME_MISSING; END IF;"]);
    assert_eq!(nodes(&r, "plsqlForLoop"), ["FOR R IN (SELECT A FROM T2) LOOP N := N + 1; END LOOP;"]);
    assert_eq!(nodes(&r, "plsqlAssignment"), ["N := N + 1;"]);
}

/// The structure of a block of PL/SQL (PL/SQL Language Reference 26, ch. 14, "Block", p. 15), and
/// a CASE expression in a condition; tests/plsql.rs has each element of chapter 14.
#[test]
fn structure_of_pl_sql() {
    let r = free(&code("EXEC SQL EXECUTE
          DECLARE
            N NUMBER(5) := 0;
            S VARCHAR2(200) DEFAULT 'DELETE FROM T1';
            C CONSTANT NUMBER NOT NULL := 1;
            E EXCEPTION;
            TYPE NAMES IS TABLE OF EMP.ENAME%TYPE INDEX BY BINARY_INTEGER;
            CURSOR CE (D NUMBER) IS SELECT ENAME FROM EMP WHERE DEPTNO = D;
            PROCEDURE LOG (M IN VARCHAR2) IS BEGIN INSERT INTO LOG VALUES (M); END LOG;
          BEGIN
            <<OUTER>>
            FOR I IN 1 .. :COUNT LOOP
              IF I > 10 THEN EXIT OUTER; ELSIF MOD(I, 2) = 0 THEN CONTINUE; ELSE N := N + I; END IF;
            END LOOP OUTER;
            FOR J IN 1..10 LOOP NULL; END LOOP;
            WHILE N > 0 LOOP N := N - 1; EXIT WHEN N = 5; END LOOP;
            LOOP NULL; EXIT; END LOOP;
            CASE :KIND WHEN 1 THEN :X := 'A'; WHEN 2 THEN NULL; ELSE RAISE E; END CASE;
            OPEN CE(10); FETCH CE INTO :NAME; CLOSE CE;
            OPEN :CV FOR SELECT * FROM DEPT;
            EXECUTE IMMEDIATE S;
            EXECUTE IMMEDIATE 'SELECT A FROM T3 WHERE B = :1' INTO :A USING IN :B, OUT :C;
            BEGIN UPDATE EMP SET SAL = SAL * 2; EXCEPTION WHEN NO_DATA_FOUND THEN NULL; END;
            LOG('done');
            DBMS_OUTPUT.PUT_LINE(N);
            COMMIT;
          EXCEPTION
            WHEN E OR TOO_MANY_ROWS THEN ROLLBACK; RAISE;
            WHEN OTHERS THEN :ERR := SQLCODE;
          END;
        END-EXEC.
        EXEC SQL EXECUTE BEGIN IF CASE WHEN :A = 1 THEN 1 END = 1 THEN DELETE FROM T4; END IF; END; END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "plsqlBlockStatement").len(), 2);
    // The outer block, the one in it, and the second statement.
    assert_eq!(nodes(&r, "plsqlBlock").len(), 3, "{}", r.to_xml(false));
    assert_eq!(nodes(&r, "plsqlVariableDeclaration").len(), 2);
    assert_eq!(nodes(&r, "plsqlConstantDeclaration").len(), 1);
    assert_eq!(nodes(&r, "plsqlExceptionDeclaration").len(), 1);
    assert_eq!(nodes(&r, "plsqlValue"), ["0", "'DELETE FROM T1'", "1"]);
    assert_eq!(nodes(&r, "plsqlTypeDefinition").len(), 1);
    assert_eq!(nodes(&r, "plsqlCursorDefinition").len(), 1);
    assert_eq!(nodes(&r, "plsqlProcedureDefinition").len(), 1);
    assert_eq!(nodes(&r, "plsqlLabel"), ["<<OUTER>>"]);
    assert_eq!(nodes(&r, "plsqlLoop").len(), 4);
    assert_eq!(nodes(&r, "plsqlForLoop").len(), 2);
    assert_eq!(nodes(&r, "plsqlWhileLoop").len(), 1);
    assert_eq!(nodes(&r, "plsqlIf").len(), 2);
    assert_eq!(nodes(&r, "plsqlCase").len(), 1);
    assert_eq!(nodes(&r, "plsqlCaseExpression"), ["CASE WHEN :A = 1 THEN 1 END"]);
    assert_eq!(nodes(&r, "plsqlDynamicText"), ["S", "'SELECT A FROM T3 WHERE B = :1'"]);
    assert_eq!(nodes(&r, "plsqlInto"), ["INTO :NAME", "INTO :A"]);
    assert_eq!(nodes(&r, "plsqlBind"), ["IN :B", "OUT :C"]);
    assert_eq!(nodes(&r, "plsqlCall"), ["LOG('done');", "DBMS_OUTPUT.PUT_LINE(N);"]);
    assert_eq!(nodes(&r, "plsqlAssignment"), ["N := N + I;", "N := N - 1;", ":X := 'A';", ":ERR := SQLCODE;"]);
    assert_eq!(nodes(&r, "plsqlHandler").len(), 3);
    assert_eq!(
        nodes(&r, "plsqlSql"),
        [
            "SELECT ENAME FROM EMP WHERE DEPTNO = D",
            "INSERT INTO LOG VALUES (M)",
            "SELECT * FROM DEPT",
            "UPDATE EMP SET SAL = SAL * 2",
            "COMMIT",
            "ROLLBACK",
            "DELETE FROM T4"
        ]
    );
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// OMITTED leaves out an argument of a function which has a prototype, and JAPANESE is a class
/// as DBCS and KANJI are (HRLHLHCLANU045F004, HRLHLHDBCS0ZU903 of Enterprise Developer 11.0).
#[test]
fn omitted_arguments_and_japanese() {
    let r = free(&code("MOVE FUNCTION F(A OMITTED B) TO A"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(r.to_xml(false).matches("<omitted>").count(), 1);
    let r = free(&code("IF A IS NOT JAPANESE DISPLAY A END-IF"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    let x = r.to_xml(false);
    let class = &x[x.find("<classType>").unwrap()..x.find("</classType>").unwrap()];
    assert!(class.contains("JAPANESE") && !class.contains("<name>"), "{class}");
}

/// Pro*COBOL: WHENEVER with NOTFOUND, STOP, DO PERFORM and DO CALL (G E-68, 8-11 to 8-13).
#[test]
fn whenever_of_pro_cobol() {
    let r = free(&code("EXEC SQL WHENEVER NOTFOUND DO PERFORM NO-MORE END-EXEC.
        EXEC SQL WHENEVER SQLERROR STOP END-EXEC.
        EXEC SQL WHENEVER SQLWARNING DO CALL \"SQL-ERROR\" USING WS-A WS-B.C END-EXEC.
        EXEC SQL WHENEVER NOT FOUND DO CALL 'NONE' END-EXEC"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "wheneverStatement").len(), 4);
    assert_eq!(nodes(&r, "hostLabel"), ["NO-MORE"]);
    assert_eq!(nodes(&r, "subprogramName"), ["\"SQL-ERROR\"", "'NONE'"]);
    assert_eq!(nodes(&r, "bareHostParameterName"), ["WS-A", "WS-B.C"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: RETURNING and RETURN after VALUES of INSERT and after WHERE of UPDATE and
/// DELETE, or after SET of UPDATE without WHERE (G 5-7, E-23, E-40, E-64). With a subquery it is
/// not allowed, so it is not parsed.
#[test]
fn returning_of_pro_cobol() {
    let r = free(&code("EXEC SQL INSERT INTO EMP (EMPNO, ENAME) VALUES (:EMPNO, :ENAME) RETURNING EMPNO, ENAME, DEPTNO
            INTO :NEW-EMP-NUMBER, :NEW-EMP-NAME, :DEPT END-EXEC.
        EXEC SQL UPDATE EMP SET SAL = :SAL WHERE EMPNO = :EMPNO RETURNING SAL * 2 INTO :NEW-SAL:IND-SAL END-EXEC.
        EXEC SQL UPDATE EMP SET SAL = SAL + 1, COMM = 0 RETURN SAL INTO :SAL END-EXEC.
        EXEC SQL DELETE FROM EMP WHERE EMPNO = :EMPNO RETURN ROWID INTO :RID END-EXEC.
        EXEC SQL DELETE FROM EMP WHERE CURRENT OF C1 RETURNING COUNT(*) INTO :N END-EXEC.
        EXEC SQL INSERT INTO EMP SELECT * FROM OLD END-EXEC.
        EXEC SQL INSERT INTO EMP SELECT * FROM OLD RETURNING EMPNO INTO :N END-EXEC"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "returningClause").len(), 5);
    assert_eq!(nodes(&r, "returningExpr"), ["EMPNO", "ENAME", "DEPTNO", "SAL * 2", "SAL", "ROWID", "COUNT(*)"]);
    assert_eq!(nodes(&r, "returningInto"), ["INTO :NEW-EMP-NUMBER, :NEW-EMP-NAME, :DEPT", "INTO :NEW-SAL:IND-SAL", "INTO :SAL", "INTO :RID", "INTO :N"]);
    // The table of INSERT is in the statement itself.
    assert_eq!(nodes(&r, "targetTable").len(), 4);
    // The last one has a host variable in what is not known.
    assert_eq!(nodes(&r, "unknown").iter().filter(|u| !u.is_empty()).count(), 1, "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: FOR :n before OPEN (G 7-12, E-51).
#[test]
fn for_of_open() {
    let r = free(&code("EXEC SQL FOR :N OPEN C1 END-EXEC. EXEC SQL FOR :LIMIT OPEN C2 USING :A, :T END-EXEC. EXEC SQL OPEN C3 END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "openStatement"), ["FOR :N OPEN C1", "FOR :LIMIT OPEN C2 USING :A, :T", "OPEN C3"]);
    assert_eq!(nodes(&r, "arrayRows"), ["FOR :N", "FOR :LIMIT"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: CALL ... INTO, the host variable which receives the returned value of a function,
/// with its indicator (G E-9, 6-16).
#[test]
fn call_into_of_pro_cobol() {
    let r = free(&code("EXEC SQL CALL mathpkge.fact(:N) INTO :FACT END-EXEC.
        EXEC SQL CALL mypkge.getsal(:EMP-NUMBER, :D-EMP-NUMBER, :EMP-NAME) INTO :SALARY INDICATOR :SAL-IND END-EXEC.
        EXEC SQL CALL raise_salary(:EMP-ID, :INCREASE) END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "callStatement").len(), 3);
    assert_eq!(nodes(&r, "callInto"), ["INTO :FACT", "INTO :SALARY INDICATOR :SAL-IND"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: COMMIT with COMMENT for the current transaction, and with FORCE for an in-doubt one
/// (G E-11, 3-17).
#[test]
fn commit_of_pro_cobol() {
    let r = free(&code("EXEC SQL COMMIT COMMENT 'In-doubt trans; notify Order Entry' END-EXEC.
        EXEC SQL COMMIT WORK FORCE '22.31.83', 5 END-EXEC.
        EXEC SQL COMMIT FORCE '22.31.83' END-EXEC.
        EXEC SQL COMMIT WORK RELEASE END-EXEC.
        EXEC SQL COMMIT COMMENT 'a' RELEASE END-EXEC.
        EXEC SQL COMMIT WORK COMMENT 'b' RELEASE END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "commitStatement").len(), 6);
    assert_eq!(nodes(&r, "commitComment"), ["COMMENT 'In-doubt trans; notify Order Entry'", "COMMENT 'a'", "COMMENT 'b'"]);
    assert_eq!(nodes(&r, "commitForce"), ["FORCE '22.31.83', 5", "FORCE '22.31.83'"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
    // COMMENT and FORCE are alternatives, and RELEASE follows COMMENT, not FORCE (G E-11).
    for text in ["COMMIT COMMENT 'a' FORCE 'b'", "COMMIT FORCE 'b' RELEASE"] {
        let r = free(&code(&format!("EXEC SQL {text} END-EXEC")));
        assert!(nodes(&r, "unknown").iter().any(|u| !u.is_empty()), "{text} was understood");
    }
}

/// Pro*COBOL: ROLLBACK FORCE of an in-doubt distributed transaction, as COMMIT FORCE, but without
/// the number (G 12.2, E-61 and 3-19); RELEASE does not come after it.
#[test]
fn rollback_force_of_pro_cobol() {
    let r = free(&code("EXEC SQL ROLLBACK WORK FORCE '1.2.3' END-EXEC.
        EXEC SQL ROLLBACK FORCE '25.33.86' END-EXEC.
        EXEC SQL ROLLBACK TO SAVEPOINT S1 END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "rollbackForce"), ["FORCE '1.2.3'", "FORCE '25.33.86'"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
    for text in ["ROLLBACK FORCE '1', 5", "ROLLBACK FORCE '1' RELEASE"] {
        let r = free(&code(&format!("EXEC SQL {text} END-EXEC")));
        assert!(nodes(&r, "unknown").iter().any(|u| !u.is_empty()), "{text} was understood");
    }
}

/// Oracle: ALTER SESSION SET with the parameters of the session (alter_session_set_clause::=, page
/// 106 of chapter 11 of the SQL Language Reference 23ai; several in one, page 110).
#[test]
fn alter_session_set_of_oracle() {
    let r = free(&code("EXEC SQL AT DB1 ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY' END-EXEC.
        EXEC SQL ALTER SESSION SET NLS_LANGUAGE = AMERICAN NLS_TERRITORY = 'JAPAN' END-EXEC.
        EXEC SQL ALTER SESSION SET OPTIMIZER_INDEX_COST_ADJ = 50 END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "sessionParameter"), ["NLS_DATE_FORMAT = 'YYYY'", "NLS_LANGUAGE = AMERICAN", "NLS_TERRITORY = 'JAPAN'", "OPTIMIZER_INDEX_COST_ADJ = 50"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Oracle: the literals of dates, timestamps and intervals (pages 66 to 71 of chapter 2 of the SQL
/// Language Reference 23ai), TRUE and FALSE (page 34 of chapter 2), and a BOOLEAN column alone as a
/// condition (pages 35 to 37 of chapter 2).
#[test]
fn datetime_and_boolean_literals_of_oracle() {
    let r = free(&code("EXEC SQL INSERT INTO T VALUES (DATE '2026-12-19',
          TIMESTAMP '2026-12-19 13:05:09.123', TIMESTAMP '2026-12-19 13:05:09.123 +09:00',
          INTERVAL '2-3' YEAR TO MONTH, INTERVAL '4 05:06:07.8' DAY TO SECOND,
          INTERVAL '123' YEAR(3), INTERVAL '4 5:12:10.222' DAY TO SECOND(3),
          INTERVAL '30.12345' SECOND(2,4), TRUE, FALSE) END-EXEC.
        EXEC SQL SELECT K INTO :N FROM T WHERE B END-EXEC.
        EXEC SQL SELECT K INTO :N FROM T WHERE NOT B AND C = 1 END-EXEC.
        EXEC SQL SELECT K INTO :N FROM T WHERE C1 OR TRUE END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "datetimeLiteral"), ["DATE '2026-12-19'", "TIMESTAMP '2026-12-19 13:05:09.123'", "TIMESTAMP '2026-12-19 13:05:09.123 +09:00'"]);
    assert_eq!(
        nodes(&r, "interval"),
        ["INTERVAL '2-3' YEAR TO MONTH", "INTERVAL '4 05:06:07.8' DAY TO SECOND", "INTERVAL '123' YEAR(3)", "INTERVAL '4 5:12:10.222' DAY TO SECOND(3)", "INTERVAL '30.12345' SECOND(2,4)"]
    );
    assert_eq!(nodes(&r, "booleanLiteral"), ["TRUE", "FALSE", "TRUE"]);
    assert_eq!(nodes(&r, "booleanCondition"), ["B", "B", "C1", "TRUE"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Oracle: CREATE SEQUENCE with its options (create_sequence::=, page 3 of chapter 15 of the SQL
/// Language Reference 23ai), and ORGANIZATION HEAP or INDEX of a table (physical_properties::=,
/// page 53 of chapter 15).
#[test]
fn sequences_and_organization_of_oracle() {
    let r = free(&code("EXEC SQL CREATE SEQUENCE CBL_SEQ END-EXEC.
        EXEC SQL CREATE SEQUENCE S.Q INCREMENT BY -1 START WITH 10 MAXVALUE 100 NOMINVALUE
          NOCYCLE CACHE 20 ORDER NOKEEP SCALE EXTEND GLOBAL END-EXEC.
        EXEC SQL CREATE TABLE T (K NUMBER(4) PRIMARY KEY, V VARCHAR2(10)) ORGANIZATION INDEX END-EXEC.
        EXEC SQL CREATE TABLE U (K NUMBER(4)) ORGANIZATION HEAP END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "sequenceDefinition").len(), 2);
    assert_eq!(nodes(&r, "sequenceOption").len(), 10);
    assert_eq!(nodes(&r, "organization"), ["ORGANIZATION INDEX", "ORGANIZATION HEAP"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
    // A table is not taken for a sequence.
    assert_eq!(nodes(&free(&code("EXEC SQL CREATE TABLE CYCLE (A NUMBER) END-EXEC.")), "sequenceDefinition").len(), 0);
}

/// Oracle: WITH READ ONLY and WITH CHECK OPTION of a subquery (subquery_restriction_clause::=, page
/// 205 of chapter 15 of the SQL Language Reference 23ai), and the model_clause (query_block::=, page
/// 41 of chapter 19, and model_clause::= to cell_assignment::=, pages 51 and 52), where MODEL is no
/// alias of the table.
#[test]
fn subquery_restriction_and_model_of_oracle() {
    let r = free(&code("EXEC SQL DELETE FROM (SELECT A FROM T WITH READ ONLY) END-EXEC.
        EXEC SQL DELETE FROM (SELECT A FROM T WITH CHECK OPTION CONSTRAINT C1) END-EXEC.
        EXEC SQL DELETE FROM (SELECT A FROM T MODEL
          DIMENSION BY (A) MEASURES (B) RULES (B[1] = 0)) END-EXEC.
        EXEC SQL SELECT A INTO :N FROM T MODEL IGNORE NAV RETURN UPDATED ROWS
          PARTITION BY (C) DIMENSION BY (A, D X) MEASURES (B, B * 2 E)
          RULES UPSERT ALL AUTOMATIC ORDER ITERATE (3) UNTIL (B[1] > 10)
          (B[1] = 0, UPDATE E[2, 3] = B[1] + 1) ORDER BY A END-EXEC.
        EXEC SQL SELECT MODEL INTO :N FROM T MODEL WHERE MODEL = 1 END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "subqueryRestriction"), ["WITH READ ONLY", "WITH CHECK OPTION CONSTRAINT C1"]);
    assert_eq!(nodes(&r, "model").len(), 2);
    assert_eq!(nodes(&r, "cellAssignment"), ["B[1]", "B[1]", "E[2, 3]"]);
    assert_eq!(nodes(&r, "cellReference"), ["B[1]", "B[1]"]);
    assert_eq!(nodes(&r, "correlationName"), ["MODEL"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: cursor variables, runtime contexts, ENABLE THREADS and the statements of LOBs
/// (G E-7, E-10, E-14, E-15, E-27, E-33, E-37, E-42 to E-50, 13-8 to 13-18).
#[test]
fn handles_and_lobs_of_pro_cobol() {
    let r = free(&code("EXEC SQL ALLOCATE :CUR END-EXEC.
        EXEC SQL FETCH :CUR INTO :NAME, :N END-EXEC.
        EXEC SQL CLOSE :CUR END-EXEC.
        EXEC SQL FREE :CUR END-EXEC.
        EXEC SQL FOR :K ALLOCATE :BLOBS END-EXEC.
        EXEC SQL ENABLE THREADS END-EXEC.
        EXEC SQL CONTEXT ALLOCATE :CTX END-EXEC.
        EXEC SQL CONTEXT USE :CTX END-EXEC.
        EXEC SQL CONTEXT USE DEFAULT END-EXEC.
        EXEC SQL CONTEXT FREE :CTX END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "cursorVariable"), [":CUR", ":CUR"]);
    assert_eq!(nodes(&r, "allocateHostStatement"), ["ALLOCATE :CUR", "FOR :K ALLOCATE :BLOBS"]);
    assert_eq!(nodes(&r, "freeHostStatement"), ["FREE :CUR"]);
    assert_eq!(nodes(&r, "enableThreadsStatement"), ["ENABLE THREADS"]);
    assert_eq!(nodes(&r, "contextAllocate"), ["ALLOCATE :CTX"]);
    assert_eq!(nodes(&r, "contextUse"), ["USE :CTX", "USE DEFAULT"]);
    assert_eq!(nodes(&r, "contextFree"), ["FREE :CTX"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
    let lobs = [
        "LOB APPEND :SRC TO :DST",
        "LOB ASSIGN :SRC TO :DST",
        "LOB CLOSE :SRC",
        "LOB COPY :AMT FROM :SRC AT :SOFF TO :DST AT :DOFF",
        "LOB CREATE TEMPORARY :SRC",
        "LOB DESCRIBE :SRC GET CHUNKSIZE, LENGTH, ISOPEN INTO :A, :B INDICATOR :BI, :C",
        "LOB DISABLE BUFFERING :SRC",
        "LOB ENABLE BUFFERING :SRC",
        "LOB ERASE :AMT FROM :SRC AT :SOFF",
        "LOB FILE CLOSE ALL",
        "LOB FILE SET :FILE DIRECTORY = :ALIAS, FILENAME = :NAME",
        "LOB FLUSH BUFFER :SRC FREE",
        "LOB FREE TEMPORARY :SRC",
        "LOB LOAD :AMT FROM FILE :FILE AT :SOFF INTO :DST AT :DOFF",
        "LOB OPEN :SRC READ ONLY",
        "LOB OPEN :SRC READ WRITE",
        "LOB OPEN :SRC",
        "LOB READ :AMT FROM :SRC AT :SOFF INTO :BUF WITH LENGTH :LEN",
        "LOB TRIM :SRC TO :NEWLEN",
        "LOB WRITE APPEND LAST :AMT FROM :BUF WITH LENGTH :LEN INTO :DST AT :DOFF",
        "LOB WRITE :AMT FROM :BUF INTO :DST",
    ];
    for text in lobs {
        let r = free(&code(&format!("EXEC SQL AT :DB {text} END-EXEC.")));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{text}");
        assert_eq!(nodes(&r, "lobStatement"), [text], "{text}");
        assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{text}: {:?}", nodes(&r, "unknown"));
    }
    // The attributes of DESCRIBE are those of the manual (E-45, 13-18).
    let r = free(&code("EXEC SQL LOB DESCRIBE :SRC GET COLOR INTO :A END-EXEC."));
    assert!(nodes(&r, "unknown").iter().any(|u| !u.is_empty()), "COLOR was understood");
}

/// Pro*COBOL: the partition of the table which INSERT, UPDATE and DELETE change (G E-23, E-40, E-64).
#[test]
fn partition_of_pro_cobol() {
    let r = free(&code("EXEC SQL DELETE FROM EMP PARTITION (P1) WHERE N = :N END-EXEC.
        EXEC SQL UPDATE DEPT PARTITION (P2) SET N = 1 END-EXEC.
        EXEC SQL INSERT INTO LOG PARTITION (P3) VALUES (1) END-EXEC.
        EXEC SQL DELETE FROM EMP WHERE N = :N END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "targetPartition"), ["PARTITION (P1)", "PARTITION (P2)", "PARTITION (P3)"]);
    assert_eq!(nodes(&r, "targetTable"), ["EMP PARTITION (P1)", "DEPT PARTITION (P2)", "EMP"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: a subquery as the table of INSERT, UPDATE and DELETE (G E-23, E-40, E-64).
#[test]
fn subquery_as_the_table() {
    let r = free(&code("EXEC SQL DELETE FROM (SELECT A, T.B FROM T WHERE A = :N) WHERE B = 1 END-EXEC.
        EXEC SQL UPDATE (SELECT A FROM T) SET A = 1 END-EXEC.
        EXEC SQL INSERT INTO (SELECT * FROM U) VALUES (1) END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "targetTable").len(), 2);
    assert_eq!(nodes(&r, "subquery"), ["(SELECT A, T.B FROM T WHERE A = :N)", "(SELECT A FROM T)", "(SELECT * FROM U)"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: EXPLAIN PLAN, AUDIT, NOAUDIT, ANALYZE and COMMENT ON, whose syntax is that of the
/// SQL Language Reference 23, as the Pro*COBOL Programmer's Guide only names them (Table 2-1).
#[test]
fn explain_and_auditing_statements() {
    let r = free(&code("EXEC SQL EXPLAIN PLAN SET STATEMENT_ID = 'X' INTO PLAN_TABLE FOR SELECT A FROM T WHERE A = :N END-EXEC.
        EXEC SQL EXPLAIN PLAN FOR UPDATE T SET A = 1 END-EXEC.
        EXEC SQL AUDIT SELECT TABLE, UPDATE TABLE BY hr, oe WHENEVER NOT SUCCESSFUL END-EXEC.
        EXEC SQL AUDIT POLICY pol BY USERS WITH GRANTED ROLES DBA, APP_ROLE WHENEVER SUCCESSFUL END-EXEC.
        EXEC SQL AUDIT SELECT ON hr.employees WHENEVER SUCCESSFUL END-EXEC.
        EXEC SQL AUDIT CONTEXT NAMESPACE userenv ATTRIBUTES current_user, db_name BY hr END-EXEC.
        EXEC SQL NOAUDIT SELECT ON hr.employees BY hr WHENEVER NOT SUCCESSFUL END-EXEC.
        EXEC SQL NOAUDIT POLICY pol BY hr END-EXEC.
        EXEC SQL ANALYZE TABLE orders PARTITION (P1) COMPUTE STATISTICS FOR ALL INDEXED COLUMNS SIZE 2 END-EXEC.
        EXEC SQL ANALYZE INDEX inv_ix VALIDATE STRUCTURE CASCADE ONLINE END-EXEC.
        EXEC SQL ANALYZE TABLE customers LIST CHAINED ROWS INTO chained_rows END-EXEC.
        EXEC SQL ANALYZE CLUSTER personnel DELETE STATISTICS END-EXEC.
        EXEC SQL COMMENT ON TABLE hr.employees IS 'People' END-EXEC.
        EXEC SQL COMMENT ON COLUMN hr.employees.job_id IS 'Job' END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "explainPlanStatement").len(), 2);
    assert_eq!(nodes(&r, "auditStatement").len(), 4);
    assert_eq!(nodes(&r, "noauditStatement").len(), 2);
    assert_eq!(nodes(&r, "analyzeStatement").len(), 4);
    assert_eq!(nodes(&r, "commentStatement").len(), 2);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// Pro*COBOL: EXEC SQL VAR and ARRAYLEN (G 4-34 to 4-36, E-66, 6-12, 6-13).
#[test]
fn var_and_arraylen_of_pro_cobol() {
    let r = free(&data("01 BONUS PIC S9(6)V99 DISPLAY SIGN LEADING SEPARATE OCCURS 100 TIMES.
        01 MY-DIM PIC S9(9) COMP.
        01 MY-LONG-VARCHAR.
            05 UC-LEN PIC S9(9) COMP.
            05 UC-ARR PIC X(6000).
        01 BUFFER PIC X(8192).
        01 NAME-FIELD PIC X(11).
        01 RAW-NUM PIC X(200).
        01 ONLY-BUF PIC X(512).
        EXEC SQL VAR BONUS IS DISPLAY(8,2) END-EXEC.
        EXEC SQL VAR MY-LONG-VARCHAR IS LONG VARCHAR(6000) END-EXEC.
        EXEC SQL VAR BUFFER IS LONG RAW CONVBUFSZ IS (1024) END-EXEC.
        EXEC SQL VAR NAME-FIELD IS STRING (11) END-EXEC.
        EXEC SQL VAR RAW-NUM IS RAW (200) END-EXEC.
        EXEC SQL VAR ONLY-BUF CONVBUFSZ (512) END-EXEC.
        EXEC SQL ARRAYLEN BONUS (MY-DIM) END-EXEC.
        EXEC SQL ARRAYLEN BONUS (MY-DIM) EXECUTE END-EXEC."));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "varStatement").len(), 6);
    assert_eq!(nodes(&r, "arraylenStatement").len(), 2);
    assert_eq!(nodes(&r, "externalDataType"), ["DISPLAY", "LONG VARCHAR", "LONG RAW", "STRING", "RAW"]);
    assert!(nodes(&r, "unknown").iter().all(String::is_empty), "{:?}", nodes(&r, "unknown"));
}

/// The commands which CICS API 呼び出し of Enterprise Developer 11.0 lists and the grammar did not
/// know: GDS, which it supports, and FEPI and TRACE, which it does not.
#[test]
fn commands_of_cics_of_enterprise_developer() {
    let r = free(&code("EXEC CICS GDS ALLOCATE SYSID('S1') CONVID(C) RETCODE(R) END-EXEC
        EXEC CICS FEPI ALLOCATE POOL('P') END-EXEC
        EXEC CICS TRACE ON SYSTEM END-EXEC"));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(nodes(&r, "cicsStatement").len(), 3);
}

/// Every problem of preprocessing carries the place of the statement or token it is about, in the same
/// order and with the same text as `preprocessing_problems`: a missing copybook is at its COPY statement
/// (HRLHLHCOMP02), and a warning given by directives from outside the source, which no statement of the
/// source tells, has no place (PANVALET with LIBRARIAN, HRCDRHCDIR93).
#[test]
fn preprocessing_problems_have_places_hrlhlhcomp02_hrcdrhcdir93() {
    let dir = std::env::temp_dir().join(format!("cobaltite-problem-places-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mf = Some(Dialect::from_name("MF").unwrap());
    let file = dir.join("PROG.cbl");
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY missing.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    std::fs::write(&file, source).unwrap();
    let config = ParserConfig { format: SourceFormat::FIXED, preprocessing: true, working_folder: Some(dir.clone()), strict: mf, dialect: mf, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_file(&file).unwrap();
    assert_eq!(r.preprocessing.iter().map(|p| p.text.clone()).collect::<Vec<_>>(), r.preprocessing_problems);
    assert_eq!(r.preprocessing.len(), 1, "{:?}", r.preprocessing);
    let p = &r.preprocessing[0];
    assert!(p.text.contains("Missing copybook missing") && p.text.contains("HRLHLHCOMP02"), "{}", p.text);
    let at = p.place.as_ref().expect("a place");
    assert_eq!((Path::new(&at.file).file_name().unwrap().to_string_lossy().as_ref(), at.line, at.column), ("PROG.cbl", 5, 8), "{at:?}");
    // A warning which directives from outside the source give: no place.
    let directives = Directives { outside: vec!["LIBRARIAN\"2\"".to_string(), "PANVALET\"2\"".to_string()], ..Default::default() };
    let both = Dialect::from_name("MF").unwrap().with_outside(&directives).unwrap();
    let config = ParserConfig { format: SourceFormat::FIXED, preprocessing: true, working_folder: Some(dir.clone()), dialect: Some(both), ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_file(&file).unwrap();
    assert_eq!(r.preprocessing.iter().map(|p| p.text.clone()).collect::<Vec<_>>(), r.preprocessing_problems);
    assert!(r.preprocessing.iter().any(|p| p.text.contains("PANVALET and LIBRARIAN together") && p.text.contains("HRCDRHCDIR93") && p.place.is_none()), "{:?}", r.preprocessing);
    let _ = std::fs::remove_dir_all(&dir);
}

/// In EXEC SQL a REPLACE is a word of SQL, of CREATE OR REPLACE (PL/SQL Language Reference 19, ch. 15) or the function REPLACE, and
/// none of the statement: nothing is said of it. After END-EXEC it is the statement again, applied, and reported where it is wrong.
#[test]
fn replace_in_exec_sql_is_no_replace_statement() {
    let parse = |rest: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(9).\nPROCEDURE DIVISION.\n{rest}\n    STOP RUN.\n");
        let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, ..Default::default() };
        CobolParser::new(config).unwrap().parse_string(&source)
    };
    let sql = "EXEC SQL CREATE OR REPLACE PROCEDURE Q IS BEGIN NULL; END; END-EXEC.
        EXEC SQL SELECT REPLACE (NAME, 'A', 'B') INTO :A FROM T END-EXEC.
        EXECUTE
        SQL CREATE OR
        REPLACE VIEW V AS SELECT 1 X FROM DUAL END-EXEC.";
    assert_eq!(parse(sql).preprocessing_problems, Vec::<String>::new());
    let applied = parse(&format!("{sql}\nREPLACE ==OLD-WORD== BY ==A==.\nDISPLAY OLD-WORD.\nREPLACE OFF."));
    assert_eq!(applied.preprocessing_problems, Vec::<String>::new());
    let wrong = parse(&format!("{sql}\nREPLACE NOTHING.\nDISPLAY A."));
    assert_eq!(wrong.preprocessing_problems.len(), 1, "{:?}", wrong.preprocessing_problems);
    assert!(wrong.preprocessing_problems[0].contains("Could not parse REPLACE NOTHING"), "{:?}", wrong.preprocessing_problems);
}
