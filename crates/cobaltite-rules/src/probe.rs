//! Finds the rules of a compiler which we do not have: makes programs to be
//! compiled and executed with it, and a rule file from what they display.
//!
//! There are several programs, as one which uses something the compiler does not
//! have does not compile. They are in COBOL 85 as far as possible. Each item is in
//! a group before a `#`, so the place of that tells where the item ends.
//!
//! The programs from PROBE13 on each try out how programs are executed, for one
//! rule in `run`. PROBE32 reads a line of input, and those after it make files in the
//! folder where they are executed. PROBE59 is for a rule in `storage`, and PROBE60 to PROBE70 again for ones in `run`; PROBE61 and PROBE64 make files too. Those with other names, such as MV0603, tell by
//! whether they can be compiled if the compiler accepts something.

use std::collections::BTreeMap;
use std::fmt::Write;

use toml_edit::Value;

use crate::file::choice;
use crate::run::Run;
use crate::{Alignment, Comp1, ItemKind, Rules, Sizes, FORMAT};

/// These display `RULE`, the key and its value; or else `other`, if it is neither of
/// those which we know.
const RUN_PROGRAMS: [(&str, &str); 58] = [
    ("PROBE13", include_str!("../probe/PROBE13.cbl")),
    ("PROBE14", include_str!("../probe/PROBE14.cbl")),
    ("PROBE15", include_str!("../probe/PROBE15.cbl")),
    ("PROBE16", include_str!("../probe/PROBE16.cbl")),
    ("PROBE17", include_str!("../probe/PROBE17.cbl")),
    ("PROBE18", include_str!("../probe/PROBE18.cbl")),
    ("PROBE19", include_str!("../probe/PROBE19.cbl")),
    ("PROBE20", include_str!("../probe/PROBE20.cbl")),
    ("PROBE21", include_str!("../probe/PROBE21.cbl")),
    ("PROBE22", include_str!("../probe/PROBE22.cbl")),
    ("PROBE23", include_str!("../probe/PROBE23.cbl")),
    ("PROBE24", include_str!("../probe/PROBE24.cbl")),
    ("PROBE25", include_str!("../probe/PROBE25.cbl")),
    ("PROBE26", include_str!("../probe/PROBE26.cbl")),
    ("PROBE27", include_str!("../probe/PROBE27.cbl")),
    ("PROBE28", include_str!("../probe/PROBE28.cbl")),
    ("PROBE29", include_str!("../probe/PROBE29.cbl")),
    ("PROBE30", include_str!("../probe/PROBE30.cbl")),
    ("PROBE31", include_str!("../probe/PROBE31.cbl")),
    ("PROBE32", include_str!("../probe/PROBE32.cbl")),
    ("PROBE33", include_str!("../probe/PROBE33.cbl")),
    ("PROBE34", include_str!("../probe/PROBE34.cbl")),
    ("PROBE35", include_str!("../probe/PROBE35.cbl")),
    ("PROBE36", include_str!("../probe/PROBE36.cbl")),
    ("PROBE37", include_str!("../probe/PROBE37.cbl")),
    ("PROBE38", include_str!("../probe/PROBE38.cbl")),
    ("PROBE39", include_str!("../probe/PROBE39.cbl")),
    ("PROBE40", include_str!("../probe/PROBE40.cbl")),
    ("PROBE41", include_str!("../probe/PROBE41.cbl")),
    ("PROBE42", include_str!("../probe/PROBE42.cbl")),
    ("PROBE43", include_str!("../probe/PROBE43.cbl")),
    ("PROBE44", include_str!("../probe/PROBE44.cbl")),
    ("PROBE45", include_str!("../probe/PROBE45.cbl")),
    ("PROBE46", include_str!("../probe/PROBE46.cbl")),
    ("PROBE47", include_str!("../probe/PROBE47.cbl")),
    ("PROBE48", include_str!("../probe/PROBE48.cbl")),
    ("PROBE49", include_str!("../probe/PROBE49.cbl")),
    ("PROBE50", include_str!("../probe/PROBE50.cbl")),
    ("PROBE51", include_str!("../probe/PROBE51.cbl")),
    ("PROBE52", include_str!("../probe/PROBE52.cbl")),
    ("PROBE53", include_str!("../probe/PROBE53.cbl")),
    ("PROBE54", include_str!("../probe/PROBE54.cbl")),
    ("PROBE55", include_str!("../probe/PROBE55.cbl")),
    ("PROBE56", include_str!("../probe/PROBE56.cbl")),
    ("PROBE57", include_str!("../probe/PROBE57.cbl")),
    ("PROBE58", include_str!("../probe/PROBE58.cbl")),
    ("PROBE59", include_str!("../probe/PROBE59.cbl")),
    ("PROBE60", include_str!("../probe/PROBE60.cbl")),
    ("PROBE61", include_str!("../probe/PROBE61.cbl")),
    ("PROBE62", include_str!("../probe/PROBE62.cbl")),
    ("PROBE63", include_str!("../probe/PROBE63.cbl")),
    ("PROBE64", include_str!("../probe/PROBE64.cbl")),
    ("PROBE65", include_str!("../probe/PROBE65.cbl")),
    ("PROBE66", include_str!("../probe/PROBE66.cbl")),
    ("PROBE67", include_str!("../probe/PROBE67.cbl")),
    ("PROBE68", include_str!("../probe/PROBE68.cbl")),
    ("PROBE69", include_str!("../probe/PROBE69.cbl")),
    ("PROBE70", include_str!("../probe/PROBE70.cbl")),
];

/// What PROBE59 finds. It does not compile if nothing can follow such a table.
const AFTER_TABLE: &str = "storage.after-variable-table";

/// The rules in `run` which these find, and what it means if a program says `started` and
/// nothing after that, as it was ended by an error.
const RUN_RULES: [(&str, Option<&str>); 55] = [
    ("arithmetic", None),
    ("division-by-zero", Some("error")),
    ("data-without-value", None),
    ("separate-signs-without-value", None),
    ("max-digits", None),
    ("return-code", None),
    ("length-digits", None),
    ("floating-point", None),
    ("display-numbers", None),
    ("display-comp-5", None),
    ("whole-groups", None),
    ("on-exception-after-display", None),
    ("program-names", None),
    ("inspect", None),
    ("search-varying", None),
    ("occurs-count", Some("in-range")),
    ("initialize-depending", None),
    ("external-records", Some("same-length")),
    ("sort.return-after-end", Some("error")),
    ("sort.records", None),
    ("sort.sort-return", None),
    ("accept", None),
    ("files.assigned-name", None),
    ("files.length-of-record", None),
    ("files.rest-of-area", None),
    ("files.write-without-advancing", None),
    ("files.too-large-length", Some("error")),
    ("files.status", None),
    ("files.declaratives-after-close", Some("no")),
    ("files.first-declarative", None),
    ("files.external-names", None),
    ("files.external-after-cancel", None),
    ("sort.missing-files", Some("error")),
    ("sort.file-status", None),
    ("collating-sequence", None),
    ("ord-and-char", None),
    ("sort.tables", None),
    ("files.same-area", None),
    ("binary", None),
    ("independent-segments", None),
    ("files.advancing-names", None),
    ("files.lines-of-page", None),
    ("files.record-contains", None),
    ("debug-item", None),
    ("debug-subjects", None),
    ("reports", None),
    ("byte-order", None),
    ("files.missing-for-update", None),
    ("invalid-zoned", Some("error")),
    ("numval-f-sign", None),
    ("files.into-with-varying", None),
    ("abbreviated-not", None),
    ("set-condition", None),
    ("moved-floats", None),
    ("string-subscripts", None),
];

/// What a program is compiled for, to see whether that is accepted.
struct Question {
    /// Its name, which has at most 8 characters.
    program: String,
    rule: String,
    items: Vec<String>,
    statement: String,
}

/// One for each pair of kinds where the rules for all compilers do not tell.
fn questions() -> Vec<Question> {
    let common = Rules::load(&["common".into()], std::path::Path::new("")).expect("the built-in rules are valid");
    let item = |name: &str, kind: ItemKind| {
        let what = match kind {
            ItemKind::Group => return format!("01  {name}. 05  {name}1 PIC X(4)."),
            ItemKind::Alphabetic => "PIC A(4)",
            ItemKind::Alphanumeric => "PIC X(4)",
            ItemKind::AlphanumericEdited => "PIC XXBX",
            ItemKind::Integer => "PIC 9(4)",
            ItemKind::Decimal => "PIC 9(2)V99",
            ItemKind::ComputationalInteger => "PIC S9(4) COMP",
            ItemKind::ComputationalDecimal => "PIC S9(3)V99 COMP-3",
            ItemKind::FloatingPoint => "COMP-1",
            ItemKind::NumericEdited => "PIC ZZZ9",
            ItemKind::National => "PIC N(4)",
            ItemKind::Pointer => "USAGE POINTER",
            ItemKind::Index => "USAGE INDEX",
        };
        format!("01  {name} {what}.")
    };
    let numbered = || ItemKind::ALL.into_iter().zip(1..);
    let mut out = Vec::new();
    for ((a, i), (b, j)) in numbered().flat_map(|a| numbered().map(move |b| (a, b))) {
        let items = vec![item("A", a), item("B", b)];
        if common.moves.get(a, b).is_none() {
            let rule = format!("move.{}.{}", a.name(), b.name());
            out.push(Question { program: format!("MV{i:02}{j:02}"), rule, items: items.clone(), statement: "MOVE A TO B.".into() });
        }
        if i <= j && common.comparisons.get(a, b).is_none() {
            let rule = format!("compare.{}.{}", a.name(), b.name());
            out.push(Question { program: format!("CM{i:02}{j:02}"), rule, items, statement: "IF A = B DISPLAY 'EQUAL'.".into() });
        }
    }
    let others = [
        ("move-decimal-literals", "01  B PIC X(4).", "MOVE 1.5 TO B."),
        ("move-spaces-to-edited", "01  B PIC ZZZ9.", "MOVE SPACES TO B."),
        ("numbers-for-edited", "01  B PIC ZZZ9 VALUE 12.", "CONTINUE."),
        ("string-computational", "01  A PIC 9(4) COMP. 01  B PIC X(9).", "STRING A DELIMITED BY SIZE INTO B."),
    ];
    for ((rule, item, statement), i) in others.into_iter().zip(1..) {
        out.push(Question { program: format!("TY{i:02}"), rule: format!("types.{rule}"), items: vec![item.into()], statement: statement.into() });
    }
    out
}

/// It tells that it was compiled before it does what it was compiled for, which
/// can fail.
fn question_program(q: &Question) -> String {
    let mut s = String::new();
    let mut a = |text: &str| writeln!(s, "       {text}").unwrap();
    a("IDENTIFICATION DIVISION.");
    a(&format!("PROGRAM-ID. {}.", q.program));
    a(&format!("*   {}", q.rule));
    a("DATA DIVISION.");
    a("WORKING-STORAGE SECTION.");
    for entry in q.items.iter().flat_map(|i| i.split_inclusive(". ")) {
        a(&format!("{}{}", if entry.starts_with("05") { "    " } else { "" }, entry.trim_end()));
    }
    a("PROCEDURE DIVISION.");
    a("MAIN-PARAGRAPH.");
    a(&format!("    DISPLAY 'RULE {} accepted'.", q.program));
    a(&format!("    {}", q.statement));
    a("    STOP RUN.");
    s.replace("       *", "      *")
}

/// What an item is measured for, and how it is described.
struct Item {
    /// As in the output: `COMP-S 04`.
    label: String,
    clause: String,
    /// The statement which gives it a value without a `#` in it, with `@` for its name.
    clear: &'static str,
    /// It follows another byte, and is SYNCHRONIZED.
    sync: bool,
}

/// The programs: a name for the file, and the text.
pub fn programs() -> Vec<(String, String)> {
    const ZERO: &str = "MOVE 0 TO @";
    const LOW: &str = "MOVE LOW-VALUES TO @";
    const NULL: &str = "SET @ TO NULL";
    const INDEX: &str = "SET @ TO I1";
    let item = |label: String, clause: String, clear, sync| Item { label, clause, clear, sync };
    let digits = |name: &str, usage: &str, signed: bool, sync: bool| -> Vec<Item> {
        let (letter, sign) = if signed { ("S", "S") } else { ("U", "") };
        (1..=18).map(|n| item(format!("{name}-{letter} {n:02}"), format!("PIC {sign}9({n}) {usage}"), ZERO, sync)).collect()
    };
    let characters = |name: &str, usage: &str| -> Vec<Item> {
        (1..=8).map(|n| item(format!("{name}-C {n:02}"), format!("PIC X({n}) {usage}"), LOW, false)).collect()
    };
    let one = |label: &str, usage: &str, clear, sync| vec![item(format!("{label} 01"), usage.into(), clear, sync)];
    let join = |a: Vec<Item>, b: Vec<Item>| -> Vec<Item> { a.into_iter().chain(b).collect() };
    let both = |name: &str, usage: &str| join(digits(name, usage, true, false), digits(name, usage, false, false));
    let all: Vec<(&str, Vec<Item>)> = vec![
        ("PROBE01", both("COMP", "COMP")),
        ("PROBE02", both("COMP5", "COMP-5")),
        ("PROBE03", characters("COMP5", "COMP-5")),
        ("PROBE04", digits("COMPX", "COMP-X", false, false)),
        ("PROBE05", characters("COMPX", "COMP-X")),
        ("PROBE06", one("INDEX", "INDEX", INDEX, false)),
        ("PROBE07", one("ADDRESS", "POINTER", NULL, false)),
        ("PROBE08", one("PROCEDURE", "PROCEDURE-POINTER", NULL, false)),
        ("PROBE09", digits("SYNC-COMP", "COMP", true, true)),
        (
            "PROBE10",
            join(one("SYNC-FLOAT", "COMP-1", ZERO, true), one("SYNC-DOUBLE", "COMP-2", ZERO, true)),
        ),
        ("PROBE11", one("SYNC-INDEX", "INDEX", INDEX, true)),
        ("PROBE12", one("SYNC-ADDRESS", "POINTER", NULL, true)),
    ];
    let sizes = all.into_iter().map(|(name, items)| (name.to_string(), program(name, &items)));
    let run = RUN_PROGRAMS.iter().map(|(name, text)| (name.to_string(), text.replace('\r', "")));
    let accepted = questions().into_iter().map(|q| (q.program.clone(), question_program(&q)));
    sizes.chain(run).chain(accepted).collect()
}

/// In fixed format.
fn program(name: &str, items: &[Item]) -> String {
    let mut s = String::new();
    let mut a = |text: &str| writeln!(s, "       {text}").unwrap();
    a("IDENTIFICATION DIVISION.");
    a(&format!("PROGRAM-ID. {name}."));
    a("DATA DIVISION.");
    a("WORKING-STORAGE SECTION.");
    a("01  N PIC 9(4).");
    a("01  T PIC X(60).");
    // An index data item only gets its value from an index.
    a("01  X.");
    a("    05  Y PIC X OCCURS 2 INDEXED BY I1.");
    for (i, item) in items.iter().enumerate() {
        a(&format!("01  G{i}."));
        if item.sync {
            a("    05  FILLER PIC X VALUE SPACE.");
        }
        a(&format!("    05  V{i} {}{}.", item.clause, if item.sync { " SYNC" } else { "" }));
        a(&format!("    05  E{i} PIC X VALUE '#'."));
    }
    a("PROCEDURE DIVISION.");
    a("MAIN-PARAGRAPH.");
    a("    SET I1 TO 1.");
    for (i, item) in items.iter().enumerate() {
        a(&format!("    {}.", item.clear.replace('@', &format!("V{i}"))));
        a(&format!("    MOVE G{i} TO T."));
        a("    MOVE 0 TO N.");
        a("    INSPECT T TALLYING N FOR CHARACTERS");
        a("        BEFORE INITIAL '#'.");
        a(&format!("    DISPLAY 'RULE {} ' N.", item.label));
    }
    a("    STOP RUN.");
    s
}

/// What the programs displayed: for each kind, the bytes by the number of digits
/// or characters.
type Measured = BTreeMap<String, BTreeMap<u64, u64>>;

/// What they displayed for the rules in `run`, by key, and for [`AFTER_TABLE`].
type Executed = BTreeMap<String, Vec<String>>;

/// Whether what each [`Question`] is about was accepted, by rule.
type Accepted = BTreeMap<String, bool>;

fn read(output: &str) -> Result<(Measured, Executed, Accepted), String> {
    let (mut all, mut run, mut accepted) = (Measured::new(), Executed::new(), Accepted::new());
    let questions: BTreeMap<String, String> = questions().into_iter().map(|q| (q.program, q.rule)).collect();
    for line in output.lines() {
        // There can be other text around it, as in the log of a job.
        let Some((_, rest)) = line.split_once("RULE ") else { continue };
        let words: Vec<&str> = rest.split_whitespace().take(3).collect();
        let wrong = || format!("this is not what the programs display: {}", line.trim());
        if let Some(key) = words.first().and_then(|w| w.strip_prefix("run.")) {
            let value = words.get(1).filter(|_| RUN_RULES.iter().any(|r| r.0 == key)).ok_or_else(wrong)?;
            run.entry(key.to_string()).or_default().push(value.to_string());
            continue;
        }
        if words.first() == Some(&AFTER_TABLE) {
            run.entry(AFTER_TABLE.into()).or_default().push(words.get(1).ok_or_else(wrong)?.to_string());
            continue;
        }
        if let Some(rule) = words.first().and_then(|w| questions.get(*w)) {
            let is_accepted = match words.get(1) {
                Some(&"accepted") => true,
                Some(&"refused") => false,
                _ => return Err(wrong()),
            };
            if accepted.insert(rule.clone(), is_accepted).is_some_and(|a| a != is_accepted) {
                return Err(format!("{} is both accepted and refused", words[0]));
            }
            continue;
        }
        let [kind, n, bytes] = words[..] else { return Err(wrong()) };
        let number = |t: &str| t.parse::<u64>().map_err(|_| wrong());
        let (n, bytes) = (number(n)?, number(bytes)?);
        if bytes == 0 || bytes >= 60 {
            return Err(format!("the program could not measure {kind} {n}"));
        }
        let before = all.entry(kind.to_string()).or_default().insert(n, bytes);
        if before.is_some_and(|b| b != bytes) {
            return Err(format!("there are two results for {kind} {n}: {} and {bytes}", before.unwrap()));
        }
    }
    if all.is_empty() && run.is_empty() && accepted.is_empty() {
        return Err("there is no output of the programs in it: no line has RULE in it".into());
    }
    Ok((all, run, accepted))
}

/// The value of a rule in `run`, or `None` if it is none of those which we know.
fn run_value(key: &str, ended: Option<&str>, displayed: &[String]) -> Result<Option<Value>, String> {
    let mut values: Vec<&str> = displayed.iter().map(String::as_str).filter(|v| *v != "started").collect();
    values.dedup();
    if key == "occurs-count" {
        // It goes on from one value to the next as long as nothing ends it.
        values.drain(..values.len().saturating_sub(1));
    }
    let number = |v: &str| v.parse::<i64>().map_err(|_| format!("run.{key} cannot be {v}"));
    if key == "max-digits" {
        // One program for each number, which is only there if it was compiled.
        let all = values.iter().map(|v| number(v)).collect::<Result<Vec<_>, _>>()?;
        return Ok(all.into_iter().max().map(Value::from));
    }
    let value = match values[..] {
        [] => ended.ok_or_else(|| format!("there is no value for run.{key}"))?,
        [one] => one,
        _ => return Err(format!("there are different results for run.{key}: {}", values.join(" and "))),
    };
    Ok(match (key, value) {
        (_, "other") => None,
        // -1.5 as S9V9.
        ("display-numbers", v) => match v.strip_prefix("shown:") {
            Some("-1.5") => Some("readable".into()),
            Some("-15") => Some("digits-and-sign".into()),
            Some("1N") => Some("as-stored".into()),
            _ => None,
        },
        // 1.5 as S9(3)V99.
        ("display-comp-5", v) if v.contains(['.', ',']) => Some("as-described".into()),
        ("display-comp-5", _) => Some("as-integer".into()),
        ("length-digits", v) if v != "as-needed" => Some(number(v)?.into()),
        (_, v) => Some(v.into()),
    })
}

/// A rule file with what was measured and is different from `base`, which are the
/// rules with the names in `extends`.
pub fn rules(output: &str, name: &str, base: &Rules, extends: &[String]) -> Result<String, String> {
    let (measured, executed, accepted) = read(output)?;
    let mut sections: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // Those which are the same in `base` need no value here, but are measured as well.
    let (mut same, mut missing, mut changed) = (Vec::new(), Vec::new(), Vec::new());
    let s = &base.storage;

    // Where the word of a usage stands for another one, as with cobc -std=gcos, where COMP is
    // COMP-3 and COMP-5 is PACKED-DECIMAL, the programs measure that other one.
    let is_own = |word: &str| !matches!(base.words.get(word), Some(crate::Word::Alias(_)));
    let tables: [(&str, u64, &str, &str, &Option<Sizes>); 7] = [
        ("COMP-S", 18, "storage.binary", "signed", &s.signed_binary),
        ("COMP-U", 18, "storage.binary", "unsigned", &s.unsigned_binary),
        ("COMP5-S", 18, "storage.comp-5", "signed", &s.signed_native),
        ("COMP5-U", 18, "storage.comp-5", "unsigned", &s.unsigned_native),
        ("COMP5-C", 8, "storage.comp-5", "characters", &s.native_characters),
        ("COMPX-U", 18, "storage.comp-x", "digits", &s.comp_x_digits),
        ("COMPX-C", 8, "storage.comp-x", "characters", &s.comp_x_characters),
    ];
    for (kind, most, section, key, old) in tables {
        let full = format!("{section}.{key}");
        let usage = match &kind[..5] {
            "COMP5" => "COMP-5",
            "COMPX" => "COMP-X",
            _ => "COMP",
        };
        let Some(sizes) = measured.get(kind).filter(|_| is_own(usage)) else {
            missing.push(full);
            continue;
        };
        if !sizes.keys().copied().eq(1..=most) {
            return Err(format!("the output for {kind} is not complete"));
        }
        if sizes.iter().all(|(&n, &b)| old.as_ref().and_then(|o| o.get(n)) == Some(b)) {
            same.push(full);
        } else if key == "characters" && sizes.iter().all(|(n, b)| n == b) {
            changed.push(full);
            sections.entry(section.into()).or_default().push(format!("{key} = \"one-byte-each\""));
        } else {
            changed.push(full);
            sections.entry(section.into()).or_default().push(format!("{key} = {}", table(sizes)));
        }
    }
    let one = |kind: &str| measured.get(kind).and_then(|m| m.get(&1)).copied();
    for (kind, key, old) in
        [("ADDRESS", "address", s.address), ("INDEX", "index", s.index), ("PROCEDURE", "procedure-pointer", s.procedure_pointer)]
    {
        match one(kind) {
            None => missing.push(format!("storage.{key}")),
            found if found == old => same.push(format!("storage.{key}")),
            Some(n) => {
                changed.push(format!("storage.{key}"));
                sections.entry("storage".into()).or_default().push(format!("{key} = {n}"));
            }
        }
    }

    // It is after one byte, so it starts at the boundary itself.
    let boundary = |end: u64, size: u64, what: &str| {
        let at = end.checked_sub(size).filter(|a| a.is_power_of_two());
        at.ok_or_else(|| format!("{what} ends at {end} if it is SYNCHRONIZED, which cannot be with {size} bytes"))
    };
    match (measured.get("SYNC-COMP-S").filter(|_| is_own("COMP")), measured.get("COMP-S")) {
        (Some(ends), Some(sizes)) => {
            let mut by_size = BTreeMap::new();
            for (n, end) in ends {
                let size = *sizes.get(n).ok_or("the output for COMP-S is not complete")?;
                let at = boundary(*end, size, &format!("S9({n}) COMP"))?;
                if by_size.insert(size, at).is_some_and(|b| b != at) {
                    return Err(format!("binary items of {size} bytes are not all aligned in the same way"));
                }
            }
            if by_size.iter().all(|(&size, &at)| s.sync.binary.as_ref().and_then(|a| a.get(size)) == Some(at)) {
                same.push("storage.sync.binary".into());
            } else {
                let is = |a: Alignment| by_size.iter().all(|(&size, &at)| a.get(size) == Some(at));
                let value = match () {
                    _ if is(Alignment::Bytes(1)) => "1".into(),
                    _ if is(Alignment::Size) => "\"size\"".into(),
                    _ => table(&by_size),
                };
                changed.push("storage.sync.binary".into());
                sections.entry("storage.sync".into()).or_default().push(format!("binary = {value}"));
            }
        }
        _ => missing.push("storage.sync.binary".into()),
    }
    // PROBE10 has COMP-1 and COMP-2, which are not floating point everywhere: with cobc
    // -std=rm COMP-1 is BINARY-SHORT, and with -std=gcos COMP-2 is BINARY-LONG as well.
    let float = (is_own("COMP-1") && matches!(s.comp_1, None | Some(Comp1::Float))).then_some(4);
    let double = is_own("COMP-2").then_some(8);
    for (kind, key, size, old) in [
        ("SYNC-FLOAT", "float", float, &s.sync.float),
        ("SYNC-DOUBLE", "double", double, &s.sync.double),
        ("SYNC-INDEX", "index", one("INDEX"), &s.sync.index),
        ("SYNC-ADDRESS", "address", one("ADDRESS"), &s.sync.address),
    ] {
        let full = format!("storage.sync.{key}");
        match (one(kind), size) {
            (Some(end), Some(size)) => {
                let at = boundary(end, size, key)?;
                if old.as_ref().and_then(|a| a.get(size)) == Some(at) {
                    same.push(full);
                } else {
                    changed.push(full);
                    sections.entry("storage.sync".into()).or_default().push(format!("{key} = {at}"));
                }
            }
            _ => missing.push(full),
        }
    }

    match executed.get(AFTER_TABLE) {
        Some(displayed) => {
            let value = run_value(AFTER_TABLE, None, displayed)?;
            let found = value.as_ref().map(|v| choice(v, &crate::file::AFTER_TABLE)).transpose().map_err(|e| format!("{AFTER_TABLE} {e}"))?;
            let is_same = found == s.after_variable_table;
            // There is no evidence for what has no value.
            match (found, is_same) {
                (None, _) => {}
                (_, true) => same.push(AFTER_TABLE.into()),
                (_, false) => changed.push(AFTER_TABLE.into()),
            }
            if !is_same {
                let value = value.map_or("\"unknown\"".into(), |v| v.to_string().trim().to_string());
                sections.entry("storage".into()).or_default().push(format!("after-variable-table = {value}"));
            }
        }
        None => missing.push(AFTER_TABLE.into()),
    }

    // Those for which there is no program are never measured.
    let all = Run::default().complete().err().unwrap_or_default();
    let unmeasured = all.iter().filter(|k| !k.strip_prefix("run.").is_some_and(|k| executed.contains_key(k)));
    missing.extend(unmeasured.map(|k| k.to_string()));
    for (key, ended) in RUN_RULES {
        let Some(displayed) = executed.get(key) else { continue };
        // Where no number has a point or a sign, both values look the same.
        if key == "display-comp-5" && displayed.iter().all(|v| !v.contains(['.', ',', '+'])) {
            missing.push(format!("run.{key}"));
            continue;
        }
        let value = run_value(key, ended, displayed)?;
        // PROBE24 only tells whether the case counts, which is so with any value of IBM as well.
        let has_case = |v: &Value| v.as_str() == Some("same-case");
        if let (Some(v), "program-names", Some(names)) = (&value, key, base.run.program_names) {
            if names.has_case() == has_case(v) {
                same.push(format!("run.{key}"));
                continue;
            }
        }
        // [MF] PROBE45 shows COMP-3 alone, whose sign the values of Micro Focus have in front, or in a digit.
        if let (Some(v), "display-numbers", Some(shown)) = (&value, key, base.run.shown.filter(|s| s.follows_micro_focus())) {
            let has = if shown == crate::Shown::MicroFocusCompat || shown.has_comp_3_as_compat() { "as-stored" } else { "digits-and-sign" };
            if v.as_str() == Some(has) {
                same.push(format!("run.{key}"));
                continue;
            }
        }
        let mut run = base.run;
        run.set(key, value.as_ref()).map_err(|e| format!("run.{key} {e}"))?;
        // Nothing can be told of what has no value.
        match (&value, run == base.run) {
            (None, _) => {}
            (_, true) => same.push(format!("run.{key}")),
            (_, false) => changed.push(format!("run.{key}")),
        }
        if run == base.run {
            continue;
        }
        let (section, key) = match key.split_once('.') {
            Some(("sort", key)) => ("run.sort", key),
            Some(("files", key)) => ("run.files", key),
            _ => ("run", key),
        };
        let value = value.map_or("\"unknown\"".into(), |v| v.to_string().trim().to_string());
        sections.entry(section.into()).or_default().push(format!("{key} = {value}"));
    }

    for q in &questions() {
        let Some(is_accepted) = accepted.get(&q.rule) else {
            missing.push(q.rule.clone());
            continue;
        };
        if base.known.get(&q.rule).is_some_and(|k| k.value == is_accepted.to_string()) {
            same.push(q.rule.clone());
            continue;
        }
        changed.push(q.rule.clone());
        let (section, key) = q.rule.rsplit_once('.').unwrap_or_default();
        sections.entry(section.into()).or_default().push(format!("{key} = {is_accepted}"));
    }

    let quoted = |t: &str| format!("\"{}\"", t.replace('\\', "/").replace('"', ""));
    let mut out = format!("# Measured with the programs of `cobaltite probe`.\nformat = {FORMAT}\nname = {}\n", quoted(name));
    let list: Vec<String> = extends.iter().map(|e| quoted(e)).collect();
    writeln!(out, "extends = [{}]", list.join(", ")).unwrap();
    if !missing.is_empty() {
        writeln!(out, "\n# Not measured:").unwrap();
        missing.iter().for_each(|k| writeln!(out, "#   {k}").unwrap());
    }
    for (section, keys) in sections {
        writeln!(out, "\n[{section}]\n{}", keys.join("\n")).unwrap();
    }
    if !same.is_empty() || !changed.is_empty() {
        writeln!(out, "\n# Those which are not above are the same in what this extends.\n[evidence]").unwrap();
        changed.iter().chain(&same).for_each(|k| writeln!(out, "\"{k}\" = \"measured\"").unwrap());
    }
    Ok(out)
}

/// `{ 4 = 2, 9 = 4 }`: only the last one of those with the same size.
fn table(sizes: &BTreeMap<u64, u64>) -> String {
    let all: Vec<(u64, u64)> = sizes.iter().map(|(n, b)| (*n, *b)).collect();
    let last = all.iter().enumerate().filter(|(i, s)| all.get(i + 1).is_none_or(|next| next.1 != s.1));
    let steps: Vec<String> = last.map(|(_, (n, b))| format!("{n} = {b}")).collect();
    format!("{{ {} }}", steps.join(", "))
}
