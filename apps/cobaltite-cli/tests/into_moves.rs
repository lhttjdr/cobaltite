//! `READ F INTO T` gives what `READ F` and `MOVE R TO T` give, where the file has one record description (Enterprise COBOL 6.5 Language Reference,
//! pp. 313 and 438; HRLHLHPDFB02 of Enterprise Developer 2.1; X3.23-1985 VII-45, general rules 7a and 8b): for each kind of record and of
//! receiver, with the directives by which MOVE does something else. Each pair is a program with INTO and one with the MOVE. Both are refused with the
//! same words, or stop with the same words, or put the same bytes into the item, with `run`, compiled and in Java.
//!
//! Of a shorter record characters and a group send what was read: as a MOVE of an item which is so long (`SHORT`). What a value gives then, and what a
//! longer record gives, is in the rows of `design/cases/files.tsv`.

use std::fs;
use std::path::PathBuf;

mod implicit_moves;
mod native;
mod parallel;

use implicit_moves::{result, Crossing, Result, Runtime, Way};

/// The description of a record, and the statements which fill it.
type Record = (&'static str, &'static str);
/// The description of the record in the file which is read, that of what was written there, and the statements which fill it.
type Short = (&'static str, &'static str, &'static str);
/// The description of a receiver, how INTO names it (`@` is its name), and its bytes.
type Receiver = (&'static str, &'static str, usize);

const TEXTS: [Record; 7] = [
    ("PIC X(4)", "MOVE '0123' TO @"),
    ("PIC X(3) JUSTIFIED RIGHT", "MOVE '12' TO @"),
    ("PIC A(4)", "MOVE 'abcd' TO @"),
    ("PIC XBXX", "MOVE '123' TO @"),
    (".\n03 @A PIC 9(3)V9", "MOVE '0123' TO @"),
    (".\n03 @A PIC S9(3) COMP-3.\n03 @B PIC X", "MOVE 12 TO @A MOVE 'x' TO @B"),
    (".\n03 @A PIC 9.\n03 @B PIC X OCCURS 1 TO 5 DEPENDING ON THREE", "MOVE '1abcde' TO @"),
];
const NUMBERS: [Record; 12] = [
    ("PIC 9(4)", "MOVE 123 TO @"),
    ("PIC S9(4)", "MOVE -12 TO @"),
    ("PIC S9(3)V9", "MOVE -12.3 TO @"),
    ("PIC S9(3) SIGN LEADING SEPARATE", "MOVE -12 TO @"),
    ("PIC 99PP", "MOVE 1200 TO @"),
    ("PIC S9(4) COMP-3", "MOVE -12 TO @"),
    ("PIC S9(4) COMP", "MOVE -12 TO @"),
    ("PIC S9(3)V9 COMP", "MOVE -12.3 TO @"),
    ("PIC S9(5) COMP-5", "MOVE -12 TO @"),
    ("COMP-1", "MOVE 12.5 TO @"),
    ("PIC ZZ9.99", "MOVE 12.3 TO @"),
    ("PIC -(5)9", "MOVE -12 TO @"),
];
const OF_IBM: [Record; 5] = [
    ("PIC N(3) NATIONAL", "MOVE N'123' TO @"),
    ("PIC NBNN NATIONAL", "MOVE N'123' TO @"),
    ("PIC 9(3)V9 NATIONAL", "MOVE 12.3 TO @"),
    ("GROUP-USAGE NATIONAL.\n03 @A PIC N(3)", "MOVE N'123' TO @A"),
    ("USAGE INDEX", ""),
];
const OF_MICRO_FOCUS: [Record; 6] = [
    ("BINARY-LONG", "MOVE -12 TO @"),
    ("BINARY-DOUBLE UNSIGNED", "MOVE 12 TO @"),
    ("PIC X(4) COMP-X", "MOVE 12 TO @"),
    ("PIC 1(8) BIT", "MOVE B'10100101' TO @"),
    ("USAGE POINTER", "SET @ TO NULL"),
    ("USAGE INDEX", ""),
];
const OF_DBCS: [Record; 4] = [("PIC G(2) DISPLAY-1", "MOVE SPACE TO @"), ("PIC G(3) DISPLAY-1", "MOVE SPACE TO @"), ("PIC X(4)", "MOVE 'abcd' TO @"), ("PIC X(3)", "MOVE 'abc' TO @")];

/// As many bytes more as a DBCS item can be filled up with.
const SHORT: [Short; 5] = [
    ("PIC X(6)", "PIC X(4)", "MOVE '0123' TO @"),
    ("PIC A(6)", "PIC A(4)", "MOVE 'abcd' TO @"),
    ("PIC X(6) JUSTIFIED RIGHT", "PIC X(4)", "MOVE '0123' TO @"),
    (".\n03 @A PIC X(6)", ".\n03 @A PIC X(4)", "MOVE '0123' TO @"),
    (".\n03 @A PIC XX.\n03 @B PIC X OCCURS 1 TO 4 DEPENDING ON TWO", ".\n03 @A PIC X(4)", "MOVE '0123' TO @"),
];

const RECEIVERS: [Receiver; 17] = [
    ("PIC X(6)", "@", 6),
    ("PIC X(2)", "@", 2),
    ("PIC X(6) JUSTIFIED RIGHT", "@", 6),
    ("PIC A(6)", "@", 6),
    ("PIC XBXBXX", "@", 6),
    (".\n05 @A PIC 9(2).\n05 @B PIC X(4)", "@", 6),
    ("PIC S9(6)V99", "@", 8),
    ("PIC 9(3) SIGN TRAILING SEPARATE", "@", 3),
    ("PIC S9(6)V99 COMP-3", "@", 5),
    ("PIC S9(4) COMP", "@", 2),
    ("PIC S9(5) COMP-5", "@", 4),
    ("COMP-2", "@", 8),
    ("PIC -(5)9.99", "@", 9),
    ("PIC ZZ9 BLANK WHEN ZERO", "@", 3),
    ("PIC X(6)", "@(2:4)", 6),
    ("PIC S9(4) OCCURS 3", "@(TWO)", 12),
    ("PIC X(4) OCCURS 3", "@(TWO)", 12),
];
const TO_NATIONAL: [Receiver; 5] = [("PIC N(4) NATIONAL", "@", 8), ("PIC N(4) NATIONAL", "@(2:2)", 8), ("PIC N(4) NATIONAL JUSTIFIED RIGHT", "@", 8), ("PIC NBNN NATIONAL", "@", 8), ("PIC S9(4) NATIONAL SIGN LEADING SEPARATE", "@", 10)];
const TO_MICRO_FOCUS: [Receiver; 4] = [("BINARY-LONG", "@", 4), ("PIC X(4) COMP-X", "@", 4), ("PIC 1(8) BIT", "@", 1), ("USAGE POINTER", "@", 8)];
const TO_DBCS: [Receiver; 5] = [("PIC G(2) DISPLAY-1", "@", 4), ("PIC G(4) DISPLAY-1", "@", 8), ("PIC X(4)", "@", 4), ("PIC X(8)", "@", 8), (".\n05 @A PIC X(6)", "@", 6)];

struct Setting {
    way: Way,
    records: Vec<Record>,
    receivers: Vec<Receiver>,
    /// Those of [`SHORT`] are crossed with the receivers too: where READ leaves the rest of the area undefined, so that INTO asks for the length.
    is_short: bool,
}

/// A record, a receiver (`None` is RETURN-CODE), and the description of what was written, if it is shorter.
type Pair = (Record, Option<Receiver>, Option<&'static str>);

fn settings() -> Vec<Setting> {
    let all = |lists: &[&[Record]]| lists.concat();
    let to = |lists: &[&[Receiver]]| lists.concat();
    let set = |name, dialect: &'static str, directives: &'static str, records: Vec<Record>, receivers: Vec<Receiver>| Setting { is_short: dialect == "IBM" || directives.starts_with("HOSTFD"), way: Way { name, dialect, directives }, records, receivers };
    let of_mf = || all(&[&TEXTS, &NUMBERS, &OF_MICRO_FOCUS]);
    let to_mf = || to(&[&RECEIVERS, &TO_MICRO_FOCUS]);
    // A sign, what is no digit, and what an edited item has: the directives below are for these.
    let zoned = || vec![NUMBERS[0], NUMBERS[1], NUMBERS[2], NUMBERS[3], NUMBERS[10], NUMBERS[11], TEXTS[0], ("PIC 9(4)", "MOVE '1a2b' TO @(1:4)"), (".\n03 @A PIC S9(4)", "MOVE -12 TO @A")];
    vec![
        set("ibm", "IBM", "", all(&[&TEXTS, &NUMBERS, &OF_IBM]), to(&[&RECEIVERS, &TO_NATIONAL])),
        set("ibm-dbcs", "IBM", "", OF_DBCS.to_vec(), TO_DBCS.to_vec()),
        set("iso", "ISO:1985", "", all(&[&TEXTS, &NUMBERS]), RECEIVERS.to_vec()),
        set("mf", "MF", "", of_mf(), to_mf()),
        set("hostfd", "MF", "HOSTFD", of_mf(), to_mf()),
        set("signdiscard", "MF", "HOSTFD SIGNDISCARD", zoned(), RECEIVERS.to_vec()),
        set("host-nummove", "MF", "HOSTFD HOST-NUMMOVE", zoned(), RECEIVERS.to_vec()),
        set("de-edit", "MF", "HOSTFD DE-EDIT\"1\"", zoned(), RECEIVERS.to_vec()),
        set("trunc-acu", "MF", "HOSTFD TRUNC\"ACU\"", NUMBERS.to_vec(), RECEIVERS.to_vec()),
        // RM sets SEQUENTIAL"LINE": the record description of a line is padded with spaces, and the written MOVE of a shorter description differs.
        set("rm", "MF", "HOSTFD RM SEQUENTIAL\"RECORD\"", zoned(), RECEIVERS.to_vec()),
        set("odoslide", "MF", "HOSTFD ODOSLIDE", vec![TEXTS[6]], RECEIVERS.to_vec()),
        set("dbcs", "MF", "HOSTFD DBCS(3)", OF_DBCS.to_vec(), TO_DBCS.to_vec()),
        set("nodbspace", "MF", "HOSTFD NODBSPACE DBCS(3)", OF_DBCS.to_vec(), TO_DBCS.to_vec()),
        set("dbcs-as-ever", "MF", "DBCS(3)", OF_DBCS.to_vec(), TO_DBCS.to_vec()),
    ]
}

/// The program with these pairs. Each item which got a record is written to `out`, which has the same bytes for INTO and for the MOVE.
fn program(pairs: &[Pair], is_into: bool) -> String {
    let (mut select, mut files, mut items, mut body) = (String::new(), String::new(), String::new(), String::new());
    for (i, ((record, put), to, written)) in pairs.iter().enumerate() {
        let (r, t) = (format!("R{i}"), format!("T{i}"));
        let of = |text: &str| if text.starts_with('.') || text.is_empty() { text.to_string() } else { format!(" {text}") };
        match (written, is_into) {
            (None, _) => {
                select += &format!("SELECT F{i} ASSIGN TO 'f{i}.dat'.\n");
                files += &format!("FD F{i}.\n01 {r}{}.\n", of(record).replace('@', &r));
                body += &format!("OPEN OUTPUT F{i}\n{}\nWRITE {r}\nCLOSE F{i}\nOPEN INPUT F{i}\n", put.replace('@', &r));
            }
            // Another file of the same data has the short record beside a long one.
            (Some(written), true) => {
                let w = format!("W{i}");
                select += &format!("SELECT V{i} ASSIGN TO 'f{i}.dat'.\nSELECT F{i} ASSIGN TO 'f{i}.dat'.\n");
                files += &format!("FD V{i} RECORDING MODE V.\n01 {w}{}.\n01 L{i} PIC X(6).\nFD F{i} RECORDING MODE V.\n01 {r}{}.\n", of(written).replace('@', &w), of(record).replace('@', &r));
                body += &format!("OPEN OUTPUT V{i}\n{}\nWRITE {w}\nCLOSE V{i}\nOPEN INPUT F{i}\n", put.replace('@', &w));
            }
            // An item which is as long as what was read.
            (Some(written), false) => {
                items += &format!("01 {r}{}.\n", of(written).replace('@', &r));
                body += &format!("{}\n", put.replace('@', &r));
            }
        }
        let (name, fill, show) = match to {
            Some((description, name, size)) => {
                items += &format!("01 G{i}.\n03 {t}{}.\n01 X{i} REDEFINES G{i} PIC X({size}).\n", of(description).replace('@', &t));
                (name.replace('@', &t), format!("MOVE ALL '?' TO X{i}"), format!("MOVE X{i} TO O"))
            }
            None => ("RETURN-CODE".to_string(), "MOVE 77 TO RETURN-CODE".to_string(), "MOVE RETURN-CODE TO N MOVE 0 TO RETURN-CODE MOVE N TO O".to_string()),
        };
        let (moved, close) = match (is_into, written) {
            (true, _) => (format!("READ F{i} INTO {name}"), format!("CLOSE F{i}")),
            (false, None) => (format!("READ F{i}\nMOVE {r} TO {name}"), format!("CLOSE F{i}")),
            (false, Some(_)) => (format!("MOVE {r} TO {name}"), String::new()),
        };
        body += &format!("{fill}\n{moved}\n{show}\nWRITE O\n{close}\n");
    }
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}SELECT OUT-FILE ASSIGN TO 'out'.\n\
         DATA DIVISION.\nFILE SECTION.\n{files}FD OUT-FILE.\n01 O PIC X(20).\nWORKING-STORAGE SECTION.\n01 TWO PIC 9 VALUE 2.\n01 THREE PIC 9 VALUE 3.\n01 N PIC S9(9) SIGN LEADING SEPARATE.\n\
         {items}PROCEDURE DIVISION.\nP1.\nOPEN OUTPUT OUT-FILE\n{body}CLOSE OUT-FILE\nDISPLAY 'done' UPON SYSOUT\nSTOP RUN.\n"
    )
}

/// One which has files, numbers of each kind and edited items.
fn program_with_numbers() -> String {
    program(&[NUMBERS[5], NUMBERS[7], NUMBERS[9], NUMBERS[10]].map(|r| (r, Some(RECEIVERS[6]), None)), true)
}

#[test]
fn into_is_the_written_move() {
    let crossing = Crossing::new("into-moves", &program_with_numbers());
    let settings = settings();
    let mut wrong: Vec<String> = Vec::new();
    for setting in &settings {
        let mut pairs: Vec<Pair> = setting.records.iter().flat_map(|r| setting.receivers.iter().map(move |t| (*r, Some(*t), None))).collect();
        if setting.is_short {
            pairs.extend(SHORT.iter().flat_map(|(record, written, put)| setting.receivers.iter().map(move |t| ((*record, *put), Some(*t), Some(*written)))));
        }
        // Micro Focus without a platform asks more of RETURN-CODE: `into_return_code_without_a_platform_hrcdrhcdir5s`.
        pairs.extend(setting.records.iter().map(|r| (*r, None, None)));
        // A BIT item cannot be compiled (FILES-1258), so those pairs are only compared where the run is.
        let compiled = |p: &Pair| !p.0 .0.contains("BIT") && p.1.is_none_or(|r| !r.0.contains("BIT")) && p.2.is_none_or(|w| !w.contains("BIT"));
        wrong.extend(crossing.wrong(&setting.way, "INTO", &pairs, program, compiled));
    }
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n\n"));
    crossing.end();
}

/// Where the platform is not told RETURN-CODE has 4 or 8 bytes, and a number beyond 4 stops the run at the MOVE (HRCDRHCDIR5S): at the READ INTO too,
/// with the same words and in each way.
#[test]
fn into_return_code_without_a_platform_hrcdrhcdir5s() {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("into-return-code-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let setting = |name, directives| Way { name, dialect: "MF", directives };
    let runtime = Runtime::made(work.join("runtime"), &program_with_numbers());
    let ways: Vec<&str> = ["run", "compiled", "java"].into_iter().filter(|w| *w != "compiled" || native::options().is_ok()).collect();
    for setting in [setting("plain", ""), setting("hostfd", "HOSTFD")] {
        for (put, stops) in [("MOVE 5000000000 TO @", true), ("MOVE 7 TO @", false)] {
            let pair: [Pair; 1] = [(("PIC S9(12)", put), None, None)];
            for way in &ways {
                let [a, b] = [true, false].map(|is_into| result(way, &setting, &program(&pair, is_into), &work.join(format!("{}-{way}-{is_into}", setting.name)), None, &runtime));
                assert_eq!(a, b, "{} {way} {put}", setting.name);
                let is_told = matches!(&a, Result::Ended(told) if told.iter().any(|t| t.contains("a RETURN-CODE which does not fit in 4 bytes")));
                assert_eq!(is_told, stops, "{} {way} {put}: {a:?}", setting.name);
            }
        }
    }
    fs::remove_dir_all(&work).unwrap();
}
