//! DL/I of IMS, with what it has from a description of the input.

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_at(source, Default::default(), &[])
}

/// The same with the rules of `dialect` and the `levels` of `--unspecified`.
fn lowered_at(source: &str, dialect: cobaltite_semantics::Dialect, levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let rules: std::sync::Arc<cobaltite_semantics::Rules> = rules.into();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules, ..Default::default() });
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// With `DLI{...}` for a command.
fn program(data: &str, linkage: &str, using: &str, procedure: &str) -> String {
    let procedure = procedure.replace("DLI{", "EXEC DLI ").replace("CICS{", "EXEC CICS ").replace('}', " END-EXEC");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{CALLS}\n{data}\nLINKAGE SECTION.\n{linkage}\n\
        PROCEDURE DIVISION{using}.\n{procedure}\n"
    )
}

const CALLS: &str = "01 GU PIC X(4) VALUE 'GU'. 01 GHU PIC X(4) VALUE 'GHU'. 01 GN PIC X(4) VALUE 'GN'. 01 GHN PIC X(4) VALUE 'GHN'.
01 GNP PIC X(4) VALUE 'GNP'. 01 ISRT PIC X(4) VALUE 'ISRT'. 01 REPL PIC X(4) VALUE 'REPL'. 01 DLET PIC X(4) VALUE 'DLET'.
01 PURG PIC X(4) VALUE 'PURG'. 01 CHKP PIC X(4) VALUE 'CHKP'. 01 ROLB PIC X(4) VALUE 'ROLB'. 01 CHNG PIC X(4) VALUE 'CHNG'.
01 AREA PIC X(20). 01 AREA2 PIC X(20).";

const SSAS: &str = "01 UNQ-CUST PIC X(9) VALUE 'CUST'. 01 UNQ-ORDER PIC X(9) VALUE 'ORDER'. 01 UNQ-NOTE PIC X(9) VALUE 'NOTE'.
01 Q-CUST. 05 FILLER PIC X(19) VALUE 'CUST    (CUSTNO  = '. 05 Q-CUSTNO PIC X(3). 05 FILLER PIC X VALUE ')'.
01 Q-ORDER. 05 FILLER PIC X(19) VALUE 'ORDER   (ORDNO   = '. 05 Q-ORDNO PIC X(4). 05 FILLER PIC X VALUE ')'.
01 D-CUST. 05 FILLER PIC X(21) VALUE 'CUST    *D(CUSTNO  = '. 05 D-CUSTNO PIC X(3). 05 FILLER PIC X VALUE ')'.";

const DB_PCB: &str = "01 PCB. 05 DBD PIC X(8). 05 LEV PIC XX. 05 ST PIC XX. 05 PROC PIC X(4). 05 FILLER PIC X(4). 05 SEG PIC X(8).
05 KFBL PIC 9(9) COMP. 05 NSENS PIC 9(9) COMP. 05 KFB PIC X(7).";

const SHOP: &str = r#"
[[ims.pcbs]]
type = "db"
name = "SHOP"
database = "SHOPDB"
procopt = "AP"
[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 10, key = { name = "CUSTNO", start = 1, length = 3 }, fields = [{ name = "CNAME", start = 4, length = 7 }] },
  { name = "ORDER", parent = "CUST", length = 8, key = { name = "ORDNO", start = 1, length = 4 } },
  { name = "ITEM", parent = "ORDER", length = 6 },
  { name = "NOTE", parent = "CUST", length = 5 },
]
records = [
  ["CUST", "001ALICE  "], ["ORDER", "0001AAAA"], ["ITEM", "ITEM01"], ["ITEM", "ITEM02"], ["ORDER", "0002BBBB"], ["NOTE", "NOTE1"],
  ["CUST", "002BOB    "], ["NOTE", "NOTE2"],
  ["CUST", "003CAROL  "], ["ORDER", "0003CCCC"],
]
"#;

/// What comes out, or also why it ended early.
fn outcome(toml: &str, source: &str) -> (String, Result<i32, String>, Described) {
    outcome_at(toml, source, Default::default(), &[])
}

fn outcome_at(toml: &str, source: &str, dialect: cobaltite_semantics::Dialect, levels: &[&str]) -> (String, Result<i32, String>, Described) {
    let toml = format!("format = 1\n{toml}");
    let description = Description::parse(&toml, "in.toml", Path::new("")).unwrap_or_else(|e| panic!("{e}\n{toml}"));
    let mut d = Described::new(description);
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let programs = lowered_at(source, dialect, levels).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result, d)
}

#[track_caller]
fn check(toml: &str, source: &str, expected: &str) {
    let (out, result, d) = outcome(toml, source);
    assert_eq!((trimmed(&out).as_str(), result), (trimmed(expected).as_str(), Ok(0)), "{source}");
    assert_eq!(d.unused(), Vec::<String>::new());
}

/// Without the spaces at the ends of the lines.
fn trimmed(text: &str) -> String {
    text.lines().map(|l| format!("{}\n", l.trim_end())).collect()
}

#[track_caller]
fn fails(toml: &str, source: &str, expected: &str) {
    let (out, result, _) = outcome(toml, source);
    let error = result.unwrap_err();
    assert!(error.contains(expected), "{error}\n{out}\n{source}");
}

#[track_caller]
fn refused(source: &str, expected: &str) {
    let errors = lowered(source).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

fn shop() -> String {
    format!("[ims]\n{SHOP}")
}

/// A batch program which gets its PCB with ENTRY 'DLITCBL'.
fn batch(procedure: &str) -> String {
    program(SSAS, DB_PCB, "", &format!("ENTRY 'DLITCBL' USING PCB.\n{procedure}\nGOBACK."))
}

#[test]
fn the_pcb_when_the_program_starts() {
    let source = batch("DISPLAY DBD '|' LEV '|' ST '|' PROC '|' SEG '|' NSENS.");
    check(&shop(), &source, "SHOPDB  |00|  |AP  |HIDAM   |000000004\n");
}

#[test]
fn get_next_goes_through_the_database() {
    let source = batch(
        "PERFORM UNTIL ST = 'GB'
           MOVE SPACES TO AREA
           CALL 'CBLTDLI' USING GN PCB AREA
           IF ST = 'GB' DISPLAY ST '|' LEV '|' SEG '|'
           ELSE DISPLAY ST '|' LEV '|' SEG '|' AREA(1:10) '|' KFB(1:KFBL) END-IF
         END-PERFORM",
    );
    let expected = "  |01|CUST    |001ALICE  |001
  |02|ORDER   |0001AAAA  |0010001
  |03|ITEM    |ITEM01    |0010001
  |03|ITEM    |ITEM02    |0010001
GA|02|ORDER   |0002BBBB  |0010002
GK|02|NOTE    |NOTE1     |001
GA|01|CUST    |002BOB    |002
  |02|NOTE    |NOTE2     |002
GA|01|CUST    |003CAROL  |003
  |02|ORDER   |0003CCCC  |0030003
GB|00|        |
";
    check(&shop(), &source, expected);
}

#[test]
fn get_unique_and_get_next_in_parent() {
    let source = batch(
        "MOVE '001' TO Q-CUSTNO
         CALL 'CBLTDLI' USING GU PCB AREA Q-CUST
         DISPLAY ST '|' SEG '|' AREA(1:10)
         PERFORM UNTIL ST = 'GE'
           MOVE SPACES TO AREA
           CALL 'CBLTDLI' USING GNP PCB AREA
           IF ST NOT = 'GE' DISPLAY ST '|' SEG '|' AREA(1:8) END-IF
         END-PERFORM
         DISPLAY ST
         CALL 'CBLTDLI' USING GNP PCB AREA UNQ-NOTE
         DISPLAY ST
         MOVE '009' TO Q-CUSTNO
         CALL 'CBLTDLI' USING GU PCB AREA Q-CUST
         DISPLAY ST '|' LEV
         MOVE '003' TO Q-CUSTNO
         MOVE '0004' TO Q-ORDNO
         CALL 'CBLTDLI' USING GU PCB AREA Q-CUST Q-ORDER
         DISPLAY ST '|' LEV '|' SEG '|' KFB(1:KFBL)
         CALL 'CBLTDLI' USING GNP PCB AREA
         DISPLAY ST",
    );
    let expected = "  |CUST    |001ALICE
  |ORDER   |0001AAAA
  |ITEM    |ITEM01
  |ITEM    |ITEM02
GA|ORDER   |0002BBBB
GK|NOTE    |NOTE1
GE
GE
GE|00
GE|01|CUST    |003
GP
";
    check(&shop(), &source, expected);
}

#[test]
fn changes_with_hold() {
    let source = batch(
        "MOVE '001' TO Q-CUSTNO MOVE '0002' TO Q-ORDNO
         CALL 'CBLTDLI' USING REPL PCB AREA
         DISPLAY ST
         CALL 'CBLTDLI' USING GHU PCB AREA Q-CUST Q-ORDER
         MOVE 'ZZZZ' TO AREA(5:4)
         CALL 'CBLTDLI' USING REPL PCB AREA
         DISPLAY ST
         CALL 'CBLTDLI' USING GHU PCB AREA Q-CUST Q-ORDER
         MOVE '9' TO AREA(1:1)
         CALL 'CBLTDLI' USING REPL PCB AREA
         DISPLAY ST
         MOVE '002' TO Q-CUSTNO
         CALL 'CBLTDLI' USING GHU PCB AREA Q-CUST UNQ-NOTE
         CALL 'CBLTDLI' USING DLET PCB AREA
         DISPLAY ST
         CALL 'CBLTDLI' USING DLET PCB AREA
         DISPLAY ST
         MOVE '0009XXXX' TO AREA
         CALL 'CBLTDLI' USING ISRT PCB AREA Q-CUST UNQ-ORDER
         DISPLAY ST '|' SEG '|' KFB(1:KFBL)
         CALL 'CBLTDLI' USING ISRT PCB AREA Q-CUST UNQ-ORDER
         DISPLAY ST
         MOVE '000NEW    ' TO AREA
         CALL 'CBLTDLI' USING ISRT PCB AREA UNQ-CUST
         DISPLAY ST
         CALL 'CBLTDLI' USING GU PCB AREA UNQ-CUST
         DISPLAY SEG '|' AREA(1:10)
         PERFORM UNTIL ST = 'GB'
           MOVE SPACES TO AREA
           CALL 'CBLTDLI' USING GN PCB AREA
           IF ST NOT = 'GB' DISPLAY SEG '|' AREA(1:10) END-IF
         END-PERFORM",
    );
    let expected = "DJ

DA

DJ
  |ORDER   |0020009
II

CUST    |000NEW
CUST    |001ALICE
ORDER   |0001AAAA
ITEM    |ITEM01
ITEM    |ITEM02
ORDER   |0002ZZZZ
NOTE    |NOTE1
CUST    |002BOB
ORDER   |0009XXXX
CUST    |003CAROL
ORDER   |0003CCCC
";
    check(&shop(), &source, expected);
}

#[test]
fn path_calls_and_command_codes() {
    let source = batch(
        "MOVE '001' TO D-CUSTNO
         CALL 'CBLTDLI' USING GU PCB AREA D-CUST UNQ-ORDER
         DISPLAY ST '|' AREA(1:18)
         MOVE SPACES TO AREA
         CALL 'CBLTDLI' USING GN PCB AREA 'ORDER   *L '
         DISPLAY ST '|' AREA(1:8)
         CALL 'CBLTDLI' USING GU PCB AREA 'CUST    *X '
         DISPLAY ST
         CALL 'CBLTDLI' USING GU PCB AREA 'NOSUCH   '
         DISPLAY ST
         CALL 'CBLTDLI' USING GU PCB AREA 'CUST    (CNAME   >=BOB    )'
         DISPLAY ST '|' AREA(1:10)
         CALL 'CBLTDLI' USING GU PCB AREA 'CUST    (NOFIELD = 001)'
         DISPLAY ST",
    );
    let expected = "  |001ALICE  0001AAAA
  |0002BBBB
AJ
AC
  |002BOB
AK
";
    check(&shop(), &source, expected);
}

#[test]
fn the_aib_names_the_pcb() {
    let data = format!("{SSAS}\n01 AIB. 05 AIBID PIC X(8) VALUE 'DFSAIB'. 05 AIBLEN PIC 9(9) COMP VALUE 128. 05 AIBSFUNC PIC X(8).
05 AIBRSNM1 PIC X(8). 05 FILLER PIC X(16). 05 AIBOALEN PIC 9(9) COMP VALUE 20. 05 AIBOAUSE PIC 9(9) COMP. 05 FILLER PIC X(12).
05 AIBRETRN PIC 9(9) COMP. 05 AIBREASN PIC 9(9) COMP. 05 FILLER PIC X(4). 05 AIBRSA1 USAGE POINTER. 05 FILLER PIC X(48).");
    let procedure = "MOVE 'SHOP' TO AIBRSNM1
        CALL 'AIBTDLI' USING GN AIB AREA
        DISPLAY AIBRETRN '|' AIBOAUSE '|' AREA(1:10)
        SET ADDRESS OF PCB TO AIBRSA1
        DISPLAY DBD '|' LEV '|' SEG
        MOVE 'OTHER' TO AIBRSNM1
        CALL 'AIBTDLI' USING GN AIB AREA
        DISPLAY AIBRETRN '|' AIBREASN";
    let source = program(&data, DB_PCB, "", procedure);
    check(&shop(), &source, "000000000|000000010|001ALICE\nSHOPDB  |01|CUST\n000000260|000000520\n");
}

#[test]
fn exec_dli_in_a_batch_program() {
    let data = "01 NEWC PIC X(10) VALUE '004DAVE   '.";
    let procedure = "DLI{GU USING PCB(2) SEGMENT(CUST) WHERE(CUSTNO = '002') INTO(AREA)}.
        DISPLAY DIBSTAT '|' DIBSEGM '|' DIBSEGLV '|' DIBKFBL '|' AREA(1:10).
        DLI{GN SEGMENT(CUST) INTO(AREA)}.
        DISPLAY DIBSTAT '|' AREA(1:10).
        DLI{GN SEGMENT(CUST) INTO(AREA)}.
        DISPLAY DIBSTAT.
        DLI{GU SEGMENT(CUST) WHERE(CUSTNO = '009') INTO(AREA)}.
        DISPLAY DIBSTAT.
        DLI{ISRT SEGMENT(CUST) FROM(NEWC)}.
        DISPLAY DIBSTAT '|' DIBSEGM.
        DLI{GU SEGMENT(CUST) WHERE(CUSTNO = '001') INTO(AREA) SEGMENT(ORDER) INTO(AREA2)}.
        DISPLAY DIBSTAT '|' AREA(1:10) '|' AREA2(1:8).
        DLI{GU SEGMENT(CUST) KEYS('004') INTO(AREA)}.
        MOVE 'X' TO AREA(5:1).
        DLI{REPL SEGMENT(CUST) FROM(AREA)}.
        DLI{GU SEGMENT(CUST) WHERE(CUSTNO >= '004') INTO(AREA2)}.
        DISPLAY DIBSTAT '|' AREA2(1:10).
        DLI{DLET SEGMENT(CUST) FROM(AREA2)}.
        DLI{GU SEGMENT(CUST) WHERE(CUSTNO >= '004') INTO(AREA2)}.
        DISPLAY DIBSTAT.
        DLI{CHKP ID('CHK1')}.
        DLI{QUERY USING PCB(2)}.
        DISPLAY DIBDBDNM '|' DIBDBORG.";
    let expected = "  |CUST    |01|+0003|002BOB
  |003CAROL
GB
GE
  |CUST
  |001ALICE  |0001AAAA
  |004DXVE
GE
DL/I CHKP 'CHK1'
SHOPDB  |HIDAM
";
    check(&format!("[ims]\n[[ims.pcbs]]\ntype = 'io'\n{SHOP}"), &program(data, "", "", procedure), expected);
}

/// Without its length a group with OCCURS DEPENDING ON has that by the number of its occurrences in EXEC DLI, and KEYFEEDBACK with the
/// number in it and nothing behind it the greatest, as a sending and a receiving item of COBOL (Enterprise COBOL 6.4 Language Reference,
/// pp. 205 and 206). A part by reference modification has its own.
#[test]
fn groups_with_occurs_depending_on_without_their_length_p_205() {
    let data = "01 USED PIC 9 VALUE 7.\n01 K.\n 05 KC PIC X OCCURS 1 TO 7 DEPENDING ON USED.\n01 KF.\n 05 KN PIC 9.\n 05 KT PIC X OCCURS 1 TO 7 DEPENDING ON KN.";
    // LOG needs the I/O PCB, which is the first.
    let shop = format!("[ims]\n[[ims.pcbs]]\ntype = 'io'\n{SHOP}");
    let run = |procedure: &str, expected: &str| check(&shop, &program(data, "", "", procedure), expected);
    run("MOVE 'ABCDEFG' TO K. MOVE 3 TO USED. DLI{LOG FROM(K)}. DLI{LOG FROM(K) LENGTH(5)}.", "DL/I LOG 'ABC'\nDL/I LOG 'ABCDE'\n");
    run("MOVE '1abcdefg' TO KF. MOVE 2 TO KN. DLI{LOG FROM(KF)}.", "DL/I LOG '2ab'\n");
    run("MOVE 'ABCDEFG' TO AREA. DLI{LOG FROM(AREA(2:3))}.", "DL/I LOG 'BCD'\n");
    let get = |keys: &str| format!("MOVE '0029999' TO K. MOVE 3 TO USED. DLI{{GU USING PCB(2) SEGMENT(CUST) KEYS({keys}) INTO(AREA)}}. DISPLAY DIBSTAT '|' AREA(1:10).");
    run(&get("K"), "  |002BOB\n");
    run(&get("K(1:3)"), "  |002BOB\n");
    let feedback = |set: &str, item: &str| format!("{set} DLI{{GU USING PCB(2) KEYFEEDBACK({item}) SEGMENT(CUST) WHERE(CUSTNO = '002') INTO(AREA)}}. DISPLAY DIBSTAT '|' {item}.");
    run(&feedback("MOVE 3 TO USED.", "K"), "  |002\n");
    // The number is in it: the greatest length, whatever it was.
    let whole = feedback("MOVE 1 TO KN.", "KF").replace("DISPLAY DIBSTAT '|' KF", "DISPLAY DIBSTAT '|' KN KT(1) KT(2)");
    run(&whole, "  |002\n");
    // "If the area is not long enough, the key is truncated" (SC18-7811-02, p. 38); DIBKFBL has "the actual length of the full
    // concatenated key" (p. 8).
    for (used, option) in [(2, "KEYFEEDBACK(K)"), (7, "KEYFEEDBACK(K(1:2))"), (7, "KEYFEEDBACK(K) FEEDBACKLEN(2)")] {
        let get = format!("GU USING PCB(2) {option} SEGMENT(CUST) WHERE(CUSTNO = '002') INTO(AREA)");
        for command in [get.clone(), format!("RETRIEVE USING PCB(2) {option}")] {
            run(
                &format!("DLI{{{}}}. MOVE 7 TO USED. MOVE 'zzzzzzz' TO K. MOVE {used} TO USED. DLI{{{command}}}. MOVE 4 TO USED. DISPLAY DIBSTAT '|' K. IF DIBKFBL = 3 DISPLAY 'all'.", get.replace(option, "")),
                "  |00zz\nall\n",
            );
        }
    }
    // The number is in the group and an item of the record behind it: "the actual length, rather than the maximum length, is used"
    // (p. 206), which is that of before. Micro Focus has no such exception (HRLHLHPDF40F).
    let behind = "01 KR.\n 05 KG.\n  10 KN PIC 9.\n  10 KT PIC X OCCURS 1 TO 7 DEPENDING ON KN.\n 05 KZ PIC X.";
    let source = program(behind, "", "", "MOVE 1 TO KN. MOVE '.' TO KZ. DLI{GU USING PCB(2) KEYFEEDBACK(KG) SEGMENT(CUST) WHERE(CUSTNO = '002') INTO(AREA)}. MOVE 1 TO KN. DISPLAY KT(1) KZ. MOVE 2 TO KN. DISPLAY KT(2).");
    for (dialect, expected) in [(cobaltite_semantics::Dialect::default(), "0.\n.\n"), (cobaltite_semantics::Dialect::MicroFocus, "0.\n2\n")] {
        let (out, result, _) = outcome_at(&shop, &source, dialect, &[]);
        assert_eq!((out.as_str(), result), (expected, Ok(0)), "{dialect:?}");
    }
    // `docs/using/occurs-count.md`, whose program has the columns of a fixed source.
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for (folder, heading) in [("", "A group in `EXEC DLI` without its length"), ("zh/", "`EXEC DLI` 中没有给出长度的组项"), ("ja/", "長さを書かない `EXEC DLI` の集団項目")] {
        let page = std::fs::read_to_string(docs.join(folder).join("using/occurs-count.md")).unwrap().replace("\r\n", "\n");
        let part = page.split_once(&format!("\n## {heading}\n")).unwrap().1.split("\n## ").next().unwrap();
        let source = part.split_once("```cobol\n").unwrap().1.split_once("```").unwrap().0;
        let shorter = source.replace("log from(line-out)", "log from(line-out(1:2))");
        let longer = source.replace("log from(line-out)", "log from(line-out) length(5)");
        for (source, text) in [(source, "DL/I LOG 'AB'"), (&shorter, "DL/I LOG 'AB'"), (&longer, "DL/I LOG 'ABCDE'")] {
            assert!(part.contains(&format!("`{text}`")), "{folder}: {text}");
            check(&shop, source, &format!("{text}\n"));
        }
        assert!(["`log from(line-out(1:2))`", "`log from(line-out) length(5)`", "`with KEYS of 2 bytes`", "`UDL004`", "`DIBKFBL`"].iter().all(|t| part.contains(t)), "{folder}");
    }
}

/// UDL004: KEYS with fewer bytes than the concatenated key has, by KEYLENGTH, the number of occurrences or a part. "Specifies the length
/// of the concatenated key" (KEYLENGTH, SC18-7811-02, p. 40) does not tell what a shorter one does. Refused at every level, before the
/// database is looked at.
#[test]
fn keys_shorter_than_the_concatenated_key_udl004_sc18_7811_02_p_40() {
    let data = "01 USED PIC 9 VALUE 7.\n01 K.\n 05 KC PIC X OCCURS 1 TO 7 DEPENDING ON USED.";
    let cases = [
        ("GU", 2, "SEGMENT(CUST) KEYS(K) INTO(AREA)", 2, "CUST", 3),
        ("GU", 3, "SEGMENT(CUST) KEYS(K(1:2)) INTO(AREA)", 2, "CUST", 3),
        ("GN", 7, "SEGMENT(CUST) KEYS(K) KEYLENGTH(2) INTO(AREA)", 2, "CUST", 3),
        ("GU", 3, "SEGMENT(ORDER) KEYS(K) INTO(AREA)", 3, "ORDER", 7),
        ("ISRT", 2, "SEGMENT(CUST) KEYS(K) SEGMENT(NOTE) FROM(AREA)", 2, "CUST", 3),
    ];
    for (command, used, rest, has, name, needed) in cases {
        let procedure = format!("MOVE '0020003' TO K. MOVE {used} TO USED. DISPLAY 'start'. DLI{{{command} USING PCB(1) {rest}}}. DISPLAY 'not here'.");
        for level in [None, Some("measured"), Some("unguaranteed"), Some("UDL004=unguaranteed")] {
            let levels: Vec<&str> = level.into_iter().collect();
            let (out, result, _) = outcome_at(&shop(), &program(data, "", "", &procedure), Default::default(), &levels);
            let text = format!("not supported: EXEC DLI {command} with KEYS of {has} bytes for {name}, whose concatenated key has {needed}, as no manual tells what it does then (UDL004 unspecified.dli.short-concatenated-key, unknown: ");
            assert!(out == "start\n" && result.as_ref().is_err_and(|e| e.contains(&text) && e.contains("; no level accepts it")), "{level:?} {rest}: {out}{result:?}");
        }
    }
    // As long as the key, and longer.
    for (used, name, got) in [(3, "CUST", "001ALICE"), (7, "CUST", "001ALICE"), (7, "ORDER", "0002BBBB")] {
        let procedure = format!("MOVE '0010002' TO K. MOVE {used} TO USED. DLI{{GU USING PCB(1) SEGMENT({name}) KEYS(K) INTO(AREA)}}. DISPLAY AREA(1:8).");
        check(&shop(), &program(data, "", "", &procedure), &format!("{got}\n"));
    }
}

#[test]
fn statuses_which_end_the_program() {
    let procedure = "DLI{GU SEGMENT(NOSUCH) INTO(AREA)}. DISPLAY 'not here'.";
    fails(&shop(), &program("", "", "", procedure), "the abend U1041: the status AC after EXEC DLI GU SEGMENT(NOSUCH) INTO(AREA)");
    let procedure = "DLI{GN SEGMENT(CUST) INTO(AREA) LOCKCLASS('Z')}.";
    fails(&shop(), &program("", "", "", procedure), "the status GL");
    fails(&shop(), &program("", "", "", "DLI{ROLL}."), "the status AD");
}

#[test]
fn statuses_from_the_description() {
    let toml = format!("{}\n[[ims.status]]\ncall = 'GU SHOP CUST'\nstatus = 'AO'\n", shop());
    let source = batch("CALL 'CBLTDLI' USING GU PCB AREA UNQ-CUST DISPLAY ST CALL 'CBLTDLI' USING GU PCB AREA UNQ-CUST DISPLAY ST");
    check(&toml, &source, "AO\n  \n");
}

#[test]
fn messages_of_a_transaction() {
    let toml = r#"now = 2024-12-31T08:30:05.25+01:00
[ims]
mode = "single"
[[ims.pcbs]]
type = "io"
[[ims.pcbs]]
type = "alternate"
destination = "PRINTER1"
[[ims.messages]]
terminal = "LTERM1"
text = "HELLO"
user = "USER1"
[[ims.messages]]
terminal = "LTERM2"
segments = ["A1", "B2"]
"#;
    let linkage = "01 IOPCB. 05 IO-LTERM PIC X(8). 05 FILLER PIC XX. 05 IO-ST PIC XX. 05 IO-DATE PIC S9(7) COMP-3. 05 IO-TIME PIC S9(7) COMP-3.
05 IO-SEQ PIC 9(9) COMP. 05 IO-MOD PIC X(8). 05 IO-USER PIC X(8). 05 FILLER PIC X(24).
01 ALTPCB. 05 ALT-DEST PIC X(8). 05 FILLER PIC XX. 05 ALT-ST PIC XX.";
    let data = "01 MSG. 05 MSG-LL PIC S9(4) COMP. 05 MSG-ZZ PIC XX. 05 MSG-TEXT PIC X(10).
01 OUT. 05 OUT-LL PIC S9(4) COMP VALUE 7. 05 OUT-ZZ PIC XX VALUE LOW-VALUES. 05 OUT-TEXT PIC X(3).";
    let procedure = "PERFORM UNTIL IO-ST = 'QC'
          MOVE SPACES TO MSG
          CALL 'CBLTDLI' USING GU IOPCB MSG
          IF IO-ST = SPACES
            DISPLAY IO-LTERM '|' IO-SEQ '|' IO-USER '|' IO-DATE '|' IO-TIME '|' MSG-TEXT
            PERFORM UNTIL IO-ST NOT = SPACES
              MOVE SPACES TO MSG
              CALL 'CBLTDLI' USING GN IOPCB MSG
              DISPLAY IO-ST '|' MSG-TEXT
            END-PERFORM
            MOVE IO-LTERM(6:1) TO OUT-TEXT(3:1)
            MOVE 'OK' TO OUT-TEXT(1:2)
            CALL 'CBLTDLI' USING ISRT IOPCB OUT
            MOVE 'LG' TO OUT-TEXT(1:2)
            CALL 'CBLTDLI' USING ISRT ALTPCB OUT
          END-IF
        END-PERFORM
        GOBACK.";
    let source = program(data, linkage, " USING IOPCB ALTPCB", procedure);
    let expected = "LTERM1  |000000001|USER1   |+0124366|+0830052|HELLO
QD|
DL/I message to LTERM1: 'OK1'
DL/I message to PRINTER1: 'LG1'
LTERM2  |000000002|        |+0124366|+0830052|A1
  |B2
QD|
DL/I message to LTERM2: 'OK2'
DL/I message to PRINTER1: 'LG2'
";
    check(toml, &source, expected);
}

#[test]
fn a_roll_back_forgets_changes_and_messages() {
    let toml = format!("[ims]\n[[ims.pcbs]]\ntype = 'io'\n{SHOP}");
    let linkage = format!("01 IOPCB. 05 FILLER PIC X(10). 05 IO-ST PIC XX. 05 FILLER PIC X(52).\n{DB_PCB}");
    let procedure = "MOVE '001' TO Q-CUSTNO
        CALL 'CBLTDLI' USING GHU PCB AREA Q-CUST
        CALL 'CBLTDLI' USING DLET PCB AREA
        CALL 'CBLTDLI' USING ROLB IOPCB
        CALL 'CBLTDLI' USING GU PCB AREA Q-CUST
        DISPLAY ST '|' AREA(1:10)
        CALL 'CBLTDLI' USING CHKP IOPCB 'CHK2    '
        DISPLAY IO-ST
        CALL 'CBLTDLI' USING GN PCB AREA
        DISPLAY ST '|' AREA(1:10)
        GOBACK.";
    let source = program(SSAS, &linkage, " USING IOPCB PCB", procedure);
    check(&toml, &source, "DL/I ROLB\n  |001ALICE  \nDL/I CHKP 'CHK2    '\n  \n  |001ALICE  \n");
}

/// The abend after a status which the program does not get is DH and the status, "xx is the HLPI status code"
/// (CICS/MVS 2.1.2 Messages and Codes, SC33-0514-2, 1991, p. 263); HANDLE ABEND for it is not executed yet.
#[test]
fn exec_dli_in_cics() {
    let toml = format!("now = 2024-12-31T08:30:05+01:00\n[cics]\n[ims]\npsb = 'SHOPPSB'\n{SHOP}");
    let procedure = "DLI{GU SEGMENT(CUST) INTO(AREA)}.";
    fails(&toml, &program("", "", "", &format!("CICS{{ASKTIME}}. {procedure}")), "not supported: the abend DHTH, which ends the task or goes to the exit of HANDLE ABEND, after the status TH");
    let procedure = "CICS{ASKTIME}. DLI{SCHD PSB(OTHER) NODHABEND}. DISPLAY DIBSTAT.
        DLI{SCHD PSB(SHOPPSB)}. DLI{GU SEGMENT(CUST) INTO(AREA)}. DISPLAY DIBSTAT '|' AREA(1:10).
        DLI{TERM}. DLI{TERM}. DISPLAY DIBSTAT.
        CICS{RETURN}.";
    let (out, result, _) = outcome(&toml, &program("", "", "", procedure));
    assert_eq!((trimmed(&out).as_str(), result), ("TA\n  |001ALICE\nTG\n", Ok(0)));
}

#[test]
fn what_is_refused() {
    let source = program("", "", "", "DLI{POS USING PCB(1)}.");
    refused(&source, "not supported: EXEC DLI POS");
    let source = program("", "", "", "DLI{GU SEGMENT(CUST) INTO(AREA) MOVENEXT('X')}.");
    refused(&source, "not supported: the option MOVENEXT of EXEC DLI GU");
    // An expression, with blanks around the minus sign and without: it is no name with a hyphen at its end (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68).
    for length in ["A - (B)", "A-(B)"] {
        let source = program("01 A PIC S9(4) COMP. 01 B PIC S9(4) COMP.", "", "", &format!("DLI{{GU SEGMENT(CUST) INTO(AREA) SEGLENGTH({length})}}."));
        refused(&source, &format!("not supported: {length} in EXEC DLI, which has to be an item or a literal"));
    }
    let source = program("", "", "", "DISPLAY 'a'. ENTRY 'DLITCBL'.");
    refused(&source, "ENTRY 'DLITCBL' which is not the first statement");
    let toml = format!("now = 2024-12-31T08:30:05+01:00\n[cics]\n[ims]\n{SHOP}");
    let source = program("01 PSB-NAME PIC X(8). 01 UIB-PTR PIC X(4).", "", "", "CICS{ASKTIME}. CALL 'CBLTDLI' USING 'PCB ' PSB-NAME UIB-PTR.");
    fails(&toml, &source, "not supported: CALL 'CBLTDLI' in CICS");
    let source = batch("CALL 'CBLTDLI' USING 'POS ' PCB AREA");
    fails(&shop(), &source, "not supported: the call POS of DL/I");
}

#[test]
fn what_the_description_needs() {
    let source = batch("CALL 'CBLTDLI' USING GU PCB AREA");
    let wrong = |toml: &str, expected: &str| {
        let toml = format!("format = 1\n{toml}");
        let e = Description::parse(&toml, "in.toml", Path::new("")).unwrap_err().to_string();
        assert!(e.contains(expected), "{e}");
    };
    wrong("[ims]\n[[ims.databases]]\nname = 'D'\nsegments = [{ name = 'A', length = 2 }]", "needs its organization");
    wrong("[ims]\n[[ims.pcbs]]\ntype = 'db'\ndatabase = 'D'", "there is no database D");
    wrong("[ims]\n[[ims.pcbs]]\ntype = 'alternate'\ndestination = 'X'\n[[ims.pcbs]]\ntype = 'io'", "in the order of a PSB");
    let records = shop().replace(r#"["CUST", "002BOB    "]"#, r#"["CUST", "001BOB    "]"#);
    fails(&records, &source, "two segments CUST have the same key");
    fails("[ims]", &source, "has 1 parameters, but the PSB in the description of the input has only 0 PCBs");
    let (_, result, _) = outcome("", &program("", "", "", "DLI{GU SEGMENT(CUST) INTO(AREA)}."));
    assert!(result.unwrap_err().contains("EXEC DLI needs `ims`"));
}


/// EXEC DLI hands over the I/O area of ISRT, REPL, DLET and LOAD (FROM) and gets that of the GET
/// commands (INTO): the ISRT, GU, GN and GNP commands of "EXEC DLI commands" in IMS Application
/// Programming APIs, as docs/execution/dli.md cites it (no copy with a version and pages is in reference/,
/// and ibm.com/docs answers 403 to a download). So passing bytes which a shorter record left
/// undefined ("READ statement notes" of the Enterprise COBOL 6.4 Language Reference) with FROM is
/// the error where the command takes them, and INTO defines the bytes which GU puts there.
#[test]
fn undefined_bytes_sent_by_exec_dli() {
    let folder = std::env::temp_dir().join(format!("cobaltite-dli-{}-undefined", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let main = |procedure: &str| {
        let procedure = procedure.replace("DLI{", "EXEC DLI ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '{}/f' FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 10 DEPENDING ON L.\n01 R PIC X(10).\n01 R2. 05 RK PIC X(3). 05 FILLER PIC X(7).\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 99.\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F MOVE '005' TO R MOVE 3 TO L WRITE R CLOSE F OPEN INPUT F READ F.\n{procedure}\nSTOP RUN.\n",
            folder.display()
        )
    };
    let toml = format!("other-files = 'environment'\n[ims]\n[[ims.pcbs]]\ntype = 'io'\n{SHOP}");
    let undefined = cobaltite_ir::undefined::message("R", "F");
    let (out, result, _) = outcome(&toml, &main("DLI{ISRT SEGMENT(CUST) FROM(R)}. DISPLAY 'no'."));
    assert_eq!((out.as_str(), result), ("", Err(undefined.clone())));
    let (out, result, _) = outcome(&toml, &main("DLI{GU USING PCB(2) SEGMENT(CUST) INTO(R)}. DISPLAY R '|'."));
    assert_eq!((out.as_str(), result), ("001ALICE  |\n", Ok(0)));
    // GE: GU puts nothing into INTO, and the rest of R keeps its marks.
    let (out, result, _) = outcome(&toml, &main("DLI{GU USING PCB(2) SEGMENT(CUST) WHERE(CUSTNO = '009') INTO(R)}. DISPLAY DIBSTAT. DISPLAY R."));
    assert_eq!((out.as_str(), result), ("GE\n", Err(undefined)));
    // Without SEGLENGTH the segment goes on past RK, whose 3 bytes the record has, and only
    // the bytes of the segment are checked: those of all of it after GU.
    let (out, result, _) = outcome(&toml, &main("DLI{ISRT SEGMENT(CUST) FROM(RK)}. DISPLAY 'no'."));
    assert_eq!((out.as_str(), result), ("", Err(cobaltite_ir::undefined::message("RK", "F"))));
    let insert = "DLI{GU USING PCB(2) SEGMENT(CUST) INTO(R)}. MOVE '007' TO RK. DLI{ISRT USING PCB(2) SEGMENT(CUST) FROM(RK)}.";
    let (out, result, _) = outcome(&toml, &main(&format!("{insert} DISPLAY '[' DIBSTAT ']'.")));
    assert_eq!((out.as_str(), result), ("[  ]\n", Ok(0)));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Names which a program gives IMS are bytes, which IMS compares with the names of the DBD and the PSB, all of
/// letters, digits and a few signs of ASCII ("SSA", "AC", "AK" and "AD" status codes of IMS Application
/// Programming APIs). A name with other bytes, of Japanese characters or no characters at all, names nothing of
/// the description, so the call ends as IMS ends it for a name it does not know: AC for the segment of an SSA, AK
/// for its field, AD for the function. It is never read as other characters, as U+FFFD would be.
#[test]
fn names_which_are_not_ascii_name_nothing() {
    let data = format!("{SSAS}\n01 BAD-SEG PIC X(9) VALUE X'FF4355535420202020'. 01 JP-SEG PIC X(9) VALUE '日本'.
01 BAD-FIELD. 05 FILLER PIC X(9) VALUE 'CUST    ('. 05 FILLER PIC X(8) VALUE '番号'. 05 FILLER PIC X(6) VALUE ' =001)'.
01 BAD-FUNC PIC X(4) VALUE X'FFFFFFFF'.");
    let procedure = "CALL 'CBLTDLI' USING GU PCB AREA BAD-SEG DISPLAY ST
        CALL 'CBLTDLI' USING GU PCB AREA JP-SEG DISPLAY ST
        CALL 'CBLTDLI' USING GU PCB AREA BAD-FIELD DISPLAY ST
        CALL 'CBLTDLI' USING BAD-FUNC PCB AREA DISPLAY ST
        GOBACK.";
    let source = program(&data, DB_PCB, "", &format!("ENTRY 'DLITCBL' USING PCB.\n{procedure}"));
    check(&shop(), &source, "AC\nAC\nAK\nAD\n");
}

/// UCA040: a call of DL/I has no value for an item after RETURNING or GIVING: "It is an error to specify the GIVING phrase
/// for a called program that does not return a value" (HRLHLHPDF804), and the format for COBOL has none, the status is in
/// the PCB (IMS 10 Application Programming Guide, SC18-9698-01, pp. 45-48). Refused before the call; `unguaranteed` leaves
/// the item as it is, with the warning. A program which `calls` of the description answers gives what it tells. GIVING is
/// only for Micro Focus: the CALL statement of IBM has RETURNING alone (`by-value = "as-described"`).
#[test]
fn returning_of_a_call_of_dli_uca040_hrlhlhpdf804_sc18_9698_01() {
    let source = |name: &str, phrase: &str| {
        let data = "01 R PIC 9(4) VALUE 7. 01 NAM PIC X(8) VALUE 'CBLTDLI'. 01 AIB PIC X(128).";
        program(data, DB_PCB, "", &format!("ENTRY 'DLITCBL' USING PCB.\nDISPLAY 'start'\nCALL {name} USING GU PCB AREA {phrase}\nDISPLAY AREA(1:4) ' ' R\nGOBACK."))
    };
    let place = |name: &str| format!("not supported: R after RETURNING of CALL {name:?}, a routine of the run-time system, which gives no value back: the format of the calls of DL/I for COBOL has none: the status is in the PCB or the AIB (IMS 10 Application Programming Guide, SC18-9698-01, pp. 45-48) (UCA040 unspecified.calls.returning-from-run-time-routine-mf, undefined: ");
    let is_refused = |name: &str, source: &str, dialect: cobaltite_semantics::Dialect| {
        for level in [None, Some("measured"), Some("UCA040=measured")] {
            let levels: Vec<&str> = level.into_iter().collect();
            let (out, result, _) = outcome_at(&shop(), source, dialect, &levels);
            let error = result.unwrap_err();
            assert!(out == "start\n" && error.starts_with(&place(name)), "{level:?}: {out}{error}\n{source}");
            assert_eq!(error.contains("measured was asked"), level.is_some(), "{error}");
        }
    };
    let (ibm, mf) = (cobaltite_semantics::Dialect::default(), cobaltite_semantics::Dialect::MicroFocus);
    for (dialect, name, phrase) in [(ibm, "'CBLTDLI'", "RETURNING R"), (ibm, "NAM", "RETURNING R"), (mf, "'CBLTDLI'", "RETURNING R"), (mf, "'CBLTDLI'", "GIVING R")] {
        let source = source(name, phrase);
        is_refused("CBLTDLI", &source, dialect);
        for level in ["unguaranteed", "UCA040=unguaranteed"] {
            let (out, result, _) = outcome_at(&shop(), &source, dialect, &[level]);
            assert_eq!((out.as_str(), result), ("start\n001A 0007\n", Ok(0)), "{name} {phrase}");
            let reached: Vec<(String, u64)> = cobaltite_interp::reached().reached.into_iter().map(|r| (r.notice.code, r.count)).collect();
            assert_eq!(reached, [("UCA040".to_string(), 1)], "{name} {phrase}");
        }
    }
    is_refused("AIBTDLI", &source("'AIBTDLI'", "RETURNING R").replace("USING GU PCB", "USING GU AIB"), ibm);
    check(&shop(), &source("'CBLTDLI'", ""), "start\n001A 0007\n");
    let toml = format!("{}[[calls]]\nprogram = 'CBLTDLI'\nreturning = 5\nsets = {{ AREA = 'mine' }}\n", shop());
    let (out, result, _) = outcome(&toml, &source("'CBLTDLI'", "RETURNING R"));
    assert_eq!((out.as_str(), result), ("start\nmine 0005\n", Ok(0)));
}

/// The description cannot have a name of IMS which is not ASCII: no program could name it by its bytes.
#[test]
fn names_of_the_description_are_ascii() {
    let toml = "format = 1\n[ims]\n[[ims.pcbs]]\ntype = 'db'\nname = '日本'\ndatabase = 'SHOPDB'\n";
    let e = Description::parse(toml, "in.toml", Path::new("")).unwrap_err().to_string();
    assert!(e.contains("name must have from 1 to 8 characters of ASCII, and no spaces"), "{e}");
}

/// CHNG to a destination whose bytes are not ASCII is refused: what IMS does with it is not looked up, and the
/// name would not be read as the characters which it has.
#[test]
fn chng_to_a_destination_which_is_not_ascii() {
    let toml = "[ims]\n[[ims.pcbs]]\ntype = 'io'\n[[ims.pcbs]]\ntype = 'alternate'\nmodifiable = true\n[[ims.messages]]\nterminal = 'LTERM1'\ntext = 'HELLO'\n";
    let linkage = "01 IOPCB PIC X(48). 01 ALTPCB. 05 ALT-DEST PIC X(8). 05 FILLER PIC XX. 05 ALT-ST PIC XX.";
    let data = "01 DEST PIC X(8) VALUE X'FF'.";
    let source = program(data, linkage, "", "ENTRY 'DLITCBL' USING IOPCB ALTPCB.\nCALL 'CBLTDLI' USING CHNG ALTPCB DEST\nGOBACK.");
    fails(toml, &source, "not supported: CHNG to the destination X'FF', whose bytes are not ASCII, which the names of IMS are");
}

/// A group with OCCURS UNBOUNDED and the number of its occurrences in it, into which EXEC DLI puts something: for Micro Focus no page
/// tells its length (HRLHLHPDF40F), which is the point URR069. IBM has it (Enterprise COBOL 6.5 Language Reference, p. 210).
#[test]
fn unbounded_groups_which_commands_fill_hrlhlhpdf40f() {
    let (ibm, mf) = (cobaltite_semantics::Dialect::Ibm, cobaltite_semantics::Dialect::MicroFocus);
    let linkage = "01 L. 03 N PIC 9. 03 E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N.";
    let source = |command: &str| program("01 R PIC X(12) VALUE '3ABCDE'.", linkage, "", &format!("SET ADDRESS OF L TO ADDRESS OF R.\n{command}\nGOBACK."));
    for command in ["DLI{GU USING PCB(1) SEGMENT(CUST) INTO(L)}", "DLI{GN USING PCB(1) KEYFEEDBACK(L) SEGMENT(CUST) INTO(AREA)}"] {
        let source = source(command);
        let errors = lowered_at(&source, mf, &[]).map(|_| ()).unwrap_err();
        let expected = "changing L, which has OCCURS UNBOUNDED and the number of its occurrences in it (URR069 ";
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}\n{source}");
        for lowered in [lowered_at(&source, mf, &["URR069=unguaranteed"]), lowered_at(&source, ibm, &[])] {
            assert!(lowered.is_ok(), "{:?}\n{source}", lowered.err());
        }
    }
    // Nothing is put into this one.
    let sent = source("DLI{REPL USING PCB(1) SEGMENT(CUST) FROM(L)}");
    assert!(lowered_at(&sent, mf, &[]).is_ok(), "{:?}\n{sent}", lowered_at(&sent, mf, &[]).err());
}
