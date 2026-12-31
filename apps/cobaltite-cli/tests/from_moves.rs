//! `WRITE R FROM S`, `REWRITE` and `RELEASE` give what `MOVE S TO R` and the statement without FROM give (Enterprise COBOL 6.5 Language Reference, pp. 313,
//! 443, 445 and 487; HRLHLHPDFC0E, HRLHLHPDFB05 and HRLHLHPDFB03 of Enterprise Developer 2.1; X3.23-1985 VII-48, VII-53 and XI-13; cobc 3.2): for each kind of
//! sender and of record, with the directives by which MOVE does something else. Each pair is a program with FROM and one with the MOVE. Both are refused
//! with the same words, or stop with the same words, or write the same bytes, with `run`, compiled and in Java.
//!
//! What has a value of its own is in the rows of `design/cases/files.tsv`: the number of a function, which only FROM refuses, and NOIOCONV.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

mod implicit_moves;
mod native;
mod parallel;

use implicit_moves::{shown, Crossing, Runtime, Way};

/// What is sent: the description of the item (`@` is its name) and the statements which fill it, or an operand which is none.
#[derive(Clone, Copy, Debug)]
enum Sender {
    Item(&'static str, &'static str),
    Written(&'static str),
}
use Sender::{Item, Written};

/// The description of a record, and its bytes.
type Record = (&'static str, usize);

const TEXTS: [Sender; 7] = [
    Item("PIC X(4)", "MOVE '0123' TO @"),
    Item("PIC X(3) JUSTIFIED RIGHT", "MOVE '12' TO @"),
    Item("PIC A(4)", "MOVE 'abcd' TO @"),
    Item("PIC XBXX", "MOVE '123' TO @"),
    Item(".\n03 @A PIC 9(3)V9", "MOVE '0123' TO @"),
    Item(".\n03 @A PIC S9(3) COMP-3.\n03 @B PIC X", "MOVE 12 TO @A MOVE 'x' TO @B"),
    Item(".\n03 @A PIC 9.\n03 @B PIC X OCCURS 1 TO 5 DEPENDING ON THREE", "MOVE '1abcde' TO @"),
];
const NUMBERS: [Sender; 14] = [
    Item("PIC 9(4)", "MOVE 123 TO @"),
    Item("PIC S9(4)", "MOVE -12 TO @"),
    Item("PIC 9(3)V9", "MOVE 12.3 TO @"),
    Item("PIC S9(3)V9 SIGN LEADING SEPARATE", "MOVE -12.3 TO @"),
    Item("PIC 99PP", "MOVE 1200 TO @"),
    Item("PIC S9(4) COMP-3", "MOVE -12 TO @"),
    Item("PIC S9(4) COMP", "MOVE -12 TO @"),
    Item("PIC S9(3)V9 COMP", "MOVE -12.3 TO @"),
    Item("PIC S9(5) COMP-5", "MOVE -12 TO @"),
    Item("PIC S9(9) COMP-5", "MOVE 1234567 TO @"),
    Item("PIC 9(7)", "MOVE 1234567 TO @"),
    Item("COMP-1", "MOVE 12.5 TO @"),
    Item("PIC ZZ9.99", "MOVE 12.3 TO @"),
    Item("PIC -(5)9", "MOVE -12 TO @"),
];
const OF_IBM: [Sender; 4] = [
    Item("PIC N(3) NATIONAL", "MOVE N'123' TO @"),
    Item("PIC NBNN NATIONAL", "MOVE N'123' TO @"),
    Item("GROUP-USAGE NATIONAL.\n03 @A PIC N(3)", "MOVE N'123' TO @A"),
    Item("USAGE INDEX", "SET @ TO IX"),
];
const OF_MICRO_FOCUS: [Sender; 5] = [
    Item("BINARY-LONG", "MOVE -12 TO @"),
    Item("PIC X(4) COMP-X", "MOVE 12 TO @"),
    Item("PIC 1(8) BIT", "MOVE B'10100101' TO @"),
    Item("USAGE POINTER", "SET @ TO NULL"),
    Item("USAGE INDEX", "SET @ TO IX"),
];
const OF_DBCS: [Sender; 5] = [
    Item("PIC G(2) DISPLAY-1", "MOVE SPACE TO @"),
    Item("PIC G(3) DISPLAY-1", "MOVE SPACE TO @"),
    Item("PIC X(4)", "MOVE 'abcd' TO @"),
    Item("PIC X(3)", "MOVE 'abc' TO @"),
    Written("SPACES"),
];
/// A literal, a figurative constant, a part, an occurrence, a register, the characters of a function, an index-name.
const WRITTEN: [Sender; 17] = [
    Written("'ab'"),
    Written("'12.3'"),
    Written("'12'"),
    Written("12"),
    Written("12.3"),
    Written("-5"),
    Written("ZERO"),
    Written("SPACES"),
    Written("HIGH-VALUES"),
    Written("ALL 'xy'"),
    Written("TEN(2:3)"),
    Written("TBL(TWO)"),
    Written("LENGTH OF TEN"),
    Written("ADDRESS OF TEN"),
    Written("RETURN-CODE"),
    Written("FUNCTION UPPER-CASE(TEN(1:4))"),
    Written("IX"),
];
const ONLY_MICRO_FOCUS: [Sender; 4] = [Written("C78"), Written("'1' & '2'"), Written("B'101'"), Written("H'31'")];
/// The number of a function, which the others refuse after FROM alone.
const OF_GNUCOBOL: [Sender; 2] = [Written("FUNCTION LENGTH(TEN)"), Written("FUNCTION MAX(3 2.5)")];

const RECORDS: [Record; 16] = [
    ("PIC X(6)", 6),
    ("PIC X(2)", 2),
    ("PIC X(6) JUSTIFIED RIGHT", 6),
    ("PIC A(6)", 6),
    ("PIC XBXBXX", 6),
    (".\n05 @A PIC 9(2).\n05 @B PIC X(4)", 6),
    ("PIC S9(6)V99", 8),
    ("PIC S9(3) SIGN TRAILING SEPARATE", 4),
    ("PIC 9(3)", 3),
    ("PIC S9(6)V99 COMP-3", 5),
    ("PIC S9(4) COMP", 2),
    ("PIC S9(9) COMP-5", 4),
    ("COMP-2", 8),
    ("PIC -(5)9.99", 9),
    ("PIC ZZ9 BLANK WHEN ZERO", 3),
    ("PIC S9(5) COMP-3", 3),
];
const TO_NATIONAL: [Record; 3] = [("PIC N(4) NATIONAL", 8), ("PIC N(4) NATIONAL JUSTIFIED RIGHT", 8), ("PIC NBNN NATIONAL", 8)];
// USAGE POINTER cannot be the record of a WRITE (`R is a pointer, and cannot be used here`), so it is no pair for FROM.
const TO_MICRO_FOCUS: [Record; 2] = [("BINARY-LONG", 4), ("PIC X(4) COMP-X", 4)];
const TO_DBCS: [Record; 5] = [("PIC G(2) DISPLAY-1", 4), ("PIC G(4) DISPLAY-1", 8), ("PIC X(4)", 4), ("PIC X(8)", 8), (".\n05 @A PIC X(6)", 6)];

/// The statement, what is sent, and the record.
type Pair = (&'static str, Sender, Record);

/// For each setting the senders with the records, by WRITE; `has_all`: REWRITE and RELEASE for the diagonal too.
fn settings() -> Vec<(Way, Vec<Sender>, Vec<Record>)> {
    let all = |lists: &[&[Sender]]| lists.concat();
    let to = |lists: &[&[Record]]| lists.concat();
    let set = |name, dialect, directives, senders: Vec<Sender>, records: Vec<Record>| (Way { name, dialect, directives }, senders, records);
    let zoned = || {
        let bad = Item("PIC 9(4)", "MOVE '1a2b' TO @(1:4)");
        vec![NUMBERS[0], NUMBERS[1], NUMBERS[2], NUMBERS[3], NUMBERS[12], NUMBERS[13], TEXTS[0], bad, Item(".\n03 @A PIC S9(4)", "MOVE -12 TO @A"), WRITTEN[10], WRITTEN[11]]
    };
    let of_mf = || all(&[&TEXTS, &NUMBERS, &OF_MICRO_FOCUS, &WRITTEN, &ONLY_MICRO_FOCUS]);
    vec![
        set("ibm", "IBM", "", all(&[&TEXTS, &NUMBERS, &OF_IBM, &WRITTEN]), to(&[&RECORDS, &TO_NATIONAL])),
        set("ibm-dbcs", "IBM", "", OF_DBCS.to_vec(), TO_DBCS.to_vec()),
        set("iso", "ISO:1985", "", all(&[&TEXTS, &NUMBERS, &WRITTEN]), RECORDS.to_vec()),
        set("gc", "GC", "", all(&[&TEXTS, &NUMBERS, &WRITTEN, &OF_GNUCOBOL]), RECORDS.to_vec()),
        set("mf", "MF", "", of_mf(), to(&[&RECORDS, &TO_MICRO_FOCUS])),
        set("hostfd", "MF", "HOSTFD", all(&[&TEXTS, &NUMBERS]), RECORDS.to_vec()),
        set("signdiscard", "MF", "SIGNDISCARD", zoned(), RECORDS.to_vec()),
        set("host-nummove", "MF", "HOST-NUMMOVE", zoned(), RECORDS.to_vec()),
        set("de-edit", "MF", "DE-EDIT\"1\"", zoned(), RECORDS.to_vec()),
        set("trunc-acu", "MF", "TRUNC\"ACU\"", all(&[&NUMBERS, &WRITTEN]), RECORDS.to_vec()),
        set("rm", "MF", "RM", zoned(), RECORDS.to_vec()),
        set("odoslide", "MF", "ODOSLIDE", vec![TEXTS[6]], RECORDS.to_vec()),
        set("dbcs", "MF", "DBCS(3)", OF_DBCS.to_vec(), TO_DBCS.to_vec()),
        set("nodbspace", "MF", "NODBSPACE DBCS(3)", OF_DBCS.to_vec(), TO_DBCS.to_vec()),
    ]
}

/// The program with these pairs. What each wrote is read again from its file, and goes to `out`.
fn program(pairs: &[Pair], is_from: bool) -> String {
    let (mut select, mut files, mut items, mut body, mut procedures) = (String::new(), String::new(), String::new(), String::new(), String::new());
    for (i, (verb, sender, (record, size))) in pairs.iter().enumerate() {
        let of = |text: &str| if text.starts_with('.') { text.to_string() } else { format!(" {text}") };
        let (r, s) = (format!("R{i}"), format!("S{i}"));
        let (sent, fill) = match sender {
            Item(description, fill) => {
                items += &format!("01 {s}{}.\n", of(description).replace('@', &s));
                (s.clone(), fill.replace('@', &s))
            }
            Written(operand) => (operand.to_string(), String::new()),
        };
        let statement = if is_from { format!("{verb} {r} FROM {sent}") } else { format!("MOVE {sent} TO {r}\n{verb} {r}") };
        let description = format!("01 {r}{}.\n", of(record).replace('@', &r));
        select += &format!("SELECT F{i} ASSIGN TO 'f{i}.dat'.\nSELECT G{i} ASSIGN TO 'f{i}.dat'.\n");
        files += &format!("FD G{i}.\n01 Q{i} PIC X({size}).\n");
        body += &match *verb {
            "WRITE" => {
                files += &format!("FD F{i}.\n{description}");
                format!("OPEN OUTPUT F{i}\n{fill}\n{statement}\nCLOSE F{i}\n")
            }
            "REWRITE" => {
                files += &format!("FD F{i}.\n{description}");
                format!("OPEN OUTPUT G{i}\nMOVE ALL '0' TO Q{i}\nWRITE Q{i}\nCLOSE G{i}\nOPEN I-O F{i}\nREAD F{i}\n{fill}\n{statement}\nCLOSE F{i}\n")
            }
            // One record, whose first byte is the key.
            _ => {
                select += &format!("SELECT W{i} ASSIGN TO 'w{i}.wrk'.\n");
                files += &format!("FD F{i}.\n01 P{i} PIC X({size}).\nSD W{i}.\n{description}01 K{i}.\n03 KK{i} PIC X.\n03 FILLER PIC X({}).\n", size - 1);
                procedures += &format!("IN{i}.\n{statement}.\n");
                format!("{fill}\nSORT W{i} ON ASCENDING KEY KK{i} INPUT PROCEDURE IN{i} GIVING F{i}\n")
            }
        };
        body += &format!("OPEN INPUT G{i}\nREAD G{i}\nMOVE Q{i} TO O\nWRITE O\nCLOSE G{i}\n");
    }
    let constant = if pairs.iter().any(|p| matches!(p.1, Written("C78"))) { "78 C78 VALUE '12'.\n" } else { "" };
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}SELECT OUT-FILE ASSIGN TO 'out'.\n\
         DATA DIVISION.\nFILE SECTION.\n{files}FD OUT-FILE.\n01 O PIC X(20).\nWORKING-STORAGE SECTION.\n{constant}01 TWO PIC 9 VALUE 2.\n01 THREE PIC 9 VALUE 3.\n\
         01 TEN PIC X(10) VALUE '01234abcde'.\n01 TBLS.\n03 TBL PIC 9(3)V9 OCCURS 3 INDEXED BY IX.\n{items}PROCEDURE DIVISION.\nP1.\nMOVE 4.5 TO TBL(2)\nSET IX TO 2\n\
         OPEN OUTPUT OUT-FILE\n{body}CLOSE OUT-FILE\nDISPLAY 'done' UPON CONSOLE\nSTOP RUN.\n{procedures}"
    )
}

/// One which has files, numbers of each kind and edited items.
fn program_with_numbers() -> String {
    program(&[NUMBERS[5], NUMBERS[7], NUMBERS[9], NUMBERS[12]].map(|s| ("WRITE", s, RECORDS[6])), true)
}

#[test]
fn from_is_the_written_move() {
    let crossing = Crossing::new("from-moves", &program_with_numbers());
    let mut wrong: Vec<String> = Vec::new();
    for (way, senders, records) in settings() {
        let mut pairs: Vec<Pair> = senders.iter().flat_map(|s| records.iter().map(move |r| ("WRITE", *s, *r))).collect();
        // REWRITE and RELEASE take the diagonal: each sender and each record once at least.
        let of = |verb| {
            let (senders, records) = (&senders, &records);
            (0..senders.len().max(records.len())).map(move |i| (verb, senders[i % senders.len()], records[i % records.len()]))
        };
        pairs.extend(of("REWRITE").chain(of("RELEASE")));
        // A BIT item cannot be compiled (FILES-1258), so those pairs are only compared where the run is.
        wrong.extend(crossing.wrong(&way, "FROM", &pairs, program, |p| !matches!(p.1, Item("PIC 1(8) BIT", _))));
    }
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n\n"));
    crossing.end();
}

/// A picture of COMP-5: its digits, its decimals, whether it has a sign, and the bytes of the item (HRLHLHPDF40Q).
type Picture = (&'static str, u32, i32, bool, usize);
/// The description of a sender with what fills it, or a literal, and its value as an integer with decimals.
type Number = (&'static str, &'static str, i128, i32);

/// TRUNC"ACU" (GUID-04C1CFF2): MOVE and WRITE FROM cut the number to the digits of the picture of a COMP-5 item, with its decimals. The expected bytes are worked
/// out here from the picture: the digits which it has, and of a negative number in an item without a sign the last bytes.
#[test]
fn trunc_acu_cuts_each_number_guid_04c1cff2() {
    const PICTURES: [Picture; 14] = [
        ("S9(5)", 5, 0, true, 3),
        ("9(5)", 5, 0, false, 3),
        ("9(4)", 4, 0, false, 2),
        ("S9(2)", 2, 0, true, 1),
        ("S9(3)V9", 4, 1, true, 2),
        ("9(3)V99", 5, 2, false, 3),
        ("SV9(4)", 4, 4, true, 2),
        ("S9(9)", 9, 0, true, 4),
        ("9(9)", 9, 0, false, 4),
        ("S9(18)", 18, 0, true, 8),
        ("9(18)", 18, 0, false, 8),
        ("S9(20)", 20, 0, true, 9),
        ("9(3)PP", 3, -2, false, 2),
        ("SVPP99", 2, 4, true, 1),
    ];
    const SENDERS: [Number; 17] = [
        ("", "12", 12, 0),
        ("", "-5", -5, 0),
        ("", "ZERO", 0, 0),
        ("", "'12'", 12, 0),
        ("PIC 9(4)", "1234", 1234, 0),
        ("PIC S9(9)", "-1234567", -1_234_567, 0),
        ("PIC S9(9) COMP-5", "-1234567", -1_234_567, 0),
        ("PIC S9(18) COMP-5", "123456789012345678", 123_456_789_012_345_678, 0),
        ("PIC S9(9)V99", "-1234567.89", -123_456_789, 2),
        ("PIC S9(5)V9(3) COMP-3", "12.345", 12_345, 3),
        ("PIC X(7)", "'1234567'", 1_234_567, 0),
        ("PIC X(3)", "'012'", 12, 0),
        ("PIC -(7)9.99", "-12.5", -1250, 2),
        ("COMP-1", "12.5", 125, 1),
        ("COMP-2", "-1234567.25", -123_456_725, 2),
        ("PIC 99PP", "1200", 1200, 0),
        ("PIC 9(38)", "12345678901234567890123", 12_345_678_901_234_567_890_123, 0),
    ];
    let pairs: Vec<(Picture, Number)> = PICTURES.iter().flat_map(|p| SENDERS.iter().map(move |s| (*p, *s))).collect();
    let expected = |((_, digits, decimals, _, size), (_, _, value, scale)): &(Picture, Number)| -> Vec<u8> {
        let by = decimals - scale;
        let moved = if by < 0 { value / 10i128.pow(by.unsigned_abs()) } else { value * 10i128.pow(by.unsigned_abs()) };
        (moved % 10i128.pow(*digits)).to_le_bytes()[..*size].to_vec()
    };
    // Twenty bytes for each: those of the item, then spaces.
    let program = |pairs: &[(Picture, Number)], is_from: bool| {
        let (mut select, mut files, mut items, mut body) = (String::new(), String::new(), String::new(), String::new());
        for (i, ((picture, _, _, _, size), (sender, put, ..))) in pairs.iter().enumerate() {
            let sent = if sender.is_empty() { put.to_string() } else { format!("S{i}") };
            if !sender.is_empty() {
                items += &format!("01 S{i} {sender}.\n");
                body += &format!("MOVE {put} TO S{i}\n");
            }
            if is_from {
                select += &format!("SELECT F{i} ASSIGN TO 'f{i}.dat'.\nSELECT G{i} ASSIGN TO 'f{i}.dat'.\n");
                files += &format!("FD F{i}.\n01 R{i} PIC {picture} COMP-5.\nFD G{i}.\n01 Q{i} PIC X({size}).\n");
                body += &format!("OPEN OUTPUT F{i}\nWRITE R{i} FROM {sent}\nCLOSE F{i}\nOPEN INPUT G{i}\nREAD G{i}\nMOVE Q{i} TO O\nCLOSE G{i}\nWRITE O\n");
            } else {
                items += &format!("01 G{i}.\n03 R{i} PIC {picture} COMP-5.\n01 Q{i} REDEFINES G{i} PIC X({size}).\n");
                body += &format!("MOVE {sent} TO R{i}\nMOVE Q{i} TO O\nWRITE O\n");
            }
        }
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}SELECT OUT-FILE ASSIGN TO 'out'.\n\
             DATA DIVISION.\nFILE SECTION.\n{files}FD OUT-FILE.\n01 O PIC X(20).\nWORKING-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\nP1.\nOPEN OUTPUT OUT-FILE\n{body}\
             CLOSE OUT-FILE\nDISPLAY 'done' UPON CONSOLE\nSTOP RUN.\n"
        )
    };
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("trunc-acu-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let runtime = Runtime::made(work.join("runtime"), &program_with_numbers());
    let way = Way { name: "trunc-acu", dialect: "MF", directives: "TRUNC\"ACU\"" };
    let ways: Vec<&str> = ["run", "compiled", "java"].into_iter().filter(|w| *w != "compiled" || native::options().is_ok()).collect();
    let parts: Vec<(&str, bool, usize)> = ways.iter().flat_map(|w| [true, false].into_iter().flat_map(move |f| (0..PICTURES.len()).map(move |n| (*w, f, n)))).collect();
    let wrong: Vec<String> = parallel::each(&parts, || (), |_, (w, is_from, n)| {
        let some = &pairs[n * SENDERS.len()..(n + 1) * SENDERS.len()];
        let folder = work.join(format!("{w}-{is_from}-{n}"));
        let implicit_moves::Result::Bytes(all) = implicit_moves::result(w, &way, &program(some, *is_from), &folder, None, &runtime) else {
            return vec![format!("{w} FROM {is_from} {}: does not run", some[0].0 .0)];
        };
        assert_eq!(all.len(), 20 * some.len());
        some.iter().zip(all.chunks(20)).filter(|(p, is)| { let mut e = expected(p); e.resize(20, b' '); e != **is }).map(|(p, is)| format!("{w} FROM {is_from} {p:?}: {:02X?}, not {:02X?}", &is[..p.0 .4], expected(p))).collect()
    }).into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} of {} differ:\n{}", wrong.len(), pairs.len() * parts.len() / PICTURES.len(), wrong.join("\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// What `check` tells of FROM is what it tells of the MOVE, with what FROM is behind an error (HRLHLHPDFC0E, HRLHLHPDFA02; Enterprise COBOL 6.5 Language Reference, pp. 417, 418
/// and 487; X3.23-1985 VI-104). Of RM/COBOL, Fujitsu and Hitachi, which have no rule for INTO, it tells nothing of FROM.
#[test]
fn check_tells_from_as_move_hrlhlhpdfc0e() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("check-from-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let source = |record: &str, item: &str, statement: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'f.dat'.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R {record}.\nWORKING-STORAGE SECTION.\n01 S {item}.\nPROCEDURE DIVISION.\nP1.\nOPEN OUTPUT F\n{statement}\nCLOSE F\nSTOP RUN.\n"
        )
    };
    let rules = work.join("unix.toml");
    fs::write(&rules, "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    let run_with = |command: &str, dialect: &str, options: &[&str], source: &str| {
        fs::write(work.join("m.cbl"), source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .args([command, "--format", "FREE", "--dialect", dialect])
            .args(options)
            .arg("m.cbl")
            .current_dir(&work)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        (o.status.success(), shown(&o))
    };
    let run = |command: &str, dialect: &str, source: &str| run_with(command, dialect, &[], source);
    let integer = "S is alphabetic, so it cannot be moved to R, which is numeric: WRITE FROM moves it as MOVE does; an item with PICTURE X is moved as an integer";
    let letters = "S is numeric, so it cannot be moved to R, which is alphabetic: WRITE FROM moves it as MOVE does; a record with PICTURE X takes it";
    for dialect in ["IBM", "MF", "GC"] {
        for (record, item, words) in [("PIC 9(4)", "PIC A(4)", integer), ("PIC A(6)", "PIC 9(4)", letters)] {
            let (is_good, told) = run("check", dialect, &source(record, item, "WRITE R FROM S"));
            assert!(!is_good && told.contains(words), "{dialect} {record}: {told}");
        }
    }
    // Uncertain by the standard, for the MOVE and for FROM.
    for statement in ["WRITE R FROM S", "MOVE S TO R WRITE R"] {
        for (record, item, words) in [
            ("PIC 9(4)", "PIC A(4)", "S is alphabetic, so it cannot be moved to R, which is numeric"),
            ("PIC A(6)", "PIC 9(4)", "S is numeric, so it cannot be moved to R, which is alphabetic"),
        ] {
            let (is_good, told) = run("check", "ISO:1985", &source(record, item, statement));
            assert!(is_good && told.contains(words) && told.contains("uncertain:"), "{statement} {record}: {told}");
        }
    }
    for command in ["check", "lint"] {
        for statement in ["WRITE R FROM \"abcdefgh\"", "MOVE \"abcdefgh\" TO R WRITE R"] {
            let (_, told) = run(command, "IBM", &source("PIC X(4)", "PIC X", statement));
            assert!(told.contains("\"abcdefgh\" does not fit in R, which has 4 characters") && told.contains("DAT006"), "{command} {statement}: {told}");
        }
    }
    for dialect in ["RM", "FUJITSU", "HITACHI"] {
        let words = "S is alphabetic";
        let (_, told) = run("check", dialect, &source("PIC 9(4)", "PIC A(4)", "WRITE R FROM S"));
        assert!(!told.contains(words), "{dialect}: {told}");
        let (_, told) = run("check", dialect, &source("PIC 9(4)", "PIC A(4)", "MOVE S TO R WRITE R"));
        assert!(told.contains(words), "{dialect}: {told}");
    }
    // A literal with decimals has no remedy: MOVE 12.3 to PIC X is refused too.
    let decimal = "12.3 is numeric, so it cannot be moved to R, which is alphabetic: WRITE FROM moves it as MOVE does";
    let (is_good, told) = run("check", "IBM", &source("PIC A(6)", "PIC X(1)", "WRITE R FROM 12.3"));
    assert!(!is_good && told.contains(decimal) && !told.contains("PICTURE X"), "decimal: {told}");
    // Each sender of rows 1252 and 1265: an edited item and literals to a record of letters.
    for (sent, words) in [("S", "S is numeric-edited"), ("12", "12 is numeric"), ("-5", "-5 is numeric"), ("ZERO", "ZERO is numeric")] {
        let item = if sent == "S" { "PIC ZZ9.99" } else { "PIC X" };
        let words = format!("{words}, so it cannot be moved to R, which is alphabetic: WRITE FROM moves it as MOVE does; a record with PICTURE X takes it");
        let (is_good, told) = run("check", "IBM", &source("PIC A(6)", item, &format!("WRITE R FROM {sent}")));
        assert!(!is_good && told.contains(&words), "{sent}: {told}");
    }
    let (is_good, told) = run("check", "ISO:1985", &source("PIC A(6)", "PIC ZZ9.99", "WRITE R FROM S"));
    assert!(is_good && told.contains("S is numeric-edited, so it cannot be moved to R, which is alphabetic") && told.contains("uncertain:"), "ISO edited: {told}");
    // NOIOCONV: an item is a group move, which the table is not asked of; a literal is not, and is refused as MOVE.
    let (is_good, told) = run_with("check", "MF", &["--directives", "NOIOCONV"], &source("PIC 9(4)", "PIC A(4)", "WRITE R FROM S"));
    assert!(is_good && !told.contains("S is alphabetic"), "NOIOCONV item: {told}");
    let literal = "12 is numeric, so it cannot be moved to R, which is alphabetic: WRITE FROM moves it as MOVE does; a record with PICTURE X takes it";
    let (is_good, told) = run_with("check", "MF", &["--directives", "NOIOCONV"], &source("PIC A(6)", "PIC X(1)", "WRITE R FROM 12"));
    assert!(!is_good && told.contains(literal), "NOIOCONV literal check: {told}");
    // A constant of level 78 is no item: with NOIOCONV too it is moved as MOVE moves it, and what that tells is told.
    let words = "'AB' does not represent an integer";
    for statement in ["WRITE R FROM C78", "MOVE C78 TO R WRITE R"] {
        for options in [&["--directives", "NOIOCONV"][..], &[]] {
            let (is_good, told) = run_with("check", "MF", options, &source("PIC 9(4)", "PIC X.\n78 C78 VALUE 'AB'", statement));
            assert!(!is_good && told.contains(words), "{statement} {options:?}: {told}");
        }
    }
    let rule = rules.to_str().unwrap();
    let (is_good, told) = run_with("run", "MF", &["--directives", "NOIOCONV", "--rules", rule], &source("PIC A(6)", "PIC X(1)", "WRITE R FROM 12"));
    assert!(!is_good && told.contains(literal), "NOIOCONV literal run: {told}");
    fs::remove_dir_all(&work).unwrap();
}

/// The warning of MOVE for a constant of level 78 which is no integer (HRLHLHPDFC0E, HRLHLHPDFA02) is told where each way translates the program: by
/// `run`, `compile` and `java`, also with NOIOCONV. The bytes which are written are FILES-1251d and FILES-1282.
#[test]
fn from_a_constant_is_warned_of_in_each_way_hrlhlhpdfa02() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("from-constant-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'f.dat'.\nDATA DIVISION.\nFILE SECTION.\n\
                  FD F.\n01 R PIC 9(4).\nWORKING-STORAGE SECTION.\n78 C78 VALUE 'AB'.\nPROCEDURE DIVISION.\nP1.\nOPEN OUTPUT F\nWRITE R FROM C78\nCLOSE F\nSTOP RUN.\n";
    fs::write(work.join("m.cbl"), source).unwrap();
    let mut ways: Vec<(&str, Vec<String>)> = vec![("run", Vec::new()), ("java", vec!["-o".into(), ".".into()])];
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => ways.push(("compile", options.iter().cloned().chain(["-o".into(), "program".into()]).collect())),
    }
    for (command, more) in &ways {
        for directives in [&["--directives", "NOIOCONV"][..], &[]] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
                .args([command, "--format", "FREE", "--dialect", "MF"])
                .args(directives)
                .args(more)
                .arg("m.cbl")
                .current_dir(&work)
                .stdin(Stdio::null())
                .output()
                .unwrap();
            assert!(o.status.success() && shown(&o).contains("'AB' does not represent an integer"), "{command} {directives:?}: {}", shown(&o));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// DBCS literals after FROM, as after MOVE (HRLHLHPDFC0E, HRLHLHPDFA02): two characters of two bytes, and two DBCS spaces, in Shift_JIS.
#[test]
fn dbcs_literals_after_from_hrlhlhpdfc0e() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dbcs-from-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let source = [
        b"IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'f.dat'.\nDATA DIVISION.\nFILE SECTION.\n\
          FD F.\n01 R PIC G(4) DISPLAY-1.\nPROCEDURE DIVISION.\nP1.\nOPEN OUTPUT F\nWRITE R FROM G'"
            .as_slice(),
        b"\x82\x60\x82\x61'\nWRITE R FROM N'\x82\x60\x82\x61'\nCLOSE F\nSTOP RUN.\n",
    ]
    .concat();
    let args = ["--format", "FREE", "--dialect", "MF", "--directives", "DBCS(3)", "--encoding", "Shift_JIS"];
    let cobaltite = |command: &str, folder: &str| {
        let folder = work.join(folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("m.cbl"), &source).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(args).current_dir(folder).stdin(Stdio::null());
        c
    };
    let written = b"\x82\x60\x82\x61\x81\x40\x81\x40".repeat(2);
    let o = cobaltite("run", "r").arg("m.cbl").output().unwrap();
    assert!(o.status.success() && fs::read(work.join("r/f.dat")).unwrap() == written, "{}", shown(&o));
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let o = cobaltite("compile", "c").args(options).args(["-o", "program", "m.cbl"]).output().unwrap();
            assert!(o.status.success(), "{}", shown(&o));
            let o = Command::new(work.join("c/program")).current_dir(work.join("c")).stdin(Stdio::null()).output().unwrap();
            assert!(o.status.success() && fs::read(work.join("c/f.dat")).unwrap() == written, "{}", shown(&o));
        }
    }
    let o = cobaltite("java", "j").args(["-o", ".", "m.cbl"]).output().unwrap();
    assert!(o.status.code() == Some(1) && shown(&o).contains("not supported in Java: R, which has DBCS characters"), "{}", shown(&o));
    fs::remove_dir_all(&work).unwrap();
}
