//! Hand written parts of the grammars: grammar behaviours and native rules
//! (`*BaseGrammar.java`).

use std::rc::Rc;

use koopa_core::data::{Data, Tag, TokenRef};
use koopa_core::grammar::dsl::{native, not_a_keyword, r};
use koopa_core::grammar::{Gid, GrammarBehavior, GrammarsBuilder, Visibility};
use koopa_core::parse::Parse;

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

fn matches_word(parse: &mut Parse<'_>, g: Gid, words: &CobolWords) -> bool {
    let extended = words.extended_in_copybooks && parse.is_matching(&["copybook"]);
    parse.skip_all(g);
    let mut word = String::new();
    loop {
        let Some(d) = parse.forward() else { break };
        let Data::Token(t) = &d else {
            parse.rewind_data(&d);
            break;
        };
        if t.has_tag(Tag::SKIPPED) {
            // Skip it.
        } else if extended && t.has_tag(Tag::PROGRAM_TEXT_AREA) && words.is_extended_part(t.text()) {
            word.push_str(t.text());
        } else if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || !is_cobol_word_part(t) {
            parse.rewind_data(&d);
            break;
        } else {
            word.push_str(t.text());
        }
    }
    !word.is_empty() && words.accepts(&word)
}

/// Rules of `CobolPreprocessingBaseGrammar`: `word` (private, the keyword
/// parser) and `cobolWord`.
pub fn define_cobol_preprocessing_base(b: &mut GrammarsBuilder, g: Gid, words: &Rc<CobolWords>) {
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
    "SECURITY",
    "ENVIRONMENT",
    "DATA",
    "PROCEDURE",
];

/// Rules of `CobolBaseGrammar`: `pictureString`, `levelNumber` and
/// `commentEntry`.
pub fn define_cobol_base(b: &mut GrammarsBuilder, g: Gid) {
    b.simple_rule(
        g,
        "pictureString",
        native("pictureString", |parse, g| {
            parse.skip_all(g);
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
                if text == ";" || text.trim().is_empty() {
                    parse.rewind_data(&d);
                    break;
                }
                picture.push(d.clone());
            }
            let Some(last) = picture.last() else { return false };
            if last.as_token().map(|t| t.text() == ".").unwrap_or(false) {
                let last = last.clone();
                parse.rewind_data(&last);
            }
            true
        }),
    );
    b.simple_rule(
        g,
        "levelNumber",
        native("levelNumber", |parse, g| {
            parse.skip_all(g);
            match parse.forward() {
                Some(Data::Token(t)) => t.has_tag(Tag::NUMBER) && is_level_number(t.text()),
                _ => false,
            }
        }),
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
                let Some(Data::Token(token)) = &d else { return saw_something };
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
                    && token.start().position_in_line < 11
                    && END_OF_COMMENT_ENTRY_MARKERS.contains(&text.as_str())
                {
                    parse.rewind_data(d.as_ref().unwrap());
                    return saw_something;
                }
                saw_something = true;
            }
        }),
    );
}
