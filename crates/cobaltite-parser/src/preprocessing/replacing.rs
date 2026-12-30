//! Replacing phrases (`koopa.cobol.parser.preprocessing.replacing`): the
//! instructions of `COPY ... REPLACING` and `REPLACE` statements, applied to
//! the token stream by [`cobaltite_cobol::sources::Replacing`].

use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;

use cobaltite_cobol::sources::{is_debugging_text, is_operator_of_two, is_sign_of_name, splits_word, DebuggingText, ReplacingPhrase, ReplacingPhrases};
use cobaltite_cobol::util::eq_ignore_case;
use cobaltite_core::data::tokens;
use cobaltite_core::sources::{ListSource, Source, SourceBytes};
use cobaltite_core::trees::Tree;
use cobaltite_grammars::dialects::OperandRules;
use cobaltite_core::{Data, Tag, Tags, Token, TokenRef};

use crate::bad_bytes::SharedCodes;

/// Builds the replacing phrases for a list of `replacementInstruction`
/// trees (`Replacing.allPhrasesFrom`). `debugging_lines` tells whether the
/// words of these count in the text to replace. `codes` are those of the files of the parse, which
/// the phrases compare ([`Codes`]). `micro_focus`: whether `>=` is one text-word and `#` a part of one, as
/// [`cobaltite_cobol::sources::Replacing::with_words_of_micro_focus`] tells.
pub fn all_phrases_from(definitions: &[Rc<Tree>], debugging_lines: bool, codes: &SharedCodes, micro_focus: bool) -> ReplacingPhrases {
    Rc::new(definitions.iter().map(|d| phrase_from(d, debugging_lines, codes, micro_focus)).collect())
}

/// The codes of the characters of the files of a parse which the encoding has more than one code
/// for, for comparing text-words: two codes of one character, as X'8790' and X'81E0' of ≒ in
/// Shift_JIS, are two characters, so that text-words which have it in different codes do not
/// match (T0281, docs/evidence/micro-focus.md "two-code-characters"):
///
/// - Micro Focus, COPY (HRLHLHCOMP02) and REPLACE (HRLHLHCOMP03): text matches "if, and only if,
///   ... equal, character for character";
/// - Micro Focus, HRLHLHDBCS01S007: "Where a character exists in both the DBCS and SBCS character
///   sets, its DBCS and SBCS representations will not be regarded as equivalent": characters are
///   their representations;
/// - IBM Enterprise COBOL 6.4 Language Reference, p.702 (REPLACE, character for character).
///
/// Where the code of a character is not known on one side (text not read from a file, as from an
/// editor, which has only the one character of Unicode), or the two files were read in different
/// encodings, whose codes are not comparable, the characters are compared as text.
#[derive(Clone, Default)]
pub struct Codes(SharedCodes);

impl Codes {
    /// Whether two text-words, whose texts are equal (in upper case outside literals), have no
    /// character in different codes.
    fn same(&self, a: &[TokenRef], b: &[TokenRef]) -> bool {
        self.0.borrow().same_characters(a, b)
    }

    /// Whether the first `n` characters of `a` and the last `n` of `b`, or the first if not `last`,
    /// have no character in different codes.
    fn same_part(&self, a: &[TokenRef], b: &[TokenRef], n: usize, last: bool) -> bool {
        let codes = self.0.borrow();
        let (a, b) = (codes.char_codes(a), codes.char_codes(b));
        if a.len() < n || b.len() < n {
            return true;
        }
        let b = if last { &b[b.len() - n..] } else { &b[..n] };
        SourceBytes::same_codes(&a[..n], b)
    }
}

/// `COPY A DISJOINING B JOINING C AS PREFIX` (Fujitsu) makes `C-X` of `B-X`.
/// Without DISJOINING there is nothing to replace.
pub fn phrases_for_joining(joining: &Rc<Tree>, codes: &SharedCodes, micro_focus: bool) -> Option<ReplacingPhrases> {
    let codes = Codes(codes.clone());
    let is_prefix = joining.has_child("prefix");
    let part = |name: &Rc<Tree>| {
        let mut tokens: Vec<TokenRef> =
            name.tokens().into_iter().filter(|t| is_program_text(t) && !is_blank(t)).collect();
        let last = tokens.last()?.clone();
        let hyphen = Token::new("-", last.end().clone(), last.end().clone(), &[Tag::PROGRAM_TEXT_AREA, Tag::SEPARATOR]);
        tokens.insert(if is_prefix { tokens.len() } else { 0 }, hyphen);
        Some(ReplacingPhraseOperand::with_words_of(Some(OperandType::Word), tokens, micro_focus))
    };
    let by = part(&joining.child_named("joined")?)?;
    let phrases: Vec<Rc<dyn ReplacingPhrase>> = joining
        .children_named("disjoined")
        .iter()
        .filter_map(part)
        .map(|old| -> Rc<dyn ReplacingPhrase> {
            if is_prefix {
                Rc::new(ReplaceLeading::new(old, by.clone()).with_codes(&codes))
            } else {
                Rc::new(ReplaceTrailing::new(old, by.clone()).with_codes(&codes))
            }
        })
        .collect();
    (!phrases.is_empty()).then(|| Rc::new(phrases))
}

fn phrase_from(definition: &Rc<Tree>, debugging_lines: bool, codes: &SharedCodes, micro_focus: bool) -> Rc<dyn ReplacingPhrase> {
    let codes = Codes(codes.clone());
    let mode = Mode::from(definition);
    let operands = definition.children_named("replacementOperand");
    let operand = |i: usize| ReplacingPhraseOperand::from_tree(operands.get(i).map(|t| &**t), debugging_lines, micro_focus);
    let replacing = operand(0);
    let by = operand(1);
    // "For purposes of matching, text-1, word-1, and literal-3 are treated as
    // pseudo-text containing only text-1, word-1, or literal-3,
    // respectively." So everything is matched the way pseudo-text is.
    match mode {
        Mode::Matching => Rc::new(ReplaceMatching { replacing, by, codes }),
        Mode::Leading => Rc::new(ReplaceLeading::new(replacing.as_part_of_word(), by.as_part_of_word()).with_codes(&codes)),
        Mode::Trailing => Rc::new(ReplaceTrailing::new(replacing.as_part_of_word(), by.as_part_of_word()).with_codes(&codes)),
    }
}

/// Which statement the phrases are of, for the rules of Micro Focus about their operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhrasesOf {
    /// COPY ... REPLACING (HRLHLHCOMP02).
    Copy,
    /// REPLACE (HRLHLHCOMP03).
    Replace,
}

const LONGEST_TEXT_WORD: usize = 322;

/// The first operand which the dialect does not allow, with the reason.
///
/// Micro Focus:
///
/// - Pseudo-text-1 "must not be null, nor can it consist solely of either the character space(s) or comment lines" (HRLHLHCOMP02
///   of Visual COBOL 7.0); in REPLACE it has one or more text-words, and is no separator comma or semicolon alone (HRLHLHCOMP03).
/// - Partial-word-1, after LEADING or TRAILING, is one text-word and partial-word-2 is one or none, and neither is a nonnumeric or
///   national literal (both pages).
/// - "A text-word within pseudo-text must be between 1 and 322 characters long" (HRLHLHCOMP03; the page of COPY does not have it). The
///   quotation marks of a literal are a part of it (HRLHLHGLOS01).
///
/// The others: only how many text-words the two parts of a word have, see [`OperandRules`].
pub fn refused_operand(definitions: &[Rc<Tree>], of: PhrasesOf, rules: OperandRules) -> Option<String> {
    let is_micro_focus = rules == OperandRules::MicroFocus;
    definitions.iter().find_map(|definition| {
        let operands = definition.children_named("replacementOperand");
        let is_partial = Mode::from(definition) != Mode::Matching;
        if !is_partial && !is_micro_focus {
            return None;
        }
        let page = match (rules, of) {
            (OperandRules::MicroFocus, PhrasesOf::Copy) => "HRLHLHCOMP02",
            (OperandRules::MicroFocus, PhrasesOf::Replace) => "HRLHLHCOMP03",
            (OperandRules::Ibm, PhrasesOf::Copy) => "Enterprise COBOL 6.5 Language Reference, COPY statement",
            (OperandRules::Ibm, PhrasesOf::Replace) => "Enterprise COBOL 6.5 Language Reference, REPLACE statement",
            (OperandRules::GnuCobol, _) => "a syntax error of cobc 3.2",
        };
        operands.iter().enumerate().find_map(|(i, tree)| {
            let operand = ReplacingPhraseOperand::from_tree(Some(tree), false, is_micro_focus);
            if operand.kind() != Some(OperandType::Pseudo) {
                return None;
            }
            let words = operand.count_of_text_words();
            let longest = operand.text_words().iter().map(|w| len(w)).max().unwrap_or(0);
            let why = if is_micro_focus && of == PhrasesOf::Replace && longest > LONGEST_TEXT_WORD {
                return Some(format!("with a text-word of {longest} characters, as one in pseudo-text has at most {LONGEST_TEXT_WORD} ({page})"));
            } else if !is_partial {
                let has_text = match of {
                    PhrasesOf::Copy => words > 0 || has_separator(tree),
                    PhrasesOf::Replace => words > 0,
                };
                (i == 0 && !has_text).then(|| match (of, has_separator(tree)) {
                    (PhrasesOf::Replace, true) => "the text to replace must not be a separator comma or semicolon alone",
                    _ => "the text to replace must have a text-word",
                })?
            } else if is_micro_focus && operand.tokens().iter().any(|t| t.has_tag(Tag::STRING)) {
                "LEADING and TRAILING take no nonnumeric or national literal"
            } else if i == 0 && words != 1 {
                "LEADING and TRAILING replace a part of a word, which is one text-word"
            } else if words > 1 {
                "LEADING and TRAILING put one text-word or none in place of a part of a word"
            } else {
                return None;
            };
            Some(format!("{}: {why} ({page})", shown_on_a_line(tree)))
        })
    })
}

/// Whether pseudo-text has a comma or a semicolon.
fn has_separator(operand: &Tree) -> bool {
    operand.tokens().iter().any(|t| is_program_text(t) && !t.has_tag(Tag::COMMENT) && matches!(t.text(), "," | ";"))
}

/// The program text of an operand, on one line.
fn shown_on_a_line(operand: &Tree) -> String {
    let tokens = operand.tokens();
    let text = tokens.iter().filter(|t| is_program_text(t) && !t.has_tag(Tag::COMMENT));
    text.map(|t| if is_newline(t) { " " } else { t.text() }).collect()
}

/// `ReplacingPhrase.Mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Matching,
    Leading,
    Trailing,
}

impl Mode {
    pub fn from(instruction: &Tree) -> Mode {
        if instruction.has_child("leading") {
            Mode::Leading
        } else if instruction.has_child("trailing") {
            Mode::Trailing
        } else {
            Mode::Matching
        }
    }
}

// ---------------------------------------------------------------------------
// Operands
// ---------------------------------------------------------------------------

/// `ReplacingPhraseOperand.Type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandType {
    Pseudo,
    Literal,
    Word,
}

impl fmt::Display for OperandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            OperandType::Pseudo => "PSEUDO",
            OperandType::Literal => "LITERAL",
            OperandType::Word => "WORD",
        })
    }
}

/// One side of a replacing phrase (`ReplacingPhraseOperand`).
#[derive(Clone, Debug)]
pub struct ReplacingPhraseOperand {
    kind: Option<OperandType>,
    tokens: Vec<TokenRef>,
    text_words: Vec<String>,
    /// The tokens of each of `text_words`.
    word_tokens: Vec<Vec<TokenRef>>,
    /// Whether the text-words are those of Micro Focus, in the operand and in the text which it is compared with.
    micro_focus: bool,
}

/// Java's `s.trim().isEmpty()`.
fn is_blank_text(text: &str) -> bool {
    text.chars().all(|c| c <= ' ')
}

/// "Comments, if any, are treated as a single space." and "Each occurrence
/// of a separator comma, semicolon, or space in pseudo-text-1 or in the
/// library text is considered to be a single space."
/// (`ReplacingPhrase.isConsideredSingleSpace`).
pub fn is_considered_single_space(t: &TokenRef) -> bool {
    if t.has_tag(Tag::COMMENT) && !is_debugging_text(t) {
        return true;
    }
    let text = t.text();
    text == "," || text == ";" || is_blank_text(text)
}

fn is_newline(t: &TokenRef) -> bool {
    let text = t.text();
    text == "\n" || text == "\r\n"
}

impl ReplacingPhraseOperand {
    /// `ReplacingPhraseOperand.from(Tree)`, for a `replacementOperand`
    /// tree.
    pub fn from_tree(operand: Option<&Tree>, debugging_lines: bool, micro_focus: bool) -> ReplacingPhraseOperand {
        let Some(operand) = operand else {
            return ReplacingPhraseOperand::with_words_of(None, Vec::new(), micro_focus);
        };
        let kind = operand.child(0).and_then(|c| match c.name() {
            Some("pseudoLiteral") => Some(OperandType::Pseudo),
            Some("literal") => Some(OperandType::Literal),
            Some("cobolWord") => Some(OperandType::Word),
            Some("replacementIdentifier") => Some(OperandType::Word),
            _ => None,
        });
        let mut tokens = operand.tokens();
        if debugging_lines {
            let mut text = DebuggingText::default();
            tokens = tokens.into_iter().flat_map(|t| text.split(t)).collect();
        }
        ReplacingPhraseOperand::with_words_of(kind, tokens, micro_focus)
    }

    pub fn new(kind: Option<OperandType>, tokens: Vec<TokenRef>) -> ReplacingPhraseOperand {
        ReplacingPhraseOperand::with_words_of(kind, tokens, false)
    }

    fn with_words_of(kind: Option<OperandType>, tokens: Vec<TokenRef>, micro_focus: bool) -> ReplacingPhraseOperand {
        let mut tokens: VecDeque<TokenRef> = tokens.into();
        // Discard the pseudo text markers: two '=' at either end.
        if kind == Some(OperandType::Pseudo) {
            for _ in 0..2 {
                tokens.pop_front();
                tokens.pop_back();
            }
        }
        // Discard leading and trailing spaces.
        while tokens.front().map(is_considered_single_space).unwrap_or(false) {
            tokens.pop_front();
        }
        while tokens.back().map(is_considered_single_space).unwrap_or(false) {
            tokens.pop_back();
        }
        let tokens: Vec<TokenRef> = tokens.into();
        let word_tokens = prepare_for_matching(&tokens, micro_focus);
        let text_words = word_tokens.iter().filter_map(|w| text(Some(w))).collect();
        ReplacingPhraseOperand { kind, tokens, text_words, word_tokens, micro_focus }
    }

    /// For LEADING and TRAILING: a literal stands for the characters in it, and
    /// SPACE for none (GnuCOBOL, from GCOS and ACUCOBOL).
    fn as_part_of_word(self) -> ReplacingPhraseOperand {
        let tokens = match (self.kind, self.tokens.as_slice()) {
            (Some(OperandType::Literal), [t]) if t.len() >= 2 && t.text().starts_with(['"', '\'']) => {
                let inside = tokens::subtoken(t, 1, t.len() - 1);
                if inside.is_empty() { Vec::new() } else { vec![inside.without_tags(&[Tag::STRING]).with_tags(&[Tag::WORD])] }
            }
            (Some(OperandType::Literal | OperandType::Word), _)
                if matches!(self.text_words.as_slice(), [w] if same_word(w, "SPACE") || same_word(w, "SPACES")) =>
            {
                Vec::new()
            }
            _ => return self,
        };
        ReplacingPhraseOperand::with_words_of(self.kind, tokens, self.micro_focus)
    }

    pub fn text_words(&self) -> &[String] {
        &self.text_words
    }

    pub fn tokens(&self) -> &[TokenRef] {
        &self.tokens
    }

    /// How many text-words it has. A hyphen at the start or end of a part of a word, as in `==WS-==`, belongs to it, whether or not
    /// it is a token of its own.
    fn count_of_text_words(&self) -> usize {
        let at = |t: &TokenRef| self.tokens.iter().position(|o| Rc::ptr_eq(o, t));
        let goes_on = |pair: &[Vec<TokenRef>]| {
            let [before, next] = pair else { return false };
            let has_hyphen = [before, next].iter().any(|w| w.len() == 1 && w[0].text() == "-");
            let (Some(end), Some(start)) = (before.last().and_then(at), next.first().and_then(at)) else { return false };
            has_hyphen && self.tokens[end + 1..start].iter().all(|t| t.has_tag(Tag::SKIPPED))
        };
        self.word_tokens.len() - self.word_tokens.windows(2).filter(|pair| goes_on(pair)).count()
    }

    /// Whether a word is not replaced if nothing would be left of it.
    fn leaves_words(&self) -> bool {
        self.kind != Some(OperandType::Pseudo)
    }

    pub fn kind(&self) -> Option<OperandType> {
        self.kind
    }
}

/// Splits an operand into text words, the same way as is done for the
/// library text: the tokens of each.
fn prepare_for_matching(tokens: &[TokenRef], hash: bool) -> Vec<Vec<TokenRef>> {
    let mut source = ListSource::new(tokens.iter().cloned().map(Data::Token));
    let mut seen = Vec::new();
    let mut words = Vec::new();
    while let Some(word) = next_text_word(&mut source, &mut seen, hash).filter(|w| !w.is_empty()) {
        words.push(word);
    }
    words
}

/// Case does not matter, except in literals.
fn same_word(a: &str, b: &str) -> bool {
    if a.starts_with(['"', '\'']) { a == b } else { eq_ignore_case(a, b) }
}

impl fmt::Display for ReplacingPhraseOperand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            Some(k) => write!(f, "{}", k)?,
            None => f.write_str("null")?,
        }
        write!(f, ":{}", self.text_words.join(" "))
    }
}

// ---------------------------------------------------------------------------
// Shared matching logic (`ReplacingPhrase`)
// ---------------------------------------------------------------------------

/// Also that of debugging lines, if these count.
fn is_program_text(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::SKIPPED)
}

/// Whether it ends a text word. What is between the two parts of a continued
/// word is tagged as skipped, and so does not.
fn is_blank(t: &TokenRef) -> bool {
    !t.has_tag(Tag::SKIPPED) && t.has_any_tag(&[Tag::END_OF_LINE, Tag::WHITESPACE])
}

/// Commas and semicolons followed by a space are just like a space.
fn is_separator_comma(t: &TokenRef, library: &mut dyn Source) -> bool {
    if !is_program_text(t) || !matches!(t.text(), "," | ";") {
        return false;
    }
    match library.next() {
        None => true,
        Some(next) => {
            let blank = next.as_token().is_some_and(is_blank);
            library.unshift(next);
            blank
        }
    }
}

/// The next text-word, whose tokens `seen` gets too. `hash`: see [`is_sign_of_name`].
fn next_text_word(library: &mut dyn Source, seen: &mut Vec<TokenRef>, hash: bool) -> Option<Vec<TokenRef>> {
    skip_to_non_blank_program_text(library, seen);
    non_blank_program_text(library, seen, hash)
}

fn non_blank_program_text(library: &mut dyn Source, seen: &mut Vec<TokenRef>, hash: bool) -> Option<Vec<TokenRef>> {
    let mut text_word: Option<Vec<TokenRef>> = None;
    loop {
        let Some(data) = library.next() else { return text_word };
        // Non-tokens are there for a good reason; they end the text word.
        let t = match &data {
            Data::Token(t) => t.clone(),
            _ => {
                library.unshift(data);
                return text_word;
            }
        };
        if is_blank(&t) {
            library.unshift(data);
            return text_word;
        }
        if !is_program_text(&t) {
            seen.push(t);
            continue;
        }
        // Characters of a word which come as separators.
        if is_sign_of_name(&t, hash) {
            if text_word.as_ref().and_then(|w| w.last()).is_some_and(|before| splits_word(before, &t)) {
                library.unshift(data);
                return text_word;
            }
            seen.push(t.clone());
            text_word.get_or_insert_with(Vec::new).push(t);
            continue;
        }
        // A hyphen is no separator (ANSI X3.23-1985 IV-4, 4.2.1 "Separators"; Micro Focus,
        // "Separators" in its Language Reference), but after a number it comes as one, as in
        // `AB1234-NAME`. The text-word goes on if a word or a number follows at once. Not after a
        // literal, which GnuCOBOL takes for a part of a word, as in `'XX'-WS`: see `splits_word`.
        let after_word = text_word.as_ref().and_then(|w| w.last()).is_none_or(|b| b.has_any_tag(&[Tag::WORD, Tag::NUMBER]) || is_sign_of_name(b, hash));
        if t.text() == "-" && after_word && word_goes_on(library, hash) {
            seen.push(t.clone());
            text_word.get_or_insert_with(Vec::new).push(t);
            continue;
        }
        if t.has_tag(Tag::SEPARATOR) {
            if text_word.is_none() {
                // A separator is a text-word of its own, also the colons of `:TAG:` (HRLHLHCLANU904 of Micro Focus; IBM: "The colons serve
                // as separators and make TAG a stand-alone operand", Enterprise COBOL 6.5 Language Reference, COPY statement).
                seen.push(t.clone());
                return Some(vec![t]);
            } else {
                // A separator while building a word ends the word.
                library.unshift(data);
                return text_word;
            }
        } else {
            if text_word.as_ref().and_then(|w| w.last()).is_some_and(|before| splits_word(before, &t)) {
                library.unshift(data);
                return text_word;
            }
            seen.push(t.clone());
            text_word.get_or_insert_with(Vec::new).push(t);
        }
    }
}

/// Whether this token and the one right after it are one operator, as `>=`.
fn goes_on_as_operator(last: &TokenRef, library: &mut dyn Source) -> bool {
    let Some(next) = library.next() else { return false };
    let is = next.as_token().is_some_and(|t| is_operator_of_two(last, t));
    library.unshift(next);
    is
}

/// Whether a word or a number follows at once, after a hyphen. What is between the two parts of a
/// continued word, tagged as skipped, does not count: a hyphen ends the continued line as a token of
/// its own (`word` of cobaltite_core::sources::separation, T0480).
fn word_goes_on(library: &mut dyn Source, hash: bool) -> bool {
    let (read, goes_on) = read_after_hyphen(library, hash);
    read.into_iter().rev().for_each(|d| library.unshift(d));
    goes_on
}

/// Reads past what is not program text after a hyphen, up to the next program text or non-token, and
/// tells whether that is a word or a number. Gives back what it read, in order.
fn read_after_hyphen(library: &mut dyn Source, hash: bool) -> (Vec<Data>, bool) {
    let mut read = Vec::new();
    while let Some(d) = library.next() {
        let decided = match d.as_token() {
            Some(t) if !is_program_text(t) && !is_blank(t) => None,
            Some(t) => Some(!is_blank(t) && (t.has_any_tag(&[Tag::WORD, Tag::NUMBER]) || is_sign_of_name(t, hash))),
            None => Some(false),
        };
        read.push(d);
        if let Some(goes_on) = decided {
            return (read, goes_on);
        }
    }
    (read, false)
}

/// After a number the hyphen in a word, as in `LINE2-X`, is a separator, so the
/// text word ends before it.
fn rest_of_word(library: &mut dyn Source, seen: &mut Vec<TokenRef>, word: &mut Vec<TokenRef>, hash: bool) {
    loop {
        let hyphen = library.next();
        let is_hyphen = matches!(&hyphen, Some(Data::Token(t)) if is_program_text(t) && t.text() == "-");
        let (read, goes_on) = if is_hyphen { read_after_hyphen(library, hash) } else { (Vec::new(), false) };
        read.into_iter().rev().for_each(|d| library.unshift(d));
        match hyphen {
            Some(Data::Token(t)) if goes_on => {
                seen.push(t.clone());
                word.push(t);
                word.extend(non_blank_program_text(library, seen, hash).unwrap_or_default());
            }
            other => {
                other.into_iter().for_each(|d| library.unshift(d));
                return;
            }
        }
    }
}

fn skip_to_non_blank_program_text(library: &mut dyn Source, seen: &mut Vec<TokenRef>) {
    loop {
        let Some(d) = library.next() else { return };
        let t = match &d {
            Data::Token(t) => t.clone(),
            _ => {
                library.unshift(d);
                return;
            }
        };
        if is_program_text(&t) && !is_blank(&t) && !is_separator_comma(&t, library) {
            library.unshift(d);
            return;
        }
        seen.push(t);
    }
}

fn unshift_stack(library: &mut dyn Source, seen: &mut Vec<TokenRef>) {
    while let Some(t) = seen.pop() {
        library.unshift(Data::Token(t));
    }
}

fn at_blank(library: &mut dyn Source) -> bool {
    match library.next() {
        None => true,
        Some(d) => {
            let blank = d.as_token().is_none_or(is_blank);
            library.unshift(d);
            blank
        }
    }
}

fn text(words: Option<&[TokenRef]>) -> Option<String> {
    match words {
        Some(w) if !w.is_empty() => Some(w.iter().map(|t| t.text()).collect()),
        _ => None,
    }
}

fn len(text: &str) -> usize {
    text.chars().count()
}

/// The union of the tags of all tokens, plus `PROGRAM_TEXT_AREA` and
/// `LAND` (what `ReplaceLeading` gives its result). A word with an underscore in it, a token of its own before, is no separator.
fn joined_tags(tokens: &[TokenRef]) -> Vec<Tag> {
    let mut tags = Tags::of(&[Tag::PROGRAM_TEXT_AREA, Tag::LAND]);
    for t in tokens {
        tags = tags.union(t.tags());
    }
    let is_word = tokens.iter().all(|t| t.has_any_tag(&[Tag::WORD, Tag::NUMBER]) || matches!(t.text(), "-" | "_" | "#"));
    tags.iter().filter(|t| !is_word || *t != Tag::SEPARATOR).collect()
}

// ---------------------------------------------------------------------------
// The phrases
// ---------------------------------------------------------------------------

/// The word, with a tag if it takes the place of text of a copybook of COPY, itself perhaps written there by an earlier replacement.
fn over_copybook(word: &TokenRef, replaced: &[TokenRef]) -> TokenRef {
    let is_copied = |t: &TokenRef| t.has_tag(Tag::OVER_COPYBOOK) || t.replaced().is_some_and(|r| r.copybook().is_some());
    match replaced.iter().any(|t| is_program_text(t) && !is_blank(t) && is_copied(t)) {
        true => word.with_tags(&[Tag::OVER_COPYBOOK]),
        false => word.clone(),
    }
}

/// The word of which a part was changed: over a copybook as [`over_copybook`], else with a tag of its own, as REPLACE changed the text of
/// the program.
fn partly_replaced(word: &TokenRef, replaced: &[TokenRef]) -> TokenRef {
    let word = over_copybook(word, replaced);
    let is_copied = word.has_tag(Tag::OVER_COPYBOOK) || word.replaced().is_some_and(|r| r.copybook().is_some());
    if is_copied { word } else { word.with_tags(&[Tag::PARTLY_REPLACED]) }
}

/// `REPLACING ... BY ...` (`ReplaceMatching`).
pub struct ReplaceMatching {
    replacing: ReplacingPhraseOperand,
    by: ReplacingPhraseOperand,
    codes: Codes,
}

impl ReplacingPhrase for ReplaceMatching {
    fn applied_to(&self, library: &mut dyn Source, new_tokens: &mut VecDeque<Data>) -> bool {
        if self.replacing.text_words().is_empty() {
            return false;
        }
        // GnuCOBOL: `'TAG-'NAME`, with 'TAG-' replaced by the start of a name.
        let is_part_of_name = self.by.kind() != Some(OperandType::Pseudo) && self.by.tokens().last().is_some_and(|t| t.text().ends_with('-'));
        let mut seen: Vec<TokenRef> = Vec::new();
        let mut matched = true;
        for (word, tokens) in self.replacing.text_words().iter().zip(&self.replacing.word_tokens) {
            let word_tokens = next_text_word(library, &mut seen, self.replacing.micro_focus);
            let Some(library_word) = text(word_tokens.as_deref()) else {
                matched = false;
                break;
            };
            if !same_word(word, &library_word) && !(is_part_of_name && eq_ignore_case(word, &library_word)) {
                matched = false;
                break;
            }
            // Character for character: those of other codes are other characters.
            if !self.codes.same(tokens, word_tokens.as_deref().unwrap_or_default()) {
                matched = false;
                break;
            }
        }

        // The `>` of `>=` is no text-word of its own.
        if matched && self.replacing.micro_focus && seen.last().is_some_and(|last| goes_on_as_operator(last, library)) {
            matched = false;
        }

        if matched {
            // "When a match occurs between pseudo-text-1, text-1, word-1, or
            // literal-3 and the library text, the corresponding
            // pseudo-text-2, text-2, word-2, or literal-4 is placed into the
            // resultant text." Whitespace skipped while matching is kept.
            for t in &seen {
                if is_newline(t) || is_considered_single_space(t) {
                    new_tokens.push_back(Data::Token(t.clone()));
                } else {
                    break;
                }
            }
            new_tokens.extend(self.by.tokens().iter().map(|t| Data::Token(over_copybook(t, &seen))));
        } else {
            unshift_stack(library, &mut seen);
        }
        matched
    }
}

impl fmt::Display for ReplaceMatching {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "REPLACING MATCHING {} BY {}", self.replacing, self.by)
    }
}

/// `REPLACING LEADING ... BY ...` (`ReplaceLeading`).
pub struct ReplaceLeading {
    replacing: ReplacingPhraseOperand,
    by: ReplacingPhraseOperand,
    pattern: String,
    pattern_length: usize,
    /// `None` if the replacement is empty.
    replacement: Option<Vec<TokenRef>>,
    codes: Codes,
}

impl ReplaceLeading {
    pub fn new(replacing: ReplacingPhraseOperand, by: ReplacingPhraseOperand) -> ReplaceLeading {
        let pattern = replacing.text_words().concat().to_uppercase();
        let pattern_length = len(&pattern);
        let replacement = if by.text_words().is_empty() { None } else { Some(by.tokens().to_vec()) };
        ReplaceLeading { replacing, by, pattern, pattern_length, replacement, codes: Codes::default() }
    }

    /// Compares the codes of the characters in these ([`Codes`]).
    pub fn with_codes(self, codes: &Codes) -> ReplaceLeading {
        ReplaceLeading { codes: codes.clone(), ..self }
    }

    fn joined(tokens: &[TokenRef]) -> TokenRef {
        let mut token = tokens::join(tokens, &joined_tags(tokens));
        // Keep the first replacement information found.
        if let Some(r) = tokens.iter().find_map(|t| t.replaced()) {
            token = token.as_replacing(Some(r));
        }
        token
    }
}

impl ReplacingPhrase for ReplaceLeading {
    fn applied_to(&self, library: &mut dyn Source, new_tokens: &mut VecDeque<Data>) -> bool {
        if self.pattern.is_empty() {
            return false;
        }
        let mut seen: Vec<TokenRef> = Vec::new();
        let mut leading_blanks: Vec<TokenRef> = Vec::new();

        // Collect blank tokens before the pattern.
        loop {
            let Some(d) = library.next() else { break };
            let t = match &d {
                Data::Token(t) => t.clone(),
                _ => {
                    library.unshift(d);
                    break;
                }
            };
            if is_program_text(&t) && !is_blank(&t) {
                library.unshift(d);
                break;
            }
            leading_blanks.push(t.clone());
            seen.push(t);
        }

        // Read what may be the pattern, up to the next space.
        let mut tokens: Vec<TokenRef> = Vec::new();
        let mut sb = String::new();
        while len(&sb) < self.pattern_length && (sb.is_empty() || !at_blank(library)) {
            let next = next_text_word(library, &mut seen, self.replacing.micro_focus);
            let Some(next) = next.filter(|n| !n.is_empty()) else { break };
            sb.push_str(&text(Some(&next)).unwrap_or_default());
            tokens.extend(next);
        }

        let candidate = sb.to_uppercase();
        if !candidate.starts_with(&self.pattern) || !self.codes.same_part(&self.replacing.word_tokens.concat(), &tokens, self.pattern_length, false) {
            unshift_stack(library, &mut seen);
            return false;
        }

        // How many tokens did the pattern use, and where does it end ?
        let (mut used_length, mut used_tokens) = (0usize, 0usize);
        for t in &tokens {
            used_length += t.len();
            used_tokens += 1;
            if used_length >= self.pattern_length {
                break;
            }
        }

        let joined = tokens::join(&tokens[..used_tokens], &[]);
        let cut_index = joined.len() as isize - (used_length as isize - self.pattern_length as isize);
        let (_, tail) = if cut_index <= 0 { (None, Some(joined.clone())) } else { tokens::split(&joined, cut_index as usize) };

        let mut tail_tokens: Vec<TokenRef> = Vec::new();
        if let Some(tail) = tail.filter(|t| !t.is_empty()) {
            tail_tokens.push(tail);
        }
        tail_tokens.extend(tokens[used_tokens..].iter().cloned());
        if tail_tokens.is_empty() && self.replacement.is_none() && self.by.leaves_words() {
            unshift_stack(library, &mut seen);
            return false;
        }
        new_tokens.extend(leading_blanks.into_iter().map(Data::Token));

        match &self.replacement {
            Some(replacement) if !replacement.is_empty() => {
                let mut rep = replacement.clone();
                rep.extend(tail_tokens);
                if !rep.is_empty() {
                    new_tokens.push_back(Data::Token(partly_replaced(&Self::joined(&rep), &seen)));
                }
            }
            _ => {
                if !tail_tokens.is_empty() {
                    new_tokens.push_back(Data::Token(partly_replaced(&Self::joined(&tail_tokens), &seen)));
                }
            }
        }
        true
    }
}

impl fmt::Display for ReplaceLeading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "REPLACING LEADING {} BY {}", self.replacing, self.by)
    }
}

/// `REPLACING TRAILING ... BY ...` (`ReplaceTrailing`).
pub struct ReplaceTrailing {
    replacing: ReplacingPhraseOperand,
    by: ReplacingPhraseOperand,
    pattern: String,
    pattern_length: usize,
    /// `None` if the replacement is empty.
    replacement: Option<Vec<TokenRef>>,
    codes: Codes,
}

impl ReplaceTrailing {
    pub fn new(replacing: ReplacingPhraseOperand, by: ReplacingPhraseOperand) -> ReplaceTrailing {
        let pattern = replacing.text_words().concat().to_uppercase();
        let pattern_length = len(&pattern);
        let replacement = if by.text_words().is_empty() { None } else { Some(by.tokens().to_vec()) };
        ReplaceTrailing { replacing, by, pattern, pattern_length, replacement, codes: Codes::default() }
    }

    /// Compares the codes of the characters in these ([`Codes`]).
    pub fn with_codes(self, codes: &Codes) -> ReplaceTrailing {
        ReplaceTrailing { codes: codes.clone(), ..self }
    }

    /// A part with colons, as `:TAG:`, has several text-words, which the dialects without a rule for the operands take
    /// ([`OperandRules`]). It starts in the first text-word: this reads those after it, up to the next space, until the part ends
    /// there. False if it cannot end there any more, as in `WS-:TAG:` at `WS-`, whose colon is compared on its own.
    fn reads_rest_of_part(&self, library: &mut dyn Source, seen: &mut Vec<TokenRef>, words: &mut Vec<TokenRef>) -> bool {
        let parts = self.replacing.text_words();
        if parts.len() < 2 || !parts.iter().any(|w| w == ":") {
            return true;
        }
        let first = len(&text(Some(words)).unwrap_or_default());
        loop {
            let so_far = text(Some(words)).unwrap_or_default().to_uppercase();
            if len(&so_far) >= first + self.pattern_length {
                return false;
            }
            if so_far.ends_with(&self.pattern) || at_blank(library) {
                return true;
            }
            let Some(mut next) = next_text_word(library, seen, self.replacing.micro_focus).filter(|n| !n.is_empty()) else { return true };
            rest_of_word(library, seen, &mut next, self.replacing.micro_focus);
            words.extend(next);
        }
    }
}

impl ReplacingPhrase for ReplaceTrailing {
    fn applied_to(&self, library: &mut dyn Source, new_tokens: &mut VecDeque<Data>) -> bool {
        if self.pattern.is_empty() {
            return false;
        }
        let mut seen: Vec<TokenRef> = Vec::new();
        if let Some(mut next) = next_text_word(library, &mut seen, self.replacing.micro_focus) {
            rest_of_word(library, &mut seen, &mut next, self.replacing.micro_focus);
            if !self.reads_rest_of_part(library, &mut seen, &mut next) {
                unshift_stack(library, &mut seen);
                return false;
            }
            let text = text(Some(&next)).unwrap_or_default().to_uppercase();
            let nothing_left = len(&text) == self.pattern_length && self.replacement.is_none();
            let same = || self.codes.same_part(&self.replacing.word_tokens.concat(), &next, self.pattern_length, true);
            if text.ends_with(&self.pattern) && !(nothing_left && self.by.leaves_words()) && same() {
                let head = tokens::subtoken(&tokens::join(&next, &joined_tags(&next)), 0, len(&text) - self.pattern_length);
                match &self.replacement {
                    None => new_tokens.push_back(Data::Token(partly_replaced(&head, &seen))),
                    Some(replacement) => {
                        let mut parts = vec![head];
                        parts.extend(replacement.iter().cloned());
                        // (Java lost the tag for words here, and then could
                        // not recognise the result as one.)
                        new_tokens.push_back(Data::Token(partly_replaced(&tokens::join(&parts, &joined_tags(&parts)), &seen)));
                    }
                }
                return true;
            }
        }
        unshift_stack(library, &mut seen);
        false
    }
}

impl fmt::Display for ReplaceTrailing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "REPLACING TRAILING {} BY {}", self.replacing, self.by)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_core::sources::ListSource;
    use cobaltite_core::{Position, Token};

    fn tok(text: &str, tags: &[Tag]) -> TokenRef {
        let n = text.chars().count().max(1) as i32;
        Token::new(text, Position::new(None, 1, 1, 1), Position::new(None, n, 1, n), tags)
    }

    fn word(text: &str) -> TokenRef {
        tok(text, &[Tag::PROGRAM_TEXT_AREA, Tag::WORD])
    }

    fn space() -> TokenRef {
        tok(" ", &[Tag::PROGRAM_TEXT_AREA, Tag::WHITESPACE, Tag::SEPARATOR])
    }

    fn texts(data: &VecDeque<Data>) -> Vec<String> {
        data.iter().map(|d| d.as_token().unwrap().text().to_string()).collect()
    }

    #[test]
    fn operand_words() {
        let op = ReplacingPhraseOperand::new(
            Some(OperandType::Pseudo),
            vec![tok("=", &[]), tok("=", &[]), space(), word("A"), space(), word("B"), tok("=", &[]), tok("=", &[])],
        );
        assert_eq!(op.text_words(), &["A".to_string(), "B".to_string()]);
        assert_eq!(op.to_string(), "PSEUDO:A B");
    }

    /// `_` is a part of a word (HRLHLHCLANU005 of Visual COBOL 11.0), and `#` for Micro Focus (tzq1742952433174 of 12.0), at its
    /// start and end too; both come as separators.
    #[test]
    fn words_with_underscores_and_number_signs() {
        let words = |text: &str, micro_focus: bool| {
            let line = tok(text, &[Tag::PROGRAM_TEXT_AREA]);
            let tokens = cobaltite_core::sources::TokenSeparationLogic::apply(&line);
            let operand = ReplacingPhraseOperand::with_words_of(Some(OperandType::Word), tokens, micro_focus);
            (operand.text_words().join(" "), operand.count_of_text_words())
        };
        for one in ["WS_", "_X", "WS_A", "W_1-A", "1ST_A", "A1-_B", "WS_-", "A1-B", "__"] {
            assert_eq!(words(one, true).1, 1, "{one}: {}", words(one, true).0);
        }
        for one in ["#pid", "#1st", "A#B", "#A_B"] {
            assert_eq!(words(one, true), (one.to_string(), 1));
        }
        assert_eq!(words("#pid", false).0, "# pid");
        // The colon is a separator, and `:TAG:` three text-words.
        for micro_focus in [true, false] {
            assert_eq!(words(":TAG:", micro_focus), (": TAG :".to_string(), 3));
            assert_eq!(words("WS:MY_TAG:N1-T:", micro_focus).0, "WS : MY_TAG : N1-T :");
        }
        assert_eq!(words("A_B(C_D)", true).0, "A_B ( C_D )");
        assert_eq!(words("W_'XX'", true).0, "W_ 'XX'");
    }

    #[test]
    fn matching_replaces_words() {
        let replacing = ReplacingPhraseOperand::new(Some(OperandType::Word), vec![word("FOO")]);
        let by = ReplacingPhraseOperand::new(Some(OperandType::Word), vec![word("BAR")]);
        let phrase = ReplaceMatching { replacing, by, codes: Codes::default() };
        let mut source = ListSource::new(vec![Data::Token(space()), Data::Token(word("foo")), Data::Token(space())]);
        let mut out = VecDeque::new();
        assert!(phrase.applied_to(&mut source, &mut out));
        assert_eq!(texts(&out), vec![" ", "BAR"]);
        assert_eq!(source.next().unwrap().as_token().unwrap().text(), " ");

        let mut source = ListSource::new(vec![Data::Token(word("BAZ"))]);
        let mut out = VecDeque::new();
        assert!(!phrase.applied_to(&mut source, &mut out));
        assert!(out.is_empty());
        assert_eq!(source.next().unwrap().as_token().unwrap().text(), "BAZ");
    }

    #[test]
    fn leading_and_trailing() {
        let pseudo = |w: &str| {
            ReplacingPhraseOperand::new(
                Some(OperandType::Pseudo),
                vec![tok("=", &[]), tok("=", &[]), word(w), tok("=", &[]), tok("=", &[])],
            )
        };
        let leading = ReplaceLeading::new(pseudo("AB"), pseudo("XY"));
        let mut source = ListSource::new(vec![Data::Token(word("ABCD"))]);
        let mut out = VecDeque::new();
        assert!(leading.applied_to(&mut source, &mut out));
        assert_eq!(texts(&out), vec!["XYCD"]);

        let trailing = ReplaceTrailing::new(pseudo("CD"), pseudo("Z"));
        let mut source = ListSource::new(vec![Data::Token(word("ABCD"))]);
        let mut out = VecDeque::new();
        assert!(trailing.applied_to(&mut source, &mut out));
        assert_eq!(texts(&out), vec!["ABZ"]);
    }

    /// A part of a word with colons, which RM/COBOL and other dialects without a rule for the operands take: it is replaced at the end
    /// of a word after TRAILING, wherever it starts, and what does not match is given back.
    #[test]
    fn leading_and_trailing_with_colons() {
        let split = |text: &str| cobaltite_core::sources::TokenSeparationLogic::apply(&tok(text, &[Tag::PROGRAM_TEXT_AREA]));
        let operand = |text: &str| ReplacingPhraseOperand::with_words_of(Some(OperandType::Word), split(text), false);
        let replaced = |phrase: &dyn ReplacingPhrase, text: &str| {
            let mut source = ListSource::new(split(text).into_iter().map(Data::Token));
            let mut out = VecDeque::new();
            let matched = phrase.applied_to(&mut source, &mut out);
            let mut all = texts(&out).concat();
            while let Some(d) = source.next() {
                all.push_str(d.as_token().unwrap().text());
            }
            (matched, all)
        };
        let trailing = ReplaceTrailing::new(operand(":TAG:"), operand("AB"));
        assert_eq!(replaced(&trailing, ":TAG:"), (true, "AB".to_string()));
        assert_eq!(replaced(&trailing, ":tag: X"), (true, "AB X".to_string()));
        // `WS-` is a text-word before it, which another operand can match.
        for text in ["WS-:TAG:", ":TAG:-X", ":TAG", ": TAG :", ":TAX:", "X"] {
            assert_eq!(replaced(&trailing, text), (false, text.to_string()));
        }
        let with_word = ReplaceTrailing::new(operand("X:TAG:"), operand("Z"));
        assert_eq!(replaced(&with_word, "AX:TAG:"), (true, "AZ".to_string()));
        let leading = ReplaceLeading::new(operand(":TAG:"), operand("AB"));
        assert_eq!(replaced(&leading, ":TAG:-X"), (true, "AB-X".to_string()));
        assert_eq!(replaced(&leading, ":TAX:-X"), (false, ":TAX:-X".to_string()));
    }
}

// ---------------------------------------------------------------------------
// Names which COPY changes by where they are
// ---------------------------------------------------------------------------

/// How COPY changes the names of the data which a copybook describes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Renaming {
    /// `PREFIXING word-3` and `SUFFIXING word-4` of Micro Focus (format 2 of HRLHLHCOMP02 of Visual
    /// COBOL 11.0, "Hitachi's syntax"): the words are put right before and after the names, which
    /// are those after a level number but FILLER, after REDEFINES but in an entry of level 01, the
    /// names and qualifiers after RENAMES, and in OCCURS the index names and the names and
    /// qualifiers after KEY IS.
    Prefixing { prefix: String, suffix: String },
    /// `JOINING word AS PREFIX` or `AS SUFFIX` without DISJOINING: the word and a hyphen before
    /// the names, or a hyphen and the word after them. The names are those after a level number
    /// but FILLER and after REDEFINES: for Micro Focus not in an entry of level 01 (format 3 of
    /// HRLHLHCOMP02), for Fujitsu in any (format 3 of COPY in the NetCOBOL V11.1 Language
    /// Reference, for the form and file descriptors of XMDLIB and XFDLIB).
    Joining { word: String, is_prefix: bool, redefines_of_01: bool },
}

/// What the next word is, by the words before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Expected {
    #[default]
    Anything,
    /// After a level number.
    Name,
    /// After REDEFINES.
    Redefined,
    /// After RENAMES, up to the end of the clause.
    Renamed,
    /// After INDEXED in OCCURS.
    Indexes,
    /// After KEY in OCCURS.
    Keys,
}

#[derive(Default)]
struct RenamingState {
    /// Whether the next word starts an entry.
    at_entry: bool,
    level: Option<u32>,
    expected: Expected,
    in_occurs: bool,
}

/// Renames the names of a copybook, see [`Renaming`]. It goes through the copybook word by word, so
/// that it knows where each word is. `reserves` tells which words are reserved, and so no names.
pub struct RenameNames {
    how: Renaming,
    reserves: Box<dyn Fn(&str) -> bool>,
    /// Whether the text-words are those of Micro Focus.
    micro_focus: bool,
    state: std::cell::RefCell<RenamingState>,
}

impl RenameNames {
    pub fn new(how: Renaming, reserves: Box<dyn Fn(&str) -> bool>, micro_focus: bool) -> RenameNames {
        let state = RenamingState { at_entry: true, ..Default::default() };
        RenameNames { how, reserves, micro_focus, state: std::cell::RefCell::new(state) }
    }

    fn is_name(&self, word: &str) -> bool {
        word.starts_with(|c: char| c.is_alphanumeric())
            && word.chars().any(|c| c.is_alphabetic())
            && word.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            && !(self.reserves)(word)
    }

    /// Whether the word is renamed here, and changes what is expected after it.
    fn renames(&self, word: &str, is_period: bool) -> bool {
        let upper = word.to_uppercase();
        let mut s = self.state.borrow_mut();
        let is_prefixing = matches!(self.how, Renaming::Prefixing { .. });
        if is_period {
            *s = RenamingState { at_entry: true, ..Default::default() };
            return false;
        }
        let level = upper.parse::<u32>().ok().filter(|n| (1..=49).contains(n) || matches!(n, 66 | 77 | 78 | 88));
        if s.at_entry && level.is_some() && upper.chars().all(|c| c.is_ascii_digit()) {
            *s = RenamingState { level, expected: Expected::Name, ..Default::default() };
            return false;
        }
        s.at_entry = false;
        let is_name = self.is_name(word);
        match s.expected {
            Expected::Name => {
                s.expected = Expected::Anything;
                if is_name {
                    return true;
                }
            }
            Expected::Redefined => {
                s.expected = Expected::Anything;
                let in_01 = s.level == Some(1);
                let of_01 = matches!(self.how, Renaming::Joining { redefines_of_01: true, .. });
                if is_name {
                    return !in_01 || of_01;
                }
            }
            Expected::Renamed if matches!(upper.as_str(), "OF" | "IN" | "THRU" | "THROUGH") => return false,
            Expected::Indexes if upper == "BY" => return false,
            Expected::Keys if matches!(upper.as_str(), "IS" | "OF" | "IN") => return false,
            Expected::Renamed | Expected::Indexes | Expected::Keys if is_name => return true,
            Expected::Renamed | Expected::Indexes | Expected::Keys => s.expected = Expected::Anything,
            Expected::Anything => {}
        }
        match upper.as_str() {
            "REDEFINES" => s.expected = Expected::Redefined,
            "RENAMES" if is_prefixing => s.expected = Expected::Renamed,
            "OCCURS" => s.in_occurs = true,
            "INDEXED" if is_prefixing && s.in_occurs => s.expected = Expected::Indexes,
            "KEY" if is_prefixing && s.in_occurs => s.expected = Expected::Keys,
            _ => {}
        }
        false
    }

    /// What is put before and after a name.
    fn put_around(&self) -> (String, String) {
        match &self.how {
            Renaming::Prefixing { prefix, suffix } => (prefix.clone(), suffix.clone()),
            Renaming::Joining { word, is_prefix: true, .. } => (format!("{word}-"), String::new()),
            Renaming::Joining { word, is_prefix: false, .. } => (String::new(), format!("-{word}")),
        }
    }
}

impl ReplacingPhrase for RenameNames {
    fn applied_to(&self, library: &mut dyn Source, new_tokens: &mut VecDeque<Data>) -> bool {
        let mut seen: Vec<TokenRef> = Vec::new();
        skip_to_non_blank_program_text(library, &mut seen);
        let before = seen.len();
        let Some(word) = non_blank_program_text(library, &mut seen, self.micro_focus).filter(|w| !w.is_empty()) else {
            unshift_stack(library, &mut seen);
            return false;
        };
        let text = text(Some(&word)).unwrap_or_default();
        let is_period = text == "." && at_blank(library);
        if !self.renames(&text, is_period) {
            new_tokens.extend(seen.into_iter().map(Data::Token));
            return true;
        }
        let (before_it, after_it) = self.put_around();
        let renamed = tokens::put_around(&tokens::join(&word, &joined_tags(&word)), &before_it, &after_it);
        new_tokens.extend(seen[..before].iter().cloned().map(Data::Token));
        new_tokens.push_back(Data::Token(renamed.as_replacing(word[0].replaced())));
        // What is in the word and no program text, as the indicator area of a continued line.
        new_tokens.extend(seen[before..].iter().filter(|t| !is_program_text(t)).cloned().map(Data::Token));
        true
    }
}

impl fmt::Display for RenameNames {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RENAMING {:?}", self.how)
    }
}
