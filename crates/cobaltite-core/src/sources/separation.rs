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
                let is_control = starts_control_literal(&tokens, &text, position);
                string(token, &text, position, is_control, &mut tokens)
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
    tokens.push(subtoken(token, start, position).tagged(&[Tag::SEPARATOR, Tag::WHITESPACE]));
    position
}

/// [MF] Whether the quote at `start` opens a control literal, as `C"a\"b"`: the word C comes right before it. A
/// backslash and the character after it are one character there, also when that is the delimiter
/// (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0). No dialect has another meaning for a quote right after the word C, so
/// this does not ask for the dialect: the grammar does (`controlLiteral`).
fn starts_control_literal(tokens: &[TokenRef], text: &[char], start: usize) -> bool {
    start > 0
        && matches!(text[start - 1], 'C' | 'c')
        && tokens.last().is_some_and(|t| t.has_tag(Tag::WORD) && t.text().eq_ignore_ascii_case("C"))
}

fn string(token: &TokenRef, text: &[char], start: usize, is_control: bool, tokens: &mut Vec<TokenRef>) -> usize {
    let length = text.len();
    let quotation_mark = text[start];
    let mut position = start + 1;
    while position < length {
        let c = text[position];
        if is_control && c == '\\' && position + 1 < length {
            position += 2;
            continue;
        }
        if c != quotation_mark {
            // Still in string literal.
            position += 1;
            continue;
        }
        if position + 1 == length {
            tokens.push(subtoken_from(token, start).tagged(&[Tag::STRING]));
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
            tokens.push(subtoken(token, start, position + 1).tagged(&[Tag::STRING]));
            return position + 1;
        }
        // '-<eoln> or "-<eoln> ?
        if position + 2 == length {
            tokens.push(subtoken(token, start, position + 2).tagged(&[Tag::STRING, Tag::INCOMPLETE]));
            return position + 2;
        }
        // '-<ws> or "-<ws>, and nothing more on the line ? "A line terminates within an
        // alphanumeric, boolean, or national literal that ends with a floating literal
        // continuation indicator", and no inline comment may follow the indicator (ISO/IEC FCD
        // 1989:2001 6.2.4, p. 25, and 6.1.2.1, syntax rule 2b, p. 23). So in 'A'- 'B' the minus
        // sign is no indicator but what comes after a closing quote, which GnuCOBOL concatenates
        // (cobc 3.2 displays AB, measured 2026-12-25; T0480). Deviation: Java takes it for an
        // indicator wherever a space follows it.
        if text[position + 2..].iter().all(|c| is_whitespace(*c)) {
            tokens.push(subtoken(token, start, position + 2).tagged(&[Tag::STRING, Tag::INCOMPLETE]));
            return position + 2;
        }
        // Not a floating continuation marker.
        tokens.push(subtoken(token, start, position + 1).tagged(&[Tag::STRING]));
        return position + 1;
    }
    // Incomplete string literal.
    tokens.push(subtoken_from(token, start).tagged(&[Tag::STRING, Tag::INCOMPLETE]));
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
    // "The hyphen or underscore shall not appear as the first or last character in such words"
    // (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68): hyphens which end a word before a space or the end
    // of the line are separators, as the minus sign of C- 2 and of C- at the end of a line before
    // 2, which cobc 3.2 subtracts (measured 2026-12-25; T0480). A word continued on the next line
    // gets them back when it is parsed, as matches_word of cobaltite-grammars joins its parts
    // over the continuation, as it joins the digits of A-1. Deviation: Java keeps them in the word.
    let mut end = position;
    while end > start + 1 && text[end - 1] == '-' {
        end -= 1;
    }
    if text.get(position).is_none_or(|c| is_whitespace(*c)) {
        position = end;
    }
    tokens.push(subtoken(token, start, position).tagged(&[Tag::WORD]));
    position
}

fn number(token: &TokenRef, text: &[char], start: usize, tokens: &mut Vec<TokenRef>) -> usize {
    let mut position = start + 1;
    while position < text.len() && java_chars::is_digit(text[position]) {
        position += 1;
    }
    tokens.push(subtoken(token, start, position).tagged(&[Tag::NUMBER]));
    position
}

fn separator(token: &TokenRef, start: usize, tokens: &mut Vec<TokenRef>) -> usize {
    let position = start + 1;
    tokens.push(subtoken(token, start, position).tagged(&[Tag::SEPARATOR]));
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

/// Takes the hyphens at the end of a word off it before a parenthesis or a colon: separators, as "the hyphen or underscore shall not appear as the
/// first or last character in such words" (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68). So `A-(B + 1)` and `:A-:B` are differences.
///
/// This comes after COPY REPLACING and REPLACE, whose text-words keep the hyphen: `==WS-==` matches in `WS-(TAG)-X`, and `==A==` does not match in
/// `A-(B)`, as with cobc 3.2. Where a placeholder is left, as in `WS-(TAG)-X` of a copybook by itself, the parser joins the word again with it
/// (`matches_word` of cobaltite-grammars).
pub struct EndingHyphens {
    source: Box<dyn Source>,
    /// The hyphens which are still to come.
    pending: VecDeque<TokenRef>,
    /// What comes after them, which was looked at.
    next: Option<Data>,
    unseen: Unseen,
}

impl EndingHyphens {
    pub fn new(source: Box<dyn Source>) -> EndingHyphens {
        EndingHyphens { source, pending: VecDeque::new(), next: None, unseen: Unseen::default() }
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(t) = self.pending.pop_front() {
            return Some(Data::Token(t));
        }
        let data = match self.next.take() {
            Some(d) => d,
            None => self.source.next()?,
        };
        let word = match &data {
            Data::Token(t) if t.has_tags(&[Tag::WORD, Tag::PROGRAM_TEXT_AREA]) && t.text().ends_with('-') => t.clone(),
            _ => return Some(data),
        };
        self.next = self.source.next();
        let splits = matches!(&self.next, Some(Data::Token(t)) if t.has_tag(Tag::PROGRAM_TEXT_AREA) && matches!(t.text(), "(" | ":"));
        if !splits {
            return Some(data);
        }
        let end = word.text().trim_end_matches('-').chars().count();
        for i in end..word.len() {
            self.pending.push_back(subtoken(&word, i, i + 1).replacing_tag(Tag::WORD, Tag::SEPARATOR));
        }
        Some(Data::Token(subtoken(&word, 0, end)))
    }
}

impl Source for EndingHyphens {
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
        // A floating literal continuation indicator ends its line (ISO/IEC FCD 1989:2001 6.2.4,
        // p. 25); a minus sign with more after it on the line is none (T0480).
        assert_eq!(split("MOVE \"abc\"-  "), vec!["MOVE", " ", "\"abc\"-", "  "]);
        assert_eq!(split("MOVE \"abc\"-"), vec!["MOVE", " ", "\"abc\"-"]);
        assert_eq!(split("MOVE \"abc\"- X"), vec!["MOVE", " ", "\"abc\"", "-", " ", "X"]);
        // A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68): before a space
        // or at the end of the line, the hyphen is a separator (C- 2, T0480); a word continued on
        // the next line gets it back when it is parsed.
        assert_eq!(split("C- 2"), vec!["C", "-", " ", "2"]);
        assert_eq!(split("C-- D"), vec!["C", "-", "-", " ", "D"]);
        assert_eq!(split("C-  "), vec!["C", "-", "  "]);
        assert_eq!(split("C-"), vec!["C", "-"]);
        assert_eq!(split("C-D -E"), vec!["C-D", " ", "-", "E"]);
        assert_eq!(split("\"abc\"-x"), vec!["\"abc\"", "-", "x"]);
        assert_eq!(split("'a''b'"), vec!["'a''b'"]);
        // A backslash hides the delimiter only in a control literal (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0).
        assert_eq!(split(r#"c"a\"b" X"#), vec!["c", r#""a\"b""#, " ", "X"]);
        assert_eq!(split(r"C'\'' X"), vec!["C", r"'\''", " ", "X"]);
        assert_eq!(split(r#"c"a\\" X"#), vec!["c", r#""a\\""#, " ", "X"]);
        assert_eq!(split(r#""a\" X"#), vec![r#""a\""#, " ", "X"]);
        assert_eq!(split(r#"X-C"a\" X"#), vec!["X-C", r#""a\""#, " ", "X"]);
        assert_eq!(split(r#"C "a\" X"#), vec!["C", " ", r#""a\""#, " ", "X"]);
        assert_eq!(split("A-B-1"), vec!["A-B-", "1"]);
        assert_eq!(split("ＡＢ１２\u{3000}x"), vec!["ＡＢ", "１２", "\u{3000}", "x"]);
    }

    /// The hyphens at the end of a word before a parenthesis or a colon, after COPY and REPLACE (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68). Before that,
    /// they are in the word, which the text-words of COPY and REPLACE keep.
    #[test]
    fn hyphens_at_the_end_of_a_word_8_3_1_1() {
        let after = |text: &str| -> Vec<(String, bool)> {
            let t = Token::new(text, Position::new(None, 1, 1, 1), Position::new(None, text.chars().count() as i32, 1, text.chars().count() as i32), &[Tag::PROGRAM_TEXT_AREA]);
            let mut source = EndingHyphens::new(Box::new(crate::sources::ListSource::new(TokenSeparationLogic::apply(&t).into_iter().map(Data::Token))));
            std::iter::from_fn(|| source.next()).map(|d| d.as_token().map(|t| (t.text().to_string(), t.has_tag(Tag::WORD))).unwrap()).collect()
        };
        let texts = |text: &str| after(text).into_iter().map(|(t, _)| t).collect::<Vec<_>>();
        assert_eq!(split("A-(B)"), ["A-", "(", "B", ")"]);
        assert_eq!(after("A-(B)").iter().map(|(_, is_word)| *is_word).collect::<Vec<_>>(), [true, false, false, true, false]);
        assert_eq!(texts("A-(B + 1)"), ["A", "-", "(", "B", " ", "+", " ", "1", ")"]);
        assert_eq!(texts("WS-A--(B)"), ["WS-A", "-", "-", "(", "B", ")"]);
        assert_eq!(texts("A-(TAG)-B"), ["A", "-", "(", "TAG", ")", "-", "B"]);
        assert_eq!(texts(":A-:B:C"), [":", "A", "-", ":", "B", ":", "C"]);
        assert_eq!(texts("A-1 B-,C-D"), ["A-", "1", " ", "B-", ",", "C-D"]);
        assert_eq!(texts("A-B-"), ["A-B", "-"]);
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
