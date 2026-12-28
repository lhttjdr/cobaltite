//! Every form of a syntax diagram is named by a row of `design/cases/*.tsv`, or stands on a list of
//! open forms, `design/open-forms/<area>.txt` (`design/README.md`, "Forms"). So a form which nobody
//! looked at is known, and a new one cannot come in without a row.
//!
//! The forms come from the transcribed diagrams, `crates/cobaltite-parser/tests/diagrams/<book>/*.ebnf`.
//! `COBALTITE_WRITE_FORMS=<area>` writes the lists again: forms which are answered or gone leave them,
//! forms which are missing go to the list of that area.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

// The reader of the diagrams, shared with the test which checks the grammar with them.
#[path = "../../cobaltite-parser/tests/common/diagram.rs"]
#[allow(dead_code)]
mod diagram;

use diagram::{diagram, Element};

/// The books whose forms are asked for. Not among them: Micro Focus before 3.0 (`mf12`) and the
/// books of the other vendors.
const BOOKS: [&str; 3] = ["mf", "openesql", "procobol"];

/// The columns which say how a case goes, each way it can be used.
const WAYS: [&str; 5] = ["run", "compiled", "java", "check", "graph"];

/// Words which change nothing but the parse, which the test of the diagrams holds: `[ IS ]` is no form.
const NOISE: &[&str] = &[
    "IS", "ARE", "ON", "TO", "WITH", "BY", "OF", "IN", "AT", "FOR", "THAN", "THEN", "KEY", "MODE", "CHARACTER", "CHARACTERS", "CONTAINS",
    "RECORD", "FILE", "SIZE", "WHEN", "STATUS", "NUMBER", "COLLATING", "TIMES", "ORDER", "AREA", "DATA", "SIGN", "ADVANCING", "LINE",
    "LINES", ".", "=",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// ---------------------------------------------------------------------------------------------
// The forms of a diagram

/// The shortest way through a part; `forced`: through an optional part instead of past it.
fn shortest(e: &Element, forced: bool, out: &mut Vec<String>) {
    match e {
        Element::Word(w) | Element::Name(w) => out.push(w.clone()),
        Element::Sequence(items) => {
            items.iter().for_each(|i| shortest(i, false, out));
            if out.is_empty() && forced {
                if let Some(first) = items.first() {
                    shortest(first, true, out);
                }
            }
        }
        Element::Choice(_, true) if !forced => {}
        Element::Choice(alts, _) | Element::Some(alts) => shortest(&alts[0], forced, out),
        Element::Repeat(x, _) | Element::Boxed(_, _, x) => shortest(x, forced, out),
    }
}

/// The words with a space between each two, but none on either side of `~`. A semicolon is in quotes, as `; ` is
/// between two keys in a table.
fn text(words: &[String]) -> String {
    let words: Vec<&str> = words.iter().map(|w| if w == ";" { "\";\"" } else { w }).collect();
    words.join(" ").replace(" ~ ", "").trim_end_matches(" ~").to_string()
}

fn drawn(e: &Element) -> String {
    let mut words = Vec::new();
    shortest(e, true, &mut words);
    text(&words)
}

fn is_keyword(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase()) && !word.contains(|c: char| c.is_ascii_lowercase())
}

struct Forms {
    keys: Vec<String>,
    /// The operands, each with the keyword before it.
    names: Vec<(String, String)>,
}

impl Forms {
    /// A part which begins with a name or a character is written with the keyword before it.
    fn add(&mut self, before: &str, part: String) {
        let first = part.split(' ').next().unwrap_or("");
        let part = if is_keyword(first) || before.is_empty() { part } else { format!("{before} {part}") };
        let same = self.keys.iter().filter(|k| **k == part || k.strip_prefix(&part).is_some_and(|r| r.starts_with('~'))).count();
        self.keys.push(if same == 0 { part } else { format!("{part}~{}", same + 1) });
    }

    /// `taken`: the shortest way of the part around `e` goes through its first alternative.
    fn walk(&mut self, e: &Element, before: &mut String, taken: bool) {
        match e {
            Element::Word(w) => {
                if is_keyword(w) {
                    *before = w.clone();
                }
            }
            Element::Name(n) => {
                if !self.names.iter().any(|(_, name)| name == n) {
                    self.names.push((before.clone(), n.clone()));
                }
            }
            Element::Sequence(items) => {
                for (at, item) in items.iter().enumerate() {
                    if repeats_what_is_before(&items[..at], item) {
                        self.add(before, format!("{} ...", drawn(item)));
                    } else {
                        self.walk(item, before, taken);
                    }
                }
            }
            Element::Choice(alts, true) if alts.len() == 1 && is_noise(&alts[0]) => {}
            Element::Choice(alts, optional) => self.alternatives(alts, before, taken && !optional),
            Element::Some(alts) => self.alternatives(alts, before, taken),
            Element::Repeat(x, _) => {
                let start = before.clone();
                self.walk(x, before, taken);
                self.add(&start, format!("{} ...", drawn(x)));
            }
            Element::Boxed(_, _, x) => self.walk(x, before, taken),
        }
    }

    fn alternatives(&mut self, alts: &[Element], before: &mut String, taken: bool) {
        for (n, alt) in alts.iter().enumerate() {
            if n > 0 || !taken {
                self.add(before, drawn(alt));
            }
            self.walk(alt, &mut before.clone(), true);
        }
    }
}

fn is_noise(e: &Element) -> bool {
    matches!(e, Element::Word(w) if NOISE.contains(&w.as_str()) || w.starts_with("END-"))
}

/// `x [ "," x ] ...`: the parts of the second `x` are those of the first.
fn repeats_what_is_before(items: &[Element], e: &Element) -> bool {
    let Element::Repeat(option, _) = e else { return false };
    let Element::Choice(alts, true) = &**option else { return false };
    let [Element::Sequence(again)] = &alts[..] else { return false };
    let Some((Element::Word(comma), rest)) = again.split_first() else { return false };
    comma == "," && items.len() >= rest.len() && format!("{rest:?}") == format!("{:?}", &items[items.len() - rest.len()..])
}

/// The ways to write an operand which are forms of their own.
fn classes(book: &str, place: &str, before: &str, name: &str) -> &'static [&'static str] {
    match book {
        "mf" if place == "procedure" && name.starts_with("identifier") => &["qualified", "subscripted", "reference-modified"],
        "mf" if place == "procedure" && name.starts_with("data-name") => &["qualified"],
        "openesql" | "procobol" => match name {
            // The name of a connection is one item.
            _ if before == "AT" => &[],
            ":host_variable" | ":host_var" | ":hv" | ":hvar" | ":result_hvar" | ":param_hvar" => &["group", "table"],
            "expr" => &["host variable", "host variable with an indicator", "group", "table"],
            "condition" => &["host variable", "host variable with an indicator", "table"],
            _ => &[],
        },
        _ => &[],
    }
}

/// The forms of one spec, in the order of the drawing, without the name of the diagram: "" for the
/// diagram at its shortest.
fn forms(book: &str, place: &str, e: &Element) -> Vec<String> {
    let mut f = Forms { keys: vec![String::new()], names: vec![] };
    f.walk(e, &mut String::new(), true);
    for (before, name) in &f.names {
        f.keys.extend(classes(book, place, before, name).iter().map(|c| format!("{name} ({c})")));
    }
    f.keys
}

/// The key of a form: `mf/HRLHLHPDF90AIMG`, `mf/HRLHLHPDF90AIMG:ELSE statement-2`.
fn key(diagram: &str, form: &str) -> String {
    if form.is_empty() { diagram.to_string() } else { format!("{diagram}:{form}") }
}

/// The forms of all books in the order of the lists, and the shortest sentence of each diagram.
/// The files of one diagram (`<id>@<versions>.ebnf`) are one.
fn all_forms() -> (Vec<String>, BTreeMap<String, String>) {
    let (mut keys, mut sentences) = (Vec::new(), BTreeMap::new());
    for book in BOOKS {
        let folder = root().join("crates/cobaltite-parser/tests/diagrams").join(book);
        let mut families: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
        for path in fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "ebnf")) {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            families.entry(name.split('@').next().unwrap().to_string()).or_default().push(path);
        }
        assert!(families.len() > 50, "{book}: {} diagrams", families.len());
        for (family, mut files) in families {
            files.sort();
            let family = format!("{book}/{family}");
            let mut seen = BTreeSet::new();
            for file in files {
                let source = fs::read_to_string(&file).unwrap();
                let (head, body) = source.split_once("\n---").unwrap_or_else(|| panic!("{}: no ---", file.display()));
                let place = head.lines().find_map(|l| l.strip_prefix("place:")).unwrap_or("").trim();
                let e = diagram(body, &family);
                sentences.insert(family.clone(), drawn(&e));
                keys.extend(forms(book, place, &e).iter().map(|f| key(&family, f)).filter(|k| seen.insert(k.clone())));
            }
        }
    }
    (keys, sentences)
}

// ---------------------------------------------------------------------------------------------
// The rows which name them

/// The forms which rows name, each with the ways nobody looked at yet. A way is answered when one of
/// the rows which name the form says how it goes there; a row without a test answers nothing.
fn named(tables: &[(String, String)]) -> (BTreeMap<String, BTreeSet<&'static str>>, Vec<String>) {
    let (mut out, mut faults): (BTreeMap<String, BTreeSet<&'static str>>, _) = (BTreeMap::new(), Vec::new());
    for (name, table) in tables {
        let mut lines = table.lines();
        let columns: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
        let at = |column: &str| columns.iter().position(|c| *c == column);
        let Some(forms) = at("forms") else { continue };
        for (n, line) in lines.enumerate() {
            let cells: Vec<&str> = line.split('\t').collect();
            let cell = |column: &str| at(column).and_then(|c| cells.get(c)).copied().unwrap_or("");
            let mut here = BTreeSet::new();
            for form in cells.get(forms).unwrap_or(&"").split("; ").filter(|f| !f.is_empty()) {
                if !here.insert(form) {
                    faults.push(format!("{name}:{}: names {form} twice", n + 2));
                }
                let open = out.entry(form.to_string()).or_insert_with(|| WAYS.into());
                if cell("state") != "no-test" {
                    open.retain(|way| matches!(cell(way), "" | "not looked at"));
                }
            }
        }
    }
    (out, faults)
}

/// The keys of a list and what is wrong with its form. A line is a key, and after a tab a hint for the
/// reader, which is not checked.
fn listed(name: &str, list: &str) -> (Vec<String>, Vec<String>) {
    let mut lines = list.lines();
    let count = lines.next().and_then(|l| l.strip_prefix("open: ")).and_then(|n| n.parse::<usize>().ok());
    let keys: Vec<String> = lines.map(|l| l.split('\t').next().unwrap().to_string()).collect();
    let fault = (count != Some(keys.len())).then(|| format!("{name}: the first line is not \"open: {}\"", keys.len()));
    (keys, fault.into_iter().collect())
}

/// What is wrong between the forms, the rows of the tables and the lists.
fn faults(all: &[String], tables: &[(String, String)], lists: &[(String, String)]) -> Vec<String> {
    let known: BTreeSet<&String> = all.iter().collect();
    let (named, mut out) = named(tables);
    out.extend(named.keys().filter(|k| !known.contains(k)).map(|k| format!("a row names {k}, which is no form of a diagram")));
    let mut open: BTreeMap<String, &str> = BTreeMap::new();
    for (name, list) in lists {
        let (keys, wrong) = listed(name, list);
        out.extend(wrong);
        for k in keys {
            if !known.contains(&k) {
                out.push(format!("{name}: {k} is no form of a diagram"));
            } else if named.get(&k).is_some_and(BTreeSet::is_empty) {
                out.push(format!("{name}: {k} has its rows, take it from the list"));
            }
            if let Some(before) = open.insert(k.clone(), name) {
                out.push(format!("{name}: {k} is on {before} too"));
            }
        }
    }
    for k in all.iter().filter(|k| !open.contains_key(*k)) {
        match named.get(k) {
            None => out.push(format!("{k}: no row names it")),
            Some(ways) if !ways.is_empty() => {
                out.push(format!("{k}: no row with a test says how it goes in {}", ways.iter().copied().collect::<Vec<_>>().join(", ")));
            }
            Some(_) => {}
        }
    }
    out
}

fn files(folder: &str, extension: &str) -> Vec<(String, String)> {
    let Ok(entries) = fs::read_dir(root().join(folder)) else { return vec![] };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == extension)).collect();
    paths.sort();
    paths.iter().map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), fs::read_to_string(p).unwrap())).collect()
}

/// Writes the lists: each keeps those of its forms which are still open, in the order of the diagrams;
/// `area` gets the open ones which are on none.
fn write(area: &str, all: &[String], sentences: &BTreeMap<String, String>, tables: &[(String, String)], lists: &[(String, String)]) {
    let named = named(tables).0;
    let mut of: BTreeMap<String, &str> = BTreeMap::new();
    for (name, list) in lists {
        for k in listed(name, list).0 {
            of.entry(k).or_insert(name);
        }
    }
    let own = format!("{area}.txt");
    let mut out: BTreeMap<&str, Vec<&String>> = lists.iter().map(|(name, _)| (name.as_str(), vec![])).collect();
    for k in all.iter().filter(|k| !named.get(*k).is_some_and(BTreeSet::is_empty)) {
        out.entry(of.get(k).copied().unwrap_or(&own)).or_default().push(k);
    }
    let folder = root().join("design/open-forms");
    fs::create_dir_all(&folder).unwrap();
    for (name, keys) in out {
        let mut text = format!("open: {}\n", keys.len());
        let mut last = "";
        for k in &keys {
            let family = k.split(':').next().unwrap();
            text.push_str(k);
            // The shortest sentence tells the reader which diagram it is.
            if family != last {
                text.push_str(&format!("\t{}", sentences[family].replace(['\t', '\n'], " ")));
                last = family;
            }
            text.push('\n');
        }
        fs::write(folder.join(name), text).unwrap();
    }
}

#[test]
fn every_form_has_a_case_or_is_on_a_list() {
    let (all, sentences) = all_forms();
    assert!(all.iter().all(|k| !k.contains("; ") && !k.contains('\t')), "a key with what goes between two keys");
    let tables = files("design/cases", "tsv");
    if let Ok(area) = std::env::var("COBALTITE_WRITE_FORMS") {
        assert!(!area.is_empty() && area.chars().all(|c| c.is_ascii_lowercase() || c == '-'), "COBALTITE_WRITE_FORMS names an area");
        write(&area, &all, &sentences, &tables, &files("design/open-forms", "txt"));
    }
    let lists = files("design/open-forms", "txt");
    let out = faults(&all, &tables, &lists);
    let open: usize = lists.iter().map(|(name, list)| listed(name, list).0.len()).sum();
    println!("forms: {}, open: {open}", all.len());
    assert!(out.is_empty(), "{} (design/README.md, \"Forms\"):\n{}", out.len(), out.join("\n"));
}

#[test]
fn forms_of_a_diagram() {
    let of = |book: &str, place: &str, body: &str| forms(book, place, &diagram(body, "test"));
    // Each alternative and each optional part; the shortest way has the first alternative. A name goes
    // with the keyword before it, a noise word and a scope terminator are none.
    assert_eq!(of("mf", "", "READ f [ NEXT ] RECORD [ INTO i ] { a | KEY [ IS ] b } [ END-READ ]"), ["", "NEXT", "INTO i", "KEY b"]);
    assert_eq!(of("mf", "", "GO [ TO ] { p } ... [ DEPENDING [ ON ] { i | j } ]"), ["", "GO p ...", "DEPENDING i", "DEPENDING j"]);
    // The same text twice, a box, one or more in any order, and an optional part of optional parts.
    assert_eq!(of("mf", "", "A [ B ] <MF: [ B ]>"), ["", "B", "B~2"]);
    assert_eq!(of("mf", "", "A {| B | C |}"), ["", "C"]);
    assert_eq!(of("mf", "", "A [ [ B ] [ C ] ]"), ["", "B", "B~2", "C"]);
    // A list with commas has the parts of its first entry, and more than one entry.
    assert_eq!(of("procobol", "", "INTO :x [ [ INDICATOR ] :y ] [ \",\" :x [ [ INDICATOR ] :y ] ] ..."), ["", "INTO :y", "INDICATOR", "INTO , :x ..."]);
    assert_eq!(of("procobol", "", "F \"'\" ~ t ~ \"'\" [ s ~ \".\" ~ ] u"), ["", "F s."]);
    assert_eq!(of("openesql", "", "A [ FOR s \";\" t ]"), ["", "FOR s \";\" t"]);
    // The operands.
    assert_eq!(of("mf", "procedure", "ADD identifier-1"), ["", "identifier-1 (qualified)", "identifier-1 (subscripted)", "identifier-1 (reference-modified)"]);
    assert_eq!(of("mf", "source", "ADD identifier-1"), [""]);
    assert_eq!(of("procobol", "", "AT :host_variable X :host_var"), ["", ":host_var (group)", ":host_var (table)"]);
}

#[test]
fn faults_of_forms_and_lists_are_found() {
    let all: Vec<String> = ["d", "d:A", "d:B"].map(String::from).into();
    let header = "id\trun\tcompiled\tjava\tstate\tforms\tcheck\tgraph\n";
    let of = |rows: &str, lists: &[&str]| {
        let lists: Vec<_> = lists.iter().enumerate().map(|(n, l)| (format!("l{n}.txt"), l.to_string())).collect();
        faults(&all, &[("old.tsv".into(), "id\tstate\nX-1\tok\n".into()), ("t.tsv".into(), format!("{header}{}", rows.replace('|', "\t")))], &lists)
    };
    let full = "X-1|yes|no|n/a|ok|d; d:A; d:B|yes|read\n";
    assert_eq!(of(full, &[]), Vec::<String>::new());
    assert_eq!(of("", &["open: 2\nd\tD\nd:A\n", "open: 1\nd:B\n"]), Vec::<String>::new());
    // Two rows together answer the five ways; a defect and a refusal are answers.
    assert_eq!(of("X-1|yes|not looked at|yes|defect|d; d:A; d:B|yes|yes\nX-2|not looked at|no|yes|refused|d; d:A; d:B|yes|yes\n", &[]), Vec::<String>::new());
    // A row which leaves a way open does not take the form from the list.
    assert_eq!(of("X-1|yes|yes|yes|ok|d|yes|not looked at\n", &["open: 3\nd\nd:A\nd:B\n"]), Vec::<String>::new());
    for (rows, lists, message) in [
        ("", &["open: 2\nd\nd:A\n"][..], "d:B: no row names it"),
        ("X-1|yes|yes|yes|ok|d; d:A|yes|yes\nX-2|yes|yes|yes|ok|d:B|yes|not looked at\n", &[], "d:B: no row with a test says how it goes in graph"),
        ("X-1|yes|yes|yes|ok|d; d:A|yes|yes\nX-2|yes|yes|yes|no-test|d:B|yes|yes\n", &[], "how it goes in check, compiled, graph, java, run"),
        ("X-1|yes|no|n/a|ok|d; d:A; d:B; d:C|yes|read\n", &[], "a row names d:C, which is no form"),
        ("X-1|yes|no|n/a|ok|d; d:A; d:B; d|yes|read\n", &[], "t.tsv:2: names d twice"),
        (full, &["open: 1\nd:A\n"], "l0.txt: d:A has its rows"),
        (full, &["open: 1\nd:C\n"], "l0.txt: d:C is no form"),
        ("", &["open: 2\nd\nd:A\n", "open: 2\nd:A\nd:B\n"], "l1.txt: d:A is on l0.txt too"),
        ("", &["open: 4\nd\nd:A\nd:B\n"], "the first line is not \"open: 3\""),
        ("", &["d\nd:A\nd:B\n", "open: 1\nd\n"], "the first line is not \"open: 2\""),
    ] {
        let found = of(rows, lists);
        assert!(found.len() == 1 && found[0].contains(message), "{message}: {found:?}");
    }
}
