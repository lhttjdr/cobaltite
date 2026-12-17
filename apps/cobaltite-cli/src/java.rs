//! The command which translates programs to Java.

use std::path::Path;
use std::process::ExitCode;

use crate::run::{from_here, Reader};
use crate::terminal::complain;
use crate::{inputs, Options};

pub fn cmd_java(o: &Options) -> ExitCode {
    java(o).unwrap_or_else(|code| code)
}

fn java(o: &Options) -> Result<ExitCode, ExitCode> {
    let mut reader = Reader::new(o, cobaltite_parser::CodeTarget::Jvm)?;
    let files = inputs(o, 0)?;
    let told = |e: &cobaltite_java::Error, kind: &str| {
        let first: &Path = files[0].as_ref();
        let place = e.position.file.as_deref().map_or_else(|| first.display().to_string(), from_here);
        format!("{place}:{}:{}: {kind}{}", e.position.line, e.position.column, e.text)
    };
    let (mut sources, mut code) = (Vec::new(), 0);
    for file in &files {
        match reader.read(file)? {
            Some(source) => sources.push((file, source)),
            None => code = 1,
        }
    }
    if code != 0 {
        return Err(ExitCode::from(code));
    }
    // `inputs` gives at least one.
    let Some((first, source)) = sources.first() else { return Err(ExitCode::from(2)) };
    let (rules, utf8) = (source.rules.clone(), source.utf8);
    if let Some((other, _)) = sources.iter().find(|(_, s)| s.rules != rules || s.utf8 != utf8) {
        complain(&format!(
            "{} and {} have different settings in the project. Programs can only be translated together if they have the same dialect, rules and encoding.",
            first.display(),
            other.display()
        ));
        return Err(ExitCode::from(1));
    }
    let model = |s: &crate::run::Source| cobaltite_semantics::analyze(&s.tree, cobaltite_semantics::Options { rules: rules.clone(), hirdb: s.hirdb, pro_cobol: s.pro_cobol, open_esql: s.open_esql, oracle: s.oracle, directives: s.directives.clone(), ..Default::default() });
    let models: Vec<cobaltite_semantics::Model> = sources.iter().map(|(_, s)| model(s)).collect();
    // All together, as they can call each other.
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let classes = match cobaltite_java::translate(&all, cobaltite_java::Options { utf8, switches: o.switches.clone().unwrap_or_default() }) {
        Ok(classes) => classes,
        Err(errors) => {
            errors.iter().for_each(|e| complain(&told(e, "")));
            return Err(ExitCode::from(1));
        }
    };
    classes.iter().flat_map(|c| &c.notes).for_each(|n| eprintln!("{}", told(n, "note: ")));
    let Some(folder) = &o.output else {
        classes.iter().for_each(|c| print!("{}", c.source));
        return Ok(ExitCode::SUCCESS);
    };
    let mut written = std::fs::create_dir_all(folder);
    let runtime = cobaltite_java::runtime(&classes);
    let all = classes.iter().map(|c| (c.name.as_str(), c.source.as_str())).chain(runtime);
    for (name, source) in all {
        written = written.and_then(|()| std::fs::write(folder.join(format!("{name}.java")), source));
    }
    if let Err(e) = written {
        complain(&format!("{}: {e}", folder.display()));
        return Err(ExitCode::from(3));
    }
    Ok(ExitCode::SUCCESS)
}
