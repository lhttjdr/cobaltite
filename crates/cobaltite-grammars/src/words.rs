//! Rules for COBOL words (`koopa.cobol.CobolWords`).

/// Configuration of what counts as a COBOL word.
#[derive(Clone, Debug)]
pub struct CobolWords {
    /// Maximum word length; a negative value disables the check
    /// (`koopa.maxCobolWordLength`). Java had a default of 31, as in ISO 2002,
    /// and 63 is that of ISO 2023 and GnuCOBOL. None by default: the limit of each dialect
    /// is checked after parsing, see `names.length` in cobaltite-rules and IDENTIFIERLEN.
    pub max_length: i32,
    /// Allow extended characters in words inside copybooks
    /// (`koopa.cobolWord.inCopybooks=extended`).
    pub extended_in_copybooks: bool,
    /// The extended characters (`koopa.cobolWord.extendedCharacters`).
    pub extended_characters: String,
}

pub const DEFAULT_MAX_LENGTH: i32 = -1;

impl Default for CobolWords {
    fn default() -> Self {
        CobolWords { max_length: DEFAULT_MAX_LENGTH, extended_in_copybooks: false, extended_characters: ":".into() }
    }
}

impl CobolWords {
    /// Sets the maximum length the way the Java property did: 0 means the
    /// default, negative disables the check.
    pub fn with_max_length(mut self, length: i32) -> Self {
        self.max_length = if length == 0 { DEFAULT_MAX_LENGTH } else { length };
        self
    }

    pub fn accepts(&self, text: &str) -> bool {
        let len = text.chars().count() as i32;
        if len < 1 || (self.max_length > 0 && len > self.max_length) {
            return false;
        }
        if text.starts_with('-') || text.ends_with('-') {
            return false;
        }
        // Must contain at least one non-digit.
        text.chars().any(|c| !c.is_ascii_digit())
    }

    pub fn is_extended_part(&self, text: &str) -> bool {
        text.chars().all(|c| self.extended_characters.contains(c))
    }
}
