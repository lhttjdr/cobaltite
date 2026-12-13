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
mod calls;
mod comments;
mod data;
mod files;
mod functions;
mod keyed;
mod names;
mod numbers;
mod places;
mod procedures;
mod sorting;
mod statements;
mod stored;
mod strings;
mod syntax;
mod texts;
mod wrap;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_semantics as sem;

pub use cobaltite_ir::{Error, Options, Position};

/// The source of the class `Cobol`, which the generated classes need.
pub const RUNTIME: &str = include_str!("Cobol.java");

/// The source of the class `CobolFile`, for those which use files.
pub const FILES: &str = include_str!("CobolFile.java");

/// The source of the class `KeyedFile`, for indexed and relative files.
pub const KEYED_FILES: &str = include_str!("KeyedFile.java");

/// The source of the class `CobolSort`, for SORT and MERGE.
pub const SORT: &str = include_str!("CobolSort.java");

/// The names and sources of the classes which these ones need.
pub fn runtime(classes: &[Class]) -> Vec<(&'static str, &'static str)> {
    let uses = |f: fn(&Class) -> bool| classes.iter().any(f);
    let all = [
        (!classes.is_empty(), "Cobol", RUNTIME),
        (uses(|c| c.uses_files), "CobolFile", FILES),
        (uses(|c| c.uses_keys), "KeyedFile", KEYED_FILES),
        (uses(|c| c.uses_sort), "CobolSort", SORT),
    ];
    all.into_iter().filter(|a| a.0).map(|(_, name, source)| (name, source)).collect()
}

/// A Java class made from a program.
#[derive(Debug)]
pub struct Class {
    pub name: String,
    pub source: String,
    /// What somebody should look at: places where the program can lose digits
    /// or a sign, for example.
    pub notes: Vec<Error>,
    /// Whether [`FILES`] is needed.
    pub uses_files: bool,
    /// Whether [`KEYED_FILES`] is needed.
    pub uses_keys: bool,
    /// Whether [`SORT`] is needed.
    pub uses_sort: bool,
}

/// Makes a class from each program of some source files, which can call each
/// other.
pub fn translate(models: &[&sem::Model], options: Options) -> Result<Vec<Class>, Vec<Error>> {
    let (mut lowered, mut errors) = (Vec::new(), Vec::new());
    for m in models {
        match ir::lower(m, options.clone()) {
            Ok(programs) => lowered.push(programs),
            Err(e) => errors.extend(e),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let all: Vec<(&sem::Program, &ir::Program)> =
        models.iter().zip(&lowered).flat_map(|(m, l)| m.programs.iter().zip(l)).collect();
    // Others compute in another way, for example, or have items of other sizes.
    let ibm = sem::Rules::of(sem::Dialect::Ibm);
    let is_ibm = options.rules.run == ibm.run && options.rules.storage == ibm.storage;
    for (program, lowered) in &all {
        if !lowered.externals.is_empty() {
            errors.extend(syntax::error::<()>(&program.node, "not supported in Java: EXTERNAL data").err());
        }
        if lowered.sort_return.is_some() {
            errors.extend(syntax::error::<()>(&program.node, "not supported in Java: SORT-RETURN").err());
        }
        if !is_ibm {
            let text = "not supported in Java: the rules of another compiler than IBM Enterprise COBOL";
            errors.extend(syntax::error::<()>(&program.node, text).err());
            continue;
        }
        if program.parent.is_some() {
            errors.extend(syntax::error::<()>(&program.node, "not supported in Java: a program in another one").err());
            continue;
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    let world = calls::World::of(&all)?;
    let mut translators: Vec<Translator> =
        all.iter().enumerate().map(|(i, (program, lowered))| Translator::new(i, program, lowered, &world)).collect();
    let errors_of = |all: &mut [Translator]| -> Vec<Error> { all.iter_mut().flat_map(|t| std::mem::take(&mut t.errors)).collect() };
    for t in &mut translators {
        t.find_units();
        t.find_fields();
    }
    let errors = errors_of(&mut translators);
    if !errors.is_empty() {
        return Err(errors);
    }
    let interfaces = Rc::new(translators.iter().map(|t| t.interface()).collect::<Vec<_>>());
    let mut written = Vec::new();
    for t in &mut translators {
        t.interfaces = interfaces.clone();
        let about = t.about();
        written.push((about, t.procedures()));
    }
    // What callers need of the parameters.
    let demands: Vec<_> = translators.iter_mut().flat_map(|t| std::mem::take(&mut t.demands)).collect();
    for (id, item, is_set) in demands {
        let fields = &mut translators[id].fields;
        if is_set { fields.set_as_text.insert(item) } else { fields.read_as_text.insert(item) };
    }
    let mut errors = errors_of(&mut translators);
    let mut out = Vec::new();
    for (mut t, (about, procedures)) in translators.into_iter().zip(written) {
        let declarations = t.declarations();
        if t.errors.is_empty() {
            out.push(t.class(about, declarations, procedures));
        } else {
            errors.extend(t.errors);
        }
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

/// Identifies a [`Position`].
type At = (Option<Rc<str>>, i32, i32);

fn key(p: &Position) -> At {
    (p.file.clone(), p.line, p.column)
}

struct Translator<'a> {
    /// Its index in what knows about all programs.
    id: usize,
    world: &'a calls::World,
    interfaces: Rc<Vec<calls::Interface<'a>>>,
    /// Parameters of other programs which this one sets (`true`) or reads as
    /// a whole.
    demands: Vec<(usize, sem::ItemId, bool)>,
    program: &'a sem::Program,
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
    units: Vec<procedures::Unit>,
    /// The first and last unit of each range which is performed.
    performed: BTreeSet<(usize, usize)>,
    /// Methods which call those of several units.
    ranges: Vec<(String, (usize, usize))>,
    /// The method `perform` is needed, which follows jumps.
    follows_jumps: bool,
    uses_return_code: bool,
    /// The fields which count for PERFORM ... TIMES, with their types.
    counters: Vec<(&'static str, String)>,
    /// What a [`ir::Expression::Value`] stands for.
    value: Option<numbers::Num>,
    /// Sums are for a 4-byte COMP-5 item, where they wrap around as in Java.
    wraps: bool,
    /// The path of the item of a loop, and the largest value it can have while
    /// that goes on.
    limit: Option<(String, u128)>,
    /// Only the name of a field: for the methods of its class.
    relative: bool,
    /// The level 88 conditions with a method, and what that tells.
    conditions: HashMap<usize, ir::Condition>,
    position: Position,
    notes: Vec<Error>,
    errors: Vec<Error>,
    method: statements::Method,
}

/// The note for a PERFORM which can be executed within itself, also after a
/// jump out of it. COBOL does not define that.
pub const AGAIN: &str = "This PERFORM can be executed again before it has come back, which COBOL does not define. \
    In Java each one comes back, as with GnuCOBOL; Enterprise COBOL forgets the first one";

impl<'a> Translator<'a> {
    fn new(id: usize, program: &'a sem::Program, lowered: &'a ir::Program, world: &'a calls::World) -> Translator<'a> {
        let mut operations: HashMap<At, Vec<&ir::Operation>> = HashMap::new();
        let mut ends: HashMap<At, Vec<&ir::End>> = HashMap::new();
        for b in &lowered.blocks {
            for (operation, position) in &b.operations {
                operations.entry(key(position)).or_default().push(operation);
            }
            ends.entry(key(&b.end_position)).or_default().push(&b.end);
        }
        let definition = |r: &sem::Reference| match r.outcome {
            sem::Outcome::Resolved(t) => Some((Rc::as_ptr(&r.node), t.definition)),
            _ => None,
        };
        Translator {
            id,
            world,
            interfaces: Rc::default(),
            demands: Vec::new(),
            program,
            ir: lowered,
            class: world.classes[id].clone(),
            operations,
            ends,
            definitions: program.references.iter().filter_map(definition).collect(),
            comments: comments::Comments::of(&program.node),
            fields: data::Fields::default(),
            units: Vec::new(),
            performed: BTreeSet::new(),
            ranges: Vec::new(),
            follows_jumps: false,
            uses_return_code: false,
            counters: Vec::new(),
            value: None,
            wraps: false,
            limit: None,
            relative: false,
            conditions: HashMap::new(),
            position: Position::default(),
            notes: Vec::new(),
            errors: Vec::new(),
            method: Default::default(),
        }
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

    fn class(mut self, about: Vec<String>, (fields, classes): (Vec<String>, Vec<String>), procedures: Vec<String>) -> Class {
        let body: Vec<String> = [fields, procedures, classes].concat();
        let is_part = |c: char| c.is_alphanumeric() || c == '"';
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
        comments::javadoc(&about, "", &mut lines);
        lines.push(format!("public class {} {{", self.class));
        for l in body {
            // Neither several empty lines, nor any at the start.
            if !l.is_empty() || lines.last().is_some_and(|l| !l.is_empty() && !l.ends_with('{')) {
                lines.extend(wrap::wrapped(l));
            }
        }
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        lines.push("}\n".into());
        self.notes.sort_by_key(|n| (n.position.file.clone(), n.position.line, n.position.column));
        let files = &self.ir.files;
        Class {
            name: self.class,
            source: lines.join("\n"),
            uses_files: !files.is_empty(),
            uses_keys: files.iter().any(|f| f.keyed.is_some()),
            uses_sort: files.iter().any(|f| f.is_for_sort),
            notes: self.notes,
        }
    }

    /// The comment on the class.
    fn about(&mut self) -> Vec<String> {
        let mut out = self.comments.heading(&self.program.node);
        if !out.is_empty() {
            out.push(String::new());
        }
        out.push(format!("Made from the COBOL program {}.", self.ir.name));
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
