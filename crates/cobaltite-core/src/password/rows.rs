//! The passwords of the statements of SQL Server and Db2, by the list `rows.txt`: which clause, function or procedure has one, and
//! where. `SecretRows` of `CobolSql.java` reads alike.
//!
//! A text is read by its pieces. Where parts are joined with `+` or `||`, and in the text of a dynamic statement, the literals and
//! what stands between them are put together to the text which the database gets, and that one is read, so that a password which
//! begins in one literal and ends in another is found; each of its characters keeps the place it has in the statement.

use super::{host_at, in_part, quoted_at, Kind, Part, HIDDEN_PART};
use std::ops::Range;
use std::sync::OnceLock;

/// The list, a row a line.
pub const ROWS: &str = include_str!("rows.txt");

/// An argument with a password: its number, its part between semicolons, its name if no `parameter` has it, and what it is.
#[derive(Clone, Copy, Debug)]
struct Slot {
    argument: usize,
    part: usize,
    name: &'static str,
    is: Part,
}

#[derive(Debug, Default)]
struct Rows {
    assigned: Vec<(&'static str, Part)>,
    /// With the word which has to be before it, or "".
    options: Vec<(&'static str, &'static str, Part)>,
    parameters: Vec<(&'static str, Part)>,
    functions: Vec<(&'static str, Vec<Slot>)>,
    procedures: Vec<(&'static str, Vec<Slot>)>,
}

fn shape(word: &'static str) -> (Part, &'static str) {
    match word.as_bytes().first() {
        Some(b'c') => (Part::Other, &word[1..]),
        Some(b'u') => (Part::Url, &word[1..]),
        Some(b's') => (Part::Statement, &word[1..]),
        _ => (Part::Password, word),
    }
}

fn rows() -> &'static Rows {
    static ALL: OnceLock<Rows> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Rows::default();
        for line in ROWS.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let words: Vec<&'static str> = line.split(' ').collect();
            let slots = || {
                let slot = |w: &&'static str| {
                    let (is, number) = shape(w);
                    let (number, name) = number.split_once('@').unwrap_or((number, ""));
                    let (argument, part) = number.split_once('.').unwrap_or((number, "1"));
                    Slot { argument: argument.parse().expect("a number"), part: part.parse().expect("a number"), name, is }
                };
                words[2..].iter().map(slot).collect::<Vec<Slot>>()
            };
            // The place of a value has no number.
            let (names, is) = match words.last() {
                Some(&"c") => (&words[1..words.len() - 1], Part::Other),
                _ => (&words[1..], Part::Password),
            };
            match words[0] {
                "assigned" => all.assigned.push((names[0], is)),
                "option" => all.options.push((if names.len() > 1 { names[0] } else { "" }, names[names.len() - 1], is)),
                "parameter" => all.parameters.push((names[0], is)),
                "function" => all.functions.push((words[1], slots())),
                "procedure" => all.procedures.push((words[1], slots())),
                other => unreachable!("{other} in rows.txt"),
            }
        }
        all
    })
}

/// Whether a text can have a password by the list.
pub(super) fn may_have(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    let r = rows();
    let has = |name: &str| upper.contains(name);
    r.assigned.iter().chain(&r.parameters).any(|(n, _)| has(n)) || r.options.iter().any(|(_, n, _)| has(n)) || r.functions.iter().chain(&r.procedures).any(|(n, _)| has(n))
}

/// The names of the clauses and options with a password.
pub(super) fn clauses() -> impl Iterator<Item = &'static str> {
    rows().assigned.iter().map(|(n, _)| *n).chain(rows().options.iter().map(|(_, n, _)| *n))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PieceKind {
    Word,
    Quoted,
    Host,
    /// Any other character; `|` for `||`, and `=` for `=>` too.
    Mark(char),
}

#[derive(Clone, Debug)]
struct Piece {
    range: Range<usize>,
    kind: PieceKind,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '@' | '#' | '$' | HIDDEN_PART)
}

/// The end of the comment which `text` begins with. In SQL Server and Db2 one can have another in it, in Oracle not: where they do not
/// close evenly, the first end counts.
fn comment_end(text: &str) -> usize {
    let mut depth = 0;
    let mut at = 0;
    while let Some(i) = text[at..].find("/*").into_iter().chain(text[at..].find("*/")).min() {
        depth += if text[at + i..].starts_with("/*") { 1 } else { -1 };
        at += i + 2;
        if depth == 0 {
            return at;
        }
    }
    text.find("*/").map_or(text.len(), |i| i + 2)
}

fn pieces(text: &str) -> Vec<Piece> {
    let mut found: Vec<Piece> = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let mark = |c: char, length: usize| (at..at + length, PieceKind::Mark(c), at + length);
        let (range, kind, next) = match c {
            _ if c.is_whitespace() => {
                at += c.len_utf8();
                continue;
            }
            '/' if rest.starts_with("/*") => {
                at += comment_end(rest);
                continue;
            }
            '-' if rest.starts_with("--") => {
                at += rest.find('\n').unwrap_or(rest.len());
                continue;
            }
            '\'' | '"' | '[' => {
                // N'...' and the like: the prefix is no word of its own.
                let q = quoted_at(text, at, c);
                while q.start < at && found.last().is_some_and(|p| p.range.start >= q.start) {
                    found.pop();
                }
                (q.content, PieceKind::Quoted, q.next)
            }
            ':' if rest.starts_with(":=") => mark(':', 2),
            ':' => {
                let (end, next) = host_at(text, at);
                if text[at + 1..end].trim().is_empty() { mark(':', 1) } else { (at..end, PieceKind::Host, next) }
            }
            '|' if rest.starts_with("||") => mark('|', 2),
            '=' if rest.starts_with("=>") => mark('=', 2),
            _ if is_word(c) => {
                if rest.get(.."END-EXEC".len()).is_some_and(|w| w.eq_ignore_ascii_case("END-EXEC")) {
                    break;
                }
                let end = at + rest.find(|c| !is_word(c)).unwrap_or(rest.len());
                (at..end, PieceKind::Word, end)
            }
            _ => mark(c, c.len_utf8()),
        };
        found.push(Piece { range, kind });
        at = next;
    }
    found
}

/// Where a character of a text which is read has its place in the statement.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Place {
    at: Range<usize>,
    of: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// A literal, or the statement itself.
    Text,
    /// All of a host variable.
    Host,
    /// Something else which stands between literals, as a variable of Transact-SQL: it is no password.
    Other,
}

/// NAME(...) or EXEC NAME ..., in whose arguments the reading is.
struct Call {
    slots: &'static [Slot],
    /// How many parentheses are open within its arguments.
    depth: usize,
    in_parentheses: bool,
    is_procedure: bool,
    argument: usize,
    part: usize,
    /// Whether its argument is `@name = value`, whose place says nothing.
    is_named: bool,
}

#[derive(Default)]
struct Reader<'a> {
    /// The statement.
    whole: &'a str,
    out: Vec<(Range<usize>, Part, Kind)>,
    /// The variables of Transact-SQL, `@P`, which are used where a password is, or a text with one, as a connection string.
    variables: Vec<(String, Part)>,
    /// Where the literals of the statement begin which can have a statement in them.
    opened: Vec<usize>,
    /// Whether each host variable which can hold a statement is told.
    holders: bool,
}

/// What a word at the place `i` begins: a query or a change of rows, in which NAME = value is a column of the program and a literal
/// is a value; or another statement, `Some(false)`. Transact-SQL needs nothing between two statements.
fn begins(upper: &dyn Fn(usize) -> String, i: usize) -> Option<bool> {
    let next = || upper(i + 1);
    match upper(i).as_str() {
        "SELECT" | "INSERT" | "UPDATE" | "DELETE" | "MERGE" | "VALUES" | "FETCH" => Some(true),
        "CREATE" | "ALTER" | "BACKUP" | "RESTORE" | "EXEC" | "EXECUTE" | "EXECSP" | "CALL" | "PREPARE" | "DECLARE" => Some(false),
        "COPY" if next() == "INTO" => Some(false),
        "SET" if next() == "ENCRYPTION" => Some(false),
        _ => None,
    }
}

/// The words which can be before the name of a procedure which is executed.
const EXECUTES: [&str; 5] = ["EXEC", "EXECUTE", "EXECSP", "CALL", "SQL"];
/// The words which can be in the place of a value and are none.
const NO_VALUES: [&str; 7] = ["NULL", "DEFAULT", "OUTPUT", "OUT", "IN", "INOUT", "WITH"];

fn read(text: &str, holders: bool) -> Reader<'_> {
    let places: Vec<Place> = (0..text.len()).map(|i| Place { at: i..i + 1, of: Source::Text }).collect();
    let mut variables = Vec::new();
    loop {
        let known = variables.len();
        let mut r = Reader { whole: text, variables, holders, ..Default::default() };
        r.read(text, &places, true);
        // What a variable gets is before its use, and can be another variable.
        if r.variables.len() == known {
            return r;
        }
        variables = r.variables;
    }
}

/// The passwords of a statement by the list. `holders`: also each host variable which can hold a statement.
pub(super) fn of(text: &str, holders: bool) -> Vec<(Range<usize>, Part, Kind)> {
    if holders || may_have(text) { read(text, holders).out } else { Vec::new() }
}

/// Where the literals of a statement begin which can have a statement in them.
pub(super) fn opened(text: &str) -> Vec<usize> {
    read(text, false).opened
}

/// The places of the parameter markers `?` of a statement.
pub(super) fn markers(text: &str) -> Vec<Range<usize>> {
    pieces(text).into_iter().filter(|p| p.kind == PieceKind::Mark('?')).map(|p| p.range).collect()
}

impl Reader<'_> {
    /// Reads `text`, whose byte `i` is at `places[i]` of the statement. `is_outer`: it is the statement, not one in its literals.
    fn read(&mut self, text: &str, places: &[Place], is_outer: bool) {
        let all = pieces(text);
        let upper = |i: usize| all.get(i).filter(|p| p.kind == PieceKind::Word).map(|p| text[p.range.clone()].to_uppercase()).unwrap_or_default();
        let is_mark = |i: usize, c: char| all.get(i).is_some_and(|p| p.kind == PieceKind::Mark(c));
        let is_value = |i: usize| all.get(i).is_some_and(|p| p.kind == PieceKind::Quoted || p.kind == PieceKind::Host && is_outer);
        let r = rows();
        // Whether the reading is in a query or a change of rows (`begins`), and whether it was before each parenthesis which is open.
        let mut is_of_rows = false;
        let mut outside: Vec<bool> = Vec::new();
        let mut calls: Vec<Call> = Vec::new();
        let mut depth: usize = 0;
        // Up to here the literals were read, as parts of one text.
        let mut joined_to = 0;
        let mut i = 0;
        while let Some(piece) = all.get(i) {
            if let PieceKind::Mark(c) = piece.kind {
                match c {
                    '(' => {
                        depth += 1;
                        outside.push(is_of_rows);
                    }
                    ')' => {
                        depth = depth.saturating_sub(1);
                        is_of_rows = outside.pop().unwrap_or(is_of_rows);
                        while calls.last().is_some_and(|c| c.depth > depth) {
                            calls.pop();
                        }
                    }
                    ',' => {
                        if let Some(c) = calls.last_mut().filter(|c| c.depth == depth) {
                            (c.argument, c.part, c.is_named) = (c.argument + 1, 1, false);
                        }
                    }
                    ';' => match calls.last_mut() {
                        Some(c) if c.depth == depth && c.in_parentheses => c.part += 1,
                        Some(c) if c.depth == depth => {
                            calls.pop();
                        }
                        _ => is_of_rows = false,
                    },
                    '?' if is_outer => {
                        if let Some(is) = slot(&calls).or((self.holders && !is_of_rows).then_some(Part::Statement)) {
                            self.out.push((piece.range.clone(), is, Kind::Host));
                        }
                    }
                    _ => {}
                }
                i += 1;
                continue;
            }
            let word = upper(i);
            is_of_rows = begins(&upper, i).unwrap_or(is_of_rows);
            // The value of a parameter, of a clause and of an option.
            let mut value = None;
            if !word.is_empty() && is_mark(i + 1, '=') {
                let of_procedure = calls.last().is_some_and(|c| c.is_procedure && c.depth == depth);
                if let Some(s) = calls.last().filter(|_| of_procedure).and_then(|c| c.slots.iter().find(|s| !s.name.is_empty() && word.trim_start_matches('@') == s.name)) {
                    value = Some((i + 2, s.is));
                } else if word.starts_with('@') || of_procedure {
                    value = r.parameters.iter().find(|(n, _)| word.contains(n)).map(|(_, is)| (i + 2, *is));
                    value = value.or_else(|| self.variable(&word).map(|is| (i + 2, is)));
                    // SELECT @S = 'CREATE LOGIN ...'
                    value = value.or((is_of_rows && word.starts_with('@')).then_some((i + 2, Part::Statement)));
                }
                if of_procedure {
                    calls.last_mut().expect("it is there").is_named = true;
                }
                // WITH PASSWORD = and BY PASSWORD = are of no query.
                let is_clause = i > 0 && matches!(upper(i - 1).as_str(), "WITH" | "BY");
                if value.is_none() && (!is_of_rows || is_clause) {
                    value = r.assigned.iter().find(|(n, _)| *n == word).map(|(_, is)| (i + 2, *is));
                }
            } else if let Some(of) = declared(&all, &upper, i) {
                // DECLARE @P NVARCHAR(9) = value
                let is = r.parameters.iter().find(|(n, _)| word.contains(n)).map(|(_, is)| *is);
                value = is.or_else(|| self.variable(&word)).map(|is| (of, is));
            } else if !word.is_empty() && !is_of_rows {
                let before = if i > 0 { upper(i - 1) } else { String::new() };
                let is_authorization = i > 1 && upper(i - 2) == "AUTHORIZATION" && word == "PASSWORD" && !upper(i + 1).is_empty();
                // A literal, one in parentheses or in a function; not the type of a column.
                let is_expression = is_mark(i + 1, '(') || !upper(i + 1).is_empty() && is_mark(i + 2, '(');
                if is_value(i + 1) || is_authorization || is_mark(i + 1, '?') || is_expression {
                    value = r.options.iter().find(|(b, n, _)| *n == word && (b.is_empty() || *b == before)).map(|(_, _, is)| (i + 1, *is));
                }
            }
            if let Some((from, is)) = value {
                let next = self.value(text, places, &all, from, is, is_outer);
                // The parentheses which it passed.
                for p in &all[i..next.min(all.len())] {
                    match p.kind {
                        PieceKind::Mark('(') => depth += 1,
                        PieceKind::Mark(')') => depth = depth.saturating_sub(1),
                        _ => {}
                    }
                }
                joined_to = joined_to.max(next);
                i = next;
                continue;
            }
            if let Some(call) = self.call(text, &all, i, depth) {
                // The number of a procedure: `sp_addlogin;1`.
                i += if is_mark(i + 1, ';') && !call.in_parentheses && is_number(&upper(i + 2)) || is_mark(i + 1, ';') && is_mark(i + 3, '(') { 3 } else { 1 };
                calls.push(call);
                continue;
            }
            let slot = slot(&calls);
            match (piece.kind, slot) {
                (PieceKind::Quoted, Some(is)) if i >= joined_to => {
                    if let Some(j) = Self::joined(text, places, &all, i, is_outer) {
                        if is == Part::Statement {
                            self.open(&all[i..j.next], is_outer);
                            self.read(&j.text, &j.places, false);
                        } else if !is_only_quotes(&j.text) || calls.last().is_some_and(|c| c.depth == depth) {
                            // Not the quotes which a function is given.
                            self.found(&j.text, &j.places, 0..j.text.len(), is);
                        }
                        joined_to = j.next;
                    }
                }
                (PieceKind::Host, Some(is)) if is_outer => self.out.push((piece.range.clone(), is, Kind::Host)),
                (PieceKind::Word, Some(is)) => {
                    // A word of a procedure is a literal without quotes, if it is not before one, as in {ENCRYPT N'...'}; that of a
                    // function is a column, but not a hash.
                    let is_before = is_mark(i + 1, '(') || is_mark(i + 1, '.') || is_value(i + 1);
                    let is_literal = calls.iter().any(|c| c.is_procedure) && !is_before && !is_no_value(&word);
                    if is_literal || word.starts_with("0X") {
                        self.found(text, places, piece.range.clone(), is);
                    } else if word.starts_with('@') {
                        self.used(&word, is);
                    }
                }
                _ if !is_of_rows => {
                    if piece.kind == PieceKind::Host && is_outer && self.holders {
                        self.out.push((piece.range.clone(), Part::Statement, Kind::Host));
                    }
                    if i < joined_to {
                        i += 1;
                        continue;
                    }
                    if let Some(j) = Self::joined(text, places, &all, i, is_outer) {
                        if j.has_text && (j.operands > 1 || piece.kind == PieceKind::Quoted) {
                            self.open(&all[i..j.next], is_outer);
                            self.read(&j.text, &j.places, false);
                            joined_to = j.next;
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    /// The literals among `pieces` can have a statement in them.
    fn open(&mut self, pieces: &[Piece], is_outer: bool) {
        if is_outer {
            self.opened.extend(pieces.iter().filter(|p| p.kind == PieceKind::Quoted).map(|p| p.range.start));
        }
    }

    /// The variable `name`, `@P`, is used where `is` is.
    fn used(&mut self, name: &str, is: Part) {
        if !self.variables.iter().any(|(v, _)| v == name) {
            self.variables.push((name.to_string(), is));
        }
    }

    /// What the variable `name` is used as.
    fn variable(&self, name: &str) -> Option<Part> {
        self.variables.iter().find(|(v, _)| v == name).map(|(_, is)| *is)
    }

    /// The call of a row of the list whose name is the piece `i`.
    fn call(&self, text: &str, all: &[Piece], i: usize, depth: usize) -> Option<Call> {
        let piece = &all[i];
        let is_mark = |i: usize, c: char| all.get(i).is_some_and(|p| p.kind == PieceKind::Mark(c));
        // [sp_addlogin] is a name, 'sp_addlogin' is none.
        if piece.kind == PieceKind::Host || piece.kind == PieceKind::Quoted && text[..piece.range.start].ends_with('\'') {
            return None;
        }
        let name = text[piece.range.clone()].to_uppercase();
        // Behind the number of a procedure, `sp_addlogin;1(...)`.
        let in_parentheses = is_mark(i + 1, '(') || is_mark(i + 1, ';') && is_mark(i + 3, '(');
        let of = |all: &'static [(&'static str, Vec<Slot>)]| all.iter().find(|(n, _)| *n == name).map(|(_, slots)| &slots[..]);
        let call = |slots, is_procedure| Call { slots, depth: depth + usize::from(in_parentheses), in_parentheses, is_procedure, argument: 1, part: 1, is_named: false };
        if let Some(slots) = of(&rows().functions).filter(|_| in_parentheses) {
            return Some(call(slots, false));
        }
        let slots = of(&rows().procedures)?;
        // Without the database and the schema, `master..sp_addlogin`.
        let mut first = i;
        while first > 0 && is_mark(first - 1, '.') {
            first -= 1;
            if first > 0 && matches!(all[first - 1].kind, PieceKind::Word | PieceKind::Quoted) {
                first -= 1;
            }
        }
        let is_executed = match first.checked_sub(1).map(|b| &all[b]) {
            None => true,
            Some(b) => matches!(b.kind, PieceKind::Mark('=' | ';')) || EXECUTES.contains(&text[b.range.clone()].to_uppercase().as_str()),
        };
        (in_parentheses || is_executed).then(|| call(slots, true))
    }

    /// Hides the value which begins at the piece `from`, with all which is joined to it. Gives the piece behind it.
    fn value(&mut self, text: &str, places: &[Place], all: &[Piece], from: usize, is: Part, is_outer: bool) -> usize {
        let mut i = from;
        while all.get(i).is_some_and(|p| matches!(p.kind, PieceKind::Mark('(' | '{'))) {
            i += 1;
        }
        let Some(piece) = all.get(i) else { return i };
        let is_mark = |i: usize, marks: &[char]| all.get(i).is_some_and(|p| matches!(p.kind, PieceKind::Mark(c) if marks.contains(&c)));
        if is_mark(i, &['?']) && is_outer {
            self.out.push((piece.range.clone(), is, Kind::Host));
            return i + 1;
        }
        // A value without quotes, as the hash of CREATE LOGIN.
        if piece.kind == PieceKind::Word && !is_mark(i + 1, &['(', '+', '|']) {
            let word = text[piece.range.clone()].to_uppercase();
            if is_no_value(&word) {
                if word.starts_with('@') {
                    self.used(&word, is);
                }
                return i + 1;
            }
            let rest = &text[piece.range.start..];
            let end = piece.range.start + rest.find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ')' | '\'' | '"')).unwrap_or(rest.len());
            self.found(text, places, piece.range.start..end, is);
            return i + all[i..].iter().take_while(|p| p.range.start < end).count();
        }
        match Self::joined(text, places, all, i, is_outer) {
            Some(j) => {
                self.found(&j.text, &j.places, 0..j.text.len(), is);
                j.next
            }
            None => i,
        }
    }

    /// The text to which literals, host variables and others are joined from the piece `from` on.
    fn joined(text: &str, places: &[Place], all: &[Piece], from: usize, is_outer: bool) -> Option<Joined> {
        let mut j = Joined { text: String::new(), places: Vec::new(), next: from, operands: 0, has_text: false };
        let is_mark = |i: usize, c: char| all.get(i).is_some_and(|p| p.kind == PieceKind::Mark(c));
        let whole = |range: Range<usize>| places[range.start].at.start..places[range.end - 1].at.end;
        while let Some(piece) = all.get(j.next) {
            match piece.kind {
                PieceKind::Quoted => {
                    Self::add_literal(&mut j, text, places, piece);
                    j.next += 1;
                }
                PieceKind::Host if is_outer => {
                    j.add(HIDDEN_PART, Place { at: piece.range.clone(), of: Source::Host });
                    j.next += 1;
                }
                PieceKind::Word => {
                    let mut end = j.next + 1;
                    while is_mark(end, '.') && all.get(end + 1).is_some_and(|p| p.kind == PieceKind::Word) {
                        end += 2;
                    }
                    let (name, first) = (text[all[end - 1].range.clone()].to_uppercase(), piece.range.start);
                    let mut has_any = false;
                    if is_mark(end, '(') {
                        let begin = end + 1;
                        let mut depth = 0;
                        while let Some(p) = all.get(end) {
                            depth += i32::from(p.kind == PieceKind::Mark('(')) - i32::from(p.kind == PieceKind::Mark(')'));
                            end += 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        let inside = &all[begin..end];
                        let code = inside.first().map(|p| &text[p.range.clone()]).unwrap_or_default();
                        // A quote by its code.
                        let quote = match (name.as_str(), code) {
                            ("CHAR" | "NCHAR" | "CHR", "39") => Some('\''),
                            ("CHAR" | "NCHAR" | "CHR", "34") => Some('"'),
                            _ => None,
                        };
                        if let Some(quote) = quote {
                            j.add(quote, Place { at: whole(first..all[end - 1].range.end), of: Source::Other });
                            has_any = true;
                        }
                        // What a function gives has its arguments in it, but not the quotes which it is given, but for QUOTENAME, which
                        // puts them around.
                        let given = inside.iter().find(|p| p.kind == PieceKind::Quoted && is_only_quotes(&text[p.range.clone()]) && !p.range.is_empty());
                        let around = given.filter(|_| name == "QUOTENAME").and_then(|p| text[p.range.clone()].chars().next());
                        let place = Place { at: whole(first..all[end - 1].range.end), of: Source::Other };
                        if let Some(quote) = around {
                            j.add(quote, place.clone());
                        }
                        for p in inside {
                            if p.kind == PieceKind::Quoted && !is_only_quotes(&text[p.range.clone()]) {
                                Self::add_literal(&mut j, text, places, p);
                                has_any = true;
                            } else if p.kind == PieceKind::Host && is_outer {
                                j.add(HIDDEN_PART, Place { at: p.range.clone(), of: Source::Host });
                                has_any = true;
                            }
                        }
                        if let Some(quote) = around {
                            if !has_any {
                                j.add(HIDDEN_PART, place.clone());
                            }
                            j.add(quote, place);
                            has_any = true;
                        }
                    }
                    if !has_any {
                        j.add(HIDDEN_PART, Place { at: whole(first..all[end - 1].range.end), of: Source::Other });
                    }
                    j.next = end;
                }
                _ => break,
            }
            j.operands += 1;
            if !(is_mark(j.next, '+') || is_mark(j.next, '|')) {
                return Some(j);
            }
            j.next += 1;
        }
        (j.operands > 0).then_some(j)
    }

    /// Adds the content of a literal, in which a quote is written twice.
    fn add_literal(j: &mut Joined, text: &str, places: &[Place], piece: &Piece) {
        let quote = text[..piece.range.start].chars().next_back().unwrap_or_default();
        let content = &text[piece.range.clone()];
        let mut chars = content.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let mut last = at + c.len_utf8() - 1;
            if c == quote && matches!(c, '\'' | '"') {
                if let Some((second, _)) = chars.next_if(|(_, next)| *next == c) {
                    last = second;
                }
            }
            let (first, last) = (&places[piece.range.start + at], &places[piece.range.start + last]);
            j.add(c, Place { at: first.at.start..last.at.end, of: first.of });
        }
        j.has_text = true;
    }

    /// Hides the value `range` of `text`: what of it is in literals, and the host variables in it.
    fn found(&mut self, text: &str, places: &[Place], range: Range<usize>, is: Part) {
        let content = &text[range.clone()];
        // All of it is one host variable, whose value has the password where `is` tells.
        if let [first, rest @ ..] = &places[range.clone()] {
            if first.of == Source::Host && rest.iter().all(|p| p == first) {
                self.out.push((first.at.clone(), is, Kind::Host));
                return;
            }
        }
        for secret in in_part(content, is) {
            let mut run: Option<Place> = None;
            for p in &places[range.start + secret.start..range.start + secret.end] {
                match &mut run {
                    // Two literals which are joined within another one do not lie together.
                    Some(r) if r.of == Source::Text && p.of == Source::Text && r.at.end == p.at.start => r.at.end = p.at.end,
                    Some(r) if r == p => {}
                    _ => {
                        self.hide(run.take());
                        run = Some(p.clone());
                    }
                }
            }
            self.hide(run);
        }
    }

    fn hide(&mut self, run: Option<Place>) {
        match run {
            Some(Place { at, of: Source::Text }) => self.out.push((at, Part::Password, Kind::Quoted)),
            Some(Place { at, of: Source::Host }) => self.out.push((at, Part::Password, Kind::Host)),
            Some(Place { at, of: Source::Other }) => {
                let whole = &self.whole[at];
                for p in pieces(whole).into_iter().filter(|p| p.kind == PieceKind::Word && whole[p.range.clone()].starts_with('@')) {
                    self.used(&whole[p.range].to_uppercase(), Part::Password);
                }
            }
            None => {}
        }
    }
}

/// What an argument is in which the reading is: that of the innermost call which has a password there.
fn slot(calls: &[Call]) -> Option<Part> {
    let of = |c: &Call| c.slots.iter().find(|s| !c.is_named && s.argument == c.argument && s.part == c.part).map(|s| s.is);
    calls.iter().rev().find_map(of)
}

/// The place of the value of the variable or parameter `i` which is declared with one: `@P NVARCHAR(9) = value`, `@P AS SYSNAME = value`.
fn declared(all: &[Piece], upper: &dyn Fn(usize) -> String, i: usize) -> Option<usize> {
    let is_mark = |i: usize, c: char| all.get(i).is_some_and(|p| p.kind == PieceKind::Mark(c));
    if !upper(i).starts_with('@') {
        return None;
    }
    let mut at = i + 1 + usize::from(upper(i + 1) == "AS");
    if upper(at).is_empty() {
        return None;
    }
    at += 1;
    while is_mark(at, '.') {
        at += 2;
    }
    if is_mark(at, '(') {
        at += all[at..].iter().position(|p| p.kind == PieceKind::Mark(')'))? + 1;
    }
    is_mark(at, '=').then_some(at + 1)
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_digit())
}

fn is_no_value(upper: &str) -> bool {
    upper.starts_with('@') || NO_VALUES.contains(&upper)
}

fn is_only_quotes(text: &str) -> bool {
    text.trim().trim_matches(['"', '\'']).trim().is_empty()
}

struct Joined {
    text: String,
    places: Vec<Place>,
    /// The piece behind it.
    next: usize,
    operands: usize,
    /// Whether a literal is in it.
    has_text: bool,
}

impl Joined {
    fn add(&mut self, c: char, place: Place) {
        self.text.push(c);
        self.places.extend(std::iter::repeat_n(place, c.len_utf8()));
    }
}
