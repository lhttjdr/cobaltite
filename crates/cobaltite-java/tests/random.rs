//! Random programs, which have to do the same in Java as with the interpreter.
//! COBALTITE_FUZZ says how many of each kind there are, and COBALTITE_SEED where to
//! start.

mod common;

use cobaltite_semantics::Dialect;
use common::{check_groups, check_groups_by, source, translated_together, with_files};

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (x ^ (x >> 31)) % n
    }

    fn one<'a>(&mut self, all: &[&'a str]) -> &'a str {
        all[self.below(all.len() as u64) as usize]
    }
}

fn check(what: &str, one: fn(&mut Random, String) -> String) {
    check_both(what, &made(one).into_iter().map(|s| vec![s]).collect::<Vec<_>>());
}

/// By the rules of IBM, and by those of GnuCOBOL as far as they are supported.
fn check_both(what: &str, groups: &[Vec<String>]) {
    check_groups(what, groups, &[]);
    let is_supported = |g: &&Vec<String>| match translated_together(g, Dialect::GnuCobol) {
        Ok(_) => true,
        Err(errors) => {
            errors.iter().for_each(|e| assert!(e.contains(" by the rule run."), "{e}\n{}", g.join("\n")));
            false
        }
    };
    let groups: Vec<Vec<String>> = groups.iter().filter(is_supported).cloned().collect();
    if groups.is_empty() {
        // All of them have such files.
        assert!(["lengths", "keyed", "views"].contains(&what), "none of {what} by the rules of GnuCOBOL");
        return;
    }
    check_groups_by(&format!("{what}-gnucobol"), &groups, &[], Dialect::GnuCobol);
}

fn made<T>(one: fn(&mut Random, String) -> T) -> Vec<T> {
    let number = |name: &str, otherwise| std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(otherwise);
    let (count, seed) = (number("COBALTITE_FUZZ", 8), number("COBALTITE_SEED", 1));
    let make = |i: u64| one(&mut Random(i.wrapping_mul(0x1234_5678_9ABC_DEF1)), format!("F{i}"));
    (seed..seed + count).map(make).collect()
}

// -- data ---------------------------------------------------------------------

const NUMBERS: u64 = 12;
const EDITED: [&str; 15] = [
    "ZZZ9", "-(5)9", "+(4)9.99", "$$,$$9.99", "ZZ,ZZ9.99CR", "***,**9.9-", "Z(5)", "9(3).99", "ZZ.99DB", "+++,+++",
    "$ZZ,ZZZ.ZZ", "**.**", "9B9B9", "-9(4)", "ZZ9/99",
];

fn literal(r: &mut Random, digits: u64, scale: u64, signed: bool) -> String {
    let used = 1 + r.below(digits);
    let digit = |i| if i < digits - used { '0' } else { (b'0' + r.below(10) as u8) as char };
    let mut text: String = (0..digits).map(digit).collect();
    if scale > 0 {
        text.insert(text.len() - scale as usize, '.');
        if text.starts_with('.') {
            text.insert(0, '0');
        }
    }
    if signed && r.below(2) == 0 { format!("-{text}") } else { text }
}

#[test]
fn data() {
    check("data", |r, name| {
        let (mut data, mut scales) = (String::new(), Vec::new());
        for i in 0..NUMBERS {
            let usage = r.one(&["", "SIGN LEADING", "SIGN TRAILING SEPARATE", "SIGN LEADING SEPARATE", "COMP-3", "COMP-3", "COMP", "COMP-5"]);
            let digits = if usage == "COMP-5" { 5 + r.below(5) } else { 1 + r.below(14) };
            let scale = if r.below(2) == 0 { 0 } else { r.below(digits + 1).min(6) };
            // Those of the interpreter wrap around in all sizes.
            let signed = usage == "COMP-5" || usage.starts_with("SIGN") || r.below(3) > 0;
            let sign = if signed { "S" } else { "" };
            let before = if digits > scale { format!("9({})", digits - scale) } else { String::new() };
            let after = if scale > 0 { format!("V9({scale})") } else { String::new() };
            let scale = if usage == "COMP-5" { 0 } else { scale };
            let after = if usage == "COMP-5" { String::new() } else { after };
            let before = if usage == "COMP-5" { format!("9({digits})") } else { before };
            let value = literal(r, digits, scale, signed);
            data += &format!("01 N{i} PIC {sign}{before}{after} {usage} VALUE {value}.\n");
            scales.push(scale);
        }
        let sizes: Vec<u64> = (0..4).map(|_| 1 + r.below(12)).collect();
        for (i, size) in sizes.iter().enumerate() {
            let right = if i == 3 { " JUSTIFIED RIGHT" } else { "" };
            data += &format!("01 X{i} PIC X({size}){right} VALUE SPACES.\n");
        }
        for (i, e) in EDITED.iter().enumerate() {
            data += &format!("01 E{i} PIC {e} VALUE SPACES.\n");
        }
        data += "01 H.\n 05 HA PIC X(6) VALUE '12'.\n01 W.\n 05 WA PIC X(20).\n01 G.\n 05 GA PIC X(4) VALUE 'A B'.\n 05 GB PIC X(3) VALUE SPACES.\n 05 GC PIC XXBX VALUE SPACES.\n";
        let mut s = String::new();
        for line in 0..80 {
            let mut any = || r.below(NUMBERS);
            let (a, b, c, t) = (any(), any(), any(), any());
            let rounded = r.one(&["", " ROUNDED"]);
            let digits = 1 + r.below(6);
            let scale = r.below(digits.min(3) + 1);
            let number = literal(r, digits, scale, true);
            let error = r.one(&["", "", " ON SIZE ERROR DISPLAY 'SIZE'", " ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FINE'"]);
            // Not for COMP-5.
            let is_native = |i: u64| data.contains(&format!("01 N{i} PIC S9(")) && data.lines().any(|l| l.starts_with(&format!("01 N{i} ")) && l.contains("COMP-5"));
            let error = if is_native(t) { "" } else { error };
            let size_error = if is_native(t) { "" } else { " ON SIZE ERROR DISPLAY 'SIZE'" };
            let relation = r.one(&["<", "<=", "=", ">", ">=", "NOT ="]);
            let (x, y, e) = (r.below(4), r.below(4), r.below(EDITED.len() as u64));
            let (statement, shown) = match r.below(20) {
                0 | 1 => (format!("MOVE N{a} TO N{t}"), format!("N{t}")),
                2 => (format!("MOVE {number} TO N{t}"), format!("N{t}")),
                3 | 4 => (format!("MOVE N{a} TO E{e}"), format!("E{e}")),
                5 => {
                    let n = format!("N{a}");
                    let texts = ["'AbC'", "'123'", "X1", "X3", "ZERO", "ALL 'xy'", "GC", "E4", "GA(2:2)"];
                    let from = if scales[a as usize] == 0 { n.as_str() } else { r.one(&texts) };
                    (format!("MOVE {from} TO X{x}"), format!("X{x}"))
                }
                6 => (format!("ADD N{a} N{b} TO N{t}{rounded}{error} END-ADD"), format!("N{t}")),
                7 => (format!("SUBTRACT N{a} FROM N{b} GIVING N{t}{rounded}{error} END-SUBTRACT"), format!("N{t}")),
                8 => (format!("MULTIPLY N{a} BY N{b} GIVING N{t}{rounded}{error} END-MULTIPLY"), format!("N{t}")),
                9 if size_error.is_empty() => ("CONTINUE".into(), format!("N{t}")),
                9 => (format!("DIVIDE N{a} BY N{b} GIVING N{t}{rounded}{size_error} END-DIVIDE"), format!("N{t}")),
                10 => (format!("COMPUTE N{t}{rounded} = N{a} + N{b} - {number}{error} END-COMPUTE"), format!("N{t}")),
                11 => (format!("COMPUTE N{t}{rounded} = (N{a} - {number}) * 3 / 7{error} END-COMPUTE"), format!("N{t}")),
                12 => (format!("ADD N{a} N{b} GIVING E{e}{rounded}"), format!("E{e}")),
                13 => {
                    (format!("IF N{a} {relation} N{b} OR N{c} AND N{t} > N{a} DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF"), format!("N{t}"))
                }
                14 => (format!("IF X{x} {relation} X{y} DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF"), format!("X{x}")),
                15 => (format!("MOVE {} TO {}", r.one(&["G", "X1", "SPACES", "'abcdefghijklm'"]), r.one(&["G", "X2", "GC", "GB"])), "G '|' X2".into()),
                16 => {
                    let size = sizes[x as usize];
                    let start = 1 + r.below(size);
                    let length = 1 + r.below(size - start + 1);
                    let part = format!("X{x}({start}:{length})");
                    if r.below(2) == 0 {
                        (format!("MOVE {} TO {part}", r.one(&["'ab'", "X1", "G", "'z'"])), format!("X{x}"))
                    } else {
                        (format!("MOVE {part} TO X{y}"), format!("X{y} '|' {part}"))
                    }
                }
                // The digits of those are not the same in a COMP-5.
                17 if !is_native(a) => (format!("MOVE N{a} TO H MOVE H TO X{x}"), format!("H '|' X{x}")),
                18 if !is_native(a) && !is_native(t) => (format!("MOVE N{a} TO W MOVE W TO N{a} MOVE N{a} TO N{t}"), format!("N{a} '|' N{t}")),
                _ => (format!("IF G {relation} X{x} OR GC = 'a' DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF"), "G".into()),
            };
            s += &format!("  {statement}\n  DISPLAY '{line}:' {shown} '|'\n");
        }
        source(&name, &data, &format!("{s}  STOP RUN."))
    });
}

/// What only GnuCOBOL does: quotients with all digits which are needed, and
/// division by zero which changes nothing.
#[test]
fn quotients() {
    let groups = made(|r, name| {
        let mut data = String::new();
        for i in 0..8 {
            let usage = r.one(&["", "", "COMP-3", "COMP", "COMP", "SIGN TRAILING SEPARATE"]);
            let digits = 1 + r.below(if i == 0 { 18 } else { 9 });
            let scale = r.below(digits + 1).min(r.below(6));
            let (before, after) = (digits - scale, if scale > 0 { format!("V9({scale})") } else { String::new() });
            let before = if before > 0 { format!("9({before})") } else { String::new() };
            data += &format!("01 N{i} PIC S{before}{after} {usage} VALUE {}.\n", literal(r, digits, scale, true));
        }
        data += "01 E PIC -(9)9.99.\n01 F PIC Z(6)9.\n01 G.\n 05 GA PIC S9 COMP VALUE 3.\n 05 GB PIC S9(2) COMP-5 VALUE -4.\n01 H REDEFINES G.\n 05 HA PIC X(2).\n01 X PIC X(2).\n";
        let mut s = String::new();
        for line in 0..60 {
            let [a, b, c, t, u] = [0; 5].map(|_| format!("N{}", r.below(8)));
            let rounded = r.one(&["", "", " ROUNDED"]);
            let digits = 1 + r.below(5);
            let scale = r.below(digits.min(3) + 1);
            let number = literal(r, digits, scale, true);
            let exact = r.one(&["2", "100", "-8", "0.5", "1.25", "1000", "1"]);
            let relation = r.one(&["<", "=", ">="]);
            let error = r.one(&["", "", " ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FINE'"]);
            let (statement, shown) = match r.below(18) {
                0 => (format!("DIVIDE {a} BY {b} GIVING {t}{rounded}{error} END-DIVIDE"), t),
                1 => (format!("DIVIDE {a} INTO {t}{rounded}{error} END-DIVIDE"), t),
                2 => (format!("DIVIDE {a} INTO {t}{rounded} {u}"), format!("{t} {u}")),
                3 => (format!("COMPUTE {t}{rounded} {u} = {a} * {b} / {c}"), format!("{t} {u}")),
                4 => (format!("COMPUTE {t}{rounded} = ({a} + {number}) / ({b} - {c}){error} END-COMPUTE"), t),
                5 => (format!("COMPUTE {t}{rounded} = {a} / {exact} * {b} - {c} * {number} / {exact}{error} END-COMPUTE"), t),
                6 => (format!("COMPUTE {t}{rounded} = {a} * {b} * {c} * {number}{error} END-COMPUTE"), t),
                7 => (format!("DIVIDE {a} BY {b} GIVING {t} REMAINDER {u}"), format!("{t} {u}")),
                8 => (format!("COMPUTE E{rounded} = {a} / {b}"), "E".into()),
                9 => (format!("COMPUTE F{rounded} = {a} * {b} / 7"), "F".into()),
                10 => (format!("IF {a} / {exact} {relation} {b} * {number} DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF"), a),
                11 => (format!("MULTIPLY {number} BY {t}{rounded}{error} END-MULTIPLY"), t),
                14 => (format!("COMPUTE {t}{rounded} = {a} / {b} * {c} + {number} / ({a} - {u}){error} END-COMPUTE"), t),
                15 => (format!("COMPUTE {t}{rounded} {u} = ({a} - {b} / 7) / ({c} / {exact} / {a})"), format!("{t} {u}")),
                16 => (format!("IF {c} NOT = 0 AND {a} / {c} * {c} {relation} {a} DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF"), a),
                17 => (format!("COMPUTE E{rounded} F = {a} / {b} / {c} * {number} - {b} / 3"), "E F".into()),
                12 => (format!("COMPUTE GA GB = {a} / {exact} MOVE HA TO X"), "GA GB".into()),
                _ => (format!("MOVE {number} TO {t} MOVE {a} TO GB MOVE HA TO X MOVE ZERO TO GA GB MOVE X TO HA"), format!("{t} GA GB")),
            };
            s += &format!("  {statement}\n  DISPLAY '{line}:' {shown}\n");
        }
        vec![source(&name, &data, &format!("{s}  STOP RUN."))]
    });
    check_groups_by("quotients", &groups, &[], Dialect::GnuCobol);
}

// -- strings ------------------------------------------------------------------

const PATTERNS: [&str; 10] = ["'a'", "'b'", "' '", "','", "'ab'", "'b '", "', '", "'aa'", "D1", "D2"];
const TEXTS: [&str; 6] = ["X0", "X1", "X2", "X3", "GA", "N1"];

/// STRING, UNSTRING, INSPECT and functions. The texts have few different
/// characters, so that there is often something to find.
#[test]
fn strings() {
    check("strings", |r, name| {
        let mut data = String::new();
        let any_text = |r: &mut Random, n: u64| -> String { (0..n).map(|_| r.one(&["a", "b", "c", " ", " ", ","])).collect() };
        for i in 0..4 {
            let size = 3 + r.below(14);
            let value = any_text(r, size);
            data += &format!("01 X{i} PIC X({size}) VALUE '{value}'.\n");
        }
        data += &format!("01 D1 PIC X VALUE '{}'.\n01 D2 PIC XX VALUE '{}'.\n", r.one(&["a", ",", " "]), r.one(&["a ", "bc", " a"]));
        data += "01 G.\n 05 GA PIC X(4) VALUE 'a,b'.\n 05 GB PIC X(5) VALUE SPACES.\n";
        data += "01 N1 PIC 9(3) VALUE 102.\n01 P PIC 9(3) VALUE 1.\n01 C1 PIC 9(5) VALUE 0.\n01 C2 PIC S9(5) COMP VALUE 0.\n01 C3 PIC 9(5) COMP-3 VALUE 0.\n";
        let mut s = String::new();
        for line in 0..60 {
            let x = format!("X{}", r.below(4));
            let region = |r: &mut Random| match r.below(4) {
                0 => format!(" BEFORE {}", r.one(&PATTERNS)),
                1 => format!(" AFTER INITIAL {}", r.one(&PATTERNS)),
                2 if r.below(2) == 0 => format!(" AFTER {} BEFORE {}", r.one(&PATTERNS), r.one(&PATTERNS)),
                _ => String::new(),
            };
            let overflow = r.one(&["", " ON OVERFLOW DISPLAY 'OVER'", " ON OVERFLOW DISPLAY 'OVER' NOT ON OVERFLOW DISPLAY 'ALL'"]);
            let statement = match r.below(9) {
                0 | 1 => {
                    // None of them is the target.
                    let others: Vec<&str> = TEXTS.iter().copied().filter(|t| *t != x).collect();
                    let items: String = (0..1 + r.below(3)).map(|_| {
                        let item = if r.below(3) == 0 { r.one(&PATTERNS) } else { r.one(&others) };
                        format!(" {item} DELIMITED BY {}", r.one(&["SIZE", "SIZE", "SPACE", "','", "'ab'", "D1"]))
                    }).collect();
                    let start = match r.below(4) {
                        0 => format!("MOVE {} TO P ", r.below(12)),
                        1 | 2 => format!("MOVE SPACES TO {x} "),
                        _ => String::new(),
                    };
                    let pointer = if start.starts_with("MOVE SPACES") || r.below(2) == 0 { "" } else { " POINTER P" };
                    format!("{start}STRING{items} INTO {x}{pointer}{overflow} END-STRING")
                }
                2 | 3 => {
                    let delimiters = (0..r.below(3))
                        .map(|_| format!("{}{}", r.one(&["", "ALL "]), r.one(&PATTERNS)))
                        .collect::<Vec<_>>();
                    let delimited = if delimiters.is_empty() { String::new() } else { format!(" DELIMITED BY {}", delimiters.join(" OR ")) };
                    let fields: String = (0..1 + r.below(3)).map(|_| {
                        let more = if delimiters.is_empty() { "" } else { r.one(&["", " DELIMITER D2", " COUNT C2", " DELIMITER IN D1 COUNT IN C1"]) };
                        format!(" {}{more}", r.one(&["X0", "X1", "GA", "GB", "G", "X2(2:2)"]))
                    }).collect();
                    let (start, pointer) = if r.below(2) == 0 { (format!("MOVE {} TO P ", r.below(10)), " POINTER P") } else { (String::new(), "") };
                    format!("{start}UNSTRING {x}{delimited} INTO{fields}{pointer}{}{overflow} END-UNSTRING", r.one(&["", " TALLYING C3"]))
                }
                4 => {
                    let one = |r: &mut Random| {
                        let what = match r.below(4) {
                            0 => "CHARACTERS".to_string(),
                            n => format!("{} {}", if n == 1 { "LEADING" } else { "ALL" }, r.one(&PATTERNS)),
                        };
                        format!(" {} FOR {what}{}", r.one(&["C1", "C2"]), region(r))
                    };
                    let all: String = (0..1 + r.below(3)).map(|_| one(r)).collect();
                    format!("{}INSPECT {x} TALLYING{all}", r.one(&["", "MOVE 0 TO C1 ", "MOVE 0 TO C2 "]))
                }
                5 => {
                    let one = |r: &mut Random| {
                        let (pattern, by) = if r.below(2) == 0 {
                            (r.one(&["'a'", "'b'", "' '", "D1"]), r.one(&["'c'", "' '", "'a'", "SPACE", "D1"]))
                        } else {
                            (r.one(&["'ab'", "'b '", "'  '", "D2"]), r.one(&["'  '", "'ba'", "', '", "SPACES", "D2"]))
                        };
                        match r.below(5) {
                            0 => format!(" CHARACTERS BY 'c'{}", region(r)),
                            n => format!(" {} {pattern} BY {by}{}", ["FIRST", "LEADING", "ALL", "ALL"][n as usize - 1], region(r)),
                        }
                    };
                    let all: String = (0..1 + r.below(3)).map(|_| one(r)).collect();
                    format!("INSPECT {} REPLACING{all}", r.one(&["X0", "X1", "GA", "G", "X3(2:2)"]))
                }
                6 => format!("INSPECT {x} CONVERTING {}{}", r.one(&["'ab' TO 'ba'", "' ,' TO ', '", "'abc' TO SPACES", "D2 TO 'ca'"]), region(r)),
                7 => {
                    let function = r.one(&["UPPER-CASE", "REVERSE", "TRIM", "LOWER-CASE"]);
                    let side = if function == "TRIM" { r.one(&["", " LEADING", " TRAILING"]) } else { "" };
                    let from = r.one(&TEXTS);
                    format!("DISPLAY FUNCTION {function}({from}{side}) '|' MOVE FUNCTION {function}({from}{side}) TO {x}")
                }
                _ => format!("COMPUTE C1 = FUNCTION LENGTH(FUNCTION TRIM({x})) + FUNCTION MOD(C1 7)"),
            };
            // Upper case is not in what the others look for.
            s += &format!("  {statement}\n  DISPLAY '{line}:' X0 '|' X1 '|' X2 '|' X3 '|' G '|' D1 D2 '|' P C1 C2 C3\n");
            if r.below(3) == 0 {
                let value = any_text(r, 16);
                s += &format!("  MOVE '{value}' TO {x}\n");
            }
        }
        source(&name, &data, &format!("{s}  STOP RUN."))
    });
}

// -- records ------------------------------------------------------------------

/// An item of a record.
struct Field {
    name: String,
    occurs: u64,
    /// None for characters, or else the digits, those after the point, and
    /// whether it has a sign.
    number: Option<(u64, u64, bool)>,
    /// It can have characters which are no number.
    has_digits: bool,
}

impl Field {
    /// How it is named in a record whose names start like this.
    fn of(&self, r: &mut Random, prefix: &str) -> String {
        let index = if self.occurs > 1 { format!("({})", 1 + r.below(self.occurs)) } else { String::new() };
        format!("{prefix}{}{index}", self.name)
    }

    fn value(&self, r: &mut Random) -> String {
        match self.number {
            Some((digits, scale, signed)) => literal(r, digits, scale, signed),
            None => r.one(&["'a'", "'B c'", "'xyz12'", "SPACES", "'7'"]).to_string(),
        }
    }
}

/// The description of an item, where `@` stands for the start of its name.
fn item(r: &mut Random, level: u32, name: String, times: &str, occurs: u64) -> (String, Field) {
    if r.below(4) == 0 {
        return (format!(" {level} @{name} PIC X({}){times}.\n", 1 + r.below(6)), Field { name, occurs, number: None, has_digits: false });
    }
    let usages = ["", "", "SIGN LEADING", "SIGN LEADING SEPARATE", "SIGN TRAILING SEPARATE", "COMP-3", "COMP-3", "COMP", "COMP-5"];
    let usage = r.one(&usages);
    let digits = if usage == "COMP-5" { 5 + r.below(5) } else { 1 + r.below(14) };
    let scale = if usage == "COMP-5" { 0 } else { r.below(digits).min(r.below(5)) };
    let signed = usage.starts_with("SIGN") || usage == "COMP-5" || r.below(2) == 0;
    let (sign, after) = (if signed { "S" } else { "" }, if scale > 0 { format!("V9({scale})") } else { String::new() });
    let text = format!(" {level} @{name} PIC {sign}9({}){after} {usage}{times}.\n", digits - scale);
    (text, Field { name, occurs, number: Some((digits, scale, signed)), has_digits: !["COMP", "COMP-5"].contains(&usage) })
}

fn layout(r: &mut Random) -> (String, Vec<Field>) {
    let (mut text, mut fields) = (String::new(), Vec::new());
    for i in 0..3 + r.below(5) {
        let occurs = if r.below(3) == 0 { 2 + r.below(3) } else { 1 };
        let times = if occurs > 1 { format!(" OCCURS {occurs} TIMES") } else { String::new() };
        let mut add = |(t, f): (String, Field)| {
            text += &t;
            fields.push(f);
        };
        if r.below(3) > 0 {
            add(item(r, 10, format!("I{i}"), &times, occurs));
            continue;
        }
        let many = 1 + r.below(3);
        let (first, one) = item(r, 15, format!("I{i}0"), "", occurs);
        add((format!(" 10 @G{i}{times}.\n{first}"), one));
        (1..many).for_each(|n| add(item(r, 15, format!("I{i}{n}"), "", occurs)));
    }
    (text, fields)
}

/// Records which are moved, given to another program, written and read.
#[test]
fn records() {
    check_both("records", &made(|r, name| with_records(r, name, false)));
}

/// The same with other descriptions of the records, so that all are areas.
#[test]
fn views() {
    check_both("views", &made(|r, name| with_records(r, name, true)));
}

fn with_records(r: &mut Random, name: String, has_views: bool) -> Vec<String> {
    let (text, fields) = layout(r);
    let record = |prefix: &str| {
        let chars = |name: &str, n: u32| format!("05 {name}-CHAR PIC X OCCURS {n} TIMES.\n");
        let more = match prefix {
            "A-" if has_views => format!("01 V-REC REDEFINES A-REC.\n{}", chars("V", 10)),
            "L-" if has_views => format!("01 W-REC REDEFINES L-REC.\n{}", chars("W", 1)),
            "F-" if has_views => format!("01 G-REC.\n{}", chars("G", 10)),
            _ => String::new(),
        };
        format!("01 {prefix}REC.\n{}{more}", text.replace('@', prefix))
    };
    // The numbers of all have a value.
    let display = |prefix: &str| {
        let one = |f: &Field| (1..=f.occurs).map(|i| {
            let index = if f.occurs > 1 { format!("({i})") } else { String::new() };
            let item = format!("{prefix}{}{index}", f.name);
            format!(" DISPLAY '{}{i}:' {item} '|'\n", f.name)
        }).collect::<String>();
        fields.iter().map(one).collect::<String>()
    };
    let change = |r: &mut Random, prefix: &str| {
        let f = &fields[r.below(fields.len() as u64) as usize];
        let to = f.of(r, prefix);
        if f.number.is_some() && r.below(3) == 0 { format!("ADD 1 TO {to}") } else { format!("MOVE {} TO {to}", f.value(r)) }
    };
    let mut s = "INITIALIZE A-REC B-REC. OPEN OUTPUT F.\n".to_string();
    for _ in 0..12 {
        (0..3).for_each(|_| s += &format!("{}.\n", change(r, "A-")));
        let f = &fields[r.below(fields.len() as u64) as usize];
        if has_views && f.has_digits {
            let (item, i, c) = (f.of(r, "A-"), 1 + r.below(10), r.one(&["'5'", "'A'", "SPACE", "LOW-VALUE", "'-'", "HIGH-VALUE"]));
            s += &format!("MOVE A-REC TO B-REC. MOVE {c} TO V-CHAR({i}). IF {item} NUMERIC DISPLAY 'NUMERIC' ELSE DISPLAY 'NOT' END-IF.\n");
            s += &format!("IF V-CHAR({}) ALPHABETIC DISPLAY 'LETTER'. MOVE B-REC TO A-REC.\n", 1 + r.below(10));
        }
        let more = match r.below(6) {
            0 => "MOVE A-REC TO B-REC.".into(),
            1 => "CALL 'SUB' USING A-REC N. DISPLAY N.".into(),
            2 => "CALL 'SUB' USING B-REC N. DISPLAY N.".into(),
            3 => "IF A-REC = B-REC DISPLAY 'SAME' ELSE DISPLAY 'OTHER' END-IF.".into(),
            4 => "MOVE B-REC TO A-REC. PERFORM SHOW-A.".into(),
            _ => format!("{}.", change(r, "B-")),
        };
        s += &format!("{more}\nWRITE F-REC FROM A-REC.\n");
    }
    let read = if has_views { "READ F AT END MOVE 1 TO EOF NOT AT END MOVE F-REC TO B-REC IF G-CHAR(1) = 'A' DISPLAY 'A' END-IF" } else { "READ F INTO B-REC AT END MOVE 1 TO EOF NOT AT END" };
    s += &format!("CLOSE F. OPEN INPUT F. PERFORM UNTIL EOF = 1 {read} PERFORM SHOW-B END-READ END-PERFORM. CLOSE F. STOP RUN.\n");
    s += &format!("SHOW-A.\n{} CONTINUE.\nSHOW-B.\n{} CONTINUE.\n", display("A-"), display("B-"));
    let data = format!("{}{}01 N PIC 9(3) VALUE 0.\n01 EOF PIC 9 VALUE 0.", record("A-"), record("B-"));
    let files = format!(
        "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '@/{name}.dat'.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n{}WORKING-STORAGE",
        record("F-"),
    );
    let main = source(&name, &data, &s).replace("DATA DIVISION.\nWORKING-STORAGE", &files).replace("'SUB'", &format!("'SUB{name}'"));
    let changes: String = (0..3).map(|_| format!("{}.\n", change(r, "L-"))).collect();
    let sub = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB{name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nLINKAGE SECTION.\n{}01 M PIC 9(3).\n\
         PROCEDURE DIVISION USING L-REC M.\n{}{}ADD 1 TO M.\n{changes}GOBACK.\n",
        record("L-"),
        if has_views { "IF W-CHAR(1) NUMERIC DISPLAY 'W'.\n" } else { "" },
        display("L-"),
    );
    vec![main, sub]
}

/// Groups whose length depends on an item, in them or outside of them.
#[test]
fn varying() {
    check("varying", |r, name| {
        let (is_inside, max) = (r.below(2) == 0, 2 + r.below(4));
        let count = if is_inside { " 05 N PIC 9 VALUE 1.\n" } else { "" };
        let outside = if is_inside { "" } else { "01 N PIC 9 VALUE 1.\n" };
        // Only text, as spaces are put into it.
        let more = if r.below(2) == 0 { format!("   15 T PIC X({}) VALUE 'tu'.\n", 2 + r.below(3)) } else { String::new() };
        let record = format!(
            "{outside}01 G.\n 05 FILLER PIC X(2) VALUE 'ab'.\n{count} 05 H.\n  10 E OCCURS 0 TO {max} TIMES DEPENDING ON N.\n{more}   15 F PIC X.\n01 X PIC X(30).\n01 Y PIC X(4)."
        );
        // Sometimes it is an area.
        let view = if r.below(3) == 0 { " 01 V REDEFINES G.\n 05 V1 PIC X(3).\n" } else { "" };
        let record = record.replace("01 X PIC", &format!("{view}01 X PIC"));
        let mut s = format!("MOVE {max} TO N. INITIALIZE X Y. PERFORM VARYING N FROM 1 BY 1 UNTIL N > {max} INITIALIZE E(N) END-PERFORM. MOVE 1 TO N.\n");
        for _ in 0..24 {
            let group = r.one(&["H", "H", "G"]);
            let start = 1 + r.below(max);
            let part = r.one(&["(@:1)", "(@:)", "(1:N)", "(N:)", "(N:1)"]).replace('@', &start.to_string());
            s += &match r.below(13) {
                7 => format!("INITIALIZE {group}"),
                8 => format!("MOVE {} TO {group}", r.one(&["ALL 'x'", "ALL 'xyz'", "ALL '1'"])),
                9 => format!("IF N NOT < {start} MOVE {} TO H{part}", r.one(&["SPACES", "X", "'pqr'", "ALL 'm'", "ALL 'mn'"])),
                10 => format!("IF N NOT < {start} MOVE {group}{part} TO X DISPLAY X {group}{part} '|' MOVE SPACES TO X"),
                11 => format!("IF N NOT < {start} IF {group}{part} = {} DISPLAY 'SAME' ELSE DISPLAY 'OTHER'", r.one(&["X", "SPACES", "'x'"])),
                12 => format!("INSPECT H {}", r.one(&["REPLACING ALL 'x' BY 'y'", "REPLACING ALL ' ' BY '1'", "CONVERTING 'xpt' TO 'ABC'"])),
                0 | 1 => format!("MOVE {} TO N", r.below(max + 1)),
                2 => format!("MOVE '{}' TO F({})", r.one(&["p", "q", " "]), 1 + r.below(max)),
                3 => format!("MOVE {} TO H", r.one(&["SPACES", "X", "'  1'"])),
                4 => format!("IF {group} = {} DISPLAY 'SAME' ELSE DISPLAY 'OTHER' END-IF", r.one(&["X", "SPACES", "'ab'"])),
                5 => format!("MOVE {group} TO Y DISPLAY Y '|'"),
                _ => format!("STRING {group} DELIMITED BY SIZE '!' DELIMITED BY SIZE INTO X END-STRING DISPLAY X MOVE SPACES TO X"),
            };
            s += ".\nDISPLAY G '|'.\n";
        }
        source(&name, &record, &s)
    });
}

// -- programs in others ---------------------------------------------------------

/// What a program can use: its own data, parameters, and what is GLOBAL.
#[derive(Clone, Default)]
struct Scope {
    numbers: Vec<String>,
    /// Texts of 4 characters.
    texts: Vec<String>,
    /// Texts of 2 characters.
    short: Vec<String>,
    /// How to call other programs: with a number, or with all three.
    calls: Vec<(String, bool)>,
}

impl Scope {
    fn any(&self, r: &mut Random, of: fn(&Scope) -> &Vec<String>) -> String {
        let all = of(self);
        all[r.below(all.len() as u64) as usize].clone()
    }

    fn statement(&self, r: &mut Random) -> String {
        let (n, t, s) = (self.any(r, |s| &s.numbers), self.any(r, |s| &s.texts), self.any(r, |s| &s.short));
        match r.below(12) {
            0 => format!("ADD {} TO {n}", 1 + r.below(9)),
            1 => format!("ADD {} TO {n}", self.any(r, |s| &s.numbers)),
            2 => format!("MOVE {n} TO {}", self.any(r, |s| &s.numbers)),
            3 => format!("MOVE '{}' TO {t}", r.one(&["abcd", "x", "pq r", " yz"])),
            4 => format!("MOVE {s} TO {t}"),
            5 => format!("MOVE '{}' TO {s}", r.one(&["12", "", "k", " m"]).replace("''", "' '")).replace("MOVE '' ", "MOVE SPACES "),
            6 => format!("IF {n} > {} DISPLAY 'MORE' ELSE DISPLAY 'LESS' {t} '|' END-IF", self.any(r, |s| &s.numbers)),
            7 => format!("PERFORM VARYING {n} FROM 1 BY 1 UNTIL {n} > 3 DISPLAY {t} '|' {} END-PERFORM", self.any(r, |s| &s.numbers)),
            _ if self.calls.is_empty() => format!("DISPLAY {n} {t} {s} '|'"),
            _ => {
                let (name, has_all) = &self.calls[r.below(self.calls.len() as u64) as usize];
                let mut by = || r.one(&["", "", "", "BY CONTENT "]);
                let (a, b, c) = (by(), by(), by());
                match has_all {
                    true => format!("CALL '{name}' USING {a} {n} BY REFERENCE {b} {t} BY REFERENCE {c} {s} {}", self.any(r, |s| &s.numbers)),
                    false => format!("CALL '{name}' USING {a} {n}"),
                }
                .replace("BY REFERENCE BY CONTENT", "BY CONTENT")
            }
        }
    }

    fn statements(&self, r: &mut Random, count: u64) -> String {
        let show = |all: &[String]| all.iter().map(|x| format!(" DISPLAY '{}:' {x} '|'\n", x.replace(' ', ""))).collect::<String>();
        let all: String = (0..count).map(|_| format!(" {}.\n", self.statement(r))).collect();
        format!("{all}{}{}{}", show(&self.numbers), show(&self.texts), show(&self.short))
    }

    fn with(&self, letter: char, calls: &[(&str, bool)]) -> Scope {
        let mut out = self.clone();
        out.numbers.extend([format!("{letter}-N"), format!("{letter}-M"), format!("{letter}-T(2)")]);
        out.texts.push(format!("{letter}-X"));
        out.short.push(format!("{letter}-Y"));
        out.calls = calls.iter().map(|(n, a)| (n.to_string(), *a)).collect();
        out
    }
}

/// Programs in others, which call each other with items of which some are
/// GLOBAL or passed twice.
#[test]
fn nested() {
    let groups = made(|r, name| {
        let program = |name: &str, more: &str, data: &str, s: &str, inside: &str| {
            format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}{more}.\nDATA DIVISION.\n{data}\n{s} GOBACK.\n{inside}END PROGRAM {name}.\n")
        };
        let own = |r: &mut Random, letter: char| {
            let is_global = if r.below(2) == 0 { " GLOBAL" } else { "" };
            let text = format!(
                "WORKING-STORAGE SECTION.\n01 {letter}-N PIC 9(3){is_global} VALUE {}.\n01 {letter}-G{is_global}.\n 05 {letter}-M PIC 9(3) VALUE 4.\n 05 {letter}-T PIC 9(3) OCCURS 3 TIMES VALUE 2.\n 05 {letter}-X PIC X(4) VALUE 'wxyz'.\n\
                 01 {letter}-R{is_global} REDEFINES {letter}-G.\n 05 FILLER PIC X(12).\n 05 {letter}-Z PIC X(2).\n 05 {letter}-Y PIC X(2).\n",
                r.below(99)
            );
            (text, !is_global.is_empty())
        };
        let using = "LINKAGE SECTION.\n01 P1 PIC 9(3).\n01 P2 PIC X(4).\n01 P3 PIC X(2).\n01 P4 PIC 9(3).\nPROCEDURE DIVISION USING P1 P2 P3 P4.\n";
        let with_parameters = |mut s: Scope| {
            s.numbers.extend(["P1".to_string(), "P4".to_string()]);
            s.texts.push("P2".into());
            s.short.push("P3".into());
            s
        };
        let names = ["", "A", "B", "C", "D"].map(|n| format!("{name}{n}"));
        let [_, a, b, c, d] = [0, 1, 2, 3, 4].map(|i| names[i].as_str());
        let (main_data, is_global) = own(r, 'M');
        let outer = if is_global { Scope::default().with('M', &[]) } else { Scope::default() };
        let main = Scope::default().with('M', &[(a, true), (b, true), (c, false)]).statements(r, 8);
        // A is in the first one, and C in A.
        let (data, is_global) = own(r, 'A');
        let in_a = outer.with('A', &[(b, true), (c, false), (d, true)]);
        let in_a_text = with_parameters(in_a.clone()).statements(r, 6);
        let seen = if is_global { &in_a } else { &outer };
        let (d_data, _) = own(r, 'D');
        let in_d = with_parameters(seen.with('D', &[(b, true), (c, false)])).statements(r, 4);
        let d_text = program(d, "", &format!("{d_data}{using}"), &in_d, "");
        let a_text = program(a, "", &format!("{data}{using}"), &in_a_text, &d_text);
        let (b_data, _) = own(r, 'B');
        let in_b = with_parameters(outer.with('B', &[(c, false)])).statements(r, 4);
        let is_initial = r.one(&[" COMMON", " COMMON INITIAL"]);
        let b_text = program(b, is_initial, &format!("{b_data}{using}"), &in_b, "");
        // One outside of them.
        let c_text = program(c, "", "WORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\nLINKAGE SECTION.\n01 P PIC 9(3).\nPROCEDURE DIVISION USING P.\n", "ADD 1 TO K P. DISPLAY 'C' K P.", "");
        vec![program(&name, "", &format!("{main_data}PROCEDURE DIVISION.\n"), &main, &format!("{a_text}{b_text}")), c_text]
    });
    check_both("nested-random", &groups);
}

// -- files with keys ----------------------------------------------------------

/// Statements in any order for a file with keys, and a SORT of what is there.
#[test]
fn keyed() {
    check("keyed", |r, name| {
        let is_indexed = r.below(3) > 0;
        let status = if r.below(2) == 0 { " STATUS FS" } else { "" };
        let organization = match is_indexed {
            true => format!("INDEXED ACCESS DYNAMIC RECORD KEY K ALTERNATE RECORD KEY A{}", r.one(&["", " WITH DUPLICATES"])),
            false => "RELATIVE ACCESS DYNAMIC RELATIVE KEY N".into(),
        };
        let select = format!("SELECT F ASSIGN TO '@/{name}.dat' ORGANIZATION {organization}{status}.\nSELECT G ASSIGN TO '@/{name}.out'.\nSELECT W ASSIGN TO 'W'.");
        let record = |p: &str| format!("01 {p}R.\n 05 {p}K PIC X(2).\n 05 {p}A PIC X.\n 05 {p}V PIC S9(3){}.\n", if is_indexed { " COMP-3" } else { "" });
        let fields = record("").replace("01 R", "01 F-REC");
        let files = format!("FD F.\n{fields}FD G.\n01 G-REC PIC X({}).\nSD W.\n{}", if is_indexed { 5 } else { 6 }, record("W-"));
        let mut s = "MAIN SECTION.\nOPEN OUTPUT F.\nCLOSE F.\nOPEN I-O F.\n".to_string();
        for _ in 0..14 + r.below(10) {
            let key = format!("MOVE '{}{}' TO K MOVE {} TO N", r.one(&["A", "B"]), r.below(4), 1 + r.below(6));
            let keys = if is_indexed { r.one(&["K", "A"]) } else { "N" };
            let invalid = "INVALID KEY DISPLAY 'NO' NOT INVALID KEY DISPLAY 'YES'";
            let new = format!("MOVE '{}' TO A MOVE {} TO V", r.one(&["x", "y", "z"]), literal(r, 3, 0, true));
            s += &match r.below(12) {
                0..=3 => format!("{key} {new} WRITE F-REC {invalid} END-WRITE"),
                4 => format!("{key} {new} REWRITE F-REC {invalid} END-REWRITE"),
                5 => format!("{key} DELETE F {invalid} END-DELETE"),
                6 => format!("{key} READ F {invalid} END-READ"),
                7 if is_indexed => format!("{new} READ F KEY A {invalid} END-READ"),
                7 => format!("{key} READ F INTO W-R {invalid} END-READ DISPLAY W-K"),
                8 | 9 => format!("{key} {new} START F KEY {} {keys} {invalid} END-START", r.one(&["=", ">", "NOT <", "<", "<="])),
                // After a START or READ which found nothing, this is an error.
                10 if status.is_empty() => "MOVE LOW-VALUES TO K MOVE 1 TO N START F KEY NOT < ".to_string() + if is_indexed { "K" } else { "N" } + " INVALID KEY DISPLAY 'EMPTY' NOT INVALID KEY READ F NEXT AT END DISPLAY 'END' END-READ END-START",
                _ if status.is_empty() => "DISPLAY '-'".into(),
                _ => "READ F NEXT AT END DISPLAY 'END' NOT AT END DISPLAY 'NEXT' END-READ".into(),
            };
            s += &format!(".\nDISPLAY K A V N{}.\n", if status.is_empty() { "" } else { " FS" });
        }
        let order = r.one(&["ASCENDING W-V", "DESCENDING W-V ASCENDING W-K", "ASCENDING W-A", "DESCENDING W-A W-V"]);
        s += &match r.below(3) {
            0 => format!("CLOSE F. SORT W {order} USING F GIVING G. STOP RUN.\n"),
            1 => format!("CLOSE F. SORT W {order} USING F OUTPUT PROCEDURE TAKE. STOP RUN.\n"),
            _ => format!("CLOSE F. OPEN INPUT F. SORT W {order} INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE. STOP RUN.\n"),
        };
        s += "GIVE SECTION.\nG1. READ F NEXT AT END GO TO G2. IF V NOT = 0 RELEASE W-R FROM F-REC. GO TO G1.\nG2. EXIT.\n\
              TAKE SECTION.\nT1. RETURN W AT END GO TO T2. DISPLAY W-K W-A W-V. GO TO T1.\nT2. EXIT.\n";
        let fill = "01 FS PIC XX VALUE SPACES.\n01 N PIC 9 VALUE 1.";
        with_files(&name, &select, &files, fill, &s.replace("OPEN OUTPUT F.", "INITIALIZE F-REC W-R. OPEN OUTPUT F."))
    });
}

/// Records whose length an item says, or the one which is named, and SORT of
/// them.
#[test]
fn lengths() {
    check("lengths", |r, name| {
        let organization = r.one(&["", "", " ORGANIZATION LINE SEQUENTIAL", " ORGANIZATION RELATIVE", " ORGANIZATION INDEXED RECORD KEY S1"]);
        let result = r.one(&["", "", " ORGANIZATION LINE SEQUENTIAL", " ORGANIZATION RELATIVE"]);
        let select = format!("SELECT F ASSIGN TO '@/{name}.dat'{organization} STATUS FS.\nSELECT G ASSIGN TO '@/{name}.out'{result}.\nSELECT W ASSIGN TO 'W'.");
        let from = 2 + r.below(2);
        let more = r.one(&["", "01 S3 PIC X(6).\n"]);
        let others = r.one(&["", "01 G2 PIC X(4).\n", "01 G2 PIC X(7).\n"]);
        let shortest = if others.contains("(4)") { 4 } else { 3 + r.below(2) };
        let files = format!(
            "FD F RECORD VARYING FROM {from} TO 10 DEPENDING ON L.\n01 R PIC X(10).\n01 S.\n 05 S1 PIC X(2).\n 05 S2 PIC X(3).\n{more}FD G.\n01 G1 PIC X(10).\n{others}\
             SD W.\n01 W1.\n 05 WK PIC X(2).\n 05 WA PIC X({}).\n01 W2 PIC X(10).\n",
            shortest - 2
        );
        let mut s = "MAIN SECTION.\nM1. MOVE SPACES TO R. MOVE 4 TO L. OPEN OUTPUT F.\n".to_string();
        for i in 0..6 + r.below(6) {
            let start = format!("{}{i}", r.one(&["a", "b"]));
            s += &match r.below(5) {
                0 => format!("MOVE '{start}{}' TO R", r.one(&["cdefghij", "x", "", "  yy  zz"])),
                1 => format!("MOVE '{start}' TO S1 MOVE 'uvw' TO S2"),
                2 => "MOVE SPACES TO S2".into(),
                _ => format!("MOVE {} TO L", if r.below(6) == 0 { r.below(13) } else { from + r.below(11 - from) }),
            };
            s += ".\n";
            s += &match r.below(4) {
                0 => format!("MOVE '{start}' TO S1 WRITE S"),
                1 => format!("WRITE R FROM '{start}klmno'"),
                _ => format!("MOVE '{start}' TO S1 WRITE R"),
            };
            s += ". DISPLAY FS R L.\n";
        }
        s += "CLOSE F.\n";
        if organization.is_empty() || organization.contains("RELATIVE") {
            let change = if r.below(2) == 0 { "MOVE 3 TO L" } else { "MOVE 'zz' TO S2" };
            s += &format!("OPEN I-O F. READ F. DISPLAY FS L R. {change}. REWRITE R. DISPLAY FS. READ F AT END DISPLAY 'END' NOT AT END DISPLAY L S. CLOSE F.\n");
        }
        s += "OPEN INPUT F. PERFORM UNTIL FS = '10' READ F INTO X AT END DISPLAY 'END' L NOT AT END DISPLAY FS L R '|' X '|' S2 '|' END-READ END-PERFORM. CLOSE F.\n";
        let order = r.one(&["ASCENDING WK", "DESCENDING WK", "ASCENDING WA DESCENDING WK"]);
        s += &match r.below(4) {
            0 => format!("SORT W {order} USING F GIVING G.\n"),
            1 => format!("SORT W {order} USING F OUTPUT PROCEDURE TAKE.\n"),
            2 => format!("SORT W {order} INPUT PROCEDURE GIVE GIVING G.\n"),
            _ => format!("SORT W {order} INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE.\n"),
        };
        s += "DISPLAY 'SORTED'. STOP RUN.\nGIVE SECTION.\nG1.\n";
        for i in 0..3 + r.below(4) {
            let start = format!("{}{i}", r.one(&["p", "q"]));
            s += &match r.below(4) {
                0 => format!("RELEASE W1 FROM '{start}'"),
                1 => format!("RELEASE W2 FROM '{start}345  89'"),
                2 => format!("MOVE '{start}' TO WK MOVE 'stu' TO WA RELEASE W1"),
                _ => format!("MOVE '{start}xyz' TO W2 RELEASE W2"),
            };
            s += ".\n";
        }
        s += "TAKE SECTION.\nT1. RETURN W INTO X AT END GO TO T2. DISPLAY WK '|' W2 '|' X. GO TO T1.\nT2. EXIT.\n";
        with_files(&name, &select, &files, "01 FS PIC XX VALUE SPACES.\n01 L PIC 9(4) COMP VALUE 4.\n01 X PIC X(12) VALUE SPACES.", &s)
    });
}

// -- control ------------------------------------------------------------------

struct Control<'r> {
    r: &'r mut Random,
    /// How many paragraphs there are.
    count: u64,
    /// The inline PERFORMs we are in.
    loops: u32,
    shown: u32,
}

impl Control<'_> {
    fn paragraph(&mut self) -> String {
        format!("P{}", self.r.below(self.count))
    }

    fn condition(&mut self) -> String {
        let n = self.r.below(5);
        let item = self.r.one(&["I", "J", "A", "C"]);
        match self.r.below(5) {
            0 => format!("{item} > {n} AND C < 40"),
            1 => "ODD".into(),
            2 => format!("NOT ODD OR {item} = {n}"),
            _ => format!("{item} {} {n}", self.r.one(&["=", "<", ">", "NOT ="])),
        }
    }

    fn statements(&mut self, depth: u32) -> String {
        (0..1 + self.r.below(3)).map(|_| self.statement(depth) + "\n").collect()
    }

    fn statement(&mut self, depth: u32) -> String {
        self.shown += 1;
        let show = format!("DISPLAY '{}:' I J A", self.shown);
        let limit = "ADD 1 TO C IF C > 60 DISPLAY 'LIMIT' STOP RUN END-IF";
        let kind = if depth == 0 { self.r.below(9) } else { self.r.below(17) };
        match kind {
            0 | 1 => show,
            2 => format!("ADD {} TO A", 1 + self.r.below(3)),
            3 => format!("PERFORM {}", self.paragraph()),
            4 => {
                let (a, b) = (self.r.below(self.count), self.r.below(self.count));
                format!("PERFORM P{} THRU P{}", a.min(b), a.max(b))
            }
            5 => format!("IF {} GO TO {} END-IF", self.condition(), self.paragraph()),
            6 if self.loops > 0 => format!("IF {} {} END-IF", self.condition(), self.r.one(&["EXIT PERFORM", "EXIT PERFORM CYCLE"])),
            6 => format!("IF {} EXIT PARAGRAPH END-IF", self.condition()),
            7 => format!("IF {} NEXT SENTENCE END-IF", self.condition()),
            8 => format!("PERFORM {} {} TIMES", self.paragraph(), 1 + self.r.below(2)),
            9 | 10 => {
                let (c, yes) = (self.condition(), self.statements(depth - 1));
                if self.r.below(2) == 0 {
                    format!("IF {c} {yes} END-IF")
                } else {
                    format!("IF {c} {yes} ELSE {} END-IF", self.statements(depth - 1))
                }
            }
            11 => {
                let (one, two, other) = (self.statements(depth - 1), self.statements(depth - 1), self.statements(depth - 1));
                match self.r.below(2) {
                    0 => format!("EVALUATE A WHEN 1 WHEN 3 {one} WHEN 4 {two} WHEN OTHER {other} END-EVALUATE"),
                    _ => format!("EVALUATE TRUE WHEN ODD {one} WHEN A > 4 AND J < 3 {two} END-EVALUATE"),
                }
            }
            12 => {
                let targets: Vec<String> = (0..2 + self.r.below(2)).map(|_| self.paragraph()).collect();
                format!("GO TO {} DEPENDING ON {}", targets.join(" "), self.r.one(&["I", "J", "A"]))
            }
            _ => {
                self.loops += 1;
                let body = format!("{limit} {}", self.statements(depth - 1));
                self.loops -= 1;
                let (a, b) = if self.r.below(2) == 0 { ("I", "J") } else { ("J", "I") };
                let n = 1 + self.r.below(4);
                let phrase = match self.r.below(6) {
                    0 => format!("{n} TIMES"),
                    1 => format!("WITH TEST AFTER UNTIL A > {n}"),
                    2 => format!("UNTIL A > {n}"),
                    3 => format!("VARYING {a} FROM 1 BY 1 UNTIL {a} > {n} AFTER {b} FROM {a} BY 1 UNTIL {b} > 2"),
                    _ => format!("VARYING {a} FROM {} BY {} UNTIL {a} > {n}", self.r.one(&["0", "1", b]), 1 + self.r.below(2)),
                };
                format!("PERFORM {phrase} {body} END-PERFORM")
            }
        }
    }
}

#[test]
fn control() {
    check("control", |r, name| {
        let data = "01 I PIC 9 VALUE 0.\n01 J PIC 9 VALUE 0.\n01 A PIC 99 VALUE 0.\n 88 ODD VALUES 1 3 5 7 9 11 13 15.\n01 C PIC 9(3) VALUE 0.";
        let count = 2 + r.below(6);
        let has_sections = r.below(3) == 0;
        let mut s = Control { r, count, loops: 0, shown: 0 };
        let mut text = if s.r.below(3) == 0 { s.statements(1).replace("EXIT PARAGRAPH", "NEXT SENTENCE") + ".\n" } else { String::new() };
        for p in 0..count {
            if has_sections && (p == 0 || s.r.below(3) == 0) {
                text += &format!("S{p} SECTION.\n");
            }
            text += &format!("P{p}.\n");
            // Often there is nothing in the paragraph at the end of a range.
            if s.r.below(5) == 0 {
                text += "EXIT.\n";
                continue;
            }
            text += &format!("ADD 1 TO C IF C > 60 DISPLAY 'LIMIT' STOP RUN END-IF DISPLAY 'P{p}'.\n");
            for _ in 0..1 + s.r.below(3) {
                text += &format!("{}.\n", s.statements(2));
            }
            if s.r.below(4) == 0 {
                let end = match s.r.below(3) {
                    0 => format!("GO TO {}.\n", s.paragraph()),
                    _ => "STOP RUN.\n".into(),
                };
                text += &end;
            }
        }
        source(&name, data, &text)
    });
}
