//! The command which translates programs to Java.

use std::path::Path;
use std::process::ExitCode;

use cobaltite_rules::unspecified::Notice;

use crate::json::Sink;
use crate::run::{from_here, Reader};
use crate::targets::{self, Made};
use crate::terminal::complain;
use crate::{inputs, Options};

pub fn cmd_java(o: &Options) -> ExitCode {
    java(o).unwrap_or_else(|code| code)
}

/// Takes the options of a Java agent (`-javaagent:`) out of `JAVA_TOOL_OPTIONS` and `_JAVA_OPTIONS` of a `javac` which cobaltite starts:
/// the agent is that of the programs which the user measures, not of cobaltite's compiler.
pub(crate) fn without_javaagent(command: &mut std::process::Command) {
    for variable in ["JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS"] {
        let Ok(value) = std::env::var(variable) else { continue };
        let kept: Vec<&str> = value.split_whitespace().filter(|o| !o.starts_with("-javaagent:")).collect();
        if kept.len() == value.split_whitespace().count() {
            continue;
        }
        if kept.is_empty() {
            command.env_remove(variable);
        } else {
            command.env(variable, kept.join(" "));
        }
    }
}

fn java(o: &Options) -> Result<ExitCode, ExitCode> {
    let classes = translated(o, false).map_err(|(code, _)| code)?;
    let Some(folder) = &o.output else {
        classes.iter().for_each(|c| print!("{}", c.source));
        return Ok(ExitCode::SUCCESS);
    };
    write(&classes, folder, o.classes)?;
    if o.classes {
        // javac compiles them, and each class gets the lines of COBOL in it (SMAP of JSR-45).
        let mut files: Vec<String> = classes.iter().map(|c| format!("{}.java", c.name)).collect();
        files.extend(cobaltite_java::runtime(&classes).into_iter().map(|(name, _)| format!("{name}.java")));
        let mut made = std::process::Command::new("javac");
        without_javaagent(&mut made);
        let made = made.args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]).args(&files).current_dir(folder).output();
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
    translated_into(o, unit_test, true, &mut Sink::Text)
}

/// As [`translated`], telling `sink` what is wrong or refused, and the points which the policy accepted. Only text has the
/// notes, which refuse nothing. `starts`: the first program starts the run; not for `check`, which does not know that.
pub fn translated_into(o: &Options, unit_test: bool, starts: bool, sink: &mut Sink) -> Result<Vec<cobaltite_java::Class>, (ExitCode, bool)> {
    let mut reader = Reader::new(o, cobaltite_parser::CodeTarget::Jvm).map_err(|c| (c, false))?;
    let files = inputs(o, 0).map_err(|c| (c, false))?;
    let (mut sources, mut code) = (Vec::new(), 0);
    for file in &files {
        match reader.read(file, sink).map_err(|c| (c, false))? {
            Some(source) => sources.push(source),
            None => code = 1,
        }
        let read = cobaltite_rules::unspecified::take_reached();
        noticed_while_read(read.iter().map(|(n, _)| n), file, sink);
    }
    if code != 0 {
        return Err((ExitCode::from(code), false));
    }
    // As `run` does, before a source is analysed: its names can be those of the data which its classes get.
    let (mut trees, mut analysed) = (Vec::new(), Vec::new());
    for (k, (source, file)) in sources.into_iter().zip(&files).enumerate() {
        if crate::run::has_data_of_classes(&trees, &source.tree, file, sink) {
            trees.push(source.tree.clone());
            analysed.push(Analysed::new(source, file, unit_test && k == 0, k > 0));
        } else {
            code = 1;
        }
    }
    if code != 0 {
        return Err((ExitCode::from(code), false));
    }
    translated_from(o, unit_test, starts, &files, analysed, sink)
}

/// The points no manual settles which the policy accepted while the lines of a file were read, as a tab in a line of
/// EXEC SQL (cobaltite_rules::oracle::TAB_IN_SQL_LINE): a warning each, as `run` gives them.
pub fn noticed_while_read<'n>(notices: impl Iterator<Item = &'n Notice>, file: &Path, sink: &mut Sink) {
    notices.for_each(|n| warn(sink, file, n));
}

/// A source, analysed and lowered for [`translated_from`].
pub struct Analysed {
    source: crate::run::Source,
    model: cobaltite_semantics::Model,
    /// The points no manual settles which its analysis accepted (as INVOKED in a call prototype, UCA017), told with those
    /// which its lowering accepted, file by file, as `run` tells them.
    noticed: Vec<Notice>,
    lowered: cobaltite_java::Lowering,
}

impl Analysed {
    /// By its own settings of the project, as `run` reads it: its dialect, rules and encoding.
    /// With `has_suite` its first program is a test suite. `is_later`: another source comes before it.
    pub fn new(s: crate::run::Source, file: &Path, has_suite: bool, is_later: bool) -> Analysed {
        let options = cobaltite_semantics::Options { rules: s.rules.clone(), hirdb: s.hirdb, db2: s.db2, pro_cobol: s.pro_cobol, open_esql: s.open_esql, oracle: s.oracle, directives: s.directives.clone(), source_bytes: s.source_bytes.clone(), encoding: Some(s.encoding.clone()), byte_order_mark: None, initialized: false, transactions: std::sync::Arc::default() };
        let model = crate::run::model_of(&s.tree, options, is_later);
        let noticed = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n).collect();
        let lowered = cobaltite_java::lowered(&model, s.utf8, Some(&encoding_of(&s)), Some(&file.display().to_string()), has_suite);
        // The programs have those which lowering accepted.
        cobaltite_rules::unspecified::take_reached();
        Analysed { source: s, model, noticed, lowered }
    }
}

/// The literals of a source are lowered in the encoding of its file, named as it was written, as messages name it.
fn encoding_of(s: &crate::run::Source) -> cobaltite_java::SourceEncoding {
    cobaltite_java::SourceEncoding { utf8: s.utf8, name: s.encoding_name.clone() }
}

/// As [`translated_into`], of the files, each read, analysed and lowered.
pub fn translated_from(o: &Options, unit_test: bool, starts: bool, files: &[std::path::PathBuf], all: Vec<Analysed>, sink: &mut Sink) -> Result<Vec<cobaltite_java::Class>, (ExitCode, bool)> {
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
    let reported: Vec<Vec<cobaltite_ir::Error>> =
        all.iter().map(|a| a.lowered.iter().flatten().flat_map(|p| p.reported.iter().cloned()).collect()).collect();
    // `inputs` gives at least one.
    let Some(utf8) = all.first().map(|a| a.source.utf8) else { return Err((ExitCode::from(2), false)) };
    let encodings = all.iter().map(|a| encoding_of(&a.source)).collect();
    let (mut sources, mut models, mut noticed, mut lowered) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for a in all {
        sources.push(a.source);
        models.push(a.model);
        noticed.push(a.noticed);
        lowered.push(a.lowered);
    }
    let (missing, not_given, of_routines) = missing(&lowered);
    // As `compile` tells it when it compiles; `test` has told it before.
    let assumed = match sink {
        Sink::Text if !unit_test => crate::run::assumed(models.iter(), lowered.iter().flat_map(|f| f.as_deref().unwrap_or_default())),
        _ => None,
    };
    // All together, as they can call each other.
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let options = cobaltite_java::Options { utf8, switches: o.switches.clone().unwrap_or_default(), unit_test, is_part: !starts, files: names.clone(), encodings };
    let (made, accepted) = cobaltite_java::translate_lowered(&all, lowered, options);
    // The warnings of each file, those of the run-time rules among them: once for each file and point, as `run` gives
    // them, also when the translation fails (docs/unspecified-behaviour.md).
    for (k, name) in names.iter().enumerate() {
        noticed.get(k).into_iter().flatten().for_each(|notice| warn(sink, &files[k], notice));
        accepted.iter().filter(|(file, _)| file == name).for_each(|(_, notice)| warn(sink, &files[k], notice));
    }
    // As `run` and `compile` name them before the first statement.
    for (k, position, text) in &missing {
        let file = position.file.as_deref().map_or_else(|| names[*k].clone(), from_here);
        let line = format!("{file}:{}:{}: warning: {text}", position.line, position.column);
        sink.warning(&line, "library", cobaltite_semantics::ids::RUN_LIBRARY, text, |paths| crate::json::ir_position(paths, &files[*k], position));
    }
    for (k, position, text) in &not_given {
        let file = position.file.as_deref().map_or_else(|| names[*k].clone(), from_here);
        let line = format!("{file}:{}:{}: warning: {text}", position.line, position.column);
        sink.warning(&line, "uncertain", cobaltite_semantics::ids::RUN_NOT_GIVEN, text, |paths| crate::json::ir_position(paths, &files[*k], position));
    }
    for (k, position, text) in &of_routines {
        let file = position.file.as_deref().map_or_else(|| names[*k].clone(), from_here);
        let line = format!("{file}:{}:{}: warning: {text}", position.line, position.column);
        sink.warning(&line, "not-executable", cobaltite_semantics::ids::RUN_ROUTINE_ADDRESS, text, |paths| crate::json::ir_position(paths, &files[*k], position));
    }
    if made.is_ok() {
        reported.iter().zip(files).for_each(|(errors, file)| crate::run::tell_reported(errors.iter(), file, sink));
        models.iter().zip(files).for_each(|(model, file)| crate::run::warn_as_check(model, file, sink));
    } else {
        models.iter().zip(files).for_each(|(model, file)| crate::run::warn_of_text(model, file, sink));
    }
    let classes = match made {
        Ok(classes) => classes,
        Err(errors) => {
            for e in &errors {
                // The source which it is in, also for a place in a copybook, as the outermost COPY statement has it.
                let outermost = std::iter::successors(Some(&e.position), |p| p.copied_at.as_deref()).last().and_then(|p| p.file.as_deref());
                let k = names.iter().position(|n| Some(n.as_str()) == outermost).unwrap_or(0);
                crate::refusals::tell(sink, &told(e, ""), e, &files[k], &sources[k].rules.unspecified);
            }
            let refused = errors.iter().all(|e| e.text.starts_with("not supported"));
            return Err((ExitCode::from(1), refused));
        }
    };
    if let Some(text) = &assumed {
        crate::run::tell_assumed(text, sink);
    }
    if let Sink::Text = sink {
        classes.iter().flat_map(|c| &c.notes).for_each(|n| eprintln!("{}", told(n, "note: ")));
    }
    Ok(classes)
}

/// A warning of a statement before the run: the number of the file, the position and the text.
type Warned = Vec<(usize, cobaltite_ir::Position, String)>;

/// The CALLs, SET ... TO ENTRY and ADDRESS OF PROGRAM of routines of the library which Cobaltite does not have, and [MF] the ADDRESS OF PROGRAM
/// which are NULL, as no such program was given, and the SET ... TO ENTRY of a routine of the run-time system, in the programs of each file. Not those of a program or an entry point in another file.
fn missing(files: &[cobaltite_java::Lowering]) -> (Warned, Warned, Warned) {
    let all: Vec<&[cobaltite_ir::Program]> = files.iter().map(|f| f.as_deref().unwrap_or_default()).collect();
    let file_of = |program: usize| {
        let ends = all.iter().scan(0, |end, f| {
            *end += f.len();
            Some(*end)
        });
        ends.take_while(|end| *end <= program).count()
    };
    let of_files = |found: Warned| found.into_iter().map(|(program, position, text)| (file_of(program), position, text)).collect();
    let is_routine = |_: &cobaltite_ir::Program, name: &str| cobaltite_interp::description::services::no_address(name).is_some();
    let of_routines = cobaltite_ir::programs::addresses_of_routines(&all, &|_, _| false, &cobaltite_interp::description::services::warned_of_entry);
    (of_files(cobaltite_ir::programs::missing_routines(&all, &|_, _| false)), of_files(cobaltite_ir::programs::missing_programs(&all, &is_routine)), of_files(of_routines))
}

/// A point no manual settles which the policy accepted, as `run` warns of it.
fn warn(sink: &mut Sink, file: &Path, notice: &Notice) {
    let line = format!("{}: warning: {}", file.display(), notice.text);
    sink.made(&line, false, |p| cobaltite_cli::unspecified::noticed(notice, p.file(file)));
}

/// An error if javac would write over a class file which is not from an earlier run: one without its Java source beside
/// it, which was found to be from cobaltite if it is there. `X$1.class` belongs to `X.java`.
fn classes_checked<S>(all: &[(std::path::PathBuf, S)], folder: &Path) -> Result<(), String> {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(class) = name.strip_suffix(".class") else { continue };
        let source = format!("{}.java", class.split('$').next().unwrap_or(class));
        let is_written = all.iter().filter_map(|(path, _)| path.file_name()).any(|n| if cfg!(any(windows, target_os = "macos")) { n.eq_ignore_ascii_case(&source) } else { *n == *source });
        let has_source = std::fs::metadata(folder.join(&source)).is_ok_and(|m| m.len() > 0);
        if is_written && !has_source {
            return Err(format!("{}: there is no {source} of cobaltite beside this class, so it is not known as from cobaltite. Nothing was written; move it away, or give another place", entry.path().display()));
        }
    }
    Ok(())
}

/// Writes the classes, and the runtime which they need, to `folder`; javac compiles them there next if `compiled`.
pub fn write(classes: &[cobaltite_java::Class], folder: &Path, compiled: bool) -> Result<(), ExitCode> {
    let runtime = cobaltite_java::runtime(classes);
    let all = classes.iter().map(|c| (c.name.as_str(), c.source.as_str())).chain(runtime);
    // People go on with the Java code, so what they changed is not written over.
    let all: Vec<_> = all.map(|(name, source)| (folder.join(format!("{name}.java")), source)).collect();
    let known: Vec<_> = all.iter().map(|(path, source)| (path.clone(), Made::Marked(source.to_string()))).collect();
    targets::checked(&known, &[]).and_then(|()| if compiled { classes_checked(&all, folder) } else { Ok(()) }).map_err(|e| {
        complain(&e);
        ExitCode::from(2)
    })?;
    let written = std::fs::create_dir_all(folder).and_then(|()| all.iter().try_for_each(|(path, source)| targets::write(path, targets::marked(source, "// ").as_bytes())));
    if let Err(e) = written {
        complain(&format!("{}: {e}", folder.display()));
        return Err(ExitCode::from(3));
    }
    Ok(())
}
