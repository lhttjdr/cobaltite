//! Executes random programs, with arithmetic, with strings and with SEARCH in
//! turn, and compares what they display with what they do when compiled by GnuCOBOL:
//!
//!     cargo run --release -p cobaltite-interp --example fuzz_cobc -- <cobc> <work folder> [programs] [seed] [GC]
//!
//! With `GC` by the rules of GnuCOBOL, and otherwise by those of IBM.
//!
//! Besides the values it compares the bytes of the items. For IBM it leaves out
//! where the two are meant to differ: the precision of quotients within
//! expressions, how COMP-5 is displayed, COMP-5 items of a single byte, and
//! INSPECT with several phrases, which GnuCOBOL takes one after the other. What
//! SEARCH has after VARYING starts with the value of the index for IBM.
//!
//! For both it leaves out slashes among suppressed zeros, and what looks like
//! mistakes of GnuCOBOL, which are not followed. It keeps the sign of unsigned
//! COMP-3 items when they are moved, the sign of zeros which were negative
//! numbers, and whatever is in the half byte which COMP-3 items with an even
//! number of digits do not use. It cuts off the wrong end of numbers for
//! JUSTIFIED items. It takes 0.7 to be less than -103.9, and unsigned COMP-5
//! items of 8 bytes to be less than negative numbers. INSPECT TALLYING can count
//! one too many, or one too few, if a phrase follows LEADING.
//!
//! One more is not left out, as it is rare: -10156.00 in a PIC +(4)9.99 is
//! -0156.00, as the digit which is lost ends the suppression of zeros.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (x ^ (x >> 31)) % n
    }

    fn one<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len() as u64) as usize]
    }
}

struct Number {
    digits: u64,
    scale: u64,
    usage: &'static str,
}

const NUMBERS: usize = 14;
const TEXTS: usize = 4;
/// Pictures, and how many digits they have before the decimal point.
const EDITED: [(&str, u64); 14] = [
    ("ZZZ9", 4), ("-(5)9", 5), ("+(4)9.99", 4), ("$$,$$9.99", 4), ("ZZ,ZZ9.99CR", 5), ("***,**9.9-", 6), ("Z(5)", 5),
    ("9(3).99", 3), ("ZZ.99DB", 2), ("+++,+++", 5), ("$ZZ,ZZZ.ZZ", 5), ("**.**", 2), ("9B9B9", 3), ("-9(4)", 4),
];

fn number(r: &mut Random, digits: u64, scale: u64, signed: bool) -> String {
    let used = 1 + r.below(digits);
    let mut text: String = (0..digits).map(|i| if i < digits - used { '0' } else { (b'0' + r.below(10) as u8) as char }).collect();
    if scale > 0 {
        text.insert(text.len() - scale as usize, '.');
        if text.starts_with('.') {
            text.insert(0, '0');
        }
    }
    if signed && r.below(2) == 0 { format!("-{text}") } else { text }
}

fn program(r: &mut Random, gnucobol: bool) -> String {
    let mut s = String::from("IDENTIFICATION DIVISION.\nPROGRAM-ID. FUZZ.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n");
    let mut numbers = Vec::new();
    for i in 0..NUMBERS {
        let usage = *r.one(&[
            "", "", "SIGN LEADING", "SIGN LEADING SEPARATE", "SIGN TRAILING SEPARATE", "COMP-3", "COMP-3", "COMP", "COMP", "COMP-5",
        ]);
        let digits = match usage {
            "COMP-5" if gnucobol => 1 + r.below(18),
            "COMP-5" => 3 + r.below(7),
            "COMP-3" => 1 + 2 * r.below(7),
            _ => 1 + r.below(14),
        };
        let scale = if r.below(2) == 0 { 0 } else { r.below(digits + 1).min(6) };
        let is_large = usage == "COMP-5" && digits > 9;
        let signed = usage.starts_with("SIGN") || usage == "COMP-3" || is_large || r.below(3) > 0;
        let n = Number { digits, scale, usage };
        let mut picture = String::from(if signed { "S" } else { "" });
        if digits > scale {
            picture += &format!("9({})", digits - scale);
        }
        if scale > 0 {
            picture += &format!("V9({scale})");
        }
        let value = number(r, digits, scale, signed);
        // GnuCOBOL has rules for those without.
        let value = if gnucobol && r.below(4) == 0 { String::new() } else { format!(" VALUE {value}") };
        s += &format!("01 G{i}.\n  05 N{i} PIC {picture} {}{value}.\n", n.usage);
        numbers.push(n);
    }
    for i in 0..TEXTS {
        let just = if i == 3 { " JUSTIFIED RIGHT" } else { "" };
        s += &format!("01 X{i} PIC X({}){just}.\n", 1 + r.below(12));
    }
    for (i, (e, _)) in EDITED.iter().enumerate() {
        s += &format!("01 E{i} PIC {e}.\n");
    }
    s += "PROCEDURE DIVISION.\nMAIN-PARA.\n";
    for i in 0..TEXTS {
        s += &format!("  MOVE SPACES TO X{i}\n");
    }
    for line in 0..120 {
        let mut any = || r.below(NUMBERS as u64) as usize;
        let (a, b, c, t) = (any(), any(), any(), any());
        let rounded = if r.below(2) == 0 { " ROUNDED" } else { "" };
        let literal = {
            let digits = 1 + r.below(6);
            let scale = r.below(digits.min(3) + 1);
            number(r, digits, scale, true)
        };
        // Both do the same if digits are lost, or do not store it at all.
        let error = if r.below(2) == 0 { " ON SIZE ERROR DISPLAY \"SIZE\"" } else { "" };
        let relation = *r.one(&["<", "<=", "=", ">", ">=", "NOT ="]);
        let (statement, shown) = match r.below(if gnucobol { 18 } else { 14 }) {
            14 | 15 => {
                let [e, f, g] = [0; 3].map(|_| r.below(NUMBERS as u64));
                let expression = r.one(&[
                    "Na / Nb * Nc", "Na / (Nb / Nc)", "(Na - Nb) / Nc + Ne", "Na * Nb * Nc / Ne", "Na / Nb / Nc / Ne * Nf * Ng",
                    "(Na / Nb - Nc) * (Ne + Nf / Ng)", "- Na ** 3 / Nb", "L / Na * Nb - L",
                ]);
                let mut e = expression.replace('e', &e.to_string()).replace('f', &f.to_string()).replace('g', &g.to_string());
                e = e.replace('a', &a.to_string()).replace('b', &b.to_string()).replace('c', &c.to_string()).replace('L', &literal);
                (format!("COMPUTE N{t}{rounded} = {e}{error} END-COMPUTE"), format!("G{t}"))
            }
            16 => {
                let e = format!("Na / Nb {relation} Nc * {literal}").replace('a', &a.to_string());
                let e = e.replace('b', &b.to_string()).replace('c', &c.to_string());
                (format!("IF N{b} NOT = 0 IF {e} DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF END-IF"), format!("G{t}"))
            }
            17 => {
                let u = (t + 1 + r.below(NUMBERS as u64 - 1) as usize) % NUMBERS;
                (format!("DIVIDE N{a} BY N{b} GIVING N{u}{rounded} REMAINDER N{t}{error} END-DIVIDE"), format!("G{t}"))
            }
            0 | 1 => (format!("MOVE N{a} TO N{t}"), format!("G{t}")),
            2 => (format!("MOVE {literal} TO N{t}"), format!("G{t}")),
            3 | 4 => {
                let e = r.below(EDITED.len() as u64) as usize;
                let fits = |n: &Number| n.digits - n.scale <= EDITED[e].1;
                let a = (0..NUMBERS).map(|i| (a + i) % NUMBERS).find(|&i| fits(&numbers[i])).unwrap_or(a);
                (format!("MOVE N{a} TO E{e}"), format!("E{e}"))
            }
            5 => {
                let x = r.below(TEXTS as u64);
                let from = if numbers[a].scale == 0 && x != 3 { format!("N{a}") } else { (*r.one(&["\"AbC\"", "\"123\"", "X1", "ZERO"])).into() };
                (format!("MOVE {from} TO X{x}"), format!("X{x}"))
            }
            6 => (format!("ADD N{a} N{b} TO N{t}{rounded}{error} END-ADD"), format!("G{t}")),
            7 => (format!("SUBTRACT N{a} FROM N{b} GIVING N{t}{rounded}{error} END-SUBTRACT"), format!("G{t}")),
            8 => (format!("MULTIPLY N{a} BY N{b} GIVING N{t}{rounded}{error} END-MULTIPLY"), format!("G{t}")),
            9 if gnucobol => (format!("DIVIDE N{a} INTO N{t}{rounded}{error} END-DIVIDE"), format!("G{t}")),
            9 => (
                format!("DIVIDE N{a} BY N{b} GIVING N{t}{rounded} ON SIZE ERROR DISPLAY \"SIZE\" END-DIVIDE"),
                format!("G{t}"),
            ),
            10 => (format!("COMPUTE N{t}{rounded} = N{a} + N{b} - {literal}{error} END-COMPUTE"), format!("G{t}")),
            11 => {
                let e = r.below(EDITED.len() as u64);
                (format!("ADD N{a} N{b} GIVING E{e}{rounded} ON SIZE ERROR DISPLAY \"SIZE\" END-ADD"), format!("E{e}"))
            }
            12 => (
                format!("IF N{a} {relation} N{b} OR N{c} AND N{t} > N{a} DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF"),
                format!("G{t}"),
            ),
            _ => {
                let (x, y) = (r.below(TEXTS as u64), r.below(TEXTS as u64));
                (format!("IF X{x} {relation} X{y} DISPLAY \"YES\" ELSE DISPLAY \"NO\" END-IF"), format!("X{x}"))
            }
        };
        // COMP-5 is displayed as wide as it is only here.
        let value = match shown.strip_prefix('G') {
            Some(i) if gnucobol || numbers[i.parse::<usize>().unwrap()].usage != "COMP-5" => format!("N{i} \"|\" "),
            _ => String::new(),
        };
        let zero = match shown.strip_prefix('G') {
            Some(i) => format!("  IF N{i} = ZERO MOVE ZERO TO N{i} END-IF\n"),
            None => String::new(),
        };
        s += &format!("  {statement}\n{zero}  DISPLAY \"{line}:\" {value}{shown} \"|\"\n");
    }
    s += "  STOP RUN.\n";
    s
}

/// `"AB"`, of this length.
fn literal(r: &mut Random, length: u64) -> String {
    let text: String = (0..length).map(|_| *r.one(&['A', 'A', 'B', 'C', ',', ' '])).collect();
    format!("\"{text}\"")
}

/// Up to one BEFORE and one AFTER.
fn region(r: &mut Random) -> String {
    let mut s = String::new();
    for word in ["BEFORE", "AFTER"] {
        if r.below(4) == 0 {
            let length = 1 + r.below(2);
            s += &format!(" {word} INITIAL {}", literal(r, length));
        }
    }
    s
}

/// One with STRING, UNSTRING and INSPECT. All of the data is shown after each
/// of them.
fn text_program(r: &mut Random, gnucobol: bool) -> String {
    let mut s = String::from("IDENTIFICATION DIVISION.\nPROGRAM-ID. FUZZ.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n");
    let sizes: Vec<u64> = (0..TEXTS).map(|_| 1 + r.below(14)).collect();
    for (i, size) in sizes.iter().enumerate() {
        s += &format!("01 X{i} PIC X({size}) VALUE SPACES.\n");
    }
    s += "01 J PIC X(5) JUSTIFIED RIGHT VALUE SPACES.\n01 D PIC X(2) VALUE SPACES.\n01 N PIC 9(3) VALUE 12.\n";
    s += "01 P PIC 99 VALUE 1.\n01 C PIC 99 VALUE 0.\n01 K PIC 99 VALUE 0.\n01 L PIC 99 VALUE 0.\nPROCEDURE DIVISION.\nMAIN-PARA.\n";
    let overflow = "ON OVERFLOW DISPLAY \"OVER\" NOT ON OVERFLOW DISPLAY \"FINE\"";
    for line in 0..120 {
        let x = r.below(TEXTS as u64) as usize;
        let length = 1 + r.below(2);
        let statement = match r.below(8) {
            0 | 1 => format!("MOVE {} TO X{x}", literal(r, sizes[x])),
            2 | 3 => {
                let mut items = String::new();
                for _ in 0..1 + r.below(3) {
                    let y = (x as u64 + 1 + r.below(TEXTS as u64 - 1)) % TEXTS as u64;
                    let item = r.one(&["X", "X", "N", "SPACE"]).replace('X', &format!("X{y}"));
                    let delimiter = if r.below(2) == 0 { "SIZE".into() } else { literal(r, length) };
                    items += &format!(" {item} DELIMITED BY {delimiter}");
                }
                let pointer = if r.below(2) == 0 { " WITH POINTER P" } else { "" };
                format!("MOVE {} TO P STRING{items} INTO X{x}{pointer} {overflow} END-STRING", r.below(8))
            }
            4 | 5 => {
                let mut delimiters: Vec<String> = Vec::new();
                for _ in 0..r.below(4) {
                    delimiters.push(format!("{}{}", r.one(&["", "ALL "]), literal(r, length)));
                }
                let by = if delimiters.is_empty() { String::new() } else { format!(" DELIMITED BY {}", delimiters.join(" OR ")) };
                let mut into = String::new();
                for _ in 0..1 + r.below(4) {
                    into += &match r.below(5) {
                        0 => " J".into(),
                        _ => format!(" X{}", (x as u64 + 1 + r.below(TEXTS as u64 - 1)) % TEXTS as u64),
                    };
                    if !by.is_empty() && r.below(3) == 0 {
                        into += " DELIMITER IN D COUNT IN C";
                    }
                }
                let pointer = if r.below(2) == 0 { " WITH POINTER P" } else { "" };
                format!("MOVE {} TO P UNSTRING X{x}{by} INTO{into}{pointer} TALLYING IN K {overflow} END-UNSTRING", r.below(8))
            }
            6 => {
                let mut phrases = String::new();
                for _ in 0..1 + if gnucobol { r.below(3) } else { 0 } {
                    phrases += &match r.below(5) {
                        0 => format!(" CHARACTERS BY \"*\"{}", region(r)),
                        _ => {
                            let (a, b) = (literal(r, length), literal(r, length));
                            format!(" {} {a} BY {b}{}", r.one(&["ALL", "LEADING", "FIRST"]), region(r))
                        }
                    };
                }
                format!("INSPECT X{x} REPLACING{phrases}")
            }
            _ if r.below(3) == 0 => {
                format!("INSPECT X{x} CONVERTING \"ABC, \" TO \"BA ,C\"{}", region(r))
            }
            _ => {
                let mut phrases = String::new();
                for counter in ["K", "L"].iter().take(1 + if gnucobol { r.below(2) as usize } else { 0 }) {
                    if phrases.contains("LEADING") {
                        break;
                    }
                    phrases += &match r.below(5) {
                        0 => format!(" {counter} FOR CHARACTERS{}", region(r)),
                        _ => format!(" {counter} FOR {} {}{}", r.one(&["ALL", "LEADING"]), literal(r, length), region(r)),
                    };
                }
                format!("INSPECT X{x} TALLYING{phrases}")
            }
        };
        s += &format!("  {statement}\n  DISPLAY \"{line}:\" X0 \"|\" X1 \"|\" X2 \"|\" X3 \"|\" J \"|\" D \"|\" N P C K L\n");
        s += "  MOVE 0 TO K L\n";
    }
    s += "  STOP RUN.\n";
    s
}

/// A key of a table: its picture, whether it is a text, and whether it descends.
struct Key {
    picture: &'static str,
    is_text: bool,
    descends: bool,
}

/// One of only a few values, so that some are there and some are not.
fn key_value(key: &Key, n: u64) -> String {
    if key.is_text { format!("\"{}\"", ["AA", "AB", "B ", "BA", "C "][n as usize]) } else { n.to_string() }
}

/// One with SEARCH and SEARCH ALL, for a table in another one, and for one with
/// DEPENDING ON. The indexes are shown after each of them.
fn search_program(r: &mut Random, gnucobol: bool) -> String {
    let mut s = String::from("IDENTIFICATION DIVISION.\nPROGRAM-ID. FUZZ.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n");
    let keys: Vec<Key> = (0..1 + r.below(3))
        .map(|_| {
            let picture = *r.one(&["PIC X(2)", "PIC 9(2)", "PIC S9(3) COMP-3", "PIC S9(4) COMP", "PIC 9(2)V9"]);
            Key { picture, is_text: picture.contains('X'), descends: r.below(2) == 0 }
        })
        .collect();
    let has_outer = r.below(2) == 0;
    let most = 2 + r.below(11);
    s += "01 N PIC 9(3). 01 M PIC 9(3). 01 V PIC 9(3). 01 W PIC 9(3). 01 COUNTED PIC 9(3) VALUE 1.\n01 OTHERS. 02 FILLER PIC XXX OCCURS 20 INDEXED BY K.\n";
    s += match has_outer {
        true => "01 A. 02 O OCCURS 2 INDEXED BY OX.\n",
        false => "01 A.\n",
    };
    s += &match has_outer {
        true => format!(" 03 E OCCURS {most}"),
        false => format!(" 03 E OCCURS 1 TO {most} DEPENDING ON COUNTED"),
    };
    for (i, k) in keys.iter().enumerate() {
        s += &format!(" {} KEY IS K{i}", if k.descends { "DESCENDING" } else { "ASCENDING" });
    }
    s += " INDEXED BY I J.\n";
    for (i, k) in keys.iter().enumerate() {
        s += &format!("  04 K{i} {}. 88 C{i} VALUE {}.\n", k.picture, key_value(k, 2));
    }
    for (i, k) in keys.iter().enumerate() {
        s += &format!("01 X{i} {}.\n", k.picture);
    }
    s += "PROCEDURE DIVISION.\nMAIN-PARA.\n";
    let outer = if has_outer { "OX " } else { "" };
    s += &format!("  MOVE {most} TO COUNTED.\n");
    for o in 1..=if has_outer { 2 } else { 1 } {
        let mut rows: Vec<Vec<u64>> = (0..most).map(|_| keys.iter().map(|_| r.below(5)).collect()).collect();
        rows.sort_by(|a, b| {
            let each = a.iter().zip(b).zip(&keys).map(|((x, y), k)| if k.descends { y.cmp(x) } else { x.cmp(y) });
            each.fold(std::cmp::Ordering::Equal, std::cmp::Ordering::then)
        });
        for (n, row) in rows.iter().enumerate() {
            for (i, k) in keys.iter().enumerate() {
                let outer = if has_outer { format!("{o} ") } else { String::new() };
                s += &format!("  MOVE {} TO K{i}({outer}{}).\n", key_value(k, row[i]), n + 1);
            }
        }
    }
    for line in 0..120 {
        if has_outer {
            s += &format!("  SET OX TO {}.\n", 1 + r.below(2));
        } else {
            s += &format!("  MOVE {} TO COUNTED.\n", 1 + r.below(most));
        }
        let start = 1 + r.below(most + 2);
        let varied = if gnucobol { r.below(20) + 1 } else { start };
        s += &format!("  SET I TO {start} SET J TO {} SET K TO {varied} MOVE {varied} TO V W.\n", 1 + r.below(most + 2));
        for (i, k) in keys.iter().enumerate() {
            s += &format!("  MOVE {} TO X{i}.\n", key_value(k, r.below(5)));
        }
        let at_end = if r.below(4) > 0 { " AT END DISPLAY \"END\"" } else { "" };
        // What a key is compared with.
        let value = |r: &mut Random, i: usize| match r.below(3) {
            0 => format!("X{i}"),
            1 if !keys[i].is_text => format!("X{i} + 1"),
            _ => key_value(&keys[i], r.below(5)),
        };
        let search = if r.below(2) == 0 {
            let mut tests = Vec::new();
            for i in 0..1 + r.below(keys.len() as u64) as usize {
                tests.push(match r.below(5) {
                    0 => format!("C{i}({outer}I)"),
                    1 => format!("{} = K{i}({outer}I)", value(r, i)),
                    _ => format!("K{i}({outer}I) = {}", value(r, i)),
                });
            }
            if r.below(4) == 0 {
                tests.reverse();
            }
            format!("SEARCH ALL E{at_end} WHEN {} DISPLAY \"FOUND\"", tests.join(" AND "))
        } else {
            let varying = *r.one(&["", " VARYING I", " VARYING J", " VARYING K", " VARYING V"]);
            let index = if varying.ends_with('J') { "J" } else { "I" };
            let mut whens = String::new();
            for n in 0..1 + r.below(3) {
                let i = r.below(keys.len() as u64) as usize;
                let relation = *r.one(&["=", "=", "<", ">", "NOT ="]);
                let more = match r.below(4) {
                    0 => format!(" AND {index} > {}", r.below(most)),
                    1 if varying.ends_with('V') => " AND V > W".into(),
                    _ => String::new(),
                };
                let then = if r.below(5) == 0 { "NEXT SENTENCE".into() } else { format!("DISPLAY \"FOUND {n}\"") };
                whens += &format!(" WHEN K{i}({outer}{index}) {relation} {}{more} {then}", value(r, i));
            }
            format!("SEARCH E{varying}{at_end}{whens}")
        };
        s += &format!("  {search} END-SEARCH DISPLAY \"-\".\n  SET N TO I SET M TO J DISPLAY \"{line}:\" N \" \" M \" \" V NO ADVANCING.\n");
        s += "  SET N TO K DISPLAY \" \" N.\n";
    }
    s += "  STOP RUN.\n";
    s
}

fn compiled(cobc: &Path, folder: &Path, source: &Path, gnucobol: bool) -> Result<Vec<u8>, String> {
    let like_ibm = ["-std=ibm", "-fpretty-display", "-fbinary-truncate", "-fno-arithmetic-osvs"];
    let rules = if gnucobol { &["-std=default"][..] } else { &like_ibm };
    let root = cobc.parent().and_then(Path::parent).ok_or("cobc is in no folder")?;
    let mut path = vec![root.join("bin")];
    path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let path = std::env::join_paths(path).map_err(|e| e.to_string())?;
    let exe = folder.join("fuzz.exe");
    let made = Command::new(cobc)
        .args(["-x", "-free"])
        .args(rules)
        .arg("-o")
        .args([&exe, source])
        .env("PATH", &path)
        .env("COB_CONFIG_DIR", root.join("share/gnucobol/config"))
        .output()
        .map_err(|e| e.to_string())?;
    if !made.status.success() {
        return Err(String::from_utf8_lossy(&made.stderr).into_owned());
    }
    let run = Command::new(&exe).env("PATH", &path).output().map_err(|e| e.to_string())?;
    if !run.status.success() {
        return Err(format!("{}: {}", run.status, String::from_utf8_lossy(&run.stderr)));
    }
    Ok(run.stdout)
}

fn interpreted(source: &str, dialect: cobaltite_semantics::Dialect) -> Result<Vec<u8>, String> {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).map_err(|e| e.to_string())?.parse_string(source);
    let tree = results.tree.filter(|_| results.valid).ok_or_else(|| format!("{:?}", results.errors))?;
    // The program is Rust text, written for cobc in UTF-8: the model is given that encoding.
    let model = cobaltite_semantics::analyze(&tree, cobaltite_semantics::Options { encoding: Some("UTF-8".into()), ..cobaltite_semantics::Options::of(dialect) });
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    let programs = cobaltite_ir::lower(&model, options)
        .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))?;
    let mut out = Vec::new();
    cobaltite_interp::run(&programs, &mut out, &mut std::io::stderr()).map_err(|e| e.to_string())?;
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cobc, folder, rest @ ..] = args.as_slice() else {
        eprintln!("Usage: fuzz_cobc <cobc> <work folder> [programs] [seed] [GC]");
        return ExitCode::from(2);
    };
    let (cobc, folder) = (PathBuf::from(cobc), PathBuf::from(folder));
    let programs: u64 = rest.first().and_then(|n| n.parse().ok()).unwrap_or(20);
    let seed: u64 = rest.get(1).and_then(|n| n.parse().ok()).unwrap_or(1);
    let gnucobol = rest.get(2).is_some_and(|d| d == "GC");
    let dialect = if gnucobol { cobaltite_semantics::Dialect::GnuCobol } else { cobaltite_semantics::Dialect::Ibm };
    let (mut same, mut different) = (0, 0);
    for seed in seed..seed + programs {
        let has_numbers = seed % 3 == 0;
        let mut random = Random(seed.wrapping_mul(0x1234_5678_9ABC_DEF1));
        let text = match seed % 3 {
            0 => program(&mut random, gnucobol),
            1 => text_program(&mut random, gnucobol),
            _ => search_program(&mut random, gnucobol),
        };
        let source = folder.join(format!("fuzz{seed}.cob"));
        if let Err(e) = std::fs::write(&source, &text) {
            eprintln!("{}: {e}", source.display());
            return ExitCode::from(3);
        }
        let (theirs, ours) = match (compiled(&cobc, &folder, &source, gnucobol), interpreted(&text, dialect)) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                println!("{}: cobc: {:?}; cobaltite: {:?}", source.display(), a.err(), b.err());
                different += 1;
                continue;
            }
        };
        // The C library adds a CR to each LF.
        let clean = |out: &[u8]| -> Vec<u8> {
            let next = out.iter().skip(1).chain(&[0]);
            out.iter().zip(next).filter(|x| *x != (&b'\r', &b'\n')).map(|x| *x.0).collect()
        };
        // It shows the sign of a negative number even if only zeros are left
        // of it, but not with all pictures.
        let no_sign = |line: &str| -> String {
            if line.contains(|c: char| ('1'..='9').contains(&c)) { return line.into() }
            line.replace(['+', '-', 'C', 'R', 'D', 'B', ' '], "")
        };
        let is_same = |a: &str, b: &str| a == b || has_numbers && no_sign(a.split_once(':').unwrap_or(("", a)).1) == no_sign(b.split_once(':').unwrap_or(("", b)).1);
        // Both have the same marks in them, also if bytes look like a line feed.
        let split = |out: &[u8]| -> Vec<String> { clean(out).split(|b| *b == b'\n').map(|l| l.escape_ascii().to_string()).collect() };
        let (theirs, ours) = (split(&theirs), split(&ours));
        for (a, b) in theirs.iter().zip(&ours) {
            if is_same(a, b) {
                same += 1;
                continue;
            }
            different += 1;
            let line: String = a.split(':').next().unwrap_or_default().into();
            let mark = format!("\"{line}:\"");
            let lines: Vec<&str> = text.lines().collect();
            let at = lines.iter().position(|l| l.contains(&mark)).unwrap_or(0);
            println!("{}: {}\n  cobc      {a}\n  cobaltite {b}", source.display(), lines[at.saturating_sub(2)..at].join(" "));
            // What follows may depend on it.
            break;
        }
        if theirs.len() != ours.len() {
            println!("{}: {} lines, not {}", source.display(), ours.len(), theirs.len());
            different += 1;
        }
    }
    println!("{same} lines are the same, {different} differences");
    if different > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS }
}
