//! `TokenSeparationLogic` and `TokenSeparator`.

use std::any::Any;
use std::collections::VecDeque;

use super::java_chars;
use super::{Source, Unseen};
use crate::data::tokens::{subtoken, subtoken_from};
use crate::data::{Data, Tag, TokenRef};

/// Knows how to split up a token into its basic elements: whitespace,
/// strings, numbers, words and separators (`TokenSeparationLogic`).
///
/// Letters and digits are classified exactly as Java's
/// `Character.isLetter(char)` / `Character.isDigit(char)` do (Java 17 tables,
/// see `java_chars.rs`), so e.g. full-width letters and digits form words and
/// numbers, while the ideographic space (U+3000) is a separator. Supplementary
/// (non-BMP) characters are separators, as in Java; but where Java sees two
/// UTF-16 units (two separator tokens, two positions), this port sees one
/// character (one token, one position).
pub struct TokenSeparationLogic;

impl TokenSeparationLogic {
    pub fn apply(token: &TokenRef) -> Vec<TokenRef> {
        let text: Vec<char> = token.text().chars().collect();
        let length = text.len();
        let mut tokens = Vec::new();
        let mut position = 0;
        while position < length {
            let c = text[position];
            position = if is_whitespace(c) {
                whitespace(token, &text, position, &mut tokens)
            } else if starts_string(c) {
                string(token, &text, position, &mut tokens)
            } else if java_chars::is_digit(c) {
                number(token, &text, position, &mut tokens)
            } else if java_chars::is_letter(c) {
                word(token, &text, position, &mut tokens)
            } else {
                separator(token, position, &mut tokens)
            };
        }
        tokens
    }
}

/// Java's `Character.isLetter(char)`.
pub fn is_java_letter(c: char) -> bool {
    java_chars::is_letter(c)
}

/// Java's `Character.isDigit(char)`.
pub fn is_java_digit(c: char) -> bool {
    java_chars::is_digit(c)
}

fn starts_string(c: char) -> bool {
    c == '"' || c == '\''
}

fn is_whitespace(c: char) -> bool {
    c == ' ' || c == '\t'
}

fn whitespace(token: &TokenRef, text: &[char], start: usize, tokens: &mut Vec<TokenRef>) -> usize {
    let mut position = start + 1;
    while position < text.len() && is_whitespace(text[position]) {
        position += 1;
    }
    tokens.push(subtoken(token, start, position).with_tags(&[Tag::SEPARATOR, Tag::WHITESPACE]));
    position
}

fn string(token: &TokenRef, text: &[char], start: usize, tokens: &mut Vec<TokenRef>) -> usize {
    let length = text.len();
    let quotation_mark = text[start];
    let mut position = start + 1;
    while position < length {
        let c = text[position];
        if c != quotation_mark {
            // Still in string literal.
            position += 1;
            continue;
        }
        if position + 1 == length {
            tokens.push(subtoken_from(token, start).with_tags(&[Tag::STRING]));
            return position + 1;
        }
        let char_after_quotation = text[position + 1];
        if char_after_quotation == quotation_mark {
            // Escaped quotation mark.
            position += 2;
            continue;
        }
        // Completed string literal. Check for floating continuation marker.
        if char_after_quotation != '-' {
            tokens.push(subtoken(token, start, position + 1).with_tags(&[Tag::STRING]));
            return position + 1;
        }
        // '-<eoln> or "-<eoln> ?
        if position + 2 == length {
            tokens.push(subtoken(token, start, position + 2).with_tags(&[Tag::STRING, Tag::INCOMPLETE]));
            return position + 2;
        }
        // '-<ws> or "-<ws> ?
        if is_whitespace(text[position + 2]) {
            tokens.push(subtoken(token, start, position + 2).with_tags(&[Tag::STRING, Tag::INCOMPLETE]));
            return position + 2;
        }
        // Not a floating continuation marker.
        tokens.push(subtoken(token, start, position + 1).with_tags(&[Tag::STRING]));
        return position + 1;
    }
    // Incomplete string literal.
    tokens.push(subtoken_from(token, start).with_tags(&[Tag::STRING, Tag::INCOMPLETE]));
    length
}

fn word(token: &TokenRef, text: &[char], start: usize, tokens: &mut Vec<TokenRef>) -> usize {
    let mut position = start + 1;
    while position < text.len() {
        let c = text[position];
        // The hyphen of `PTR->FIELD` (Fujitsu) is not part of a word.
        let arrow = c == '-' && text.get(position + 1) == Some(&'>');
        if arrow || (!java_chars::is_letter(c) && c != '-') {
            break;
        }
        position += 1;
    }
    tokens.push(subtoken(token, start, position).with_tags(&[Tag::WORD]));
    position
}

fn number(token: &TokenRef, text: &[char], start: usize, tokens: &mut Vec<TokenRef>) -> usize {
    let mut position = start + 1;
    while position < text.len() && java_chars::is_digit(text[position]) {
        position += 1;
    }
    tokens.push(subtoken(token, start, position).with_tags(&[Tag::NUMBER]));
    position
}

fn separator(token: &TokenRef, start: usize, tokens: &mut Vec<TokenRef>) -> usize {
    let position = start + 1;
    tokens.push(subtoken(token, start, position).with_tags(&[Tag::SEPARATOR]));
    position
}

/// Splits up incoming tokens using the [`TokenSeparationLogic`]
/// (`TokenSeparator`).
///
/// Only tokens in the [`Tag::PROGRAM_TEXT_AREA`] which are not
/// [`Tag::COMMENT`]s get split. Line endings get tagged as
/// [`Tag::SEPARATOR`].
///
/// Deviation: Java fails (`NoSuchElementException`) on an empty program
/// text token; this port silently drops it and moves on.
pub struct TokenSeparator {
    source: Box<dyn Source>,
    pending: VecDeque<TokenRef>,
    unseen: Unseen,
}

impl TokenSeparator {
    pub fn new(source: Box<dyn Source>) -> TokenSeparator {
        TokenSeparator { source, pending: VecDeque::new(), unseen: Unseen::default() }
    }

    fn nxt1(&mut self) -> Option<Data> {
        loop {
            if let Some(t) = self.pending.pop_front() {
                return Some(Data::Token(t));
            }
            let t = match self.source.next()? {
                Data::Token(t) => t,
                d => return Some(d),
            };
            if t.has_tag(Tag::END_OF_LINE) {
                return Some(Data::Token(t.with_tags(&[Tag::SEPARATOR])));
            } else if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_tag(Tag::COMMENT) {
                return Some(Data::Token(t));
            }
            self.pending.extend(TokenSeparationLogic::apply(&t));
        }
    }
}

impl Source for TokenSeparator {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Position, Token};

    fn split(text: &str) -> Vec<String> {
        let t = Token::new(text, Position::new(None, 1, 1, 1), Position::new(None, text.chars().count() as i32, 1, text.chars().count() as i32), &[]);
        TokenSeparationLogic::apply(&t).iter().map(|t| t.text().to_string()).collect()
    }

    #[test]
    fn separation() {
        assert_eq!(split("MOVE \"abc\"- X"), vec!["MOVE", " ", "\"abc\"-", " ", "X"]);
        assert_eq!(split("\"abc\"-x"), vec!["\"abc\"", "-", "x"]);
        assert_eq!(split("'a''b'"), vec!["'a''b'"]);
        assert_eq!(split("A-B-1"), vec!["A-B-", "1"]);
        assert_eq!(split("ＡＢ１２\u{3000}x"), vec!["ＡＢ", "１２", "\u{3000}", "x"]);
    }

    #[test]
    fn java_char_classes() {
        assert!(is_java_letter('A') && is_java_letter('全') && is_java_letter('Ａ'));
        assert!(!is_java_letter('\u{3007}') && !is_java_letter('\u{24B6}') && !is_java_letter('\u{216B}'));
        assert!(is_java_digit('１') && is_java_digit('\u{0663}'));
        assert!(!is_java_digit('²') && !is_java_digit('①'));
        assert!(!is_java_letter('\u{1D400}') && !is_java_digit('\u{1D7CE}'));
    }
}
