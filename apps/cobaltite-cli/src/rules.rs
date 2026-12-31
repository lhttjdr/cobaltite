//! `rules`: what the rules of a compiler are and how each is known, and the options of Pro*COBOL in force with where each
//! is from. The precompiler shows "the complete option set, along with current values" for `procob ?` (Programmer's Guide 26,
//! 14.3.3; 10.2, 14-4), but not where a value is from.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_parser::CodeTarget;
use cobaltite_rules::oracle::{in_force, OracleOptions};
use cobaltite_rules::oracle_config::Source;
use cobaltite_rules::{Has, Known};
use serde_json::{json, Value};

use crate::reading::{Failed, Reading, Shared};
use crate::{config_for, inputs, json as output, storage_unknown, Options, Purpose};

/// An option as it is shown.
struct Shown {
    name: &'static str,
    value: Option<String>,
    /// The point which is met in place of a value, see [`cobaltite_rules::oracle::InForce::unspecified`].
    unspecified: Option<&'static str>,
    /// `None` for the default.
    source: Option<Source>,
    /// The value of MODE, where that gives the value.
    by_mode: Option<String>,
}

/// An `EXEC ORACLE OPTION` of a source: the option, its value and its position, as `--json` has it.
struct Inline {
    name: String,
    value: String,
    position: Value,
}

/// A source with what is in force for it; without a version Pro*COBOL is not its precompiler.
struct OfFile {
    file: PathBuf,
    version: Option<String>,
    options: Vec<Shown>,
    inline: Vec<Inline>,
}

pub fn cmd_rules(o: &Options) -> ExitCode {
    let (text, code) = match shown(o) {
        Ok(found) => found,
        Err(Failed(why, code)) => {
            if !why.is_empty() {
                eprintln!("{why}");
            }
            return ExitCode::from(code);
        }
    };
    if std::io::stdout().write_all(text.as_bytes()).is_err() { ExitCode::from(output::exit::IO) } else { ExitCode::from(code) }
}

/// What is printed, and the exit code.
fn shown(o: &Options) -> Result<(String, u8), Failed> {
    let of_project = o.project.is_some();
    if let Some(key) = &o.why {
        return why(o, key).map(|text| (text, output::exit::SUCCESS)).map_err(|text| Failed(text, output::exit::USAGE));
    }
    if !of_project && !o.storage_known {
        return Err(Failed(storage_unknown(o).to_string(), output::exit::USAGE));
    }
    let version = o.syntax.pro_cobol.filter(|_| !of_project);
    let options = match version {
        Some(version) => options_of(&o.option_sources, version),
        None => Vec::new(),
    };
    let (files, code) = if of_project || version.is_some() && !o.args.is_empty() { of_files(o)? } else { (Vec::new(), output::exit::SUCCESS) };
    if o.json {
        return Ok((format!("{}\n", document(o, version, &options, &files, code)), code));
    }
    let mut text = if of_project { String::new() } else { rules_text(o) };
    if let Some(version) = version {
        text += &format!("\nOptions of Pro*COBOL {version}:\n{}", options_text(&options));
    }
    for f in &files {
        let name = f.file.display();
        if of_project {
            let empty = if text.is_empty() { "" } else { "\n" };
            text += &match &f.version {
                Some(version) => format!("{empty}Options of Pro*COBOL {version} for {name}:\n{}", options_text(&f.options)),
                None => format!("{empty}No Pro*COBOL for {name}.\n"),
            };
        }
        if !f.inline.is_empty() {
            text += &format!("\nEXEC ORACLE OPTION in {name}, from its line on:\n");
            for i in &f.inline {
                text += &format!("{}  {}  {}:{}\n", i.name, i.value, i.position["file"].as_str().unwrap_or_default(), i.position["line"]);
            }
        }
    }
    Ok((text, code))
}

/// `--why`: where the value of a rule, of each rule of a section, or a directive is from.
fn why(o: &Options, key: &str) -> Result<String, String> {
    if o.project.is_some() {
        return Err("--why cannot be used together with --project, whose files can have different rules: give --dialect and --rules.".into());
    }
    if let Some(source) = o.args.first() {
        return Err(format!("rules --why takes no sources: {source}"));
    }
    let section = format!("{key}.");
    let missing = o.rules.missing();
    let mut keys = o.rules.keys_in_files();
    keys.extend(o.rules.known.keys().map(String::as_str));
    keys.extend(missing.iter().copied());
    keys.retain(|k| *k == key || k.starts_with(&section));
    let directives = if keys.is_empty() { o.rules.directive_origins(key) } else { Vec::new() };
    if keys.is_empty() && directives.is_empty() {
        return Err(format!("--why {key}: no rule, no section of rules and no directive of which a rule file says anything. `cobaltite rules` lists the rules."));
    }
    if !keys.is_empty() && !o.storage_known {
        return Err(storage_unknown(o).to_string());
    }
    let release = o.rules.full_release().unwrap_or_else(|| o.rules.name.clone());
    // Whether the pages on storage of this release were read: only for a version, and only what `storage` has depends on it.
    let checked = o.rules.syntax.as_deref().filter(|s| s.contains(':') && keys.iter().any(|k| k.starts_with("storage."))).map(cobaltite_rules::storage_checked);
    if o.json {
        let mut all: Vec<Value> = keys.iter().map(|key| rule_json(o, key)).collect();
        all.extend(directives.first().map(|first| {
            let from = directives.iter().map(|d| {
                let values = d.values.iter().map(|(value, has)| has_json(json!({ "value": value }), has)).collect::<Vec<_>>();
                has_json(json!({ "file": d.file, "line": d.line, "page": d.page, "values": values }), &d.has)
            });
            json!({ "directive": first.name, "from": from.collect::<Vec<_>>() })
        }));
        let document = json!({ "version": output::VERSION, "command": "rules", "release": release, "storage_checked": checked, "why": all, "exit": output::exit::SUCCESS });
        return Ok(format!("{document}\n"));
    }
    let mut text = format!("For {release}:\n");
    if checked == Some(false) {
        text += "The pages on storage of this release were not read: no difference is known, and it is not checked.\n";
    }
    for key in keys {
        let known = o.rules.known.get(key);
        text += &match known {
            Some(k) => format!("\n{key} = {}\n  evidence: {}\n", k.value, k.evidence.map_or("-", |e| e.name())),
            None => format!("\n{key}: no value\n"),
        };
        let from = o.rules.origins(key);
        if from.is_empty() {
            text += "  no file says it\n";
        }
        for (i, f) in from.iter().enumerate() {
            let since = f.since.as_ref().map(|s| format!(", from {s} on")).unwrap_or_default();
            let under = if i == 0 { String::new() } else { format!("in place of {} ", f.value) };
            text += &format!("  {under}from {}:{}{since}\n", f.file, f.line);
            if !f.comment.is_empty() {
                text += &format!("    {}\n", f.comment);
            }
        }
    }
    if let Some(first) = directives.first() {
        text += &format!("\n{}\n", first.name);
    }
    for d in &directives {
        text += &format!("  from {}:{}: {}\n", d.file, d.line, has_text(&d.has));
        if let Some(page) = d.page {
            text += &format!("    page: {page}\n");
        }
        for (value, has) in &d.values {
            text += &format!("    \"{value}\": {}\n", has_text(has));
        }
    }
    Ok(text)
}

fn has_text(has: &Has) -> String {
    match has {
        Has::Yes => "this release has it".to_string(),
        Has::No("") => "this release does not have it".to_string(),
        Has::No(why) => format!("this release does not have it, {why}"),
        Has::Untold(code, why) => format!("no page tells whether this release has it ({code}), {why}"),
        Has::NotSaid => "the file does not say whether this release has it".to_string(),
    }
}

/// `of` with `has`, `missing`, `untold` and `point`.
fn has_json(mut of: Value, has: &Has) -> Value {
    let (is_there, missing, untold, point) = match *has {
        Has::Yes => (Some(true), None, None, None),
        Has::No(why) => (Some(false), Some(why), None, None),
        Has::Untold(code, why) => (None, None, Some(why), Some(code)),
        Has::NotSaid => (None, None, None, None),
    };
    (of["has"], of["missing"], of["untold"], of["point"]) = (json!(is_there), json!(missing), json!(untold), json!(point));
    of
}

fn rule_json(o: &Options, key: &str) -> Value {
    let known = o.rules.known.get(key);
    let from: Vec<Value> = o.rules.origins(key).iter().map(|f| json!({ "value": f.value, "file": f.file, "line": f.line, "since": f.since, "comment": f.comment })).collect();
    json!({ "key": key, "value": known.map(|k| &k.value), "evidence": known.and_then(|k| k.evidence).map(|e| e.name()), "from": from })
}

fn rules_text(o: &Options) -> String {
    let widths = |of: fn((&String, &Known)) -> usize| o.rules.known.iter().map(of).max().unwrap_or_default();
    let width = widths(|(key, _)| key.len());
    let files = widths(|(_, k)| k.file.len());
    let mut text = String::new();
    for (key, k) in &o.rules.known {
        text += &format!("{key:<width$}  {:<8}  {:<files$}  {}\n", k.evidence.map_or("-", |e| e.name()), k.file, k.value);
    }
    for key in o.rules.missing() {
        text += &format!("{key:<width$}  ?\n");
    }
    text
}

fn options_text(options: &[Shown]) -> String {
    let value = |s: &Shown| s.value.clone().unwrap_or_else(|| s.unspecified.unwrap_or("-").into());
    let width = options.iter().map(|s| s.name.len()).max().unwrap_or_default();
    let values = options.iter().map(|s| value(s).chars().count()).max().unwrap_or_default();
    let mut text = String::new();
    for s in options {
        let source = match &s.source {
            None => "default".to_string(),
            Some(Source::File(file, line)) => format!("{}:{line}", file.display()),
            Some(Source::Cobsql) => "PREPROCESS(cobsql)".to_string(),
            Some(Source::Project) => cobaltite_project::FILE_NAME.to_string(),
            Some(Source::CommandLine) => "--precompiler-option".to_string(),
        };
        let by = s.by_mode.as_ref().map(|mode| format!("MODE={mode}, ")).unwrap_or_default();
        text += &format!("{:<width$}  {:<values$}  {by}{source}\n", s.name, value(s));
    }
    text
}

/// The options in force of these levels.
fn options_of(levels: &[Vec<(String, Source)>], version: &str) -> Vec<Shown> {
    let plain = plain(levels);
    let plain: Vec<&[String]> = plain.iter().map(Vec::as_slice).collect();
    in_force(&plain, version)
        .into_iter()
        .map(|i| Shown { name: i.name, value: i.value, unspecified: i.unspecified, source: i.given.map(|(level, place)| levels[level][place].1.clone()), by_mode: i.by_mode })
        .collect()
}

fn plain(levels: &[Vec<(String, Source)>]) -> Vec<Vec<String>> {
    levels.iter().map(|level| level.iter().map(|(option, _)| option.clone()).collect()).collect()
}

/// Reads the sources for their `EXEC ORACLE OPTION`, with the options of each in a project.
fn of_files(o: &Options) -> Result<(Vec<OfFile>, u8), Failed> {
    // It has told what is wrong.
    let files = inputs(o, 0).map_err(|_| Failed(String::new(), if o.args.is_empty() { output::exit::USAGE } else { output::exit::IO }))?;
    let Some(first) = files.first() else { return Ok((Vec::new(), output::exit::SUCCESS)) };
    let paths = output::Paths::new(o.project.as_deref());
    let shared = Shared::new(o, first)?;
    let mut reading = Reading::shared(o, &shared, config_for(o, false, Purpose::Analysis, CodeTarget::Native), false)?;
    let mut found = Vec::new();
    let mut code = output::exit::SUCCESS;
    for file in files {
        let mut of_file = OfFile { version: None, options: Vec::new(), inline: Vec::new(), file };
        if let Shared::Project { project, .. } = &shared {
            let wrong = |why: String| Failed(format!("{}: {why}", of_file.file.display()), output::exit::USAGE);
            let full = crate::run::full_name(&of_file.file);
            let Some((version, levels)) = project.precompiler_option_sources(Path::new(&*full), &o.precompiler_options).map_err(wrong)? else {
                found.push(of_file);
                continue;
            };
            // What the options of the project and the command line have wrong is told, not shown.
            let texts = plain(&levels);
            let texts: Vec<&[String]> = texts.iter().map(Vec::as_slice).collect();
            let release = cobaltite_rules::oracle::release_of(&version).unwrap_or(u16::MAX);
            OracleOptions::of(&texts).and_then(|options| options.for_release(&texts, release)).map_err(wrong)?;
            of_file.options = options_of(&levels, &version);
            of_file.version = Some(version);
        } else {
            of_file.version = o.syntax.pro_cobol.map(str::to_string);
        }
        let results = reading.read(o, &of_file.file)?.results;
        if !results.valid {
            eprintln!("{}: not parsed, so EXEC ORACLE OPTION may be missing here; see check", of_file.file.display());
            code = output::exit::FOUND;
        }
        if let Some(tree) = &results.tree {
            inline(tree, &paths, &of_file.file, &mut of_file.inline);
        }
        found.push(of_file);
    }
    Ok((found, code))
}

/// The options of `EXEC ORACLE OPTION` in the order of the source, USERID without its password.
fn inline(node: &Rc<Tree>, paths: &output::Paths, source: &Path, out: &mut Vec<Inline>) {
    if let Some((name, value)) = cobaltite_semantics::oracle_option(node) {
        let value = if name == "USERID" { "...".to_string() } else { value };
        out.push(Inline { name, value, position: paths.node(source, node) });
        return;
    }
    for child in node.children() {
        inline(&child, paths, source, out);
    }
}

/// For `--json` (docs/using/json.md, "The document of rules").
fn document(o: &Options, version: Option<&str>, options: &[Shown], files: &[OfFile], code: u8) -> Value {
    let paths = output::Paths::new(o.project.as_deref());
    let options: Vec<Value> = options.iter().map(|s| option_json(s, &paths)).collect();
    let list = |f: &OfFile| {
        // Without a project those above hold for each.
        let of_file: Vec<Value> = match o.project {
            Some(_) => f.options.iter().map(|s| option_json(s, &paths)).collect(),
            None => options.clone(),
        };
        let inline: Vec<Value> = f.inline.iter().map(|i| json!({ "name": i.name, "value": i.value, "position": i.position })).collect();
        json!({
            "file": paths.name(&f.file.to_string_lossy()),
            "pro_cobol": f.version,
            "options": of_file,
            "inline": inline,
        })
    };
    let mut document = json!({ "version": output::VERSION, "command": "rules", "files": files.iter().map(list).collect::<Vec<_>>(), "exit": code });
    if o.project.is_none() {
        let known = |(key, k): (&String, &Known)| json!({ "key": key, "value": k.value.to_string(), "evidence": k.evidence.map(|e| e.name()), "file": k.file });
        document["rules"] = o.rules.known.iter().map(known).collect();
        document["missing"] = json!(o.rules.missing());
        document["pro_cobol"] = json!(version);
        document["options"] = json!(options);
    }
    document
}

fn option_json(s: &Shown, paths: &output::Paths) -> Value {
    let source = match &s.source {
        None => "default",
        Some(Source::File(..)) => "file",
        Some(Source::Cobsql) => "cobsql",
        Some(Source::Project) => "project",
        Some(Source::CommandLine) => "command-line",
    };
    let mut option = json!({ "name": s.name, "value": s.value, "source": source });
    if let Some(Source::File(file, line)) = &s.source {
        option["file"] = json!(paths.name(&file.to_string_lossy()));
        option["line"] = json!(line);
    }
    if let Some(mode) = &s.by_mode {
        option["by_mode"] = json!(mode);
    }
    if let Some(point) = s.unspecified {
        option["unspecified"] = json!(point);
    }
    option
}
