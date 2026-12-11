//! COBOL word rules (`koopa.cobol.CobolWords`).
//!
//! The Java class was configured through system properties and held its
//! settings in static fields. Here the properties become a
//! [`CobolWordsConfig`], the settings a [`CobolWords`] value, and the static
//! state a process-wide instance reachable through [`CobolWords::global`].

use std::sync::{OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Default maximum length for a COBOL word.
pub const DEFAULT_MAX_LENGTH: i32 = 31;

/// The raw configuration values, mirroring the Java system properties.
/// `None` means the property was not set.
#[derive(Clone, Debug, Default)]
pub struct CobolWordsConfig {
    /// `koopa.maxCobolWordLength`
    pub max_cobol_word_length: Option<String>,
    /// `koopa.cobolWord.inCopybooks` ("extended" enables extended chars)
    pub in_copybooks: Option<String>,
    /// `koopa.cobolWord.extendedCharacters`
    pub extended_characters: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CobolWords {
    max_length: i32,
    use_extended_characters_in_copybooks: bool,
    extended_characters: String,
}

impl Default for CobolWords {
    fn default() -> CobolWords {
        CobolWords {
            max_length: DEFAULT_MAX_LENGTH,
            use_extended_characters_in_copybooks: false,
            extended_characters: ":".to_string(),
        }
    }
}

fn global_cell() -> &'static RwLock<CobolWords> {
    static GLOBAL: OnceLock<RwLock<CobolWords>> = OnceLock::new();
    GLOBAL.get_or_init(|| RwLock::new(CobolWords::default()))
}

impl CobolWords {
    /// Builds settings from configuration, applying the same defaults and
    /// fallbacks as the Java static initializers.
    pub fn from_config(config: &CobolWordsConfig) -> CobolWords {
        let mut words = CobolWords::default();

        if let Some(setting) = &config.max_cobol_word_length {
            let value = match setting.parse::<i32>() {
                Ok(v) => v,
                Err(_) => {
                    eprintln!("Warning: value for koopa.maxCobolWordLength is not a number: {}", setting);
                    DEFAULT_MAX_LENGTH
                }
            };
            words.max_length = if value == 0 { DEFAULT_MAX_LENGTH } else { value };
        }

        if let Some(v) = &config.in_copybooks {
            if v.eq_ignore_ascii_case("extended") {
                words.use_extended_characters_in_copybooks = true;
            }
        }

        if let Some(chars) = &config.extended_characters {
            words.extended_characters = chars.clone();
        }

        words
    }

    /// The process-wide settings (the Java static state).
    pub fn global() -> RwLockReadGuard<'static, CobolWords> {
        global_cell().read().unwrap_or_else(|e| e.into_inner())
    }

    /// Mutable access to the process-wide settings.
    pub fn global_mut() -> RwLockWriteGuard<'static, CobolWords> {
        global_cell().write().unwrap_or_else(|e| e.into_inner())
    }

    /// Replaces the process-wide settings.
    pub fn set_global(words: CobolWords) {
        *CobolWords::global_mut() = words;
    }

    pub fn max_length(&self) -> i32 {
        self.max_length
    }

    pub fn set_max_length(&mut self, length: i32) {
        self.max_length = length;
    }

    /// Is the given text a valid COBOL word ?
    pub fn accepts(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let len = chars.len() as i32;
        if len < 1 || (self.max_length > 0 && len > self.max_length) {
            return false;
        }
        if chars[0] == '-' || chars[chars.len() - 1] == '-' {
            return false;
        }
        chars.iter().any(|c| !c.is_ascii_digit())
    }

    pub fn use_extended_characters_in_copybooks(&self) -> bool {
        self.use_extended_characters_in_copybooks
    }

    pub fn set_use_extended_characters_in_copybooks(&mut self, setting: bool) {
        self.use_extended_characters_in_copybooks = setting;
    }

    pub fn extended_characters_in_copybooks(&self) -> &str {
        &self.extended_characters
    }

    pub fn set_extended_characters_in_copybooks(&mut self, characters: impl Into<String>) {
        self.extended_characters = characters.into();
    }

    /// Does the text consist entirely of extended word characters ?
    pub fn is_extended_part(&self, text: &str) -> bool {
        text.chars().all(|c| self.extended_characters.contains(c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts() {
        let w = CobolWords::default();
        assert!(w.accepts("ABC"));
        assert!(w.accepts("A-1"));
        assert!(w.accepts("1A"));
        assert!(!w.accepts("123"));
        assert!(!w.accepts("-A"));
        assert!(!w.accepts("A-"));
        assert!(!w.accepts(""));
        assert!(!w.accepts(&"A".repeat(32)));
        assert!(w.accepts(&"A".repeat(31)));
    }

    #[test]
    fn config() {
        let w = CobolWords::from_config(&CobolWordsConfig {
            max_cobol_word_length: Some("0".into()),
            in_copybooks: Some("EXTENDED".into()),
            extended_characters: Some(":#".into()),
        });
        assert_eq!(w.max_length(), 31);
        assert!(w.use_extended_characters_in_copybooks());
        assert!(w.is_extended_part("#:"));
        assert!(!w.is_extended_part("a"));
        let w = CobolWords::from_config(&CobolWordsConfig {
            max_cobol_word_length: Some("x".into()),
            ..Default::default()
        });
        assert_eq!(w.max_length(), 31);
        let w = CobolWords::from_config(&CobolWordsConfig {
            max_cobol_word_length: Some("-1".into()),
            ..Default::default()
        });
        assert!(w.accepts(&"A".repeat(100)));
    }
}
