//! Layouts worked out by hand from the IBM Enterprise COBOL rules, and name
//! resolution.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

fn model_for(source: &str, dialect: Dialect) -> Model {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}", results.errors);
    analyze(&results.tree.unwrap(), Options::of(dialect))
}

fn model(source: &str) -> Model {
    model_for(source, Dialect::Ibm)
}

fn program(data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nMAIN-PARA.\n{procedure}\n    STOP RUN.\n"
    )
}

fn layouts_for(data: &str, dialect: Dialect) -> Vec<String> {
    let m = model_for(&program(data, ""), dialect);
    let p = &m.programs[0];
    p.items
        .iter()
        .map(|i| {
            let name = i.name.as_deref().unwrap_or("FILLER");
            match i.layout {
                None => format!("{name} ?"),
                Some(l) => {
                    let times = if l.occurrences == 1 { String::new() } else { format!(" x{}", l.occurrences) };
                    format!("{name} {}+{}{times}{}", l.offset, l.size, if l.moves { " moves" } else { "" })
                }
            }
        })
        .collect()
}

fn layouts(data: &str) -> Vec<String> {
    layouts_for(data, Dialect::Ibm)
}

fn issues(source: &str) -> Vec<String> {
    let m = model(source);
    let sure = |i: &Issue| if i.certainty == Certainty::Sure { "" } else { "? " };
    let wrong = |i: &&Issue| !i.certainty.is_remark();
    m.programs.iter().flat_map(|p| p.issues.iter().filter(wrong).map(|i| format!("{}{}", sure(i), i.text))).collect()
}

/// What each reference resolved to, as `NAME -> target`.
fn references(source: &str) -> Vec<String> {
    let m = model(source);
    let mut out = Vec::new();
    for p in &m.programs {
        for r in &p.references {
            let to = match &r.outcome {
                Outcome::Resolved(t) => {
                    let q = &m.programs[t.program];
                    let name = match t.definition {
                        Definition::Item(i) => q.qualified_name(i),
                        Definition::Procedure(i) => match q.procedures[i].section {
                            Some(s) => format!("{} IN {}", q.procedures[i].name, q.procedures[s].name),
                            None => q.procedures[i].name.clone(),
                        },
                        d => format!("{:?}", d),
                    };
                    if m.programs.len() > 1 { format!("{}:{}", q.name, name) } else { name }
                }
                other => format!("{:?}", other).split('(').next().unwrap().to_string(),
            };
            out.push(format!("{} -> {}", r.name, to));
        }
    }
    out
}

#[test]
fn groups_and_usages() {
    assert_eq!(
        layouts(
            "01 REC.
               05 A PIC X(5).
               05 B.
                  10 B1 PIC S9(7)V99 COMP-3.
                  10 B2 PIC S9(4) COMP.
                  10 B3 PIC S9(9) BINARY.
                  10 B4 PIC S9(18) COMP-5.
               05 FILLER PIC X.
               05 C COMP-2.
               05 D PIC S9(5) SIGN LEADING SEPARATE.
               05 E PIC ZZ,ZZ9.99-.
               05 F PIC N(4).
             77 G INDEX."
        ),
        [
            "REC 0+53", "A 0+5", "B 5+19", "B1 5+5", "B2 10+2", "B3 12+4", "B4 16+8", "FILLER 24+1", "C 25+8",
            "D 33+6", "E 39+10", "F 49+8", "G 0+4"
        ]
        .map(|s| s.replace("REC 0+53", "REC 0+57"))
    );
}

#[test]
fn usage_is_inherited_from_groups() {
    assert_eq!(
        layouts("01 REC COMP-3. 05 A PIC 9(4). 05 B PIC 9(5). 05 C. 10 D PIC 9."),
        ["REC 0+7", "A 0+3", "B 3+3", "C 6+1", "D 6+1"]
    );
}

#[test]
fn redefinitions_share_storage() {
    assert_eq!(
        layouts(
            "01 REC.
               05 A PIC X(4).
               05 B REDEFINES A PIC 9(8) COMP.
               05 C REDEFINES A.
                  10 C1 PIC X.
                  10 C2 PIC X(5).
               05 D PIC X.
             01 REC2 REDEFINES REC PIC X(3)."
        ),
        ["REC 0+7", "A 0+4", "B 0+4", "C 0+6", "C1 0+1", "C2 1+5", "D 6+1", "REC2 0+3"]
    );
}

#[test]
fn tables() {
    assert_eq!(
        layouts(
            "01 REC.
               05 N PIC 99.
               05 ROW OCCURS 10 TIMES.
                  10 K PIC X(3).
                  10 V PIC S9(3) COMP-3 OCCURS 4.
               05 Z PIC X."
        ),
        ["REC 0+113", "N 0+2", "ROW 2+11 x10", "K 2+3", "V 5+2 x4", "Z 112+1"]
    );
}

#[test]
fn variable_tables_move_what_follows() {
    assert_eq!(
        layouts("01 REC. 05 N PIC 99. 05 T OCCURS 1 TO 5 TIMES DEPENDING ON N PIC XX. 05 Z PIC X."),
        ["REC 0+13", "N 0+2", "T 2+2 x5", "Z 12+1 moves"]
    );
}

#[test]
fn variable_tables_of_micro_focus_have_room_for_all() {
    let data = "01 REC. 05 N PIC 99. 05 G. 10 T OCCURS 1 TO 5 TIMES DEPENDING ON N PIC XX. 05 Z PIC X.";
    assert_eq!(layouts_for(data, Dialect::MicroFocus), ["REC 0+13", "N 0+2", "G 2+10", "T 2+2 x5", "Z 12+1"]);
}

#[test]
fn constants_as_table_sizes() {
    assert_eq!(layouts("78 MAX-N VALUE 3. 01 REC. 05 T PIC XX OCCURS MAX-N TIMES."), ["REC 0+6", "T 0+2 x3"]);
}

/// The two examples on slack bytes in the IBM Language Reference.
#[test]
fn slack_bytes() {
    assert_eq!(
        layouts(
            "01 FIELD-A.
               05 FIELD-B PIC X(5).
               05 FIELD-C.
                  10 FIELD-D PIC XX.
                  10 FIELD-E PIC S9(6) COMP SYNC."
        ),
        ["FIELD-A 0+12", "FIELD-B 0+5", "FIELD-C 5+7", "FIELD-D 5+2", "FIELD-E 8+4"]
    );
    assert_eq!(
        layouts(
            "01 WORK-RECORD.
               05 WORK-CODE PIC X.
               05 COMP-TABLE OCCURS 10 TIMES.
                  10 COMP-TYPE PIC X.
                  10 COMP-PAY PIC S9(4)V99 COMP SYNC.
                  10 COMP-HOURS PIC S9(3) COMP SYNC.
                  10 COMP-NAME PIC X(5)."
        ),
        [
            "WORK-RECORD 0+161", "WORK-CODE 0+1", "COMP-TABLE 1+16 x10", "COMP-TYPE 1+1", "COMP-PAY 4+4",
            "COMP-HOURS 8+2", "COMP-NAME 10+5"
        ]
    );
}

#[test]
fn renames() {
    assert_eq!(
        layouts("01 REC. 05 A PIC X(2). 05 B PIC X(3). 05 C PIC X(4). 66 BC RENAMES B THRU C. 66 JUST-A RENAMES A."),
        ["REC 0+9", "A 0+2", "B 2+3", "C 5+4", "BC 2+7", "JUST-A 0+2"]
    );
}

#[test]
fn varying_strings_of_pro_cobol() {
    let data = "01 A PIC X(15) VARYING.
01 R.
  05 T PIC X(3) VARYING OCCURS 3 TIMES.
     88 EMPTY-T VALUE SPACES.
  05 N PIC 9.
01 B REDEFINES A PIC X(17).";
    assert_eq!(
        layouts(data),
        [
            "A 0+17", "A-LEN 0+2", "A-ARR 2+15", "R 0+16", "T 0+5 x3", "T-LEN 0+2", "T-ARR 2+3", "N 15+1",
            "B 0+17"
        ]
    );
    let m = model(&program(data, ""));
    let clauses: Vec<_> = (0..3).map(|i| m.programs[0].clauses(i)).collect();
    assert_eq!(clauses, ["PIC X(15) VARYING", "PIC S9(4) COMP", "PIC X(15)"]);
    let source = program(data, "    MOVE 3 TO A-LEN. MOVE T-ARR(2) TO A-ARR. MOVE B-LEN TO N.");
    assert_eq!(issues(&source), ["B-LEN is not defined"]);
    assert_eq!(issues(&program("01 A PIC 9(3) VARYING.", "")), ["? VARYING needs a picture like X(10), not 9(3)"]);
}

#[test]
fn names_which_cics_brings() {
    let uses = "    MOVE EIBCALEN TO N. MOVE EIBRESP OF DFHEIBLK TO N. MOVE DFHCOMMAREA TO A. MOVE EIBNONE TO N.";
    let data = "01 N PIC 9(8). 01 A PIC X(8).";
    assert_eq!(issues(&program(data, &format!("{uses} EXEC CICS RETURN END-EXEC."))), ["EIBNONE is not defined"]);
    assert_eq!(issues(&program(data, uses)).len(), 4, "only for CICS");
    let copies = issues(&program(&format!("{data} COPY DFHAID."), "    MOVE EIBCALEN TO N."));
    assert!(copies.is_empty(), "{copies:?}");
    // Their own come first.
    let own = format!("{data} 01 EIBCALEN PIC 9.");
    let all = references(&program(&own, "    MOVE EIBCALEN TO N. EXEC CICS RETURN END-EXEC."));
    assert!(!all.iter().any(|r| r.contains("built")), "{all:?}");
}

#[test]
fn sql_types_of_db2() {
    let sizes = layouts(
        "01 C USAGE IS SQL TYPE IS CLOB(40K).
01 B SQL TYPE IS BLOB(1M).
01 D SQL TYPE IS DBCLOB(100).
01 X SQL TYPE IS XML AS CLOB(10).
01 F SQL TYPE IS BLOB-FILE.
01 L SQL TYPE IS CLOB-LOCATOR.
01 R SQL TYPE IS RESULT-SET-LOCATOR VARYING.
01 T SQL TYPE IS TABLE LIKE EMP AS LOCATOR.
01 N SQL TYPE IS BINARY(10).
01 G.
   05 I SQL TYPE IS ROWID.",
    );
    assert_eq!(
        sizes,
        [
            "C 0+40964", "C-LENGTH 0+4", "C-DATA 4+40960", "B 0+1048580", "B-LENGTH 0+4", "B-DATA 4+1048576",
            "D 0+204", "D-LENGTH 0+4", "D-DATA 4+200", "X 0+14", "X-LENGTH 0+4", "X-DATA 4+10", "F 0+267",
            "F-NAME-LENGTH 0+4", "F-DATA-LENGTH 4+4", "F-FILE-OPTION 8+4", "F-NAME 12+255", "L 0+4", "R 0+4",
            "T 0+4", "N 0+10", "G ?", "I ?"
        ]
    );
    let m = model(&program("01 D SQL TYPE IS DBCLOB(100).", ""));
    let clauses: Vec<_> = (0..3).map(|i| m.programs[0].clauses(i)).collect();
    assert_eq!(clauses, ["SQL TYPE IS DBCLOB(100)", "PIC S9(9) COMP-5", "PIC G(100) DISPLAY-1"]);
}

/// What SQL TYPE IS VARBINARY(n), LONG-VARBINARY(n) and ROWID make depends on the precompiler.
/// - OpenESQL, and a program of Micro Focus whose precompiler is not given: VARBINARY SQL Type (GUID-B5BE97B5 of Visual COBOL
///   8.0), LONG-VARBINARY SQL Type, "OpenESQL only" (GUID-03F56450), and ROWID SQL Type, "Valid for DB2 ECM but only for DB2 for
///   z/OS servers" (rno1742952542912 of 12.0), which OpenESQL therefore refuses. The examples have level 01; under level 03 or
///   deeper the items are at level 49, higher than that of the group.
/// - Db2 for z/OS: LEN in BINARY and TEXT for VARBINARY (Table 61 of SC27-8845-02), nothing for LONG-VARBINARY.
/// - Pro*COBOL has none of them.
#[test]
fn sql_types_by_precompiler_guid_03f56450_guid_b5be97b5_rno1742952542912() {
    let made = |data: &str, options: Options| {
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&program(data, ""));
        assert!(results.valid, "{:?}", results.errors);
        let m = analyze(&results.tree.unwrap(), options);
        let p = &m.programs[0];
        let items: Vec<String> = (0..p.items.len()).map(|i| format!("{} {} {}", p.items[i].level, p.items[i].name.as_deref().unwrap_or("FILLER"), p.clauses(i))).collect();
        (items, p.gaps.len(), p.refused.len())
    };
    let open_esql = || Options { open_esql: true, ..Options::of(Dialect::Ibm) };
    let varbinary = "01 V SQL TYPE IS VARBINARY(6).";
    let of_micro_focus = ["49 V-LEN PIC S9(4) COMP-5", "49 V-VAL PIC X(6)", "49 V-TEXT"];
    for options in [open_esql(), Options::of(Dialect::MicroFocus)] {
        let (items, gaps, _) = made(varbinary, options);
        assert_eq!((items.len(), gaps), (4, 0), "{items:?}");
        assert!(items[1..].iter().zip(of_micro_focus).all(|(i, start)| i.starts_with(start)), "{items:?}");
    }
    let (items, gaps, _) = made(varbinary, Options::of(Dialect::Ibm));
    assert_eq!((items.len(), gaps), (3, 0), "{items:?}");
    assert!(items[1].starts_with("49 V-LEN PIC S9(4)") && !items[1].contains("COMP-5") && items[2].starts_with("49 V-TEXT PIC X(6)"), "{items:?}");

    let long = "01 L SQL TYPE IS LONG-VARBINARY(5). 01 G. 05 M SQL TYPE IS LONG-VARBINARY(5).";
    let (items, gaps, _) = made(long, open_esql());
    let starts = ["1 L", "3 L-LEN PIC S9(9) COMP-5", "3 L-VAL PIC X(5)", "1 G", "5 M", "49 M-LEN PIC S9(9) COMP-5", "49 M-VAL PIC X(5)"];
    assert_eq!((items.len(), gaps), (starts.len(), 0), "{items:?}");
    assert!(items.iter().zip(starts).all(|(i, start)| i.starts_with(start)), "{items:?}");
    assert_eq!(made("01 L SQL TYPE IS LONG-VARBINARY(5).", Options::of(Dialect::Ibm)).1, 1);

    let rowid = "01 R SQL TYPE IS ROWID.";
    let (items, gaps, refused) = made(rowid, Options::of(Dialect::MicroFocus));
    assert_eq!((items.len(), gaps, refused), (3, 0, 0), "{items:?}");
    assert!(items[1].starts_with("3 R-LEN PIC S9(4)") && items[2].starts_with("3 R-TEXT PIC X(40)"), "{items:?}");
    assert_eq!(made(rowid, open_esql()).2, 1);
    for data in [varbinary, "01 L SQL TYPE IS LONG-VARBINARY(5).", rowid] {
        let (items, gaps, _) = made(data, Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) });
        assert_eq!((items.len(), gaps), (1, 1), "{data}");
    }
}

/// The items of each `SQL TYPE` of OpenESQL of characters, dates and times, as "generates" of its page has them (Visual COBOL 12.0: CHAR
/// szi1742952543271, CHAR-VARYING vae1742952543366, LONG-VARCHAR nlr1742952543465, DATE igx1742952527848, DATE-RECORD ick1742952543825,
/// TIME wjt1742952527946, TIME-RECORD guj1742952543923, TIMESTAMP ymh1742952528027, TIMESTAMP-RECORD rkz1742952528124, TIMESTAMP-OFFSET
/// jvj1742952544020, TIMESTAMP-OFFSET-RECORD iht1742952544101). TYPE and IS may be left out: "SQL [TYPE] [IS]" (dbdtyp.htm of Server
/// Express 5.1, whose example has `03 mf-col-date sql type date`). Under level 03 the items of a group are at level 49.
#[test]
fn sql_types_of_openesql_szi1742952543271_to_iht1742952544101_dbdtyp() {
    let made = |data: &str, options: Options| {
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&program(data, ""));
        assert!(results.valid, "{:?}", results.errors);
        let m = analyze(&results.tree.unwrap(), options);
        let p = &m.programs[0];
        let items: Vec<String> = (0..p.items.len()).map(|i| format!("{} {} {}", p.items[i].level, p.items[i].name.as_deref().unwrap_or("FILLER"), p.clauses(i))).collect();
        (items, p.gaps.len())
    };
    let date = ["YEAR PIC S9(4)", "MONTH PIC 9(4)", "DAY PIC 9(4)"];
    let time = ["HOUR PIC 9(4)", "MIN PIC 9(4)", "SEC PIC 9(4)"];
    let stamp = [&date[..], &time[..], &["FRAC PIC 9(9)"]].concat();
    let offset = [&stamp[..], &["TZ-HOUR PIC S9(4)", "TZ-MIN PIC S9(4)"]].concat();
    for (kind, parts) in [("DATE-RECORD", &date[..]), ("TIME-RECORD", &time), ("TIMESTAMP-RECORD", &stamp), ("TIMESTAMP-OFFSET-RECORD", &offset)] {
        for sql in ["SQL TYPE IS", "SQL TYPE", "SQL"] {
            let (items, gaps) = made(&format!("01 H {sql} {kind}. 01 G. 03 M {sql} {kind}."), Options::of(Dialect::MicroFocus));
            let of = |level: u32, name: &str| parts.iter().map(|p| format!("{level} {name}-{p} COMP-5")).collect::<Vec<_>>();
            assert_eq!(gaps, 0, "{sql} {kind}");
            assert_eq!(items[1..=parts.len()], of(3, "H"), "{sql} {kind}");
            assert_eq!(items[parts.len() + 3..], of(49, "M"), "{sql} {kind}");
        }
    }
    let (items, _) = made("01 L SQL TYPE IS LONG-VARCHAR(65000).", Options::of(Dialect::MicroFocus));
    assert_eq!(items[1..], ["3 L-LEN PIC S9(9) COMP-5", "3 L-VAL PIC X(65000)"]);
    let one = "01 G. 03 A SQL TYPE IS CHAR(7). 03 B SQL CHAR-VARYING(200). 03 D SQL TYPE DATE. 03 T SQL IS TIME. 03 S SQL TIMESTAMP. 03 O SQL TYPE IS TIMESTAMP-OFFSET.";
    assert_eq!(layouts_for(one, Dialect::MicroFocus), ["G 0+290", "A 0+7", "B 7+200", "D 207+10", "T 217+8", "S 225+29", "O 254+36"]);
    // A type of the user which is called SQL stays one.
    assert_eq!(layouts_for("01 SQL PIC X(3) TYPEDEF. 01 A SQL.", Dialect::MicroFocus).last().unwrap(), "A 0+3");
    // Not of Db2 for z/OS, nor of Pro*COBOL.
    for options in [Options::of(Dialect::Ibm), Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) }] {
        let (items, gaps) = made("01 H SQL TYPE IS DATE-RECORD.", options);
        assert_eq!((items.len(), gaps), (1, 1), "{items:?}");
    }
}

#[test]
fn micro_focus_binary_items_are_smaller() {
    assert_eq!(layouts_for("01 A PIC 99 COMP. 01 B PIC X COMP-X.", Dialect::MicroFocus), ["A 0+1", "B 0+1"]);
    assert_eq!(layouts("01 A PIC 99 COMP."), ["A 0+2"]);
}

/// The examples of Fujitsu's COBOL文法書, 1.3.5.1 and 1.3.5.2.
#[test]
fn fujitsu_slack_bytes_and_bits() {
    let data = "01 GRP-1. 02 GRP-2. 03 CHAR-1 PIC X(5). 03 SYNC2-1 PIC S9(4) BINARY SYNC. 03 SYNC2-2 PIC S9(4) BINARY SYNC.
        02 GRP-3 OCCURS 2. 03 GRP-4. 04 SYNC4-1 PIC S9(9) BINARY SYNC. 04 CHAR-2 PIC X. 03 CHAR-3 PIC X(2). 02 CHAR-4 PIC X.";
    assert_eq!(layouts_for(data, Dialect::Fujitsu), [
        "GRP-1 0+29", "GRP-2 0+10", "CHAR-1 0+5", "SYNC2-1 6+2", "SYNC2-2 8+2",
        "GRP-3 12+8 x2", "GRP-4 12+5", "SYNC4-1 12+4", "CHAR-2 16+1", "CHAR-3 17+2", "CHAR-4 28+1",
    ]);
    let data = "01 RECORD-A. 02 DATA-A1. 03 DATA-A11 PIC 1(4) BIT. 03 DATA-A12 PIC 1(3) BIT SYNC. 03 DATA-A13 PIC 1(5) BIT.
        02 DATA-A2 PIC 1(4) BIT.";
    for d in [Dialect::Fujitsu, Dialect::Hitachi64] {
        assert_eq!(layouts_for(data, d), ["RECORD-A 0+4", "DATA-A1 0+3", "DATA-A11 0+1", "DATA-A12 1+1", "DATA-A13 2+1", "DATA-A2 3+1"]);
    }
    let data = "01 RECORD-B. 02 DATA-B1 OCCURS 10 TIMES. 03 DATA-B11 PIC 1(5) BIT. 03 DATA-B12 PIC 1(5) BIT.";
    assert_eq!(layouts_for(data, Dialect::Fujitsu), ["RECORD-B 0+20", "DATA-B1 0+2 x10", "DATA-B11 0+1", "DATA-B12 0+2"]);
    // A redefinition which is longer, or which ends with the byte of the bits, takes what it covers from the items after it.
    for d in [Dialect::Fujitsu, Dialect::Hitachi64] {
        for (redefinition, expected) in [
            ("PIC 1(8) BIT", ["R 0+2", "A 0+1", "B 0+1", "C 1+1"]),
            ("PIC X", ["R 0+2", "A 0+1", "B 0+1", "C 1+1"]),
            ("PIC 1(6) BIT", ["R 0+2", "A 0+1", "B 0+1", "C 0+2"]),
            ("PIC 1(2) BIT", ["R 0+1", "A 0+1", "B 0+1", "C 0+1"]),
        ] {
            let data = format!("01 R. 02 A PIC 1(4) BIT. 02 B REDEFINES A {redefinition}. 02 C PIC 1(4) BIT.");
            assert_eq!(layouts_for(&data, d), expected, "{d:?} {redefinition}");
        }
    }
    // Occurrences follow each other without slack bits.
    let data = "01 R. 02 A PIC 1(3) BIT OCCURS 6. 02 B PIC 1(8) BIT. 02 C PIC X.";
    assert_eq!(layouts_for(data, Dialect::Fujitsu), ["R 0+5", "A ?", "B 2+2", "C 4+1"]);
}

#[test]
fn encodings_of_fujitsu() {
    let names = "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n
        ALPHABET U8 FOR ALPHANUMERIC IS UTF8 U16 FOR NATIONAL IS UTF16LE U32 FOR NATIONAL IS UTF32LE.\nDATA DIVISION.";
    let names = names.replace(" U16 FOR", " ALPHABET U16 FOR").replace(" U32 FOR", " ALPHABET U32 FOR");
    let data = "01 A ENCODING IS U8 OR U32. 02 A1 PIC X(10). 02 A2 PIC N(10) ENCODING IS U16. 02 A3 PIC N(10).";
    let m = model_for(&program(data, "").replacen("DATA DIVISION.", &names, 1), Dialect::Fujitsu64);
    let sizes: Vec<u64> = m.programs[0].items.iter().map(|i| i.layout.unwrap().size).collect();
    assert_eq!(sizes, [70, 10, 20, 40]);
}

#[test]
fn currency_signs() {
    let sized = |sign: &str, picture: &str| {
        let names = format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n {sign}.\nDATA DIVISION.");
        let source = program(&format!("01 A PIC {picture}."), "").replacen("DATA DIVISION.", &names, 1);
        model(&source).programs[0].items[0].layout.map(|l| l.size)
    };
    assert_eq!(sized("CURRENCY SIGN IS \"$\"", "$,$$9.99"), Some(8));
    assert_eq!(sized("CURRENCY SIGN IS \"W\"", "WW9"), Some(3));
    assert_eq!(sized("CURRENCY SIGN IS \"#\" WITH PICTURE SYMBOL \"#\"", "##9"), Some(3));
    // The first # adds the three characters of EUR (p. 210 of the Language Reference of Enterprise COBOL 6.4).
    assert_eq!(sized("CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"#\"", "##9"), Some(5));
    assert_eq!(sized("CURRENCY SIGN IS \"EUR\" WITH PICTURE SYMBOL \"#\"", "Z9"), Some(2));
    assert_eq!(sized("DECIMAL-POINT IS COMMA", "\\\\\\9"), Some(4));
}

/// Bit data items and bit groups of Micro Focus, from level 14 on (lhpdf40q, lhpdf40v and lhpdf40g of REUZE Developer 6.0d,
/// HRLHLHPDF40Q, HRLHLHPDF40V, HRLHLHPDF40G), aligned as "Aligning Bit Data Items" tells (HHPFCHPERF1K).
#[test]
fn micro_focus_bit_items_hhpfchperf1k_hrlhlhpdf40v() {
    let at_level = |syntax: &str, level: &str, data: &str| -> (Vec<String>, Vec<String>) {
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&program(data, ""));
        assert!(results.valid, "{:?}", results.errors);
        let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
        rules.unspecified.take(level).unwrap();
        let m = analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
        let places = m.programs[0].items.iter().map(|i| {
            let times = |n: u64| if n == 1 { String::new() } else { format!(" x{n}") };
            format!("{} {}", i.name.as_deref().unwrap(), i.layout.map_or("?".to_string(), |l| format!("{}+{}{}", l.offset, l.size, times(l.occurrences))))
        });
        let issues = m.programs[0].issues.iter().map(|i| format!("{:?} {}", i.certainty, i.text));
        (places.collect(), issues.collect())
    };
    let at = |syntax: &str, data: &str| at_level(syntax, "refuse", data);
    // The next bit after a bit item or a bit group of the same level, SYNCHRONIZED or not; a byte for all others.
    let data = "01 G. 05 A PIC 1(3) BIT. 05 B PIC 1(2) BIT SYNC. 05 C PIC X. 05 D PIC 1(9) BIT. 05 E GROUP-USAGE BIT. 10 F PIC 1(4). 10 H PIC 1(5).
        05 I. 10 J PIC 1 BIT. 05 K PIC X.";
    let expected = ["G 0+7", "A 0+1", "B 0+1", "C 1+1", "D 2+2", "E 3+2", "F 3+1", "H 3+2", "I 5+1", "J 5+1", "K 6+1"].map(String::from).to_vec();
    for syntax in ["MF", "MF:LEVEL-14", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-11.0"] {
        assert_eq!(at(syntax, data), (expected.clone(), vec![]), "{syntax}");
    }
    // Those of level 1 and 77 start at a byte.
    let data = "01 L GROUP-USAGE BIT. 05 M PIC 1(6). 05 N PIC 1(3). 77 P PIC 1(3) BIT. 01 Q PIC 1(64) BIT.";
    assert_eq!(at("MF", data), (["L 0+2", "M 0+1", "N 0+2", "P 0+1", "Q 0+8"].map(String::from).to_vec(), vec![]));
    // Redefinitions, also longer ones; bytes cannot begin within one.
    let data = "01 R. 05 A PIC 1(4) BIT. 05 B REDEFINES A PIC 1(6) BIT. 05 C PIC 1(4) BIT. 05 D PIC X.";
    assert_eq!(at("MF", data), (["R 0+3", "A 0+1", "B 0+1", "C 0+2", "D 2+1"].map(String::from).to_vec(), vec![]));
    let (places, issues) = at("MF", "01 R. 05 A PIC 1(4) BIT. 05 C PIC 1(4) BIT. 05 D REDEFINES C PIC X.");
    assert_eq!(places, ["R ?", "A 0+1", "C 0+1", "D ?"]);
    assert_eq!(issues, ["Unsure where D is cannot be shown: it redefines C, which does not start at a byte"]);
    // One of bytes takes the whole byte, so the next bit item is after it.
    for (data, expected) in [
        ("01 R. 05 A PIC 1(4) BIT. 05 B REDEFINES A PIC X. 05 C PIC 1(4) BIT.", ["R 0+2", "A 0+1", "B 0+1", "C 1+1"]),
        ("01 R. 05 A PIC 1(4) BIT. 05 B REDEFINES A PIC 1(8) BIT. 05 C PIC 1(4) BIT.", ["R 0+2", "A 0+1", "B 0+1", "C 1+1"]),
        ("01 R. 05 A PIC 1(12) BIT. 05 B REDEFINES A PIC X. 05 C PIC 1(4) BIT.", ["R 0+2", "A 0+2", "B 0+1", "C 1+1"]),
    ] {
        assert_eq!(at("MF", data), (expected.map(String::from).to_vec(), vec![]), "{data}");
    }
    // Tables whose occurrences are of whole bytes from a byte on.
    for (data, expected) in [
        ("01 R. 05 A PIC 1(8) BIT OCCURS 3. 05 C PIC X.", &["R 0+4", "A 0+1 x3", "C 3+1"][..]),
        ("01 R. 05 G GROUP-USAGE BIT. 10 A PIC 1(8) OCCURS 2. 05 C PIC X.", &["R 0+3", "G 0+2", "A 0+1 x2", "C 2+1"]),
        ("01 T PIC 1(8) BIT OCCURS 2.", &["T 0+1 x2"]),
    ] {
        assert_eq!(at("MF", data), (expected.iter().map(|e| e.to_string()).collect(), vec![]), "{data}");
    }
    // The point UDT052, all others, which HHPFCHPERF1K does not tell though there are tables of bit data items (HRLHLHPDF402,
    // GUID-653C3E8B, which also gives bit groups 64 positions): by default neither the table, nor what follows it, nor the groups around it have a place; with
    // `unguaranteed` the occurrences follow each other bit by bit, and those which do not start at a byte have none to show.
    for (data, table, refused, accepted) in [
        ("01 R. 05 A PIC 1(8) BIT OCCURS 3. 05 B PIC 1(3) BIT OCCURS 2. 05 C PIC X.", "B", &["R ?", "A 0+1 x3", "B ?", "C ?"][..], &["R 0+5", "A 0+1 x3", "B ?", "C 4+1"][..]),
        ("01 R. 05 A PIC 1(4) BIT. 05 B PIC 1(8) BIT OCCURS 2. 05 C PIC X.", "B", &["R ?", "A 0+1", "B ?", "C ?"], &["R 0+4", "A 0+1", "B ?", "C 3+1"]),
        ("01 R. 05 G GROUP-USAGE BIT. 10 B PIC 1(3) OCCURS 2. 10 D PIC 1. 05 C PIC X.", "B", &["R ?", "G ?", "B ?", "D ?", "C ?"], &["R 0+2", "G 0+1", "B ?", "D 0+1", "C 1+1"]),
        ("01 R. 05 A PIC 1(4) BIT. 05 G GROUP-USAGE BIT. 10 B PIC 1(8) OCCURS 2.", "B", &["R ?", "A 0+1", "G ?", "B ?"], &["R 0+3", "A 0+1", "G 0+3", "B ?"]),
        ("01 B PIC 1(3) BIT OCCURS 2.", "B", &["B ?"], &["B ?"]),
        ("01 B GROUP-USAGE BIT OCCURS 2. 05 D PIC 1(3).", "B", &["B ?", "D ?"], &["B ?", "D ?"]),
    ] {
        for level in ["refuse", "measured"] {
            let (places, issues) = at_level("MF", level, data);
            assert_eq!(places, refused, "{level}: {data}");
            let start = format!("Sure not supported: the table {table} of bit data items, whose occurrences are not of whole bytes from a byte on (UDT052 unspecified.data.bit-table-occurrences-mf, unknown: ");
            assert!(matches!(issues.as_slice(), [one] if one.starts_with(&start) && one.ends_with("UDT052=<level> accepts it with unguaranteed)")), "{level}: {data}: {issues:?}");
        }
        cobaltite_rules::unspecified::take_reached();
        let (places, issues) = at_level("MF", "UDT052=unguaranteed", data);
        assert_eq!(places, accepted, "{data}");
        assert_eq!(issues, [format!("Unsure where {table} is cannot be shown: its occurrences do not start at a byte")], "{data}");
        let noticed: Vec<String> = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
        assert_eq!(noticed, ["UDT052"], "{data}");
    }
    // ALIGNED, which HHPFCHPERF1K only names, is not concerned where the item is of whole bytes from a byte on without it.
    let data = "01 R. 05 A PIC 1(8) BIT. 05 B PIC 1(4) BIT ALIGNED. 05 C PIC X.";
    assert_eq!(at("MF", data), (["R 0+3", "A 0+1", "B 1+1", "C 2+1"].map(String::from).to_vec(), vec![]));
    // The point UDT054, elsewhere: by default no place, as with UDT052; with `unguaranteed` the first bit of the first available
    // byte, for each occurrence of a table and for the group whose first item it is.
    for (data, item, refused, accepted) in [
        ("01 R. 05 A PIC 1(4) BIT. 05 B PIC 1(4) BIT ALIGNED. 05 C PIC X.", "B", &["R ?", "A 0+1", "B ?", "C ?"][..], &["R 0+3", "A 0+1", "B 1+1", "C 2+1"][..]),
        ("01 R. 05 A PIC X. 05 B PIC 1(3) BIT ALIGNED OCCURS 2. 05 C PIC X.", "B", &["R ?", "A 0+1", "B ?", "C ?"], &["R 0+4", "A 0+1", "B 1+1 x2", "C 3+1"]),
        ("01 B PIC 1(3) BIT ALIGNED OCCURS 2.", "B", &["B ?"], &["B 0+1 x2"]),
        // In a bit group.
        ("01 R GROUP-USAGE BIT. 05 A PIC 1. 05 B PIC 1 ALIGNED.", "B", &["R ?", "A 0+1", "B ?"], &["R 0+2", "A 0+1", "B 1+1"]),
        ("01 R. 05 A PIC 1(4) BIT. 05 G GROUP-USAGE BIT. 10 B PIC 1(2). 10 D PIC 1(3) ALIGNED. 05 C PIC X.", "D", &["R ?", "A 0+1", "G ?", "B ?", "D ?", "C ?"], &["R 0+3", "A 0+1", "G 0+2", "B 0+1", "D 1+1", "C 2+1"]),
        ("01 R. 05 A PIC 1(4) BIT. 05 G GROUP-USAGE BIT. 10 B PIC 1(2) ALIGNED. 10 D PIC 1.", "G", &["R ?", "A 0+1", "G ?", "B ?", "D ?"], &["R 0+2", "A 0+1", "G 1+1", "B 1+1", "D 1+1"]),
    ] {
        for level in ["refuse", "measured"] {
            let (places, issues) = at_level("MF", level, data);
            assert_eq!(places, refused, "{level}: {data}");
            let start = format!("Sure not supported: {item}, which has ALIGNED, or starts with an item which has it, and is not of whole bytes from a byte on without it (UDT054 unspecified.data.aligned-mf, unknown: ");
            assert!(matches!(issues.as_slice(), [one] if one.starts_with(&start) && one.ends_with("UDT054=<level> accepts it with unguaranteed)")), "{level}: {data}: {issues:?}");
        }
        cobaltite_rules::unspecified::take_reached();
        assert_eq!(at_level("MF", "UDT054=unguaranteed", data), (accepted.iter().map(|e| e.to_string()).collect(), vec![]), "{data}");
        let noticed: Vec<String> = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
        assert_eq!(noticed, ["UDT054"], "{data}");
    }
    // At every level no place: it redefines what does not start at a byte, or is in a table whose occurrences do not.
    for (data, places, issue) in [
        ("01 R. 05 A PIC 1(4) BIT. 05 B PIC 1(4) BIT. 05 C REDEFINES B PIC 1(4) BIT ALIGNED. 05 D PIC X.", &["R ?", "A 0+1", "B 0+1", "C ?", "D ?"][..], "where C is is not known: it has ALIGNED and redefines an item which does not start at a byte"),
        ("01 R. 05 A PIC 1(4) BIT. 05 G GROUP-USAGE BIT. 10 T GROUP-USAGE BIT OCCURS 2. 15 U PIC 1(8). 15 V PIC 1(8) ALIGNED.", &["R ?", "A 0+1", "G ?", "T ?", "U ?", "V ?"], "where G is is not known: ALIGNED is in a table whose occurrences do not start at a byte"),
        ("01 R. 05 G GROUP-USAGE BIT OCCURS 2. 10 A PIC 1. 10 B PIC 1 ALIGNED. 05 C PIC X.", &["R ?", "G ?", "A ?", "B ?", "C ?"], "the length of G is not known: how many bits an item in it has, or where it is, is not known"),
    ] {
        assert_eq!(at_level("MF", "UDT054=unguaranteed", data), (places.iter().map(|e| e.to_string()).collect(), vec![format!("Unsure {issue}")]), "{data}");
    }
    // What the syntax rules of HRLHLHPDF40V and HRLHLHPDF40G do not allow.
    for (data, why) in [
        ("01 R GROUP-USAGE BIT. 05 A PIC X.", "the length of R is not known: A in it is not of USAGE BIT with a picture of 1, which the items in one with GROUP-USAGE BIT have to be (HRLHLHPDF40V)"),
        ("01 R GROUP-USAGE BIT. 05 A PIC 1 USAGE DISPLAY.", "the length of R is not known: A in it is not of USAGE BIT with a picture of 1, which the items in one with GROUP-USAGE BIT have to be (HRLHLHPDF40V)"),
        ("01 R GROUP-USAGE BIT. 05 A PIC 1. 05 S GROUP-USAGE NATIONAL. 10 T PIC N.", "the length of R is not known: S in it is no bit group, which the groups in one with GROUP-USAGE BIT have to be (HRLHLHPDF40V)"),
        ("01 R GROUP-USAGE BIT USAGE BIT. 05 A PIC 1.", "the length of R is not known: R has both GROUP-USAGE BIT and a USAGE clause (HRLHLHPDF40V)"),
        ("01 R GROUP-USAGE BIT. 05 A PIC 1(60). 05 B PIC 1(5).", "the length of R is not known: a bit group has at most 64 bits, not 65 (HRLHLHPDF40V)"),
        ("01 R. 05 G GROUP-USAGE BIT. 10 A PIC 1(60). 10 B PIC 1(5).", "the length of G is not known: a bit group has at most 64 bits, not 65 (HRLHLHPDF40V)"),
        ("01 R GROUP-USAGE BIT. 05 A PIC 1(65).", "the length of R is not known, as that of A in it is not: a boolean picture has at most 64 positions, not 65 (HRLHLHPDF40G)"),
        ("01 R PIC 1(65).", "the length of R is not known: a boolean picture has at most 64 positions, not 65 (HRLHLHPDF40G)"),
        ("01 R PIC 1(65) BIT.", "the length of R is not known: a boolean picture has at most 64 positions, not 65 (HRLHLHPDF40G)"),
    ] {
        let (places, issues) = at("MF", data);
        assert_eq!((places[0].as_str(), issues.contains(&format!("Sure {why}"))), ("R ?", true), "{data}: {issues:?}");
    }
    // Before level 14 the books have no USAGE BIT.
    for syntax in ["MF:LEVEL-12", "MF:LEVEL-13", "MF:SX-4.0-SP2"] {
        let (places, issues) = at(syntax, "01 A PIC 1(4) BIT.");
        assert_eq!((places, issues), (vec!["A ?".to_string()], vec!["Unsure the length of A is not known: the rules of MF do not tell the size of USAGE BIT".to_string()]), "{syntax}");
    }
}

/// Which bits of its bytes a bit data item or bit group has (HHPFCHPERF1K, HRLHLHPDF40V): the first one, counted from the
/// high-order bit (HHPTCHPTIP05), and how many.
#[test]
fn micro_focus_bits_of_an_item_hhpfchperf1k_hhptchptip05() {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let data = "01 G. 05 A PIC 1(3) BIT. 05 B PIC 1(2) BIT. 05 C PIC X. 05 D PIC 1(9) BIT. 05 E GROUP-USAGE BIT. 10 F PIC 1(4). 10 H PIC 1(5).";
    let results = CobolParser::new(config).unwrap().parse_string(&program(data, ""));
    let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
    let bits = |name: &str| m.programs[0].items.iter().find(|i| i.name.as_deref() == Some(name)).unwrap().layout.unwrap().bits.map(|b| (b.first, b.length));
    let expected = [("G", None), ("A", Some((0, 3))), ("B", Some((3, 2))), ("C", None), ("D", Some((0, 9))), ("E", Some((1, 9))), ("F", Some((1, 4))), ("H", Some((5, 5)))];
    for (name, expected) in expected {
        assert_eq!(bits(name), expected, "{name}");
    }
}

/// SYNCHRONIZED of RM/COBOL, which DIALECT"RM" of Micro Focus has (sjz1742952238557), has no bit data items: where they are is not
/// known. Only the rule of the dialect is set here.
#[test]
fn micro_focus_bit_items_with_dialect_rm_sjz1742952238557() {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&program("01 R. 05 A PIC 1(4) BIT. 05 B PIC X.", ""));
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.storage.sync.boundaries = Some(cobaltite_rules::Boundaries::Even);
    let m = analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
    let p = &m.programs[0];
    assert!(p.items[0].layout.is_none() && p.items[1].layout.is_none());
    assert!(p.issues.iter().any(|i| i.text == "where A is aligned is not known: RM/COBOL, whose SYNCHRONIZED counts here, has no USAGE BIT"), "{:?}", p.issues.iter().map(|i| &i.text).collect::<Vec<_>>());
}

/// All as cobc 3.2 has them, see the example `compare_layouts`.
#[test]
fn gnucobol() {
    let gnu = |data| layouts_for(data, Dialect::GnuCobol);
    assert_eq!(gnu("01 A PIC 99 COMP. 01 B PIC 9(5) COMP-X. 01 C PIC 9(5) COMP-6. 01 D PIC X(3) COMP-5. 01 E INDEX. 01 F POINTER."), [
        "A 0+1", "B 0+3", "C 0+3", "D 0+4", "E 0+4", "F 0+8",
    ]);
    assert_eq!(gnu("01 R. 02 A PIC 1(9). 02 B PIC 1(9) BIT. 02 C PIC 1 BIT."), ["R 0+12", "A 0+9", "B 9+2", "C 11+1"]);
    // Slack bytes are in the group of the item, and not before it as with IBM.
    let data = "01 R. 02 A PIC X. 02 G. 03 B PIC S9(9) COMP SYNC.";
    assert_eq!(gnu(data), ["R 0+8", "A 0+1", "G 1+7", "B 4+4"]);
    assert_eq!(layouts(data), ["R 0+8", "A 0+1", "G 4+4", "B 4+4"]);
    // It is ignored for a group.
    assert_eq!(gnu("01 R SYNC. 02 A PIC X. 02 B PIC S9(9) COMP."), ["R 0+5", "A 0+1", "B 1+4"]);
    // The last item of a table goes to the end.
    let data = "01 R. 02 T OCCURS 2. 03 A PIC S9(9) COMP SYNC. 03 B PIC X. 03 C PIC X.";
    assert_eq!(gnu(data), ["R 0+16", "T 0+8 x2", "A 0+4", "B 4+1", "C 7+1"]);
    // Those of GCOS, which are floating point.
    assert_eq!(gnu("01 A COMP-9. 01 B COMP-10. 01 C COMPUTATIONAL-15."), ["A 0+4", "B 0+8", "C 0+8"]);
    // Their VALUE is in place of the picture.
    assert_eq!(gnu("01 R. 02 A VALUE 'a''b'. 02 B VALUE X'4142'."), ["R 0+5", "A 0+3", "B 3+2"]);
    assert_eq!(layouts("01 A VALUE 'abc'."), ["A ?"]);
    // As long as a long of C.
    assert_eq!(gnu("01 R. 02 A PIC X. 02 B SIGNED-LONG."), ["R ?", "A 0+1", "B ?"]);
}

/// Layouts of Micro Focus with `$SET` directives before the program.
fn mf_layouts(directives: &str, data: &str) -> Vec<String> {
    let source = format!("{directives}\n{}", program(data, ""));
    let m = model_for(&source, Dialect::MicroFocus);
    m.programs[0]
        .items
        .iter()
        .map(|i| {
            let name = i.name.as_deref().unwrap_or("FILLER");
            match i.layout {
                None => format!("{name} ?"),
                Some(l) => {
                    let times = if l.occurrences == 1 { String::new() } else { format!(" x{}", l.occurrences) };
                    format!("{name} {}+{}{times}", l.offset, l.size)
                }
            }
        })
        .collect()
}

/// Each usage after one byte, with SYNC: its offset and size, or `?`.
fn mf_after_one_byte(directives: &str, usage: &str) -> String {
    let all = mf_layouts(directives, &format!("01 R. 05 A PIC X. 05 B {usage} SYNC."));
    all[2].clone()
}

/// "When NOIBMCOMP is specified, the SYNCHRONIZED clause is treated as documentary only"
/// (HRLHLHPDF40N; lhpdf40n of Server Express 4.0 SP2; lrpdf4 of Object COBOL 4.1), and NOMFSYNC is the
/// default (HRCDRHCDIR83): no usage gets slack bytes.
#[test]
fn micro_focus_sync_is_documentary_by_default() {
    for (usage, size) in [
        ("PIC S9(4) COMP", 2),
        ("PIC S9(5) COMP", 3),
        ("PIC S9(9) BINARY", 4),
        ("PIC S9(18) COMP-4", 8),
        ("PIC S9(4) COMP-5", 2),
        ("PIC 9(9) COMP-5", 4),
        ("PIC X(4) COMP-X", 4),
        ("PIC 9(5) COMP-X", 3),
        ("BINARY-LONG", 4),
        ("POINTER", 4),
        ("PROCEDURE-POINTER", 4),
        ("PROGRAM-POINTER", 4),
        ("INDEX", 4),
        ("COMP-1", 4),
        ("COMP-2", 8),
        ("OBJECT REFERENCE", 4),
        ("PIC S9(5) COMP-3", 3),
        ("PIC X(3)", 3),
    ] {
        assert_eq!(mf_after_one_byte("", usage), format!("B 1+{size}"), "{usage}");
        assert_eq!(mf_after_one_byte("$SET NOIBMCOMP NOMFSYNC", usage), format!("B 1+{size}"), "{usage}");
    }
    // On a group it holds for the items in it, which changes nothing either (HRLHLHPDF40N).
    assert_eq!(mf_layouts("", "01 R SYNC. 05 A PIC X. 05 B PIC S9(9) COMP."), ["R 0+5", "A 0+1", "B 1+4"]);
}

/// IBMCOMP: word-storage mode (HRCDRHCDIR3M; table 5 and "Synchronization" of lhclan of Server
/// Express 4.0 SP2, HRLHLHCLANU935 and 936).
#[test]
fn micro_focus_sync_with_ibmcomp() {
    let ibm = |usage| mf_after_one_byte("$SET IBMCOMP", usage);
    // COMP and COMP-5 take 2, 4 or 8 bytes, and are put on a boundary of their size.
    assert_eq!(ibm("PIC S9(4) COMP"), "B 2+2");
    assert_eq!(ibm("PIC S9(5) COMP"), "B 4+4");
    assert_eq!(ibm("PIC 9(2) BINARY"), "B 2+2");
    assert_eq!(ibm("PIC S9(18) COMP-4"), "B 8+8");
    assert_eq!(ibm("PIC S9(9) COMP-5"), "B 4+4");
    assert_eq!(ibm("PIC 9(12) COMP-5"), "B 8+8");
    // COMP-X is not affected by IBMCOMP and SYNCHRONIZED (HRLHLHCLANU943).
    assert_eq!(ibm("PIC X(4) COMP-X"), "B 1+4");
    // Nor are DISPLAY and COMP-3 (HRLHLHCLANU933, 942).
    assert_eq!(ibm("PIC 9(3)"), "B 1+3");
    assert_eq!(ibm("PIC S9(5) COMP-3"), "B 1+3");
    // "Padding bytes can be generated" before pointers, and no page tells how many (HRLHLHCLANU944,
    // 945, GUID-1DBCBAE5); nor for INDEX, COMP-1 and COMP-2.
    for usage in ["POINTER", "PROCEDURE-POINTER", "PROGRAM-POINTER", "INDEX", "COMP-1", "COMP-2", "OBJECT REFERENCE"] {
        assert_eq!(ibm(usage), "B ?", "{usage}");
    }
    // Without SYNC they are where they are.
    assert_eq!(mf_layouts("$SET IBMCOMP", "01 R. 05 A PIC X. 05 B POINTER."), ["R 0+5", "A 0+1", "B 1+4"]);
    // The example of implicit FILLER bytes (HRLHLHCLANU938, its figure HRLHLHCLAN02IMG): the second
    // occurrence of GROUP-ITEM begins at 18, after a byte which makes the first 16 long.
    let data = "01 COMPOUND-REPEATED-RECORD. 02 ELEMENTARY-ITEM-1 PIC X(2). 02 GROUP-ITEM OCCURS 3 TIMES.
        03 ELEMENTARY-ITEM-2 PIC X. 03 ELEMENTARY-ITEM-3 PIC S9(2) COMP SYNC.
        03 ELEMENTARY-ITEM-4 PIC S9(4)V9(2) COMP SYNC. 03 ELEMENTARY-ITEM-5 PIC X(5).";
    assert_eq!(mf_layouts("$SET IBMCOMP", data), [
        "COMPOUND-REPEATED-RECORD 0+50", "ELEMENTARY-ITEM-1 0+2", "GROUP-ITEM 2+16 x3", "ELEMENTARY-ITEM-2 2+1",
        "ELEMENTARY-ITEM-3 4+2", "ELEMENTARY-ITEM-4 8+4", "ELEMENTARY-ITEM-5 12+5",
    ]);
    // NOIBMCOMP afterwards gives back byte storage.
    assert_eq!(mf_after_one_byte("$SET IBMCOMP NOIBMCOMP", "PIC S9(5) COMP"), "B 1+3");
}

/// BINARY (n) with IBMCOMP: "the value is adjusted, if necessary, to the next word storage number of bytes that is equal or
/// greater" (HRLHLHPDF40Q), so 2, 4, 8 or 16 (HRLHLHCLANU935); with NOIBMCOMP it is n.
#[test]
fn micro_focus_ibmcomp_raises_given_bytes_hrlhlhpdf40q() {
    for (n, word) in [(1, 2), (2, 2), (3, 4), (4, 4), (5, 8), (8, 8), (9, 16), (16, 16)] {
        for usage in ["BINARY", "COMP", "COMP-4", "COMP-5"] {
            let data = format!("01 R PIC 9 {usage}({n}).");
            assert_eq!(mf_layouts("$SET IBMCOMP", &data), [format!("R 0+{word}")], "{data}");
            assert_eq!(mf_layouts("$SET IBMCOMP NOIBMCOMP", &data), [format!("R 0+{n}")], "{data}");
            assert_eq!(mf_layouts("", &data), [format!("R 0+{n}")], "{data}");
        }
    }
    // SYNC then goes by the word (HRLHLHCLANU936), and is documentary without IBMCOMP; the bytes which a group gives are raised too.
    for (n, word) in [(1, 2), (3, 4), (5, 8)] {
        assert_eq!(mf_after_one_byte("$SET IBMCOMP", &format!("PIC 9 BINARY({n})")), format!("B {word}+{word}"));
        assert_eq!(mf_after_one_byte("", &format!("PIC 9 BINARY({n})")), format!("B 1+{n}"));
    }
    // The boundaries are of 2, 4 and 8 bytes (HRLHLHCLANU935; records go on 8, HRLHLHCLANU937): none is told for the word of 16, the point UDT051.
    for n in [9, 16] {
        assert_eq!(mf_after_one_byte("$SET IBMCOMP", &format!("PIC 9 BINARY({n})")), "B ?");
        assert_eq!(mf_after_one_byte("", &format!("PIC 9 BINARY({n})")), format!("B 1+{n}"));
    }
    assert_eq!(mf_layouts("$SET IBMCOMP", "01 R USAGE COMP(3). 05 A PIC 9."), ["R 0+4", "A 0+4"]);
}

/// Items of COMP, COMP-5 and COMP-X with 19 to 38 digits or X(9) to X(16) in a record (HRLHLHCLANU935, HRLHLHCLANU943). At 2.1 they
/// need INTLEVEL"4", which is given outside the source (HRCDRHCDIR3T); at 2.3 Update 2 and later they need nothing.
#[test]
fn micro_focus_long_binaries_hrlhlhclanu935_hrlhlhclanu943() {
    let data = "01 R. 05 A PIC S9(19) COMP. 05 B PIC 9(19) COMP-5. 05 C PIC 9(38) COMP-X. 05 D PIC X(9) COMP-X. 05 E PIC X(16) COMP-5. 05 F PIC X.";
    let at = |syntax: &str, outside: &[&str]| -> Vec<String> {
        let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&program(data, ""));
        assert!(results.valid, "{:?}", results.errors);
        let directives = std::sync::Arc::new(Directives { outside: outside.iter().map(|d| d.to_string()).collect(), ..Default::default() });
        let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let m = analyze(&results.tree.unwrap(), Options { rules, directives, ..Options::of(Dialect::MicroFocus) });
        m.programs[0].items.iter().map(|i| format!("{} {}", i.name.as_deref().unwrap(), i.layout.map_or("?".to_string(), |l| format!("{}+{}", l.offset, l.size)))).collect()
    };
    let long = ["R 0+59", "A 0+9", "B 9+8", "C 17+16", "D 33+9", "E 42+16", "F 58+1"];
    for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-11.0"] {
        assert_eq!(at(syntax, &[]), long, "{syntax}");
    }
    assert_eq!(at("MF:VC-2.1", &["INTLEVEL\"4\""]), long);
    for outside in [&[][..], &["INTLEVEL\"2\""]] {
        let found = at("MF:VC-2.1", outside);
        for item in ["A ?", "B ?", "C ?", "D ?", "E ?"] {
            assert!(found.iter().any(|f| f == item), "{outside:?}: {found:?}");
        }
    }
    // Words of 16 bytes with IBMCOMP, but for COMP-X and X(n); one with SYNC has no boundary which is told, the point UDT051.
    assert_eq!(mf_layouts("$SET IBMCOMP", data), ["R 0+66", "A 0+16", "B 16+8", "C 24+16", "D 40+9", "E 49+16", "F 65+1"]);
    for usage in ["PIC S9(19) COMP", "PIC 9(20) BINARY", "PIC S9(38) COMP-5", "PIC X(12) COMP-5"] {
        assert_eq!(mf_after_one_byte("$SET IBMCOMP", usage), "B ?", "{usage}");
        assert!(mf_after_one_byte("", usage).starts_with("B 1+"), "{usage}");
    }
    assert_eq!(mf_after_one_byte("$SET IBMCOMP", "PIC 9(19) COMP"), "B 8+8");
    assert_eq!(mf_after_one_byte("$SET IBMCOMP", "PIC 9(38) COMP-X"), "B 1+16");
}

/// Micro Focus with the storage of DIALECT"RM" alone.
fn rm_model(source: &str) -> Model {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/cobaltite-cli/tests/compile/rules/dialect-rm-storage-mf.toml");
    let rules = cobaltite_semantics::Rules::load(&[file.to_string()], std::path::Path::new("")).unwrap();
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}", results.errors);
    analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) })
}

fn rm_layouts(directives: &str, data: &str) -> Vec<String> {
    let m = rm_model(&format!("{directives}\n{}", program(data, "")));
    let shown = |i: &cobaltite_semantics::DataItem| match i.layout {
        None => format!("{} ?", i.name.as_deref().unwrap_or("FILLER")),
        Some(l) => format!("{} {}+{}{}", i.name.as_deref().unwrap_or("FILLER"), l.offset, l.size, if l.occurrences == 1 { String::new() } else { format!(" x{}", l.occurrences) }),
    };
    m.programs[0].items.iter().map(shown).collect()
}

/// DIALECT"RM": words of 2, 4, 8 and 16 bytes (RM/COBOL Language Reference 12, p. 143; GUID-FFB75D4D), BINARY (n) of n bytes,
/// "different" from IBMCOMP (sjz1742952238557; HRLHLHDRMF01U909: n from 1 to 16).
#[test]
fn micro_focus_dialect_rm_binary_sizes_sjz1742952238557() {
    for usage in ["BINARY", "COMP", "COMP-4", "COMP-5"] {
        for (digits, bytes) in [(1, 2), (4, 2), (5, 4), (9, 4), (10, 8), (18, 8), (19, 16), (30, 16)] {
            for sign in ["", "S"] {
                assert_eq!(rm_layouts("", &format!("01 R PIC {sign}9({digits}) {usage}.")), [format!("R 0+{bytes}")], "{sign}{digits} {usage}");
            }
        }
        for n in 1..=16 {
            assert_eq!(rm_layouts("", &format!("01 R PIC 9 {usage}({n}).")), [format!("R 0+{n}")], "{usage}");
        }
    }
    // n is "1 or more and 16 or less" (HRLHLHDRMF01U909).
    for n in [0, 17] {
        assert_eq!(rm_layouts("", &format!("01 R PIC 9 BINARY({n}).")), ["R ?"], "{n}");
    }
    // The bytes of a group are for its items without a USAGE clause (HRLHLHDRMF01U909), so G BINARY and its C take the table of RM/COBOL.
    assert_eq!(rm_layouts("", "01 R USAGE COMP(3). 05 A PIC 9. 05 B PIC 9 BINARY(1). 05 G BINARY. 10 C PIC 9."), ["R 0+6", "A 0+3", "B 3+1", "G 4+2", "C 4+2"]);
}

/// SYNCHRONIZED of DIALECT"RM" "follows ... RM/COBOL specifications" (sjz1742952238557): an item of any usage begins on an
/// even byte, and one of an odd length has a FILLER byte after it, or before it with RIGHT (RM/COBOL Language Reference 12,
/// pp. 139-140). USAGE INDEX is so without the clause (pp. 140, 145).
#[test]
fn micro_focus_dialect_rm_sync_on_even_bytes_sjz1742952238557() {
    let after_one = |usage: &str| rm_layouts("", &format!("01 R. 05 A PIC X. 05 B {usage}. 05 C PIC X."));
    for (usage, b, c) in [
        ("PIC S9(4) COMP SYNC", "2+2", 4),
        ("PIC S9(9) BINARY SYNC LEFT", "2+4", 6),
        ("PIC S9(18) COMP-5 SYNC", "2+8", 10),
        ("PIC 9 BINARY(1) SYNC", "2+1", 4),
        ("PIC 9 BINARY(1) SYNC RIGHT", "3+1", 4),
        ("PIC S9(4) COMP SYNC RIGHT", "2+2", 4),
        ("PIC X(3) SYNC", "2+3", 6),
        ("PIC X(3) SYNCHRONIZED RIGHT", "3+3", 6),
        ("PIC S9(5) COMP-3 SYNC", "2+3", 6),
        ("PIC X(4) COMP-X SYNC", "2+4", 6),
        ("PIC X(4)", "1+4", 5),
        ("PIC S9(4) COMP", "1+2", 3),
        ("POINTER SYNC", "2+4", 6),
        ("INDEX", "2+4", 6),
        ("INDEX SYNC", "2+4", 6),
    ] {
        assert_eq!(after_one(usage), [format!("R 0+{}", c + 1), "A 0+1".into(), format!("B {b}"), format!("C {c}+1")], "{usage}");
    }
    // The FILLER byte counts in the group, and with each occurrence of a table.
    assert_eq!(rm_layouts("", "01 R. 05 A PIC X(3) SYNC."), ["R 0+4", "A 0+3"]);
    assert_eq!(rm_layouts("", "01 R. 05 T OCCURS 3. 10 A PIC X. 10 B PIC 9(4) COMP SYNC."), ["R 0+12", "T 0+4 x3", "A 0+1", "B 2+2"]);
    assert_eq!(rm_layouts("", "01 R. 05 A PIC X. 05 B PIC 9(4) COMP SYNC OCCURS 3."), ["R 0+8", "A 0+1", "B 2+2 x3"]);
    // A group on an even byte whose first item has it, and a redefinition of an item on one.
    assert_eq!(rm_layouts("", "01 R. 05 A PIC XX. 05 G. 10 B PIC 9 COMP SYNC."), ["R 0+4", "A 0+2", "G 2+2", "B 2+2"]);
    assert_eq!(rm_layouts("", "01 R. 05 A PIC XX. 05 B REDEFINES A PIC 9 COMP SYNC."), ["R 0+2", "A 0+2", "B 0+2"]);
    // A redefinition has the FILLER byte before an item with RIGHT too, as "unused character positions" are "included in"
    // those redefined (p. 139).
    assert_eq!(rm_layouts("", "01 R. 05 A PIC X(3) SYNC RIGHT. 05 B REDEFINES A PIC X(4)."), ["R 0+4", "A 1+3", "B 0+4"]);
    assert_eq!(rm_layouts("", "01 R. 05 Z PIC X. 05 A PIC X(3) SYNC RIGHT. 05 B REDEFINES A PIC 9(4) COMP SYNC. 05 C PIC X."), ["R 0+7", "Z 0+1", "A 3+3", "B 2+2", "C 6+1"]);
    assert_eq!(rm_layouts("", "01 R. 05 A PIC X(3) SYNC. 05 B REDEFINES A PIC X(4). 05 C PIC X."), ["R 0+5", "A 0+3", "B 0+4", "C 4+1"]);
    // After a group: on an even byte there is no FILLER to place, on an odd one no page tells whether it is in the group (UDT050).
    assert_eq!(rm_layouts("", "01 R. 05 G. 10 A PIC XX. 05 B PIC 9 COMP SYNC."), ["R 0+4", "G 0+2", "A 0+2", "B 2+2"]);
    assert_eq!(rm_layouts("", "01 R. 05 G. 10 A PIC X. 05 B PIC 9 COMP SYNC."), ["R ?", "G 0+1", "A 0+1", "B ?"]);
    assert_eq!(rm_layouts("", "01 R. 05 G. 10 A PIC X. 05 Z PIC XX. 05 B PIC 9 COMP SYNC."), ["R 0+6", "G 0+1", "A 0+1", "Z 1+2", "B 4+2"]);
    // What Cobaltite does not do is no problem of the program, but uncertain.
    for (data, what) in [
        ("01 R. 05 A PIC X(3) SYNC OCCURS 2.", "not supported: A with both OCCURS and SYNCHRONIZED and an odd length"),
        ("01 R PIC X(3) SYNC RIGHT. 01 S REDEFINES R PIC X(4).", "not supported: S, which redefines a record of an odd length with SYNCHRONIZED RIGHT"),
    ] {
        let m = rm_model(&program(data, ""));
        let found: Vec<_> = m.programs[0].issues.iter().filter(|i| i.text.starts_with("not supported")).map(|i| (i.certainty, i.text.starts_with(what))).collect();
        assert_eq!(found, [(Certainty::Unsure, true)], "{data}");
    }
    // COMP"UNPACKED", which the dialect sets too, has odd lengths.
    assert_eq!(rm_layouts("$SET COMP\"UNPACKED\"", "01 R. 05 A PIC X. 05 B PIC 9(3) COMP SYNC. 05 C PIC X."), ["R 0+7", "A 0+1", "B 2+3", "C 6+1"]);
    // MFSYNC and ACUSYNC change SYNC in a way no page tells for it: uncertain.
    for set in ["$SET MFSYNC", "$SET ACUSYNC"] {
        assert_eq!(rm_layouts(set, "01 R. 05 A PIC X. 05 B PIC 9(4) COMP SYNC."), ["R ?", "A 0+1", "B ?"], "{set}");
    }
}

/// MFSYNC aligns COMP, COMP-X and COMP-5 of 2, 4 and 8 bytes by their size, up to its value, 4 without one (HRCDRHCDIR83).
/// The page has no other size: such an item is uncertain. With IBMCOMP, which aligns them too, only "8" says the same.
#[test]
fn micro_focus_mfsync_hrcdrhcdir83() {
    for (usage, [two, four, eight]) in [
        ("PIC S9(4) COMP", ["B 2+2"; 3]),
        ("PIC X(4) COMP-X", ["B 2+4", "B 4+4", "B 4+4"]),
        ("PIC S9(9) COMP-5", ["B 2+4", "B 4+4", "B 4+4"]),
        ("PIC X(8) COMP-X", ["B 2+8", "B 4+8", "B 8+8"]),
        ("PIC S9(18) COMP", ["B 2+8", "B 4+8", "B 8+8"]),
        ("PIC 9(2) COMP", ["B 1+1"; 3]),
        ("PIC 9(6) COMP", ["B ?"; 3]),
        ("PIC X(3) COMP-X", ["B ?"; 3]),
    ] {
        for (set, place) in [("MFSYNC\"2\"", two), ("MFSYNC\"4\"", four), ("MFSYNC", four), ("SYNC", four), ("MFSYNC\"8\"", eight), ("MFSYNC\"8\" NOIBMCOMP", eight)] {
            assert_eq!(mf_after_one_byte(&format!("$SET {set}"), usage), place, "{set} {usage}");
        }
    }
    for set in ["MFSYNC\"8\" IBMCOMP", "IBMCOMP MFSYNC\"8\""] {
        assert_eq!(mf_after_one_byte(&format!("$SET {set}"), "PIC S9(9) COMP-5"), "B 4+4", "{set}");
    }
    for set in ["MFSYNC\"2\" IBMCOMP", "IBMCOMP MFSYNC"] {
        assert_eq!(mf_after_one_byte(&format!("$SET {set}"), "PIC S9(9) COMP-5"), "B ?", "{set}");
    }
    assert_eq!(mf_after_one_byte("$SET MFSYNC NOMFSYNC", "PIC X(4) COMP-X"), "B 1+4");
    assert_eq!(mf_after_one_byte("$SET MFSYNC NOMFSYNC NOIBMCOMP", "PIC S9(4) COMP"), "B 1+2");
    // Other usages are not named on the page.
    assert_eq!(mf_after_one_byte("$SET MFSYNC", "POINTER"), "B 1+4");
}

/// COMP-6 (HRCDRHCDIR21): two digits in each byte without a sign; with "2", the default, one with S is as COMP-3. "1" is
/// COMP (HRLHLHDRMF01U909 of Enterprise Developer 2.1) with the bytes of the table in compatibility-guide-32 of COBOL for UNIX, HP
/// MPE/iX 5.0: from 11 digits on a null byte is before the item, which a redefinition of the item alone does not have.
#[test]
fn micro_focus_comp_6_hrcdrhcdir21() {
    let data = "01 R. 05 A PIC 99 COMP-6. 05 B PIC 9(3) COMP-6. 05 C PIC X.";
    for set in ["", "COMP-6\"2\"", "COMP-6\"3\""] {
        assert_eq!(mf_layouts(&format!("$SET ADDRSV\"COMP-6\" {set}"), data), ["R 0+4", "A 0+1", "B 1+2", "C 3+1"], "{set}");
    }
    assert_eq!(mf_layouts("$SET ADDRSV\"COMP-6\"", "01 A PIC S99 COMP-6."), ["A 0+2"]);
    let binary = |data: &str| mf_layouts("$SET ADDRSV\"COMP-6\" COMP-6\"1\"", data);
    for (digits, before, size) in [
        (1, 0, 1), (2, 0, 1), (3, 0, 2), (4, 0, 2), (5, 0, 3), (6, 0, 3), (7, 0, 4), (8, 0, 4), (9, 0, 5), (10, 0, 5),
        (11, 1, 5), (12, 1, 5), (13, 1, 6), (14, 1, 6), (15, 1, 7), (16, 1, 7), (17, 1, 8), (18, 1, 8),
    ] {
        let found = binary(&format!("01 R. 05 A PIC X. 05 B PIC 9({digits}) COMP-6. 05 C PIC X."));
        let end = 1 + before + size;
        assert_eq!(found, [format!("R 0+{}", end + 1), "A 0+1".into(), format!("B {}+{size}", 1 + before), format!("C {end}+1")], "{digits}");
    }
    assert_eq!(binary("01 R. 05 B PIC 9(11) COMP-6. 05 C REDEFINES B PIC X(5)."), ["R 0+6", "B 1+5", "C 1+5"]);
    // A redefinition of the item alone has no null byte of its own; one of its group has it, as the group has.
    assert_eq!(binary("01 R. 05 B PIC 9(11) COMP-6. 05 C REDEFINES B PIC 9(11) COMP-6."), ["R 0+6", "B 1+5", "C 1+5"]);
    assert_eq!(
        binary("01 R. 05 G. 10 B PIC 9(11) COMP-6. 05 H REDEFINES G. 10 C PIC 9(11) COMP-6."),
        ["R 0+6", "G 0+6", "B 1+5", "H 0+6", "C 1+5"]
    );
    // No page tells where the byte is in these.
    for data in [
        "01 R. 05 X PIC X(6). 05 C REDEFINES X PIC 9(11) COMP-6.",
        "01 R. 05 B PIC 9(11) COMP-6. 05 H REDEFINES B. 10 C PIC 9(11) COMP-6.",
    ] {
        assert!(binary(data).iter().any(|l| l.ends_with('?')), "{data}: {:?}", binary(data));
    }
    assert_eq!(binary("01 R. 05 T OCCURS 2. 10 B PIC 9(11) COMP-6."), ["R 0+12", "T 0+6 x2", "B 1+5"]);
    assert_eq!(binary("01 A PIC 9(11) COMP-6."), ["A 0+5"]);
    assert_eq!(binary("01 R. 05 B PIC 9(11) COMP-6 OCCURS 2."), ["R ?", "B ?"]);
    assert_eq!(binary("01 A PIC 9(19) COMP-6."), ["A ?"]);
    assert_eq!(mf_layouts("$SET ADDRSV\"COMP-6\" COMP-6\"1\" IBMCOMP", "01 A PIC 99 COMP-6."), ["A 0+2"]);
}

/// ACUSYNC (GUID-363C40C7): binary items with SYNC go on the boundaries of ACUCOBOL-GT, 2, 4 or 8 by their bytes (BKRFRFDATAS046), and a
/// group on that of its most restrictive one, a multiple of which is its length. NOIBMCOMP does not switch it off, as ACU sets
/// ACUSYNC and leaves it (GUID-338E190E).
#[test]
fn micro_focus_acusync_guid_363c40c7() {
    for set in ["ACUSYNC", "ACUSYNC NOIBMCOMP", "ACUSYNC IBMCOMP", "ACUSYNC MFSYNC\"8\"", "MFSYNC\"8\" ACUSYNC"] {
        for (usage, place) in [
            ("PIC S9(4) COMP", "B 2+2"), ("PIC X(4) COMP-X", "B 4+4"), ("PIC S9(9) COMP-5", "B 4+4"), ("PIC S9(18) COMP", "B 8+8"), ("PIC X(3) COMP-X", "B 4+3"),
            ("POINTER", "B 4+4"), ("COMP-1", "B 4+4"), ("COMP-2", "B 8+8"), ("PIC X(3)", "B 1+3"), ("PIC S9(5) COMP-3", "B 1+3"),
        ] {
            assert_eq!(mf_after_one_byte(&format!("$SET {set}"), usage), place, "{set} {usage}");
        }
    }
    // One byte stands on a multiple of 2, 3 bytes on 4 and 5 on 8.
    for (usage, place) in [("PIC S9(2) COMP", "B 2+1"), ("PIC S9(6) COMP", "B 4+3"), ("PIC S9(10) COMP", "B 8+5")] {
        assert_eq!(mf_after_one_byte("$SET ACUSYNC", usage), place, "{usage}");
    }
    let layouts = |data: &str| mf_layouts("$SET ACUSYNC", data);
    assert_eq!(layouts("01 R. 05 A PIC X. 05 G. 10 D COMP-2 SYNC. 10 E PIC X. 05 Z PIC X."), ["R 0+32", "A 0+1", "G 8+16", "D 8+8", "E 16+1", "Z 24+1"]);
    // The group goes on the boundary of an item which is not its first.
    assert_eq!(layouts("01 R. 05 A PIC X. 05 G. 10 E PIC X. 10 D COMP-2 SYNC."), ["R 0+24", "A 0+1", "G 8+16", "E 8+1", "D 16+8"]);
    assert_eq!(layouts("01 R. 05 T OCCURS 2. 10 D COMP-2 SYNC. 10 E PIC X."), ["R 0+32", "T 0+16 x2", "D 0+8", "E 8+1"]);
    // Without SYNC nothing is moved, and SYNC of a group is that of its items.
    assert_eq!(layouts("01 R. 05 A PIC X. 05 D COMP-2. 05 C PIC X."), ["R 0+10", "A 0+1", "D 1+8", "C 9+1"]);
    assert_eq!(layouts("01 R SYNC. 05 A PIC X. 05 B PIC S9(9) COMP."), ["R 0+8", "A 0+1", "B 4+4"]);
    // A redefinition is where the item is which it redefines (HRLHLHPDF40K).
    assert_eq!(layouts("01 R. 05 A PIC X. 05 B COMP-2 SYNC. 05 C REDEFINES B PIC S9(18) COMP SYNC. 05 D PIC X."), ["R 0+24", "A 0+1", "B 8+8", "C 8+8", "D 16+1"]);
}

/// The point UDI081: MFSYNC with a lower value, whose value is the "maximum boundary" (HRCDRHCDIR83), items of more than 8 bytes, a group
/// whose length OCCURS DEPENDING ON changes (GUID-363C40C7), and a redefinition of an item which is not on the boundary (HRLHLHPDF40K). No level accepts it.
#[test]
fn micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83() {
    for (set, data) in [
        ("ACUSYNC MFSYNC\"2\"", "01 R. 05 A PIC X. 05 B PIC S9(9) COMP SYNC."),
        ("ACUSYNC MFSYNC\"4\"", "01 R. 05 A PIC X. 05 B PIC S9(18) COMP SYNC."),
        ("ACUSYNC", "01 R. 05 A PIC X. 05 B PIC S9(20) COMP SYNC."),
        ("ACUSYNC", "01 K PIC 9. 01 R. 05 B PIC S9(9) COMP SYNC. 05 T PIC X OCCURS 1 TO 5 DEPENDING ON K."),
        ("ACUSYNC", "01 R. 05 A PIC X. 05 B PIC X(8). 05 C REDEFINES B COMP-2 SYNC."),
    ] {
        for level in ["refuse", "unguaranteed"] {
            let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
            let results = CobolParser::new(config).unwrap().parse_string(&format!("$SET {set}\n{}", program(data, "")));
            assert!(results.valid, "{:?}", results.errors);
            let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
            rules.unspecified.take(&format!("UDI081={level}")).unwrap();
            let m = analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
            let texts: Vec<&str> = m.programs[0].issues.iter().filter(|i| i.certainty == Certainty::Sure).map(|i| i.text.as_str()).collect();
            assert!(texts.iter().any(|t| t.starts_with("not supported: ") && t.contains("(UDI081 unspecified.directives.acusync-boundary")), "{set} {data} {level}: {texts:?}");
        }
    }
    // The items which MFSYNC does not hold back.
    assert_eq!(mf_after_one_byte("$SET ACUSYNC MFSYNC\"4\"", "PIC S9(9) COMP"), "B 4+4");
}

/// P64, for the 64-bit environment (HRCDRHCDIR92): 64-bit pointers; PROCEDURE-POINTER of 8 bytes
/// (HRLHLHCLANU945 of 8.0 to 11.0), and PROGRAM-POINTER, which is one (HRLHLHPDF40Q). An object
/// reference has 4 bytes, and INDEX has 8 only with AMODE"64" (HRLHLHPDF40Q).
#[test]
fn micro_focus_64_bits() {
    let data = "01 R. 05 A POINTER. 05 B PROCEDURE-POINTER. 05 C PROGRAM-POINTER. 05 D OBJECT REFERENCE. 05 E INDEX.
        05 F PIC S9(9) COMP-5. 05 G PIC X(8) COMP-X. 05 H BINARY-DOUBLE.";
    assert_eq!(mf_layouts("$SET P64", data), [
        "R 0+52", "A 0+8", "B 8+8", "C 16+8", "D 24+4", "E 28+4", "F 32+4", "G 36+8", "H 44+8",
    ]);
    assert_eq!(mf_layouts("", data), [
        "R 0+40", "A 0+4", "B 4+4", "C 8+4", "D 12+4", "E 16+4", "F 20+4", "G 24+8", "H 32+8",
    ]);
    assert_eq!(mf_layouts("$SET P64 NOP64", "01 A POINTER."), ["A 0+4"]);
    // SYNC is still documentary.
    assert_eq!(mf_after_one_byte("$SET P64", "POINTER"), "B 1+8");
}

/// Where neither the platform nor a directive tells the size of an address, the places after a pointer are not told, and check names the
/// platform (wxl1742952461947 of Visual COBOL 12.0, HRCDRHCDIR92).
#[test]
fn layout_without_a_platform_wxl1742952461947() {
    let source = program("01 G. 05 A PIC X. 05 P POINTER. 05 Z PIC X. 01 X. 05 Y PIC X(3).", "");
    let told = |set: &str| {
        let m = model_for(&format!("{set}\n{source}"), Dialect::MicroFocus);
        let p = &m.programs[0];
        let untold: Vec<_> = (0..p.items.len()).map(|i| p.untold_layout(i)).collect();
        (untold, p.issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>())
    };
    let (untold, issues) = told("");
    // G, A, P, Z, X, Y: the offset, and the length.
    assert_eq!(untold, [(false, true), (false, false), (false, true), (true, false), (false, false), (false, false)]);
    assert!(matches!(&issues[..], [one] if one.starts_with("the length of G is not known, ") && one.contains("set `platform")), "{issues:?}");
    assert_eq!(told("$SET P64"), (vec![(false, false); 6], Vec::new()));
}

/// COBOL370 gives PROCEDURE-POINTER 8 bytes (HRLHLHPDF40Q; lhclan of Server Express 4.0 SP2,
/// HRLHLHCLANU945 of Enterprise Developer 2.1).
#[test]
fn micro_focus_cobol370_procedure_pointers() {
    let data = "01 R. 05 A PROCEDURE-POINTER. 05 B PROGRAM-POINTER. 05 C POINTER.";
    assert_eq!(mf_layouts("$SET COBOL370", data), ["R 0+20", "A 0+8", "B 8+8", "C 16+4"]);
    assert_eq!(mf_layouts("$SET COBOL370\"1\"", data), ["R 0+20", "A 0+8", "B 8+8", "C 16+4"]);
}

#[test]
fn fujitsu_and_hitachi_boundaries() {
    assert_eq!(layouts_for("01 R. 05 A PIC X. 05 B BINARY-LONG SYNC.", Dialect::Fujitsu), ["R 0+8", "A 0+1", "B 4+4"]);
    let data = "01 R. 05 A PIC X. 05 B PIC S9(18) COMP SYNC. 05 C PIC X.";
    assert_eq!(layouts_for(data, Dialect::Fujitsu64), ["R 0+13", "A 0+1", "B 4+8", "C 12+1"]);
    // The boundary of binary items is not in the parts of the manual we have.
    assert_eq!(layouts_for(data, Dialect::Hitachi), ["R ?", "A 0+1", "B ?", "C ?"]);
    // SYNCHRONIZED does not apply to COMP-X.
    assert_eq!(layouts_for("01 R. 05 A PIC X. 05 B PIC 9(4) COMP-X SYNC.", Dialect::Hitachi), ["R 0+3", "A 0+1", "B 1+2"]);
}

#[test]
fn what_is_not_known_is_not_guessed() {
    let source = program("01 REC. 05 A PIC X. COPY MISSING. 05 B PIC X.", "    MOVE A TO NOWHERE.");
    assert_eq!(issues(&source), ["? NOWHERE is not defined (it may be in a copybook or other text which was not understood)"]);
    // The copybook may have added to the record.
    assert_eq!(layouts("01 REC. 05 A PIC X. COPY MISSING. 05 B PIC X."), ["REC ?", "A 0+1", "B ?"]);
}

#[test]
fn names_in_statements() {
    let source = program(
        "01 R1. 05 K PIC X. 05 T OCCURS 3 INDEXED BY IX PIC X.
         01 R2. 05 K PIC X. 88 K-ON VALUE 'Y'.
         01 I PIC 9.",
        "    MOVE K OF R1 TO T (I).
    IF K-ON OF R2 SET IX TO 1.
    MOVE 0 TO RETURN-CODE.
    MOVE K TO NOPE.
    PERFORM NO-PARA.
    PERFORM MAIN-PARA.",
    );
    let refs = references(&source);
    for want in [
        "K -> K OF R1", "R1 -> R1", "T -> T OF R1", "I -> I", "K-ON -> Condition", "R2 -> R2", "IX -> Index",
        "RETURN-CODE -> BuiltIn", "K -> Ambiguous", "NOPE -> Undefined", "NO-PARA -> Undefined", "MAIN-PARA -> MAIN-PARA",
    ] {
        assert!(refs.iter().any(|r| r.starts_with(want)), "{want} not in {refs:#?}");
    }
    assert_eq!(refs.len(), 12, "{refs:#?}");
    assert_eq!(
        issues(&source),
        ["K is ambiguous: it has 2 definitions", "NOPE is not defined", "there is no section or paragraph NO-PARA"]
    );
}

#[test]
fn paragraphs_of_the_same_section_go_first() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.
S1 SECTION.
P. GO TO P.
S2 SECTION.
P. GO TO P. PERFORM P IN S1. PERFORM S1.
";
    assert_eq!(references(source), ["P -> P IN S1", "P -> P IN S2", "S1 -> S1", "P -> P IN S1", "S1 -> S1"]);
}

#[test]
fn nested_programs_see_global_names() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.
01 G GLOBAL. 05 G1 PIC X.
01 L PIC X.
PROCEDURE DIVISION.
P. STOP RUN.
IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.
P. MOVE G1 TO L.
END PROGRAM INNER.
END PROGRAM OUTER.
";
    assert_eq!(references(source), ["G1 -> OUTER:G1 OF G", "L -> Undefined"]);
}

#[test]
fn files_and_records() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.
SELECT F ASSIGN TO DD1 ORGANIZATION INDEXED RECORD KEY K OF A FILE STATUS FS.
DATA DIVISION.\nFILE SECTION.
FD F.
01 A. 05 K PIC X(4).
01 B PIC X(10).
WORKING-STORAGE SECTION.
01 FS PIC XX.
PROCEDURE DIVISION.
P. OPEN INPUT F. READ F INTO FS. MOVE K OF F TO FS. WRITE B.
";
    let m = model(source);
    let p = &m.programs[0];
    assert_eq!(p.files.len(), 1);
    assert_eq!(p.files[0].records.len(), 2);
    assert_eq!(p.qualified_name(1), "K OF A OF F");
    assert_eq!(issues(source), Vec::<String>::new());
}

/// A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68), so A and B are the names in A-(B), in COBOL and in EXEC SQL.
#[test]
fn a_hyphen_before_a_parenthesis_is_in_no_name_8_3_1_1() {
    let data = "01 X PIC X(9).\n01 A PIC 9.\n01 B PIC 9.\n01 C PIC 9.";
    let uses = "MOVE X(A-(B + 1):1) TO X(1:A-(B)). COMPUTE C = A-(B)-B. EXEC SQL SELECT K INTO :C FROM T WHERE K = :A-(:B) END-EXEC.";
    assert_eq!(issues(&program(data, uses)), Vec::<String>::new());
    assert_eq!(issues(&program(data, "COMPUTE C = NONE-(B).")), ["NONE is not defined"]);
}

fn with_copybooks(source: &str) -> Model {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/koopa/test/cobol/koopa/cobol/grammar/test");
    let config = ParserConfig {
        format: SourceFormat::FREE,
        preprocessing: true,
        copybook_paths: vec![folder],
        ..Default::default()
    };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}", results.errors);
    analyze(&results.tree.unwrap(), Options::default())
}

/// COPY statements are in the tree, also when the text of the copybook is.
#[test]
fn only_missing_copybooks_are_gaps() {
    // Holds `77 WS-FROM-COPY PIC X.` and a directive, in fixed format.
    let source = |copy: &str| {
        program(&format!("01 A PIC X.\n>>SOURCE FORMAT IS FIXED\n       COPY {copy}.\n       01  B PIC X.\n      $SET SOURCEFORMAT\"FREE\""), "    MOVE WS-FROM-COPY TO B.\n    MOVE NOWHERE TO B.")
    };
    let texts = |m: &Model| {
        let wrong = m.programs[0].issues.iter().filter(|i| !i.certainty.is_remark());
        wrong.map(|i| (i.text.clone(), i.certainty == Certainty::Sure)).collect::<Vec<_>>()
    };
    let m = with_copybooks(&source("DIRECT"));
    assert_eq!(m.programs[0].items.len(), 3);
    assert_eq!(texts(&m), [("NOWHERE is not defined".to_string(), true)]);
    let m = with_copybooks(&source("MISSING"));
    assert_eq!(m.programs[0].items.len(), 2);
    assert!(texts(&m).len() == 2 && texts(&m).iter().all(|(_, sure)| !sure), "{:?}", texts(&m));
}

#[test]
fn symbolic_characters() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    SYMBOLIC CHARACTERS NULL-IND IS 1 BELL-1 IS 8.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(4).\nPROCEDURE DIVISION.\nP.\n    IF A = ALL NULL-IND OR A = BELL-1 MOVE ALL BELL-1 TO A END-IF.\n    STOP RUN.\n";
    assert_eq!(issues(source), Vec::<String>::new());
}

#[test]
fn usages_which_tell_their_size() {
    assert_eq!(
        layouts(
            "01 A BINARY-CHAR UNSIGNED. 01 B BINARY-SHORT. 01 C USAGE BINARY-LONG SIGNED. 01 D BINARY-DOUBLE.
             01 E USAGE NATIVE-2. 01 F USAGE NATIVE-8. 01 G FLOAT-SHORT. 01 H FLOAT-LONG. 01 I POINTER-32."
        ),
        ["A 0+1", "B 0+2", "C 0+4", "D 0+8", "E 0+2", "F 0+8", "G 0+4", "H 0+8", "I 0+4"]
    );
}

/// Names in places which have their own syntax.
#[test]
fn names_in_special_places() {
    let of = |data: &str, text: &str| {
        let m = model(&program(data, text));
        let p = &m.programs[0];
        let names = p.references.iter().filter(|r| matches!(r.outcome, Outcome::Resolved(_))).map(|r| r.name.clone());
        let problems = p.issues.iter().filter(|i| i.certainty == Certainty::Sure).map(|i| i.text.clone());
        (names.collect::<Vec<_>>().join(" "), problems.collect::<Vec<_>>())
    };
    let data = "01 G.\n  05 A PIC 9.\n  05 B PIC 9.\n  05 T PIC 9 OCCURS 3.\n01 A-1 PIC 9.\n01 P POINTER.\n01 Q POINTER.";
    let cases = [
        ("SET P TO Q.", "P Q"),
        ("EXEC SQL SELECT X INTO :G.A:A-1 FROM T END-EXEC.", "G A A-1"),
        ("EXEC CICS SEND FROM(T OF G (B + 1)) LENGTH(LENGTH OF A-1) END-EXEC.", "G T B A-1"),
        // A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68).
        ("EXEC CICS SEND FROM(T (A-(B))) LENGTH(A-(B)-A-1) END-EXEC.", "T A B A B A-1"),
        ("EXEC CICS SEND FROM(G) LENGTH(A- (B)) END-EXEC.", "G A B"),
        ("EXEC CICS HANDLE CONDITION ERROR(MAIN-PARA) END-EXEC.", "MAIN-PARA"),
        ("EXEC SQL WHENEVER SQLERROR GO TO MAIN-PARA END-EXEC.", "MAIN-PARA"),
        ("EXEC CICS RETURN RESP(A) RESP2(DFHRESP(NORMAL)) END-EXEC.", "A"),
        ("EXEC DLI GU SEGMENT(A) INTO(G) SEGLENGTH(A-1) WHERE(A = B) END-EXEC.", "G A-1 B"),
        ("EXEC DLI SCHD PSB((A)) END-EXEC.", "A"),
    ];
    for (text, names) in cases {
        assert_eq!(of(data, text), (names.to_string(), Vec::new()), "{text}");
    }
    let wrong = [
        ("SET P TO X.", "X is not defined"),
        ("MOVE ALL X TO A.", "X is not defined"),
        ("MOVE ALL B TO A.", "B is a data item, not a symbolic character, so ALL cannot repeat it"),
        ("EXEC SQL SELECT X INTO :X FROM T END-EXEC.", "X is not defined"),
        ("EXEC CICS SEND FROM(X) END-EXEC.", "X is not defined"),
        ("EXEC CICS HANDLE CONDITION ERROR(X) END-EXEC.", "there is no section or paragraph X"),
    ];
    for (text, problem) in wrong {
        assert_eq!(of(data, text).1, [problem], "{text}");
    }
}

/// A class in the repository can be used like data, and an object has properties.
#[test]
fn classes_and_properties() {
    let found = issues(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n  CLASS C AS 'C'.\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 O USAGE OBJECT REFERENCE C.\n01 A PIC 9.\n\
         PROCEDURE DIVISION.\n    SET O TO C. MOVE 1 TO A. SET P OF O TO A.\n",
    );
    assert_eq!(found, Vec::<String>::new());
}

/// Methods have their own data, and see that of the object.
#[test]
fn methods() {
    let source = "IDENTIFICATION DIVISION.\nCLASS-ID. C.\nENVIRONMENT DIVISION.\nDATA DIVISION.\n\
                  IDENTIFICATION DIVISION.\nOBJECT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\n\
                  IDENTIFICATION DIVISION.\nMETHOD-ID. M1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 B PIC 9.\nPROCEDURE DIVISION.\nP. MOVE A TO B. DISPLAY B.\nEND METHOD M1.\n\
                  IDENTIFICATION DIVISION.\nMETHOD-ID. M2.\nPROCEDURE DIVISION.\nP. MOVE 1 TO A. DISPLAY B.\nEND METHOD M2.\n\
                  END OBJECT.\nEND CLASS C.\n";
    assert_eq!(issues(source), ["B is not defined"]);
}

/// Pro*COBOL puts the action of a WHENEVER at each SQL statement in its scope, also in the program
/// units after it, so its paragraph is one of the program of that statement (Programmer's Guide,
/// G 8-15, 8-17): a name in SQL which is no paragraph of this program is not looked up here, one
/// which is, is. Without Pro*COBOL both are. The paragraphs are known by name once for each program,
/// not searched for each name in SQL (T0159, docs/execution/performance.md "Language server: latency per edit").
#[test]
fn whenever_labels_of_pro_cobol() {
    let source = program(
        "01 A PIC 9.",
        "EXEC SQL WHENEVER SQLERROR GO TO MAIN-PARA END-EXEC.\nEXEC SQL WHENEVER NOT FOUND GO TO ELSEWHERE END-EXEC.",
    );
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}", results.errors);
    let tree = results.tree.unwrap();
    let of = |pro_cobol: bool| {
        let m = analyze(&tree, Options { pro_cobol, ..Options::of(Dialect::Ibm) });
        let p = &m.programs[0];
        let names: Vec<String> = p.references.iter().filter(|r| matches!(r.outcome, Outcome::Resolved(_))).map(|r| r.name.clone()).collect();
        let elsewhere = p.issues.iter().any(|i| i.text.contains("ELSEWHERE") && i.text.contains("no section or paragraph"));
        (names, elsewhere)
    };
    assert_eq!(of(true), (vec!["MAIN-PARA".to_string()], false));
    assert_eq!(of(false), (vec!["MAIN-PARA".to_string()], true));
}

/// An item with DYNAMIC LENGTH has a length which varies at run time (Enterprise COBOL 6.4 Language Reference,
/// pp. 195-196), and the group which holds it is a dynamic-length group (p. 177). Which offsets stay: the items
/// before it keep theirs; it, what redefines it, the items after it and the group have none, as where they are
/// depends on its current length. Other records are not touched.
#[test]
fn dynamic_length_items_leave_only_the_offsets_before_them() {
    let data = "01 G.
                  05 A PIC X(2).
                  05 D PIC X DYNAMIC LENGTH LIMIT 10.
                  05 R REDEFINES D PIC X(3).
                  05 B PIC X(2).
                01 K PIC X(3).";
    assert_eq!(layouts(data), ["G ?", "A 0+2", "D ?", "R ?", "B ?", "K 0+3"]);
    assert!(issues(&program(data, "")).contains(&"? the length of D is not known: it has DYNAMIC LENGTH, so its length varies at run time".to_string()));
}
