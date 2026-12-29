//! Where the Java code comes from in COBOL: each line of a method keeps the statement, or the part of one, which it was
//! written for, so that a run-time error can tell `<file>:<line>:<column>`, as the interpreter does.
//! The lines leave the method with a mark before each one whose statement differs from that of
//! the line before (`take_marked`); `table` takes the marks out of the class, and tells for each
//! line of it where it comes from.

use std::cell::RefCell;
use std::ops::{Deref, DerefMut, RangeBounds};

use cobaltite_ir::Position;

/// What a mark begins with: no line of Java code does.
const MARK: char = '\u{1}';

thread_local! {
    /// The places of the statements, which the marks name by their number, for one translation.
    static PLACES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Forgets the places of an earlier translation.
pub(crate) fn start() {
    PLACES.with(|p| p.borrow_mut().clear());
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
/// each on a line of its own.
pub(crate) fn table(lines: Vec<String>) -> (Vec<String>, String) {
    let mut out = Vec::new();
    let mut table = String::new();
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
            last = Some(place);
        }
        // A line can have several lines of Java in it.
        at += line.split('\n').count();
        out.push(line);
    }
    (out, table)
}

/// The field of the class which has the table, if there is one: in strings of fewer characters
/// than a constant of Java can have.
pub(crate) fn field(table: &str) -> Vec<String> {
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
        "    /** Where its lines come from in COBOL, for the messages of errors (see Cobol.where): a line of Java and the statement from there on, or - for none. */".to_string(),
        "    static final String[] COBOL_LINES = {".to_string(),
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
