//! One form for texts and questions: words in small letters, each Chinese or Japanese character a word of its own.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

/// Characters which are written without spaces between words.
fn stands_alone(c: char) -> bool {
    matches!(u32::from(c),
        0x3005..=0x3007 | 0x3040..=0x30FF | 0x31F0..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF)
        && c.is_alphanumeric()
}

/// Belongs to the character before it: ｶﾞ is ガ.
fn joins(c: char) -> bool {
    matches!(c, '\u{FF9E}' | '\u{FF9F}') || !c.is_ascii() && canonical_combining_class(c) != 0
}

/// Gives each word with its first byte in the text.
pub fn each(text: &str, mut found: impl FnMut(&str, usize)) {
    let (mut word, mut from) = (String::new(), 0);
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let mut take = |c: char| {
            if stands_alone(c) {
                if !word.is_empty() {
                    found(&word, from);
                    word.clear();
                }
                found(c.encode_utf8(&mut [0; 4]), at);
            } else if c.is_alphanumeric() {
                if word.is_empty() {
                    from = at;
                }
                word.push(c);
            } else if !word.is_empty() {
                found(&word, from);
                word.clear();
            }
        };
        let marked = chars.peek().is_some_and(|(_, next)| joins(*next));
        if c.is_ascii() && !marked {
            take(c.to_ascii_lowercase());
            continue;
        }
        let mut whole = String::from(c);
        while let Some((_, mark)) = chars.next_if(|(_, next)| joins(*next)) {
            whole.push(mark);
        }
        whole
            .nfkc()
            .flat_map(char::to_lowercase)
            .for_each(&mut take);
    }
    if !word.is_empty() {
        found(&word, from);
    }
}

/// The text as the index takes it.
pub fn one_form(text: &str) -> String {
    let mut form = String::with_capacity(text.len() + text.len() / 4);
    each(text, |word, _| {
        if !form.is_empty() {
            form.push(' ');
        }
        form.push_str(word);
    });
    form
}

/// One word of a question, as it was given: `WORKING-STORAGE` and `编译` are several which stand together.
#[derive(Debug, PartialEq)]
pub struct Term {
    pub given: String,
    words: Vec<String>,
    /// Its last word is in letters: longer words which begin with it are found too.
    begins: bool,
}

impl Term {
    /// For FTS5. Quoted, so nothing in it is an operator.
    pub fn quoted(&self) -> String {
        format!("{}{}", self.whole(), if self.begins { "*" } else { "" })
    }

    /// The same for whole words only.
    pub fn whole(&self) -> String {
        format!("\"{}\"", self.words.join(" "))
    }

    /// As the screens mark it.
    pub fn shown(&self) -> String {
        let form: String = self.given.nfkc().flat_map(char::to_lowercase).collect();
        form.trim_matches(['*', '"']).to_owned()
    }

    /// The first byte of each place where a line has it. `line`: its words with their places.
    fn places<'l>(&'l self, line: &'l [(String, usize)]) -> impl Iterator<Item = usize> + 'l {
        let last = self.words.len() - 1;
        line.windows(self.words.len()).filter_map(move |some| {
            let same = some.iter().zip(&self.words).enumerate();
            let same = same.into_iter().all(|(n, ((have, _), want))| {
                have == want || n == last && self.begins && have.starts_with(want.as_str())
            });
            same.then(|| some[0].1)
        })
    }
}

/// The parts of a question; none when it has only signs.
pub fn terms(question: &str) -> Vec<Term> {
    let mut found: Vec<Term> = Vec::new();
    for given in question.split_whitespace() {
        let mut words = Vec::new();
        each(given, |word, _| words.push(word.to_owned()));
        let last = words.last().and_then(|w| w.chars().next());
        let begins = last.is_some_and(|c| !stands_alone(c));
        let term = Term {
            given: given.to_owned(),
            words,
            begins,
        };
        if !term.words.is_empty() && !found.iter().any(|t| t.quoted() == term.quoted()) {
            found.push(term);
        }
    }
    found
}

/// All terms, standing together.
pub fn phrase(terms: &[Term]) -> String {
    let words: Vec<_> = terms.iter().map(|t| t.words.join(" ")).collect();
    let begins = terms.last().is_some_and(|t| t.begins);
    format!("\"{}\"{}", words.join(" "), if begins { "*" } else { "" })
}

/// `ja` with kana, `zh` with Chinese characters only, else `en`.
pub fn language(question: &str) -> &'static str {
    let mut found = "en";
    for c in question.nfkc() {
        match u32::from(c) {
            0x3040..=0x30FF => return "ja",
            _ if stands_alone(c) => found = "zh",
            _ => {}
        }
    }
    found
}

/// The best line of these for a question: its number among them, and at most `most` characters around the first word.
pub fn best_line<'t>(
    lines: impl Iterator<Item = &'t str> + Clone,
    terms: &[Term],
    most: usize,
) -> Option<(usize, String)> {
    let first = lines.clone().position(|l| !l.trim().is_empty())?;
    let begin = lines.clone().nth(first).filter(|l| l.starts_with('#'));
    // A heading is shown already: it is taken only when nothing below it has a word of the question.
    let below = first + 1;
    if begin.is_some()
        && let Some((number, line)) = line_with(lines.clone().skip(below), terms, most)
    {
        return Some((below + number, line));
    }
    line_with(lines.clone(), terms, most).or_else(|| {
        let line = lines.clone().nth(first)?;
        Some((first, around(line, 0, most)))
    })
}

fn line_with<'t>(
    lines: impl Iterator<Item = &'t str>,
    terms: &[Term],
    most: usize,
) -> Option<(usize, String)> {
    let mut best: Option<(usize, usize, &str, usize)> = None;
    for (number, line) in lines.enumerate() {
        let mut words = Vec::new();
        each(line, |word, at| words.push((word.to_owned(), at)));
        let places: Vec<_> = terms
            .iter()
            .filter_map(|t| t.places(&words).next())
            .collect();
        if let Some(at) = places.iter().min()
            && best.is_none_or(|(count, ..)| places.len() > count)
        {
            best = Some((places.len(), number, line, *at));
        }
        if best.is_some_and(|(count, ..)| count == terms.len()) {
            break;
        }
    }
    best.map(|(_, number, line, at)| (number, around(line, at, most)))
}

/// At most `most` characters of a line, with the one at `at` in the first third.
pub fn around(line: &str, at: usize, most: usize) -> String {
    let start = line.len() - line.trim_start().len();
    let (line, at) = (line.trim(), at.saturating_sub(start));
    let count = line.chars().count();
    if count <= most {
        return line.to_owned();
    }
    let before = line[..at.min(line.len())].chars().count();
    let from = before.saturating_sub(most / 3).min(count - most);
    let mut shown: String = line.chars().skip(from).take(most).collect();
    if from > 0 {
        shown = format!("…{}", shown.chars().skip(1).collect::<String>());
    }
    if from + most < count {
        shown.pop();
        shown.push('…');
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_and_questions_have_one_form() {
        for (text, form) in [
            ("LOCK MODE", "lock mode"),
            ("LOCK_MODE.", "lock mode"),
            ("增量编译的cache目录", "增 量 编 译 的 cache 目 录"),
            ("ＣＯＢＯＬ程序", "cobol 程 序"),
            ("ﾌｧｲﾙ ﾊﾞｲﾄ", "フ ァ イ ル バ イ ト"),
            ("ファイル・データ", "フ ァ イ ル デ ー タ"),
            ("時々", "時 々"),
            ("e\u{301}t\u{e9}", "été"),
            ("a㈱b", "a 株 b"),
            ("—、。\"*-", ""),
        ] {
            assert_eq!(one_form(text), form, "{text}");
        }
    }

    #[test]
    fn nothing_in_a_question_is_an_operator() {
        let quoted = |q: &str| terms(q).iter().map(Term::quoted).collect::<Vec<_>>();
        assert_eq!(quoted("SELEC*"), ["\"selec\"*"]);
        assert_eq!(quoted("SELEC"), ["\"selec\"*"]);
        assert_eq!(phrase(&terms("LOCK MODE")), "\"lock mode\"*");
        assert_eq!(quoted("编译*"), ["\"编 译\""]);
        assert_eq!(
            quoted("a NEAR(b) OR -c \"d e\" title:f"),
            [
                "\"a\"*",
                "\"near b\"*",
                "\"or\"*",
                "\"c\"*",
                "\"d\"*",
                "\"e\"*",
                "\"title f\"*"
            ]
        );
        assert_eq!(quoted("a A a"), ["\"a\"*"]);
        assert!(quoted("\" * - ( ) ^ :").is_empty());
        assert_eq!(
            ["ファイル", "编译", "画面 SELECT", "LOCK", "ﾌｧ"].map(language),
            ["ja", "zh", "zh", "en", "ja"]
        );
    }

    #[test]
    fn the_line_with_the_words_is_shown() {
        let long = format!("{}编译缓存{}", "前".repeat(300), "后".repeat(300));
        let lines = ["", "nothing", "only 编译", &long];
        let (number, shown) = best_line(lines.into_iter(), &terms("缓存 编译"), 160).unwrap();
        assert_eq!((number, shown.chars().count()), (3, 160));
        assert!(shown.contains("编译缓存") && shown.starts_with('…') && shown.ends_with('…'));
        assert_eq!(
            best_line(lines.into_iter(), &terms("none"), 160).unwrap(),
            (1, "nothing".into())
        );
        assert_eq!(
            best_line(
                ["## 编译", "", "a", "the 编译"].into_iter(),
                &terms("编译"),
                160
            )
            .unwrap(),
            (3, "the 编译".into())
        );
        assert_eq!(
            best_line(["## 编译", "a"].into_iter(), &terms("编译"), 160).unwrap(),
            (0, "## 编译".into())
        );
        assert!(best_line(["", " "].into_iter(), &terms("a"), 160).is_none());
        // At the ends of a line nothing is lost, and full-width signs before the word do not move it.
        assert_eq!(around("abcdef", 5, 4), "…def");
        assert_eq!(around("abcdef", 0, 4), "abc…");
        assert_eq!(around("  （全角）ＡＢ", 2, 100), "（全角）ＡＢ");
    }
}
