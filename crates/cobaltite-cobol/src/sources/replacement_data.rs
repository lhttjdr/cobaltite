use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;

use cobaltite_core::sources::Source;
use cobaltite_core::trees::Tree;
use cobaltite_core::Data;

/// A single replacement instruction from a `COPY ... REPLACING` or
/// `REPLACE` statement.
///
/// This is the interface `Replacing` needs from
/// `koopa.cobol.parser.preprocessing.replacing.ReplacingPhrase`, which is
/// not ported yet (it depends on the parser engine).
pub trait ReplacingPhrase: fmt::Display {
    /// Tries to match this phrase at the start of `source`. On a match the
    /// matched data is consumed from `source`, its replacement is appended
    /// to `replacement`, and `true` is returned. Otherwise `source` is left
    /// as it was and `false` is returned
    /// (`ReplacingPhrase.appliedTo(Source, LinkedList<Data>)`).
    fn applied_to(&self, source: &mut dyn Source, replacement: &mut VecDeque<Data>) -> bool;
}

/// An ordered list of replacing phrases.
pub type ReplacingPhrases = Rc<Vec<Rc<dyn ReplacingPhrase>>>;

/// Activates or deactivates replacements in the token stream
/// (`koopa.cobol.sources.ReplacementData`).
///
/// In Java this implemented `Data` and travelled in-band. Here it travels
/// in-band as [`Data::Custom`] (see its `From` impl for `Data`, and
/// [`super::replacing::replacement_data_of`]).
#[derive(Clone)]
pub struct ReplacementData {
    replacements: ReplacingPhrases,
    activate: bool,
    global: bool,
    statement: Option<Rc<Tree>>,
}

impl ReplacementData {
    /// If `activate`: `global` tells whether these replacements replace all
    /// previously defined ones (`false` for `REPLACE ALSO`, `true`
    /// otherwise).
    ///
    /// If not `activate`: `global` tells whether all replacements ever
    /// defined are deactivated (`true` for `REPLACE OFF`) or only the most
    /// recent ones (`false` for `REPLACE LAST OFF`).
    ///
    /// For `COPY` statements `global` should always be `false`, as their
    /// replacing clauses are additive.
    pub fn new(activate: bool, global: bool, replacements: ReplacingPhrases) -> ReplacementData {
        ReplacementData { replacements, activate, global, statement: None }
    }

    /// The REPLACE statement which has these, in which the text that they take is noted.
    pub fn of_statement(self, statement: Rc<Tree>) -> ReplacementData {
        ReplacementData { statement: Some(statement), ..self }
    }

    pub fn statement(&self) -> Option<&Rc<Tree>> {
        self.statement.as_ref()
    }

    pub fn activates(&self) -> bool {
        self.activate
    }

    pub fn is_global(&self) -> bool {
        self.global
    }

    pub fn replacements(&self) -> &ReplacingPhrases {
        &self.replacements
    }
}

impl From<ReplacementData> for Data {
    fn from(r: ReplacementData) -> Data {
        Data::custom(r)
    }
}

impl fmt::Debug for ReplacementData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let phrases: Vec<String> = self.replacements.iter().map(|p| p.to_string()).collect();
        f.debug_struct("ReplacementData")
            .field("activate", &self.activate)
            .field("global", &self.global)
            .field("replacements", &phrases)
            .finish()
    }
}
