//! `cobaltite lint` (docs/using/lint.md): what `check` finds, with its remarks as findings of the rules of
//! the linter, under the severities of `--rule`, less what comments in the sources turn off.

use std::path::Path;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_lint::{Finding, Place, Schema, Settings, Suppressions, RULES};
use cobaltite_project::LintValue;
use cobaltite_semantics::calls::{link, summarize, Unit};
use cobaltite_semantics::inherited::Copied;
use cobaltite_semantics::{Certainty, Model};
use serde_json::Value;

/// Where a finding is, as printed, and as the linter has it.
pub type At = (String, Option<Place>);

/// The lines of `cobaltite lint --list-rules`: each rule with its code, name, default, source, what
/// it finds and its basis, separated by tabs.
pub fn rules() -> String {
    RULES.iter().map(|r| format!("{}\t{}\t{}\t{}\t{}\t{}\n", r.code, r.id, r.default, r.source, r.what, r.basis)).collect()
}

/// A value of an option of a rule in cobaltite.toml, as the linter has it.
pub fn value(v: &LintValue) -> cobaltite_lint::Value {
    match v {
        LintValue::Int(n) => cobaltite_lint::Value::Int(*n),
        LintValue::Bool(b) => cobaltite_lint::Value::Bool(*b),
        LintValue::Text(t) => cobaltite_lint::Value::Text(t.clone()),
        LintValue::Ints(xs) => cobaltite_lint::Value::Ints(xs.clone()),
        LintValue::Texts(xs) => cobaltite_lint::Value::Texts(xs.clone()),
    }
}

/// The settings: those of the sources of the project for the file, then those of its rules, then
/// those of `--rule ID=severity`.
pub fn settings(sources: &[(&str, &str)], project: &[(&str, &str)], options: &[(&str, &str, &LintValue)], given: &[String]) -> Result<Settings, String> {
    let mut settings = Settings::default();
    for (source, severity) in sources {
        settings.set_source(source, severity)?;
    }
    for (id, severity) in project {
        settings.set(id, severity)?;
    }
    for (id, key, v) in options {
        settings.set_option(id, key, value(v))?;
    }
    for g in given {
        let (id, severity) = g.split_once('=').ok_or_else(|| format!("Expected <rule>=<severity> instead of {g}."))?;
        settings.set(id.trim(), severity.trim())?;
    }
    Ok(settings)
}

/// What is found in one file.
pub struct File {
    pub lines: Vec<String>,
    /// How many make the command fail.
    pub failing: usize,
    pub suppressions: Suppressions,
    pub units: Vec<Unit<At>>,
    /// Those for the file.
    pub settings: Settings,
    /// The findings as diagnostics for --json, in the order of `lines`.
    pub diagnostics: Vec<Value>,
    /// What it has by WITH DATA from other sources, whose findings are theirs.
    copied: Copied,
}

/// Whether the finding is in the source of another class, whose data this one has by WITH DATA.
fn is_of_another(copied: &Copied, f: &Finding) -> bool {
    f.place.as_ref().is_some_and(|p| copied.has(p.resource.as_deref(), p.line, p.column))
}

/// The errors and uncertain findings of `check` as it prints them, and the remarks as findings.
#[allow(clippy::too_many_arguments)]
pub fn file(source: &Path, tree: &Rc<Tree>, model: &Model, copied: Copied, settings: Settings, paths: &crate::json::Paths, schema: Option<&mut dyn Schema>) -> Result<File, String> {
    let mut suppressions = Suppressions::of(tree, model);
    let (mut lines, mut diagnostics, mut failing) = (Vec::new(), Vec::new(), 0);
    for i in model.programs.iter().flat_map(|p| &p.issues).filter(|i| !i.certainty.is_remark()) {
        lines.push(crate::semantic::issue_line(&crate::semantic::place(source, &i.node), i.certainty, i.id, &i.text));
        failing += usize::from(i.certainty == Certainty::Sure);
        diagnostics.push(crate::semantic::json_finding(i.certainty, i.id, &i.text, paths.node(source, &i.node)));
    }
    let mut found = cobaltite_lint::remarks(model, &settings, &mut suppressions);
    found.extend(cobaltite_lint::syntax(tree, &settings, &mut suppressions));
    found.extend(cobaltite_lint::model_rules_with_schema(model, &settings, &mut suppressions, schema)?);
    for f in found.into_iter().filter(|f| !is_of_another(&copied, f)) {
        failing += usize::from(f.severity.fails());
        lines.push(line(source, &f));
        diagnostics.push(paths.lint_finding(source, &f));
    }
    let at = |n: &Rc<Tree>| (crate::semantic::place(source, n), Place::of_node(n));
    let units = summarize(model).iter().map(|u| u.at(&at)).collect();
    Ok(File { lines, failing, suppressions, units, settings, diagnostics, copied })
}

/// The findings of the calls between the files, and then the suppressions which turned off nothing:
/// each by the settings of the file it is in.
pub fn between(sources: &[&Path], files: &mut [File], paths: &crate::json::Paths) -> (Vec<String>, usize, Vec<Value>) {
    let units: Vec<Vec<Unit<At>>> = files.iter_mut().map(|f| std::mem::take(&mut f.units)).collect();
    let (mut lines, mut diagnostics, mut failing) = (Vec::new(), Vec::new(), 0);
    for (index, found) in link(&units).into_iter().enumerate() {
        for f in found {
            let ((printed, place), text) = (f.place, f.text);
            match f.certainty {
                Certainty::Sure | Certainty::Unsure => {
                    failing += usize::from(f.certainty == Certainty::Sure);
                    diagnostics.push(crate::semantic::json_finding(f.certainty, f.id, &text, paths.place(sources[index], place.as_ref())));
                    lines.push(crate::semantic::issue_line(&printed, f.certainty, f.id, &text));
                }
                Certainty::Remark => {
                    let File { settings, suppressions, .. } = &mut files[index];
                    if let Some(f) = cobaltite_lint::finding(f.id, text, place, settings, suppressions) {
                        failing += usize::from(f.severity.fails());
                        diagnostics.push(paths.lint_finding(sources[index], &f));
                        lines.push(line(sources[index], &f));
                    }
                }
            }
        }
    }
    for (source, file) in sources.iter().zip(files.iter()) {
        for f in file.suppressions.findings(&file.settings).into_iter().filter(|f| !is_of_another(&file.copied, f)) {
            failing += usize::from(f.severity.fails());
            diagnostics.push(paths.lint_finding(source, &f));
            lines.push(line(source, &f));
        }
    }
    (lines, failing, diagnostics)
}

/// `file:line:column: severity: text [ID]`, the file being a copybook where the place is in one.
fn line(source: &Path, f: &Finding) -> String {
    let at = match &f.place {
        None => source.display().to_string(),
        Some(p) => {
            let file = p.resource.as_deref().map_or_else(|| source.display().to_string(), str::to_string);
            format!("{file}:{}:{}", p.line, p.column)
        }
    };
    format!("{at}: {}: {} [{}]", f.severity, f.text, code(f.rule))
}

/// The code of a rule by its name, as the output gives it: `SQL003` for `lint.sql.no-where`.
pub fn code(name: &str) -> &str {
    cobaltite_lint::rule(name).map_or(name, |r| r.code)
}
