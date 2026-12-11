//! Applying replacements (`koopa.cobol.sources.Replacing`).
//!
//! In Java, `ReplacementData` implemented `Data` and so travelled in-band
//! through the token stream. The Rust [`Data`] enum is closed and has no
//! variant for it (yet). `Replacing` therefore uses an extractor function to
//! recognize in-band replacement instructions:
//! [`Replacing::new`] uses [`replacement_data_of`], which is the single place
//! to update once `Data` gains a suitable variant (e.g. a
//! `Data::Custom(Rc<dyn Any>)`); [`Replacing::with_extractor`] accepts any
//! other recognizer.

use std::any::Any;
use std::collections::VecDeque;

use koopa_core::sources::{Source, Unseen};
use koopa_core::Data;

use super::{ReplacementData, ReplacingPhrases};

/// Recognizes in-band [`ReplacementData`].
pub type ReplacementDataExtractor = Box<dyn Fn(&Data) -> Option<ReplacementData>>;

/// The default recognizer for in-band [`ReplacementData`].
///
/// TODO: `koopa_core::Data` has no variant to carry `ReplacementData` yet,
/// so this never recognizes anything. Update it when one is added.
pub fn replacement_data_of(_data: &Data) -> Option<ReplacementData> {
    None
}

/// Applies replacement instructions it gets from its source by means of
/// [`ReplacementData`].
pub struct Replacing {
    source: Box<dyn Source>,
    unseen: Unseen,
    extract: ReplacementDataExtractor,
    /// All active replacing phrases, in order of precedence (highest first).
    replacements: VecDeque<ReplacingPhrases>,
    /// Data which has been substituted in for a match.
    replacement_tokens: VecDeque<Data>,
}

impl Replacing {
    pub fn new(source: Box<dyn Source>) -> Replacing {
        Replacing::with_extractor(source, Box::new(replacement_data_of))
    }

    pub fn with_extractor(source: Box<dyn Source>, extract: ReplacementDataExtractor) -> Replacing {
        Replacing {
            source,
            unseen: Unseen::default(),
            extract,
            replacements: VecDeque::new(),
            replacement_tokens: VecDeque::new(),
        }
    }

    fn nxt1(&mut self) -> Option<Data> {
        'replacing: loop {
            // An active replacement is processed first.
            if let Some(d) = self.replacement_tokens.pop_front() {
                return Some(d);
            }

            let data = self.source.next()?;

            if let Some(r) = (self.extract)(&data) {
                if r.activates() {
                    if r.is_global() {
                        self.replacements.clear();
                    }
                    self.replacements.push_front(r.replacements().clone());
                } else if r.is_global() {
                    self.replacements.clear();
                } else {
                    // Popping when empty was only logged in Java.
                    self.replacements.pop_front();
                }
                continue;
            }

            // Anything that's not a token gets passed on as is.
            let leftmost = match &data {
                Data::Token(t) => t.clone(),
                _ => return Some(data),
            };

            // "The leftmost library text-word that is not a separator comma
            // or a separator semicolon is the first text-word used for
            // comparison."
            let text = leftmost.text();
            if text == "," || text == ";" {
                return Some(data);
            }

            // Reposition the stream to start with the leftmost token.
            self.source.unshift(data);

            // Try all active sets of replacements, in order of precedence.
            for phrases in &self.replacements {
                for phrase in phrases.iter() {
                    if phrase.applied_to(self.source.as_mut(), &mut self.replacement_tokens) {
                        continue 'replacing;
                    }
                }
            }

            // No match: the leftmost text-word is copied as is.
            return self.source.next();
        }
    }
}

impl Source for Replacing {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
