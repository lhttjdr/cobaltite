//! The constants of level 78 in the lines of a source, for `$IF` of Micro Focus (HRLHLHCOMP0N): conditional compilation is
//! done line by line, before the program is parsed, so they are found here by their words.

use super::conditional_values::is_name;

/// A constant of level 78 as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constant {
    pub name: String,
    /// The words after VALUE; none where it has another form.
    pub value: Option<Vec<String>>,
    /// Whether REPLACING or REPLACE may give it another name or value than it has here.
    pub may_change: bool,
}

/// What the words of a program are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Within {
    #[default]
    Other,
    /// A description of level 78.
    Constant,
    Copy,
    Replace,
}

#[derive(Debug, Default)]
pub struct Level78 {
    within: Within,
    /// Whether the next word starts a sentence.
    starts: bool,
    /// Those of the description of level 78 so far, without the level.
    words: Vec<String>,
    /// Between the `==` of COPY or REPLACE.
    in_pseudo_text: bool,
    /// After COPY with REPLACING, until a line which is in no copybook.
    copy_replaces: bool,
    /// After REPLACE, until REPLACE OFF.
    replaces: bool,
}

impl Level78 {
    pub fn new() -> Level78 {
        Level78 { starts: true, ..Level78::default() }
    }

    /// Reads the program text of a line, and gives the constants which end in it.
    pub fn line(&mut self, text: &[char], in_copybook: bool) -> Vec<Constant> {
        if !in_copybook && self.within != Within::Copy {
            self.copy_replaces = false;
        }
        let mut found = Vec::new();
        for word in words(text) {
            if word == "==" && matches!(self.within, Within::Copy | Within::Replace) {
                self.in_pseudo_text = !self.in_pseudo_text;
                continue;
            }
            if self.in_pseudo_text {
                continue;
            }
            if word == "." {
                if self.within == Within::Constant {
                    found.extend(self.constant(in_copybook));
                }
                self.within = Within::Other;
                self.starts = true;
                continue;
            }
            let starts = std::mem::take(&mut self.starts);
            match (self.within, word.as_str()) {
                (Within::Other, "78") if starts => {
                    self.within = Within::Constant;
                    self.words.clear();
                }
                (Within::Other, "REPLACE") if starts => {
                    self.within = Within::Replace;
                    self.replaces = true;
                }
                (Within::Replace, "OFF") => self.replaces = false,
                (Within::Other | Within::Constant, "COPY") => self.within = Within::Copy,
                (Within::Copy, "REPLACING") => self.copy_replaces = true,
                (Within::Constant, _) => self.words.push(word),
                _ => {}
            }
        }
        found
    }

    fn constant(&self, in_copybook: bool) -> Option<Constant> {
        let mut words = self.words.iter();
        let name = words.next()?.clone();
        let mut rest: Vec<String> = words.cloned().collect();
        let has_value = matches!(rest.first().map(String::as_str), Some("VALUE" | "VALUES"));
        if has_value {
            rest.remove(0);
            if rest.first().is_some_and(|w| w == "IS") {
                rest.remove(0);
            }
        }
        // A name such as `:TAG:-MAX` is another one after REPLACING.
        let may_change = self.replaces || self.copy_replaces && in_copybook || !is_name(&name);
        Some(Constant { name, value: Some(rest).filter(|r| has_value && !r.is_empty()), may_change })
    }
}

/// The words of program text: names in upper case, literals with their quotes, `==`, a period which ends a sentence, and what
/// else there is, each character alone.
fn words(text: &[char]) -> Vec<String> {
    let mut words = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let (start, c) = (i, text[i]);
        i += 1;
        let next = text.get(i).copied();
        if c.is_whitespace() || matches!(c, ',' | ';') && next.is_none_or(char::is_whitespace) {
            continue;
        }
        if c == '*' && next == Some('>') {
            break;
        }
        if c == '=' && next == Some('=') {
            i += 1;
        } else if c == '"' || c == '\'' {
            while i < text.len() {
                i += 1;
                if text[i - 1] == c {
                    // Two of them stand for one.
                    if text.get(i) != Some(&c) {
                        break;
                    }
                    i += 1;
                }
            }
            words.push(text[start..i].iter().collect());
            continue;
        } else if c.is_alphanumeric() || matches!(c, '_' | ':') {
            let goes_on = |i: usize| text.get(i).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ':'));
            while goes_on(i) || text.get(i) == Some(&'.') && goes_on(i + 1) {
                i += 1;
            }
            // X"41", and other literals with a letter before them.
            if let Some(quote) = text.get(i).copied().filter(|q| i <= start + 2 && matches!(q, '"' | '\'')) {
                i = text.iter().skip(i + 1).position(|c| *c == quote).map_or(text.len(), |n| i + n + 2);
            }
        }
        words.push(text[start..i].iter().collect::<String>().to_uppercase());
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(lines: &[(&str, bool)]) -> Vec<(String, String, bool)> {
        let mut all = Level78::new();
        let of = |(text, in_copybook): &(&str, bool)| all.line(&text.chars().collect::<Vec<_>>(), *in_copybook);
        let constants = lines.iter().flat_map(of).collect::<Vec<_>>();
        constants.into_iter().map(|c| (c.name, c.value.map(|v| v.join(" ")).unwrap_or("-".into()), c.may_change)).collect()
    }

    fn one(text: &str) -> (String, String, bool) {
        found(&[(text, false)]).pop().unwrap_or_default()
    }

    /// The descriptions of level 78 (HRLHLHCOMP0N: a constant of `$IF` is defined by one).
    #[test]
    fn constants_of_level_78_hrlhlhcomp0n() {
        let is = |name: &str, value: &str| (name.to_string(), value.to_string(), false);
        assert_eq!(one("78 k value 10."), is("K", "10"));
        assert_eq!(one("01 A PIC X. 78 K-1 VALUE IS \"a.\"\"b\" ."), is("K-1", "\"a.\"\"b\""));
        assert_eq!(one("78 K VALUE 2 * N - 1. *> 78 L VALUE 3."), is("K", "2 * N - 1"));
        assert_eq!(one("78 K VALUE X\"41\"."), is("K", "X\"41\""));
        assert_eq!(one("78 K VALUE 1.5."), is("K", "1.5"));
        assert_eq!(one("78 K."), is("K", "-"));
        assert_eq!(found(&[("78 K", false), ("   VALUE", false), ("  3.", false)]), [is("K", "3")]);
        for text in ["MOVE 78 TO K VALUE 3.", "DISPLAY \"78 K VALUE 3.\".", "05 A PIC 9(78).", "78 K VALUE 3"] {
            assert_eq!(found(&[(text, false)]), [], "{text}");
        }
    }

    /// REPLACING and REPLACE are done later, so what they may change is told.
    #[test]
    fn constants_which_may_change() {
        let changes = |lines: &[(&str, bool)]| found(lines).into_iter().map(|c| c.2).collect::<Vec<_>>();
        assert_eq!(changes(&[("COPY B.", false), ("78 K VALUE 1.", true), ("78 :T:-L VALUE 1.", true)]), [false, true]);
        assert_eq!(changes(&[("COPY B REPLACING ==78 X VALUE 1.== BY ==K==.", false), ("78 K VALUE 1.", true), ("78 L VALUE 1.", false)]), [true, false]);
        assert_eq!(changes(&[("REPLACE ==A== BY ==B==.", false), ("78 K VALUE 1.", false), ("REPLACE OFF. 78 L VALUE 1.", false)]), [true, false]);
    }
}
