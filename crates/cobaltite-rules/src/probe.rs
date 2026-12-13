//! Finds the rules of a compiler which we do not have: makes programs to be
//! compiled and executed with it, and a rule file from what they display.
//!
//! There are several programs, as one which uses something the compiler does not
//! have does not compile. They are in COBOL 85 as far as possible. Each item is in
//! a group before a `#`, so the place of that tells where the item ends.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::{Alignment, Rules, Sizes};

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
pub fn programs() -> Vec<(&'static str, String)> {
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
    all.into_iter().map(|(name, items)| (name, program(name, &items))).collect()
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

fn read(output: &str) -> Result<Measured, String> {
    let mut all = Measured::new();
    for line in output.lines() {
        // There can be other text around it, as in the log of a job.
        let Some((_, rest)) = line.split_once("RULE ") else { continue };
        let words: Vec<&str> = rest.split_whitespace().take(3).collect();
        let wrong = || format!("this is not what the programs display: {}", line.trim());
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
    if all.is_empty() {
        return Err("there is no output of the programs in it: no line has RULE in it".into());
    }
    Ok(all)
}

/// A rule file with what was measured and is different from `base`, which are the
/// rules with the names in `extends`.
pub fn rules(output: &str, name: &str, base: &Rules, extends: &[String]) -> Result<String, String> {
    let measured = read(output)?;
    let mut sections: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let (mut same, mut missing) = (Vec::new(), Vec::new());
    let s = &base.storage;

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
        let Some(sizes) = measured.get(kind) else {
            missing.push(full);
            continue;
        };
        if !sizes.keys().copied().eq(1..=most) {
            return Err(format!("the output for {kind} is not complete"));
        }
        if sizes.iter().all(|(&n, &b)| old.as_ref().and_then(|o| o.get(n)) == Some(b)) {
            same.push(full);
        } else if key == "characters" && sizes.iter().all(|(n, b)| n == b) {
            sections.entry(section).or_default().push(format!("{key} = \"one-byte-each\""));
        } else {
            sections.entry(section).or_default().push(format!("{key} = {}", table(sizes)));
        }
    }
    let one = |kind: &str| measured.get(kind).and_then(|m| m.get(&1)).copied();
    for (kind, key, old) in
        [("ADDRESS", "address", s.address), ("INDEX", "index", s.index), ("PROCEDURE", "procedure-pointer", s.procedure_pointer)]
    {
        match one(kind) {
            None => missing.push(format!("storage.{key}")),
            found if found == old => same.push(format!("storage.{key}")),
            Some(n) => sections.entry("storage").or_default().push(format!("{key} = {n}")),
        }
    }

    // It is after one byte, so it starts at the boundary itself.
    let boundary = |end: u64, size: u64, what: &str| {
        let at = end.checked_sub(size).filter(|a| a.is_power_of_two());
        at.ok_or_else(|| format!("{what} ends at {end} if it is SYNCHRONIZED, which cannot be with {size} bytes"))
    };
    match (measured.get("SYNC-COMP-S"), measured.get("COMP-S")) {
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
                sections.entry("storage.sync").or_default().push(format!("binary = {value}"));
            }
        }
        _ => missing.push("storage.sync.binary".into()),
    }
    for (kind, key, size, old) in [
        ("SYNC-FLOAT", "float", Some(4), &s.sync.float),
        ("SYNC-DOUBLE", "double", Some(8), &s.sync.double),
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
                    sections.entry("storage.sync").or_default().push(format!("{key} = {at}"));
                }
            }
            _ => missing.push(full),
        }
    }

    let quoted = |t: &str| format!("\"{}\"", t.replace('\\', "/").replace('"', ""));
    let mut out = format!("# Measured with the programs of `cobaltite probe`.\nname = {}\n", quoted(name));
    let list: Vec<String> = extends.iter().map(|e| quoted(e)).collect();
    writeln!(out, "extends = [{}]", list.join(", ")).unwrap();
    for (title, keys) in [("The same as in these", &same), ("Not measured", &missing)] {
        if !keys.is_empty() {
            writeln!(out, "\n# {title}:").unwrap();
            keys.iter().for_each(|k| writeln!(out, "#   {k}").unwrap());
        }
    }
    for (section, keys) in sections {
        writeln!(out, "\n[{section}]\n{}", keys.join("\n")).unwrap();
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
