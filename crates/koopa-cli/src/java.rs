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
    let utf8 = koopa_core::util::source_encoding().is_none_or(|e| matches!(e.to_lowercase().as_str(), "utf-8" | "utf8"));
    let report = |file: &Path, e: &koopa_java::Error, kind: &str| {
        let place = e.position.file.as_deref().map_or_else(|| file.display().to_string(), str::to_string);
        eprintln!("{place}:{}:{}: {kind}{}", e.position.line, e.position.column, e.text);
    };
    let (mut classes, mut code) = (Vec::new(), 0);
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
        let model = koopa_semantics::analyze(tree, koopa_semantics::Options { dialect: o.dialect, ..Default::default() });
        match koopa_java::translate(&model, koopa_java::Options { dialect: o.dialect, utf8 }) {
            Ok(all) => {
                for c in all {
                    c.notes.iter().for_each(|n| report(file, n, "note: "));
                    classes.push(c);
                }
            }
            Err(errors) => {
                errors.iter().for_each(|e| report(file, e, ""));
                code = 1;
            }
        }
    }
    let mut names: Vec<&str> = classes.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    if let Some(two) = names.windows(2).find(|w| w[0].eq_ignore_ascii_case(w[1])) {
        eprintln!("There are several programs for the class {}.", two[0]);
        return ExitCode::from(1);
    }
    let Some(folder) = &o.output else {
        classes.iter().for_each(|c| print!("{}", c.source));
        return ExitCode::from(code);
    };
    let mut written = std::fs::create_dir_all(folder);
    let runtime = ("Cobol", koopa_java::RUNTIME);
    let all = classes.iter().map(|c| (c.name.as_str(), c.source.as_str())).chain((!classes.is_empty()).then_some(runtime));
    for (name, source) in all {
        written = written.and_then(|()| std::fs::write(folder.join(format!("{name}.java")), source));
    }
    if let Err(e) = written {
        eprintln!("{}: {e}", folder.display());
        return ExitCode::from(3);
    }
    ExitCode::from(code)
}
