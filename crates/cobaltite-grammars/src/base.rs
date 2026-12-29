//! Hand written parts of the grammars: grammar behaviours and native rules
//! (`*BaseGrammar.java`).

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::data::{Data, Tag, TokenRef};
use cobaltite_core::decimal_comma::{CommaBetweenDigits, PictureEnd};
use cobaltite_core::grammar::dsl::{native, not_a_keyword, r};
use cobaltite_core::grammar::{Gid, GrammarBehavior, GrammarsBuilder, Visibility};
use cobaltite_core::parse::Parse;

use crate::words::CobolWords;

// ---------------------------------------------------------------------------
// Behaviours
// ---------------------------------------------------------------------------

/// `CobolPreprocessingBaseGrammar` (also used by the COBOL grammar, which
/// extends it).
pub struct CobolBehavior {
    pub namespace: &'static str,
}

impl GrammarBehavior for CobolBehavior {
    fn namespace(&self) -> &str {
        self.namespace
    }

    fn is_case_sensitive(&self) -> bool {
        false
    }

    fn can_be_skipped(&self, d: &Data, parse: Option<&Parse<'_>>) -> bool {
        let Data::Token(t) = d else { return false };
        if t.has_any_tag(&[Tag::WHITESPACE, Tag::END_OF_LINE]) {
            return true;
        }
        let text = t.text();
        if let Some(parse) = parse {
            if text == "," && parse.is_matching(&["function"]) {
                return false;
            }
        }
        text == "," || text == ";" || text.trim().is_empty()
    }
}

/// SQL, CICS and other case insensitive grammars with default skipping.
pub struct CaseInsensitive {
    pub namespace: &'static str,
}

impl GrammarBehavior for CaseInsensitive {
    fn namespace(&self) -> &str {
        self.namespace
    }

    fn is_case_sensitive(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// CobolPreprocessingBaseGrammar
// ---------------------------------------------------------------------------

fn is_cobol_word_part(t: &TokenRef) -> bool {
    if t.has_any_tag(&[Tag::WORD, Tag::NUMBER]) {
        return true;
    }
    t.has_tag(Tag::SEPARATOR) && (t.text() == "_" || t.text() == "-")
}

/// A part of a word in a copybook which REPLACING is meant to fill in. These
/// are not words of COBOL, but there is no doubt about what they are:
///
/// - `:TAG:-NAME` and `WS-:TAG:-NAME`;
/// - `==TAG==NAME`;
/// - `FLAG-(TAG)-OK`, and `(TAG)O` for the fields of a CICS map.
///
/// Once nothing is left to fill in ([`may_have_placeholders`]), `A-(B)-C` has two minus signs.
///
/// Gives its text, or nothing if there is no such part here; then nothing is
/// consumed either.
fn matches_placeholder(parse: &mut Parse<'_>, word: &str) -> Option<String> {
    let mut taken: Vec<Data> = Vec::new();
    let found = placeholder(parse, word, &mut taken);
    if found.is_none() {
        for d in taken.iter().rev() {
            parse.rewind_data(d);
        }
    }
    found
}

fn placeholder(parse: &mut Parse<'_>, word: &str, taken: &mut Vec<Data>) -> Option<String> {
    let opening = next_text(parse, taken)?;
    let closing = match opening.as_str() {
        ":" => ":",
        "=" if word.is_empty() => {
            (next_text(parse, taken)? == "=").then_some(())?;
            "=="
        }
        "(" if word.is_empty() || word.ends_with('-') && parse.has_placeholders() => ")",
        _ => return None,
    };
    let mut tag = String::new();
    loop {
        match parse.peek() {
            Some(Data::Token(t)) if t.has_tag(Tag::PROGRAM_TEXT_AREA) && is_cobol_word_part(&t) => {
                tag.push_str(t.text());
                taken.extend(parse.forward());
            }
            _ => break,
        }
    }
    if !tag.chars().any(|c| c.is_alphabetic()) {
        return None;
    }
    for c in closing.chars() {
        (next_text(parse, taken)? == c.to_string()).then_some(())?;
    }
    let after = match parse.peek() {
        Some(Data::Token(t)) if t.has_tag(Tag::PROGRAM_TEXT_AREA) => t.text().to_uppercase(),
        _ => String::new(),
    };
    let fits = match closing {
        ":" => true,
        "==" => after.starts_with(|c: char| c.is_alphanumeric()),
        _ if word.is_empty() => matches!(after.as_str(), "A" | "C" | "F" | "H" | "I" | "L" | "O" | "P" | "V"),
        _ => after == "-",
    };
    if !fits {
        return None;
    }
    let half = if closing == "==" { "==" } else { opening.as_str() };
    Some(format!("{half}{tag}{closing}"))
}

/// Whether `source`, a program which was not preprocessed, can have placeholders ([`Parse::with_placeholders`]): with the statement REPLACE, which
/// fills them in. In EXEC SQL the word is a function or a part of CREATE OR REPLACE. COPY REPLACING does so only in the library text, so a program
/// without REPLACE has none, and a copybook by itself can always have some.
pub fn may_have_placeholders(source: &[Data]) -> bool {
    let (mut in_sql, mut after_exec) = (false, false);
    for t in source.iter().filter_map(Data::as_token).filter(|t| t.has_tags(&[Tag::PROGRAM_TEXT_AREA, Tag::WORD])) {
        let is = |word: &str| t.text().eq_ignore_ascii_case(word);
        if !in_sql && is("REPLACE") {
            return true;
        }
        in_sql = if in_sql { !is("END-EXEC") } else { after_exec && is("SQL") };
        after_exec = is("EXEC") || is("EXECUTE");
    }
    false
}

fn next_text(parse: &mut Parse<'_>, taken: &mut Vec<Data>) -> Option<String> {
    let d = parse.forward()?;
    taken.push(d.clone());
    match &d {
        Data::Token(t) if t.has_tag(Tag::PROGRAM_TEXT_AREA) => Some(t.text().to_string()),
        _ => None,
    }
}

/// Whether the hyphen just read is that of `->`, as in `PTR->FIELD` (Fujitsu),
/// and not a part of the word before it.
fn starts_arrow(parse: &mut Parse<'_>, hyphen: &TokenRef) -> bool {
    if hyphen.text() != "-" {
        return false;
    }
    let Some(next) = parse.forward() else { return false };
    let arrow = matches!(&next, Data::Token(t) if t.text() == ">");
    parse.rewind_data(&next);
    arrow
}

fn matches_word(parse: &mut Parse<'_>, g: Gid, words: &CobolWords) -> bool {
    let extended = words.extended_in_copybooks && parse.is_matching(&["copybook"]);
    parse.skip_all(g);
    let mut word = String::new();
    // The first of the hyphens which end what was read, and the length of the word before them.
    let mut hyphens: Option<(Data, usize)> = None;
    // [MF] IDENTIFIERLEN has cut the word (crate::long_words): then a hyphen can be the last character which counts.
    let mut is_cut = false;
    loop {
        if let Some(placeholder) = matches_placeholder(parse, &word) {
            word.push_str(&placeholder);
            hyphens = None;
        }
        let Some(d) = parse.forward() else { break };
        let Data::Token(t) = &d else {
            parse.rewind_data(&d);
            break;
        };
        if t.has_tag(Tag::CUT_OFF) {
            (is_cut, hyphens) = (true, None);
        } else if t.has_tag(Tag::SKIPPED) {
            // Skip it.
        } else if extended && t.has_tag(Tag::PROGRAM_TEXT_AREA) && words.is_extended_part(t.text()) {
            word.push_str(t.text());
            hyphens = None;
        } else if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || !is_cobol_word_part(t) || starts_arrow(parse, t) {
            parse.rewind_data(&d);
            break;
        } else {
            if t.text() != "-" {
                hyphens = None;
            } else if hyphens.is_none() {
                hyphens = Some((d.clone(), word.len()));
            }
            word.push_str(t.text());
        }
    }
    // A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68): hyphens which the
    // separation of tokens left as separators after it are the next thing, as the minus sign of
    // C- 2 and A1- 2 (`word` of cobaltite_core::sources::separation; T0480).
    if let Some((first, length)) = hyphens.filter(|(_, length)| *length > 0) {
        parse.rewind_data(&first);
        word.truncate(length);
    }
    let checked = if is_cut { word.trim_end_matches('-') } else { &word };
    !word.is_empty() && words.accepts(checked)
}

/// The statements of the text manipulation stage which have literals: COPY and REPLACE. Where the
/// period is their decimal point, the reading before the parse tells (crate::decimal_comma, T0462).
const COPY_OR_REPLACE: [&str; 2] = ["copyStatement", "replaceStatement"];

/// Rules of `CobolPreprocessingBaseGrammar`: `word` (private, the keyword
/// parser) and `cobolWord`.
pub fn define_cobol_preprocessing_base(b: &mut GrammarsBuilder, g: Gid, words: &Arc<CobolWords>) {
    let w = words.clone();
    b.rule(
        g,
        "word",
        "word",
        Visibility::Private,
        true,
        native("cobol-pp:word", move |parse, g| {
            parse.skip_all(g);
            matches_word(parse, g, &w)
        }),
    );
    b.simple_rule(g, "cobolWord", not_a_keyword(r("word")));
    b.keyword_rule(g, "word");
    // Whether there is a space, the end of a line or text which is no program text (as the
    // skipped quote of a continued literal) before what comes next. Here, not in CobolBase, as
    // the parts of a continued literal need it (`str`, T0321).
    b.rule(
        g,
        "spaced",
        "spaced",
        Visibility::Private,
        true,
        native("spaced", |parse, g| {
            let next = parse.peek();
            next.is_some_and(|d| !parse.grammars.is_program_text(g, &d) || parse.grammars.behavior(g).can_be_skipped(&d, Some(parse)))
        }),
    );
    // Whether DECIMAL-POINT IS COMMA is in force at what comes next, or is known not to be
    // (crate::decimal_comma); neither where it is not known, as in a copybook parsed by itself.
    // In COPY and REPLACE statements and compiler directives it is the period (T0462), which the
    // reading tells, and the preprocessor, which parses these statements by themselves.
    b.rule(g, "commaIsDecimalPoint", "commaIsDecimalPoint", Visibility::Private, true, native("commaIsDecimalPoint", |parse, _g| parse.decimal_point_is_comma() == Some(true)));
    b.rule(g, "periodIsDecimalPoint", "periodIsDecimalPoint", Visibility::Private, true, native("periodIsDecimalPoint", |parse, _g| parse.decimal_point_is_comma() == Some(false)));
    // Whether this is in a COPY or REPLACE statement, whose literals GnuCOBOL takes as text (see
    // unsigned_decimal of CobolPreprocessing.kg).
    b.rule(g, "inCopyOrReplace", "inCopyOrReplace", Visibility::Private, true, native("inCopyOrReplace", |parse, _g| parse.innermost(&COPY_OR_REPLACE).is_some()));
    // Whether a sign with digits right after it starts a literal right after a name, by the dialect
    // (crate::decimal_comma::decimal_comma_of, T0462).
    b.rule(g, "signStartsLiteral", "signStartsLiteral", Visibility::Private, true, native("signStartsLiteral", |parse, _g| parse.sign_starts_literal()));
    // Whether a comma right between two digits, as in 1,2, separates them here, by the dialect
    // (crate::decimal_comma::decimal_comma_of).
    b.rule(
        g,
        "commaSeparatesDigits",
        "commaSeparatesDigits",
        Visibility::Private,
        true,
        native("commaSeparatesDigits", |parse, _g| match parse.comma_between_digits() {
            Some(CommaBetweenDigits::Separates) => true,
            Some(CommaBetweenDigits::SeparatesSubscripts) => {
                parse.innermost(&["argument", "subscript", "arg", "nested", "referenceModifier"]) == Some("subscript")
            }
            _ => false,
        }),
    );
}

// ---------------------------------------------------------------------------
// CobolBaseGrammar
// ---------------------------------------------------------------------------

fn is_level_number(text: &str) -> bool {
    let len = text.chars().count();
    if len == 0 || len > 2 {
        return false;
    }
    // Note: the Java version checks the first character twice.
    let c = text.chars().next().unwrap();
    if !c.is_ascii_digit() {
        return false;
    }
    match text.parse::<i32>() {
        Ok(v) => (v > 0 && v <= 49) || v == 77,
        Err(_) => false,
    }
}

const END_OF_COMMENT_ENTRY_MARKERS: &[&str] = &[
    "PROGRAM-ID",
    "AUTHOR",
    "INSTALLATION",
    "DATE-WRITTEN",
    "DATE-COMPILED",
    "DATE-MODIFIED",
    "REMARKS",
    "SECURITY",
    "ENVIRONMENT",
    "DATA",
    "PROCEDURE",
];

/// Rules of `SQLBaseGrammar`: `doubleQuoted`, a token in double quotation marks, which is a
/// string of COBOL and a delimited identifier of SQL and PL/SQL (PL/SQL Language Reference 23,
/// ch. 2, "Quoted User-Defined Identifiers"). The tokens of the two kinds of quotation marks
/// both have `Tag::STRING`, so the grammar tells them apart by their first character.
pub fn define_sql_base(b: &mut GrammarsBuilder, g: Gid) {
    b.simple_rule(
        g,
        "doubleQuoted",
        native("doubleQuoted", |parse, g| {
            parse.skip_all(g);
            match parse.forward() {
                Some(Data::Token(t)) => t.has_tag(Tag::STRING) && t.text().starts_with('"'),
                _ => false,
            }
        }),
    );
}

/// Whether a token behind a picture is a space. GnuCOBOL takes the ideographic space for a symbol there, which it then refuses
/// (measured with cobc 3.2): of a token with both kinds the first character decides.
fn is_blank_behind_picture(text: &str, end: PictureEnd) -> bool {
    text.trim().is_empty() && !(end == PictureEnd::TwoCommas && text.starts_with('\u{3000}'))
}

/// Whether the next text is a period with a blank behind it, which is not read here.
fn is_period_next(parse: &mut Parse<'_>, g: Gid) -> bool {
    let is_blank = |parse: &Parse<'_>, d: &Data| {
        !parse.grammars.is_program_text(g, d) || d.as_token().is_some_and(|t| t.has_tag(Tag::SKIPPED) || t.text().trim().is_empty())
    };
    parse.bookmark();
    let mut next = parse.forward();
    while next.as_ref().is_some_and(|d| is_blank(parse, d)) {
        next = parse.forward();
    }
    let is_period = next.as_ref().and_then(Data::as_token).is_some_and(|t| t.text() == ".");
    let behind = if is_period { parse.forward() } else { None };
    let is_it = is_period && behind.as_ref().is_none_or(|d| is_blank(parse, d));
    parse.rewind();
    is_it
}

/// Rules of `CobolBaseGrammar`: `pictureString`, `levelNumber` and
/// `commentEntry`. `exponent` and `inList` are not from there.
pub fn define_cobol_base(b: &mut GrammarsBuilder, g: Gid) {
    // Whether a minus sign comes right after the closing quote of a literal without a prefix, or
    // with N or NC, the national prefixes: GnuCOBOL concatenates there (concatenatedLiteral of
    // Cobol.kg, T0462). The prefix is a separate token right before the opening quote, one of
    // those of CobolPreprocessing.kg; another word there, as in VALUE'A'-'B' or DISPLAY'A'-'B',
    // which cobc 3.2 concatenates (measured 2026-12-25; T0480), is no prefix.
    b.rule(
        g,
        "minusAfterPlainQuote",
        "minusAfterPlainQuote",
        Visibility::Private,
        true,
        native("minusAfterPlainQuote", |parse, _g| {
            const OTHER_PREFIXES: [&str; 11] = ["B", "BX", "C", "G", "H", "ND", "NX", "U", "UX", "X", "Z"];
            let minus = parse.peek().is_some_and(|d| d.as_token().is_some_and(|t| t.text() == "-"));
            let closed = parse.last_token().is_some_and(|t| t.has_tag(Tag::STRING));
            let prefixed = parse.token_before_last().is_some_and(|t| OTHER_PREFIXES.iter().any(|p| t.text().eq_ignore_ascii_case(p)));
            minus && closed && !prefixed
        }),
    );
    // Whether a left parenthesis comes right before what comes next, as before the relational
    // operator of A (= 'X' OR > 'Y') (spaceBeforeRelation of Cobol.kg, T0480).
    b.rule(
        g,
        "afterLeftParenthesis",
        "afterLeftParenthesis",
        Visibility::Private,
        true,
        native("afterLeftParenthesis", |parse, _g| parse.last_token().is_some_and(|t| t.text() == "(")),
    );
    b.simple_rule(
        g,
        "pictureString",
        // A comma or a period with a blank behind it is a separator and ends the string: "PICTURE character-strings are delimited only by
        // the separators space, comma, semicolon, or period" (HRLHLHCLANU904; Enterprise COBOL 6.4 Language Reference, pp. 50 and
        // 794; design/data-descriptions.md, "Where a PICTURE ends"). For GnuCOBOL as measured with cobc 3.2
        // (design/probes/comma-after-picture/cobc-3.2.txt).
        native("pictureString", |parse, g| {
            parse.skip_all(g);
            let end = parse.picture_end();
            let mut semicolon = false;
            let mut picture: Vec<Data> = Vec::new();
            loop {
                let Some(d) = parse.forward() else { break };
                let Data::Token(t) = &d else { break };
                if t.has_tag(Tag::SKIPPED) {
                    continue;
                }
                if !parse.grammars.is_program_text(g, &d) {
                    parse.rewind_data(&d);
                    break;
                }
                let text = t.text();
                if text == ";" || is_blank_behind_picture(text, end) {
                    semicolon = text == ";";
                    parse.rewind_data(&d);
                    break;
                }
                picture.push(d.clone());
            }
            if picture.is_empty() {
                return false;
            }
            let ends_with = |picture: &[Data], symbol: &str| picture.last().and_then(Data::as_token).is_some_and(|t| t.text() == symbol);
            let is_separator = ends_with(&picture, ",") || ends_with(&picture, ".");
            // How many commas can go, and whether a period can.
            let (commas, period) = match (end, semicolon) {
                (PictureEnd::TwoCommas, false) => (2, true),
                (PictureEnd::TwoCommas, true) => (1, ends_with(&picture, ".")),
                (_, true) => (0, false),
                (PictureEnd::BeforePeriod, false) if is_separator && is_period_next(parse, g) => (0, false),
                (_, false) => (1, ends_with(&picture, ".")),
            };
            let mut give_back = |symbol: &str| {
                let is_last = ends_with(&picture, symbol);
                if let Some(last) = is_last.then(|| picture.pop()).flatten() {
                    parse.rewind_data(&last);
                }
                is_last
            };
            // With a period at the end nothing before it goes.
            if !(period && give_back(".")) {
                let taken = (0..commas).take_while(|_| give_back(",")).count();
                if period && taken > 0 {
                    give_back(".");
                }
            }
            true
        }),
    );
    b.simple_rule(
        g,
        "levelNumber",
        native("levelNumber", |parse, g| {
            parse.skip_all(g);
            // A level-number is a character-string too, so a separator ends it: in 05E, 05-A or
            // 05_A a word goes on right after the digits, and the whole is one character-string,
            // which is no level-number. ISO 1989:1985 4.2.1 (p. IV-4); [MF] Character-strings
            // HRLHLHCLANU905, Separators HRLHLHCLANU904; cobc 3.2 takes 05E for a word.
            match parse.forward() {
                Some(Data::Token(t)) if t.has_tag(Tag::NUMBER) && is_level_number(t.text()) => !matches!(
                    parse.peek(),
                    Some(Data::Token(next)) if next.has_tag(Tag::PROGRAM_TEXT_AREA) && is_cobol_word_part(&next)
                ),
                _ => false,
            }
        }),
    );
    // The exponent of a floating point literal. Not in the grammar because
    // E-3 looks like a word there.
    b.rule(
        g,
        "exponent",
        "exponent",
        Visibility::Private,
        true,
        native("exponent", |parse, _g| {
            let mut text = String::new();
            while let Some(d) = parse.forward() {
                match &d {
                    Data::Token(t)
                        if t.has_tag(Tag::PROGRAM_TEXT_AREA)
                            && (is_cobol_word_part(t) || (t.text() == "+" && text.eq_ignore_ascii_case("E"))) =>
                    {
                        text.push_str(t.text())
                    }
                    _ => {
                        parse.rewind_data(&d);
                        break;
                    }
                }
            }
            let Some(digits) = text.strip_prefix(['E', 'e']) else { return false };
            let digits = digits.strip_prefix(['+', '-']).unwrap_or(digits);
            !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
        }),
    );
    // Whether a statement comes next which the program itself defines. See `invokedAs`
    // in the grammar.
    b.rule(
        g,
        "atDefinedStatement",
        "atDefinedStatement",
        Visibility::Private,
        true,
        native("atDefinedStatement", |parse, g| parse.at_defined_statement(g)),
    );
    // Whether what comes next is in a list of arguments or subscripts, and not in
    // parentheses within one.
    b.rule(
        g,
        "inList",
        "inList",
        Visibility::Private,
        true,
        native("inList", |parse, _g| {
            let within = parse.innermost(&["argument", "subscript", "arg", "nested", "referenceModifier"]);
            matches!(within, Some("argument" | "subscript" | "arg"))
        }),
    );
    // Whether TITLE is a keyword of the DISPLAY this is in, as it is for cobc 3.2. The
    // grammar takes TITLE by its text for a name, so the scope is not asked otherwise.
    b.rule(
        g,
        "titleOfDisplay",
        "titleOfDisplay",
        Visibility::Private,
        true,
        native("titleOfDisplay", |parse, _g| parse.is_keyword_of("displayStatement", "TITLE")),
    );
    b.simple_rule(
        g,
        "commentEntry",
        native("commentEntry", |parse, _g| {
            let Some(Data::Token(peek)) = parse.peek() else { return false };
            let free = peek.has_tag(Tag::FREE);
            let fixed_or_variable = !free; // VARIABLE or FIXED (the default)
            let mut saw_something = false;
            loop {
                let d = parse.forward();
                let Some(data) = &d else { return saw_something };
                // A listing directive such as SKIP1 may be in the middle.
                let Data::Token(token) = data else { continue };
                if free && token.has_tag(Tag::END_OF_LINE) {
                    parse.rewind_data(d.as_ref().unwrap());
                    return saw_something;
                }
                if !token.has_tag(Tag::PROGRAM_TEXT_AREA) || token.has_tag(Tag::COMMENT) {
                    continue;
                }
                let text = token.text().to_uppercase();
                if text.trim().is_empty() {
                    continue;
                }
                if fixed_or_variable
                    && token.start().column() < 11
                    && END_OF_COMMENT_ENTRY_MARKERS.contains(&text.as_str())
                {
                    parse.rewind_data(d.as_ref().unwrap());
                    return saw_something;
                }
                saw_something = true;
            }
        }),
    );
    // A comment entry after the program name (HRLHLHPDFX02 of Enterprise Developer 11.0): to the
    // end of the line in free format, and in fixed or variable format to a word in area A. Free
    // format has no area A, so there it also ends before a word which starts another paragraph
    // or division, as `PROGRAM-ID. P. DATA DIVISION.` on one line. It is only there when the
    // program name is followed by something else than a period, the words of the attributes of
    // the program or such a word, so that it does not take a period, `IS INITIAL` or what comes
    // next for a comment.
    b.simple_rule(
        g,
        "programIdComment",
        native("programIdComment", |parse, _g| {
            let Some(Data::Token(peek)) = parse.peek() else { return false };
            let free = peek.has_tag(Tag::FREE);
            let fixed_or_variable = !free;
            loop {
                let Some(d) = parse.peek() else { return false };
                let Data::Token(token) = &d else {
                    parse.skip();
                    continue;
                };
                if free && token.has_tag(Tag::END_OF_LINE) {
                    return false;
                }
                let text = token.text().to_uppercase();
                if !token.has_tag(Tag::PROGRAM_TEXT_AREA) || token.has_tag(Tag::COMMENT) || text.trim().is_empty() {
                    parse.skip();
                    continue;
                }
                break;
            }
            let mut first = true;
            let mut saw_something = false;
            loop {
                let d = parse.forward();
                let Some(data) = &d else { return saw_something };
                let Data::Token(token) = data else { continue };
                if free && token.has_tag(Tag::END_OF_LINE) {
                    parse.rewind_data(data);
                    return saw_something;
                }
                if !token.has_tag(Tag::PROGRAM_TEXT_AREA) || token.has_tag(Tag::COMMENT) {
                    continue;
                }
                let text = token.text().to_uppercase();
                if text.trim().is_empty() {
                    continue;
                }
                let area_a = fixed_or_variable && token.start().column() <= 11;
                let next_part = free && (END_OF_COMMENT_ENTRY_MARKERS.contains(&text.as_str()) || matches!(text.as_str(), "ID" | "IDENTIFICATION"));
                if first {
                    let attribute = matches!(text.as_str(), "." | "IS" | "AS" | "COMMON" | "INITIAL" | "RECURSIVE" | "PROGRAM" | "RESIDENT");
                    let statement = matches!(text.as_str(), "END" | "OPTIONS" | "REPLACE" | "COPY");
                    if area_a || attribute || next_part || (free && statement) {
                        return false;
                    }
                    first = false;
                } else if area_a || next_part {
                    parse.rewind_data(data);
                    return saw_something;
                }
                saw_something = true;
            }
        }),
    );
    // Where a procedure division without its header can be (HRLHLHPDF601): only if no division
    // comes before it, so at the start of the source or after END PROGRAM of the program before
    // it; takes nothing. A copybook is no program: its statements are copybookHoldingBehaviour.
    b.simple_rule(
        g,
        "procedureWithoutHeader",
        native("procedureWithoutHeader", |parse, _g| {
            if parse.is_matching(&["copybook"]) {
                return false;
            }
            let words = parse.last_program_words();
            let is = |w: &Rc<str>, text: &str| w.eq_ignore_ascii_case(text);
            match words.as_slice() {
                [] => true,
                [.., end, program, period] if is(end, "END") && is(program, "PROGRAM") && is(period, ".") => true,
                [.., end, program, _, period] => is(end, "END") && is(program, "PROGRAM") && is(period, "."),
                _ => false,
            }
        }),
    );
    // The text of NOTE (OS/VS COBOL, HRLHLHPDFA05): up to the separator period.
    b.simple_rule(g, "noteText", native("noteText", |parse, _g| skip_note(parse, false)));
    // NOTE as the first sentence of a paragraph makes all of it a comment: up to what is
    // in area A, which starts the next paragraph or section. In free format there is no
    // area A, so it ends at the period.
    b.simple_rule(g, "paragraphNote", native("paragraphNote", |parse, _g| skip_note(parse, true)));
}

/// Takes what is commented out by NOTE, see `noteText` and `paragraphNote`.
fn skip_note(parse: &mut Parse, paragraph: bool) -> bool {
    let mut saw_something = false;
    loop {
        let Some(d) = parse.forward() else { return saw_something };
        let Data::Token(token) = &d else { continue };
        if !token.has_tag(Tag::PROGRAM_TEXT_AREA) || token.has_tag(Tag::COMMENT) || token.text().trim().is_empty() {
            continue;
        }
        let area_a = !token.has_tag(Tag::FREE) && token.start().column() <= 11;
        let ends = if paragraph && !token.has_tag(Tag::FREE) { area_a } else { token.text() == "." };
        if ends {
            parse.rewind_data(&d);
            return saw_something;
        }
        saw_something = true;
    }
}
