//! The command which translates programs to Java.

use std::path::Path;
use std::process::ExitCode;

use cobaltite_rules::unspecified::Notice;

use crate::json::Sink;
use crate::run::{from_here, Reader};
use crate::terminal::complain;
use crate::{inputs, Options};

pub fn cmd_java(o: &Options) -> ExitCode {
    java(o).unwrap_or_else(|code| code)
}

fn java(o: &Options) -> Result<ExitCode, ExitCode> {
    let classes = translated(o, false).map_err(|(code, _)| code)?;
    let Some(folder) = &o.output else {
        classes.iter().for_each(|c| print!("{}", c.source));
        return Ok(ExitCode::SUCCESS);
    };
    write(&classes, folder)?;
    if o.classes {
        // javac compiles them, and each class gets the lines of COBOL in it (SMAP of JSR-45).
        let mut files: Vec<String> = classes.iter().map(|c| format!("{}.java", c.name)).collect();
        files.extend(cobaltite_java::runtime(&classes).into_iter().map(|(name, _)| format!("{name}.java")));
        let made = std::process::Command::new("javac").args(["-encoding", "UTF-8", "-nowarn", "-d", "."]).args(&files).current_dir(folder).output();
        match made {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                complain(&format!("javac failed ({}): {}", out.status, String::from_utf8_lossy(&out.stderr)));
                return Err(ExitCode::from(3));
            }
            Err(e) => {
                complain(&format!("javac: {e}"));
                return Err(ExitCode::from(3));
            }
        }
        if let Err(e) = cobaltite_java::smap::inject_folder(folder, &classes) {
            complain(&format!("{}: {e}", folder.display()));
            return Err(ExitCode::from(3));
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// The classes of the programs, after the notes are told; if they cannot be made, the exit code,
/// and whether all that was wrong is what Java does not do. With `unit_test`, the first program is
/// a test suite of the Micro Focus Unit Testing Framework, see [`cobaltite_java::Options::unit_test`].
pub fn translated(o: &Options, unit_test: bool) -> Result<Vec<cobaltite_java::Class>, (ExitCode, bool)> {
    translated_into(o, unit_test, &mut Sink::Text)
}

/// As [`translated`], telling `sink` what is wrong or refused, and the points which the policy accepted. Only text has the
/// notes, which refuse nothing.
pub fn translated_into(o: &Options, unit_test: bool, sink: &mut Sink) -> Result<Vec<cobaltite_java::Class>, (ExitCode, bool)> {
    let mut reader = Reader::new(o, cobaltite_parser::CodeTarget::Jvm).map_err(|c| (c, false))?;
    let files = inputs(o, 0).map_err(|c| (c, false))?;
    let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    let told = |e: &cobaltite_java::Error, kind: &str| {
        // The name of a source as it was given.
        let place = match e.position.file.as_deref() {
            None => names[0].clone(),
            Some(file) if names.iter().any(|n| n == file) => file.to_string(),
            Some(file) => from_here(file),
        };
        format!("{place}:{}:{}: {kind}{}", e.position.line, e.position.column, e.text)
    };
    let (mut sources, mut code) = (Vec::new(), 0);
    for file in &files {
        match reader.read(file, sink).map_err(|c| (c, false))? {
            Some(source) => sources.push((file, source)),
            None => code = 1,
        }
        // The points no manual settles which the policy accepted while the lines were read, as a tab in a line
        // of EXEC SQL (cobaltite_rules::oracle::TAB_IN_SQL_LINE): a warning each, as `run` gives them.
        for (notice, _) in cobaltite_rules::unspecified::take_reached() {
            warn(sink, file, &notice);
        }
    }
    if code != 0 {
        return Err((ExitCode::from(code), false));
    }
    // `inputs` gives at least one.
    let Some((_, first)) = sources.first() else { return Err((ExitCode::from(2), false)) };
    // Each file by its own settings of the project, as `run` reads it: its dialect, rules and encoding.
    let model = |s: &crate::run::Source| cobaltite_semantics::analyze(&s.tree, cobaltite_semantics::Options { rules: s.rules.clone(), hirdb: s.hirdb, pro_cobol: s.pro_cobol, open_esql: s.open_esql, oracle: s.oracle, directives: s.directives.clone(), source_bytes: s.source_bytes.clone(), encoding: Some(s.encoding.clone()), ..Default::default() });
    // The points no manual settles which the analysis of each file accepted (as INVOKED in a call prototype, UCA017), with
    // the name of the file: told below with those which its lowering accepted, file by file, as `run` tells them.
    let mut noticed: Vec<Vec<Notice>> = Vec::new();
    let models: Vec<cobaltite_semantics::Model> = sources
        .iter()
        .map(|(_, s)| {
            let made = model(s);
            noticed.push(cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n).collect());
            made
        })
        .collect();
    // The literals of each are lowered in the encoding of its file, named as it was written, as messages name it.
    let encodings = sources.iter().map(|(_, s)| cobaltite_java::SourceEncoding { utf8: s.utf8, name: s.encoding_name.clone() }).collect();
    // All together, as they can call each other.
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let options = cobaltite_java::Options { utf8: first.utf8, switches: o.switches.clone().unwrap_or_default(), unit_test, files: names.clone(), encodings };
    let (made, accepted) = cobaltite_java::translate_noting(&all, options);
    // The warnings of each file, those of the run-time rules among them: once for each file and point, as `run` gives
    // them, also when the translation fails (docs/unspecified-behaviour.md).
    for (k, name) in names.iter().enumerate() {
        noticed.get(k).into_iter().flatten().for_each(|notice| warn(sink, &files[k], notice));
        accepted.iter().filter(|(file, _)| file == name).for_each(|(_, notice)| warn(sink, &files[k], notice));
    }
    if made.is_ok() {
        models.iter().zip(&files).for_each(|(model, file)| crate::run::warn_of_sqlca_copies(model, file, sink));
    }
    let classes = match made {
        Ok(classes) => classes,
        Err(errors) => {
            for e in &errors {
                // The source which it is in, also for a place in a copybook, as the outermost COPY statement has it.
                let outermost = std::iter::successors(Some(&e.position), |p| p.copied_at.as_deref()).last().and_then(|p| p.file.as_deref());
                let k = names.iter().position(|n| Some(n.as_str()) == outermost).unwrap_or(0);
                crate::refusals::tell(sink, &told(e, ""), e, &files[k], &sources[k].1.rules.unspecified);
            }
            let refused = errors.iter().all(|e| e.text.starts_with("not supported"));
            return Err((ExitCode::from(1), refused));
        }
    };
    if let Sink::Text = sink {
        classes.iter().flat_map(|c| &c.notes).for_each(|n| eprintln!("{}", told(n, "note: ")));
    }
    Ok(classes)
}

/// A point no manual settles which the policy accepted, as `run` warns of it.
fn warn(sink: &mut Sink, file: &Path, notice: &Notice) {
    let line = format!("{}: warning: {}", file.display(), notice.text);
    sink.made(&line, false, |p| cobaltite_cli::unspecified::noticed(notice, p.file(file)));
}

/// Writes the classes, and the runtime which they need, to `folder`.
pub fn write(classes: &[cobaltite_java::Class], folder: &Path) -> Result<(), ExitCode> {
    let mut written = std::fs::create_dir_all(folder);
    let runtime = cobaltite_java::runtime(classes);
    let all = classes.iter().map(|c| (c.name.as_str(), c.source.as_str())).chain(runtime);
    for (name, source) in all {
        written = written.and_then(|()| std::fs::write(folder.join(format!("{name}.java")), source));
    }
    if let Err(e) = written {
        complain(&format!("{}: {e}", folder.display()));
        return Err(ExitCode::from(3));
    }
    Ok(())
}
