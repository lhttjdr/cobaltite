#![allow(dead_code)]

use cobaltite_lint::*;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{analyze, Options};

/// The findings of a program in free form, after the comments in it, with `set` as the settings.
pub fn lint_with(source: &str, set: &[(&str, &str)]) -> Vec<(i32, &'static str, Severity)> {
    lint_in(source, SourceFormat::FREE, set)
}

/// As [`lint_with`], with `options` set too.
pub fn lint_options(source: &str, set: &[(&str, &str)], options: &[(&str, &str, Value)]) -> Vec<(i32, &'static str, Severity)> {
    lint_options_in(source, SourceFormat::FREE, set, options)
}

pub fn lint_in(source: &str, format: SourceFormat, set: &[(&str, &str)]) -> Vec<(i32, &'static str, Severity)> {
    lint_options_in(source, format, set, &[])
}

pub fn lint_options_in(source: &str, format: SourceFormat, set: &[(&str, &str)], options: &[(&str, &str, Value)]) -> Vec<(i32, &'static str, Severity)> {
    let config = ParserConfig { format, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let tree = results.tree.unwrap();
    let model = analyze(&tree, Options::default());
    let mut settings = Settings::default();
    for (id, severity) in set {
        settings.set(id, severity).unwrap();
    }
    for (id, key, value) in options {
        settings.set_option(id, key, value.clone()).unwrap();
    }
    let mut suppressions = Suppressions::of(&tree, &model);
    let mut found = remarks(&model, &settings, &mut suppressions);
    found.extend(syntax(&tree, &settings, &mut suppressions));
    found.extend(model_rules(&model, &settings, &mut suppressions));
    found.extend(suppressions.findings(&settings));
    found.iter().map(|f| (f.place.as_ref().map_or(0, |p| p.line), f.rule, f.severity)).collect()
}

pub fn lint(source: &str) -> Vec<(i32, &'static str, Severity)> {
    lint_with(source, &[])
}

/// A program whose paragraph P1, on line 6, is never executed.
pub fn never_executed(comments: [&str; 3]) -> String {
    let [before, inline, inside] = comments;
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    STOP RUN.\n{before}\nP1. {inline}\n{inside}\n    DISPLAY 'X'.\n")
}


/// As [`lint_options`], with `schema` as the database: the findings, or the mistake of the database.
pub fn lint_schema(source: &str, set: &[(&str, &str)], options: &[(&str, &str, Value)], schema: &mut dyn Schema) -> Result<Vec<(i32, &'static str, Severity)>, String> {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let tree = results.tree.unwrap();
    let model = analyze(&tree, Options::default());
    let mut settings = Settings::default();
    for (id, severity) in set {
        settings.set(id, severity).unwrap();
    }
    for (id, key, value) in options {
        settings.set_option(id, key, value.clone()).unwrap();
    }
    let mut suppressions = Suppressions::of(&tree, &model);
    let mut found = remarks(&model, &settings, &mut suppressions);
    found.extend(syntax(&tree, &settings, &mut suppressions));
    found.extend(model_rules_with_schema(&model, &settings, &mut suppressions, Some(schema))?);
    found.extend(suppressions.findings(&settings));
    Ok(found.iter().map(|f| (f.place.as_ref().map_or(0, |p| p.line), f.rule, f.severity)).collect())
}
