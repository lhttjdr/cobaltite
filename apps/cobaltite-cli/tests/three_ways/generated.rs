//! Programs made from the statements and the kinds of their operands: usage, sign and size, and the place of the item
//! (alone, in a group, an element of a table, LINKAGE, EXTERNAL, LOCAL-STORAGE, a part by reference modification).
//!
//! Each statement meets each kind of target [`ROUNDS`] times, with a source and with places chosen by a fixed seed, so that the
//! programs are the same in each run. One such meeting is a [`Snippet`]: a program of its own, with what it calls. Many of them go
//! into one source, whose first program calls them in turn; when that source shows a difference, or does not come to its end, each
//! snippet runs alone.

use std::collections::HashSet;

/// How often each statement meets each kind of target, in each dialect.
const ROUNDS: usize = 3;

/// What the first program of [`together`] shows last.
pub const END: &str = "== END";

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((x ^ (x >> 31)) % n as u64) as usize
    }

    fn one<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len())]
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Class {
    Number,
    Text,
}

struct Kind {
    name: &'static str,
    description: &'static str,
    values: &'static [&'static str],
    class: Class,
}

const fn number(name: &'static str, description: &'static str, values: &'static [&'static str]) -> Kind {
    Kind { name, description, values, class: Class::Number }
}

const fn text(name: &'static str, description: &'static str, values: &'static [&'static str]) -> Kind {
    Kind { name, description, values, class: Class::Text }
}

const KINDS: &[Kind] = &[
    number("display", "PIC 9(3)", &["7", "250", "0"]),
    number("display-signed", "PIC S9(4)V99", &["-12.34", "1234.5"]),
    number("display-leading", "PIC S9(3) SIGN LEADING", &["-45", "8"]),
    number("display-separate", "PIC S9(3) SIGN TRAILING SEPARATE", &["-45", "8"]),
    number("display-scaled", "PIC 9(3)PP", &["1200"]),
    number("comp-2-bytes", "PIC S9(4) COMP", &["-1234", "3"]),
    number("comp-unsigned", "PIC 9(9) COMP", &["70000", "1"]),
    number("comp-decimals", "PIC S9(5)V99 COMP", &["-12.5", "300.25"]),
    number("comp-8-bytes", "PIC S9(18) COMP", &["-123456789012", "5"]),
    number("comp-5", "PIC S9(9) COMP-5", &["-70000", "300"]),
    number("comp-5-unsigned", "PIC 9(4) COMP-5", &["300", "2"]),
    number("comp-x", "PIC 9(4) COMP-X", &["300", "2"]),
    number("packed", "PIC S9(5)V99 COMP-3", &["-12.25", "42"]),
    number("packed-unsigned", "PIC 9(4) COMP-3", &["42", "1"]),
    number("float", "COMP-1", &["-2.5", "3"]),
    number("double", "COMP-2", &["1.25", "-7"]),
    text("text", "PIC X(5)", &["'A1 b'", "'12'", "'-3'"]),
    text("text-right", "PIC X(5) JUSTIFIED RIGHT", &["'xy'"]),
    text("letters", "PIC A(4)", &["'Ab'"]),
    text("edited", "PIC ZZ,ZZ9.99-", &["-12.5", "1234"]),
    text("edited-text", "PIC XXBXX", &["'abcd'"]),
    text("national", "PIC N(3)", &["N'ab'"]),
];

/// The place of an item.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Alone,
    Field,
    Element,
    ElementByItem,
    ElementByExpression,
    Redefined,
    Linkage,
    LinkageElement,
    External,
    Local,
    Part,
}

const PLACES: &[Place] = &[
    Place::Alone,
    Place::Field,
    Place::Element,
    Place::ElementByItem,
    Place::ElementByExpression,
    Place::Redefined,
    Place::Linkage,
    Place::LinkageElement,
    Place::External,
    Place::Local,
    Place::Part,
];

/// The name of a statement; what it is of source `{s}` and target `{t}`; the statements of the program SUB which it calls, for a
/// parameter A described as the target, or as the source with `s:` before them.
const STATEMENTS: &[(&str, &str, &str)] = &[
    ("move", "MOVE {s} TO {t}", ""),
    ("move-literal", "MOVE 123 TO {t}", ""),
    ("move-spaces", "MOVE SPACES TO {t}", ""),
    ("move-zero", "MOVE ZERO TO {t}", ""),
    ("move-high", "MOVE HIGH-VALUES TO {t}", ""),
    ("add", "ADD {s} TO {t}", ""),
    ("add-giving", "ADD {s} 1.5 GIVING {t} ROUNDED", ""),
    ("subtract", "SUBTRACT {s} FROM {t} ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FINE' END-SUBTRACT", ""),
    ("multiply", "MULTIPLY {s} BY {t} ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FINE' END-MULTIPLY", ""),
    ("divide-into", "DIVIDE {s} INTO {t} ON SIZE ERROR DISPLAY 'SIZE' NOT ON SIZE ERROR DISPLAY 'FINE' END-DIVIDE", ""),
    ("divide-remainder", "DIVIDE {s} BY 7 GIVING {t} REMAINDER R ON SIZE ERROR DISPLAY 'SIZE' END-DIVIDE DISPLAY R", ""),
    ("compute", "COMPUTE {t} = {s} * 3 - 1", ""),
    ("compute-rounded", "COMPUTE {t} ROUNDED = ({s} + {t}) / 7 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE", ""),
    ("compute-power", "COMPUTE {t} = {s} ** 2 ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE", ""),
    ("relation", "IF {s} < {t} DISPLAY 'LESS' END-IF IF {s} = {t} DISPLAY 'EQUAL' END-IF IF {s} > {t} DISPLAY 'GREATER' END-IF", ""),
    ("relation-literal", "IF {t} = 12 DISPLAY 'TWELVE' END-IF IF {t} > ZERO DISPLAY 'MORE' END-IF IF {t} = SPACES DISPLAY 'SPACES' END-IF", ""),
    ("class", "IF {t} IS NUMERIC DISPLAY 'NUMERIC' ELSE DISPLAY 'NOT' END-IF", ""),
    ("class-letters", "IF {t} IS ALPHABETIC DISPLAY 'LETTERS' ELSE DISPLAY 'NOT' END-IF", ""),
    ("evaluate", "EVALUATE {s} WHEN {t} DISPLAY 'SAME' WHEN 1 THRU 50 DISPLAY 'BETWEEN' WHEN OTHER DISPLAY 'OTHER' END-EVALUATE", ""),
    ("initialize", "INITIALIZE {t}", ""),
    ("initialize-replacing", "INITIALIZE {t} REPLACING NUMERIC DATA BY 5 ALPHANUMERIC DATA BY 'q'", ""),
    ("perform-varying", "PERFORM VARYING {t} FROM 1 BY 1 UNTIL {t} > 3 DISPLAY {t} END-PERFORM", ""),
    ("perform-times", "PERFORM {t} TIMES ADD 1 TO R END-PERFORM DISPLAY R", ""),
    ("string", "STRING {s} DELIMITED BY SIZE '/' DELIMITED BY SIZE INTO {t} ON OVERFLOW DISPLAY 'OVER' END-STRING", ""),
    ("unstring", "UNSTRING {s} DELIMITED BY '1' INTO {t} COUNT IN R ON OVERFLOW DISPLAY 'OVER' END-UNSTRING DISPLAY R", ""),
    ("inspect-tallying", "INSPECT {t} TALLYING R FOR ALL '1' DISPLAY R", ""),
    ("inspect-replacing", "INSPECT {t} REPLACING ALL '1' BY '9' FIRST ' ' BY '0'", ""),
    ("inspect-converting", "INSPECT {t} CONVERTING 'Ab1' TO 'xy2'", ""),
    ("accept", "ACCEPT {t}", ""),
    ("function-max", "COMPUTE {t} = FUNCTION MAX({s} 3) + FUNCTION ABS({s})", ""),
    ("function-upper", "MOVE FUNCTION UPPER-CASE({s}) TO {t}", ""),
    ("function-length", "MOVE FUNCTION LENGTH({s}) TO {t}", ""),
    ("move-to-return-code", "MOVE {t} TO RETURN-CODE DISPLAY RETURN-CODE", ""),
    ("move-from-return-code", "MOVE 77 TO RETURN-CODE MOVE RETURN-CODE TO {t} MOVE 0 TO RETURN-CODE", ""),
    ("call-reference", "CALL '{sub}' USING {t}", "DISPLAY A MOVE {v} TO A GOBACK."),
    ("call-reference-twice", "CALL '{sub}' USING {t} {t}", "DISPLAY A MOVE {v} TO B DISPLAY A GOBACK."),
    ("call-content", "CALL '{sub}' USING BY CONTENT {t}", "DISPLAY A MOVE {v} TO A DISPLAY A GOBACK."),
    ("call-returning", "CALL '{sub}' USING {s} RETURNING {t}", "MOVE {v} TO B GOBACK."),
    ("call-giving", "CALL '{sub}' GIVING {t}", "GOBACK GIVING 7."),
    ("goback-giving", "CALL '{sub}' USING {t} DISPLAY RETURN-CODE", "GOBACK GIVING A."),
    ("call-name-in-item", "MOVE '{sub}' TO P CALL P USING {t}", "DISPLAY A MOVE {v} TO A EXIT PROGRAM."),
];

#[derive(Clone, Debug)]
pub struct Snippet {
    /// `<dialect> <statement> <target> <its place> from <source> <its place>`.
    pub name: String,
    pub dialect: String,
    /// The programs of it, the first being `{id}`, which the first of the source calls; the others start with `{id}` too.
    text: String,
}

/// An item of a snippet: its description, the statements before, how the statement names it, and the item around it.
struct Item {
    data: String,
    linkage: String,
    local: String,
    before: String,
    name: String,
    whole: String,
    /// The 01 which is passed for one in LINKAGE.
    argument: Option<String>,
}

/// `x` is S or T.
fn item(x: &str, kind: &Kind, place: Place, value: &str) -> Item {
    let d = kind.description;
    let mut item = Item { data: String::new(), linkage: String::new(), local: String::new(), before: String::new(), name: format!("{x}V"), whole: format!("{x}G"), argument: None };
    let alone = format!("01 {x}V {d}.\n");
    let table = format!("01 {x}G.\n   05 {x}V {d} OCCURS 3.\n");
    match place {
        Place::Alone | Place::Part => item.data = alone,
        Place::Field => {
            item.data = format!("01 {x}G.\n   05 FILLER PIC X VALUE '<'.\n   05 {x}V {d}.\n   05 FILLER PIC X VALUE '>'.\n");
            item.name = format!("{x}V OF {x}G");
        }
        Place::Element | Place::ElementByItem | Place::ElementByExpression => {
            item.data = table;
            item.name = format!("{x}V ({})", if place == Place::Element { "2" } else if place == Place::ElementByItem { "I" } else { "I + 1" });
        }
        Place::Redefined => item.data = format!("01 {x}G.\n   05 {x}R PIC X(20).\n   05 {x}V REDEFINES {x}R {d}.\n"),
        Place::Linkage => {
            item.data = format!("01 {x}W {d}.\n");
            item.linkage = alone;
            item.argument = Some(format!("{x}W"));
        }
        Place::LinkageElement => {
            item.data = format!("01 {x}W.\n   05 {x}E {d} OCCURS 3.\n");
            item.linkage = table;
            item.name = format!("{x}V (I)");
            item.argument = Some(format!("{x}W"));
        }
        // A name of its own: other programs of the run have other items.
        Place::External => {
            item.name = format!("{x}{{id}}");
            item.data = format!("01 {} {d} EXTERNAL.\n", item.name);
        }
        Place::Local => item.local = alone,
    }
    if item.data.contains(&format!("01 {x}G")) || place == Place::LinkageElement {
        item.before = if place == Place::Field { String::new() } else { format!("MOVE SPACES TO {x}G ") };
        if matches!(place, Place::Element | Place::ElementByItem | Place::ElementByExpression | Place::LinkageElement) {
            item.before.push_str(&(1..=3).map(|i| format!("MOVE {value} TO {x}V ({i}) ")).collect::<String>());
        }
    } else {
        item.whole = item.name.clone();
    }
    item.before.push_str(&format!("MOVE {value} TO {}\n", item.name));
    if place == Place::Part {
        item.name = format!("{x}V (2:2)");
    }
    item
}

fn snippet(dialect: &str, statement: &(&str, &str, &str), target: (&Kind, Place, &str), source: (&Kind, Place, &str)) -> Snippet {
    let (name, form, sub) = statement;
    let (t, s) = (item("T", target.0, target.1, target.2), item("S", source.0, source.1, source.2));
    let has_source = form.contains("{s}");
    let mut title = format!("{dialect} {name} {} {:?}", target.0.name, target.1);
    let used: Vec<&Item> = if has_source { vec![&t, &s] } else { vec![&t] };
    if has_source {
        title.push_str(&format!(" from {} {:?}", source.0.name, source.1));
    }
    let own = |f: fn(&Item) -> &String| used.iter().map(|i| f(i).as_str()).collect::<String>();
    let does = form.replace("{s}", &s.name).replace("{t}", &t.name).replace("{sub}", "{id}C");
    let shown: String = used.iter().map(|i| format!("DISPLAY {} '|' {} '|'\n", i.name, i.whole)).collect();
    let body = format!("{}{does}\n{shown}", used.iter().map(|i| i.before.as_str()).collect::<String>());
    let common = "01 I PIC 9(4) COMP VALUE 1.\n01 R PIC S9(5) VALUE 0.\n01 P PIC X(8).\n".replace("VALUE 1.", if form.contains("(I)") || t.name.contains("(I)") || s.name.contains("(I)") { "VALUE 2." } else { "VALUE 1." });
    let local = match own(|i| &i.local) {
        l if l.is_empty() => l,
        l => format!("LOCAL-STORAGE SECTION.\n{l}"),
    };
    let arguments: Vec<&str> = used.iter().filter_map(|i| i.argument.as_deref()).collect();
    let start = |id: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n");
    // Those in LINKAGE come from a program above.
    let in_storage = |is: bool| used.iter().filter(|i| i.argument.is_some() == is).map(|i| i.data.as_str()).collect::<String>();
    let mut text = if arguments.is_empty() {
        format!("{}{common}{}{local}PROCEDURE DIVISION.\n{body}GOBACK.\nEND PROGRAM {{id}}.\n", start("{id}"), in_storage(false))
    } else {
        let parameters: Vec<String> = arguments.iter().map(|a| if a.starts_with('T') { "TV" } else { "SV" }).zip(used.iter().filter(|i| i.argument.is_some())).map(|(v, i)| if i.whole.ends_with('G') { i.whole.clone() } else { v.to_string() }).collect();
        format!(
            "{}{}PROCEDURE DIVISION.\nCALL '{{id}}L' USING {}\nDISPLAY {} '|'\nGOBACK.\nEND PROGRAM {{id}}.\n{}{common}{}{local}LINKAGE SECTION.\n{}PROCEDURE DIVISION USING {}.\n{body}GOBACK.\nEND PROGRAM {{id}}L.\n",
            start("{id}"),
            in_storage(true),
            arguments.join(" "),
            arguments.join(" "),
            start("{id}L"),
            in_storage(false),
            own(|i| &i.linkage),
            parameters.join(" "),
        )
    };
    if !sub.is_empty() {
        let (a, b, header) = match *name {
            "call-returning" => (source.0.description, target.0.description, "USING A RETURNING B"),
            "call-reference-twice" => (target.0.description, target.0.description, "USING A B"),
            "call-giving" => ("PIC X", "PIC X", ""),
            _ => (target.0.description, "PIC X", "USING A"),
        };
        let linkage = if header.is_empty() { String::new() } else { format!("LINKAGE SECTION.\n01 A {a}.\n{}", if header.contains('B') { format!("01 B {b}.\n") } else { String::new() }) };
        text.push_str(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {{id}}C.\nDATA DIVISION.\n{linkage}PROCEDURE DIVISION {header}.\n{}\nEND PROGRAM {{id}}C.\n", sub.replace("{v}", target.0.values.last().unwrap())));
    }
    Snippet { name: title, dialect: dialect.into(), text }
}

/// All snippets, each once.
pub fn snippets() -> Vec<Snippet> {
    let mut all = Vec::new();
    let mut seen = HashSet::new();
    for (d, dialect) in ["MF", "IBM", "GC"].into_iter().enumerate() {
        for (n, statement) in STATEMENTS.iter().enumerate() {
            for (k, kind) in KINDS.iter().enumerate() {
                // Each has a seed of its own: one which is added changes no other.
                let mut r = Random(((d * 1000 + n) * 1000 + k) as u64);
                for _ in 0..ROUNDS {
                    let place = |r: &mut Random, kind: &Kind| loop {
                        let p = *r.one(PLACES);
                        if p != Place::Part || kind.class == Class::Text {
                            return p;
                        }
                    };
                    let (to, source) = (place(&mut r, kind), r.one(KINDS));
                    let from = place(&mut r, source);
                    let made = snippet(dialect, statement, (kind, to, r.one(kind.values)), (source, from, r.one(source.values)));
                    if seen.insert(made.name.clone()) {
                        all.push(made);
                    }
                }
            }
        }
    }
    all
}

/// One source with these snippets, which are of one dialect.
pub fn together(snippets: &[&Snippet]) -> String {
    let calls: String = (0..snippets.len()).map(|i| format!("DISPLAY '== {i}'\nCALL 'G{i}X'\nMOVE 0 TO RETURN-CODE\n")).collect();
    let programs: String = snippets.iter().enumerate().map(|(i, s)| s.text.replace("{id}", &format!("G{i}X"))).collect();
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n{calls}DISPLAY '{END}'\nGOBACK.\nEND PROGRAM MAIN.\n{programs}")
}
