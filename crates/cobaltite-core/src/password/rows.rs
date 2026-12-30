//! The passwords of the statements of SQL Server and Db2, by the list `rows.txt`, and of a text with other texts in it. `SecretRows` of
//! `CobolSql.java` reads alike.
//!
//! A clause as `PASSWORD = 'p'` tells its value. Where something else than such a clause has to do with a password, a literal with one,
//! a variable, a function or a procedure, or a text which is not known, no reading of the statement tells which value is the password:
//! then each literal and host variable of the whole text is hidden ([`is_open`]). What is hidden without need by this is no defect.

use super::{host_at, in_connection, in_part, in_urls, quoted_at, Kind, Part, Secrets, HIDDEN_PART};
use std::ops::Range;
use std::sync::OnceLock;

/// The list, a row a line.
pub const ROWS: &str = include_str!("rows.txt");

#[derive(Debug, Default)]
struct Rows {
    assigned: Vec<&'static str>,
    /// With the word which has to be before it, or "".
    options: Vec<(&'static str, &'static str)>,
    parameters: Vec<&'static str>,
    functions: Vec<&'static str>,
    procedures: Vec<&'static str>,
    texts: Vec<&'static str>,
    harmless: Vec<&'static str>,
}

fn rows() -> &'static Rows {
    static ALL: OnceLock<Rows> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Rows::default();
        for line in ROWS.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let words: Vec<&'static str> = line.split(' ').collect();
            let name = words[words.len() - 1];
            match words[0] {
                "assigned" => all.assigned.push(name),
                "option" => all.options.push((if words.len() > 2 { words[1] } else { "" }, name)),
                "parameter" => all.parameters.push(name),
                "function" => all.functions.push(name),
                "procedure" => all.procedures.push(name),
                "text" => all.texts.push(name),
                "harmless" => all.harmless.push(name),
                other => unreachable!("{other} in rows.txt"),
            }
        }
        all
    })
}

/// Whether a text can have a password by the list, or executes something.
pub(super) fn may_have(text: &str) -> bool {
    // The shortest of the names.
    if text.len() < 3 {
        return false;
    }
    let upper = text.to_uppercase();
    let r = rows();
    let has = |name: &str| upper.contains(name);
    r.options.iter().any(|(_, n)| has(n)) || r.assigned.iter().chain(&r.parameters).chain(&r.functions).chain(&r.procedures).any(|n| has(n)) || ["EXEC", "CALL", "OPEN", "SP_", "XP_", "://"].iter().any(|n| has(n))
}

/// The names of the clauses and options with a password.
pub(super) fn clauses() -> impl Iterator<Item = &'static str> {
    rows().assigned.iter().copied().chain(rows().options.iter().map(|(_, n)| *n))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PieceKind {
    Word,
    Quoted,
    /// A name in brackets.
    Name,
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
    let bytes = text.as_bytes();
    let (mut depth, mut at, mut first) = (0, 0, None);
    while at + 1 < bytes.len() && depth < DEEPEST {
        match &bytes[at..at + 2] {
            b"/*" => depth += 1,
            b"*/" => {
                depth -= 1;
                first = first.or(Some(at + 2));
            }
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return at;
        }
    }
    let next = || text.get(at..).and_then(|rest| rest.find("*/")).map(|i| at + i + 2);
    first.or_else(next).unwrap_or(text.len())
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
                (q.content, if c == '[' { PieceKind::Name } else { PieceKind::Quoted }, q.next)
            }
            ':' if rest.starts_with(":=") => mark(':', 2),
            // A label, `X: EXEC ...`.
            ':' if rest[1..].starts_with(char::is_whitespace) && found.last().is_some_and(|p| p.kind == PieceKind::Word && p.range.end == at) => mark(':', 1),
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

/// How deep comments and literals in one another are read. A literal below it is hidden whole.
const DEEPEST: usize = 12;
/// The words which can be before the name of a procedure which is executed.
const EXECUTES: [&str; 5] = ["EXEC", "EXECUTE", "EXECSP", "CALL", "SQL"];
/// The words which can be in the place of a value and are none.
const NO_VALUES: [&str; 8] = ["NULL", "DEFAULT", "OUTPUT", "OUT", "IN", "INOUT", "WITH", "EXPIRE"];
/// The words which end the arguments of a procedure: words of a statement which cannot be a name without quotes.
const ENDS: [&str; 24] = [
    "ADD", "ALTER", "BACKUP", "BEGIN", "CREATE", "DECLARE", "DELETE", "DENY", "DROP", "ELSE", "END", "GRANT", "IF", "INSERT", "MERGE", "OPEN", "PRINT", "RESTORE", "RETURN", "REVOKE", "SELECT", "SET", "UPDATE",
    "WHILE",
];
/// The words behind EXECUTE which are no name of a procedure.
const NO_NAMES: [&str; 4] = ["AS", "IMMEDIATE", "ON", "SQL"];
/// The words before a parenthesis which are no function.
const NO_FUNCTIONS: [&str; 6] = ["AND", "AS", "FROM", "NOT", "ON", "OR"];
/// The words of statements which are no query, INSERT, UPDATE or DELETE. They can be names of columns, which is not looked at.
const OTHERS: [&str; 26] = [
    "ADD", "ALTER", "BACKUP", "BEGIN", "CALL", "COPY", "CREATE", "CREDENTIAL", "DECLARE", "DENY", "DROP", "ENCRYPTION", "EXEC", "EXECSP", "EXECUTE", "GRANT", "IDENTIFIED", "IF", "MERGE", "OPEN", "PREPARE", "PRINT",
    "RESTORE", "RETURN", "REVOKE", "WHILE",
];

/// Where a piece is of a statement which executes a procedure.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Other,
    /// Behind EXEC, before the end of the name of the procedure or of the variable which gets its result.
    Name,
    Arguments,
}

/// The word of the piece `i` in upper case, "" for what is none.
fn upper(text: &str, all: &[Piece], i: usize) -> String {
    all.get(i).filter(|p| p.kind == PieceKind::Word).map(|p| text[p.range.clone()].to_uppercase()).unwrap_or_default()
}

fn is_mark(all: &[Piece], i: usize, marks: &[char]) -> bool {
    all.get(i).is_some_and(|p| matches!(p.kind, PieceKind::Mark(c) if marks.contains(&c)))
}

/// The passwords of a statement. `is_forced`: a value which it is given has a clause with a password.
pub(super) fn of(text: &str, is_forced: bool) -> Vec<(Range<usize>, Part, Kind)> {
    let mut out = Vec::new();
    if is_forced || super::may_have(text) {
        let places: Vec<Range<usize>> = (0..text.len()).map(|i| i..i + 1).collect();
        read(text, &places, 0, is_forced, &mut out);
    }
    out
}

/// Reads `text`, whose byte `i` is at `places[i]` of the statement. `level`: 0 for the statement, more for a text in its literals.
fn read(text: &str, places: &[Range<usize>], level: usize, is_forced: bool, out: &mut Vec<(Range<usize>, Part, Kind)>) {
    let all = pieces(text);
    // What is found in `content`, a part of the text, or all of it with its own places.
    let found = |content: &str, own: &[Range<usize>], is: Part, kind: Kind, out: &mut Vec<_>| {
        let secrets = if kind == Kind::Host { std::iter::once(0..own.len()).collect() } else { in_part(content, is) };
        for p in secrets.into_iter().filter(|p| !p.is_empty()) {
            out.push((own[p.start].start..own[p.end - 1].end, if kind == Kind::Host { is } else { Part::Password }, kind));
        }
    };
    let hide = |range: Range<usize>, is: Part, kind: Kind, out: &mut Vec<_>| found(&text[range.clone()], &places[range], is, kind, out);
    for (range, is, kind) in Secrets::of(text) {
        hide(range, is, kind, out);
    }
    if is_connection(text) {
        // One in quotes is read below, as that of a clause.
        for p in in_connection(text).into_iter().filter(|p| !text[p.clone()].trim_start().starts_with(['\'', '"'])) {
            hide(p, Part::Password, Kind::Word, out);
        }
    }
    let plain = if level == 0 { plain(text, &all) } else { None };
    for i in 0..all.len() {
        let Some(from) = clause(text, &all, i).filter(|_| !plain.is_some_and(|has_set| is_column(text, &all, i, has_set))) else { continue };
        let Some(piece) = all.get(from) else { continue };
        match piece.kind {
            PieceKind::Quoted => hide(piece.range.clone(), Part::Password, Kind::Quoted, out),
            PieceKind::Host | PieceKind::Mark('?') => hide(piece.range.clone(), Part::Password, Kind::Host, out),
            // A value without quotes, as the hash of CREATE LOGIN.
            PieceKind::Word if !is_no_value(&upper(text, &all, from)) && !is_mark(&all, from + 1, &['(', '+', '|']) => {
                let rest = &text[piece.range.start..];
                let end = rest.find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ')' | '\'' | '"')).unwrap_or(rest.len());
                hide(piece.range.start..piece.range.start + end, Part::Password, Kind::Word, out);
            }
            _ => {}
        }
    }
    if !is_forced && !is_open(text, &all, plain.is_some(), level) {
        return;
    }
    // The arguments of a procedure can have no quotes: "treated as an nvarchar string" (EXECUTE, Transact-SQL reference).
    let mut place = Place::Other;
    let is_number = |i: usize| upper(text, &all, i).starts_with(|c: char| c.is_ascii_digit());
    // `@A = 1`, and any word for a variable with a name of the rows: EXEC can be left out (`MINE @PWD = p`).
    let is_given = |i: usize| {
        let variable = i.checked_sub(2).filter(|_| is_mark(&all, i - 1, &['='])).map(|v| upper(text, &all, v)).unwrap_or_default();
        let is_word = !is_mark(&all, i + 1, &['(', '+', '|']) && upper(text, &all, i) != "CASE" && !is_no_value(&upper(text, &all, i));
        variable.starts_with('@') && (is_number(i) || is_word && rows().parameters.iter().any(|n| variable.contains(n)))
    };
    for (i, piece) in all.iter().enumerate() {
        let word = upper(text, &all, i);
        let is_name = matches!(piece.kind, PieceKind::Word | PieceKind::Name | PieceKind::Quoted | PieceKind::Host);
        if is_name && (is_procedure(text, &all, i) || place == Place::Name && !ENDS.contains(&word.as_str()) && !NO_NAMES.contains(&word.as_str())) {
            // `A.B`, and `@RESULT = A`.
            place = if is_mark(&all, i + 1, &['.', '=']) { Place::Name } else { Place::Arguments };
            if matches!(piece.kind, PieceKind::Word | PieceKind::Name) {
                continue;
            }
        }
        match piece.kind {
            PieceKind::Quoted => literal(text, places, piece, |content, own| match level < DEEPEST && has_clause_at(content, level + 1) && !is_connection(content) {
                true => read(content, own, level + 1, false, out),
                false => found(content, own, Part::Password, Kind::Quoted, out),
            }),
            PieceKind::Host | PieceKind::Mark('?') => hide(piece.range.clone(), Part::Text, Kind::Host, out),
            // Not that before the number of a procedure, `P;1`.
            PieceKind::Mark(';') if !is_number(i + 1) => place = Place::Other,
            PieceKind::Mark(c) if place == Place::Name && !matches!(c, '.' | '=') => place = Place::Other,
            PieceKind::Name if place == Place::Arguments || is_given(i) => hide(piece.range.clone(), Part::Password, Kind::Word, out),
            PieceKind::Word => {
                let is_after = |marks: &[char]| i > 0 && is_mark(&all, i - 1, marks);
                // CALL and USING can be arguments too.
                let is_argument = place == Place::Arguments && (is_mark(&all, i + 1, &[',']) || is_after(&[',', '=']));
                if matches!(word.as_str(), "EXEC" | "EXECUTE" | "EXECSP" | "CALL") && !is_argument {
                    place = Place::Name;
                } else if ENDS.contains(&word.as_str()) || place == Place::Name || word == "USING" && !is_argument {
                    place = Place::Other;
                } else if word.starts_with("0X") || is_given(i) || place == Place::Arguments && !is_no_value(&word) && !is_after(&[';']) {
                    hide(piece.range.clone(), Part::Password, Kind::Word, out);
                }
            }
            _ => {}
        }
    }
}

/// Gives `with` the content of a literal, in which a quote is written twice, with the place of each byte.
fn literal(text: &str, places: &[Range<usize>], piece: &Piece, with: impl FnOnce(&str, &[Range<usize>])) {
    let quote = text[..piece.range.start].chars().next_back().filter(|c| matches!(c, '\'' | '"'));
    let (mut content, mut own) = (String::new(), Vec::new());
    let mut chars = text[piece.range.clone()].char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let second = chars.next_if(|(_, next)| Some(c) == quote && *next == c).map(|(at, _)| at);
        let last = piece.range.start + second.unwrap_or(at) + c.len_utf8() - 1;
        content.push(c);
        own.extend(std::iter::repeat_n(places[piece.range.start + at].start..places[last].end, c.len_utf8()));
    }
    with(&content, &own);
}

/// The piece of the value of the clause with a password which the word `i` begins.
fn clause(text: &str, all: &[Piece], i: usize) -> Option<usize> {
    let (word, r) = (upper(text, all, i), rows());
    if word.is_empty() {
        return None;
    }
    if is_mark(all, i + 1, &['=']) {
        return r.assigned.contains(&word.as_str()).then_some(i + 2);
    }
    let next = upper(text, all, i + 1);
    let is_authorization = i > 1 && word == "PASSWORD" && upper(text, all, i - 2) == "AUTHORIZATION";
    let is_function = !next.is_empty() && is_mark(all, i + 2, &['(']) && !NO_FUNCTIONS.contains(&next.as_str());
    let is_value = all.get(i + 1).is_some_and(|p| matches!(p.kind, PieceKind::Quoted | PieceKind::Host | PieceKind::Mark('?' | '(')));
    let before = i.checked_sub(1).map(|b| upper(text, all, b)).unwrap_or_default();
    let is_option = r.options.iter().any(|(b, n)| *n == word && (b.is_empty() || *b == before));
    // Behind SET ENCRYPTION PASSWORD something can be joined which is not in the same literal.
    (is_option && (is_value || is_function || is_authorization || before == "ENCRYPTION")).then_some(i + 1)
}

/// Whether `text` has a clause with a password, or something else which has to do with one: a literal of this content has the text of a
/// statement with a password, or a part of one.
pub(super) fn has_clause(text: &str) -> bool {
    has_clause_at(text, 1)
}

fn has_clause_at(text: &str, level: usize) -> bool {
    if !super::may_have(text) {
        return false;
    }
    if level > DEEPEST {
        return true;
    }
    let all = pieces(text);
    has_own_clause(text, &all) || is_open(text, &all, false, level)
}

/// Whether the text of a statement which is executed has to do with a password. One plain query or change of rows with a column of such
/// a name has not.
pub(super) fn is_secret(text: &str) -> bool {
    let all = pieces(text);
    has_clause(text) && !plain(text, &all).is_some_and(|has_set| !is_open(text, &all, true, 0) && (0..all.len()).all(|i| clause(text, &all, i).is_none() || is_column(text, &all, i, has_set)))
}

/// [`has_clause`] without what is in the literals of the text.
fn has_own_clause(text: &str, all: &[Piece]) -> bool {
    // The two words alone can be a value of a column, but not with a space for what is joined to them.
    let is_part = all.len() > 2 || text.ends_with(char::is_whitespace);
    (0..all.len()).any(|i| clause(text, all, i).is_some() || is_part && upper(text, all, i) == "IDENTIFIED" && upper(text, all, i + 1) == "BY") || !Secrets::of(text).is_empty()
}

/// Whether `text` begins with a keyword and `=`, as a connection string: a password in it can have spaces and marks without quotes.
fn is_connection(text: &str) -> bool {
    let all = pieces(text);
    let words = all.iter().take_while(|p| p.kind == PieceKind::Word).count();
    let first = upper(text, &all, 0);
    (1..=3).contains(&words) && is_mark(&all, words, &['=']) && first != "SET" && first != "SELECT" && !OTHERS.contains(&first.as_str())
}

/// Whether something of `text` has to do with a password of which no clause tells where it is: a literal with a clause, or literals
/// which have one together; a clause whose value is an expression or a variable; a variable or parameter with such a name; a function or a
/// procedure of the rows; a procedure or a text which is executed and not known.
fn is_open(text: &str, all: &[Piece], is_plain: bool, level: usize) -> bool {
    let mut literals: Vec<String> = Vec::new();
    for p in all.iter().filter(|p| p.kind == PieceKind::Quoted) {
        let quote = text[..p.range.start].chars().next_back().filter(|c| matches!(c, '\'' | '"')).map(String::from);
        let content = &text[p.range.clone()];
        literals.push(quote.map_or(content.to_string(), |q| content.replace(&q.repeat(2), &q)));
    }
    let r = rows();
    let has_joined = |joined: String| super::may_have(&joined) && has_own_clause(&joined, &pieces(&joined));
    literals.iter().any(|l| has_clause_at(l, level + 1))
        || has_open_url(&literals)
        // `EXEC P 'sp_addlogin', 'L', 'p'`.
        || !is_plain && literals.iter().any(|l| names_secret(l))
        || !is_plain && literals.len() > 1 && (has_joined(literals.concat()) || has_joined(literals.join(" ")))
        || (0..all.len()).any(|i| {
            let word = upper(text, all, i);
            let is_expression = |from: usize| {
                let is_simple = all.get(from).is_none_or(|p| p.kind != PieceKind::Mark('(') && p.kind != PieceKind::Mark('{')) && !is_mark(all, from + 1, &['(', '+', '|']);
                !is_simple || upper(text, all, from).starts_with('@') || upper(text, all, from) == "CASE"
            };
            word.starts_with('@') && r.parameters.iter().any(|n| word.contains(n))
                || r.functions.contains(&word.as_str()) && is_mark(all, i + 1, &['(']) && (i == 0 || upper(text, all, i - 1) != "INTO")
                || !is_plain && is_procedure(text, all, i) && i + 1 < all.len()
                || runs_unknown(text, all, i)
                || !is_plain && clause(text, all, i).is_some_and(is_expression)
        })
}

/// Whether something is joined to one of `literals` which can be the password of a URL.
fn has_open_url(literals: &[String]) -> bool {
    let own: Vec<_> = literals.iter().flat_map(|l| in_urls(l)).collect();
    own.iter().any(|u| !u.is_whole || u.password.is_empty()) || literals.len() > 1 && in_urls(&literals.concat()).len() > own.len()
}

/// Whether `text` is only the name of a function or a procedure with a password.
fn names_secret(text: &str) -> bool {
    let all = pieces(text);
    let is_function = all.len() == 1 && rows().functions.contains(&upper(text, &all, 0).as_str());
    is_function || all.len().checked_sub(1).is_some_and(|last| is_procedure(text, &all, last))
}

/// Whether the piece `i` is the name of a procedure which is executed and can have a password: one of the rows, or an sp_... or xp_...
/// which is not known as harmless.
fn is_procedure(text: &str, all: &[Piece], i: usize) -> bool {
    let is_name = matches!(all[i].kind, PieceKind::Word | PieceKind::Name) || all[i].kind == PieceKind::Quoted && !text[..all[i].range.start].ends_with('\'');
    let name = text[all[i].range.clone()].to_uppercase();
    let r = rows();
    let is_one = r.procedures.contains(&name.as_str()) || (name.starts_with("SP_") || name.starts_with("XP_")) && !r.harmless.contains(&name.as_str()) && !r.texts.contains(&name.as_str());
    // It is executed if it is given something, whatever is before it.
    let is_given = upper(text, all, i + 1).starts_with('@') || all.get(i + 1).is_some_and(|p| matches!(p.kind, PieceKind::Quoted | PieceKind::Host | PieceKind::Mark('(' | '?' | '{')));
    is_name && is_one && (is_given || is_run(text, all, i))
}

/// Whether a word before the name `i` executes it, or it is the first.
fn is_run(text: &str, all: &[Piece], i: usize) -> bool {
    // Without the database and the schema, `master..sp_addlogin`.
    let mut first = i;
    for _ in 0..4 {
        if first == 0 || !is_mark(all, first - 1, &['.']) {
            break;
        }
        first -= 1;
        if first > 0 && matches!(all[first - 1].kind, PieceKind::Word | PieceKind::Name | PieceKind::Quoted) {
            first -= 1;
        }
    }
    first == 0 || is_mark(all, first - 1, &['=', ';']) || ["BEGIN", "THEN", "ELSE"].contains(&upper(text, all, first - 1).as_str()) || EXECUTES.contains(&upper(text, all, first - 1).as_str())
}

/// Whether the word `i` executes a procedure or a text which is not known here: `EXEC @P`, `EXEC (@S)`, `EXECUTE IMMEDIATE S`, `OPEN C FOR S`,
/// `EXEC sp_executesql @S`. A text is known if it is only literals.
fn runs_unknown(text: &str, all: &[Piece], i: usize) -> bool {
    let word = upper(text, all, i);
    let is_execute = matches!(word.as_str(), "EXEC" | "EXECUTE" | "EXECSP" | "CALL");
    // EXEC @RETURN = ...
    let to = if is_execute && is_mark(all, i + 2, &['=']) { i + 3 } else { i + 1 };
    let is_text = rows().texts.contains(&word.as_str());
    let from = if is_text {
        i + 1
    } else if is_execute && is_mark(all, to, &['(']) {
        to + 1
    } else if word == "IMMEDIATE" {
        i + 1
    } else if word == "OPEN" && upper(text, all, i + 2) == "FOR" && upper(text, all, i + 3) != "SELECT" {
        i + 3
    } else {
        return is_execute && (upper(text, all, to).starts_with('@') || all.get(to).is_some_and(|p| p.kind == PieceKind::Host));
    };
    let mut depth = 0;
    for p in from..all.len() {
        let word = upper(text, all, p);
        match all[p].kind {
            PieceKind::Mark('(') => depth += 1,
            PieceKind::Mark(')') if depth == 0 => return false,
            PieceKind::Mark(')') => depth -= 1,
            PieceKind::Mark(';') => return false,
            PieceKind::Word if matches!(word.as_str(), "USING" | "INTO") || is_text && OTHERS.contains(&word.as_str()) => return false,
            // The next one is looked at by itself.
            PieceKind::Word if rows().texts.contains(&word.as_str()) => return true,
            // Of a procedure the names of its parameters, and what it gives back.
            PieceKind::Word if is_text && (!word.starts_with('@') || is_mark(all, p + 1, &['=']) || matches!(upper(text, all, p + 1).as_str(), "OUTPUT" | "OUT")) => {}
            PieceKind::Word | PieceKind::Host | PieceKind::Mark('?') => return true,
            _ => {}
        }
    }
    false
}

fn is_no_value(upper: &str) -> bool {
    upper.starts_with('@') || NO_VALUES.contains(&upper)
}

/// Whether `text` is one plain query, INSERT, UPDATE or DELETE, or the query of a cursor: only in it a value beside a word as PASSWORD can
/// be one of a column of the program, which is shown. It has no other statement in it, and no variable of
/// Transact-SQL. In doubt it is not plain: `None`. Else whether it has SET.
fn plain(text: &str, all: &[Piece]) -> Option<bool> {
    let upper = |i: usize| upper(text, all, i);
    let mut first = if matches!(upper(0).as_str(), "EXEC" | "EXECUTE") && upper(1) == "SQL" { 2 } else { 0 };
    // AT and FOR of Pro*COBOL, each with a value.
    while matches!(upper(first).as_str(), "AT" | "FOR") {
        first += 2;
    }
    // DECLARE C CURSOR ... FOR, OPEN C FOR.
    let is_cursor = upper(first) == "OPEN" || upper(first) == "DECLARE" && (first + 2..all.len()).map(upper).take_while(|w| w != "FOR").any(|w| w == "CURSOR");
    if is_cursor {
        match (first..all.len()).find(|&i| upper(i) == "FOR") {
            Some(i) if upper(i + 1) == "SELECT" => first = i + 1,
            _ => return None,
        }
    }
    if !matches!(upper(first).as_str(), "SELECT" | "INSERT" | "UPDATE" | "DELETE") {
        return None;
    }
    let is_insert = upper(first) == "INSERT";
    let is_change = is_insert || upper(first) == "UPDATE";
    let mut sets = 0;
    let mut has_set = false;
    let is_plain = (first..all.len()).all(|i| {
        let word = upper(i);
        has_set |= word == "SET";
        match all[i].kind {
            PieceKind::Word => {
                // INSERT has VALUES or SET: a SET behind VALUES begins another statement.
                sets += usize::from(word == "SET" || is_insert && word == "VALUES");
                !word.starts_with('@') && !OTHERS.contains(&word.as_str()) && sets <= usize::from(is_change)
            }
            PieceKind::Mark(';') => i + 1 == all.len(),
            _ => true,
        }
    });
    is_plain.then_some(has_set)
}

/// Whether the word `i` of a plain statement is a column which is compared or set.
fn is_column(text: &str, all: &[Piece], i: usize, has_set: bool) -> bool {
    let is_mark = |i: usize, c: char| is_mark(all, i, &[c]);
    let upper = |i: usize| upper(text, all, i);
    let mut at = i;
    // Its table.
    while at > 1 && is_mark(at - 1, '.') {
        at -= 2;
    }
    if at > 0 && is_mark(at - 1, ',') {
        return has_set;
    }
    while at > 0 && is_mark(at - 1, '(') {
        at -= 1;
    }
    match at.checked_sub(1).map(upper).unwrap_or_default().as_str() {
        "WHERE" | "AND" | "OR" | "NOT" | "ON" | "HAVING" | "WHEN" | "SET" => true,
        "WITH" => at > 1 && upper(at - 2) == "START",
        _ => false,
    }
}
