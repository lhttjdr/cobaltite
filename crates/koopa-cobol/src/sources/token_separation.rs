// TEMP: replace with koopa_core version
//
// A private copy of `koopa.core.sources.TokenSeparationLogic`, needed by
// `ContinuationOfLines` (and by the tests, for a stand-in `TokenSeparator`)
// until the port in `koopa-core` is available. Once it is, delete this file
// and call `koopa_core::sources::token_separation::apply` instead.

use koopa_core::data::tokens;
use koopa_core::{Tag, TokenRef};

/// Splits a token into whitespace, strings, numbers, words and separators.
pub fn apply(token: &TokenRef) -> Vec<TokenRef> {
    let mut out = Vec::new();
    let text: Vec<char> = token.text().chars().collect();
    let length = text.len();
    let mut position = 0;
    while position < length {
        let c = text[position];
        position = if is_whitespace(c) {
            whitespace(token, &text, position, &mut out)
        } else if starts_string(c) {
            string(token, &text, position, &mut out)
        } else if is_digit(c) {
            number(token, &text, position, &mut out)
        } else if is_letter(c) {
            word(token, &text, position, &mut out)
        } else {
            out.push(tokens::subtoken(token, position, position + 1).with_tags(&[Tag::SEPARATOR]));
            position + 1
        };
    }
    out
}

fn starts_string(c: char) -> bool {
    c == '"' || c == '\''
}

fn is_whitespace(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// Approximates Java's `Character.isLetter`.
fn is_letter(c: char) -> bool {
    c.is_alphabetic()
}

/// Approximates Java's `Character.isDigit` (Unicode category Nd).
fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && c.is_numeric() && !c.is_alphabetic())
}

fn whitespace(token: &TokenRef, text: &[char], start: usize, out: &mut Vec<TokenRef>) -> usize {
    let mut position = start + 1;
    while position < text.len() && is_whitespace(text[position]) {
        position += 1;
    }
    out.push(tokens::subtoken(token, start, position).with_tags(&[Tag::SEPARATOR, Tag::WHITESPACE]));
    position
}

fn string(token: &TokenRef, text: &[char], start: usize, out: &mut Vec<TokenRef>) -> usize {
    let length = text.len();
    let quotation_mark = text[start];
    let mut position = start + 1;
    while position < length {
        let c = text[position];
        if c != quotation_mark {
            position += 1;
            continue;
        }
        if position + 1 == length {
            out.push(tokens::subtoken_from(token, start).with_tags(&[Tag::STRING]));
            return position + 1;
        }
        let after = text[position + 1];
        if after == quotation_mark {
            // Escaped quotation mark.
            position += 2;
            continue;
        }
        // Completed string literal. Check for a floating continuation marker.
        if after != '-' {
            out.push(tokens::subtoken(token, start, position + 1).with_tags(&[Tag::STRING]));
            return position + 1;
        }
        if position + 2 == length || is_whitespace(text[position + 2]) {
            out.push(tokens::subtoken(token, start, position + 2).with_tags(&[Tag::STRING, Tag::INCOMPLETE]));
            return position + 2;
        }
        out.push(tokens::subtoken(token, start, position + 1).with_tags(&[Tag::STRING]));
        return position + 1;
    }
    // Incomplete string literal.
    out.push(tokens::subtoken_from(token, start).with_tags(&[Tag::STRING, Tag::INCOMPLETE]));
    length
}

fn word(token: &TokenRef, text: &[char], start: usize, out: &mut Vec<TokenRef>) -> usize {
    let mut position = start + 1;
    while position < text.len() && (is_letter(text[position]) || text[position] == '-') {
        position += 1;
    }
    out.push(tokens::subtoken(token, start, position).with_tags(&[Tag::WORD]));
    position
}

fn number(token: &TokenRef, text: &[char], start: usize, out: &mut Vec<TokenRef>) -> usize {
    let mut position = start + 1;
    while position < text.len() && is_digit(text[position]) {
        position += 1;
    }
    out.push(tokens::subtoken(token, start, position).with_tags(&[Tag::NUMBER]));
    position
}
