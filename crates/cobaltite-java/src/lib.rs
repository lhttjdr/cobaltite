//! Translates COBOL programs to Java which is meant to be read and maintained.
//!
//! The structure of the code comes from the syntax tree: sections and
//! paragraphs become methods, and IF, EVALUATE and PERFORM what Java has for
//! them. What a statement means comes from the intermediate representation
//! (`cobaltite-ir`), so that names, conditions and the precision of arithmetic are
//! understood in one place only. The two are matched by their positions in the
//! source.
//!
//! Data become fields with the types which one would use in Java. A text has
//! no spaces at its end in Java, as COBOL cannot tell whether there are any:
//! they are added where it matters. That only works for data which are not also
//! looked at as bytes in some other way, so programs which do that are refused.
//!
//! As with the intermediate representation this is all or nothing. Whatever
//! is not supported is an [`Error`]; nothing is left out of the Java code.

mod areas;
mod assigned;
mod calls;
mod comments;
mod lines;
mod looks;
pub mod smap;
mod data;
mod encoded;
mod executed;
mod files;
mod filled;
mod functions;
mod held;
mod hexadecimal;
mod keyed;
mod letters;
mod library;
mod markup;
mod missing;
mod names;
mod nest;
mod numbers;
mod objects;
mod places;
mod pointers;
mod procedures;
mod repeated;
mod recursion;
mod reach;
mod reports;
mod rules;
mod run_unit;
mod sharing;
mod sections;
mod sent;
mod searching;
mod sorting;
mod sql;
mod statements;
mod stored;
mod strings;
mod syntax;
mod texts;
mod undefined;
mod unit;
mod unknown;
mod unused_half;
mod wrap;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_semantics as sem;

pub use cobaltite_ir::{Error, Position};

/// How programs are translated.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Whether the source is in UTF-8, as in [`cobaltite_ir::Options`].
    pub utf8: bool,
    /// What the switches are at first, SWITCH-0 or UPSI-0 and those after it, as
    /// with `cobaltite run --switches`. The others are off.
    pub switches: Vec<bool>,
    /// [MF] Whether the first program is a test suite of the Micro Focus Unit Testing Framework,
    /// which the runner calls, and then its entry points (GUID-E3D17BF8, GUID-E6B7EBE0): it is
    /// translated as a program which is called, with its RETURN-CODE, and the unit test routines
    /// (GUID-D6AC86CD) are those of `Cobol`.
    pub unit_test: bool,
    /// The programs need not be a whole run, as for `cobaltite check --for java`: what only the first program of a run
    /// is refused for is not told.
    pub is_part: bool,
    /// The source files, one for each model, as a run-time error tells them: where it happened
    /// is `<file>:<line>:<column>`, as with the interpreter.
    pub files: Vec<String>,
    /// The encoding of the source of each model, where the sources translated together have their own: each is
    /// lowered in its own, as `cobaltite run` lowers each file after it is read. A model without one has `utf8` and
    /// the encoding of the thread.
    pub encodings: Vec<SourceEncoding>,
}

/// The encoding in which a source was read, for [`Options::encodings`].
#[derive(Clone, Debug, Default)]
pub struct SourceEncoding {
    /// Whether it is UTF-8, as in [`cobaltite_ir::Options`]: also for a file with the byte order mark of UTF-8.
    pub utf8: bool,
    /// Its name, as `cobaltite_core::util::set_thread_source_encoding` takes it; empty for that of the process.
    pub name: String,
}

/// What `lower` gives with the source encoding of this thread set to `encoding` while it runs, as when the source
/// was read; then the thread has its own again.
fn lowered_in<T>(encoding: Option<&SourceEncoding>, lower: impl FnOnce() -> T) -> std::result::Result<T, String> {
    let Some(encoding) = encoding.filter(|e| !e.utf8) else { return Ok(lower()) };
    // The thread goes back to what it had, also after a panic.
    struct Back(Option<String>);
    impl Drop for Back {
        fn drop(&mut self) {
            // It was set before, so it is known.
            let _ = cobaltite_core::util::set_thread_source_encoding(self.0.as_deref());
        }
    }
    let _back = Back(cobaltite_core::util::thread_source_encoding());
    cobaltite_core::util::set_thread_source_encoding(Some(&encoding.name))?;
    Ok(lower())
}

/// The class with the switches, which all programs have together.
const SWITCHES: &str = "CobolSwitches";

/// The source of the class `Cobol`, which the generated classes need.
pub const RUNTIME: &str = include_str!("Cobol.java");

/// Why a program with the call convention 1024 of Micro Focus is not translated, by a mnemonic name or by DEFAULTCALLS.
pub const CALL_CONVENTION_1024: &str = "not supported in Java: the call convention 1024, by which the first parameter is the item of RETURNING (HHMXCHMIXL19); Micro Focus has DEFAULTCALLS for native COBOL only (HRCDRHCDIR2M)";
/// Why a program with parameters and NOPARAMCOUNTCHECK of Micro Focus is not translated.
pub const NO_PARAMETER_COUNT_CHECK: &str = "not supported in Java: NOPARAMCOUNTCHECK with parameters, as Java does not check the number of \
arguments of a call, nor parameters of a main program which get no storage, which the interpreter refuses then (HRCDRHCDIR51)";

/// Why a program with COMP of Micro Focus without a value is not translated.
pub const COMP_OVERFLOW: &str = "not supported in Java: the directive COMP without a value, as Java does not refuse a store of a number which \
does not fit a binary item, which the interpreter refuses then (HRCDRHCDIR1Z)";

/// Why a program with COMP"UNPACKED" of Micro Focus is not translated.
pub const COMP_UNPACKED: &str = "not supported in Java: COMP\"UNPACKED\", as Java does not refuse reading a COMP item whose digit or sign \
byte is not one of those of RM/COBOL, which the interpreter refuses then (UDI016, zms1742952256573)";

/// Why a SET of a switch with SWITCH-TYPE"2" of Micro Focus is not translated where the run has more than one program.
pub const ISO_SWITCHES: &str = "SET of a switch where the programs share them as ISO 2002 has it (SWITCH-TYPE\"2\" of Micro Focus) and the run \
has more than one program: what a program changed is lost when it ends before another is called, which only the interpreter checks (HRCDRHCDIR6V)";

/// Why a program with STICKY-LINKAGE"2" of Micro Focus is not translated where it can be called with a copy.
pub const KEPT_COPY: &str = "not supported in Java: STICKY-LINKAGE\"2\" in a program which is called with copies (BY CONTENT or of literals), as Java does \
not refuse a link kept to such a copy after its call, which the interpreter refuses then (HRCDRHCDIR6S)";

/// The same for STICKY-LINKAGE"1", with which a call of an ENTRY statement keeps the links of the parameters.
pub const KEPT_COPY_AT_ENTRY: &str = "not supported in Java: STICKY-LINKAGE\"1\" and ENTRY in a program which is called with copies (BY CONTENT or of \
literals), as Java does not refuse a link kept to such a copy after its call, which the interpreter refuses then (HRCDRHCDIR6S)";

/// Why a program with XML PARSE is not translated.
pub const XML_PARSE: &str = "not supported in Java: XML PARSE";

/// [MF] The source of the class `CobolUnit`, which has the unit test routines and runs a test case
/// of a test suite: see `unit.rs`.
pub const UNIT_TEST: &str = include_str!("CobolUnit.java");

/// [MF] The class which runs a test case, which [`translate`] makes with [`Options::unit_test`].
pub const UNIT_DRIVER: &str = unit::DRIVER;

/// The source of the class `CobolFile`, for those which use files.
pub const FILES: &str = include_str!("CobolFile.java");

/// The source of the class `KeyedFile`, for indexed and relative files.
pub const KEYED_FILES: &str = include_str!("KeyedFile.java");

/// The source of the class `CobolSort`, for SORT and MERGE.
pub const SORT: &str = include_str!("CobolSort.java");

/// The source of the class `HexFloat`, for floating point as IBM has it.
pub const FLOATS: &str = include_str!("HexFloat.java");

/// The source of the class `Functions`, for those which have no exact result.
pub const FUNCTIONS: &str = include_str!("Functions.java");

/// The source of the class `CobolSql`, for EXEC SQL: the rules of `cobaltite_description::sql` in
/// Java, see `sql.rs`.
pub const SQL: &str = include_str!("CobolSql.java");

/// The source of the class `CobolMarkup`, for JSON GENERATE, XML GENERATE and JSON PARSE: the rules of
/// `cobaltite_description::markup` in Java, see `markup.rs`.
pub const MARKUP: &str = include_str!("CobolMarkup.java");

/// The source of the class `CobolLibrary`, for the names of programs in items: `cobaltite_rules::libraries` in Java, with
/// the routines of the libraries of the dialects which Java has; and for the routines which are executed (`library.rs`).
pub fn library() -> &'static str {
    use cobaltite_rules::libraries::{all_executed, routines, what, Library};
    static SOURCE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SOURCE.get_or_init(|| {
        use cobaltite_description::services;
        let system: Vec<&str> = services::routines().collect();
        let source = include_str!("CobolLibrary.java").replace("@run-time-system@", &system.join("\n")).replace("@no-pointer@", services::NO_POINTER);
        let source = source.replace("@no-address@", services::NO_ADDRESS).replace("@no-call@", services::NO_CALL);
        [Library::MicroFocus, Library::GnuCobol, Library::Ibm].into_iter().fold(source, |source, library| {
            let line = |name: &str| format!("{name}\t{}\n", what(Some(library), name).expect("it is on the list"));
            let lines: String = routines().iter().filter(|r| r.library == library).map(|r| line(r.name)).collect();
            let source = source.replace(&format!("@{}@", library.kind()), &lines);
            let executed = all_executed().iter().filter(|e| e.routine.library == library);
            source.replace(&format!("@{}-executed@", library.kind()), &executed.map(|e| line(e.routine.name)).collect::<String>())
        })
    })
}

/// The source of the class `CobolByteFiles`: `cobaltite_runtime::byte_files` in Java.
pub fn byte_files() -> &'static str {
    use cobaltite_rules::unspecified::{registry, Policy};
    static SOURCE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SOURCE.get_or_init(|| {
        let refusal = registry().decide("UCA056", &Policy::default()).noted().expect_err("it has no value").with("");
        let quoted = crate::encoded::quoted_text(&refusal);
        include_str!("CobolByteFiles.java").replace("\"@uca056@\"", &quoted)
    })
}

/// The source of the class `CobolWholeFiles`: `cobaltite_runtime::whole_files` in Java, which `CobolByteFiles` calls.
pub const WHOLE_FILES: &str = include_str!("CobolWholeFiles.java");

/// The source of the class `CobolDescription`, which reads the SQL of a description of the input.
pub const DESCRIPTION: &str = include_str!("CobolDescription.java");

/// The source of the class `CobolDatabase`: `[database]` of a description of the input, through JDBC
/// with the Oracle JDBC driver, which only has to be on the class path when the program runs.
pub const DATABASE: &str = include_str!("CobolDatabase.java");

/// The source of the class `Unspecified`: the decisions of the registry of behaviour no manual settles
/// (docs/unspecified-behaviour.md), generated from `cobaltite_rules::unspecified` by
/// `tests/unspecified.rs`, which keeps them equal to those of Rust.
pub const UNSPECIFIED: &str = include_str!("Unspecified.java");

/// The name of the Java class which the translation gives a program called `name`, before a suffix for a name already taken.
pub fn class_name(name: &str) -> String {
    names::class_name(name)
}

/// The names and sources of the classes which these ones need.
pub fn runtime(classes: &[Class]) -> Vec<(&'static str, &'static str)> {
    let uses = |f: fn(&Class) -> bool| classes.iter().any(f);
    let all = [
        (uses(|c| c.uses_sql), "CobolSql", SQL),
        (uses(|c| c.uses_sql), "CobolDescription", DESCRIPTION),
        (uses(|c| c.uses_sql), "CobolDatabase", DATABASE),
        // The decisions at the points of behaviour no manual settles which CobolSql asks for.
        (uses(|c| c.uses_sql), "Unspecified", UNSPECIFIED),
        (uses(|c| c.uses_markup), "CobolMarkup", MARKUP),
        // CobolByteFiles, CobolWholeFiles and CobolUnit ask for their arguments as the routines of the library do.
        (uses(|c| c.uses_library || c.uses_files || c.uses_unit_test), "CobolLibrary", library()),
        (!classes.is_empty(), "Cobol", RUNTIME),
        (uses(|c| c.uses_files), "CobolFile", FILES),
        (uses(|c| c.uses_files), "CobolByteFiles", byte_files()),
        (uses(|c| c.uses_files), "CobolWholeFiles", WHOLE_FILES),
        (uses(|c| c.uses_keys), "KeyedFile", KEYED_FILES),
        (uses(|c| c.uses_sort), "CobolSort", SORT),
        // CobolDescription puts numbers into hexadecimal floating point too, which needs Functions.
        (uses(|c| c.uses_floats || c.uses_sql), "HexFloat", FLOATS),
        (uses(|c| c.uses_functions || c.uses_floats || c.uses_sql), "Functions", FUNCTIONS),
        (uses(|c| c.uses_unit_test), "CobolUnit", UNIT_TEST),
    ];
    all.into_iter().filter(|a| a.0).map(|(_, name, source)| (name, source)).collect()
}

/// A Java class made from a program.
#[derive(Debug)]
pub struct Class {
    pub name: String,
    pub source: String,
    /// Where each line of the Java comes from in COBOL, as `COBOL_LINES` has it, with an entry at the end
    /// past its last line; empty for the classes of the runtime.
    pub table: String,
    /// What somebody should look at: places where the program can lose digits
    /// or a sign, for example.
    pub notes: Vec<Error>,
    /// Whether [`FILES`] is needed.
    pub uses_files: bool,
    /// Whether [`KEYED_FILES`] is needed.
    pub uses_keys: bool,
    /// Whether [`SORT`] is needed.
    pub uses_sort: bool,
    /// Whether [`FLOATS`] is needed.
    pub uses_floats: bool,
    /// Whether [`FUNCTIONS`] is needed, as it also is for [`FLOATS`].
    pub uses_functions: bool,
    /// Whether [`UNIT_TEST`] is needed: of the driver of a test suite.
    pub uses_unit_test: bool,
    /// Whether [`SQL`] and [`DESCRIPTION`] are needed: for EXEC SQL, to read the description of the input, or for
    /// [`MARKUP`].
    pub uses_sql: bool,
    /// Whether [`MARKUP`] is needed.
    pub uses_markup: bool,
    /// Whether [`library`] is needed.
    pub uses_library: bool,
}

/// Makes a class from each program of some source files, which can call each
/// other.
pub fn translate(models: &[&sem::Model], options: Options) -> Result<Vec<Class>, Vec<Error>> {
    translate_noting(models, options).0
}

/// The points of behaviour no manual settles which the lowering of a source accepted: the name of the source, as
/// [`Options::files`] gives it, and the notice, once for each source and point, as `cobaltite run` warns of them.
pub type Accepted = (String, cobaltite_rules::unspecified::Notice);

/// As [`translate`], with the points which the lowering of each source accepted, in the order of the sources, so that
/// `cobaltite java` warns of them as `run` does (docs/unspecified-behaviour.md): also when the translation fails, for
/// the sources whose lowering did not. Those which the analysis accepted are in the sink of the thread
/// ([`cobaltite_rules::unspecified::take_reached`]), as for `run`.
pub fn translate_noting(models: &[&sem::Model], options: Options) -> (Result<Vec<Class>, Vec<Error>>, Vec<Accepted>) {
    let lowered = models.iter().enumerate().map(|(k, m)| {
        let encoding = options.encodings.get(k);
        lowered(m, encoding.map_or(options.utf8, |e| e.utf8), encoding, options.files.get(k).map(String::as_str), options.unit_test && k == 0)
    });
    let lowered = lowered.collect();
    translate_lowered(models, lowered, options)
}

/// The programs of a source, or why it cannot be lowered: see [`lowered`].
pub type Lowering = Result<Vec<ir::Program>, Vec<Error>>;

/// Lowers a source for [`translate_lowered`], in the encoding of the source (`Options::encodings`); `file` is its name. With
/// `has_suite` its first program is the suite of [`Options::unit_test`].
pub fn lowered(model: &sem::Model, utf8: bool, encoding: Option<&SourceEncoding>, file: Option<&str>, has_suite: bool) -> Lowering {
    // Java executes programs as `cobaltite run` does without --debugging: USE FOR DEBUGGING is left out.
    let lower = if has_suite { ir::lower_suite } else { ir::lower_debugging };
    let options = || ir::Options { utf8, coverage: false };
    let lowering = lowered_in(encoding, || {
        // What `cobaltite run` refuses of them, it refuses with and without the switch.
        if model.programs.iter().any(|p| syntax::has_debugging_sections(&p.node)) {
            lower(model, options(), true)?;
        }
        lower(model, options(), false)
    });
    lowering.map_err(|text| vec![Error { position: Position { file: file.map(Into::into), ..Position::default() }, text }]).and_then(|l| l)
}

/// As [`translate_noting`], with what [`lowered`] gave for each model.
pub fn translate_lowered(models: &[&sem::Model], lowered: Vec<Lowering>, options: Options) -> (Result<Vec<Class>, Vec<Error>>, Vec<Accepted>) {
    // [MF] CHAIN is not executed in Java yet (D7): a program which was lowered with CHAIN gets only this message, before
    // the other refusals of Java. Lowering errors of the other sources are still told, each in its file. One by the name of
    // a file, which no way executes yet, is told in the words of the others.
    let mut by_file: Vec<Vec<Error>> = Vec::new();
    let mut has_chain = false;
    for (k, (_, lowering)) in models.iter().zip(&lowered).enumerate() {
        let mut errors = Vec::new();
        match lowering {
            Err(e) => {
                errors.extend(e.clone());
                in_file(&mut errors, options.files.get(k));
            }
            Ok(programs) => {
                for l in programs {
                    if let Some(b) = l.blocks.iter().find(|b| matches!(b.end, ir::End::Chain { .. })) {
                        has_chain = true;
                        let mut error = [Error { position: b.end_position.clone(), text: "not supported in Java: CHAIN is not executed yet".into() }];
                        in_file(&mut error, options.files.get(k));
                        errors.extend(error);
                    }
                }
            }
        }
        by_file.push(errors);
    }
    if has_chain {
        let of: Vec<usize> = lowered.iter().enumerate().flat_map(|(k, l)| l.iter().flatten().map(move |_| k)).collect();
        let programs: Vec<ir::Program> = lowered.into_iter().flatten().flatten().collect();
        for (program, position, text) in ir::chains::by_file(&programs) {
            let mut error = [Error { position, text }];
            in_file(&mut error, options.files.get(of[program]));
            let errors = &mut by_file[of[program]];
            errors.retain(|e| (e.position.line, e.position.column) != (error[0].position.line, error[0].position.column));
            errors.extend(error);
        }
        return (Err(by_file.into_iter().flatten().collect()), Vec::new());
    }
    let mut accepted = Vec::new();
    let made = translate_into(models, lowered, options, &mut accepted);
    (made, accepted)
}

fn translate_into(models: &[&sem::Model], lowerings: Vec<Lowering>, options: Options, accepted: &mut Vec<Accepted>) -> Result<Vec<Class>, Vec<Error>> {
    let (mut lowered, mut errors) = (Vec::new(), Vec::new());
    lines::start();
    for (k, (m, lowering)) in models.iter().zip(lowerings).enumerate() {
        let before = errors.len();
        match lowering {
            // [MF] Before the points of the programs, and a function which nothing refers to as well.
            Ok(_) if m.programs.iter().any(cobaltite_semantics::user_functions::is_function) => {
                for p in m.programs.iter().filter(|p| cobaltite_semantics::user_functions::is_function(p)) {
                    let heading = p.node.descendant(&["functionDefinition", "identificationDivision", "functionIdParagraph"]).unwrap_or_else(|| p.node.clone());
                    errors.extend(syntax::error::<()>(&heading, format!("not supported yet: the user function {} in Java", p.name)).err());
                }
            }
            Ok(mut programs) => {
                programs.iter_mut().for_each(|p| p.unset.clear());
                let file = options.files.get(k).cloned().unwrap_or_default();
                for notice in programs.iter().flat_map(|p| &p.unspecified_notices) {
                    if !accepted.iter().any(|(f, a)| *f == file && a.code == notice.code) {
                        accepted.push((file.clone(), notice.clone()));
                    }
                }
                for (program, l) in m.programs.iter().filter(|p| !p.is_prototype()).zip(&programs) {
                    let is_object = |i: &cobaltite_semantics::DataItem| i.usage == cobaltite_semantics::Usage::ObjectReference;
                    let is_micro_focus = l.rules.objects == ir::Objects::MicroFocus;
                    let what = match () {
                        _ if is_micro_focus => continue,
                        _ if !matches!(l.unit, ir::Unit::Program) => "classes and methods",
                        _ if l.blocks.iter().any(|b| matches!(b.end, ir::End::Invoke(_))) || program.items.iter().any(is_object) => "INVOKE and object references",
                        _ => continue,
                    };
                    errors.extend(syntax::error::<()>(&program.node, format!("not supported in Java: {what}")).err());
                }
                // INVOKE has its own way to pass items, which has no storage without a size.
                for (program, l) in m.programs.iter().filter(|p| !p.is_prototype()).zip(&programs) {
                    let is_unbounded = |p: &ir::Place| p.item.is_some_and(|i| program.is_unbounded_group(i));
                    let invokes = |b: &ir::Block| match &b.end {
                        ir::End::Invoke(i) => i.cobol.iter().flatten().any(|a| is_unbounded(&a.place)) || i.arguments.iter().any(|a| is_unbounded(&a.place)),
                        _ => false,
                    };
                    let has_table = program.items.iter().any(|i| i.occurs.is_some_and(|o| o.unbounded));
                    if has_table && (matches!(l.unit, ir::Unit::Method(_)) || l.blocks.iter().any(invokes)) {
                        errors.extend(syntax::error::<()>(&program.node, "not supported in Java: OCCURS UNBOUNDED in a method, or in a group which INVOKE passes; run and compile have it").err());
                    }
                }
                // [MF] A parameter `ANY LENGTH` takes the length of its argument at each CALL, which Java does not have.
                for (program, l) in m.programs.iter().filter(|p| !p.is_prototype()).zip(&programs) {
                    for a in &l.any_lengths {
                        let name = l.parameter_name(a.number);
                        let text = format!("not supported in Java: {name}, whose length is that of the argument (ANY LENGTH); run and compile have it");
                        errors.extend(syntax::error::<()>(&program.items[a.item].node, text).err());
                    }
                }
                lowered.push(programs);
            }
            Err(e) => errors.extend(e),
        }
        in_file(&mut errors[before..], options.files.get(k));
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    // [MF OO COBOL] What only all classes of the run together tell, as `run` refuses it or warns of it.
    let faults = ir::check_classes(&lowered);
    for (k, notice) in faults.notices {
        let file = options.files.get(k).cloned().unwrap_or_default();
        if !accepted.iter().any(|(f, a)| *f == file && a.code == notice.code) {
            accepted.push((file, notice));
        }
    }
    if !faults.errors.is_empty() {
        let mut refused = Vec::new();
        for (k, e) in faults.errors {
            let mut told = [e];
            in_file(&mut told, options.files.get(k));
            refused.extend(told);
        }
        return Err(refused);
    }
    let mut programs = Vec::new();
    // The source file of each program.
    let mut sources = Vec::new();
    // And which source it is of.
    let mut models_of = Vec::new();
    for (k, (m, l)) in models.iter().zip(&mut lowered).enumerate() {
        let before = errors.len();
        for p in m.programs.iter().filter(|p| !matches!(p.settings.rules.storage.embedded_sign, None | Some(cobaltite_semantics::EmbeddedSign::Ascii))) {
            let text = "not supported in Java: signs in digits other than those of SIGN\"ASCII\", such as those of IBM (SIGN\"EBCDIC\")";
            errors.extend(syntax::error::<()>(&p.node, text).err());
        }
        // "This directive is supported for native COBOL only" (GUID-A34A0AD2 of Visual COBOL 11.0).
        for p in m.programs.iter().filter(|p| p.settings.return_code_comp5) {
            errors.extend(syntax::error::<()>(&p.node, "not supported in Java: RTNCODE-TYPE\"COMP5\", which Micro Focus has for native COBOL only").err());
        }
        // "This directive is supported for native COBOL only" (HRCDRHCDIR8X of Visual COBOL 11.0).
        for p in m.programs.iter().filter(|p| p.settings.maps_names) {
            errors.extend(syntax::error::<()>(&p.node, "not supported in Java: MAPNAME, which Micro Focus has for native COBOL only").err());
        }
        // T0237: the SQLCA which GEN-SQLCA of OpenESQL adds (GUID-F3AFCCF2) is storage which the lowering gives as places
        // without data items, while the translation declares fields only for items.
        for p in m.programs.iter().filter(|p| p.settings.open_esql.is_some_and(|o| o.gen_sqlca)) {
            let text = "not supported in Java: GEN-SQLCA of OpenESQL, whose SQLCA (GUID-F3AFCCF2) has no data items to declare as fields";
            errors.extend(syntax::error::<()>(&p.node, text).err());
        }
        // The CONNECT which INIT makes at the start of the program is in the lowering only (T0514).
        for p in m.programs.iter().filter(|p| p.settings.open_esql.is_some_and(|o| o.init)) {
            let text = "not supported in Java: INIT of OpenESQL, which connects at the start of the program (ibk1742952485065 of Visual COBOL 12.0)";
            errors.extend(syntax::error::<()>(&p.node, text).err());
        }
        for p in m.programs.iter().filter(|p| p.settings.rules.storage.ebcdic == Some(true)) {
            errors.extend(syntax::error::<()>(&p.node, "not supported in Java: EBCDIC data (CHARSET\"EBCDIC\")").err());
        }
        let first = programs.len();
        programs.extend(nest::programs(m, l, first));
        sources.resize(programs.len(), options.files.get(k).cloned().unwrap_or_default());
        models_of.resize(programs.len(), k);
        in_file(&mut errors[before..], options.files.get(k));
    }
    let mut lowered: Vec<ir::Program> = lowered.into_iter().flatten().collect();
    // The number of the program around one is that in its own source, and here among those of all.
    lowered.iter_mut().zip(&programs).for_each(|(l, p)| l.parent = p.parent);
    // The point USQ097 at `unguaranteed`: a statement of Pro*COBOL gives COMP a number beyond its PICTURE.
    numbers::fill_binaries(lowered.iter().flat_map(|p| &p.blocks).flat_map(|b| &b.operations).any(|(o, _)| {
        matches!(o, ir::Operation::Sql(s) if s.oracle.is_some() && s.unspecified.iter().any(|(code, level)| code == "USQ097" && level == "unguaranteed"))
    }));
    for (n, (program, lowered)) in programs.iter().zip(&lowered).enumerate() {
        let before = errors.len();
        let nchar = models[models_of[n]].programs.iter().any(|p| p.settings.nchar);
        // DISPLAY-1, and USAGE NCHAR or JAPANESE of Micro Focus under NCHAR (HRLHLHEDBC0O): the Java runtime has no
        // DBCS items. Without the directive they are only bytes of a group used as a whole, and lowering refuses all
        // else with them.
        let is_wide = |u: &cobaltite_semantics::Usage| match u {
            cobaltite_semantics::Usage::Display1 => true,
            cobaltite_semantics::Usage::Other(u) => nchar && (u == "NCHAR" || u == "JAPANESE"),
            _ => false,
        };
        for i in program.items.iter().filter(|i| is_wide(&i.usage)) {
            let text = format!("not supported in Java: {}, which has DBCS characters", i.name.as_deref().unwrap_or("FILLER"));
            errors.extend(syntax::error::<()>(&i.node, text).err());
        }
        if lowered.buckets.is_some() {
            let with = [
                (!program.named(&["declaratives"]).is_empty(), "DECLARATIVES"),
                (!lowered.entries.is_empty(), "ENTRY statements"),
                (program.procedures.iter().any(|p| p.is_parameterized), "parameterized sections"),
            ];
            // [MF] What performs procedures without a PERFORM statement, or starts elsewhere than at the first one.
            for (_, what) in with.iter().filter(|w| w.0) {
                errors.extend(syntax::error::<()>(&program.node, format!("not supported in Java yet: PERFORM-TYPE other than \"MF\" in a program with {what}")).err());
            }
        }
        let gives = |b: &ir::Block| matches!(b.end, ir::End::Call { returning: Some(ir::Returning::Item(_)), .. });
        let is_rm = lowered.rules.by_value == ir::ByValue::GivingByReference;
        // [MF] The Java runtime has the standard call convention only (T0595).
        let with_1024 = |b: &ir::Block| matches!(b.end, ir::End::Call { convention, .. } if convention.returning_is_first);
        if lowered.returning_is_first || lowered.blocks.iter().any(with_1024) {
            errors.extend(syntax::error::<()>(&program.node, CALL_CONVENTION_1024).err());
        } else if lowered.has_giving || is_rm && lowered.blocks.iter().any(gives) {
            let text = "not supported in Java: GIVING as one more argument BY REFERENCE, as RM/COBOL has it (run.by-value = \"giving-by-reference\")";
            errors.extend(syntax::error::<()>(&program.node, text).err());
        }
        // [MF] The Java runtime makes no such copies yet (T0680).
        for position in &lowered.prototype_copies {
            let text = "not supported in Java yet: a copy which the call prototype of a CALL asks for, DELIMITED or a binary item BY VALUE or after RETURNING of another size or usage, or an argument BY CONTENT of CALL ... AS which is described otherwise than the parameter (HRLHLHDPF602, HRCDRHCDIR7K)";
            errors.push(Error { position: position.clone(), text: text.into() });
        }
        // [MF] The Java runtime has no places which are bits yet.
        for (position, what) in &lowered.bit_items {
            errors.push(Error { position: position.clone(), text: format!("not supported in Java yet: {what}") });
        }
        if lowered.sort_return.is_some() {
            errors.extend(syntax::error::<()>(&program.node, "not supported in Java: SORT-RETURN").err());
        }
        for c in &lowered.communications {
            let text = format!("not supported in Java: the communication module, which {} is for", c.name);
            errors.push(Error { position: c.position.clone(), text });
        }
        // Only those for errors of files are translated.
        for d in program.named(&["declarativeSection"]) {
            let using = d.child_named("sentence").and_then(|s| s.descendant(&["statement", "useStatement"]));
            let what = match using.as_ref().and_then(|u| syntax::nodes(u).into_iter().next()) {
                None => continue,
                Some(c) if c.is_node_named("errorDeclarative") => continue,
                // They are only performed with the switch for debugging, which Java does not have.
                Some(c) if c.is_node_named("debugDeclarative") => continue,
                Some(c) if c.is_node_named("beforeReportingDeclarative") => continue,
                Some(_) => "this USE",
            };
            errors.extend(syntax::error::<()>(&d, format!("not supported in Java: {what}")).err());
        }
        if lowered.cics.is_some() {
            errors.extend(syntax::error::<()>(&program.node, "not supported in Java: EXEC CICS").err());
        }
        if let Some(b) = lowered.blocks.iter().find(|b| matches!(b.end, ir::End::Dli { .. })) {
            errors.push(Error { position: b.end_position.clone(), text: "not supported in Java: EXEC DLI".into() });
        }
        let is_xml_parse = |o: &ir::Operation| matches!(o, ir::Operation::Markup(m) if matches!(**m, ir::Markup::StartXml(_)));
        if let Some((_, position)) = lowered.blocks.iter().flat_map(|b| &b.operations).find(|o| is_xml_parse(&o.0)) {
            errors.push(Error { position: position.clone(), text: XML_PARSE.into() });
        }
        for (f, described) in lowered.files.iter().zip(&program.files).filter(|(f, _)| f.outer.is_none()) {
            // The name of a literal is read in the encoding of the source, see `encoded.rs`.
            if let ir::Operand::Text(name) = &f.assigned {
                if let Err(e) = lowered.name_of_bytes(name) {
                    let text = format!("ASSIGN of {}: {e}, the encoding in which the source is read", f.name);
                    errors.extend(syntax::error::<()>(&described.name_node, text).err());
                    continue;
                }
                let named = crate::encoded::Named::File;
                if !name.is_ascii() && crate::encoded::run_time_name(lowered, "", named, &f.name).is_none() {
                    let text = format!("not supported in Java: {}", crate::encoded::no_decoder(lowered, named, &f.name));
                    errors.extend(syntax::error::<()>(&described.name_node, text).err());
                    continue;
                }
            }
            let lengths = described.records.iter().filter_map(|&r| program.items[r].layout).map(|l| l.total() as usize);
            let is_whole = |n: usize| n == f.record.size || f.smallest < f.record.size;
            let what = match () {
                // Only reports are printed to it, which has no records.
                _ if f.has_reports => continue,
                // The area of the others keeps what is after a shorter record: `has_longer_area`.
                _ if !f.is_for_sort => continue,
                _ if lengths.clone().max() != Some(f.record.size) => "RECORD CONTAINS with more characters than in the records of",
                _ if !lengths.clone().all(is_whole) => "records with fewer characters than RECORD CONTAINS has in",
                _ => continue,
            };
            let text = format!("not supported in Java: {what} {}", f.name);
            errors.extend(syntax::error::<()>(&described.name_node, text).err());
        }
        errors.extend(rules::unsupported(program, lowered));
        in_file(&mut errors[before..], sources.get(n));
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // The errors of what looks at all programs together, which have the index of the program, each with its file.
    let placed = |errors: Vec<(usize, Error)>| -> Vec<Error> {
        let placed = errors.into_iter().map(|(n, error)| {
            let mut error = [error];
            in_file(&mut error, sources.get(n));
            error
        });
        placed.flatten().collect()
    };
    // [MF] [IBM] A name more than once after USING; [MF] ENTRY with USING.
    let errors = placed(letters::refused(&lowered).into_iter().chain(repeated::arranged(&mut lowered)).map(|(n, position, text)| (n, Error { position, text })).collect());
    if !errors.is_empty() {
        return Err(errors);
    }
    // Only a program which a run can start with carries undefined marks, as the first program of
    // `cobaltite_ir::join` does: Java gives `main` to each program which nobody calls, which need
    // not be the first. A program which others call is never the first of its run.
    let starts: Vec<bool> = {
        let world = calls::World::with(&programs, &lowered, options.unit_test).map_err(placed)?;
        (0..lowered.len()).map(|i| world.starts(i)).collect()
    };
    lowered.iter_mut().zip(&starts).filter(|(_, s)| !**s).for_each(|(l, _)| ir::undefined::not_first(l));
    // The points which only a run that starts with a program meets, as `run` tells them of its first one.
    for (n, l) in lowered.iter().enumerate().filter(|(n, _)| starts[*n]) {
        let file = sources.get(n).cloned().unwrap_or_default();
        for notice in &l.as_first.notices {
            if !accepted.iter().any(|(f, a)| *f == file && a.code == notice.code) {
                accepted.push((file.clone(), notice.clone()));
            }
        }
    }
    let routines = ir::library::refused_routines(&lowered).into_iter().map(|r| (r.program, r.position, r.text));
    // [MF] And a literal which names several programs only by AS, which `run` refuses before the run (`ir::refused_calls`).
    let by_as = ir::shared_names(&lowered, &|p, name| cobaltite_description::given::can_answer(p.library, p.oracle.is_some(), name), &cobaltite_description::services::is_routine).into_iter().filter(|s| s.is_by_as).map(|s| (s.program, s.position, s.text));
    let refused = ir::undefined::refused_calls(&lowered).into_iter().chain(ir::untold_arguments(&lowered)).chain(routines).chain(by_as).chain(ir::externals::refused_records(&lowered));
    let errors = placed(refused.map(|(n, position, text)| (n, Error { position, text: text.replacen("not supported: ", "not supported in Java: ", 1) })).collect());
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut world = calls::World::with(&programs, &lowered, options.unit_test).map_err(placed)?;
    world.models = models_of;
    let errors = placed(objects::unsupported_in(&world));
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut translators: Vec<Translator> = (0..programs.len()).map(|i| Translator::new(i, &world)).collect();
    for (t, source) in translators.iter_mut().zip(sources) {
        t.source = source;
    }
    // As the interpreter and the compiler refuse it.
    if let Some(r) = translators[0].ir.returned_by_header().filter(|_| !options.is_part) {
        return Err(translators[0].refused(&format!("{} gives back {r} with RETURNING, so it has to be called by another program", translators[0].ir.name)));
    }
    // A method: its object is new for each INVOKE, and its storage lives by other rules than that of a program. Not yet: those
    // records of one.
    let unlinked = translators.iter().filter(|t| t.is_method() && t.is_called() && t.ir.based.iter().any(|b| b.unlinked));
    let errors: Vec<Error> = unlinked.flat_map(|t| t.refused("not supported in Java: records of the LINKAGE SECTION which are not parameters and get an address, which each call of Micro Focus unlinks without STICKY-LINKAGE")).collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    // A program with parameters has no `main`, so none which it gets the command line in.
    let started = translators.iter().filter(|t| t.ir.command_line_linkage && !t.ir.parameters.is_empty() && !world.is_called(t.id));
    let errors: Vec<Error> = started.flat_map(|t| t.refused("not supported in Java: COMMAND-LINE-LINKAGE, as a program with parameters cannot be run first")).collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    // [MF] NOPARAMCOUNTCHECK (HRCDRHCDIR51): the interpreter refuses a call with fewer arguments, and a main program whose
    // parameters get no storage, when they happen (cobaltite_ir::check_parameter_count, check_main_program); Java does not
    // check them. A LINKAGE SECTION without parameters is as with PARAMCOUNTCHECK.
    let unchecked = translators.iter().filter(|t| !t.ir.checks_parameter_count && !t.ir.parameters.is_empty());
    let errors: Vec<Error> = unchecked.flat_map(|t| t.refused(NO_PARAMETER_COUNT_CHECK)).collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    // [MF] What `cobaltite run` refuses when it happens, and Java does not check: COMP without a value, whose stores of
    // numbers which do not fit binary items are refused (HRCDRHCDIR1Z).
    let comp = translators.iter().filter(|t| t.ir.comp_overflow_undefined);
    // [MF] COMP"UNPACKED": reading an item with a byte which is neither a digit nor a sign of RM/COBOL is refused (UDI016).
    let unpacked = translators.iter().filter(|t| t.program.items.iter().any(|i| i.usage == cobaltite_semantics::Usage::Unpacked));
    // [MF] STICKY-LINKAGE: a link kept to a copy of a call before, which the interpreter refuses (HRCDRHCDIR6S).
    let lowered: Vec<&ir::Program> = translators.iter().map(|t| t.ir).collect();
    let kept = ir::programs::keep_links_to_copies(&lowered);
    let errors: Vec<Error> = comp
        .flat_map(|t| t.refused(COMP_OVERFLOW))
        .chain(unpacked.flat_map(|t| t.refused(COMP_UNPACKED)))
        .chain(kept.iter().flat_map(|&(i, value)| translators[i].refused(if value == "1" { KEPT_COPY_AT_ENTRY } else { KEPT_COPY })))
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    let errors_of = |all: &mut [Translator]| -> Vec<Error> { all.iter_mut().flat_map(|t| t.taken_errors()).collect() };
    // Programs in others come after these, and use their names.
    for i in 0..translators.len() {
        let (before, rest) = translators.split_at_mut(i);
        let t = &mut rest[0];
        if let Some(outer) = t.program.parent {
            let outer = &before[outer];
            t.fields = outer.fields.clone();
            let files = (outer.fields.files.clone(), outer.fields.file_records.clone());
            t.outer_files = std::iter::once(files).chain(outer.outer_files.iter().cloned()).collect();
        }
        // What it reads of cobaltite_runtime follows the rules of its run (`run_unit.rs`), here and below.
        world.run[t.id].in_force();
        t.find_units();
        t.find_fields();
        objects::inherit_fields(before, t);
    }
    let errors = errors_of(&mut translators);
    if !errors.is_empty() {
        return Err(errors);
    }
    let interfaces = Rc::new(translators.iter().map(|t| t.interface()).collect::<Vec<_>>());
    let mut written = Vec::new();
    // The inner ones first, to know what they need of those around them.
    for i in (0..translators.len()).rev() {
        let t = &mut translators[i];
        t.interfaces = interfaces.clone();
        world.run[t.id].in_force();
        let about = t.about();
        written.push((about, t.procedures()));
        if let Some(outer) = t.program.parent {
            let needs = t.needs();
            translators[outer].add_needs(needs);
        }
    }
    // What callers need of the parameters.
    let demands: Vec<_> = translators.iter_mut().flat_map(|t| std::mem::take(&mut t.demands)).collect();
    for (id, item, is_set) in demands {
        let fields = &mut translators[id].fields;
        if is_set { fields.set_as_text.insert(item) } else { fields.read_as_text.insert(item) };
    }
    // A recursive program keeps the text of its groups which are parameters in its frame.
    for t in translators.iter_mut().filter(|t| t.ir.is_recursive && matches!(t.ir.unit, ir::Unit::Program)) {
        let interface = t.interface();
        let groups: Vec<sem::ItemId> =
            interface.parameters.iter().chain(&interface.returning).filter(|p| !p.is_area && t.program.items[p.item].is_group()).map(|p| p.item).collect();
        t.fields.read_as_text.extend(&groups);
        t.fields.set_as_text.extend(groups);
    }
    let closed: Vec<usize> = translators.iter().flat_map(|t| t.closed.iter().copied()).collect();
    for t in &mut translators {
        t.closes_files = t.files_of(t.id) && closed.iter().any(|&c| world.is_in(t.id, c));
    }
    let mut errors = errors_of(&mut translators);
    let mut out = Vec::new();
    // The classes of inner programs, for those around them.
    let mut inner: HashMap<usize, Vec<Vec<String>>> = HashMap::new();
    let mut notes_inside = Vec::new();
    let mut switches = BTreeSet::new();
    for (mut t, (about, procedures)) in translators.into_iter().rev().zip(written) {
        world.run[t.id].in_force();
        let declarations = t.declarations();
        switches.extend(&t.switches);
        if !t.errors.is_empty() {
            errors.extend(t.taken_errors());
            continue;
        }
        let mut classes = inner.remove(&t.id).unwrap_or_default();
        classes.reverse();
        let body = [declarations.0, procedures, declarations.1, classes.concat()].concat();
        // The first program, which `run` starts, is called by a program of the run, and so is every other one. Not of a test
        // suite, whose driver has the `main`.
        if t.id == 0 && !options.unit_test && matches!(t.ir.unit, ir::Unit::Program) && (0..world.all.len()).all(|i| !world.starts(i)) {
            let text = format!("{} is called by a program of the run, so no class has a main and none can start a run; start it by a program which calls it", t.ir.name.to_uppercase());
            t.notes.extend(t.refused(&text));
        }
        notes_inside.append(&mut t.notes);
        match t.program.parent {
            Some(outer) => {
                inner.entry(outer).or_default().push(t.inner_class(&about, body));
            }
            None => out.push(t.class(&about, body, std::mem::take(&mut notes_inside))),
        }
    }
    out.reverse();
    if let Some(&highest) = switches.last() {
        out.push(switches_class(&options.switches, highest));
    }
    if options.unit_test && errors.is_empty() {
        let uses_files = out.iter().any(|c| c.uses_files);
        out.push(unit::driver(&world, uses_files));
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

/// Gives the errors which are in no copybook the file of their source, if it was given: the sources are translated
/// together, and nobody could tell in which of them these are.
fn in_file(errors: &mut [Error], file: Option<&String>) {
    if let Some(file) = file.filter(|f| !f.is_empty()) {
        for e in errors {
            e.position = std::mem::take(&mut e.position).in_file(file);
        }
    }
}

/// The class with the switches, as they are at first. SET changes them.
fn switches_class(given: &[bool], highest: u8) -> Class {
    let count = given.len().max(highest as usize + 1);
    let all: Vec<&str> = (0..count).map(|i| if given.get(i) == Some(&true) { "true" } else { "false" }).collect();
    let source = format!(
        "/** The switches of all programs, SWITCH-0 or UPSI-0 and those after it, as `cobaltite java --switches` gave them. */\n\
         final class {SWITCHES} {{\n    static final boolean[] on = {{{}}};\n}}\n",
        all.join(", ")
    );
    Class {
        table: String::new(),
        name: SWITCHES.into(),
        source,
        notes: Vec::new(),
        uses_files: false,
        uses_keys: false,
        uses_sort: false,
        uses_floats: false,
        uses_functions: false,
        uses_unit_test: false,
        uses_sql: false,
        uses_markup: false,
        uses_library: false,
    }
}

/// Identifies a [`Position`].
/// A place in the source: its file, line and column, and those of each statement which copied it in,
/// so that each copy of a copybook is a place of its own.
type At = (Option<Rc<str>>, i32, i32, Vec<(Option<Rc<str>>, i32, i32)>);

fn key(p: &Position) -> At {
    let mut copies = Vec::new();
    let mut at = p.copied_at.as_deref();
    while let Some(c) = at {
        copies.push((c.file.clone(), c.line, c.column));
        at = c.copied_at.as_deref();
    }
    (p.file.clone(), p.line, p.column, copies)
}

struct Translator<'a> {
    /// Its index in what knows about all programs.
    id: usize,
    world: &'a calls::World<'a>,
    interfaces: Rc<Vec<calls::Interface<'a>>>,
    /// Parameters of other programs which this one sets (`true`) or reads as
    /// a whole.
    demands: Vec<(usize, sem::ItemId, bool)>,
    /// Those which this one cancels, and which have files.
    closed: Vec<usize>,
    /// The method `closeFiles` is needed.
    closes_files: bool,
    program: &'a nest::Program,
    ir: &'a ir::Program,
    class: String,
    /// The operations of each statement, by its position, in order.
    operations: HashMap<At, Vec<&'a ir::Operation>>,
    /// The same for where control goes at its end.
    ends: HashMap<At, Vec<&'a ir::End>>,
    /// What names in the source stand for.
    definitions: HashMap<*const Tree, sem::Definition>,
    comments: comments::Comments,
    fields: data::Fields,
    /// The names and records of the files of the programs around it, the
    /// closest one first.
    outer_files: Vec<(Vec<String>, Vec<Option<sem::ItemId>>)>,
    units: Vec<procedures::Unit>,
    /// [MF] The ENTRY statements, in the order of `entries` of the program.
    entry_statements: Vec<Rc<Tree>>,
    /// [MF] The entry point which the next `call_one` calls, instead of the program.
    entering: Option<usize>,
    /// The field with the number of arguments of the CALL, if some CALL has fewer than the program has parameters: see `missing.rs`.
    arguments_given: Option<String>,
    /// The fields with the storage which its parameters are in, by their numbers: see `undefined::carried`.
    behind: std::collections::BTreeMap<usize, String>,
    /// [`Translator::given_before`] has checked the arguments of the CALL which is written.
    arguments_checked: bool,
    /// The first and last unit of each range which is performed.
    performed: BTreeSet<(usize, usize)>,
    /// The fields of the sections of the DECLARATIVES, by their procedures.
    declaratives: HashMap<usize, String>,
    /// The first unit of the DECLARATIVES, or the number of units.
    first_declarative: usize,
    /// Methods which call those of several units.
    ranges: Vec<(String, (usize, usize))>,
    /// The method `perform` is needed, which follows jumps.
    follows_jumps: bool,
    /// [MF] The field with the PERFORMs which have not come back, with a PERFORM-TYPE other than "MF" (`Cobol.Performs`).
    performs: Option<String>,
    /// [MF] The PERFORMs with such a type, each by its place and a number which tells apart those at one place: `by` of `Cobol.Performs`.
    performs_by: Vec<(At, usize)>,
    /// The field with the PERFORMs which have not come back, if the program can come to where another one than the
    /// innermost ends, which then comes back (`any-end-comes-back` of `run.performs-left`).
    any_end: Option<String>,
    /// The fields with where the GO TO of each paragraph which ALTER changes goes, by the
    /// paragraph: `null` where it went at first.
    altered: HashMap<usize, String>,
    /// The field with the independent segment which control is in, 0 if none, if a GO TO there
    /// is altered: control which comes in from elsewhere renews it.
    segment_field: Option<String>,
    uses_return_code: bool,
    /// A PERFORM can be active within itself, see `Cobol.nesting`.
    nests: bool,
    /// The fields of the special registers of JSON and XML which are used, see `markup.rs`.
    markup_registers: BTreeSet<&'static str>,
    /// The local variables for the places without an item which a PERFORM of a parameterized
    /// section sets, by their addresses: see `sections.rs`.
    temporaries: HashMap<usize, String>,
    /// Those of them which are numbers that a SET has held, with the range of the item from which they were taken (`held.rs`).
    numbers_sent: HashMap<usize, numbers::Num>,
    /// What a CALL gives is read into local variables first, as the program which is called can be this one: see `calls.rs`.
    keeps_given: bool,
    /// The operations which compute the arguments of parameterized sections, by the addresses
    /// of the places which they set.
    temporary_writes: HashMap<usize, Vec<&'a ir::Operation>>,
    /// The fields which count for PERFORM ... TIMES, with their types.
    counters: Vec<(&'static str, String)>,
    /// The constants of the EXEC SQL statements, see `sql.rs`.
    sql_statements: Vec<String>,
    /// While the cases of an EXEC SQL statement are written: the subscripts which the lambda
    /// uses, each with the name of the local which keeps it (`places.rs`, `sql.rs`).
    sql_indices: Option<Vec<(String, String)>>,
    /// While a STRING, UNSTRING or INSPECT about national characters is written, see `strings.rs`.
    is_wide: bool,
    /// What a [`ir::Expression::Value`] stands for.
    value: Option<numbers::Num>,
    /// [GC] Whether the operand which `value` stands for is an item of 4 bytes without a sign: the rules of one integer count
    /// it as a signed number of 32 bits.
    value_unsigned4: bool,
    /// The decimals it is computed with, see [`numbers::decimals_of`].
    value_decimals: Option<i32>,
    /// Its `BigDecimal` has as many decimals as it is computed with, see
    /// [`Translator::exact`].
    value_is_exact: bool,
    /// A division by zero is caught: see [`Translator::unless_divided_by_zero`].
    catches_zero: bool,
    /// What it stands for in floating point of IBM.
    hexadecimal_value: Option<String>,
    /// What is computed has ON SIZE ERROR, which matters for powers and sums there.
    is_checked: bool,
    /// Intermediate results with too many digits are found by tests before: see [`Translator::size_tests`].
    tests_sizes: bool,
    /// What an `Expression::Value` stands for is computed with such an item: see [`Translator::has_filled`].
    value_is_filled: bool,
    /// The item with the subscript ALL, and the code for the occurrence which is meant.
    occurrence: Option<(cobaltite_semantics::ItemId, String)>,
    /// Reading the index of a subscript whose warning the subscript tells itself (T1350).
    quiet_index: usize,
    /// What the MOVE which is being written sends.
    sent: Option<sent::Sent<'a>>,
    /// The pairs which the statement asks when the turn of a receiver comes.
    late_shares: Vec<sent::LateShares<'a>>,
    /// While a statement of `looks::has_own_looks` is written: the operation which is.
    moving: Option<&'a ir::Operation>,
    /// While a MOVE sends what one of its receivers can change.
    kept: Option<held::Kept<'a>>,
    /// The variables with the values of functions which the statement computes before it changes one of their arguments, by
    /// [`held::function_key`].
    held_values: HashMap<String, numbers::Num>,
    /// The receivers of the statement which are looked at when their turn comes (`looks.rs`).
    turns: Vec<looks::Turn<'a>>,
    /// The operations of the statement whose looks are written.
    looked: Vec<&'a ir::Operation>,
    /// The moves of the statement whose marks are taken, in that order, and how many receivers have got them.
    taken: Vec<&'a ir::Operation>,
    carried_to: usize,
    /// The variable with what EXEC SQL left not known of the item which the MOVE sends.
    not_known: Option<String>,
    /// Those which send a copy: what is sent was looked at when that was made.
    of_copy: Vec<&'a ir::Operation>,
    /// The looks which are written stand at their operation, which control has come to.
    is_at_operation: bool,
    /// The statement of which the variables of what it keeps are declared already, and of how many of its parts.
    held: Option<(At, usize)>,
    /// The decimals which are needed of the next quotient, if it is the whole
    /// of what is stored and has more of them than that.
    quotient: Option<u32>,
    /// [MF] That quotient keeps its sign when it is cut to zero (HRLHLHDPF60RS005).
    quotient_keeps_sign: bool,
    /// [HI] The next store is one of an arithmetic statement which asks for the sign of a zero (`Store::asks_sign_of_zero`).
    asks_sign_of_zero: bool,
    /// Sums are for a 4-byte COMP-5 item, where they wrap around as in Java.
    wraps: bool,
    /// The targets of the arithmetic statement without ON SIZE ERROR being translated whose value a
    /// size error leaves undefined: these end the run then, as `statements::check_result` of
    /// cobaltite-runtime does (yaGIFm~isanvDJYFRzN45g); `Unchecked::CUT` elsewhere.
    unchecked: cobaltite_ir::Unchecked,
    /// The path of the item of a loop, and the largest value it can have while
    /// that goes on.
    limit: Option<(String, u128)>,
    /// Only the name of a field: for the methods of its class.
    relative: bool,
    /// The level 88 conditions with a method, and what that tells.
    conditions: HashMap<usize, ir::Condition>,
    /// The numbers of the switches which it uses, see `switches_class`.
    switches: BTreeSet<u8>,
    position: Position,
    /// The source file, as a run-time error tells it.
    source: String,
    notes: Vec<Error>,
    errors: Vec<Error>,
    method: statements::Method,
    /// [MF] The invocation of a method which INVOKE calls, in place of the object of a program.
    invoked: Option<String>,
    /// The CALL which is translated finds the program by a name in an item: what cannot be done ends the run there, as the
    /// program is only one which it can be for.
    by_item: bool,
    /// [MF] Where the item after RETURNING of the call which was made last is, whose subscripts were read before the call
    /// (`give_returning`).
    returned_at: Option<cobaltite_ir::Place>,
    /// [MF] Items of WITH DATA, which are fields of the class whose data they copy.
    inherited: HashSet<sem::ItemId>,
}

/// The note for a PERFORM which can be executed within itself, also after a
/// jump out of it, for a dialect in which the first one does not stay active. COBOL does not define that.
pub const AGAIN: &str = "This PERFORM can be executed again before it has come back, which COBOL does not define. \
    In Java each one comes back, as with GnuCOBOL; Enterprise COBOL forgets the first one";

impl<'a> Translator<'a> {
    fn new(id: usize, world: &'a calls::World<'a>) -> Translator<'a> {
        let (program, lowered) = world.all[id];
        let mut operations: HashMap<At, Vec<&ir::Operation>> = HashMap::new();
        let mut ends: HashMap<At, Vec<&ir::End>> = HashMap::new();
        let mut temporary_writes: HashMap<usize, Vec<&ir::Operation>> = HashMap::new();
        let never = calls::never_given(lowered, !world.starts(id) && !lowered.is_suite);
        for b in lowered.blocks.iter().enumerate().filter(|(i, _)| !never.contains(i)).map(|(_, b)| b) {
            for (operation, position) in &b.operations {
                operations.entry(key(position)).or_default().push(operation);
                let targets: Vec<&ir::Place> = match operation {
                    ir::Operation::Move { to, .. } => to.iter().collect(),
                    ir::Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
                    _ => Vec::new(),
                };
                for t in targets.into_iter().filter(|t| t.item.is_none() && matches!(t.name.as_str(), "(argument)" | "(content)")) {
                    temporary_writes.entry(t.address).or_default().push(operation);
                }
            }
            ends.entry(key(&b.end_position)).or_default().push(&b.end);
        }
        Translator {
            id,
            world,
            interfaces: Rc::default(),
            demands: Vec::new(),
            closed: Vec::new(),
            closes_files: false,
            program,
            ir: lowered,
            class: world.classes[id].clone(),
            operations,
            ends,
            definitions: program.references.iter().map(|(node, d)| (Rc::as_ptr(node), *d)).collect(),
            comments: comments::Comments::of(&program.node),
            fields: data::Fields::default(),
            outer_files: Vec::new(),
            units: Vec::new(),
            entry_statements: Vec::new(),
            entering: None,
            arguments_given: None,
            behind: Default::default(),
            arguments_checked: false,
            performed: BTreeSet::new(),
            declaratives: HashMap::new(),
            first_declarative: 0,
            ranges: Vec::new(),
            follows_jumps: false,
            performs: None,
            performs_by: Vec::new(),
            any_end: None,
            altered: HashMap::new(),
            segment_field: None,
            // Who calls it looks at it.
            uses_return_code: world.uses_return_code && world.is_called(id),
            nests: false,
            markup_registers: BTreeSet::new(),
            temporaries: HashMap::new(),
            numbers_sent: HashMap::new(),
            keeps_given: false,
            temporary_writes,
            counters: Vec::new(),
            sql_statements: Vec::new(),
            sql_indices: None,
            is_wide: false,
            value: None,
            value_unsigned4: false,
            value_decimals: None,
            value_is_exact: false,
            hexadecimal_value: None,
            is_checked: false,
            tests_sizes: false,
            value_is_filled: false,
            occurrence: None,
            quiet_index: 0,
            sent: None,
            late_shares: Vec::new(),
            moving: None,
            kept: None,
            held_values: HashMap::new(),
            turns: Vec::new(),
            looked: Vec::new(),
            taken: Vec::new(),
            carried_to: 0,
            not_known: None,
            of_copy: Vec::new(),
            is_at_operation: false,
            held: None,
            catches_zero: false,
            quotient: None,
            quotient_keeps_sign: false,
            asks_sign_of_zero: false,
            wraps: false,
            unchecked: cobaltite_ir::Unchecked::CUT,
            limit: None,
            relative: false,
            conditions: HashMap::new(),
            switches: BTreeSet::new(),
            position: Position::default(),
            source: String::new(),
            notes: Vec::new(),
            errors: Vec::new(),
            method: Default::default(),
            invoked: None,
            by_item: false,
            returned_at: None,
            inherited: HashSet::new(),
        }
    }

    /// Its errors so far, with its file.
    fn taken_errors(&mut self) -> Vec<Error> {
        let mut errors = std::mem::take(&mut self.errors);
        in_file(&mut errors, Some(&self.source));
        errors
    }

    /// The refusal of the whole program, with its file.
    fn refused(&self, text: &str) -> Vec<Error> {
        let mut errors: Vec<Error> = syntax::error::<()>(&self.program.node, text).err().into_iter().collect();
        in_file(&mut errors, Some(&self.source));
        errors
    }

    fn fail(&mut self, e: Error) {
        if !self.errors.contains(&e) {
            self.errors.push(e);
        }
    }

    /// For somebody to look at, where we are.
    fn note(&mut self, text: String) {
        let note = Error { position: self.position.clone(), text };
        if !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }

    /// The class of a program in another one. It can use the data of that.
    fn inner_class(&self, about: &[String], body: Vec<String>) -> Vec<String> {
        let mut lines = vec![String::new()];
        comments::javadoc(about, "", &mut lines);
        let header = match &self.ir.unit {
            // [MF] What other classes use.
            ir::Unit::Factory | ir::Unit::Object => self.part_header(),
            ir::Unit::Method(_) => vec![format!("final class {}{} {{", self.class, self.entered())],
            _ => vec![format!("private class {}{} {{", self.class, self.entered())],
        };
        lines.extend(header);
        lines.extend(without_gaps(body));
        lines.push("}".into());
        lines.into_iter().map(|l| if l.is_empty() { l } else { format!("    {l}") }).collect()
    }

    fn class(self, about: &[String], body: Vec<String>, mut notes: Vec<Error>) -> Class {
        let is_part = |c: char| c.is_alphanumeric() || c == '"' || c == '.';
        let uses = |word: &str| {
            body.iter().any(|l| l.match_indices(word).any(|(i, _)| !l[..i].ends_with(is_part)))
        };
        let imports = [
            ("BigDecimal", "java.math.BigDecimal"),
            ("RoundingMode", "java.math.RoundingMode"),
            ("LocalDate", "java.time.LocalDate"),
            ("Arrays", "java.util.Arrays"),
            ("Objects", "java.util.Objects"),
        ];
        let mut lines: Vec<String> =
            imports.iter().filter(|i| uses(i.0)).map(|i| format!("import {};", i.1)).collect();
        if !lines.is_empty() {
            lines.push(String::new());
        }
        // A host variable of the hexadecimal floating point of IBM, which EXEC SQL names in its JSON, is one too.
        let uses_floats = uses("HexFloat") || body.iter().any(|l| l.contains("HexadecimalShort") || l.contains("HexadecimalLong"));
        // main reads the description of the input of every run (`CobolDescription.describe`), so every program with a
        // main has the runtime of EXEC SQL, whose rules the description uses.
        let uses_markup = uses("CobolMarkup.");
        let uses_library = uses("CobolLibrary.");
        let (uses_floats, uses_functions, uses_sql) = (uses_floats, uses("Functions."), uses("CobolSql.") || uses("CobolDescription.") || uses_markup);
        // COMMIT and ROLLBACK of a program without files.
        let calls_files = uses("CobolFile.") || uses("CobolByteFiles.");
        // The check of the file handler configuration file is for the files of every organization.
        let checks_files = uses("KeyedFile.");
        comments::javadoc(about, "", &mut lines);
        // The fields for its DECLARATIVES are made with "this", which javac warns of (this-escape) in a class which others can extend.
        let is_final = if matches!(self.ir.unit, ir::Unit::Program) && !self.declaratives.is_empty() { "final " } else { "" };
        lines.push(format!("public {is_final}class {}{} {{", self.class, self.entered()));
        // Before the run gives an address, which can come to an end where a pointer has 4 bytes (`Cobol.Addresses`).
        let pointer_size = cobaltite_ir::pointer_size(self.world.all.iter().map(|(_, l)| *l));
        if pointer_size < 8 && ["Cobol.address", "Cobol.Addresses.", "Cobol.Objects.", "CobolLibrary."].iter().any(|w| uses(w)) {
            lines.extend(["    static {".to_string(), format!("        Cobol.Addresses.pointers({pointer_size});"), "    }".into(), String::new()]);
        }
        lines.extend(without_gaps(body).into_iter().flat_map(wrap::wrapped));
        let (mut lines, table, subscripts) = lines::table(lines);
        let table_start = table.clone();
        lines.extend(lines::fields(&table, &subscripts));
        // [MF] As `Subscript::is_asked` of cobaltite-ir: with NOBOUND the program asks for the check of no subscript (HRCDRHCDIR1I).
        if !self.program.settings.checks_bounds {
            lines.push("\n    /** NOBOUND: a subscript outside its table ends the run by a limit of Cobaltite, see Cobol.status. */\n    static final String[] NOBOUND = {};".into());
        }
        lines.push("}\n".into());
        let source = lines.join("\n");
        let total = source.lines().count();
        notes.sort_by_key(|n| (n.position.file.clone(), n.position.line, n.position.column));
        let files = self.lowered_below().flat_map(|l| &l.files);
        Class {
            source,
            table: format!("{table_start}{} -\n", total + 1),
            uses_files: files.clone().next().is_some() || calls_files || checks_files,
            uses_keys: files.clone().any(|f| f.keyed.is_some()) || checks_files,
            uses_sort: files.clone().any(|f| f.is_for_sort),
            uses_floats,
            uses_functions,
            uses_unit_test: false,
            uses_sql,
            uses_markup,
            uses_library,
            notes,
            name: self.class,
        }
    }

    /// The intermediate representation of this program, and of those in it.
    fn lowered_below(&self) -> impl Iterator<Item = &'a ir::Program> + Clone + use<'a> {
        let (world, id) = (self.world, self.id);
        (id..world.all.len()).filter(move |&i| world.is_in(i, id)).map(move |i| world.all[i].1)
    }

    /// The comment on the class.
    fn about(&mut self) -> Vec<String> {
        let mut out = self.comments.heading(&self.program.node, &self.program.inner);
        if !out.is_empty() {
            out.push(String::new());
        }
        let class = |t: &Self| t.program.parent.map(|p| t.world.all[p].1.name.clone()).unwrap_or_default();
        out.push(match &self.ir.unit {
            ir::Unit::Program => format!("Made from the COBOL program {}.", self.ir.name),
            // Refused before.
            ir::Unit::Function => format!("Made from the COBOL function {}.", self.ir.name),
            ir::Unit::Class { word, .. } => format!("Made from the COBOL class {word}."),
            ir::Unit::Factory => format!("Made from the CLASS-OBJECT paragraph of {}: the data of a class object.", class(self)),
            ir::Unit::Object => format!("Made from the OBJECT paragraph of {}: the data of an object.", class(self)),
            ir::Unit::Method(m) if m.is_class_initialization() => "Made from the PROCEDURE DIVISION of the class, which is executed once.".into(),
            ir::Unit::Method(m) => format!("Made from the method {:?}: each invocation is an object.", m.name),
        });
        out
    }

    /// What a name is in this program.
    fn definition(&self, name: &Rc<Tree>) -> Option<sem::Definition> {
        self.definitions.get(&Rc::as_ptr(name)).copied()
    }

    /// The names in a node which stand for something in this program.
    fn defined_in(&self, node: &Rc<Tree>) -> HashSet<sem::Definition> {
        let mut out = HashSet::new();
        let mut stack = vec![node.clone()];
        while let Some(n) = stack.pop() {
            out.extend(self.definition(&n));
            stack.extend(n.children());
        }
        out
    }
}

/// Neither several empty lines, nor any at the start or the end. Each line is
/// one of its own.
fn without_gaps(body: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // The marks of `lines` are not lines of the class.
    let last_code = |out: &[String]| out.iter().rposition(|l| !lines::is_mark(l));
    for l in body.iter().flat_map(|l| l.split('\n')) {
        if !l.is_empty() || last_code(&out).is_some_and(|i| !out[i].is_empty() && !out[i].ends_with('{')) {
            out.push(l.to_string());
        }
    }
    while let Some(i) = last_code(&out).filter(|&i| out[i].is_empty()) {
        out.remove(i);
    }
    out
}

/// The Java class names of these programs, in their order, with the suffix which a name already taken gets.
pub fn class_names(programs: &[ir::Program]) -> Vec<String> {
    let mut classes = names::program_scope();
    programs
        .iter()
        .map(|p| match p.unit {
            ir::Unit::Factory => "Factory".into(),
            ir::Unit::Object => "Instance".into(),
            _ => {
                let outside = p.name_without_as.as_ref().map(|_| &p.name);
                classes.add(&names::class_name(outside.unwrap_or(&p.written_name)))
            }
        })
        .collect()
}
