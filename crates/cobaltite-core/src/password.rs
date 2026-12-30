//! Passwords in what is shown of a program: a CONNECT of EXEC SQL, whose text can hold one, the statements of Oracle which have
//! one (`Secrets`), and PASS of the SQL directive of Micro Focus, of which INIT makes such a CONNECT. Messages, the record of the statements (`run --json`, `cobaltite sql`),
//! `cobaltite ir`, the `text` of a statement of `cobaltite analyze` and the comments of the Java translation show `***` in its
//! place; what is executed, and compared with the answers of a description, is the text as it is. `CobolSql.java` has the same
//! rules (`withoutPassword`).
//!
//! The forms of CONNECT are the alternatives of `connectStatement` of `SQL.kg`, `TO server USER user USING password` among
//! them. Its pages: OpenESQL, bcj1764777205979 of Visual COBOL 12.0 (`USER 'user.password'`,
//! `'user.password'`, `user IDENTIFIED BY password`, `user/password`, `DSN` and `USING` with a connection string); Pro*COBOL
//! Programmer's Guide 19c, E.9 (`:user IDENTIFIED BY :password`, `:user_password`, `ALTER AUTHORIZATION :new_password`).
//!
//! The other statements are those of the SQL Language Reference 26 with a password: IDENTIFIED BY of CREATE and ALTER USER,
//! ROLE, DATABASE LINK, DATABASE and PLUGGABLE DATABASE, of SET ROLE, GRANT, ALTER SYSTEM, the encryption of a column and
//! ADMINISTER KEY MANAGEMENT; REPLACE of ALTER USER; SET, USING and SECRET of ADMINISTER KEY MANAGEMENT; and the transport
//! secret of a pluggable database.
//!
//! Those of SQL Server and Db2 are in a list, `password/rows.txt`, which `rows` reads. No text tells for which database it is, so each is
//! read by both.

mod rows;

pub use rows::ROWS;
use std::borrow::Cow;
use std::ops::Range;

/// What is shown for a password.
const HIDDEN: &str = "***";

/// Where a part of a CONNECT stands, which tells how it can hold a password.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// The password itself, and whatever the rules of the grammar do not tell the place of.
    Password,
    /// The user, which can have the password after `.` or `/`.
    Login,
    /// Any other, which can be a connection string.
    Other,
    /// A URL, `proto://user:password@host`.
    Url,
    /// The text of a statement.
    Statement,
}

/// What stands for a host variable, or for what is not known, in a text which is put together (`PART` of cobaltite-runtime).
const HIDDEN_PART: char = '\u{FFFC}';

/// What a token of a CONNECT is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A literal or a name in quotes or brackets, without them.
    Quoted,
    Word,
    /// A host variable, without its indicator.
    Host,
    /// `.` or `/`, which stands before a password.
    Separator,
}

/// What ends a word of SQL here.
fn ends_word(c: char) -> bool {
    c.is_whitespace() || matches!(c, ',' | ';' | '\'' | '"' | '/' | '.' | ':')
}

/// The end of the word at `at`.
fn word_end(text: &str, at: usize) -> usize {
    at + text[at..].find(ends_word).unwrap_or(text.len() - at)
}

/// The end of the word at `at` in the name of a host variable, which `||` or the parenthesis around it can follow without a space. A
/// parenthesis which the word opens is of a subscript.
fn host_word_end(text: &str, at: usize) -> usize {
    let word = &text[at..word_end(text, at)];
    let mut depth = 0;
    let end = word.find(|c: char| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        c == '|' || depth < 0 || depth == 0 && matches!(c, '+' | '=')
    });
    at + end.unwrap_or(word.len())
}

/// The end of the host variable at `at`, and what comes after its indicator.
fn host_at(text: &str, at: usize) -> (usize, usize) {
    // `:STRUCT.FIELD` is one host variable, also with spaces; a dot before another colon or a quote is a separator.
    let mut end = host_word_end(text, after_spaces(text, at + 1));
    loop {
        let dot = after_spaces(text, end);
        if !text[dot..].starts_with('.') {
            break;
        }
        let name = after_spaces(text, dot + 1);
        if host_word_end(text, name) == name {
            break;
        }
        end = host_word_end(text, name);
    }
    // The indicator, `:I` or `INDICATOR :I`.
    let mut next = end;
    let mut after = after_spaces(text, end);
    if text[after..word_end(text, after)].eq_ignore_ascii_case("INDICATOR") {
        after = after_spaces(text, word_end(text, after));
    }
    if text[after..].starts_with(':') {
        next = host_word_end(text, after_spaces(text, after + 1));
    }
    (end, next)
}

/// A literal or a name in quotes or brackets.
struct Quoted {
    content: Range<usize>,
    /// What comes after it.
    next: usize,
    /// Where it begins, with N, U& or the like before its quote; there is the word or the words of which it is no part.
    start: usize,
}

/// The literal or the name which `c` opens at `at`.
fn quoted_at(text: &str, at: usize, c: char) -> Quoted {
    let before = &text[..at];
    let word_start = before.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || matches!(c, '_' | '@' | '#' | '$')).last().map_or(at, |(i, _)| i);
    let is = |prefix: &str| before[word_start..].eq_ignore_ascii_case(prefix);
    // q'[...]' of Oracle: what follows the quote ends it before another one, and a quote in it stands once.
    if c == '\'' && (is("Q") || is("NQ")) {
        if let Some(open) = text[at + 1..].chars().next() {
            let close = match open {
                '[' => ']',
                '(' => ')',
                '{' => '}',
                '<' => '>',
                other => other,
            };
            let start = at + 1 + open.len_utf8();
            let end = text[start..].find(&format!("{close}'")).map(|i| start + i);
            return Quoted { content: start..end.unwrap_or(text.len()), next: end.map_or(text.len(), |e| e + close.len_utf8() + 1), start: word_start };
        }
    }
    let start = match c {
        '[' => at,
        // U&'...' of Db2.
        _ if before.ends_with('&') && before[..at - 1].ends_with(['U', 'u']) && !before[..at - 2].ends_with(|c: char| c.is_alphanumeric() || c == '_') => at - 2,
        _ if word_start < at && is_prefix(&before[word_start..]) => word_start,
        _ => at,
    };
    // What closes it is written twice in it.
    let close = if c == '[' { ']' } else { c };
    let mut end = at + 1;
    let (end, next) = loop {
        match text[end..].find(close) {
            None => break (text.len(), text.len()),
            Some(i) if text[end + i + 1..].starts_with(close) => end += i + 2,
            Some(i) => break (end + i, end + i + 1),
        }
    };
    Quoted { content: at + 1..end, next, start }
}

/// Whether a word directly before a quote is of the literal, as that of N'...'.
fn is_prefix(word: &str) -> bool {
    ["N", "X", "NX", "BX", "G", "GX", "U", "UX", "E"].iter().any(|p| word.eq_ignore_ascii_case(p))
}

/// The first place from `at` which is no space.
fn after_spaces(text: &str, at: usize) -> usize {
    text.len() - text[at..].trim_start().len()
}

/// The tokens of the text of a statement, each with its place.
fn tokens(text: &str) -> Vec<(Range<usize>, Kind)> {
    let mut found: Vec<(Range<usize>, Kind)> = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let (range, kind, next) = match c {
            _ if c.is_whitespace() || matches!(c, ',' | ';') => {
                at += c.len_utf8();
                continue;
            }
            '/' if rest.starts_with("/*") => {
                at += rest.find("*/").map_or(rest.len(), |i| i + 2);
                continue;
            }
            '-' if rest.starts_with("--") => {
                at += rest.find('\n').unwrap_or(rest.len());
                continue;
            }
            '\'' | '"' | '[' => {
                let q = quoted_at(text, at, c);
                // N'...' and the like: the prefix is no word of its own.
                if found.last().is_some_and(|(r, _)| r.start == q.start) {
                    found.pop();
                }
                (q.content, Kind::Quoted, q.next)
            }
            '.' | '/' => (at..at + 1, Kind::Separator, at + 1),
            ':' => {
                let (end, next) = host_at(text, at);
                (at..end, Kind::Host, next)
            }
            _ => {
                let end = word_end(text, at);
                (at..end, Kind::Word, end)
            }
        };
        if kind == Kind::Word && text[range.clone()].eq_ignore_ascii_case("END-EXEC") {
            break;
        }
        found.push((range, kind));
        at = next;
    }
    found
}

/// The words by which a text can have a password of another statement than CONNECT.
const SECRET_WORDS: [&str; 3] = ["IDENTIFIED", "SECRET", "CRYPT"];

fn has_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.as_bytes().windows(w.len()).any(|x| x.eq_ignore_ascii_case(w.as_bytes())))
}

/// Where the reading of a statement for its passwords is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Other,
    /// After IDENTIFIED.
    Identified,
    /// Before a password.
    Expected,
    /// After a password.
    After,
}

/// Finds the passwords of the statements of Oracle, also of one which is in a literal, as in EXECUTE IMMEDIATE, and which a block
/// joins from literals and variables (`'... IDENTIFIED BY ' || :P`): the state goes on from one literal to the next.
struct Secrets {
    state: State,
    /// Where the literals of the statement begin which can have a statement in them (`rows::opened`).
    opened: Vec<usize>,
    /// Whether a comma after a password is before another one, as in GRANT.
    is_list: bool,
    is_key_management: bool,
    is_pluggable: bool,
    out: Vec<(Range<usize>, Part, Kind)>,
}

/// Whether the word `i`, after a literal, begins the name of a function of a block whose first argument is a host variable or a literal, as
/// `DBMS_ASSERT.ENQUOTE_NAME(:P)`.
fn calls_with_value(text: &str, all: &[(Range<usize>, Kind)], i: usize) -> bool {
    if !all[..i].iter().any(|(_, k)| *k == Kind::Quoted) {
        return false;
    }
    let mut at = i;
    while !text[all[at].0.clone()].ends_with('(') {
        match all.get(at + 1) {
            Some((r, Kind::Word | Kind::Separator)) if r.start == all[at].0.end || text[r.clone()].starts_with('(') => at += 1,
            _ => return false,
        }
    }
    all.get(at + 1).is_some_and(|(_, k)| matches!(k, Kind::Host | Kind::Quoted))
}

impl Secrets {
    fn of(text: &str) -> Vec<(Range<usize>, Part, Kind)> {
        if !has_any(text, &SECRET_WORDS) {
            return Vec::new();
        }
        // What the grammar did not know of a statement can begin with IDENTIFIED: a list as that of GRANT is possible.
        let is_list = tokens(text).first().is_some_and(|(r, _)| text[r.clone()].eq_ignore_ascii_case("IDENTIFIED"));
        let mut s = Secrets { state: State::Other, opened: rows::opened(text), is_list, is_key_management: false, is_pluggable: false, out: Vec::new() };
        let places: Vec<usize> = (0..=text.len()).collect();
        s.read(text, &places, true);
        s.out
    }

    /// Reads `text`, whose byte `i` is at `places[i]` of the statement. `is_outer`: it is the statement, not a literal in it.
    fn read(&mut self, text: &str, places: &[usize], is_outer: bool) {
        let all = tokens(text);
        let upper = |i: usize| all.get(i).filter(|(_, k)| *k == Kind::Word).map(|(r, _)| text[r.clone()].to_uppercase()).unwrap_or_default();
        let mut end = 0;
        for (i, (range, kind)) in all.iter().enumerate() {
            // Of a password which was taken with it.
            if range.start < end {
                continue;
            }
            let has_comma = text[end..range.start].contains(',');
            let next = upper(i + 1);
            if self.state == State::After && has_comma && self.is_list && next != "IDENTIFIED" {
                self.state = State::Expected;
            }
            end = range.end;
            match kind {
                Kind::Word => {
                    let word = upper(i);
                    // What joins the parts of a text in a block.
                    let joins = word.contains("||") || word.starts_with("CHR(") || word.starts_with(')');
                    if self.state == State::Expected {
                        let is_next_quoted = all.get(i + 1).is_some_and(|(_, k)| *k == Kind::Quoted);
                        if joins || word == "VALUES" && is_next_quoted || is_outer && calls_with_value(text, &all, i) {
                            continue;
                        }
                        if word == "EXTERNAL" && next == "STORE" || word == "FOR" && next == "CLIENT" {
                            self.state = State::Other;
                            continue;
                        }
                        // A password without quotes, with what cannot be in one too: the statement is an error, and is shown for it.
                        let rest = &text[range.start..];
                        let stop = rest.find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ')' | '\'' | '"')).unwrap_or(rest.len());
                        end = range.start + rest[..stop].find("/*").unwrap_or(stop);
                        self.found(range.start..end, *kind, places);
                        continue;
                    }
                    if joins {
                        continue;
                    }
                    let before = if i > 0 { upper(i - 1) } else { String::new() };
                    self.is_list |= word == "GRANT";
                    self.is_key_management |= word == "ADMINISTER";
                    self.is_pluggable |= word == "PLUGGABLE";
                    self.state = match word.as_str() {
                        "IDENTIFIED" => State::Identified,
                        "BY" if self.state == State::Identified => State::Expected,
                        "REPLACE" if self.state == State::After => State::Expected,
                        "SET" if self.state == State::After && self.is_key_management => State::Expected,
                        "SECRET" if self.is_key_management => State::Expected,
                        "USING" if self.is_key_management && before == "MIGRATE" => State::Expected,
                        "USING" if self.is_pluggable && matches!(before.as_str(), "ENCRYPT" | "DECRYPT") => State::Expected,
                        _ => State::Other,
                    };
                }
                Kind::Quoted => {
                    let content = &text[range.clone()];
                    // The quotes around a password can be literals of their own in a block.
                    if content.trim().trim_matches('"').is_empty() {
                        continue;
                    }
                    if self.state == State::Expected {
                        self.found(range.clone(), *kind, places);
                    } else if !is_outer || self.opened.contains(&range.start) {
                        let quote = text[..range.start].chars().next_back().unwrap_or_default();
                        let (mut inner, mut inner_places) = (String::new(), Vec::new());
                        let mut is_second = false;
                        for (at, c) in content.char_indices() {
                            // A quote in it is written twice.
                            is_second = matches!(c, '\'' | '"') && c == quote && !is_second && at > 0 && content[..at].ends_with(quote);
                            if !is_second {
                                inner.push(c);
                                inner_places.extend((at..at + c.len_utf8()).map(|b| places[range.start + b]));
                            }
                        }
                        inner_places.push(places[range.end]);
                        self.read(&inner, &inner_places, false);
                    } else {
                        self.state = State::Other;
                    }
                }
                // Only that of the statement is a host variable, not a place-holder in a literal.
                Kind::Host if self.state == State::Expected && is_outer => self.found(range.clone(), *kind, places),
                Kind::Host => self.state = State::Other,
                Kind::Separator => {}
            }
        }
    }

    fn found(&mut self, range: Range<usize>, kind: Kind, places: &[usize]) {
        self.out.push((places[range.start]..places[range.end], Part::Password, kind));
        self.state = State::After;
    }
}

/// The values of a statement which can hold a password, with what each is: those of a CONNECT, or those of another statement.
fn parts(text: &str) -> Vec<(Range<usize>, Part, Kind)> {
    parts_with(text, false)
}

/// [`parts`], and with `holders` each host variable which can hold the text of a statement (`Part::Statement`).
fn parts_with(text: &str, holders: bool) -> Vec<(Range<usize>, Part, Kind)> {
    of_connect(text).unwrap_or_else(|| {
        let mut all = Secrets::of(text);
        all.extend(rows::of(text, holders));
        all.sort_by_key(|(r, _, _)| (r.start, r.end));
        // What both found, or one found twice.
        let mut out: Vec<(Range<usize>, Part, Kind)> = Vec::new();
        for (range, part, kind) in all {
            match out.last_mut() {
                Some(last) if range.start < last.0.end => {
                    last.0.end = last.0.end.max(range.end);
                    last.1 = if part == Part::Password { part } else { last.1 };
                }
                _ => out.push((range, part, kind)),
            }
        }
        out
    })
}

/// Whether a text can be a statement with a password.
fn may_have(text: &str) -> bool {
    has_any(text, &SECRET_WORDS) || rows::may_have(text)
}

/// The values of a CONNECT with what each is, by the alternatives of `connectStatement` of `SQL.kg`: RESET; DSN; USING; TO with
/// USER; the user first; AS; and the clauses which follow. A password is after IDENTIFIED BY, `.` and `/`, after USING where the
/// server is told by TO, and after ALTER AUTHORIZATION. What none of the rules takes counts as a password, so that a form which
/// is not known here hides too much and not too little. `text` can begin with EXEC SQL. `None` for another statement.
fn of_connect(text: &str) -> Option<Vec<(Range<usize>, Part, Kind)>> {
    // Each statement which is shown comes here.
    if !has_any(text, &["CONNECT"]) {
        return None;
    }
    let all = tokens(text);
    let is = |i: usize, w: &str| all.get(i).is_some_and(|(r, k)| *k == Kind::Word && text[r.clone()].eq_ignore_ascii_case(w));
    let is_one_of = |i: usize, words: &[&str]| words.iter().any(|w| is(i, w));
    let is_value = |i: usize| all.get(i).is_some_and(|(_, k)| *k != Kind::Separator);
    let mut at = 0;
    if is_one_of(0, &["EXEC", "EXECUTE"]) && is(1, "SQL") {
        at = if is(2, "AT") { 4 } else { 2 };
    }
    // CONNECT CURRENT record TO set is a statement of COBOL (CODASYL), not of SQL.
    if !is(at, "CONNECT") || is(at + 1, "CURRENT") && is(at + 3, "TO") {
        return None;
    }
    at += 1;
    let mut out: Vec<(Range<usize>, Part, Kind)> = Vec::new();
    // Whether the server comes by TO, so that USING is before the password, not before the server.
    let is_to = is(at, "TO") || is(at, "USER") && is_value(at + 1);
    // Whether the password is a value of its own, so that the user has none in it.
    let mut has_password = false;
    if is(at, "TO") {
        at += 1;
        if is_value(at) && !is_one_of(at, &["AS", "USER"]) {
            out.push((all[at].0.clone(), Part::Other, all[at].1));
            at += 1;
        }
    } else if is_one_of(at, &["RESET", "DSN", "USING"]) {
        at += 1;
        if is_value(at) {
            out.push((all[at].0.clone(), Part::Other, all[at].1));
            at += 1;
        }
    } else if all.get(at).is_some_and(|(_, k)| *k == Kind::Separator) {
        // `CONNECT /`: the user of the operating system.
        at += 1;
    } else if is_value(at) && !is_to && !is_one_of(at, &["AS", "WITH"]) {
        out.push((all[at].0.clone(), Part::Login, all[at].1));
        at += 1;
    }
    while let Some((range, kind)) = all.get(at) {
        // How many words the clause begins with, and what its value is.
        let (words, part) = match kind {
            Kind::Separator => (1, Some(Part::Password)),
            Kind::Word if is(at, "IDENTIFIED") => (1 + usize::from(is(at + 1, "BY")), Some(Part::Password)),
            Kind::Word if is(at, "USING") => (1, Some(if is_to { Part::Password } else { Part::Other })),
            Kind::Word if is_to && is(at, "USER") => (1, (!is_one_of(at + 1, &["WITH", "RETURNING", "IDENTIFIED", "USING"])).then_some(Part::Login)),
            Kind::Word if is_one_of(at, &["AS", "AT", "RETURNING", "IN"]) => (1, Some(Part::Other)),
            Kind::Word if is(at, "ALTER") && is(at + 1, "AUTHORIZATION") => (2, Some(Part::Password)),
            Kind::Word if is(at, "WITH") => (1 + usize::from(is(at + 1, "NO")), None),
            Kind::Word if is_one_of(at, &["PROMPT", "MODE"]) => (1, None),
            _ => {
                out.push((range.clone(), Part::Password, *kind));
                at += 1;
                continue;
            }
        };
        has_password |= part == Some(Part::Password) && !is(at, "ALTER") && is_value(at + words);
        at += words;
        if let (Some(part), true) = (part, is_value(at)) {
            out.push((all[at].0.clone(), part, all[at].1));
            at += 1;
        }
    }
    if has_password {
        for (_, part, _) in &mut out {
            if *part == Part::Login {
                *part = Part::Other;
            }
        }
    }
    Some(out)
}

/// The end of the value which begins at the quote `text` begins with: a quote in it is written twice. In a literal which is not
/// taken apart each quote of it is written twice.
fn connection_quoted(text: &str) -> usize {
    let quote = &text[..1];
    let twice = quote.repeat(2);
    let is_twice = text.starts_with(&twice) && !text[2..].trim_start().starts_with(';') && !text[2..].trim().is_empty();
    let quote = if is_twice { twice.as_str() } else { quote };
    let mut end = quote.len();
    loop {
        match text[end..].find(quote) {
            None => return text.len(),
            Some(i) if text[end + i + quote.len()..].starts_with(quote) => end += i + 2 * quote.len(),
            Some(i) => return end + i + quote.len(),
        }
    }
}

/// The places of the values of a connection string which are passwords: `PWD` and `PASSWORD` of ODBC ("SQLDriverConnect",
/// ODBC 3 reference), and any other keyword with one of them in it; a value in braces has `}}` for `}`, and one of OLE DB can be
/// in quotes.
fn in_connection(connection: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < connection.len() {
        let rest = &connection[at..];
        let Some(equals) = rest.find('=') else { break };
        // A part without `=` before it.
        if let Some(semicolon) = rest[..equals].rfind(';') {
            at += semicolon + 1;
            continue;
        }
        let key = rest[..equals].to_uppercase();
        let start = at + equals + 1;
        let value = &connection[start..];
        let blanks = value.len() - value.trim_start().len();
        let end = if value[blanks..].starts_with('{') {
            let mut end = start + blanks + 1;
            loop {
                match connection[end..].find('}') {
                    None => break connection.len(),
                    Some(i) if connection[end + i + 1..].starts_with('}') => end += i + 2,
                    Some(i) => break end + i + 1,
                }
            }
        } else if value[blanks..].starts_with(['\'', '"']) {
            start + blanks + connection_quoted(&value[blanks..])
        } else {
            start + value.find(';').unwrap_or(value.len())
        };
        let upper = connection[start..end].to_uppercase();
        let is_secret = key.contains("PWD") || key.contains("PASSW") || upper.contains("PASSWORD=");
        if is_secret && !connection[start..end].trim().is_empty() {
            out.push(start..end);
        }
        // After the `;`, or after what follows a value in braces or quotes.
        at = end + connection[end..].find(';').map_or(connection.len() - end, |i| i + 1);
    }
    out
}

/// The place of the password in a URL: `proto://user:password@host/path`.
fn in_url(url: &str) -> Vec<Range<usize>> {
    let Some(start) = url.find("://").map(|i| i + 3) else { return Vec::new() };
    let authority = &url[start..start + url[start..].find(['/', '?', '#']).unwrap_or(url.len() - start)];
    match authority.rfind('@').and_then(|at| authority[..at].find(':').map(|colon| start + colon + 1..start + at)) {
        Some(p) if !p.is_empty() => vec![p],
        _ => Vec::new(),
    }
}

/// The places of the passwords in the value of a part.
fn in_part(value: &str, part: Part) -> Vec<Range<usize>> {
    let all = |from: usize| if value[from..].trim().is_empty() { Vec::new() } else { vec![from..value.len()] };
    match part {
        Part::Password => all(0),
        // `user.password` or `user/password`; in a connection string an `=` comes before both.
        Part::Login => match value.find(['.', '/', '=']) {
            Some(i) if !value[i..].starts_with('=') => all(i + 1),
            _ => in_connection(value),
        },
        Part::Other => in_connection(value),
        Part::Url => in_url(value),
        Part::Statement => places(value),
    }
}

/// `text` with `***` for each of `places`, which are in their order.
fn hidden(text: &str, places: &[Range<usize>]) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for p in places {
        out.push_str(&text[from..p.start]);
        out.push_str(HIDDEN);
        from = p.end;
    }
    out + &text[from..]
}

/// The places of the passwords in the text of a statement. The password of a host variable is in its value, not here.
pub fn places(text: &str) -> Vec<Range<usize>> {
    let of_part = |(range, part, _): (Range<usize>, Part, Kind)| in_part(&text[range.clone()], part).into_iter().map(move |p| range.start + p.start..range.start + p.end);
    parts(text).into_iter().filter(|(_, _, kind)| *kind != Kind::Host).flat_map(of_part).collect()
}

/// `text` with `***` for each of `places`, which are in their order.
pub fn with_places_hidden(text: &str, places: &[Range<usize>]) -> String {
    hidden(text, places)
}

/// The text of a statement with `***` for each password in it.
pub fn in_statement(text: &str) -> Cow<'_, str> {
    let places = places(text);
    if places.is_empty() { Cow::Borrowed(text) } else { Cow::Owned(hidden(text, &places)) }
}

/// The lines of a comment of a program, which can have a statement in them, with `***` for each password: of a whole EXEC SQL ... END-EXEC
/// as `in_statement` has it, and else only of one in quotes, as the other words are those of a person.
pub fn in_comment(lines: &[String]) -> Vec<String> {
    let text = lines.join("\n");
    if !may_have(&text) && !has_any(&text, &["CONNECT"]) {
        return lines.to_vec();
    }
    let upper = text.to_ascii_uppercase();
    let of = |parts: Vec<(Range<usize>, Part, Kind)>, from: usize| -> Vec<Range<usize>> {
        let of_part = |(range, part, _): (Range<usize>, Part, Kind)| in_part(&text[from..][range.clone()], part).into_iter().map(move |p| from + range.start + p.start..from + range.start + p.end);
        parts.into_iter().filter(|(_, _, kind)| *kind != Kind::Host).flat_map(of_part).collect()
    };
    let mut places: Vec<Range<usize>> = Vec::new();
    for (start, _) in upper.match_indices("EXEC SQL").chain(upper.match_indices("EXECUTE SQL")) {
        if let Some(end) = upper[start..].find("END-EXEC") {
            places.extend(of(parts(&text[start..start + end]), start));
        }
    }
    // An apostrophe of the words around it is no quote, so each clause is read from its own first word too.
    let clauses = rows::clauses().chain(["IDENTIFIED"]).flat_map(|w| upper.match_indices(w)).map(|(at, _)| at);
    for start in clauses.chain([0]) {
        let mut found = Secrets::of(&text[start..]);
        found.extend(rows::of(&text[start..], false));
        found.retain(|(r, _, kind)| *kind == Kind::Quoted && text[..start + r.start].ends_with(['\'', '"']));
        found.sort_by_key(|(r, _, _)| r.start);
        found.truncate(if start == 0 { usize::MAX } else { 1 });
        places.extend(of(found, start));
    }
    places.sort_by_key(|p| (p.start, std::cmp::Reverse(p.end)));
    let mut out = Vec::new();
    let mut at = 0;
    for line in lines {
        let end = at + line.len();
        let mut own: Vec<Range<usize>> = Vec::new();
        // A password can go on in the next line.
        for p in places.iter().map(|p| p.start.max(at)..p.end.min(end)).filter(|p| p.start < p.end) {
            if own.last().is_none_or(|o| o.end <= p.start) {
                own.push(p);
            }
        }
        out.push(hidden(line, &own.into_iter().map(|p| p.start - at..p.end - at).collect::<Vec<_>>()));
        at = end + 1;
    }
    out
}

/// Whether something of `place` in the text of a statement is within a password.
pub fn is_in_password(text: &str, place: &Range<usize>) -> bool {
    places(text).iter().any(|p| p.start < place.end && place.start < p.end)
}

/// The name of a host variable in upper case, without its colon, its indicator and spaces.
fn bare_name(host: &str) -> String {
    host.trim_start_matches(':').split(':').next().unwrap_or_default().chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase()
}

/// Whether two names are of the same host variable, one of which may be without the group it is in.
fn is_same_name(a: &str, b: &str) -> bool {
    let ends = |long: &str, short: &str| long.strip_suffix(short).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'));
    ends(a, b) || ends(b, a)
}

/// The values of the host variables of an EXECUTE or OPEN of the dynamic statement `text`, with `***` for one which USING gives
/// for a place-holder in the place of a password. `place_holders` and `hosts`: the names of both, one for one.
pub fn in_used_values(text: &str, place_holders: &[String], hosts: &[&str], values: Vec<(String, Option<String>)>) -> Vec<(String, Option<String>)> {
    let secret: Vec<(String, Part)> = parts_with(text, true).into_iter().filter(|(_, _, kind)| *kind == Kind::Host).map(|(r, part, _)| (bare_name(&text[r]), part)).collect();
    let part_of = |p: &String| secret.iter().find(|(s, _)| *s == bare_name(p)).map(|(_, part)| *part);
    with_hidden(place_holders.iter().zip(hosts).filter_map(|(p, h)| part_of(p).map(|part| (*h, part))).collect(), values)
}

/// [`in_used_values`] for a statement with parameter markers, `?`, the first of which is for the first of `hosts`.
pub fn in_marked_values(text: &str, hosts: &[&str], values: Vec<(String, Option<String>)>) -> Vec<(String, Option<String>)> {
    let all = parts_with(text, true);
    let part_of = |marker: &Range<usize>| all.iter().find(|(r, _, _)| r == marker).map(|(_, part, _)| *part);
    with_hidden(rows::markers(text).iter().zip(hosts).filter_map(|(m, h)| part_of(m).map(|part| (*h, part))).collect(), values)
}

/// `values` with `***` for each password in those of the host variables `secret`.
fn with_hidden(secret: Vec<(&str, Part)>, values: Vec<(String, Option<String>)>) -> Vec<(String, Option<String>)> {
    let secret: Vec<(String, Part)> = secret.into_iter().map(|(h, part)| (bare_name(h), part)).collect();
    values
        .into_iter()
        .map(|(n, v)| {
            let hide = |v: String| secret.iter().filter(|(h, _)| is_same_name(h, &bare_name(&n))).fold(v, |v, (_, part)| hidden(&v, &in_part(&v, *part)));
            let v = v.map(hide);
            (n, v)
        })
        .collect()
}

/// The values of the host variables of the statement `text`, each with its name, with `***` for each password in them; also
/// for those of a statement which is in the value, as that of EXECUTE IMMEDIATE and PREPARE.
pub fn in_values(text: &str, values: Vec<(String, Option<String>)>) -> Vec<(String, Option<String>)> {
    // Who holds a statement is only asked where a value can be one.
    let holders = values.iter().any(|(_, v)| v.as_deref().is_some_and(may_have));
    let secret = parts_with(text, holders).into_iter().filter(|(_, _, k)| *k == Kind::Host).map(|(r, part, _)| (&text[r], part)).collect();
    with_hidden(secret, values)
}

/// `message`, of a driver which was given the connection string `connection`, with `***` for each of its passwords.
pub fn in_message(message: &str, connection: &str) -> String {
    let mut out = message.to_string();
    for place in in_connection(connection) {
        let value = connection[place].trim();
        let bare = value.strip_prefix('{').and_then(|v| v.strip_suffix('}')).map(|v| v.replace("}}", "}"));
        for secret in [Some(value.to_string()), bare].into_iter().flatten().filter(|s| !s.is_empty()) {
            out = out.replace(&secret, HIDDEN);
        }
    }
    out
}

/// A directive as it is written, with `***` for the value of PASS of the SQL directive (kwt1742952485167 of Visual COBOL
/// 12.0), which is written `PASS=value`.
pub fn in_directive(text: &str) -> Cow<'_, str> {
    let upper = text.to_ascii_uppercase();
    let mut places: Vec<Range<usize>> = Vec::new();
    for (at, key) in upper.match_indices("PASS=") {
        // Not the end of another name.
        if upper[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')) || places.last().is_some_and(|p| at < p.end) {
            continue;
        }
        let start = at + key.len();
        let rest = &text[start..];
        let (start, end) = match rest.chars().next() {
            Some(q @ ('\'' | '"')) => (start + 1, start + 1 + rest[1..].find(q).unwrap_or(rest.len() - 1)),
            _ => (start, start + rest.find(|c: char| c.is_whitespace() || matches!(c, ',' | ')' | '\'' | '"')).unwrap_or(rest.len())),
        };
        if start < end {
            places.push(start..end);
        }
    }
    if places.is_empty() { Cow::Borrowed(text) } else { Cow::Owned(hidden(text, &places)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    include!("../tests/data/combinations.rs");

    /// Each form of CONNECT of its pages (bcj1764777205979 of Visual COBOL 12.0; Pro*COBOL Programmer's Guide 19c, E.9).
    /// `passwords_of_connect_are_not_shown_bcj1764777205979` of the sql tests compares those of OpenESQL with Java.
    #[test]
    fn passwords_of_connect_bcj1764777205979() {
        for (text, shown) in [
            ("CONNECT USING 'DSN=D;UID=Me;PWD=Secret'", "CONNECT USING 'DSN=D;UID=Me;PWD=***'"),
            ("CONNECT USING 'DSN=D; pwd = {a;}}b}; UID=Me' AS C1", "CONNECT USING 'DSN=D; pwd =***; UID=Me' AS C1"),
            ("CONNECT DSN 'Password=x''y;DSN=D' RETURNING :Q", "CONNECT DSN 'Password=***;DSN=D' RETURNING :Q"),
            ("CONNECT USING 'DSN=D;PWD={open'", "CONNECT USING 'DSN=D;PWD=***'"),
            ("CONNECT USING 'DSN=D;PWD='", "CONNECT USING 'DSN=D;PWD='"),
            ("CONNECT TO 'D' AS C1 USER 'APP.SECRET'", "CONNECT TO 'D' AS C1 USER 'APP.***'"),
            ("CONNECT TO USER 'A/B'", "CONNECT TO USER 'A/***'"),
            ("connect to srv user sa.pw", "connect to srv user sa.***"),
            ("CONNECT 'username.password' USING 'server.name'", "CONNECT 'username.***' USING 'server.name'"),
            ("CONNECT 'A.B' IDENTIFIED BY 'C' AT D1", "CONNECT 'A.B' IDENTIFIED BY '***' AT D1"),
            ("CONNECT A IDENTIFIED BY tiger USING D", "CONNECT A IDENTIFIED BY *** USING D"),
            ("CONNECT 'A' / 'B' AT D1", "CONNECT 'A' / '***' AT D1"),
            ("CONNECT scott/tiger", "CONNECT scott/***"),
            ("CONNECT /* a */ :U IDENTIFIED BY 'p' ALTER AUTHORIZATION 'q'", "CONNECT /* a */ :U IDENTIFIED BY '***' ALTER AUTHORIZATION '***'"),
            // The password after USER in each way of the rule `password`.
            ("CONNECT TO D USER U USING P", "CONNECT TO D USER U USING ***"),
            ("CONNECT TO 'D' AS C1 USER 'U' USING 'P' WITH PROMPT", "CONNECT TO 'D' AS C1 USER 'U' USING '***' WITH PROMPT"),
            ("CONNECT TO D USER U IDENTIFIED BY P RETURNING :Q", "CONNECT TO D USER U IDENTIFIED BY *** RETURNING :Q"),
            ("CONNECT TO D USER 'A'.'B'", "CONNECT TO D USER 'A'.'***'"),
            ("CONNECT TO D USER 'A' / 'B'", "CONNECT TO D USER 'A' / '***'"),
            ("CONNECT TO D USER :U.'B'", "CONNECT TO D USER :U.'***'"),
            ("CONNECT TO AS C1 USER U.P", "CONNECT TO AS C1 USER U.***"),
            ("CONNECT TO D USING P", "CONNECT TO D USING ***"),
            ("CONNECT TO D USER USING P", "CONNECT TO D USER USING ***"),
            // And after the user which comes first.
            ("CONNECT 'A'.'B' USING 'D'", "CONNECT 'A'.'***' USING 'D'"),
            ("CONNECT 'A' AS C1 IDENTIFIED BY N'B'", "CONNECT 'A' AS C1 IDENTIFIED BY N'***'"),
            ("CONNECT [A] / [B c]", "CONNECT [A] / [***]"),
            ("CONNECT 'A.b=c'", "CONNECT 'A.***'"),
            ("CONNECT 'A/B' ALTER AUTHORIZATION 'C'", "CONNECT 'A/***' ALTER AUTHORIZATION '***'"),
            ("CONNECT :U IDENTIFIED BY 'B' IN SYSDBA MODE", "CONNECT :U IDENTIFIED BY '***' IN SYSDBA MODE"),
            // What the grammar does not know is hidden.
            ("CONNECT TO D USER U USING P NEW Q", "CONNECT TO D USER U USING *** *** ***"),
            ("EXEC SQL CONNECT TO D USER U USING P END-EXEC", "EXEC SQL CONNECT TO D USER U USING *** END-EXEC"),
            ("Execute Sql At D1 Connect U Identified By P End-Exec", "Execute Sql At D1 Connect U Identified By *** End-Exec"),
            // No password in these.
            ("EXEC SQL CONNECT TO D AS C1 WITH NO PROMPT END-EXEC.", "EXEC SQL CONNECT TO D AS C1 WITH NO PROMPT END-EXEC."),
            ("CONNECT TO :S.D USER :U:I USING :G.P INDICATOR :I", "CONNECT TO :S.D USER :U:I USING :G.P INDICATOR :I"),
            ("CONNECT AS C1", "CONNECT AS C1"),
            ("CONNECT CURRENT R TO S", "CONNECT CURRENT R TO S"),
            ("DISCONNECT 'A.B'", "DISCONNECT 'A.B'"),
            ("CONNECT TO 'D' USER '/'", "CONNECT TO 'D' USER '/'"),
            ("CONNECT / USING 'D'", "CONNECT / USING 'D'"),
            ("CONNECT :U IDENTIFIED BY :P AT D1 USING :D", "CONNECT :U IDENTIFIED BY :P AT D1 USING :D"),
            ("CONNECT RESET ALL", "CONNECT RESET ALL"),
            ("CONNECT", "CONNECT"),
            ("SELECT 'PWD=x' INTO :Q FROM T", "SELECT 'PWD=x' INTO :Q FROM T"),
        ] {
            assert_eq!(in_statement(text), shown);
        }
    }

    /// Each form with a password of `tests/data/connect-passwords.txt`, which the tests of what is shown go through too. The words of
    /// the rule `connectStatement` of the grammar and its rule `password` are fixed here: a form which is added needs its line in
    /// that file and its place in `parts`.
    #[test]
    fn each_form_of_the_grammar_hides_its_password_bcj1764777205979() {
        let forms: Vec<&str> = include_str!("../tests/data/connect-passwords.txt").lines().filter(|l| !l.starts_with('#')).collect();
        assert!(forms.len() > 20);
        for form in forms {
            assert_eq!(in_statement(form), form.replace("Secret9", HIDDEN));
            let values = in_values(form, vec![(":NAME".into(), Some("Me".into())), (":Q".into(), Some("Secret9".into()))]);
            if form.contains(":Q") {
                assert_eq!(values, [(":NAME".to_string(), Some("Me".to_string())), (":Q".to_string(), Some(HIDDEN.to_string()))], "{form}");
            } else {
                assert!(form.contains("Secret9"), "{form}");
            }
        }
        let grammar: String = include_str!("../../cobaltite-grammars/kg/SQL.kg").lines().map(|l| l.split('#').next().unwrap_or_default().to_string() + "\n").collect();
        // The other one is of GRANT, which is in statement-passwords.txt.
        assert_eq!(grammar.matches("IDENTIFIED").count(), 2, "another statement has a password");
        let start = grammar.find("def connectStatement").unwrap();
        let rule = &grammar[start..start + grammar[start..].find("\nend").unwrap()];
        let password = rule.lines().find(|l| l.contains("where def password")).unwrap();
        assert_eq!(password.split_whitespace().collect::<Vec<_>>().join(" "), "where def password = ( IDENTIFIED BY | USING | '.' | '/' ) connectionValue end");
        let mut words: Vec<&str> = rule.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase())).collect();
        words.sort_unstable();
        words.dedup();
        assert_eq!(words, ["ALTER", "AS", "AUTHORIZATION", "BY", "CONNECT", "DSN", "IDENTIFIED", "IN", "MODE", "NO", "PROMPT", "RESET", "RETURNING", "SYSDBA", "SYSOPER", "TO", "USER", "USING", "WITH"]);
    }

    /// Each form of `tests/data/statement-passwords.txt` (SQL Language Reference 26, chapters 10 to 19).
    #[test]
    fn each_statement_of_oracle_hides_its_password() {
        let forms: Vec<&str> = include_str!("../tests/data/statement-passwords.txt").lines().filter(|l| !l.starts_with('#')).collect();
        assert!(forms.len() > 25);
        for form in forms {
            assert!(form.contains("Secret9"), "{form}");
            assert_eq!(in_statement(form), form.replace("Secret9", HIDDEN));
            let whole = format!("EXEC SQL AT D1 {form} END-EXEC");
            assert_eq!(in_statement(&whole), whole.replace("Secret9", HIDDEN));
        }
    }

    /// Each form of `tests/data/sqlserver-db2-passwords.txt` (Transact-SQL reference; Db2 11.5 SQL Reference; Db2 for z/OS 12 SQL Reference,
    /// SC27-8859), with the password written or in a host variable, on one line and with each word on a line of its own, with comments
    /// between them, in small letters, and as a part which the grammar skipped, without its first word.
    #[test]
    fn each_statement_of_sql_server_and_db2_hides_its_password() {
        let forms: Vec<&str> = include_str!("../tests/data/sqlserver-db2-passwords.txt").lines().filter(|l| !l.starts_with('#')).collect();
        assert!(forms.len() > 100);
        for form in &forms {
            assert!(form.contains("Secret9") || form.contains(":Q"), "{form}");
            let whole = format!("EXEC SQL AT D1 {form} END-EXEC");
            // Within a literal the spaces are of its text.
            let is_text = form.contains("''") || form.contains("Provider=") || form.contains("Data Source=");
            let lines = if is_text { form.to_string() } else { form.replace(' ', "\n    ") };
            let remarks = if is_text { form.to_string() } else { form.replace(' ', " /* PASSWORD = 1 */ ") };
            let part = form.split_once(' ').unwrap().1.to_string();
            for text in [form.to_string(), whole, lines, remarks, form.to_lowercase().replace("secret9", "Secret9").replace(":q", ":Q"), part] {
                assert_eq!(in_statement(&text), text.replace("Secret9", HIDDEN));
                let values = in_values(&text, vec![(":NAME".into(), Some("Me".into())), (":Q".into(), Some("Secret9".into()))]);
                if form.contains(":Q") {
                    assert_eq!(values, [(":NAME".to_string(), Some("Me".to_string())), (":Q".to_string(), Some(HIDDEN.to_string()))], "{text}");
                }
            }
        }
    }

    /// The comments of a program, which the Java translation keeps: a statement which was made a comment, over several lines, with a line
    /// alone, and words of a person, which stay.
    #[test]
    fn passwords_in_comments() {
        for (lines, shown) in [
            (&["EXEC SQL CONNECT 'a' IDENTIFIED BY p END-EXEC"][..], &["EXEC SQL CONNECT 'a' IDENTIFIED BY *** END-EXEC"][..]),
            (&["EXEC SQL CREATE LOGIN L", "WITH PASSWORD = 'p", "q' END-EXEC. The next one"], &["EXEC SQL CREATE LOGIN L", "WITH PASSWORD = '***", "***' END-EXEC. The next one"]),
            (&["PASSWORD = 'p',"], &["PASSWORD = '***',"]),
            (&["It doesn't work with PASSWORD = 'p', and isn't IDENTIFIED BY 'q'"], &["It doesn't work with PASSWORD = '***', and isn't IDENTIFIED BY '***'"]),
            (&["EXEC sp_addlogin 'L', 'p'"], &["EXEC sp_addlogin 'L', '***'"]),
            (&["CONNECT to the server; the user is identified by name", "PASSWORD = the one of the user, SECRET = none"], &["CONNECT to the server; the user is identified by name", "PASSWORD = the one of the user, SECRET = none"]),
            (&["EXEC SQL CONNECT comes later"], &["EXEC SQL CONNECT comes later"]),
            (&["", "MOVE 'x' TO PASSWORD"], &["", "MOVE 'x' TO PASSWORD"]),
        ] {
            let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
            assert_eq!(in_comment(&lines), shown);
        }
    }

    /// Each statement of Oracle, SQL Server and Db2 with a password at each place of a text and in each notation of a literal: all of the
    /// password is hidden, and only it.
    #[test]
    fn passwords_at_each_place_in_each_notation() {
        let mut wrong = Vec::new();
        let mut all = combinations(include_str!("../tests/data/statement-passwords.txt"), true);
        all.extend(combinations(include_str!("../tests/data/sqlserver-db2-passwords.txt"), false));
        assert!(all.len() > 20000, "{}", all.len());
        for (name, text) in &all {
            let shown = in_statement(text);
            // A literal with more than the word is hidden whole.
            let whole = ["Secret9\nSecret9", "Secret9''Secret9; Secret9", "Secret9''''Secret9; Secret9", "Secret9''''''''Secret9; Secret9"].iter().fold(text.clone(), |t, w| t.replace(w, HIDDEN));
            if shown != whole.replace("Secret9", HIDDEN) {
                wrong.push(format!("{name}\n    {}", shown.replace('\n', "\\n")));
            }
        }
        assert!(wrong.is_empty(), "{} of {} are wrong:\n{}", wrong.len(), all.len(), wrong.join("\n"));
    }

    /// A text which ends anywhere is read too: what the grammar skipped, or a literal which is cut.
    #[test]
    fn a_text_which_ends_anywhere_is_read() {
        let more = texts();
        let forms = include_str!("../tests/data/sqlserver-db2-passwords.txt").lines().filter(|l| !l.starts_with('#'));
        for form in forms.chain(more.iter().map(|t| t.split('\t').next().unwrap_or_default())) {
            for (end, _) in form.char_indices() {
                let shown = in_statement(&form[..end]);
                // Before its `@`, http://U:Secret9 can be a host with its port.
                assert!(!shown.contains("Secret9") || shown.contains("http:"), "{shown}");
            }
        }
    }

    /// Each row of the list `password/rows.txt` has its password in a statement which has nothing else, at each of its places.
    #[test]
    fn each_row_of_the_list_hides_its_argument() {
        let mut count = 0;
        for row in ROWS.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let words: Vec<&str> = row.split(' ').collect();
            let literal = |w: &str| match w.as_bytes()[0] {
                b'c' => "'UID=U;PWD=Secret9'",
                b'u' => "'http://U:Secret9@H/P'",
                b's' => "'SET ENCRYPTION PASSWORD = ''Secret9'''",
                _ => "'Secret9'",
            };
            count += 1;
            // The other places of a row are hidden too.
            let mut is_only = true;
            let texts: Vec<String> = match words[0] {
                "assigned" => vec![format!("X {} = 'Secret9'", words[1])],
                "option" if words.len() > 2 => vec![format!("X {} 'UID=U;PWD=Secret9'", words[1..words.len() - 1].join(" "))],
                "option" => vec![format!("X {} 'Secret9'", words[1])],
                "parameter" => vec![format!("EXEC P @A_{}_B = {}", words[1], literal(words.get(2).unwrap_or(&"1")))],
                kind => {
                    is_only = words.len() == 3;
                    let text = |w: &&str| {
                        let number: usize = w.trim_start_matches(|c: char| c.is_ascii_lowercase()).split('@').next().unwrap().parse().unwrap();
                        let arguments = format!("{}{}, 'after'", "'a', ".repeat(number - 1), literal(w));
                        if kind == "function" { format!("X {}({arguments})", words[1]) } else { format!("EXEC {} {arguments}", words[1]) }
                    };
                    words[2..].iter().filter(|w| !w.contains('.')).map(text).collect()
                }
            };
            for text in texts {
                let shown = in_statement(&text);
                assert!(shown.contains(HIDDEN) && !shown.contains("Secret9"), "{row}: {shown}");
                assert!(!is_only || shown == text.replace("Secret9", HIDDEN), "{row}: {shown}");
            }
        }
        assert!(count > 90, "{count}");
    }

    /// The texts of `tests/data/sqlserver-db2-texts.txt`: what of the statements of SQL Server and Db2 is no password stays; and what a
    /// text joins with `+` or `||` is hidden, in whatever literal it is.
    #[test]
    fn passwords_of_sql_server_and_db2_and_what_is_none() {
        let lines: Vec<String> = texts();
        assert!(lines.len() > 35);
        let mut wrong = Vec::new();
        for line in &lines {
            let (text, shown) = line.split_once('\t').unwrap_or((line, line));
            if in_statement(text) != shown {
                wrong.push(format!("{text}\n    {}\n", in_statement(text)));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.concat());
    }

    fn texts() -> Vec<String> {
        let all = include_str!("../tests/data/sqlserver-db2-texts.txt").lines().filter(|l| !l.starts_with('#'));
        all.map(|l| l.replace("\\n", "\n").replace("\\uFFFC", "\u{FFFC}")).collect()
    }

    /// The values of host variables of statements of SQL Server and Db2: joined to a text, the text itself, and given by USING for a
    /// parameter marker, as the Db2 11.5 SQL Reference has it for SET ENCRYPTION PASSWORD (PDF p. 1881).
    #[test]
    fn passwords_of_sql_server_and_db2_in_host_variables() {
        let two = |a: &str, b: &str| vec![(":U".to_string(), Some(a.to_string())), (":P".to_string(), Some(b.to_string()))];
        for text in [
            "EXEC ('CREATE LOGIN ' + :U + ' WITH PASSWORD = ''' + :P + ''', CHECK_POLICY = OFF')",
            "EXEC ('CREATE LOGIN '+:U+' WITH PASSWORD='''+:P+'''')",
            "EXEC ('CREATE LOGIN ' + :U + ' WITH PASSWORD = ' + QUOTENAME(:P, '''') + ', CHECK_POLICY = OFF')",
            "EXECUTE IMMEDIATE 'SET ENCRYPTION PASSWORD = ''' || :P:I || ''' WITH HINT ''' || :U || ''''",
            "SELECT DECRYPT_CHAR(A, RTRIM(:P)) INTO :A FROM T WHERE B = :U",
            "SELECT A FROM OPENROWSET('P', :U; 'a'; :P, D.S.T)",
        ] {
            assert_eq!(in_values(text, two("A", "p")), two("A", "***"), "{text}");
        }
        for text in [
            "EXECUTE IMMEDIATE :P",
            "PREPARE S1 FROM :P",
            "EXEC sp_executesql :P",
            "SELECT 1; EXEC (:P)",
            "INSERT INTO T EXEC (:P)",
            "INSERT INTO T VALUES (:U) EXECUTE IMMEDIATE :P",
            "BEGIN INSERT INTO T VALUES (:U); EXECUTE IMMEDIATE :P; END;",
        ] {
            assert_eq!(in_values(text, two("A", "CREATE LOGIN L WITH PASSWORD = 'p'")), two("A", "CREATE LOGIN L WITH PASSWORD = '***'"), "{text}");
        }
        assert_eq!(in_values("INSERT INTO T VALUES (:U, :P)", two("A", "PASSWORD = 'p'")), two("A", "PASSWORD = 'p'"));
        assert_eq!(in_marked_values("SELECT 1; EXEC (?)", &[":P"], two("A", "SET PASSWORD = 'p'")), two("A", "SET PASSWORD = '***'"));
        assert_eq!(in_values("DECLARE C CURSOR FOR SELECT A FROM T WHERE B = :P", two("A", "PASSWORD = 'p'")), two("A", "PASSWORD = 'p'"));
        assert_eq!(in_values("SELECT A FROM OPENDATASOURCE(:U, :P).D.S.T", two("A", "UID=U;PWD=p")), two("A", "UID=U;PWD=***"));
        assert_eq!(in_values("SELECT SOAPHTTPNC(:P, :U, 'b') FROM T", two("A", "http://u:p@h/x")), two("A", "http://u:***@h/x"));
        let hosts = [":U", ":P"];
        for text in ["INSERT INTO T VALUES (ENCRYPT(?, ?))", "CALL sp_addlogin(?, ?)", "UPDATE T SET A = ? WHERE B = DECRYPT_CHAR(C, ?)"] {
            assert_eq!(in_marked_values(text, &hosts, two("A", "p")), two("A", "***"), "{text}");
        }
        for text in ["SET ENCRYPTION PASSWORD = ?", "SET ENCRYPTION PASSWORD ?"] {
            assert_eq!(in_marked_values(text, &[":P:I"], two("A", "p")), two("A", "***"));
        }
        assert_eq!(in_values("EXEC sp_addlinkedserver @server = :U, @provstr = :P", two("A", "UID=U;PWD=p")), two("A", "UID=U;PWD=***"));
        assert_eq!(in_marked_values("INSERT INTO T VALUES (?, '?', ?)", &hosts, two("A", "p")), two("A", "p"));
    }

    /// What is no password stays, and what a block joins from literals and variables, a password without quotes with other
    /// characters in it, and what the grammar did not know of a statement are hidden.
    #[test]
    fn passwords_of_statements_of_oracle_and_what_is_none() {
        for (text, shown) in [
            ("CREATE USER U IDENTIFIED EXTERNALLY", "CREATE USER U IDENTIFIED EXTERNALLY"),
            ("CREATE USER U IDENTIFIED GLOBALLY AS 'CN=U'", "CREATE USER U IDENTIFIED GLOBALLY AS 'CN=U'"),
            ("CREATE ROLE R IDENTIFIED USING S.P", "CREATE ROLE R IDENTIFIED USING S.P"),
            ("SET ROLE R IDENTIFIED BY p, S", "SET ROLE R IDENTIFIED BY ***, S"),
            ("ALTER USER U IDENTIFIED BY a/b.c@d ACCOUNT LOCK", "ALTER USER U IDENTIFIED BY *** ACCOUNT LOCK"),
            ("ALTER USER U IDENTIFIED /* c */ BY p/* d */ REPLACE q;", "ALTER USER U IDENTIFIED /* c */ BY ***/* d */ REPLACE ***;"),
            ("ADMINISTER KEY MANAGEMENT DELETE SECRET FOR CLIENT 'C' IDENTIFIED BY EXTERNAL STORE", "ADMINISTER KEY MANAGEMENT DELETE SECRET FOR CLIENT 'C' IDENTIFIED BY EXTERNAL STORE"),
            ("CREATE TABLE T (SECRET NUMBER)", "CREATE TABLE T (SECRET NUMBER)"),
            // A value of a query or of a row is no statement.
            ("INSERT INTO T VALUES ('IDENTIFIED BY x')", "INSERT INTO T VALUES ('IDENTIFIED BY x')"),
            ("EXEC SQL AT D1 FOR :N INSERT INTO T VALUES ('IDENTIFIED BY x') END-EXEC", "EXEC SQL AT D1 FOR :N INSERT INTO T VALUES ('IDENTIFIED BY x') END-EXEC"),
            // In a block.
            ("BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY ' || 'p' || ' REPLACE ' || 'q'; END;", "BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY ' || '***' || ' REPLACE ' || '***'; END;"),
            ("BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY \"' || :P || '\" REPLACE \"q\"'; END;", "BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY \"' || :P || '\" REPLACE \"***\"'; END;"),
            // Without spaces around `||`.
            ("BEGIN P('ALTER USER U IDENTIFIED BY '||'p'||' REPLACE '||'q'); END;", "BEGIN P('ALTER USER U IDENTIFIED BY '||'***'||' REPLACE '||'***'); END;"),
            // A function around it.
            ("BEGIN P('ALTER USER U IDENTIFIED BY ' || F(:P) || ' REPLACE ' || 'q'); END;", "BEGIN P('ALTER USER U IDENTIFIED BY ' || F(:P) || ' REPLACE ' || '***'); END;"),
            // The mark of a part which is not known (`cobaltite_runtime::unknown::PART`).
            ("ALTER USER U IDENTIFIED BY p PROFILE \u{FFFC}", "ALTER USER U IDENTIFIED BY *** PROFILE \u{FFFC}"),
            // What the grammar did not know of GRANT and SET ROLE.
            ("IDENTIFIED BY p, q", "IDENTIFIED BY ***, ***"),
            ("ROLE R IDENTIFIED BY p, S IDENTIFIED BY q", "ROLE R IDENTIFIED BY ***, S IDENTIFIED BY ***"),
        ] {
            assert_eq!(in_statement(text), shown);
        }
    }

    /// The values of host variables: a dynamic statement in one, one which a block takes for a password, and one which USING gives
    /// for such a place-holder.
    #[test]
    fn passwords_in_host_variables_of_dynamic_statements() {
        let one = |n: &str, v: &str| vec![(n.to_string(), Some(v.to_string()))];
        let block = "BEGIN EXECUTE IMMEDIATE 'ALTER USER ' || :U || ' IDENTIFIED BY ' || :P; END;";
        for text in ["EXECUTE IMMEDIATE :S", "PREPARE S1 FROM :S", "BEGIN EXECUTE IMMEDIATE :S; END;"] {
            assert_eq!(in_values(text, one(":S", "ALTER USER U IDENTIFIED BY p")), one(":S", "ALTER USER U IDENTIFIED BY ***"), "{text}");
        }
        assert_eq!(in_values("INSERT INTO T VALUES (:S)", one(":S", "IDENTIFIED BY p")), one(":S", "IDENTIFIED BY p"));
        assert_eq!(in_values(block, [one(":U", "A"), one(":P", "p")].concat()), [one(":U", "A"), one(":P", "***")].concat());
        // Without spaces around `||`, and before a parenthesis.
        for block in [
            "BEGIN EXECUTE IMMEDIATE 'ALTER USER '||:U||' IDENTIFIED BY '||:P; END;",
            "BEGIN P('ALTER USER '||:U||' IDENTIFIED BY '||:P); END;",
            "BEGIN P('ALTER USER '||:U||' IDENTIFIED BY \"'||:P||'\" ACCOUNT LOCK'); END;",
            "BEGIN P('ALTER USER '||:U||' IDENTIFIED BY '||:P:I||' ACCOUNT LOCK'); END;",
            "BEGIN P('ALTER USER '||:U||' IDENTIFIED BY '||DBMS_ASSERT.ENQUOTE_NAME(:P, FALSE)); END;",
            "BEGIN P('ALTER USER '||:U||' IDENTIFIED BY ' || DBMS_ASSERT.ENQUOTE_NAME( :P )); END;",
            "BEGIN P('ALTER USER U IDENTIFIED BY ' || UPPER ('x') || ' REPLACE ' || UPPER (:P) || ' ACCOUNT LOCK ' || :U); END;",
            "BEGIN P('ALTER USER U IDENTIFIED BY x REPLACE '||:P||' ACCOUNT LOCK '||:U); END;",
        ] {
            assert_eq!(in_values(block, [one(":U", "A"), one(":P", "p")].concat()), [one(":U", "A"), one(":P", "***")].concat(), "{block}");
        }
        let names = [":U".to_string(), ":P".to_string()];
        assert_eq!(in_used_values(block, &names, &[":X", ":Y"], [one(":X", "A"), one(":Y", "p")].concat()), [one(":X", "A"), one(":Y", "***")].concat());
    }

    /// The values of the host variables of CONNECT, which the record of the statements has.
    #[test]
    fn passwords_in_host_variables_of_connect_bcj1764777205979() {
        let values = |text: &str, all: &[(&str, &str)]| -> Vec<String> {
            in_values(text, all.iter().map(|(n, v)| (n.to_string(), Some(v.to_string()))).collect()).into_iter().map(|(_, v)| v.unwrap()).collect()
        };
        assert_eq!(values("CONNECT :U IDENTIFIED BY :P USING :D", &[(":U", "A.B"), (":P", "pw"), (":D", "srv")]), ["A.B", "***", "srv"]);
        assert_eq!(values("CONNECT :UP", &[(":UP", "scott/tiger")]), ["scott/***"]);
        assert_eq!(values("CONNECT :up:ind", &[(":UP", "scott/tiger")]), ["scott/***"]);
        assert_eq!(values("CONNECT USING :CS", &[(":CS", "DSN=D;PWD=x")]), ["DSN=D;PWD=***"]);
        assert_eq!(values("CONNECT TO :S USER :U", &[(":S", "D"), (":U", "a.b")]), ["D", "a.***"]);
        // `.`, `/` and USING before the password of USER; `:G.P` is the item P of G.
        assert_eq!(values("CONNECT TO 'D' USER :U.:P", &[(":U", "a"), (":P", "pw")]), ["a", "***"]);
        assert_eq!(values("CONNECT TO 'D' USER :U / :P:I", &[(":U", "a"), (":P", "pw")]), ["a", "***"]);
        assert_eq!(values("CONNECT TO 'D' USER :U USING :G. P", &[(":U", "a"), (":G.P", "pw")]), ["a", "***"]);
        assert_eq!(values("CONNECT TO 'D' USER :G.U USING :G.P", &[(":U", "a"), (":P", "pw")]), ["a", "***"]);
        // Written twice, as the user and as the password.
        assert_eq!(values("CONNECT :N IDENTIFIED BY :N", &[(":N", "SCOTT")]), ["***"]);
        assert_eq!(values("SELECT :P INTO :Q FROM T", &[(":P", "PWD=x")]), ["PWD=x"]);
        assert_eq!(in_values("CONNECT :U IDENTIFIED BY :P", vec![(":P".into(), None)]), [(":P".to_string(), None)]);
    }

    /// The message of a driver, and PASS of the SQL directive (kwt1742952485167 of Visual COBOL 12.0).
    #[test]
    fn passwords_of_a_driver_and_of_pass_kwt1742952485167() {
        assert_eq!(in_message("cannot connect to DSN=D;PWD={a;}}b}, a;}b", "DSN=D;PWD={a;}}b}"), "cannot connect to DSN=D;PWD=***, ***");
        assert_eq!(in_message("no server", "DSN=D;PWD="), "no server");
        assert_eq!(in_directive("SQL(INIT DB=D PASS=Me.Secret NIST)"), "SQL(INIT DB=D PASS=*** NIST)");
        assert_eq!(in_directive("SQL(pass='Me.a b',DB=D)"), "SQL(pass='***',DB=D)");
        assert_eq!(in_directive("SQL(PASS=)"), "SQL(PASS=)");
        assert_eq!(in_directive("SQL(ONEPASS=1)"), "SQL(ONEPASS=1)");
    }
}
