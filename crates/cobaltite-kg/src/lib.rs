//! Koopa grammar files (`.kg`): parsing, loading into a `GrammarsBuilder`
//! at runtime ([`load`]), keeping the rule definitions as bytes ([`stored`]), and Rust code generation (`koopa.dsl.kg`).

pub mod generator;
pub mod grammar;
pub mod loader;
pub mod stored;

use std::cell::Cell;
use std::rc::Rc;

use cobaltite_core::grammar::{Gid, Grammars, GrammarsBuilder};
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::Source;
use cobaltite_core::trees::{Tree, TreeBuilder};

/// The linked KG grammar.
pub fn kg_grammars() -> Grammars {
    let mut b = GrammarsBuilder::new();
    grammar::define(&mut b);
    b.finish().expect("the KG grammar links")
}

#[derive(Debug)]
pub struct ParseError {
    pub message: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parses a token source for a `.kg` file into its syntax tree.
pub fn parse_tokens(grammars: &Grammars, source: Box<dyn Source>) -> Result<Rc<Tree>, ParseError> {
    let entry = grammars.rule(grammar::NAMESPACE, "grammar").unwrap();
    let mut parse = Parse::new(grammars, source).to(Box::new(TreeBuilder::new(false)));
    let accepted = parse.accepts(entry);
    parse.done();
    if !accepted {
        return Err(ParseError {
            message: format!(
                "failed to parse grammar; furthest match at {} in {:?}",
                parse.final_position(),
                parse.final_rule_stack()
            ),
        });
    }
    parse
        .target::<TreeBuilder>()
        .and_then(|t| t.tree())
        .ok_or_else(|| ParseError { message: "no syntax tree".into() })
}

/// Token source for `.kg` text (`KGTokens`).
pub fn tokens(resource: &str, text: &str) -> Box<dyn Source> {
    cobaltite_core::sources::bash_style_tokens(Some(resource.into()), text)
}

thread_local! {
    static PARSED: Cell<usize> = const { Cell::new(0) };
}

/// How many texts of grammar files this thread has parsed. That is most of the work of a start, so
/// tests hold it down by this, and not by time.
pub fn texts_parsed() -> usize {
    PARSED.get()
}

/// Parses `.kg` text into its rule definitions. `source_name` is used in
/// error messages.
pub fn parse_grammar(grammars: &Grammars, source_name: &str, text: &str) -> Result<loader::GrammarDef, loader::LoadError> {
    PARSED.set(PARSED.get() + 1);
    // The first line end decides for all of a text (`sources::line_endings`), and a file which was edited on two systems can
    // have both.
    let tree = parse_tokens(grammars, tokens(source_name, &text.replace("\r\n", "\n"))).map_err(|e| loader::LoadError {
        source: source_name.to_string(),
        line: 0,
        rule: None,
        message: e.message,
    })?;
    loader::grammar_def(source_name, &tree)
}

/// Loads `.kg` text at runtime: adds (or overrides) all of its rules in
/// grammar `g` of the builder, and returns the grammar's definition.
///
/// Rules defined before (e.g. native rules of a base grammar) can be
/// referenced by the grammar file, and rules of the file replace earlier
/// rules with the same name.
pub fn load(b: &mut GrammarsBuilder, g: Gid, source_name: &str, text: &str) -> Result<loader::GrammarDef, loader::LoadError> {
    let def = parse_grammar(&kg_grammars(), source_name, text)?;
    def.define(b, g);
    Ok(def)
}

/// Parses a `.kg` file and generates Rust code for it.
pub fn translate_file(grammars: &Grammars, path: &std::path::Path) -> Result<String, Box<dyn std::error::Error>> {
    // Grammars are UTF-8, whatever the sources are in; bytes which are not are an error naming the file.
    let bytes = std::fs::read(path)?;
    let text = cobaltite_core::util::decode_strict_with(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes), None).map_err(|e| format!("{}: {e}", path.display()))?;
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    let tree = parse_tokens(grammars, tokens(&name, &text))?;
    Ok(generator::Generator { source_name: name }.generate(&tree)?)
}
