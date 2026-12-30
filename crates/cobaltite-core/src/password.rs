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
    /// What may be a password, or a text with one.
    Text,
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
    let upper = text.to_uppercase();
    words.iter().any(|w| upper.contains(w))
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

/// Finds the passwords in the clauses of the statements of Oracle. A text in a literal is not opened here (`rows`).
struct Secrets;

impl Secrets {
    fn of(text: &str) -> Vec<(Range<usize>, Part, Kind)> {
        let mut out = Vec::new();
        if !has_any(text, &SECRET_WORDS) {
            return out;
        }
        let all = tokens(text);
        let upper = |i: usize| all.get(i).filter(|(_, k)| *k == Kind::Word).map(|(r, _)| text[r.clone()].to_uppercase()).unwrap_or_default();
        // What the grammar did not know of a statement can begin with IDENTIFIED: a list as that of GRANT is possible.
        let mut is_list = upper(0) == "IDENTIFIED";
        let (mut is_key_management, mut is_pluggable) = (false, false);
        let mut state = State::Other;
        let mut end = 0;
        for (i, (range, kind)) in all.iter().enumerate() {
            // Of a password which was taken with it.
            if range.start < end {
                continue;
            }
            let has_comma = text[end..range.start].contains(',');
            let (word, next) = (upper(i), upper(i + 1));
            // Another password behind a comma, as in GRANT.
            if state == State::After && has_comma && is_list && next != "IDENTIFIED" {
                state = State::Expected;
            }
            end = range.end;
            if state == State::Expected && *kind != Kind::Separator {
                let is_next_quoted = all.get(i + 1).is_some_and(|(_, k)| *k == Kind::Quoted);
                // The quotes around a password can be quotes of a literal which is not all there.
                if word == "VALUES" && is_next_quoted || *kind == Kind::Quoted && text[range.clone()].trim().trim_matches('"').is_empty() {
                    continue;
                }
                if word == "EXTERNAL" && next == "STORE" || word == "FOR" && next == "CLIENT" {
                    state = State::Other;
                    continue;
                }
                if *kind == Kind::Word {
                    // A password without quotes, with what cannot be in one too: the statement is an error, and is shown for it.
                    let rest = &text[range.start..];
                    let stop = rest.find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ')' | '\'' | '"')).unwrap_or(rest.len());
                    end = range.start + rest[..stop].find("/*").unwrap_or(stop);
                }
                out.push((range.start..end, Part::Password, *kind));
                state = State::After;
                continue;
            }
            let before = if i > 0 { upper(i - 1) } else { String::new() };
            is_list |= word == "GRANT";
            is_key_management |= word == "ADMINISTER";
            is_pluggable |= word == "PLUGGABLE";
            state = match word.as_str() {
                _ if *kind == Kind::Separator => state,
                "IDENTIFIED" => State::Identified,
                "BY" if state == State::Identified => State::Expected,
                "REPLACE" if state == State::After => State::Expected,
                "SET" if state == State::After && is_key_management => State::Expected,
                "SECRET" if is_key_management => State::Expected,
                "USING" if is_key_management && before == "MIGRATE" => State::Expected,
                "USING" if is_pluggable && matches!(before.as_str(), "ENCRYPT" | "DECRYPT") => State::Expected,
                _ => State::Other,
            };
        }
        out
    }
}

/// The values of a statement which can hold a password, with what each is: those of a CONNECT, or those of another statement.
/// `is_forced`: a value which it is given has a clause with a password.
fn parts(text: &str, is_forced: bool) -> Vec<(Range<usize>, Part, Kind)> {
    let urls = in_urls(text).into_iter().filter(|u| !u.password.is_empty()).map(|u| (u.password, Part::Password, Kind::Quoted));
    let urls: Vec<_> = urls.collect();
    let connect = of_connect(text);
    if let (Some(all), true) = (&connect, urls.is_empty()) {
        return all.clone();
    }
    {
        let mut all = connect.unwrap_or_else(|| rows::of(text, is_forced));
        all.extend(urls);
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
    }
}

/// A URL with a user: where its password is, and whether the `@` behind it was found.
struct Url {
    password: Range<usize>,
    is_whole: bool,
}

/// The URLs with a user and a password in `text`, `scheme://user:password@host`, wherever they stand. Digits alone behind the colon are a
/// port. A password can have an `@` or a `/` in it which should be written as `%40` or `%2F`: the last `@` before a space or the end of the
/// literal counts. Where there is none, the text is cut, or something is joined to it: the rest is hidden.
fn in_urls(text: &str) -> Vec<Url> {
    let mut out = Vec::new();
    let (mut at, mut end, mut last) = (0, 0, None);
    while let Some(i) = text[at..].find("://") {
        let start = at + i + 3;
        if start > end || end == 0 {
            // Of the quotes only that ends it in which it stands, and it is no end if it is written twice.
            let before = text[..start - 3].trim_end_matches(|c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-' | '_' | ':'));
            let quote = before.chars().next_back();
            let is_quote = |c: char| matches!(c, '\'' | '"') && quote.is_some_and(|q| q == c || !matches!(q, '\'' | '"'));
            let mut chars = text[start..].char_indices().peekable();
            end = text.len();
            while let Some((i, c)) = chars.next() {
                if c.is_whitespace() || is_quote(c) && chars.next_if(|(_, n)| *n == c).is_none() {
                    end = start + i;
                    break;
                }
            }
            last = text[start..end].rfind('@').map(|i| start + i);
        }
        at = start;
        let authority = text[start..end].split(['/', '?', '#', ';']).next().unwrap_or_default();
        let Some(colon) = authority.find(':') else { continue };
        let port = &authority[colon + 1..];
        let is_port = match authority.rfind('@') {
            Some(user) => user < colon,
            None => authority.starts_with('[') || !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()),
        };
        if !is_port {
            let from = start + colon + 1;
            let whole = last.filter(|&l| l >= from);
            out.push(Url { password: from..whole.unwrap_or(end), is_whole: whole.is_some() });
            at = end;
        }
    }
    out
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
        Part::Text if rows::has_clause(value) => places(value),
        Part::Text => all(0),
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
    places_with(text, false)
}

/// [`places`]. `is_forced`: something else tells that the statement has to do with a password, so each literal can be it.
pub fn places_with(text: &str, is_forced: bool) -> Vec<Range<usize>> {
    let of_part = |(range, part, _): (Range<usize>, Part, Kind)| in_part(&text[range.clone()], part).into_iter().map(move |p| range.start + p.start..range.start + p.end);
    parts(text, is_forced).into_iter().filter(|(_, _, kind)| *kind != Kind::Host).flat_map(of_part).collect()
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

/// [`in_statement`] of a statement which is executed with values of host variables. `has_secret`: one of them [has the text of a statement
/// with a password](has_secret), so any literal can be the password.
pub fn in_statement_with(text: &str, has_secret: bool) -> String {
    hidden(text, &places_with(text, has_secret))
}

/// Whether one of the values, as they are and not as they are shown, has the text of a statement with a password, or a part of one.
pub fn has_secret(values: &[(String, Option<String>)]) -> bool {
    values.iter().any(|(_, v)| v.as_deref().is_some_and(rows::is_secret))
}

/// Whether what comes behind `before` is in quotes, those of q'[...]' of Oracle among them, and not in brackets alone.
fn is_in_quotes(before: &str) -> bool {
    let mut last = before.chars().rev();
    let (first, second, third) = (last.next(), last.next(), last.next());
    matches!(first, Some('\'' | '"')) || second == Some('\'') && matches!(third, Some('q' | 'Q'))
}

/// Whether the text of a statement has to do with a password, also one in a host variable or a word without quotes.
pub fn has_password(text: &str) -> bool {
    !parts(text, false).is_empty() || rows::is_secret(text)
}

/// The comments `lines` which stand within the statement `statement`, `EXEC SQL ... END-EXEC`; `with_lines` is its text with them in their
/// places. What makes a word of a comment a password can be in the statement around it, so each of them is hidden whole if the statement, with
/// or without them, or one of them has to do with a password. Else they are read as [`in_comment`] does.
pub fn in_comments_of_statement(statement: &str, with_lines: &str, lines: &[String]) -> Vec<String> {
    match [statement, with_lines].into_iter().chain(lines.iter().map(String::as_str)).any(has_password) {
        true => vec![HIDDEN.into(); lines.len()],
        false => in_comment(lines),
    }
}

/// The places of the passwords in quotes of each CONNECT of a comment, which need not be in EXEC SQL there.
fn of_connects_in(text: &str, upper: &str) -> Vec<Range<usize>> {
    let is_part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
    let word = "CONNECT".len();
    let starts: Vec<usize> = upper.match_indices("CONNECT").map(|(at, _)| at).filter(|&at| !is_part(text[..at].chars().next_back()) && !is_part(text[at + word..].chars().next())).collect();
    let mut out = Vec::new();
    for (i, &start) in starts.iter().enumerate() {
        // Up to the next one, so that a comment with many of them takes one pass. A literal which goes on there is hidden with all behind it.
        let end = starts.get(i + 1).copied().unwrap_or(text.len());
        for (range, part, _) in of_connect(&text[start..end]).unwrap_or_default().into_iter().filter(|(_, _, kind)| *kind == Kind::Quoted) {
            if start + range.end == end && end < text.len() {
                out.push(start + range.start..text.len());
            } else {
                out.extend(in_part(&text[start..end][range.clone()], part).into_iter().map(|p| start + range.start + p.start..start + range.start + p.end));
            }
        }
    }
    out
}

/// How many clauses before one quote of a comment are read: a name of the rows can have others in it, as OLD_PASSWORD.
const CLAUSES_OF_A_QUOTE: usize = 6;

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
    let mut places: Vec<Range<usize>> = in_urls(&text).into_iter().map(|u| u.password).filter(|p| !p.is_empty()).collect();
    for (start, _) in upper.match_indices("EXEC SQL").chain(upper.match_indices("EXECUTE SQL")) {
        if let Some(end) = upper[start..].find("END-EXEC") {
            places.extend(of(parts(&text[start..start + end], false), start));
        }
    }
    places.extend(of_connects_in(&text, &upper));
    // An apostrophe of the words around it is no quote, so each clause is read from its own first word too.
    let mut clauses: Vec<usize> = rows::clauses().chain(["IDENTIFIED"]).flat_map(|w| upper.match_indices(w)).map(|(at, _)| at).collect();
    clauses.sort_unstable();
    clauses.dedup();
    let quotes: Vec<usize> = text.match_indices(['\'', '"']).map(|(at, _)| at).collect();
    for (i, &start) in clauses.iter().enumerate() {
        let Some(&quote) = quotes.get(quotes.partition_point(|q| *q < start)) else { break };
        // Of many clauses before one quote only the last ones can have it as their value.
        if clauses.get(i + CLAUSES_OF_A_QUOTE).is_some_and(|&next| next < quote) {
            continue;
        }
        // Each is read to the end of its literal, or to a part of it, so that a comment with many of them takes one pass. If that is not all
        // of the literal, everything behind it is hidden.
        let far = (quote..=text.len().min(quote + 512)).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(quote);
        let end = quoted_at(&text[..far], quote, if text[quote..].starts_with('"') { '"' } else { '\'' }).next;
        let near = (quote..=end).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(quote);
        let mut found = rows::of(&text[start..near], false);
        found.retain(|(r, _, kind)| *kind == Kind::Quoted && is_in_quotes(&text[..start + r.start]));
        if let Some((first, _, _)) = found.iter().min_by_key(|(r, _, _)| r.start) {
            if start + first.end == near && near < text.len() {
                places.push(start + first.start..text.len());
            } else {
                let first = first.start;
                found.retain(|(r, _, _)| r.start == first);
                places.extend(of(found, start));
            }
        }
    }
    {
        let start = 0;
        let mut found = rows::of(&text, false);
        found.retain(|(r, _, kind)| *kind == Kind::Quoted && is_in_quotes(&text[..start + r.start]));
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

/// The values of the host variables of the statement `text`, each with its name, as they are shown: in the record of the statements, and in
/// each message. `executed`: the text which the statement executes, as EXECUTE that of PREPARE: which value is for which of its place-holders
/// is not looked at. If it has to do with a password, or is known only in part, or if a value has the text of a statement with one,
/// each value is hidden; else those which `text` has at the place of a password.
pub fn in_values(text: &str, executed: Option<&str>, values: Vec<(String, Option<String>)>) -> Vec<(String, Option<String>)> {
    let is_forced = has_secret(&values) || executed.is_some_and(|t| t.contains(HIDDEN_PART) || rows::is_secret(t));
    let secret: Vec<(String, Part)> = parts(text, is_forced).into_iter().filter(|(_, _, k)| *k == Kind::Host).map(|(r, part, _)| (bare_name(&text[r]), part)).collect();
    let shown = |name: &str, value: &str| {
        let name = bare_name(name);
        // A host variable which is written twice hides what any of its places does. Those of a descriptor have names of their own.
        let is = |part: Part| is_forced && part == Part::Text || secret.iter().any(|(h, p)| *p == part && is_same_name(h, &name));
        let value = [Part::Password, Part::Text, Part::Login, Part::Other].into_iter().filter(|p| is(*p)).fold(value.to_string(), |v, part| hidden(&v, &in_part(&v, part)));
        // Each can have the text of a statement.
        in_statement(&value).into_owned()
    };
    let shown = |(n, v): (String, Option<String>)| {
        let v = v.map(|v| shown(&n, &v));
        (n, v)
    };
    values.into_iter().map(shown).collect()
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

    type Values = Vec<(String, Option<String>)>;

    fn in_values(text: &str, values: Values) -> Values {
        super::in_values(text, None, values)
    }

    /// The seconds which the thread has had a processor (Linux), else those of the clock.
    fn processor_time() -> f64 {
        let own = std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok());
        static BEGIN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        own.map_or_else(|| BEGIN.get_or_init(std::time::Instant::now).elapsed().as_secs_f64(), |ns| ns / 1e9)
    }

    /// The values which USING gives to the statement `executed`, or a descriptor, whose names are of its own.
    fn given_to(executed: &str, values: Values) -> Values {
        super::in_values("EXECUTE S1 USING :X", Some(executed), values)
    }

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
            // A connection string in another statement.
            ("SELECT 'PWD=x' INTO :Q FROM T", "SELECT '***' INTO :Q FROM T"),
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
                let shown = in_statement(&text);
                assert!(!shown.contains("Secret9"), "{shown}");
                // A clause tells its value, so nothing else is hidden.
                assert!(!is_clause(form) || shown == text.replace("Secret9", HIDDEN), "{shown}");
                let values = in_values(&text, vec![(":NAME".into(), Some("Me".into())), (":Q".into(), Some("Secret9".into()))]);
                assert!(!form.contains(":Q") || values[1].1.as_deref() == Some(HIDDEN), "{text}: {values:?}");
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
            (&["It doesn't work with PASSWORD = 'p', and isn't IDENTIFIED BY 'q'"], &["It doesn't work with PASSWORD = '***'***'t IDENTIFIED BY '***'"]),
            (&["EXEC sp_addlogin 'L', 'p'"], &["EXEC sp_addlogin '***', '***'"]),
            (&["CONNECT to the server; the user is identified by name", "PASSWORD = the one of the user, SECRET = none"], &["CONNECT to the server; the user is identified by name", "PASSWORD = the one of the user, SECRET = none"]),
            (&["EXEC SQL CONNECT comes later"], &["EXEC SQL CONNECT comes later"]),
            (&["", "MOVE 'x' TO PASSWORD"], &["", "MOVE 'x' TO PASSWORD"]),
            (&["See http://U:p@H/P, and http://H:80/P"], &["See http://U:***@H/P, and http://H:80/P"]),
        ] {
            let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
            assert_eq!(in_comment(&lines), shown);
        }
        // CONNECT without EXEC SQL: what is in quotes (OpenESQL, bcj1764777205979).
        for (line, shown) in [
            ("CONNECT TO 'db' USER 'u.geheim'", "CONNECT TO 'db' USER 'u.***'"),
            ("Was: CONNECT TO DB USER U USING 'geheim'", "Was: CONNECT TO DB USER U USING '***'"),
            ("It isn't CONNECT 'u/geheim', nor CONNECT 'v/geheim'", "It isn't CONNECT 'u/***', nor CONNECT 'v/***'"),
            ("CONNECT USING 'DSN=D;PWD=geheim'", "CONNECT USING '***'"),
            ("CONNECT TO 'db' USER 'u.my connect geheim'", "CONNECT TO 'db' USER '***"),
            ("DISCONNECT 'a.b' and CONNECT-DB 'a.b'", "DISCONNECT 'a.b' and CONNECT-DB 'a.b'"),
        ] {
            assert_eq!(in_comment(&[line.to_string()]), [shown]);
        }
        // Within a statement, whose words tell what they are, each line whole.
        for (before, line, after, is_hidden) in [
            ("CONNECT TO 'db'", "USER 'u.geheim'", "USER 'u.x'", true),
            ("CREATE LOGIN B WITH PASSWORD =", "'geheim'", "'x'", true),
            ("CREATE LOGIN B WITH PASSWORD =", "geheim", ":P", true),
            ("CREATE USER U IDENTIFIED", "BY geheim", "BY x", true),
            ("SELECT A FROM T", "PASSWORD = geheim", "", true),
            ("SET ENCRYPTION PASSWORD", "it isn't 'geheim'", "= :P", true),
            // `/*` of a line takes the words behind it; words which are only together a clause; one without a value.
            ("CREATE LOGIN B", "geheim /* old", "WITH PASSWORD = :P", true),
            ("CREATE USER U IDENTIFIED", "BY geheim", "", true),
            ("CREATE LOGIN B WITH PASSWORD =", "-- geheim", "", true),
            ("SELECT A FROM T", "the old key 'K'", "WHERE B = 'x'", false),
            ("SELECT A FROM T", "PASSWORD of the user", "WHERE PASSWORD = 'x'", false),
        ] {
            let of = |line: &str| format!("EXEC SQL {before}\n{line}\n{after} END-EXEC");
            let shown = in_comments_of_statement(&of(""), &of(line), &[line.to_string()]);
            assert_eq!(shown, [if is_hidden { HIDDEN } else { line }], "{before}");
        }
        let two = ["see /* old".to_string(), "PASSWORD = geheim".to_string()];
        assert_eq!(in_comments_of_statement("EXEC SQL SELECT A FROM T END-EXEC", &format!("EXEC SQL SELECT A {} FROM T END-EXEC", two.join("\n")), &two), [HIDDEN, HIDDEN]);
        // However long what is before the password is, and the password itself, also behind an apostrophe which is no quote.
        for length in [100, 511, 600, 5000] {
            let (spaces, long) = (" ".repeat(length), format!("{}Secret9", "x".repeat(length)));
            for text in [format!("It isn't PASSWORD ={spaces}'Secret9'"), format!("It isn't PASSWORD = '{long}'"), format!("It isn't PASSWORD = '{long}"), format!("It isn't IDENTIFIED BY q'[{long}]'")] {
                let shown = in_comment(&[text]).concat();
                assert!(!shown.contains("Secret9") && shown.starts_with("It isn"), "{length}: {shown}");
            }
        }
    }

    /// Each statement of Oracle, SQL Server and Db2 with a password at each place of a text and in each notation of a literal: all of the
    /// password is hidden, and only it where a clause tells it.
    #[test]
    fn passwords_at_each_place_in_each_notation() {
        let mut wrong = Vec::new();
        let mut all = combinations(include_str!("../tests/data/statement-passwords.txt"), true);
        all.extend(combinations(include_str!("../tests/data/sqlserver-db2-passwords.txt"), false));
        assert!(all.len() > 20000, "{}", all.len());
        for (name, text) in &all {
            let shown = in_statement(text);
            // Where a clause of a known text tells its value, nothing else is hidden.
            let mut names = name.split('\t');
            let (form, place, notation) = (names.next().unwrap(), names.next().unwrap(), names.next().unwrap());
            let is_known = is_clause(form) && ["first", "behind EXEC SQL", "before a query", "in EXEC", "in EXECUTE IMMEDIATE", "in PREPARE"].contains(&place) && notation.contains("'...'");
            if shown.contains("Secret9") || is_known && shown != text.replace("Secret9", HIDDEN) {
                wrong.push(format!("{name}\n    {}", shown.replace('\n', "\\n")));
            }
        }
        assert!(wrong.is_empty(), "{} of {} are wrong:\n{}", wrong.len(), all.len(), wrong.join("\n"));
    }

    /// What stands before a password tells nothing: a function or a statement with one is hidden behind anything, and so are the values of a
    /// dynamic text of Transact-SQL (sp_executesql, EXECUTE).
    #[test]
    fn passwords_behind_everything() {
        let all = behind_everything();
        assert!(all.len() > 2000, "{}", all.len());
        let shown: Vec<String> = all.iter().map(|t| in_statement(t).into_owned()).filter(|t| t.contains("Secret9")).collect();
        assert!(shown.is_empty(), "{} are shown:\n{}", shown.len(), shown.join("\n"));
    }

    /// 1 MB of each part over and over is read in one pass, as a statement, and as a value of one; literals in literals are read to a
    /// depth, and hidden whole below it.
    #[test]
    fn long_texts_take_no_long_time() {
        // Four times the length takes about four times the time of the processor, and sixteen times if something is read again for each
        // part. The clock would count what else runs on the machine.
        let time = |name: &str, text: String| {
            let begin = processor_time();
            let shown = in_statement(&text);
            assert!(name == "open quote" || shown.len() > 10, "{name}");
            super::in_values("EXEC P :A", Some(&text), vec![(":A".into(), Some(text.clone()))]);
            in_comment(&[text]);
            processor_time() - begin
        };
        for ((name, short), (_, long)) in long_texts(1 << 18).into_iter().zip(long_texts(1 << 20)) {
            let (short, long) = (time(name, short), time(name, long));
            assert!(long < 2.0 || long < 10.0 * short, "{name}: {short} s, and {long} s for four times the length");
        }
        let mut deep = "SET ENCRYPTION PASSWORD = 'Secret9'".to_string();
        for _ in 0..15 {
            deep = format!("EXEC ('{}')", deep.replace('\'', "''"));
            assert!(!in_statement(&deep).contains("Secret9"), "{}", deep.len());
        }
    }

    /// A text which ends anywhere is read too: what the grammar skipped, or a literal which is cut.
    #[test]
    fn a_text_which_ends_anywhere_is_read() {
        for form in include_str!("../tests/data/sqlserver-db2-passwords.txt").lines().filter(|l| !l.starts_with('#')) {
            for (end, _) in form.char_indices() {
                let shown = in_statement(&form[..end]);
                // Before its `@`, http://U:Secret9 can be a host with its port.
                assert!(!shown.contains("Secret9") || shown.contains("http:"), "{shown}");
            }
        }
        // Of these the part which tells a password can be cut off.
        for text in texts() {
            text.char_indices().for_each(|(end, _)| assert!(end == 0 || !in_statement(&text[..end]).is_empty()));
        }
    }

    /// Whether a form of the data is one of the statements whose clause tells which value is the password.
    fn is_clause(form: &str) -> bool {
        ["CREATE", "ALTER", "OPEN", "BACKUP", "RESTORE", "ADD", "COPY", "SET", "GRANT", "ADMINISTER"].contains(&form.split(' ').next().unwrap_or_default()) && !form.contains("EXTERNAL TABLE") && !form.contains("Provider=")
    }

    /// Each row of the list `password/rows.txt` hides a password: a clause its value, any other each literal of the text.
    #[test]
    fn each_row_of_the_list_hides_a_password() {
        let mut count = 0;
        for row in ROWS.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let words: Vec<&str> = row.split(' ').collect();
            let name = words[1..].join(" ");
            let (text, shown) = match words[0] {
                "assigned" => (format!("X {name} = 'Secret9', A = 'a'"), format!("X {name} = '***', A = 'a'")),
                "option" => (format!("X {name} 'Secret9', A 'a'"), format!("X {name} '***', A 'a'")),
                "parameter" => (format!("EXEC P @A_{name}_B = 'Secret9', @A = 'a'"), format!("EXEC P @A_{name}_B = '***', @A = '***'")),
                "function" => (format!("X {name}('a', 'Secret9')"), format!("X {name}('***', '***')")),
                "procedure" => (format!("EXEC S.{name} 'a', 'Secret9'"), format!("EXEC S.{name} '***', '***'")),
                "text" => (format!("EXEC {name} @S, 'Secret9'"), format!("EXEC {name} @S, '***'")),
                _ => (format!("EXEC {name} 'a', 'b'"), format!("EXEC {name} 'a', 'b'")),
            };
            assert_eq!(in_statement(&text), shown, "{row}");
            count += 1;
        }
        assert!(count > 70, "{count}");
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
        ] {
            // What is joined to a text beside the password is hidden too.
            assert_eq!(in_values(text, two("A", "p")), two("***", "***"), "{text}");
        }
        for text in ["SELECT DECRYPT_CHAR(A, RTRIM(:P)) INTO :A FROM T WHERE B = :U", "SELECT A FROM OPENROWSET('P', :U; 'a'; :P, D.S.T)"] {
            assert_eq!(in_values(text, two("A", "p")), two("***", "***"), "{text}");
        }
        for text in ["ALTER LOGIN L WITH NAME = :U, PASSWORD = :P", "SET ENCRYPTION PASSWORD = :P WITH HINT :U"] {
            assert_eq!(in_values(text, two("A", "p")), two("A", "***"), "{text}");
        }
        // Each host variable can have the text of a statement.
        for text in [
            "EXECUTE IMMEDIATE :P",
            "PREPARE S1 FROM :P",
            "EXEC sp_executesql :P",
            "SELECT 1; EXEC (:P)",
            "INSERT INTO T EXEC (:P)",
        ] {
            assert_eq!(in_values(text, two("A", "CREATE LOGIN L WITH PASSWORD = 'p'")), two("***", "CREATE LOGIN L WITH PASSWORD = '***'"), "{text}");
        }
        assert_eq!(in_values("INSERT INTO T VALUES (:U, :P)", two("A", "PASSWORD = 'p'")), two("***", "PASSWORD = '***'"));
        // A value which has the text with the password opens the statement: any other value and literal can be the password.
        let values = two("p", "CREATE LOGIN L WITH PASSWORD = '#'");
        assert_eq!(in_values("EXEC MINE :P, :U, 'p'", values.clone()), two("***", "CREATE LOGIN L WITH PASSWORD = '***'"));
        assert_eq!(in_statement_with("EXEC MINE :P, :U, 'p'", has_secret(&values)), "EXEC MINE :P, :U, '***'");
        assert_eq!(in_statement_with("EXEC MINE :P, :U, 'p'", has_secret(&two("A", "B"))), "EXEC MINE :P, :U, 'p'");
        // Told by the value as it is: the one which is shown need not have the clause any more.
        let values = two("p", "SET @S = 'PASSWORD = ' + '#'");
        assert!(has_secret(&values) && !has_secret(&in_values("EXEC MINE :P, :U, 'p'", values)));
        // Given with a dynamic text.
        for text in ["EXEC sp_executesql N'EXEC sp_addlogin ''L'', @b', N'@b sysname', :P", "EXEC ('EXEC sp_addlogin ''L'', ?', :P) AT S", "EXEC sp_executesql :U, N'@b sysname', @b = :P", "DECLARE @B SYSNAME = :P; EXEC sp_addlogin 'L', @B"] {
            let values = in_values(text, two("A", "p"));
            assert_eq!(values[1].1.as_deref(), Some("***"), "{text}");
        }
        assert_eq!(in_values("DECLARE C CURSOR FOR SELECT A FROM T WHERE PASSWORD = :P", two("A", "p")), two("A", "p"));
        assert_eq!(in_values("BEGIN DELETE FROM T WHERE PASSWORD = :P; END;", two("A", "p")), two("A", "***"));
        assert_eq!(in_values("SELECT A FROM OPENDATASOURCE(:U, :P).D.S.T", two("A", "UID=U;PWD=p q;X=1")), two("***", "UID=U;PWD=***;X=1"));
        // A connection string for a statement of which nothing tells that it takes one.
        for (value, shown) in [("UID=U;PWD=p q", "UID=U;PWD=***"), ("UID=U;PWD={p;q}", "UID=U;PWD=***"), ("UID=U;PWD='p q'", "UID=U;PWD='***'")] {
            assert_eq!(in_values("INSERT INTO T VALUES (:U, :P)", two("A", value)), two("***", shown), "{value}");
        }
        assert_eq!(in_values("SELECT SOAPHTTPNC(:P, :U, 'b') FROM T", two("A", "http://u:p@h/x")), two("***", "***"));
        // A URL: its password alone, or each value if it is put together.
        assert_eq!(in_values("INSERT INTO T VALUES (:U, :P)", two("A", "http://U:p@H/P")), two("A", "http://U:***@H/P"));
        assert_eq!(in_values("INSERT INTO T VALUES (:U, 'http://U:' || :P || '@H')", two("A", "p")), two("***", "***"));
        // Of a statement which is executed, whose place-holders are not looked at: all, also of a text known only in part.
        for text in ["INSERT INTO T VALUES (ENCRYPT(?, ?))", "CALL sp_addlogin(?, ?)", "SET ENCRYPTION PASSWORD = ?", "ALTER USER U IDENTIFIED BY :A", "UPDATE T SET A = ? \u{FFFC}", "SELECT 1; SET PASSWORD = ?"] {
            assert_eq!(given_to(text, two("A", "p")), two("***", "***"), "{text}");
        }
        for text in ["INSERT INTO T VALUES (?, 'a', ?)", "UPDATE T SET PASSWORD = ? WHERE A = ?", "SELECT A FROM T WHERE B = ?"] {
            assert_eq!(given_to(text, two("A", "p")), two("A", "p"), "{text}");
        }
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
            // A literal of a query or of a row can have a statement in it too.
            ("INSERT INTO T VALUES ('IDENTIFIED BY x')", "INSERT INTO T VALUES ('IDENTIFIED BY ***')"),
            ("EXEC SQL AT D1 FOR :N INSERT INTO T VALUES ('IDENTIFIED BY x') END-EXEC", "EXEC SQL AT D1 FOR :N INSERT INTO T VALUES ('IDENTIFIED BY ***') END-EXEC"),
            // In a block.
            ("BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY ' || 'p' || ' REPLACE ' || 'q'; END;", "BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY ' || '***' || '***' || '***'; END;"),
            ("BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY \"' || :P || '\" REPLACE \"q\"'; END;", "BEGIN EXECUTE IMMEDIATE 'ALTER USER U IDENTIFIED BY \"' || :P || '***'; END;"),
            // Without spaces around `||`.
            ("BEGIN P('ALTER USER U IDENTIFIED BY '||'p'||' REPLACE '||'q'); END;", "BEGIN P('ALTER USER U IDENTIFIED BY '||'***'||'***'||'***'); END;"),
            // A function around it.
            ("BEGIN P('ALTER USER U IDENTIFIED BY ' || F(:P) || ' REPLACE ' || 'q'); END;", "BEGIN P('ALTER USER U IDENTIFIED BY ' || F(:P) || '***' || '***'); END;"),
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
        assert_eq!(in_values("INSERT INTO T VALUES (:S)", one(":S", "IDENTIFIED BY p")), one(":S", "IDENTIFIED BY ***"));
        assert_eq!(in_values(block, [one(":U", "A"), one(":P", "p")].concat()), [one(":U", "***"), one(":P", "***")].concat());
        // Without spaces around `||`, and before a parenthesis. What is joined beside the password is hidden too.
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
            assert_eq!(in_values(block, [one(":U", "A"), one(":P", "p")].concat()), [one(":U", "***"), one(":P", "***")].concat(), "{block}");
        }
        // CONNECT as a value has its own forms.
        assert_eq!(in_values("INSERT INTO T VALUES (:S)", one(":S", "CONNECT scott/tiger")), one(":S", "CONNECT scott/***"));
        // The clause is in the value of the one, the password in that of the other.
        assert_eq!(in_values("EXECUTE IMMEDIATE :A || :P", [one(":A", "ALTER USER U IDENTIFIED BY"), one(":P", "p")].concat())[1..], one(":P", "***"));
        assert_eq!(given_to(block, [one(":X", "A"), one(":Y", "p")].concat()), [one(":X", "***"), one(":Y", "***")].concat());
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
        assert_eq!(values("SELECT :P INTO :Q FROM T", &[(":P", "PWD=x")]), ["PWD=***"]);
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
