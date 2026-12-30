//! Where the Java code comes from in COBOL: each line of a method keeps the statement, or the part of one, which it was
//! written for, so that a run-time error can tell `<file>:<line>:<column>`, as the interpreter does.
//! The lines leave the method with a mark before each one whose statement differs from that of
//! the line before (`take_marked`); `table` takes the marks out of the class, and tells for each
//! line of it where it comes from.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut, RangeBounds};

use cobaltite_ir::{File, Place, Position, RECORD_WORD};

/// What a mark begins with: no line of Java code does.
const MARK: char = '\u{1}';

thread_local! {
    /// The places of the statements, which the marks name by their number, for one translation.
    static PLACES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// The subscripts of each statement which are not literals, in the order in which they are evaluated.
    static SUBSCRIPTS: RefCell<HashMap<u32, Vec<Subscripted>>> = RefCell::new(HashMap::new());
}

/// A subscript of the item `name` in a table with `max` occurrences, or a part of the item, which has `max` characters; `value`
/// is the same for the same expression.
#[derive(PartialEq)]
struct Subscripted {
    name: String,
    max: String,
    value: String,
}

/// What `Cobol.told` takes off the name of an item, to tell that Java does not have what RDW does.
const WITH_RDW: &str = " RDW";

/// Notes the subscripts and the reference modification of an item for the statement `place`, for the message where one is outside
/// its table or item. [MF] The name has [`WITH_RDW`] after it where RDW lets the subscripts leave their table (`files`: those of the program).
pub(crate) fn subscripts(place: Option<u32>, p: &Place, files: &[File]) {
    let Some(place) = place else { return };
    let has_word = |from: usize| files.iter().any(|f| f.record_word.is_some() && f.record.area == p.area && f.record.address == from + RECORD_WORD);
    let name = match p.subscripts.iter().any(|s| s.within.is_some_and(|w| has_word(w.from))) {
        true => format!("{}{WITH_RDW}", p.name),
        false => p.name.clone(),
    };
    let subscripts = p.subscripts.iter().filter(|s| crate::places::literal(&s.value).is_none()).map(|s| (s.max.to_string(), format!("{:?}", s.value)));
    let part = p.part.iter().map(|part| (format!("({}", p.size / part.width), format!("{:?} {:?}", part.start, part.length)));
    for (max, value) in subscripts.chain(part) {
        let one = Subscripted { name: name.clone(), max, value };
        SUBSCRIPTS.with(|all| {
            let mut all = all.borrow_mut();
            let of_place = all.entry(place).or_default();
            if !of_place.contains(&one) {
                of_place.push(one);
            }
        });
    }
}

/// The names for a subscript outside a table with `max` occurrences, and for a part outside `(max` characters, of each `max` of the statement. Java tells how many
/// occurrences the table has, but not which one it is: where the subscripts are the same, it is the first; otherwise all are named.
fn subscripted(place: u32) -> Vec<(String, String)> {
    SUBSCRIPTS.with(|all| {
        let all = all.borrow();
        let of_place = all.get(&place).map_or(&[][..], |v| v);
        let mut out: Vec<(String, String)> = Vec::new();
        for one in of_place {
            if out.iter().any(|(max, _)| *max == one.max) {
                continue;
            }
            let alike: Vec<&Subscripted> = of_place.iter().filter(|o| o.max == one.max).collect();
            let is_same = alike.iter().all(|o| o.value == one.value);
            let mut names: Vec<&str> = Vec::new();
            for o in &alike[..if is_same { 1 } else { alike.len() }] {
                if !names.contains(&o.name.as_str()) {
                    names.push(&o.name);
                }
            }
            out.push((one.max.clone(), names.join(" or ")));
        }
        out
    })
}

/// Forgets the places of an earlier translation.
pub(crate) fn start() {
    PLACES.with(|p| p.borrow_mut().clear());
    SUBSCRIPTS.with(|s| s.borrow_mut().clear());
}

/// The number of a statement at `position` in the source `file`, unless it is in a copybook,
/// as the interpreter tells it: a file of the position without the current folder.
pub(crate) fn place(position: &Position, file: &str) -> u32 {
    let file = match &position.file {
        Some(f) => cobaltite_core::sources::from_here(f),
        None => file.to_string(),
    };
    let text = format!("{file}:{}:{}", position.line, position.column);
    PLACES.with(|p| {
        let mut p = p.borrow_mut();
        p.push(text);
        p.len() as u32 - 1
    })
}

/// The place with this number as a string constant of Java, for what a program keeps of it.
pub(crate) fn constant(place: u32) -> String {
    PLACES.with(|all| java_string(&all.borrow()[place as usize]))
}

/// The lines of a method, each with the statement which it is for, if any.
#[derive(Default)]
pub(crate) struct Lines {
    text: Vec<String>,
    places: Vec<Option<u32>>,
    /// The statement which is being written.
    pub current: Option<u32>,
}

impl Deref for Lines {
    type Target = [String];

    fn deref(&self) -> &[String] {
        &self.text
    }
}

impl DerefMut for Lines {
    fn deref_mut(&mut self) -> &mut [String] {
        &mut self.text
    }
}

impl Lines {
    pub fn push(&mut self, line: String) {
        self.text.push(line);
        self.places.push(self.current);
    }

    pub fn pop(&mut self) -> Option<String> {
        self.places.pop();
        self.text.pop()
    }

    pub fn truncate(&mut self, len: usize) {
        self.text.truncate(len);
        self.places.truncate(len);
    }

    pub fn insert(&mut self, at: usize, line: String) {
        self.text.insert(at, line);
        self.places.insert(at, self.current);
    }

    /// Lines without a statement, as comments, put in at `range`.
    pub fn splice(&mut self, range: std::ops::Range<usize>, lines: impl IntoIterator<Item = String>) {
        let lines: Vec<String> = lines.into_iter().collect();
        let count = lines.len();
        self.text.splice(range.clone(), lines);
        self.places.splice(range, std::iter::repeat_n(None, count));
    }

    /// The lines, with their statements.
    pub fn drain(&mut self, range: impl RangeBounds<usize> + Clone) -> Vec<(String, Option<u32>)> {
        let places: Vec<Option<u32>> = self.places.drain(range.clone()).collect();
        self.text.drain(range).zip(places).collect()
    }

    /// Lines with their statements.
    pub fn extend(&mut self, lines: impl IntoIterator<Item = (String, Option<u32>)>) {
        for (line, place) in lines {
            self.text.push(line);
            self.places.push(place);
        }
    }

    pub fn set_place(&mut self, line: usize, place: Option<u32>) {
        self.places[line] = place;
    }

    /// All lines, with a mark before each whose statement is not that of the line before.
    pub fn take_marked(&mut self) -> Vec<String> {
        let places = std::mem::take(&mut self.places);
        let mut out = Vec::new();
        let mut last = None;
        for (line, place) in std::mem::take(&mut self.text).into_iter().zip(places) {
            if place != last {
                out.push(mark(place));
                last = place;
            }
            out.push(line);
        }
        if last.is_some() {
            out.push(mark(None));
        }
        out
    }
}

/// The line which tells that those after it are for the statement `place`.
pub(crate) fn mark(place: Option<u32>) -> String {
    match place {
        Some(p) => format!("{MARK}{p}"),
        None => format!("{MARK}-"),
    }
}

/// Whether a line is a mark, with the space before it which other code gave it.
pub(crate) fn is_mark(line: &str) -> bool {
    line.trim_start().starts_with(MARK)
}

/// The lines of a class without the marks, and the table which tells where each line comes from:
/// a line of Java, counted from 1, and the place of the statement from it on, or `-` for none,
/// each on a line of its own; and the subscripts of these statements: the same line of Java, the number of occurrences and
/// the item.
pub(crate) fn table(lines: Vec<String>) -> (Vec<String>, String, String) {
    let mut out = Vec::new();
    let (mut table, mut subscripts) = (String::new(), String::new());
    // The line of Java which comes next.
    let mut at = 1;
    let mut pending: Option<Option<u32>> = None;
    let mut last: Option<Option<u32>> = None;
    for line in lines {
        if is_mark(&line) {
            pending = Some(line.trim_start().trim_start_matches(MARK).parse().ok());
            continue;
        }
        if let Some(place) = pending.take().filter(|p| last != Some(*p)) {
            let text = place.map_or_else(|| "-".to_string(), |p| PLACES.with(|all| all.borrow()[p as usize].clone()));
            table.push_str(&format!("{at} {text}\n"));
            place.map_or(Vec::new(), subscripted).iter().for_each(|(max, names)| subscripts.push_str(&format!("{at} {max} {names}\n")));
            last = Some(place);
        }
        // A line can have several lines of Java in it.
        at += line.split('\n').count();
        out.push(line);
    }
    (out, table, subscripts)
}

/// The fields of the class which have the places and the subscripts.
pub(crate) fn fields(table: &str, subscripts: &str) -> Vec<String> {
    let lines = "Where its lines come from in COBOL, for the messages of errors (see Cobol.where): a line of Java and the statement from there on, or - for none.";
    let items = "The subscripts in the statements of COBOL_LINES, for the message of one outside its table: the line of Java there, how many occurrences there are, and the item; with ( before the number, those of reference modification and the characters of the item.";
    let mut out = if table.is_empty() {
        // A program without a statement has the field too: the runtime knows its classes by it.
        vec![String::new(), format!("    /** {lines} */"), "    static final String[] COBOL_LINES = {};".to_string()]
    } else {
        field("COBOL_LINES", lines, table)
    };
    out.extend(field("COBOL_SUBSCRIPTS", items, subscripts));
    out
}

/// The field `name` of the class which has the table, if there is one: in strings of fewer characters
/// than a constant of Java can have.
fn field(name: &str, what: &str, table: &str) -> Vec<String> {
    if table.is_empty() {
        return Vec::new();
    }
    let mut chunks = vec![String::new()];
    for line in table.split_inclusive('\n') {
        if chunks.last().is_some_and(|c| c.len() + line.len() > 20_000) {
            chunks.push(String::new());
        }
        chunks.last_mut().expect("there is one").push_str(line);
    }
    let mut out = vec![
        String::new(),
        format!("    /** {what} */"),
        format!("    static final String[] {name} = {{"),
    ];
    // Each a line of its own, and a string of the array for each chunk.
    for c in &chunks {
        let all: Vec<String> = c.split_inclusive('\n').map(java_string).collect();
        let last = all.len() - 1;
        out.extend(all.into_iter().enumerate().map(|(i, s)| format!("        {s}{}", if i == last { "," } else { " +" })));
    }
    out.push("    };".into());
    out
}

/// A string constant of Java.
fn java_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            ' '..='~' => out.push(c),
            _ => c.encode_utf16(&mut [0; 2]).iter().for_each(|u| out.push_str(&format!("\\u{u:04x}"))),
        }
    }
    out + "\""
}
