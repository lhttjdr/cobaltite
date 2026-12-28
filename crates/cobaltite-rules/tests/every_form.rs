//! Every form of a syntax diagram is named by a row of `design/cases/*.tsv`, or stands on a list of
//! open forms, `design/open-forms/<area>.txt` (`design/README.md`, "Forms"). So a form which nobody
//! looked at is known, and a new one cannot come in without a row.
//!
//! The forms come from the transcribed diagrams, `crates/cobaltite-parser/tests/diagrams/<book>/*.ebnf`.
//! `COBALTITE_WRITE_FORMS=<area>` writes the lists again: forms which are answered or gone leave them,
//! forms which are missing go to the list which has their diagram, or else to that of the area.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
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
    /// The operands, each with every keyword it stands behind.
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
                let name = (before.clone(), n.clone());
                if !self.names.contains(&name) {
                    self.names.push(name);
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

/// The name of an operand without the number behind it: `data-name` for `data-name-2`.
fn kind_of(name: &str) -> &str {
    name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches(['-', '_'])
}

/// The operands without classes, by book: `every_form/without-classes.txt`, which has the reason of each.
fn without_classes() -> BTreeSet<(&'static str, &'static str)> {
    let mut out = BTreeSet::new();
    let mut book = "";
    for line in include_str!("every_form/without-classes.txt").lines() {
        if let Some(head) = line.strip_prefix("# ") {
            book = head.split(':').next().unwrap();
            assert!(BOOKS.contains(&book), "{line}");
        } else if !book.is_empty() {
            out.extend(line.split_whitespace().map(|name| (book, name)));
        }
    }
    out
}

/// The ways to write an operand which are forms of their own; `before` is the keyword it stands behind.
fn classes(book: &str, place: &str, before: &str, name: &str) -> &'static [&'static str] {
    const ITEM: &[&str] = &["qualified", "subscripted", "reference-modified"];
    let kind = kind_of(name);
    // A name in front of its diagram is the one which the entry defines.
    let defined = before.is_empty() && place != "procedure";
    match (book, kind) {
        ("mf", "identifier-name") => &[],
        // `numeric-identifier-1`, `identifier-8-when-phrase` too, and wherever a clause or a statement has one.
        ("mf", _) if kind.split('-').any(|w| w == "identifier") => ITEM,
        // Identifiers by other names: of functions, methods and parameterized sections, the object of an abbreviated
        // condition, the name of an environment variable (GUID-8DFE6307), the CCSID of XML (HRLHLHPDFC48IMG), and the
        // sizes and texts of a window of ACUCOBOL (BKUIUIWNSY01IMG).
        ("mf", "argument" | "positional-argument" | "named-argument" | "argument-name" | "returning-item" | "object" | "env-name" | "codepage") => ITEM,
        ("mf", "title" | "line-num" | "col-num" | "length" | "height" | "save-area") => ITEM,
        // A parameter of the PROCEDURE DIVISION and what REDEFINES names have no qualifier.
        ("mf", "data-name") if !defined && place != "procedure-division" && before != "REDEFINES" => &["qualified"],
        ("mf", "record-name" | "screen-name") if !defined => &["qualified"],
        ("mf", "procedure-name") => &["qualified"],
        // In SPECIAL-NAMES a condition-name is defined.
        ("mf", "condition-name") if place == "procedure" => &["qualified", "subscripted"],
        // Items of USAGE POINTER, PROCEDURE-POINTER, THREAD-POINTER, MUTEX-POINTER ... and of a delegate.
        ("mf", "delegate-instance") => &["qualified", "subscripted"],
        ("mf", _) if kind.ends_with("pointer-name") || kind.rsplit('-').next() == Some("pointer") => &["qualified", "subscripted"],
        // Behind AT the name of a connection is one item. That of CONNECT is a literal or a host variable, as are
        // the others here (HRDBRHESQL07, 0N, 0W, 0X, BKDBDBESQLS027).
        ("openesql", "db_name") if before == "CONNECT" => &["host variable"],
        ("openesql", "name") if matches!(before, "RESET" | "DISCONNECT" | "CONNECTION") => &["host variable"],
        ("openesql", "table_name") if before == "TABLENAME" => &["host variable"],
        ("openesql", "data_source" | "user" | "password" | "input_connection" | "xml_destination") => &["host variable"],
        ("openesql", "qualifier_name" | "owner_name" | "column_name" | "datatype_name" | "tabletype_name") => &["host variable"],
        ("openesql" | "procobol", _) if before == "AT" => &[],
        ("openesql" | "procobol", ":host_variable" | ":host_var" | ":hv" | ":hvar" | ":result_hvar" | ":param_hvar" | ":ret_var") => &["qualified", "group", "table"],
        // CONDITION of GET DIAGNOSTICS and SET OPTION have a number.
        ("openesql", "condition" | "value") => &["host variable"],
        ("openesql", "column_expression" | "constant_expression" | "parm_list") | ("procobol", "expr") => {
            &["host variable", "host variable with an indicator", "group", "table"]
        }
        ("openesql", "search_conditions" | "select_options") | ("procobol", "condition") => &["host variable", "host variable with an indicator", "table"],
        ("openesql" | "procobol", "select_list") => &["host variable", "host variable with an indicator"],
        // USING of DO CALL of WHENEVER.
        ("procobol", "param") => &["qualified", "subscripted"],
        _ => &[],
    }
}

/// The names whose classes depend on the place, so that they can have none.
fn has_classes_somewhere(book: &str, kind: &str) -> bool {
    ["", "AS", "AT", "CONNECT", "RESET", "TABLENAME"].iter().any(|before| ["procedure", "source"].iter().any(|place| !classes(book, place, before, kind).is_empty()))
}

/// The forms of one spec, in the order of the drawing, without the name of the diagram: "" for the
/// diagram at its shortest. `operands` gets the names of the operands.
fn forms_and_operands(book: &str, place: &str, e: &Element, operands: &mut BTreeSet<String>) -> Vec<String> {
    let mut f = Forms { keys: vec![String::new()], names: vec![] };
    f.walk(e, &mut String::new(), true);
    let connects = drawn(e).starts_with("EXEC SQL CONNECT");
    for (before, name) in &f.names {
        operands.insert(kind_of(name).to_string());
        let before = if connects && name == "db_name" { "CONNECT" } else { before.as_str() };
        for class in classes(book, place, before, name) {
            let form = format!("{name} ({class})");
            if !f.keys.contains(&form) {
                f.keys.push(form);
            }
        }
    }
    f.keys
}

fn forms(book: &str, place: &str, e: &Element) -> Vec<String> {
    forms_and_operands(book, place, e, &mut BTreeSet::new())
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
/// the rows which name the form says how it goes there. A row without a test answers nothing, but for a
/// defect which was seen: one way at least is `yes`.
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
            let seen = cell("state") == "defect" && WAYS.iter().any(|way| cell(way) == "yes");
            let answers = seen || (cell("state") != "no-test" && !cell("test").is_empty());
            let mut here = BTreeSet::new();
            for form in cells.get(forms).unwrap_or(&"").split("; ").filter(|f| !f.is_empty()) {
                if !here.insert(form) {
                    faults.push(format!("{name}:{}: names {form} twice", n + 2));
                }
                let open = out.entry(form.to_string()).or_insert_with(|| WAYS.into());
                if answers {
                    open.retain(|way| matches!(cell(way), "" | "not looked at"));
                }
            }
        }
    }
    (out, faults)
}

/// The keys of a list. A line is a key, and after a tab a hint for the reader, which is not checked.
fn listed(list: &str) -> Vec<String> {
    list.lines().map(|l| l.split('\t').next().unwrap().to_string()).collect()
}

/// What is wrong between the forms, the rows of the tables and the lists.
fn faults(all: &[String], tables: &[(String, String)], lists: &[(String, String)]) -> Vec<String> {
    let known: BTreeSet<&String> = all.iter().collect();
    let (named, mut out) = named(tables);
    out.extend(named.keys().filter(|k| !known.contains(k)).map(|k| format!("a row names {k}, which is no form of a diagram")));
    let mut open: BTreeMap<String, &str> = BTreeMap::new();
    for (name, list) in lists {
        for k in listed(list) {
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

/// The lists as they should be, and the keys which leave them without a row as no diagram has them any more.
/// Each list keeps those of its forms which are still open, in the order of the diagrams; an open form which is
/// on none goes to the list which has its diagram, or else to `area`.
fn written(area: &str, all: &[String], sentences: &BTreeMap<String, String>, tables: &[(String, String)], lists: &[(String, String)]) -> (BTreeMap<String, String>, Vec<String>) {
    let family = |k: &str| k.split(':').next().unwrap().to_string();
    let named = named(tables).0;
    let known: BTreeSet<&String> = all.iter().collect();
    let (mut of, mut of_family, mut gone) = (BTreeMap::new(), BTreeMap::new(), Vec::new());
    for (name, list) in lists {
        for k in listed(list) {
            if !known.contains(&k) {
                gone.push(k.clone());
            }
            of_family.entry(family(&k)).or_insert(name.clone());
            of.entry(k).or_insert(name.clone());
        }
    }
    let own = format!("{area}.txt");
    let mut out: BTreeMap<String, String> = lists.iter().map(|(name, _)| (name.clone(), String::new())).collect();
    let mut last: BTreeMap<String, String> = BTreeMap::new();
    for k in all.iter().filter(|k| !named.get(*k).is_some_and(BTreeSet::is_empty)) {
        let family = family(k);
        let name = of.get(k).or_else(|| of_family.get(&family)).unwrap_or(&own);
        let text = out.entry(name.clone()).or_default();
        text.push_str(k);
        // The shortest sentence tells the reader which diagram it is.
        if last.get(name) != Some(&family) {
            text.push_str(&format!("\t{}", sentences[&family].replace(['\t', '\n'], " ")));
            last.insert(name.clone(), family);
        }
        text.push('\n');
    }
    (out, gone)
}

#[test]
fn every_form_has_a_case_or_is_on_a_list() {
    let (all, sentences) = all_forms();
    assert!(all.iter().all(|k| !k.contains("; ") && !k.contains('\t')), "a key with what goes between two keys");
    let tables = files("design/cases", "tsv");
    if let Ok(area) = std::env::var("COBALTITE_WRITE_FORMS") {
        assert!(!area.is_empty() && area.chars().all(|c| c.is_ascii_lowercase() || c == '-'), "COBALTITE_WRITE_FORMS names an area");
        let (lists, gone) = written(&area, &all, &sentences, &tables, &files("design/open-forms", "txt"));
        let folder = root().join("design/open-forms");
        fs::create_dir_all(&folder).unwrap();
        for (name, text) in lists {
            fs::write(folder.join(name), text).unwrap();
        }
        // Not with `println!`, which shows nothing when the test passes.
        for k in gone {
            writeln!(std::io::stderr(), "gone from the lists without a row, as no diagram has it: {k}").unwrap();
        }
    }
    let lists = files("design/open-forms", "txt");
    let out = faults(&all, &tables, &lists);
    let open: usize = lists.iter().map(|(_, list)| listed(list).len()).sum();
    println!("forms: {}, open: {open}", all.len());
    assert!(out.is_empty(), "{} (design/README.md, \"Forms\"):\n{}", out.len(), out.join("\n"));
}

/// No operand is left out without a reason: each name has classes, or stands on the list of those without.
#[test]
fn every_operand_has_classes_or_a_reason() {
    let without = without_classes();
    let mut out = Vec::new();
    for book in BOOKS {
        let mut operands = BTreeSet::new();
        for (name, body) in files(&format!("crates/cobaltite-parser/tests/diagrams/{book}"), "ebnf") {
            forms_and_operands(book, "", &diagram(body.split_once("\n---").unwrap().1, &name), &mut operands);
        }
        for kind in operands {
            match (has_classes_somewhere(book, &kind), without.contains(&(book, kind.as_str()))) {
                (true, true) => out.push(format!("{book}: {kind} has classes and is on the list")),
                (false, false) => out.push(format!("{book}: {kind} has no classes and no reason")),
                _ => {}
            }
        }
    }
    assert!(out.is_empty(), "crates/cobaltite-rules/tests/every_form/without-classes.txt, {}:\n{}", out.len(), out.join("\n"));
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
    assert_eq!(of("mf", "screen", "COLOR numeric-identifier-1").len(), 4);
    assert_eq!(of("mf", "source", "DISPLAY identifier-8-when-phrase").len(), 4);
    assert_eq!(of("mf", "procedure", "SET condition-name-1"), ["", "condition-name-1 (qualified)", "condition-name-1 (subscripted)"]);
    assert_eq!(of("mf", "source", "IS condition-name-1"), [""]);
    // A name which the entry defines, and one behind a keyword.
    assert_eq!(of("mf", "working-storage", "level-number data-name-1 REDEFINES data-name-2 DEPENDING data-name-3"), ["", "data-name-3 (qualified)"]);
    assert_eq!(of("mf", "working-storage", "OF identifier-name"), [""]);
    assert_eq!(of("mf", "procedure-division", "USING data-name-1"), [""]);
    assert_eq!(of("mf", "procedure", "PERFORM procedure-name-1"), ["", "procedure-name-1 (qualified)"]);
    // Identifiers and pointers by other names, and a screen name which is defined or used.
    assert_eq!(of("mf", "procedure", "FUNCTION ABS \"(\" argument-1 \")\"").len(), 4);
    for pointer in ["pointer-1", "pointer-name-1", "thread-pointer-1", "procedure-pointer-1", "event-pointer-2"] {
        let classes = ["qualified", "subscripted"].map(|c| format!("{pointer} ({c})"));
        assert_eq!(of("mf", "procedure", &format!("SET {pointer}"))[1..], classes);
    }
    assert_eq!(of("mf", "procedure", "ACCEPT screen-name"), ["", "screen-name (qualified)"]);
    assert_eq!(of("mf", "screen", "level-number screen-name"), [""]);
    // The name of a connection.
    assert_eq!(of("openesql", "", "EXEC SQL CONNECT user AT db_name"), ["", "user (host variable)", "db_name (host variable)"]);
    assert_eq!(of("openesql", "", "EXEC SQL AT db_name COMMIT"), [""]);
    assert_eq!(of("openesql", "", "SAVEPOINT name"), [""]);
    // The same name behind AT and as a host variable: the second has the classes.
    let host = |name: &str| ["qualified", "group", "table"].map(|c| format!("{name} ({c})"));
    assert_eq!(of("procobol", "", "AT :host_variable X :host_var")[1..], host(":host_var"));
    assert_eq!(of("procobol", "", "AT :host_variable INTO :host_variable X :host_variable")[1..], host(":host_variable"));
    assert_eq!(of("openesql", "", "WHERE search_conditions")[1..], ["host variable", "host variable with an indicator", "table"].map(|c| format!("search_conditions ({c})")));
    assert_eq!(of("openesql", "", "SET column_expression").len(), 5);
}

#[test]
fn faults_of_forms_and_lists_are_found() {
    let all: Vec<String> = ["d", "d:A", "d:B"].map(String::from).into();
    let header = "id\trun\tcompiled\tjava\ttest\tstate\tforms\tcheck\tgraph\n";
    let of = |rows: &str, lists: &[&str]| {
        let lists: Vec<_> = lists.iter().enumerate().map(|(n, l)| (format!("l{n}.txt"), l.to_string())).collect();
        faults(&all, &[("old.tsv".into(), "id\tstate\nX-1\tok\n".into()), ("t.tsv".into(), format!("{header}{}", rows.replace('|', "\t")))], &lists)
    };
    let full = "X-1|yes|no|n/a|t|ok|d; d:A; d:B|yes|read\n";
    assert_eq!(of(full, &[]), Vec::<String>::new());
    assert_eq!(of("", &["d\tD\nd:A\n", "d:B\n"]), Vec::<String>::new());
    // Two rows together answer the five ways; a defect and a refusal are answers.
    assert_eq!(of("X-1|yes|not looked at|yes|t|defect|d; d:A; d:B|yes|yes\nX-2|not looked at|no|yes|t|refused|d; d:A; d:B|yes|yes\n", &[]), Vec::<String>::new());
    // A defect without a test was seen at least once.
    assert_eq!(of("X-1|yes|read|read||defect|d; d:A; d:B|read|read\n", &[]), Vec::<String>::new());
    // A row which leaves a way open does not take the form from the list.
    assert_eq!(of("X-1|yes|yes|yes|t|ok|d|yes|not looked at\n", &["d\nd:A\nd:B\n"]), Vec::<String>::new());
    for (rows, lists, message) in [
        ("", &["d\nd:A\n"][..], "d:B: no row names it"),
        ("X-1|yes|yes|yes|t|ok|d; d:A|yes|yes\nX-2|yes|yes|yes|t|ok|d:B|yes|not looked at\n", &[], "d:B: no row with a test says how it goes in graph"),
        ("X-1|yes|yes|yes|t|ok|d; d:A|yes|yes\nX-2|yes|yes|yes||no-test|d:B|yes|yes\n", &[], "how it goes in check, compiled, graph, java, run"),
        ("X-1|yes|yes|yes|t|ok|d; d:A|yes|yes\nX-2|read|read|read||unsettled|d:B|read|read\n", &[], "how it goes in check, compiled, graph, java, run"),
        ("X-1|yes|yes|yes|t|ok|d; d:A|yes|yes\nX-2|n/a|n/a|n/a||defect|d:B|n/a|n/a\n", &[], "how it goes in check, compiled, graph, java, run"),
        ("X-1|yes|no|n/a|t|ok|d; d:A; d:B; d:C|yes|read\n", &[], "a row names d:C, which is no form"),
        ("X-1|yes|no|n/a|t|ok|d; d:A; d:B; d|yes|read\n", &[], "t.tsv:2: names d twice"),
        (full, &["d:A\n"], "l0.txt: d:A has its rows"),
        (full, &["d:C\n"], "l0.txt: d:C is no form"),
        ("", &["d\nd:A\n", "d:A\nd:B\n"], "l1.txt: d:A is on l0.txt too"),
    ] {
        let found = of(rows, lists);
        assert!(found.len() == 1 && found[0].contains(message), "{message}: {found:?}");
    }
}

#[test]
fn lists_are_written() {
    let of = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let all = of(&["m/d", "m/d:A", "m/d:B", "m/e", "m/f"]);
    let sentences = ["m/d", "m/e", "m/f"].map(|f| (f.to_string(), format!("S {f}"))).into();
    let table = "id\trun\tcompiled\tjava\ttest\tstate\tforms\tcheck\tgraph\nX-1\tyes\tyes\tyes\tt\tok\tm/d:A; m/e\tyes\tyes\n";
    let lists = [("one.txt".to_string(), "m/d\tS\nm/d:A\nm/d:Z\n".to_string()), ("two.txt".to_string(), "m/e\n".to_string())];
    let (out, gone) = written("new", &all, &sentences, &[("t.tsv".into(), table.into())], &lists);
    // m/d:B goes where its diagram is, m/f to the area; m/d:Z is told of.
    let wanted = [("new.txt", "m/f\tS m/f\n"), ("one.txt", "m/d\tS m/d\nm/d:B\n"), ("two.txt", "")];
    assert_eq!(out, wanted.map(|(n, t)| (n.to_string(), t.to_string())).into());
    assert_eq!(gone, ["m/d:Z"]);
}
