//! Koopa's grammar unit tests: `.stage` files (`koopa.dsl.stage`).
//!
//! A stage file lists targets (grammar rules) with samples which they
//! should accept (`+[...]`) or reject (`-[...]`). Samples may reference
//! accepted samples of other targets, and may contain a `<>` mark saying
//! where the parse is expected to stop.

pub mod grammar;
pub mod tokenizer;

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::rc::Rc;

use cobaltite_core::data::{Data, Tag};
use cobaltite_core::grammar::{Grammars, GrammarsBuilder, P};
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::Source;
use cobaltite_core::targets::ListTarget;
use cobaltite_core::trees::{Tree, TreeBuilder};

pub use tokenizer::{TestTokenizer, MARKER_TEXT};

/// The linked stage grammar.
pub fn stage_grammars() -> Grammars {
    let mut b = GrammarsBuilder::new();
    grammar::define(&mut b);
    b.finish().expect("the stage grammar links")
}

/// Parses the tokens of a stage file.
pub fn parse_stage(grammars: &Grammars, source: Box<dyn Source>) -> Result<Rc<Tree>, String> {
    let entry = grammars.rule(grammar::NAMESPACE, "stage").unwrap();
    let mut parse = Parse::new(grammars, source).to(Box::new(TreeBuilder::new(false)));
    let accepted = parse.accepts(entry);
    parse.done();
    if !accepted {
        return Err(format!("parse failed; got up to {}", parse.final_position()));
    }
    parse.target::<TreeBuilder>().and_then(|t| t.tree()).ok_or_else(|| "no tree".to_string())
}

// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Part {
    Fragment(String),
    Mark,
    Reference { stage: String, target: String },
}

struct Definition {
    accept: bool,
    has_mark: bool,
    parts: Vec<Part>,
}

impl Definition {
    fn is_formative(&self) -> bool {
        self.accept && !self.has_mark
    }
}

struct Target {
    name: String,
    definitions: Vec<Definition>,
    formative: Vec<usize>,
    next_reference: Cell<usize>,
}

struct Stage {
    name: String,
    targets: Vec<Target>,
}

/// One generated test.
#[derive(Clone, Debug)]
pub struct GrammarTest {
    pub stage: String,
    pub target: String,
    pub accept: bool,
    pub sample: String,
}

impl std::fmt::Display for GrammarTest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}[{}]", if self.accept { "+" } else { "-" }, self.sample)
    }
}

/// A set of stage files whose samples may reference each other.
pub struct SuiteOfStages {
    stages: Vec<Stage>,
    by_name: HashMap<String, usize>,
}

/// (stage, target, definition, part)
type Cont = (usize, usize, usize, usize);

impl SuiteOfStages {
    /// Loads stage files. `tokens` turns a file's text into a token source.
    pub fn load(
        files: &[impl AsRef<Path>],
        tokens: &dyn Fn(&str, &str) -> Box<dyn Source>,
    ) -> Result<SuiteOfStages, String> {
        let grammars = stage_grammars();
        let mut stages = Vec::new();
        let mut by_name = HashMap::new();
        for file in files {
            let file = file.as_ref();
            let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {}", file.display(), e))?;
            let resource = file.file_name().unwrap().to_string_lossy().to_string();
            let ast = parse_stage(&grammars, tokens(&resource, &text)).map_err(|e| format!("{}: {}", file.display(), e))?;
            let name = file.file_stem().unwrap().to_string_lossy().to_string();
            let stage = Stage::from_ast(&name, &ast);
            by_name.insert(name, stages.len());
            stages.push(stage);
        }
        Ok(SuiteOfStages { stages, by_name })
    }

    /// All tests, in file order.
    pub fn tests(&self) -> Result<Vec<GrammarTest>, String> {
        let mut tests = Vec::new();
        for (s, stage) in self.stages.iter().enumerate() {
            for (t, target) in stage.targets.iter().enumerate() {
                for (d, def) in target.definitions.iter().enumerate() {
                    let mut builder = Vec::new();
                    let mut samples = Vec::new();
                    self.include((s, t, d, 0), &mut builder, &mut VecDeque::new(), &mut samples)?;
                    for sample in samples {
                        tests.push(GrammarTest {
                            stage: stage.name.clone(),
                            target: target.name.clone(),
                            accept: def.accept,
                            sample,
                        });
                    }
                }
            }
        }
        Ok(tests)
    }

    fn part(&self, c: Cont) -> Option<&Part> {
        self.stages[c.0].targets[c.1].definitions[c.2].parts.get(c.3)
    }

    fn next(&self, c: Cont) -> Option<Cont> {
        let n = (c.0, c.1, c.2, c.3 + 1);
        self.part(n).map(|_| n)
    }

    /// `Part.includeInTests`.
    fn include(
        &self,
        c: Cont,
        builder: &mut Vec<String>,
        further: &mut VecDeque<Cont>,
        out: &mut Vec<String>,
    ) -> Result<(), String> {
        match self.part(c).cloned() {
            Some(Part::Fragment(text)) => {
                builder.push(text);
                self.add_further(c, builder, further, out)?;
                builder.pop();
            }
            Some(Part::Mark) => {
                builder.push(format!(" {} ", MARKER_TEXT));
                self.add_further(c, builder, further, out)?;
                builder.pop();
            }
            Some(Part::Reference { stage, target }) => {
                let next = self.next(c);
                if let Some(n) = next {
                    further.push_front(n);
                }
                let &s = self.by_name.get(&stage).ok_or_else(|| format!("Unknown stage: {}", stage))?;
                let t = self.stages[s]
                    .targets
                    .iter()
                    .position(|x| x.name == target)
                    .ok_or_else(|| format!("Unknown target: {}:{}", stage, target))?;
                let tgt = &self.stages[s].targets[t];
                if !tgt.formative.is_empty() {
                    let idx = tgt.next_reference.get();
                    tgt.next_reference.set((idx + 1) % tgt.formative.len());
                    self.include((s, t, tgt.formative[idx], 0), builder, further, out)?;
                }
                if next.is_some() {
                    further.pop_front();
                }
            }
            None => {}
        }
        Ok(())
    }

    fn add_further(
        &self,
        c: Cont,
        builder: &mut Vec<String>,
        further: &mut VecDeque<Cont>,
        out: &mut Vec<String>,
    ) -> Result<(), String> {
        if let Some(n) = self.next(c) {
            self.include(n, builder, further, out)
        } else if let Some(n) = further.pop_front() {
            let r = self.include(n, builder, further, out);
            further.push_front(n);
            r
        } else {
            out.push(builder.concat());
            Ok(())
        }
    }
}

impl Stage {
    fn from_ast(name: &str, ast: &Rc<Tree>) -> Stage {
        let mut targets = Vec::new();
        for t in ast.children_named("target") {
            let tname = t.child_named("identifier").map(|i| i.all_text()).unwrap_or_default();
            let mut definitions = Vec::new();
            for test in t.children_named("test") {
                let accept = test.has_child("accept");
                let sample = test.child_named("sample").expect("test has a sample");
                let mut parts = Vec::new();
                let mut has_mark = false;
                for part in sample.children() {
                    match part.name() {
                        Some("fragment") => {
                            let all = part.all_text();
                            let inner: String = {
                                let chars: Vec<char> = all.chars().collect();
                                chars[1..chars.len() - 1].iter().collect()
                            };
                            parts.push(Part::Fragment(inner));
                        }
                        Some("reference") => {
                            let stage = part
                                .child_named("stageName")
                                .map(|s| s.all_text())
                                .unwrap_or_else(|| name.to_string());
                            let target = part.child_named("targetName").map(|s| s.all_text()).unwrap_or_default();
                            parts.push(Part::Reference { stage, target });
                        }
                        Some("mark") => {
                            parts.push(Part::Mark);
                            has_mark = true;
                        }
                        _ => {}
                    }
                }
                definitions.push(Definition { accept, has_mark, parts });
            }
            let formative = definitions.iter().enumerate().filter(|(_, d)| d.is_formative()).map(|(i, _)| i).collect();
            targets.push(Target { name: tname, definitions, formative, next_reference: Cell::new(0) });
        }
        Stage { name: name.to_string(), targets }
    }
}

// ---------------------------------------------------------------------------
// Running
// ---------------------------------------------------------------------------

/// Runs one test (`GrammarTestSuite.testParsing`). Returns an error message
/// on failure.
pub fn run_test(grammars: &Grammars, target: P, test: &GrammarTest, source: Box<dyn Source>) -> Result<(), String> {
    let tokenizer = Box::new(TestTokenizer::new(source));
    if test.accept {
        let mut parse = Parse::new(grammars, tokenizer).to(Box::new(ListTarget::default()));
        let accepts = parse.accepts(target);
        if !accepts {
            return Err(format!("{} should accept [{}]", test.target, test.sample));
        }
        let expected = tokenizer_of(&mut parse).is_where_expected();
        if !expected {
            return Err(format!("{} should accept [{}] up to the expected point", test.target, test.sample));
        }
        let data = &parse.target::<ListTarget>().unwrap().data;
        let mut in_unknown = 0;
        for d in data {
            match d {
                Data::Start(n) if &*n.name == "unknown" => in_unknown += 1,
                Data::End(n) if &*n.name == "unknown" => in_unknown -= 1,
                Data::Token(t) if in_unknown == 0 && t.has_tag(Tag::WATER) => {
                    return Err(format!("{} should find no water in [{}]", test.target, test.sample));
                }
                _ => {}
            }
        }
        Ok(())
    } else {
        let mut parse = Parse::new(grammars, tokenizer);
        let accepts = parse.accepts(target);
        if accepts && tokenizer_of(&mut parse).is_where_expected() {
            return Err(format!("{} should reject [{}]", test.target, test.sample));
        }
        Ok(())
    }
}

fn tokenizer_of<'a>(parse: &'a mut Parse<'_>) -> &'a mut TestTokenizer {
    parse.source_mut().as_any_mut().downcast_mut::<TestTokenizer>().expect("a test tokenizer")
}

/// Outcome of running a whole suite.
#[derive(Default, Debug)]
pub struct Report {
    pub passed: usize,
    pub failures: Vec<String>,
}

/// Runs all tests of a suite against a grammar. `grammar` is the key of
/// the grammar holding the targets; `sample_source` builds the token source
/// for a sample.
pub fn run_suite(
    suite: &SuiteOfStages,
    grammars: &Grammars,
    grammar: &str,
    sample_source: &dyn Fn(&str) -> Box<dyn Source>,
) -> Result<Report, String> {
    let mut report = Report::default();
    for test in suite.tests()? {
        let Some(target) = find_target(grammars, grammar, &test.target) else {
            report.failures.push(format!("{}: unknown target {}", test.stage, test.target));
            continue;
        };
        match run_test(grammars, target, &test, sample_source(&test.sample)) {
            Ok(()) => report.passed += 1,
            Err(e) => report.failures.push(format!("{}: {}", test.stage, e)),
        }
    }
    Ok(report)
}

/// Finds a target rule. Java looked targets up as grammar *methods*, whose
/// names are the camel case forms of rule names (`scopedIdentifier()` for
/// `scoped_identifier`), so fall back to that conversion.
pub fn find_target(grammars: &Grammars, grammar: &str, name: &str) -> Option<P> {
    if let Some(p) = grammars.rule(grammar, name) {
        return Some(p);
    }
    let mut snake = String::new();
    for c in name.chars() {
        if c.is_uppercase() {
            snake.push('_');
            snake.extend(c.to_lowercase());
        } else {
            snake.push(c);
        }
    }
    grammars.rule(grammar, &snake)
}
