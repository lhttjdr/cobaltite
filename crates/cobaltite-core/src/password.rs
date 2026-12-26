//! Passwords in what is shown of a program: a CONNECT of EXEC SQL, whose text can hold one, and PASS of the SQL directive of
//! Micro Focus, of which INIT makes such a CONNECT. Messages, the record of the statements (`run --json`, `cobaltite sql`),
//! `cobaltite ir`, the `text` of a statement of `cobaltite analyze` and the comments of the Java translation show `***` in its
//! place; what is executed, and compared with the answers of a description, is the text as it is. `CobolSql.java` has the same
//! rules (`withoutPassword`).
//!
//! The forms of CONNECT are the alternatives of `connectStatement` of `SQL.kg`, `TO server USER user USING password` among
//! them. Its pages: OpenESQL, bcj1764777205979 of Visual COBOL 12.0 (`USER 'user.password'`,
//! `'user.password'`, `user IDENTIFIED BY password`, `user/password`, `DSN` and `USING` with a connection string); Pro*COBOL
//! Programmer's Guide 19c, E.9 (`:user IDENTIFIED BY :password`, `:user_password`, `ALTER AUTHORIZATION :new_password`).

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
}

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
            '\'' | '"' => {
                // N'...' and the like: the prefix is no word of its own.
                let is_prefix = |r: &Range<usize>| r.end == at && ["N", "X", "NX", "G", "GX", "U", "UX", "E"].iter().any(|p| text[r.clone()].eq_ignore_ascii_case(p));
                if found.last().is_some_and(|(r, k)| *k == Kind::Word && is_prefix(r)) {
                    found.pop();
                }
                // A quote in it is written twice.
                let mut end = at + 1;
                let (end, next) = loop {
                    match text[end..].find(c) {
                        None => break (text.len(), text.len()),
                        Some(i) if text[end + i + 1..].starts_with(c) => end += i + 2,
                        Some(i) => break (end + i, end + i + 1),
                    }
                };
                (at + 1..end, Kind::Quoted, next)
            }
            // A delimited name of SQL Server.
            '[' => {
                let end = rest.find(']').map_or(text.len(), |i| at + i);
                (at + 1..end, Kind::Quoted, (end + 1).min(text.len()))
            }
            '.' | '/' => (at..at + 1, Kind::Separator, at + 1),
            ':' => {
                // `:STRUCT.FIELD` is one host variable, also with spaces; a dot before another colon or a quote is a separator.
                let mut end = word_end(text, after_spaces(text, at + 1));
                loop {
                    let dot = after_spaces(text, end);
                    if !text[dot..].starts_with('.') {
                        break;
                    }
                    let name = after_spaces(text, dot + 1);
                    if word_end(text, name) == name {
                        break;
                    }
                    end = word_end(text, name);
                }
                // The indicator, `:I` or `INDICATOR :I`.
                let mut next = end;
                let mut after = after_spaces(text, end);
                if text[after..word_end(text, after)].eq_ignore_ascii_case("INDICATOR") {
                    after = after_spaces(text, word_end(text, after));
                }
                if text[after..].starts_with(':') {
                    next = word_end(text, after_spaces(text, after + 1));
                }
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

/// The values of a CONNECT with what each is, by the alternatives of `connectStatement` of `SQL.kg`: RESET; DSN; USING; TO with
/// USER; the user first; AS; and the clauses which follow. A password is after IDENTIFIED BY, `.` and `/`, after USING where the
/// server is told by TO, and after ALTER AUTHORIZATION. What none of the rules takes counts as a password, so that a form which
/// is not known here hides too much and not too little. `text` can begin with EXEC SQL. None for another statement.
fn parts(text: &str) -> Vec<(Range<usize>, Part, Kind)> {
    // Each statement which is shown comes here.
    if !text.as_bytes().windows(7).any(|w| w.eq_ignore_ascii_case(b"CONNECT")) {
        return Vec::new();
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
        return Vec::new();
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
    out
}

/// The places of the values of a connection string which are passwords: `PWD` and `PASSWORD` of ODBC ("SQLDriverConnect",
/// ODBC 3 reference), and any other keyword with one of them in it; a value in braces has `}}` for `}`.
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
        } else {
            start + value.find(';').unwrap_or(value.len())
        };
        let upper = connection[start..end].to_uppercase();
        let is_secret = key.contains("PWD") || key.contains("PASSW") || upper.contains("PASSWORD=");
        if is_secret && !connection[start..end].trim().is_empty() {
            out.push(start..end);
        }
        // After the `;`, or after what follows a value in braces.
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

/// The text of a statement with `***` for each password in it, if it is a CONNECT.
pub fn in_statement(text: &str) -> Cow<'_, str> {
    let mut places = Vec::new();
    for (range, part, kind) in parts(text) {
        // The password of a host variable is in its value, not here.
        if kind != Kind::Host {
            places.extend(in_part(&text[range.clone()], part).into_iter().map(|p| range.start + p.start..range.start + p.end));
        }
    }
    if places.is_empty() { Cow::Borrowed(text) } else { Cow::Owned(hidden(text, &places)) }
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

/// The values of the host variables of the statement `text`, each with its name, with `***` for each password in them.
pub fn in_values(text: &str, values: Vec<(String, Option<String>)>) -> Vec<(String, Option<String>)> {
    let parts: Vec<(String, Part)> = parts(text).into_iter().filter(|(_, _, k)| *k == Kind::Host).map(|(r, part, _)| (bare_name(&text[r]), part)).collect();
    values
        .into_iter()
        .map(|(n, value)| {
            // A host variable which is written twice hides what any of its places does.
            let mut value = value;
            for (_, part) in parts.iter().filter(|(p, _)| is_same_name(p, &bare_name(&n))) {
                value = value.map(|v| hidden(&v, &in_part(&v, *part)));
            }
            (n, value)
        })
        .collect()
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
        assert_eq!(grammar.matches("IDENTIFIED").count(), 1, "another statement has a password");
        let start = grammar.find("def connectStatement").unwrap();
        let rule = &grammar[start..start + grammar[start..].find("\nend").unwrap()];
        let password = rule.lines().find(|l| l.contains("where def password")).unwrap();
        assert_eq!(password.split_whitespace().collect::<Vec<_>>().join(" "), "where def password = ( IDENTIFIED BY | USING | '.' | '/' ) connectionValue end");
        let mut words: Vec<&str> = rule.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase())).collect();
        words.sort_unstable();
        words.dedup();
        assert_eq!(words, ["ALTER", "AS", "AUTHORIZATION", "BY", "CONNECT", "DSN", "IDENTIFIED", "IN", "MODE", "NO", "PROMPT", "RESET", "RETURNING", "SYSDBA", "SYSOPER", "TO", "USER", "USING", "WITH"]);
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
