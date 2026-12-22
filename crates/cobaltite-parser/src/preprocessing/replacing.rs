//! Replacing phrases (`koopa.cobol.parser.preprocessing.replacing`): the
//! instructions of `COPY ... REPLACING` and `REPLACE` statements, applied to
//! the token stream by [`cobaltite_cobol::sources::Replacing`].

use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;

use cobaltite_cobol::sources::{is_debugging_text, splits_word, DebuggingText, ReplacingPhrase, ReplacingPhrases};
use cobaltite_cobol::util::eq_ignore_case;
use cobaltite_core::data::tokens;
use cobaltite_core::sources::{ListSource, Source, SourceBytes};
use cobaltite_core::trees::Tree;
use cobaltite_core::{Data, Tag, Tags, Token, TokenRef};

use crate::bad_bytes::SharedCodes;

/// Builds the replacing phrases for a list of `replacementInstruction`
/// trees (`Replacing.allPhrasesFrom`). `debugging_lines` tells whether the
/// words of these count in the text to replace. `codes` are those of the files of the parse, which
/// the phrases compare ([`Codes`]).
pub fn all_phrases_from(definitions: &[Rc<Tree>], debugging_lines: bool, codes: &SharedCodes) -> ReplacingPhrases {
    Rc::new(definitions.iter().map(|d| phrase_from(d, debugging_lines, codes)).collect())
}

/// The codes of the characters of the files of a parse which the encoding has more than one code
/// for, for comparing text-words: two codes of one character, as X'8790' and X'81E0' of ≒ in
/// Shift_JIS, are two characters, so that text-words which have it in different codes do not
/// match (T0281, docs/evidence.md "two-code-characters"):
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

/// The code of a character: the encoding of its file and its bytes.
type Code<'a> = Option<(Option<&'a str>, &'a [u8])>;

impl Codes {
    /// Whether two text-words, whose texts are equal (in upper case outside literals), have no
    /// character in different codes.
    fn same(&self, a: &[TokenRef], b: &[TokenRef]) -> bool {
        let codes = self.0.borrow();
        same_codes(&char_codes(&codes, a), &char_codes(&codes, b))
    }

    /// Whether the first `n` characters of `a` and the last `n` of `b`, or the first if not `last`,
    /// have no character in different codes.
    fn same_part(&self, a: &[TokenRef], b: &[TokenRef], n: usize, last: bool) -> bool {
        let codes = self.0.borrow();
        let (a, b) = (char_codes(&codes, a), char_codes(&codes, b));
        if a.len() < n || b.len() < n {
            return true;
        }
        let b = if last { &b[b.len() - n..] } else { &b[..n] };
        same_codes(&a[..n], b)
    }
}

/// The code of each character of the tokens, in order, where it is recorded; one for each of their
/// characters, or none if a token has ranges which do not have its characters one for one (one
/// which a phrase made, as the hyphen of JOINING).
fn char_codes<'a>(codes: &'a SourceBytes, tokens: &[TokenRef]) -> Vec<Code<'a>> {
    let mut found = Vec::new();
    for t in tokens {
        let places: i32 = t.ranges().iter().map(|r| r.len()).sum();
        if usize::try_from(places).ok() != Some(t.len()) {
            found.extend(std::iter::repeat_n(None, t.len()));
            continue;
        }
        for r in t.ranges() {
            let file = codes.of(r.start.resource_name());
            for at in r.start.position_in_file..=r.end.position_in_file {
                found.push(file.and_then(|f| f.bytes_at(at).map(|b| (f.encoding(), b))));
            }
        }
    }
    found
}

/// Whether no character has a known code on both sides, from the same encoding, which differs.
/// Characters of different counts (as upper case can make) are compared as text.
fn same_codes(a: &[Code], b: &[Code]) -> bool {
    a.len() != b.len()
        || a.iter().zip(b).all(|(x, y)| match (x, y) {
            (Some((ex, bx)), Some((ey, by))) => ex != ey || bx == by,
            _ => true,
        })
}

/// `COPY A DISJOINING B JOINING C AS PREFIX` (Fujitsu) makes `C-X` of `B-X`.
/// Without DISJOINING there is nothing to replace.
pub fn phrases_for_joining(joining: &Rc<Tree>, codes: &SharedCodes) -> Option<ReplacingPhrases> {
    let codes = Codes(codes.clone());
    let is_prefix = joining.has_child("prefix");
    let part = |name: &Rc<Tree>| {
        let mut tokens: Vec<TokenRef> =
            name.tokens().into_iter().filter(|t| is_program_text(t) && !is_blank(t)).collect();
        let last = tokens.last()?.clone();
        let hyphen = Token::new("-", last.end().clone(), last.end().clone(), &[Tag::PROGRAM_TEXT_AREA, Tag::SEPARATOR]);
        tokens.insert(if is_prefix { tokens.len() } else { 0 }, hyphen);
        Some(ReplacingPhraseOperand::new(Some(OperandType::Word), tokens))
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

fn phrase_from(definition: &Rc<Tree>, debugging_lines: bool, codes: &SharedCodes) -> Rc<dyn ReplacingPhrase> {
    let codes = Codes(codes.clone());
    let mode = Mode::from(definition);
    let operands = definition.children_named("replacementOperand");
    let operand = |i: usize| ReplacingPhraseOperand::from_tree(operands.get(i).map(|t| &**t), debugging_lines);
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
    pub fn from_tree(operand: Option<&Tree>, debugging_lines: bool) -> ReplacingPhraseOperand {
        let Some(operand) = operand else {
            return ReplacingPhraseOperand::new(None, Vec::new());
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
        ReplacingPhraseOperand::new(kind, tokens)
    }

    pub fn new(kind: Option<OperandType>, tokens: Vec<TokenRef>) -> ReplacingPhraseOperand {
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
        let word_tokens = prepare_for_matching(&tokens);
        let text_words = word_tokens.iter().filter_map(|w| text(Some(w))).collect();
        ReplacingPhraseOperand { kind, tokens, text_words, word_tokens }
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
        ReplacingPhraseOperand::new(self.kind, tokens)
    }

    pub fn text_words(&self) -> &[String] {
        &self.text_words
    }

    pub fn tokens(&self) -> &[TokenRef] {
        &self.tokens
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
fn prepare_for_matching(tokens: &[TokenRef]) -> Vec<Vec<TokenRef>> {
    let mut source = ListSource::new(tokens.iter().cloned().map(Data::Token));
    let mut seen = Vec::new();
    let mut words = Vec::new();
    while let Some(word) = next_text_word(&mut source, &mut seen).filter(|w| !w.is_empty()) {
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

fn next_text_word(library: &mut dyn Source, seen: &mut Vec<TokenRef>) -> Option<Vec<TokenRef>> {
    skip_to_non_blank_program_text(library, seen);
    non_blank_program_text(library, seen)
}

fn non_blank_program_text(library: &mut dyn Source, seen: &mut Vec<TokenRef>) -> Option<Vec<TokenRef>> {
    let mut text_word: Option<Vec<TokenRef>> = None;
    let mut building_dummy_operand = false;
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
        // A hyphen is no separator (ANSI X3.23-1985 IV-4, 4.2.1 "Separators"; Micro Focus,
        // "Separators" in its Language Reference), but after a number it comes as one, as in
        // `AB1234-NAME`. The text-word goes on if a word or a number follows at once. Not after a
        // literal, which GnuCOBOL takes for a part of a word, as in `'XX'-WS`: see `splits_word`.
        let after_word = text_word.as_ref().and_then(|w| w.last()).is_none_or(|b| b.has_any_tag(&[Tag::WORD, Tag::NUMBER]));
        if t.text() == "-" && !building_dummy_operand && after_word && word_goes_on(library) {
            seen.push(t.clone());
            text_word.get_or_insert_with(Vec::new).push(t);
            continue;
        }
        if t.has_tag(Tag::SEPARATOR) {
            if text_word.is_none() || building_dummy_operand {
                seen.push(t.clone());
                let word = text_word.get_or_insert_with(Vec::new);
                // A dummy operand ?
                if t.text() == ":" && !building_dummy_operand {
                    building_dummy_operand = true;
                    word.push(t);
                    continue;
                }
                // A separator completes the word.
                word.push(t);
                return text_word;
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

/// Whether a word or a number follows at once, after a hyphen.
fn word_goes_on(library: &mut dyn Source) -> bool {
    let Some(next) = library.next() else { return false };
    let goes_on = next.as_token().is_some_and(|t| is_program_text(t) && !is_blank(t) && t.has_any_tag(&[Tag::WORD, Tag::NUMBER]));
    library.unshift(next);
    goes_on
}

/// After a number the hyphen in a word, as in `LINE2-X`, is a separator, so the
/// text word ends before it.
fn rest_of_word(library: &mut dyn Source, seen: &mut Vec<TokenRef>, word: &mut Vec<TokenRef>) {
    let is_part = |d: &Option<Data>, accept: &dyn Fn(&TokenRef) -> bool| {
        matches!(d, Some(Data::Token(t)) if is_program_text(t) && !is_blank(t) && accept(t))
    };
    loop {
        let hyphen = library.next();
        let next = if is_part(&hyphen, &|t| t.text() == "-") { library.next() } else { None };
        let goes_on = is_part(&next, &|t| t.has_any_tag(&[Tag::WORD, Tag::NUMBER]));
        next.into_iter().for_each(|d| library.unshift(d));
        match hyphen {
            Some(Data::Token(t)) if goes_on => {
                seen.push(t.clone());
                word.push(t);
                word.extend(non_blank_program_text(library, seen).unwrap_or_default());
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
/// `LAND` (what `ReplaceLeading` gives its result).
fn joined_tags(tokens: &[TokenRef]) -> Vec<Tag> {
    let mut tags = Tags::of(&[Tag::PROGRAM_TEXT_AREA, Tag::LAND]);
    for t in tokens {
        tags = tags.union(t.tags());
    }
    tags.iter().collect()
}

// ---------------------------------------------------------------------------
// The phrases
// ---------------------------------------------------------------------------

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
            let word_tokens = next_text_word(library, &mut seen);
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
            new_tokens.extend(self.by.tokens().iter().cloned().map(Data::Token));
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
            let next = next_text_word(library, &mut seen);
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
                    new_tokens.push_back(Data::Token(Self::joined(&rep)));
                }
            }
            _ => {
                if !tail_tokens.is_empty() {
                    new_tokens.push_back(Data::Token(Self::joined(&tail_tokens)));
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
}

impl ReplacingPhrase for ReplaceTrailing {
    fn applied_to(&self, library: &mut dyn Source, new_tokens: &mut VecDeque<Data>) -> bool {
        if self.pattern.is_empty() {
            return false;
        }
        let mut seen: Vec<TokenRef> = Vec::new();
        if let Some(mut next) = next_text_word(library, &mut seen) {
            rest_of_word(library, &mut seen, &mut next);
            let text = text(Some(&next)).unwrap_or_default().to_uppercase();
            let nothing_left = len(&text) == self.pattern_length && self.replacement.is_none();
            let same = || self.codes.same_part(&self.replacing.word_tokens.concat(), &next, self.pattern_length, true);
            if text.ends_with(&self.pattern) && !(nothing_left && self.by.leaves_words()) && same() {
                let head = tokens::subtoken(&tokens::join(&next, &joined_tags(&next)), 0, len(&text) - self.pattern_length);
                match &self.replacement {
                    None => new_tokens.push_back(Data::Token(head)),
                    Some(replacement) => {
                        let mut parts = vec![head];
                        parts.extend(replacement.iter().cloned());
                        // (Java lost the tag for words here, and then could
                        // not recognise the result as one.)
                        new_tokens.push_back(Data::Token(tokens::join(&parts, &joined_tags(&parts))));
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
    state: std::cell::RefCell<RenamingState>,
}

impl RenameNames {
    pub fn new(how: Renaming, reserves: Box<dyn Fn(&str) -> bool>) -> RenameNames {
        let state = RenamingState { at_entry: true, ..Default::default() };
        RenameNames { how, reserves, state: std::cell::RefCell::new(state) }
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

    fn renamed(&self, word: &str) -> String {
        match &self.how {
            Renaming::Prefixing { prefix, suffix } => format!("{prefix}{word}{suffix}"),
            Renaming::Joining { word: joined, is_prefix: true, .. } => format!("{joined}-{word}"),
            Renaming::Joining { word: joined, is_prefix: false, .. } => format!("{word}-{joined}"),
        }
    }
}

impl ReplacingPhrase for RenameNames {
    fn applied_to(&self, library: &mut dyn Source, new_tokens: &mut VecDeque<Data>) -> bool {
        let mut seen: Vec<TokenRef> = Vec::new();
        skip_to_non_blank_program_text(library, &mut seen);
        let before = seen.len();
        let Some(word) = non_blank_program_text(library, &mut seen).filter(|w| !w.is_empty()) else {
            unshift_stack(library, &mut seen);
            return false;
        };
        let text = text(Some(&word)).unwrap_or_default();
        let is_period = text == "." && at_blank(library);
        if !self.renames(&text, is_period) {
            new_tokens.extend(seen.into_iter().map(Data::Token));
            return true;
        }
        let (first, last) = (&word[0], &word[word.len() - 1]);
        let renamed = Token::new(self.renamed(&text), first.start().clone(), last.end().clone(), &joined_tags(&word));
        new_tokens.extend(seen[..before].iter().cloned().map(Data::Token));
        new_tokens.push_back(Data::Token(renamed.as_replacing(first.replaced())));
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
