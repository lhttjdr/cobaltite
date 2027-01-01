//! The COBOL family of grammars, ported from the Java `*Grammar` classes.
//!
//! The grammar rules come from Koopa grammar files (`.kg`). The files in `kg`
//! are embedded as defaults (see [`GrammarSources`]): the build step
//! (`build.rs`) parses them and stores their rule definitions. They can be
//! replaced by files on disk, which are parsed at runtime, so grammars can be
//! edited without recompiling. Native rules (`*BaseGrammar.java`) live in [`base`].
//!
//! [`build_grammars`] links all of them into a single [`Grammars`] value,
//! mirroring the Java class hierarchy:
//!
//! | key          | Java class                  | contents                                      |
//! |--------------|-----------------------------|-----------------------------------------------|
//! | `cobol-pp`   | `CobolPreprocessingGrammar` | pp base + `CobolPreprocessing.kg`             |
//! | `cobol`      | `CobolGrammar`              | pp base + pp rules + cobol base + `Cobol.kg`  |
//! | `sql`        | `SQLGrammar`                | `SQL.kg`, keyword parser `word`               |
//! | `cics`       | `CICSGrammar`               | `CICS.kg`                                     |
//! | `directives` | `DirectivesGrammar`         | `Directives.kg`                               |

pub mod base;
pub mod decimal_comma;
pub mod dialects;
pub mod headers;
pub mod long_words;
pub mod notes;
pub mod open_esql;
pub mod pro_cobol;
pub mod reserved;
pub mod source_units;
pub mod tokens;
pub mod window1;
pub mod words;

use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_core::grammar::{BuildError, Gid, Grammars, GrammarsBuilder};
use cobaltite_kg::loader::LoadError;

use crate::base::{CaseInsensitive, CobolBehavior};
use crate::words::CobolWords;

pub const COBOL_PP: &str = "cobol-pp";
pub const COBOL: &str = "cobol";
pub const SQL: &str = "sql";
pub const CICS: &str = "cics";
pub const DIRECTIVES: &str = "directives";

/// The ids of the grammars in a [`Grammars`] built by [`build_grammars`].
#[derive(Clone, Copy, Debug)]
pub struct GrammarIds {
    pub cobol_pp: Gid,
    pub cobol: Gid,
    pub sql: Gid,
    pub cics: Gid,
    pub directives: Gid,
}

/// One grammar file: a name (for error messages) and its text.
#[derive(Clone, Debug)]
pub struct GrammarSource {
    pub name: String,
    pub text: String,
}

/// The texts of all grammar files.
#[derive(Clone, Debug)]
pub struct GrammarSources {
    pub sql: GrammarSource,
    pub cics: GrammarSource,
    pub directives: GrammarSource,
    pub cobol_preprocessing: GrammarSource,
    pub cobol: GrammarSource,
    /// Those of users, which extend one of the others: `grammar Our extends
    /// Cobol.` They only have what is different.
    pub extensions: Vec<GrammarSource>,
}

/// File names of the grammars, as in the Java project.
pub const SQL_FILE: &str = "SQL.kg";
pub const CICS_FILE: &str = "CICS.kg";
pub const DIRECTIVES_FILE: &str = "Directives.kg";
pub const COBOL_PREPROCESSING_FILE: &str = "CobolPreprocessing.kg";
pub const COBOL_FILE: &str = "Cobol.kg";

/// A grammar file embedded in this crate, with the rule definitions which the build step has made
/// of its text.
struct Embedded {
    name: &'static str,
    text: &'static str,
    stored: &'static [u8],
}

macro_rules! embedded {
    ($name:literal) => {
        Embedded {
            name: $name,
            text: include_str!(concat!("../kg/", $name)),
            stored: include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".stored")),
        }
    };
}

static EMBEDDED: [Embedded; 5] =
    [embedded!("SQL.kg"), embedded!("CICS.kg"), embedded!("Directives.kg"), embedded!("CobolPreprocessing.kg"), embedded!("Cobol.kg")];

impl Default for GrammarSources {
    /// The grammar files embedded in this crate (copies of the Java ones).
    fn default() -> Self {
        let [sql, cics, directives, cobol_preprocessing, cobol] =
            EMBEDDED.each_ref().map(|e| GrammarSource { name: e.name.to_string(), text: e.text.to_string() });
        GrammarSources { sql, cics, directives, cobol_preprocessing, cobol, extensions: Vec::new() }
    }
}

impl GrammarSources {
    fn all_mut(&mut self) -> [&mut GrammarSource; 5] {
        [&mut self.sql, &mut self.cics, &mut self.directives, &mut self.cobol_preprocessing, &mut self.cobol]
    }

    /// The embedded grammars, with each one replaced by the file of the same
    /// name (`SQL.kg`, `CICS.kg`, `Directives.kg`, `CobolPreprocessing.kg`,
    /// `Cobol.kg`) found in `dir`, if any. Files are looked up directly in
    /// `dir`, and also in its subfolders (so the Java `src` folder works).
    /// Files with other names extend these grammars, in the order of their
    /// names.
    pub fn from_dir(dir: impl AsRef<Path>) -> Result<GrammarSources, Error> {
        let dir = dir.as_ref();
        if !dir.is_dir() {
            return Err(Error::Io(dir.to_path_buf(), std::io::Error::new(std::io::ErrorKind::NotFound, "not a folder")));
        }
        let mut files = Vec::new();
        collect_kg_files(dir, &mut files).map_err(|e| Error::Io(dir.to_path_buf(), e))?;
        let mut sources = GrammarSources::default();
        for source in sources.all_mut() {
            if let Some(path) = files.iter().find(|p| p.file_name().map(|n| n == source.name.as_str()).unwrap_or(false)) {
                source.replace_from(path)?;
            }
        }
        let known = [SQL_FILE, CICS_FILE, DIRECTIVES_FILE, COBOL_PREPROCESSING_FILE, COBOL_FILE];
        for path in files.iter().filter(|p| !p.file_name().is_some_and(|n| known.iter().any(|k| n == *k))) {
            let mut source = GrammarSource { name: String::new(), text: String::new() };
            source.replace_from(path)?;
            sources.extensions.push(source);
        }
        Ok(sources)
    }

    /// Replaces one grammar by the contents of a file. The grammar is
    /// selected by the file's name (e.g. `Cobol.kg`).
    pub fn with_file(mut self, path: impl AsRef<Path>) -> Result<GrammarSources, Error> {
        let path = path.as_ref();
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let source = self.all_mut().into_iter().find(|s| s.name == name).ok_or_else(|| {
            Error::Io(
                path.to_path_buf(),
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "not one of the known grammar files"),
            )
        })?;
        source.replace_from(path)?;
        Ok(self)
    }
}

impl GrammarSource {
    fn replace_from(&mut self, path: &Path) -> Result<(), Error> {
        // Grammars are UTF-8, whatever the sources are in.
        let bytes = std::fs::read(path).map_err(|e| Error::Io(path.to_path_buf(), e))?;
        self.text = cobaltite_core::util::decode_strict_with(&bytes, None)
            .map_err(|e| Error::Io(path.to_path_buf(), std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?;
        self.name = path.display().to_string();
        Ok(())
    }
}

fn collect_kg_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).collect();
    entries.sort();
    // Files in this folder take precedence over ones in subfolders.
    for e in entries.iter().filter(|e| e.is_file()) {
        if e.extension().map(|x| x == "kg").unwrap_or(false) {
            out.push(e.clone());
        }
    }
    for e in entries.iter().filter(|e| e.is_dir()) {
        collect_kg_files(e, out)?;
    }
    Ok(())
}

/// Failure to build the grammars.
#[derive(Debug)]
pub enum Error {
    /// A grammar file could not be read.
    Io(PathBuf, std::io::Error),
    /// A grammar file could not be parsed or converted.
    Load(LoadError),
    /// The grammars could not be linked (e.g. a reference to an unknown
    /// rule).
    Link(BuildError),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(p, e) => write!(f, "{}: {}", p.display(), e),
            Error::Load(e) => write!(f, "{}", e),
            Error::Link(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for Error {}

impl From<LoadError> for Error {
    fn from(e: LoadError) -> Self {
        Error::Load(e)
    }
}

impl From<BuildError> for Error {
    fn from(e: BuildError) -> Self {
        Error::Link(e)
    }
}

/// Registers all grammars in a builder: native base rules first, then the
/// rules of the grammar files, which may refer to and override them.
pub fn define_grammars(
    b: &mut GrammarsBuilder,
    sources: &GrammarSources,
    words: &Arc<CobolWords>,
) -> Result<GrammarIds, Error> {
    // What a user has given has another name or text, and is parsed.
    let kg = OnceCell::new();
    let parse = |s: &GrammarSource| match EMBEDDED.iter().find(|e| e.name == s.name && e.text == s.text) {
        Some(embedded) => Ok(cobaltite_kg::stored::read(embedded.stored)),
        None => cobaltite_kg::parse_grammar(kg.get_or_init(cobaltite_kg::kg_grammars), &s.name, &s.text),
    };
    let mut sql_def = parse(&sources.sql)?;
    let mut cics_def = parse(&sources.cics)?;
    let mut directives_def = parse(&sources.directives)?;
    let mut pp_def = parse(&sources.cobol_preprocessing)?;
    let mut cobol_def = parse(&sources.cobol)?;
    for source in &sources.extensions {
        let over = parse(source)?;
        let all = [&mut sql_def, &mut cics_def, &mut directives_def, &mut pp_def, &mut cobol_def];
        let Some(def) = all.into_iter().find(|d| over.extends.as_ref() == Some(&d.name)) else {
            let message = "has to extend SQL, CICS, Directives, CobolPreprocessing or Cobol".to_string();
            return Err(LoadError { source: source.name.clone(), line: 1, rule: None, message }.into());
        };
        def.lay_over(&source.name, over)?;
    }

    // SQLGrammar extends SQLBaseGrammar.
    let sql = b.grammar(SQL, Box::new(CaseInsensitive { namespace: "sql" }));
    base::define_sql_base(b, sql);
    sql_def.define(b, sql);
    b.keyword_rule(sql, "word");

    // CICSGrammar extends CICSBaseGrammar.
    let cics = b.grammar(CICS, Box::new(CaseInsensitive { namespace: "cics" }));
    cics_def.define(b, cics);

    // DirectivesGrammar extends DirectivesBaseGrammar.
    let directives = b.grammar(DIRECTIVES, Box::new(CaseInsensitive { namespace: "cobol-directives" }));
    directives_def.define(b, directives);

    // CobolPreprocessingGrammar extends CobolPreprocessingBaseGrammar.
    let cobol_pp = b.grammar(COBOL_PP, Box::new(CobolBehavior { namespace: "cobol-pp" }));
    base::define_cobol_preprocessing_base(b, cobol_pp, words);
    pp_def.define(b, cobol_pp);

    // CobolGrammar extends CobolBaseGrammar extends CobolPreprocessingGrammar.
    let cobol = b.grammar(COBOL, Box::new(CobolBehavior { namespace: "cobol" }));
    base::define_cobol_preprocessing_base(b, cobol, words);
    pp_def.define(b, cobol);
    base::define_cobol_base(b, cobol);
    cobol_def.define(b, cobol);

    Ok(GrammarIds { cobol_pp, cobol, sql, cics, directives })
}

/// The rules to give to [`Parse::with_units`], so that what they matched can be
/// used again after a change to the file. Both small enough for a change not to
/// matter to many lines, and large enough for it to be worthwhile.
///
/// [`Parse::with_units`]: cobaltite_core::parse::Parse::with_units
pub fn units(grammars: &Grammars) -> Vec<usize> {
    // A grammar of somebody else may not have them all.
    ["sentence", "recordDescriptionEntry"].iter().filter_map(|name| grammars.rule(COBOL, name)).collect()
}

/// Builds and links all grammars from the embedded grammar files, with the
/// default word rules.
pub fn build_grammars() -> (Grammars, GrammarIds) {
    build_grammars_from(&GrammarSources::default(), CobolWords::default()).expect("the embedded grammars load")
}

/// Builds and links all grammars from the given grammar files and word
/// rules.
pub fn build_grammars_from(sources: &GrammarSources, words: CobolWords) -> Result<(Grammars, GrammarIds), Error> {
    let mut b = GrammarsBuilder::new();
    let ids = define_grammars(&mut b, sources, &Arc::new(words))?;
    let grammars = b.finish()?;
    if let Some((dialect, rule)) = dialects::unknown_dialect(&grammars) {
        let now = dialects::renamed_mark(&dialect).map_or(String::new(), |now| format!(", it is now called `{now}`"));
        return Err(Error::Link(BuildError(format!("rule {}: unknown dialect `{}`{now}", rule, dialect))));
    }
    Ok((grammars, ids))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the build step has stored is what the loader makes of the same text now, down to the
    /// lines which messages name.
    #[test]
    fn stored_definitions_are_those_of_the_text() {
        let kg = cobaltite_kg::kg_grammars();
        for e in &EMBEDDED {
            let stored = cobaltite_kg::stored::read(e.stored);
            let parsed = cobaltite_kg::parse_grammar(&kg, e.name, e.text).unwrap();
            assert_eq!((&stored.name, &stored.extends, stored.rules.len()), (&parsed.name, &parsed.extends, parsed.rules.len()), "{}", e.name);
            for (s, p) in stored.rules.iter().zip(&parsed.rules) {
                assert_eq!((&s.qualified, s.adds, s.line), (&p.qualified, p.adds, p.line), "{}", e.name);
            }
            // The names, modifiers and bodies, as code.
            let code = cobaltite_kg::generator::rules_code;
            assert!(code(&stored) == code(&parsed), "{}: the bodies differ", e.name);
            assert!(!stored.rules.is_empty(), "{}", e.name);
        }
    }
}
