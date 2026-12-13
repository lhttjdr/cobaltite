//! The command which translates programs to Java.

use std::path::Path;
use std::process::ExitCode;

use crate::{inputs, make_parser, report_messages, Options};

pub fn cmd_java(o: &Options) -> ExitCode {
    if !o.storage_known {
        eprintln!("The storage rules of {} are not known.", o.syntax.title);
        return ExitCode::from(2);
    }
    let files = match inputs(o, 0) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let parser = match make_parser(o, false) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let utf8 = cobaltite_core::util::source_encoding().is_none_or(|e| matches!(e.to_lowercase().as_str(), "utf-8" | "utf8"));
    let report = |e: &cobaltite_java::Error, kind: &str| {
        let first: &Path = files[0].as_ref();
        let place = e.position.file.as_deref().map_or_else(|| first.display().to_string(), str::to_string);
        eprintln!("{place}:{}:{}: {kind}{}", e.position.line, e.position.column, e.text);
    };
    let (mut models, mut code) = (Vec::new(), 0);
    for file in &files {
        let results = match parser.parse_file(file) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {}", file.display(), e);
                return ExitCode::from(3);
            }
        };
        report_messages(file, &results);
        let Some(tree) = results.tree.as_ref().filter(|_| results.valid) else {
            eprintln!("Could not parse {}", file.display());
            code = 1;
            continue;
        };
        if o.strict && !o.syntax.check(&results.dialect_uses, Some(tree)).is_empty() {
            code = 1;
            continue;
        }
        let model = cobaltite_semantics::analyze(tree, cobaltite_semantics::Options { rules: o.rules.clone(), ..Default::default() });
        models.push(model);
    }
    if code != 0 {
        return ExitCode::from(code);
    }
    // All together, as they can call each other.
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let classes = match cobaltite_java::translate(&all, cobaltite_java::Options { rules: o.rules.clone(), utf8 }) {
        Ok(classes) => classes,
        Err(errors) => {
            errors.iter().for_each(|e| report(e, ""));
            return ExitCode::from(1);
        }
    };
    classes.iter().flat_map(|c| &c.notes).for_each(|n| report(n, "note: "));
    let Some(folder) = &o.output else {
        classes.iter().for_each(|c| print!("{}", c.source));
        return ExitCode::SUCCESS;
    };
    let mut written = std::fs::create_dir_all(folder);
    let runtime = (!classes.is_empty()).then_some(("Cobol", cobaltite_java::RUNTIME));
    let files = classes.iter().any(|c| c.uses_files).then_some(("CobolFile", cobaltite_java::FILES));
    let all = classes.iter().map(|c| (c.name.as_str(), c.source.as_str())).chain(runtime).chain(files);
    for (name, source) in all {
        written = written.and_then(|()| std::fs::write(folder.join(format!("{name}.java")), source));
    }
    if let Err(e) = written {
        eprintln!("{}: {e}", folder.display());
        return ExitCode::from(3);
    }
    ExitCode::SUCCESS
}
