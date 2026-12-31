//! `cobaltite check --json --for run,compile,java`: what these commands refuse before anything is executed, beside what
//! check finds (docs/using/json.md, "What run, compile and java refuse").
//!
//! The functions of the commands themselves say what they refuse, so that kind, ID, text and place are theirs.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use cobaltite_core::util::{set_thread_source_encoding, thread_source_encoding};
use cobaltite_parser::CodeTarget;
use cobaltite_rules::unspecified::{note, take_reached, Policy};
use cobaltite_semantics::{ids, inherited};
use serde_json::{json, Map, Value};

use crate::json::{self, Sink};
use crate::java::Analysed;
use crate::reading::Shared;
use crate::run::{Each, Lowered, Reader};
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
/// the document, and how many failures that is: one if a command refuses the files, and one for each statement which is
/// certain to end a run that gets to it; or the exit code, if one could not even start to read them, which was told.
pub fn add(o: &Options, shared: &Shared, files: &[PathBuf], found: &mut Vec<Value>) -> Result<(Value, usize), ExitCode> {
    let mut told = Told::of(found);
    let mut document = Map::new();
    let (mut is_refused, mut certain) = (false, 0);
    let mut close = |command: Command, count: Count, accepted: bool| {
        is_refused |= !accepted;
        document.insert(command.name().into(), json!({ "refused": count.refused, "withheld": count.withheld, "complete": accepted }));
    };
    let sink = || Sink::new(true, o.project.as_deref());
    let mut each = on_threads(o, shared, files)?;
    // Lowering is the same for both.
    let lowering: Vec<Command> = o.asked.iter().copied().filter(|c| *c != Command::Java).collect();
    if !lowering.is_empty() {
        let mut said = sink();
        let lowered = match each.as_mut().and_then(|e| e.lowered.take()) {
            Some(files) => unless_refused(gathered(files, &mut said).and_then(|each| crate::run::lowered_together(each, &mut said)))?,
            None => unless_refused(crate::run::lowered_with(o, false, &mut said))?,
        };
        let count = told.take(found, said, &lowering);
        if let Some(all) = &lowered {
            let ends = chains(all, sink());
            certain = ends.values().len();
            told.warn(found, ends);
            told.warn(found, shared_names(all, sink()));
            told.warn(found, open_letters(all, sink()));
            told.warn(found, not_given(all, sink()));
            told.warn(found, addresses_of_routines(all, sink()));
        }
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
        let made = match each.and_then(|e| e.analysed) {
            Some(files_of) => match all_analysed(files_of, &mut said)? {
                Some(all) => crate::java::translated_from(o, false, false, files, all, &mut said),
                None => Err((ExitCode::from(json::exit::FOUND), false)),
            },
            None => crate::java::translated_into(o, false, false, &mut said),
        };
        let made = unless_refused(made.map_err(|(code, _)| code))?;
        close(Command::Java, told.take(found, said, &[Command::Java]), made.is_some());
    }
    Ok((Value::Object(document), usize::from(is_refused) + certain))
}

/// What a file gave, and what was told of it.
struct Of<T> {
    said: Vec<Value>,
    made: Result<T, ExitCode>,
}

/// What each file gave, in their order: for run and compile, and for java, if they are asked about.
struct Files {
    lowered: Option<Vec<Of<Each>>>,
    analysed: Option<Vec<Of<Option<Analysed>>>>,
}

/// What one file gave, with its number. Nothing which is bound to its thread but by `Rc` may be in it (see [`Made`]).
struct One {
    number: usize,
    lowered: Option<Of<Each>>,
    analysed: Option<Of<Option<Analysed>>>,
    /// A class of it needs the sources before it (WITH DATA), so that this is not what it gives.
    needs_earlier: bool,
    /// The encoding which the thread reads with after it.
    encoding: Option<String>,
}

/// What a thread made, for the one which waits for its end.
struct Made(Result<Vec<One>, String>);

// SAFETY: the trees, models and programs count their owners without atomics (`Rc`), so no two threads may have owners of
// the same one. A thread of `on_threads` gives everything it made as its result, which is taken from `join`, so after the
// thread has ended, the destructors of its thread-locals included. Nothing which it shares with other threads holds an `Rc`
// (`Options` and `Shared` are `Sync`), so after its end the thread which joined it has the only owners.
unsafe impl Send for Made {}

/// Reads, analyses and lowers each file, on threads as check itself, once for all commands. `None` where that has to be done
/// one after the other: with --jobs 1, and with a class which takes the data of a source before it (WITH DATA).
fn on_threads(o: &Options, shared: &Shared, files: &[PathBuf]) -> Result<Option<Files>, ExitCode> {
    let jobs = o.jobs.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    // What refuses every file at once is told once, by the reader which reads one after the other.
    if o.jobs == Some(1) || !is_storage_known(o, shared, files) {
        return Ok(None);
    }
    let (next, stop) = (AtomicUsize::new(0), AtomicBool::new(false));
    let work = || {
        let made = Readers::new(o, shared).map(|mut readers| {
            let mut made = Vec::new();
            while !stop.load(Ordering::SeqCst) {
                let number = next.fetch_add(1, Ordering::SeqCst);
                let Some(file) = files.get(number) else { break };
                let one = readers.one(number, file);
                if one.needs_earlier {
                    stop.store(true, Ordering::SeqCst);
                }
                made.push(one);
            }
            made
        });
        Made(made)
    };
    let mut all: Vec<One> = Vec::new();
    let failed = |e: String| {
        crate::terminal::complain(&e);
        ExitCode::from(json::exit::USAGE)
    };
    let ended: Vec<_> = std::thread::scope(|scope| {
        let start = || std::thread::Builder::new().stack_size(cobaltite_cli::scan::STACK_SIZE).spawn_scoped(scope, work);
        let threads: Vec<_> = (0..jobs.min(files.len()).max(1)).map(|_| start()).collect();
        // Each has ended before anything which one of them made is looked at, or dropped.
        threads.into_iter().map(|thread| thread.map(|t| t.join())).collect()
    });
    for thread in ended {
        let made = thread.map_err(|e| failed(format!("The threads could not start: {e}")))?;
        let Made(made) = made.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        all.extend(made.map_err(failed)?);
    }
    if all.iter().any(|one| one.needs_earlier) {
        return Ok(None);
    }
    all.sort_by_key(|one| one.number);
    // What looks at all programs together goes on as after reading the last file.
    if let Some(one) = all.last() {
        // The thread which read it had it, so it is known.
        let _ = set_thread_source_encoding(one.encoding.as_deref());
    }
    let mut out = Files { lowered: lowers(o).then(Vec::new), analysed: o.asked.contains(&Command::Java).then(Vec::new) };
    for one in all {
        out.lowered.iter_mut().zip(one.lowered).for_each(|(all, l)| all.push(l));
        out.analysed.iter_mut().zip(one.analysed).for_each(|(all, a)| all.push(a));
    }
    Ok(Some(out))
}

/// Whether run or compile is asked about.
fn lowers(o: &Options) -> bool {
    o.asked.iter().any(|c| *c != Command::Java)
}

/// Whether the storage rules are known for every file ([`cobaltite_project::storage_unknown`]).
fn is_storage_known(o: &Options, shared: &Shared, files: &[PathBuf]) -> bool {
    match shared {
        Shared::Options(_) => o.storage_known,
        Shared::Project { project, .. } => files.iter().all(|file| {
            let settings = project.settings_with(Path::new(&*crate::run::full_name(file)), &o.precompiler_options);
            cobaltite_project::storage_unknown(&settings).is_none()
        }),
    }
}

/// How a thread reads: for native code, and for Java.
struct Readers<'a> {
    o: &'a Options,
    native: Reader<'a>,
    java: Reader<'a>,
}

impl<'a> Readers<'a> {
    fn new(o: &'a Options, shared: &Shared) -> Result<Readers<'a>, String> {
        Ok(Readers { o, native: Reader::sharing(o, shared, CodeTarget::Native)?, java: Reader::sharing(o, shared, CodeTarget::Jvm)? })
    }

    /// A file for the commands which are asked about. One reading is for all, but where the source asks what it is compiled
    /// to.
    fn one(&mut self, number: usize, file: &Path) -> One {
        let sink = || Sink::new(true, self.o.project.as_deref());
        let translates = self.o.asked.contains(&Command::Java);
        let mut one = One { number, lowered: None, analysed: None, needs_earlier: false, encoding: None };
        // The reading of native code, for java too.
        let mut read_already = None;
        if lowers(self.o) {
            let mut said = sink();
            let (read, inputs) = cobaltite_core::inputs::recorded(|| self.native.read(file, &mut said));
            let noticed = take_reached();
            let tree = read.as_ref().ok().and_then(|s| s.as_ref()).map(|s| &s.tree);
            one.needs_earlier = tree.is_some_and(inherited::needs_earlier);
            if one.needs_earlier {
                return one;
            }
            // Lowering changes the tree of a class (inherited::inherit_data), and java changes its own.
            if translates && read.is_ok() && !tree.is_some_and(inherited::has_classes) && !names_target(file, &inputs) {
                read_already = Some((read.clone(), said.values().to_vec(), noticed.clone()));
            }
            // Told after lowering, with what that accepts.
            noticed.iter().for_each(|(n, _)| note(n));
            let mut read = Some(read);
            let each = crate::run::each_lowered(&[file.to_path_buf()], number, false, false, &Default::default(), &mut said, |_, _| read.take().unwrap_or(Ok(None)));
            one.lowered = Some(Of { said: said.values().to_vec(), made: each });
        }
        if translates {
            let mut said = sink();
            let (read, noticed) = match read_already {
                Some((read, before, noticed)) => {
                    said.extend(before);
                    (read, noticed)
                }
                None => (self.java.read(file, &mut said), take_reached()),
            };
            crate::java::noticed_while_read(noticed.iter().map(|(n, _)| n), file, &mut said);
            one.needs_earlier = matches!(&read, Ok(Some(s)) if inherited::needs_earlier(&s.tree));
            if one.needs_earlier {
                return one;
            }
            let made = read.map(|source| source.filter(|s| crate::run::has_data_of_classes(&[], &s.tree, file, &mut said)).map(|s| Analysed::new(s, file, false, number > 0)));
            one.analysed = Some(Of { said: said.values().to_vec(), made });
        }
        one.encoding = thread_source_encoding();
        one
    }
}

/// Whether the source, or a file which was read or looked for with it, names one of the constants which tell what it is
/// compiled to (`Dialect::predefined`: HRLHLHCOMP0N of 9.0), so that Java can get other lines. One in UTF-16 can as well.
fn names_target(file: &Path, inputs: &cobaltite_core::inputs::Inputs) -> bool {
    let names = |path: &Path| {
        let Ok(bytes) = std::fs::read(path) else { return false };
        let has = |name: &[u8]| bytes.windows(name.len()).any(|w| w.eq_ignore_ascii_case(name));
        bytes.contains(&0) || has(b"__jvm") || has(b"__native")
    };
    names(file) || inputs.files.iter().any(|f| names(f))
}

/// The files for run and compile, with what was told of them, up to one which could not be read.
fn gathered(files: Vec<Of<Each>>, sink: &mut Sink) -> Result<Each, ExitCode> {
    let mut all = Each::default();
    for of in files {
        sink.extend(of.said);
        all.append(of.made?);
    }
    Ok(all)
}

/// The files for java, with what was told of them; `None` if one of them was refused.
fn all_analysed(files: Vec<Of<Option<Analysed>>>, sink: &mut Sink) -> Result<Option<Vec<Analysed>>, ExitCode> {
    let mut all = Some(Vec::new());
    for of in files {
        sink.extend(of.said);
        match of.made? {
            Some(a) => {
                if let Some(all) = &mut all {
                    all.push(a);
                }
            }
            None => all = None,
        }
    }
    Ok(all)
}

/// Whether a run of these programs gets to its first statement, whichever of them starts it; what is refused is told to
/// `sink`.
fn runs(all: &Lowered, sink: &mut Sink) -> bool {
    let refused = cobaltite_interp::refused(&all.programs);
    for (program, position, text) in &refused {
        let e = cobaltite_ir::Error { position: position.clone(), text: text.clone() };
        let file = all.file(*program);
        tell(sink, &format!("{}:{e}", all.file_of(position, &file)), &e, Path::new(&file), &all.programs[*program].unspecified);
    }
    refused.is_empty()
}

/// [MF] Each CHAIN which is certain, by the files given, to end a run that gets to it (HRLHLHPDF806): the statement is wrong, and the commands start
/// the run.
fn chains(all: &Lowered, mut sink: Sink) -> Sink {
    for (program, position, text) in cobaltite_ir::chains::certain(&all.programs) {
        let file = all.file(program);
        let text = format!("{text}; a run which gets to this CHAIN ends there");
        let line = format!("{}: {text}", all.file_of(&position, &file));
        sink.error(&line, "problem", ids::CALLS_CHAIN, &text, |p| json::ir_position(p, Path::new(&file), &position));
    }
    sink
}

/// The statements which end a run, but only one which gets there: each names several programs or entry points, which AS did
/// not make so. Two programs which are not in others cannot have the same name (HRLHLHCLANU008), nor can two contained ones of
/// one compilation unit (HRLHLHPDFX02); the page on ENTRY (HRLHLHPDF902) does not tell of entry points with the same name.
fn shared_names(all: &Lowered, mut sink: Sink) -> Sink {
    for s in cobaltite_ir::shared_names(&all.programs, &cobaltite_interp::can_answer, &cobaltite_interp::description::services::is_routine).iter().filter(|s| !s.is_by_as) {
        let file = all.file(s.program);
        let is_micro_focus = all.programs[0].rules.pointers == cobaltite_rules::Pointers::MicroFocus;
        let why = match (s.is_of_entries, is_micro_focus) {
            (true, _) => "the page on ENTRY does not tell which one is meant (HRLHLHPDF902)",
            (false, true) if s.is_contained => "two programs which are contained in others cannot have the same name in one compilation unit (HRLHLHPDFX02)",
            (false, false) if s.is_contained => "two programs which are contained in others cannot have the same name in one compilation unit",
            (false, true) => "two programs of a run which are not in others cannot have the same name (HRLHLHCLANU008)",
            (false, false) => "two programs of a run which are not in others cannot have the same name",
        };
        let text = format!("{}, so a run which gets to this statement ends there: {why}", s.text);
        let line = format!("{}: {text}", all.file_of(&s.position, &file));
        sink.warning(&line, "not-executable", ids::RUN_SHARED_NAME, &text, |p| json::ir_position(p, Path::new(&file), &s.position));
    }
    sink
}

/// [MF] The statements whose result depends on whether a name without quotation marks is in capitals with CASE (UCA082), which can end a run
/// that gets there: a CALL before can have settled it.
fn open_letters(all: &Lowered, mut sink: Sink) -> Sink {
    for (program, position, text) in cobaltite_ir::open_letters(&all.programs, &cobaltite_interp::can_answer) {
        let file = all.file(program);
        let text = format!("{text}, so a run which gets to this statement can end there");
        let line = format!("{}: {text}", all.file_of(&position, &file));
        sink.warning(&line, "not-executable", ids::RUN_NAME_LETTERS, &text, |p| json::ir_position(p, Path::new(&file), &position));
    }
    sink
}

/// [MF] ADDRESS OF PROGRAM with a literal for which no program was given: NULL, and no refusal (HRLHLHCLANU045F012).
fn not_given(all: &Lowered, mut sink: Sink) -> Sink {
    for (program, position, text) in crate::run::not_given(all, &|_, _| false) {
        let file = all.file(program);
        let line = format!("{}: {text}", all.file_of(&position, &file));
        sink.warning(&line, "uncertain", ids::RUN_NOT_GIVEN, &text, |p| json::ir_position(p, Path::new(&file), &position));
    }
    sink
}

/// [MF] SET ... TO ENTRY with the literal of a routine of the run-time system: a CALL of the pointer ends the run (HRLHLHPDFC03).
fn addresses_of_routines(all: &Lowered, mut sink: Sink) -> Sink {
    for (program, position, text) in crate::run::addresses_of_routines(all, &|_, _| false) {
        let file = all.file(program);
        let line = format!("{}: {text}", all.file_of(&position, &file));
        sink.warning(&line, "not-executable", ids::RUN_ROUTINE_ADDRESS, &text, |p| json::ir_position(p, Path::new(&file), &position));
    }
    sink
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

    /// Adds what the commands do not refuse, as it ends only a run that gets there.
    fn warn(&mut self, found: &mut Vec<Value>, said: Sink) {
        said.values().iter().for_each(|d| self.add(found, d.clone()));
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
            // A class which cannot have the data of another one: check tells it at CLASS-ID, the commands of the source.
            let of_class = |v: &Value| v["id"] == ids::OBJECTS_INHERITED_DATA && is_same(v, &d) && source(v) == source(&d);
            let known = here.iter().copied().find(|&i| is_same(&found[i], &d) || is_same_refusal(&found[i], &d, by));
            let known = known.or_else(|| (d["id"] == ids::RUN_INHERITED_DATA).then(|| found.iter().position(of_class)).flatten());
            if let Some(i) = known {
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
        let without_storage = text.contains(", as it does not have storage of its own, nor is it a parameter");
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
