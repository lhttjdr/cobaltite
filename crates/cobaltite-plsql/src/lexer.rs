//! The lexical units of PL/SQL: delimiters, identifiers, literals and comments (LR 23, ch. 3,
//! "Lexical Units", 3-4 to 3-15), with the literals of SQL, which PL/SQL has as well (3-10; SQL
//! Language Reference 23, "Text Literals" and "Numeric Literals", 2-62 to 2-65).

use crate::ast::Pos;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An ordinary identifier, in upper case, as PL/SQL is case-insensitive for them (3-6).
    Word(String),
    /// A quoted identifier, as it is, without its double quotation marks (3-8).
    Quoted(String),
    /// A numeric literal, as it is written.
    Number(String),
    /// A text literal: its value; `national` with N, `alternative` with Q (2-62).
    Text { value: String, national: bool, alternative: bool },
    /// A bind variable, `:1` or `:name`, by its name in upper case.
    Bind(String),
    /// A delimiter of Table 3-2 (3-4).
    Symbol(&'static str),
    End,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub at: Pos,
}

/// A text which is no lexical unit of PL/SQL: where, and what Oracle calls it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unlexed {
    pub at: Pos,
    pub pls: u32,
    pub message: String,
}

/// The delimiters of Table 3-2, the longest first. `/*`, `*/` and `--` are of comments, and `'`
/// and `"` of literals and quoted identifiers.
const SYMBOLS: &[&str] = &[
    "**", ":=", "=>", "||", "..", "<<", ">>", "<>", "!=", "~=", "^=", "<=", ">=", "+", "%", ".", "/", "(", ")", ":", ",", "*", "=",
    "<", ">", "@", ";", "-", "#",
];

/// Whether a character may be in an ordinary identifier after its first letter: letters, digits,
/// `$`, `#` and `_` (3-7).
fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '$' || c == '#' || c == '_'
}

/// The columns which a character takes in the line and column of an error: its bytes in the database
/// character set, into which the text of a block is converted (measured on Oracle Database Free
/// 23.26.4 in AL32UTF8: after 'a😀b', 'あいう' and 'あい' in a line, the columns are 13 higher than
/// those of the characters). A character which the set does not have is refused before the block runs.
pub(crate) fn columns_of(c: char) -> u32 {
    let mut buffer = [0u8; 4];
    let c = c.encode_utf8(&mut buffer);
    crate::charset::bytes(c).unwrap_or(c.len()) as u32
}

pub fn tokens(text: &str) -> Result<Vec<Token>, Unlexed> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let (mut i, mut line, mut column) = (0usize, 1u32, 1u32);
    // Moves over n characters, counting lines and columns.
    let advance = |i: &mut usize, line: &mut u32, column: &mut u32, n: usize| {
        for _ in 0..n {
            if chars[*i] == '\n' {
                *line += 1;
                *column = 1;
            } else {
                *column += columns_of(chars[*i]);
            }
            *i += 1;
        }
    };
    while i < chars.len() {
        let c = chars[i];
        let at = Pos { line, column };
        let next = chars.get(i + 1).copied();
        if c.is_whitespace() {
            advance(&mut i, &mut line, &mut column, 1);
            continue;
        }
        // Single-line comments, to the end of the line, and multiline comments (3-13, 3-14).
        if c == '-' && next == Some('-') {
            let n = chars[i..].iter().take_while(|&&c| c != '\n').count();
            advance(&mut i, &mut line, &mut column, n);
            continue;
        }
        if c == '/' && next == Some('*') {
            let Some(end) = chars[i + 2..].windows(2).position(|w| w == ['*', '/']) else {
                return Err(Unlexed { at, pls: 112, message: "end-of-file in comment".into() });
            };
            advance(&mut i, &mut line, &mut column, end + 4);
            continue;
        }
        // Text literals: '...', N'...', Q'x...x' and NQ'x...x' (2-62).
        let (national, quote) = match (c, next, chars.get(i + 2).copied()) {
            ('n' | 'N', Some('q' | 'Q'), Some('\'')) => (true, Some(2)),
            ('n' | 'N', Some('\''), _) => (true, Some(1)),
            ('q' | 'Q', Some('\''), _) => (false, Some(1)),
            ('\'', _, _) => (false, Some(0)),
            _ => (false, None),
        };
        if let Some(skip) = quote {
            let q = skip > 0 && matches!(chars[i + skip - 1], 'q' | 'Q');
            let start = i + skip + 1;
            let mut value = String::new();
            let end = if q {
                let Some(&open) = chars.get(start) else {
                    return Err(Unlexed { at, pls: 103, message: "a quoted string with no delimiter".into() });
                };
                if open.is_whitespace() {
                    return Err(Unlexed { at, pls: 103, message: "a quote delimiter which is a space, tab or return".into() });
                }
                let close = match open {
                    '[' => ']',
                    '{' => '}',
                    '<' => '>',
                    '(' => ')',
                    c => c,
                };
                let mut j = start + 1;
                loop {
                    match (chars.get(j), chars.get(j + 1)) {
                        (Some(&c), Some('\'')) if c == close => break j + 2,
                        (Some(&c), _) => value.push(c),
                        (None, _) => return Err(Unlexed { at, pls: 124, message: "quoted string not properly terminated".into() }),
                    }
                    j += 1;
                }
            } else {
                let mut j = start;
                loop {
                    match (chars.get(j), chars.get(j + 1)) {
                        (Some('\''), Some('\'')) => {
                            value.push('\'');
                            j += 2;
                        }
                        (Some('\''), _) => break j + 1,
                        (Some(&c), _) => {
                            value.push(c);
                            j += 1;
                        }
                        (None, _) => return Err(Unlexed { at, pls: 124, message: "quoted string not properly terminated".into() }),
                    }
                }
            };
            out.push(Token { kind: Kind::Text { value, national, alternative: q }, at });
            let n = end - i;
            advance(&mut i, &mut line, &mut column, n);
            continue;
        }
        if c.is_alphabetic() {
            let n = chars[i..].iter().take_while(|&&c| in_word(c)).count();
            let word: String = chars[i..i + n].iter().collect();
            out.push(Token { kind: Kind::Word(word.to_uppercase()), at });
            advance(&mut i, &mut line, &mut column, n);
            continue;
        }
        // Quoted identifiers: any characters but double quotation marks, new lines and null
        // characters (3-8). Where it is, is that of its first character, after the mark, as Oracle
        // Database Free 23 tells in PLS-00201.
        if c == '"' {
            let n = chars[i + 1..].iter().take_while(|&&c| c != '"' && c != '\n' && c != '\0').count();
            if chars.get(i + 1 + n) != Some(&'"') {
                return Err(Unlexed { at, pls: 103, message: "a quoted identifier which does not end on its line".into() });
            }
            if n == 0 {
                return Err(Unlexed { at, pls: 114, message: "identifier '' too long".into() });
            }
            let name: String = chars[i + 1..i + 1 + n].iter().collect();
            out.push(Token { kind: Kind::Quoted(name), at: Pos { line, column: column + 1 } });
            advance(&mut i, &mut line, &mut column, n + 2);
            continue;
        }
        // Numeric literals: digits, a point and digits, an exponent and f, F, d or D (2-64). A
        // point followed by a point is the range operator, as in 1..10.
        if c.is_ascii_digit() || c == '.' && next.is_some_and(|d| d.is_ascii_digit()) {
            let mut j = i;
            while chars.get(j).is_some_and(char::is_ascii_digit) {
                j += 1;
            }
            if chars.get(j) == Some(&'.') && chars.get(j + 1) != Some(&'.') {
                j += 1;
                while chars.get(j).is_some_and(char::is_ascii_digit) {
                    j += 1;
                }
            }
            if matches!(chars.get(j), Some('e' | 'E')) {
                let mut k = j + 1;
                if matches!(chars.get(k), Some('+' | '-')) {
                    k += 1;
                }
                if chars.get(k).is_some_and(char::is_ascii_digit) {
                    while chars.get(k).is_some_and(char::is_ascii_digit) {
                        k += 1;
                    }
                    j = k;
                }
            }
            if matches!(chars.get(j), Some('f' | 'F' | 'd' | 'D')) && !chars.get(j + 1).is_some_and(|&c| in_word(c)) {
                j += 1;
            }
            let text: String = chars[i..j].iter().collect();
            out.push(Token { kind: Kind::Number(text), at });
            let n = j - i;
            advance(&mut i, &mut line, &mut column, n);
            continue;
        }
        // A bind variable: a colon and a name or digits, which are not :=.
        if c == ':' && next.is_some_and(|c| in_word(c)) {
            let n = chars[i + 1..].iter().take_while(|&&c| in_word(c)).count();
            let name: String = chars[i + 1..i + 1 + n].iter().collect();
            out.push(Token { kind: Kind::Bind(name.to_uppercase()), at });
            advance(&mut i, &mut line, &mut column, n + 1);
            continue;
        }
        let rest: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        match SYMBOLS.iter().find(|s| rest.starts_with(**s)) {
            Some(s) => {
                out.push(Token { kind: Kind::Symbol(s), at });
                advance(&mut i, &mut line, &mut column, s.chars().count());
            }
            None => return Err(Unlexed { at, pls: 103, message: format!("Encountered the symbol \"{c}\"") }),
        }
    }
    out.push(Token { kind: Kind::End, at: Pos { line, column } });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(t: &str) -> Vec<Kind> {
        tokens(t).unwrap().into_iter().map(|t| t.kind).filter(|k| *k != Kind::End).collect()
    }

    fn word(w: &str) -> Kind {
        Kind::Word(w.into())
    }

    fn text(v: &str) -> Kind {
        Kind::Text { value: v.into(), national: false, alternative: false }
    }

    /// Table 3-2: the delimiters, two characters before one.
    #[test]
    fn delimiters() {
        assert_eq!(kinds("a := b ** 2 || c"), [word("A"), Kind::Symbol(":="), word("B"), Kind::Symbol("**"), Kind::Number("2".into()), Kind::Symbol("||"), word("C")]);
        assert_eq!(kinds("<<l>> x<>y x!=y x~=y x^=y"), [
            Kind::Symbol("<<"),
            word("L"),
            Kind::Symbol(">>"),
            word("X"),
            Kind::Symbol("<>"),
            word("Y"),
            word("X"),
            Kind::Symbol("!="),
            word("Y"),
            word("X"),
            Kind::Symbol("~="),
            word("Y"),
            word("X"),
            Kind::Symbol("^="),
            word("Y"),
        ]);
        // 1..10 is a range, not the number 1. and .10.
        assert_eq!(kinds("1..10"), [Kind::Number("1".into()), Kind::Symbol(".."), Kind::Number("10".into())]);
    }

    /// Ordinary identifiers are in upper case, with $, # and _ (3-7, the examples phone#,
    /// oracle$number, money$$$tree, SN##); quoted ones as they are (3-8).
    #[test]
    fn identifiers() {
        assert_eq!(kinds("phone# oracle$number money$$$tree SN## try_again_ LastName"), [
            word("PHONE#"),
            word("ORACLE$NUMBER"),
            word("MONEY$$$TREE"),
            word("SN##"),
            word("TRY_AGAIN_"),
            word("LASTNAME"),
        ]);
        assert_eq!(kinds(r#""X+Y" "last name" "on/off switch""#), [Kind::Quoted("X+Y".into()), Kind::Quoted("last name".into()), Kind::Quoted("on/off switch".into())]);
        // mine&yours is no identifier (3-8).
        assert!(tokens("mine&yours").is_err());
    }

    /// Text literals of 2-62, with the alternative quoting mechanism.
    #[test]
    fn text_literals() {
        assert_eq!(kinds("'Jackie''s raincoat'"), [text("Jackie's raincoat")]);
        let q = |v: &str| Kind::Text { value: v.into(), national: false, alternative: true };
        assert_eq!(kinds("q'!name LIKE '%DBMS_%%'!'"), [q("name LIKE '%DBMS_%%'")]);
        assert_eq!(kinds("q'<'So,' she said, 'It's finished.'>'"), [q("'So,' she said, 'It's finished.'")]);
        assert_eq!(kinds("q'{SELECT * FROM employees WHERE last_name = 'Smith';}'"), [q("SELECT * FROM employees WHERE last_name = 'Smith';")]);
        assert_eq!(kinds("q'\"name like '['\"'"), [q("name like '['")]);
        assert_eq!(kinds("N'nchar literal'"), [Kind::Text { value: "nchar literal".into(), national: true, alternative: false }]);
        assert_eq!(kinds("''"), [text("")]);
        // A string continued on the next line has the line break (3-11).
        assert_eq!(kinds("'This\nhere.'"), [text("This\nhere.")]);
        assert_eq!(tokens("'abc").unwrap_err().pls, 124);
    }

    /// Numeric literals of 2-64.
    #[test]
    fn numeric_literals() {
        let n = |t: &str| Kind::Number(t.into());
        assert_eq!(kinds("7 25.5 .5 1.5e3 2E-2 1.5f 2D"), [n("7"), n("25.5"), n(".5"), n("1.5e3"), n("2E-2"), n("1.5f"), n("2D")]);
    }

    /// Comments are left out (3-13, 3-14); lines and columns count from 1.
    #[test]
    fn comments_and_places() {
        let t = tokens("-- one\n/* two\n */ x := 1;").unwrap();
        assert_eq!(t[0].kind, word("X"));
        assert_eq!(t[0].at, Pos { line: 3, column: 5 });
        assert_eq!(tokens("/* open").unwrap_err().pls, 112);
        // A quoted identifier is where its first character is.
        let t = tokens("x(\"Hello\")").unwrap();
        assert_eq!(t[2].at, Pos { line: 1, column: 4 });
    }

    #[test]
    fn bind_variables() {
        assert_eq!(kinds(":1 := :x"), [Kind::Bind("1".into()), Kind::Symbol(":="), Kind::Bind("X".into())]);
    }
}
