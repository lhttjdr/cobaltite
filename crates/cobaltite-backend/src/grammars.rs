//! Loading and caching the Koopa grammars.
//!
//! Grammars are built from the embedded `.kg` files, or from a folder of
//! `.kg` files chosen by the user (`ParserSettings::grammar_dir`), so that
//! grammars can be edited without recompiling. A folder is fingerprinted by
//! the names, sizes and modification times of its `.kg` files: editing a
//! grammar file makes the next parse rebuild the grammars.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use cobaltite_api::{ApiError, ParserSettings};
use cobaltite_core::grammar::Grammars;
use cobaltite_grammars::words::CobolWords;
use cobaltite_grammars::{GrammarIds, GrammarSources};

/// A linked set of grammars.
pub struct GrammarSet {
    pub grammars: Arc<Grammars>,
    pub ids: GrammarIds,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Key {
    dir: Option<PathBuf>,
    files: Vec<(PathBuf, u64, Option<SystemTime>)>,
    max_length: i32,
    extended_in_copybooks: bool,
    extended_characters: String,
}

/// Keeps the most recently used grammar set.
#[derive(Default)]
pub struct GrammarCache {
    current: Option<(Key, Arc<GrammarSet>)>,
}

impl GrammarCache {
    /// The grammars which were used last.
    pub fn latest(&self) -> Option<Arc<GrammarSet>> {
        self.current.as_ref().map(|(_, set)| set.clone())
    }
}

/// The grammar folder of the settings, if any.
pub fn grammar_dir(settings: &ParserSettings) -> Option<PathBuf> {
    let dir = settings.grammar_dir.trim();
    (!dir.is_empty()).then(|| PathBuf::from(dir))
}

/// The grammar sources for the settings: the embedded ones, overridden by
/// the files in the grammar folder, if one is set.
pub fn sources(settings: &ParserSettings) -> Result<GrammarSources, ApiError> {
    match grammar_dir(settings) {
        Some(dir) => GrammarSources::from_dir(&dir).map_err(|e| ApiError::new(format!("Grammar folder: {e}"))),
        None => Ok(GrammarSources::default()),
    }
}

/// The word rules for the settings.
pub fn words(settings: &ParserSettings) -> CobolWords {
    let defaults = CobolWords::default();
    CobolWords {
        extended_in_copybooks: settings.extended_word_chars_in_copybooks,
        extended_characters: if settings.extended_word_chars.is_empty() {
            defaults.extended_characters.clone()
        } else {
            settings.extended_word_chars.clone()
        },
        ..defaults
    }
    .with_max_length(settings.cobol_word_length)
}

fn fingerprint(dir: &Path, out: &mut Vec<(PathBuf, u64, Option<SystemTime>)>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            fingerprint(&path, out)?;
        } else if path.extension().map(|e| e == "kg").unwrap_or(false) {
            let meta = std::fs::metadata(&path)?;
            out.push((path, meta.len(), meta.modified().ok()));
        }
    }
    Ok(())
}

impl GrammarCache {
    /// The key of the grammars which the settings ask for, and its word rules.
    fn key_of(settings: &ParserSettings) -> Result<(Key, CobolWords), ApiError> {
        let dir = grammar_dir(settings);
        let mut files = Vec::new();
        if let Some(d) = &dir {
            fingerprint(d, &mut files).map_err(|e| ApiError::new(format!("Grammar folder {}: {e}", d.display())))?;
            files.sort();
        }
        let words = words(settings);
        let key = Key {
            dir,
            files,
            max_length: words.max_length,
            extended_in_copybooks: words.extended_in_copybooks,
            extended_characters: words.extended_characters.clone(),
        };
        Ok((key, words))
    }

    /// A cache which first uses the set, built for the settings; another settings builds its own
    /// grammars when it differs.
    pub fn sharing(set: Arc<GrammarSet>, settings: &ParserSettings) -> Result<GrammarCache, ApiError> {
        let (key, _) = Self::key_of(settings)?;
        Ok(GrammarCache { current: Some((key, set)) })
    }

    /// The grammars for the given settings, building them if needed.
    pub fn get(&mut self, settings: &ParserSettings) -> Result<Arc<GrammarSet>, ApiError> {
        let (key, words) = Self::key_of(settings)?;
        if let Some((k, set)) = &self.current {
            if *k == key {
                return Ok(set.clone());
            }
        }
        // Drop the old grammars before building new ones.
        self.current = None;
        let sources = sources(settings)?;
        let (grammars, ids) = cobaltite_grammars::build_grammars_from(&sources, words)
            .map_err(|e| ApiError::new(format!("Cannot load the grammars: {e}")))?;
        let set = Arc::new(GrammarSet { grammars: Arc::new(grammars), ids });
        self.current = Some((key, set.clone()));
        Ok(set)
    }
}

/// `def` lines of a grammar file: rule name and 1-based line.
pub fn rule_lines(text: &str) -> Vec<(String, u32)> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let rest = line.strip_prefix("def ")?;
            // `def [%modifier ...] name [(args)] [returns ...] =`
            let name = rest
                .split(|c: char| c.is_whitespace() || c == '=' || c == '(')
                .find(|w| !w.is_empty() && !w.starts_with('%'))?;
            Some((name.to_string(), i as u32 + 1))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_lines_skip_modifiers() {
        let rules = rule_lines("grammar X.\ndef a =\n  b\nend\ndef %nokeywords copybook =\nend\ndef  c(x) returns y =\n");
        assert_eq!(rules, vec![("a".into(), 2), ("copybook".into(), 5), ("c".into(), 7)]);
    }
}
