//! `cobaltite check --json --for run,compile,java`: what these commands refuse before anything is executed, beside what
//! check finds (docs/using/json.md, "What run, compile and java refuse").
//!
//! The functions of the commands themselves say what they refuse, so that kind, ID, text and place are theirs.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::ExitCode;

use cobaltite_rules::unspecified::Policy;
use cobaltite_semantics::ids;
use serde_json::{json, Map, Value};

use crate::json::{self, Sink};
use crate::run::Lowered;
use crate::Options;

/// A command which --for asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Run,
    Compile,
    Java,
}

impl Command {
    /// In the order in which the document has them.
    const ALL: [Command; 3] = [Command::Run, Command::Compile, Command::Java];

    fn name(self) -> &'static str {
        match self {
            Command::Run => "run",
            Command::Compile => "compile",
            Command::Java => "java",
        }
    }
}

/// The commands of `--for run,java`.
pub fn commands(list: &str) -> Result<Vec<Command>, String> {
    let names: Vec<&str> = list.split(',').map(str::trim).collect();
    if let Some(other) = names.iter().find(|n| !Command::ALL.iter().any(|c| c.name() == **n)) {
        return Err(format!("--for takes run, compile and java, separated by commas, not {other:?}."));
    }
    Ok(Command::ALL.into_iter().filter(|c| names.contains(&c.name())).collect())
}

/// How many refusals of a command were told, and how many were not, as they may only follow from others.
#[derive(Clone, Copy, Default)]
struct Count {
    refused: usize,
    withheld: usize,
}

/// Adds what the commands of --for refuse to the diagnostics which check found in the files. Gives the object `for` of
/// the document, and whether one of the commands refuses the files; or the exit code, if one could not even start to
/// read them, which was told.
pub fn add(o: &Options, found: &mut Vec<Value>) -> Result<(Value, bool), ExitCode> {
    let mut told = Told::of(found);
    let mut document = Map::new();
    let mut is_refused = false;
    let mut close = |command: Command, count: Count, accepted: bool| {
        is_refused |= !accepted;
        document.insert(command.name().into(), json!({ "refused": count.refused, "withheld": count.withheld, "complete": accepted }));
    };
    let sink = || Sink::new(true, o.project.as_deref());
    // Lowering is the same for both.
    let lowering: Vec<Command> = o.asked.iter().copied().filter(|c| *c != Command::Java).collect();
    if !lowering.is_empty() {
        let mut said = sink();
        let lowered = unless_refused(crate::run::lowered_with(o, false, &mut said))?;
        let count = told.take(found, said, &lowering);
        for &command in &lowering {
            match (command, &lowered) {
                (Command::Compile, Some(all)) => {
                    let mut said = sink();
                    let accepted = crate::compile::accepts(all, &mut said);
                    close(command, told.take(found, said, &[command]), accepted);
                }
                (_, Some(all)) => {
                    let mut said = sink();
                    let accepted = runs(all, &mut said);
                    close(command, told.take(found, said, &[command]), accepted);
                }
                (_, None) => close(command, count, false),
            }
        }
    }
    if o.asked.contains(&Command::Java) {
        let mut said = sink();
        let made = unless_refused(crate::java::translated_into(o, false, &mut said).map_err(|(code, _)| code))?;
        close(Command::Java, told.take(found, said, &[Command::Java]), made.is_some());
    }
    Ok((Value::Object(document), is_refused))
}

/// Whether a run of these programs gets to its first statement, whichever of them starts it; what is refused is told to
/// `sink`.
fn runs(all: &Lowered, sink: &mut Sink) -> bool {
    let refused = cobaltite_interp::refused(&all.programs);
    for (program, position, text) in &refused {
        let e = cobaltite_ir::Error { position: position.clone(), text: text.clone() };
        let file = all.file(*program);
        // The policy of a run is that of its first program.
        tell(sink, &format!("{}:{e}", all.file_of(position, &file)), &e, Path::new(&file), &all.programs[0].unspecified);
    }
    refused.is_empty()
}

/// What was made, `None` if the sources were refused, or the exit code if they could not be read.
fn unless_refused<T>(made: Result<T, ExitCode>) -> Result<Option<T>, ExitCode> {
    match made {
        Ok(made) => Ok(Some(made)),
        Err(code) if code == ExitCode::from(json::exit::FOUND) => Ok(None),
        Err(code) => Err(code),
    }
}

/// Tells `sink` an error of a back end in `file`, as `run` tells those of lowering: a point which the policy refuses is of
/// kind `unspecified`, with its code as the ID. `line` is the text output.
pub fn tell(sink: &mut Sink, line: &str, e: &cobaltite_ir::Error, file: &Path, policy: &Policy) {
    match e.code().and_then(|code| cobaltite_cli::unspecified::refusal_of(code, policy)) {
        Some((point, level)) => sink.made(line, true, |p| cobaltite_cli::unspecified::refused(point, level, &e.text, json::ir_position(p, file, &e.position))),
        None => sink.error(line, "not-executable", ids::RUN_NOT_EXECUTABLE, &e.text, |p| json::ir_position(p, file, &e.position)),
    }
}

/// What was told of the source files so far.
struct Told {
    /// Those in which check found an error.
    wrong: HashSet<String>,
    /// Those of which it was told that a length is not known, or that an entry is not understood, which gives the record
    /// around it no length.
    without_length: HashSet<String>,
    /// The diagnostics which were found, by their place: a source can have thousands of refusals.
    at: HashMap<String, Vec<usize>>,
}

impl Told {
    fn of(found: &[Value]) -> Told {
        let wrong = found.iter().filter(|d| d["severity"] == "error").filter_map(source).map(str::to_string).collect();
        let mut told = Told { wrong, without_length: HashSet::new(), at: HashMap::new() };
        found.iter().enumerate().for_each(|(i, d)| told.at.entry(place(d)).or_default().push(i));
        told
    }

    fn add(&mut self, found: &mut Vec<Value>, d: Value) {
        self.at.entry(place(&d)).or_default().push(found.len());
        found.push(d);
    }

    /// Adds the diagnostics which the commands `by` gave to those which were found. One which is there already gets the
    /// names of the commands too.
    fn take(&mut self, found: &mut Vec<Value>, said: Sink, by: &[Command]) -> Count {
        let Sink::Json(_, said) = said else { unreachable!("made with json") };
        let names = by.iter().map(|c| c.name());
        let mut count = Count::default();
        for mut d in said {
            // What is about a whole source has no place in it (docs/using/json.md, "Diagnostics").
            if let Some(at) = d["position"].as_object_mut().filter(|at| at.get("line").is_some_and(|l| *l == 0)) {
                at.remove("line");
                at.remove("column");
            }
            let is_error = d["severity"] == "error";
            let here = self.at.get(&place(&d)).cloned().unwrap_or_default();
            if !is_error {
                // Check has read the sources as well and told the rest, but an accepted point can be one of lowering.
                if d["kind"] == cobaltite_cli::unspecified::KIND && !here.iter().any(|&i| is_same(&found[i], &d)) {
                    self.add(found, d);
                }
                continue;
            }
            // What the parser says of a text which it goes on after refuses nothing; if it does not, the file is refused.
            if (d["kind"] == "syntax" || d["kind"] == "encoding") && d["id"] != ids::SYNTAX_UNPARSABLE {
                if !here.iter().any(|&i| found[i]["severity"] == "error") {
                    self.add(found, d);
                }
                continue;
            }
            if let Some(&i) = here.iter().find(|&&i| is_same(&found[i], &d) || is_same_refusal(&found[i], &d, by)) {
                let same = &mut found[i];
                let mut all = same["refused_by"].as_array().cloned().unwrap_or_default();
                let new: Vec<Value> = names.clone().map(Value::from).filter(|n| !all.contains(n)).collect();
                count.refused += usize::from(!new.is_empty());
                all.extend(new);
                same["refused_by"] = all.into();
                continue;
            }
            if self.follows(&d) {
                count.withheld += 1;
                continue;
            }
            count.refused += 1;
            d["refused_by"] = names.clone().collect();
            self.add(found, d);
        }
        count
    }

    /// Whether a refusal may only follow from something which was told before.
    fn follows(&mut self, d: &Value) -> bool {
        let (Some(text), Some(source)) = (d["text"].as_str(), source(d)) else { return false };
        if d["kind"] != "not-executable" {
            return false;
        }
        // Each use of an item without a length is refused, and so is that of each item in its record; the item itself, or the
        // entry which is not understood, comes first.
        let is_again = text.starts_with("the length of ") && text.ends_with(" is not known") && self.without_length.contains(source);
        if text.starts_with("the length of ") || text.starts_with("not understood: ") {
            self.without_length.insert(source.to_string());
        }
        // An item with a wrong description gets no storage, which each of its uses tells.
        let without_storage = text.ends_with("as it does not have storage of its own, nor is it a parameter");
        let is_again = is_again || without_storage && self.without_length.contains(source);
        // These name what is not done themselves, whatever else is wrong in the source.
        let stands_alone = !without_storage && (text.starts_with("not supported") || text.starts_with("it is not known how"));
        is_again || !stands_alone && self.wrong.contains(source)
    }
}

/// The source file which a diagnostic is about: that of the outermost COPY statement, or of the position.
fn source(d: &Value) -> Option<&str> {
    let at = &d["position"];
    at["copy"][0]["file"].as_str().or_else(|| at["file"].as_str())
}

/// Where a diagnostic is: the source, and the file, line and column of the position.
fn place(d: &Value) -> String {
    let at = &d["position"];
    format!("{}\n{}\n{} {}", source(d).unwrap_or_default(), at["file"], at["line"], at["column"])
}

/// The same diagnostic of the same place, which has the end of the text too if check gave it.
fn is_same(a: &Value, b: &Value) -> bool {
    a["severity"] == b["severity"] && a["text"] == b["text"]
}

/// Whether another command told the same refusal of the same place before `by`, in its own words: the same point, or the
/// text of run after "not supported in Java: ".
fn is_same_refusal(before: &Value, d: &Value, by: &[Command]) -> bool {
    let Some(told_by) = before["refused_by"].as_array() else { return false };
    if by.iter().any(|c| told_by.iter().any(|b| *b == c.name())) {
        return false;
    }
    let is_point = |v: &Value| v["kind"] == cobaltite_cli::unspecified::KIND;
    let without = |v: &Value, starts: &[&str]| {
        let text = v["text"].as_str().unwrap_or_default();
        starts.iter().fold(text, |text, start| text.strip_prefix(start).unwrap_or(text)).to_string()
    };
    let of_back_end = ["not supported when compiling: ", "not supported in Java: ", "not supported: "];
    is_point(before) && is_point(d) && before["id"] == d["id"] || without(before, &["not supported: "]) == without(d, &of_back_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No manual page: the option of the command line.
    #[test]
    fn commands_of_for() {
        assert_eq!(commands("java, run"), Ok(vec![Command::Run, Command::Java]));
        assert_eq!(commands("compile,compile"), Ok(vec![Command::Compile]));
        assert_eq!(commands("run,walk"), Err("--for takes run, compile and java, separated by commas, not \"walk\".".into()));
        assert!(commands("").is_err());
    }

    fn refusal(text: &str, line: i32) -> Value {
        json!({ "severity": "error", "kind": "not-executable", "id": ids::RUN_NOT_EXECUTABLE, "text": text, "position": { "file": "A.cbl", "line": line, "column": 8, "copy": [] } })
    }

    fn said(all: Vec<Value>) -> Sink {
        Sink::Json(json::Paths::new(None), all)
    }

    /// No manual page: what is told and what is withheld. The item itself tells that its length is not known, its uses
    /// do not repeat it; in a file with an error of check only what names itself is told.
    #[test]
    fn what_only_follows_is_withheld() {
        let mut found = Vec::new();
        let mut told = Told::of(&found);
        let all = vec![refusal("the length of A is not known: Q", 3), refusal("the length of A is not known", 5), refusal("X is not defined", 6)];
        let count = told.take(&mut found, said(all), &[Command::Run]);
        assert_eq!((count.refused, count.withheld, found.len()), (2, 1, 2), "{found:?}");
        let mut wrong = refusal("X is not defined", 6);
        wrong["kind"] = json!("problem");
        let mut found = vec![wrong];
        let mut told = Told::of(&found);
        let all = vec![refusal("X is not defined", 6), refusal("Y has the picture Q", 7), refusal("not supported: Z", 8)];
        let count = told.take(&mut found, said(all), &[Command::Run, Command::Compile]);
        assert_eq!((count.refused, count.withheld, found.len()), (2, 1, 2), "{found:?}");
        assert_eq!((&found[0]["kind"], &found[0]["refused_by"]), (&json!("problem"), &json!(["run", "compile"])));
        told.take(&mut found, said(vec![refusal("not supported: Z", 8)]), &[Command::Java]);
        assert_eq!((found.len(), &found[1]["refused_by"]), (2, &json!(["run", "compile", "java"])));
        // An entry which is not understood gives the record around it no length, and its items no storage.
        let mut found = Vec::new();
        let mut told = Told::of(&found);
        let without = "not supported: B, as it does not have storage of its own, nor is it a parameter";
        let all = vec![refusal("not understood: 10 B PIC 9", 7), refusal("the length of A is not known", 2), refusal(without, 9)];
        let count = told.take(&mut found, said(all), &[Command::Run]);
        assert_eq!((count.refused, count.withheld, found.len()), (1, 2, 1), "{found:?}");
    }
}
