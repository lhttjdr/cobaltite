//! Where the words of a program are pseudo-text of a COPY or REPLACE statement, for those who read the words before these
//! statements are done: they are text for another place, or for none, and not of the program where they stand.

/// What a word is to a COPY or REPLACE statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// It is outside of these statements.
    Outside,
    /// Of the statement, up to its period, but not in pseudo-text.
    Copy,
    Replace,
    /// Pseudo-text, and the `==` before and behind it.
    PseudoText,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Within {
    #[default]
    Neither,
    Copy,
    Replace,
}

/// Follows the words of a program.
#[derive(Clone, Debug)]
pub(crate) struct CopyStatement {
    within: Within,
    /// Whether the next word starts a sentence.
    starts: bool,
    /// Between the `==` of the statement.
    in_pseudo_text: bool,
}

impl Default for CopyStatement {
    fn default() -> CopyStatement {
        CopyStatement { within: Within::Neither, starts: true, in_pseudo_text: false }
    }
}

impl CopyStatement {
    /// Whether the next word starts a sentence.
    pub(crate) fn starts(&self) -> bool {
        self.starts
    }

    pub(crate) fn is_in_copy(&self) -> bool {
        self.within == Within::Copy
    }

    /// Takes the next word, in upper case: `==` and a period which ends a sentence are words of their own.
    pub(crate) fn see(&mut self, word: &str) -> Part {
        if self.within != Within::Neither && word == "==" {
            self.in_pseudo_text = !self.in_pseudo_text;
            return Part::PseudoText;
        }
        if self.in_pseudo_text {
            return Part::PseudoText;
        }
        let starts = std::mem::replace(&mut self.starts, word == ".");
        match (self.within, word) {
            (Within::Neither, "COPY") => self.within = Within::Copy,
            (Within::Neither, "REPLACE") if starts => self.within = Within::Replace,
            _ => {}
        }
        let part = match self.within {
            Within::Neither => Part::Outside,
            Within::Copy => Part::Copy,
            Within::Replace => Part::Replace,
        };
        if word == "." {
            self.within = Within::Neither;
        }
        part
    }
}
